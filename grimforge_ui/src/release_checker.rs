//! Non-blocking GitHub Release update checker with 24h TTL cache & SHA-256 verification (`OSS-16`).
//!
//! Strictly notify-only (never replaces `.exe` binaries on disk) to avoid antivirus false positives.

use crate::storage::{ReleaseCacheEntry, STORAGE_SCHEMA_VERSION, StorageRoot};
use chrono::Utc;
use grimforge_core::{
    GRIMFORGE_RELEASE_VERSION, GRIMFORGE_RELEASES_API, GitHubReleaseSummary, ReleaseUpdateDecision,
    evaluate_release_update, parse_github_release_json, parse_sha256_for_asset,
};
use std::io::Read;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

const MAX_RELEASE_BODY_BYTES: u64 = 512 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReleaseStatusSnapshot {
    pub current_version: &'static str,
    pub checking: bool,
    pub decision: ReleaseUpdateDecision,
    pub latest: Option<GitHubReleaseSummary>,
    pub skipped_version: Option<String>,
    pub checked_at: Option<String>,
    pub last_error: Option<String>,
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

/// Thread-safe non-blocking release notifier shared by [`crate::GrimForgeShell`].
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

    /// Returns a cheap snapshot of the current release check status for UI rendering.
    #[must_use]
    pub fn snapshot(&self) -> ReleaseStatusSnapshot {
        let Ok(guard) = self.inner.lock() else {
            return ReleaseStatusSnapshot {
                current_version: GRIMFORGE_RELEASE_VERSION,
                checking: false,
                decision: ReleaseUpdateDecision::UpToDate,
                latest: None,
                skipped_version: None,
                checked_at: None,
                last_error: None,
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

    /// Spawns a non-blocking background fetch to GitHub Releases API + optional `SHA256SUMS.txt`.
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

    Ok(summary)
}
