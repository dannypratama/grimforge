//! Options panel: AQW Quick Options (searchable toggles, sliders, live logs, About)
//! and full native All Options hosted inline inside the GrimForge dock.

use crate::ShellOutput;
use crate::bridge::FlashBridge;
use crate::i18n::Strings;
use crate::panels::{LogTab, OptionsSubTab, PanelState, host_inline_tool};
use crate::theme::{
    AqwPalette, aqw_card, aqw_checkbox, aqw_inset_box, aqw_primary_button, aqw_secondary_button,
    aqw_text_input, section_header,
};
use egui::{RichText, ScrollArea, Slider, Ui, vec2};
use grimforge_core::GameCatalog;
use grimlite_bot::Bot;
use std::sync::Arc;

#[allow(clippy::too_many_arguments)]
pub fn show(
    ui: &mut Ui,
    bot: &Arc<Bot>,
    catalog: Option<&Arc<GameCatalog>>,
    bridge: &FlashBridge,
    state: &mut PanelState,
    s: &Strings,
    output: &mut ShellOutput,
) {
    ui.columns(2, |cols| {
        let w = cols[0].available_width().max(80.0);
        if aqw_secondary_button(
            &mut cols[0],
            s.tab_opt_quick,
            state.options_sub_tab == OptionsSubTab::Quick,
            vec2(w, 25.0),
        )
        .clicked()
        {
            state.options_sub_tab = OptionsSubTab::Quick;
        }
        let w = cols[1].available_width().max(80.0);
        if aqw_secondary_button(
            &mut cols[1],
            s.tab_opt_all,
            state.options_sub_tab == OptionsSubTab::All,
            vec2(w, 25.0),
        )
        .clicked()
        {
            state.options_sub_tab = OptionsSubTab::All;
        }
    });

    if state.options_sub_tab == OptionsSubTab::All {
        host_inline_tool(ui, "game_options", output);
        return;
    }

    let mut opts = bot.options.get();
    let mut changed = false;

    aqw_text_input(
        ui,
        &mut state.options_search,
        s.ph_search_options,
        ui.available_width(),
    );
    let q = state.options_search.trim().to_ascii_lowercase();
    let matches_query = |label: &str| q.is_empty() || label.to_ascii_lowercase().contains(&q);

    section_header(ui, s.sec_gameplay);
    aqw_card(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 5.0;
        if matches_query(s.opt_infinite_range) {
            changed |= aqw_checkbox(ui, &mut opts.infinite_range, s.opt_infinite_range).changed();
        }
        if matches_query(s.opt_provoke_monsters) {
            changed |=
                aqw_checkbox(ui, &mut opts.provoke_monsters, s.opt_provoke_monsters).changed();
        }
        if matches_query(s.opt_enemy_magnet) {
            changed |= aqw_checkbox(ui, &mut opts.enemy_magnet, s.opt_enemy_magnet).changed();
        }
        if matches_query(s.opt_lag_killer) {
            changed |= aqw_checkbox(ui, &mut opts.lag_killer, s.opt_lag_killer).changed();
        }
        if matches_query(s.opt_skip_cutscenes) {
            changed |= aqw_checkbox(ui, &mut opts.skip_cutscenes, s.opt_skip_cutscenes).changed();
        }
        if matches_query(s.opt_hide_players) {
            changed |= aqw_checkbox(ui, &mut opts.hide_players, s.opt_hide_players).changed();
        }
        if matches_query(s.opt_anti_counter) {
            changed |= aqw_checkbox(ui, &mut opts.anti_counter, s.opt_anti_counter).changed();
        }
        if matches_query(s.opt_disable_fx) {
            changed |= aqw_checkbox(ui, &mut opts.disable_animations, s.opt_disable_fx).changed();
        }
        if matches_query(s.opt_auto_close_bank)
            && aqw_checkbox(
                ui,
                &mut state.preferences.loadout_policy.auto_close_bank_after_sync,
                s.opt_auto_close_bank,
            )
            .changed()
            && let Some(cat) = catalog
        {
            bridge.recompute_with_preferences(cat, &state.preferences);
        }
    });

    section_header(ui, s.sec_speed_render);
    aqw_card(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 6.0;
        if matches_query(s.lbl_walk_speed) {
            ui.horizontal(|ui| {
                changed |=
                    aqw_checkbox(ui, &mut opts.walk_speed_enabled, s.lbl_walk_speed).changed();
                if ui.add(Slider::new(&mut opts.walk_speed, 8..=50)).changed() {
                    opts.walk_speed_enabled = true;
                    changed = true;
                }
            });
        }
        if matches_query(s.lbl_stage_fps) {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(s.lbl_stage_fps)
                        .size(12.0)
                        .color(AqwPalette::TEXT_PRIMARY),
                );
                if ui.add(Slider::new(&mut opts.fps, 10..=60)).changed() {
                    changed = true;
                }
            });
        }
        if matches_query(s.opt_low_resource) {
            let mut low_res = bot.options.is_low_resource_mode();
            if aqw_checkbox(ui, &mut low_res, s.opt_low_resource).changed() {
                bot.options.set_low_resource_mode(low_res);
            }
        }

        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            if aqw_primary_button(ui, s.btn_set_spawn_point, vec2(126.0, 24.0)).clicked() {
                bot.spawn_flash_action("setSpawnPoint", vec![]);
            }
            if aqw_secondary_button(ui, s.btn_about, false, vec2(124.0, 24.0)).clicked() {
                output.open_about = true;
            }
        });
    });

    if changed {
        bot.apply_live_options(opts);
    }

    section_header(ui, s.sec_live_logs);
    aqw_card(ui, |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            for (tab, label) in [
                (LogTab::Debug, s.tab_log_debug),
                (LogTab::Script, s.tab_log_script),
                (LogTab::Chat, s.tab_log_chat),
            ] {
                if aqw_secondary_button(ui, label, state.log_tab == tab, vec2(74.0, 22.0)).clicked()
                {
                    state.log_tab = tab;
                }
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if aqw_secondary_button(ui, s.btn_clear, false, vec2(68.0, 22.0)).clicked() {
                    match state.log_tab {
                        LogTab::Debug => bot.logs.clear_debug(),
                        LogTab::Script => bot.logs.clear_script(),
                        LogTab::Chat => bot.logs.clear_chat(),
                    }
                }
            });
        });

        ui.add_space(4.0);
        let lines = match state.log_tab {
            LogTab::Debug => bot.logs.debug_lines(),
            LogTab::Script => bot.logs.script_lines(),
            LogTab::Chat => bot.logs.chat_lines(),
        };
        aqw_inset_box(ui, |ui| {
            ScrollArea::vertical()
                .id_salt(("grimforge_live_logs", state.log_tab))
                .max_height(150.0)
                .stick_to_bottom(true)
                .show(ui, |ui| {
                    if lines.is_empty() {
                        ui.label(
                            RichText::new("No log entries yet.")
                                .size(11.5)
                                .color(AqwPalette::TEXT_MUTED),
                        );
                    } else {
                        for line in lines.iter().rev().take(80).rev() {
                            ui.label(
                                RichText::new(line)
                                    .monospace()
                                    .size(11.0)
                                    .color(AqwPalette::TEXT_SECONDARY),
                            );
                        }
                    }
                });
        });
    });
}
