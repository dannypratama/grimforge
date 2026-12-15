use grimforge_core::{
    AccountPreferences, BotAdaptContext, GameCatalog, LoadoutBundle, MissionSpec, MissionStep,
    NormalizeOptions, NormalizedSnapshot, PlanEnhancementsInput, PresetKey, Provenance,
    ProvenanceSource, RawTelemetryBundle, RoleKey, SolveLoadoutsInput, compile_mission_spec,
    load_embedded_catalog, normalize_telemetry, patch_gbot, plan_enhancements, solve_loadouts,
    validate_gbot,
};
use serde_json::{Value, json};

const VETERAN_FIXTURE: &str = include_str!("../../tests/fixtures/veteran-mid.raw.json");
const PARTIAL_FIXTURE: &str = include_str!("../../tests/fixtures/partial-telemetry.raw.json");

struct OwnedContext {
    catalog: GameCatalog,
    snapshot: NormalizedSnapshot,
    preferences: AccountPreferences,
    loadouts: LoadoutBundle,
}

fn build_context(raw_json: &str, preferred_server: &str) -> OwnedContext {
    let catalog = load_embedded_catalog().unwrap();
    let v: Value = serde_json::from_str(raw_json).unwrap();
    let bundle: RawTelemetryBundle = serde_json::from_value(v.clone()).unwrap();
    let snapshot = normalize_telemetry(
        &bundle,
        &NormalizeOptions {
            captured_at: v["capturedAt"].as_str().unwrap().to_string(),
            char_page_badges: v["charPageBadges"]
                .as_array()
                .map(|a| {
                    a.iter()
                        .filter_map(|x| x.as_str().map(ToOwned::to_owned))
                        .collect()
                })
                .unwrap_or_default(),
        },
    );
    let mut preferences = AccountPreferences::for_username(bundle.username);
    preferences.preferred_server = preferred_server.to_string();
    let enhancement_plan = plan_enhancements(&PlanEnhancementsInput {
        snapshot: &snapshot,
        preferences: &preferences,
        catalog: &catalog,
        target_item_names: &[],
    });
    let loadouts = solve_loadouts(&SolveLoadoutsInput {
        snapshot: &snapshot,
        preferences: &preferences,
        catalog: &catalog,
        enhancement_plan: &enhancement_plan,
    });
    OwnedContext {
        catalog,
        snapshot,
        preferences,
        loadouts,
    }
}

fn sample_upstream_gbot() -> Value {
    json!({
        "$type": "Grimoire.Botting.Configuration, Grimoire",
        "Commands": {
            "$type": "System.Collections.Generic.List`1[[Grimoire.Botting.IBotCommand, Grimoire]], mscorlib",
            "$values": [
                {
                    "$type": "Grimoire.Botting.Commands.Map.CmdJoin, Grimoire",
                    "Map": "doomwood",
                    "Cell": "Enter",
                    "Pad": "Spawn"
                },
                {
                    "$type": "Grimoire.Botting.Commands.Combat.CmdKill, Grimoire",
                    "Monster": "*"
                }
            ]
        },
        "Skills": {
            "$type": "System.Collections.Generic.List`1[[Grimoire.Game.Data.Skill, Grimoire]], mscorlib",
            "$values": [
                {
                    "$type": "Grimoire.Game.Data.Skill, Grimoire",
                    "Text": "Armageddon",
                    "Index": "4"
                }
            ]
        },
        "Quests": {
            "$type": "System.Collections.Generic.List`1[[Grimoire.Game.Data.Quest, Grimoire]], mscorlib",
            "$values": []
        },
        "Boosts": {
            "$type": "System.Collections.Generic.List`1[[Grimoire.Game.Data.InventoryItem, Grimoire]], mscorlib",
            "$values": []
        },
        "Drops": {
            "$type": "System.Collections.Generic.List`1[[System.String, mscorlib]], mscorlib",
            "$values": []
        },
        "Server": {
            "$type": "Grimoire.Game.Data.Server, Grimoire",
            "sName": "Artix",
            "iPort": 5588,
            "sIP": "socket.aq.com"
        },
        "Author": "Upstream",
        "Description": "Sample upstream bot"
    })
}

