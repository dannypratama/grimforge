//! Bot panel: AQW runner status strip + full native Bot Manager hosted inline inside the dock.

use crate::ShellOutput;
use crate::i18n::Strings;
use crate::panels::host_inline_tool;
use crate::theme::{
    AqwPalette, aqw_card, aqw_primary_button, aqw_secondary_button, aqw_steel_button,
};
use egui::{Color32, RichText, Ui, vec2};
use grimlite_bot::Bot;
use std::sync::Arc;

pub fn show(ui: &mut Ui, bot: &Arc<Bot>, s: &Strings, output: &mut ShellOutput) {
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

    host_inline_tool(ui, "bot_manager", output);
}
