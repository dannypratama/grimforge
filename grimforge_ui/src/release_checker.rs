//! Non-blocking GitHub Release update checker with 24h TTL cache, SHA-256 verification,
//! and verified in-app Android APK download/install via platform hook (`OSS-16`).

use crate::storage::{ReleaseCacheEntry, STORAGE_SCHEMA_VERSION, StorageRoot};
use chrono::Utc;
use grimforge_core::{
    GRIMFORGE_RELEASE_VERSION, GRIMFORGE_RELEASES_API, GitHubReleaseSummary, ReleaseUpdateDecision,
    evaluate_release_update, parse_github_release_json, parse_sha256_for_asset,
};
use sha2::{Digest, Sha256};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

const MAX_RELEASE_BODY_BYTES: u64 = 512 * 1024;
const MAX_APK_BYTES: u64 = 150 * 1024 * 1024;
const APK_CHUNK_BYTES: usize = 64 * 1024;
const PROGRESS_REPAINT_STEP: u64 = 256 * 1024;

/// Platform callback invoked to hand a verified downloaded APK to Android `PackageInstaller`.
pub type ApkInstallHook = Arc<dyn Fn(&Path) -> Result<(), String> + Send + Sync>;

/// Live state of an in-app Android APK update download/install flow.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum ApkUpdateState {
    #[default]
    Idle,
    Downloading {
        downloaded_bytes: u64,
        total_bytes: Option<u64>,
    },
    Verifying,
    Installing,
    Installed,
    Failed(String),
}

impl ApkUpdateState {
    #[must_use]
    pub fn is_busy(&self) -> bool {
        matches!(
            self,
            Self::Downloading { .. } | Self::Verifying | Self::Installing
        )
    }
}

struct GlobalApkState {
    state: ApkUpdateState,
    active_apk_path: Option<PathBuf>,
    repaint_ctx: Option<egui::Context>,
}

fn apk_hook_slot() -> &'static Mutex<Option<ApkInstallHook>> {
    static HOOK: OnceLock<Mutex<Option<ApkInstallHook>>> = OnceLock::new();
    HOOK.get_or_init(|| Mutex::new(None))
}

fn global_apk_state() -> &'static Mutex<GlobalApkState> {
    static STATE: OnceLock<Mutex<GlobalApkState>> = OnceLock::new();
    STATE.get_or_init(|| {
        Mutex::new(GlobalApkState {
            state: ApkUpdateState::Idle,
            active_apk_path: None,
            repaint_ctx: None,
        })
    })
}

/// Registers the native platform installer hook (called once from Android `android_main`).
pub fn set_apk_install_hook(hook: impl Fn(&Path) -> Result<(), String> + Send + Sync + 'static) {
    if let Ok(mut guard) = apk_hook_slot().lock() {
        *guard = Some(Arc::new(hook));
    }
}

/// Returns `true` when a native in-app APK installer hook is registered (e.g. on Android).
#[must_use]
pub fn has_apk_install_hook() -> bool {
    apk_hook_slot().lock().is_ok_and(|g| g.is_some())
}

/// Reports the asynchronous result from Android `PackageInstaller` back into the UI state.
pub fn report_apk_install_result(success: bool, error: Option<String>) {
    let (cleanup_path, ctx) = {
        let Ok(mut guard) = global_apk_state().lock() else {
            return;
        };
        guard.state = if success {
            ApkUpdateState::Installed
        } else {
            ApkUpdateState::Failed(
                error.unwrap_or_else(|| "Android package installation failed.".to_string()),
            )
        };
        let path = if success {
            guard.active_apk_path.take()
        } else {
            None
        };
        (path, guard.repaint_ctx.clone())
    };
    if let Some(p) = cleanup_path {
        let _ = std::fs::remove_file(p);
    }
    if let Some(ctx) = ctx {
        ctx.request_repaint();
    }
}

