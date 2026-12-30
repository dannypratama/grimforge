//! Pure Rust Community Bot Pack metadata extractor, `conversion_report.csv` parser,
//! and Smart Bot Library search/filter engine (v0.9 Phase 2).
//!
//! Zero filesystem or UI coupling: raw JSON/CSV strings in, typed entries out.

use crate::gbot::{BotCategory, classify_bot_story, normalize_gbot_for_engine, validate_gbot};
use crate::loadout::RoleKey;
use crate::updater::is_newer_semver;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{HashMap, HashSet};

/// Canonical GitHub Release download URL for the `GrimForge-Pack` manifest JSON.
pub const GRIMFORGE_PACK_MANIFEST_URL: &str = "https://github.com/dannypratama/grimforge/releases/download/bot-pack-latest/pack-manifest.json";

/// Canonical GitHub Release download URL for the `GrimForge-Pack` archive.
pub const GRIMFORGE_PACK_ZIP_URL: &str = "https://github.com/dannypratama/grimforge/releases/download/bot-pack-latest/GrimForge-Pack.zip";

/// Remote or locally installed `GrimForge-Pack` release manifest (`v0.13`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BotPackManifest {
    #[serde(default = "default_manifest_schema")]
    pub schema_version: u32,
    pub version: String,
    #[serde(default)]
    pub bot_count: usize,
    #[serde(default)]
    pub zip_bytes: u64,
    pub sha256: String,
    pub download_url: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub released_at: Option<String>,
    #[serde(default)]
    pub changelog: String,
}

const fn default_manifest_schema() -> u32 {
    1
}

/// Comparison result between the locally installed pack and the remote manifest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BotPackUpdateDecision {
    NotInstalled(Box<BotPackManifest>),
    UpToDate,
    UpdateAvailable {
        installed_version: String,
        latest: Box<BotPackManifest>,
    },
}

/// Parses and validates a `pack-manifest.json` string (zero I/O).
pub fn parse_bot_pack_manifest(raw_json: &str) -> Result<BotPackManifest, String> {
    let manifest: BotPackManifest =
        serde_json::from_str(raw_json).map_err(|e| format!("invalid pack manifest JSON: {e}"))?;
    if manifest.version.trim().is_empty() {
        return Err("pack manifest missing version".to_string());
    }
    let sha = manifest.sha256.trim();
    if sha.len() != 64 || !sha.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("pack manifest has invalid sha256 digest".to_string());
    }
    let url = manifest.download_url.trim();
    if !url.starts_with("https://") {
        return Err("pack manifest downloadUrl must use https://".to_string());
    }
    Ok(manifest)
}

/// Evaluates whether the managed `GrimForge-Pack` should be installed or updated.
#[must_use]
pub fn evaluate_bot_pack_update(
    installed: Option<&BotPackManifest>,
    remote: &BotPackManifest,
) -> BotPackUpdateDecision {
    let Some(local) = installed else {
        return BotPackUpdateDecision::NotInstalled(Box::new(remote.clone()));
    };
    if is_newer_semver(&remote.version, &local.version)
        || (remote.version.trim() == local.version.trim()
            && !remote.sha256.eq_ignore_ascii_case(&local.sha256))
    {
        BotPackUpdateDecision::UpdateAvailable {
            installed_version: local.version.clone(),
            latest: Box::new(remote.clone()),
        }
    } else {
        BotPackUpdateDecision::UpToDate
    }
}

/// Status filter for the Smart Bot Library UI.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BotPackStatusFilter {
    #[default]
    All,
    Valid,
    Warnings,
    Errors,
}

impl BotPackStatusFilter {
    pub const ALL: [Self; 4] = [Self::All, Self::Valid, Self::Warnings, Self::Errors];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::All => "All",
            Self::Valid => "Valid",
            Self::Warnings => "Warnings",
            Self::Errors => "Errors",
        }
    }
}

/// Search and filter parameters for the Smart Bot Library.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BotPackSearchFilter {
    pub query: String,
    pub category: Option<String>,
    pub status: BotPackStatusFilter,
}

