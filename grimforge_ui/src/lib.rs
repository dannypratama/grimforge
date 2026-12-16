//! GrimForge AQW-styled egui interface shell: 64px 8-panel Left Rail, auto-closing left slide-over
//! dock with native inline tool hosting, asynchronous Flash bridge, bilingual `en-US` / `id-ID`
//! copy, and AQW About modal.

pub mod actions;
pub mod brand;
pub mod bridge;
pub mod i18n;
pub mod panels;
pub mod rail;
pub mod storage;
pub mod theme;

pub use bridge::{
    AccountAnalysis, BridgeStatus, FlashBridge, FlashTransport, PollConfig, ToastLevel,
};
pub use i18n::{Locale, Strings, strings};
pub use panels::{DOCK_WIDTH_COMPACT, DOCK_WIDTH_WIDE};
pub use rail::{RAIL_WIDTH, RailPanel};
pub use storage::{CHARPAGE_CACHE_TTL_HOURS, StorageRoot, account_key};

use crate::theme::{AqwPalette, aqw_primary_button, aqw_secondary_button};
use egui::{
    Align2, Area, Color32, Context, CornerRadius, Id, Margin, Order, Rect, RichText, Stroke, Ui,
    vec2,
};
use grimforge_core::{GameCatalog, MaidRemakeConfig, NormalizedSnapshot, embedded_catalog};
use grimlite_bot::Bot;
use std::collections::VecDeque;
use std::sync::{Arc, OnceLock, mpsc};
use std::time::{Duration, Instant};

const TOAST_LIFETIME: Duration = Duration::from_millis(3500);
const MAX_VISIBLE_TOASTS: usize = 3;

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

/// Frame output emitted by [`GrimForgeShell::show`] for the host desktop app to handle.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ShellOutput {
    pub requested_locale: Option<Locale>,
    /// Native tool hosted inline inside the GrimForge dock's content slot `(tool_key, slot_rect)`.
    pub hosted_tool: Option<(&'static str, Rect)>,
    pub apply_maid_configs: Vec<(String, MaidRemakeConfig)>,
    pub gbot_dialog_request: Option<GbotDialogRequest>,
    pub open_about: bool,
    pub(crate) switch_panel: Option<RailPanel>,
    pub(crate) open_protocol_recorder: bool,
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
    state: panels::PanelState,
    brand_textures: brand::BrandTextures,
    active_panel: RailPanel,
    dock_open: bool,
    dock_pinned: bool,
    wide_mode: bool,
    show_about: bool,
    locale: Locale,
    visuals_applied: bool,
    auto_synced_user: Option<String>,
    last_race_map: String,
    dialog_tx: mpsc::Sender<GbotDialogEvent>,
    dialog_rx: mpsc::Receiver<GbotDialogEvent>,
    toasts: VecDeque<ToastEntry>,
    server_boosts_boot_fetched: bool,
}

impl Drop for GrimForgeShell {
    fn drop(&mut self) {
        // Non-blocking shutdown only; never call `.join()` on the UI thread.
        self.bridge.shutdown();
    }
}

