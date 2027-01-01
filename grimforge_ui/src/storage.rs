//! Local persistence layer for GrimForge account preferences, gzipped snapshot history,
//! CharPage badge cache (12h TTL), and safe audit report exports.
//!
//! All writes use atomic `NamedTempFile::new_in(parent)` + `persist()`, all reads gracefully
//! fall back on corrupt/unsupported files with `tracing::warn!`, and no passwords, session
//! tokens, or credentials are ever stored here.

use chrono::{DateTime, Duration, Utc};
use flate2::Compression;
use flate2::read::GzDecoder;
use flate2::write::GzEncoder;
use grimforge_core::{
    AccountPreferences, ActiveServerBoosts, BotPackManifest, CharPageBadge, GitHubReleaseSummary,
    NormalizedSnapshot,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use tempfile::NamedTempFile;

pub const STORAGE_SCHEMA_VERSION: u32 = 1;
pub const CHARPAGE_CACHE_TTL_HOURS: i64 = 12;
pub const SERVER_BOOSTS_CACHE_TTL_HOURS: i64 = 12;
pub const RELEASE_CHECK_TTL_HOURS: i64 = 24;

const WINDOWS_RESERVED_NAMES: &[&str] = &[
    "con", "prn", "aux", "nul", "com1", "com2", "com3", "com4", "com5", "com6", "com7", "com8",
    "com9", "lpt1", "lpt2", "lpt3", "lpt4", "lpt5", "lpt6", "lpt7", "lpt8", "lpt9",
];

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PersistedPreferences {
    schema_version: u32,
    preferences: AccountPreferences,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PersistedSnapshot {
    schema_version: u32,
    snapshot: NormalizedSnapshot,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CharPageCacheEntry {
    pub schema_version: u32,
    pub fetched_at: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ccid: Option<i64>,
    pub badges: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub badge_details: Vec<CharPageBadge>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PersistedServerBoosts {
    schema_version: u32,
    boosts: ActiveServerBoosts,
}

/// Cached GitHub Release check state persisted atomically across sessions (`OSS-16`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReleaseCacheEntry {
    pub schema_version: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub checked_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub skipped_version: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub latest_release: Option<GitHubReleaseSummary>,
}

impl ReleaseCacheEntry {
    /// Returns `true` when `checked_at` is valid and younger than 24 hours at `now`.
    #[must_use]
    pub fn is_fresh(&self, now: DateTime<Utc>) -> bool {
        let Some(raw) = self.checked_at.as_deref() else {
            return false;
        };
        let Ok(dt) = DateTime::parse_from_rfc3339(raw) else {
            return false;
        };
        let age = now.signed_duration_since(dt.with_timezone(&Utc));
        age >= Duration::zero() && age < Duration::hours(RELEASE_CHECK_TTL_HOURS)
    }
}

/// Per-account crash recovery metadata stored separately from user `.gbot` files (`OSS-15`).
/// Never mutates original `.gbot` files and never auto-starts bots on reload.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BotRecoveryMetadata {
    pub schema_version: u32,
    pub bot_name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_path: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fallback_gbot_json: Option<String>,
    pub saved_at: String,
    pub clean_shutdown: bool,
}

/// Entry discovered by the local `.gbot` Quick-Load scanner (`OSS-15`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuickLoadBotEntry {
    pub display_name: String,
    pub source_label: String,
    pub path: PathBuf,
}

/// Injectable filesystem root for GrimForge local persistence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StorageRoot {
    base_dir: PathBuf,
}

impl Default for StorageRoot {
    fn default() -> Self {
        Self::default_os()
    }
}

