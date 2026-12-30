pub(crate) mod context_menu;
mod controller;
pub mod dialogs;
mod locale;
mod menu_bar;
mod movie;
mod client_menu;
mod picker;
mod prompt;
mod theme;
mod widgets;

pub use controller::GuiController;
pub use dialogs::DialogDescriptor;
pub use locale::LocalizableText;
pub use locale::available_languages;
pub use locale::optional_text;
pub use locale::text;
pub use locale::text_with_args;
pub use movie::{MovieView, MovieViewSoftwareTarget};
pub use picker::FilePicker;
use ruffle_frontend_utils::content::ContentDescriptor;
pub use theme::ThemePreference;

use crate::custom_event::RuffleEvent;
use crate::gui::context_menu::ContextMenu;
use crate::gui::prompt::{Action, Prompt};
use crate::player::LaunchOptions;
use crate::preferences::GlobalPreferences;
use dialogs::Dialogs;
use egui::*;
use menu_bar::MenuBar;
use rfd::AsyncFileDialog;
use ruffle_core::debug_ui::Message as DebugMessage;
use ruffle_core::{Player, PlayerEvent};
use std::collections::HashMap;
use std::sync::{Arc, Weak};
use std::{fs, mem};
use winit::event_loop::EventLoopProxy;

/// Size of the top chrome (account tab bar + GrimForge navbar) in logical pixels.
/// This is the vertical offset at which the movie will be shown,
/// and added to the window size if trying to match a movie.
pub const MENU_HEIGHT: u32 =
    (grimlite_egui::TAB_BAR_HEIGHT + grimlite_egui::NAV_BAR_HEIGHT) as u32;

fn build_desktop_interp_bridge(
    event_loop: EventLoopProxy<RuffleEvent>,
) -> Arc<grimlite_egui::DesktopInterpolationBridge> {
    let tx_enabled = event_loop.clone();
    let tx_uncapped = event_loop.clone();
    let tx_limit = event_loop.clone();
    let tx_fps = event_loop;
    Arc::new(grimlite_egui::DesktopInterpolationBridge::new(
        Box::new(|| {
            let s = crate::mugetsu::MenuSettings::now();
            let fps_limit = match s.fps_limit {
                crate::mugetsu::FpsLimit::Off => grimlite_egui::DesktopFpsLimit::Off,
                crate::mugetsu::FpsLimit::Screen => grimlite_egui::DesktopFpsLimit::Screen,
                crate::mugetsu::FpsLimit::Fixed(v) => grimlite_egui::DesktopFpsLimit::Fixed(v),
            };
            grimlite_egui::DesktopInterpolationSnapshot {
                enabled: s.interpolation,
                uncapped: s.uncapped,
                fps_limit,
                show_fps: s.show_fps,
            }
        }),
        Box::new(move |on| {
            let _ = tx_enabled.send_event(RuffleEvent::ClientSetting(
                crate::mugetsu::Setting::Interpolation(on),
            ));
        }),
        Box::new(move |uncapped| {
            let _ = tx_uncapped.send_event(RuffleEvent::ClientSetting(
                crate::mugetsu::Setting::Uncapped(uncapped),
            ));
        }),
        Box::new(move |limit| {
            let mapped = match limit {
                grimlite_egui::DesktopFpsLimit::Off => crate::mugetsu::FpsLimit::Off,
                grimlite_egui::DesktopFpsLimit::Screen => crate::mugetsu::FpsLimit::Screen,
                grimlite_egui::DesktopFpsLimit::Fixed(v) => crate::mugetsu::FpsLimit::Fixed(v),
            };
            let _ = tx_limit.send_event(RuffleEvent::ClientSetting(
                crate::mugetsu::Setting::FpsLimit(mapped),
            ));
        }),
        Box::new(move |show| {
            let _ = tx_fps.send_event(RuffleEvent::ClientSetting(
                crate::mugetsu::Setting::ShowFps(show),
            ));
        }),
    ))
}

