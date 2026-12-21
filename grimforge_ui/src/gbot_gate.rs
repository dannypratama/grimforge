//! Single UI load gate delegating every `.gbot` load path to
//! [`grimforge_core::prepare_gbot_for_engine`] without ever modifying source files on disk.

use crate::guarded_host;
use grimforge_core::{PrepareGbotOptions, PreparedGbot, prepare_gbot_for_engine};
use grimlite_bot::Bot;
use std::path::Path;
use std::sync::Arc;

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
