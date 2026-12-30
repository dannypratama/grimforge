//! Zero-API-key AI Strategy Bridge:
//! 1. Exports a privacy-safe Account Context Prompt (`export_ai_context_prompt`) for any external
//!    AI assistant (ChatGPT, Gemini, Claude — no API key, no passwords/tokens).
//! 2. Parses and strictly validates an AI JSON response (`parse_and_compile_ai_plan`) into a safe,
//!    account-adapted `.gbot` via Phase 4's `compile_mission_spec`.

use crate::CoreError;
use crate::auditor::AuditReport;
use crate::catalog::{GameCatalog, MissionSpec};
use crate::gbot::{BotAdaptContext, CompiledBotResult, compile_mission_spec};
use crate::loadout::{PresetKey, RoleKey};
use crate::types::EquipmentSlot;
use serde::{Deserialize, Serialize};

/// Structured JSON response contract expected back from an external AI assistant.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AiStrategyPlan {
    pub schema_version: u32,
    pub summary: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recommended_class: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recommended_preset: Option<PresetKey>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recommended_role: Option<RoleKey>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mission_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_mission: Option<MissionSpec>,
    #[serde(default)]
    pub notes: Vec<String>,
}

/// Validated & compiled output ready for 1-click preview / Load into Bot.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportedAiPlan {
    pub plan: AiStrategyPlan,
    pub compiled: CompiledBotResult,
    pub warnings: Vec<String>,
}

/// Builds a compact, privacy-safe AI Context Prompt summarizing the player's real account state
/// (zero credentials, tokens, or raw dumps) plus the strict `AiStrategyPlan` JSON output contract.
pub fn export_ai_context_prompt(report: &AuditReport, catalog: &GameCatalog) -> String {
    export_ai_context_prompt_with_goal(report, catalog, None)
}

