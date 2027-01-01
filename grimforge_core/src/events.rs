//! Live AQW server-time (EST) reset countdowns, month-aware seasonal grind reminders,
//! Artix calendar server-boost parser, and Server x Personal 4x Boost Stacker.
//!
//! 100% pure Rust (zero network/filesystem I/O); all clocks and HTML payloads are injected.

use crate::types::{ItemLocation, NormalizedItem, NormalizedSnapshot};
use chrono::{
    DateTime, Datelike, Duration, FixedOffset, NaiveDate, TimeZone, Timelike, Utc, Weekday,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};

/// Fixed AQW server standard offset (EST = UTC-5; daily reset is 00:00 EST / 05:00 UTC).
const AQW_EST_OFFSET_SECS: i32 = -5 * 3600;

/// Returns AQW server timezone (UTC-5 EST) without panicking in release builds.
fn aqw_est_offset() -> FixedOffset {
    FixedOffset::east_opt(AQW_EST_OFFSET_SECS).unwrap_or_else(|| {
        // Fallback that cannot fail because `Utc::now().fixed_offset()` carries offset 0.
        DateTime::<Utc>::UNIX_EPOCH.fixed_offset().timezone()
    })
}

/// Live countdowns to AQW's Daily (00:00 EST) and Weekly (Friday 00:00 EST) resets.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ServerResetCountdown {
    pub daily_remaining_secs: u64,
    pub weekly_remaining_secs: u64,
    pub est_now_display: String,
    pub est_month: u32,
}

/// Computes deterministic Daily & Weekly (Friday) reset countdowns in AQW server time (EST).
#[must_use]
pub fn compute_est_resets(now_utc: DateTime<Utc>) -> ServerResetCountdown {
    let est_offset = aqw_est_offset();
    let now_est = now_utc.with_timezone(&est_offset);

    let today_est = now_est.date_naive();
    let next_day_est = today_est
        .succ_opt()
        .unwrap_or(today_est)
        .and_hms_opt(0, 0, 0)
        .and_then(|dt| est_offset.from_local_datetime(&dt).single())
        .unwrap_or(now_est + Duration::hours(24));

    let daily_remaining_secs = (next_day_est - now_est).num_seconds().max(0) as u64;

    // Weekly reset occurs every Friday at 00:00 EST.
    // Days until next Friday midnight (always 1..=7 days from current EST date).
    let days_from_mon = today_est.weekday().num_days_from_monday() as i64;
    let fri_from_mon = Weekday::Fri.num_days_from_monday() as i64;
    let mut days_until_friday = (fri_from_mon - days_from_mon).rem_euclid(7);
    if days_until_friday == 0 {
        days_until_friday = 7;
    }

    let next_friday_date = today_est + Duration::days(days_until_friday);
    let next_friday_est = next_friday_date
        .and_hms_opt(0, 0, 0)
        .and_then(|dt| est_offset.from_local_datetime(&dt).single())
        .unwrap_or(now_est + Duration::days(7));

    let weekly_remaining_secs = (next_friday_est - now_est).num_seconds().max(0) as u64;

    ServerResetCountdown {
        daily_remaining_secs,
        weekly_remaining_secs,
        est_now_display: format!("{:02}:{:02} EST", now_est.hour(), now_est.minute()),
        est_month: now_est.month(),
    }
}

/// Formats a countdown duration into a compact human string (e.g. `"2d 14h"`, `"7h 25m"`, `"18m"`).
#[must_use]
pub fn format_countdown(total_secs: u64) -> String {
    let total_mins = total_secs / 60;
    let days = total_mins / (60 * 24);
    let hours = (total_mins / 60) % 24;
    let mins = total_mins % 60;
    if days > 0 {
        format!("{days}d {hours}h")
    } else if hours > 0 {
        format!("{hours}h {mins:02}m")
    } else {
        format!("{mins}m")
    }
}

/// High-value seasonal AQW item/class reminder for the active calendar month.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SeasonalReminder {
    pub id: String,
    pub month: u32,
    pub month_label: String,
    pub item_name: String,
    pub map: String,
    pub reason: String,
    pub already_owned: bool,
}

struct SeasonalSpec {
    id: &'static str,
    month: u32,
    month_label: &'static str,
    item_name: &'static str,
    aliases: &'static [&'static str],
    map: &'static str,
    reason: &'static str,
}

