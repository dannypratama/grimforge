//! Bot panel: AQW runner status strip, Crash Recovery banner (`OSS-15`), collapsible Live Farm
//! Monitor (`OSS-12`), collapsible Quick-Load `.gbot` browser (`OSS-15`), and full native Bot
//! Manager hosted inline inside the dock.

use crate::bot_pack_downloader::BotPackManagerState;
use crate::bridge::{AccountAnalysis, FlashBridge, ToastLevel};
use crate::i18n::Strings;
use crate::panels::{BotSubTab, PanelState, host_inline_tool};
use crate::storage::BotRecoveryMetadata;
use crate::theme::{
    AqwPalette, StatusIcon, aqw_card, aqw_checkbox, aqw_collapsible_toggle, aqw_dropdown,
    aqw_inset_box, aqw_pill, aqw_primary_btn, aqw_secondary_btn, aqw_status_badge, aqw_steel_btn,
    aqw_tab_bar, aqw_text_input, section_header,
};
use crate::{GbotDialogRequest, ShellOutput};
use egui::{Color32, CornerRadius, Label, Margin, RichText, ScrollArea, Stroke, Ui, vec2};
use grimforge_core::{
    BotPackEntry, BotPackSearchFilter, BotPackStatusFilter, BotPackUpdateDecision, DropRateEntry,
    GameCatalog, PresetKey, RoleKey, collect_bot_pack_categories, format_active_duration,
    format_rate_per_hour,
};
use grimlite_bot::Bot;
use std::path::Path;
use std::sync::Arc;

fn drop_rate_badge_color(entry: &DropRateEntry) -> Color32 {
    let tier_l = entry.tier.to_ascii_lowercase();
    if tier_l.contains("guaranteed") || entry.rate.trim() == "100%" {
        AqwPalette::ONLINE_GREEN
    } else if tier_l.contains("ultra") || tier_l.contains("very low") || entry.rate.contains("0.") {
        AqwPalette::DANGER_RED
    } else if tier_l.contains("low") || tier_l.contains("rare") {
        AqwPalette::LATENCY_YELLOW
    } else {
        AqwPalette::CLASS_CYAN
    }
}

fn rate_pill(ui: &mut Ui, text: &str, accent: Color32) -> egui::Response {
    aqw_pill(ui, text, accent)
}

fn format_compact_int(val: i64) -> String {
    if val >= 1_000_000 {
        format!("{:.2}M", val as f64 / 1_000_000.0)
    } else if val >= 1_000 {
        format!("{:.1}k", val as f64 / 1_000.0)
    } else {
        val.to_string()
    }
}

fn start_bot_pack_scan(bridge: &FlashBridge, state: &mut PanelState) {
    state
        .bot_pack_scanner
        .start_scan(bridge.storage(), state.preferences.bot_pack_path.clone());
    state.quick_load_scanned = true;
}