/// Indexed metadata for a single `.gbot` file discovered in a bot pack or local folder.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BotPackEntry {
    pub rel_path: String,
    pub name: String,
    pub category: String,
    pub source_label: String,
    #[serde(default)]
    pub author: String,
    #[serde(default)]
    pub description: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub maps: Vec<String>,
    #[serde(default)]
    pub quest_ids: Vec<i64>,
    #[serde(default)]
    pub completion_quest_ids: Vec<i64>,
    #[serde(default)]
    pub drops: Vec<String>,
    #[serde(default)]
    pub is_story: bool,
    #[serde(default = "default_role_farm")]
    pub recommended_role: RoleKey,
    pub valid: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error_summary: Option<String>,
    #[serde(default)]
    pub warning_count: usize,
    #[serde(default)]
    pub normalized_count: usize,
    #[serde(default)]
    pub file_size: u64,
    #[serde(default)]
    pub modified_epoch_secs: u64,
}

const fn default_role_farm() -> RoleKey {
    RoleKey::Farm
}

impl BotPackEntry {
    /// Checks whether this entry matches the given [`BotPackSearchFilter`].
    #[must_use]
    pub fn matches_filter(&self, filter: &BotPackSearchFilter) -> bool {
        if let Some(cat) = &filter.category
            && !cat.trim().is_empty()
            && !self.category.eq_ignore_ascii_case(cat.trim())
        {
            return false;
        }

        match filter.status {
            BotPackStatusFilter::All => {}
            BotPackStatusFilter::Valid => {
                if !self.valid || self.warning_count > 0 {
                    return false;
                }
            }
            BotPackStatusFilter::Warnings => {
                if !self.valid || self.warning_count == 0 {
                    return false;
                }
            }
            BotPackStatusFilter::Errors => {
                if self.valid {
                    return false;
                }
            }
        }

        let q = filter.query.trim().to_ascii_lowercase();
        if q.is_empty() {
            return true;
        }

        self.name.to_ascii_lowercase().contains(&q)
            || self.rel_path.to_ascii_lowercase().contains(&q)
            || self.category.to_ascii_lowercase().contains(&q)
            || self.author.to_ascii_lowercase().contains(&q)
            || self.description.to_ascii_lowercase().contains(&q)
            || self
                .note
                .as_deref()
                .is_some_and(|n| n.to_ascii_lowercase().contains(&q))
            || self
                .tags
                .iter()
                .any(|t| t.to_ascii_lowercase().contains(&q))
            || self
                .maps
                .iter()
                .any(|m| m.to_ascii_lowercase().contains(&q))
            || self
                .drops
                .iter()
                .any(|d| d.to_ascii_lowercase().contains(&q))
            || self.quest_ids.iter().any(|id| id.to_string().contains(&q))
            || self
                .completion_quest_ids
                .iter()
                .any(|id| id.to_string().contains(&q))
    }
}

/// Filters and returns matching references from `entries` preserving input order.
#[must_use]
pub fn filter_bot_pack_entries<'a>(
    entries: &'a [BotPackEntry],
    filter: &BotPackSearchFilter,
) -> Vec<&'a BotPackEntry> {
    entries
        .iter()
        .filter(|e| e.matches_filter(filter))
        .collect()
}

/// Returns sorted, deduplicated category labels present in `entries`.
#[must_use]
pub fn collect_bot_pack_categories(entries: &[BotPackEntry]) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut cats = Vec::new();
    for entry in entries {
        let key = entry.category.to_ascii_lowercase();
        if !entry.category.trim().is_empty() && seen.insert(key) {
            cats.push(entry.category.clone());
        }
    }
    cats.sort_by_key(|a| a.to_ascii_lowercase());
    cats
}

