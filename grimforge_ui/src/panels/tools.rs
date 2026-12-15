//! Tools panel: AQW sub-tabs (`Loaders`, `Fast Travel`, `Lua Plugins`, `Hotkeys`,
//! `Floating Keys`, `Cosmetics`, `Smart Combat`, `Logs`, `Accounts`) hosting every tool
//! natively inline inside the GrimForge dock.

use crate::ShellOutput;
use crate::i18n::Strings;
use crate::panels::{PanelState, ToolsSubTab, host_inline_tool};
use crate::theme::aqw_secondary_button;
use egui::{Ui, vec2};

pub fn show(ui: &mut Ui, state: &mut PanelState, s: &Strings, output: &mut ShellOutput) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
        for tab in ToolsSubTab::ALL {
            let label = tab.label(s);
            let width = ((label.len() as f32) * 6.8 + 20.0).clamp(64.0, 128.0);
            if aqw_secondary_button(ui, label, state.tools_sub_tab == tab, vec2(width, 24.0))
                .clicked()
            {
                state.tools_sub_tab = tab;
            }
        }
    });

    host_inline_tool(ui, state.tools_sub_tab.tool_key(), output);
}
