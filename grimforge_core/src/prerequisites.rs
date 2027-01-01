//! Pure Tri-State Endgame Prerequisite Dependency Tree Resolver (`OSS-25`).
//!
//! Evaluates `data/prerequisites.json` against live account telemetry & preferences with
//! honest Tri-State semantics (`Satisfied`, `Missing`, `ManualCheck`) so unmapped AQW
//! storyline bitstrings never produce false red X errors.

use crate::catalog::{
    GameCatalog, PrerequisiteCategory, PrerequisiteCondition, PrerequisiteTarget,
};
use crate::types::{AccountPreferences, EquipmentSlot, NormalizedSnapshot};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

/// Honest three-state evaluation status for every prerequisite node.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TriState {
    Satisfied,
    Missing,
    ManualCheck,
}

impl TriState {
    #[must_use]
    pub const fn tag(self) -> &'static str {
        match self {
            Self::Satisfied => "[OK]",
            Self::Missing => "[X]",
            Self::ManualCheck => "[?]",
        }
    }
}

/// Evaluated node in a prerequisite tree ready for deterministic rendering.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EvaluatedPrereqNode {
    pub label: String,
    pub detail: String,
    pub status: TriState,
    pub manual_override: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub story_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub action_map: Option<String>,
    #[serde(default)]
    pub children: Vec<EvaluatedPrereqNode>,
}

/// Evaluated root target from `data/prerequisites.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EvaluatedPrereqTarget {
    pub id: String,
    pub name: String,
    pub category: PrerequisiteCategory,
    pub summary: String,
    pub action_map: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mission_id: Option<String>,
    pub status: TriState,
    pub already_completed: bool,
    pub ok_count: usize,
    pub missing_count: usize,
    pub manual_count: usize,
    pub nodes: Vec<EvaluatedPrereqNode>,
}

struct EvalContext<'a> {
    target_map: HashMap<&'a str, &'a PrerequisiteTarget>,
    owned_items_lower: HashSet<String>,
    owned_classes_lower: HashSet<String>,
    unlocked_forge_lower: HashSet<String>,
    completed_stories_lower: HashSet<String>,
    factions_lower: HashMap<String, u8>,
    reference_level: u16,
    is_legion_member: bool,
}

/// Evaluates all endgame targets in `catalog.prerequisites` against the account snapshot.
#[must_use]
pub fn evaluate_prerequisite_tree(
    catalog: &GameCatalog,
    snapshot: &NormalizedSnapshot,
    preferences: &AccountPreferences,
    reference_level: u16,
    is_legion_member: bool,
) -> Vec<EvaluatedPrereqTarget> {
    let target_map: HashMap<&str, &PrerequisiteTarget> = catalog
        .prerequisites
        .targets
        .iter()
        .map(|t| (t.id.as_str(), t))
        .collect();

    let mut owned_items_lower = HashSet::new();
    let mut owned_classes_lower = HashSet::new();
    for item in &snapshot.items {
        let lower = item.name.trim().to_ascii_lowercase();
        if lower.is_empty() {
            continue;
        }
        owned_items_lower.insert(lower.clone());
        if item.slot == EquipmentSlot::Class || item.item_type.eq_ignore_ascii_case("Class") {
            owned_classes_lower.insert(lower);
        }
    }

    let mut unlocked_forge_lower: HashSet<String> = preferences
        .unlocked_forge
        .iter()
        .map(|s| s.trim().to_ascii_lowercase())
        .filter(|s| !s.is_empty())
        .collect();
    // Also detect Forge enhancements already marked via enhancement_overrides.
    for ov in preferences.enhancement_overrides.values() {
        for field in [ov.pattern.as_deref(), ov.special.as_deref()]
            .into_iter()
            .flatten()
        {
            let lower = field.trim().to_ascii_lowercase();
            if !lower.is_empty() {
                unlocked_forge_lower.insert(lower);
            }
        }
    }

    let completed_stories_lower: HashSet<String> = preferences
        .completed_stories
        .iter()
        .map(|s| s.trim().to_ascii_lowercase())
        .filter(|s| !s.is_empty())
        .collect();

    let mut factions_lower: HashMap<String, u8> = HashMap::new();
    for fac in &snapshot.factions {
        let key = fac.name.trim().to_ascii_lowercase();
        factions_lower
            .entry(key)
            .and_modify(|r| *r = (*r).max(fac.rank))
            .or_insert(fac.rank);
    }

    let ctx = EvalContext {
        target_map,
        owned_items_lower,
        owned_classes_lower,
        unlocked_forge_lower,
        completed_stories_lower,
        factions_lower,
        reference_level,
        is_legion_member,
    };

    catalog
        .prerequisites
        .targets
        .iter()
        .map(|target| eval_target(&ctx, target, &mut HashSet::new()))
        .collect()
}

