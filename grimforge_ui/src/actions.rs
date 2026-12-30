//! Flagship GrimForge actions shared by the command bar and the Audit toolkit card.
//!
//! Every action only starts a background worker on the [`FlashBridge`]; none of them block the UI.

use crate::bridge::{AccountAnalysis, FlashBridge};
use crate::i18n::Strings;
use crate::panels::PanelState;
use egui::Context;
use grimforge_core::{EnhancementStep, GameCatalog, LoadoutPreset, render_audit_markdown};
use grimlite_bot::Bot;
use std::sync::Arc;

/// Number of enhancement slots that are behind the character level or on the wrong pattern.
pub fn enhancement_gaps(analysis: &AccountAnalysis) -> usize {
    analysis
        .enhancements
        .steps
        .iter()
        .filter(|step| step.needs_level_upgrade || step.needs_pattern_change)
        .count()
}

/// The boost preset currently chosen in the Loadout panel (role preset wins over goal preset).
pub fn active_preset<'a>(
    analysis: &'a AccountAnalysis,
    state: &PanelState,
) -> Option<&'a LoadoutPreset> {
    state
        .selected_role
        .and_then(|role| analysis.loadouts.role_presets.get(&role))
        .or_else(|| analysis.loadouts.presets.get(&state.selected_preset))
}

/// Reads the live account (Inventory, Bank, Factions, CharPage badges) and recomputes everything.
pub fn sync(
    ctx: &Context,
    bot: &Arc<Bot>,
    catalog: Option<&Arc<GameCatalog>>,
    bridge: &FlashBridge,
    state: &PanelState,
) {
    if bridge.is_busy() {
        return;
    }
    if let Some(cat) = catalog {
        bridge.spawn_sync_account(
            Arc::clone(bot),
            Arc::clone(cat),
            state.preferences.clone(),
            false,
            ctx.clone(),
        );
    }
}

/// Forces a fresh CharPage badge fetch bypassing the 12-hour local cache.
pub fn force_refresh_badges(
    ctx: &Context,
    bot: &Arc<Bot>,
    catalog: Option<&Arc<GameCatalog>>,
    bridge: &FlashBridge,
    state: &PanelState,
) {
    if bridge.is_busy() {
        return;
    }
    if let Some(cat) = catalog {
        bridge.spawn_sync_account(
            Arc::clone(bot),
            Arc::clone(cat),
            state.preferences.clone(),
            true,
            ctx.clone(),
        );
    }
}

/// Runs the verified Auto-Enhance across every slot that needs it.
pub fn auto_enhance(
    ctx: &Context,
    bot: &Arc<Bot>,
    catalog: Option<&Arc<GameCatalog>>,
    bridge: &FlashBridge,
    state: &PanelState,
    analysis: &AccountAnalysis,
) {
    if bridge.is_busy() {
        return;
    }
    if let Some(cat) = catalog {
        bridge.spawn_auto_enhance(
            Arc::clone(bot),
            analysis.enhancements.clone(),
            Arc::clone(cat),
            state.preferences.clone(),
            ctx.clone(),
        );
    }
}

/// Runs 1-click Unbank -> verified Auto-Enhance on a single class or boost item.
pub fn enhance_single_item(
    ctx: &Context,
    bot: &Arc<Bot>,
    catalog: Option<&Arc<GameCatalog>>,
    bridge: &FlashBridge,
    state: &PanelState,
    analysis: &AccountAnalysis,
    step: EnhancementStep,
) {
    if bridge.is_busy() {
        return;
    }
    if let Some(cat) = catalog {
        bridge.spawn_enhance_single_item(
            Arc::clone(bot),
            step,
            analysis.loadouts.protection_policy.clone(),
            state.preferences.loadout_policy.allow_auto_bank,
            Arc::clone(cat),
            state.preferences.clone(),
            ctx.clone(),
        );
    }
}

/// Runs 1-click `Enhance All` across multiple verified classes or boost items sequentially.
pub fn enhance_batch_items(
    ctx: &Context,
    bot: &Arc<Bot>,
    catalog: Option<&Arc<GameCatalog>>,
    bridge: &FlashBridge,
    state: &PanelState,
    analysis: &AccountAnalysis,
    steps: Vec<EnhancementStep>,
) {
    if bridge.is_busy() || steps.is_empty() {
        return;
    }
    if let Some(cat) = catalog {
        bridge.spawn_enhance_batch(
            Arc::clone(bot),
            steps,
            analysis.loadouts.protection_policy.clone(),
            state.preferences.loadout_policy.allow_auto_bank,
            Arc::clone(cat),
            state.preferences.clone(),
            ctx.clone(),
        );
    }
}

/// Equips a single held boost item immediately without enhancing (`Unbank -> Equip`).
pub fn force_equip_item(
    ctx: &Context,
    bot: &Arc<Bot>,
    bridge: &FlashBridge,
    state: &PanelState,
    analysis: &AccountAnalysis,
    item_name: String,
) {
    if bridge.is_busy() {
        return;
    }
    bridge.spawn_force_equip_item(
        Arc::clone(bot),
        item_name,
        analysis.loadouts.protection_policy.clone(),
        state.preferences.loadout_policy.allow_auto_bank,
        ctx.clone(),
    );
}