impl StorageRoot {
    /// Resolves the standard OS user configuration directory:
    /// - Windows: `%APPDATA%/GrimForge`
    /// - macOS: `~/Library/Application Support/GrimForge`
    /// - Linux: `$XDG_CONFIG_HOME/grimforge`, fallback `~/.config/grimforge`
    pub fn default_os() -> Self {
        #[cfg(target_os = "windows")]
        let base_dir = std::env::var_os("APPDATA")
            .filter(|v| !v.is_empty())
            .map(|p| PathBuf::from(p).join("GrimForge"))
            .or_else(|| {
                std::env::var_os("LOCALAPPDATA")
                    .filter(|v| !v.is_empty())
                    .map(|p| PathBuf::from(p).join("GrimForge"))
            })
            .unwrap_or_else(|| PathBuf::from("GrimForgeData"));

        #[cfg(target_os = "macos")]
        let base_dir = std::env::var_os("HOME")
            .filter(|v| !v.is_empty())
            .map(|h| {
                PathBuf::from(h)
                    .join("Library")
                    .join("Application Support")
                    .join("GrimForge")
            })
            .unwrap_or_else(|| PathBuf::from("GrimForgeData"));

        #[cfg(not(any(target_os = "windows", target_os = "macos")))]
        let base_dir = std::env::var_os("XDG_CONFIG_HOME")
            .filter(|v| !v.is_empty())
            .map(|p| PathBuf::from(p).join("grimforge"))
            .or_else(|| {
                std::env::var_os("HOME")
                    .filter(|v| !v.is_empty())
                    .map(|h| PathBuf::from(h).join(".config").join("grimforge"))
            })
            .unwrap_or_else(|| PathBuf::from(".grimforge"));

        Self { base_dir }
    }

    /// Constructs an isolated [`StorageRoot`] backed by an explicit path (used in tests).
    pub fn from_path(base_dir: impl Into<PathBuf>) -> Self {
        Self {
            base_dir: base_dir.into(),
        }
    }

    pub fn base_dir(&self) -> &Path {
        &self.base_dir
    }

    pub fn account_dir(&self, username: &str) -> PathBuf {
        self.base_dir.join("accounts").join(account_key(username))
    }

    pub fn preferences_path(&self, username: &str) -> PathBuf {
        self.account_dir(username).join("preferences.json")
    }

    pub fn last_snapshot_path(&self, username: &str) -> PathBuf {
        self.account_dir(username).join("last_snapshot.json.gz")
    }

    pub fn charpage_cache_path(&self, username: &str) -> PathBuf {
        self.base_dir
            .join("cache")
            .join("charpage")
            .join(format!("{}.json", account_key(username)))
    }

    pub fn reports_dir(&self) -> PathBuf {
        self.base_dir.join("reports")
    }

    pub fn server_boosts_cache_path(&self) -> PathBuf {
        self.base_dir.join("cache").join("server_boosts.json")
    }

    pub fn release_cache_path(&self) -> PathBuf {
        self.base_dir.join("cache").join("release_check.json")
    }

    pub fn recorded_protocol_path(&self) -> PathBuf {
        self.base_dir.join("recorded_protocol.json")
    }

    pub fn managed_bot_pack_dir(&self) -> PathBuf {
        self.base_dir.join("packs").join("grimforge-pack")
    }

    pub fn managed_bot_pack_manifest_path(&self) -> PathBuf {
        self.base_dir.join("packs").join("installed_manifest.json")
    }

    pub fn load_installed_bot_pack_manifest(&self) -> Option<BotPackManifest> {
        let path = self.managed_bot_pack_manifest_path();
        let raw = std::fs::read_to_string(&path).ok()?;
        let manifest: BotPackManifest = serde_json::from_str(&raw).ok()?;
        if !self.managed_bot_pack_dir().is_dir() {
            return None;
        }
        Some(manifest)
    }

    pub fn save_installed_bot_pack_manifest(
        &self,
        manifest: &BotPackManifest,
    ) -> Result<(), String> {
        let path = self.managed_bot_pack_manifest_path();
        let parent = path
            .parent()
            .ok_or_else(|| "missing manifest parent directory".to_string())?;
        std::fs::create_dir_all(parent).map_err(|e| format!("create pack dir failed: {e}"))?;
        let json = serde_json::to_string_pretty(manifest)
            .map_err(|e| format!("serialize pack manifest failed: {e}"))?;
        let mut tmp = NamedTempFile::new_in(parent)
            .map_err(|e| format!("create temp manifest failed: {e}"))?;
        tmp.write_all(json.as_bytes())
            .and_then(|()| tmp.flush())
            .map_err(|e| format!("write temp manifest failed: {e}"))?;
        tmp.persist(&path)
            .map_err(|e| format!("persist pack manifest failed: {}", e.error))?;
        Ok(())
    }