#[allow(clippy::too_many_arguments)]
pub fn show(
    ui: &mut Ui,
    bot: &Arc<Bot>,
    catalog: Option<&Arc<GameCatalog>>,
    bridge: &FlashBridge,
    analysis: Option<&AccountAnalysis>,
    state: &mut PanelState,
    s: &Strings,
    output: &mut ShellOutput,
) {
    // Bot Manager first (default), Smart Bot second.
    let bot_tabs = [
        (BotSubTab::BotManager, s.tab_bot_manager),
        (BotSubTab::SmartBot, s.tab_bot_smart),
    ];
    aqw_tab_bar(ui, &bot_tabs, &mut state.bot_sub_tab, 25.0);

    if state.bot_sub_tab == BotSubTab::BotManager {
        host_inline_tool(ui, "bot_manager", output);
        return;
    }

    let bot_running = bot.runner.is_running();
    let bot_paused = bot.runner.is_paused();
    let aa_running = bot.auto_attack.is_running();
    let cfg = bot.runner.config();
    let loaded_name = bot.runner.loaded_name();
    let current_idx = bot.runner.current_index();

    aqw_card(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 4.0);

            let bot_clicked = if bot_running {
                aqw_primary_btn(ui, s.btn_botting, 24.0).clicked()
            } else {
                aqw_secondary_btn(ui, s.btn_start_bot, false, 24.0).clicked()
            };
            if bot_clicked {
                if bot_running {
                    bot.stop_bot();
                } else {
                    bot.start_bot();
                }
            }

            if bot_running {
                let pause_lbl = if bot_paused {
                    s.btn_resume
                } else {
                    s.btn_pause
                };
                if aqw_secondary_btn(ui, pause_lbl, bot_paused, 24.0).clicked() {
                    bot.toggle_bot_pause();
                }
            }

            let aa_clicked = if aa_running {
                aqw_primary_btn(ui, s.btn_auto_attack, 24.0).clicked()
            } else {
                aqw_steel_btn(ui, s.btn_auto_attack, 24.0).clicked()
            };
            if aa_clicked {
                bot.auto_attack.toggle(Arc::clone(bot));
            }

            let script_name = if loaded_name.trim().is_empty() {
                "-".to_string()
            } else {
                loaded_name.clone()
            };
            ui.label(
                RichText::new(format!("{}: {}", s.lbl_script, script_name))
                    .size(11.5)
                    .color(AqwPalette::GOLD_SOFT),
            );
            let total = cfg.commands.len();
            let step_display = if total == 0 {
                "0 / 0".to_string()
            } else {
                format!("{} / {total}", (current_idx + 1).min(total))
            };
            ui.label(
                RichText::new(format!("{}: {step_display}", s.lbl_step))
                    .size(11.5)
                    .color(Color32::WHITE),
            );
        });
    });

    show_crash_recovery_banner(ui, bot, bridge, state, s);
    show_live_farm_monitor_card(ui, catalog, state, s);
    show_smart_bot_library_card(
        ui,
        bot,
        catalog,
        bridge,
        state,
        bot_running,
        &loaded_name,
        s,
    );
    show_gbot_patcher_card(
        ui,
        bot,
        catalog.map(Arc::as_ref),
        bridge,
        analysis,
        state,
        s,
        output,
    );
}

#[allow(clippy::too_many_arguments)]
fn show_gbot_patcher_card(
    ui: &mut Ui,
    bot: &Arc<Bot>,
    catalog: Option<&GameCatalog>,
    bridge: &FlashBridge,
    analysis: Option<&AccountAnalysis>,
    state: &mut PanelState,
    s: &Strings,
    output: &mut ShellOutput,
) {
    aqw_card(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 4.0;
        aqw_collapsible_toggle(ui, s.sec_gbot_patcher, &mut state.patcher_expanded);
        if !state.patcher_expanded {
            return;
        }
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
            for (role, label) in [
                (RoleKey::Farm, s.role_farm),
                (RoleKey::Solo, s.role_solo),
                (RoleKey::Support, s.role_support),
            ] {
                if aqw_secondary_btn(ui, label, state.patch_role == role, 22.0).clicked() {
                    state.patch_role = role;
                }
            }
        });
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
            for (preset, label) in [
                (PresetKey::All, s.goal_all_damage),
                (PresetKey::Undead, "Undead"),
                (PresetKey::Dragonkin, "Dragonkin"),
                (PresetKey::Chaos, "Chaos"),
                (PresetKey::Elemental, "Elemental"),
                (PresetKey::Human, "Human"),
                (PresetKey::ExpCp, s.goal_xp_cp),
                (PresetKey::Rep, s.goal_reputation),
                (PresetKey::Gold, s.goal_gold),
            ] {
                if aqw_secondary_btn(ui, label, state.patch_preset == preset, 22.0).clicked() {
                    state.patch_preset = preset;
                }
            }
        });
        aqw_checkbox(
            ui,
            &mut state.patch_auto_attach_boosts,
            s.opt_auto_attach_boosts,
        );
        if let (Some(cat), Some(data)) = (catalog, analysis) {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(6.0, 4.0);
                if aqw_primary_btn(ui, s.btn_patch_active_bot, 24.0).clicked() {
                    let cfg = bot.runner.config();
                    match cfg
                        .to_gbot_json()
                        .map_err(|e| e.to_string())
                        .and_then(|raw| serde_json::from_str(&raw).map_err(|e| e.to_string()))
                    {
                        Ok(raw_val) => crate::panels::party::apply_patch(
                            bot,
                            cat,
                            data,
                            state,
                            bridge,
                            &raw_val,
                            "patched_active.gbot",
                        ),
                        Err(err) => bridge.set_error_message(err),
                    }
                }
                if aqw_secondary_btn(ui, s.btn_patch_file, false, 24.0).clicked() {
                    output.gbot_dialog_request = Some(GbotDialogRequest::PickForPatch);
                }
            });
        } else {
            ui.add(
                Label::new(
                    RichText::new(s.empty_sync_audit)
                        .size(11.5)
                        .color(AqwPalette::TEXT_SECONDARY),
                )
                .wrap(),
            );
        }
    });
}

