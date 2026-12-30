//! Cached background Community Bot Pack scanner & `bot_pack_index.json` persistence.
//!
//! Scans up to depth 4 across `bots/community-pack/`, local `bots/`, app-adjacent `bots/`,
//! saved bots in `StorageRoot`, and the optional user-configured custom folder path.
//! Source `.gbot` files are only read (`fs::read_to_string`) and never mutated on disk.

use crate::storage::{STORAGE_SCHEMA_VERSION, StorageRoot};
use grimforge_core::{BotPackEntry, extract_bot_pack_metadata, parse_conversion_report_csv};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::UNIX_EPOCH;

const INDEX_FILE_NAME: &str = "bot_pack_index.json";
const MAX_SCAN_DEPTH: usize = 4;

/// Persisted cache entry binding a [`BotPackEntry`] to its absolute path and stat signature.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IndexedBotFile {
    pub path: String,
    pub entry: BotPackEntry,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct BotPackIndexCache {
    schema_version: u32,
    entries: Vec<IndexedBotFile>,
}

/// Returns the default local index cache path inside `StorageRoot` (never committed to Git).
#[must_use]
pub fn index_cache_path(storage: &StorageRoot) -> PathBuf {
    storage.base_dir().join(INDEX_FILE_NAME)
}

fn load_cache(cache_path: &Path) -> HashMap<String, IndexedBotFile> {
    let Ok(raw) = std::fs::read_to_string(cache_path) else {
        return HashMap::new();
    };
    let Ok(parsed) = serde_json::from_str::<BotPackIndexCache>(&raw) else {
        return HashMap::new();
    };
    if parsed.schema_version != STORAGE_SCHEMA_VERSION {
        return HashMap::new();
    }
    parsed
        .entries
        .into_iter()
        .map(|item| (item.path.clone(), item))
        .collect()
}

fn save_cache(cache_path: &Path, items: &[IndexedBotFile]) {
    let Some(parent) = cache_path.parent() else {
        return;
    };
    if let Err(err) = std::fs::create_dir_all(parent) {
        tracing::warn!(path = %parent.display(), error = %err, "Failed to create bot index directory");
        return;
    }
    let payload = BotPackIndexCache {
        schema_version: STORAGE_SCHEMA_VERSION,
        entries: items.to_vec(),
    };
    let Ok(json) = serde_json::to_string(&payload) else {
        return;
    };
    let Ok(mut tmp) = tempfile::NamedTempFile::new_in(parent) else {
        tracing::warn!(path = %parent.display(), "Failed to create temp file for bot pack index");
        return;
    };
    use std::io::Write as _;
    if tmp.write_all(json.as_bytes()).is_ok()
        && tmp.flush().is_ok()
        && let Err(err) = tmp.persist(cache_path)
    {
        tracing::warn!(path = %cache_path.display(), error = %err, "Failed to atomically persist bot pack index");
    }
}

/// Builds the ordered list of bot pack scan roots (GrimForge-Pack, Community, Local, App, Saved, Custom).
#[must_use]
pub fn default_scan_roots(
    storage: &StorageRoot,
    custom_pack_path: Option<&str>,
) -> Vec<(String, PathBuf)> {
    let mut roots = Vec::new();
    roots.push(("GrimForge".to_string(), storage.managed_bot_pack_dir()));
    if let Ok(cwd) = std::env::current_dir() {
        roots.push((
            "GrimForge".to_string(),
            cwd.join("bots").join("GrimForge-Pack"),
        ));
        roots.push((
            "Community".to_string(),
            cwd.join("bots").join("community-pack"),
        ));
        roots.push(("Local".to_string(), cwd.join("bots")));
    }
    if let Ok(exe) = std::env::current_exe()
        && let Some(exe_dir) = exe.parent()
    {
        roots.push((
            "GrimForge".to_string(),
            exe_dir.join("bots").join("GrimForge-Pack"),
        ));
        roots.push((
            "Community".to_string(),
            exe_dir.join("bots").join("community-pack"),
        ));
        roots.push(("App".to_string(), exe_dir.join("bots")));
    }
    roots.push(("Saved".to_string(), storage.saved_bots_dir()));
    if let Some(custom) = custom_pack_path.map(str::trim).filter(|s| !s.is_empty()) {
        roots.push(("Custom".to_string(), PathBuf::from(custom)));
    }
    roots
}