    pub fn remove_managed_bot_pack(&self) -> Result<(), String> {
        let pack_dir = self.managed_bot_pack_dir();
        if pack_dir.exists() {
            std::fs::remove_dir_all(&pack_dir)
                .map_err(|e| format!("remove managed pack dir failed: {e}"))?;
        }
        let manifest_path = self.managed_bot_pack_manifest_path();
        if manifest_path.exists() {
            std::fs::remove_file(&manifest_path)
                .map_err(|e| format!("remove pack manifest failed: {e}"))?;
        }
        Ok(())
    }

    pub fn load_preferences(&self, username: &str) -> Option<AccountPreferences> {
        let path = self.preferences_path(username);
        let raw = match std::fs::read_to_string(&path) {
            Ok(s) => s,
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => return None,
            Err(err) => {
                tracing::warn!(
                    "Failed reading GrimForge preferences at {}: {err}",
                    path.display()
                );
                return None;
            }
        };
        let parsed: PersistedPreferences = match serde_json::from_str(&raw) {
            Ok(p) => p,
            Err(err) => {
                tracing::warn!(
                    "Corrupt GrimForge preferences JSON at {} (falling back to defaults): {err}",
                    path.display()
                );
                return None;
            }
        };
        if parsed.schema_version != STORAGE_SCHEMA_VERSION {
            tracing::warn!(
                "Unsupported preferences schemaVersion {} at {} (expected {}); falling back to defaults",
                parsed.schema_version,
                path.display(),
                STORAGE_SCHEMA_VERSION
            );
            return None;
        }
        Some(parsed.preferences)
    }

    pub fn save_preferences(
        &self,
        username: &str,
        preferences: &AccountPreferences,
    ) -> Result<PathBuf, String> {
        let path = self.preferences_path(username);
        let payload = PersistedPreferences {
            schema_version: STORAGE_SCHEMA_VERSION,
            preferences: preferences.clone(),
        };
        let bytes = serde_json::to_vec_pretty(&payload)
            .map_err(|e| format!("Failed to serialize preferences: {e}"))?;
        atomic_write_bytes(&path, &bytes)?;
        Ok(path)
    }

    pub fn load_last_snapshot(&self, username: &str) -> Option<NormalizedSnapshot> {
        let path = self.last_snapshot_path(username);
        let compressed = match std::fs::read(&path) {
            Ok(b) => b,
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => return None,
            Err(err) => {
                tracing::warn!("Failed reading snapshot at {}: {err}", path.display());
                return None;
            }
        };
        let mut decoder = GzDecoder::new(compressed.as_slice());
        let mut raw_json = String::new();
        if let Err(err) = decoder.read_to_string(&mut raw_json) {
            tracing::warn!(
                "Corrupt gzip snapshot at {} (ignoring previous snapshot): {err}",
                path.display()
            );
            return None;
        }
        let parsed: PersistedSnapshot = match serde_json::from_str(&raw_json) {
            Ok(p) => p,
            Err(err) => {
                tracing::warn!(
                    "Corrupt snapshot JSON at {} (ignoring previous snapshot): {err}",
                    path.display()
                );
                return None;
            }
        };
        if parsed.schema_version != STORAGE_SCHEMA_VERSION {
            tracing::warn!(
                "Unsupported snapshot schemaVersion {} at {} (expected {}); ignoring",
                parsed.schema_version,
                path.display(),
                STORAGE_SCHEMA_VERSION
            );
            return None;
        }
        Some(parsed.snapshot)
    }

    pub fn save_last_snapshot(
        &self,
        username: &str,
        snapshot: &NormalizedSnapshot,
    ) -> Result<PathBuf, String> {
        let path = self.last_snapshot_path(username);
        let payload = PersistedSnapshot {
            schema_version: STORAGE_SCHEMA_VERSION,
            snapshot: snapshot.clone(),
        };
        let json_bytes = serde_json::to_vec(&payload)
            .map_err(|e| format!("Failed to serialize snapshot: {e}"))?;
        let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
        encoder
            .write_all(&json_bytes)
            .map_err(|e| format!("Failed to compress snapshot: {e}"))?;
        let compressed = encoder
            .finish()
            .map_err(|e| format!("Failed to finish gzip stream: {e}"))?;
        atomic_write_bytes(&path, &compressed)?;
        Ok(path)
    }