fn current_apk_state() -> ApkUpdateState {
    global_apk_state()
        .lock()
        .map(|g| g.state.clone())
        .unwrap_or_default()
}

fn set_apk_state(next: ApkUpdateState, ctx: Option<&egui::Context>) {
    let repaint = {
        let Ok(mut guard) = global_apk_state().lock() else {
            return;
        };
        guard.state = next;
        if let Some(c) = ctx {
            guard.repaint_ctx = Some(c.clone());
        }
        guard.repaint_ctx.clone()
    };
    if let Some(c) = repaint {
        c.request_repaint();
    }
}

fn sanitize_apk_filename(raw: &str) -> String {
    let base = raw
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or("grimforge-update.apk");
    let cleaned: String = base
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_') {
                c
            } else {
                '_'
            }
        })
        .collect();
    if cleaned.is_empty() || !cleaned.to_ascii_lowercase().ends_with(".apk") {
        "grimforge-update.apk".to_string()
    } else {
        cleaned
    }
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReleaseStatusSnapshot {
    pub current_version: &'static str,
    pub checking: bool,
    pub decision: ReleaseUpdateDecision,
    pub latest: Option<GitHubReleaseSummary>,
    pub skipped_version: Option<String>,
    pub checked_at: Option<String>,
    pub last_error: Option<String>,
    pub apk_state: ApkUpdateState,
}

impl ReleaseStatusSnapshot {
    #[must_use]
    pub fn has_update_badge(&self) -> bool {
        matches!(self.decision, ReleaseUpdateDecision::UpdateAvailable(_))
    }
}

struct InnerState {
    checking: bool,
    latest: Option<GitHubReleaseSummary>,
    skipped_version: Option<String>,
    checked_at: Option<String>,
    last_error: Option<String>,
}

/// Thread-safe non-blocking release notifier & verified Android APK updater shared by
/// [`crate::GrimForgeShell`].
#[derive(Clone)]
pub struct ReleaseChecker {
    storage: StorageRoot,
    inner: Arc<Mutex<InnerState>>,
    auto_check_started: Arc<AtomicBool>,
}

impl ReleaseChecker {
    pub fn new(storage: StorageRoot) -> Self {
        let cached = storage.load_release_cache();
        let (latest, skipped_version, checked_at) = match cached {
            Some(c) => (c.latest_release, c.skipped_version, c.checked_at),
            None => (None, None, None),
        };
        Self {
            storage,
            inner: Arc::new(Mutex::new(InnerState {
                checking: false,
                latest,
                skipped_version,
                checked_at,
                last_error: None,
            })),
            auto_check_started: Arc::new(AtomicBool::new(false)),
        }
    }

    /// Returns `true` when this platform supports 1-tap in-app APK updates.
    #[must_use]
    pub fn can_install_apk(&self) -> bool {
        has_apk_install_hook()
    }

    /// Returns a cheap snapshot of the current release check and APK update status.
    #[must_use]
    pub fn snapshot(&self) -> ReleaseStatusSnapshot {
        let apk_state = current_apk_state();
        let Ok(guard) = self.inner.lock() else {
            return ReleaseStatusSnapshot {
                current_version: GRIMFORGE_RELEASE_VERSION,
                checking: false,
                decision: ReleaseUpdateDecision::UpToDate,
                latest: None,
                skipped_version: None,
                checked_at: None,
                last_error: None,
                apk_state,
            };
        };
        let decision = match guard.latest.as_ref() {
            Some(rel) => evaluate_release_update(
                GRIMFORGE_RELEASE_VERSION,
                rel,
                guard.skipped_version.as_deref(),
            ),
            None => ReleaseUpdateDecision::UpToDate,
        };
        ReleaseStatusSnapshot {
            current_version: GRIMFORGE_RELEASE_VERSION,
            checking: guard.checking,
            decision,
            latest: guard.latest.clone(),
            skipped_version: guard.skipped_version.clone(),
            checked_at: guard.checked_at.clone(),
            last_error: guard.last_error.clone(),
            apk_state,
        }
    }

