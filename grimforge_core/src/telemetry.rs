//! Telemetry normalizer and dated snapshot differ.

use crate::types::{
    BoostCategory, BoostMap, CharPageBadge, EnhLevelUpgrade, EquipmentSlot, ItemLocation,
    NormalizedFaction, NormalizedItem, NormalizedSnapshot, RankUpgrade, SnapshotDiff,
    TelemetrySource,
};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::{HashMap, HashSet};

const CLASS_RANK_THRESHOLDS: [i64; 10] = [
    0, 900, 3_600, 10_000, 22_500, 44_100, 78_400, 129_600, 202_500, 302_500,
];

/// Raw telemetry payload captured directly from a live AQW Flash session.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RawTelemetryBundle {
    pub username: String,
    #[serde(default)]
    pub obj_data: Option<Map<String, Value>>,
    #[serde(default)]
    pub factions: Option<Vec<Map<String, Value>>>,
    #[serde(default)]
    pub inventory: Option<Vec<Map<String, Value>>>,
    #[serde(default)]
    pub bank: Option<Vec<Map<String, Value>>>,
    #[serde(default)]
    pub house: Option<Vec<Map<String, Value>>>,
}

/// Capture timestamp and optional public Character Page badges supplied during normalization.
#[derive(Debug, Clone, Default)]
pub struct NormalizeOptions {
    pub captured_at: String,
    pub char_page_badges: Vec<String>,
    pub char_page_badge_details: Vec<CharPageBadge>,
}

fn coerce_bool(value: Option<&Value>) -> bool {
    match value {
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_i64() == Some(1) || n.as_u64() == Some(1),
        Some(Value::String(s)) => {
            let trimmed = s.trim();
            trimmed == "1" || trimmed.eq_ignore_ascii_case("true")
        }
        _ => false,
    }
}

fn coerce_i64(value: Option<&Value>) -> Option<i64> {
    match value {
        Some(Value::Number(n)) => n
            .as_i64()
            .or_else(|| n.as_u64().and_then(|u| i64::try_from(u).ok()))
            .or_else(|| {
                n.as_f64()
                    .filter(|v| v.is_finite())
                    .map(|v| v.trunc() as i64)
            }),
        Some(Value::String(s)) => {
            let trimmed = s.trim();
            if trimmed.is_empty() {
                None
            } else {
                trimmed.parse::<i64>().ok().or_else(|| {
                    trimmed
                        .parse::<f64>()
                        .ok()
                        .filter(|v| v.is_finite())
                        .map(|v| v.trunc() as i64)
                })
            }
        }
        _ => None,
    }
}

fn coerce_u16(value: Option<&Value>) -> Option<u16> {
    coerce_i64(value).and_then(|v| u16::try_from(v).ok())
}

fn coerce_u8(value: Option<&Value>) -> Option<u8> {
    coerce_i64(value).and_then(|v| u8::try_from(v).ok())
}

fn coerce_string(value: Option<&Value>) -> Option<String> {
    match value {
        Some(Value::String(s)) if !s.is_empty() => Some(s.clone()),
        _ => None,
    }
}

fn normalize_slot(value: Option<&Value>) -> EquipmentSlot {
    match value.and_then(Value::as_str) {
        Some("Weapon") => EquipmentSlot::Weapon,
        Some("ar") => EquipmentSlot::Class,
        Some("co") => EquipmentSlot::Armor,
        Some("he") => EquipmentSlot::Helm,
        Some("ba") => EquipmentSlot::Cape,
        Some("pe") => EquipmentSlot::Pet,
        Some("am") => EquipmentSlot::Amulet,
        Some("mi") => EquipmentSlot::Misc,
        _ => EquipmentSlot::None,
    }
}

const fn is_enhanceable_slot(slot: EquipmentSlot) -> bool {
    matches!(
        slot,
        EquipmentSlot::Class | EquipmentSlot::Weapon | EquipmentSlot::Helm | EquipmentSlot::Cape
    )
}