/// Same as [`export_ai_context_prompt`], optionally embedding a custom player goal or question.
pub fn export_ai_context_prompt_with_goal(
    report: &AuditReport,
    catalog: &GameCatalog,
    user_goal: Option<&str>,
) -> String {
    let classes_list: Vec<String> = report
        .owned_meta_classes
        .iter()
        .map(|c| format!("{} (R{}, EnhLv {})", c.name, c.rank, c.enh_level))
        .collect();

    let boost_all = report
        .loadouts
        .presets
        .get(&PresetKey::All)
        .map(|p| {
            format!(
                "dmgAll +{}%",
                ((p.effective_multipliers.dmg_all - 1.0) * 100.0).round() as i64
            )
        })
        .unwrap_or_else(|| "dmgAll +0%".to_string());

    let missing_core: Vec<&str> = report
        .missing_core_classes
        .iter()
        .take(8)
        .map(|c| c.name.as_str())
        .collect();

    let top_tips: Vec<String> = report
        .dynamic_tips
        .iter()
        .take(5)
        .map(|t| format!("- [{}] {}", t.category, t.title))
        .collect();

    let mission_ids: Vec<&str> = catalog.missions.iter().map(|m| m.id.as_str()).collect();
    let unlocked_forge = if report.enhancements.unlocked_forge.is_empty() {
        "None".to_string()
    } else {
        report.enhancements.unlocked_forge.join(", ")
    };

    let legion_status = if report.is_legion_member {
        match &report.legion_evidence {
            Some(ev) => format!("Joined ({ev})"),
            None => "Joined".to_string(),
        }
    } else {
        "Not Joined".to_string()
    };
    let goal_block = user_goal
        .map(str::trim)
        .filter(|g| !g.is_empty())
        .map(|g| format!("\n### Player Goal\n{g}\n"))
        .unwrap_or_default();

    format!(
        r#"You are an AdventureQuest Worlds (AQW) progression strategist helping configure GrimForge (a deterministic AQW companion & `.gbot` compiler).

### Account Snapshot (Privacy-Safe, No Credentials)
- Level: {level}
- Gold: {gold} | ACs: {acs}
- Undead Legion: {legion_status}
- Active Class: {active_class} (Combat Mode: {mode})
- Strongest dmgAll Stack: {boost_all}
- Blacksmithing Rank: {bs_rank}
- Unlocked Forge: {unlocked_forge}
- Owned Notable Classes: {classes}
- Missing Core/Endgame Classes: {missing}
- Top Account Gaps:
{tips}
{goal_block}
### Built-In GrimForge Mission IDs
{mission_ids}

### Task
Design a **COMPLETE, END-TO-END multi-stage farming plan** to achieve the Player Goal above (or the highest-ROI progression goal if no goal was typed).
- Do **NOT** output a lazy 1-step snippet! If the goal requires multiple maps, reagents, quests, map items, or shop purchases, include **ALL** stages in `customMission.steps` (using `unbank`, `ensureMap`, `ensureCell`, `acceptQuest`, `killFor`, `kill`, `mapItem`, `completeQuest`, `buyItem`, `stopWhenOwned`, `rest`), put repeatable quest IDs in `quests` (auto-accepted & auto-turned-in in-combat), put all needed drops in `drops` & `unbankItems`, and set `stopWhenTargetOwned: true` when farming a specific target item.
- Only use `missionId` (without `customMission`) if one of the built-in mission IDs above already covers the ENTIRE Player Goal.
- Respond ONLY with a single JSON code block matching this exact schema:

```json
{{
  "schemaVersion": 2,
  "summary": "1-2 sentences explaining the full end-to-end farming plan",
  "recommendedClass": "Exact name of a class this account OWNS (or omit for auto)",
  "recommendedPreset": "all | undead | dragonkin | chaos | elemental | human | exp_cp | rep | gold",
  "recommendedRole": "farm | solo | support",
  "missionId": "optional built-in missionId ONLY if it covers the entire goal",
  "customMission": {{
    "schemaVersion": 2,
    "id": "custom-goal-slug",
    "name": "Full Goal Name",
    "description": "End-to-end multi-stage farming bot",
    "role": "farm",
    "recommendedPreset": "all",
    "targetItems": ["Final Target Item"],
    "map": "firstmap",
    "cell": "Enter",
    "pad": "Spawn",
    "quests": [1234],
    "drops": ["Reagent A", "Reagent B", "Final Target Item"],
    "unbankItems": ["Reagent A", "Reagent B"],
    "stopWhenTargetOwned": true,
    "steps": [
      {{ "type": "ensureMap", "map": "firstmap", "cell": "r2", "pad": "Left" }},
      {{ "type": "killFor", "monster": "*", "itemName": "Reagent A", "quantity": "20", "isTemp": false }},
      {{ "type": "ensureMap", "map": "secondmap", "cell": "Boss", "pad": "Left" }},
      {{ "type": "killFor", "monster": "Boss Name", "itemName": "Reagent B", "quantity": "5", "isTemp": false }},
      {{ "type": "completeQuest", "questId": 1234 }}
    ]
  }},
  "notes": ["short practical tip 1", "short practical tip 2"]
}}
```"#,
        level = report.reference_level,
        gold = report
            .gold
            .map(|g| g.to_string())
            .unwrap_or_else(|| "unknown".to_string()),
        acs = report
            .acs
            .map(|a| a.to_string())
            .unwrap_or_else(|| "unknown".to_string()),
        legion_status = legion_status,
        active_class = report
            .enhancements
            .active_class
            .as_deref()
            .unwrap_or("Unknown"),
        mode = report.enhancements.combat_mode.as_str(),
        boost_all = boost_all,
        bs_rank = report
            .blacksmithing_rank
            .map(|r| format!("Rank {r}/10"))
            .unwrap_or_else(|| "Unknown".to_string()),
        unlocked_forge = unlocked_forge,
        classes = if classes_list.is_empty() {
            "None detected".to_string()
        } else {
            classes_list.join(", ")
        },
        missing = if missing_core.is_empty() {
            "None".to_string()
        } else {
            missing_core.join(", ")
        },
        tips = if top_tips.is_empty() {
            "- None".to_string()
        } else {
            top_tips.join("\n")
        },
        goal_block = goal_block,
        mission_ids = mission_ids.join(", "),
    )
}

