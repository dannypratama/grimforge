use grimforge_core::{
    AccountPreferences, BotAdaptContext, BotCategory, NormalizeOptions, PlanEnhancementsInput,
    PrepareGbotOptions, RawTelemetryBundle, SolveLoadoutsInput, UserBotOptionPrefs,
    classify_bot_story, compile_mission_spec, load_embedded_catalog, normalize_gbot_for_engine,
    normalize_telemetry, plan_enhancements, prepare_gbot_for_engine, solve_loadouts, validate_gbot,
};
use serde_json::{Value, json};

const VETERAN_FIXTURE: &str = include_str!("../../tests/fixtures/veteran-mid.raw.json");

fn base_gbot(commands: Value) -> Value {
    json!({
        "$type": "Grimoire.Botting.Configuration, Grimoire",
        "Commands": {
            "$type": "System.Collections.Generic.List`1[[Grimoire.Botting.IBotCommand, Grimoire]], mscorlib",
            "$values": commands
        },
        "Skills": {
            "$type": "System.Collections.Generic.List`1[[Grimoire.Game.Data.Skill, Grimoire]], mscorlib",
            "$values": []
        },
        "Quests": {
            "$type": "System.Collections.Generic.List`1[[Grimoire.Game.Data.Quest, Grimoire]], mscorlib",
            "$values": []
        },
        "Drops": {
            "$type": "System.Collections.Generic.List`1[[System.String, mscorlib]], mscorlib",
            "$values": []
        },
        "Server": {
            "$type": "Grimoire.Game.Data.Server, Grimoire",
            "sName": "Twilly"
        },
        "Author": "Community",
        "Description": "Test bot"
    })
}

#[test]
fn validator_v2_blocks_hard_errors_and_warns_without_silent_skip() {
    let bad_goto = base_gbot(json!([
        { "$type": "Grimoire.Botting.Commands.Misc.CmdGotoLabel, Grimoire", "Label": "MISSING" }
    ]));
    let r = validate_gbot(&bad_goto);
    assert!(!r.valid);
    assert!(r.errors.iter().any(|e| e.contains("MISSING")));

    let dup_label = base_gbot(json!([
        { "$type": "Grimoire.Botting.Commands.Misc.CmdLabel, Grimoire", "Name": "LOOP" },
        { "$type": "Grimoire.Botting.Commands.Misc.CmdLabel, Grimoire", "Name": "loop" }
    ]));
    let r = validate_gbot(&dup_label);
    assert!(!r.valid);
    assert!(r.errors.iter().any(|e| e.contains("Duplicate CmdLabel")));

    let bad_fields = base_gbot(json!([
        { "$type": "Grimoire.Botting.Commands.Map.CmdJoin, Grimoire", "Map": "" },
        { "$type": "Grimoire.Botting.Commands.Combat.CmdKill, Grimoire", "Monster": "  " },
        { "$type": "Grimoire.Botting.Commands.Quest.CmdAcceptQuest, Grimoire", "Quest": { "QuestID": 0 } },
        { "$type": "Grimoire.Botting.Commands.Misc.Statements.CmdLevelGreaterThan, Grimoire", "Value1": "abc" }
    ]));
    let r = validate_gbot(&bad_fields);
    assert!(!r.valid);
    assert_eq!(r.errors.len(), 4);

    let warn_only = base_gbot(json!([
        { "$type": "Grimoire.Botting.Commands.Misc.CmdBogusMystery, Grimoire" },
        { "$type": "Grimoire.Botting.Commands.Misc.CmdLabel, Grimoire", "Name": "PROBE_Q99" },
        { "$type": "Grimoire.Botting.Commands.Misc.CmdProvoke, Grimoire", "Set": true },
        { "$type": "Grimoire.Botting.Commands.Misc.CmdLoadBot, Grimoire", "BotFileName": "sub.gbot" },
        { "$type": "Grimoire.Botting.Commands.Combat.CmdKillFor, Grimoire", "Monster": "Slime", "ItemName": "", "QuestId": 42, "AfterKills": 3 },
        { "$type": "Grimoire.Botting.Commands.Quest.CmdCompleteQuest, Grimoire", "Quest": { "QuestID": 42 }, "CompleteTry": 3 },
        { "$type": "Grimoire.Botting.Commands.Misc.CmdStopBot, Grimoire" }
    ]));
    let r = validate_gbot(&warn_only);
    assert!(r.valid, "warnings must not block load: {:?}", r.errors);
    assert!(r.warnings.iter().any(|w| w.contains("unsupported_command")));
    assert!(r.warnings.iter().any(|w| w.contains("PROBE_")));
    assert!(r.warnings.iter().any(|w| w.contains("Provoke")));
    assert!(
        r.warnings
            .iter()
            .any(|w| w.contains("nested_bot_unguarded"))
    );
    assert!(r.warnings.iter().any(|w| w.contains("AfterKills=3")));
    assert!(r.warnings.iter().any(|w| w.contains("CompleteTry=3")));
    assert!(r.warnings.iter().any(|w| w.contains("CmdStopBot")));

    let dynamic_goto = base_gbot(json!([
        { "$type": "Grimoire.Botting.Commands.Misc.CmdGotoLabel, Grimoire", "Label": "[Check]" }
    ]));
    let rd = validate_gbot(&dynamic_goto);
    assert!(
        rd.valid,
        "dynamic variable CmdGotoLabel must be allowed as warning: {:?}",
        rd.errors
    );
    assert!(rd.warnings.iter().any(|w| w.contains("dynamic_goto_label")));
}