fn calculate_class_rank(cp: i64) -> u8 {
    let mut rank = 1_u8;
    for (idx, &threshold) in CLASS_RANK_THRESHOLDS.iter().enumerate() {
        if cp >= threshold {
            rank = (idx + 1) as u8;
        }
    }
    rank
}

fn parse_boost_category(key: &str) -> Option<BoostCategory> {
    match key {
        "dmgall" => Some(BoostCategory::DmgAll),
        "undead" => Some(BoostCategory::Undead),
        "dragonkin" => Some(BoostCategory::Dragonkin),
        "chaos" => Some(BoostCategory::Chaos),
        "elemental" => Some(BoostCategory::Elemental),
        "human" => Some(BoostCategory::Human),
        "orc" => Some(BoostCategory::Orc),
        "drakath" => Some(BoostCategory::Drakath),
        "exp" => Some(BoostCategory::Exp),
        "cp" => Some(BoostCategory::Cp),
        "rep" => Some(BoostCategory::Rep),
        "gold" => Some(BoostCategory::Gold),
        _ => None,
    }
}

fn parse_boosts(raw_meta: Option<&str>) -> BoostMap {
    let mut boosts = BoostMap::new();
    let Some(meta) = raw_meta else {
        return boosts;
    };
    if meta.trim().is_empty() {
        return boosts;
    }

    for segment in meta.split(',') {
        let Some((raw_key, raw_val)) = segment.split_once(':') else {
            continue;
        };
        let key_lower = raw_key.trim().to_ascii_lowercase();
        let Some(category) = parse_boost_category(&key_lower) else {
            continue;
        };
        if let Ok(multiplier) = raw_val.trim().parse::<f64>()
            && multiplier.is_finite()
            && multiplier > 1.0
        {
            boosts.insert(category, multiplier);
        }
    }
    boosts
}

fn normalize_item(raw: &Map<String, Value>, location: ItemLocation) -> Option<NormalizedItem> {
    let name = coerce_string(raw.get("sName"))?;
    let item_id = coerce_i64(raw.get("ItemID"))?;

    let slot = normalize_slot(raw.get("sES"));
    let item_type = coerce_string(raw.get("sType")).unwrap_or_else(|| "Unknown".to_string());
    let enhanceable = is_enhanceable_slot(slot);
    let quantity = coerce_i64(raw.get("iQty")).unwrap_or(1);
    let max_stack = coerce_i64(raw.get("iStk")).unwrap_or(1);
    let enh_id = coerce_i64(raw.get("EnhID")).filter(|&id| id > 0);
    let enh_level = if enhanceable {
        coerce_u16(raw.get("EnhLvl"))
    } else {
        None
    };
    let enh_pattern_id = if enhanceable {
        coerce_u16(raw.get("EnhPatternID"))
    } else {
        None
    };
    let proc_id = if enhanceable {
        coerce_u16(raw.get("ProcID")).filter(|&id| id > 0)
    } else {
        None
    };
    let raw_meta = coerce_string(raw.get("sMeta"));
    let boosts = parse_boosts(raw_meta.as_deref());

    let (class_points, class_rank) = if slot == EquipmentSlot::Class || item_type == "Class" {
        (Some(quantity), Some(calculate_class_rank(quantity)))
    } else {
        (None, None)
    };

    Some(NormalizedItem {
        item_id,
        char_item_id: coerce_i64(raw.get("CharItemID")),
        name,
        slot,
        item_type,
        location,
        is_ac: coerce_bool(raw.get("bCoins")),
        is_member_only: coerce_bool(raw.get("bUpg")),
        is_equipped: location == ItemLocation::Inventory && coerce_bool(raw.get("bEquip")),
        quantity,
        max_stack,
        class_points,
        class_rank,
        enhanceable,
        enh_id,
        enh_level,
        enh_pattern_id,
        proc_id,
        boosts,
        raw_meta,
    })
}

