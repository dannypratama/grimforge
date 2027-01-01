use grimforge_core::{
    AccountPreferences, BoostCategory, BotAdaptContext, EquipmentSlot, GameCatalog, GearSlot,
    ItemLocation, MissionCategory, MissionSpec, MissionStep, NormalizeOptions, NormalizedItem,
    NormalizedSnapshot, PlanEnhancementsInput, PresetKey, Provenance, ProvenanceSource,
    RawTelemetryBundle, RoleKey, SolveLoadoutsInput, compile_mission_spec,
    detect_unlocked_forge_from_snapshot, load_embedded_catalog, normalize_telemetry,
    parse_and_compile_ai_plan, plan_enhancements, solve_loadouts, validate_gbot,
};
use serde_json::Value;
use std::collections::BTreeMap;

const VETERAN_FIXTURE: &str = include_str!("../../tests/fixtures/veteran-mid.raw.json");

fn load_veteran_snapshot() -> (NormalizedSnapshot, AccountPreferences) {
    let v: Value = serde_json::from_str(VETERAN_FIXTURE).expect("valid veteran fixture");
    let bundle: RawTelemetryBundle =
        serde_json::from_value(v.clone()).expect("valid raw telemetry bundle");
    let snapshot = normalize_telemetry(
        &bundle,
        &NormalizeOptions {
            captured_at: v["capturedAt"].as_str().unwrap_or("2026-12-31").to_string(),
            char_page_badges: v["charPageBadges"]
                .as_array()
                .map(|a| {
                    a.iter()
                        .filter_map(|x| x.as_str().map(ToOwned::to_owned))
                        .collect()
                })
                .unwrap_or_default(),
            char_page_badge_details: Vec::new(),
        },
    );
    let prefs = AccountPreferences::for_username(bundle.username);
    (snapshot, prefs)
}

fn synthetic_item(
    name: &str,
    slot: EquipmentSlot,
    boosts: &[(BoostCategory, f64)],
    enh_pattern_id: Option<u16>,
    enh_lvl: u16,
    proc_id: Option<u16>,
) -> NormalizedItem {
    let item_type = match slot {
        EquipmentSlot::Class => "Class",
        EquipmentSlot::Weapon => "Sword",
        EquipmentSlot::Armor => "Armor",
        EquipmentSlot::Helm => "Helm",
        EquipmentSlot::Cape => "Cape",
        EquipmentSlot::Pet => "Pet",
        _ => "Item",
    };
    let enhanceable = matches!(
        slot,
        EquipmentSlot::Class | EquipmentSlot::Weapon | EquipmentSlot::Helm | EquipmentSlot::Cape
    );
    let mut boost_map = BTreeMap::new();
    for &(cat, val) in boosts {
        boost_map.insert(cat, val);
    }
    NormalizedItem {
        item_id: 1,
        char_item_id: Some(1),
        name: name.to_string(),
        slot,
        item_type: item_type.to_string(),
        location: ItemLocation::Inventory,
        is_ac: true,
        is_member_only: false,
        is_equipped: false,
        quantity: 1,
        max_stack: 1,
        class_points: if slot == EquipmentSlot::Class {
            Some(302_500)
        } else {
            None
        },
        class_rank: if slot == EquipmentSlot::Class {
            Some(10)
        } else {
            None
        },
        enhanceable,
        enh_id: Some(1),
        enh_level: enhanceable.then_some(enh_lvl),
        enh_pattern_id: if enhanceable { enh_pattern_id } else { None },
        proc_id: if enhanceable { proc_id } else { None },
        boosts: boost_map,
        raw_meta: None,
    }
}

