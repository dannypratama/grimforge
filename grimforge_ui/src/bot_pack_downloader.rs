//! Non-blocking 1-click `GrimForge-Pack` manifest checker, SHA-256-verified downloader,
//! and zip-slip-safe atomic extractor into `StorageRoot` (Windows & Android).

use crate::storage::StorageRoot;
use grimforge_core::{
    BotPackManifest, BotPackUpdateDecision, GRIMFORGE_PACK_MANIFEST_URL, evaluate_bot_pack_update,
    parse_bot_pack_manifest,
};
use sha2::{Digest, Sha256};
use std::io::{Read, Write};
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use zip::ZipArchive;

const MAX_MANIFEST_BYTES: u64 = 64 * 1024;
const MAX_PACK_ZIP_BYTES: u64 = 50 * 1024 * 1024;
const MAX_SINGLE_GBOT_BYTES: u64 = 2 * 1024 * 1024;
const MAX_ARCHIVE_FILES: usize = 5_000;
const DOWNLOAD_CHUNK_BYTES: usize = 64 * 1024;
const PROGRESS_REPAINT_STEP: u64 = 128 * 1024;

/// Live state of the 1-click `GrimForge-Pack` manager.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum BotPackManagerState {
    #[default]
    Idle,
    Checking,
    Downloading {
        downloaded_bytes: u64,
        total_bytes: Option<u64>,
    },
    Verifying,
    Extracting {
        extracted: usize,
        total: usize,
    },
    Completed {
        version: String,
        bot_count: usize,
    },
    Removed,
    Failed(String),
}

impl BotPackManagerState {
    #[must_use]
    pub const fn is_busy(&self) -> bool {
        matches!(
            self,
            Self::Checking | Self::Downloading { .. } | Self::Verifying | Self::Extracting { .. }
        )
    }
}

#[derive(Debug, Default)]
struct SharedManagerState {
    state: BotPackManagerState,
    installed: Option<BotPackManifest>,
    remote: Option<BotPackManifest>,
    needs_rescan: bool,
}

/// Non-blocking controller for `GrimForge-Pack` install, update, and removal.
#[derive(Debug, Clone, Default)]
pub struct BotPackManager {
    shared: Arc<Mutex<SharedManagerState>>,
    initialized: bool,
}

impl BotPackManager {
    /// Lazily loads locally installed pack metadata and kicks off a single lightweight
    /// non-blocking manifest check per session.
    pub fn ensure_initialized(&mut self, storage: &StorageRoot, ctx: &egui::Context) {
        if self.initialized {
            return;
        }
        self.initialized = true;
        let installed = storage.load_installed_bot_pack_manifest();
        if let Ok(mut guard) = self.shared.lock() {
            guard.installed = installed;
        }
        self.check_for_update(ctx.clone(), false);
    }

    #[must_use]
    pub fn state(&self) -> BotPackManagerState {
        self.shared
            .lock()
            .map(|g| g.state.clone())
            .unwrap_or_default()
    }

    #[must_use]
    pub fn installed(&self) -> Option<BotPackManifest> {
        self.shared.lock().ok().and_then(|g| g.installed.clone())
    }

    #[must_use]
    pub fn remote(&self) -> Option<BotPackManifest> {
        self.shared.lock().ok().and_then(|g| g.remote.clone())
    }

    #[must_use]
    pub fn update_decision(&self) -> Option<BotPackUpdateDecision> {
        let guard = self.shared.lock().ok()?;
        let remote = guard.remote.as_ref()?;
        Some(evaluate_bot_pack_update(guard.installed.as_ref(), remote))
    }

    /// Consumes the `needs_rescan` flag set after a successful install, update, or removal.
    pub fn take_needs_rescan(&self) -> bool {
        self.shared
            .lock()
            .map(|mut g| std::mem::take(&mut g.needs_rescan))
            .unwrap_or(false)
    }

