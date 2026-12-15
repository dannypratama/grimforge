//! Account-tailored `.gbot` mission compiler, universal patcher, and validator.

use crate::CoreError;
use crate::catalog::{GameCatalog, MissionSpec, MissionStep};
use crate::loadout::{GearSlot, LoadoutBundle, PresetKey, RoleKey};
use crate::types::{AccountPreferences, ItemLocation, NormalizedSnapshot};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

const ROOT_TYPE: &str = "Grimoire.Botting.Configuration, Grimoire";
const COMMAND_LIST_TYPE: &str =
    "System.Collections.Generic.List`1[[Grimoire.Botting.IBotCommand, Grimoire]], mscorlib";
const SKILL_LIST_TYPE: &str =
    "System.Collections.Generic.List`1[[Grimoire.Game.Data.Skill, Grimoire]], mscorlib";
const QUEST_LIST_TYPE: &str =
    "System.Collections.Generic.List`1[[Grimoire.Game.Data.Quest, Grimoire]], mscorlib";
const BOOST_LIST_TYPE: &str =
    "System.Collections.Generic.List`1[[Grimoire.Game.Data.InventoryItem, Grimoire]], mscorlib";
const STRING_LIST_TYPE: &str =
    "System.Collections.Generic.List`1[[System.String, mscorlib]], mscorlib";

const PREFLIGHT_START_LABEL: &str = "GRIMFORGE_PREFLIGHT_START";
const PREFLIGHT_END_LABEL: &str = "GRIMFORGE_PREFLIGHT_END";