fn build_grimlite_ui(
    bot: Arc<grimlite_bot::Bot>,
    event_loop: EventLoopProxy<RuffleEvent>,
) -> grimlite_egui::GrimliteUi {
    let sync_bot = bot.clone();
    grimlite_egui::GrimliteUi::new(
        bot,
        Some(Box::new(|| {
            rfd::FileDialog::new()
                .add_filter("Grimoire Bot", &["gbot", "json"])
                .pick_file()
        })),
        Some(Box::new(|| {
            rfd::FileDialog::new()
                .add_filter("Grimoire Bot", &["gbot"])
                .set_file_name("bot.gbot")
                .save_file()
        })),
    )
    .with_maid_dialogs(
        Some(Box::new(|| {
            rfd::FileDialog::new()
                .add_filter("Maid Config", &["json"])
                .pick_file()
        })),
        Some(Box::new(|| {
            rfd::FileDialog::new()
                .add_filter("Maid Config", &["json"])
                .set_file_name("maid.json")
                .save_file()
        })),
    )
    .with_image_dialog(Some(Box::new(|| {
        rfd::FileDialog::new()
            .add_filter("Image", &["png", "jpg", "jpeg", "webp"])
            .pick_file()
    })))
    .with_plugin_dialog(Some(Box::new(|| {
        rfd::FileDialog::new()
            .add_filter("Lua Plugin", &["lua"])
            .pick_file()
    })))
    .with_bots_folder_dialog(Some(Box::new(|| rfd::FileDialog::new().pick_folder())))
    .with_desktop_interp(build_desktop_interp_bridge(event_loop))
    .with_options_changed_hook(Arc::new(move || {
        grimforge_ui::guarded_host::sync_from_live_bot_options(&sync_bot);
    }))
    .with_render_only_game_options(true)
    .with_external_theme()
    .with_external_brand(grimlite_egui::ExternalBrand::new(
        grimforge_ui::brand::emblem_color_image(),
        grimforge_ui::brand::wordmark_color_image(),
        "About GrimForge",
    ))
}

fn nav_labels_for(s: &grimforge_ui::Strings) -> grimlite_egui::NavLabels {
    grimlite_egui::NavLabels {
        start_bot: s.btn_start_bot.to_string(),
        botting: s.btn_botting.to_string(),
        auto_attack: s.btn_auto_attack.to_string(),
        maid: s.nav_maid.to_string(),
        maid_tip: s.nav_maid_tip.to_string(),
        bank: s.btn_open_bank.to_string(),
        bank_tip: s.nav_bank_tip.to_string(),
        accounts: s.nav_accounts.to_string(),
        accounts_tip: s.nav_accounts_tip.to_string(),
        refresh_tip: s.nav_refresh_tip.to_string(),
        bot_start_tip: s.nav_bot_start_tip.to_string(),
        bot_stop_tip: s.nav_bot_stop_tip.to_string(),
        bot_empty_tip: s.nav_bot_empty_tip.to_string(),
        aa_tip: s.nav_aa_tip.to_string(),
    }
}

/// The main controller for the Ruffle GUI.
pub struct RuffleGui {
    event_loop: EventLoopProxy<RuffleEvent>,
    context_menu: Option<ContextMenu>,
    /// AQW build: Mugetsu's questions in the game window (see `prompt`), the first one shown.
    prompts: Vec<Prompt>,
    dialogs: Dialogs,
    menu_bar: MenuBar,

    was_suspended_before_debug: bool,
    preferences: GlobalPreferences,
    tab_uis: HashMap<u64, grimlite_egui::GrimliteUi>,
    tab_shells: HashMap<u64, grimforge_ui::GrimForgeShell>,
    tab_locales: HashMap<u64, String>,
    tab_bots: Vec<(u64, Arc<grimlite_bot::Bot>)>,
    active_tab_id: u64,
}

impl RuffleGui {
    fn new(
        window: Weak<winit::window::Window>,
        event_loop: EventLoopProxy<RuffleEvent>,
        default_content: Option<ContentDescriptor>,
        default_launch_options: LaunchOptions,
        preferences: GlobalPreferences,
    ) -> Self {
        Self {
            was_suspended_before_debug: false,

            context_menu: None,
            prompts: Vec::new(),
            dialogs: Dialogs::new(
                preferences.clone(),
                default_launch_options.clone(),
                default_content,
                window,
                event_loop.clone(),
            ),
            menu_bar: MenuBar::new(
                event_loop.clone(),
                default_launch_options,
                preferences.clone(),
            ),

            event_loop,
            preferences,
            tab_uis: HashMap::new(),
            tab_shells: HashMap::new(),
            tab_locales: HashMap::new(),
            tab_bots: Vec::new(),
            active_tab_id: 0,
        }
    }