#[test]
fn normalizer_is_idempotent_and_expands_empty_kill_for_safely() {
    let mut bot = base_gbot(json!([
        { "$type": "Grimoire.Botting.Commands.Misc.Statements.CmdMapIs, Grimoire", "Value1": "battleon" },
        { "$type": "Grimoire.Botting.Commands.Combat.CmdKillFor, Grimoire", "Monster": "Slime", "ItemName": "", "QuestId": 123, "AfterKills": 2, "DelayAfterKill": 350 },
        { "$type": "Grimoire.Botting.Commands.Map.CmdJoin, Grimoire", "Map": "battleon", "Cell": "Blank", "Pad": "Blank" },
        { "$type": "Grimoire.Botting.Commands.Map.CmdMoveToCell, Grimoire", "Cell": "Blank", "Pad": "Spawn" },
        { "$type": "Grimoire.Botting.Commands.Quest.CmdCompleteQuest, Grimoire", "Quest": { "QuestID": 123 }, "InBlank": true, "CompleteTry": 3 },
        { "$type": "Grimoire.Botting.Commands.Misc.CmdProvoke, Grimoire", "Set": true },
        { "$type": "Grimoire.Botting.Commands.Misc.CmdStopBot, Grimoire" }
    ]));
    bot["ExitCombatBeforeQuest"] = json!(true);

    let first = normalize_gbot_for_engine(&mut bot);
    assert!(first.normalized_count >= 6);
    assert!(first.warnings.iter().any(|w| w.contains("AfterKills=2")));
    // ExitCombatBeforeQuest confirmed safe in read-only audit -> preserved (Q12).
    assert_eq!(bot["ExitCombatBeforeQuest"], json!(true));

    let v_after = validate_gbot(&bot);
    assert!(v_after.valid, "post-normalize errors: {:?}", v_after.errors);

    let cmds = bot["Commands"]["$values"].as_array().unwrap();
    // Statement followed by conditional CmdGotoLabel pair (exact skip semantics).
    assert!(cmds[1]["$type"].as_str().unwrap().contains("CmdGotoLabel"));
    assert!(cmds[2]["$type"].as_str().unwrap().contains("CmdGotoLabel"));
    assert!(
        cmds.iter()
            .any(|c| c["$type"].as_str().unwrap().contains("CmdQuestCompleted"))
    );
    assert!(
        cmds.iter()
            .any(|c| c["$type"].as_str().unwrap().ends_with("CmdStop, Grimoire"))
    );
    assert!(
        !cmds
            .iter()
            .any(|c| c["$type"].as_str().unwrap().contains("CmdStopBot"))
    );
    // CmdCompleteQuest.InBlank is preserved while CompleteTry > 1 is clamped to 1;
    // CmdJoin("Blank") and CmdMoveToCell("Blank") are normalized to Enter/Spawn.
    let complete_cmd = cmds
        .iter()
        .find(|c| c["$type"].as_str().unwrap().contains("CmdCompleteQuest"))
        .unwrap();
    assert_eq!(
        complete_cmd.get("InBlank").and_then(Value::as_bool),
        Some(true)
    );
    assert_eq!(
        complete_cmd.get("CompleteTry").and_then(Value::as_i64),
        Some(1)
    );
    assert!(
        cmds.iter()
            .filter(|c| {
                let t = c["$type"].as_str().unwrap();
                t.contains("CmdJoin") || t.contains("CmdMoveToCell")
            })
            .all(|c| !c
                .get("Cell")
                .and_then(Value::as_str)
                .is_some_and(|s| s.eq_ignore_ascii_case("blank")))
    );

    // Strictly idempotent on second pass.
    let second_snapshot = bot.clone();
    let second = normalize_gbot_for_engine(&mut bot);
    assert_eq!(second.normalized_count, 0);
    assert_eq!(bot, second_snapshot);
}