    /// Fetches `pack-manifest.json` in a background thread.
    /// When `interactive` is false (startup check), network errors are kept silent.
    pub fn check_for_update(&self, ctx: egui::Context, interactive: bool) {
        {
            let Ok(mut guard) = self.shared.lock() else {
                return;
            };
            if guard.state.is_busy() {
                return;
            }
            if interactive {
                guard.state = BotPackManagerState::Checking;
            }
        }
        let shared = Arc::clone(&self.shared);
        std::thread::spawn(move || {
            let result = fetch_manifest_blocking(GRIMFORGE_PACK_MANIFEST_URL);
            if let Ok(mut guard) = shared.lock() {
                match result {
                    Ok(manifest) => {
                        guard.remote = Some(manifest);
                        if matches!(guard.state, BotPackManagerState::Checking) {
                            guard.state = BotPackManagerState::Idle;
                        }
                    }
                    Err(err) => {
                        if interactive {
                            guard.state = BotPackManagerState::Failed(err);
                        } else {
                            tracing::debug!(error = %err, "Background GrimForge-Pack manifest check skipped");
                        }
                    }
                }
            }
            ctx.request_repaint();
        });
    }

    /// Downloads, SHA-256 verifies, and atomically extracts `GrimForge-Pack.zip` into `StorageRoot`.
    pub fn install_or_update(&self, storage: StorageRoot, ctx: egui::Context) {
        let cached_remote = {
            let Ok(mut guard) = self.shared.lock() else {
                return;
            };
            if guard.state.is_busy() {
                return;
            }
            guard.state = BotPackManagerState::Checking;
            guard.remote.clone()
        };
        ctx.request_repaint();

        let shared = Arc::clone(&self.shared);
        std::thread::spawn(move || {
            let outcome = run_install_pipeline(&shared, &storage, cached_remote, &ctx);
            if let Ok(mut guard) = shared.lock() {
                match outcome {
                    Ok(manifest) => {
                        let version = manifest.version.clone();
                        let bot_count = manifest.bot_count;
                        guard.installed = Some(manifest.clone());
                        guard.remote = Some(manifest);
                        guard.state = BotPackManagerState::Completed { version, bot_count };
                        guard.needs_rescan = true;
                    }
                    Err(err) => {
                        guard.state = BotPackManagerState::Failed(err);
                    }
                }
            }
            ctx.request_repaint();
        });
    }

    /// Removes the managed `GrimForge-Pack` from `StorageRoot` to free disk space.
    pub fn remove_pack(&self, storage: &StorageRoot) {
        let Ok(mut guard) = self.shared.lock() else {
            return;
        };
        if guard.state.is_busy() {
            return;
        }
        match storage.remove_managed_bot_pack() {
            Ok(()) => {
                guard.installed = None;
                guard.state = BotPackManagerState::Removed;
                guard.needs_rescan = true;
            }
            Err(err) => {
                guard.state = BotPackManagerState::Failed(err);
            }
        }
    }
}

fn build_http_client(timeout_secs: u64) -> Result<reqwest::blocking::Client, String> {
    reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(timeout_secs))
        .user_agent("GrimForge-BotPackManager")
        .build()
        .map_err(|e| format!("HTTP client error: {e}"))
}

