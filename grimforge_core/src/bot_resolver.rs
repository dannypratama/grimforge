//! Pure Rust advisory `BotResolver` bridging Audit gaps & Prerequisite Tree nodes to
//! live indexed [`BotPackEntry`] items (v0.9 Phase 3).
//!
//! Zero hardcoded file paths and zero guessed QuestIDs.

use crate::bot_pack::BotPackEntry;
use crate::prerequisites::{EvaluatedPrereqTarget, TriState};
use serde::{Deserialize, Serialize};

const EMBEDDED_BOT_LINKS_JSON: &str = include_str!("../../data/bot-links.json");

/// Advisory mapping rule linking a prerequisite target/story ID to search hints.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BotLinkRule {
    pub target_id: String,
    pub label: String,
    #[serde(default)]
    pub keywords: Vec<String>,
    #[serde(default)]
    pub maps: Vec<String>,
    #[serde(default)]
    pub quest_ids: Vec<i64>,
    #[serde(default)]
    pub preferred_categories: Vec<String>,
}

/// Top-level `data/bot-links.json` catalog.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BotLinksCatalog {
    pub schema_version: u32,
    #[serde(default)]
    pub links: Vec<BotLinkRule>,
}

/// Loads the embedded `data/bot-links.json` catalog (falls back to empty if malformed).
#[must_use]
pub fn load_embedded_bot_links() -> BotLinksCatalog {
    serde_json::from_str(EMBEDDED_BOT_LINKS_JSON).unwrap_or_default()
}

/// Scored match between a query/rule and an indexed valid `.gbot`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedBotMatch<'a> {
    pub entry: &'a BotPackEntry,
    pub entry_index: usize,
    pub score: i32,
    pub reason: String,
}

/// Recommendation surfaced in the `Audit -> Overview` "Next Best Bot" card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NextBestBot<'a> {
    pub target_id: String,
    pub target_label: String,
    pub entry: &'a BotPackEntry,
    pub entry_index: usize,
    pub score: i32,
    pub reason: String,
}

/// Scores a single valid [`BotPackEntry`] against keywords, maps, and quest IDs.
///
/// Priority weights: `quest_ids` (+100) > `maps` (+35) > `drops` (+30) > `name/tags` (+20)
/// plus preferred category bonus (+10).
#[must_use]
pub fn score_bot_match(
    entry: &BotPackEntry,
    keywords: &[String],
    maps: &[String],
    quest_ids: &[i64],
    preferred_categories: &[String],
) -> (i32, String) {
    if !entry.valid {
        return (0, String::new());
    }

    let mut score = 0i32;
    let mut reasons = Vec::new();

    for &qid in quest_ids {
        if entry.quest_ids.contains(&qid) || entry.completion_quest_ids.contains(&qid) {
            score += 100;
            reasons.push(format!("Q{qid}"));
        }
    }

    for map in maps {
        let ml = map.trim().to_ascii_lowercase();
        if !ml.is_empty() && entry.maps.iter().any(|m| m.eq_ignore_ascii_case(&ml)) {
            score += 35;
            reasons.push(format!("/{ml}"));
        }
    }

    let name_l = entry.name.to_ascii_lowercase();
    let tags_l: Vec<String> = entry.tags.iter().map(|t| t.to_ascii_lowercase()).collect();
    let drops_l: Vec<String> = entry.drops.iter().map(|d| d.to_ascii_lowercase()).collect();

    for kw in keywords {
        let kl = kw.trim().to_ascii_lowercase();
        if kl.is_empty() {
            continue;
        }
        if drops_l.iter().any(|d| d.contains(&kl)) {
            score += 30;
            reasons.push(format!("drop:{kw}"));
        }
        if name_l.contains(&kl) || tags_l.iter().any(|t| t.contains(&kl)) {
            score += 20;
            reasons.push(kw.clone());
        }
    }

    if score > 0
        && preferred_categories
            .iter()
            .any(|c| c.eq_ignore_ascii_case(&entry.category))
    {
        score += 10;
    }

    (score, reasons.join(", "))
}

/// Finds the highest-scoring valid bot matching an arbitrary query.
#[must_use]
pub fn resolve_best_bot_for_query<'a>(
    entries: &'a [BotPackEntry],
    keywords: &[String],
    maps: &[String],
    quest_ids: &[i64],
    preferred_categories: &[String],
) -> Option<ResolvedBotMatch<'a>> {
    entries
        .iter()
        .enumerate()
        .filter_map(|(entry_index, entry)| {
            let (score, reason) =
                score_bot_match(entry, keywords, maps, quest_ids, preferred_categories);
            (score > 0).then_some(ResolvedBotMatch {
                entry,
                entry_index,
                score,
                reason,
            })
        })
        .max_by_key(|m| (m.score, -(m.entry.warning_count as i32)))
}

