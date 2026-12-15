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
    pub missing_sources: Vec<TelemetrySource>,
    pub counts: AccountCounts,
    pub unclaimed_milestones: Vec<UnclaimedMilestone>,
    pub owned_meta_classes: Vec<OwnedMetaClass>,
    pub missing_core_classes: Vec<MissingCoreClass>,
    pub owned_utility_pets: Vec<String>,
    pub blacksmithing_rank: Option<u8>,
    pub enhancements: EnhancementPlan,
    pub loadouts: LoadoutBundle,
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

/// Runs a complete progression audit across Book of Lore milestones, meta classes,
/// enhancements, boost loadouts, Account-Aware Secrets, and IoDA picks.
pub fn audit_account(input: &AuditInput<'_>) -> AuditReport {
    let snapshot = input.snapshot;
    let catalog = input.catalog;
    let loadouts = input.loadouts;
    let enhancements = input.enhancements;

    let owned_item_names: HashSet<String> = snapshot
        .items
        .iter()
        .map(|i| i.name.to_ascii_lowercase())
        .collect();
    let (estimated_years_played, years_source) =
        estimate_years_played(snapshot, catalog, &owned_item_names);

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
            let already_claimed = m
                .check_any_item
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

    let ref_level = enhancements.reference_level;
    let mut applicable_secrets = Vec::new();
    for secret in &catalog.secrets.secrets {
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
        applicable_secrets,
        ioda_advice: IodaAdvice {
            anti_regret_rules: catalog.ioda_picks.anti_regret_rules.clone(),
            filtered_picks,
        },
        diff,
    }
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