#[test]
fn options_guard_locks_guarded_fields_and_keeps_unguarded_fields() {
    let mut aggressive_story = base_gbot(json!([
        { "$type": "Grimoire.Botting.Commands.Misc.CmdLabel, Grimoire", "Name": "CHK_ACTIVE_Q100" },
        { "$type": "Grimoire.Botting.Commands.Combat.CmdKill, Grimoire", "Monster": "*" }
    ]));
    aggressive_story["ProvokeMonsters"] = json!(true);
    aggressive_story["LagKiller"] = json!(true);
    aggressive_story["HidePlayers"] = json!(true);
    aggressive_story["DisableAnimations"] = json!(true);
    aggressive_story["WalkSpeedEnabled"] = json!(true);
    aggressive_story["WalkSpeed"] = json!(25);
    aggressive_story["SkipCutscenes"] = json!(true); // wrong for Story!
    aggressive_story["AutoRelogin"] = json!(true);
    aggressive_story["AutoReloginAny"] = json!(true);
    aggressive_story["InfiniteAttackRange"] = json!(true);
    aggressive_story["EnemyMagnet"] = json!(true);
    aggressive_story["AntiCounter"] = json!(true);

    let raw = serde_json::to_string(&aggressive_story).unwrap();
    let prepared = prepare_gbot_for_engine(
        &raw,
        &PrepareGbotOptions {
            user_prefs: UserBotOptionPrefs {
                preferred_server: "Yorumi".to_string(),
                ..UserBotOptionPrefs::default()
            },
            explicit_story_hint: None,
        },
    )
    .expect("aggressive story bot should prepare cleanly");

    assert_eq!(prepared.options_guard.category, BotCategory::Story);
    assert!(!prepared.options_guard.skip_cutscenes);
    assert_eq!(prepared.value["ProvokeMonsters"], json!(false));
    assert_eq!(prepared.value["LagKiller"], json!(false));
    assert_eq!(prepared.value["HidePlayers"], json!(false));
    assert_eq!(prepared.value["DisableAnimations"], json!(false));
    assert_eq!(prepared.value["WalkSpeedEnabled"], json!(false));
    assert_eq!(prepared.value["WalkSpeed"], json!(8));
    assert_eq!(prepared.value["SkipCutscenes"], json!(false));
    assert_eq!(prepared.value["AutoRelogin"], json!(false));
    assert_eq!(prepared.value["AutoReloginAny"], json!(false));
    assert_eq!(prepared.value["Server"]["sName"], json!("Yorumi"));

    // Unguarded fields follow the file (Q4).
    assert_eq!(prepared.value["InfiniteAttackRange"], json!(true));
    assert_eq!(prepared.value["EnemyMagnet"], json!(true));
    assert_eq!(prepared.value["AntiCounter"], json!(true));

    // Story classification matrix (Q2).
    let mut non_story = base_gbot(json!([
        { "$type": "Grimoire.Botting.Commands.Combat.CmdKill, Grimoire", "Monster": "*" }
    ]));
    non_story["Author"] = json!("GrimForge");
    assert_eq!(classify_bot_story(&non_story, None), BotCategory::NonStory);

    let mut unknown_bot = base_gbot(json!([
        { "$type": "Grimoire.Botting.Commands.Combat.CmdKill, Grimoire", "Monster": "*" }
    ]));
    unknown_bot["Description"] = json!("Misc helper");
    assert_eq!(classify_bot_story(&unknown_bot, None), BotCategory::Story);
    assert_eq!(
        classify_bot_story(&unknown_bot, Some(false)),
        BotCategory::NonStory
    );
}