fn fetch_manifest_blocking(url: &str) -> Result<BotPackManifest, String> {
    let client = build_http_client(12)?;
    let resp = client
        .get(url)
        .send()
        .map_err(|e| format!("manifest fetch failed: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("manifest HTTP {}", resp.status().as_u16()));
    }
    let mut buf = Vec::new();
    resp.take(MAX_MANIFEST_BYTES)
        .read_to_end(&mut buf)
        .map_err(|e| format!("manifest read failed: {e}"))?;
    let raw = String::from_utf8(buf).map_err(|e| format!("manifest UTF-8 error: {e}"))?;
    parse_bot_pack_manifest(&raw)
}

fn set_state(
    shared: &Arc<Mutex<SharedManagerState>>,
    next: BotPackManagerState,
    ctx: &egui::Context,
) {
    if let Ok(mut guard) = shared.lock() {
        guard.state = next;
    }
    ctx.request_repaint();
}

fn format_sha256_hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

fn run_install_pipeline(
    shared: &Arc<Mutex<SharedManagerState>>,
    storage: &StorageRoot,
    cached_remote: Option<BotPackManifest>,
    ctx: &egui::Context,
) -> Result<BotPackManifest, String> {
    // Always prefer fresh manifest if available; fall back to cached if offline race.
    let manifest = match fetch_manifest_blocking(GRIMFORGE_PACK_MANIFEST_URL) {
        Ok(fresh) => fresh,
        Err(err) => cached_remote.ok_or(err)?,
    };

    let packs_parent = storage.base_dir().join("packs");
    std::fs::create_dir_all(&packs_parent)
        .map_err(|e| format!("failed to create packs folder: {e}"))?;

    let client = build_http_client(90)?;
    let mut resp = client
        .get(&manifest.download_url)
        .send()
        .map_err(|e| format!("pack download failed: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("pack download HTTP {}", resp.status().as_u16()));
    }

    let total_bytes = resp
        .content_length()
        .or_else(|| (manifest.zip_bytes > 0).then_some(manifest.zip_bytes));
    set_state(
        shared,
        BotPackManagerState::Downloading {
            downloaded_bytes: 0,
            total_bytes,
        },
        ctx,
    );

    let mut tmp_zip = tempfile::NamedTempFile::new_in(&packs_parent)
        .map_err(|e| format!("failed to create temp zip: {e}"))?;
    let mut hasher = Sha256::new();
    let mut chunk = vec![0u8; DOWNLOAD_CHUNK_BYTES];
    let mut downloaded = 0u64;
    let mut next_repaint_at = PROGRESS_REPAINT_STEP;

    loop {
        let n = resp
            .read(&mut chunk)
            .map_err(|e| format!("download read error: {e}"))?;
        if n == 0 {
            break;
        }
        downloaded = downloaded.saturating_add(n as u64);
        if downloaded > MAX_PACK_ZIP_BYTES {
            return Err("pack archive exceeds 50 MB safety limit".to_string());
        }
        hasher.update(&chunk[..n]);
        tmp_zip
            .write_all(&chunk[..n])
            .map_err(|e| format!("temp zip write error: {e}"))?;
        if downloaded >= next_repaint_at {
            next_repaint_at = downloaded.saturating_add(PROGRESS_REPAINT_STEP);
            set_state(
                shared,
                BotPackManagerState::Downloading {
                    downloaded_bytes: downloaded,
                    total_bytes,
                },
                ctx,
            );
        }
    }
    tmp_zip
        .flush()
        .map_err(|e| format!("temp zip flush error: {e}"))?;

    set_state(shared, BotPackManagerState::Verifying, ctx);
    let actual_sha = format_sha256_hex(&hasher.finalize());
    if !actual_sha.eq_ignore_ascii_case(manifest.sha256.trim()) {
        return Err("SHA-256 verification failed (archive corrupted or mismatched)".to_string());
    }

    let staging_dir = packs_parent.join("grimforge-pack.staging");
    if staging_dir.exists() {
        let _ = std::fs::remove_dir_all(&staging_dir);
    }
    std::fs::create_dir_all(&staging_dir)
        .map_err(|e| format!("failed to create staging dir: {e}"))?;

    let extract_result = extract_gbot_zip_safely(tmp_zip.path(), &staging_dir, |done, total| {
        if done == total || done.is_multiple_of(50) {
            set_state(
                shared,
                BotPackManagerState::Extracting {
                    extracted: done,
                    total,
                },
                ctx,
            );
        }
    });

    let extracted_count = match extract_result {
        Ok(count) => count,
        Err(err) => {
            let _ = std::fs::remove_dir_all(&staging_dir);
            return Err(err);
        }
    };

    let target_dir = storage.managed_bot_pack_dir();
    if target_dir.exists() {
        std::fs::remove_dir_all(&target_dir)
            .map_err(|e| format!("failed to replace old pack dir: {e}"))?;
    }
    std::fs::rename(&staging_dir, &target_dir)
        .map_err(|e| format!("failed to finalize pack dir: {e}"))?;

    let mut final_manifest = manifest;
    if final_manifest.bot_count == 0 {
        final_manifest.bot_count = extracted_count;
    }
    storage.save_installed_bot_pack_manifest(&final_manifest)?;
    Ok(final_manifest)
}

/// Safely extracts only `.gbot` entries from `zip_path` into `dest_dir` with zip-slip protection.
pub fn extract_gbot_zip_safely<F>(
    zip_path: &Path,
    dest_dir: &Path,
    mut on_progress: F,
) -> Result<usize, String>
where
    F: FnMut(usize, usize),
{
    let file = std::fs::File::open(zip_path).map_err(|e| format!("open zip failed: {e}"))?;
    let mut archive = ZipArchive::new(file).map_err(|e| format!("invalid zip archive: {e}"))?;
    let total = archive.len();
    if total > MAX_ARCHIVE_FILES {
        return Err(format!("archive exceeds {MAX_ARCHIVE_FILES} entries limit"));
    }

    let mut extracted = 0usize;
    for i in 0..total {
        let mut entry = archive
            .by_index(i)
            .map_err(|e| format!("zip entry read failed: {e}"))?;
        if entry.is_dir() {
            continue;
        }
        let entry_name = entry
            .name()
            .map(std::borrow::Cow::into_owned)
            .unwrap_or_else(|_| "<invalid>".to_string());
        let Some(rel_path) = entry.enclosed_name() else {
            return Err(format!("unsafe archive path rejected: {entry_name}"));
        };
        let is_gbot = rel_path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("gbot"));
        if !is_gbot {
            continue;
        }
        if entry.size() > MAX_SINGLE_GBOT_BYTES {
            return Err(format!("oversized .gbot entry: {entry_name}"));
        }

        let out_path = dest_dir.join(&rel_path);
        if let Some(parent) = out_path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| format!("create subfolder failed: {e}"))?;
        }
        let mut out_file =
            std::fs::File::create(&out_path).map_err(|e| format!("create .gbot failed: {e}"))?;
        let mut limited = (&mut entry).take(MAX_SINGLE_GBOT_BYTES + 1);
        let written = std::io::copy(&mut limited, &mut out_file)
            .map_err(|e| format!("extract .gbot failed: {e}"))?;
        if written > MAX_SINGLE_GBOT_BYTES {
            return Err(format!("decompressed .gbot too large: {entry_name}"));
        }
        extracted += 1;
        on_progress(extracted, total);
    }

    if extracted == 0 {
        return Err("archive contained 0 .gbot files".to_string());
    }
    Ok(extracted)
}

