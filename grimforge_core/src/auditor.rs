//! Account auditor, Book of Lore milestone detector, Account-Aware Secrets engine,
//! and Markdown audit report renderer.

use crate::catalog::{ClassTier, GameCatalog};
use crate::enhancements::{EnhancementPlan, EnhancementTier};
use crate::loadout::{GearSlot, LoadoutBundle, PresetKey};
use crate::telemetry::diff_snapshots;
use crate::types::{
    AccountPreferences, BoostCategory, CombatRole, EnhanceableSlot, EquipmentSlot, ItemLocation,
    NormalizedItem, NormalizedSnapshot, Priority, SnapshotDiff, TelemetrySource,
};
use chrono::{DateTime, Datelike, NaiveDate, NaiveDateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

pub struct AuditInput<'a> {
    pub snapshot: &'a NormalizedSnapshot,
    pub previous_snapshot: Option<&'a NormalizedSnapshot>,
    pub preferences: &'a AccountPreferences,
    pub catalog: &'a GameCatalog,
    pub loadouts: &'a LoadoutBundle,
    pub enhancements: &'a EnhancementPlan,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum YearsSource {
    #[serde(rename = "dCreated")]
    DCreated,
    #[serde(rename = "years_played_badge")]
    YearsPlayedBadge,
    #[serde(rename = "upholder_badge")]
    UpholderBadge,
    #[serde(rename = "milestone_item")]
    MilestoneItem,
    #[serde(rename = "unknown")]
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UnclaimedMilestone {
    pub years: u16,
    pub badge_name: String,
    pub rewards: Vec<String>,
    pub highlight: String,
    pub priority: Priority,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OwnedMetaClass {
    pub name: String,
    pub tier: ClassTier,
    pub roles: Vec<CombatRole>,
    pub rank: u8,
    pub enh_level: u16,
    pub location: ItemLocation,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MissingCoreClass {
    pub name: String,
    pub tier: ClassTier,
    pub roles: Vec<CombatRole>,
    pub prerequisites: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum TipAction {
    OpenShop { shop_id: u32, label: String },
    JoinMap { map: String, label: String },
    OpenMissionBuilder { mission_id: String, label: String },
    RunAutoEnhance { label: String },
    OpenBookOfLore { label: String },
}

impl TipAction {
    pub fn label(&self) -> &str {
        match self {
            Self::OpenShop { label, .. }
            | Self::JoinMap { label, .. }
            | Self::OpenMissionBuilder { label, .. }
            | Self::RunAutoEnhance { label }
            | Self::OpenBookOfLore { label } => label,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DynamicTip {
    pub id: String,
    pub title: String,
    pub category: String,
    pub priority: Priority,
    pub message: String,
    pub action: TipAction,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ApplicableSecret {
    pub id: String,
    pub title: String,
    pub category: String,
    pub priority: Priority,
    pub advice: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountCounts {
    pub inventory: usize,
    pub bank: usize,
    pub house: usize,
    pub classes: usize,
    pub factions: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IodaPickSummary {
    pub name: String,
    pub category: String,
    pub why: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IodaAdvice {
    pub anti_regret_rules: Vec<String>,
    pub filtered_picks: Vec<IodaPickSummary>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AuditReport {
    pub schema_version: u32,
    pub username: String,
    pub captured_at: String,
    pub reference_level: u16,
    pub level_estimated: bool,
    pub gold: Option<i64>,
    pub acs: Option<i64>,
    pub estimated_years_played: Option<u16>,
    pub years_source: YearsSource,
    #[serde(default)]
    pub is_legion_member: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub legion_evidence: Option<String>,
    pub missing_sources: Vec<TelemetrySource>,
    pub counts: AccountCounts,
    pub unclaimed_milestones: Vec<UnclaimedMilestone>,
    pub owned_meta_classes: Vec<OwnedMetaClass>,
    pub missing_core_classes: Vec<MissingCoreClass>,
    pub owned_utility_pets: Vec<String>,
    pub blacksmithing_rank: Option<u8>,
    pub enhancements: EnhancementPlan,
    pub loadouts: LoadoutBundle,
    #[serde(default)]
    pub dynamic_tips: Vec<DynamicTip>,
    pub applicable_secrets: Vec<ApplicableSecret>,
    pub ioda_advice: IodaAdvice,
    pub diff: Option<SnapshotDiff>,
}

fn normalize_spaces(raw: &str) -> String {
    raw.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn parse_years_played_badge(badge: &str) -> Option<u16> {
    let norm = normalize_spaces(badge).to_ascii_lowercase();
    let rest = norm
        .strip_suffix(" years played")
        .or_else(|| norm.strip_suffix(" year played"))?;
    let first = rest.split_whitespace().last()?;
    first.parse::<u16>().ok().filter(|&y| y > 0 && y <= 50)
}

fn parse_timestamp_utc(raw: &str) -> Option<DateTime<Utc>> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Ok(dt) = DateTime::parse_from_rfc3339(trimmed) {
        return Some(dt.with_timezone(&Utc));
    }
    if let Ok(dt) = DateTime::parse_from_rfc2822(trimmed) {
        return Some(dt.with_timezone(&Utc));
    }
    // Numeric Unix timestamp (seconds or milliseconds)
    if trimmed.chars().all(|c| c.is_ascii_digit())
        && let Ok(num) = trimmed.parse::<i64>()
    {
        if num > 1_000_000_000_000 {
            return DateTime::from_timestamp_millis(num);
        }
        if num > 1_000_000_000 {
            return DateTime::from_timestamp(num, 0);
        }
    }
    for fmt in [
        "%Y-%m-%dT%H:%M:%S%.f",
        "%Y-%m-%dT%H:%M:%S",
        "%Y-%m-%d %H:%M:%S",
        "%m/%d/%Y %I:%M:%S %p",
        "%m/%d/%Y %H:%M:%S",
        "%Y/%m/%d %H:%M:%S",
        "%b %d, %Y %I:%M:%S %p",
        "%B %d, %Y %I:%M:%S %p",
    ] {
        if let Ok(naive) = NaiveDateTime::parse_from_str(trimmed, fmt) {
            return Some(naive.and_utc());
        }
    }
    // ActionScript 3 Date.toString(): "Wed Jun 10 12:00:00 GMT+0000 2015"
    let parts: Vec<&str> = trimmed.split_whitespace().collect();
    if parts.len() == 6 && parts[4].starts_with("GMT") {
        let stripped = format!("{} {} {} {}", parts[1], parts[2], parts[5], parts[3]);
        if let Ok(naive) = NaiveDateTime::parse_from_str(&stripped, "%b %d %Y %H:%M:%S") {
            return Some(naive.and_utc());
        }
    }
    for fmt in [
        "%Y-%m-%d",
        "%m/%d/%Y",
        "%Y/%m/%d",
        "%b %d, %Y",
        "%B %d, %Y",
        "%d %b %Y",
    ] {
        if let Ok(date) = NaiveDate::parse_from_str(trimmed, fmt) {
            return date.and_hms_opt(0, 0, 0).map(|n| n.and_utc());
        }
    }
    None
}

fn estimate_years_played(
    snapshot: &NormalizedSnapshot,
    catalog: &GameCatalog,
    owned_item_names: &HashSet<String>,
) -> (Option<u16>, YearsSource) {
    let ref_dt = parse_timestamp_utc(&snapshot.captured_at).unwrap_or_else(Utc::now);
    let ref_year = u16::try_from(ref_dt.year().max(0)).unwrap_or(0);

    if let Some(created_str) = &snapshot.created_at
        && let Some(created_dt) = parse_timestamp_utc(created_str)
    {
        let diff_secs = (ref_dt.timestamp() - created_dt.timestamp()).max(0) as f64;
        let years = (diff_secs / (365.25 * 24.0 * 60.0 * 60.0)).floor() as u16;
        return (Some(years), YearsSource::DCreated);
    }

    // 2. Direct "<N> Years Played" achievement badge from CharPage
    let max_badge_years = snapshot
        .char_page_badges
        .iter()
        .filter_map(|b| parse_years_played_badge(b))
        .max();
    if let Some(years) = max_badge_years {
        return (Some(years), YearsSource::YearsPlayedBadge);
    }

    // 3. Upholder badge year inference (collapses double spaces like "18th  Upholder")
    let upholder_lookup: HashMap<String, u16> = catalog
        .milestones
        .upholder_badge_years
        .iter()
        .map(|(k, &v)| (normalize_spaces(k).to_ascii_lowercase(), v))
        .collect();
    let mut earliest_year: Option<u16> = None;
    for badge in &snapshot.char_page_badges {
        let key = normalize_spaces(badge).to_ascii_lowercase();
        if let Some(&matched) = upholder_lookup.get(&key) {
            earliest_year = Some(match earliest_year {
                Some(prev) => prev.min(matched),
                None => matched,
            });
        }
    }

    if let Some(earliest) = earliest_year {
        return (
            Some(ref_year.saturating_sub(earliest)),
            YearsSource::UpholderBadge,
        );
    }

    // 4. Owned Book of Lore milestone item lower-bound fallback (works even offline)
    let max_item_years = catalog
        .milestones
        .years_played
        .iter()
        .filter(|m| {
            m.check_any_item
                .iter()
                .any(|item| owned_item_names.contains(&item.to_ascii_lowercase()))
        })
        .map(|m| m.years)
        .max();
    if let Some(years) = max_item_years {
        return (Some(years), YearsSource::MilestoneItem);
    }

    (None, YearsSource::Unknown)
}

const LEGION_PROOF_ITEMS: &[&str] = &[
    "Undead Champion",
    "Legion Revenant",
    "Infinite Legion Dark Caster",
    "Legion DoomKnight",
    "Legion BladeMaster Assassin",
    "Shogun Paragon Pet",
    "Bright Paragon Pet",
    "Arcane Dark Caster",
    "Evolved Dark Caster",
    "Timeless Dark Caster",
    "SoulForge Hammer",
    "Legion Castle",
    "Exalted Soul Cleaver",
    "Exalted Harbinger",
    "Harbinger",
    "SwordMaster",
    "Dage's Desolation",
    "Caladbolg",
    "Altar of Caladbolg",
    "Legion Titan",
    "Paragon Fiend",
    "Exalted Legion Champion",
    "Undead Warrior",
];

fn detect_legion_membership(
    snapshot: &NormalizedSnapshot,
    preferences: &AccountPreferences,
) -> (bool, Option<String>) {
    if let Some(explicit) = preferences.legion_member_override {
        let reason = if explicit {
            Some("Confirmed by player".to_string())
        } else {
            None
        };
        return (explicit, reason);
    }

    for &marker in LEGION_PROOF_ITEMS {
        if snapshot
            .items
            .iter()
            .any(|i| i.name.eq_ignore_ascii_case(marker))
        {
            return (true, Some(marker.to_string()));
        }
    }

    if let Some(tokens) = snapshot
        .items
        .iter()
        .find(|i| i.name.eq_ignore_ascii_case("legion token") && i.quantity >= 250)
    {
        return (true, Some(format!("{} Legion Tokens", tokens.quantity)));
    }

    if let Some(badge) = snapshot.char_page_badges.iter().find(|b| {
        let lower = b.to_ascii_lowercase();
        lower.contains("undead legion") || lower.contains("fail to the king")
    }) {
        return (true, Some(format!("Badge: {badge}")));
    }

    (false, None)
}

/// Runs a complete progression audit across Book of Lore milestones, meta classes,
/// enhancements, boost loadouts, Account-Aware Secrets, and IoDA picks.
pub fn audit_account(input: &AuditInput<'_>) -> AuditReport {
    let snapshot = input.snapshot;
    let catalog = input.catalog;
    let loadouts = input.loadouts;
    let enhancements = input.enhancements;
    let preferences = input.preferences;

    let owned_item_names: HashSet<String> = snapshot
        .items
        .iter()
        .map(|i| i.name.to_ascii_lowercase())
        .collect();
    let (estimated_years_played, years_source) =
        estimate_years_played(snapshot, catalog, &owned_item_names);
    let (is_legion_member, legion_evidence) = detect_legion_membership(snapshot, preferences);

    let max_owned_dmg_all = snapshot
        .items
        .iter()
        .filter_map(|i| i.boosts.get(&BoostCategory::DmgAll).copied())
        .fold(1.0_f64, f64::max);

    let mut unclaimed_milestones = Vec::new();
    if let Some(years) = estimated_years_played {
        for m in &catalog.milestones.years_played {
            if m.years > years {
                continue;
            }
            let manually_claimed = preferences.claimed_milestones.contains(&m.years);
            let already_claimed = manually_claimed
                || m.check_any_item
                    .iter()
                    .any(|name| owned_item_names.contains(&name.to_ascii_lowercase()));
            if !already_claimed {
                unclaimed_milestones.push(UnclaimedMilestone {
                    years: m.years,
                    badge_name: m.badge_name.clone(),
                    rewards: m.rewards.clone(),
                    highlight: m.highlight.clone(),
                    priority: m.priority,
                });
            }
        }
    }

    let owned_class_by_lower: HashMap<String, &NormalizedItem> = snapshot
        .items
        .iter()
        .filter(|i| i.slot == EquipmentSlot::Class)
        .map(|i| (i.name.to_ascii_lowercase(), i))
        .collect();
    let mut owned_meta_classes = Vec::new();
    let mut missing_core_classes = Vec::new();

    for cls in &catalog.classes.classes {
        if let Some(&owned) = owned_class_by_lower.get(&cls.name.to_ascii_lowercase()) {
            owned_meta_classes.push(OwnedMetaClass {
                name: owned.name.clone(),
                tier: cls.tier,
                roles: cls.roles.clone(),
                rank: owned.class_rank.unwrap_or(1),
                enh_level: owned.enh_level.unwrap_or(0),
                location: owned.location,
            });
        } else if matches!(cls.tier, ClassTier::CoreSupport | ClassTier::Endgame) {
            missing_core_classes.push(MissingCoreClass {
                name: cls.name.clone(),
                tier: cls.tier,
                roles: cls.roles.clone(),
                prerequisites: cls.prerequisites.clone(),
            });
        }
    }

    let owned_utility_pets: Vec<String> = catalog
        .classes
        .utility_pets
        .iter()
        .filter(|pet| owned_item_names.contains(&pet.to_ascii_lowercase()))
        .cloned()
        .collect();

    let blacksmithing_rank = snapshot
        .factions
        .iter()
        .find(|f| f.name.eq_ignore_ascii_case("blacksmithing"))
        .map(|f| f.rank);

    let mut dynamic_tips = build_dynamic_tips(
        snapshot,
        catalog,
        enhancements,
        loadouts,
        &owned_item_names,
        &owned_meta_classes,
        &unclaimed_milestones,
        blacksmithing_rank,
        max_owned_dmg_all,
        is_legion_member,
    );
    dynamic_tips.sort_by_key(|t| priority_rank(t.priority));

    // Deduplicate static secrets already covered by richer dynamic tips or explicit state.
    let mut covered_secret_ids: HashSet<&'static str> = HashSet::new();
    if is_legion_member {
        covered_secret_ids.insert("legion-120ac-trick");
    }
    if preferences.claimed_milestones.contains(&11) {
        covered_secret_ids.insert("bol-11y-free-dmgall");
    }
    if preferences.claimed_milestones.contains(&8) {
        covered_secret_ids.insert("bol-8y-nostalgiaquest");
    }
    for tip in &dynamic_tips {
        match tip.id.as_str() {
            "dynamic-boost-ladder" => {
                covered_secret_ids.insert("bboa-30-dmgall");
                covered_secret_ids.insert("timeinn-51-dmgall");
            }
            "dynamic-faction-blacksmithing" => {
                covered_secret_ids.insert("forge-blacksmithing");
            }
            "dynamic-acs-legion" => {
                covered_secret_ids.insert("legion-120ac-trick");
            }
            _ => {}
        }
    }

    let ref_level = enhancements.reference_level;
    let mut applicable_secrets = Vec::new();
    for secret in &catalog.secrets.secrets {
        if covered_secret_ids.contains(secret.id.as_str()) {
            continue;
        }
        let w = &secret.when;
        if let Some(min_lvl) = w.min_level
            && ref_level < min_lvl
        {
            continue;
        }
        if let Some(max_lvl) = w.max_level
            && ref_level > max_lvl
        {
            continue;
        }
        if let Some(min_years) = w.min_estimated_years
            && estimated_years_played.is_none_or(|y| y < min_years)
        {
            continue;
        }
        if let Some(has_any) = &w.has_any_item
            && !has_any
                .iter()
                .any(|n| owned_item_names.contains(&n.to_ascii_lowercase()))
        {
            continue;
        }
        if let Some(missing_any) = &w.missing_any_item
            && missing_any
                .iter()
                .any(|n| owned_item_names.contains(&n.to_ascii_lowercase()))
        {
            continue;
        }
        if let Some(max_dmg) = w.max_owned_dmg_all
            && max_owned_dmg_all > max_dmg
        {
            continue;
        }
        if let Some(req_member) = w.requires_member
            && snapshot.is_member.unwrap_or(false) != req_member
        {
            continue;
        }

        applicable_secrets.push(ApplicableSecret {
            id: secret.id.clone(),
            title: secret.title.clone(),
            category: secret.category.clone(),
            priority: secret.priority,
            advice: secret.advice.clone(),
        });
    }

    let filtered_picks: Vec<IodaPickSummary> = catalog
        .ioda_picks
        .recommended_picks
        .iter()
        .filter(|pick| {
            pick.owned_item_check.is_empty()
                || !pick
                    .owned_item_check
                    .iter()
                    .any(|n| owned_item_names.contains(&n.to_ascii_lowercase()))
        })
        .map(|pick| IodaPickSummary {
            name: pick.name.clone(),
            category: pick.category.clone(),
            why: pick.why.clone(),
        })
        .collect();

    let diff = input
        .previous_snapshot
        .map(|prev| diff_snapshots(prev, snapshot));

    let inv_count = snapshot
        .items
        .iter()
        .filter(|i| i.location == ItemLocation::Inventory)
        .count();
    let bank_count = snapshot
        .items
        .iter()
        .filter(|i| i.location == ItemLocation::Bank)
        .count();
    let house_count = snapshot
        .items
        .iter()
        .filter(|i| i.location == ItemLocation::House)
        .count();

    AuditReport {
        schema_version: 1,
        username: snapshot.username.clone(),
        captured_at: snapshot.captured_at.clone(),
        reference_level: enhancements.reference_level,
        level_estimated: enhancements.level_estimated,
        gold: snapshot.gold,
        acs: snapshot.acs,
        estimated_years_played,
        years_source,
        is_legion_member,
        legion_evidence,
        missing_sources: snapshot.missing_sources.clone(),
        counts: AccountCounts {
            inventory: inv_count,
            bank: bank_count,
            house: house_count,
            classes: owned_class_by_lower.len(),
            factions: snapshot.factions.len(),
        },
        unclaimed_milestones,
        owned_meta_classes,
        missing_core_classes,
        owned_utility_pets,
        blacksmithing_rank,
        enhancements: enhancements.clone(),
        loadouts: loadouts.clone(),
        dynamic_tips,
        applicable_secrets,
        ioda_advice: IodaAdvice {
            anti_regret_rules: catalog.ioda_picks.anti_regret_rules.clone(),
            filtered_picks,
        },
        diff,
    }
}

const fn priority_rank(p: Priority) -> u8 {
    match p {
        Priority::Critical => 0,
        Priority::High => 1,
        Priority::Medium => 2,
        Priority::Low => 3,
    }
}

#[allow(clippy::too_many_arguments)]
fn build_dynamic_tips(
    snapshot: &NormalizedSnapshot,
    catalog: &GameCatalog,
    enhancements: &EnhancementPlan,
    loadouts: &LoadoutBundle,
    owned_item_names: &HashSet<String>,
    owned_meta_classes: &[OwnedMetaClass],
    unclaimed_milestones: &[UnclaimedMilestone],
    blacksmithing_rank: Option<u8>,
    max_owned_dmg_all: f64,
    is_legion_member: bool,
) -> Vec<DynamicTip> {
    let mut tips = Vec::new();
    let ref_level = enhancements.reference_level;

    // 1. Unclaimed Book of Lore milestone
    if let Some(top_milestone) = unclaimed_milestones
        .iter()
        .min_by_key(|m| priority_rank(m.priority))
    {
        tips.push(DynamicTip {
            id: format!("dynamic-bol-{}y", top_milestone.years),
            title: format!("Claim {} Years Played Reward", top_milestone.years),
            category: "Book of Lore".to_string(),
            priority: top_milestone.priority,
            message: format!(
                "{} is ready to claim ({}) — zero grind required.",
                top_milestone.badge_name, top_milestone.highlight
            ),
            action: TipAction::OpenBookOfLore {
                label: "Open Book of Lore".to_string(),
            },
        });
    }

    // 2. Outdated equipped gear ready for Auto-Enhance
    let outdated_equipped: Vec<&crate::enhancements::EnhancementStep> = enhancements
        .steps
        .iter()
        .filter(|s| !s.protected_forge && (s.needs_level_upgrade || s.needs_pattern_change))
        .collect();
    if !outdated_equipped.is_empty() {
        let first = outdated_equipped[0];
        let action = if enhancements.auto_enhance_ready {
            TipAction::RunAutoEnhance {
                label: "Auto-Enhance Now".to_string(),
            }
        } else if let Some(shop_id) = first.shop_id {
            TipAction::OpenShop {
                shop_id,
                label: format!("Open Shop #{shop_id}"),
            }
        } else {
            TipAction::JoinMap {
                map: "forge".to_string(),
                label: "Join /forge".to_string(),
            }
        };
        tips.push(DynamicTip {
            id: "dynamic-equipped-enh-gap".to_string(),
            title: format!(
                "{} Equipped Slot(s) Need Enhancement",
                outdated_equipped.len()
            ),
            category: "Enhancements".to_string(),
            priority: if outdated_equipped.iter().any(|s| s.level_gap >= 10) {
                Priority::Critical
            } else {
                Priority::High
            },
            message: format!(
                "{} is at Lv {} ({}) while your character is Lv {} -> upgrade to {}.",
                first.item_name,
                first.current_level,
                first.current_pattern,
                ref_level,
                first.target_enhancement
            ),
            action,
        });
    }

    // 3. Idle high-boost gear sitting under-leveled in Bank
    if let Some(banked_boost) = loadouts
        .needs_enhancement_first
        .iter()
        .find(|c| c.location == ItemLocation::Bank)
    {
        let action = if let Some(shop_id) = banked_boost.shop_id {
            TipAction::OpenShop {
                shop_id,
                label: format!("Open Shop #{shop_id}"),
            }
        } else {
            TipAction::JoinMap {
                map: "forge".to_string(),
                label: "Join /forge".to_string(),
            }
        };
        tips.push(DynamicTip {
            id: "dynamic-banked-boost-idle".to_string(),
            title: format!("Boost Gear Idle in Bank: {}", banked_boost.name),
            category: "Loadout".to_string(),
            priority: Priority::High,
            message: format!(
                "{} ({}) is sitting in your Bank at EnhLvl {} (vs Lv {}) — Equip Loadout will auto-unbank and enhance it.",
                banked_boost.name,
                banked_boost.boost_summary,
                banked_boost.current_enh_level,
                ref_level
            ),
            action,
        });
    }

    // 4. Boost Ladder progression (actual owned dmgAll% -> next rung)
    let owned_dmg_pct = ((max_owned_dmg_all - 1.0).max(0.0) * 100.0).round() as u16;
    if let Some(next_rung) = catalog.boost_ladder.dmg_all_ladder.iter().find(|entry| {
        entry.boost_percent > owned_dmg_pct
            && ref_level >= entry.min_level
            && !entry
                .check_any_item
                .iter()
                .any(|n| owned_item_names.contains(&n.to_ascii_lowercase()))
    }) {
        let action = if let Some(mid) = &next_rung.mission_id {
            TipAction::OpenMissionBuilder {
                mission_id: mid.clone(),
                label: format!("Build {}", next_rung.item_name),
            }
        } else {
            TipAction::JoinMap {
                map: next_rung.map.clone(),
                label: format!("Join /{}", next_rung.map),
            }
        };
        tips.push(DynamicTip {
            id: "dynamic-boost-ladder".to_string(),
            title: format!(
                "Upgrade dmgAll Boost: +{}% -> +{}% ({})",
                owned_dmg_pct, next_rung.boost_percent, next_rung.item_name
            ),
            category: "Boost Ladder".to_string(),
            priority: if owned_dmg_pct < 30 {
                Priority::High
            } else {
                Priority::Medium
            },
            message: format!(
                "Your strongest dmgAll gear is +{}%. Next upgrade: {} (+{}%) — {}",
                owned_dmg_pct, next_rung.item_name, next_rung.boost_percent, next_rung.route
            ),
            action,
        });
    }

    // 5. Faction ranks: Blacksmithing & StoneCrusher trio
    let faction_rank = |name: &str| -> u8 {
        snapshot
            .factions
            .iter()
            .find(|f| f.name.eq_ignore_ascii_case(name))
            .map(|f| f.rank)
            .unwrap_or(0)
    };
    let bs_rank = blacksmithing_rank.unwrap_or(0);
    if ref_level >= 60 && bs_rank < 10 {
        let target_label = if bs_rank < 4 {
            "Rank 4 (Forge Helm/Cape)"
        } else {
            "Rank 10 (Valiance / Endgame Forge)"
        };
        tips.push(DynamicTip {
            id: "dynamic-faction-blacksmithing".to_string(),
            title: format!("Blacksmithing Rep Rank {bs_rank}/10"),
            category: "Factions".to_string(),
            priority: if bs_rank < 4 {
                Priority::High
            } else {
                Priority::Medium
            },
            message: format!(
                "Blacksmithing is Rank {bs_rank}/10 — push to {target_label} in /join hydrachallenge with Rep Boost."
            ),
            action: TipAction::OpenMissionBuilder {
                mission_id: "rep-blacksmithing".to_string(),
                label: "Build Blacksmithing Rep".to_string(),
            },
        });
    }

    if !owned_item_names.contains("stonecrusher") && ref_level >= 50 {
        let sc_factions = [
            ("Arcangrove", "rep-arcangrove"),
            ("Mythsong", "rep-mythsong"),
            ("Brightoak", "rep-brightoak"),
        ];
        let ranks: Vec<(&str, &str, u8)> = sc_factions
            .iter()
            .map(|&(name, mid)| (name, mid, faction_rank(name)))
            .collect();
        if let Some(&(lowest_name, lowest_mid, lowest_rank)) = ranks
            .iter()
            .filter(|&&(_, _, r)| r < 10)
            .min_by_key(|x| x.2)
        {
            let summary = ranks
                .iter()
                .map(|(n, _, r)| format!("{n} R{r}"))
                .collect::<Vec<_>>()
                .join(", ");
            tips.push(DynamicTip {
                id: "dynamic-stonecrusher-reps".to_string(),
                title: "Unlock StoneCrusher Support Class".to_string(),
                category: "Classes".to_string(),
                priority: Priority::Medium,
                message: format!(
                    "Current StoneCrusher reps: {summary}. Finish {lowest_name} (Rank {lowest_rank}/10) next."
                ),
                action: TipAction::OpenMissionBuilder {
                    mission_id: lowest_mid.to_string(),
                    label: format!("Build {lowest_name} Rep"),
                },
            });
        }
    }

    // 6. Missing Core Support role gap (Lord of Order / ArchPaladin)
    let has_ultra_support = owned_meta_classes
        .iter()
        .any(|c| c.roles.contains(&CombatRole::Support) && c.tier == ClassTier::CoreSupport);
    if !has_ultra_support && ref_level >= 50 {
        tips.push(DynamicTip {
            id: "dynamic-missing-support-role".to_string(),
            title: "No Core Ultra Support Class Owned".to_string(),
            category: "Classes".to_string(),
            priority: Priority::High,
            message: "Start Lord of Order's 10 daily quests in /join battleoff and Good Rep Rank 10 for ArchPaladin — both are mandatory for Ultra Boss rooms.".to_string(),
            action: TipAction::JoinMap {
                map: "battleoff".to_string(),
                label: "Join /battleoff".to_string(),
            },
        });
    }

    // 7. ACs balance advice (real AC count)
    if let Some(acs) = snapshot.acs {
        let owns_lightcaster = owned_item_names.contains("lightcaster");
        if acs >= 1_200 && !is_legion_member {
            tips.push(DynamicTip {
                id: "dynamic-acs-legion".to_string(),
                title: format!("You Have {} ACs - Join Undead Legion", format_commas(acs)),
                category: "ACs".to_string(),
                priority: Priority::High,
                message: format!(
                    "With {} ACs, buy Undead Warrior (1,200 ACs), pre-farm 200 Combat Trophies, finish Fail to the King in <24h, and sell it back for 1,080 ACs (net 120 ACs for permanent Legion access).",
                    format_commas(acs)
                ),
                action: TipAction::JoinMap {
                    map: "underworld".to_string(),
                    label: "Join /underworld".to_string(),
                },
            });
        } else if acs >= 1_000 && ref_level >= 80 && !owns_lightcaster {
            tips.push(DynamicTip {
                id: "dynamic-acs-lightcaster".to_string(),
                title: format!("You Have {} ACs — LightCaster Unlock Ready", format_commas(acs)),
                category: "ACs".to_string(),
                priority: Priority::Medium,
                message: format!(
                    "With {} ACs at Lv {ref_level}, Evolved LightCaster Armor (1,000 ACs) unlocks LightCaster — top solo & Ultra support class.",
                    format_commas(acs)
                ),
                action: TipAction::JoinMap {
                    map: "celestialrealm".to_string(),
                    label: "Join /celestialrealm".to_string(),
                },
            });
        }
    }

    // 8. Gold balance advice (cap warning or low gold with pending enhancements)
    if let Some(gold) = snapshot.gold {
        if gold >= 75_000_000 {
            tips.push(DynamicTip {
                id: "dynamic-gold-cap".to_string(),
                title: format!("Approaching Gold Cap ({} Gold)", format_commas(gold)),
                category: "Economy".to_string(),
                priority: Priority::Medium,
                message: format!(
                    "You hold {} Gold (cap 100M). Spend excess on Swindle's Receipt / Alchemy Potions & Scroll of Enrage so quest Gold isn't wasted.",
                    format_commas(gold)
                ),
                action: TipAction::JoinMap {
                    map: "alchemyacademy".to_string(),
                    label: "Join /alchemyacademy".to_string(),
                },
            });
        } else if gold < 100_000 && !outdated_equipped.is_empty() && ref_level >= 60 {
            tips.push(DynamicTip {
                id: "dynamic-gold-low".to_string(),
                title: format!("Low Gold ({} Gold) for Enhancements", format_commas(gold)),
                category: "Economy".to_string(),
                priority: Priority::Medium,
                message: format!(
                    "Only {} Gold available while {} slot(s) need upgrading — run a quick SevenCirclesWar Gold session first.",
                    format_commas(gold),
                    outdated_equipped.len()
                ),
                action: TipAction::OpenMissionBuilder {
                    mission_id: "sevencircleswar-gold".to_string(),
                    label: "Build Gold Farm".to_string(),
                },
            });
        }
    }

    // 9. Active Membership time-sensitive perks
    if snapshot.is_member == Some(true)
        && !owned_item_names.contains("sepulchure's doomknight armor")
        && ref_level >= 50
    {
        tips.push(DynamicTip {
            id: "dynamic-member-sdka".to_string(),
            title: "Active Membership: Prioritize Sepulchure's DoomKnight Armor".to_string(),
            category: "Membership".to_string(),
            priority: Priority::High,
            message: "Your Membership is active! Farming SDKA now permanently unlocks the fastest Void Aura quest for Necrotic Sword of Doom (+51% dmgAll) even after Membership expires.".to_string(),
            action: TipAction::JoinMap {
                map: "necropolis".to_string(),
                label: "Join /necropolis".to_string(),
            },
        });
    }

    tips
}

fn format_commas(value: i64) -> String {
    let negative = value < 0;
    let digits = value.unsigned_abs().to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3 + usize::from(negative));
    if negative {
        out.push('-');
    }
    for (idx, ch) in digits.chars().enumerate() {
        let rem = digits.len() - idx;
        if idx > 0 && rem.is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

fn fmt_pct(mult: f64) -> String {
    let pct = ((mult - 1.0) * 1000.0).round() / 10.0;
    if pct > 0.0 {
        format!("+{pct}%")
    } else {
        "0%".to_string()
    }
}

fn priority_upper(p: Priority) -> &'static str {
    match p {
        Priority::Critical => "CRITICAL",
        Priority::High => "HIGH",
        Priority::Medium => "MEDIUM",
        Priority::Low => "LOW",
    }
}

fn slot_code(slot: EnhanceableSlot) -> &'static str {
    match slot {
        EnhanceableSlot::Class => "ar",
        EnhanceableSlot::Weapon => "Weapon",
        EnhanceableSlot::Helm => "he",
        EnhanceableSlot::Cape => "ba",
    }
}

fn location_label(loc: ItemLocation) -> &'static str {
    match loc {
        ItemLocation::Inventory => "inventory",
        ItemLocation::Bank => "bank",
        ItemLocation::House => "house",
    }
}

fn role_label(role: CombatRole) -> &'static str {
    match role {
        CombatRole::Farm => "farm",
        CombatRole::Solo => "solo",
        CombatRole::Support => "support",
        CombatRole::Ultra => "ultra",
    }
}

fn source_label(src: TelemetrySource) -> &'static str {
    match src {
        TelemetrySource::Objdata => "objdata",
        TelemetrySource::Factions => "factions",
        TelemetrySource::Inventory => "inventory",
        TelemetrySource::Bank => "bank",
        TelemetrySource::House => "house",
    }
}

fn years_source_label(src: YearsSource) -> &'static str {
    match src {
        YearsSource::DCreated => "dCreated",
        YearsSource::YearsPlayedBadge => "years_played_badge",
        YearsSource::UpholderBadge => "upholder_badge",
        YearsSource::MilestoneItem => "milestone_item",
        YearsSource::Unknown => "unknown",
    }
}

fn tier_label(tier: EnhancementTier) -> &'static str {
    match tier {
        EnhancementTier::Standard => "standard",
        EnhancementTier::Awe => "awe",
        EnhancementTier::Forge => "forge",
    }
}

/// Renders a complete Markdown audit report matching Stage 1 `audit.md` format.
pub fn render_audit_markdown(report: &AuditReport) -> String {
    let mut lines: Vec<String> = Vec::new();
    lines.push(format!("# Account Audit — `{}`", report.username));
    lines.push(String::new());
    lines.push(format!(
        "> **Auto-generated by GrimForge** | Captured: `{}` | Inv: `{}` | Bank: `{}` | Classes: `{}` | Factions: `{}`",
        report.captured_at,
        report.counts.inventory,
        report.counts.bank,
        report.counts.classes,
        report.counts.factions,
    ));

    if !report.missing_sources.is_empty() {
        let joined = report
            .missing_sources
            .iter()
            .map(|&s| source_label(s))
            .collect::<Vec<_>>()
            .join("`, `");
        lines.push(format!(
            "> **Pending Telemetry:** Missing `{joined}`. Click **Sync** in the GrimForge command bar to capture complete telemetry."
        ));
    }
    lines.push(String::new());

    lines.push("## 1. Account Overview".to_string());
    let est_note = if report.level_estimated {
        " *(estimated from highest EnhLvl — dump `objdata.json` for exact level)*"
    } else {
        ""
    };
    lines.push(format!(
        "- **Level:** `{}`{est_note}",
        report.reference_level
    ));
    if let Some(gold) = report.gold {
        lines.push(format!("- **Gold:** `{}`", format_commas(gold)));
    }
    if let Some(acs) = report.acs {
        lines.push(format!("- **ACs:** `{}`", format_commas(acs)));
    }
    if let Some(years) = report.estimated_years_played {
        lines.push(format!(
            "- **Estimated Account Age:** `{years}+ years` *(source: {})*",
            years_source_label(report.years_source)
        ));
    }
    let bs_str = match report.blacksmithing_rank {
        Some(rank) => format!("Rank `{rank}/10`"),
        None => "*Pending (`factions.json`)*".to_string(),
    };
    lines.push(format!("- **Blacksmithing Rep (Forge):** {bs_str}"));
    lines.push(format!(
        "- **Blade of Awe Enhancements:** {}",
        if report.enhancements.awe_unlocked {
            "Unlocked"
        } else {
            "Not detected"
        }
    ));
    if !report.owned_utility_pets.is_empty() {
        let pets = report
            .owned_utility_pets
            .iter()
            .map(|p| format!("`{p}`"))
            .collect::<Vec<_>>()
            .join(", ");
        lines.push(format!("- **Utility Pets Owned:** {pets}"));
    }
    lines.push(String::new());

    if let Some(d) = &report.diff {
        lines.push("### Progress Since Last Snapshot".to_string());
        lines.push(format!("- Compared against: `{}`", d.previous_captured_at));
        if let Some(delta) = d.level_delta
            && delta != 0
        {
            lines.push(format!(
                "- Level change: `{}{delta}`",
                if delta > 0 { "+" } else { "" }
            ));
        }
        if let Some(delta) = d.acs_delta
            && delta != 0
        {
            lines.push(format!(
                "- ACs change: `{}{delta}`",
                if delta > 0 { "+" } else { "" }
            ));
        }
        if !d.new_classes.is_empty() {
            let joined = d
                .new_classes
                .iter()
                .map(|c| format!("`{c}`"))
                .collect::<Vec<_>>()
                .join(", ");
            lines.push(format!("- New Classes: {joined}"));
        }
        if !d.ranked_up_classes.is_empty() {
            let joined = d
                .ranked_up_classes
                .iter()
                .map(|c| format!("`{}` (R{} -> R{})", c.name, c.from_rank, c.to_rank))
                .collect::<Vec<_>>()
                .join(", ");
            lines.push(format!("- Ranked Up Classes: {joined}"));
        }
        if !d.new_boost_items.is_empty() {
            let joined = d
                .new_boost_items
                .iter()
                .map(|i| format!("`{i}`"))
                .collect::<Vec<_>>()
                .join(", ");
            lines.push(format!("- New Boost Gear: {joined}"));
        }
        if !d.rep_rank_ups.is_empty() {
            let joined = d
                .rep_rank_ups
                .iter()
                .map(|r| format!("`{}` (R{} -> R{})", r.name, r.from_rank, r.to_rank))
                .collect::<Vec<_>>()
                .join(", ");
            lines.push(format!("- Rep Rank Ups: {joined}"));
        }
        lines.push(String::new());
    }

    lines.push("## 2. Book of Lore Milestones".to_string());
    if !report.unclaimed_milestones.is_empty() {
        lines.push("| Milestone | Priority | Highlight |".to_string());
        lines.push("| :--- | :--- | :--- |".to_string());
        for m in &report.unclaimed_milestones {
            lines.push(format!(
                "| **{}** | `{}` | {} |",
                m.badge_name,
                priority_upper(m.priority),
                m.highlight
            ));
        }
    } else if report.estimated_years_played.is_none() {
        lines.push(
            "> *Account age unknown — run **Sync Account** (for `objdata.json`) or sync online (for CharPage Upholder badges) to detect unclaimed Book of Lore rewards.*"
                .to_string(),
        );
    } else {
        lines.push(
            "- All tracked Book of Lore milestones for your account age appear claimed."
                .to_string(),
        );
    }
    lines.push(String::new());

    lines.push("## 3. Enhancement Advisor (4 Enhanceable Slots)".to_string());
    lines.push(format!(
        "- **Active Class:** `{}` | **Recipe:** {}",
        report
            .enhancements
            .active_class
            .as_deref()
            .unwrap_or("Unknown"),
        report.enhancements.recipe_label
    ));
    lines.push(format!(
        "- **In-Game Auto-Enhance Status:** {}",
        if report.enhancements.auto_enhance_ready {
            "Ready"
        } else {
            "Manual / Dry-Run Required *(Enhancement Shop IDs awaiting live dry-run verification)*"
        }
    ));
    lines.push(String::new());

    if !report.enhancements.steps.is_empty() {
        lines.push("| Slot | Item | Current | Recommended | Status |".to_string());
        lines.push("| :--- | :--- | :--- | :--- | :--- |".to_string());
        for s in &report.enhancements.steps {
            let status = if s.needs_level_upgrade || s.needs_pattern_change {
                format!("**Upgrade** ({})", s.reason)
            } else {
                "OK".to_string()
            };
            let current_desc = s.current_special.as_deref().unwrap_or(&s.current_pattern);
            lines.push(format!(
                "| `{}` | `{}` | {} Lv {} | **{}** ({}) Lv {} | {} |",
                slot_code(s.slot),
                s.item_name,
                current_desc,
                s.current_level,
                s.target_enhancement,
                tier_label(s.target_tier),
                s.target_level,
                status
            ));
        }
        lines.push(String::new());
    }

    if !report.enhancements.outdated_owned_classes.is_empty() {
        lines.push("### Key Owned Classes Needing Re-Enhancement".to_string());
        for c in &report.enhancements.outdated_owned_classes {
            lines.push(format!(
                "- `{}`: currently **{} Lv {}** -> target **{} Lv {}**",
                c.name,
                c.current_pattern,
                c.current_level,
                c.target_pattern,
                report.reference_level
            ));
        }
        lines.push(String::new());
    }

    if !report.enhancements.locked_forge_upgrades.is_empty() {
        lines.push("### Next Forge Unlocks for Active Class".to_string());
        for f in report.enhancements.locked_forge_upgrades.iter().take(6) {
            lines.push(format!(
                "- `{}` **{}** *(Blacksmithing R{}+)* — {}",
                slot_code(f.slot),
                f.enhancement,
                f.min_blacksmithing_rank,
                f.summary
            ));
        }
        lines.push(String::new());
    }

    lines.push("## 4. Optimal Boost Loadouts (Safe to Auto-Equip)".to_string());
    lines.push("| Preset | Selected Slots | Damage | XP/CP | Rep | Gold |".to_string());
    lines.push("| :--- | :--- | :---: | :---: | :---: | :---: |".to_string());
    for key in PresetKey::ALL {
        let Some(preset) = report.loadouts.presets.get(&key) else {
            continue;
        };
        let slot_desc = GearSlot::ALL
            .into_iter()
            .filter_map(|slot| {
                preset.slots.get(&slot).map(|item| {
                    format!(
                        "`{}`: {} ({})",
                        slot.as_code(),
                        item.name,
                        location_label(item.location)
                    )
                })
            })
            .collect::<Vec<_>>()
            .join("; ");
        let m = preset.effective_multipliers;
        lines.push(format!(
            "| **{}** | {} | {} | {} | {} | {} |",
            preset.label,
            if slot_desc.is_empty() {
                "*Keep equipped*"
            } else {
                &slot_desc
            },
            fmt_pct(m.damage),
            fmt_pct(m.exp),
            fmt_pct(m.rep),
            fmt_pct(m.gold)
        ));
    }
    lines.push(String::new());

    if !report.loadouts.needs_enhancement_first.is_empty() {
        lines.push(
            "### Boost Gear Flagged \"Needs Enhancement First\" (Blocked from Auto-Equip)"
                .to_string(),
        );
        lines.push(format!(
            "> Strict safety policy blocks `Weapon`/`he`/`ba` items more than `{}` levels behind Lv `{}`. Enhance high-value pieces below to unlock them automatically in GrimForge Smart Loadouts.",
            report.loadouts.max_enh_level_delta, report.reference_level
        ));
        lines.push(String::new());
        for c in report.loadouts.needs_enhancement_first.iter().take(15) {
            lines.push(format!(
                "- `{}` (`{}`, {}) — **{}** *(EnhLvl `{}` / Lv `{}`)*",
                c.name,
                slot_code(c.slot),
                location_label(c.location),
                c.boost_summary,
                c.current_enh_level,
                c.reference_level
            ));
        }
        if report.loadouts.needs_enhancement_first.len() > 15 {
            lines.push(format!(
                "- *...and {} more low-EnhLvl boost items.*",
                report.loadouts.needs_enhancement_first.len() - 15
            ));
        }
        lines.push(String::new());
    }

    lines.push("## 5. Meta Class Coverage".to_string());
    if !report.owned_meta_classes.is_empty() {
        lines.push("### Owned".to_string());
        for c in &report.owned_meta_classes {
            let roles = c
                .roles
                .iter()
                .map(|&r| role_label(r))
                .collect::<Vec<_>>()
                .join(", ");
            lines.push(format!(
                "- **{}** (Rank {}, EnhLvl {}, {}) — roles: {roles}",
                c.name,
                c.rank,
                c.enh_level,
                location_label(c.location)
            ));
        }
        lines.push(String::new());
    }
    if !report.missing_core_classes.is_empty() {
        lines.push("### Priority Missing Classes".to_string());
        for c in &report.missing_core_classes {
            let roles = c
                .roles
                .iter()
                .map(|&r| role_label(r))
                .collect::<Vec<_>>()
                .join(", ");
            lines.push(format!(
                "- **{}** ({roles}) — prereqs: {}",
                c.name,
                c.prerequisites.join("; ")
            ));
        }
        lines.push(String::new());
    }

    lines.push("## 6. Account-Aware Secrets & High-ROI Shortcuts".to_string());
    for s in &report.applicable_secrets {
        lines.push(format!(
            "- **[{}] {}:** {}",
            priority_upper(s.priority),
            s.title,
            s.advice
        ));
    }
    lines.push(String::new());

    lines.push("### IoDA Strategy (Filtered to What You Do Not Own)".to_string());
    for rule in &report.ioda_advice.anti_regret_rules {
        lines.push(format!("- **Rule:** {rule}"));
    }
    lines.push(String::new());
    for pick in &report.ioda_advice.filtered_picks {
        lines.push(format!(
            "- **{}** *({})* — {}",
            pick.name, pick.category, pick.why
        ));
    }
    lines.push(String::new());

    lines.join("\n")
}