/// Toggles a manual storyline completion override in `AccountPreferences.completed_stories`.
pub fn set_story_completed(prefs: &mut AccountPreferences, story_id: &str, completed: bool) {
    let trimmed = story_id.trim();
    if trimmed.is_empty() {
        return;
    }
    prefs
        .completed_stories
        .retain(|s| !s.eq_ignore_ascii_case(trimmed));
    if completed {
        prefs.completed_stories.push(trimmed.to_string());
        prefs.completed_stories.sort();
    }
}

fn eval_target<'a>(
    ctx: &EvalContext<'a>,
    target: &'a PrerequisiteTarget,
    visiting: &mut HashSet<&'a str>,
) -> EvaluatedPrereqTarget {
    let already_completed = target
        .completion_check
        .as_ref()
        .is_some_and(|check| eval_condition(ctx, check, visiting).status == TriState::Satisfied);

    let nodes: Vec<EvaluatedPrereqNode> = target
        .requirements
        .iter()
        .map(|cond| eval_condition(ctx, cond, visiting))
        .collect();

    let mut ok_count = 0usize;
    let mut missing_count = 0usize;
    let mut manual_count = 0usize;
    for node in &nodes {
        match node.status {
            TriState::Satisfied => ok_count += 1,
            TriState::Missing => missing_count += 1,
            TriState::ManualCheck => manual_count += 1,
        }
    }

    let status = if already_completed || (missing_count == 0 && manual_count == 0) {
        TriState::Satisfied
    } else if missing_count > 0 {
        TriState::Missing
    } else {
        TriState::ManualCheck
    };

    EvaluatedPrereqTarget {
        id: target.id.clone(),
        name: target.name.clone(),
        category: target.category,
        summary: target.summary.clone(),
        action_map: target.action_map.clone(),
        mission_id: target.mission_id.clone(),
        status,
        already_completed,
        ok_count,
        missing_count,
        manual_count,
        nodes,
    }
}