#[test]
fn five_slot_loadout_solver_fills_all_five_slots_with_complementary_boosts() {
    let catalog = load_embedded_catalog().expect("embedded catalog");
    let (mut snapshot, prefs) = load_veteran_snapshot();
    snapshot.level = Some(100);
    // Wizard = pattern 6
    snapshot.items = vec![
        synthetic_item(
            "Legion Revenant",
            EquipmentSlot::Class,
            &[],
            Some(6),
            100,
            None,
        ),
        synthetic_item(
            "Exalted Apotheosis",
            EquipmentSlot::Weapon,
            &[(BoostCategory::DmgAll, 1.51)],
            Some(6),
            100,
            None,
        ),
        synthetic_item(
            "Gold Boost Armor",
            EquipmentSlot::Armor,
            &[(BoostCategory::Gold, 1.35)],
            None,
            100,
            None,
        ),
        synthetic_item(
            "XP Boost Helm",
            EquipmentSlot::Helm,
            &[(BoostCategory::Exp, 1.3)],
            Some(6),
            100,
            None,
        ),
        synthetic_item(
            "CP Boost Cape",
            EquipmentSlot::Cape,
            &[(BoostCategory::Cp, 1.3)],
            Some(6),
            100,
            None,
        ),
        synthetic_item(
            "Rep Boost Pet",
            EquipmentSlot::Pet,
            &[(BoostCategory::Rep, 1.3)],
            None,
            100,
            None,
        ),
    ];

    let enh_plan = plan_enhancements(&PlanEnhancementsInput {
        snapshot: &snapshot,
        preferences: &prefs,
        catalog: &catalog,
        target_item_names: &[],
    });
    let bundle = solve_loadouts(&SolveLoadoutsInput {
        snapshot: &snapshot,
        preferences: &prefs,
        catalog: &catalog,
        enhancement_plan: &enh_plan,
    });

    let all_preset = bundle
        .presets
        .get(&PresetKey::All)
        .expect("All Damage preset");
    assert_eq!(
        all_preset
            .slots
            .get(&GearSlot::Weapon)
            .map(|s| s.name.as_str()),
        Some("Exalted Apotheosis"),
        "All Damage must keep the strongest +51% dmgAll weapon"
    );
    assert_eq!(
        all_preset
            .slots
            .get(&GearSlot::Armor)
            .map(|s| s.name.as_str()),
        Some("Gold Boost Armor"),
        "Armor slot must be filled with highest complementary Gold boost"
    );
    assert_eq!(
        all_preset
            .slots
            .get(&GearSlot::Helm)
            .map(|s| s.name.as_str()),
        Some("XP Boost Helm"),
        "Helm slot should also be filled with complementary XP boost"
    );
    assert_eq!(
        all_preset
            .slots
            .get(&GearSlot::Cape)
            .map(|s| s.name.as_str()),
        Some("CP Boost Cape"),
        "Cape slot should also be filled with complementary CP boost"
    );
    assert_eq!(
        all_preset
            .slots
            .get(&GearSlot::Pet)
            .map(|s| s.name.as_str()),
        Some("Rep Boost Pet"),
        "Pet slot should also be filled with complementary Rep boost"
    );
    assert!((all_preset.effective_multipliers.damage - 1.51).abs() < 0.001);
    assert!((all_preset.effective_multipliers.gold - 1.35).abs() < 0.001);
    assert!((all_preset.effective_multipliers.exp - 1.30).abs() < 0.001);
    assert!((all_preset.effective_multipliers.cp - 1.30).abs() < 0.001);
    assert!((all_preset.effective_multipliers.rep - 1.30).abs() < 0.001);
}

fn find_forge_proc_id(catalog: &GameCatalog, target: &str) -> Option<u16> {
    catalog.enhancements.proc_ids.iter().find_map(|(k, v)| {
        v.eq_ignore_ascii_case(target)
            .then(|| k.parse::<u16>().ok())
            .flatten()
    })
}

fn find_forge_pattern_id(catalog: &GameCatalog, target: &str) -> Option<u16> {
    catalog.enhancements.patterns.iter().find_map(|(k, v)| {
        v.eq_ignore_ascii_case(target)
            .then(|| k.parse::<u16>().ok())
            .flatten()
    })
}

