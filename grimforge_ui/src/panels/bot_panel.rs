//! Bot panel: AQW runner status strip, Crash Recovery banner (`OSS-15`), collapsible Live Farm
//! Monitor (`OSS-12`), collapsible Quick-Load `.gbot` browser (`OSS-15`), and full native Bot
//! Manager hosted inline inside the dock.

use crate::ShellOutput;
use crate::bridge::{FlashBridge, ToastLevel};
use crate::i18n::Strings;
use crate::panels::{PanelState, host_inline_tool};
use crate::storage::BotRecoveryMetadata;
use crate::theme::{
    AqwPalette, aqw_card, aqw_checkbox, aqw_inset_box, aqw_primary_button, aqw_secondary_button,
    aqw_steel_button, aqw_text_input,
};
use egui::{Color32, ComboBox, CornerRadius, Margin, RichText, ScrollArea, Stroke, Ui, vec2};
use grimforge_core::{
    BotPackEntry, BotPackSearchFilter, BotPackStatusFilter, DropRateEntry, GameCatalog,
    collect_bot_pack_categories, format_active_duration, format_rate_per_hour,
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
    egui::Frame::new()
        .fill(Color32::from_rgba_unmultiplied(
            accent.r(),
            accent.g(),
            accent.b(),
            26,
        ))
        .stroke(Stroke::new(1.0, accent))
        .corner_radius(CornerRadius::same(3))
        .inner_margin(Margin::symmetric(5, 1))
        .show(ui, |ui| {
            ui.label(RichText::new(text).size(10.0).strong().color(accent));
        })
        .response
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

pub fn show(
    ui: &mut Ui,
    bot: &Arc<Bot>,
    catalog: Option<&Arc<GameCatalog>>,
    bridge: &FlashBridge,
    state: &mut PanelState,
    s: &Strings,
    output: &mut ShellOutput,
) {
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
                aqw_primary_button(ui, s.btn_botting, vec2(92.0, 24.0)).clicked()
            } else {
                aqw_secondary_button(ui, s.btn_start_bot, false, vec2(92.0, 24.0)).clicked()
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
                if aqw_secondary_button(ui, pause_lbl, bot_paused, vec2(74.0, 24.0)).clicked() {
                    bot.toggle_bot_pause();
                }
            }

            let aa_clicked = if aa_running {
                aqw_primary_button(ui, s.btn_auto_attack, vec2(104.0, 24.0)).clicked()
            } else {
                aqw_steel_button(ui, s.btn_auto_attack, vec2(104.0, 24.0)).clicked()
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

    show_crash_recovery_banner(ui, bot, bridge, state);
    show_live_farm_monitor_card(ui, catalog, state);
    show_smart_bot_library_card(ui, bot, catalog, bridge, state, bot_running, &loaded_name);

    host_inline_tool(ui, "bot_manager", output);
}

fn show_crash_recovery_banner(
    ui: &mut Ui,
    bot: &Arc<Bot>,
    bridge: &FlashBridge,
    state: &mut PanelState,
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
            rate_pill(ui, "RECOVERY", AqwPalette::LATENCY_YELLOW);
            ui.label(
                RichText::new(format!(
                    "Previous session did not close cleanly: {}",
                    meta.bot_name
                ))
                .size(11.0)
                .color(AqwPalette::TEXT_PRIMARY),
            );

            if aqw_primary_button(ui, "Reload for Review", vec2(128.0, 21.0))
                .on_hover_text(
                    "Loads the previous bot into Bot Manager for review only (never auto-starts).",
                )
                .clicked()
            {
                reload_recovered_bot(bot, bridge, state, &meta);
            }

            if aqw_secondary_button(ui, "Dismiss", false, vec2(64.0, 21.0)).clicked() {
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

fn show_smart_bot_library_card(
    ui: &mut Ui,
    bot: &Arc<Bot>,
    catalog: Option<&Arc<GameCatalog>>,
    bridge: &FlashBridge,
    state: &mut PanelState,
    bot_running: bool,
    loaded_name: &str,
) {
    // Poll completed background indexing without blocking the UI thread.
    if let Some(items) = state.bot_pack_scanner.poll() {
        state.bot_pack_entries = items;
    }
    if !state.quick_load_scanned {
        start_bot_pack_scan(bridge, state);
    }
    // Default expanded when idle / no bot loaded; collapsed while a bot is actively running.
    if !state.quick_load_expanded_initialized {
        state.quick_load_expanded = !bot_running && loaded_name.trim().is_empty();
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
            let toggle_lbl = if state.quick_load_expanded {
                format!("v Smart Bot Library ({count})")
            } else {
                format!("> Smart Bot Library ({count})")
            };
            if aqw_secondary_button(
                ui,
                &toggle_lbl,
                state.quick_load_expanded,
                vec2(174.0, 21.0),
            )
            .clicked()
            {
                state.quick_load_expanded = !state.quick_load_expanded;
            }
            if aqw_secondary_button(
                ui,
                if is_scanning { "Scanning..." } else { "Rescan" },
                false,
                vec2(72.0, 21.0),
            )
            .on_hover_text(
                "Re-scan community pack, local bots/, saved bots, and custom folder (depth 4, cached in bot_pack_index.json).",
            )
            .clicked()
                && !is_scanning
            {
                start_bot_pack_scan(bridge, state);
            }
            let mut auto_adapt = state.preferences.auto_adapt_bot_on_load;
            if aqw_checkbox(ui, &mut auto_adapt, "Auto-Adapt to My Account")
                .on_hover_text(
                    "Inject your best class/rotation & ServerUse boosts in memory on load (never modifies .gbot files on disk).",
                )
                .changed()
            {
                state.preferences.auto_adapt_bot_on_load = auto_adapt;
                let user = state.preferences.username.clone();
                if !user.trim().is_empty() {
                    let _ = bridge
                        .storage()
                        .save_preferences(&user, &state.preferences);
                }
            }
        });

        if !state.quick_load_expanded {
            return;
        }

        let all_entries: Vec<BotPackEntry> = state
            .bot_pack_entries
            .iter()
            .map(|i| i.entry.clone())
            .collect();
        let categories = collect_bot_pack_categories(&all_entries);

        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 3.0);
            let search_w = (ui.available_width() - 220.0).max(120.0);
            aqw_text_input(
                ui,
                &mut state.quick_load_search,
                "Search name, tag, drop, map, quest ID...",
                search_w,
            );

            let selected_cat = state
                .bot_pack_category_filter
                .as_deref()
                .unwrap_or("All Categories");
            ComboBox::from_id_salt("gf_bot_pack_cat_filter")
                .selected_text(selected_cat)
                .width(116.0)
                .show_ui(ui, |ui| {
                    if ui
                        .selectable_label(
                            state.bot_pack_category_filter.is_none(),
                            "All Categories",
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

            ComboBox::from_id_salt("gf_bot_pack_status_filter")
                .selected_text(state.bot_pack_status_filter.label())
                .width(86.0)
                .show_ui(ui, |ui| {
                    for st in BotPackStatusFilter::ALL {
                        if ui
                            .selectable_label(state.bot_pack_status_filter == st, st.label())
                            .clicked()
                        {
                            state.bot_pack_status_filter = st;
                        }
                    }
                });
        });

        let filter = BotPackSearchFilter {
            query: state.quick_load_search.clone(),
            category: state.bot_pack_category_filter.clone(),
            status: state.bot_pack_status_filter,
        };
        let matches: Vec<_> = state
            .bot_pack_entries
            .iter()
            .filter(|item| item.entry.matches_filter(&filter))
            .cloned()
            .collect();

        if matches.is_empty() {
            let msg = if is_scanning {
                "Scanning bot folders in background..."
            } else {
                "No .gbot files matched the current filter."
            };
            ui.label(RichText::new(msg).size(10.5).color(AqwPalette::TEXT_MUTED));
            return;
        }

        ScrollArea::vertical()
            .id_salt("gf_smart_bot_library_scroll")
            .max_height(210.0)
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 4.0;
                for indexed in matches {
                    let e = &indexed.entry;
                    aqw_inset_box(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing = vec2(6.0, 2.0);
                            let load_btn = ui
                                .add_enabled_ui(e.valid, |ui| {
                                    aqw_secondary_button(ui, "Load", false, vec2(46.0, 20.0))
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

                            let (status_lbl, status_col) = if !e.valid {
                                ("[ERR]", AqwPalette::DANGER_RED)
                            } else if e.warning_count > 0 {
                                ("[W]", AqwPalette::LATENCY_YELLOW)
                            } else {
                                ("[OK]", AqwPalette::ONLINE_GREEN)
                            };
                            let badge_text = if e.valid && e.warning_count > 0 {
                                format!("[W:{}]", e.warning_count)
                            } else {
                                status_lbl.to_string()
                            };
                            let badge_tip = if !e.valid {
                                "Invalid JSON/schema — bot disabled until fixed."
                            } else if e.warning_count > 0 {
                                "Validator warning count (e.g. dynamic goto label or raw packet). Bot is valid and runnable."
                            } else {
                                "Valid bot with 0 validator warnings."
                            };
                            rate_pill(ui, &badge_text, status_col).on_hover_text(badge_tip);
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
                            ui.label(
                                RichText::new(format!("Note: {note}"))
                                    .size(10.0)
                                    .color(AqwPalette::GOLD_SOFT),
                            );
                        }
                        if let Some(err) = &e.error_summary {
                            ui.label(RichText::new(err).size(10.0).color(AqwPalette::DANGER_RED));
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
) {
    let metrics = state.session_monitor.metrics(state.session_now_secs);
    let has_activity = state.session_monitor.has_activity();
    let dur_str = format_active_duration(metrics.active_secs);

    aqw_card(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 4.0;

        // Default-collapsed 1-line bar: Active | Kills/m | Gold/hr | XP/hr + controls.
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 3.0);

            let toggle_lbl = if state.farm_monitor_expanded {
                "v Farm Monitor"
            } else {
                "> Farm Monitor"
            };
            if aqw_secondary_button(
                ui,
                toggle_lbl,
                state.farm_monitor_expanded,
                vec2(104.0, 21.0),
            )
            .clicked()
            {
                state.farm_monitor_expanded = !state.farm_monitor_expanded;
            }

            let state_tag = if metrics.is_paused {
                " [PAUSED]"
            } else if metrics.is_idle_paused {
                " [IDLE]"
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
                format!("Active {dur_str}{state_tag} | Kills {kpm} | Gold {gph} | XP {xph}")
            } else if has_activity {
                format!(
                    "Active {dur_str}{state_tag} | {} kills | {}g | {}xp (warming up...)",
                    metrics.kills,
                    format_compact_int(metrics.total_gold),
                    format_compact_int(metrics.total_exp),
                )
            } else {
                "Active 0s | Waiting for kills / drops...".to_string()
            };

            let summary_col = if metrics.is_paused || metrics.is_idle_paused {
                AqwPalette::LATENCY_YELLOW
            } else if has_activity {
                AqwPalette::TEXT_PRIMARY
            } else {
                AqwPalette::TEXT_MUTED
            };
            ui.label(RichText::new(summary).size(11.0).color(summary_col));

            let pause_lbl = if metrics.is_paused { "Resume" } else { "Pause" };
            if aqw_secondary_button(ui, pause_lbl, metrics.is_paused, vec2(58.0, 21.0)).clicked() {
                state.session_monitor.set_paused(!metrics.is_paused);
            }
            if aqw_secondary_button(ui, "Reset", false, vec2(48.0, 21.0)).clicked() {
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
            ui.label(
                RichText::new(format!(
                    "Totals: {} kills  |  Gold: {}  |  XP: {}{rep_part}  |  Unique Drops: {}",
                    metrics.kills,
                    format_compact_int(metrics.total_gold),
                    format_compact_int(metrics.total_exp),
                    metrics.drops.len(),
                ))
                .size(11.0)
                .color(AqwPalette::GOLD_SOFT),
            );

            if metrics.drops.is_empty() {
                ui.label(
                    RichText::new("No item drops recorded yet in this session.")
                        .size(10.5)
                        .color(AqwPalette::TEXT_MUTED),
                );
            } else {
                ScrollArea::vertical()
                    .id_salt("grimforge_farm_drops_scroll")
                    .max_height(140.0)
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
                                    .unwrap_or_else(|| "warm-up".to_string());
                                let emp_str = drop
                                    .empirical_rate
                                    .map(|p| format!("{:.1}%", p * 100.0))
                                    .unwrap_or_else(|| "-".to_string());
                                let cdf_str = drop
                                    .kills_until_90
                                    .map(|k| format!("{k} kills"))
                                    .unwrap_or_else(|| "-".to_string());
                                ui.label(
                                    RichText::new(format!(
                                        "{rate_str} · emp {emp_str} · 90%: {cdf_str}"
                                    ))
                                    .size(10.5)
                                    .color(AqwPalette::TEXT_SECONDARY),
                                )
                                .on_hover_text(
                                    "Live rate/hr, empirical drop % (drops / kills), and estimated kills for 90% CDF chance of next drop.",
                                );
                            });
                        }
                    });
            }
        });
    });
}
