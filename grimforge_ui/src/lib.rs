//! GrimForge AQW-styled egui interface shell: 64px 8-panel Left Rail, auto-closing left slide-over
//! dock with native inline tool hosting, asynchronous Flash bridge, bilingual `en-US` / `id-ID`
//! copy, and AQW About modal.

pub mod actions;
pub mod bot_pack_downloader;
pub mod bot_pack_index;
pub mod brand;
pub mod bridge;
pub mod gbot_gate;
pub mod guarded_host;
pub mod host_swf;
pub mod i18n;
pub mod panels;
pub mod rail;
pub mod release_checker;
pub mod storage;
pub mod theme;

pub use bridge::{
    AccountAnalysis, BridgeStatus, FlashBridge, FlashTransport, PollConfig, ToastLevel,
};
pub use i18n::{Locale, Strings, strings};
pub use panels::{DOCK_WIDTH_COMPACT, DOCK_WIDTH_WIDE};
pub use rail::{MOBILE_RAIL_WIDTH, RAIL_WIDTH, RailPanel};
pub use storage::{
    BotRecoveryMetadata, CHARPAGE_CACHE_TTL_HOURS, QuickLoadBotEntry, StorageRoot, account_key,
    scan_quick_load_bots,
};

use crate::theme::{AqwPalette, aqw_primary_btn, aqw_secondary_btn};
use egui::{
    Align2, Area, Color32, Context, CornerRadius, Id, Margin, Order, Rect, RichText, Stroke, Ui,
    vec2,
};
use grimforge_core::{
    GameCatalog, MaidRemakeConfig, NormalizedSnapshot, ServerPacketEvent, embedded_catalog,
    evaluate_near_cap_alerts, parse_server_packet_events,
};
use grimlite_bot::Bot;
use grimlite_bot::capture::{Interceptor, MessageInfo};
use std::collections::{HashSet, VecDeque};
use std::sync::{Arc, OnceLock, mpsc};
use std::time::{Duration, Instant};

const TOAST_LIFETIME: Duration = Duration::from_millis(3500);
const MAX_VISIBLE_TOASTS: usize = 3;

/// Hot-path-safe read-only packet interceptor feeding [`grimforge_core::SessionMonitor`].
///
/// Immediately returns on outbound packets, performs a cheap substring check before
/// deserializing JSON, and pushes events via non-blocking `try_send` so the socket thread
/// can never stall. Unregistered cleanly via `remove_interceptor` in `Drop`.
struct SessionPacketInterceptor {
    epoch: Instant,
    tx: mpsc::SyncSender<(f64, ServerPacketEvent)>,
}

impl Interceptor for SessionPacketInterceptor {
    fn intercept(&self, message: &mut MessageInfo, outbound: bool) {
        if outbound {
            return;
        }
        let raw = message.content.as_str();
        if !raw.contains("\"addGoldExp\"") && !raw.contains("\"dropItem\"") {
            return;
        }
        let now_secs = self.epoch.elapsed().as_secs_f64();
        for ev in parse_server_packet_events(raw) {
            let _ = self.tx.try_send((now_secs, ev));
        }
    }
}

#[derive(Clone, Debug)]
struct ToastEntry {
    level: ToastLevel,
    message: String,
    created_at: Instant,
}

/// Non-blocking file dialog request emitted by [`GrimForgeShell::show`] for the host app's
/// Tokio runtime to execute off the UI thread.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GbotDialogRequest {
    PickForPatch,
    SaveCompiled {
        suggested_name: String,
        contents: String,
    },
}

/// Asynchronous file dialog result delivered back to [`GrimForgeShell`] via channel.
#[derive(Clone, Debug)]
pub enum GbotDialogEvent {
    PickedForPatch {
        file_name: String,
        result: Result<String, String>,
    },
    SavedCompiled {
        result: Result<String, String>,
    },
}

/// Actual outcome reported by the host desktop app after applying Party Maid configs across tabs.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MaidPushReport {
    pub updated: Vec<String>,
    pub not_found: Vec<String>,
    pub not_logged_in: Vec<String>,
    pub failed: Vec<String>,
}

/// Lightweight tab descriptor passed into [`GrimForgeShell::show_mobile`] for the mobile tab switcher.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MobileTabInfo {
    pub id: u64,
    pub label: String,
    pub bot_running: bool,
    pub low_resource: bool,
}

/// Frame output emitted by [`GrimForgeShell::show_mobile`] for the Android runtime.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MobileShellOutput {
    pub shell: ShellOutput,
    pub switch_tab: Option<u64>,
    pub new_tab: bool,
    pub close_tab: Option<u64>,
    pub toggle_low_resource: Option<u64>,
}

/// Frame output emitted by [`GrimForgeShell::show`] for the host desktop app to handle.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ShellOutput {
    pub requested_locale: Option<Locale>,
    /// Native tool hosted inline inside the GrimForge dock's content slot `(tool_key, slot_rect)`.
    pub hosted_tool: Option<(&'static str, Rect)>,
    pub apply_maid_configs: Vec<(String, MaidRemakeConfig)>,
    pub gbot_dialog_request: Option<GbotDialogRequest>,
    pub open_about: bool,
    pub toggle_floating_keys_overlay: bool,
    pub(crate) switch_panel: Option<RailPanel>,
    pub(crate) switch_options_sub_tab: Option<panels::OptionsSubTab>,
    pub(crate) open_protocol_recorder: bool,
    pub(crate) request_wide_mode: Option<bool>,
}

fn shared_embedded_catalog() -> Option<Arc<GameCatalog>> {
    static SHARED: OnceLock<Option<Arc<GameCatalog>>> = OnceLock::new();
    SHARED
        .get_or_init(|| embedded_catalog().ok().cloned().map(Arc::new))
        .as_ref()
        .map(Arc::clone)
}

/// Stateful per-tab GrimForge Left Rail, auto-closing AQW dock, and async Flash bridge.
pub struct GrimForgeShell {
    bot: Arc<Bot>,
    catalog: Option<Arc<GameCatalog>>,
    bridge: FlashBridge,
    release_checker: release_checker::ReleaseChecker,
    state: panels::PanelState,
    brand_textures: brand::BrandTextures,
    active_panel: RailPanel,
    dock_open: bool,
    dock_pinned: bool,
    mobile_tabs_open: bool,
    panel_wide_modes: [bool; 9],
    mobile_panel_wide_modes: [bool; 9],
    zen_mode: bool,
    dock_open_before_zen: bool,
    show_about: bool,
    locale: Locale,
    visuals_applied: bool,
    auto_synced_user: Option<String>,
    active_recovery_user: Option<String>,
    last_bot_running: bool,
    last_race_map: String,
    dialog_tx: mpsc::Sender<GbotDialogEvent>,
    dialog_rx: mpsc::Receiver<GbotDialogEvent>,
    session_interceptor: Arc<dyn Interceptor>,
    session_rx: mpsc::Receiver<(f64, ServerPacketEvent)>,
    session_epoch: Instant,
    notified_gold_near_cap: bool,
    notified_inv_near_cap: HashSet<String>,
    toasts: VecDeque<ToastEntry>,
    server_boosts_boot_fetched: bool,
    mobile_login_seen_at: Option<Instant>,
}

impl Drop for GrimForgeShell {
    fn drop(&mut self) {
        // Mark per-account bot recovery clean on normal window/tab close so manual/clean exits never false-alarm.
        if let Some(user) = self.active_recovery_user.as_deref() {
            self.bridge.storage().mark_bot_recovery_clean(user);
        }
        // Unregister our packet interceptor so multi-tab close never leaks hooks.
        self.bot
            .capture
            .remove_interceptor(&self.session_interceptor);
        // Non-blocking shutdown only; never call `.join()` on the UI thread.
        self.bridge.shutdown();
    }
}

impl GrimForgeShell {
    pub fn new(bot: Arc<Bot>) -> Self {
        Self::new_with_storage(bot, StorageRoot::default_os())
    }

    /// Creates a GrimForge shell backed by an explicit [`StorageRoot`]
    /// (used on Android to store account state inside `internal_data_path`).
    pub fn new_with_storage(bot: Arc<Bot>, storage: StorageRoot) -> Self {
        let (dialog_tx, dialog_rx) = mpsc::channel();
        let (session_tx, session_rx) = mpsc::sync_channel(512);
        let session_epoch = Instant::now();
        let session_interceptor: Arc<dyn Interceptor> = Arc::new(SessionPacketInterceptor {
            epoch: session_epoch,
            tx: session_tx,
        });
        bot.capture
            .add_interceptor(Arc::clone(&session_interceptor));
        let bridge = FlashBridge::for_bot_with_storage(Arc::clone(&bot), storage);
        let release_checker = release_checker::ReleaseChecker::new(bridge.storage().clone());
        Self {
            bot,
            catalog: shared_embedded_catalog(),
            bridge,
            release_checker,
            state: panels::PanelState::default(),
            brand_textures: brand::BrandTextures::default(),
            active_panel: RailPanel::Audit,
            dock_open: false,
            dock_pinned: false,
            mobile_tabs_open: false,
            panel_wide_modes: [
                RailPanel::Audit.default_wide_dock(),
                RailPanel::Loadout.default_wide_dock(),
                RailPanel::Party.default_wide_dock(),
                RailPanel::Bot.default_wide_dock(),
                RailPanel::Packets.default_wide_dock(),
                RailPanel::Tools.default_wide_dock(),
                RailPanel::Maid.default_wide_dock(),
                RailPanel::Options.default_wide_dock(),
                false,
            ],
            mobile_panel_wide_modes: [false; 9],
            zen_mode: false,
            dock_open_before_zen: false,
            show_about: false,
            locale: Locale::EnUs,
            visuals_applied: false,
            auto_synced_user: None,
            active_recovery_user: None,
            last_bot_running: false,
            last_race_map: String::new(),
            dialog_tx,
            dialog_rx,
            session_interceptor,
            session_rx,
            session_epoch,
            notified_gold_near_cap: false,
            notified_inv_near_cap: HashSet::new(),
            toasts: VecDeque::new(),
            server_boosts_boot_fetched: false,
            mobile_login_seen_at: None,
        }
    }

    /// Updates the custom external `.gbot` pack folder (e.g. from Android SAF folder picker)
    /// and schedules an immediate Smart Bot Library rescan.
    pub fn set_custom_bot_pack_path(&mut self, path: Option<String>) {
        self.state.preferences.bot_pack_path = path;
        self.state.quick_load_scanned = false;
        let user = self.state.preferences.username.clone();
        if !user.trim().is_empty() && user != "unknown" {
            let _ = self
                .bridge
                .storage()
                .save_preferences(&user, &self.state.preferences);
        }
    }

