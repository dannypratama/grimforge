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

struct QuickJumpEntry {
    map: &'static str,
    label: &'static str,
    note: &'static str,
}

struct QuickJumpCategory {
    name: &'static str,
    entries: &'static [QuickJumpEntry],
}

const QUICK_JUMP_CATEGORIES: &[QuickJumpCategory] = &[
    QuickJumpCategory {
        name: "Hub & AFK",
        entries: &[
            QuickJumpEntry {
                map: "yulgar",
                label: "Yulgar's Inn",
                note: "Social hangout, AFK hub, hair & suggestion shops",
            },
            QuickJumpEntry {
                map: "battleon",
                label: "Battleon",
                note: "Main town square & event portals",
            },
            QuickJumpEntry {
                map: "battleontown",
                label: "Battleon Town",
                note: "Armor, weapon, helm & classic shops",
            },
            QuickJumpEntry {
                map: "whitemap",
                label: "White Map",
                note: "Clean blank studio for set screenshots",
            },
            QuickJumpEntry {
                map: "afkquest",
                label: "AFK Quest",
                note: "Stand AFK quest room",
            },
            QuickJumpEntry {
                map: "buyhouse",
                label: "House Shop",
                note: "Houses & furniture (Centaur 21)",
            },
            QuickJumpEntry {
                map: "museum",
                label: "Museum",
                note: "Valencia, Blade of Awe & Crossroads",
            },
        ],
    },
    QuickJumpCategory {
        name: "Farming",
        entries: &[
            QuickJumpEntry {
                map: "icestormarena",
                label: "Ice Storm Arena",
                note: "Top Lv 75+ XP & Class Points farm",
            },
            QuickJumpEntry {
                map: "icestormunder",
                label: "Ice Storm Under",
                note: "High-density Frost Spirit XP farm",
            },
            QuickJumpEntry {
                map: "shadowbattleon",
                label: "Shadow Battleon",
                note: "Fast XP & medal turn-ins",
            },
            QuickJumpEntry {
                map: "sevencircleswar",
                label: "Seven Circles War",
                note: "Top Gold, XP & Wrath medal farm",
            },
            QuickJumpEntry {
                map: "firewar",
                label: "Fire War",
                note: "Fast Gold & medal turn-ins",
            },
            QuickJumpEntry {
                map: "battlegrounde",
                label: "Battleground E",
                note: "Lv 61-75 Honor Hall Gold & XP",
            },
            QuickJumpEntry {
                map: "shadowblast",
                label: "Shadowblast",
                note: "Nulgath reagents & Nation quests",
            },
            QuickJumpEntry {
                map: "timespace",
                label: "Time Space",
                note: "Quick Class Points leveling",
            },
        ],
    },
    QuickJumpCategory {
        name: "Forge & Prep",
        entries: &[
            QuickJumpEntry {
                map: "forge",
                label: "Forge",
                note: "Weapon, Helm & Cape Forge enhancements",
            },
            QuickJumpEntry {
                map: "museum",
                label: "Awe (Museum)",
                note: "Blade of Awe & Awe enhancements",
            },
            QuickJumpEntry {
                map: "spellcraft",
                label: "Spellcraft",
                note: "Craft Scroll of Enrage for Ultra taunts",
            },
            QuickJumpEntry {
                map: "alchemyacademy",
                label: "Alchemy",
                note: "Craft Fate/Sage Tonics & Battle Elixirs",
            },
            QuickJumpEntry {
                map: "curio",
                label: "Curio Shop",
                note: "Badge turn-ins & specialty shops",
            },
            QuickJumpEntry {
                map: "greyguard",
                label: "Friendships",
                note: "Daily NPC gifting for free Boosts & reagents",
            },
        ],
    },
    QuickJumpCategory {
        name: "Shops & Hair",
        entries: &[
            QuickJumpEntry {
                map: "yulgar",
                label: "Hair Shop (Yulgar)",
                note: "Classic hairstyles & color styling",
            },
            QuickJumpEntry {
                map: "battleontown",
                label: "Town Shops",
                note: "Barber, armor & starter cosmetic shops",
            },
            QuickJumpEntry {
                map: "ariapet",
                label: "Aria's Pet Shop",
                note: "Pets & Pet Tamer reputation",
            },
            QuickJumpEntry {
                map: "nostalgiaquest",
                label: "NostalgiaQuest",
                note: "8 Years Played Dual Wield weapon shop",
            },
            QuickJumpEntry {
                map: "underworld",
                label: "Underworld",
                note: "Dage the Evil & Undead Legion shops",
            },
            QuickJumpEntry {
                map: "tercessuinotlim",
                label: "Tercessuinotlim",
                note: "Nulgath & Swindle reagent shops",
            },
            QuickJumpEntry {
                map: "shadowfall",
                label: "Shadowfall",
                note: "Gravelyn & Evil faction hub",
            },
            QuickJumpEntry {
                map: "swordhaven",
                label: "Swordhaven",
                note: "King Alteon & Good faction hub",
            },
        ],
    },
    QuickJumpCategory {
        name: "Ultra Bosses",
        entries: &[
            QuickJumpEntry {
                map: "timeinn",
                label: "Time Inn",
                note: "Exalted Apotheosis (+51%) daily hub",
            },
            QuickJumpEntry {
                map: "ultraezrajal",
                label: "Ultra Ezrajal",
                note: "Daily Time Inn boss",
            },
            QuickJumpEntry {
                map: "ultrawarden",
                label: "Ultra Warden",
                note: "Daily Time Inn boss",
            },
            QuickJumpEntry {
                map: "ultraengineer",
                label: "Ultra Engineer",
                note: "Daily Time Inn boss",
            },
            QuickJumpEntry {
                map: "ultratyndarius",
                label: "Ultra Tyndarius",
                note: "Daily Avatar Tyndarius insignia",
            },
            QuickJumpEntry {
                map: "championdrakath",
                label: "Champ Drakath",
                note: "Weekly Chaos Avenger insignia",
            },
            QuickJumpEntry {
                map: "ultranulgath",
                label: "Ultra Nulgath",
                note: "Weekly Nulgath insignia",
            },
            QuickJumpEntry {
                map: "ultradage",
                label: "Ultra Dage",
                note: "Weekly Dage insignia & Legion boost",
            },
            QuickJumpEntry {
                map: "ultradarkon",
                label: "Ultra Darkon",
                note: "Weekly Arcana's Concerto insignia",
            },
            QuickJumpEntry {
                map: "ultraspeaker",
                label: "Ultra Speaker",
                note: "Weekly Malgor Radiant Goddess insignia",
            },
            QuickJumpEntry {
                map: "templedelve",
                label: "Temple Shrine",
                note: "Daily Eclipse & Radiant Goddess dungeon",
            },
        ],
    },
    QuickJumpCategory {
        name: "Story & Rep",
        entries: &[
            QuickJumpEntry {
                map: "arcangrove",
                label: "Arcangrove",
                note: "Arcangrove Rep (Shaman / StoneCrusher)",
            },
            QuickJumpEntry {
                map: "doomwood",
                label: "DoomWood",
                note: "Good & DoomWood Rep (BLoD / Necro)",
            },
            QuickJumpEntry {
                map: "mythsong",
                label: "Mythsong",
                note: "Mythsong Rep (StoneCrusher prereq)",
            },
            QuickJumpEntry {
                map: "brightoak",
                label: "Brightoak",
                note: "Brightoak Rep (StoneCrusher prereq)",
            },
            QuickJumpEntry {
                map: "celestialarenad",
                label: "Celestial Arena",
                note: "Solo Aranx for Burning Blade of Abezeth (+30%)",
            },
            QuickJumpEntry {
                map: "battleoff",
                label: "Battleoff",
                note: "Lord of Order 10 daily quests",
            },
            QuickJumpEntry {
                map: "sandsea",
                label: "Sandsea",
                note: "Sandsea Story & Master Ranger Rep",
            },
            QuickJumpEntry {
                map: "yokai",
                label: "Yokai Isle",
                note: "Yokai Rep (Yami no Ronin)",
            },
            QuickJumpEntry {
                map: "darkoviaforest",
                label: "Darkovia",
                note: "Darkovia Story & Lycan / Vampire Rep",
            },
        ],
    },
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

        // Compact categorized Quick Jumps
        ui.add_space(3.0);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(4.0, 3.0);
            let toggle_txt = if state.quick_jumps_expanded {
                format!("v {}", s.sec_quick_jumps)
            } else {
                format!("> {}", s.sec_quick_jumps)
            };
            let toggle_w = ((toggle_txt.len() as f32) * 6.4 + 14.0).clamp(92.0, 134.0);
            if aqw_secondary_button(
                ui,
                &toggle_txt,
                state.quick_jumps_expanded,
                vec2(toggle_w, 20.0),
            )
            .clicked()
            {
                state.quick_jumps_expanded = !state.quick_jumps_expanded;
            }

            if state.quick_jumps_expanded {
                let active_idx = state
                    .quick_jump_category
                    .min(QUICK_JUMP_CATEGORIES.len().saturating_sub(1));
                for (idx, cat) in QUICK_JUMP_CATEGORIES.iter().enumerate() {
                    let w = ((cat.name.len() as f32) * 6.0 + 14.0).clamp(56.0, 96.0);
                    if aqw_secondary_button(ui, cat.name, active_idx == idx, vec2(w, 20.0))
                        .clicked()
                    {
                        state.quick_jump_category = idx;
                    }
                }
            }
        });

        if state.quick_jumps_expanded {
            let active_idx = state
                .quick_jump_category
                .min(QUICK_JUMP_CATEGORIES.len().saturating_sub(1));
            let cat = &QUICK_JUMP_CATEGORIES[active_idx];
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(4.0, 3.0);
                for entry in cat.entries {
                    let w = ((entry.label.len() as f32) * 5.9 + 14.0).clamp(64.0, 124.0);
                    if aqw_secondary_button(ui, entry.label, false, vec2(w, 20.0))
                        .on_hover_text(format!("/join {} - {}", entry.map, entry.note))
                        .clicked()
                    {
                        bot.spawn_flash_action(
                            "joinMap",
                            vec![
                                FlashArg::from(entry.map),
                                FlashArg::from("Enter"),
                                FlashArg::from("Spawn"),
                            ],
                        );
                    }
                }
            });
        }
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