    #[must_use]
    pub fn has_update_badge(&self) -> bool {
        self.snapshot().has_update_badge()
    }

    /// Triggers a single background check per session if the 24h cache is missing or stale.
    pub fn maybe_auto_check(&self, ctx: egui::Context) {
        if self.auto_check_started.swap(true, Ordering::AcqRel) {
            return;
        }
        if let Some(cache) = self.storage.load_release_cache()
            && cache.is_fresh(Utc::now())
        {
            return;
        }
        self.check_now(ctx);
    }

    /// Spawns a non-blocking background fetch to GitHub Releases API + optional SHA-256 manifests.
    pub fn check_now(&self, ctx: egui::Context) {
        {
            let Ok(mut guard) = self.inner.lock() else {
                return;
            };
            if guard.checking {
                return;
            }
            guard.checking = true;
            guard.last_error = None;
        }

        let inner = Arc::clone(&self.inner);
        let storage = self.storage.clone();
        std::thread::Builder::new()
            .name("grimforge-release-check".to_string())
            .spawn(move || {
                let result = fetch_latest_release();
                let now_str = Utc::now().to_rfc3339();
                let mut cache_to_save: Option<ReleaseCacheEntry> = None;

                if let Ok(mut guard) = inner.lock() {
                    guard.checking = false;
                    match result {
                        Ok(summary) => {
                            guard.latest = Some(summary.clone());
                            guard.checked_at = Some(now_str.clone());
                            guard.last_error = None;
                            cache_to_save = Some(ReleaseCacheEntry {
                                schema_version: STORAGE_SCHEMA_VERSION,
                                checked_at: Some(now_str),
                                skipped_version: guard.skipped_version.clone(),
                                latest_release: Some(summary),
                            });
                        }
                        Err(err) => {
                            guard.last_error = Some(err);
                        }
                    }
                }

                if let Some(cache) = cache_to_save {
                    let _ = storage.save_release_cache(&cache);
                }
                ctx.request_repaint();
            })
            .ok();
    }

    /// Downloads the latest Android APK from GitHub Releases, verifies its SHA-256 digest
    /// (when published), and invokes the platform `PackageInstaller` hook.
    pub fn download_and_install_android_apk(&self, ctx: egui::Context) {
        if current_apk_state().is_busy() {
            return;
        }

        let (url, asset_name, expected_sha256) = {
            let Ok(guard) = self.inner.lock() else {
                return;
            };
            let Some(rel) = guard.latest.as_ref() else {
                set_apk_state(
                    ApkUpdateState::Failed("No release metadata available.".to_string()),
                    Some(&ctx),
                );
                return;
            };
            let Some(url) = rel.android_asset_download_url.clone() else {
                set_apk_state(
                    ApkUpdateState::Failed("No Android APK asset found in release.".to_string()),
                    Some(&ctx),
                );
                return;
            };
            let name = rel
                .android_asset_name
                .clone()
                .unwrap_or_else(|| "grimforge-update.apk".to_string());
            (url, name, rel.android_sha256_hex.clone())
        };

        if !url.starts_with("https://github.com/") {
            set_apk_state(
                ApkUpdateState::Failed("Refused non-GitHub download URL.".to_string()),
                Some(&ctx),
            );
            return;
        }

        let updates_dir = self.storage.base_dir().join("updates");
        let dest_path = updates_dir.join(sanitize_apk_filename(&asset_name));

        set_apk_state(
            ApkUpdateState::Downloading {
                downloaded_bytes: 0,
                total_bytes: None,
            },
            Some(&ctx),
        );

        std::thread::Builder::new()
            .name("grimforge-apk-update".to_string())
            .spawn(move || {
                let res = download_and_verify_apk(
                    &url,
                    &updates_dir,
                    &dest_path,
                    expected_sha256.as_deref(),
                    &ctx,
                );
                match res {
                    Ok(()) => {
                        if let Ok(mut guard) = global_apk_state().lock() {
                            guard.active_apk_path = Some(dest_path.clone());
                        }
                        set_apk_state(ApkUpdateState::Installing, Some(&ctx));
                        let hook = apk_hook_slot().lock().ok().and_then(|g| g.clone());
                        match hook {
                            Some(install_fn) => {
                                if let Err(err) = install_fn(&dest_path) {
                                    let _ = std::fs::remove_file(&dest_path);
                                    set_apk_state(ApkUpdateState::Failed(err), Some(&ctx));
                                }
                            }
                            None => {
                                let _ = std::fs::remove_file(&dest_path);
                                set_apk_state(
                                    ApkUpdateState::Failed(
                                        "In-app APK installer is not available on this platform."
                                            .to_string(),
                                    ),
                                    Some(&ctx),
                                );
                            }
                        }
                    }
                    Err(err) => {
                        let _ = std::fs::remove_file(&dest_path);
                        set_apk_state(ApkUpdateState::Failed(err), Some(&ctx));
                    }
                }
            })
            .ok();
    }

