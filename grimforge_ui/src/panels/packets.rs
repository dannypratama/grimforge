//! Packets panel: AQW sub-tabs (`Sniffer` | `Spammer` | `Tamperer`) hosting the native
//! packet tools inline inside the GrimForge dock, plus a quick shortcut to the opt-in
//! Live Protocol Recorder (`OSS-21`).

use crate::ShellOutput;
use crate::bridge::FlashBridge;
use crate::i18n::Strings;
use crate::panels::{PacketSubTab, PanelState, host_inline_tool};
use crate::theme::{AqwPalette, aqw_secondary_button};
use egui::{Ui, vec2};

pub fn show(
    ui: &mut Ui,
    bridge: &FlashBridge,
    state: &mut PanelState,
    s: &Strings,
    output: &mut ShellOutput,
) {
    ui.columns(PacketSubTab::ALL.len(), |cols| {
        for (idx, tab) in PacketSubTab::ALL.into_iter().enumerate() {
            let w = cols[idx].available_width().max(80.0);
            if aqw_secondary_button(
                &mut cols[idx],
                tab.label(s),
                state.packet_sub_tab == tab,
                vec2(w, 25.0),
            )
            .clicked()
            {
                state.packet_sub_tab = tab;
            }
        }
    });

    ui.horizontal(|ui| {
        let rec_active = bridge.is_protocol_recorder_enabled();
        let rec_label = if rec_active {
            "Protocol Recorder (REC ON)"
        } else {
            "Open Protocol Recorder"
        };
        if aqw_secondary_button(ui, rec_label, rec_active, vec2(172.0, 21.0))
            .on_hover_text("Jump to Tools -> Loaders to record verified Shop/Quest/Forge IDs.")
            .clicked()
        {
            output.open_protocol_recorder = true;
        }
        if rec_active {
            let log = bridge.protocol_record_snapshot();
            ui.label(
                egui::RichText::new(format!(
                    "{} shops · {} quests · {} enh",
                    log.shops.len(),
                    log.quests.len(),
                    log.item_enhancements.len()
                ))
                .size(10.5)
                .color(AqwPalette::GOLD_SOFT),
            );
        }
    });

    host_inline_tool(ui, state.packet_sub_tab.tool_key(), output);
}