fn eval_condition<'a>(
    ctx: &EvalContext<'a>,
    cond: &'a PrerequisiteCondition,
    visiting: &mut HashSet<&'a str>,
) -> EvaluatedPrereqNode {
    match cond {
        PrerequisiteCondition::MinLevel { level } => {
            let ok = ctx.reference_level >= *level;
            EvaluatedPrereqNode {
                label: format!("Level {level}+"),
                detail: format!("Current Lv {}", ctx.reference_level),
                status: if ok {
                    TriState::Satisfied
                } else {
                    TriState::Missing
                },
                manual_override: false,
                story_id: None,
                action_map: None,
                children: Vec::new(),
            }
        }
        PrerequisiteCondition::RequiresLegion => EvaluatedPrereqNode {
            label: "Undead Legion Member".to_string(),
            detail: if ctx.is_legion_member {
                "Verified Legion membership".to_string()
            } else {
                "Join Legion via Fail to the King (1,200 AC -> sell armor for 1,080 AC)".to_string()
            },
            status: if ctx.is_legion_member {
                TriState::Satisfied
            } else {
                TriState::Missing
            },
            manual_override: false,
            story_id: None,
            action_map: Some("underworld".to_string()),
            children: Vec::new(),
        },
        PrerequisiteCondition::ClassOwned { name } => {
            let lower = name.trim().to_ascii_lowercase();
            let ok =
                ctx.owned_classes_lower.contains(&lower) || ctx.owned_items_lower.contains(&lower);
            EvaluatedPrereqNode {
                label: format!("Class: {name}"),
                detail: if ok {
                    "Owned (Inv/Bank)".to_string()
                } else {
                    "Not found in Inv/Bank".to_string()
                },
                status: if ok {
                    TriState::Satisfied
                } else {
                    TriState::Missing
                },
                manual_override: false,
                story_id: None,
                action_map: None,
                children: Vec::new(),
            }
        }
        PrerequisiteCondition::ItemOwned { name } => {
            let lower = name.trim().to_ascii_lowercase();
            let ok = ctx.owned_items_lower.contains(&lower);
            EvaluatedPrereqNode {
                label: format!("Item: {name}"),
                detail: if ok {
                    "Owned (Inv/Bank)".to_string()
                } else {
                    "Not found in Inv/Bank".to_string()
                },
                status: if ok {
                    TriState::Satisfied
                } else {
                    TriState::Missing
                },
                manual_override: false,
                story_id: None,
                action_map: None,
                children: Vec::new(),
            }
        }
        PrerequisiteCondition::ForgeUnlocked { name } => {
            let lower = name.trim().to_ascii_lowercase();
            let ok = ctx.unlocked_forge_lower.contains(&lower);
            EvaluatedPrereqNode {
                label: format!("Forge: {name}"),
                detail: if ok {
                    "Unlocked".to_string()
                } else {
                    "Not marked unlocked in Loadout -> Forge".to_string()
                },
                status: if ok {
                    TriState::Satisfied
                } else {
                    TriState::Missing
                },
                manual_override: false,
                story_id: None,
                action_map: Some("forge".to_string()),
                children: Vec::new(),
            }
        }
        PrerequisiteCondition::FactionRank { name, rank } => {
            let current = ctx
                .factions_lower
                .get(&name.trim().to_ascii_lowercase())
                .copied()
                .unwrap_or(0);
            let ok = current >= *rank;
            EvaluatedPrereqNode {
                label: format!("{name} Rep Rank {rank}"),
                detail: format!("Current Rank {current}/{rank}"),
                status: if ok {
                    TriState::Satisfied
                } else {
                    TriState::Missing
                },
                manual_override: false,
                story_id: None,
                action_map: None,
                children: Vec::new(),
            }
        }
        PrerequisiteCondition::Story { id, label, map } => {
            let manual_done = ctx
                .completed_stories_lower
                .contains(&id.trim().to_ascii_lowercase());
            EvaluatedPrereqNode {
                label: label.clone(),
                detail: if manual_done {
                    "Marked done manually".to_string()
                } else {
                    "Manual check (use Check Story Progress or tick once done)".to_string()
                },
                status: if manual_done {
                    TriState::Satisfied
                } else {
                    TriState::ManualCheck
                },
                manual_override: manual_done,
                story_id: Some(id.clone()),
                action_map: (!map.trim().is_empty()).then(|| map.clone()),
                children: Vec::new(),
            }
        }
        PrerequisiteCondition::TargetRef { target_id } => {
            if !visiting.insert(target_id.as_str()) {
                return EvaluatedPrereqNode {
                    label: format!("Prerequisite: {target_id}"),
                    detail: "Cycle guard".to_string(),
                    status: TriState::ManualCheck,
                    manual_override: false,
                    story_id: None,
                    action_map: None,
                    children: Vec::new(),
                };
            }
            let node = if let Some(sub) = ctx.target_map.get(target_id.as_str()) {
                let eval = eval_target(ctx, sub, visiting);
                let detail = if eval.already_completed {
                    "Completed".to_string()
                } else {
                    format!(
                        "{} OK, {} missing, {} manual",
                        eval.ok_count, eval.missing_count, eval.manual_count
                    )
                };
                EvaluatedPrereqNode {
                    label: sub.name.clone(),
                    detail,
                    status: eval.status,
                    manual_override: false,
                    story_id: None,
                    action_map: Some(sub.action_map.clone()),
                    children: eval.nodes,
                }
            } else {
                EvaluatedPrereqNode {
                    label: format!("Unknown Target: {target_id}"),
                    detail: "Missing catalog reference".to_string(),
                    status: TriState::ManualCheck,
                    manual_override: false,
                    story_id: None,
                    action_map: None,
                    children: Vec::new(),
                }
            };
            visiting.remove(target_id.as_str());
            node
        }
        PrerequisiteCondition::AllOf { label, children } => {
            let eval_children: Vec<EvaluatedPrereqNode> = children
                .iter()
                .map(|c| eval_condition(ctx, c, visiting))
                .collect();
            let status = if eval_children.iter().any(|c| c.status == TriState::Missing) {
                TriState::Missing
            } else if eval_children
                .iter()
                .any(|c| c.status == TriState::ManualCheck)
            {
                TriState::ManualCheck
            } else {
                TriState::Satisfied
            };
            let ok = eval_children
                .iter()
                .filter(|c| c.status == TriState::Satisfied)
                .count();
            EvaluatedPrereqNode {
                label: label.clone(),
                detail: format!("All required ({ok}/{})", eval_children.len()),
                status,
                manual_override: false,
                story_id: None,
                action_map: None,
                children: eval_children,
            }
        }
        PrerequisiteCondition::AnyOf { label, children } => {
            let eval_children: Vec<EvaluatedPrereqNode> = children
                .iter()
                .map(|c| eval_condition(ctx, c, visiting))
                .collect();
            let status = if eval_children
                .iter()
                .any(|c| c.status == TriState::Satisfied)
            {
                TriState::Satisfied
            } else if eval_children
                .iter()
                .any(|c| c.status == TriState::ManualCheck)
            {
                TriState::ManualCheck
            } else {
                TriState::Missing
            };
            let ok = eval_children
                .iter()
                .filter(|c| c.status == TriState::Satisfied)
                .count();
            EvaluatedPrereqNode {
                label: label.clone(),
                detail: if ok > 0 {
                    format!("Any 1 met ({ok}/{})", eval_children.len())
                } else {
                    format!("Need any 1 of {}", eval_children.len())
                },
                status,
                manual_override: false,
                story_id: None,
                action_map: None,
                children: eval_children,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::embedded_catalog;
    use crate::types::{BoostMap, ItemLocation, NormalizedFaction, NormalizedItem};

    fn make_item(name: &str, slot: EquipmentSlot, item_type: &str) -> NormalizedItem {
        NormalizedItem {
            item_id: 1,
            char_item_id: None,
            name: name.to_string(),
            slot,
            item_type: item_type.to_string(),
            location: ItemLocation::Inventory,
            is_ac: true,
            is_member_only: false,
            is_equipped: false,
            quantity: 1,
            max_stack: 1,
            class_points: None,
            class_rank: None,
            enhanceable: false,
            enh_id: None,
            enh_level: None,
            enh_pattern_id: None,
            proc_id: None,
            boosts: BoostMap::new(),
            raw_meta: None,
        }
    }

    fn base_snapshot() -> NormalizedSnapshot {
        NormalizedSnapshot {
            schema_version: 1,
            username: "hero".to_string(),
            captured_at: "2026-12-16T00:00:00Z".to_string(),
            level: Some(100),
            gold: Some(10_000_000),
            acs: Some(2_000),
            is_member: Some(false),
            created_at: None,
            char_page_badges: Vec::new(),
            char_page_badge_details: Vec::new(),
            missing_sources: Vec::new(),
            items: vec![
                make_item("archpaladin", EquipmentSlot::Class, "Class"),
                make_item("Exalted Apotheosis", EquipmentSlot::Weapon, "Sword"),
                make_item("Scroll of Enrage", EquipmentSlot::None, "Item"),
            ],
            factions: vec![NormalizedFaction {
                faction_id: 46,
                name: "Blacksmithing".to_string(),
                rank: 10,
                rep: 302_500,
            }],
        }
    }

    #[test]
    fn evaluates_tri_state_any_of_all_of_and_manual_story_override() {
        let catalog = embedded_catalog().unwrap();
        let snap = base_snapshot();
        let mut prefs = AccountPreferences::for_username("hero");

        let tree = evaluate_prerequisite_tree(catalog, &snap, &prefs, 100, false);
        assert!(tree.len() >= 20);

        // +51% weapon uses `anyOf` completion check (Exalted Apotheosis satisfies it).
        let w51 = tree.iter().find(|t| t.id == "boost-51-weapon").unwrap();
        assert!(w51.already_completed);
        assert_eq!(w51.status, TriState::Satisfied);

        // Ultra Speaker has level 100 (OK), anyOf class ArchPaladin (OK), Scroll of Enrage (OK),
        // and story `shadows-of-war` (ManualCheck) -> overall ManualCheck, NOT Missing!
        let speaker = tree
            .iter()
            .find(|t| t.id == "ultra-speaker-unlock")
            .unwrap();
        assert_eq!(speaker.status, TriState::ManualCheck);
        assert_eq!(speaker.ok_count, 3);
        assert_eq!(speaker.missing_count, 0);
        assert_eq!(speaker.manual_count, 1);

        // Acheron uses `allOf` (Dark Box + Dark Key) -> Missing since neither is owned.
        let acheron = tree.iter().find(|t| t.id == "forge-acheron").unwrap();
        assert_eq!(acheron.status, TriState::Missing);

        // Checking off `shadows-of-war` manually promotes Ultra Speaker to Satisfied!
        set_story_completed(&mut prefs, "shadows-of-war", true);
        let tree2 = evaluate_prerequisite_tree(catalog, &snap, &prefs, 100, false);
        let speaker2 = tree2
            .iter()
            .find(|t| t.id == "ultra-speaker-unlock")
            .unwrap();
        assert_eq!(speaker2.status, TriState::Satisfied);
        assert!(
            speaker2
                .nodes
                .iter()
                .any(|n| n.story_id.as_deref() == Some("shadows-of-war") && n.manual_override)
        );
    }
}