    pub fn register_tab(&mut self, tab_id: u64, bot: Arc<grimlite_bot::Bot>) {
        self.tab_uis.insert(
            tab_id,
            build_grimlite_ui(bot.clone(), self.event_loop.clone()),
        );
        let mut shell = grimforge_ui::GrimForgeShell::new(bot.clone());
        let lang_tag = self.preferences.language().to_string();
        shell.sync_locale_tag(&lang_tag);
        if let Some(active_ui) = self.tab_uis.get_mut(&tab_id) {
            active_ui.set_nav_labels(nav_labels_for(shell.strings()));
            let prep_bot = bot.clone();
            active_ui.set_gbot_preparer(Some(Arc::new(move |name, raw| {
                grimforge_ui::gbot_gate::prepare_gbot_for_bot(&prep_bot, name, raw, None).map(
                    |prepared| {
                        let status_note = prepared.status_note();
                        grimlite_egui::PreparedGbotPayload {
                            json: prepared.json,
                            status_note,
                        }
                    },
                )
            })));
        }
        self.tab_locales.insert(tab_id, lang_tag);
        self.tab_shells.insert(tab_id, shell);
        if !self.tab_bots.iter().any(|(id, _)| *id == tab_id) {
            self.tab_bots.push((tab_id, bot));
        }
        self.active_tab_id = tab_id;
        self.context_menu = None;
    }

    pub fn active_bot(&self) -> Option<Arc<grimlite_bot::Bot>> {
        self.tab_bots
            .iter()
            .find(|(id, _)| *id == self.active_tab_id)
            .map(|(_, bot)| bot.clone())
    }

    pub fn set_active_tab(&mut self, tab_id: u64) {
        self.active_tab_id = tab_id;
        self.context_menu = None;
    }

    pub fn remove_tab(&mut self, tab_id: u64) {
        self.tab_uis.remove(&tab_id);
        self.tab_shells.remove(&tab_id);
        self.tab_locales.remove(&tab_id);
        self.tab_bots.retain(|(id, _)| *id != tab_id);
    }

    pub fn clear_tabs(&mut self) {
        self.tab_uis.clear();
        self.tab_shells.clear();
        self.tab_locales.clear();
        self.tab_bots.clear();
        self.active_tab_id = 0;
    }