const SEASONAL_SPECS: &[SeasonalSpec] = &[
    SeasonalSpec {
        id: "seasonal-mar-shogun-paragon",
        month: 3,
        month_label: "March (Dage's Birthday)",
        item_name: "Shogun Paragon Pet",
        aliases: &["shogun paragon pet", "shogun paragon"],
        map: "futurewardage",
        reason: "Fastest free Legion Token farming pet (2,000 LTs, 0 AC) — only available in March.",
    },
    SeasonalSpec {
        id: "seasonal-may-dark-lord",
        month: 5,
        month_label: "May (May the 4th)",
        item_name: "Dark Lord",
        aliases: &["dark lord"],
        map: "murdermoon",
        reason: "Top-tier fast multi-target farming class — only farmable during May.",
    },
    SeasonalSpec {
        id: "seasonal-jun-bsod",
        month: 6,
        month_label: "June (Summer)",
        item_name: "Burning Sword of Doom",
        aliases: &["burning sword of doom"],
        map: "shadowfall",
        reason: "Seasonal +51% dmgAll NSoD variant for an extra dedicated Forge weapon slot.",
    },
    SeasonalSpec {
        id: "seasonal-sep-polly-roger",
        month: 9,
        month_label: "September (TLAPD)",
        item_name: "Polly Roger",
        aliases: &["polly roger"],
        map: "frozenlair",
        reason: "+30% damage to all 5 tagged monster races in Pet slot (stacks with +51% weapons!).",
    },
    SeasonalSpec {
        id: "seasonal-sep-cpc",
        month: 9,
        month_label: "September (TLAPD)",
        item_name: "Celestial Pirate Commander",
        aliases: &["celestial pirate commander"],
        map: "piratebase",
        reason: "+30% tagged races armor-slot set + Badge — only obtainable in September.",
    },
    SeasonalSpec {
        id: "seasonal-dec-frostval-barbarian",
        month: 12,
        month_label: "December (Frostval)",
        item_name: "Frostval Barbarian",
        aliases: &["frostval barbarian"],
        map: "curio",
        reason: "Meta haste/crit/HoT farming & Ultra support class — only available during December Frostval.",
    },
];

/// Returns high-value seasonal reminders active in `month` (1..=12), flagging items already owned.
#[must_use]
pub fn active_seasonal_reminders(
    month: u32,
    snapshot: &NormalizedSnapshot,
) -> Vec<SeasonalReminder> {
    let owned_lower: HashSet<String> = snapshot
        .items
        .iter()
        .map(|i| i.name.trim().to_ascii_lowercase())
        .collect();

    SEASONAL_SPECS
        .iter()
        .filter(|spec| spec.month == month)
        .map(|spec| {
            let already_owned = spec
                .aliases
                .iter()
                .any(|alias| owned_lower.contains(*alias));
            SeasonalReminder {
                id: spec.id.to_string(),
                month: spec.month,
                month_label: spec.month_label.to_string(),
                item_name: spec.item_name.to_string(),
                map: spec.map.to_string(),
                reason: spec.reason.to_string(),
                already_owned,
            }
        })
        .collect()
}

/// Core (5) and Resource (8) server boosts tracked from `artix.com/calendar/`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ServerBoostKind {
    Exp,
    ClassPoints,
    Rep,
    Gold,
    All,
    VoidAura,
    SpiritOrb,
    DarkSpiritOrb,
    BloodGem,
    EssenceTotem,
    LegionToken,
    Unid3435,
    TempleShrine,
}

impl ServerBoostKind {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Exp => "2x XP",
            Self::ClassPoints => "2x CP",
            Self::Rep => "2x Rep",
            Self::Gold => "2x Gold",
            Self::All => "2x All",
            Self::VoidAura => "Void Auras",
            Self::SpiritOrb => "Spirit Orbs",
            Self::DarkSpiritOrb => "Dark Spirit Orbs",
            Self::BloodGem => "Blood Gems",
            Self::EssenceTotem => "Essences+Totems",
            Self::LegionToken => "Legion Tokens",
            Self::Unid3435 => "Unid 34/35",
            Self::TempleShrine => "TempleShrine",
        }
    }

    pub const fn is_core(self) -> bool {
        matches!(
            self,
            Self::Exp | Self::ClassPoints | Self::Rep | Self::Gold | Self::All
        )
    }

    pub const fn recommended_mission_id(self) -> Option<&'static str> {
        match self {
            Self::Exp => Some("shadowbattleon-exp"),
            Self::ClassPoints => Some("icestormarena-cp"),
            Self::Rep => Some("rep-blacksmithing"),
            Self::Gold => Some("sevencircleswar-gold"),
            Self::All => Some("shadowbattleon-exp"),
            Self::VoidAura => Some("void-aura-daily"),
            Self::SpiritOrb => Some("blod-spirit-orbs"),
            Self::DarkSpiritOrb
            | Self::BloodGem
            | Self::EssenceTotem
            | Self::LegionToken
            | Self::Unid3435
            | Self::TempleShrine => None,
        }
    }
}