/// Extracts metadata and Validator 2.0 status from a raw `.gbot` JSON string.
///
/// Never panics on malformed JSON; marks `valid = false` and stores `error_summary`.
#[must_use]
pub fn extract_bot_pack_metadata(
    raw_json: &str,
    rel_path: &str,
    source_label: &str,
    file_size: u64,
    modified_epoch_secs: u64,
    csv_completion_qids: Option<&[i64]>,
) -> BotPackEntry {
    let norm_rel = rel_path.replace('\\', "/");
    let category = derive_category_from_rel_path(&norm_rel);
    let fallback_name = norm_rel
        .rsplit('/')
        .next()
        .unwrap_or(&norm_rel)
        .trim_end_matches(".gbot")
        .trim_end_matches(".json")
        .to_string();

    let mut value: Value = match serde_json::from_str(raw_json) {
        Ok(v) => v,
        Err(err) => {
            return BotPackEntry {
                rel_path: norm_rel,
                name: fallback_name,
                category,
                source_label: source_label.to_string(),
                author: String::new(),
                description: String::new(),
                note: None,
                tags: Vec::new(),
                maps: Vec::new(),
                quest_ids: Vec::new(),
                completion_quest_ids: csv_completion_qids.unwrap_or_default().to_vec(),
                drops: Vec::new(),
                is_story: false,
                recommended_role: RoleKey::Farm,
                valid: false,
                error_summary: Some(format!("JSON parse error: {err}")),
                warning_count: 0,
                normalized_count: 0,
                file_size,
                modified_epoch_secs,
            };
        }
    };

    let name = value
        .get("Name")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .unwrap_or(fallback_name);
    let author = value
        .get("Author")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();
    let description = value
        .get("Description")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();
    let note = extract_note_from_description(&description);

    let tags: Vec<String> = value
        .get("tags")
        .or_else(|| value.get("Tags"))
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default();

    let drops = extract_drops(&value);
    let (maps, mut quest_ids, label_last_qid) = extract_command_index_fields(&value);
    if let Some(q_arr) = value
        .get("Quests")
        .and_then(|q| q.get("$values"))
        .and_then(Value::as_array)
    {
        for q in q_arr {
            if let Some(qid) = q.get("QuestID").and_then(Value::as_i64)
                && qid > 0
                && !quest_ids.contains(&qid)
            {
                quest_ids.push(qid);
            }
        }
    }
    quest_ids.sort_unstable();

    let embedded_completion: Vec<i64> = value
        .get("completion_quest_ids")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(Value::as_i64)
                .filter(|&id| id > 0)
                .collect()
        })
        .unwrap_or_default();

    let completion_quest_ids = if let Some(csv_ids) = csv_completion_qids
        && !csv_ids.is_empty()
    {
        csv_ids.to_vec()
    } else if !embedded_completion.is_empty() {
        embedded_completion
    } else if let Some(last_qid) = label_last_qid {
        vec![last_qid]
    } else {
        Vec::new()
    };

    let category_hint = classify_bot_story(&value, None);
    let is_story = category_hint == BotCategory::Story;
    let recommended_role = infer_recommended_role(is_story, &name, &description, &tags);

    let pre = validate_gbot(&value);
    let (valid, error_summary, warning_count, normalized_count) = if !pre.valid {
        (false, Some(pre.errors.join(" ")), pre.warnings.len(), 0)
    } else {
        let norm = normalize_gbot_for_engine(&mut value);
        let post = validate_gbot(&value);
        let mut warn_count = post.warnings.len();
        for w in &norm.warnings {
            if !post.warnings.contains(w) {
                warn_count += 1;
            }
        }
        (
            post.valid,
            (!post.valid).then(|| post.errors.join(" ")),
            warn_count,
            norm.normalized_count,
        )
    };

    BotPackEntry {
        rel_path: norm_rel,
        name,
        category,
        source_label: source_label.to_string(),
        author,
        description,
        note,
        tags,
        maps,
        quest_ids,
        completion_quest_ids,
        drops,
        is_story,
        recommended_role,
        valid,
        error_summary,
        warning_count,
        normalized_count,
        file_size,
        modified_epoch_secs,
    }
}