    /// Renders all of the main Ruffle UI, including the main menu and context menus.
    fn update(
        &mut self,
        egui_ctx: &egui::Context,
        egui_ui: &mut egui::Ui,
        show_menu: bool,
        mut player: Option<&mut Player>,
        menu_height_offset: f64,
    ) {
        let locale = self.preferences.language();

        self.menu_bar
            .consume_shortcuts(egui_ctx, &mut self.dialogs, player.as_deref_mut());
        if show_menu {
            self.menu_bar
                .show(&locale, egui_ui, &mut self.dialogs, player.as_deref_mut());
        }

        self.dialogs.show(&locale, egui_ctx, player.as_deref_mut());

        // Account tab bar (always visible at top for multi-account switching)
        let descriptors: Vec<grimlite_egui::TabDescriptor> = self
            .tab_bots
            .iter()
            .map(|(id, bot)| {
                let snap = bot.player_snapshot();
                let label = if snap.logged_in && !snap.username.trim().is_empty() {
                    snap.username
                } else {
                    format!("Account #{id}")
                };
                let bot_running = bot.runner.is_running()
                    || bot.auto_attack.is_running()
                    || bot.maid.is_running();
                grimlite_egui::TabDescriptor {
                    id: *id,
                    label,
                    logged_in: snap.logged_in,
                    bot_running,
                    low_resource: bot.options.is_low_resource_mode(),
                }
            })
            .collect();
        let tab_action =
            grimlite_egui::show_tab_bar(egui_ui, &descriptors, self.active_tab_id);
        if tab_action != grimlite_egui::TabBarAction::None {
            let _ = self
                .event_loop
                .send_event(RuffleEvent::GrimliteTabAction(tab_action));
        }

        // Only collect multi-tab snapshots when the active tab is displaying Party synergy,
        // preserving deterministic tab order and zero deep clones (Arc::clone).
        let needs_party = self
            .tab_shells
            .get(&self.active_tab_id)
            .is_some_and(grimforge_ui::GrimForgeShell::needs_party_snapshots);
        let all_tab_snapshots: Vec<_> = if needs_party {
            self.tab_bots
                .iter()
                .filter_map(|(tab_id, _)| {
                    self.tab_shells
                        .get(tab_id)
                        .and_then(grimforge_ui::GrimForgeShell::synced_snapshot)
                })
                .collect()
        } else {
            Vec::new()
        };
        let mut shell_output = grimforge_ui::ShellOutput::default();
        let mut dialog_sender = None;
        if let Some(active_ui) = self.tab_uis.get_mut(&self.active_tab_id) {
            if let Some(shell) = self.tab_shells.get_mut(&self.active_tab_id) {
                let locale_tag = locale.to_string();
                if self.tab_locales.get(&self.active_tab_id).map(String::as_str)
                    != Some(locale_tag.as_str())
                {
                    shell.sync_locale_tag(&locale_tag);
                    active_ui.set_nav_labels(nav_labels_for(shell.strings()));
                    self.tab_locales.insert(self.active_tab_id, locale_tag);
                }
                active_ui.show_nav_bar(egui_ctx, egui_ui, |ui| {
                    shell.show_command_bar_actions(egui_ctx, ui);
                });
            } else {
                active_ui.show_nav_bar(egui_ctx, egui_ui, |_| {});
            }
            let launches = active_ui.take_pending_launches();
            if !launches.is_empty() {
                let _ = self.event_loop.send_event(RuffleEvent::GrimliteTabAction(
                    grimlite_egui::TabBarAction::LaunchAccounts(launches),
                ));
            }
            let key_actions = active_ui.take_pending_key_actions();
            if !key_actions.is_empty() {
                let _ = self
                    .event_loop
                    .send_event(RuffleEvent::GrimliteVirtualKeys(key_actions));
            }
            let about_clicked = active_ui.take_about_clicked();
            let dock_request = active_ui.take_dock_request();
            if let Some(shell) = self.tab_shells.get_mut(&self.active_tab_id) {
                if about_clicked {
                    shell.toggle_about();
                }
                if dock_request == Some("accounts") {
                    shell.open_accounts_panel();
                }
                shell_output = shell.show(egui_ctx, egui_ui, &all_tab_snapshots);
                dialog_sender = Some(shell.dialog_event_sender());
            }
            // Same-frame inline tool hosting: sync slot rect before rendering tool windows.
            active_ui.set_docked_tool(shell_output.hosted_tool);
            active_ui.show_tool_windows(egui_ctx);
        }
        if let (Some(req), Some(tx)) = (shell_output.gbot_dialog_request, dialog_sender) {
            let ctx_clone = egui_ctx.clone();
            match req {
                grimforge_ui::GbotDialogRequest::PickForPatch => {
                    let dialog = AsyncFileDialog::new()
                        .add_filter("Grimoire Bot", &["gbot", "json"]);
                    if let Some(fut) = self
                        .dialogs
                        .file_picker()
                        .show_dialog(dialog, |d| d.pick_file())
                    {
                        tokio::spawn(async move {
                            let Some(handle) = fut.await else {
                                return;
                            };
                            let path = handle.path().to_path_buf();
                            let file_name = path
                                .file_name()
                                .and_then(|n| n.to_str())
                                .unwrap_or("patched.gbot")
                                .to_string();
                            let result = fs::read_to_string(&path).map_err(|e| e.to_string());
                            let _ = tx.send(grimforge_ui::GbotDialogEvent::PickedForPatch {
                                file_name,
                                result,
                            });
                            ctx_clone.request_repaint();
                        });
                    }
                }
                grimforge_ui::GbotDialogRequest::SaveCompiled {
                    suggested_name,
                    contents,
                } => {
                    let dialog = AsyncFileDialog::new()
                        .add_filter("Grimoire Bot", &["gbot"])
                        .set_file_name(&suggested_name);
                    if let Some(fut) = self
                        .dialogs
                        .file_picker()
                        .show_dialog(dialog, |d| d.save_file())
                    {
                        tokio::spawn(async move {
                            let Some(handle) = fut.await else {
                                return;
                            };
                            let path = handle.path().to_path_buf();
                            let result = fs::write(&path, contents)
                                .map(|()| path.display().to_string())
                                .map_err(|e| e.to_string());
                            let _ = tx.send(grimforge_ui::GbotDialogEvent::SavedCompiled { result });
                            ctx_clone.request_repaint();
                        });
                    }
                }
            }
        }
        if !shell_output.apply_maid_configs.is_empty() {
            let mut report = grimforge_ui::MaidPushReport::default();
            for (target_user, maid_cfg) in shell_output.apply_maid_configs {
                let mut found = false;
                let mut logged_in_match = false;
                for (_, tab_bot) in &self.tab_bots {
                    let snap = tab_bot.player_snapshot();
                    if snap.username.eq_ignore_ascii_case(&target_user) {
                        found = true;
                        if !snap.logged_in {
                            continue;
                        }
                        logged_in_match = true;
                        tab_bot.maid.update_config(|cfg| {
                            cfg.target = maid_cfg.Target.clone();
                            cfg.skill_list = maid_cfg.SkillList.clone();
                            cfg.safe_skill_list = maid_cfg.SafeSkillList.clone();
                            cfg.relog_delay = maid_cfg.RelogDelay;
                            cfg.skill_delay = maid_cfg.SkillDelay;
                            cfg.safe_skill_hp = u32::from(maid_cfg.SafeSkillHP);
                            cfg.anti_counter = maid_cfg.AntiCounter;
                            cfg.copy_walk = maid_cfg.CopyWalk;
                            cfg.wait_skill = maid_cfg.WaitSkill;
                            cfg.stop_failed_goto = maid_cfg.StopFailedGoto;
                            cfg.stop_failed_goto_limit = u32::from(maid_cfg.StopFailedGotoLimit);
                            cfg.safe_skill = maid_cfg.SafeSkill;
                            cfg.party_cmd = maid_cfg.PartyCmd;
                            cfg.use_smart_combat = maid_cfg.UseSmartCombat;
                        });
                        report.updated.push(target_user.clone());
                        break;
                    }
                }
                if !found {
                    report.not_found.push(target_user);
                } else if !logged_in_match {
                    report.not_logged_in.push(target_user);
                }
            }
            if let Some(shell) = self.tab_shells.get(&self.active_tab_id) {
                shell.report_maid_push_result(&report);
            }
        }
        if let Some(next_locale) = shell_output.requested_locale
            && let Ok(lang_id) = next_locale.as_lang_tag().parse()
        {
            let _ = self
                .preferences
                .write_preferences(|writer| writer.set_language(lang_id));
        }

        if let Some(player) = player {
            let was_suspended = player.debug_ui().should_suspend_player();
            player.show_debug_ui(egui_ctx, menu_height_offset);
            if was_suspended != player.debug_ui().should_suspend_player() {
                if player.debug_ui().should_suspend_player() {
                    self.was_suspended_before_debug = !player.is_playing();
                    player.set_is_playing(false);
                } else {
                    player.set_is_playing(!self.was_suspended_before_debug);
                }
            }
            for item in player.debug_ui().items_to_save() {
                let dialog = AsyncFileDialog::new().set_file_name(&item.suggested_name);
                let picker = self.dialogs.file_picker();
                let result = picker.show_dialog(dialog, |d| d.save_file());
                if let Some(result) = result {
                    tokio::spawn(async move {
                        let Some(handle) = result.await else {
                            return;
                        };
                        let path = handle.path();
                        if let Err(e) = fs::write(path, item.data) {
                            tracing::error!(
                                "Couldn't save {} to {path:?}: {e}",
                                item.suggested_name,
                            );
                        }
                    });
                }
            }

            if let Some(context_menu) = &mut self.context_menu
                && !context_menu.show(&locale, egui_ctx, &self.event_loop, player.is_fullscreen())
            {
                self.close_context_menu(player);
            }
        };

        if let Some(prompt) = self.prompts.first()
            && let Some(picked) = prompt.show(egui_ctx)
        {
            match self.prompts.remove(0).into_action(picked) {
                Some(Action::RestartWithGraphics(choice)) => {
                    let _ = self.event_loop.send_event(RuffleEvent::ClientSetting(
                        crate::mugetsu::Setting::RestartWithGraphics(choice),
                    ));
                }
                Some(Action::OpenGraphicsSettings) => crate::mugetsu::open_graphics_settings(),
                Some(Action::Restart) => {
                    let _ = self.event_loop.send_event(RuffleEvent::ClientSetting(
                        crate::mugetsu::Setting::Restart,
                    ));
                }
                Some(Action::TurnOnPerformance(level)) => {
                    let _ = self.event_loop.send_event(RuffleEvent::ClientSetting(
                        crate::mugetsu::Setting::Performance(level),
                    ));
                }
                None => {}
            }
        }
    }