/// Finds the best valid bot for a specific prerequisite/story ID using `bot-links.json`
/// with a lightweight fallback to the target's label and map.
#[must_use]
pub fn resolve_bot_for_target<'a>(
    links: &BotLinksCatalog,
    target_id: &str,
    fallback_label: &str,
    fallback_map: Option<&str>,
    entries: &'a [BotPackEntry],
) -> Option<ResolvedBotMatch<'a>> {
    if let Some(rule) = links
        .links
        .iter()
        .find(|r| r.target_id.eq_ignore_ascii_case(target_id))
    {
        return resolve_best_bot_for_query(
            entries,
            &rule.keywords,
            &rule.maps,
            &rule.quest_ids,
            &rule.preferred_categories,
        );
    }

    let keywords = vec![fallback_label.to_string()];
    let maps = fallback_map
        .map(|m| vec![m.to_string()])
        .unwrap_or_default();
    resolve_best_bot_for_query(entries, &keywords, &maps, &[], &[])
}

/// Selects the single highest-priority incomplete prerequisite target (`Missing` or
/// `ManualCheck`) that has a valid matching bot in the user's library.
#[must_use]
pub fn resolve_next_best_bot<'a>(
    links: &BotLinksCatalog,
    evaluated_targets: &[EvaluatedPrereqTarget],
    entries: &'a [BotPackEntry],
) -> Option<NextBestBot<'a>> {
    if entries.is_empty() {
        return None;
    }

    // Prioritize Missing (proven incomplete) over ManualCheck (unverified story).
    for want_state in [TriState::Missing, TriState::ManualCheck] {
        for eval in evaluated_targets {
            if eval.already_completed || eval.status != want_state {
                continue;
            }
            let map_hint = (!eval.action_map.trim().is_empty()).then_some(eval.action_map.as_str());
            if let Some(m) = resolve_bot_for_target(links, &eval.id, &eval.name, map_hint, entries)
            {
                return Some(NextBestBot {
                    target_id: eval.id.clone(),
                    target_label: eval.name.clone(),
                    entry: m.entry,
                    entry_index: m.entry_index,
                    score: m.score,
                    reason: m.reason,
                });
            }
        }
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::loadout::RoleKey;

    fn sample_entry(
        name: &str,
        category: &str,
        maps: &[&str],
        qids: &[i64],
        valid: bool,
    ) -> BotPackEntry {
        BotPackEntry {
            rel_path: format!("{category}/{name}.gbot"),
            name: name.to_string(),
            category: category.to_string(),
            source_label: "GrimForge".to_string(),
            author: "Test".to_string(),
            description: String::new(),
            note: None,
            tags: Vec::new(),
            maps: maps.iter().map(|s| (*s).to_string()).collect(),
            quest_ids: qids.to_vec(),
            completion_quest_ids: Vec::new(),
            drops: Vec::new(),
            is_story: false,
            recommended_role: RoleKey::Farm,
            valid,
            error_summary: (!valid).then(|| "broken".to_string()),
            warning_count: 0,
            normalized_count: 0,
            file_size: 100,
            modified_epoch_secs: 1,
        }
    }

    #[test]
    fn prioritizes_quest_id_over_map_and_skips_invalid_bots() {
        let entries = vec![
            sample_entry("Broken LR", "02_Endgame", &["revenant"], &[6897], false),
            sample_entry("Map Only Revenant", "02_Endgame", &["revenant"], &[], true),
            sample_entry(
                "Exact Quest LR",
                "10_GrimForge_Originals",
                &["revenant"],
                &[6897],
                true,
            ),
        ];

        let m = resolve_best_bot_for_query(
            &entries,
            &["legion revenant".to_string()],
            &["revenant".to_string()],
            &[6897],
            &["10_GrimForge_Originals".to_string()],
        )
        .expect("should match valid entry");

        assert_eq!(m.entry.name, "Exact Quest LR");
        assert!(m.score > 100);
    }

    #[test]
    fn embedded_bot_links_parse_cleanly() {
        let cat = load_embedded_bot_links();
        assert_eq!(cat.schema_version, 1);
        assert!(!cat.links.is_empty());
    }
}