fn file_signature(path: &Path) -> (u64, u64) {
    let Ok(meta) = std::fs::metadata(path) else {
        return (0, 0);
    };
    let size = meta.len();
    let mtime = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0);
    (size, mtime)
}

fn walk_gbot_files(
    root: &Path,
    dir: &Path,
    depth: usize,
    seen_canon: &mut HashSet<PathBuf>,
    out: &mut Vec<(PathBuf, String)>,
) {
    if depth > MAX_SCAN_DEPTH {
        return;
    }
    let Ok(read_dir) = std::fs::read_dir(dir) else {
        return;
    };
    for item in read_dir.flatten() {
        let path = item.path();
        if path.is_dir() {
            if path
                .file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.eq_ignore_ascii_case("_quarantine"))
            {
                continue;
            }
            walk_gbot_files(root, &path, depth + 1, seen_canon, out);
            continue;
        }
        let is_gbot = path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("gbot"));
        if !is_gbot {
            continue;
        }
        let key = std::fs::canonicalize(&path).unwrap_or_else(|_| path.clone());
        if !seen_canon.insert(key) {
            continue;
        }
        let rel = path
            .strip_prefix(root)
            .unwrap_or(&path)
            .to_string_lossy()
            .replace('\\', "/");
        out.push((path, rel));
    }
}

/// Scans all `roots` synchronously, reusing cached entries whose `(size, mtime)` match.
pub fn scan_and_index_bot_packs(
    roots: &[(String, PathBuf)],
    cache_path: &Path,
) -> Vec<IndexedBotFile> {
    let cached = load_cache(cache_path);
    let mut seen_canon = HashSet::new();
    let mut results = Vec::new();

    for (source_label, root) in roots {
        if !root.is_dir() {
            continue;
        }

        let csv_map = root
            .join("conversion_report.csv")
            .is_file()
            .then(|| std::fs::read_to_string(root.join("conversion_report.csv")).ok())
            .flatten()
            .map(|text| parse_conversion_report_csv(&text))
            .unwrap_or_default();

        let mut files = Vec::new();
        walk_gbot_files(root, root, 0, &mut seen_canon, &mut files);
        files.sort_by_key(|a| a.1.to_ascii_lowercase());

        for (path, rel_path) in files {
            let path_key = path.to_string_lossy().to_string();
            let (size, mtime) = file_signature(&path);

            if let Some(prev) = cached.get(&path_key)
                && prev.entry.file_size == size
                && prev.entry.modified_epoch_secs == mtime
                && prev.entry.source_label == *source_label
            {
                results.push(prev.clone());
                continue;
            }

            let raw_json = match std::fs::read_to_string(&path) {
                Ok(txt) => txt,
                Err(_) => continue,
            };

            let rel_lower = rel_path.to_ascii_lowercase();
            let fname_lower = rel_lower.rsplit('/').next().unwrap_or(&rel_lower);
            let csv_qids = csv_map
                .get(&rel_lower)
                .or_else(|| csv_map.get(fname_lower))
                .map(Vec::as_slice);

            let entry = extract_bot_pack_metadata(
                &raw_json,
                &rel_path,
                source_label,
                size,
                mtime,
                csv_qids,
            );
            results.push(IndexedBotFile {
                path: path_key,
                entry,
            });
        }
    }

    save_cache(cache_path, &results);
    results
}