    /// AQW build: asks in the game window before restarting with `choice`. A Windows message
    /// box opened from winit's event handler was never shown: Windows shows one when its message
    /// queue goes idle, and inside the handler winit answered every repaint with another. The
    /// game looked frozen (its window disabled behind the invisible box) until it was ended in
    /// Task Manager.
    pub fn ask_graphics_restart(&mut self, choice: Option<crate::mugetsu::Graphics>) {
        // A later pick replaces an earlier one still being asked about.
        self.prompts.retain(|prompt| !prompt.is_graphics());
        self.prompts.push(Prompt::graphics(choice));
    }

    /// AQW build: offers the restart that gives frame interpolation its full speed (see
    /// `Prompt::interpolation_restart`), or takes the offer back (`wanted` false:
    /// interpolation was turned off again).
    pub fn offer_interpolation_restart(&mut self, wanted: bool) {
        self.prompts
            .retain(|prompt| !prompt.is_interpolation_restart());
        if wanted {
            self.prompts.push(Prompt::interpolation_restart());
        }
    }

    /// AQW build: tells the player something in the game window (see `mugetsu::Notice`).
    pub fn show_notice(&mut self, notice: crate::mugetsu::Notice) {
        self.prompts.push(Prompt::notice(notice));
    }

    pub fn show_context_menu(
        &mut self,
        menu: Vec<ruffle_core::ContextMenuItem>,
        settings: Option<crate::mugetsu::MenuSettings>,
        close_event: PlayerEvent,
    ) {
        if !menu.is_empty() || settings.is_some() {
            self.context_menu = Some(ContextMenu::new(menu, settings, close_event));
        }
    }