struct BoostKeywordRule {
    kind: ServerBoostKind,
    keywords: &'static [&'static str],
}

const BOOST_RULES: &[BoostKeywordRule] = &[
    BoostKeywordRule {
        kind: ServerBoostKind::All,
        keywords: &["double all"],
    },
    BoostKeywordRule {
        kind: ServerBoostKind::Exp,
        keywords: &["double exp", "double xp"],
    },
    BoostKeywordRule {
        kind: ServerBoostKind::ClassPoints,
        keywords: &["double class"],
    },
    BoostKeywordRule {
        kind: ServerBoostKind::Rep,
        keywords: &["double rep"],
    },
    BoostKeywordRule {
        kind: ServerBoostKind::Gold,
        keywords: &["double gold"],
    },
    BoostKeywordRule {
        kind: ServerBoostKind::VoidAura,
        keywords: &["void aura"],
    },
    BoostKeywordRule {
        kind: ServerBoostKind::DarkSpiritOrb,
        keywords: &["dark spirit orb"],
    },
    BoostKeywordRule {
        kind: ServerBoostKind::SpiritOrb,
        keywords: &["spirit orb"],
    },
    BoostKeywordRule {
        kind: ServerBoostKind::BloodGem,
        keywords: &["blood gem"],
    },
    BoostKeywordRule {
        kind: ServerBoostKind::EssenceTotem,
        keywords: &["essence"],
    },
    BoostKeywordRule {
        kind: ServerBoostKind::LegionToken,
        keywords: &["legion token"],
    },
    BoostKeywordRule {
        kind: ServerBoostKind::Unid3435,
        keywords: &["unidentified 34", "unidentified 35"],
    },
    BoostKeywordRule {
        kind: ServerBoostKind::TempleShrine,
        keywords: &["celestial dungeon", "templeshrine", "temple shrine"],
    },
];

/// A single parsed server boost event from `artix.com/calendar/`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CalendarBoostEvent {
    pub kind: ServerBoostKind,
    pub name: String,
    pub start_date: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end_date: Option<String>,
    pub is_active: bool,
    pub days_until_start: i64,
}

/// Cached result of parsing `https://www.artix.com/calendar/`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActiveServerBoosts {
    pub fetched_at_utc: String,
    pub active: Vec<CalendarBoostEvent>,
    pub upcoming: Vec<CalendarBoostEvent>,
}

/// Parses `https://www.artix.com/calendar/` HTML into active & next upcoming AQW boosts.
#[must_use]
pub fn parse_artix_calendar_html(html: &str, now_utc: DateTime<Utc>) -> ActiveServerBoosts {
    let est_offset = aqw_est_offset();
    let today_est = now_utc.with_timezone(&est_offset).date_naive();

    let mut active_by_kind: BTreeMap<ServerBoostKind, CalendarBoostEvent> = BTreeMap::new();
    let mut upcoming_by_kind: BTreeMap<ServerBoostKind, CalendarBoostEvent> = BTreeMap::new();

    for chunk in html.split("title:").skip(1) {
        let Some(raw_title) = extract_single_quoted_value(chunk) else {
            continue;
        };
        let Some(start_pos) = chunk.find("start:") else {
            continue;
        };
        let Some(raw_start) = extract_single_quoted_value(&chunk[start_pos + "start:".len()..])
        else {
            continue;
        };
        let raw_end = chunk
            .find("end:")
            .and_then(|pos| extract_single_quoted_value(&chunk[pos + "end:".len()..]));

        let Some(start_date) = parse_calendar_date(&raw_start) else {
            continue;
        };
        let end_date = raw_end.as_deref().and_then(parse_calendar_date);

        let decoded_title = decode_js_unicode_escapes(&raw_title);
        let clean_name = strip_trailing_date_suffix(&decoded_title);
        let kinds = match_boost_kinds(&clean_name);
        if kinds.is_empty() {
            continue;
        }

        // FullCalendar `end` is often exclusive midnight of the next day; when absent, assume 3-day window.
        let effective_end = match end_date {
            Some(end) if end > start_date => end.pred_opt().unwrap_or(end),
            Some(end) => end,
            None => start_date + Duration::days(2),
        };

        let is_active = today_est >= start_date && today_est <= effective_end;
        let days_until_start = (start_date - today_est).num_days();

        for kind in kinds {
            let ev = CalendarBoostEvent {
                kind,
                name: clean_name.clone(),
                start_date: start_date.format("%Y-%m-%d").to_string(),
                end_date: end_date.map(|d| d.format("%Y-%m-%d").to_string()),
                is_active,
                days_until_start,
            };

            if is_active {
                // Prefer the most recently started active event for each boost kind.
                let replace = active_by_kind
                    .get(&kind)
                    .is_none_or(|prev| ev.start_date >= prev.start_date);
                if replace {
                    active_by_kind.insert(kind, ev);
                }
            } else if days_until_start > 0 {
                // Keep the soonest upcoming event for each boost kind.
                let replace = upcoming_by_kind
                    .get(&kind)
                    .is_none_or(|prev| ev.days_until_start < prev.days_until_start);
                if replace {
                    upcoming_by_kind.insert(kind, ev);
                }
            }
        }
    }

    ActiveServerBoosts {
        fetched_at_utc: now_utc.to_rfc3339(),
        active: active_by_kind.into_values().collect(),
        upcoming: upcoming_by_kind.into_values().collect(),
    }
}