    /// Returns a cloneable sender for delivering async file dialog results back to this tab.
    pub fn dialog_event_sender(&self) -> mpsc::Sender<GbotDialogEvent> {
        self.dialog_tx.clone()
    }

    /// Synchronizes the shell locale from the desktop app's active language tag (`en-US` / `id-ID`).
    pub fn sync_locale_tag(&mut self, lang_tag: &str) {
        self.locale = Locale::from_lang_tag(lang_tag);
    }

    pub const fn locale(&self) -> Locale {
        self.locale
    }

    pub const fn strings(&self) -> &'static Strings {
        strings(self.locale)
    }

    pub const fn active_panel(&self) -> RailPanel {
        self.active_panel
    }

    pub const fn is_dock_open(&self) -> bool {
        self.dock_open
    }

    pub const fn is_dock_pinned(&self) -> bool {
        self.dock_pinned
    }

    pub const fn is_panel_wide(&self, panel: RailPanel) -> bool {
        self.panel_wide_modes[panel.index()]
    }

    pub fn set_panel_wide(&mut self, panel: RailPanel, wide: bool) {
        self.panel_wide_modes[panel.index()] = wide;
    }

    pub const fn is_zen_mode(&self) -> bool {
        self.zen_mode
    }

    /// Single source of truth for the left rail width reserved beside the Flash viewport (`0.0` in Zen Mode).
    pub const fn effective_left_rail_width(&self) -> f32 {
        if self.zen_mode { 0.0 } else { RAIL_WIDTH }
    }

    /// Toggles Zen / Screenshot Mode (`Ctrl+F12`), preserving and restoring the prior dock state
    /// without interrupting the live Flash session or resetting panel state.
    pub fn toggle_zen_mode(&mut self) {
        if self.zen_mode {
            self.zen_mode = false;
            self.dock_open = self.dock_open_before_zen;
        } else {
            self.dock_open_before_zen = self.dock_open;
            self.dock_open = false;
            self.zen_mode = true;
        }
    }

    pub const fn is_about_open(&self) -> bool {
        self.show_about
    }

    pub const fn has_open_overlay(&self) -> bool {
        self.dock_open || self.show_about
    }

    pub fn toggle_about(&mut self) {
        self.show_about = !self.show_about;
    }

    pub fn bridge(&self) -> &FlashBridge {
        &self.bridge
    }

    /// Returns a cheap `Arc` clone of the most recent synced snapshot for multi-tab Party synergy.
    pub fn synced_snapshot(&self) -> Option<Arc<NormalizedSnapshot>> {
        self.bridge.snapshot()
    }

    /// Whether this tab currently needs multi-tab snapshots (i.e. Party panel is open).
    pub const fn needs_party_snapshots(&self) -> bool {
        self.dock_open && matches!(self.active_panel, RailPanel::Party)
    }

    pub fn select_panel(&mut self, panel: RailPanel) {
        if self.dock_open && self.active_panel == panel {
            self.dock_open = false;
        } else {
            self.active_panel = panel;
            self.dock_open = true;
        }
    }

    /// Opens the inline Account Manager inside the GrimForge dock (`Tools -> Accounts`).
    pub fn open_accounts_panel(&mut self) {
        let already_on_accounts = self.dock_open
            && self.active_panel == RailPanel::Tools
            && self.state.tools_sub_tab == panels::ToolsSubTab::Accounts;
        if already_on_accounts {
            self.dock_open = false;
        } else {
            self.active_panel = RailPanel::Tools;
            self.state.tools_sub_tab = panels::ToolsSubTab::Accounts;
            self.dock_open = true;
        }
    }

    /// Total logical width currently occupied by the left rail + open slide-over dock.
    pub fn occupied_left_width(&self) -> f32 {
        if self.zen_mode {
            return 0.0;
        }
        if !self.dock_open {
            RAIL_WIDTH
        } else if self.is_panel_wide(self.active_panel) {
            RAIL_WIDTH + DOCK_WIDTH_WIDE
        } else {
            RAIL_WIDTH + DOCK_WIDTH_COMPACT
        }
    }

    /// Renders flagship GrimForge quick actions (`Sync`, `Loadout`, `Enhance`) inside the top
    /// command bar when the player is signed in.
    pub fn show_command_bar_actions(&mut self, ctx: &Context, ui: &mut Ui) {
        let s = strings(self.locale);
        let busy = self.bridge.is_busy();
        let analysis = self.bridge.analysis();

        ui.spacing_mut().item_spacing.x = 5.0;

        let sync_lbl = if busy { s.syncing } else { s.qa_sync };
        ui.add_enabled_ui(!busy, |ui| {
            if aqw_primary_btn(ui, sync_lbl, 22.0)
                .on_hover_text(s.qa_sync_tip)
                .clicked()
            {
                actions::sync(
                    ctx,
                    &self.bot,
                    self.catalog.as_ref(),
                    &self.bridge,
                    &self.state,
                );
            }
        });

        if let Some(data) = analysis.as_ref() {
            let gaps = actions::enhancement_gaps(data);
            let enh_lbl = if gaps > 0 {
                format!("{} ({gaps})", s.qa_enhance)
            } else {
                s.qa_enhance.to_string()
            };
            ui.add_enabled_ui(!busy, |ui| {
                if aqw_secondary_btn(ui, &enh_lbl, gaps > 0, 22.0)
                    .on_hover_text(s.qa_enhance_tip)
                    .clicked()
                {
                    if gaps > 0 {
                        actions::auto_enhance(
                            ctx,
                            &self.bot,
                            self.catalog.as_ref(),
                            &self.bridge,
                            &self.state,
                            data,
                        );
                    } else {
                        self.active_panel = RailPanel::Loadout;
                        self.dock_open = true;
                    }
                }

                if aqw_secondary_btn(ui, s.qa_loadout, false, 22.0)
                    .on_hover_text(s.qa_loadout_tip)
                    .clicked()
                {
                    actions::equip_loadout(ctx, &self.bot, &self.bridge, &self.state, data);
                }
            });
        }
    }

    /// Records actual multi-tab Maid push results from the host app onto the status banner
    /// (replacing optimistic client-side messages).
    pub fn report_maid_push_result(&self, report: &MaidPushReport) {
        let is_id = self.locale == Locale::IdId;
        let s = strings(self.locale);
        let mut parts = Vec::new();
        if !report.updated.is_empty() {
            if is_id {
                parts.push(format!(
                    "Diperbarui {} tab: {}",
                    report.updated.len(),
                    report.updated.join(", ")
                ));
            } else {
                parts.push(format!(
                    "Updated {} tab(s): {}",
                    report.updated.len(),
                    report.updated.join(", ")
                ));
            }
        }
        if !report.not_found.is_empty() {
            let lbl = if is_id {
                "Tidak ditemukan"
            } else {
                "Not found"
            };
            parts.push(format!("{lbl}: {}", report.not_found.join(", ")));
        }
        if !report.not_logged_in.is_empty() {
            let lbl = if is_id {
                "Belum login"
            } else {
                "Not logged in"
            };
            parts.push(format!("{lbl}: {}", report.not_logged_in.join(", ")));
        }
        if !report.failed.is_empty() {
            let lbl = if is_id { "Gagal" } else { "Failed" };
            parts.push(format!("{lbl}: {}", report.failed.join(", ")));
        }
        if parts.is_empty() {
            self.bridge.set_error_message(s.msg_no_follower_tabs);
            return;
        }
        let prefix = if is_id {
            "Kirim Maid Party:"
        } else {
            "Maid Party Push -"
        };
        let msg = format!("{prefix} {}", parts.join(" | "));
        if report.updated.is_empty() {
            self.bridge.set_error_message(msg);
        } else {
            self.bridge.set_ready_message(msg);
        }
    }

    fn poll_dialog_events(&self) {
        let s = strings(self.locale);
        while let Ok(event) = self.dialog_rx.try_recv() {
            match event {
                GbotDialogEvent::PickedForPatch { file_name, result } => match result {
                    Ok(raw_text) => {
                        if let (Some(cat), Some(data)) =
                            (self.catalog.as_deref(), self.bridge.analysis())
                        {
                            match serde_json::from_str::<serde_json::Value>(&raw_text) {
                                Ok(raw_val) => panels::party::apply_patch(
                                    &self.bot,
                                    cat,
                                    &data,
                                    &self.state,
                                    &self.bridge,
                                    &raw_val,
                                    &file_name,
                                ),
                                Err(err) => self.bridge.set_error_message(err.to_string()),
                            }
                        } else {
                            self.bridge.set_error_message(s.msg_sync_before_patch);
                        }
                    }
                    Err(err) => self.bridge.set_error_message(err),
                },
                GbotDialogEvent::SavedCompiled { result } => match result {
                    Ok(path_display) => self
                        .bridge
                        .set_ready_message(format!("{} {path_display}", s.msg_saved_compiled)),
                    Err(err) => self.bridge.set_error_message(err),
                },
            }
        }
    }

    fn poll_background_automation(&mut self, ctx: &Context, is_mobile: bool) {
        if let Some(loaded_prefs) = self.bridge.take_loaded_preferences() {
            self.state.preferences = loaded_prefs;
        }

        if !self.server_boosts_boot_fetched && self.state.preferences.fetch_live_server_boosts {
            self.server_boosts_boot_fetched = true;
            actions::refresh_server_boosts(ctx, &self.bot, &self.bridge, false);
        }

        // Drain live inbound packet telemetry into pure SessionMonitor.
        self.state.session_now_secs = self.session_epoch.elapsed().as_secs_f64();
        while let Ok((ts, ev)) = self.session_rx.try_recv() {
            self.state.session_monitor.record_event(&ev, ts);
        }

        let snap = self.bot.player_snapshot();
        if !snap.logged_in {
            self.mobile_login_seen_at = None;
            // Full-Server Sniper (Auto-Retry every 2.5s while at login/server select).
            if self.state.sniper_active {
                let due = self
                    .state
                    .sniper_last_attempt_at
                    .is_none_or(|t| t.elapsed() >= std::time::Duration::from_millis(2500));
                if due {
                    let target = self.state.sniper_server.trim().to_string();
                    if target.is_empty() {
                        self.state.sniper_active = false;
                    } else {
                        self.state.sniper_attempts = self.state.sniper_attempts.saturating_add(1);
                        self.state.sniper_last_attempt_at = Some(Instant::now());
                        self.bot.spawn_flash_action(
                            "connectServer",
                            vec![grimlite_bot::host::FlashArg::from(target.as_str())],
                        );
                    }
                }
                ctx.request_repaint_after(std::time::Duration::from_millis(500));
            }
            if let Some(prev_user) = self.active_recovery_user.take() {
                self.bridge.storage().mark_bot_recovery_clean(&prev_user);
                guarded_host::on_bot_stopped(&self.bot);
            }
            self.last_bot_running = false;
            if self.auto_synced_user.is_some() || self.bridge.analysis().is_some() {
                self.bridge.cancel_and_reset_session();
                self.state.cached_synergy = None;
                self.state.cached_hard_farms = None;
                self.state.cached_prereqs = None;
                self.state.cached_lookup = None;
                self.state.session_monitor.reset();
                self.state.pending_bot_recovery = None;
                self.state.daily_ids_initialized = false;
                self.state.hard_farm_filter_initialized = false;
                self.notified_gold_near_cap = false;
                self.notified_inv_near_cap.clear();
            }
            self.auto_synced_user = None;
            self.last_race_map.clear();
            return;
        }

        // Stop Server Sniper cleanly as soon as login succeeds.
        if self.state.sniper_active {
            let srv = self.state.sniper_server.clone();
            let attempts = self.state.sniper_attempts;
            self.state.sniper_active = false;
            self.state.sniper_last_attempt_at = None;
            self.bridge.push_toast(
                ToastLevel::Success,
                format!("Connected to {srv} after {attempts} attempt(s)!"),
            );
        }

        let user = snap.username.trim().to_ascii_lowercase();
        if !user.is_empty() && self.active_recovery_user.as_deref() != Some(user.as_str()) {
            if let Some(prev_user) = self.active_recovery_user.take() {
                self.bridge.storage().mark_bot_recovery_clean(&prev_user);
                guarded_host::on_bot_stopped(&self.bot);
            }
            self.active_recovery_user = Some(user.clone());
            self.last_bot_running = self.bot.runner.is_running();
            // Load per-account crash recovery metadata if the previous session did not close cleanly.
            self.state.pending_bot_recovery = self
                .bridge
                .storage()
                .load_bot_recovery(&user)
                .filter(|m| !m.clean_shutdown);
        }

        // Track per-account bot run/stop transitions for crash recovery (never modifies original .gbot).
        let bot_running_now = self.bot.runner.is_running();
        if !user.is_empty() && bot_running_now != self.last_bot_running {
            if bot_running_now {
                let loaded_name = self.bot.runner.loaded_name();
                let bot_name = if loaded_name.trim().is_empty() {
                    "Active Bot".to_string()
                } else {
                    loaded_name
                };
                let fallback_json = self.bot.runner.config().to_gbot_json().ok();
                let meta = BotRecoveryMetadata {
                    schema_version: crate::storage::STORAGE_SCHEMA_VERSION,
                    bot_name,
                    file_path: self.state.last_loaded_bot_path.clone(),
                    fallback_gbot_json: fallback_json,
                    saved_at: chrono::Utc::now().to_rfc3339(),
                    clean_shutdown: false,
                };
                let _ = self.bridge.storage().save_bot_recovery(&user, &meta);
            } else {
                // Normal stop by user -> mark clean so playing manually afterwards never false-alarms.
                self.bridge.storage().mark_bot_recovery_clean(&user);
                guarded_host::on_bot_stopped(&self.bot);
                // Auto Re-Audit on clean stop while InGame and out of combat (v0.9 Phase 3).
                if snap.logged_in
                    && snap.state != 2
                    && !self.bridge.is_busy()
                    && let Some(cat) = self.catalog.as_ref()
                {
                    self.bridge.spawn_sync_account(
                        Arc::clone(&self.bot),
                        Arc::clone(cat),
                        self.state.preferences.clone(),
                        false,
                        ctx.clone(),
                    );
                    self.bridge.push_toast(
                        ToastLevel::Info,
                        strings(self.locale).msg_bot_finished_reaudit,
                    );
                }
            }
            self.last_bot_running = bot_running_now;
        }

        if !user.is_empty() && self.auto_synced_user.as_deref() != Some(user.as_str()) {
            // Invalidate any previous account generation before starting the new account's sync.
            if self.auto_synced_user.is_some() {
                self.bridge.cancel_and_reset_session();
                self.state.cached_synergy = None;
                self.state.cached_hard_farms = None;
                self.state.cached_prereqs = None;
                self.state.cached_lookup = None;
                self.state.session_monitor.reset();
                self.state.daily_ids_initialized = false;
                self.state.hard_farm_filter_initialized = false;
                self.notified_gold_near_cap = false;
                self.notified_inv_near_cap.clear();
                self.last_race_map.clear();
            }

            // On Android/mobile, wait 4s after initial map load so Ruffle finishes compiling
            // shaders & loading room assets before reading large bank JSON (prevents blank/ANR).
            let mobile_ready = if is_mobile {
                if snap.map.trim().is_empty() {
                    false
                } else {
                    let seen_at = *self.mobile_login_seen_at.get_or_insert_with(Instant::now);
                    if seen_at.elapsed() < std::time::Duration::from_secs(4) {
                        ctx.request_repaint_after(std::time::Duration::from_millis(500));
                        false
                    } else {
                        true
                    }
                }
            } else {
                true
            };

            if mobile_ready && !self.bridge.is_busy() && self.catalog.is_some() {
                self.auto_synced_user = Some(user.clone());
                self.state.preferences.username = user.clone();
                self.bridge
                    .enqueue_load_account_state(user, Some(ctx.clone()));
                if !(is_mobile && self.state.preferences.android_manual_sync_only) {
                    if is_mobile {
                        // Light Mobile Auto-Sync: skip automatic CharPage HTTP on initial login.
                        if let Some(cat) = self.catalog.as_ref() {
                            let mut light_prefs = self.state.preferences.clone();
                            light_prefs.char_page.enabled = false;
                            self.bridge.spawn_sync_account(
                                Arc::clone(&self.bot),
                                Arc::clone(cat),
                                light_prefs,
                                false,
                                ctx.clone(),
                            );
                        }
                    } else {
                        actions::sync(
                            ctx,
                            &self.bot,
                            self.catalog.as_ref(),
                            &self.bridge,
                            &self.state,
                        );
                    }
                }
            }
        }

        // Deduplicated Near-Cap Toast notifications (Gold >= 90M & Inventory items >= 95% only;
        // Bank items and Class items are strictly excluded from Toasts).
        let live_gold = (snap.gold > 0).then_some(snap.gold);
        self.evaluate_and_notify_near_cap(live_gold);

        // Only auto-match map race when idle/out-of-combat and no automation engine is actively running.
        let automation_active = self.bot.runner.is_running()
            || self.bot.maid.is_running()
            || self.bot.auto_attack.is_running();
        let suitable_state = snap.alive && snap.state != 2;
        if self.state.preferences.loadout_policy.auto_match_map_race
            && !automation_active
            && suitable_state
            && !snap.map.is_empty()
            && !snap.map.eq_ignore_ascii_case(&self.last_race_map)
            && !self.bridge.is_busy()
            && let Some(data) = self.bridge.analysis()
        {
            self.last_race_map = snap.map;
            actions::match_race(ctx, &self.bot, &self.bridge, &self.state, &data);
        }
    }

    /// Renders the 64px left navigation rail and auto-closing left slide-over dock.
    pub fn show(
        &mut self,
        ctx: &Context,
        egui_ui: &mut Ui,
        all_tab_snapshots: &[Arc<NormalizedSnapshot>],
    ) -> ShellOutput {
        if !self.visuals_applied {
            theme::apply_aqw_visuals(ctx);
            self.visuals_applied = true;
        }

        self.poll_dialog_events();
        self.poll_background_automation(ctx, false);
        #[cfg(not(test))]
        self.release_checker.maybe_auto_check(ctx.clone());

        let mut output = ShellOutput::default();
        let s = strings(self.locale);

        if self.zen_mode {
            // Zen Mode (`OSS-18`): Left Rail & Dock hidden; render semi-transparent foreground exit pill
            // so the player can never get trapped even without remembering Ctrl+F12.
            let pill_y = egui_ui.available_rect_before_wrap().top() + 8.0;
            Area::new(Id::new("grimforge_zen_exit_pill"))
                .order(Order::Foreground)
                .fixed_pos(egui::pos2(8.0, pill_y))
                .show(ctx, |ui| {
                    let frame = egui::Frame::new()
                        .fill(Color32::from_rgba_unmultiplied(16, 13, 12, 175))
                        .stroke(Stroke::new(1.0, AqwPalette::GOLD_TRIM))
                        .corner_radius(CornerRadius::same(4))
                        .inner_margin(Margin::symmetric(8, 3));
                    frame.show(ui, |ui| {
                        let btn = ui
                            .add(
                                egui::Button::new(
                                    RichText::new(s.zen_exit_pill)
                                        .size(10.5)
                                        .strong()
                                        .color(AqwPalette::GOLD_SOFT),
                                )
                                .frame(false),
                            )
                            .on_hover_cursor(egui::CursorIcon::PointingHand);
                        if btn.clicked() {
                            self.toggle_zen_mode();
                        }
                    });
                });
            brand::show_about_modal(ctx, &mut self.show_about, &mut self.brand_textures, s);
            self.drain_and_show_toasts(ctx);
            return output;
        }

        let was_open = self.dock_open;

        let rail_event = rail::show_left_rail(
            egui_ui,
            self.active_panel,
            self.dock_open,
            self.release_checker.has_update_badge(),
            self.locale,
            s,
        );

        if rail_event.toggle_zen {
            self.toggle_zen_mode();
            brand::show_about_modal(ctx, &mut self.show_about, &mut self.brand_textures, s);
            self.drain_and_show_toasts(ctx);
            return output;
        }

        if let Some(panel) = rail_event.clicked_panel {
            self.select_panel(panel);
        }
        if rail_event.toggle_dock {
            self.dock_open = !self.dock_open;
        }
        if rail_event.open_codex {
            let already_on_codex = self.dock_open
                && self.active_panel == RailPanel::Options
                && self.state.options_sub_tab == panels::OptionsSubTab::Guide;
            if already_on_codex {
                self.dock_open = false;
            } else {
                self.active_panel = RailPanel::Options;
                self.state.options_sub_tab = panels::OptionsSubTab::Guide;
                self.dock_open = true;
            }
        }
        if let Some(next_locale) = rail_event.switch_locale {
            self.locale = next_locale;
            output.requested_locale = Some(next_locale);
        }

        let opened_this_frame = !was_open && self.dock_open;
        let s = strings(self.locale);
        let active_wide = &mut self.panel_wide_modes[self.active_panel.index()];
        let dock_rect = panels::show_dock_panel(
            ctx,
            rail_event.rail_rect,
            &self.bot,
            self.catalog.as_ref(),
            &self.bridge,
            &self.release_checker,
            all_tab_snapshots,
            &mut self.state,
            self.active_panel,
            active_wide,
            &mut self.dock_pinned,
            &mut self.dock_open,
            self.locale,
            s,
            &mut output,
        );

        if let Some(next_panel) = output.switch_panel.take() {
            self.active_panel = next_panel;
            self.dock_open = true;
        }
        if let Some(sub_tab) = output.switch_options_sub_tab.take() {
            self.active_panel = RailPanel::Options;
            self.state.options_sub_tab = sub_tab;
            self.dock_open = true;
        }

        // Auto-close unpinned dock cleanly when the player clicks back onto the game stage
        // or presses Escape (ignoring clicks inside the top chrome bar, rail, dock, popups,
        // or any floating child window such as the detached Command Editor).
        let floating_child_active = ctx
            .data(|d| d.get_temp::<u64>(Id::new("grimlite_floating_child_pass")))
            .is_some_and(|pass| ctx.cumulative_pass_nr().saturating_sub(pass) <= 1);
        if self.dock_open
            && !self.dock_pinned
            && !opened_this_frame
            && !self.show_about
            && !floating_child_active
            && !egui::Popup::is_any_open(ctx)
        {
            let pressed_pos = ctx.input(|i| {
                if i.pointer.any_pressed() {
                    i.pointer.interact_pos()
                } else {
                    None
                }
            });
            let clicked_outside = pressed_pos.is_some_and(|pos| {
                let hit_other_egui_window = ctx
                    .layer_id_at(pos)
                    .is_some_and(|layer| layer.order >= Order::Middle);
                pos.y >= rail_event.rail_rect.top()
                    && !rail_event.rail_rect.contains(pos)
                    && dock_rect.is_some_and(|rect| !rect.contains(pos))
                    && !hit_other_egui_window
            });
            let esc_pressed =
                !ctx.egui_wants_keyboard_input() && ctx.input(|i| i.key_pressed(egui::Key::Escape));
            if clicked_outside || esc_pressed {
                self.dock_open = false;
                output.hosted_tool = None;
            }
        }

        if !self.dock_open {
            output.hosted_tool = None;
        }

        if let Some(wide) = output.request_wide_mode {
            self.set_panel_wide(self.active_panel, wide);
        }

        if output.open_protocol_recorder {
            self.active_panel = RailPanel::Tools;
            self.state.tools_sub_tab = panels::ToolsSubTab::QuickTools;
            self.state.protocol_recorder_expanded = true;
            self.dock_open = true;
        }

        if output.open_about {
            self.show_about = true;
        }
        brand::show_about_modal(ctx, &mut self.show_about, &mut self.brand_textures, s);
        self.drain_and_show_toasts(ctx);

        output
    }

    /// Syncs Android's live floating-keys overlay visibility into the mobile Quick Command Deck.
    pub fn set_floating_keys_visible(&mut self, visible: bool) {
        self.state.floating_keys_visible = visible;
    }

    /// Touch-friendly mobile/Android entry point hosting the full 8-panel GrimForge suite,
    /// collapsible punch-hole-safe Left Rail, multi-tab account switcher, and inline tool hosting.
    #[allow(clippy::too_many_arguments)]
    pub fn show_mobile(
        &mut self,
        ctx: &Context,
        egui_ui: &mut Ui,
        tabs: &[MobileTabInfo],
        active_tab_id: u64,
        safe_left_dp: f32,
        rail_collapsed: &mut bool,
        all_tab_snapshots: &[Arc<NormalizedSnapshot>],
    ) -> MobileShellOutput {
        if !self.visuals_applied {
            theme::apply_aqw_visuals(ctx);
            self.visuals_applied = true;
        }

        self.poll_dialog_events();
        self.poll_background_automation(ctx, true);
        #[cfg(not(test))]
        self.release_checker.maybe_auto_check(ctx.clone());

        let mut mobile_out = MobileShellOutput::default();
        let s = strings(self.locale);

        if *rail_collapsed {
            self.dock_open = false;
            self.mobile_tabs_open = false;
            let any_active = self.bot.runner.is_running()
                || self.bot.auto_attack.is_running()
                || self.bot.maid.is_running()
                || tabs.iter().any(|t| t.bot_running);
            if rail::show_mobile_collapsed_handle(ctx, safe_left_dp, any_active) {
                *rail_collapsed = false;
            }
            brand::show_about_modal(ctx, &mut self.show_about, &mut self.brand_textures, s);
            self.drain_and_show_toasts(ctx);
            return mobile_out;
        }

        let was_open = self.dock_open;
        let rail_event = rail::show_mobile_left_rail(
            egui_ui,
            self.active_panel,
            self.dock_open,
            self.mobile_tabs_open,
            tabs.len().max(1),
            self.bot.auto_attack.is_running(),
            self.release_checker.has_update_badge(),
            safe_left_dp,
            self.locale,
            s,
        );

        if rail_event.collapse_rail {
            *rail_collapsed = true;
            self.dock_open = false;
            self.mobile_tabs_open = false;
            brand::show_about_modal(ctx, &mut self.show_about, &mut self.brand_textures, s);
            self.drain_and_show_toasts(ctx);
            return mobile_out;
        }
        if rail_event.toggle_tabs_popover {
            self.mobile_tabs_open = !self.mobile_tabs_open;
            if self.mobile_tabs_open {
                self.dock_open = false;
            }
        }
        if rail_event.trigger_sync {
            actions::sync(
                ctx,
                &self.bot,
                self.catalog.as_ref(),
                &self.bridge,
                &self.state,
            );
        }
        if rail_event.toggle_auto_attack {
            self.bot.auto_attack.toggle(Arc::clone(&self.bot));
        }
        if rail_event.open_about {
            self.show_about = true;
        }
        if let Some(panel) = rail_event.clicked_panel {
            self.mobile_tabs_open = false;
            self.select_panel(panel);
        }
        if rail_event.open_codex {
            self.mobile_tabs_open = false;
            let already_on_codex = self.dock_open
                && self.active_panel == RailPanel::Options
                && self.state.options_sub_tab == panels::OptionsSubTab::Guide;
            if already_on_codex {
                self.dock_open = false;
            } else {
                self.active_panel = RailPanel::Options;
                self.state.options_sub_tab = panels::OptionsSubTab::Guide;
                self.dock_open = true;
            }
        }
        if let Some(next_locale) = rail_event.switch_locale {
            self.locale = next_locale;
            mobile_out.shell.requested_locale = Some(next_locale);
        }

        // Compact mobile multi-tab switcher popover right beside the rail (clamped & scrollable).
        let mut tabs_rect: Option<Rect> = None;
        if self.mobile_tabs_open {
            let pop_origin = egui::pos2(
                rail_event.rail_rect.right() + 4.0,
                rail_event.rail_rect.top() + 6.0,
            );
            let max_pop_w = (ctx.content_rect().right() - pop_origin.x - 8.0).clamp(180.0, 270.0);
            let max_pop_h = (ctx.content_rect().height() - 80.0).max(96.0);
            let resp = Area::new(Id::new("grimforge_mobile_tabs_popover"))
                .order(Order::Foreground)
                .fixed_pos(pop_origin)
                .interactable(true)
                .show(ctx, |ui| {
                    egui::Frame::new()
                        .fill(AqwPalette::BG_CHROME)
                        .stroke(Stroke::new(1.5, AqwPalette::GOLD_TRIM))
                        .corner_radius(CornerRadius::same(4))
                        .inner_margin(Margin::same(8))
                        .show(ui, |ui| {
                            ui.set_min_width(max_pop_w.min(220.0));
                            ui.set_max_width(max_pop_w);
                            ui.spacing_mut().item_spacing.y = 5.0;
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(s.nav_accounts)
                                        .size(12.0)
                                        .strong()
                                        .color(AqwPalette::GOLD_SOFT),
                                );
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if aqw_primary_btn(ui, "+ Tab", 22.0).clicked() {
                                            mobile_out.new_tab = true;
                                            self.mobile_tabs_open = false;
                                        }
                                    },
                                );
                            });
                            egui::ScrollArea::vertical()
                                .id_salt("grimforge_mobile_tabs_scroll")
                                .max_height(max_pop_h)
                                .show(ui, |ui| {
                                    ui.spacing_mut().item_spacing.y = 4.0;
                                    for tab in tabs {
                                        let is_active = tab.id == active_tab_id;
                                        ui.horizontal_wrapped(|ui| {
                                            ui.spacing_mut().item_spacing = vec2(4.0, 2.0);
                                            let lbl = if tab.bot_running {
                                                format!("{} (Bot)", tab.label)
                                            } else {
                                                tab.label.clone()
                                            };
                                            if aqw_secondary_btn(ui, &lbl, is_active, 24.0)
                                                .clicked()
                                            {
                                                mobile_out.switch_tab = Some(tab.id);
                                                self.mobile_tabs_open = false;
                                            }
                                            if aqw_secondary_btn(ui, "Eco", tab.low_resource, 24.0)
                                                .clicked()
                                            {
                                                mobile_out.toggle_low_resource = Some(tab.id);
                                            }
                                            if tabs.len() > 1
                                                && aqw_secondary_btn(ui, "X", false, 24.0).clicked()
                                            {
                                                mobile_out.close_tab = Some(tab.id);
                                                self.mobile_tabs_open = false;
                                            }
                                        });
                                    }
                                });
                        });
                });
            tabs_rect = Some(resp.response.rect);
        }

        let opened_this_frame = !was_open && self.dock_open;
        let s = strings(self.locale);
        // Default mobile panels to compact; allow Wide toggle whenever the viewport beside the rail fits >= 580dp.
        let can_wide = (ctx.content_rect().right() - rail_event.rail_rect.right() - 4.0) >= 580.0;
        let mut mobile_wide = can_wide && self.mobile_panel_wide_modes[self.active_panel.index()];
        let dock_rect = panels::show_dock_panel(
            ctx,
            rail_event.rail_rect,
            &self.bot,
            self.catalog.as_ref(),
            &self.bridge,
            &self.release_checker,
            all_tab_snapshots,
            &mut self.state,
            self.active_panel,
            &mut mobile_wide,
            &mut self.dock_pinned,
            &mut self.dock_open,
            self.locale,
            s,
            &mut mobile_out.shell,
        );
        if can_wide {
            self.mobile_panel_wide_modes[self.active_panel.index()] = mobile_wide;
        }
        if let Some(req_wide) = mobile_out.shell.request_wide_mode.take()
            && can_wide
        {
            self.mobile_panel_wide_modes[self.active_panel.index()] = req_wide;
        }

        if let Some(next_panel) = mobile_out.shell.switch_panel.take() {
            self.active_panel = next_panel;
            self.dock_open = true;
        }
        if let Some(sub_tab) = mobile_out.shell.switch_options_sub_tab.take() {
            self.active_panel = RailPanel::Options;
            self.state.options_sub_tab = sub_tab;
            self.dock_open = true;
        }

        let floating_child_active = ctx
            .data(|d| d.get_temp::<u64>(Id::new("grimlite_floating_child_pass")))
            .is_some_and(|pass| ctx.cumulative_pass_nr().saturating_sub(pass) <= 1);
        if (self.dock_open || self.mobile_tabs_open)
            && !self.dock_pinned
            && !opened_this_frame
            && !self.show_about
            && !floating_child_active
            && !egui::Popup::is_any_open(ctx)
        {
            let pressed_pos = ctx.input(|i| {
                if i.pointer.any_pressed() {
                    i.pointer.interact_pos()
                } else {
                    None
                }
            });
            let tapped_outside = pressed_pos.is_some_and(|pos| {
                let hit_other_egui_window = ctx
                    .layer_id_at(pos)
                    .is_some_and(|layer| layer.order >= Order::Middle);
                !rail_event.rail_rect.contains(pos)
                    && dock_rect.is_none_or(|r| !r.contains(pos))
                    && tabs_rect.is_none_or(|r| !r.contains(pos))
                    && !hit_other_egui_window
            });
            if tapped_outside {
                self.dock_open = false;
                self.mobile_tabs_open = false;
                mobile_out.shell.hosted_tool = None;
            }
        }

        if !self.dock_open {
            mobile_out.shell.hosted_tool = None;
        }
        if mobile_out.shell.open_protocol_recorder {
            self.active_panel = RailPanel::Tools;
            self.state.tools_sub_tab = panels::ToolsSubTab::QuickTools;
            self.state.protocol_recorder_expanded = true;
            self.dock_open = true;
        }
        if mobile_out.shell.open_about {
            self.show_about = true;
        }

        brand::show_about_modal(ctx, &mut self.show_about, &mut self.brand_textures, s);
        self.drain_and_show_toasts(ctx);

        mobile_out
    }

    fn evaluate_and_notify_near_cap(&mut self, live_gold: Option<i64>) {
        let Some(data) = self.bridge.analysis() else {
            return;
        };
        let is_id = self.locale == Locale::IdId;
        let alerts = evaluate_near_cap_alerts(&data.snapshot, live_gold);
        if let Some(gold) = alerts.gold {
            if !self.notified_gold_near_cap {
                self.notified_gold_near_cap = true;
                let (level, msg) = if alerts.gold_is_full {
                    (
                        ToastLevel::Error,
                        if is_id {
                            format!(
                                "Gold Cap 100M PENUH ({:.1}M). Belanjakan Gold agar drop tidak terbuang.",
                                gold as f64 / 1_000_000.0
                            )
                        } else {
                            format!(
                                "Gold Cap 100M FULL ({:.1}M)! Spend Gold to avoid wasting drops.",
                                gold as f64 / 1_000_000.0
                            )
                        },
                    )
                } else {
                    (
                        ToastLevel::Warning,
                        if is_id {
                            format!(
                                "Gold mendekati batas 100M ({:.1}M / 100M).",
                                gold as f64 / 1_000_000.0
                            )
                        } else {
                            format!(
                                "Gold near 100M cap ({:.1}M / 100M).",
                                gold as f64 / 1_000_000.0
                            )
                        },
                    )
                };
                self.bridge.push_toast(level, msg);
            }
        } else if live_gold.or(data.snapshot.gold).unwrap_or(0) < 85_000_000 {
            self.notified_gold_near_cap = false;
        }

        for item in &alerts.inventory_items {
            let key = item.name.to_ascii_lowercase();
            if self.notified_inv_near_cap.insert(key) {
                let (level, msg) = if item.is_full {
                    (
                        ToastLevel::Error,
                        if is_id {
                            format!(
                                "{} sudah 100% PENUH ({}/{}) di Inventory.",
                                item.name, item.quantity, item.max_stack
                            )
                        } else {
                            format!(
                                "{} is 100% FULL ({}/{}) in Inventory!",
                                item.name, item.quantity, item.max_stack
                            )
                        },
                    )
                } else {
                    (
                        ToastLevel::Warning,
                        if is_id {
                            format!(
                                "{} hampir penuh ({}/{} - {}%) di Inventory.",
                                item.name, item.quantity, item.max_stack, item.percent
                            )
                        } else {
                            format!(
                                "{} near stack cap ({}/{} - {}%) in Inventory.",
                                item.name, item.quantity, item.max_stack, item.percent
                            )
                        },
                    )
                };
                self.bridge.push_toast(level, msg);
            }
        }

        // Clear notified keys that dropped safely below 90% in Inventory.
        let below_90: HashSet<String> = data
            .snapshot
            .items
            .iter()
            .filter(|i| {
                i.location == grimforge_core::ItemLocation::Inventory
                    && i.max_stack >= grimforge_core::NEAR_CAP_MIN_STACK
                    && (i128::from(i.quantity) * 100) < (i128::from(i.max_stack) * 90)
            })
            .map(|i| i.name.to_ascii_lowercase())
            .collect();
        self.notified_inv_near_cap.retain(|k| !below_90.contains(k));
    }

    fn drain_and_show_toasts(&mut self, ctx: &Context) {
        let now = Instant::now();
        for (level, message) in self.bridge.take_pending_toasts() {
            if message.trim().is_empty() {
                continue;
            }
            self.toasts.push_back(ToastEntry {
                level,
                message,
                created_at: now,
            });
            while self.toasts.len() > MAX_VISIBLE_TOASTS {
                self.toasts.pop_front();
            }
        }

        self.toasts
            .retain(|t| now.saturating_duration_since(t.created_at) < TOAST_LIFETIME);
        if self.toasts.is_empty() {
            return;
        }

        // Request timely repaint so expired toasts fade out smoothly.
        ctx.request_repaint_after(Duration::from_millis(250));

        let toast_max_w = (ctx.content_rect().width() - 28.0).clamp(180.0, 340.0);
        Area::new(Id::new("grimforge_viewport_toasts"))
            .order(Order::Foreground)
            .anchor(Align2::RIGHT_BOTTOM, vec2(-14.0, -14.0))
            .interactable(false)
            .show(ctx, |ui| {
                ui.set_max_width(toast_max_w);
                ui.spacing_mut().item_spacing.y = 5.0;
                for toast in &self.toasts {
                    let (accent, icon) = match toast.level {
                        ToastLevel::Info => (AqwPalette::CLASS_CYAN, theme::StatusIcon::Info),
                        ToastLevel::Success => (AqwPalette::ONLINE_GREEN, theme::StatusIcon::Ok),
                        ToastLevel::Warning => {
                            (AqwPalette::LATENCY_YELLOW, theme::StatusIcon::Warn)
                        }
                        ToastLevel::Error => (AqwPalette::DANGER_RED, theme::StatusIcon::Missing),
                    };
                    egui::Frame::new()
                        .fill(Color32::from_rgba_unmultiplied(16, 13, 12, 238))
                        .stroke(Stroke::new(1.2, accent))
                        .corner_radius(CornerRadius::same(4))
                        .inner_margin(Margin::symmetric(10, 6))
                        .show(ui, |ui| {
                            ui.horizontal_wrapped(|ui| {
                                ui.spacing_mut().item_spacing.x = 6.0;
                                theme::aqw_status_icon(ui, icon, accent);
                                ui.label(
                                    RichText::new(&toast.message)
                                        .size(11.0)
                                        .color(AqwPalette::TEXT_PRIMARY),
                                );
                            });
                        });
                }
            });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use grimforge_core::{AccountPreferences, NormalizeOptions, RawTelemetryBundle};

    const VETERAN_FIXTURE: &str = include_str!("../../tests/fixtures/veteran-mid.raw.json");

    #[test]
    fn rail_groups_have_eight_split_panels() {
        assert_eq!(RailPanel::UPPER_GROUP.len(), 3);
        assert_eq!(RailPanel::LOWER_GROUP.len(), 5);
        for panel in RailPanel::ALL {
            assert!(
                panel.supports_wide_dock(),
                "all 8 panels must consistently support Wider/Compact dock mode"
            );
        }
        assert!(RailPanel::Bot.default_wide_dock());
        assert!(RailPanel::Packets.default_wide_dock());
        assert!(!RailPanel::Audit.default_wide_dock());
        assert!(!RailPanel::Loadout.default_wide_dock());
    }

    #[test]
    fn shell_layout_widths_and_panel_toggle_work() {
        let mut shell = GrimForgeShell::new(Bot::new());

        assert!(!shell.is_dock_open());
        assert!(!shell.is_dock_pinned());
        assert_eq!(shell.locale(), Locale::EnUs);
        assert_eq!(shell.occupied_left_width(), RAIL_WIDTH);

        shell.select_panel(RailPanel::Loadout);
        assert!(shell.is_dock_open());
        assert_eq!(shell.active_panel(), RailPanel::Loadout);
        assert_eq!(shell.occupied_left_width(), RAIL_WIDTH + DOCK_WIDTH_COMPACT);

        shell.select_panel(RailPanel::Loadout);
        assert!(!shell.is_dock_open());
        assert_eq!(shell.occupied_left_width(), RAIL_WIDTH);

        shell.sync_locale_tag("id-ID");
        assert_eq!(shell.locale(), Locale::IdId);
        shell.sync_locale_tag("en-US");
        assert_eq!(shell.locale(), Locale::EnUs);
    }

    #[test]
    fn flash_bridge_computes_full_analysis_from_fixture_and_exposes_synced_snapshot() {
        let shell = GrimForgeShell::new(Bot::new());
        let catalog = embedded_catalog().unwrap();
        let v: serde_json::Value = serde_json::from_str(VETERAN_FIXTURE).unwrap();
        let raw: RawTelemetryBundle = serde_json::from_value(v.clone()).unwrap();
        let prefs = AccountPreferences::for_username("hero_alpha");

        shell.bridge().load_raw_bundle(
            &raw,
            &NormalizeOptions {
                captured_at: v["capturedAt"].as_str().unwrap().to_string(),
                char_page_badges: vec!["7th Upholder".to_string(), "Blade of Awe".to_string()],
                char_page_badge_details: Vec::new(),
            },
            catalog,
            &prefs,
        );

        let snap = shell
            .synced_snapshot()
            .expect("synced snapshot exposed for Party synergy");
        assert_eq!(snap.username, "hero_alpha");
        assert_eq!(snap.level, Some(92));

        let analysis = shell.bridge().analysis().expect("analysis populated");
        assert_eq!(
            analysis.enhancements.active_class.as_deref(),
            Some("ArchFiend")
        );
        assert_eq!(analysis.audit.estimated_years_played, Some(11));
    }

    #[test]
    fn unpinned_left_dock_auto_closes_when_clicking_game_stage_outside_rail_and_dock() {
        let mut shell = GrimForgeShell::new(Bot::new());
        shell.select_panel(RailPanel::Audit);
        assert!(shell.is_dock_open());

        let ctx = egui::Context::default();
        let viewport = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(1024.0, 620.0));

        let mut out1 = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(viewport),
                ..Default::default()
            },
            |ui| {
                shell.show(&ctx, ui, &[]);
            },
        );
        out1.textures_delta.clear();
        assert!(shell.is_dock_open());

        let inside_pos = egui::pos2(200.0, 200.0);
        let mut out2 = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(viewport),
                events: vec![
                    egui::Event::PointerMoved(inside_pos),
                    egui::Event::PointerButton {
                        pos: inside_pos,
                        button: egui::PointerButton::Primary,
                        pressed: true,
                        modifiers: egui::Modifiers::NONE,
                    },
                ],
                ..Default::default()
            },
            |ui| {
                shell.show(&ctx, ui, &[]);
            },
        );
        out2.textures_delta.clear();
        assert!(shell.is_dock_open());

        let game_pos = egui::pos2(800.0, 300.0);
        let mut out3 = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(viewport),
                events: vec![
                    egui::Event::PointerMoved(game_pos),
                    egui::Event::PointerButton {
                        pos: game_pos,
                        button: egui::PointerButton::Primary,
                        pressed: true,
                        modifiers: egui::Modifiers::NONE,
                    },
                ],
                ..Default::default()
            },
            |ui| {
                shell.show(&ctx, ui, &[]);
            },
        );
        out3.textures_delta.clear();
        assert!(!shell.is_dock_open());
    }

    #[test]
    fn open_accounts_panel_switches_subtab_before_toggling_closed() {
        let mut shell = GrimForgeShell::new(Bot::new());
        shell.select_panel(RailPanel::Tools);
        assert!(shell.is_dock_open());
        assert_eq!(shell.state.tools_sub_tab, panels::ToolsSubTab::QuickTools);

        // Clicking Accounts while on Tools -> All Tools must switch to Accounts, NOT close dock.
        shell.open_accounts_panel();
        assert!(shell.is_dock_open());
        assert_eq!(shell.active_panel(), RailPanel::Tools);
        assert_eq!(shell.state.tools_sub_tab, panels::ToolsSubTab::Accounts);

        // Clicking Accounts again while already on Tools -> Accounts closes the dock.
        shell.open_accounts_panel();
        assert!(!shell.is_dock_open());
    }

    #[test]
    fn clicking_top_command_bar_does_not_auto_close_unpinned_dock() {
        let mut shell = GrimForgeShell::new(Bot::new());
        shell.select_panel(RailPanel::Audit);
        assert!(shell.is_dock_open());

        let ctx = egui::Context::default();
        let viewport = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(1024.0, 620.0));

        // Frame 1: reserve 66px top chrome above the left rail, then show shell.
        let mut out1 = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(viewport),
                ..Default::default()
            },
            |ui| {
                egui::Panel::top("test_top_bar")
                    .exact_size(66.0)
                    .show(ui, |_| {});
                shell.show(&ctx, ui, &[]);
            },
        );
        out1.textures_delta.clear();
        assert!(shell.is_dock_open());

        // Frame 2: click at y=20 (inside top command bar) — unpinned dock must stay open.
        let top_bar_pos = egui::pos2(600.0, 20.0);
        let mut out2 = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(viewport),
                events: vec![
                    egui::Event::PointerMoved(top_bar_pos),
                    egui::Event::PointerButton {
                        pos: top_bar_pos,
                        button: egui::PointerButton::Primary,
                        pressed: true,
                        modifiers: egui::Modifiers::NONE,
                    },
                ],
                ..Default::default()
            },
            |ui| {
                egui::Panel::top("test_top_bar")
                    .exact_size(66.0)
                    .show(ui, |_| {});
                shell.show(&ctx, ui, &[]);
            },
        );
        out2.textures_delta.clear();
        assert!(shell.is_dock_open());
    }

    #[test]
    fn async_dialog_events_are_processed_non_blockingly_on_frame_poll() {
        let mut shell = GrimForgeShell::new(Bot::new());
        let tx = shell.dialog_event_sender();
        tx.send(GbotDialogEvent::SavedCompiled {
            result: Ok("C:/tmp/test.gbot".to_string()),
        })
        .unwrap();

        let ctx = egui::Context::default();
        let viewport = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(1024.0, 620.0));
        let mut out = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(viewport),
                ..Default::default()
            },
            |ui| {
                shell.show(&ctx, ui, &[]);
            },
        );
        out.textures_delta.clear();
        assert!(matches!(
            shell.bridge().status(),
            BridgeStatus::Ready(ref m) if m.contains("C:/tmp/test.gbot")
        ));
    }

    #[test]
    fn multi_account_shells_are_isolated_and_audit_report_schema_v1_is_preserved() {
        let catalog = embedded_catalog().unwrap();
        let v: serde_json::Value = serde_json::from_str(VETERAN_FIXTURE).unwrap();
        let raw_a: RawTelemetryBundle = serde_json::from_value(v.clone()).unwrap();
        let mut raw_b = raw_a.clone();
        raw_b.username = "hero_beta".to_string();

        let shell_a = GrimForgeShell::new(Bot::new());
        let shell_b = GrimForgeShell::new(Bot::new());

        let opts = NormalizeOptions {
            captured_at: v["capturedAt"].as_str().unwrap().to_string(),
            char_page_badges: vec!["Blade of Awe".to_string()],
            char_page_badge_details: Vec::new(),
        };
        shell_a.bridge().load_raw_bundle(
            &raw_a,
            &opts,
            catalog,
            &AccountPreferences::for_username("hero_alpha"),
        );
        shell_b.bridge().load_raw_bundle(
            &raw_b,
            &opts,
            catalog,
            &AccountPreferences::for_username("hero_beta"),
        );

        // Resetting Tab A must not affect Tab B's snapshot or generation.
        let gen_b_before = shell_b.bridge().current_generation();
        shell_a.bridge().cancel_and_reset_session();
        assert!(shell_a.synced_snapshot().is_none());
        assert_eq!(shell_b.bridge().current_generation(), gen_b_before);
        assert_eq!(shell_b.synced_snapshot().unwrap().username, "hero_beta");

        // Verify AuditReport serialized JSON preserves schemaVersion 1 and public contract fields.
        let analysis_b = shell_b.bridge().analysis().unwrap();
        let json_val = serde_json::to_value(&analysis_b.audit).unwrap();
        assert_eq!(json_val["schemaVersion"], 1);
        assert_eq!(json_val["username"], "hero_beta");
        assert!(json_val.get("referenceLevel").is_some());
        assert!(json_val.get("counts").is_some());
        assert!(json_val.get("enhancements").is_some());
        assert!(json_val.get("loadouts").is_some());
    }

    #[test]
    fn maid_push_report_accurately_surfaces_success_partial_and_failure() {
        let shell = GrimForgeShell::new(Bot::new());

        shell.report_maid_push_result(&MaidPushReport {
            updated: vec!["alt_loo".to_string(), "alt_ap".to_string()],
            ..Default::default()
        });
        assert!(matches!(
            shell.bridge().status(),
            BridgeStatus::Ready(ref m) if m.contains("Updated 2 tab(s)") && m.contains("alt_loo")
        ));

        shell.report_maid_push_result(&MaidPushReport {
            updated: vec!["alt_loo".to_string()],
            not_found: vec!["alt_missing".to_string()],
            not_logged_in: vec!["alt_offline".to_string()],
            failed: Vec::new(),
        });
        assert!(matches!(
            shell.bridge().status(),
            BridgeStatus::Ready(ref m)
                if m.contains("Updated 1 tab(s)")
                    && m.contains("Not found: alt_missing")
                    && m.contains("Not logged in: alt_offline")
        ));

        shell.report_maid_push_result(&MaidPushReport {
            not_found: vec!["alt_missing".to_string()],
            ..Default::default()
        });
        assert!(matches!(
            shell.bridge().status(),
            BridgeStatus::Error(ref m) if m.contains("Not found: alt_missing")
        ));
    }

    #[test]
    fn phase5_preferences_and_milestones_roundtrip_without_restart() {
        let dir = tempfile::tempdir().unwrap();
        let storage = crate::storage::StorageRoot::from_path(dir.path());
        let mut prefs = AccountPreferences::for_username("ux_hero");
        prefs.quickstart_dismissed = true;
        prefs.combat_mode = grimforge_core::CombatMode::Ultra;
        prefs.loadout_policy.auto_close_bank_after_sync = false;
        prefs.loadout_policy.max_enh_level_delta = 3;
        prefs.unlocked_forge = vec!["Valiance".to_string(), "Penitence".to_string()];

        storage.save_preferences("ux_hero", &prefs).unwrap();
        let loaded = storage.load_preferences("ux_hero").unwrap();
        assert!(loaded.quickstart_dismissed);
        assert_eq!(loaded.combat_mode, grimforge_core::CombatMode::Ultra);
        assert!(!loaded.loadout_policy.auto_close_bank_after_sync);
        assert_eq!(loaded.loadout_policy.max_enh_level_delta, 3);
        assert_eq!(loaded.unlocked_forge.len(), 2);

        // Book of Lore milestones include map links without unverified guessed ShopIDs.
        let catalog = embedded_catalog().unwrap();
        let y8 = catalog
            .milestones
            .years_played
            .iter()
            .find(|m| m.years == 8)
            .unwrap();
        assert_eq!(y8.map.as_deref(), Some("nostalgiaquest"));
        assert!(
            catalog
                .milestones
                .years_played
                .iter()
                .all(|m| !m.shop_verified),
            "No guessed verified milestone ShopIDs without live-dump proof"
        );
    }

    #[test]
    fn session_interceptor_filters_hot_path_and_unregisters_cleanly_on_drop() {
        let bot = Bot::new();
        let mut shell = GrimForgeShell::new(Arc::clone(&bot));
        let weak_hook = Arc::downgrade(&shell.session_interceptor);
        assert_eq!(
            weak_hook.strong_count(),
            2,
            "Interceptor must be held by shell + bot.capture"
        );

        // Outbound packet must be skipped immediately.
        let mut outbound = MessageInfo::new(
            r#"{"t":"xt","b":{"r":-1,"o":{"cmd":"addGoldExp","intGold":999,"intExp":999,"typ":"m"}}}"#,
        );
        shell.session_interceptor.intercept(&mut outbound, true);
        assert!(shell.session_rx.try_recv().is_err());

        // Non-matching inbound packet must be skipped before JSON deserialization.
        let mut unrelated =
            MessageInfo::new(r#"{"t":"xt","b":{"r":-1,"o":{"cmd":"mv","x":100,"y":200}}}"#);
        shell.session_interceptor.intercept(&mut unrelated, false);
        assert!(shell.session_rx.try_recv().is_err());

        // Matching inbound addGoldExp + dropItem packets must flow into SessionMonitor.
        let mut kill_msg = MessageInfo::new(
            r#"{"t":"xt","b":{"r":-1,"o":{"cmd":"addGoldExp","intGold":2500,"intExp":4000,"iRep":300,"typ":"m"}}}"#,
        );
        let mut drop_msg = MessageInfo::new(
            r#"{"t":"xt","b":{"r":-1,"o":{"cmd":"dropItem","items":{"4771":{"ItemID":4771,"sName":"Tainted Gem","iQty":2}}}}}"#,
        );
        shell.session_interceptor.intercept(&mut kill_msg, false);
        shell.session_interceptor.intercept(&mut drop_msg, false);

        while let Ok((ts, ev)) = shell.session_rx.try_recv() {
            shell.state.session_monitor.record_event(&ev, ts);
        }
        let metrics = shell.state.session_monitor.metrics(15.0);
        assert_eq!(metrics.kills, 1);
        assert_eq!(metrics.total_gold, 2500);
        assert_eq!(metrics.total_exp, 4000);
        assert_eq!(metrics.total_rep, 300);
        assert_eq!(metrics.drops.len(), 1);
        assert_eq!(metrics.drops[0].name, "Tainted Gem");
        assert_eq!(metrics.drops[0].total_quantity, 2);

        // Dropping the tab shell must unregister the interceptor from bot.capture (zero leaks).
        drop(shell);
        assert_eq!(
            weak_hook.strong_count(),
            0,
            "GrimForgeShell::drop must call remove_interceptor"
        );
        assert!(weak_hook.upgrade().is_none());
    }

    #[test]
    fn near_cap_toasts_dedup_and_exclude_bank_and_rank10_classes() {
        let mut shell = GrimForgeShell::new(Bot::new());
        let catalog = embedded_catalog().unwrap();
        let raw_json = serde_json::json!({
            "username": "cap_tester",
            "level": 100,
            "gold": 92_000_000,
            "inventory": [
                {
                    "ItemID": 1,
                    "sName": "Dark Crystal Shard",
                    "sES": "None",
                    "sType": "Resource",
                    "iQty": 98,
                    "iStk": 100
                },
                {
                    "ItemID": 2,
                    "sName": "Tainted Gem",
                    "sES": "None",
                    "sType": "Resource",
                    "iQty": 1000,
                    "iStk": 1000
                },
                {
                    "ItemID": 3,
                    "sName": "Void Highlord",
                    "sES": "ar",
                    "sType": "Class",
                    "iQty": 302500,
                    "iStk": 302500
                }
            ],
            "bank": [
                {
                    "ItemID": 4,
                    "sName": "Diamond of Nulgath",
                    "sES": "None",
                    "sType": "Resource",
                    "iQty": 1000,
                    "iStk": 1000
                }
            ]
        });
        let raw: RawTelemetryBundle = serde_json::from_value(raw_json).unwrap();
        let prefs = AccountPreferences::for_username("cap_tester");
        shell.bridge().load_raw_bundle(
            &raw,
            &NormalizeOptions {
                captured_at: "2026-04-16T00:00:00Z".to_string(),
                char_page_badges: vec![],
                char_page_badge_details: Vec::new(),
            },
            catalog,
            &prefs,
        );
        // Clear any initial status toasts before testing near-cap logic.
        let _ = shell.bridge().take_pending_toasts();

        shell.evaluate_and_notify_near_cap(Some(92_000_000));
        let toasts = shell.bridge().take_pending_toasts();
        assert_eq!(
            toasts.len(),
            3,
            "Expected Gold + 2 Inventory near-cap toasts only (got {toasts:?})"
        );
        assert!(
            toasts
                .iter()
                .any(|(lvl, m)| *lvl == ToastLevel::Warning && m.contains("Gold near 100M cap"))
        );
        assert!(
            toasts
                .iter()
                .any(|(lvl, m)| *lvl == ToastLevel::Warning && m.contains("Dark Crystal Shard"))
        );
        assert!(
            toasts
                .iter()
                .any(|(lvl, m)| *lvl == ToastLevel::Error && m.contains("Tainted Gem"))
        );
        assert!(
            toasts
                .iter()
                .all(|(_, m)| !m.contains("Void Highlord") && !m.contains("Diamond of Nulgath")),
            "Class Rank 10 and Bank items must never trigger Near-Cap Toasts"
        );

        // Second evaluation at same state must not spam duplicate toasts.
        shell.evaluate_and_notify_near_cap(Some(92_000_000));
        assert!(shell.bridge().take_pending_toasts().is_empty());

        // Dropping below 85M resets the Gold warning latch; hitting 100M fires an Error toast.
        shell.evaluate_and_notify_near_cap(Some(80_000_000));
        assert!(shell.bridge().take_pending_toasts().is_empty());
        shell.evaluate_and_notify_near_cap(Some(100_000_000));
        let full_toasts = shell.bridge().take_pending_toasts();
        assert_eq!(full_toasts.len(), 1);
        assert_eq!(full_toasts[0].0, ToastLevel::Error);
        assert!(full_toasts[0].1.contains("100M FULL"));
    }

    #[test]
    fn phase3_story_override_persists_and_war_room_renders_for_single_account() {
        let dir = tempfile::tempdir().unwrap();
        let storage = crate::storage::StorageRoot::from_path(dir.path());
        let mut prefs = AccountPreferences::for_username("war_hero");
        grimforge_core::set_story_completed(&mut prefs, "shadows-of-war", true);
        storage.save_preferences("war_hero", &prefs).unwrap();
        let loaded = storage.load_preferences("war_hero").unwrap();
        assert_eq!(loaded.completed_stories, vec!["shadows-of-war".to_string()]);

        // Party -> Ultra War Room renders cleanly with 0 other tabs (single account standalone).
        let mut shell = GrimForgeShell::new(Bot::new());
        shell.select_panel(RailPanel::Party);
        assert!(shell.is_dock_open());
        assert_eq!(shell.state.party_sub_tab, panels::PartySubTab::UltraWarRoom);

        let ctx = egui::Context::default();
        let viewport = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(1024.0, 620.0));
        let mut out = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(viewport),
                ..Default::default()
            },
            |ui| {
                shell.show(&ctx, ui, &[]);
            },
        );
        out.textures_delta.clear();
        assert!(shell.is_dock_open());
    }

    #[test]
    fn zen_mode_hides_rail_zeroes_left_width_and_restores_dock_state_on_exit() {
        let mut shell = GrimForgeShell::new(Bot::new());
        shell.select_panel(RailPanel::Loadout);
        assert!(shell.is_dock_open());
        assert_eq!(shell.effective_left_rail_width(), RAIL_WIDTH);

        // Enter Zen Mode: rail width drops to 0.0, dock closes, active panel & state preserved.
        shell.toggle_zen_mode();
        assert!(shell.is_zen_mode());
        assert!(!shell.is_dock_open());
        assert_eq!(shell.effective_left_rail_width(), 0.0);
        assert_eq!(shell.occupied_left_width(), 0.0);

        let ctx = egui::Context::default();
        let viewport = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(1024.0, 620.0));
        let mut out = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(viewport),
                ..Default::default()
            },
            |ui| {
                shell.show(&ctx, ui, &[]);
            },
        );
        out.textures_delta.clear();
        assert!(shell.is_zen_mode());

        // Exit Zen Mode: rail width returns to RAIL_WIDTH and previous open dock is restored!
        shell.toggle_zen_mode();
        assert!(!shell.is_zen_mode());
        assert!(shell.is_dock_open());
        assert_eq!(shell.active_panel(), RailPanel::Loadout);
        assert_eq!(shell.effective_left_rail_width(), RAIL_WIDTH);
    }

    #[test]
    fn floating_child_window_prevents_unpinned_dock_auto_close_on_click_and_escape() {
        let mut shell = GrimForgeShell::new(Bot::new());
        shell.select_panel(RailPanel::Bot);
        assert!(shell.is_dock_open());

        let ctx = egui::Context::default();
        let viewport = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(1280.0, 720.0));

        // Frame 1: render Bot dock and simulate detached Command Editor active.
        let mut out1 = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(viewport),
                ..Default::default()
            },
            |ui| {
                shell.show(&ctx, ui, &[]);
                let pass_nr = ctx.cumulative_pass_nr();
                ctx.data_mut(|d| {
                    d.insert_temp(Id::new("grimlite_floating_child_pass"), pass_nr);
                });
            },
        );
        out1.textures_delta.clear();
        assert!(shell.is_dock_open());

        // Frame 2: clicking outside dock_rect (e.g. inside Command Editor) or pressing Escape must NOT close dock!
        let editor_pos = egui::pos2(950.0, 320.0);
        let mut out2 = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(viewport),
                events: vec![
                    egui::Event::PointerMoved(editor_pos),
                    egui::Event::PointerButton {
                        pos: editor_pos,
                        button: egui::PointerButton::Primary,
                        pressed: true,
                        modifiers: egui::Modifiers::NONE,
                    },
                    egui::Event::Key {
                        key: egui::Key::Escape,
                        physical_key: None,
                        pressed: true,
                        repeat: false,
                        modifiers: egui::Modifiers::NONE,
                    },
                ],
                ..Default::default()
            },
            |ui| {
                shell.show(&ctx, ui, &[]);
            },
        );
        out2.textures_delta.clear();
        assert!(
            shell.is_dock_open(),
            "Unpinned Bot dock must stay open while floating Command Editor is active"
        );
    }

    #[test]
    fn per_panel_wide_mode_is_independent_and_preserves_user_toggles() {
        let mut shell = GrimForgeShell::new(Bot::new());

        // Default widths: Bot & Packets start Wide (760px); all other 6 start Compact (480px).
        for panel in RailPanel::ALL {
            assert!(
                panel.supports_wide_dock(),
                "Every Left Rail panel must support Compact/Wide toggle"
            );
            assert_eq!(shell.is_panel_wide(panel), panel.default_wide_dock());
        }

        // Toggling Audit to Wide must not change Loadout or Options.
        shell.select_panel(RailPanel::Audit);
        assert_eq!(
            shell.occupied_left_width(),
            RAIL_WIDTH + panels::DOCK_WIDTH_COMPACT
        );
        shell.set_panel_wide(RailPanel::Audit, true);
        assert_eq!(
            shell.occupied_left_width(),
            RAIL_WIDTH + panels::DOCK_WIDTH_WIDE
        );
        shell.select_panel(RailPanel::Loadout);
        assert!(!shell.is_panel_wide(RailPanel::Loadout));
        assert_eq!(
            shell.occupied_left_width(),
            RAIL_WIDTH + panels::DOCK_WIDTH_COMPACT
        );

        // Toggling Bot to Compact must stick when switching away and back to Bot.
        shell.select_panel(RailPanel::Bot);
        assert_eq!(
            shell.occupied_left_width(),
            RAIL_WIDTH + panels::DOCK_WIDTH_WIDE
        );
        shell.set_panel_wide(RailPanel::Bot, false);
        assert_eq!(
            shell.occupied_left_width(),
            RAIL_WIDTH + panels::DOCK_WIDTH_COMPACT
        );
        shell.select_panel(RailPanel::Audit);
        assert_eq!(
            shell.occupied_left_width(),
            RAIL_WIDTH + panels::DOCK_WIDTH_WIDE
        );
        shell.select_panel(RailPanel::Bot);
        assert!(
            !shell.is_panel_wide(RailPanel::Bot),
            "Selecting Bot must never overwrite the user's Compact preference"
        );
        assert_eq!(
            shell.occupied_left_width(),
            RAIL_WIDTH + panels::DOCK_WIDTH_COMPACT
        );
    }

    #[test]
    fn all_eight_panels_render_cleanly_in_compact_and_wide_modes_across_locales() {
        let fixture = include_str!("../../tests/fixtures/veteran-mid.raw.json");
        let raw: RawTelemetryBundle = serde_json::from_str(fixture).unwrap();
        let catalog = embedded_catalog().unwrap();
        let prefs = AccountPreferences::for_username("veteran_hero");
        let mut shell = GrimForgeShell::new(Bot::new());
        shell.bridge().load_raw_bundle(
            &raw,
            &NormalizeOptions {
                captured_at: "2026-12-26T00:00:00Z".to_string(),
                char_page_badges: vec!["11 Years Played".to_string()],
                char_page_badge_details: Vec::new(),
            },
            catalog,
            &prefs,
        );

        let ctx = egui::Context::default();
        let viewport = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(1280.0, 720.0));

        for locale in ["en-US", "id-ID"] {
            shell.sync_locale_tag(locale);
            for wide in [false, true] {
                let expected_w = if wide {
                    panels::DOCK_WIDTH_WIDE
                } else {
                    panels::DOCK_WIDTH_COMPACT
                };
                for panel in RailPanel::ALL {
                    shell.select_panel(panel);
                    shell.set_panel_wide(panel, wide);
                    assert_eq!(
                        shell.occupied_left_width(),
                        RAIL_WIDTH + expected_w,
                        "Unexpected width for {panel:?} (locale={locale}, wide={wide})"
                    );

                    let mut captured_output = ShellOutput::default();
                    let mut out = ctx.run_ui(
                        egui::RawInput {
                            screen_rect: Some(viewport),
                            ..Default::default()
                        },
                        |ui| {
                            captured_output = shell.show(&ctx, ui, &[]);
                        },
                    );
                    out.textures_delta.clear();

                    if let Some((_, slot_rect)) = captured_output.hosted_tool {
                        let dock_right = RAIL_WIDTH + expected_w;
                        assert!(
                            slot_rect.left() >= RAIL_WIDTH - 1.0
                                && slot_rect.right() <= dock_right + 1.0,
                            "Inline host slot {slot_rect:?} escaped horizontal dock bounds [{RAIL_WIDTH}, {dock_right}] for {panel:?}"
                        );
                        assert!(
                            slot_rect.bottom() <= viewport.bottom() - 20.0,
                            "Inline host slot {slot_rect:?} overlapped the 24px dock footer for {panel:?}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn mobile_mode_renders_all_eight_panels_and_collapsed_handle_on_phone_viewport() {
        let fixture = include_str!("../../tests/fixtures/veteran-mid.raw.json");
        let raw: RawTelemetryBundle = serde_json::from_str(fixture).unwrap();
        let catalog = embedded_catalog().unwrap();
        let prefs = AccountPreferences::for_username("veteran_hero");
        let dir = tempfile::tempdir().unwrap();
        let mut shell = GrimForgeShell::new_with_storage(
            Bot::new(),
            StorageRoot::from_path(dir.path().to_path_buf()),
        );
        shell.bridge().load_raw_bundle(
            &raw,
            &NormalizeOptions {
                captured_at: "2026-12-26T00:00:00Z".to_string(),
                char_page_badges: vec!["11 Years Played".to_string()],
                char_page_badge_details: Vec::new(),
            },
            catalog,
            &prefs,
        );

        let ctx = egui::Context::default();
        let phone = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(844.0, 390.0));
        let tabs = vec![MobileTabInfo {
            id: 1,
            label: "veteran_hero".to_string(),
            bot_running: false,
            low_resource: false,
        }];

        // 1. Collapsed state leaves game canvas clear and renders only the edge handle.
        let mut collapsed = true;
        let mut out = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(phone),
                ..Default::default()
            },
            |ui| {
                let res = shell.show_mobile(&ctx, ui, &tabs, 1, 32.0, &mut collapsed, &[]);
                assert!(res.shell.hosted_tool.is_none());
            },
        );
        out.textures_delta.clear();
        assert!(collapsed);

        // 2. Expanded state with 32dp punch-hole inset renders every panel cleanly within phone width.
        collapsed = false;
        for locale in ["en-US", "id-ID"] {
            shell.sync_locale_tag(locale);
            for panel in RailPanel::ALL {
                shell.select_panel(panel);
                let mut mobile_res = MobileShellOutput::default();
                let mut out = ctx.run_ui(
                    egui::RawInput {
                        screen_rect: Some(phone),
                        ..Default::default()
                    },
                    |ui| {
                        mobile_res =
                            shell.show_mobile(&ctx, ui, &tabs, 1, 32.0, &mut collapsed, &[]);
                    },
                );
                out.textures_delta.clear();

                if let Some((_, slot_rect)) = mobile_res.shell.hosted_tool {
                    assert!(
                        slot_rect.left() >= MOBILE_RAIL_WIDTH + 32.0 - 2.0,
                        "Mobile slot overlapped punch-hole + rail: {slot_rect:?}"
                    );
                    assert!(
                        slot_rect.right() <= phone.right() + 1.0,
                        "Mobile slot overflowed phone width: {slot_rect:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn mobile_and_portrait_viewports_never_overflow_across_all_panels_and_subtabs() {
        let fixture = include_str!("../../tests/fixtures/veteran-mid.raw.json");
        let raw: RawTelemetryBundle = serde_json::from_str(fixture).unwrap();
        let catalog = embedded_catalog().unwrap();
        let prefs = AccountPreferences::for_username("veteran_hero");
        let dir = tempfile::tempdir().unwrap();
        let mut shell = GrimForgeShell::new_with_storage(
            Bot::new(),
            StorageRoot::from_path(dir.path().to_path_buf()),
        );
        shell.bridge().load_raw_bundle(
            &raw,
            &NormalizeOptions {
                captured_at: "2026-12-28T00:00:00Z".to_string(),
                char_page_badges: vec!["11 Years Played".to_string()],
                char_page_badge_details: Vec::new(),
            },
            catalog,
            &prefs,
        );
        // Exercise rich v0.11 interactive states across panels.
        shell.state.audit_tab = panels::AuditTab::Gaps;
        shell.state.faction_roadmap_expanded = true;
        shell.state.selected_ultra_id = "ultra-speaker".to_string();
        shell
            .state
            .selected_ultra_variants
            .insert("ultra-speaker".to_string(), "1.5-taunt".to_string());
        shell.state.options_sub_tab = panels::OptionsSubTab::Guide;
        shell.state.id_lookup_expanded = true;
        shell.state.tools_sub_tab = panels::ToolsSubTab::QuickTools;
        shell.state.packet_sub_tab = panels::PacketSubTab::Presets;

        let tabs = vec![
            MobileTabInfo {
                id: 1,
                label: "veteran_hero".to_string(),
                bot_running: true,
                low_resource: false,
            },
            MobileTabInfo {
                id: 2,
                label: "alt_support".to_string(),
                bot_running: false,
                low_resource: true,
            },
            MobileTabInfo {
                id: 3,
                label: "alt_dps".to_string(),
                bot_running: false,
                low_resource: false,
            },
        ];

        let viewports = [
            ("small_landscape", 740.0, 360.0, 28.0_f32),
            ("standard_landscape", 844.0, 390.0, 32.0_f32),
            ("portrait_phone", 390.0, 844.0, 0.0_f32),
        ];

        let ctx = egui::Context::default();
        for (vp_name, w, h, safe_left) in viewports {
            let rect = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(w, h));
            let mut collapsed = false;
            for locale in ["en-US", "id-ID"] {
                shell.sync_locale_tag(locale);
                for panel in RailPanel::ALL {
                    shell.select_panel(panel);
                    let mut out_res = MobileShellOutput::default();
                    let mut out = ctx.run_ui(
                        egui::RawInput {
                            screen_rect: Some(rect),
                            ..Default::default()
                        },
                        |ui| {
                            out_res = shell.show_mobile(
                                &ctx,
                                ui,
                                &tabs,
                                1,
                                safe_left,
                                &mut collapsed,
                                &[],
                            );
                        },
                    );
                    out.textures_delta.clear();
                    if let Some((_, slot_rect)) = out_res.shell.hosted_tool {
                        assert!(
                            slot_rect.left() >= MOBILE_RAIL_WIDTH + safe_left - 2.0,
                            "{vp_name} ({locale}) {panel:?}: slot left overlapped rail: {slot_rect:?}"
                        );
                        assert!(
                            slot_rect.right() <= rect.right() + 1.5,
                            "{vp_name} ({locale}) {panel:?}: slot right overflowed viewport: {slot_rect:?}"
                        );
                        assert!(
                            slot_rect.bottom() <= rect.bottom() - 20.0,
                            "{vp_name} ({locale}) {panel:?}: slot overlapped footer: {slot_rect:?}"
                        );
                    }
                    if let Some(dock_rect) =
                        ctx.memory(|m| m.area_rect(Id::new("grimforge_left_dock_overlay")))
                    {
                        assert!(
                            dock_rect.right() <= rect.right() + 1.5,
                            "{vp_name} ({locale}) {panel:?}: dock overflowed right edge: {dock_rect:?} > {}",
                            rect.right()
                        );
                    }
                }
            }
        }
    }
}
