//! Single UI load gate delegating every `.gbot` load path to
//! [`grimforge_core::prepare_gbot_for_engine`] without ever modifying source files on disk.

use crate::guarded_host;
use grimforge_core::{
    AccountPreferences, BotAdaptContext, GameCatalog, LoadoutBundle, NormalizedSnapshot,
    PrepareGbotOptions, PreparedGbot, PresetKey, RoleKey, StoryResumeReport, compute_bag_breakdown,
    detect_story_segment_qids, patch_gbot, prepare_gbot_for_engine, prune_completed_story_segments,
};
use grimlite_bot::Bot;
use grimlite_bot::host::FlashArg;
use std::collections::HashSet;
use std::path::Path;
use std::sync::Arc;

/// Outcome returned by [`hydrate_and_load_gbot_file`].
pub struct HydratedLoadResult {
    pub prepared: PreparedGbot,
    pub adapted_class: Option<String>,
    pub attached_boosts_count: usize,
    pub ac_sweep_hint: Option<usize>,
    pub story_resume: Option<StoryResumeReport>,
}

/// Queries live Flash `isQuestCompletedOnce(qid)` for each positive quest ID in `qids`.
///
/// Safe offline fallback: returns an empty set if not logged in or Flash is unavailable.
#[must_use]
pub fn query_completed_quests_live(bot: &Arc<Bot>, qids: &[i64]) -> HashSet<i64> {
    let mut done = HashSet::new();
    if qids.is_empty() || !bot.is_logged_in() {
        return done;
    }
    let Some(flash) = bot.flash() else {
        return done;
    };
    for &qid in qids {
        if qid <= 0 {
            continue;
        }
        let Ok(qid_i32) = i32::try_from(qid) else {
            continue;
        };
        if flash
            .call_bool("isQuestCompletedOnce", &[FlashArg::from(qid_i32)])
            .unwrap_or(false)
        {
            done.insert(qid);
        }
    }
    done
}

/// Reads a `.gbot` read-only, optionally runs the in-memory Live Account Hydrator (`patch_gbot`
/// with role-matched class/rotation + `ServerUse` boost stack), and always passes through
/// [`prepare_and_load_gbot_str`] (Validator 2.0, Normalizer, Options Guard).
///
/// Never mutates the source `.gbot` file on disk.
#[allow(clippy::too_many_arguments)]
pub fn hydrate_and_load_gbot_file(
    bot: &Arc<Bot>,
    path: &Path,
    display_name: &str,
    explicit_story_hint: Option<bool>,
    recommended_role: RoleKey,
    auto_adapt: bool,
    catalog: Option<&GameCatalog>,
    snapshot: Option<&NormalizedSnapshot>,
    preferences: Option<&AccountPreferences>,
    loadouts: Option<&LoadoutBundle>,
) -> Result<HydratedLoadResult, String> {
    let raw = std::fs::read_to_string(path).map_err(|e| format!("read error: {e}"))?;

    let (mut payload, adapted_class, attached_boosts_count, ac_sweep_hint) = if auto_adapt
        && let (Some(cat), Some(snap), Some(prefs), Some(lo)) =
            (catalog, snapshot, preferences, loadouts)
        && let Ok(raw_val) = serde_json::from_str::<serde_json::Value>(&raw)
    {
        let adapt_ctx = BotAdaptContext {
            catalog: cat,
            snapshot: snap,
            preferences: prefs,
            loadouts: lo,
            role: Some(recommended_role),
            preset_key: Some(PresetKey::All),
            class_override: None,
            combat_mode: Some(prefs.combat_mode),
            auto_attach_boosts: true,
        };
        let sweep_hint = {
            let breakdown = compute_bag_breakdown(snap, &lo.protection_policy);
            let count = breakdown.ac_bankable_candidates.len();
            (count > 0).then_some(count)
        };
        match patch_gbot(&raw_val, &adapt_ctx) {
            Ok(compiled) => {
                let adapted_json =
                    serde_json::to_string_pretty(&compiled.gbot).unwrap_or_else(|_| raw.clone());
                (
                    adapted_json,
                    compiled.summary.chosen_class,
                    compiled.summary.attached_boosts.len(),
                    sweep_hint,
                )
            }
            Err(_) => (raw.clone(), None, 0, sweep_hint),
        }
    } else {
        (raw, None, 0, None)
    };

    // Smart Story Resume (v0.9 Phase 3): prune completed story quest segments in memory only.
    let story_resume = if explicit_story_hint == Some(true)
        && bot.is_logged_in()
        && let Ok(mut val) = serde_json::from_str::<serde_json::Value>(&payload)
    {
        let seg_qids = detect_story_segment_qids(&val);
        if seg_qids.is_empty() {
            None
        } else {
            let completed = query_completed_quests_live(bot, &seg_qids);
            let report = prune_completed_story_segments(&mut val, &completed);
            if report.all_completed {
                return Err(format!(
                    "Story already completed ({} quest(s) finished).",
                    report.detected_qids.len()
                ));
            }
            if report.removed_commands > 0
                && let Ok(pruned) = serde_json::to_string_pretty(&val)
            {
                payload = pruned;
            }
            Some(report)
        }
    } else {
        None
    };

    let prepared = prepare_and_load_gbot_str(bot, display_name, &payload, explicit_story_hint)?;
    bot.runner.set_loaded_path(Some(path));
    Ok(HydratedLoadResult {
        prepared,
        adapted_class,
        attached_boosts_count,
        ac_sweep_hint,
        story_resume,
    })
}