fn show_crash_recovery_banner(
    ui: &mut Ui,
    bot: &Arc<Bot>,
    bridge: &FlashBridge,
    state: &mut PanelState,
    s: &Strings,
) {
    let Some(meta) = state.pending_bot_recovery.clone() else {
        return;
    };

    let banner = egui::Frame::new()
        .fill(Color32::from_rgba_unmultiplied(110, 78, 12, 42))
        .stroke(Stroke::new(1.1, AqwPalette::LATENCY_YELLOW))
        .corner_radius(CornerRadius::same(3))
        .inner_margin(Margin::symmetric(8, 5));
    banner.show(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 3.0);
            rate_pill(ui, s.badge_recovery, AqwPalette::LATENCY_YELLOW);
            ui.label(
                RichText::new(format!("{} {}", s.msg_recovery_unclean, meta.bot_name))
                    .size(11.0)
                    .color(AqwPalette::TEXT_PRIMARY),
            );

            if aqw_primary_btn(ui, s.btn_reload_review, 21.0)
                .on_hover_text(s.tip_reload_review)
                .clicked()
            {
                reload_recovered_bot(bot, bridge, state, &meta);
            }

            if aqw_secondary_btn(ui, s.btn_dismiss, false, 21.0).clicked() {
                let user = state.preferences.username.clone();
                if !user.trim().is_empty() {
                    bridge.storage().mark_bot_recovery_clean(&user);
                }
                state.pending_bot_recovery = None;
            }
        });
    });
}

fn reload_recovered_bot(
    bot: &Arc<Bot>,
    bridge: &FlashBridge,
    state: &mut PanelState,
    meta: &BotRecoveryMetadata,
) {
    let loaded_from_disk = meta
        .file_path
        .as_deref()
        .and_then(|p| std::fs::read_to_string(p).ok());

    let (contents, source_note) = if let Some(disk_text) = loaded_from_disk {
        (disk_text, "disk file")
    } else if let Some(snapshot_json) = meta.fallback_gbot_json.clone() {
        (
            snapshot_json,
            "recovery snapshot (original file was moved or deleted)",
        )
    } else {
        bridge.push_toast(
            ToastLevel::Warning,
            format!(
                "Could not reload '{}': original file was moved or deleted.",
                meta.bot_name
            ),
        );
        let user = state.preferences.username.clone();
        if !user.trim().is_empty() {
            bridge.storage().mark_bot_recovery_clean(&user);
        }
        state.pending_bot_recovery = None;
        return;
    };

    match crate::gbot_gate::prepare_and_load_gbot_str(bot, &meta.bot_name, &contents, None) {
        Ok(prepared) => {
            state.last_loaded_bot_path = meta.file_path.clone();
            let note = prepared
                .status_note()
                .map(|n| format!(" [{n}]"))
                .unwrap_or_default();
            bridge.push_toast(
                ToastLevel::Info,
                format!(
                    "Reloaded '{}' from {source_note}{note} for review (not started).",
                    meta.bot_name
                ),
            );
        }
        Err(err) => {
            bridge.push_toast(
                ToastLevel::Error,
                format!("Recovery reload failed for '{}': {err}", meta.bot_name),
            );
        }
    }
    let user = state.preferences.username.clone();
    if !user.trim().is_empty() {
        bridge.storage().mark_bot_recovery_clean(&user);
    }
    state.pending_bot_recovery = None;
}

