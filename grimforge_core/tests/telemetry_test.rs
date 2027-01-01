use grimforge_core::{
    BoostCategory, EquipmentSlot, ItemLocation, NormalizeOptions, RawTelemetryBundle,
    TelemetrySource, diff_snapshots, normalize_telemetry,
};
use serde_json::{Value, json};
use std::collections::BTreeMap;

const VETERAN_FIXTURE: &str = include_str!("../../tests/fixtures/veteran-mid.raw.json");
const PARTIAL_FIXTURE: &str = include_str!("../../tests/fixtures/partial-telemetry.raw.json");

fn load_fixture_parts(raw_json: &str) -> (RawTelemetryBundle, NormalizeOptions) {
    let v: Value = serde_json::from_str(raw_json).expect("fixture JSON must parse");
    let bundle: RawTelemetryBundle =
        serde_json::from_value(v.clone()).expect("fixture bundle must deserialize");
    let captured_at = v["capturedAt"]
        .as_str()
        .expect("fixture capturedAt")
        .to_string();
    let char_page_badges = v["charPageBadges"]
        .as_array()
        .map(|arr| {
            arr.iter()
                .filter_map(|x| x.as_str().map(ToOwned::to_owned))
                .collect()
        })
        .unwrap_or_default();
    (
        bundle,
        NormalizeOptions {
            captured_at,
            char_page_badges,
            char_page_badge_details: Vec::new(),
        },
    )
}

#[test]
fn normalizes_aqw_flash_quirks_enhanceable_slots_class_ranks_and_smeta_traps() {
    let (bundle, opts) = load_fixture_parts(VETERAN_FIXTURE);
    let snapshot = normalize_telemetry(&bundle, &opts);

    assert_eq!(snapshot.username, "hero_alpha");
    assert_eq!(snapshot.level, Some(92));
    assert_eq!(snapshot.gold, Some(4_500_000));
    assert_eq!(snapshot.acs, Some(1250));
    assert!(snapshot.missing_sources.is_empty());

    let arch_fiend = snapshot
        .items
        .iter()
        .find(|i| i.name == "ArchFiend")
        .expect("ArchFiend present");
    assert_eq!(arch_fiend.slot, EquipmentSlot::Class);
    assert_eq!(arch_fiend.location, ItemLocation::Inventory);
    assert!(arch_fiend.is_ac);
    assert!(arch_fiend.is_equipped);
    assert!(arch_fiend.enhanceable);
    assert_eq!(arch_fiend.enh_level, Some(68));
    assert_eq!(arch_fiend.enh_pattern_id, Some(6));
    assert_eq!(arch_fiend.class_points, Some(78_509));
    assert_eq!(arch_fiend.class_rank, Some(7));
    assert!(arch_fiend.boosts.is_empty());

    let vhl = snapshot
        .items
        .iter()
        .find(|i| i.name == "Void Highlord")
        .expect("VHL present");
    assert_eq!(vhl.class_rank, Some(10));
    assert!(!vhl.is_equipped);

    let armor_of_awe = snapshot
        .items
        .iter()
        .find(|i| i.name == "Armor of Awe")
        .expect("Armor of Awe present");
    assert_eq!(armor_of_awe.slot, EquipmentSlot::Armor);
    assert!(!armor_of_awe.enhanceable);
    let expected_awe_boosts = BTreeMap::from([
        (BoostCategory::Exp, 1.25),
        (BoostCategory::Cp, 1.25),
        (BoostCategory::Rep, 1.25),
        (BoostCategory::Gold, 1.25),
    ]);
    assert_eq!(armor_of_awe.boosts, expected_awe_boosts);

    let doom_mage = snapshot
        .items
        .iter()
        .find(|i| i.name == "DoomMage Helmet")
        .expect("DoomMage Helmet present");
    assert_eq!(doom_mage.location, ItemLocation::Bank);
    assert_eq!(
        doom_mage.boosts,
        BTreeMap::from([(BoostCategory::Rep, 1.15)])
    );

    let spirit_orb = snapshot
        .items
        .iter()
        .find(|i| i.name == "Spirit Orb")
        .expect("Spirit Orb present");
    assert!(!spirit_orb.is_ac);
    assert!(!spirit_orb.enhanceable);
}

#[test]
fn gracefully_tolerates_partial_telemetry_dumps_without_throwing() {
    let (bundle, opts) = load_fixture_parts(PARTIAL_FIXTURE);
    let snapshot = normalize_telemetry(&bundle, &opts);

    assert_eq!(snapshot.level, None);
    assert_eq!(snapshot.created_at, None);
    assert_eq!(
        snapshot.missing_sources,
        vec![
            TelemetrySource::Objdata,
            TelemetrySource::Factions,
            TelemetrySource::House,
        ]
    );
    assert_eq!(snapshot.items.len(), 2);
    assert_eq!(snapshot.char_page_badges, vec!["7th Upholder"]);
}

