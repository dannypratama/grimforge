//! Pure Ultra War Room Consumables Advisor (`OSS-07`) & 1-Click Copy LFG formatter (`OSS-11`).
//!
//! Zero I/O, zero UI dependencies: evaluates live Inventory + Bank stocks against boss & class
//! consumable recommendations and formats ready-to-paste LFG callouts.

use crate::catalog::{
    ConsumableKind, GameCatalog, UltraBossEntry, UltraBossSlot, UltraConsumableSpec,
    UltraTauntChart,
};
use crate::types::{AccountPreferences, ItemLocation, NormalizedSnapshot};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

/// Live stock readiness for a single Ultra consumable.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConsumableStockStatus {
    /// Inventory stack meets or exceeds the safe threshold.
    Ready,
    /// Present in Inventory, but below the safe threshold (`< 10` Scroll/Potion, `< 3` Elixir/Tonic).
    LowStock,
    /// Zero in Inventory, but stocked in Bank (actionable 1-click Unbank).
    BankOnly,
    /// Zero in both Inventory and Bank.
    Missing,
}

/// Evaluated live stock for one recommended consumable.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EvaluatedConsumable {
    pub name: String,
    pub kind: ConsumableKind,
    pub required_for_taunt: bool,
    pub note: String,
    pub inv_qty: i64,
    pub bank_qty: i64,
    pub status: ConsumableStockStatus,
    pub can_unbank: bool,
}

/// Full consumables readiness summary for an Ultra Boss encounter.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UltraConsumablesReport {
    pub items: Vec<EvaluatedConsumable>,
    /// True when the boss requires taunting (`slots.any(|s| s.taunt)`) and `Scroll of Enrage` is missing from Inventory.
    pub critical_taunt_missing: bool,
    /// True when `Scroll of Enrage` is missing from Inventory but available in Bank.
    pub scroll_of_enrage_in_bank: bool,
}

/// Resolved active Ultra Boss strategy (either a named multi-comp variant or the default safe comp).
#[derive(Debug, Clone)]
pub struct ResolvedUltraComp<'a> {
    pub variant_id: Option<&'a str>,
    pub variant_name: &'a str,
    pub summary: &'a str,
    pub slots: &'a [UltraBossSlot],
    pub consumables: &'a [UltraConsumableSpec],
    pub taunt_charts: &'a [UltraTauntChart],
    pub is_default: bool,
}

/// Returns selectable `(id, name)` strategy options for an Ultra Boss (empty when single-comp only).
#[must_use]
pub fn ultra_variant_options(ultra: &UltraBossEntry) -> Vec<(&str, &str)> {
    ultra
        .variants
        .iter()
        .map(|v| (v.id.as_str(), v.name.as_str()))
        .collect()
}

/// Resolves an Ultra Boss strategy variant by `variant_id`, falling back to `variants[0]` or the
/// top-level default composition while inheriting boss-level consumables/taunt charts when empty.
#[must_use]
pub fn resolve_ultra_variant<'a>(
    ultra: &'a UltraBossEntry,
    variant_id: Option<&str>,
) -> ResolvedUltraComp<'a> {
    if !ultra.variants.is_empty() {
        let idx = variant_id
            .and_then(|id| ultra.variants.iter().position(|v| v.id == id))
            .unwrap_or(0);
        let variant = &ultra.variants[idx];
        let consumables = if variant.consumables.is_empty() {
            ultra.consumables.as_slice()
        } else {
            variant.consumables.as_slice()
        };
        let taunt_charts = if variant.taunt_charts.is_empty() {
            ultra.taunt_charts.as_slice()
        } else {
            variant.taunt_charts.as_slice()
        };
        return ResolvedUltraComp {
            variant_id: Some(variant.id.as_str()),
            variant_name: variant.name.as_str(),
            summary: variant.summary.as_str(),
            slots: variant.slots.as_slice(),
            consumables,
            taunt_charts,
            is_default: idx == 0,
        };
    }

    ResolvedUltraComp {
        variant_id: None,
        variant_name: "Default",
        summary: ultra.key_mechanics.as_str(),
        slots: ultra.slots.as_slice(),
        consumables: ultra.consumables.as_slice(),
        taunt_charts: ultra.taunt_charts.as_slice(),
        is_default: true,
    }
}