    /// Loads cached CharPage badges if present, valid, and younger than 12 hours at `now`.
    pub fn load_charpage_cache(
        &self,
        username: &str,
        now: DateTime<Utc>,
    ) -> Option<CharPageCacheEntry> {
        let path = self.charpage_cache_path(username);
        let raw = match std::fs::read_to_string(&path) {
            Ok(s) => s,
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => return None,
            Err(err) => {
                tracing::warn!("Failed reading CharPage cache at {}: {err}", path.display());
                return None;
            }
        };
        let entry: CharPageCacheEntry = match serde_json::from_str(&raw) {
            Ok(e) => e,
            Err(err) => {
                tracing::warn!(
                    "Corrupt CharPage cache JSON at {} (ignoring): {err}",
                    path.display()
                );
                return None;
            }
        };
        if entry.schema_version != STORAGE_SCHEMA_VERSION {
            tracing::warn!(
                "Unsupported CharPage cache schemaVersion {} at {}; ignoring",
                entry.schema_version,
                path.display()
            );
            return None;
        }
        let fetched_at = match DateTime::parse_from_rfc3339(&entry.fetched_at) {
            Ok(dt) => dt.with_timezone(&Utc),
            Err(err) => {
                tracing::warn!(
                    "Invalid CharPage cache timestamp at {} (ignoring): {err}",
                    path.display()
                );
                return None;
            }
        };
        let age = now.signed_duration_since(fetched_at);
        if age < Duration::zero() || age >= Duration::hours(CHARPAGE_CACHE_TTL_HOURS) {
            return None;
        }
        Some(entry)
    }

    pub fn save_charpage_cache(
        &self,
        username: &str,
        ccid: Option<i64>,
        badges: Vec<String>,
        fetched_at: DateTime<Utc>,
    ) -> Result<PathBuf, String> {
        self.save_charpage_cache_with_details(username, ccid, badges, Vec::new(), fetched_at)
    }

    pub fn save_charpage_cache_with_details(
        &self,
        username: &str,
        ccid: Option<i64>,
        badges: Vec<String>,
        badge_details: Vec<CharPageBadge>,
        fetched_at: DateTime<Utc>,
    ) -> Result<PathBuf, String> {
        let path = self.charpage_cache_path(username);
        let entry = CharPageCacheEntry {
            schema_version: STORAGE_SCHEMA_VERSION,
            fetched_at: fetched_at.to_rfc3339(),
            ccid,
            badges,
            badge_details,
        };
        let bytes = serde_json::to_vec_pretty(&entry)
            .map_err(|e| format!("Failed to serialize CharPage cache: {e}"))?;
        atomic_write_bytes(&path, &bytes)?;
        Ok(path)
    }

    /// Writes a Markdown audit report atomically under `<StorageRoot>/reports/`.
    pub fn save_audit_report(&self, username: &str, markdown: &str) -> Result<PathBuf, String> {
        let path = self
            .reports_dir()
            .join(format!("{}-audit.md", account_key(username)));
        atomic_write_bytes(&path, markdown.as_bytes())?;
        Ok(path)
    }

    /// Loads cached Artix calendar server boosts if fresh (< 12 hours old).
    pub fn load_server_boosts_cache(&self, now: DateTime<Utc>) -> Option<ActiveServerBoosts> {
        let path = self.server_boosts_cache_path();
        let raw = match std::fs::read_to_string(&path) {
            Ok(s) => s,
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => return None,
            Err(err) => {
                tracing::warn!(
                    "Failed reading server boosts cache at {}: {err}",
                    path.display()
                );
                return None;
            }
        };
        let entry: PersistedServerBoosts = match serde_json::from_str(&raw) {
            Ok(e) => e,
            Err(err) => {
                tracing::warn!(
                    "Corrupt server boosts cache at {} (ignoring): {err}",
                    path.display()
                );
                return None;
            }
        };
        if entry.schema_version != STORAGE_SCHEMA_VERSION {
            return None;
        }
        let fetched_at = DateTime::parse_from_rfc3339(&entry.boosts.fetched_at_utc)
            .ok()?
            .with_timezone(&Utc);
        let age = now.signed_duration_since(fetched_at);
        if age < Duration::zero() || age >= Duration::hours(SERVER_BOOSTS_CACHE_TTL_HOURS) {
            return None;
        }
        Some(entry.boosts)
    }

