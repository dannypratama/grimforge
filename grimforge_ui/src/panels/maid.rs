//! Maid panel: AQW quick Start/Stop header + full native Maid Remake controller hosted inline.

use crate::ShellOutput;
use crate::i18n::Strings;
use crate::panels::host_inline_tool;
use crate::theme::{aqw_card, aqw_primary_btn, aqw_secondary_btn};
use egui::Ui;
use grimlite_bot::Bot;
use std::sync::Arc;

pub fn show(ui: &mut Ui, bot: &Arc<Bot>, s: &Strings, output: &mut ShellOutput) {
    let running = bot.maid.is_running();
    aqw_card(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            let clicked = if running {
                aqw_primary_btn(ui, s.btn_stop_maid, 24.0).clicked()
            } else {
                aqw_secondary_btn(ui, s.btn_start_maid, false, 24.0).clicked()
            };
            if clicked {
                bot.maid.toggle(Arc::clone(bot));
            }
        });
    });

    host_inline_tool(ui, "maid", output);
}