/// Owned personal `ServerUse` boost item that stacks with an active 2x server boost for 4x yield.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OwnedPersonalBoost {
    pub name: String,
    pub quantity: i64,
    pub location: ItemLocation,
}

/// Opportunity where an active 2x Server Boost can be stacked with personal `ServerUse` boosts (4x)
/// or directly accelerates a built-in mission.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BoostStackOpportunity {
    pub kind: ServerBoostKind,
    pub server_event_name: String,
    pub is_four_x_ready: bool,
    pub matching_personal_boosts: Vec<OwnedPersonalBoost>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recommended_mission_id: Option<String>,
    pub summary: String,
}

/// Pairs active Server Boosts with owned `ServerUse` personal boosts in Inventory/Bank to highlight 4x stacks.
#[must_use]
pub fn evaluate_boost_stack_opportunities(
    boosts: &ActiveServerBoosts,
    snapshot: &NormalizedSnapshot,
) -> Vec<BoostStackOpportunity> {
    let mut out = Vec::new();
    for event in &boosts.active {
        let matching = matching_personal_boosts_for(event.kind, &snapshot.items);
        let total_qty: i64 = matching.iter().map(|b| b.quantity.max(1)).sum();
        let is_four_x_ready = event.kind.is_core() && !matching.is_empty();
        let recommended_mission_id = event.kind.recommended_mission_id().map(ToString::to_string);

        let summary = if is_four_x_ready {
            let in_bank = matching.iter().all(|b| b.location == ItemLocation::Bank);
            let loc_note = if in_bank { " (in Bank)" } else { "" };
            format!(
                "4x Stack Ready: {} active + {}x personal {} boost{loc_note}",
                event.kind.label(),
                total_qty,
                event.kind.label()
            )
        } else if event.kind.is_core() {
            format!(
                "{} server boost active (no personal boost found in bag/bank)",
                event.kind.label()
            )
        } else {
            format!(
                "{} resource boost active now ({})",
                event.kind.label(),
                event.name
            )
        };

        out.push(BoostStackOpportunity {
            kind: event.kind,
            server_event_name: event.name.clone(),
            is_four_x_ready,
            matching_personal_boosts: matching,
            recommended_mission_id,
            summary,
        });
    }
    out
}