#[test]
fn forge_auto_detect_discovers_equipped_and_banked_forge_unlocks() {
    let catalog = load_embedded_catalog().expect("embedded catalog");
    let (mut snapshot, prefs) = load_veteran_snapshot();
    snapshot.level = Some(100);

    let valiance_pid = find_forge_proc_id(&catalog, "Valiance");
    let pneuma_pat = find_forge_pattern_id(&catalog, "Pneuma");
    let pneuma_pid = find_forge_proc_id(&catalog, "Pneuma");

    let mut weapon = synthetic_item(
        "Necrotic Sword of Doom",
        EquipmentSlot::Weapon,
        &[(BoostCategory::DmgAll, 1.51)],
        Some(6),
        100,
        valiance_pid,
    );
    weapon.is_equipped = true;

    let mut helm = synthetic_item(
        "Hollowborn Hood",
        EquipmentSlot::Helm,
        &[],
        pneuma_pat.or(Some(6)),
        100,
        pneuma_pid,
    );
    helm.location = ItemLocation::Bank;

    let mut cls = synthetic_item(
        "Legion Revenant",
        EquipmentSlot::Class,
        &[],
        Some(6),
        100,
        None,
    );
    cls.is_equipped = true;
    snapshot.items = vec![cls, weapon, helm];

    let detected = detect_unlocked_forge_from_snapshot(&snapshot, &catalog);
    if valiance_pid.is_some() {
        assert!(
            detected.iter().any(|f| f.eq_ignore_ascii_case("Valiance")),
            "expected Valiance auto-detected from equipped weapon: {detected:?}"
        );
    }
    if pneuma_pat.is_some() || pneuma_pid.is_some() {
        assert!(
            detected.iter().any(|f| f.eq_ignore_ascii_case("Pneuma")),
            "expected Pneuma auto-detected from banked helm: {detected:?}"
        );
    }

    let plan = plan_enhancements(&PlanEnhancementsInput {
        snapshot: &snapshot,
        preferences: &prefs,
        catalog: &catalog,
        target_item_names: &[],
    });
    for f in &detected {
        assert!(
            plan.unlocked_forge
                .iter()
                .any(|u| u.eq_ignore_ascii_case(f)),
            "plan_enhancements must merge auto-detected Forge '{f}' even when preferences.unlocked_forge is empty"
        );
    }
}

#[test]
fn v2_multi_stage_mission_compiles_unbank_buy_and_stop_when_owned() {
    let catalog = load_embedded_catalog().expect("embedded catalog");
    let (snapshot, prefs) = load_veteran_snapshot();
    let enh_plan = plan_enhancements(&PlanEnhancementsInput {
        snapshot: &snapshot,
        preferences: &prefs,
        catalog: &catalog,
        target_item_names: &[],
    });
    let loadouts = solve_loadouts(&SolveLoadoutsInput {
        snapshot: &snapshot,
        preferences: &prefs,
        catalog: &catalog,
        enhancement_plan: &enh_plan,
    });

    let spec = MissionSpec {
        schema_version: 2,
        id: "test-multi-stage".to_string(),
        name: "Test Multi-Stage Farm".to_string(),
        category: MissionCategory::Endgame,
        description: "Multi-stage test spec".to_string(),
        role: RoleKey::Farm,
        recommended_preset: PresetKey::All,
        min_level: None,
        target_items: vec!["Final Reward Blade".to_string()],
        target_faction: None,
        map: "battleunderb".to_string(),
        cell: "Enter".to_string(),
        pad: "Spawn".to_string(),
        unbank_items: vec!["Spirit Orb".to_string()],
        stop_when_target_owned: true,
        exit_combat_before_quest: false,
        quests: vec![2082],
        drops: vec!["Spirit Orb".to_string(), "Final Reward Blade".to_string()],
        steps: vec![
            MissionStep::StopWhenOwned {
                item_name: "Final Reward Blade".to_string(),
                quantity: "1".to_string(),
            },
            MissionStep::KillFor {
                monster: "*".to_string(),
                item_name: "Spirit Orb".to_string(),
                quantity: "50".to_string(),
                is_temp: false,
            },
            MissionStep::BuyItem {
                shop_id: 2142,
                item_name: "Final Reward Blade".to_string(),
                quantity: 1,
            },
        ],
        provenance: Provenance {
            source: ProvenanceSource::LiveDump,
            verified: true,
            verified_at: "2026-12-31".to_string(),
            notes: None,
        },
    };

    let ctx = BotAdaptContext {
        catalog: &catalog,
        snapshot: &snapshot,
        preferences: &prefs,
        loadouts: &loadouts,
        role: None,
        preset_key: None,
        class_override: None,
        combat_mode: None,
        auto_attach_boosts: false,
    };

    let compiled = compile_mission_spec(&spec, &ctx).expect("v2 compile succeeds");
    assert_eq!(compiled.gbot["ExitCombatBeforeQuest"], Value::Bool(false));
    let cmds = compiled.gbot["Commands"]["$values"]
        .as_array()
        .expect("commands array");
    assert!(
        cmds.iter().any(|c| c["$type"]
            .as_str()
            .is_some_and(|t| t.contains("CmdBankTransfer"))
            && c["TransferFromBank"] == Value::Bool(true)
            && c["ItemName"] == "Spirit Orb"),
        "expected startup CmdBankTransfer unbank command for Spirit Orb"
    );
    assert!(
        cmds.iter().any(|c| c["$type"]
            .as_str()
            .is_some_and(|t| t.contains("CmdBuyFast") || t.contains("CmdBuy"))
            && c["ItemName"] == "Final Reward Blade"),
        "expected BuyItem step to emit buy command"
    );
    assert!(
        cmds.iter()
            .any(|c| c["$type"].as_str().is_some_and(|t| t.contains("CmdStop"))),
        "expected StopWhenOwned / stop_when_target_owned to emit CmdStop"
    );
    let validation = validate_gbot(&compiled.gbot);
    assert!(
        validation.valid,
        "compiled v2 gbot must validate cleanly: {:?}",
        validation.errors
    );
}