impl GrimForgeShell {
    pub fn new(bot: Arc<Bot>) -> Self {
        let (dialog_tx, dialog_rx) = mpsc::channel();
        let bridge = FlashBridge::for_bot(Arc::clone(&bot));
        Self {
            bot,
            catalog: shared_embedded_catalog(),
            bridge,
            state: panels::PanelState::default(),
            brand_textures: brand::BrandTextures::default(),
            active_panel: RailPanel::Audit,
            dock_open: false,
            dock_pinned: false,
            wide_mode: false,
            show_about: false,
            locale: Locale::EnUs,
            visuals_applied: false,
            auto_synced_user: None,
            last_race_map: String::new(),
            dialog_tx,
            dialog_rx,
            toasts: VecDeque::new(),
            server_boosts_boot_fetched: false,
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
            if panel == RailPanel::Bot {
                self.wide_mode = true;
            }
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
        if !self.dock_open {
            RAIL_WIDTH
        } else if self.wide_mode && self.active_panel.supports_wide_dock() {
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
        if aqw_primary_button(ui, sync_lbl, vec2(66.0, 22.0))
            .on_hover_text(s.qa_sync_tip)
            .clicked()
            && !busy
        {
            actions::sync(
                ctx,
                &self.bot,
                self.catalog.as_ref(),
                &self.bridge,
                &self.state,
            );
        }

        if let Some(data) = analysis.as_ref() {
            let gaps = actions::enhancement_gaps(data);
            let enh_lbl = if gaps > 0 {
                format!("{} ({gaps})", s.qa_enhance)
            } else {
                s.qa_enhance.to_string()
            };
            if aqw_secondary_button(ui, &enh_lbl, gaps > 0, vec2(84.0, 22.0))
                .on_hover_text(s.qa_enhance_tip)
                .clicked()
                && !busy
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

            if aqw_secondary_button(ui, s.qa_loadout, false, vec2(68.0, 22.0))
                .on_hover_text(s.qa_loadout_tip)
                .clicked()
                && !busy
            {
                actions::equip_loadout(ctx, &self.bot, &self.bridge, &self.state, data);
            }
        } else {
            ui.label(
                egui::RichText::new(s.qa_sync_tip)
                    .size(11.0)
                    .color(AqwPalette::TEXT_MUTED),
            );
        }
    }

    /// Records actual multi-tab Maid push results from the host app onto the status banner
    /// (replacing optimistic client-side messages).
    pub fn report_maid_push_result(&self, report: &MaidPushReport) {
        let mut parts = Vec::new();
        if !report.updated.is_empty() {
            parts.push(format!(
                "Updated {} tab(s): {}",
                report.updated.len(),
                report.updated.join(", ")
            ));
        }
        if !report.not_found.is_empty() {
            parts.push(format!("Not found: {}", report.not_found.join(", ")));
        }
        if !report.not_logged_in.is_empty() {
            parts.push(format!(
                "Not logged in: {}",
                report.not_logged_in.join(", ")
            ));
        }
        if !report.failed.is_empty() {
            parts.push(format!("Failed: {}", report.failed.join(", ")));
        }
        if parts.is_empty() {
            self.bridge
                .set_error_message("No follower tabs were updated.");
            return;
        }
        let msg = format!("Maid Party Push — {}", parts.join(" | "));
        if report.updated.is_empty()
            || !report.failed.is_empty()
            || !report.not_found.is_empty()
            || !report.not_logged_in.is_empty()
        {
            if report.updated.is_empty() {
                self.bridge.set_error_message(msg);
            } else {
                self.bridge.set_ready_message(msg);
            }
        } else {
            self.bridge.set_ready_message(msg);
        }
    }

    fn poll_dialog_events(&self) {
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
                            self.bridge.set_error_message(
                                "Sync account telemetry before patching a .gbot file.",
                            );
                        }
                    }
                    Err(err) => self.bridge.set_error_message(err),
                },
                GbotDialogEvent::SavedCompiled { result } => match result {
                    Ok(path_display) => self
                        .bridge
                        .set_ready_message(format!("Saved compiled .gbot to {path_display}")),
                    Err(err) => self.bridge.set_error_message(err),
                },
            }
        }
    }

    fn poll_background_automation(&mut self, ctx: &Context) {
        if let Some(loaded_prefs) = self.bridge.take_loaded_preferences() {
            self.state.preferences = loaded_prefs;
        }

        if !self.server_boosts_boot_fetched && self.state.preferences.fetch_live_server_boosts {
            self.server_boosts_boot_fetched = true;
            actions::refresh_server_boosts(ctx, &self.bot, &self.bridge, false);
        }

        let snap = self.bot.player_snapshot();
        if !snap.logged_in {
            if self.auto_synced_user.is_some() || self.bridge.analysis().is_some() {
                self.bridge.cancel_and_reset_session();
                self.state.cached_synergy = None;
            }
            self.auto_synced_user = None;
            self.last_race_map.clear();
            return;
        }

        let user = snap.username.trim().to_ascii_lowercase();
        if !user.is_empty() && self.auto_synced_user.as_deref() != Some(user.as_str()) {
            // Invalidate any previous account generation before starting the new account's sync.
            if self.auto_synced_user.is_some() {
                self.bridge.cancel_and_reset_session();
                self.state.cached_synergy = None;
                self.last_race_map.clear();
            }
            if !self.bridge.is_busy() && self.catalog.is_some() {
                self.auto_synced_user = Some(user.clone());
                self.state.preferences.username = user.clone();
                self.bridge
                    .enqueue_load_account_state(user, Some(ctx.clone()));
                actions::sync(
                    ctx,
                    &self.bot,
                    self.catalog.as_ref(),
                    &self.bridge,
                    &self.state,
                );
            }
        }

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
        self.poll_background_automation(ctx);

        let mut output = ShellOutput::default();
        let s = strings(self.locale);
        let was_open = self.dock_open;

        let rail_event =
            rail::show_left_rail(egui_ui, self.active_panel, self.dock_open, self.locale, s);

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
        let dock_rect = panels::show_dock_panel(
            ctx,
            rail_event.rail_rect,
            &self.bot,
            self.catalog.as_ref(),
            &self.bridge,
            all_tab_snapshots,
            &mut self.state,
            self.active_panel,
            &mut self.wide_mode,
            &mut self.dock_pinned,
            &mut self.dock_open,
            self.locale,
            s,
            &mut output,
        );

        if let Some(next_panel) = output.switch_panel.take() {
            self.active_panel = next_panel;
            self.dock_open = true;
            if next_panel == RailPanel::Bot {
                self.wide_mode = true;
            }
        }

        // Auto-close unpinned dock cleanly when the player clicks back onto the game stage
        // or presses Escape (ignoring clicks inside the top chrome bar, rail, dock, or popups).
        if self.dock_open
            && !self.dock_pinned
            && !opened_this_frame
            && !self.show_about
            && !egui::Popup::is_any_open(ctx)
        {
            let clicked_outside = ctx.input(|i| {
                i.pointer.any_pressed()
                    && i.pointer.interact_pos().is_some_and(|pos| {
                        pos.y >= rail_event.rail_rect.top()
                            && !rail_event.rail_rect.contains(pos)
                            && dock_rect.is_some_and(|rect| !rect.contains(pos))
                    })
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

        if output.open_protocol_recorder {
            self.active_panel = RailPanel::Tools;
            self.state.tools_sub_tab = panels::ToolsSubTab::Loaders;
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

        Area::new(Id::new("grimforge_viewport_toasts"))
            .order(Order::Foreground)
            .anchor(Align2::RIGHT_BOTTOM, vec2(-14.0, -14.0))
            .interactable(false)
            .show(ctx, |ui| {
                ui.set_max_width(340.0);
                ui.spacing_mut().item_spacing.y = 5.0;
                for toast in &self.toasts {
                    let accent = match toast.level {
                        ToastLevel::Info => AqwPalette::CLASS_CYAN,
                        ToastLevel::Success => AqwPalette::ONLINE_GREEN,
                        ToastLevel::Warning => AqwPalette::LATENCY_YELLOW,
                        ToastLevel::Error => AqwPalette::DANGER_RED,
                    };
                    let tag = match toast.level {
                        ToastLevel::Info => "INFO",
                        ToastLevel::Success => "OK",
                        ToastLevel::Warning => "WARN",
                        ToastLevel::Error => "ERR",
                    };
                    egui::Frame::new()
                        .fill(Color32::from_rgba_unmultiplied(16, 13, 12, 238))
                        .stroke(Stroke::new(1.2, accent))
                        .corner_radius(CornerRadius::same(4))
                        .inner_margin(Margin::symmetric(10, 6))
                        .show(ui, |ui| {
                            ui.horizontal_wrapped(|ui| {
                                ui.label(
                                    RichText::new(format!("[{tag}]"))
                                        .size(10.5)
                                        .strong()
                                        .color(accent),
                                );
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
        assert!(RailPanel::Bot.supports_wide_dock());
        assert!(RailPanel::Packets.supports_wide_dock());
        assert!(RailPanel::Tools.supports_wide_dock());
        assert!(!RailPanel::Audit.supports_wide_dock());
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
        assert_eq!(shell.state.tools_sub_tab, panels::ToolsSubTab::Loaders);

        // Clicking Accounts while on Tools -> Loaders must switch to Accounts, NOT close dock.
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
}