fn matching_personal_boosts_for(
    kind: ServerBoostKind,
    items: &[NormalizedItem],
) -> Vec<OwnedPersonalBoost> {
    if !kind.is_core() {
        return Vec::new();
    }
    let mut found = Vec::new();
    for item in items {
        let is_server_use = item.item_type.eq_ignore_ascii_case("ServerUse")
            || item.name.to_ascii_lowercase().contains("boost");
        if !is_server_use {
            continue;
        }
        let lower = item.name.to_ascii_lowercase();
        let matches = match kind {
            ServerBoostKind::Exp => lower.contains("xp boost") || lower.contains("exp boost"),
            ServerBoostKind::ClassPoints => {
                lower.contains("class boost") || lower.contains("cp boost")
            }
            ServerBoostKind::Rep => {
                lower.contains("rep boost") || lower.contains("reputation boost")
            }
            ServerBoostKind::Gold => lower.contains("gold boost"),
            ServerBoostKind::All => {
                lower.contains("xp boost")
                    || lower.contains("exp boost")
                    || lower.contains("class boost")
                    || lower.contains("rep boost")
                    || lower.contains("gold boost")
            }
            _ => false,
        };
        if matches {
            found.push(OwnedPersonalBoost {
                name: item.name.clone(),
                quantity: item.quantity.max(1),
                location: item.location,
            });
        }
    }
    // Prefer Inventory items first, then higher quantity.
    found.sort_by(|a, b| {
        let a_inv = u8::from(a.location != ItemLocation::Inventory);
        let b_inv = u8::from(b.location != ItemLocation::Inventory);
        a_inv
            .cmp(&b_inv)
            .then_with(|| b.quantity.cmp(&a.quantity))
            .then_with(|| a.name.cmp(&b.name))
    });
    found
}

fn extract_single_quoted_value(s: &str) -> Option<String> {
    let trimmed = s.trim_start();
    let rest = trimmed.strip_prefix('\'')?;
    let mut out = String::new();
    let mut chars = rest.chars();
    while let Some(ch) = chars.next() {
        if ch == '\\' {
            if let Some(next) = chars.next() {
                if next == '\'' {
                    out.push('\'');
                } else {
                    out.push('\\');
                    out.push(next);
                }
            }
        } else if ch == '\'' {
            return Some(out);
        } else {
            out.push(ch);
        }
    }
    None
}

fn decode_js_unicode_escapes(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let bytes = input.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if i + 6 <= bytes.len()
            && bytes[i] == b'\\'
            && (bytes[i + 1] == b'u' || bytes[i + 1] == b'U')
            && let Ok(hex) = std::str::from_utf8(&bytes[i + 2..i + 6])
            && let Ok(code) = u32::from_str_radix(hex, 16)
            && let Some(ch) = char::from_u32(code)
        {
            out.push(ch);
            i += 6;
            continue;
        }
        if let Some(ch) = input[i..].chars().next() {
            out.push(ch);
            i += ch.len_utf8();
        } else {
            break;
        }
    }
    out
}

fn strip_trailing_date_suffix(title: &str) -> String {
    let trimmed = title.trim();
    if let Some((head, tail)) = trimmed.rsplit_once(' ') {
        let parts: Vec<&str> = tail.split('.').collect();
        if parts.len() == 3
            && parts
                .iter()
                .all(|p| !p.is_empty() && p.len() <= 4 && p.chars().all(|c| c.is_ascii_digit()))
        {
            return head.trim().to_string();
        }
    }
    trimmed.to_string()
}

fn parse_calendar_date(raw: &str) -> Option<NaiveDate> {
    let date_part = raw.trim().split(['T', ' ']).next()?;
    NaiveDate::parse_from_str(date_part, "%Y-%m-%d").ok()
}