#[test]
fn ai_strategy_v2_parses_compact_multi_stage_custom_mission() {
    let catalog = load_embedded_catalog().expect("embedded catalog");
    let (snapshot, prefs) = load_veteran_snapshot();
    let enh_plan = plan_enhancements(&PlanEnhancementsInput {
        snapshot: &snapshot,
        preferences: &prefs,
        catalog: &catalog,
        target_item_names: &[],
    });
    let loadouts = solve_loadouts(&SolveLoadoutsInput {
        snapshot: &snapshot,
        preferences: &prefs,
        catalog: &catalog,
        enhancement_plan: &enh_plan,
    });

    let ai_reply = r#"```json
    {
      "schemaVersion": 2,
      "summary": "Complete multi-stage farm for Spirit Orbs",
      "missionId": "custom-spirit-orbs",
      "role": "farm",
      "presetKey": "undead",
      "autoAttachBoosts": false,
      "customMission": {
        "name": "Total Spirit Orb Farm",
        "map": "battleunderb",
        "cell": "Enter",
        "pad": "Spawn",
        "unbankItems": ["Bone Dust", "Undead Essence"],
        "stopWhenTargetOwned": true,
        "targetItems": ["Spirit Orb"],
        "quests": [2082, 2083],
        "drops": ["Bone Dust", "Undead Essence", "Spirit Orb"],
        "steps": [
          { "type": "killFor", "monster": "*", "itemName": "Bone Dust", "quantity": "40", "isTemp": false },
          { "type": "completeQuest", "questId": 2082 }
        ]
      }
    }
    ```"#;

    let ctx = BotAdaptContext {
        catalog: &catalog,
        snapshot: &snapshot,
        preferences: &prefs,
        loadouts: &loadouts,
        role: None,
        preset_key: None,
        class_override: None,
        combat_mode: None,
        auto_attach_boosts: false,
    };

    let compiled = parse_and_compile_ai_plan(ai_reply, &ctx).expect("v2 AI plan compiles");
    assert_eq!(compiled.plan.schema_version, 2);
    let cmds = compiled.compiled.gbot["Commands"]["$values"]
        .as_array()
        .expect("commands array");
    assert!(
        cmds.len() >= 4,
        "expected full multi-stage command sequence"
    );
}