    /// Persists parsed Artix calendar server boosts atomically.
    pub fn save_server_boosts_cache(&self, boosts: &ActiveServerBoosts) -> Result<PathBuf, String> {
        let path = self.server_boosts_cache_path();
        let wrapper = PersistedServerBoosts {
            schema_version: STORAGE_SCHEMA_VERSION,
            boosts: boosts.clone(),
        };
        let bytes = serde_json::to_vec_pretty(&wrapper)
            .map_err(|e| format!("Failed to serialize server boosts cache: {e}"))?;
        atomic_write_bytes(&path, &bytes)?;
        Ok(path)
    }

    /// Loads cached GitHub release check metadata (preserving `skipped_version` even after TTL).
    pub fn load_release_cache(&self) -> Option<ReleaseCacheEntry> {
        let path = self.release_cache_path();
        let raw = match std::fs::read_to_string(&path) {
            Ok(s) => s,
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => return None,
            Err(err) => {
                tracing::warn!("Failed reading release cache at {}: {err}", path.display());
                return None;
            }
        };
        let entry: ReleaseCacheEntry = match serde_json::from_str(&raw) {
            Ok(e) => e,
            Err(err) => {
                tracing::warn!(
                    "Corrupt release cache JSON at {} (ignoring): {err}",
                    path.display()
                );
                return None;
            }
        };
        if entry.schema_version != STORAGE_SCHEMA_VERSION {
            return None;
        }
        Some(entry)
    }

    /// Persists GitHub release check cache atomically.
    pub fn save_release_cache(&self, entry: &ReleaseCacheEntry) -> Result<PathBuf, String> {
        let path = self.release_cache_path();
        let bytes = serde_json::to_vec_pretty(entry)
            .map_err(|e| format!("Failed to serialize release cache: {e}"))?;
        atomic_write_bytes(&path, &bytes)?;
        Ok(path)
    }

    /// Writes the verified live-dump protocol JSON atomically to `<StorageRoot>/recorded_protocol.json`.
    pub fn save_protocol_record(&self, json: &str) -> Result<PathBuf, String> {
        let path = self.recorded_protocol_path();
        atomic_write_bytes(&path, json.as_bytes())?;
        Ok(path)
    }

    /// Directory under `StorageRoot` for user-saved `.gbot` scripts scanned by Quick-Load.
    pub fn saved_bots_dir(&self) -> PathBuf {
        self.base_dir.join("bots")
    }

    /// Per-account crash recovery file path: `<StorageRoot>/accounts/<account_key>/bot_recovery.json`.
    pub fn bot_recovery_path(&self, username: &str) -> PathBuf {
        self.account_dir(username).join("bot_recovery.json")
    }

    /// Loads per-account crash recovery metadata, falling back gracefully on missing/corrupt files.
    pub fn load_bot_recovery(&self, username: &str) -> Option<BotRecoveryMetadata> {
        let path = self.bot_recovery_path(username);
        let raw = match std::fs::read_to_string(&path) {
            Ok(s) => s,
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => return None,
            Err(err) => {
                tracing::warn!(
                    "Failed reading bot recovery metadata at {}: {err}",
                    path.display()
                );
                return None;
            }
        };
        let meta: BotRecoveryMetadata = match serde_json::from_str(&raw) {
            Ok(m) => m,
            Err(err) => {
                tracing::warn!(
                    "Corrupt bot recovery metadata at {} (ignoring): {err}",
                    path.display()
                );
                return None;
            }
        };
        if meta.schema_version != STORAGE_SCHEMA_VERSION {
            return None;
        }
        Some(meta)
    }

    /// Persists per-account crash recovery metadata atomically without modifying any `.gbot` file.
    pub fn save_bot_recovery(
        &self,
        username: &str,
        meta: &BotRecoveryMetadata,
    ) -> Result<PathBuf, String> {
        let path = self.bot_recovery_path(username);
        let bytes = serde_json::to_vec_pretty(meta)
            .map_err(|e| format!("Failed to serialize bot recovery metadata: {e}"))?;
        atomic_write_bytes(&path, &bytes)?;
        Ok(path)
    }