fn render_bot_pack_manager_strip(
    ui: &mut Ui,
    bridge: &FlashBridge,
    state: &PanelState,
    s: &Strings,
) {
    let mgr_state = state.bot_pack_manager.state();
    let installed = state.bot_pack_manager.installed();
    let remote = state.bot_pack_manager.remote();
    let decision = state.bot_pack_manager.update_decision();
    let is_busy = mgr_state.is_busy();

    if is_busy {
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(120));
    }

    // Keep collapsed header clean when already installed & up-to-date and idle.
    let show_when_collapsed = installed.is_none()
        || is_busy
        || matches!(
            decision,
            Some(BotPackUpdateDecision::UpdateAvailable { .. })
        )
        || matches!(
            mgr_state,
            BotPackManagerState::Completed { .. }
                | BotPackManagerState::Removed
                | BotPackManagerState::Failed(_)
        );
    if !state.quick_load_expanded && !show_when_collapsed {
        return;
    }

    aqw_inset_box(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 3.0;
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 3.0);

            if let Some(local) = &installed {
                let badge = format!("GrimForge-Pack v{} ({})", local.version, local.bot_count);
                aqw_status_badge(ui, StatusIcon::Ok, &badge, AqwPalette::ONLINE_GREEN);
            } else {
                let size_hint = remote
                    .as_ref()
                    .filter(|r| r.zip_bytes > 0)
                    .map(|r| {
                        format!(
                            "GrimForge-Pack · {} bots · {:.1} MB",
                            r.bot_count,
                            r.zip_bytes as f64 / (1024.0 * 1024.0)
                        )
                    })
                    .unwrap_or_else(|| "GrimForge-Pack (~3.1 MB)".to_string());
                ui.label(
                    RichText::new(size_hint)
                        .size(10.5)
                        .strong()
                        .color(AqwPalette::GOLD_SOFT),
                );
            }

            if !is_busy {
                match (&installed, &decision) {
                    (None, _) => {
                        if aqw_primary_btn(ui, s.btn_install_pack, 21.0)
                            .on_hover_text(s.tip_install_pack)
                            .clicked()
                        {
                            state
                                .bot_pack_manager
                                .install_or_update(bridge.storage().clone(), ui.ctx().clone());
                        }
                    }
                    (Some(_), Some(BotPackUpdateDecision::UpdateAvailable { latest, .. })) => {
                        let lbl = format!("{} v{}", s.btn_update_pack, latest.version);
                        if aqw_primary_btn(ui, &lbl, 21.0)
                            .on_hover_text(&latest.changelog)
                            .clicked()
                        {
                            state
                                .bot_pack_manager
                                .install_or_update(bridge.storage().clone(), ui.ctx().clone());
                        }
                    }
                    (Some(_), _) => {
                        if aqw_secondary_btn(ui, s.btn_check_pack_update, false, 20.0).clicked() {
                            state
                                .bot_pack_manager
                                .check_for_update(ui.ctx().clone(), true);
                        }
                        if aqw_secondary_btn(ui, s.btn_remove_pack, false, 20.0)
                            .on_hover_text(s.tip_remove_pack)
                            .clicked()
                        {
                            state.bot_pack_manager.remove_pack(bridge.storage());
                        }
                    }
                }
            }
        });

        match mgr_state {
            BotPackManagerState::Idle => {
                if let Some(BotPackUpdateDecision::UpdateAvailable { latest, .. }) = decision {
                    ui.label(
                        RichText::new(format!(
                            "{}: v{} ({} bots)",
                            s.lbl_pack_update_avail, latest.version, latest.bot_count
                        ))
                        .size(10.0)
                        .color(AqwPalette::GOLD_BRIGHT),
                    );
                }
            }
            BotPackManagerState::Checking => {
                ui.label(
                    RichText::new(s.lbl_pack_checking)
                        .size(10.0)
                        .color(AqwPalette::TEXT_MUTED),
                );
            }
            BotPackManagerState::Downloading {
                downloaded_bytes,
                total_bytes,
            } => {
                let dl_mb = downloaded_bytes as f64 / (1024.0 * 1024.0);
                let (frac, text) = if let Some(tot) = total_bytes.filter(|&t| t > 0) {
                    let tot_mb = tot as f64 / (1024.0 * 1024.0);
                    (
                        (downloaded_bytes as f32 / tot as f32).clamp(0.0, 1.0),
                        format!("Downloading {dl_mb:.1} / {tot_mb:.1} MB..."),
                    )
                } else {
                    (0.5, format!("Downloading {dl_mb:.1} MB..."))
                };
                ui.add(
                    egui::ProgressBar::new(frac)
                        .desired_height(13.0)
                        .text(RichText::new(text).size(9.5)),
                );
            }
            BotPackManagerState::Verifying => {
                ui.label(
                    RichText::new(s.lbl_pack_verifying)
                        .size(10.0)
                        .color(AqwPalette::GOLD_BRIGHT),
                );
            }
            BotPackManagerState::Extracting { extracted, total } => {
                let frac = if total > 0 {
                    (extracted as f32 / total as f32).clamp(0.0, 1.0)
                } else {
                    0.5
                };
                ui.add(
                    egui::ProgressBar::new(frac).desired_height(13.0).text(
                        RichText::new(format!("Extracting {extracted} / {total}...")).size(9.5),
                    ),
                );
            }
            BotPackManagerState::Completed { version, bot_count } => {
                ui.label(
                    RichText::new(format!(
                        "{}: v{version} ({bot_count} bots)",
                        s.lbl_pack_up_to_date
                    ))
                    .size(10.0)
                    .color(AqwPalette::ONLINE_GREEN),
                );
            }
            BotPackManagerState::Removed => {
                ui.label(
                    RichText::new(s.lbl_pack_removed)
                        .size(10.0)
                        .color(AqwPalette::TEXT_MUTED),
                );
            }
            BotPackManagerState::Failed(err) => {
                ui.label(RichText::new(err).size(10.0).color(AqwPalette::DANGER_RED));
            }
        }
    });
}