/// Extracts a JSON object payload even if wrapped in Markdown code fences or surrounding prose.
pub fn extract_json_block(raw: &str) -> Result<&str, CoreError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(CoreError::InvalidMissionSpec(
            "AI plan input is empty. Paste the JSON response from your AI assistant.".to_string(),
        ));
    }

    if let Some(fence_start) = trimmed.find("```") {
        let after_ticks = &trimmed[fence_start + 3..];
        let after_lang = after_ticks
            .find('\n')
            .map(|nl| &after_ticks[nl + 1..])
            .unwrap_or(after_ticks);
        if let Some(fence_end) = after_lang.find("```") {
            let inside = after_lang[..fence_end].trim();
            if inside.starts_with('{') && inside.ends_with('}') {
                return Ok(inside);
            }
        }
    }

    if let (Some(start), Some(end)) = (trimmed.find('{'), trimmed.rfind('}'))
        && start < end
    {
        return Ok(&trimmed[start..=end]);
    }

    Err(CoreError::InvalidMissionSpec(
        "Could not find a JSON object (`{ ... }`) in the pasted AI response.".to_string(),
    ))
}

/// Parses, strictly validates, sanitizes against owned classes/items, and compiles an
/// external AI assistant's JSON plan into a runnable `.gbot`.
pub fn parse_and_compile_ai_plan(
    raw_text: &str,
    context: &BotAdaptContext<'_>,
) -> Result<ImportedAiPlan, CoreError> {
    let json_slice = extract_json_block(raw_text)?;
    let plan: AiStrategyPlan = serde_json::from_str(json_slice).map_err(|err| {
        CoreError::InvalidMissionSpec(format!("Invalid AI Strategy Plan JSON: {err}"))
    })?;

    if plan.schema_version != 1 && plan.schema_version != 2 {
        return Err(CoreError::InvalidMissionSpec(format!(
            "Unsupported AI plan schemaVersion {} (expected 1 or 2).",
            plan.schema_version
        )));
    }

    let mut warnings = Vec::new();

    // Resolve mission: prefer explicit customMission if provided, otherwise look up built-in missionId.
    let spec: MissionSpec = if let Some(custom) = &plan.custom_mission {
        if custom.map.trim().is_empty() {
            return Err(CoreError::InvalidMissionSpec(
                "AI customMission must specify a non-empty `map`.".to_string(),
            ));
        }
        if custom.steps.is_empty() {
            return Err(CoreError::InvalidMissionSpec(
                "AI customMission must specify at least one declarative step.".to_string(),
            ));
        }
        custom.clone()
    } else if let Some(mid) = &plan.mission_id {
        context
            .catalog
            .missions
            .iter()
            .find(|m| m.id.eq_ignore_ascii_case(mid.trim()))
            .cloned()
            .ok_or_else(|| {
                CoreError::InvalidMissionSpec(format!(
                    "AI referenced unknown built-in missionId '{mid}'."
                ))
            })?
    } else {
        return Err(CoreError::InvalidMissionSpec(
            "AI plan must specify either `missionId` or `customMission`.".to_string(),
        ));
    };

    // Guardrail: verify AI-recommended class is actually owned by this account; otherwise fall back.
    let validated_class_override = if let Some(rec_cls) = &plan.recommended_class {
        let trimmed = rec_cls.trim();
        let owned = context
            .snapshot
            .items
            .iter()
            .find(|i| i.slot == EquipmentSlot::Class && i.name.eq_ignore_ascii_case(trimmed));
        if let Some(actual) = owned {
            Some(actual.name.clone())
        } else {
            warnings.push(format!(
                "AI suggested '{trimmed}', which this account does not own; auto-selected best owned class instead."
            ));
            context.class_override.clone()
        }
    } else {
        context.class_override.clone()
    };

    let adapt_ctx = BotAdaptContext {
        catalog: context.catalog,
        snapshot: context.snapshot,
        preferences: context.preferences,
        loadouts: context.loadouts,
        role: plan.recommended_role.or(context.role),
        preset_key: plan.recommended_preset.or(context.preset_key),
        class_override: validated_class_override,
        combat_mode: context.combat_mode,
        auto_attach_boosts: context.auto_attach_boosts,
    };

    let compiled = compile_mission_spec(&spec, &adapt_ctx)?;
    warnings.extend(compiled.validation.warnings.iter().cloned());

    Ok(ImportedAiPlan {
        plan,
        compiled,
        warnings,
    })
}