    /// Marks the per-account crash recovery record as cleanly shut down (no-op if none exists).
    pub fn mark_bot_recovery_clean(&self, username: &str) {
        if let Some(mut meta) = self.load_bot_recovery(username)
            && !meta.clean_shutdown
        {
            meta.clean_shutdown = true;
            let _ = self.save_bot_recovery(username, &meta);
        }
    }
}

/// Scans `(source_label, root_dir)` pairs recursively up to max depth 2 for `.gbot` files.
/// Deduplicates paths case-insensitively and gracefully ignores missing directories.
#[must_use]
pub fn scan_quick_load_bots(roots: &[(&str, PathBuf)]) -> Vec<QuickLoadBotEntry> {
    let mut seen_paths = std::collections::HashSet::new();
    let mut entries = Vec::new();

    fn walk_dir(
        root: &Path,
        dir: &Path,
        depth: usize,
        source_label: &str,
        seen_paths: &mut std::collections::HashSet<String>,
        out: &mut Vec<QuickLoadBotEntry>,
    ) {
        let Ok(read_dir) = std::fs::read_dir(dir) else {
            return;
        };
        for entry in read_dir.flatten() {
            let path = entry.path();
            let Ok(ft) = entry.file_type() else {
                continue;
            };
            if ft.is_dir() {
                if depth < 2 {
                    walk_dir(root, &path, depth + 1, source_label, seen_paths, out);
                }
            } else if ft.is_file()
                && path
                    .extension()
                    .and_then(|e| e.to_str())
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("gbot"))
            {
                let canon = std::fs::canonicalize(&path).unwrap_or_else(|_| path.clone());
                let dedup_key = canon.to_string_lossy().to_ascii_lowercase();
                if !seen_paths.insert(dedup_key) {
                    continue;
                }
                let rel = path
                    .strip_prefix(root)
                    .unwrap_or(&path)
                    .to_string_lossy()
                    .replace('\\', "/");
                out.push(QuickLoadBotEntry {
                    display_name: rel,
                    source_label: source_label.to_string(),
                    path,
                });
            }
        }
    }

    for (label, root) in roots {
        if root.exists() {
            walk_dir(root, root, 0, label, &mut seen_paths, &mut entries);
        }
    }

    entries.sort_by(|a, b| {
        a.display_name
            .to_ascii_lowercase()
            .cmp(&b.display_name.to_ascii_lowercase())
            .then_with(|| a.source_label.cmp(&b.source_label))
    });
    entries
}

/// Generates a collision-resistant, filesystem-safe account key:
/// `<sanitized_lowercase>_<8char_sha256>`.
pub fn account_key(username: &str) -> String {
    let canonical = username.trim().to_ascii_lowercase();
    let hash = Sha256::digest(canonical.as_bytes());
    let short_hash = format!(
        "{:02x}{:02x}{:02x}{:02x}",
        hash[0], hash[1], hash[2], hash[3]
    );

    let mut sanitized = String::with_capacity(canonical.len().min(32));
    let mut prev_sep = false;
    for ch in canonical.chars() {
        if ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '-' {
            sanitized.push(ch);
            prev_sep = false;
        } else if !prev_sep {
            sanitized.push('_');
            prev_sep = true;
        }
        if sanitized.len() >= 32 {
            break;
        }
    }
    let trimmed = sanitized.trim_matches('_');
    let safe_prefix = if trimmed.is_empty() {
        "account".to_string()
    } else if WINDOWS_RESERVED_NAMES.contains(&trimmed) {
        format!("acct_{trimmed}")
    } else {
        trimmed.to_string()
    };

    format!("{safe_prefix}_{short_hash}")
}