/// Evaluates live Inventory + Bank stock for an Ultra Boss's consumables (merged with active class consumables).
#[must_use]
pub fn evaluate_ultra_consumables(
    ultra: &UltraBossEntry,
    catalog: &GameCatalog,
    snapshot: Option<&NormalizedSnapshot>,
    active_class_name: Option<&str>,
) -> UltraConsumablesReport {
    evaluate_ultra_consumables_for_comp(
        ultra.slots.as_slice(),
        ultra.consumables.as_slice(),
        catalog,
        snapshot,
        active_class_name,
    )
}

/// Evaluates live Inventory + Bank stock for any resolved Ultra strategy composition.
#[must_use]
pub fn evaluate_ultra_consumables_for_comp(
    slots: &[UltraBossSlot],
    base_consumables: &[UltraConsumableSpec],
    catalog: &GameCatalog,
    snapshot: Option<&NormalizedSnapshot>,
    active_class_name: Option<&str>,
) -> UltraConsumablesReport {
    let mut inv_counts: HashMap<String, i64> = HashMap::new();
    let mut bank_counts: HashMap<String, i64> = HashMap::new();

    if let Some(snap) = snapshot {
        for item in &snap.items {
            let key = item.name.trim().to_ascii_lowercase();
            if key.is_empty() {
                continue;
            }
            let qty = item.quantity.max(0);
            match item.location {
                ItemLocation::Inventory => {
                    *inv_counts.entry(key).or_insert(0) += qty;
                }
                ItemLocation::Bank => {
                    *bank_counts.entry(key).or_insert(0) += qty;
                }
                ItemLocation::House => {}
            }
        }
    }

    let mut seen: HashSet<String> = HashSet::new();
    let mut specs: Vec<(String, ConsumableKind, bool, String)> = Vec::new();

    for c in base_consumables {
        let key = c.name.trim().to_ascii_lowercase();
        if !key.is_empty() && seen.insert(key) {
            specs.push((c.name.clone(), c.kind, c.required_for_taunt, c.note.clone()));
        }
    }

    // Merge active class's Ultra/Solo consumable suggestions (deduplicated).
    if let Some(cls_name) = active_class_name.map(str::trim).filter(|s| !s.is_empty())
        && let Some(cls_entry) = catalog
            .classes
            .classes
            .iter()
            .find(|c| c.name.eq_ignore_ascii_case(cls_name))
        && let Some(cls_cons) = &cls_entry.consumables
    {
        for (opt_name, kind, label) in [
            (&cls_cons.elixir, ConsumableKind::Elixir, "Class elixir"),
            (&cls_cons.tonic, ConsumableKind::Tonic, "Class tonic"),
            (&cls_cons.potion, ConsumableKind::Potion, "Class potion"),
        ] {
            if let Some(name) = opt_name {
                let key = name.trim().to_ascii_lowercase();
                if !key.is_empty() && seen.insert(key) {
                    let resolved_kind = if name.to_ascii_lowercase().contains("scroll") {
                        ConsumableKind::Scroll
                    } else {
                        kind
                    };
                    specs.push((
                        name.clone(),
                        resolved_kind,
                        name.eq_ignore_ascii_case("Scroll of Enrage")
                            && slots.iter().any(|s| s.taunt),
                        format!("{label} for {}", cls_entry.name),
                    ));
                }
            }
        }
    }

    let items: Vec<EvaluatedConsumable> = specs
        .into_iter()
        .map(|(name, kind, required_for_taunt, note)| {
            let key = name.trim().to_ascii_lowercase();
            let inv_qty = inv_counts.get(&key).copied().unwrap_or(0);
            let bank_qty = bank_counts.get(&key).copied().unwrap_or(0);
            let threshold = kind.low_stock_threshold();
            let status = if inv_qty >= threshold {
                ConsumableStockStatus::Ready
            } else if inv_qty > 0 {
                ConsumableStockStatus::LowStock
            } else if bank_qty > 0 {
                ConsumableStockStatus::BankOnly
            } else {
                ConsumableStockStatus::Missing
            };
            let can_unbank = bank_qty > 0 && status != ConsumableStockStatus::Ready;
            EvaluatedConsumable {
                name,
                kind,
                required_for_taunt,
                note,
                inv_qty,
                bank_qty,
                status,
                can_unbank,
            }
        })
        .collect();

    let boss_needs_taunt = slots.iter().any(|s| s.taunt);
    let enrage_inv = inv_counts.get("scroll of enrage").copied().unwrap_or(0);
    let enrage_bank = bank_counts.get("scroll of enrage").copied().unwrap_or(0);
    let critical_taunt_missing = boss_needs_taunt && snapshot.is_some() && enrage_inv == 0;
    let scroll_of_enrage_in_bank = critical_taunt_missing && enrage_bank > 0;

    UltraConsumablesReport {
        items,
        critical_taunt_missing,
        scroll_of_enrage_in_bank,
    }
}