fn normalize_factions(raw_list: &[Map<String, Value>]) -> Vec<NormalizedFaction> {
    let mut result = Vec::with_capacity(raw_list.len());
    for raw in raw_list {
        let Some(faction_id) = coerce_i64(raw.get("FactionID")) else {
            continue;
        };
        let Some(name) = coerce_string(raw.get("sName")) else {
            continue;
        };
        result.push(NormalizedFaction {
            faction_id,
            name,
            rank: coerce_u8(raw.get("iRank")).unwrap_or(1),
            rep: coerce_i64(raw.get("iRep")).unwrap_or(0),
        });
    }
    result
}

/// Normalizes a raw AQW Flash telemetry bundle into a clean [`NormalizedSnapshot`].
pub fn normalize_telemetry(
    raw: &RawTelemetryBundle,
    options: &NormalizeOptions,
) -> NormalizedSnapshot {
    let mut missing_sources = Vec::new();
    if raw.obj_data.is_none() {
        missing_sources.push(TelemetrySource::Objdata);
    }
    if raw.factions.is_none() {
        missing_sources.push(TelemetrySource::Factions);
    }
    if raw.inventory.is_none() {
        missing_sources.push(TelemetrySource::Inventory);
    }
    if raw.bank.is_none() {
        missing_sources.push(TelemetrySource::Bank);
    }
    if raw.house.is_none() {
        missing_sources.push(TelemetrySource::House);
    }

    let mut items = Vec::new();
    if let Some(inv) = &raw.inventory {
        items.extend(
            inv.iter()
                .filter_map(|e| normalize_item(e, ItemLocation::Inventory)),
        );
    }
    if let Some(bank) = &raw.bank {
        items.extend(
            bank.iter()
                .filter_map(|e| normalize_item(e, ItemLocation::Bank)),
        );
    }
    if let Some(house) = &raw.house {
        items.extend(
            house
                .iter()
                .filter_map(|e| normalize_item(e, ItemLocation::House)),
        );
    }

    let level = raw
        .obj_data
        .as_ref()
        .and_then(|o| coerce_u16(o.get("intLevel")));
    let gold = raw
        .obj_data
        .as_ref()
        .and_then(|o| coerce_i64(o.get("intGold")));
    let acs = raw
        .obj_data
        .as_ref()
        .and_then(|o| coerce_i64(o.get("intCoins")));
    let is_member = raw
        .obj_data
        .as_ref()
        .and_then(|o| coerce_i64(o.get("iUpgDays")))
        .map(|days| days > 0);
    let created_at = raw
        .obj_data
        .as_ref()
        .and_then(|o| coerce_string(o.get("dCreated")));

    let factions = raw
        .factions
        .as_deref()
        .map(normalize_factions)
        .unwrap_or_default();

    NormalizedSnapshot {
        schema_version: 1,
        username: raw.username.to_ascii_lowercase(),
        captured_at: options.captured_at.clone(),
        level,
        gold,
        acs,
        is_member,
        created_at,
        char_page_badges: options.char_page_badges.clone(),
        char_page_badge_details: options.char_page_badge_details.clone(),
        missing_sources,
        items,
        factions,
    }
}