/// Prepares a raw `.gbot` JSON payload for `bot` using the user's live guarded preferences.
///
/// Updates [`guarded_host`] runtime state on success and emits compact diagnostics to `bot.logs`.
pub fn prepare_gbot_for_bot(
    bot: &Arc<Bot>,
    name: &str,
    raw_json: &str,
    explicit_story_hint: Option<bool>,
) -> Result<PreparedGbot, String> {
    let options = PrepareGbotOptions {
        user_prefs: guarded_host::user_prefs_for_bot(bot),
        explicit_story_hint,
    };
    let prepared = prepare_gbot_for_engine(raw_json, &options).map_err(|e| e.to_string())?;
    guarded_host::record_bot_loaded(bot, &prepared.options_guard);

    if let Some(note) = prepared.status_note() {
        bot.logs
            .push_debug(format!("[GrimForge] Prepared '{name}' ({note})"));
    }
    for action in &prepared.normalization.actions {
        bot.logs.push_debug(format!("[GrimForge] {action}"));
    }
    for warn in &prepared.validation.warnings {
        bot.logs.push_debug(format!("[GrimForge] Warn: {warn}"));
    }

    Ok(prepared)
}

/// Validates, normalizes, guards, and loads a `.gbot` JSON string into `bot` (in-memory only).
pub fn prepare_and_load_gbot_str(
    bot: &Arc<Bot>,
    name: &str,
    raw_json: &str,
    explicit_story_hint: Option<bool>,
) -> Result<PreparedGbot, String> {
    let prepared = prepare_gbot_for_bot(bot, name, raw_json, explicit_story_hint)?;
    bot.load_gbot_str(name, &prepared.json)?;
    Ok(prepared)
}

/// Reads a `.gbot` file read-only (`fs::read_to_string`), runs it through
/// [`prepare_and_load_gbot_str`], and sets `runner.loaded_path` so relative paths keep working.
///
/// Guarantees the file on disk stays byte-identical.
pub fn prepare_and_load_gbot_file(
    bot: &Arc<Bot>,
    path: &Path,
    explicit_story_hint: Option<bool>,
) -> Result<PreparedGbot, String> {
    let raw = std::fs::read_to_string(path).map_err(|e| format!("read error: {e}"))?;
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("bot.gbot");
    let prepared = prepare_and_load_gbot_str(bot, name, &raw, explicit_story_hint)?;
    bot.runner.set_loaded_path(Some(path));
    Ok(prepared)
}
