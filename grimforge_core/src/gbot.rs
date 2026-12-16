//! Account-tailored `.gbot` mission compiler, universal patcher, and validator.

use crate::CoreError;
use crate::catalog::{
    ClassTier, DailyWeeklyTask, GameCatalog, MissionSpec, MissionStep, TaskCadence,
};
use crate::loadout::{GearSlot, LoadoutBundle, PresetKey, RoleKey};
use crate::types::{
    AccountPreferences, CombatMode, EquipmentSlot, ItemLocation, NormalizedItem, NormalizedSnapshot,
};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use std::collections::HashSet;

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
    pub combat_mode: Option<CombatMode>,
    pub auto_attach_boosts: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "camelCase")]
pub enum MissionReadiness {
    Ready,
    NeedLevel { required: u16, current: u16 },
    AlreadyDone { reason: String },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AdaptiveCombatTier {
    EarlyMidSustain,
    EndgameFast,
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
    #[serde(default)]
    pub attached_boosts: Vec<String>,
    #[serde(default)]
    pub skipped_steps: Vec<String>,
    #[serde(default)]
    pub sanitized_replacements: Vec<String>,
    #[serde(default = "default_combat_tier")]
    pub combat_tier: AdaptiveCombatTier,
}

const fn default_combat_tier() -> AdaptiveCombatTier {
    AdaptiveCombatTier::EarlyMidSustain
}

/// Evaluates whether the player is ready to run `spec`, under-leveled, or already finished it.
pub fn evaluate_mission_readiness(
    spec: &MissionSpec,
    snapshot: &NormalizedSnapshot,
    reference_level: u16,
) -> MissionReadiness {
    let owned_lower: HashSet<String> = snapshot
        .items
        .iter()
        .map(|i| i.name.to_ascii_lowercase())
        .collect();

    if !spec.target_items.is_empty()
        && spec
            .target_items
            .iter()
            .all(|t| owned_lower.contains(&t.to_ascii_lowercase()))
    {
        return MissionReadiness::AlreadyDone {
            reason: format!("Already owned: {}", spec.target_items.join(", ")),
        };
    }

    if let Some(target_fac) = &spec.target_faction {
        let current_rank = snapshot
            .factions
            .iter()
            .find(|f| f.name.eq_ignore_ascii_case(&target_fac.name))
            .map(|f| f.rank)
            .unwrap_or(0);
        if current_rank >= target_fac.target_rank && spec.target_items.is_empty() {
            return MissionReadiness::AlreadyDone {
                reason: format!("{} already Rank {current_rank}", target_fac.name),
            };
        }
    }

    if let Some(min_lvl) = spec.min_level
        && reference_level < min_lvl
    {
        return MissionReadiness::NeedLevel {
            required: min_lvl,
            current: reference_level,
        };
    }

    MissionReadiness::Ready
}

/// Returns the account's adaptive combat tier (mid-game sustain vs endgame full-speed).
pub fn detect_adaptive_combat_tier(
    snapshot: &NormalizedSnapshot,
    catalog: &GameCatalog,
    reference_level: u16,
) -> AdaptiveCombatTier {
    if reference_level < 80 {
        return AdaptiveCombatTier::EarlyMidSustain;
    }
    let endgame_names: HashSet<String> = catalog
        .classes
        .classes
        .iter()
        .filter(|c| {
            matches!(
                c.tier,
                ClassTier::Endgame | ClassTier::CoreSupport | ClassTier::Chrono
            )
        })
        .map(|c| c.name.to_ascii_lowercase())
        .collect();
    let has_strong_class = snapshot.items.iter().any(|item| {
        item.slot == EquipmentSlot::Class && endgame_names.contains(&item.name.to_ascii_lowercase())
    });
    if has_strong_class {
        AdaptiveCombatTier::EndgameFast
    } else {
        AdaptiveCombatTier::EarlyMidSustain
    }
}

/// Scans `ServerUse` boost items in Inventory & Bank matching the target [`PresetKey`].
pub fn find_matching_server_boosts<'a>(
    snapshot: &'a NormalizedSnapshot,
    preset_key: PresetKey,
) -> Vec<&'a NormalizedItem> {
    let want_categories: &[&str] = match preset_key {
        PresetKey::ExpCp => &["xp", "cp"],
        PresetKey::Rep => &["rep"],
        PresetKey::Gold => &["gold"],
        _ => return Vec::new(),
    };

    let mut chosen: Vec<&'a NormalizedItem> = Vec::new();
    for &cat in want_categories {
        let candidate = snapshot
            .items
            .iter()
            .filter(|i| i.item_type.eq_ignore_ascii_case("ServerUse") && i.quantity > 0)
            .filter(|i| boost_matches_category(&i.name, cat))
            .max_by_key(|i| {
                // Prefer Inventory over Bank, then higher quantity.
                let loc_rank = i64::from(i.location == ItemLocation::Inventory) * 10_000;
                loc_rank + i.quantity
            });
        if let Some(item) = candidate
            && !chosen
                .iter()
                .any(|c| c.name.eq_ignore_ascii_case(&item.name))
        {
            chosen.push(item);
        }
    }
    chosen
}