/// Computes deterministic progression deltas between two dated [`NormalizedSnapshot`] records.
pub fn diff_snapshots(previous: &NormalizedSnapshot, current: &NormalizedSnapshot) -> SnapshotDiff {
    let items_complete = !previous
        .missing_sources
        .contains(&TelemetrySource::Inventory)
        && !current
            .missing_sources
            .contains(&TelemetrySource::Inventory)
        && !previous.missing_sources.contains(&TelemetrySource::Bank)
        && !current.missing_sources.contains(&TelemetrySource::Bank);
    let factions_complete = !previous
        .missing_sources
        .contains(&TelemetrySource::Factions)
        && !current.missing_sources.contains(&TelemetrySource::Factions);

    let mut new_classes = Vec::new();
    let mut ranked_up_classes = Vec::new();
    let mut new_boost_items = Vec::new();
    let mut enh_level_upgrades = Vec::new();

    if items_complete {
        let mut prev_classes: HashMap<String, &NormalizedItem> = HashMap::new();
        let mut prev_boost_names: HashSet<String> = HashSet::new();
        let mut prev_enh_levels: HashMap<String, u16> = HashMap::new();

        for item in &previous.items {
            let key = item.name.to_ascii_lowercase();
            if item.slot == EquipmentSlot::Class {
                prev_classes.insert(key.clone(), item);
            }
            if !item.boosts.is_empty() {
                prev_boost_names.insert(key.clone());
            }
            if item.enhanceable
                && let Some(enh_lvl) = item.enh_level
            {
                prev_enh_levels
                    .entry(key)
                    .and_modify(|existing| {
                        if enh_lvl > *existing {
                            *existing = enh_lvl;
                        }
                    })
                    .or_insert(enh_lvl);
            }
        }

        let mut seen_new_classes: HashSet<String> = HashSet::new();
        let mut seen_ranked_up: HashSet<String> = HashSet::new();
        let mut seen_new_boosts: HashSet<String> = HashSet::new();
        let mut seen_enh_upgrades: HashSet<String> = HashSet::new();

        for item in &current.items {
            let key = item.name.to_ascii_lowercase();
            if item.slot == EquipmentSlot::Class {
                match prev_classes.get(&key) {
                    None => {
                        if seen_new_classes.insert(key.clone()) {
                            new_classes.push(item.name.clone());
                        }
                    }
                    Some(old_cls) => {
                        if let (Some(from_rank), Some(to_rank)) =
                            (old_cls.class_rank, item.class_rank)
                            && to_rank > from_rank
                            && seen_ranked_up.insert(key.clone())
                        {
                            ranked_up_classes.push(RankUpgrade {
                                name: item.name.clone(),
                                from_rank,
                                to_rank,
                            });
                        }
                    }
                }
            }

            if !item.boosts.is_empty()
                && !prev_boost_names.contains(&key)
                && seen_new_boosts.insert(key.clone())
            {
                new_boost_items.push(item.name.clone());
            }

            if item.enhanceable
                && let Some(curr_lvl) = item.enh_level
                && !seen_enh_upgrades.contains(&key)
                && let Some(&prev_lvl) = prev_enh_levels.get(&key)
                && curr_lvl > prev_lvl
            {
                seen_enh_upgrades.insert(key);
                enh_level_upgrades.push(EnhLevelUpgrade {
                    name: item.name.clone(),
                    from_level: prev_lvl,
                    to_level: curr_lvl,
                });
            }
        }
    }

    let mut rep_rank_ups = Vec::new();
    if factions_complete {
        let prev_faction_ranks: HashMap<String, u8> = previous
            .factions
            .iter()
            .map(|f| (f.name.to_ascii_lowercase(), f.rank))
            .collect();

        let mut seen_rep: HashSet<String> = HashSet::new();
        for faction in &current.factions {
            let key = faction.name.to_ascii_lowercase();
            let old_rank = prev_faction_ranks.get(&key).copied().unwrap_or(0);
            if faction.rank > old_rank && seen_rep.insert(key) {
                rep_rank_ups.push(RankUpgrade {
                    name: faction.name.clone(),
                    from_rank: old_rank,
                    to_rank: faction.rank,
                });
            }
        }
    }

    SnapshotDiff {
        previous_captured_at: previous.captured_at.clone(),
        current_captured_at: current.captured_at.clone(),
        level_delta: match (previous.level, current.level) {
            (Some(p), Some(c)) => Some(i32::from(c) - i32::from(p)),
            _ => None,
        },
        gold_delta: match (previous.gold, current.gold) {
            (Some(p), Some(c)) => Some(c - p),
            _ => None,
        },
        acs_delta: match (previous.acs, current.acs) {
            (Some(p), Some(c)) => Some(c - p),
            _ => None,
        },
        new_classes,
        ranked_up_classes,
        new_boost_items,
        rep_rank_ups,
        enh_level_upgrades,
    }
}