pub struct BotAdaptContext<'a> {
    pub catalog: &'a GameCatalog,
    pub snapshot: &'a NormalizedSnapshot,
    pub preferences: &'a AccountPreferences,
    pub loadouts: &'a LoadoutBundle,
    pub role: Option<RoleKey>,
    pub preset_key: Option<PresetKey>,
    pub class_override: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GbotValidationResult {
    pub valid: bool,
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CompiledBotSummary {
    pub chosen_class: Option<String>,
    pub preset_key: PresetKey,
    pub server: String,
    pub skills_replaced: bool,
    pub preflight_items: Vec<String>,
    pub unbank_items: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CompiledBotResult {
    pub gbot: Value,
    pub validation: GbotValidationResult,
    pub summary: CompiledBotSummary,
}

/// Validates a Grimlite Ri / Grimoire `.gbot` JSON payload.
pub fn validate_gbot(raw_gbot: &Value) -> GbotValidationResult {
    let mut errors = Vec::new();
    let mut warnings = Vec::new();

    let Some(obj) = raw_gbot.as_object() else {
        return GbotValidationResult {
            valid: false,
            errors: vec!["Bot payload must be a JSON object.".to_string()],
            warnings,
        };
    };

    if obj.get("$type").and_then(Value::as_str) != Some(ROOT_TYPE) {
        errors.push(
            "Missing or invalid root $type (\"Grimoire.Botting.Configuration, Grimoire\")."
                .to_string(),
        );
    }

    match obj
        .get("Commands")
        .and_then(|c| c.get("$values"))
        .and_then(Value::as_array)
    {
        None => errors.push("Missing Commands.$values array.".to_string()),
        Some(commands) if commands.is_empty() => {
            errors.push("Commands.$values must contain at least one command.".to_string());
        }
        Some(commands) => {
            for (idx, cmd) in commands.iter().enumerate() {
                let has_type = cmd
                    .as_object()
                    .and_then(|o| o.get("$type"))
                    .and_then(Value::as_str)
                    .is_some();
                if !has_type {
                    errors.push(format!("Command at index {idx} is missing a string $type."));
                }
            }
        }
    }

    match obj
        .get("Skills")
        .and_then(|s| s.get("$values"))
        .and_then(Value::as_array)
    {
        None => warnings.push(
            "Missing Skills.$values array; bot will rely on default auto-attack only.".to_string(),
        ),
        Some(skills) if skills.is_empty() => warnings.push(
            "Skills.$values is empty; configure class skills in Grimlite Ri or data/classes.json."
                .to_string(),
        ),
        Some(_) => {}
    }

    if let Some(quests) = obj
        .get("Quests")
        .and_then(|q| q.get("$values"))
        .and_then(Value::as_array)
    {
        for (idx, q) in quests.iter().enumerate() {
            let valid_id = q
                .as_object()
                .and_then(|o| o.get("QuestID"))
                .and_then(Value::as_i64)
                .is_some_and(|id| id > 0);
            if !valid_id {
                errors.push(format!("Quest at index {idx} has invalid QuestID."));
            }
        }
    }

    let server_name_ok = obj
        .get("Server")
        .and_then(Value::as_object)
        .and_then(|s| s.get("sName"))
        .and_then(Value::as_str)
        .is_some_and(|name| !name.trim().is_empty());
    if !server_name_ok {
        warnings.push("Server.sName is unset.".to_string());
    }

    GbotValidationResult {
        valid: errors.is_empty(),
        errors,
        warnings,
    }
}

fn is_preflight_label(cmd: &Value, expected: &str) -> bool {
    cmd.get("$type").and_then(Value::as_str)
        == Some("Grimoire.Botting.Commands.Misc.CmdLabel, Grimoire")
        && cmd.get("Name").and_then(Value::as_str) == Some(expected)
}

fn strip_existing_preflight(commands: &[Value]) -> Vec<Value> {
    let start_pos = commands
        .iter()
        .position(|c| is_preflight_label(c, PREFLIGHT_START_LABEL));
    let Some(start) = start_pos else {
        return commands.to_vec();
    };
    let end_rel = commands[start + 1..]
        .iter()
        .position(|c| is_preflight_label(c, PREFLIGHT_END_LABEL));
    let Some(rel) = end_rel else {
        // Unpaired START label: preserve commands rather than truncating the bot.
        return commands.to_vec();
    };
    let end = start + 1 + rel;
    let mut result = Vec::with_capacity(commands.len().saturating_sub(end - start + 1));
    result.extend_from_slice(&commands[..start]);
    result.extend_from_slice(&commands[end + 1..]);
    result
}

struct PreflightResult {
    commands: Vec<Value>,
    preflight_items: Vec<String>,
    unbank_items: Vec<String>,
}

fn build_preflight_commands(
    chosen_class: Option<&str>,
    preset_key: PresetKey,
    snapshot: &NormalizedSnapshot,
    loadouts: &LoadoutBundle,
) -> PreflightResult {
    let mut to_process: Vec<(String, ItemLocation)> = Vec::new();
    if let Some(cls) = chosen_class {
        let loc = snapshot
            .items
            .iter()
            .find(|i| i.name.eq_ignore_ascii_case(cls))
            .map(|i| i.location)
            .unwrap_or(ItemLocation::Inventory);
        to_process.push((cls.to_string(), loc));
    }
    if let Some(preset) = loadouts.presets.get(&preset_key) {
        for slot in GearSlot::ALL {
            if let Some(sel) = preset.slots.get(&slot) {
                to_process.push((sel.name.clone(), sel.location));
            }
        }
    }

    if to_process.is_empty() {
        return PreflightResult {
            commands: Vec::new(),
            preflight_items: Vec::new(),
            unbank_items: Vec::new(),
        };
    }

    let mut commands = Vec::new();
    let mut preflight_items = Vec::new();
    let mut unbank_items = Vec::new();

    commands.push(json!({
        "$type": "Grimoire.Botting.Commands.Misc.CmdLabel, Grimoire",
        "Name": PREFLIGHT_START_LABEL,
    }));

    for (name, location) in to_process {
        preflight_items.push(name.clone());
        if location == ItemLocation::Bank {
            unbank_items.push(name.clone());
        }
        // Always emit guarded bank transfer before equip so the .gbot stays resilient
        // even if the player later moves the class or boost gear between Inventory and Bank.
        commands.push(json!({
            "$type": "Grimoire.Botting.Commands.Misc.Statements.CmdNotInInventory, Grimoire",
            "Tag": "Item",
            "Text": "Is not in inventory",
            "Value1": name,
            "Value2": "1",
        }));
        commands.push(json!({
            "$type": "Grimoire.Botting.Commands.Item.CmdBankTransfer, Grimoire",
            "TransferFromBank": true,
            "ItemName": name,
        }));
        commands.push(json!({
            "$type": "Grimoire.Botting.Commands.Item.CmdEquip, Grimoire",
            "ItemName": name,
        }));
    }

    commands.push(json!({
        "$type": "Grimoire.Botting.Commands.Misc.CmdLabel, Grimoire",
        "Name": PREFLIGHT_END_LABEL,
    }));

    PreflightResult {
        commands,
        preflight_items,
        unbank_items,
    }
}

fn resolve_class_and_skills(context: &BotAdaptContext<'_>) -> (Option<String>, Vec<Value>) {
    let role = context.role.unwrap_or(RoleKey::Farm);
    let chosen_class = context
        .class_override
        .clone()
        .or_else(|| {
            context
                .loadouts
                .role_presets
                .get(&role)
                .and_then(|p| p.class_name.clone())
        })
        .or_else(|| context.loadouts.enhancement_plan.active_class.clone());

    let Some(cls_name) = chosen_class else {
        return (None, Vec::new());
    };

    let Some(cls_entry) = context
        .catalog
        .classes
        .classes
        .iter()
        .find(|c| c.name.eq_ignore_ascii_case(&cls_name))
    else {
        return (Some(cls_name), Vec::new());
    };

    if cls_entry.skill_rotation.is_empty() {
        return (Some(cls_name), Vec::new());
    }

    let skills = cls_entry
        .skill_rotation
        .iter()
        .map(|s| {
            let mut obj = Map::new();
            obj.insert(
                "$type".to_string(),
                Value::String("Grimoire.Game.Data.Skill, Grimoire".to_string()),
            );
            obj.insert("Text".to_string(), Value::String(s.text.clone()));
            obj.insert("Index".to_string(), Value::String(s.index.clone()));
            if let Some(t) = s.skill_type {
                obj.insert("Type".to_string(), json!(t));
            }
            if let Some(st) = s.s_type {
                obj.insert("SType".to_string(), json!(st));
            }
            if let Some(sv) = s.safe_value {
                obj.insert("SafeValue".to_string(), json!(sv));
            }
            Value::Object(obj)
        })
        .collect();

    (Some(cls_name), skills)
}

fn update_description_tag(base_desc: &str, tag: &str) -> String {
    const MARKER: &str = "[GrimForge adapted:";
    if let Some(start) = base_desc.find(MARKER)
        && let Some(rel_end) = base_desc[start..].find(']')
    {
        let end = start + rel_end + 1;
        let mut out = String::with_capacity(base_desc.len() + tag.len());
        out.push_str(&base_desc[..start]);
        out.push_str(tag);
        out.push_str(&base_desc[end..]);
        return out;
    }
    if base_desc.is_empty() {
        tag.to_string()
    } else {
        format!("{base_desc} {tag}")
    }
}

/// Patches an external or upstream `.gbot` JSON configuration with an idempotent Pre-Flight Block,
/// account-matched class skills, and preferred server settings.
pub fn patch_gbot(
    raw_gbot: &Value,
    context: &BotAdaptContext<'_>,
) -> Result<CompiledBotResult, CoreError> {
    let pre_check = validate_gbot(raw_gbot);
    if !pre_check.valid {
        return Err(CoreError::InvalidGbot(pre_check.errors.join(" ")));
    }

    let mut cloned = raw_gbot.clone();
    let preset_key = context.preset_key.unwrap_or(PresetKey::All);
    let (chosen_class, skills) = resolve_class_and_skills(context);
    let preflight = build_preflight_commands(
        chosen_class.as_deref(),
        preset_key,
        context.snapshot,
        context.loadouts,
    );

    let existing_cmds = cloned["Commands"]["$values"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    let cleaned = strip_existing_preflight(&existing_cmds);
    let needs_end_label = preflight.commands.is_empty()
        && cleaned.iter().any(|c| {
            c.get("$type").and_then(Value::as_str)
                == Some("Grimoire.Botting.Commands.Misc.CmdGotoLabel, Grimoire")
                && c.get("Name").and_then(Value::as_str) == Some(PREFLIGHT_END_LABEL)
        })
        && !cleaned
            .iter()
            .any(|c| is_preflight_label(c, PREFLIGHT_END_LABEL));
    let mut merged_cmds = Vec::with_capacity(
        preflight.commands.len() + cleaned.len() + usize::from(needs_end_label) * 2,
    );
    if needs_end_label {
        merged_cmds.push(json!({
            "$type": "Grimoire.Botting.Commands.Misc.CmdLabel, Grimoire",
            "Name": PREFLIGHT_START_LABEL,
        }));
        merged_cmds.push(json!({
            "$type": "Grimoire.Botting.Commands.Misc.CmdLabel, Grimoire",
            "Name": PREFLIGHT_END_LABEL,
        }));
    } else {
        merged_cmds.extend(preflight.commands);
    }
    merged_cmds.extend(cleaned);
    cloned["Commands"]["$values"] = Value::Array(merged_cmds);

    let mut skills_replaced = false;
    if !skills.is_empty() {
        cloned["Skills"] = json!({
            "$type": SKILL_LIST_TYPE,
            "$values": skills,
        });
        skills_replaced = true;
    }

    // Upstream Grimlite Ri (`bot/src/engine/gbot.rs` & `runner.rs::perform_auto_relogin`)
    // resolves servers dynamically by `sName` via `connectServer`; omit hardcoded `sIP`.
    let server_name = context.preferences.preferred_server.clone();
    cloned["Server"] = json!({
        "$type": "Grimoire.Game.Data.Server, Grimoire",
        "sName": server_name,
    });

    if let Some(root) = cloned.as_object_mut() {
        root.insert("AutoRelogin".to_string(), Value::Bool(true));
        root.insert("InfiniteAttackRange".to_string(), Value::Bool(true));
        root.insert("SkipCutscenes".to_string(), Value::Bool(true));

        let base_desc = root
            .get("Description")
            .and_then(Value::as_str)
            .unwrap_or("");
        let tag = format!(
            "[GrimForge adapted: class={}, preset={}, server={}]",
            chosen_class.as_deref().unwrap_or("keep"),
            preset_key.as_str(),
            server_name
        );
        let updated_desc = update_description_tag(base_desc, &tag);
        root.insert("Description".to_string(), Value::String(updated_desc));
    }

    let validation = validate_gbot(&cloned);
    if !validation.valid {
        return Err(CoreError::InvalidGbot(validation.errors.join(" ")));
    }
    Ok(CompiledBotResult {
        gbot: cloned,
        validation,
        summary: CompiledBotSummary {
            chosen_class,
            preset_key,
            server: server_name,
            skills_replaced,
            preflight_items: preflight.preflight_items,
            unbank_items: preflight.unbank_items,
        },
    })
}

fn compile_mission_step(step: &MissionStep) -> Vec<Value> {
    match step {
        MissionStep::EnsureMap { map, cell, pad } => vec![
            json!({
                "$type": "Grimoire.Botting.Commands.Misc.Statements.CmdMapIsNot, Grimoire",
                "Value1": map,
                "Value2": "",
            }),
            json!({
                "$type": "Grimoire.Botting.Commands.Map.CmdJoin, Grimoire",
                "Map": map,
                "Cell": cell,
                "Pad": pad,
            }),
        ],
        MissionStep::EnsureCell { cell, pad } => vec![
            json!({
                "$type": "Grimoire.Botting.Commands.Misc.Statements.CmdCellIsNot, Grimoire",
                "Value1": cell,
                "Value2": "",
            }),
            json!({
                "$type": "Grimoire.Botting.Commands.Map.CmdMoveToCell, Grimoire",
                "Cell": cell,
                "Pad": pad,
            }),
        ],
        MissionStep::Kill { monster } => vec![json!({
            "$type": "Grimoire.Botting.Commands.Combat.CmdKill, Grimoire",
            "Monster": monster,
        })],
        MissionStep::KillFor {
            monster,
            item_name,
            quantity,
            is_temp,
        } => vec![json!({
            "$type": "Grimoire.Botting.Commands.Combat.CmdKillFor, Grimoire",
            "Monster": monster,
            "ItemName": item_name,
            "ItemType": if *is_temp { 1 } else { 0 },
            "Quantity": quantity,
        })],
        MissionStep::AcceptQuest { quest_id } => vec![json!({
            "$type": "Grimoire.Botting.Commands.Quest.CmdAcceptQuest, Grimoire",
            "Quest": {
                "$type": "Grimoire.Game.Data.Quest, Grimoire",
                "QuestID": quest_id,
                "Text": quest_id.to_string(),
            }
        })],
        MissionStep::CompleteQuest { quest_id, item_id } => {
            let mut quest = Map::new();
            quest.insert(
                "$type".to_string(),
                Value::String("Grimoire.Game.Data.Quest, Grimoire".to_string()),
            );
            quest.insert("QuestID".to_string(), json!(quest_id));
            if let Some(item_id) = item_id {
                quest.insert("ItemId".to_string(), Value::String(item_id.clone()));
            }
            quest.insert("Text".to_string(), Value::String(quest_id.to_string()));
            vec![json!({
                "$type": "Grimoire.Botting.Commands.Quest.CmdCompleteQuest, Grimoire",
                "Quest": Value::Object(quest),
            })]
        }
        MissionStep::MapItem { item_id } => vec![json!({
            "$type": "Grimoire.Botting.Commands.Item.CmdMapItem, Grimoire",
            "ItemId": item_id,
        })],
        MissionStep::Rest { full } => vec![json!({
            "$type": "Grimoire.Botting.Commands.Combat.CmdRest, Grimoire",
            "Full": full,
        })],
    }
}

/// Compiles a declarative [`MissionSpec`] into a complete validated `.gbot` tailored to the account.
pub fn compile_mission_spec(
    spec: &MissionSpec,
    context: &BotAdaptContext<'_>,
) -> Result<CompiledBotResult, CoreError> {
    if spec.schema_version != 1 {
        return Err(CoreError::InvalidMissionSpec(format!(
            "unsupported schemaVersion {}",
            spec.schema_version
        )));
    }
    if spec.steps.is_empty() {
        return Err(CoreError::InvalidMissionSpec(
            "mission spec must contain at least one step".to_string(),
        ));
    }

    let mut body_commands = Vec::new();
    for step in &spec.steps {
        body_commands.extend(compile_mission_step(step));
    }
    body_commands.push(json!({
        "$type": "Grimoire.Botting.Commands.Misc.CmdGotoLabel, Grimoire",
        "Name": PREFLIGHT_END_LABEL,
    }));

    let quests: Vec<Value> = spec
        .quests
        .iter()
        .map(|id| {
            json!({
                "$type": "Grimoire.Game.Data.Quest, Grimoire",
                "QuestID": id,
                "Text": id.to_string(),
                "IsInProgress": true,
            })
        })
        .collect();

    let server_name = &context.preferences.preferred_server;
    let base_gbot = json!({
        "$type": ROOT_TYPE,
        "Commands": {
            "$type": COMMAND_LIST_TYPE,
            "$values": body_commands,
        },
        "Skills": {
            "$type": SKILL_LIST_TYPE,
            "$values": [],
        },
        "Quests": {
            "$type": QUEST_LIST_TYPE,
            "$values": quests,
        },
        "Boosts": {
            "$type": BOOST_LIST_TYPE,
            "$values": [],
        },
        "Drops": {
            "$type": STRING_LIST_TYPE,
            "$values": spec.drops,
        },
        "Server": {
            "$type": "Grimoire.Game.Data.Server, Grimoire",
            "sName": server_name,
        },
        "Author": "GrimForge",
        "Description": spec.description,
        "ExitCombatBeforeRest": true,
        "EnablePickup": !spec.drops.is_empty(),
        "AutoRelogin": true,
        "RelogDelay": 5000,
        "RelogRetryUponFailure": true,
        "BotDelay": 500,
        "SkipDelayIndexIf": true,
        "InfiniteAttackRange": true,
        "SkipCutscenes": true,
        "WalkSpeed": 20,
        "NotifyUponDrop": {
            "$type": STRING_LIST_TYPE,
            "$values": [],
        },
    });

    let effective_ctx = BotAdaptContext {
        catalog: context.catalog,
        snapshot: context.snapshot,
        preferences: context.preferences,
        loadouts: context.loadouts,
        role: Some(context.role.unwrap_or(spec.role)),
        preset_key: Some(context.preset_key.unwrap_or(spec.recommended_preset)),
        class_override: context.class_override.clone(),
    };

    patch_gbot(&base_gbot, &effective_ctx)
}
