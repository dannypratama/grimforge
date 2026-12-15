//! Tools panel: 3 visual groups (Navigation, Automation & Controls, Account & Utilities),
//! GrimForge Quick Jumps, and centralized filterable/copyable Logs viewer.

use crate::ShellOutput;
use crate::i18n::Strings;
use crate::panels::{LogTab, PanelState, ToolsSubTab, host_inline_tool};
use crate::theme::{
    AqwPalette, aqw_card, aqw_inset_box, aqw_secondary_button, aqw_text_input, section_header,
};
use egui::{Color32, RichText, ScrollArea, Ui, vec2};
use grimlite_bot::Bot;
use grimlite_bot::host::FlashArg;
use std::sync::Arc;

const QUICK_JUMPS: &[(&str, &str)] = &[
    ("forge", "/join forge"),
    ("museum", "/join museum"),
    ("timeinn", "/join timeinn"),
    ("icestormarena", "/join icestormarena"),
    ("battleon", "/join battleon"),
    ("shadowbattleon", "/join shadowbattleon"),
];

pub fn show(
    ui: &mut Ui,
    bot: &Arc<Bot>,
    state: &mut PanelState,
    s: &Strings,
    output: &mut ShellOutput,
) {
    // 3 visual groups for the 9 native tools
    let groups: &[(&str, &[ToolsSubTab])] = &[
        (
            s.grp_tools_nav,
            &[ToolsSubTab::Loaders, ToolsSubTab::Travel],
        ),
        (
            s.grp_tools_auto,
            &[
                ToolsSubTab::SmartCombat,
                ToolsSubTab::Plugins,
                ToolsSubTab::Hotkeys,
                ToolsSubTab::FloatingKeys,
            ],
        ),
        (
            s.grp_tools_acct,
            &[
                ToolsSubTab::Accounts,
                ToolsSubTab::Cosmetics,
                ToolsSubTab::Logs,
            ],
        ),
    ];

    aqw_card(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 4.0;
        for (group_title, tabs) in groups {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(4.0, 3.0);
                ui.label(
                    RichText::new(format!("{group_title}:"))
                        .size(10.5)
                        .strong()
                        .color(AqwPalette::GOLD_TEXT),
                );
                for &tab in *tabs {
                    let label = tab.label(s);
                    let width = ((label.len() as f32) * 6.5 + 18.0).clamp(58.0, 122.0);
                    if aqw_secondary_button(
                        ui,
                        label,
                        state.tools_sub_tab == tab,
                        vec2(width, 22.0),
                    )
                    .clicked()
                    {
                        state.tools_sub_tab = tab;
                    }
                }
            });
        }

        // GrimForge Quick Jumps strip
        ui.add_space(2.0);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(4.0, 3.0);
            ui.label(
                RichText::new(format!("{}:", s.sec_quick_jumps))
                    .size(10.0)
                    .strong()
                    .color(AqwPalette::GOLD_SOFT),
            );
            for &(map, label) in QUICK_JUMPS {
                let w = ((label.len() as f32) * 6.0 + 14.0).clamp(74.0, 128.0);
                if aqw_secondary_button(ui, label, false, vec2(w, 20.0)).clicked() {
                    bot.spawn_flash_action(
                        "joinMap",
                        vec![
                            FlashArg::from(map),
                            FlashArg::from("Enter"),
                            FlashArg::from("Spawn"),
                        ],
                    );
                }
            }
        });
    });

    if state.tools_sub_tab == ToolsSubTab::Logs {
        show_centralized_logs(ui, bot, state, s);
    } else {
        host_inline_tool(ui, state.tools_sub_tab.tool_key(), output);
    }
}

fn show_centralized_logs(ui: &mut Ui, bot: &Arc<Bot>, state: &mut PanelState, s: &Strings) {
    section_header(ui, s.sec_live_logs);
    aqw_card(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 5.0;
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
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

            let raw_lines = match state.log_tab {
                LogTab::Debug => bot.logs.debug_lines(),
                LogTab::Script => bot.logs.script_lines(),
                LogTab::Chat => bot.logs.chat_lines(),
            };
            let q = state.logs_filter.trim().to_ascii_lowercase();
            let filtered: Vec<String> = raw_lines
                .into_iter()
                .filter(|line| q.is_empty() || line.to_ascii_lowercase().contains(&q))
                .collect();

            if aqw_secondary_button(ui, s.btn_copy_logs, false, vec2(84.0, 22.0)).clicked() {
                ui.ctx().copy_text(filtered.join("\n"));
            }
            if aqw_secondary_button(ui, s.btn_clear, false, vec2(66.0, 22.0)).clicked() {
                match state.log_tab {
                    LogTab::Debug => bot.logs.clear_debug(),
                    LogTab::Script => bot.logs.clear_script(),
                    LogTab::Chat => bot.logs.clear_chat(),
                }
            }
        });

        aqw_text_input(
            ui,
            &mut state.logs_filter,
            s.ph_filter_logs,
            ui.available_width(),
        );

        let lines = match state.log_tab {
            LogTab::Debug => bot.logs.debug_lines(),
            LogTab::Script => bot.logs.script_lines(),
            LogTab::Chat => bot.logs.chat_lines(),
        };
        let q = state.logs_filter.trim().to_ascii_lowercase();
        let filtered: Vec<String> = lines
            .into_iter()
            .filter(|line| q.is_empty() || line.to_ascii_lowercase().contains(&q))
            .collect();

        aqw_inset_box(ui, |ui| {
            ScrollArea::vertical()
                .id_salt(("grimforge_tools_logs_scroll", state.log_tab))
                .max_height(320.0)
                .stick_to_bottom(true)
                .show(ui, |ui| {
                    if filtered.is_empty() {
                        ui.label(
                            RichText::new("No log entries yet.")
                                .size(11.5)
                                .color(Color32::GRAY),
                        );
                    } else {
                        for line in &filtered {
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