#[allow(clippy::too_many_arguments)]
fn show_smart_bot_library_card(
    ui: &mut Ui,
    bot: &Arc<Bot>,
    catalog: Option<&Arc<GameCatalog>>,
    bridge: &FlashBridge,
    state: &mut PanelState,
    _bot_running: bool,
    _loaded_name: &str,
    s: &Strings,
) {
    // Initialize GrimForge-Pack Manager (lightweight non-blocking manifest check once per session).
    state
        .bot_pack_manager
        .ensure_initialized(bridge.storage(), ui.ctx());
    if state.bot_pack_manager.take_needs_rescan() {
        start_bot_pack_scan(bridge, state);
    }

    // Poll completed background indexing without blocking the UI thread.
    if let Some(items) = state.bot_pack_scanner.poll() {
        state.bot_pack_entries = items;
    }
    if !state.quick_load_scanned {
        start_bot_pack_scan(bridge, state);
    }
    // Default expanded when idle / no bot loaded; collapsed while a bot is actively running.
    if !state.quick_load_expanded_initialized {
        // Keep Smart Bot Library collapsed by default so Bot Manager stays clean and spacious
        // (especially on phone landscape screens).
        state.quick_load_expanded = false;
        state.quick_load_expanded_initialized = true;
    }

    let is_scanning = state.bot_pack_scanner.is_scanning();
    if is_scanning {
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(120));
    }

    aqw_card(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 4.0;
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 3.0);
            let count = state.bot_pack_entries.len();
            let toggle_lbl = format!("{} ({count})", s.lbl_smart_bot_lib);
            aqw_collapsible_toggle(ui, &toggle_lbl, &mut state.quick_load_expanded);
            ui.add_enabled_ui(!is_scanning, |ui| {
                if aqw_secondary_btn(
                    ui,
                    if is_scanning {
                        s.btn_scanning
                    } else {
                        s.btn_rescan
                    },
                    false,
                    21.0,
                )
                .on_hover_text(s.tip_rescan)
                .clicked()
                {
                    start_bot_pack_scan(bridge, state);
                }
            });
            let mut auto_adapt = state.preferences.auto_adapt_bot_on_load;
            if aqw_checkbox(ui, &mut auto_adapt, s.opt_auto_adapt_bot)
                .on_hover_text(s.tip_auto_adapt_bot)
                .changed()
            {
                state.preferences.auto_adapt_bot_on_load = auto_adapt;
                let user = state.preferences.username.clone();
                if !user.trim().is_empty() {
                    let _ = bridge.storage().save_preferences(&user, &state.preferences);
                }
            }
        });

        render_bot_pack_manager_strip(ui, bridge, state, s);

        if !state.quick_load_expanded {
            return;
        }

        let all_entries: Vec<BotPackEntry> = state
            .bot_pack_entries
            .iter()
            .map(|i| i.entry.clone())
            .collect();
        let mut categories = collect_bot_pack_categories(&all_entries);
        categories.sort_by_key(|a| a.to_ascii_lowercase());

        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 3.0);
            let search_w = (ui.available_width() - 220.0).max(140.0);
            aqw_text_input(ui, &mut state.quick_load_search, s.ph_search_bots, search_w);

            let selected_cat = state
                .bot_pack_category_filter
                .clone()
                .unwrap_or_else(|| s.lbl_all_categories.to_string());
            aqw_dropdown(ui, "gf_bot_pack_cat_filter", &selected_cat, 126.0, |ui| {
                if ui
                    .selectable_label(
                        state.bot_pack_category_filter.is_none(),
                        s.lbl_all_categories,
                    )
                    .clicked()
                {
                    state.bot_pack_category_filter = None;
                }
                for cat in &categories {
                    let active = state
                        .bot_pack_category_filter
                        .as_deref()
                        .is_some_and(|c| c.eq_ignore_ascii_case(cat));
                    if ui.selectable_label(active, cat).clicked() {
                        state.bot_pack_category_filter = Some(cat.clone());
                    }
                }
            });

            aqw_dropdown(
                ui,
                "gf_bot_pack_status_filter",
                state.bot_pack_status_filter.label(),
                92.0,
                |ui| {
                    for st in BotPackStatusFilter::ALL {
                        if ui
                            .selectable_label(state.bot_pack_status_filter == st, st.label())
                            .clicked()
                        {
                            state.bot_pack_status_filter = st;
                        }
                    }
                },
            );
        });

        let filter = BotPackSearchFilter {
            query: state.quick_load_search.clone(),
            category: state.bot_pack_category_filter.clone(),
            status: state.bot_pack_status_filter,
        };
        let mut matches: Vec<_> = state
            .bot_pack_entries
            .iter()
            .filter(|item| item.entry.matches_filter(&filter))
            .cloned()
            .collect();
        matches.sort_by(|a, b| {
            a.entry
                .category
                .to_ascii_lowercase()
                .cmp(&b.entry.category.to_ascii_lowercase())
                .then_with(|| {
                    a.entry
                        .name
                        .to_ascii_lowercase()
                        .cmp(&b.entry.name.to_ascii_lowercase())
                })
        });

        if matches.is_empty() {
            let msg = if is_scanning {
                s.msg_scanning_bots
            } else {
                s.msg_no_bots_match
            };
            ui.label(RichText::new(msg).size(10.5).color(AqwPalette::TEXT_MUTED));
            return;
        }

        ScrollArea::vertical()
            .id_salt("gf_smart_bot_library_scroll")
            .max_height(160.0)
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 4.0;
                let mut last_cat: Option<String> = None;
                for indexed in matches {
                    let e = &indexed.entry;
                    if state.bot_pack_category_filter.is_none()
                        && last_cat
                            .as_deref()
                            .is_none_or(|c| !c.eq_ignore_ascii_case(&e.category))
                    {
                        if last_cat.is_some() {
                            ui.add_space(3.0);
                        }
                        section_header(ui, &e.category);
                        last_cat = Some(e.category.clone());
                    }
                    aqw_inset_box(ui, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = vec2(6.0, 2.0);
                            let load_btn = ui
                                .add_enabled_ui(e.valid, |ui| {
                                    aqw_secondary_btn(ui, s.btn_load, false, 20.0)
                                })
                                .inner;
                            let load_btn = if let Some(err) = &e.error_summary {
                                load_btn.on_disabled_hover_text(err)
                            } else {
                                load_btn
                            };
                            if e.valid && load_btn.clicked() {
                                let analysis = bridge.analysis();
                                let snap_ref = analysis.as_ref().map(|a| a.snapshot.as_ref());
                                let loadouts_ref = analysis.as_ref().map(|a| &a.loadouts);
                                let cat_ref = catalog.map(Arc::as_ref);
                                match crate::gbot_gate::hydrate_and_load_gbot_file(
                                    bot,
                                    Path::new(&indexed.path),
                                    &e.name,
                                    Some(e.is_story),
                                    e.recommended_role,
                                    state.preferences.auto_adapt_bot_on_load,
                                    cat_ref,
                                    snap_ref,
                                    Some(&state.preferences),
                                    loadouts_ref,
                                ) {
                                    Ok(res) => {
                                        state.last_loaded_bot_path = Some(indexed.path.clone());
                                        let mut details = Vec::new();
                                        if let Some(cls) = res.adapted_class {
                                            details.push(format!("class: {cls}"));
                                        }
                                        if res.attached_boosts_count > 0 {
                                            details.push(format!(
                                                "{} boost(s)",
                                                res.attached_boosts_count
                                            ));
                                        }
                                        if let Some(note) = res.prepared.status_note() {
                                            details.push(note);
                                        }
                                        if let Some(ac_cnt) = res.ac_sweep_hint {
                                            details.push(format!(
                                                "tip: {ac_cnt} unprotected AC item(s)"
                                            ));
                                        }
                                        if let Some(sr) = res.story_resume
                                            && !sr.skipped_qids.is_empty()
                                        {
                                            let next_s = sr
                                                .resume_qid
                                                .map(|q| format!("Q{q}"))
                                                .unwrap_or_else(|| "end".to_string());
                                            details.push(format!(
                                                "Story Resume: skipped {} quest(s), resuming at {next_s}",
                                                sr.skipped_qids.len()
                                            ));
                                        }
                                        let suffix = if details.is_empty() {
                                            String::new()
                                        } else {
                                            format!(" [{}]", details.join(" | "))
                                        };
                                        bridge.push_toast(
                                            ToastLevel::Success,
                                            format!("Loaded '{}'{} (not started).", e.name, suffix),
                                        );
                                    }
                                    Err(err) => {
                                        bridge.push_toast(
                                            ToastLevel::Error,
                                            format!("Failed to load '{}': {err}", e.name),
                                        );
                                    }
                                }
                            }

                            let (status_icon, badge_text, status_col, badge_tip) = if !e.valid {
                                (
                                    StatusIcon::Error,
                                    "Invalid".to_string(),
                                    AqwPalette::DANGER_RED,
                                    "Invalid JSON/schema - bot disabled until fixed.",
                                )
                            } else if e.warning_count > 0 {
                                (
                                    StatusIcon::Warn,
                                    format!("{}", e.warning_count),
                                    AqwPalette::LATENCY_YELLOW,
                                    "Validator warnings (e.g. dynamic goto label or raw packet). Bot is valid and runnable.",
                                )
                            } else {
                                (
                                    StatusIcon::Ok,
                                    "Ready".to_string(),
                                    AqwPalette::ONLINE_GREEN,
                                    "Valid bot with 0 validator warnings.",
                                )
                            };
                            aqw_status_badge(ui, status_icon, &badge_text, status_col)
                                .on_hover_text(badge_tip);
                            rate_pill(ui, &e.category, AqwPalette::TEXT_SECONDARY);
                            if e.is_story {
                                rate_pill(ui, "Story", AqwPalette::CLASS_CYAN);
                            }
                            ui.label(
                                RichText::new(&e.name)
                                    .size(11.0)
                                    .strong()
                                    .color(AqwPalette::TEXT_PRIMARY),
                            );
                        });
                        if let Some(note) = &e.note {
                            ui.add(
                                egui::Label::new(
                                    RichText::new(format!("{} {note}", s.lbl_note))
                                        .size(10.0)
                                        .color(AqwPalette::GOLD_SOFT),
                                )
                                .wrap(),
                            );
                        }
                        if let Some(err) = &e.error_summary {
                            ui.add(
                                egui::Label::new(
                                    RichText::new(err).size(10.0).color(AqwPalette::DANGER_RED),
                                )
                                .wrap(),
                            );
                        }
                    });
                }
            });
    });
}