#[test]
fn self_audit_all_26_builtin_missions_compile_normalize_and_pass_v2() {
    let catalog = load_embedded_catalog().unwrap();
    assert_eq!(
        catalog.missions.len(),
        26,
        "expected 26 built-in missions in data/missions/"
    );

    let v: Value = serde_json::from_str(VETERAN_FIXTURE).unwrap();
    let bundle: RawTelemetryBundle = serde_json::from_value(v.clone()).unwrap();
    let snapshot = normalize_telemetry(
        &bundle,
        &NormalizeOptions {
            captured_at: v["capturedAt"].as_str().unwrap().to_string(),
            char_page_badges: vec![],
            char_page_badge_details: Vec::new(),
        },
    );
    let prefs = AccountPreferences::for_username(bundle.username);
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
        role: None,
        preset_key: None,
        class_override: None,
        combat_mode: None,
        auto_attach_boosts: true,
    };

    for mission in &catalog.missions {
        let compiled = compile_mission_spec(mission, &ctx)
            .unwrap_or_else(|e| panic!("mission '{}' failed to compile: {e}", mission.id));
        let raw = serde_json::to_string(&compiled.gbot).unwrap();
        let prepared = prepare_gbot_for_engine(
            &raw,
            &PrepareGbotOptions {
                user_prefs: UserBotOptionPrefs {
                    preferred_server: prefs.preferred_server.clone(),
                    ..UserBotOptionPrefs::default()
                },
                explicit_story_hint: None,
            },
        )
        .unwrap_or_else(|e| {
            panic!(
                "mission '{}' failed prepare_gbot_for_engine: {e}",
                mission.id
            )
        });

        assert!(
            prepared.validation.valid,
            "mission '{}' invalid: {:?}",
            mission.id, prepared.validation.errors
        );
        assert_eq!(
            prepared.options_guard.category,
            BotCategory::NonStory,
            "compiled mission '{}' must be NonStory",
            mission.id
        );
        assert!(
            !prepared
                .validation
                .warnings
                .iter()
                .any(|w| w.contains("unsupported_command")
                    || w.contains("Blank")
                    || w.contains("no-op")),
            "mission '{}' emitted disallowed warning(s): {:?}",
            mission.id,
            prepared.validation.warnings
        );
    }
}

#[test]
fn normalizer_rewrites_blank_cell_is_not_guard_and_troll_pad() {
    let mut bot = base_gbot(json!([
        { "$type": "Grimoire.Botting.Commands.Misc.CmdLabel, Grimoire", "Name": "UNBANK" },
        {
            "$type": "Grimoire.Botting.Commands.Misc.Statements.CmdCellIsNot, Grimoire",
            "Tag": "Map",
            "Text": "Cell is not",
            "Value1": "Blank",
            "Value2": ""
        },
        {
            "$type": "Grimoire.Botting.Commands.Map.CmdMoveToCell, Grimoire",
            "Cell": "Blank",
            "Pad": "Weeb"
        },
        {
            "$type": "Grimoire.Botting.Commands.Misc.Statements.CmdCellIsNot, Grimoire",
            "Tag": "Map",
            "Text": "Cell is not",
            "Value1": "Blank",
            "Value2": ""
        },
        { "$type": "Grimoire.Botting.Commands.Misc.CmdGotoLabel, Grimoire", "Label": "UNBANK" },
        {
            "$type": "Grimoire.Botting.Commands.Map.CmdJoin, Grimoire",
            "Map": "battleon",
            "Cell": "Blank",
            "Pad": "Weeb"
        }
    ]));

    let report = normalize_gbot_for_engine(&mut bot);
    assert_eq!(report.normalized_count, 4);

    let cmds = bot["Commands"]["$values"].as_array().unwrap();
    assert_eq!(cmds[1].get("Value1").and_then(Value::as_str), Some("Enter"));
    assert_eq!(cmds[2].get("Cell").and_then(Value::as_str), Some("Enter"));
    assert_eq!(cmds[2].get("Pad").and_then(Value::as_str), Some("Spawn"));
    assert_eq!(cmds[3].get("Value1").and_then(Value::as_str), Some("Enter"));
    assert_eq!(cmds[5].get("Cell").and_then(Value::as_str), Some("Enter"));
    assert_eq!(cmds[5].get("Pad").and_then(Value::as_str), Some("Spawn"));

    let v = validate_gbot(&bot);
    assert!(v.valid, "post-normalize errors: {:?}", v.errors);
}