    /// Marks `version` as skipped and persists atomically so the badge stays hidden.
    pub fn skip_version(&self, version: &str) {
        let mut cache_to_save: Option<ReleaseCacheEntry> = None;
        if let Ok(mut guard) = self.inner.lock() {
            guard.skipped_version = Some(version.trim().to_string());
            cache_to_save = Some(ReleaseCacheEntry {
                schema_version: STORAGE_SCHEMA_VERSION,
                checked_at: guard.checked_at.clone(),
                skipped_version: guard.skipped_version.clone(),
                latest_release: guard.latest.clone(),
            });
        }
        if let Some(cache) = cache_to_save {
            let _ = self.storage.save_release_cache(&cache);
        }
    }

    /// Clears any previously skipped version.
    pub fn clear_skip(&self) {
        let mut cache_to_save: Option<ReleaseCacheEntry> = None;
        if let Ok(mut guard) = self.inner.lock() {
            guard.skipped_version = None;
            cache_to_save = Some(ReleaseCacheEntry {
                schema_version: STORAGE_SCHEMA_VERSION,
                checked_at: guard.checked_at.clone(),
                skipped_version: None,
                latest_release: guard.latest.clone(),
            });
        }
        if let Some(cache) = cache_to_save {
            let _ = self.storage.save_release_cache(&cache);
        }
    }
}