#[test]
fn computes_progression_diffs_across_two_snapshots() {
    let (bundle, opts) = load_fixture_parts(VETERAN_FIXTURE);
    let prev = normalize_telemetry(
        &bundle,
        &NormalizeOptions {
            captured_at: "2026-12-15T00:00:00Z".to_string(),
            char_page_badges: opts.char_page_badges.clone(),
            char_page_badge_details: Vec::new(),
        },
    );

    let mut next_raw: Value = serde_json::from_str(VETERAN_FIXTURE).unwrap();
    next_raw["objData"]["intLevel"] = json!(100);
    next_raw["objData"]["intCoins"] = json!(2250);
    next_raw["factions"][2]["iRank"] = json!(10);
    for item in next_raw["inventory"].as_array_mut().unwrap() {
        if item["sName"] == "ArchFiend" {
            item["iQty"] = json!(302500);
            item["EnhLvl"] = json!(100);
        }
    }
    next_raw["inventory"].as_array_mut().unwrap().push(json!({
        "ItemID": 99001,
        "CharItemID": 999001,
        "sName": "Lord of Order",
        "sES": "ar",
        "sType": "Class",
        "sMeta": "4000",
        "bCoins": true,
        "bEquip": false,
        "bBank": false,
        "iQty": 900,
        "iStk": 302500,
        "EnhID": 52240,
        "EnhLvl": 100,
        "EnhPatternID": 9
    }));
    next_raw["inventory"].as_array_mut().unwrap().push(json!({
        "ItemID": 99002,
        "CharItemID": 999002,
        "sName": "Blades of Honor",
        "sES": "Weapon",
        "sType": "Sword",
        "sMeta": "dmgAll:1.25",
        "bCoins": true,
        "bEquip": false,
        "bBank": false,
        "iQty": 1,
        "iStk": 1,
        "EnhID": 52240,
        "EnhLvl": 100,
        "EnhPatternID": 9
    }));

    let next_bundle: RawTelemetryBundle = serde_json::from_value(next_raw).unwrap();
    let curr = normalize_telemetry(
        &next_bundle,
        &NormalizeOptions {
            captured_at: "2026-12-20T00:00:00Z".to_string(),
            char_page_badges: opts.char_page_badges,
            char_page_badge_details: Vec::new(),
        },
    );

    let diff = diff_snapshots(&prev, &curr);
    assert_eq!(diff.level_delta, Some(8));
    assert_eq!(diff.acs_delta, Some(1000));
    assert_eq!(diff.new_classes, vec!["Lord of Order"]);
    assert_eq!(diff.ranked_up_classes.len(), 1);
    assert_eq!(diff.ranked_up_classes[0].name, "ArchFiend");
    assert_eq!(diff.ranked_up_classes[0].from_rank, 7);
    assert_eq!(diff.ranked_up_classes[0].to_rank, 10);
    assert_eq!(diff.new_boost_items, vec!["Blades of Honor"]);
    assert_eq!(diff.rep_rank_ups.len(), 1);
    assert_eq!(diff.rep_rank_ups[0].name, "Blacksmithing");
    assert_eq!(diff.rep_rank_ups[0].from_rank, 4);
    assert_eq!(diff.rep_rank_ups[0].to_rank, 10);
    assert_eq!(diff.enh_level_upgrades.len(), 1);
    assert_eq!(diff.enh_level_upgrades[0].name, "ArchFiend");
    assert_eq!(diff.enh_level_upgrades[0].from_level, 68);
    assert_eq!(diff.enh_level_upgrades[0].to_level, 100);
}

#[test]
fn diff_snapshots_suppresses_false_positives_when_sources_are_missing() {
    let (partial_bundle, partial_opts) = load_fixture_parts(PARTIAL_FIXTURE);
    let (full_bundle, full_opts) = load_fixture_parts(VETERAN_FIXTURE);

    let prev = normalize_telemetry(&partial_bundle, &partial_opts);
    let curr = normalize_telemetry(&full_bundle, &full_opts);

    // `partial-telemetry.raw.json` is missing Factions, so rep_rank_ups must stay empty.
    let diff = diff_snapshots(&prev, &curr);
    assert!(diff.rep_rank_ups.is_empty());
}

#[test]
fn parses_official_orc_and_drakath_racial_boost_tags() {
    let raw = serde_json::json!({
        "username": "lore_tester",
        "objData": { "intLevel": 100 },
        "factions": [],
        "inventory": [
            {
                "ItemID": 777,
                "sName": "Drakath Slayer Blade",
                "sES": "Weapon",
                "sType": "Sword",
                "sMeta": "Orc:1.5,Drakath:1.75,dmgAll:1.25",
                "bCoins": 1,
                "bEquip": 0,
                "iQty": 1,
                "iStk": 1
            }
        ],
        "bank": [],
        "house": []
    });
    let bundle: RawTelemetryBundle = serde_json::from_value(raw).unwrap();
    let snap = normalize_telemetry(
        &bundle,
        &NormalizeOptions {
            captured_at: "2026-12-16T00:00:00Z".to_string(),
            char_page_badges: Vec::new(),
            char_page_badge_details: Vec::new(),
        },
    );
    let item = &snap.items[0];
    assert_eq!(item.boosts.get(&BoostCategory::Orc), Some(&1.5));
    assert_eq!(item.boosts.get(&BoostCategory::Drakath), Some(&1.75));
    assert_eq!(item.boosts.get(&BoostCategory::DmgAll), Some(&1.25));
}
