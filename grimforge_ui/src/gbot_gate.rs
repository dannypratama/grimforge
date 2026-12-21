//! Single UI load gate delegating every `.gbot` load path to
//! [`grimforge_core::prepare_gbot_for_engine`] without ever modifying source files on disk.

use crate::guarded_host;
use grimforge_core::{
    AccountPreferences, BotAdaptContext, GameCatalog, LoadoutBundle, NormalizedSnapshot,
    PrepareGbotOptions, PreparedGbot, PresetKey, RoleKey, compute_bag_breakdown, patch_gbot,
    prepare_gbot_for_engine,
};
use grimlite_bot::Bot;
use std::path::Path;
use std::sync::Arc;

/// Outcome returned by [`hydrate_and_load_gbot_file`].
pub struct HydratedLoadResult {
    pub prepared: PreparedGbot,
    pub adapted_class: Option<String>,
    pub attached_boosts_count: usize,
    pub ac_sweep_hint: Option<usize>,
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

    let (payload, adapted_class, attached_boosts_count, ac_sweep_hint) = if auto_adapt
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

    let prepared = prepare_and_load_gbot_str(bot, display_name, &payload, explicit_story_hint)?;
    bot.runner.set_loaded_path(Some(path));
    Ok(HydratedLoadResult {
        prepared,
        adapted_class,
        attached_boosts_count,
        ac_sweep_hint,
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