fn download_and_verify_apk(
    url: &str,
    updates_dir: &Path,
    dest_path: &Path,
    expected_sha256: Option<&str>,
    ctx: &egui::Context,
) -> Result<(), String> {
    std::fs::create_dir_all(updates_dir)
        .map_err(|e| format!("Could not create updates directory: {e}"))?;

    let client = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(120))
        .redirect(reqwest::redirect::Policy::limited(5))
        .user_agent(format!("GrimForge/{GRIMFORGE_RELEASE_VERSION}"))
        .build()
        .map_err(|e| format!("HTTP client init failed: {e}"))?;

    let mut resp = client
        .get(url)
        .send()
        .map_err(|e| format!("APK download failed: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("APK download HTTP {}", resp.status().as_u16()));
    }
    let total_bytes = resp.content_length();
    if let Some(len) = total_bytes
        && len > MAX_APK_BYTES
    {
        return Err("APK file exceeds maximum allowed size (150 MB).".to_string());
    }

    let tmp_path = updates_dir.join(".grimforge-update.apk.part");
    let mut file = std::fs::File::create(&tmp_path)
        .map_err(|e| format!("Failed to create temporary APK file: {e}"))?;
    let mut hasher = Sha256::new();
    let mut buf = vec![0u8; APK_CHUNK_BYTES];
    let mut downloaded_bytes: u64 = 0;
    let mut last_reported: u64 = 0;

    loop {
        let n = resp
            .read(&mut buf)
            .map_err(|e| format!("APK stream error: {e}"))?;
        if n == 0 {
            break;
        }
        downloaded_bytes = downloaded_bytes.saturating_add(n as u64);
        if downloaded_bytes > MAX_APK_BYTES {
            drop(file);
            let _ = std::fs::remove_file(&tmp_path);
            return Err("APK download exceeded maximum allowed size (150 MB).".to_string());
        }
        file.write_all(&buf[..n])
            .map_err(|e| format!("Failed writing APK data: {e}"))?;
        hasher.update(&buf[..n]);

        if downloaded_bytes.saturating_sub(last_reported) >= PROGRESS_REPAINT_STEP {
            last_reported = downloaded_bytes;
            set_apk_state(
                ApkUpdateState::Downloading {
                    downloaded_bytes,
                    total_bytes,
                },
                Some(ctx),
            );
        }
    }

    file.flush()
        .map_err(|e| format!("Failed flushing APK file: {e}"))?;
    drop(file);

    set_apk_state(ApkUpdateState::Verifying, Some(ctx));
    let computed_hex = format_sha256_hex(&hasher.finalize());
    if let Some(expected) = expected_sha256 {
        let expected_norm = expected.trim().to_ascii_lowercase();
        if !expected_norm.is_empty() && computed_hex != expected_norm {
            let _ = std::fs::remove_file(&tmp_path);
            return Err("SHA-256 checksum mismatch! Update aborted for safety.".to_string());
        }
    }

    if let Err(e) = std::fs::rename(&tmp_path, dest_path) {
        let _ = std::fs::remove_file(dest_path);
        std::fs::rename(&tmp_path, dest_path)
            .map_err(|_| format!("Failed finalizing downloaded APK: {e}"))?;
    }
    Ok(())
}

fn build_http_client() -> Result<reqwest::blocking::Client, String> {
    reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(6))
        .redirect(reqwest::redirect::Policy::limited(5))
        .user_agent(format!("GrimForge/{GRIMFORGE_RELEASE_VERSION}"))
        .build()
        .map_err(|e| format!("HTTP client init failed: {e}"))
}

fn read_bounded_text(resp: reqwest::blocking::Response) -> Result<String, String> {
    if !resp.status().is_success() {
        return Err(format!("GitHub HTTP {}", resp.status().as_u16()));
    }
    let mut buf = Vec::new();
    resp.take(MAX_RELEASE_BODY_BYTES)
        .read_to_end(&mut buf)
        .map_err(|e| format!("Failed reading response body: {e}"))?;
    String::from_utf8(buf).map_err(|e| format!("Non-UTF8 response: {e}"))
}

fn fetch_latest_release() -> Result<GitHubReleaseSummary, String> {
    let client = build_http_client()?;
    let resp = client
        .get(GRIMFORGE_RELEASES_API)
        .header("Accept", "application/vnd.github+json")
        .send()
        .map_err(|e| format!("Release check failed: {e}"))?;
    let body = read_bounded_text(resp)?;
    let mut summary = parse_github_release_json(&body)?;

    if let (Some(sha_url), Some(asset_name)) = (
        summary.sha256_asset_url.as_deref(),
        summary.asset_name.as_deref(),
    ) && sha_url.starts_with("https://github.com/")
        && let Ok(sha_resp) = client.get(sha_url).send()
        && let Ok(manifest) = read_bounded_text(sha_resp)
    {
        summary.sha256_hex = parse_sha256_for_asset(&manifest, asset_name);
    }

    if let (Some(android_sha_url), Some(android_asset_name)) = (
        summary.android_sha256_asset_url.as_deref(),
        summary.android_asset_name.as_deref(),
    ) && android_sha_url.starts_with("https://github.com/")
        && let Ok(sha_resp) = client.get(android_sha_url).send()
        && let Ok(manifest) = read_bounded_text(sha_resp)
    {
        summary.android_sha256_hex = parse_sha256_for_asset(&manifest, android_asset_name);
    }

    Ok(summary)
}