/// Non-blocking background scanner for the Smart Bot Library.
#[derive(Default)]
pub struct BotPackScanner {
    rx: Option<mpsc::Receiver<Vec<IndexedBotFile>>>,
}

impl BotPackScanner {
    #[must_use]
    pub fn is_scanning(&self) -> bool {
        self.rx.is_some()
    }

    /// Spawns a background scan thread (no-op if one is already running).
    pub fn start_scan(&mut self, storage: &StorageRoot, custom_pack_path: Option<String>) {
        if self.rx.is_some() {
            return;
        }
        let roots = default_scan_roots(storage, custom_pack_path.as_deref());
        let cache_path = index_cache_path(storage);
        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);
        let _ = std::thread::Builder::new()
            .name("grimforge-bot-pack-scan".into())
            .spawn(move || {
                let items = scan_and_index_bot_packs(&roots, &cache_path);
                let _ = tx.send(items);
            });
    }

    /// Returns completed scan results if the background thread has finished.
    pub fn poll(&mut self) -> Option<Vec<IndexedBotFile>> {
        let rx = self.rx.as_ref()?;
        match rx.try_recv() {
            Ok(items) => {
                self.rx = None;
                Some(items)
            }
            Err(mpsc::TryRecvError::Empty) => None,
            Err(mpsc::TryRecvError::Disconnected) => {
                self.rx = None;
                None
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn scans_depth_4_caches_entries_and_invalidates_on_change() {
        let dir = tempfile::tempdir().unwrap();
        let nested = dir
            .path()
            .join("pack")
            .join("01_Story")
            .join("sub")
            .join("deep");
        std::fs::create_dir_all(&nested).unwrap();

        let bot_path = nested.join("Quest.gbot");
        let gbot = json!({
            "$type": "Grimoire.Botting.Configuration, Grimoire",
            "Name": "Deep Story",
            "Description": "Runner Note: Test note",
            "Commands": {
                "$type": "System.Collections.Generic.List`1[[Grimoire.Botting.IBotCommand, Grimoire]], mscorlib",
                "$values": [
                    { "$type": "Grimoire.Botting.Commands.Combat.CmdKill, Grimoire", "Monster": "*" }
                ]
            }
        });
        let raw = serde_json::to_string(&gbot).unwrap();
        std::fs::write(&bot_path, &raw).unwrap();

        let cache_path = dir.path().join("bot_pack_index.json");
        let roots = vec![("Custom".to_string(), dir.path().join("pack"))];

        let first = scan_and_index_bot_packs(&roots, &cache_path);
        assert_eq!(first.len(), 1);
        assert_eq!(first[0].entry.name, "Deep Story");
        assert_eq!(first[0].entry.category, "01_Story");
        assert_eq!(first[0].entry.note.as_deref(), Some("Test note"));
        assert!(cache_path.is_file());

        // Second scan reuses cache cleanly; original file untouched.
        let second = scan_and_index_bot_packs(&roots, &cache_path);
        assert_eq!(second.len(), 1);
        assert_eq!(std::fs::read_to_string(&bot_path).unwrap(), raw);

        // Changing file content invalidates cache by size and atomically overwrites existing cache on Windows.
        let mut updated = gbot;
        updated["Name"] = json!("Deep Story v2 Longer");
        std::fs::write(&bot_path, serde_json::to_string(&updated).unwrap()).unwrap();
        let third = scan_and_index_bot_packs(&roots, &cache_path);
        assert_eq!(third[0].entry.name, "Deep Story v2 Longer");

        // Verify the cache file on disk was actually overwritten (not stuck on the old version)
        // and no leftover `.tmp` file was left behind.
        let reloaded = load_cache(&cache_path);
        assert_eq!(reloaded.len(), 1);
        assert_eq!(
            reloaded.values().next().unwrap().entry.name,
            "Deep Story v2 Longer"
        );
        assert!(!cache_path.with_extension("json.tmp").exists());
    }
}