fn boost_matches_category(name: &str, category: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    if !lower.contains("boost") {
        return false;
    }
    match category {
        "xp" => lower.contains("xp") || lower.contains("exp"),
        "cp" => lower.contains("class") || lower.contains("cp"),
        "rep" => lower.contains("rep"),
        "gold" => lower.contains("gold"),
        _ => false,
    }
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
            warnings.extend(inspect_cmd_packet_safety(commands));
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
    boost_items: &[&NormalizedItem],
) -> PreflightResult {
    let mut to_equip: Vec<(String, ItemLocation)> = Vec::new();
    if let Some(cls) = chosen_class {
        let loc = snapshot
            .items
            .iter()
            .find(|i| i.name.eq_ignore_ascii_case(cls))
            .map(|i| i.location)
            .unwrap_or(ItemLocation::Inventory);
        to_equip.push((cls.to_string(), loc));
    }
    if let Some(preset) = loadouts.presets.get(&preset_key) {
        for slot in GearSlot::ALL {
            if let Some(sel) = preset.slots.get(&slot) {
                to_equip.push((sel.name.clone(), sel.location));
            }
        }
    }

    let banked_boosts: Vec<String> = boost_items
        .iter()
        .filter(|b| b.location == ItemLocation::Bank)
        .map(|b| b.name.clone())
        .collect();

    if to_equip.is_empty() && banked_boosts.is_empty() {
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

    for (name, location) in to_equip {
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

    // Pull banked ServerUse boosts into Inventory so Grimlite Ri's `Boosts` runner can consume them.
    for boost_name in banked_boosts {
        unbank_items.push(boost_name.clone());
        commands.push(json!({
            "$type": "Grimoire.Botting.Commands.Misc.Statements.CmdNotInInventory, Grimoire",
            "Tag": "Item",
            "Text": "Is not in inventory",
            "Value1": boost_name,
            "Value2": "1",
        }));
        commands.push(json!({
            "$type": "Grimoire.Botting.Commands.Item.CmdBankTransfer, Grimoire",
            "TransferFromBank": true,
            "ItemName": boost_name,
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

fn sanitize_community_commands(
    commands: Vec<Value>,
    chosen_class: Option<&str>,
    snapshot: &NormalizedSnapshot,
    catalog: &GameCatalog,
) -> (Vec<Value>, Vec<String>) {
    let Some(replacement) = chosen_class else {
        return (commands, Vec::new());
    };
    let owned_classes: HashSet<String> = snapshot
        .items
        .iter()
        .filter(|i| i.slot == EquipmentSlot::Class)
        .map(|i| i.name.to_ascii_lowercase())
        .collect();
    let known_classes: HashSet<String> = catalog
        .classes
        .classes
        .iter()
        .map(|c| c.name.to_ascii_lowercase())
        .collect();

    let mut sanitized = commands;
    let mut replacements: Vec<String> = Vec::new();
    let mut replaced_unowned: HashSet<String> = HashSet::new();

    for cmd in &mut sanitized {
        let cmd_type = cmd.get("$type").and_then(Value::as_str).unwrap_or("");
        if cmd_type.contains("CmdEquip")
            && let Some(item_name) = cmd
                .get("ItemName")
                .and_then(Value::as_str)
                .map(str::to_owned)
        {
            let lower = item_name.to_ascii_lowercase();
            let is_unowned_known_class =
                known_classes.contains(&lower) && !owned_classes.contains(&lower);
            if is_unowned_known_class && !item_name.eq_ignore_ascii_case(replacement) {
                if let Some(obj) = cmd.as_object_mut() {
                    obj.insert(
                        "ItemName".to_string(),
                        Value::String(replacement.to_string()),
                    );
                }
                if replaced_unowned.insert(lower) {
                    replacements.push(format!(
                        "Replaced unowned class '{item_name}' -> '{replacement}'"
                    ));
                }
            }
        }
    }

    // Also update bank-transfer / inventory check commands that referenced a replaced unowned class.
    if !replaced_unowned.is_empty() {
        for cmd in &mut sanitized {
            let is_bank_transfer = cmd
                .get("$type")
                .and_then(Value::as_str)
                .is_some_and(|t| t.contains("CmdBankTransfer"));
            let is_not_in_inv = cmd
                .get("$type")
                .and_then(Value::as_str)
                .is_some_and(|t| t.contains("CmdNotInInventory"));
            if is_bank_transfer
                && cmd
                    .get("ItemName")
                    .and_then(Value::as_str)
                    .is_some_and(|name| replaced_unowned.contains(&name.to_ascii_lowercase()))
                && let Some(obj) = cmd.as_object_mut()
            {
                obj.insert(
                    "ItemName".to_string(),
                    Value::String(replacement.to_string()),
                );
            } else if is_not_in_inv
                && cmd
                    .get("Value1")
                    .and_then(Value::as_str)
                    .is_some_and(|val1| replaced_unowned.contains(&val1.to_ascii_lowercase()))
                && let Some(obj) = cmd.as_object_mut()
            {
                obj.insert("Value1".to_string(), Value::String(replacement.to_string()));
            }
        }
    }

    (sanitized, replacements)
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

    let mode_key = context
        .combat_mode
        .unwrap_or(context.preferences.combat_mode)
        .as_str();
    let rotation = cls_entry
        .mode_rotations
        .get(mode_key)
        .filter(|r| !r.is_empty())
        .unwrap_or(&cls_entry.skill_rotation);

    if rotation.is_empty() {
        return (Some(cls_name), Vec::new());
    }

    let skills = rotation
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
    let combat_tier = detect_adaptive_combat_tier(
        context.snapshot,
        context.catalog,
        context.loadouts.reference_level,
    );
    let boost_items = if context.auto_attach_boosts {
        find_matching_server_boosts(context.snapshot, preset_key)
    } else {
        Vec::new()
    };
    let attached_boosts: Vec<String> = boost_items.iter().map(|b| b.name.clone()).collect();
    let preflight = build_preflight_commands(
        chosen_class.as_deref(),
        preset_key,
        context.snapshot,
        context.loadouts,
        &boost_items,
    );

    let existing_cmds = cloned["Commands"]["$values"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    let stripped = strip_existing_preflight(&existing_cmds);
    let (cleaned, mut sanitized_replacements) = sanitize_community_commands(
        stripped,
        chosen_class.as_deref(),
        context.snapshot,
        context.catalog,
    );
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

    sanitized_replacements.extend(sanitize_gbot_lists(&mut cloned));

    if !boost_items.is_empty() {
        let boost_values: Vec<Value> = boost_items
            .iter()
            .map(|b| {
                json!({
                    "$type": "Grimoire.Game.Data.InventoryItem, Grimoire",
                    "ItemID": b.item_id,
                    "sName": b.name,
                    "iQty": b.quantity,
                })
            })
            .collect();
        cloned["Boosts"] = json!({
            "$type": BOOST_LIST_TYPE,
            "$values": boost_values,
        });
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
        match combat_tier {
            AdaptiveCombatTier::EarlyMidSustain => {
                root.insert("RestIfHp".to_string(), Value::Bool(true));
                root.insert("RestHp".to_string(), json!(60));
                root.insert("RestIfMp".to_string(), Value::Bool(true));
                root.insert("RestMp".to_string(), json!(30));
                root.insert("SafeHealth".to_string(), json!(55));
            }
            AdaptiveCombatTier::EndgameFast => {
                root.insert("RestIfHp".to_string(), Value::Bool(true));
                root.insert("RestHp".to_string(), json!(35));
                root.insert("RestIfMp".to_string(), Value::Bool(false));
                root.insert("RestMp".to_string(), json!(20));
            }
        }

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
            attached_boosts,
            skipped_steps: Vec::new(),
            sanitized_replacements,
            combat_tier,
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
    let mut skipped_steps = Vec::new();
    let combat_tier = detect_adaptive_combat_tier(
        context.snapshot,
        context.catalog,
        context.loadouts.reference_level,
    );

    for step in &spec.steps {
        if let MissionStep::KillFor {
            item_name,
            quantity,
            is_temp: false,
            ..
        } = step
        {
            let target_qty = quantity.trim().parse::<i64>().unwrap_or(1).max(1);
            let owned_qty: i64 = context
                .snapshot
                .items
                .iter()
                .filter(|i| i.name.eq_ignore_ascii_case(item_name))
                .map(|i| i.quantity.max(1))
                .sum();
            if owned_qty >= target_qty {
                skipped_steps.push(format!(
                    "Skipped KillFor '{item_name}' (already own {owned_qty}/{target_qty})"
                ));
                continue;
            }
        }
        body_commands.extend(compile_mission_step(step));
    }

    if combat_tier == AdaptiveCombatTier::EarlyMidSustain
        && !body_commands.iter().any(|c| {
            c.get("$type")
                .and_then(Value::as_str)
                .is_some_and(|t| t.contains("CmdRest"))
        })
    {
        body_commands.push(json!({
            "$type": "Grimoire.Botting.Commands.Combat.CmdRest, Grimoire",
            "Full": false,
        }));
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
        combat_mode: context.combat_mode,
        auto_attach_boosts: context.auto_attach_boosts,
    };

    let mut result = patch_gbot(&base_gbot, &effective_ctx)?;
    result.summary.skipped_steps = skipped_steps;
    if let MissionReadiness::AlreadyDone { reason } =
        evaluate_mission_readiness(spec, context.snapshot, context.loadouts.reference_level)
    {
        result
            .validation
            .warnings
            .push(format!("Mission target already completed ({reason})."));
    }
    Ok(result)
}

/// Inspects raw `CmdPacket` commands for hardcoded room IDs or risky raw `%xt%` payloads
/// (warning-only; never silently deletes commands from community scripts).
#[must_use]
pub fn inspect_cmd_packet_safety(commands: &[Value]) -> Vec<String> {
    const RISKY_CMDS: &[&str] = &[
        "buyitem",
        "sellitem",
        "buybagslots",
        "hi",
        "cmd",
        "tryquestcomplete",
    ];
    let mut warnings = Vec::new();
    for (idx, cmd) in commands.iter().enumerate() {
        let Some(obj) = cmd.as_object() else {
            continue;
        };
        let Some(cmd_type) = obj.get("$type").and_then(Value::as_str) else {
            continue;
        };
        if !cmd_type.contains("CmdPacket") {
            continue;
        }
        let packet = obj
            .get("Packet")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim();
        if packet.is_empty() {
            continue;
        }
        let parts: Vec<&str> = packet.split('%').collect();
        // Standard SmartFox raw client packet: `%xt%zm%<cmd>%<roomId>%...%` -> parts: ["", "xt", "zm", cmd, roomId, ...]
        if parts.len() >= 5 && parts[1].eq_ignore_ascii_case("xt") {
            let xt_cmd = parts[3].trim();
            let room_token = parts[4].trim();
            let is_hardcoded_room = !room_token.is_empty()
                && room_token.chars().all(|c| c.is_ascii_digit())
                && room_token != "1";
            if is_hardcoded_room {
                warnings.push(format!(
                    "CmdPacket #{idx} ('{xt_cmd}') contains a hardcoded numeric room ID ('{room_token}'); verify before running."
                ));
            }
            if RISKY_CMDS
                .iter()
                .any(|risky| xt_cmd.eq_ignore_ascii_case(risky))
            {
                warnings.push(format!(
                    "CmdPacket #{idx} sends raw server command '{xt_cmd}'; review carefully before running."
                ));
            }
        } else {
            warnings.push(format!(
                "CmdPacket #{idx} sends non-standard raw packet '{packet}'; review carefully."
            ));
        }
    }
    warnings
}

/// Community `.gbot` Sanitizer 2.0 list hygiene (strictly idempotent):
/// - Deduplicates `Quests.$values` by `QuestID` (preserving first order).
/// - Deduplicates `Drops.$values` case-insensitively (preserving first order).
/// - Cleans `Skills.$values` of empty/whitespace/invalid entries ONLY — intentionally
///   preserves consecutive duplicate skill indices so AQW class rotations are never altered.
fn sanitize_gbot_lists(gbot: &mut Value) -> Vec<String> {
    let mut notes = Vec::new();

    if let Some(quests) = gbot
        .get_mut("Quests")
        .and_then(|q| q.get_mut("$values"))
        .and_then(Value::as_array_mut)
    {
        let before = quests.len();
        let mut seen_ids = HashSet::new();
        quests.retain(|q| {
            let Some(qid) = q
                .as_object()
                .and_then(|o| o.get("QuestID"))
                .and_then(Value::as_i64)
            else {
                return true;
            };
            seen_ids.insert(qid)
        });
        let removed = before.saturating_sub(quests.len());
        if removed > 0 {
            notes.push(format!("Removed {removed} duplicate quest(s)"));
        }
    }

    if let Some(drops) = gbot
        .get_mut("Drops")
        .and_then(|d| d.get_mut("$values"))
        .and_then(Value::as_array_mut)
    {
        let before = drops.len();
        let mut seen_drops = HashSet::new();
        let mut deduped = Vec::with_capacity(before);
        for item in drops.drain(..) {
            if let Some(name) = item.as_str() {
                let trimmed = name.trim();
                if !trimmed.is_empty() && seen_drops.insert(trimmed.to_ascii_lowercase()) {
                    deduped.push(Value::String(trimmed.to_string()));
                }
            }
        }
        let removed = before.saturating_sub(deduped.len());
        *drops = deduped;
        if removed > 0 {
            notes.push(format!("Deduplicated {removed} drop entry(s)"));
        }
    }

    if let Some(skills) = gbot
        .get_mut("Skills")
        .and_then(|s| s.get_mut("$values"))
        .and_then(Value::as_array_mut)
    {
        let before = skills.len();
        skills.retain(|sk| {
            sk.as_object()
                .and_then(|o| o.get("Index"))
                .and_then(Value::as_str)
                .is_some_and(|idx| !idx.trim().is_empty())
        });
        let removed = before.saturating_sub(skills.len());
        if removed > 0 {
            notes.push(format!("Removed {removed} empty/invalid skill entry(s)"));
        }
    }

    notes
}

/// Reason a daily task is skipped or unavailable for automated `.gbot` execution.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "reason", rename_all = "camelCase")]
pub enum DailySkipReason {
    AlreadyOwned { item: String },
    MaxStacked { item: String, owned: i64, max: i64 },
    RequiresMember,
    ManualOnly,
}

impl DailySkipReason {
    #[must_use]
    pub fn display_text(&self) -> String {
        match self {
            Self::AlreadyOwned { item } => format!("Owned: {item}"),
            Self::MaxStacked { item, owned, max } => format!("Maxed: {item} ({owned}/{max})"),
            Self::RequiresMember => "Member Only".to_string(),
            Self::ManualOnly => "Manual / Interactive".to_string(),
        }
    }
}

/// Evaluated live status for one daily/weekly task in `data/dailies-weeklies.json`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EvaluatedDailyTask {
    pub task: DailyWeeklyTask,
    pub skip_reason: Option<DailySkipReason>,
    pub owned_stack_qty: Option<i64>,
    pub bot_eligible: bool,
}

/// Evaluates all daily/weekly tasks against live account ownership, stack caps, and membership.
#[must_use]
pub fn evaluate_daily_tasks(
    catalog: &GameCatalog,
    snapshot: &NormalizedSnapshot,
) -> Vec<EvaluatedDailyTask> {
    let is_member = snapshot.is_member.unwrap_or(false);
    let owned_lower: HashSet<String> = snapshot
        .items
        .iter()
        .map(|i| i.name.trim().to_ascii_lowercase())
        .collect();

    catalog
        .dailies_weeklies
        .tasks
        .iter()
        .map(|task| {
            let owned_stack_qty = task.max_stack_item.as_ref().map(|item_name| {
                snapshot
                    .items
                    .iter()
                    .filter(|i| i.name.eq_ignore_ascii_case(item_name))
                    .map(|i| i.quantity.max(0))
                    .sum::<i64>()
            });

            let skip_reason = if task.requires_member && !is_member {
                Some(DailySkipReason::RequiresMember)
            } else if let Some(owned_item) = task
                .completed_if_any_item
                .iter()
                .find(|name| owned_lower.contains(&name.trim().to_ascii_lowercase()))
            {
                Some(DailySkipReason::AlreadyOwned {
                    item: owned_item.clone(),
                })
            } else if let (Some(item), Some(max), Some(owned)) = (
                task.max_stack_item.as_ref(),
                task.max_stack_qty,
                owned_stack_qty,
            ) && owned >= max
            {
                Some(DailySkipReason::MaxStacked {
                    item: item.clone(),
                    owned,
                    max,
                })
            } else if !task.automatable {
                Some(DailySkipReason::ManualOnly)
            } else {
                None
            };

            let bot_eligible = task.cadence == TaskCadence::Daily
                && task.automatable
                && task.mission_id.is_some()
                && skip_reason.is_none();

            EvaluatedDailyTask {
                task: task.clone(),
                skip_reason,
                owned_stack_qty,
                bot_eligible,
            }
        })
        .collect()
}

/// Compiles a **non-looping** combined daily `.gbot` for the selected verified daily tasks,
/// automatically skipping completed, maxed-stack, member-locked, or manual/interactive tasks.
pub fn compile_daily_bundle(
    selected_task_ids: &[String],
    context: &BotAdaptContext<'_>,
) -> Result<CompiledBotResult, CoreError> {
    let evaluated = evaluate_daily_tasks(context.catalog, context.snapshot);
    let selected_set: HashSet<String> = selected_task_ids
        .iter()
        .map(|s| s.trim().to_ascii_lowercase())
        .filter(|s| !s.is_empty())
        .collect();

    let mut body_commands = Vec::new();
    let mut quests = Vec::new();
    let mut drops = Vec::new();
    let mut skipped_steps = Vec::new();
    let mut included_names = Vec::new();

    for entry in &evaluated {
        if entry.task.cadence != TaskCadence::Daily {
            continue;
        }
        if !selected_set.is_empty() && !selected_set.contains(&entry.task.id.to_ascii_lowercase()) {
            continue;
        }
        if let Some(reason) = &entry.skip_reason {
            skipped_steps.push(format!("{}: {}", entry.task.name, reason.display_text()));
            continue;
        }
        let Some(mission_id) = entry.task.mission_id.as_deref() else {
            skipped_steps.push(format!("{}: Manual / Interactive", entry.task.name));
            continue;
        };
        let Some(spec) = context.catalog.missions.iter().find(|m| m.id == mission_id) else {
            skipped_steps.push(format!(
                "{}: Mission '{mission_id}' not found",
                entry.task.name
            ));
            continue;
        };

        included_names.push(entry.task.name.clone());
        for step in &spec.steps {
            body_commands.extend(compile_mission_step(step));
        }
        for qid in &spec.quests {
            quests.push(json!({
                "$type": "Grimoire.Game.Data.Quest, Grimoire",
                "QuestID": qid,
                "Text": qid.to_string(),
                "IsInProgress": true,
            }));
        }
        drops.extend(spec.drops.iter().cloned());
    }

    if included_names.is_empty() {
        return Err(CoreError::InvalidMissionSpec(
            "No eligible automated dailies selected (all selected dailies are completed, maxed, member-locked, or manual /join only)."
                .to_string(),
        ));
    }

    // Stop cleanly after completing the selected dailies — NEVER emit an infinite loop.
    body_commands.push(json!({
        "$type": "Grimoire.Botting.Commands.Misc.CmdStopBot, Grimoire",
    }));

    let server_name = &context.preferences.preferred_server;
    let desc = format!(
        "GrimForge Daily Bundle ({}): {}",
        included_names.len(),
        included_names.join(" + ")
    );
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
            "$values": drops,
        },
        "Server": {
            "$type": "Grimoire.Game.Data.Server, Grimoire",
            "sName": server_name,
        },
        "Author": "GrimForge",
        "Description": desc,
        "ExitCombatBeforeRest": true,
        "EnablePickup": !drops.is_empty(),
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
        role: Some(context.role.unwrap_or(RoleKey::Farm)),
        preset_key: Some(context.preset_key.unwrap_or(PresetKey::All)),
        class_override: context.class_override.clone(),
        combat_mode: context.combat_mode,
        auto_attach_boosts: context.auto_attach_boosts,
    };

    let mut result = patch_gbot(&base_gbot, &effective_ctx)?;
    result.summary.skipped_steps = skipped_steps;
    Ok(result)
}