fn match_boost_kinds(title: &str) -> Vec<ServerBoostKind> {
    let lower = title.to_ascii_lowercase().replace('#', "");
    let mut kinds = Vec::new();
    for rule in BOOST_RULES {
        if rule.keywords.iter().any(|kw| lower.contains(*kw)) {
            // Avoid matching SpiritOrb when the title specifically says "dark spirit orb".
            if rule.kind == ServerBoostKind::SpiritOrb && lower.contains("dark spirit orb") {
                continue;
            }
            if !kinds.contains(&rule.kind) {
                kinds.push(rule.kind);
            }
        }
    }
    kinds
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{BoostMap, EquipmentSlot, NormalizedSnapshot};
    use chrono::TimeZone;

    fn sample_snapshot_with_items(items: Vec<NormalizedItem>) -> NormalizedSnapshot {
        NormalizedSnapshot {
            schema_version: 1,
            username: "tester".to_string(),
            captured_at: "2026-12-16T00:00:00Z".to_string(),
            level: Some(100),
            gold: Some(1_000_000),
            acs: Some(500),
            is_member: Some(false),
            created_at: None,
            char_page_badges: Vec::new(),
            char_page_badge_details: Vec::new(),
            items,
            factions: Vec::new(),
            missing_sources: Vec::new(),
        }
    }

    fn make_item(name: &str, item_type: &str, qty: i64, location: ItemLocation) -> NormalizedItem {
        NormalizedItem {
            item_id: 1,
            char_item_id: None,
            name: name.to_string(),
            slot: EquipmentSlot::None,
            item_type: item_type.to_string(),
            location,
            quantity: qty,
            max_stack: 100,
            is_ac: true,
            is_equipped: false,
            is_member_only: false,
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

    #[test]
    fn est_reset_countdown_computes_daily_and_friday_weekly_deterministically() {
        // 2026-12-16 15:30:00 UTC = 2026-12-16 10:30:00 EST (Wednesday)
        // Daily reset: 13h 30m = 48_600s
        // Weekly reset (Friday 00:00 EST): 1d 13h 30m = 135_000s
        let now = Utc.with_ymd_and_hms(2026, 12, 16, 15, 30, 0).unwrap();
        let resets = compute_est_resets(now);
        assert_eq!(resets.est_now_display, "10:30 EST");
        assert_eq!(resets.est_month, 12);
        assert_eq!(resets.daily_remaining_secs, 13 * 3600 + 30 * 60);
        assert_eq!(resets.weekly_remaining_secs, (24 + 13) * 3600 + 30 * 60);
        assert_eq!(format_countdown(resets.daily_remaining_secs), "13h 30m");
        assert_eq!(format_countdown(resets.weekly_remaining_secs), "1d 13h");
    }

    #[test]
    fn seasonal_reminders_detect_active_month_and_ownership() {
        let snap = sample_snapshot_with_items(vec![make_item(
            "Polly Roger",
            "Pet",
            1,
            ItemLocation::Bank,
        )]);
        let sep = active_seasonal_reminders(9, &snap);
        assert_eq!(sep.len(), 2);
        let polly = sep.iter().find(|r| r.item_name == "Polly Roger").unwrap();
        let cpc = sep
            .iter()
            .find(|r| r.item_name == "Celestial Pirate Commander")
            .unwrap();
        assert!(polly.already_owned);
        assert!(!cpc.already_owned);

        let dec = active_seasonal_reminders(12, &snap);
        assert_eq!(dec.len(), 1);
        assert_eq!(dec[0].item_name, "Frostval Barbarian");
        assert!(!dec[0].already_owned);
    }

    #[test]
    fn artix_calendar_parser_extracts_active_core_resource_and_upcoming_boosts() {
        let html = r#"
            events: [
                { title: 'Double Rep 12.15.2026', start: '2026-12-15', end: '2026-12-18' },
                { title: 'Void Aura Boost\u0021', start: '2026-12-16', end: '2026-12-19' },
                { title: 'Dark Spirit Orb Boost', start: '2026-12-16', end: '2026-12-18' },
                { title: 'Double Gold', start: '2026-12-20', end: '2026-12-23' }
            ]
        "#;
        let now = Utc.with_ymd_and_hms(2026, 12, 16, 15, 0, 0).unwrap();
        let parsed = parse_artix_calendar_html(html, now);

        assert_eq!(parsed.active.len(), 3);
        assert!(
            parsed
                .active
                .iter()
                .any(|b| b.kind == ServerBoostKind::Rep && b.name == "Double Rep")
        );
        assert!(
            parsed
                .active
                .iter()
                .any(|b| b.kind == ServerBoostKind::VoidAura && b.name == "Void Aura Boost!")
        );
        // Dark Spirit Orb must NOT double-trigger SpiritOrb
        assert!(
            parsed
                .active
                .iter()
                .any(|b| b.kind == ServerBoostKind::DarkSpiritOrb)
        );
        assert!(
            !parsed
                .active
                .iter()
                .any(|b| b.kind == ServerBoostKind::SpiritOrb)
        );

        assert_eq!(parsed.upcoming.len(), 1);
        assert_eq!(parsed.upcoming[0].kind, ServerBoostKind::Gold);
        assert_eq!(parsed.upcoming[0].days_until_start, 4);

        let snap = sample_snapshot_with_items(vec![make_item(
            "REPUTATION Boost! (20 min)",
            "ServerUse",
            5,
            ItemLocation::Bank,
        )]);
        let opps = evaluate_boost_stack_opportunities(&parsed, &snap);
        let rep_opp = opps
            .iter()
            .find(|o| o.kind == ServerBoostKind::Rep)
            .unwrap();
        assert!(rep_opp.is_four_x_ready);
        assert_eq!(rep_opp.matching_personal_boosts.len(), 1);
        assert!(rep_opp.summary.contains("4x Stack Ready"));
        assert!(rep_opp.summary.contains("(in Bank)"));
    }
}