#[cfg(test)]
mod tests {
    use super::*;
    use zip::write::SimpleFileOptions;

    #[test]
    fn extracts_valid_gbot_and_rejects_zip_slip() {
        let tmp = tempfile::tempdir().unwrap();
        let good_zip = tmp.path().join("good.zip");
        {
            let f = std::fs::File::create(&good_zip).unwrap();
            let mut zw = zip::ZipWriter::new(f);
            let opts = SimpleFileOptions::default();
            zw.start_file("02. Endgame/Sample.gbot", opts).unwrap();
            zw.write_all(b"{\"Commands\":{\"$values\":[]}}").unwrap();
            zw.start_file("README.md", opts).unwrap();
            zw.write_all(b"ignored").unwrap();
            zw.finish().unwrap();
        }

        let out_dir = tmp.path().join("out");
        std::fs::create_dir_all(&out_dir).unwrap();
        let count = extract_gbot_zip_safely(&good_zip, &out_dir, |_, _| {}).unwrap();
        assert_eq!(count, 1);
        assert!(out_dir.join("02. Endgame").join("Sample.gbot").is_file());
        assert!(!out_dir.join("README.md").exists());

        let bad_zip = tmp.path().join("bad.zip");
        {
            let f = std::fs::File::create(&bad_zip).unwrap();
            let mut zw = zip::ZipWriter::new(f);
            let opts = SimpleFileOptions::default();
            zw.start_file("../escape.gbot", opts).unwrap();
            zw.write_all(b"{}").unwrap();
            zw.finish().unwrap();
        }
        let bad_out = tmp.path().join("bad_out");
        std::fs::create_dir_all(&bad_out).unwrap();
        assert!(extract_gbot_zip_safely(&bad_zip, &bad_out, |_, _| {}).is_err());
    }
}