/// Parses an optional `conversion_report.csv` into a map of lowercase relative path/filename
/// to extracted `completion_quest_ids`.
#[must_use]
pub fn parse_conversion_report_csv(csv_text: &str) -> HashMap<String, Vec<i64>> {
    let mut out = HashMap::new();
    let mut lines = csv_text.lines().filter(|l| !l.trim().is_empty());
    let Some(header_line) = lines.next() else {
        return out;
    };
    let headers: Vec<String> = split_csv_line(header_line)
        .into_iter()
        .map(|h| h.trim().to_ascii_lowercase())
        .collect();

    let path_col = headers.iter().position(|h| {
        matches!(
            h.as_str(),
            "output" | "output_path" | "gbot" | "gbot_path" | "file" | "path" | "rel_path"
        )
    });
    let qid_col = headers.iter().position(|h| {
        matches!(
            h.as_str(),
            "completion_quest_ids" | "completion_qids" | "completion_quest_id"
        )
    });

    let (Some(p_idx), Some(q_idx)) = (path_col, qid_col) else {
        return out;
    };

    for line in lines {
        let cols = split_csv_line(line);
        let Some(raw_path) = cols.get(p_idx) else {
            continue;
        };
        let Some(raw_qids) = cols.get(q_idx) else {
            continue;
        };
        let qids: Vec<i64> = raw_qids
            .split(|c: char| !c.is_ascii_digit())
            .filter_map(|tok| tok.parse::<i64>().ok())
            .filter(|&id| id > 0)
            .collect();
        if qids.is_empty() {
            continue;
        }
        let norm_path = raw_path.trim().replace('\\', "/").to_ascii_lowercase();
        if !norm_path.is_empty() {
            if let Some(fname) = norm_path.rsplit('/').next() {
                out.entry(fname.to_string()).or_insert_with(|| qids.clone());
            }
            out.insert(norm_path, qids);
        }
    }

    out
}

fn split_csv_line(line: &str) -> Vec<String> {
    let mut fields = Vec::new();
    let mut cur = String::new();
    let mut in_quotes = false;
    let mut chars = line.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '"' => {
                if in_quotes && chars.peek() == Some(&'"') {
                    cur.push('"');
                    let _ = chars.next();
                } else {
                    in_quotes = !in_quotes;
                }
            }
            ',' if !in_quotes => {
                fields.push(std::mem::take(&mut cur));
            }
            _ => cur.push(ch),
        }
    }
    fields.push(cur);
    fields
}

fn derive_category_from_rel_path(rel_path: &str) -> String {
    let mut parts = rel_path.split('/').filter(|s| !s.is_empty());
    let first = parts.next();
    let second = parts.next();
    if second.is_some()
        && let Some(dir) = first
    {
        dir.to_string()
    } else {
        "Root".to_string()
    }
}

fn extract_note_from_description(desc: &str) -> Option<String> {
    let lower = desc.to_ascii_lowercase();
    let idx = lower.find("note:")?;
    let tail = desc[idx + 5..].trim();
    let line = tail.lines().next().unwrap_or("").trim();
    (!line.is_empty()).then(|| line.to_string())
}

fn extract_drops(value: &Value) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    if let Some(arr) = value
        .get("Drops")
        .and_then(|d| d.get("$values"))
        .and_then(Value::as_array)
    {
        for item in arr {
            if let Some(s) = item.as_str() {
                let trimmed = s.trim();
                if !trimmed.is_empty() && seen.insert(trimmed.to_ascii_lowercase()) {
                    out.push(trimmed.to_string());
                }
            }
        }
    }
    out
}

