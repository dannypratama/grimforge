//! Multi-account synergy planner and Maid Remake follower configuration generator.

use crate::CoreError;
use crate::catalog::{GameCatalog, UltraBossSlot};
use crate::types::{CombatRole, EquipmentSlot, NormalizedItem, NormalizedSnapshot};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

const ULTRA_QUARTET: [&str; 4] = [
    "Lord of Order",
    "ArchPaladin",
    "StoneCrusher",
    "Legion Revenant",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PartyRole {
    LeaderDps,
    FollowerSupport,
    FollowerDps,
}

impl PartyRole {
    const fn as_str(self) -> &'static str {
        match self {
            Self::LeaderDps => "leader_dps",
            Self::FollowerSupport => "follower_support",
            Self::FollowerDps => "follower_dps",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PartyAssignment {
    pub username: String,
    pub level: u16,
    pub party_role: PartyRole,
    pub assigned_class: Option<String>,
    pub owned_support_classes: Vec<String>,
    pub owned_dps_classes: Vec<String>,
    pub blacksmithing_rank: Option<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[allow(non_snake_case)]
pub struct MaidRemakeConfig {
    pub Target: String,
    pub SkillList: String,
    pub SafeSkillList: String,
    pub RelogDelay: u32,
    pub SkillDelay: u32,
    pub SafeSkillHP: u8,
    pub AntiCounter: bool,
    pub CopyWalk: bool,
    pub WaitSkill: bool,
    pub StopFailedGoto: bool,
    pub StopFailedGotoLimit: u8,
    pub SafeSkill: bool,
    pub PartyCmd: bool,
    pub ClassPreset: String,
    pub UseSmartCombat: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FollowerMaidOutput {
    pub username: String,
    pub assigned_class: Option<String>,
    pub file_name: String,
    pub config: MaidRemakeConfig,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProgressionSplitRecommendation {
    pub username: String,
    pub target_class: String,
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UltraQuartetCoverage {
    pub covered: Vec<String>,
    pub missing_team_wide: Vec<String>,
    pub split_recommendations: Vec<ProgressionSplitRecommendation>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SynergyPlan {
    pub schema_version: u32,
    pub generated_at: String,
    pub leader: String,
    pub assignments: Vec<PartyAssignment>,
    pub ultra_quartet: UltraQuartetCoverage,
    pub maid_configs: Vec<FollowerMaidOutput>,
}

fn infer_level(snapshot: &NormalizedSnapshot) -> u16 {
    if let Some(level) = snapshot.level
        && level > 0
    {
        return level;
    }
    snapshot
        .items
        .iter()
        .filter(|i| i.enhanceable)
        .filter_map(|i| i.enh_level)
        .max()
        .unwrap_or(1)
        .max(1)
}

fn owned_classes_map(
    snapshot: &NormalizedSnapshot,
) -> (HashMap<String, &NormalizedItem>, Option<String>) {
    let is_member = snapshot.is_member.unwrap_or(false);
    let mut map = HashMap::new();
    let mut first: Option<String> = None;
    for item in &snapshot.items {
        if item.slot == EquipmentSlot::Class && (!item.is_member_only || is_member) {
            if first.is_none() {
                first = Some(item.name.clone());
            }
            map.insert(item.name.to_ascii_lowercase(), item);
        }
    }
    (map, first)
}

fn best_owned_class(
    owned: &HashMap<String, &NormalizedItem>,
    catalog: &GameCatalog,
    role: CombatRole,
    role_key: &str,
    exclude_lower: &HashSet<String>,
) -> (Option<String>, f64) {
    let mut best_ready: Option<(String, f64)> = None;
    let mut best_fallback: Option<(String, f64)> = None;

    for cls in &catalog.classes.classes {
        if !cls.roles.contains(&role) {
            continue;
        }
        let lower = cls.name.to_ascii_lowercase();
        if exclude_lower.contains(&lower) {
            continue;
        }
        let Some(&matched) = owned.get(&lower) else {
            continue;
        };
        let score = cls.role_priority.get(role_key).copied().unwrap_or(0.0);
        let ready = matched.class_rank == Some(10);
        if ready {
            if best_ready.as_ref().is_none_or(|(_, s)| score > *s) {
                best_ready = Some((matched.name.clone(), score));
            }
        } else if best_fallback.as_ref().is_none_or(|(_, s)| score > *s) {
            best_fallback = Some((matched.name.clone(), score));
        }
    }

    match best_ready.or(best_fallback) {
        Some((name, score)) => (Some(name), score),
        None => (None, -1.0),
    }
}

fn skill_list_for_class(class_name: Option<&str>, catalog: &GameCatalog) -> String {
    let Some(name) = class_name else {
        return "1,2,3,4".to_string();
    };
    let Some(entry) = catalog
        .classes
        .classes
        .iter()
        .find(|c| c.name.eq_ignore_ascii_case(name))
    else {
        return "1,2,3,4".to_string();
    };
    if entry.skill_rotation.is_empty() {
        return "1,2,3,4".to_string();
    }
    entry
        .skill_rotation
        .iter()
        .map(|s| s.index.as_str())
        .collect::<Vec<_>>()
        .join(",")
}

fn safe_skill_list_for_class(class_name: Option<&str>, catalog: &GameCatalog) -> String {
    let Some(name) = class_name else {
        return "2,3".to_string();
    };
    let Some(entry) = catalog
        .classes
        .classes
        .iter()
        .find(|c| c.name.eq_ignore_ascii_case(name))
    else {
        return "2,3".to_string();
    };
    let safe_indices: Vec<&str> = entry
        .skill_rotation
        .iter()
        .filter(|s| s.safe_value.is_some() || s.skill_type == Some(1))
        .map(|s| s.index.as_str())
        .collect();
    if safe_indices.is_empty() {
        "2,3".to_string()
    } else {
        safe_indices.join(",")
    }
}

fn slugify_token(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    let mut prev_sep = false;
    for ch in name.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch);
            prev_sep = false;
        } else if !prev_sep {
            out.push('_');
            prev_sep = true;
        }
    }
    let trimmed = out.trim_matches('_');
    if trimmed.is_empty() {
        "unknown".to_string()
    } else {
        trimmed.to_string()
    }
}

/// Plans complementary leader/follower party roles, Ultra Quartet progression splits,
/// and Maid Remake follower configs for 2+ accounts using the current UTC timestamp.
pub fn plan_synergy(
    accounts: &[NormalizedSnapshot],
    catalog: &GameCatalog,
) -> Result<SynergyPlan, CoreError> {
    plan_synergy_at(accounts, catalog, &Utc::now().to_rfc3339())
}

/// Deterministic variant of [`plan_synergy`] accepting an explicit `generated_at` timestamp.
pub fn plan_synergy_at(
    accounts: &[NormalizedSnapshot],
    catalog: &GameCatalog,
    generated_at: &str,
) -> Result<SynergyPlan, CoreError> {
    if accounts.len() < 2 {
        return Err(CoreError::InsufficientSynergyAccounts(accounts.len()));
    }

    struct AccountSummary<'a> {
        snapshot: &'a NormalizedSnapshot,
        owned: HashMap<String, &'a NormalizedItem>,
        first_owned: Option<String>,
        level: u16,
        leader_score: f64,
        owned_support_classes: Vec<String>,
        owned_dps_classes: Vec<String>,
        blacksmithing: Option<u8>,
    }

    let empty_exclude = HashSet::new();
    let summaries: Vec<AccountSummary<'_>> = accounts
        .iter()
        .map(|snapshot| {
            let (owned, first_owned) = owned_classes_map(snapshot);
            let level = infer_level(snapshot);
            let (_, best_solo_score) =
                best_owned_class(&owned, catalog, CombatRole::Solo, "solo", &empty_exclude);
            let owned_support_classes = catalog
                .classes
                .classes
                .iter()
                .filter(|c| c.roles.contains(&CombatRole::Support))
                .filter_map(|c| {
                    owned
                        .get(&c.name.to_ascii_lowercase())
                        .map(|i| i.name.clone())
                })
                .collect();
            let owned_dps_classes = catalog
                .classes
                .classes
                .iter()
                .filter(|c| c.roles.contains(&CombatRole::Solo))
                .filter_map(|c| {
                    owned
                        .get(&c.name.to_ascii_lowercase())
                        .map(|i| i.name.clone())
                })
                .collect();
            let blacksmithing = snapshot
                .factions
                .iter()
                .find(|f| f.name.eq_ignore_ascii_case("blacksmithing"))
                .map(|f| f.rank);

            AccountSummary {
                snapshot,
                owned,
                first_owned,
                level,
                leader_score: f64::from(level) * 2.0 + best_solo_score,
                owned_support_classes,
                owned_dps_classes,
                blacksmithing,
            }
        })
        .collect();

    let mut ordered_indices: Vec<usize> = (0..summaries.len()).collect();
    ordered_indices.sort_by(|&a, &b| {
        summaries[b]
            .leader_score
            .total_cmp(&summaries[a].leader_score)
            .then_with(|| {
                summaries[a]
                    .snapshot
                    .username
                    .cmp(&summaries[b].snapshot.username)
            })
    });

    let leader_entry = &summaries[ordered_indices[0]];
    let mut used_classes_lower: HashSet<String> = HashSet::new();

    let leader_best = best_owned_class(
        &leader_entry.owned,
        catalog,
        CombatRole::Solo,
        "solo",
        &used_classes_lower,
    )
    .0
    .or_else(|| {
        best_owned_class(
            &leader_entry.owned,
            catalog,
            CombatRole::Farm,
            "farm",
            &used_classes_lower,
        )
        .0
    })
    .or_else(|| leader_entry.first_owned.clone());

    if let Some(cls) = &leader_best {
        used_classes_lower.insert(cls.to_ascii_lowercase());
    }

    let mut assignments = vec![PartyAssignment {
        username: leader_entry.snapshot.username.clone(),
        level: leader_entry.level,
        party_role: PartyRole::LeaderDps,
        assigned_class: leader_best,
        owned_support_classes: leader_entry.owned_support_classes.clone(),
        owned_dps_classes: leader_entry.owned_dps_classes.clone(),
        blacksmithing_rank: leader_entry.blacksmithing,
    }];

    let mut maid_configs = Vec::with_capacity(ordered_indices.len() - 1);

    for &idx in &ordered_indices[1..] {
        let follower = &summaries[idx];
        let mut party_role = PartyRole::FollowerSupport;
        let mut assigned_class = best_owned_class(
            &follower.owned,
            catalog,
            CombatRole::Support,
            "support",
            &used_classes_lower,
        )
        .0;

        if assigned_class.is_none() {
            let any_support = best_owned_class(
                &follower.owned,
                catalog,
                CombatRole::Support,
                "support",
                &empty_exclude,
            )
            .0;
            if any_support.is_some() {
                assigned_class = any_support;
            } else {
                party_role = PartyRole::FollowerDps;
                assigned_class = best_owned_class(
                    &follower.owned,
                    catalog,
                    CombatRole::Solo,
                    "solo",
                    &used_classes_lower,
                )
                .0
                .or_else(|| {
                    best_owned_class(
                        &follower.owned,
                        catalog,
                        CombatRole::Farm,
                        "farm",
                        &empty_exclude,
                    )
                    .0
                })
                .or_else(|| follower.first_owned.clone());
            }
        }

        if let Some(cls) = &assigned_class {
            used_classes_lower.insert(cls.to_ascii_lowercase());
        }

        let slug_user = slugify_token(&follower.snapshot.username);
        let slug_class = slugify_token(assigned_class.as_deref().unwrap_or("flex"));
        let skill_list = skill_list_for_class(assigned_class.as_deref(), catalog);
        let safe_skill_list = safe_skill_list_for_class(assigned_class.as_deref(), catalog);

        assignments.push(PartyAssignment {
            username: follower.snapshot.username.clone(),
            level: follower.level,
            party_role,
            assigned_class: assigned_class.clone(),
            owned_support_classes: follower.owned_support_classes.clone(),
            owned_dps_classes: follower.owned_dps_classes.clone(),
            blacksmithing_rank: follower.blacksmithing,
        });

        maid_configs.push(FollowerMaidOutput {
            username: follower.snapshot.username.clone(),
            assigned_class,
            file_name: format!("maid_{slug_user}_{slug_class}.json"),
            config: MaidRemakeConfig {
                Target: leader_entry.snapshot.username.clone(),
                SkillList: skill_list,
                SafeSkillList: safe_skill_list,
                RelogDelay: 5000,
                SkillDelay: 150,
                SafeSkillHP: 60,
                AntiCounter: true,
                CopyWalk: true,
                WaitSkill: false,
                StopFailedGoto: false,
                StopFailedGotoLimit: 5,
                SafeSkill: false,
                PartyCmd: true,
                ClassPreset: "None".to_string(),
                UseSmartCombat: false,
            },
        });
    }

    let mut covered = Vec::new();
    let mut missing_team_wide = Vec::new();
    let mut split_recommendations = Vec::new();
    let mut assigned_counts: Vec<usize> = vec![0; summaries.len()];
    // Order from lowest-ranked follower up to leader so support grinds spread evenly.
    let split_order: Vec<usize> = ordered_indices.iter().rev().copied().collect();

    for quartet_class in ULTRA_QUARTET {
        let lower = quartet_class.to_ascii_lowercase();
        let has_owner = summaries.iter().any(|s| s.owned.contains_key(&lower));
        if has_owner {
            covered.push(quartet_class.to_string());
        } else {
            missing_team_wide.push(quartet_class.to_string());
            let mut chosen_idx = split_order
                .iter()
                .copied()
                .min_by_key(|&idx| assigned_counts[idx])
                .unwrap_or(0);
            let mut reason = "Fastest team role complementarity split";

            if quartet_class == "Legion Revenant" {
                if let Some((idx, _)) = summaries
                    .iter()
                    .enumerate()
                    .find(|(_, s)| s.owned.contains_key("infinite legion dark caster"))
                {
                    chosen_idx = idx;
                    reason = "Already owns Infinite Legion Dark Caster prerequisite";
                }
            } else if quartet_class == "Lord of Order" {
                reason = "Quick 10-day daily chain unlocks top Ultra support for the entire party";
            }

            assigned_counts[chosen_idx] += 1;
            let candidate = &summaries[chosen_idx];
            split_recommendations.push(ProgressionSplitRecommendation {
                username: candidate.snapshot.username.clone(),
                target_class: quartet_class.to_string(),
                reason: reason.to_string(),
            });
        }
    }

    Ok(SynergyPlan {
        schema_version: 1,
        generated_at: generated_at.to_string(),
        leader: leader_entry.snapshot.username.clone(),
        assignments,
        ultra_quartet: UltraQuartetCoverage {
            covered,
            missing_team_wide,
            split_recommendations,
        },
        maid_configs,
    })
}

/// Plans multi-account assignments prioritizing the exact 4 class slots of an active Ultra Boss
/// strategy variant (preferring Rank 10 owners, falling back to standard synergy otherwise).
pub fn plan_synergy_for_ultra_slots(
    snapshots: &[NormalizedSnapshot],
    catalog: &GameCatalog,
    target_slots: &[UltraBossSlot],
) -> Result<SynergyPlan, CoreError> {
    let mut plan = plan_synergy(snapshots, catalog)?;
    if target_slots.is_empty() || snapshots.len() < 2 {
        return Ok(plan);
    }

    // Build owned class lookup per username (lowercase class name -> (original name, is_rank_10)).
    let owned_by_user: HashMap<String, HashMap<String, (String, bool)>> = snapshots
        .iter()
        .map(|snap| {
            let is_member = snap.is_member.unwrap_or(false);
            let mut map = HashMap::new();
            for item in &snap.items {
                if item.slot == EquipmentSlot::Class && (!item.is_member_only || is_member) {
                    map.insert(
                        item.name.to_ascii_lowercase(),
                        (item.name.clone(), item.class_rank == Some(10)),
                    );
                }
            }
            (snap.username.clone(), map)
        })
        .collect();

    let mut used_accounts: HashSet<usize> = HashSet::new();
    let mut assigned_override: HashMap<usize, (String, bool)> = HashMap::new();

    // First pass: assign Rank 10 owners to exact target slots.
    // Second pass: assign any owner to remaining target slots.
    for require_r10 in [true, false] {
        for slot in target_slots {
            let target_l = slot.class_name.to_ascii_lowercase();
            if assigned_override
                .values()
                .any(|(cls, _)| cls.to_ascii_lowercase() == target_l)
            {
                continue;
            }
            let matched = plan.assignments.iter().enumerate().find(|(idx, a)| {
                if used_accounts.contains(idx) {
                    return false;
                }
                owned_by_user
                    .get(&a.username)
                    .and_then(|m| m.get(&target_l))
                    .is_some_and(|(_, is_r10)| !require_r10 || *is_r10)
            });
            if let Some((idx, a)) = matched
                && let Some((orig_name, _)) = owned_by_user
                    .get(&a.username)
                    .and_then(|m| m.get(&target_l))
            {
                used_accounts.insert(idx);
                assigned_override.insert(idx, (orig_name.clone(), slot.taunt));
            }
        }
    }

    for (idx, assignment) in plan.assignments.iter_mut().enumerate() {
        if let Some((cls_name, is_taunt)) = assigned_override.get(&idx) {
            assignment.assigned_class = Some(cls_name.clone());
            if let Some(maid) = plan
                .maid_configs
                .iter_mut()
                .find(|m| m.username == assignment.username)
            {
                maid.assigned_class = Some(cls_name.clone());
                let slug_user = slugify_token(&assignment.username);
                let slug_class = slugify_token(cls_name);
                maid.file_name = format!("maid_{slug_user}_{slug_class}.json");
                maid.config.SkillList = skill_list_for_class(Some(cls_name.as_str()), catalog);
                maid.config.SafeSkillList =
                    safe_skill_list_for_class(Some(cls_name.as_str()), catalog);
                if *is_taunt {
                    maid.config.AntiCounter = true;
                }
            }
        }
    }

    Ok(plan)
}

/// Renders a multi-account synergy plan to Markdown.
pub fn render_synergy_markdown(plan: &SynergyPlan) -> String {
    let mut lines = Vec::new();
    lines.push(format!(
        "# Multi-Account Synergy Plan ({} Accounts)",
        plan.assignments.len()
    ));
    lines.push(String::new());
    lines.push(format!(
        "> **Generated by GrimForge** | Leader: `{}` | Generated: `{}`",
        plan.leader, plan.generated_at
    ));
    lines.push(String::new());

    lines.push("## 1. Party Role Assignments (Multi-Tab / Maid Remake)".to_string());
    lines.push("| Account | Level | Role | Assigned Class | Blacksmithing |".to_string());
    lines.push("| :--- | :---: | :--- | :--- | :---: |".to_string());
    for a in &plan.assignments {
        let bs = match a.blacksmithing_rank {
            Some(r) => format!("R{r}/10"),
            None => "Pending".to_string(),
        };
        lines.push(format!(
            "| `{}` | `{}` | `{}` | **{}** | {bs} |",
            a.username,
            a.level,
            a.party_role.as_str(),
            a.assigned_class.as_deref().unwrap_or("Flex")
        ));
    }
    lines.push(String::new());

    lines.push("## 2. Ultra Quartet Team Coverage".to_string());
    let covered = if plan.ultra_quartet.covered.is_empty() {
        "None yet".to_string()
    } else {
        plan.ultra_quartet
            .covered
            .iter()
            .map(|c| format!("`{c}`"))
            .collect::<Vec<_>>()
            .join(", ")
    };
    lines.push(format!("- **Covered:** {covered}"));

    let missing = if plan.ultra_quartet.missing_team_wide.is_empty() {
        "None — full Ultra Quartet ready!".to_string()
    } else {
        plan.ultra_quartet
            .missing_team_wide
            .iter()
            .map(|c| format!("`{c}`"))
            .collect::<Vec<_>>()
            .join(", ")
    };
    lines.push(format!("- **Missing Team-Wide:** {missing}"));

    if !plan.ultra_quartet.split_recommendations.is_empty() {
        lines.push(String::new());
        lines.push("### Priority Progression Split".to_string());
        for rec in &plan.ultra_quartet.split_recommendations {
            lines.push(format!(
                "- **`{}` -> {}:** {}",
                rec.username, rec.target_class, rec.reason
            ));
        }
    }
    lines.push(String::new());

    lines.push("## 3. Maid Remake Follower Setup".to_string());
    lines.push(format!(
        "Load the generated Maid Remake JSON configs on each follower tab in Grimlite Ri (targeting leader `{}`, with `PartyCmd: true` so `.tp`, `.join`, `.acc`, and `.turnin` work automatically):",
        plan.leader
    ));
    for m in &plan.maid_configs {
        lines.push(format!(
            "- **`{}`** ({}) -> `{}` *(Skills: `{}`, Target: `{}`)*",
            m.username,
            m.assigned_class.as_deref().unwrap_or("Flex"),
            m.file_name,
            m.config.SkillList,
            m.config.Target
        ));
    }
    lines.push(String::new());

    lines.join("\n")
}