#[test]
fn normalizer_rewrites_cmd_cell_is_and_trimmed_case_insensitive_blank() {
    let mut bot = base_gbot(json!([
        {
            "$type": "Grimoire.Botting.Commands.Misc.Statements.CmdCellIs, Grimoire",
            "Value1": "blank",
            "Value2": ""
        },
        {
            "$type": "Grimoire.Botting.Commands.Misc.Statements.CmdCellIsNot, Grimoire",
            "Value1": " BLANK ",
            "Value2": ""
        },
        {
            "$type": "Grimoire.Botting.Commands.Map.CmdMoveToCell, Grimoire",
            "Cell": " bLaNk ",
            "Pad": "CustomPad"
        },
        // Missing / non-string fields must be handled safely without panicking.
        { "$type": "Grimoire.Botting.Commands.Misc.Statements.CmdCellIs, Grimoire" },
        { "$type": "Grimoire.Botting.Commands.Misc.Statements.CmdCellIsNot, Grimoire", "Value1": 42 },
        { "$type": "Grimoire.Botting.Commands.Map.CmdMoveToCell, Grimoire", "Cell": null, "Pad": 7 }
    ]));

    let report = normalize_gbot_for_engine(&mut bot);
    assert_eq!(report.normalized_count, 3);

    let cmds = bot["Commands"]["$values"].as_array().unwrap();
    assert_eq!(cmds[0].get("Value1").and_then(Value::as_str), Some("Enter"));
    assert_eq!(cmds[1].get("Value1").and_then(Value::as_str), Some("Enter"));
    assert_eq!(cmds[2].get("Cell").and_then(Value::as_str), Some("Enter"));
    assert_eq!(cmds[2].get("Pad").and_then(Value::as_str), Some("Spawn"));
    assert_eq!(cmds[3].get("Value1"), None);
    assert_eq!(cmds[4].get("Value1"), Some(&json!(42)));
    assert_eq!(cmds[5].get("Cell"), Some(&Value::Null));
    assert_eq!(cmds[5].get("Pad"), Some(&json!(7)));
}

#[test]
fn normalizer_preserves_non_blank_cells_and_pads() {
    let mut bot = base_gbot(json!([
        {
            "$type": "Grimoire.Botting.Commands.Misc.Statements.CmdCellIsNot, Grimoire",
            "Value1": "r2",
            "Value2": ""
        },
        {
            "$type": "Grimoire.Botting.Commands.Map.CmdMoveToCell, Grimoire",
            "Cell": "r2",
            "Pad": "Left"
        },
        {
            "$type": "Grimoire.Botting.Commands.Map.CmdJoin, Grimoire",
            "Map": "necropolis",
            "Cell": "r2",
            "Pad": "Left"
        }
    ]));
    let original = bot.clone();

    let report = normalize_gbot_for_engine(&mut bot);
    assert_eq!(report.normalized_count, 0);
    assert_eq!(bot, original);
}

#[test]
fn normalizer_blank_cell_guards_are_idempotent() {
    let mut bot = base_gbot(json!([
        {
            "$type": "Grimoire.Botting.Commands.Misc.Statements.CmdCellIsNot, Grimoire",
            "Value1": "Blank",
            "Value2": ""
        },
        {
            "$type": "Grimoire.Botting.Commands.Map.CmdMoveToCell, Grimoire",
            "Cell": "Blank",
            "Pad": "Weeb"
        },
        {
            "$type": "Grimoire.Botting.Commands.Misc.Statements.CmdCellIs, Grimoire",
            "Value1": " blank ",
            "Value2": ""
        },
        {
            "$type": "Grimoire.Botting.Commands.Map.CmdJoin, Grimoire",
            "Map": "battleon",
            "Cell": "BLANK",
            "Pad": "Weeb"
        }
    ]));

    let first = normalize_gbot_for_engine(&mut bot);
    assert_eq!(first.normalized_count, 4);
    let after_first = bot.clone();

    let second = normalize_gbot_for_engine(&mut bot);
    assert_eq!(second.normalized_count, 0);
    assert_eq!(bot, after_first);
}
