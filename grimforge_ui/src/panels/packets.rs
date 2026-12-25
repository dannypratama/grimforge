//! Packets panel: AQW sub-tabs (`Sniffer` | `Spammer` | `Tamperer`) hosting the native
//! packet tools inline inside the GrimForge dock, plus a quick shortcut to the opt-in
//! Live Protocol Recorder (`OSS-21`).

use crate::ShellOutput;
use crate::bridge::FlashBridge;
use crate::i18n::Strings;
use crate::panels::{PacketSubTab, PanelState, host_inline_tool};
use crate::theme::{AqwPalette, aqw_secondary_btn, aqw_secondary_button};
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

    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(6.0, 4.0);
        let rec_active = bridge.is_protocol_recorder_enabled();
        let rec_label = if rec_active {
            s.btn_proto_rec_on
        } else {
            s.btn_proto_rec_open
        };
        if aqw_secondary_btn(ui, rec_label, rec_active, 22.0)
            .on_hover_text(s.tip_proto_rec_jump)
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