/// Returns initial LFG checkbox states for `ultra.slots`, auto-checking the slot matching `active_class`.
#[must_use]
pub fn detect_default_filled_slots(
    ultra: &UltraBossEntry,
    active_class: Option<&str>,
) -> Vec<bool> {
    detect_default_filled_slots_for_slots(ultra.slots.as_slice(), active_class)
}

/// Returns initial LFG checkbox states for any slice of Ultra slots, auto-checking the matching class.
#[must_use]
pub fn detect_default_filled_slots_for_slots(
    slots: &[UltraBossSlot],
    active_class: Option<&str>,
) -> Vec<bool> {
    let mut filled = vec![false; slots.len()];
    let Some(active) = active_class.map(str::trim).filter(|s| !s.is_empty()) else {
        return filled;
    };
    for (idx, slot) in slots.iter().enumerate() {
        if slot.class_name.eq_ignore_ascii_case(active) {
            filled[idx] = true;
            break;
        }
    }
    filled
}

/// Short AQW LFG abbreviation for common Ultra classes.
#[must_use]
pub fn abbreviate_class_name(name: &str) -> String {
    match name.trim().to_ascii_lowercase().as_str() {
        "legion revenant" => "LR".to_string(),
        "lord of order" => "LoO".to_string(),
        "archpaladin" => "AP".to_string(),
        "stonecrusher" => "SC".to_string(),
        "chaos avenger" => "CAV".to_string(),
        "verus doomknight" => "VDK".to_string(),
        "dragon of time" => "DoT".to_string(),
        "lightcaster" => "LC".to_string(),
        "legion doomknight" => "LDK".to_string(),
        "void highlord" => "VHL".to_string(),
        "arcana invoker" => "AI".to_string(),
        "chrono shadowhunter" => "CSH".to_string(),
        "quantum chronomancer" => "QCM".to_string(),
        "obsidian paladin chronomancer" => "PCM".to_string(),
        _ => name.trim().to_string(),
    }
}

/// Inputs for formatting a 1-click local LFG / SOS callout (`OSS-11`).
pub struct LfgCalloutInput<'a> {
    pub ultra: &'a UltraBossEntry,
    pub live_server: Option<&'a str>,
    pub preferences: &'a AccountPreferences,
    pub live_map: Option<&'a str>,
    pub live_room_id: Option<i64>,
    pub active_class: Option<&'a str>,
    pub level: Option<u16>,
    pub filled_slots: &'a [bool],
}

/// Formats a clean, ready-to-paste LFG callout for Discord / guild / in-game chat.
#[must_use]
pub fn format_lfg_callout(input: &LfgCalloutInput<'_>) -> String {
    format_lfg_callout_for_comp(input, input.ultra.slots.as_slice(), None)
}