/// Equips the boost stack chosen in the Loadout panel.
pub fn equip_loadout(
    ctx: &Context,
    bot: &Arc<Bot>,
    bridge: &FlashBridge,
    state: &PanelState,
    analysis: &AccountAnalysis,
) {
    if bridge.is_busy() {
        return;
    }
    if let Some(preset) = active_preset(analysis, state) {
        bridge.spawn_apply_loadout(
            Arc::clone(bot),
            preset.clone(),
            analysis.loadouts.protection_policy.clone(),
            state.preferences.loadout_policy.allow_auto_bank,
            ctx.clone(),
        );
    }
}

/// Syncs live account data first and then immediately equips the best gear for the active preset.
pub fn sync_and_equip(
    ctx: &Context,
    bot: &Arc<Bot>,
    catalog: Option<&Arc<GameCatalog>>,
    bridge: &FlashBridge,
    state: &PanelState,
) {
    if bridge.is_busy() {
        return;
    }
    if let Some(cat) = catalog {
        bridge.spawn_sync_and_equip(
            Arc::clone(bot),
            Arc::clone(cat),
            state.preferences.clone(),
            state.selected_preset,
            state.selected_role,
            ctx.clone(),
        );
    }
}

/// Attempts to open the in-game Book of Lore window via live Flash UI methods, or guides the user.
pub fn open_book_of_lore(ctx: &Context, bot: &Arc<Bot>, bridge: &FlashBridge) {
    if bridge.is_busy() {
        return;
    }
    bridge.spawn_open_book_of_lore(Arc::clone(bot), ctx.clone());
}

/// Reads the monsters in the current room and equips the matching race boost gear.
pub fn match_race(
    ctx: &Context,
    bot: &Arc<Bot>,
    bridge: &FlashBridge,
    state: &PanelState,
    analysis: &Arc<AccountAnalysis>,
) {
    if bridge.is_busy() {
        return;
    }
    bridge.spawn_match_map_race(
        Arc::clone(bot),
        Arc::clone(analysis),
        state.preferences.loadout_policy.allow_auto_bank,
        ctx.clone(),
    );
}

/// Writes the Markdown audit report atomically on the background worker thread under
/// `<StorageRoot>/reports/` (outside the executable directory; zero UI-thread disk I/O).
pub fn export_report(ctx: &Context, analysis: &AccountAnalysis, bridge: &FlashBridge, s: &Strings) {
    let markdown = render_audit_markdown(&analysis.audit);
    bridge.enqueue_export_report(
        analysis.audit.username.clone(),
        markdown,
        s.msg_report_saved.to_string(),
        Some(ctx.clone()),
    );
}

/// Precision Fast Travel: `/join` (with optional private room) -> wait map -> `moveToCell(cell, pad)`.
pub fn fast_travel(
    ctx: &Context,
    bot: &Arc<Bot>,
    bridge: &FlashBridge,
    map: &str,
    private_room: Option<&str>,
    cell: &str,
    pad: &str,
) {
    if bridge.is_busy() {
        return;
    }
    bridge.spawn_fast_travel(
        Arc::clone(bot),
        map.to_string(),
        private_room.map(ToString::to_string),
        cell.to_string(),
        pad.to_string(),
        ctx.clone(),
    );
}

/// Sweeps unprotected, unequipped AC (`bCoins == true`) inventory items safely to Bank with
/// combat/logout checks and a lightweight inventory re-sync at completion.
pub fn sweep_unprotected_ac(
    ctx: &Context,
    bot: &Arc<Bot>,
    catalog: Option<&Arc<GameCatalog>>,
    bridge: &FlashBridge,
    state: &PanelState,
    candidates: Vec<String>,
) {
    if bridge.is_busy() || candidates.is_empty() {
        return;
    }
    if let Some(cat) = catalog {
        bridge.spawn_sweep_unprotected_ac(
            Arc::clone(bot),
            candidates,
            Arc::clone(cat),
            state.preferences.clone(),
            ctx.clone(),
        );
    }
}

/// Fetches or refreshes active AQW server boosts from `artix.com/calendar/` (non-blocking, 12h cache).
pub fn refresh_server_boosts(
    ctx: &Context,
    bot: &Arc<Bot>,
    bridge: &FlashBridge,
    force_refresh: bool,
) {
    bridge.spawn_fetch_server_boosts(Arc::clone(bot), force_refresh, ctx.clone());
}

/// Safely unbanks a single Ultra consumable/item (`transferToInv`) with non-combat guard
/// and lightweight inventory re-sync so stock status refreshes immediately.
pub fn unbank_consumable(
    ctx: &Context,
    bot: &Arc<Bot>,
    catalog: Option<&Arc<GameCatalog>>,
    bridge: &FlashBridge,
    state: &PanelState,
    item_name: String,
) {
    if bridge.is_busy() || item_name.trim().is_empty() {
        return;
    }
    if let Some(cat) = catalog {
        bridge.spawn_unbank_item(
            Arc::clone(bot),
            item_name,
            Arc::clone(cat),
            state.preferences.clone(),
            ctx.clone(),
        );
    }
}