fn show_live_farm_monitor_card(
    ui: &mut Ui,
    catalog: Option<&Arc<GameCatalog>>,
    state: &mut PanelState,
    s: &Strings,
) {
    let metrics = state.session_monitor.metrics(state.session_now_secs);
    let has_activity = state.session_monitor.has_activity();
    let dur_str = format_active_duration(metrics.active_secs);

    aqw_card(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 4.0;

        // Default-collapsed 1-line bar: Active | Kills/m | Gold/hr | XP/hr + controls.
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 3.0);

            aqw_collapsible_toggle(ui, s.lbl_farm_monitor, &mut state.farm_monitor_expanded);

            let state_tag = if metrics.is_paused {
                " · Paused"
            } else if metrics.is_idle_paused {
                " · Idle"
            } else {
                ""
            };

            let summary = if metrics.rates_ready {
                let kpm = metrics
                    .kills_per_min
                    .map(|v| format!("{v:.1}/m"))
                    .unwrap_or_else(|| "0.0/m".to_string());
                let gph = metrics
                    .gold_per_hour
                    .map(format_rate_per_hour)
                    .unwrap_or_else(|| "0/hr".to_string());
                let xph = metrics
                    .exp_per_hour
                    .map(format_rate_per_hour)
                    .unwrap_or_else(|| "0/hr".to_string());
                format!(
                    "{} {dur_str}{state_tag} | {} {kpm} | Gold {gph} | XP {xph}",
                    s.lbl_active, s.lbl_kills
                )
            } else if has_activity {
                format!(
                    "{} {dur_str}{state_tag} | {} {} | {}g | {}xp ({})",
                    s.lbl_active,
                    metrics.kills,
                    s.lbl_kills,
                    format_compact_int(metrics.total_gold),
                    format_compact_int(metrics.total_exp),
                    s.lbl_warming_up,
                )
            } else {
                s.msg_waiting_kills.to_string()
            };

            let summary_col = if metrics.is_paused || metrics.is_idle_paused {
                AqwPalette::LATENCY_YELLOW
            } else if has_activity {
                AqwPalette::TEXT_PRIMARY
            } else {
                AqwPalette::TEXT_MUTED
            };
            ui.label(RichText::new(summary).size(11.0).color(summary_col));

            let pause_lbl = if metrics.is_paused {
                s.btn_resume
            } else {
                s.btn_pause
            };
            if aqw_secondary_btn(ui, pause_lbl, metrics.is_paused, 21.0).clicked() {
                state.session_monitor.set_paused(!metrics.is_paused);
            }
            if aqw_secondary_btn(ui, s.btn_reset, false, 21.0).clicked() {
                state.session_monitor.reset();
            }
        });

        if !state.farm_monitor_expanded {
            return;
        }

        // Expanded details: totals + Rep/hr + capped ScrollArea drop table with Verified Badges.
        aqw_inset_box(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 4.0;
            let rep_part = if metrics.total_rep > 0 {
                if let Some(rph) = metrics.rep_per_hour {
                    format!(
                        "  |  Rep: {} ({})",
                        format_compact_int(metrics.total_rep),
                        format_rate_per_hour(rph)
                    )
                } else {
                    format!("  |  Rep: {}", format_compact_int(metrics.total_rep))
                }
            } else {
                String::new()
            };
            ui.add(
                egui::Label::new(
                    RichText::new(format!(
                        "{}: {} {}  |  Gold: {}  |  XP: {}{rep_part}  |  {}: {}",
                        s.lbl_totals,
                        metrics.kills,
                        s.lbl_kills,
                        format_compact_int(metrics.total_gold),
                        format_compact_int(metrics.total_exp),
                        s.lbl_unique_drops,
                        metrics.drops.len(),
                    ))
                    .size(11.0)
                    .color(AqwPalette::GOLD_SOFT),
                )
                .wrap(),
            );

            if metrics.drops.is_empty() {
                ui.label(
                    RichText::new(s.msg_no_drops_yet)
                        .size(10.5)
                        .color(AqwPalette::TEXT_MUTED),
                );
            } else {
                ScrollArea::vertical()
                    .id_salt("grimforge_farm_drops_scroll")
                    .max_height(110.0)
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 3.0;
                        for drop in &metrics.drops {
                            ui.horizontal_wrapped(|ui| {
                                ui.spacing_mut().item_spacing = vec2(6.0, 2.0);
                                ui.label(
                                    RichText::new(&drop.name)
                                        .size(11.0)
                                        .strong()
                                        .color(AqwPalette::TEXT_PRIMARY),
                                );
                                ui.label(
                                    RichText::new(format!("x{}", drop.total_quantity))
                                        .size(10.5)
                                        .color(AqwPalette::GOLD_TEXT),
                                );

                                if let Some(entry) =
                                    catalog.and_then(|c| c.lookup_drop_rate(&drop.name))
                                {
                                    let badge_txt = format!("{} {}", entry.rate, entry.tier);
                                    rate_pill(ui, &badge_txt, drop_rate_badge_color(entry))
                                        .on_hover_text(&entry.note);
                                }

                                let rate_str = drop
                                    .drops_per_hour
                                    .map(format_rate_per_hour)
                                    .unwrap_or_else(|| s.lbl_warming_up.to_string());
                                let emp_str = drop
                                    .empirical_rate
                                    .map(|p| format!("{:.1}%", p * 100.0))
                                    .unwrap_or_else(|| "-".to_string());
                                let cdf_str = drop
                                    .kills_until_90
                                    .map(|k| format!("{k} {}", s.lbl_kills))
                                    .unwrap_or_else(|| "-".to_string());
                                ui.label(
                                    RichText::new(format!(
                                        "{rate_str} · emp {emp_str} · 90%: {cdf_str}"
                                    ))
                                    .size(10.5)
                                    .color(AqwPalette::TEXT_SECONDARY),
                                )
                                .on_hover_text(s.tip_drop_metrics);
                            });
                        }
                    });
            }
        });
    });
}