/// Formats a clean LFG callout for a specific Ultra strategy variant (appends `[Variant]` when non-default).
#[must_use]
pub fn format_lfg_callout_for_comp(
    input: &LfgCalloutInput<'_>,
    slots: &[UltraBossSlot],
    variant_label: Option<&str>,
) -> String {
    let server = input
        .live_server
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .or_else(|| {
            let pref = input.preferences.preferred_server.trim();
            (!pref.is_empty()).then_some(pref)
        })
        .unwrap_or("Artix");

    let on_ultra_map = input
        .live_map
        .map(str::trim)
        .is_some_and(|m| m.eq_ignore_ascii_case(&input.ultra.map));
    let join_cmd = match (on_ultra_map, input.live_room_id) {
        (true, Some(room_id)) if room_id > 0 => format!("/join {}-{room_id}", input.ultra.map),
        _ => format!("/join {}", input.ultra.map),
    };

    let have_class = input
        .active_class
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("Flex");
    let have_part = match input.level {
        Some(lv) if lv > 0 => format!("{have_class} (Lv {lv})"),
        _ => have_class.to_string(),
    };

    let missing_roles: Vec<String> = slots
        .iter()
        .enumerate()
        .filter(|(idx, _)| !input.filled_slots.get(*idx).copied().unwrap_or(false))
        .map(|(_, slot)| abbreviate_class_name(&slot.class_name))
        .collect();

    let need_part = if missing_roles.is_empty() {
        "Full Party Ready".to_string()
    } else {
        format!("Need: {}", missing_roles.join(", "))
    };

    let boss_title = match variant_label.map(str::trim).filter(|s| !s.is_empty()) {
        Some(lbl) => format!("{} [{lbl}]", input.ultra.name),
        None => input.ultra.name.clone(),
    };

    format!("[LFG] {boss_title} | {server} | {join_cmd} | Have: {have_part} | {need_part}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::embedded_catalog;
    use crate::types::{BoostMap, EquipmentSlot, NormalizedItem};

    fn make_consumable(name: &str, location: ItemLocation, qty: i64) -> NormalizedItem {
        NormalizedItem {
            item_id: 10,
            char_item_id: None,
            name: name.to_string(),
            slot: EquipmentSlot::None,
            item_type: "Item".to_string(),
            location,
            is_ac: false,
            is_member_only: false,
            is_equipped: false,
            quantity: qty,
            max_stack: 100,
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
    fn evaluates_consumable_statuses_ready_low_bank_missing_and_taunt_warning() {
        let catalog = embedded_catalog().unwrap();
        let speaker = catalog
            .ultras
            .ultras
            .iter()
            .find(|u| u.id == "ultra-speaker")
            .unwrap();

        let snap = NormalizedSnapshot {
            schema_version: 1,
            username: "ultra_hero".to_string(),
            captured_at: "2026-12-16T00:00:00Z".to_string(),
            level: Some(100),
            gold: Some(5_000_000),
            acs: Some(1_000),
            is_member: Some(false),
            created_at: None,
            char_page_badges: Vec::new(),
            char_page_badge_details: Vec::new(),
            missing_sources: Vec::new(),
            items: vec![
                // Scroll of Enrage only in Bank -> BankOnly + critical_taunt_missing + scroll_of_enrage_in_bank!
                make_consumable("Scroll of Enrage", ItemLocation::Bank, 45),
                // Fate Tonic: 2 in Inv (< 3 threshold) -> LowStock!
                make_consumable("Fate Tonic", ItemLocation::Inventory, 2),
                // Sage Tonic: 10 in Inv (>= 3 threshold) -> Ready!
                make_consumable("Sage Tonic", ItemLocation::Inventory, 10),
                // Potent Malevolence Elixir: missing completely -> Missing!
            ],
            factions: Vec::new(),
        };

        let report = evaluate_ultra_consumables(speaker, catalog, Some(&snap), Some("ArchPaladin"));
        assert!(report.critical_taunt_missing);
        assert!(report.scroll_of_enrage_in_bank);

        let enrage = report
            .items
            .iter()
            .find(|i| i.name == "Scroll of Enrage")
            .unwrap();
        assert_eq!(enrage.status, ConsumableStockStatus::BankOnly);
        assert!(enrage.can_unbank);
        assert_eq!(enrage.bank_qty, 45);

        let fate = report
            .items
            .iter()
            .find(|i| i.name == "Fate Tonic")
            .unwrap();
        assert_eq!(fate.status, ConsumableStockStatus::LowStock);

        let sage = report
            .items
            .iter()
            .find(|i| i.name == "Sage Tonic")
            .unwrap();
        assert_eq!(sage.status, ConsumableStockStatus::Ready);

        let mal = report
            .items
            .iter()
            .find(|i| i.name == "Potent Malevolence Elixir")
            .unwrap();
        assert_eq!(mal.status, ConsumableStockStatus::Missing);
    }

    #[test]
    fn formats_lfg_callout_with_auto_checked_role_room_id_and_server_fallback() {
        let catalog = embedded_catalog().unwrap();
        let speaker = catalog
            .ultras
            .ultras
            .iter()
            .find(|u| u.id == "ultra-speaker")
            .unwrap();

        let filled = detect_default_filled_slots(speaker, Some("ArchPaladin"));
        assert_eq!(filled, vec![false, true, false, false]);

        let mut prefs = AccountPreferences::for_username("hero");
        prefs.preferred_server = "Artix".to_string();

        // On Ultra map with roomId & missing live server -> falls back to preferred_server and includes roomId.
        let callout = format_lfg_callout(&LfgCalloutInput {
            ultra: speaker,
            live_server: None,
            preferences: &prefs,
            live_map: Some("ultraspeaker"),
            live_room_id: Some(1234),
            active_class: Some("ArchPaladin"),
            level: Some(100),
            filled_slots: &filled,
        });
        assert_eq!(
            callout,
            "[LFG] Ultra First Speaker | Artix | /join ultraspeaker-1234 | Have: ArchPaladin (Lv 100) | Need: LR, LoO, VDK"
        );

        // Off-map falls back cleanly to `/join ultraspeaker` without bogus roomId.
        let off_map = format_lfg_callout(&LfgCalloutInput {
            ultra: speaker,
            live_server: Some("Yorumi"),
            preferences: &prefs,
            live_map: Some("battleon"),
            live_room_id: Some(9999),
            active_class: Some("ArchPaladin"),
            level: Some(100),
            filled_slots: &filled,
        });
        assert_eq!(
            off_map,
            "[LFG] Ultra First Speaker | Yorumi | /join ultraspeaker | Have: ArchPaladin (Lv 100) | Need: LR, LoO, VDK"
        );
    }

    #[test]
    fn resolves_multi_comp_variants_and_formats_variant_lfg() {
        let catalog = embedded_catalog().unwrap();
        let speaker = catalog
            .ultras
            .ultras
            .iter()
            .find(|u| u.id == "ultra-speaker")
            .unwrap();
        let opts = ultra_variant_options(speaker);
        assert_eq!(opts.len(), 4);

        let default_comp = resolve_ultra_variant(speaker, None);
        assert!(default_comp.is_default);
        assert_eq!(default_comp.variant_id, Some("4-taunt"));
        assert_eq!(default_comp.taunt_charts.len(), speaker.taunt_charts.len());

        let speed_comp = resolve_ultra_variant(speaker, Some("1.5-taunt"));
        assert!(!speed_comp.is_default);
        assert_eq!(speed_comp.variant_name, "1.5-Taunt Speed");
        assert_eq!(speed_comp.slots.len(), 4);
        assert_eq!(speed_comp.taunt_charts.len(), 1);
        assert!(
            speed_comp.taunt_charts[0]
                .name
                .contains("1.5-Taunt Red-Zone")
        );

        let filled = detect_default_filled_slots_for_slots(speed_comp.slots, Some("ArchPaladin"));
        assert_eq!(filled, vec![true, false, false, false]);
        let prefs = AccountPreferences::for_username("hero");
        let lfg = format_lfg_callout_for_comp(
            &LfgCalloutInput {
                ultra: speaker,
                live_server: Some("Artix"),
                preferences: &prefs,
                live_map: Some("ultraspeaker"),
                live_room_id: Some(777),
                active_class: Some("ArchPaladin"),
                level: Some(100),
                filled_slots: &filled,
            },
            speed_comp.slots,
            Some(speed_comp.variant_name),
        );
        assert!(lfg.contains("[1.5-Taunt Speed]"));
        assert!(lfg.contains("Chrono ShadowSlayer"));
    }
}
