//! Bot panel: AQW runner status strip, collapsible Live Farm Monitor (`OSS-12`),
//! and full native Bot Manager hosted inline inside the dock.

use crate::ShellOutput;
use crate::i18n::Strings;
use crate::panels::{PanelState, host_inline_tool};
use crate::theme::{
    AqwPalette, aqw_card, aqw_inset_box, aqw_primary_button, aqw_secondary_button, aqw_steel_button,
};
use egui::{Color32, CornerRadius, Margin, RichText, ScrollArea, Stroke, Ui, vec2};
use grimforge_core::{DropRateEntry, GameCatalog, format_active_duration, format_rate_per_hour};
use grimlite_bot::Bot;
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

pub fn show(
    ui: &mut Ui,
    bot: &Arc<Bot>,
    catalog: Option<&Arc<GameCatalog>>,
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
                loaded_name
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

    show_live_farm_monitor_card(ui, catalog, state);

    host_inline_tool(ui, "bot_manager", output);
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
                                    .map(|k| format!("{k}k"))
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