#[test]
fn validates_well_formed_gbot_configs_and_catches_malformed_ones() {
    assert!(validate_gbot(&sample_upstream_gbot()).valid);

    let bad = validate_gbot(&json!({ "Commands": { "$values": [] } }));
    assert!(!bad.valid);
    assert!(!bad.errors.is_empty());
}

#[test]
fn patches_upstream_gbot_with_preflight_skills_server_and_is_idempotent() {
    let owned = build_context(VETERAN_FIXTURE, "Yokai (SEA)");
    let ctx = BotAdaptContext {
        catalog: &owned.catalog,
        snapshot: &owned.snapshot,
        preferences: &owned.preferences,
        loadouts: &owned.loadouts,
        role: Some(RoleKey::Farm),
        preset_key: Some(PresetKey::Undead),
        class_override: None,
        combat_mode: None,
        auto_attach_boosts: false,
    };

    let res1 = patch_gbot(&sample_upstream_gbot(), &ctx).expect("patch_gbot succeeds");
    assert!(res1.validation.valid);
    assert_eq!(res1.summary.chosen_class.as_deref(), Some("ArchFiend"));
    assert_eq!(res1.summary.server, "Yokai (SEA)");
    assert!(res1.summary.skills_replaced);
    assert_eq!(res1.gbot["Server"]["sName"], "Yokai (SEA)");

    let skill_names: Vec<&str> = res1.gbot["Skills"]["$values"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|s| s["Text"].as_str())
        .collect();
    assert!(skill_names.contains(&"Abyssal Contract"));
    assert!(!skill_names.contains(&"Armageddon"));

    let cmds = res1.gbot["Commands"]["$values"].as_array().unwrap();
    assert!(cmds.iter().any(|c| {
        c["$type"] == "Grimoire.Botting.Commands.Item.CmdBankTransfer, Grimoire"
            && c["TransferFromBank"] == true
            && c["ItemName"] == "Almost Visible Ninja"
    }));
    assert!(cmds.iter().any(|c| {
        c["$type"] == "Grimoire.Botting.Commands.Item.CmdEquip, Grimoire"
            && c["ItemName"] == "Blinding Light of Destiny"
    }));
    assert!(cmds.iter().any(|c| {
        c["$type"] == "Grimoire.Botting.Commands.Item.CmdEquip, Grimoire"
            && c["ItemName"] == "ArchFiend"
    }));

    // Idempotency: patching an already-patched bot must not duplicate Pre-Flight commands.
    let res2 = patch_gbot(&res1.gbot, &ctx).expect("second patch_gbot succeeds");
    assert_eq!(
        res2.gbot["Commands"]["$values"].as_array().unwrap().len(),
        cmds.len()
    );
}

