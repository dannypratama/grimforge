//! Maid panel: AQW quick Start/Stop header + full native Maid Remake controller hosted inline.

use crate::ShellOutput;
use crate::i18n::Strings;
use crate::panels::host_inline_tool;
use crate::theme::{aqw_card, aqw_primary_button, aqw_secondary_button};
use egui::{Ui, vec2};
use grimlite_bot::Bot;
use std::sync::Arc;

pub fn show(ui: &mut Ui, bot: &Arc<Bot>, s: &Strings, output: &mut ShellOutput) {
    let running = bot.maid.is_running();
    aqw_card(ui, |ui| {
        ui.horizontal(|ui| {
            let clicked = if running {
                aqw_primary_button(ui, s.btn_stop_maid, vec2(124.0, 24.0)).clicked()
            } else {
                aqw_secondary_button(ui, s.btn_start_maid, false, vec2(124.0, 24.0)).clicked()
            };
            if clicked {
                bot.maid.toggle(Arc::clone(bot));
            }
        });
    });

    host_inline_tool(ui, "maid", output);
}