fn atomic_write_bytes(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let parent = path
        .parent()
        .ok_or_else(|| format!("Invalid storage path without parent: {}", path.display()))?;
    std::fs::create_dir_all(parent)
        .map_err(|e| format!("Failed creating directory {}: {e}", parent.display()))?;

    let mut tmp = NamedTempFile::new_in(parent)
        .map_err(|e| format!("Failed creating temp file in {}: {e}", parent.display()))?;
    tmp.write_all(bytes)
        .map_err(|e| format!("Failed writing temp file for {}: {e}", path.display()))?;
    let _ = tmp.as_file().sync_all();
    tmp.persist(path).map_err(|e| {
        format!(
            "Failed atomically persisting {}: {}",
            path.display(),
            e.error
        )
    })?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use grimforge_core::{NormalizeOptions, RawTelemetryBundle, normalize_telemetry};
    use tempfile::tempdir;

    #[test]
    fn account_key_handles_special_chars_reserved_names_and_collisions() {
        let k_space = account_key("Hero Alpha");
        let k_under = account_key("Hero_Alpha");
        let k_tab = account_key("Hero\tAlpha");
        assert_ne!(k_space, k_under);
        assert_ne!(k_space, k_tab);
        assert!(k_space.starts_with("hero_alpha_"));
        assert_eq!(k_space, account_key("  HERO ALPHA  "));

        let k_con = account_key("CON");
        assert!(k_con.starts_with("acct_con_"));

        let k_bad = account_key("../evil\\name:*?\"<>|");
        assert!(!k_bad.contains('/'));
        assert!(!k_bad.contains('\\'));
        assert!(!k_bad.contains(".."));
    }

    #[test]
    fn preferences_and_snapshot_roundtrip_and_atomic_replace() {
        let dir = tempdir().unwrap();
        let storage = StorageRoot::from_path(dir.path());

        let mut prefs = AccountPreferences::for_username("Hero Alpha");
        prefs.preferred_server = "Yokai (SEA)".to_string();
        prefs.char_page.enabled = true;
        prefs
            .pinned_items
            .push("Necrotic Sword of Doom".to_string());
        prefs.unlocked_forge.push("Valiance".to_string());

        storage.save_preferences("Hero Alpha", &prefs).unwrap();
        let loaded = storage
            .load_preferences("Hero Alpha")
            .expect("preferences load cleanly");
        assert_eq!(loaded, prefs);

        // Overwrite atomically and verify no leftover temp files remain.
        prefs.preferred_server = "Artix".to_string();
        storage.save_preferences("Hero Alpha", &prefs).unwrap();
        let loaded2 = storage.load_preferences("Hero Alpha").unwrap();
        assert_eq!(loaded2.preferred_server, "Artix");
        let entries: Vec<_> = std::fs::read_dir(storage.account_dir("Hero Alpha"))
            .unwrap()
            .collect();
        assert_eq!(entries.len(), 1);

        // Snapshot gzip round-trip
        let snap = normalize_telemetry(
            &RawTelemetryBundle {
                username: "hero alpha".to_string(),
                ..Default::default()
            },
            &NormalizeOptions {
                captured_at: "2026-12-15T00:00:00Z".to_string(),
                char_page_badges: vec!["Blade of Awe".to_string()],
                char_page_badge_details: Vec::new(),
            },
        );
        storage.save_last_snapshot("Hero Alpha", &snap).unwrap();
        let loaded_snap = storage
            .load_last_snapshot("Hero Alpha")
            .expect("gzipped snapshot loads cleanly");
        assert_eq!(loaded_snap, snap);
    }

    #[test]
    fn corrupt_json_corrupt_gzip_and_unsupported_schema_fall_back_gracefully() {
        let dir = tempdir().unwrap();
        let storage = StorageRoot::from_path(dir.path());

        // Corrupt preferences JSON
        let pref_path = storage.preferences_path("corrupt_user");
        std::fs::create_dir_all(pref_path.parent().unwrap()).unwrap();
        std::fs::write(&pref_path, "{ not valid json").unwrap();
        assert!(storage.load_preferences("corrupt_user").is_none());

        // Unsupported schemaVersion
        std::fs::write(
            &pref_path,
            r#"{"schemaVersion": 99, "preferences": {"username": "corrupt_user"}}"#,
        )
        .unwrap();
        assert!(storage.load_preferences("corrupt_user").is_none());

        // Corrupt gzip snapshot
        let snap_path = storage.last_snapshot_path("corrupt_user");
        std::fs::write(&snap_path, b"not a gzip stream").unwrap();
        assert!(storage.load_last_snapshot("corrupt_user").is_none());
    }

    #[test]
    fn charpage_cache_respects_12h_ttl_and_corrupt_fallback() {
        let dir = tempdir().unwrap();
        let storage = StorageRoot::from_path(dir.path());
        let t0 = DateTime::parse_from_rfc3339("2026-12-15T10:00:00Z")
            .unwrap()
            .with_timezone(&Utc);

        storage
            .save_charpage_cache(
                "HeroAlpha",
                Some(12345),
                vec!["15 Years Played".to_string()],
                t0,
            )
            .unwrap();

        // 11h 59m later -> still fresh
        let fresh = storage
            .load_charpage_cache(
                "HeroAlpha",
                t0 + Duration::hours(11) + Duration::minutes(59),
            )
            .expect("cache still fresh");
        assert_eq!(fresh.badges, vec!["15 Years Played"]);

        // 12h 00m later -> expired
        assert!(
            storage
                .load_charpage_cache("HeroAlpha", t0 + Duration::hours(12))
                .is_none()
        );

        // Corrupt cache -> graceful None
        std::fs::write(storage.charpage_cache_path("HeroAlpha"), "corrupt").unwrap();
        assert!(storage.load_charpage_cache("HeroAlpha", t0).is_none());
    }

    #[test]
    fn bot_recovery_is_isolated_per_account_and_quick_load_scans_depth_2_gracefully() {
        let dir = tempfile::tempdir().unwrap();
        let storage = StorageRoot::from_path(dir.path());

        let meta = BotRecoveryMetadata {
            schema_version: STORAGE_SCHEMA_VERSION,
            bot_name: "DarkToken.gbot".to_string(),
            file_path: Some("C:/nonexistent/DarkToken.gbot".to_string()),
            fallback_gbot_json: Some("{\"Commands\":{\"$values\":[]}}".to_string()),
            saved_at: "2026-12-16T00:00:00Z".to_string(),
            clean_shutdown: false,
        };
        storage.save_bot_recovery("hero_one", &meta).unwrap();
        assert!(storage.load_bot_recovery("hero_two").is_none());
        assert!(
            !storage
                .load_bot_recovery("hero_one")
                .unwrap()
                .clean_shutdown
        );

        // Marking clean sets clean_shutdown = true without deleting metadata.
        storage.mark_bot_recovery_clean("hero_one");
        assert!(
            storage
                .load_bot_recovery("hero_one")
                .unwrap()
                .clean_shutdown
        );

        // Quick-Load scanner: depth 0, 1, 2 included; depth 3 excluded; missing root ignored; deduped.
        let bots_root = dir.path().join("bots");
        let lvl1 = bots_root.join("LR");
        let lvl2 = lvl1.join("Nested");
        let lvl3 = lvl2.join("TooDeep");
        std::fs::create_dir_all(&lvl3).unwrap();
        std::fs::write(bots_root.join("root.gbot"), "{}").unwrap();
        std::fs::write(lvl1.join("a.gbot"), "{}").unwrap();
        std::fs::write(lvl2.join("b.gbot"), "{}").unwrap();
        std::fs::write(lvl3.join("c.gbot"), "{}").unwrap();
        std::fs::write(lvl1.join("readme.txt"), "ignore").unwrap();

        let scanned = scan_quick_load_bots(&[
            ("Local", bots_root.clone()),
            ("Dup", bots_root),
            ("Missing", dir.path().join("does_not_exist")),
        ]);
        let names: Vec<&str> = scanned.iter().map(|e| e.display_name.as_str()).collect();
        assert_eq!(names, vec!["LR/a.gbot", "LR/Nested/b.gbot", "root.gbot"]);
    }

    #[test]
    fn release_cache_roundtrips_and_enforces_24h_ttl() {
        let dir = tempfile::tempdir().unwrap();
        let storage = StorageRoot::from_path(dir.path().to_path_buf());
        let now = Utc::now();
        let entry = ReleaseCacheEntry {
            schema_version: STORAGE_SCHEMA_VERSION,
            checked_at: Some(now.to_rfc3339()),
            skipped_version: Some("0.11.0".to_string()),
            latest_release: None,
        };
        storage.save_release_cache(&entry).unwrap();

        let loaded = storage.load_release_cache().expect("cached release");
        assert_eq!(loaded.skipped_version.as_deref(), Some("0.11.0"));
        assert!(loaded.is_fresh(now + Duration::hours(12)));
        assert!(!loaded.is_fresh(now + Duration::hours(25)));
    }
}
