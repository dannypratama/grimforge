//! Corpus regression harness for GrimForge v0.9 Phase 4.
//!
//! Runs a synthetic fixture unconditionally in CI, and runs the full corpus sweep
//! whenever `GRIMFORGE_GBOT_CORPUS` points to a local `.gbot` folder (e.g.
//! `bots/GrimForge-Pack`, automatically skipping `_quarantine`).

use grimforge_core::{PrepareGbotOptions, UserBotOptionPrefs, prepare_gbot_for_engine};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

fn assert_prepared_invariants(label: &str, raw_json: &str) {
    let opts = PrepareGbotOptions {
        user_prefs: UserBotOptionPrefs::default(),
        explicit_story_hint: None,
    };
    let prepared = prepare_gbot_for_engine(raw_json, &opts)
        .unwrap_or_else(|e| panic!("[{label}] failed prepare_gbot_for_engine: {e}"));

    assert!(
        prepared.validation.valid,
        "[{label}] invalid post-normalize: {:?}",
        prepared.validation.errors
    );
    assert!(
        !prepared
            .validation
            .warnings
            .iter()
            .any(|w| w.contains("unsupported_command")),
        "[{label}] unexpected unsupported_command: {:?}",
        prepared.validation.warnings
    );

    let cmds = prepared.value["Commands"]["$values"]
        .as_array()
        .expect("Commands.$values must be an array");
    for (idx, cmd) in cmds.iter().enumerate() {
        let cmd_type = cmd.get("$type").and_then(Value::as_str).unwrap_or("");
        if cmd_type.contains("CmdJoin") || cmd_type.contains("CmdMoveToCell") {
            let cell = cmd.get("Cell").and_then(Value::as_str).unwrap_or("");
            let pad = cmd.get("Pad").and_then(Value::as_str).unwrap_or("");
            assert!(
                !cell.trim().eq_ignore_ascii_case("blank")
                    && !pad.trim().eq_ignore_ascii_case("blank"),
                "[{label}] fake 'Blank' survived on {cmd_type} at command #{idx}: {cmd}"
            );
        }
        if cmd_type.contains("CmdCellIs") {
            let val1 = cmd.get("Value1").and_then(Value::as_str).unwrap_or("");
            assert!(
                !val1.trim().eq_ignore_ascii_case("blank"),
                "[{label}] fake 'Blank' survived on {cmd_type} at command #{idx}: {cmd}"
            );
        }
        if cmd_type.contains("CmdCompleteQuest")
            && let Some(ct) = cmd.get("CompleteTry").and_then(Value::as_i64)
        {
            assert!(
                ct <= 1,
                "[{label}] CompleteTry={ct} survived at command #{idx}"
            );
        }
        if cmd_type.contains("CmdProvoke") || cmd_type.contains("CmdToggleProvoke") {
            assert_ne!(
                cmd.get("Set").and_then(Value::as_bool),
                Some(true),
                "[{label}] CmdProvoke(Set=true) survived at command #{idx}"
            );
        }
        if cmd_type.contains("CmdLabel") {
            let name = cmd.get("Name").and_then(Value::as_str).unwrap_or("");
            assert!(
                !name.to_ascii_uppercase().starts_with("PROBE_"),
                "[{label}] speculative PROBE_ label found at command #{idx}: {name}"
            );
        }
    }
}

fn collect_gbot_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in rd.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if path
                .file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.eq_ignore_ascii_case("_quarantine"))
            {
                continue;
            }
            collect_gbot_files(&path, out);
        } else if path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("gbot"))
        {
            out.push(path);
        }
    }
}

#[test]
fn synthetic_corpus_satisfies_all_five_v09_invariants() {
    let dirty = json!({
        "$type": "Grimoire.Botting.Configuration, Grimoire",
        "Commands": {
            "$type": "System.Collections.Generic.List`1[[Grimoire.Botting.IBotCommand, Grimoire]], mscorlib",
            "$values": [
                { "$type": "Grimoire.Botting.Commands.Map.CmdJoin, Grimoire", "Map": "battleon", "Cell": "Blank", "Pad": "Blank" },
                { "$type": "Grimoire.Botting.Commands.Map.CmdMoveToCell, Grimoire", "Cell": "Blank", "Pad": "Spawn" },
                { "$type": "Grimoire.Botting.Commands.Misc.CmdProvoke, Grimoire", "Set": true },
                { "$type": "Grimoire.Botting.Commands.Combat.CmdKillFor, Grimoire", "Monster": "Slime", "ItemName": "", "QuestId": 42 },
                { "$type": "Grimoire.Botting.Commands.Quest.CmdCompleteQuest, Grimoire", "Quest": { "QuestID": 42 }, "InBlank": true, "CompleteTry": 3 },
                { "$type": "Grimoire.Botting.Commands.Misc.CmdStopBot, Grimoire" }
            ]
        },
        "Skills": { "$type": "System.Collections.Generic.List`1[[Grimoire.Game.Data.Skill, Grimoire]], mscorlib", "$values": [] },
        "Quests": { "$type": "System.Collections.Generic.List`1[[Grimoire.Game.Data.Quest, Grimoire]], mscorlib", "$values": [] },
        "Drops": { "$type": "System.Collections.Generic.List`1[[System.String, mscorlib]], mscorlib", "$values": [] },
        "Server": { "$type": "Grimoire.Game.Data.Server, Grimoire", "sName": "Artix" }
    });
    assert_prepared_invariants("synthetic_dirty", &serde_json::to_string(&dirty).unwrap());
}

#[test]
fn real_corpus_sweep_when_env_var_is_set() {
    let Ok(root_str) = std::env::var("GRIMFORGE_GBOT_CORPUS") else {
        return;
    };
    let root = PathBuf::from(root_str);
    assert!(
        root.is_dir(),
        "GRIMFORGE_GBOT_CORPUS is not a directory: {}",
        root.display()
    );

    let mut files = Vec::new();
    collect_gbot_files(&root, &mut files);
    files.sort();
    assert!(
        !files.is_empty(),
        "no .gbot files found in {}",
        root.display()
    );

    for path in &files {
        let raw = std::fs::read_to_string(path)
            .unwrap_or_else(|e| panic!("failed to read {}: {e}", path.display()));
        let rel = path
            .strip_prefix(&root)
            .unwrap_or(path)
            .to_string_lossy()
            .to_string();
        assert_prepared_invariants(&rel, &raw);
    }
}