fn extract_command_index_fields(value: &Value) -> (Vec<String>, Vec<i64>, Option<i64>) {
    let mut maps_seen = HashSet::new();
    let mut maps = Vec::new();
    let mut quest_ids = Vec::new();
    let mut last_segment_qid: Option<i64> = None;

    let Some(cmds) = value
        .get("Commands")
        .and_then(|c| c.get("$values"))
        .and_then(Value::as_array)
    else {
        return (maps, quest_ids, None);
    };

    for cmd in cmds {
        let Some(obj) = cmd.as_object() else {
            continue;
        };
        let Some(full_type) = obj.get("$type").and_then(Value::as_str) else {
            continue;
        };
        let short = full_type
            .split(',')
            .next()
            .unwrap_or("")
            .rsplit('.')
            .next()
            .unwrap_or(full_type);

        match short {
            "CmdJoin" | "CmdShortHunt" | "CmdQuestHunt" => {
                if let Some(map_raw) = obj.get("Map").and_then(Value::as_str) {
                    let clean = map_raw.split('-').next().unwrap_or(map_raw).trim();
                    if !clean.is_empty()
                        && !clean.contains('[')
                        && maps_seen.insert(clean.to_ascii_lowercase())
                    {
                        maps.push(clean.to_ascii_lowercase());
                    }
                }
                if short == "CmdQuestHunt"
                    && let Some(qid) = obj
                        .get("QID")
                        .or_else(|| obj.get("QuestId"))
                        .and_then(Value::as_i64)
                    && qid > 0
                    && !quest_ids.contains(&qid)
                {
                    quest_ids.push(qid);
                }
            }
            "CmdAcceptQuest" | "CmdCompleteQuest" => {
                let qid = obj
                    .get("Quest")
                    .and_then(|q| q.get("QuestID"))
                    .and_then(Value::as_i64)
                    .or_else(|| obj.get("QuestID").and_then(Value::as_i64));
                if let Some(id) = qid
                    && id > 0
                    && !quest_ids.contains(&id)
                {
                    quest_ids.push(id);
                }
            }
            "CmdKillFor" => {
                if let Some(qid) = obj
                    .get("QuestId")
                    .or_else(|| obj.get("QuestID"))
                    .and_then(Value::as_i64)
                    && qid > 0
                    && !quest_ids.contains(&qid)
                {
                    quest_ids.push(qid);
                }
            }
            "CmdLabel" => {
                if let Some(lbl) = obj.get("Name").and_then(Value::as_str)
                    && let Some(qid) = parse_segment_label_qid(lbl)
                {
                    last_segment_qid = Some(qid);
                    if !quest_ids.contains(&qid) {
                        quest_ids.push(qid);
                    }
                }
            }
            _ => {}
        }
    }

    (maps, quest_ids, last_segment_qid)
}

/// Parses `Q<digits>_...` segment label patterns (e.g. `Q1234_0` -> `Some(1234)`).
fn parse_segment_label_qid(label: &str) -> Option<i64> {
    let rest = label
        .trim()
        .strip_prefix('Q')
        .or_else(|| label.trim().strip_prefix('q'))?;
    let (digits, _) = rest.split_once('_')?;
    if digits.is_empty() || !digits.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    digits.parse::<i64>().ok().filter(|&id| id > 0)
}