#[test]
fn compiles_declarative_mission_spec_tailored_to_mid_level_account() {
    let owned = build_context(PARTIAL_FIXTURE, "Yorumi");
    let ctx = BotAdaptContext {
        catalog: &owned.catalog,
        snapshot: &owned.snapshot,
        preferences: &owned.preferences,
        loadouts: &owned.loadouts,
        role: None,
        preset_key: None,
        class_override: None,
        combat_mode: None,
        auto_attach_boosts: true,
    };

    let spec = MissionSpec {
        schema_version: 1,
        id: "shadowbattleon-exp".to_string(),
        name: "ShadowBattleon EXP & CP Farm".to_string(),
        description:
            "Farm EXP and Class Points in /join shadowbattleon using quests 9421, 9422, 9426."
                .to_string(),
        provenance: Provenance {
            verified: true,
            source: ProvenanceSource::LiveDump,
            verified_at: "2026-12-15".to_string(),
            notes: None,
        },
        role: RoleKey::Farm,
        recommended_preset: PresetKey::ExpCp,
        min_level: Some(50),
        target_items: Vec::new(),
        target_faction: None,
        map: "shadowbattleon".to_string(),
        cell: "Enter".to_string(),
        pad: "Spawn".to_string(),
        quests: vec![9421, 9422, 9426],
        drops: vec!["A Whisper".to_string()],
        steps: vec![
            MissionStep::EnsureMap {
                map: "shadowbattleon".to_string(),
                cell: "Enter".to_string(),
                pad: "Spawn".to_string(),
            },
            MissionStep::EnsureCell {
                cell: "Enter".to_string(),
                pad: "Spawn".to_string(),
            },
            MissionStep::Kill {
                monster: "*".to_string(),
            },
        ],
    };

    let compiled = compile_mission_spec(&spec, &ctx).expect("compile_mission_spec succeeds");
    assert!(compiled.validation.valid);
    assert_eq!(
        compiled.summary.chosen_class.as_deref(),
        Some("Master Ranger")
    );

    let skill_names: Vec<&str> = compiled.gbot["Skills"]["$values"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|s| s["Text"].as_str())
        .collect();
    assert!(skill_names.contains(&"Explosive Arrow"));

    let quest_ids: Vec<i64> = compiled.gbot["Quests"]["$values"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|q| q["QuestID"].as_i64())
        .collect();
    assert_eq!(quest_ids, vec![9421, 9422, 9426]);

    let drops: Vec<&str> = compiled.gbot["Drops"]["$values"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(Value::as_str)
        .collect();
    assert_eq!(drops, vec!["A Whisper"]);
    assert_eq!(compiled.gbot["Server"]["sName"], "Yorumi");

    let last_cmd = compiled.gbot["Commands"]["$values"]
        .as_array()
        .unwrap()
        .last()
        .unwrap();
    assert_eq!(
        *last_cmd,
        json!({
            "$type": "Grimoire.Botting.Commands.Misc.CmdGotoLabel, Grimoire",
            "Name": "GRIMFORGE_PREFLIGHT_END"
        })
    );
}

#[test]
fn banked_class_emits_bank_transfer_and_empty_preflight_keeps_loop_label() {
    let catalog = load_embedded_catalog().unwrap();
    // Case 1: Best Farm class lives in Bank
    let banked_raw = json!({
        "username": "hero_banked_cls",
        "objData": { "intLevel": 100 },
        "factions": [],
        "inventory": [],
        "bank": [{
            "ItemID": 7001,
            "sName": "ArchFiend",
            "sES": "ar",
            "sType": "Class",
            "bCoins": 1,
            "bEquip": 0,
            "iQty": 302500,
            "iStk": 302500,
            "EnhLvl": 100,
            "EnhPatternID": 9
        }],
        "house": []
    });
    let bundle: RawTelemetryBundle = serde_json::from_value(banked_raw).unwrap();
    let snapshot = normalize_telemetry(
        &bundle,
        &NormalizeOptions {
            captured_at: "2026-12-15T00:00:00Z".to_string(),
            char_page_badges: Vec::new(),
        },
    );
    let preferences = AccountPreferences::for_username("hero_banked_cls");
    let enhancement_plan = plan_enhancements(&PlanEnhancementsInput {
        snapshot: &snapshot,
        preferences: &preferences,
        catalog: &catalog,
        target_item_names: &[],
    });
    let loadouts = solve_loadouts(&SolveLoadoutsInput {
        snapshot: &snapshot,
        preferences: &preferences,
        catalog: &catalog,
        enhancement_plan: &enhancement_plan,
    });
    let ctx = BotAdaptContext {
        catalog: &catalog,
        snapshot: &snapshot,
        preferences: &preferences,
        loadouts: &loadouts,
        role: Some(RoleKey::Farm),
        preset_key: Some(PresetKey::All),
        class_override: None,
        combat_mode: None,
        auto_attach_boosts: true,
    };

    let patched = patch_gbot(&sample_upstream_gbot(), &ctx).expect("patch_gbot succeeds");
    assert!(
        patched
            .summary
            .unbank_items
            .contains(&"ArchFiend".to_string())
    );
    assert!(patched.gbot["Server"].get("sIP").is_none());
    let cmds = patched.gbot["Commands"]["$values"].as_array().unwrap();
    assert!(cmds.iter().any(|c| {
        c["$type"] == "Grimoire.Botting.Commands.Item.CmdBankTransfer, Grimoire"
            && c["TransferFromBank"] == true
            && c["ItemName"] == "ArchFiend"
    }));

    // Case 2: Empty account (to_process.is_empty()) compiling a MissionSpec must still emit GRIMFORGE_PREFLIGHT_END
    let empty_bundle = RawTelemetryBundle {
        username: "hero_empty".to_string(),
        ..Default::default()
    };
    let empty_snap = normalize_telemetry(
        &empty_bundle,
        &NormalizeOptions {
            captured_at: "2026-12-15T00:00:00Z".to_string(),
            char_page_badges: Vec::new(),
        },
    );
    let empty_prefs = AccountPreferences::for_username("hero_empty");
    let empty_enh = plan_enhancements(&PlanEnhancementsInput {
        snapshot: &empty_snap,
        preferences: &empty_prefs,
        catalog: &catalog,
        target_item_names: &[],
    });
    let empty_loadouts = solve_loadouts(&SolveLoadoutsInput {
        snapshot: &empty_snap,
        preferences: &empty_prefs,
        catalog: &catalog,
        enhancement_plan: &empty_enh,
    });
    let empty_ctx = BotAdaptContext {
        catalog: &catalog,
        snapshot: &empty_snap,
        preferences: &empty_prefs,
        loadouts: &empty_loadouts,
        role: None,
        preset_key: None,
        class_override: None,
        combat_mode: None,
        auto_attach_boosts: true,
    };
    let compiled = compile_mission_spec(&catalog.missions[0], &empty_ctx).unwrap();
    let compiled_cmds = compiled.gbot["Commands"]["$values"].as_array().unwrap();
    assert!(compiled_cmds.iter().any(|c| {
        c["$type"] == "Grimoire.Botting.Commands.Misc.CmdLabel, Grimoire"
            && c["Name"] == "GRIMFORGE_PREFLIGHT_END"
    }));
}

#[test]
fn resume_from_progress_skips_owned_killfor_and_reports_readiness_badges() {
    let catalog = load_embedded_catalog().unwrap();
    let raw = json!({
        "username": "hero_resume",
        "objData": { "intLevel": 65 },
        "factions": [{ "FactionID": 10, "sName": "Blacksmithing", "iRank": 10, "iRep": 302500 }],
        "inventory": [
            { "ItemID": 10, "sName": "ArchFiend", "sES": "ar", "sType": "Class", "bEquip": 1, "bCoins": 1, "EnhLvl": 65, "EnhPatternID": 9, "iQty": 302500 },
            { "ItemID": 20, "sName": "Burning Blade of Abezeth", "sES": "Weapon", "sType": "Sword", "sMeta": "dmgAll:1.3", "bEquip": 1, "bCoins": 1, "EnhLvl": 65, "EnhPatternID": 9, "iQty": 1 }
        ],
        "bank": [],
        "house": []
    });
    let bundle: RawTelemetryBundle = serde_json::from_value(raw).unwrap();
    let snapshot = normalize_telemetry(
        &bundle,
        &NormalizeOptions {
            captured_at: "2026-12-15T00:00:00Z".to_string(),
            char_page_badges: Vec::new(),
        },
    );
    let prefs = AccountPreferences::for_username("hero_resume");
    let enh = plan_enhancements(&PlanEnhancementsInput {
        snapshot: &snapshot,
        preferences: &prefs,
        catalog: &catalog,
        target_item_names: &[],
    });
    let loadouts = solve_loadouts(&SolveLoadoutsInput {
        snapshot: &snapshot,
        preferences: &prefs,
        catalog: &catalog,
        enhancement_plan: &enh,
    });

    // 1. Owned BBoA -> AlreadyDone readiness & KillFor step skipped automatically.
    let bboa = catalog
        .missions
        .iter()
        .find(|m| m.id == "bboa-aranx")
        .unwrap();
    assert!(matches!(
        grimforge_core::evaluate_mission_readiness(bboa, &snapshot, 65),
        grimforge_core::MissionReadiness::AlreadyDone { .. }
    ));

    let ctx = BotAdaptContext {
        catalog: &catalog,
        snapshot: &snapshot,
        preferences: &prefs,
        loadouts: &loadouts,
        role: None,
        preset_key: None,
        class_override: None,
        combat_mode: None,
        auto_attach_boosts: true,
    };
    let compiled = compile_mission_spec(bboa, &ctx).unwrap();
    assert_eq!(compiled.summary.skipped_steps.len(), 1);
    assert!(compiled.summary.skipped_steps[0].contains("Burning Blade of Abezeth"));
    assert_eq!(
        compiled.summary.combat_tier,
        grimforge_core::AdaptiveCombatTier::EarlyMidSustain
    );
    let cmds = compiled.gbot["Commands"]["$values"].as_array().unwrap();
    assert!(
        cmds.iter()
            .any(|c| c["$type"].as_str().unwrap_or("").contains("CmdRest"))
    );

    // 2. Blacksmithing already Rank 10 -> AlreadyDone.
    let bs = catalog
        .missions
        .iter()
        .find(|m| m.id == "rep-blacksmithing")
        .unwrap();
    assert!(matches!(
        grimforge_core::evaluate_mission_readiness(bs, &snapshot, 65),
        grimforge_core::MissionReadiness::AlreadyDone { .. }
    ));

    // 3. Lv 65 vs Lv 75 IcestormArena -> NeedLevel { required: 75, current: 65 }.
    let ice = catalog
        .missions
        .iter()
        .find(|m| m.id == "icestormarena-cp")
        .unwrap();
    assert_eq!(
        grimforge_core::evaluate_mission_readiness(ice, &snapshot, 65),
        grimforge_core::MissionReadiness::NeedLevel {
            required: 75,
            current: 65
        }
    );
}

#[test]
fn auto_attaches_server_use_boosts_from_inventory_and_bank_and_sanitizes_unowned_classes() {
    let catalog = load_embedded_catalog().unwrap();
    let raw = json!({
        "username": "hero_boosts",
        "objData": { "intLevel": 92 },
        "factions": [],
        "inventory": [
            { "ItemID": 1, "sName": "ArchFiend", "sES": "ar", "sType": "Class", "bEquip": 1, "bCoins": 1, "EnhLvl": 92, "EnhPatternID": 9, "iQty": 302500 },
            { "ItemID": 100, "sName": "XP Boost! (1 hr)", "sES": "None", "sType": "ServerUse", "bCoins": 1, "iQty": 5 }
        ],
        "bank": [
            { "ItemID": 101, "sName": "CLASS Boost! (1 hr)", "sES": "None", "sType": "ServerUse", "bCoins": 1, "iQty": 3 }
        ],
        "house": []
    });
    let bundle: RawTelemetryBundle = serde_json::from_value(raw).unwrap();
    let snapshot = normalize_telemetry(
        &bundle,
        &NormalizeOptions {
            captured_at: "2026-12-15T00:00:00Z".to_string(),
            char_page_badges: Vec::new(),
        },
    );
    let prefs = AccountPreferences::for_username("hero_boosts");
    let enh = plan_enhancements(&PlanEnhancementsInput {
        snapshot: &snapshot,
        preferences: &prefs,
        catalog: &catalog,
        target_item_names: &[],
    });
    let loadouts = solve_loadouts(&SolveLoadoutsInput {
        snapshot: &snapshot,
        preferences: &prefs,
        catalog: &catalog,
        enhancement_plan: &enh,
    });
    let ctx = BotAdaptContext {
        catalog: &catalog,
        snapshot: &snapshot,
        preferences: &prefs,
        loadouts: &loadouts,
        role: Some(RoleKey::Farm),
        preset_key: Some(PresetKey::ExpCp),
        class_override: None,
        combat_mode: None,
        auto_attach_boosts: true,
    };

    let community_gbot = json!({
        "$type": "Grimoire.Botting.Configuration, Grimoire",
        "Commands": {
            "$type": "System.Collections.Generic.List`1[[Grimoire.Botting.IBotCommand, Grimoire]], mscorlib",
            "$values": [
                { "$type": "Grimoire.Botting.Commands.Item.CmdEquip, Grimoire", "ItemName": "Legion Revenant" },
                { "$type": "Grimoire.Botting.Commands.Combat.CmdKill, Grimoire", "Monster": "*" }
            ]
        },
        "Skills": { "$type": "System.Collections.Generic.List`1[[Grimoire.Game.Data.Skill, Grimoire]], mscorlib", "$values": [] },
        "Quests": { "$type": "System.Collections.Generic.List`1[[Grimoire.Game.Data.Quest, Grimoire]], mscorlib", "$values": [] },
        "Boosts": { "$type": "System.Collections.Generic.List`1[[Grimoire.Game.Data.InventoryItem, Grimoire]], mscorlib", "$values": [] },
        "Drops": { "$type": "System.Collections.Generic.List`1[[System.String, mscorlib]], mscorlib", "$values": [] }
    });

    let patched = patch_gbot(&community_gbot, &ctx).expect("patch_gbot succeeds");
    assert_eq!(patched.summary.attached_boosts.len(), 2);
    assert_eq!(
        patched.gbot["Boosts"]["$values"].as_array().unwrap().len(),
        2
    );
    assert!(
        patched
            .summary
            .unbank_items
            .contains(&"CLASS Boost! (1 hr)".to_string())
    );
    assert_eq!(patched.summary.sanitized_replacements.len(), 1);
    assert!(patched.summary.sanitized_replacements[0].contains("Legion Revenant"));
    let cmds = patched.gbot["Commands"]["$values"].as_array().unwrap();
    assert!(
        !cmds
            .iter()
            .any(|c| c.get("ItemName").and_then(Value::as_str) == Some("Legion Revenant")),
        "unowned class must not remain in patched commands"
    );
}

#[test]
fn ai_strategy_bridge_exports_sanitized_prompt_and_validates_fenced_ai_json_plan() {
    let owned = build_context(VETERAN_FIXTURE, "Yorumi");
    let audit = grimforge_core::audit_account(&grimforge_core::AuditInput {
        snapshot: &owned.snapshot,
        previous_snapshot: None,
        preferences: &owned.preferences,
        catalog: &owned.catalog,
        loadouts: &owned.loadouts,
        enhancements: &owned.loadouts.enhancement_plan,
    });

    let prompt = grimforge_core::export_ai_context_prompt(&audit, &owned.catalog);
    assert!(prompt.contains("Level: 92"));
    assert!(prompt.contains("ArchFiend"));
    assert!(prompt.contains("bboa-aranx"));
    assert!(prompt.contains("schemaVersion"));

    let ai_reply = r#"Here is the best next step for your account!

```json
{
  "schemaVersion": 1,
  "summary": "Farm Blacksmithing Rep to Rank 10 so you can unlock Forge Helm, Cape, and Weapon enhancements.",
  "recommendedClass": "ArchMage",
  "recommendedPreset": "rep",
  "recommendedRole": "farm",
  "missionId": "rep-blacksmithing",
  "notes": ["Equip Rep Boost before starting"]
}
```

Good luck!"#;

    let ctx = BotAdaptContext {
        catalog: &owned.catalog,
        snapshot: &owned.snapshot,
        preferences: &owned.preferences,
        loadouts: &owned.loadouts,
        role: None,
        preset_key: None,
        class_override: None,
        combat_mode: None,
        auto_attach_boosts: true,
    };
    let imported = grimforge_core::parse_and_compile_ai_plan(ai_reply, &ctx)
        .expect("fenced AI reply must parse and compile cleanly");
    assert!(imported.compiled.validation.valid);
    assert_eq!(imported.compiled.summary.preset_key, PresetKey::Rep);
    assert_eq!(
        imported.compiled.summary.chosen_class.as_deref(),
        Some("ArchFiend")
    );
    assert!(
        imported
            .warnings
            .iter()
            .any(|w| w.contains("ArchMage") && w.contains("does not own"))
    );
}