    pub fn close_context_menu(&mut self, player: &mut Player) {
        if let Some(context_menu) = mem::take(&mut self.context_menu) {
            player.handle_event(context_menu.close_event());
        }
    }

    pub fn is_context_menu_visible(&self) -> bool {
        self.context_menu.is_some()
    }

    /// Whether the active tab has Low Resource Mode enabled (Flash rendering suspended).
    pub fn is_active_tab_low_resource(&self) -> bool {
        self.tab_uis
            .get(&self.active_tab_id)
            .is_some_and(grimlite_egui::GrimliteUi::is_low_resource_mode)
    }

    /// Toggles Low Resource Mode (Flash rendering suspended) for a specific account tab.
    pub fn toggle_tab_low_resource(&mut self, tab_id: u64) {
        if let Some((_, bot)) = self.tab_bots.iter().find(|(id, _)| *id == tab_id) {
            let cur = bot.options.is_low_resource_mode();
            bot.set_low_resource_mode(!cur);
        }
    }

    /// Single source of truth for the active tab's left rail width (`0.0` in Zen Mode).
    pub fn effective_left_rail_width(&self) -> f32 {
        self.tab_shells
            .get(&self.active_tab_id)
            .map(grimforge_ui::GrimForgeShell::effective_left_rail_width)
            .unwrap_or(grimforge_ui::RAIL_WIDTH)
    }

    /// Toggles Zen / Screenshot Mode (`Ctrl+F12`) on the active account tab.
    pub fn toggle_active_zen_mode(&mut self) {
        if let Some(shell) = self.tab_shells.get_mut(&self.active_tab_id) {
            shell.toggle_zen_mode();
        }
    }

    /// Whether an interactive UI window, dialog, prompt, or dropdown popup is currently open.
    /// Static top chrome (`TabBar` + `NavBar`) alone does not need unthrottled repaints when
    /// events occur inside the Flash game area.
    pub fn has_interactive_overlay(&self, ctx: &egui::Context) -> bool {
        let active_open = self
            .tab_uis
            .get(&self.active_tab_id)
            .is_some_and(grimlite_egui::GrimliteUi::has_open_window);
        let dock_open = self
            .tab_shells
            .get(&self.active_tab_id)
            .is_some_and(grimforge_ui::GrimForgeShell::has_open_overlay);
        active_open
            || dock_open
            || self.is_active_tab_low_resource()
            || !self.prompts.is_empty()
            || self.context_menu.is_some()
            || egui::Popup::is_any_open(ctx)
            || ctx.egui_wants_keyboard_input()
    }

    /// Notifies the GUI that the player has been destroyed.
    fn on_player_destroyed(&mut self) {
        self.dialogs.close_dialogs_with_notifiers();
    }

    /// Notifies the GUI that a new player was created.
    fn on_player_created(
        &mut self,
        opt: LaunchOptions,
        content_descriptor: ContentDescriptor,
        mut player: grimlite_frontend::gpu::TabPlayerGuard<'_>,
    ) {
        self.menu_bar.currently_opened = Some((content_descriptor.clone(), opt.clone()));

        // Update dialog state to reflect the newly-opened movie's options.
        self.dialogs
            .recreate_open_dialog(opt, Some(content_descriptor), self.event_loop.clone());

        player.set_volume(self.dialogs.volume_controls.get_volume());
    }
}