fn infer_recommended_role(
    _is_story: bool,
    name: &str,
    description: &str,
    tags: &[String],
) -> RoleKey {
    let hay = format!("{} {} {}", name, description, tags.join(" ")).to_ascii_lowercase();
    if hay.contains("ultra")
        || hay.contains("boss")
        || hay.contains("solo")
        || hay.contains("challenge")
    {
        RoleKey::Solo
    } else {
        RoleKey::Farm
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn extracts_metadata_note_segment_fallback_and_filters() {
        let gbot = json!({
            "$type": "Grimoire.Botting.Configuration, Grimoire",
            "Name": "Chaos Saga Helper",
            "Author": "Community",
            "Description": "Full saga runner. Note: Requires Rank 4 Good first.",
            "tags": ["story", "chaos"],
            "Commands": {
                "$type": "System.Collections.Generic.List`1[[Grimoire.Botting.IBotCommand, Grimoire]], mscorlib",
                "$values": [
                    { "$type": "Grimoire.Botting.Commands.Misc.CmdLabel, Grimoire", "Name": "Q100_1" },
                    { "$type": "Grimoire.Botting.Commands.Map.CmdJoin, Grimoire", "Map": "mobius-9999", "Cell": "Enter", "Pad": "Spawn" },
                    { "$type": "Grimoire.Botting.Commands.Misc.CmdLabel, Grimoire", "Name": "Q205_2" },
                    { "$type": "Grimoire.Botting.Commands.Combat.CmdKill, Grimoire", "Monster": "*" }
                ]
            },
            "Drops": {
                "$type": "System.Collections.Generic.List`1[[System.String, mscorlib]], mscorlib",
                "$values": ["Chaos Relic"]
            }
        });
        let raw = serde_json::to_string(&gbot).unwrap();
        let entry = extract_bot_pack_metadata(
            &raw,
            "01_Storylines/ChaosSaga.gbot",
            "Community",
            1024,
            1_700_000_000,
            None,
        );

        assert!(entry.valid);
        assert_eq!(entry.category, "01_Storylines");
        assert_eq!(entry.note.as_deref(), Some("Requires Rank 4 Good first."));
        assert_eq!(entry.maps, vec!["mobius"]);
        assert_eq!(entry.drops, vec!["Chaos Relic"]);
        assert_eq!(entry.completion_quest_ids, vec![205]);
        assert!(entry.is_story);
        assert_eq!(entry.recommended_role, RoleKey::Farm);

        let by_drop = filter_bot_pack_entries(
            std::slice::from_ref(&entry),
            &BotPackSearchFilter {
                query: "relic".to_string(),
                category: Some("01_Storylines".to_string()),
                status: BotPackStatusFilter::All,
            },
        );
        assert_eq!(by_drop.len(), 1);
    }

    #[test]
    fn parses_conversion_report_csv_and_handles_broken_json_without_panic() {
        let csv =
            "output_path,completion_quest_ids\n\"01_Storylines/ChaosSaga.gbot\",\"100,205\"\n";
        let map = parse_conversion_report_csv(csv);
        assert_eq!(
            map.get("01_storylines/chaossaga.gbot").map(Vec::as_slice),
            Some(&[100, 205][..])
        );

        let broken =
            extract_bot_pack_metadata("{ invalid json", "Broken/Bad.gbot", "Local", 12, 100, None);
        assert!(!broken.valid);
        assert!(broken.error_summary.is_some());
        assert_eq!(
            filter_bot_pack_entries(
                &[broken],
                &BotPackSearchFilter {
                    query: String::new(),
                    category: None,
                    status: BotPackStatusFilter::Errors,
                }
            )
            .len(),
            1
        );
    }

    #[test]
    fn parses_pack_manifest_and_evaluates_updates() {
        let valid_sha = "a".repeat(64);
        let raw = serde_json::json!({
            "schemaVersion": 1,
            "version": "1.0.0",
            "botCount": 1367,
            "zipBytes": 3_270_000,
            "sha256": valid_sha,
            "downloadUrl": GRIMFORGE_PACK_ZIP_URL,
            "releasedAt": "2026-12-31T00:00:00Z",
            "changelog": "Initial optimized pack"
        })
        .to_string();

        let manifest = parse_bot_pack_manifest(&raw).unwrap();
        assert_eq!(manifest.version, "1.0.0");
        assert_eq!(manifest.bot_count, 1367);
        assert!(matches!(
            evaluate_bot_pack_update(None, &manifest),
            BotPackUpdateDecision::NotInstalled(_)
        ));
        assert_eq!(
            evaluate_bot_pack_update(Some(&manifest), &manifest),
            BotPackUpdateDecision::UpToDate
        );

        let mut newer = manifest.clone();
        newer.version = "1.1.0".to_string();
        assert!(matches!(
            evaluate_bot_pack_update(Some(&manifest), &newer),
            BotPackUpdateDecision::UpdateAvailable { .. }
        ));

        let bad_sha = raw.replace(&"a".repeat(64), "not-a-sha");
        assert!(parse_bot_pack_manifest(&bad_sha).is_err());
    }
}
