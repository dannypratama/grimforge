//! Packets panel: AQW sub-tabs (`Sniffer` | `Spammer` | `Tamperer`) hosting the native
//! packet tools inline inside the GrimForge dock.

use crate::ShellOutput;
use crate::i18n::Strings;
use crate::panels::{PacketSubTab, PanelState, host_inline_tool};
use crate::theme::aqw_secondary_button;
use egui::{Ui, vec2};

pub fn show(ui: &mut Ui, state: &mut PanelState, s: &Strings, output: &mut ShellOutput) {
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

    host_inline_tool(ui, state.packet_sub_tab.tool_key(), output);
}
