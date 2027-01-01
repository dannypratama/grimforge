//! Tools panel: 3 visual groups (Navigation, Automation & Controls, Account & Utilities),
//! Precision Fast Travel (`OSS-14`), opt-in Live Protocol Recorder (`OSS-21`), and
//! centralized filterable/copyable Logs viewer.

use crate::ShellOutput;
use crate::actions;
use crate::bridge::{FlashBridge, ToastLevel};
use crate::i18n::Strings;
use crate::panels::{LogTab, PanelState, ToolsSubTab, host_inline_tool};
use crate::theme::{
    AqwPalette, StatusIcon, aqw_card, aqw_checkbox, aqw_collapsible_toggle, aqw_dropdown,
    aqw_inset_box, aqw_map_jump_btn, aqw_pill, aqw_secondary_btn, aqw_status_badge, aqw_text_input,
    draw_chevron, section_header,
};
use chrono::Utc;
use egui::{
    Color32, Context, CornerRadius, Label, Pos2, RichText, ScrollArea, Sense, Stroke, StrokeKind,
    Ui, vec2,
};
use grimforge_core::{
    GameCatalog, LookupKind, LookupKindFilter, LookupVerification, build_unified_lookup,
    embedded_lookup_index, filter_lookup_entries,
};
use grimlite_bot::Bot;
use grimlite_bot::host::FlashArg;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

struct QuickJumpEntry {
    map: &'static str,
    cell: &'static str,
    pad: &'static str,
    label: &'static str,
    note: &'static str,
}

impl QuickJumpEntry {
    const fn enter(map: &'static str, label: &'static str, note: &'static str) -> Self {
        Self {
            map,
            cell: "Enter",
            pad: "Spawn",
            label,
            note,
        }
    }

    const fn cell(
        map: &'static str,
        cell: &'static str,
        pad: &'static str,
        label: &'static str,
        note: &'static str,
    ) -> Self {
        Self {
            map,
            cell,
            pad,
            label,
            note,
        }
    }
}

struct QuickJumpCategory {
    name: &'static str,
    entries: &'static [QuickJumpEntry],
}

const QUICK_JUMP_CATEGORIES: &[QuickJumpCategory] = &[
    QuickJumpCategory {
        name: "Precision",
        entries: &[
            QuickJumpEntry::cell(
                "tercessuinotlim",
                "m12",
                "Top",
                "Nulgath",
                "Tercessuinotlim Nulgath room (m12 / Top)",
            ),
            QuickJumpEntry::cell(
                "tercessuinotlim",
                "m4",
                "Top",
                "Makais",
                "Tercessuinotlim Dark Makai farm (m4 / Top)",
            ),
            QuickJumpEntry::cell(
                "tercessuinotlim",
                "Twins",
                "Left",
                "Twins",
                "Tercessuinotlim Oblivion Twins (Twins / Left)",
            ),
            QuickJumpEntry::cell(
                "tercessuinotlim",
                "Taro",
                "Left",
                "Taro",
                "Tercessuinotlim Taro Blademaster (Taro / Left)",
            ),
            QuickJumpEntry::cell(
                "tercessuinotlim",
                "Swindle",
                "Left",
                "Swindle",
                "Tercessuinotlim Swindle Bilk (Swindle / Left)",
            ),
            QuickJumpEntry::cell(
                "tercessuinotlim",
                "Boss2",
                "Right",
                "Terc Boss2",
                "Tercessuinotlim Boss2 (Boss2 / Right)",
            ),
            QuickJumpEntry::cell(
                "icestormunder",
                "r2",
                "Top",
                "IceStorm r2",
                "Ice Storm Under Lv 75+ XP/CP room (r2 / Top)",
            ),
            QuickJumpEntry::cell(
                "timeinn",
                "r3",
                "Bottom",
                "TimeInn r3",
                "Time Inn Ultra Trio portal room (r3 / Bottom)",
            ),
            QuickJumpEntry::cell(
                "escherion",
                "Boss",
                "Left",
                "Escherion Boss",
                "Escherion Relic of Chaos boss room (Boss / Left)",
            ),
            QuickJumpEntry::cell(
                "underworld",
                "s1",
                "Left",
                "Underworld s1",
                "Underworld Dage / Legion room (s1 / Left)",
            ),
            QuickJumpEntry::cell(
                "doomvault",
                "r5",
                "Left",
                "DoomVault r5",
                "DoomVault Grimskull room (r5 / Left)",
            ),
            QuickJumpEntry::cell(
                "doomvaultb",
                "r26",
                "Left",
                "DoomVaultB r26",
                "DoomVaultB Raxgore boss room (r26 / Left)",
            ),
        ],
    },
    QuickJumpCategory {
        name: "Hub & AFK",
        entries: &[
            QuickJumpEntry::enter(
                "yulgar",
                "Yulgar's Inn",
                "Social hangout, AFK hub & hair shops",
            ),
            QuickJumpEntry::enter("battleon", "Battleon", "Main town square & event portals"),
            QuickJumpEntry::enter(
                "battleontown",
                "Battleon Town",
                "Armor, weapon & classic shops",
            ),
            QuickJumpEntry::enter(
                "whitemap",
                "White Map",
                "Clean blank studio for screenshots",
            ),
            QuickJumpEntry::enter("afkquest", "AFK Quest", "Stand AFK quest room"),
            QuickJumpEntry::enter("buyhouse", "House Shop", "Houses & furniture (Centaur 21)"),
            QuickJumpEntry::enter("museum", "Museum", "Valencia, Blade of Awe & Crossroads"),
        ],
    },
    QuickJumpCategory {
        name: "Farming",
        entries: &[
            QuickJumpEntry::cell(
                "icestormunder",
                "r2",
                "Top",
                "Ice Storm Under",
                "Top Lv 75+ XP & Class Points farm (r2 / Top)",
            ),
            QuickJumpEntry::enter(
                "icestormarena",
                "Ice Storm Arena",
                "Lv 1-74 Frostspawn XP & CP farm",
            ),
            QuickJumpEntry::enter(
                "shadowbattleon",
                "Shadow Battleon",
                "Fast XP & medal turn-ins",
            ),
            QuickJumpEntry::enter(
                "sevencircleswar",
                "Seven Circles War",
                "Gold, XP & Wrath medals",
            ),
            QuickJumpEntry::enter("firewar", "Fire War", "Fast Gold & medal turn-ins"),
            QuickJumpEntry::enter(
                "battlegrounde",
                "Battleground E",
                "Lv 61-75 Honor Hall Gold/XP",
            ),
            QuickJumpEntry::enter(
                "shadowblast",
                "Shadowblast",
                "Nulgath reagents & Nation quests",
            ),
            QuickJumpEntry::enter("timespace", "Time Space", "Quick Class Points leveling"),
        ],
    },
    QuickJumpCategory {
        name: "Forge & Prep",
        entries: &[
            QuickJumpEntry::enter("forge", "Forge", "Weapon, Helm & Cape Forge enhancements"),
            QuickJumpEntry::enter("museum", "Awe (Museum)", "Blade of Awe & Awe enhancements"),
            QuickJumpEntry::enter(
                "spellcraft",
                "Spellcraft",
                "Craft Scroll of Enrage for Ultras",
            ),
            QuickJumpEntry::enter(
                "alchemyacademy",
                "Alchemy",
                "Fate/Sage Tonics & Battle Elixirs",
            ),
            QuickJumpEntry::enter("curio", "Curio Shop", "Badge turn-ins & specialty shops"),
            QuickJumpEntry::enter(
                "greyguard",
                "Friendships",
                "Daily NPC gifting for free Boosts",
            ),
        ],
    },
    QuickJumpCategory {
        name: "Shops & Hair",
        entries: &[
            QuickJumpEntry::enter(
                "yulgar",
                "Hair Shop (Yulgar)",
                "Classic hairstyles & styling",
            ),
            QuickJumpEntry::enter("battleontown", "Town Shops", "Barber & starter shops"),
            QuickJumpEntry::enter("ariapet", "Aria's Pet Shop", "Pets & Pet Tamer rep"),
            QuickJumpEntry::enter(
                "nostalgiaquest",
                "NostalgiaQuest",
                "8 Years Dual Wield shop",
            ),
            QuickJumpEntry::cell(
                "underworld",
                "s1",
                "Left",
                "Underworld",
                "Dage & Legion shops",
            ),
            QuickJumpEntry::enter(
                "tercessuinotlim",
                "Tercessuinotlim",
                "Nulgath & Swindle shops",
            ),
            QuickJumpEntry::enter("shadowfall", "Shadowfall", "Gravelyn & Evil faction hub"),
            QuickJumpEntry::enter("swordhaven", "Swordhaven", "King Alteon & Good faction hub"),
        ],
    },
    QuickJumpCategory {
        name: "Ultra Bosses",
        entries: &[
            QuickJumpEntry::cell(
                "timeinn",
                "r3",
                "Bottom",
                "Time Inn",
                "Exalted Apotheosis hub",
            ),
            QuickJumpEntry::enter("ultraezrajal", "Ultra Ezrajal", "Daily Time Inn boss"),
            QuickJumpEntry::enter("ultrawarden", "Ultra Warden", "Daily Time Inn boss"),
            QuickJumpEntry::enter("ultraengineer", "Ultra Engineer", "Daily Time Inn boss"),
            QuickJumpEntry::enter(
                "ultratyndarius",
                "Ultra Tyndarius",
                "Daily Tyndarius insignia",
            ),
            QuickJumpEntry::enter(
                "championdrakath",
                "Champ Drakath",
                "Weekly Drakath insignia",
            ),
            QuickJumpEntry::enter("ultranulgath", "Ultra Nulgath", "Weekly Nulgath insignia"),
            QuickJumpEntry::enter("ultradage", "Ultra Dage", "Weekly Dage insignia"),
            QuickJumpEntry::enter("ultradarkon", "Ultra Darkon", "Weekly Darkon insignia"),
            QuickJumpEntry::enter(
                "ultraspeaker",
                "Ultra Speaker",
                "Weekly Malgor RGoW insignia",
            ),
            QuickJumpEntry::enter("ultragramiel", "Ultra Gramiel", "Weekly Gramiel insignia"),
            QuickJumpEntry::enter("grimchallenge", "GrimChallenge", "Weekly endgame challenge"),
            QuickJumpEntry::enter("templeshrine", "Temple Shrine", "Daily Eclipse Ascension"),
        ],
    },
    QuickJumpCategory {
        name: "Story & Rep",
        entries: &[
            QuickJumpEntry::enter("arcangrove", "Arcangrove", "Arcangrove Rep (Shaman/SC)"),
            QuickJumpEntry::enter("doomwood", "DoomWood", "Good & DoomWood Rep (BLoD/Necro)"),
            QuickJumpEntry::enter("mythsong", "Mythsong", "Mythsong Rep (StoneCrusher prereq)"),
            QuickJumpEntry::enter(
                "brightoak",
                "Brightoak",
                "Brightoak Rep (StoneCrusher prereq)",
            ),
            QuickJumpEntry::enter(
                "celestialarenad",
                "Celestial Arena",
                "Solo Aranx for BBoA +30%",
            ),
            QuickJumpEntry::enter("battleoff", "Battleoff", "Lord of Order 10 daily quests"),
            QuickJumpEntry::enter("sandsea", "Sandsea", "Sandsea Story & Master Ranger Rep"),
            QuickJumpEntry::enter("yokai", "Yokai Isle", "Yokai Rep (Yami no Ronin)"),
            QuickJumpEntry::enter("darkoviaforest", "Darkovia", "Lycan / Vampire Rep"),
        ],
    },
];

fn generate_random_private_room() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.subsec_nanos())
        .unwrap_or(12_345);
    let room = 10_000 + (nanos % 89_999);
    room.to_string()
}

fn tool_description(tab: ToolsSubTab, s: &Strings) -> &'static str {
    match tab {
        ToolsSubTab::Loaders => s.desc_tool_loaders,
        ToolsSubTab::Travel => s.desc_tool_travel,
        ToolsSubTab::SmartCombat => s.desc_tool_smart,
        ToolsSubTab::Plugins => s.desc_tool_plugins,
        ToolsSubTab::Hotkeys => s.desc_tool_hotkeys,
        ToolsSubTab::FloatingKeys => s.desc_tool_floating,
        ToolsSubTab::Accounts => s.desc_tool_accounts,
        ToolsSubTab::Cosmetics => s.desc_tool_cosmetics,
        ToolsSubTab::Logs => s.desc_tool_logs,
        ToolsSubTab::QuickTools => "",
    }
}

/// Interactive AQW launcher card showing tool name, 1-line description, and vector chevron.
fn tool_launcher_card(ui: &mut Ui, title: &str, desc: &str) -> bool {
    let width = ui.available_width().max(120.0);
    let max_text_w = (width - 34.0).max(80.0);
    let title_galley = egui::WidgetText::from(
        RichText::new(title)
            .size(12.0)
            .strong()
            .color(AqwPalette::GOLD_SOFT),
    )
    .into_galley(
        ui,
        Some(egui::TextWrapMode::Truncate),
        max_text_w,
        egui::TextStyle::Body,
    );
    let desc_galley = egui::WidgetText::from(
        RichText::new(desc)
            .size(10.5)
            .color(AqwPalette::TEXT_SECONDARY),
    )
    .into_galley(
        ui,
        Some(egui::TextWrapMode::Wrap),
        max_text_w,
        egui::TextStyle::Body,
    );
    let height = (14.0 + title_galley.size().y + 2.0 + desc_galley.size().y).max(46.0);
    let (rect, resp) = ui.allocate_exact_size(vec2(width, height), Sense::click());
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);

    if ui.is_rect_visible(rect) {
        let hovered = resp.hovered();
        let fill = if hovered {
            AqwPalette::BG_CARD
        } else {
            AqwPalette::BG_LIST
        };
        let border = if hovered {
            AqwPalette::GOLD_BRIGHT
        } else {
            AqwPalette::BORDER_HAIR
        };
        ui.painter().rect(
            rect,
            CornerRadius::same(4),
            fill,
            Stroke::new(1.0, border),
            StrokeKind::Inside,
        );
        let text_x = rect.left() + 10.0;
        let title_y = rect.top() + 7.0;
        ui.painter().galley(
            Pos2::new(text_x, title_y),
            title_galley.clone(),
            AqwPalette::GOLD_SOFT,
        );
        ui.painter().galley(
            Pos2::new(text_x, title_y + title_galley.size().y + 2.0),
            desc_galley,
            AqwPalette::TEXT_SECONDARY,
        );
        draw_chevron(
            ui.painter(),
            Pos2::new(rect.right() - 12.0, rect.center().y),
            3.8,
            false,
            if hovered {
                AqwPalette::GOLD_BRIGHT
            } else {
                AqwPalette::TEXT_MUTED
            },
        );
    }
    resp.clicked()
}

#[allow(clippy::too_many_arguments)]
pub fn show(
    ctx: &Context,
    ui: &mut Ui,
    bot: &Arc<Bot>,
    catalog: Option<&Arc<GameCatalog>>,
    bridge: &FlashBridge,
    state: &mut PanelState,
    wide: bool,
    s: &Strings,
    output: &mut ShellOutput,
) {
    let launcher_groups: &[(&str, &[ToolsSubTab])] = &[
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
                #[cfg(target_os = "android")]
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

    // When viewing a specific tool, show a compact 1-row navigation header: [All Tools] + switcher dropdown.
    if state.tools_sub_tab != ToolsSubTab::QuickTools {
        aqw_card(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                if aqw_secondary_btn(ui, s.btn_back_all_tools, false, 23.0).clicked() {
                    state.tools_sub_tab = ToolsSubTab::QuickTools;
                }
                let dd_w = (ui.available_width() - 4.0).max(120.0);
                aqw_dropdown(
                    ui,
                    "tools_active_switcher_dropdown",
                    state.tools_sub_tab.label(s),
                    dd_w,
                    |ui| {
                        if ui.selectable_label(false, s.btn_back_all_tools).clicked() {
                            state.tools_sub_tab = ToolsSubTab::QuickTools;
                            ui.close();
                        }
                        ui.separator();
                        for (group_title, tabs) in launcher_groups {
                            ui.label(
                                RichText::new(*group_title)
                                    .size(10.0)
                                    .strong()
                                    .color(AqwPalette::GOLD_TEXT),
                            );
                            for &tab in *tabs {
                                if ui
                                    .selectable_label(state.tools_sub_tab == tab, tab.label(s))
                                    .clicked()
                                {
                                    state.tools_sub_tab = tab;
                                    ui.close();
                                }
                            }
                            ui.separator();
                        }
                    },
                );
            });
        });
    }

    match state.tools_sub_tab {
        ToolsSubTab::QuickTools => {
            // Categorized Tool Launcher Cards (2 columns in Wide mode, 1 column in Compact mode)
            let use_two_cols = wide && ui.available_width() >= 580.0;
            for (group_title, tabs) in launcher_groups {
                section_header(ui, group_title);
                aqw_card(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 5.0;
                    if use_two_cols {
                        for chunk in tabs.chunks(2) {
                            ui.columns(2, |cols| {
                                for (i, &tab) in chunk.iter().enumerate() {
                                    if tool_launcher_card(
                                        &mut cols[i],
                                        tab.label(s),
                                        tool_description(tab, s),
                                    ) {
                                        state.tools_sub_tab = tab;
                                    }
                                }
                            });
                        }
                    } else {
                        for &tab in *tabs {
                            if tool_launcher_card(ui, tab.label(s), tool_description(tab, s)) {
                                state.tools_sub_tab = tab;
                            }
                        }
                    }
                });
            }

            // Quick Jumps + ID Lookup (all default-collapsed so Tools stays scannable)
            aqw_card(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 4.0;
                // Compact categorized Precision Fast Travel (OSS-14)
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(4.0, 3.0);
                    aqw_collapsible_toggle(ui, s.sec_quick_jumps, &mut state.quick_jumps_expanded);

                    if state.quick_jumps_expanded {
                        let active_idx = state
                            .quick_jump_category
                            .min(QUICK_JUMP_CATEGORIES.len().saturating_sub(1));
                        for (idx, cat) in QUICK_JUMP_CATEGORIES.iter().enumerate() {
                            if aqw_secondary_btn(ui, cat.name, active_idx == idx, 21.0).clicked() {
                                state.quick_jump_category = idx;
                            }
                        }
                    }
                });

                if state.quick_jumps_expanded {
                    // Private Room controls (default OFF, editable room number default 9999, plain-text Rand)
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = vec2(5.0, 3.0);
                        aqw_checkbox(ui, &mut state.fast_travel_private, s.opt_private_room);
                        ui.add_enabled_ui(state.fast_travel_private, |ui| {
                            aqw_text_input(ui, &mut state.fast_travel_room, "9999", 60.0);
                            if aqw_secondary_btn(ui, s.btn_rand, false, 21.0)
                                .on_hover_text(s.tip_rand_room)
                                .clicked()
                            {
                                state.fast_travel_room = generate_random_private_room();
                            }
                        });
                    });

                    let active_idx = state
                        .quick_jump_category
                        .min(QUICK_JUMP_CATEGORIES.len().saturating_sub(1));
                    let cat = &QUICK_JUMP_CATEGORIES[active_idx];
                    let busy = bridge.is_busy();
                    let mut sorted_entries: Vec<_> = cat.entries.iter().collect();
                    sorted_entries.sort_by(|a, b| {
                        a.label
                            .to_ascii_lowercase()
                            .cmp(&b.label.to_ascii_lowercase())
                    });
                    ui.add_enabled_ui(!busy, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = vec2(4.0, 3.0);
                            for entry in sorted_entries {
                                let hover = if entry.cell.eq_ignore_ascii_case("Enter") {
                                    format!("/join {} - {}", entry.map, entry.note)
                                } else {
                                    format!(
                                        "/join {} -> {} / {} - {}",
                                        entry.map, entry.cell, entry.pad, entry.note
                                    )
                                };
                                if aqw_secondary_btn(ui, entry.label, false, 21.0)
                                    .on_hover_text(hover)
                                    .clicked()
                                {
                                    let room_opt = if state.fast_travel_private {
                                        let trimmed = state.fast_travel_room.trim();
                                        Some(if trimmed.is_empty() { "9999" } else { trimmed })
                                    } else {
                                        None
                                    };
                                    actions::fast_travel(
                                        ctx, bot, bridge, entry.map, room_opt, entry.cell,
                                        entry.pad,
                                    );
                                }
                            }
                        });
                    });
                }
            });

            if let Some(cat) = catalog {
                show_id_lookup_card(ctx, ui, bot, cat, bridge, state, s);
            }

            // Developer Tools tucked cleanly at the bottom (collapsed by default)
            section_header(ui, s.sec_dev_tools);
            show_protocol_recorder_card(ctx, ui, bot, bridge, state, s);
        }
        ToolsSubTab::Logs => {
            show_centralized_logs(ui, bot, state, s);
        }
        other => {
            host_inline_tool(ui, other.tool_key(), output);
        }
    }
}

fn show_protocol_recorder_card(
    ctx: &Context,
    ui: &mut Ui,
    bot: &Arc<Bot>,
    bridge: &FlashBridge,
    state: &mut PanelState,
    s: &Strings,
) {
    let rec_enabled = bridge.is_protocol_recorder_enabled();
    let log = bridge.protocol_record_snapshot();

    aqw_card(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 4.0;
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(5.0, 3.0);
            aqw_collapsible_toggle(ui, s.lbl_proto_rec, &mut state.protocol_recorder_expanded);

            let toggle_label = if rec_enabled {
                s.btn_stop_rec
            } else {
                s.btn_record_live_ids
            };
            if aqw_secondary_btn(ui, toggle_label, rec_enabled, 21.0)
                .on_hover_text(s.tip_record_live_ids)
                .clicked()
            {
                let next = !rec_enabled;
                bridge.set_protocol_recorder_enabled(Arc::clone(bot), next, ctx.clone());
                bridge.push_toast(
                    ToastLevel::Info,
                    if next {
                        format!("{} ON", s.lbl_proto_rec)
                    } else {
                        format!("{} OFF", s.lbl_proto_rec)
                    },
                );
            }

            let count_color = if rec_enabled {
                AqwPalette::ONLINE_GREEN
            } else {
                AqwPalette::TEXT_SECONDARY
            };
            ui.label(
                RichText::new(format!(
                    "{} shops · {} quests · {} enh",
                    log.shops.len(),
                    log.quests.len(),
                    log.item_enhancements.len()
                ))
                .size(10.5)
                .color(count_color),
            );
        });

        if state.protocol_recorder_expanded {
            ui.add(
                egui::Label::new(
                    RichText::new(s.msg_proto_rec_help)
                        .size(10.5)
                        .color(AqwPalette::TEXT_MUTED),
                )
                .wrap(),
            );
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(5.0, 3.0);
                let has_data = log.total_entries() > 0;
                ui.add_enabled_ui(has_data, |ui| {
                    if aqw_secondary_btn(ui, s.btn_copy_verified_json, false, 21.0).clicked() {
                        let json =
                            log.export_verified_json(&Utc::now().format("%Y-%m-%d").to_string());
                        ctx.copy_text(json);
                        bridge.push_toast(
                            ToastLevel::Success,
                            format!("{} ({})", s.btn_copy_verified_json, log.total_entries()),
                        );
                    }
                    if aqw_secondary_btn(ui, s.btn_save_file, false, 21.0)
                        .on_hover_text("Save to <AppData>/GrimForge/recorded_protocol.json")
                        .clicked()
                    {
                        bridge.spawn_save_protocol_record(Arc::clone(bot), ctx.clone());
                    }
                    if aqw_secondary_btn(ui, s.btn_clear, false, 21.0).clicked() {
                        bridge.clear_protocol_record();
                        bridge.push_toast(ToastLevel::Info, s.btn_clear);
                    }
                });
            });
        }
    });
}

fn show_id_lookup_card(
    ctx: &Context,
    ui: &mut Ui,
    bot: &Arc<Bot>,
    catalog: &GameCatalog,
    bridge: &FlashBridge,
    state: &mut PanelState,
    s: &Strings,
) {
    let recorded = bridge.protocol_record_snapshot();
    let rec_total = recorded.total_entries();
    let needs_lookup_recompute = state
        .cached_lookup
        .as_ref()
        .is_none_or(|(rt, f, _, _)| *rt != rec_total || *f != state.id_lookup_filter);
    if needs_lookup_recompute {
        let unified = build_unified_lookup(catalog, embedded_lookup_index().ok(), Some(&recorded));
        let total_len = unified.len();
        let mut filtered: Vec<grimforge_core::LookupEntry> =
            filter_lookup_entries(&unified, &state.id_lookup_filter)
                .into_iter()
                .cloned()
                .collect();
        filtered.sort_by(|a, b| {
            a.kind
                .label()
                .to_ascii_lowercase()
                .cmp(&b.kind.label().to_ascii_lowercase())
                .then_with(|| {
                    a.name
                        .to_ascii_lowercase()
                        .cmp(&b.name.to_ascii_lowercase())
                })
                .then_with(|| a.id.cmp(&b.id))
        });
        state.cached_lookup = Some((
            rec_total,
            state.id_lookup_filter.clone(),
            total_len,
            filtered,
        ));
    }
    let (unified_len, filtered) = state
        .cached_lookup
        .as_ref()
        .map(|(_, _, total, list)| (*total, list.clone()))
        .unwrap_or_else(|| (0, Vec::new()));

    aqw_card(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 4.0;
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(5.0, 3.0);
            let header_txt = format!("{} ({})", s.sec_id_lookup, unified_len);
            aqw_collapsible_toggle(ui, &header_txt, &mut state.id_lookup_expanded);
            if state.id_lookup_expanded {
                for (kind, label) in [
                    (LookupKindFilter::All, s.btn_all),
                    (LookupKindFilter::Shops, s.btn_lookup_shops),
                    (LookupKindFilter::Quests, s.btn_lookup_quests),
                ] {
                    if aqw_secondary_btn(ui, label, state.id_lookup_filter.kind == kind, 21.0)
                        .clicked()
                    {
                        state.id_lookup_filter.kind = kind;
                    }
                }
                aqw_checkbox(
                    ui,
                    &mut state.id_lookup_filter.verified_only,
                    s.opt_verified_only,
                );
            }
        });

        if !state.id_lookup_expanded {
            return;
        }

        aqw_text_input(
            ui,
            &mut state.id_lookup_filter.search,
            s.ph_search_id_lookup,
            ui.available_width(),
        );

        let logged_in = bot.player_snapshot().logged_in;
        aqw_inset_box(ui, |ui| {
            ScrollArea::vertical()
                .id_salt("grimforge_tools_id_lookup_scroll")
                .max_height(210.0)
                .show(ui, |ui| {
                    if filtered.is_empty() {
                        ui.label(
                            RichText::new(s.msg_no_lookup_match)
                                .size(11.0)
                                .color(AqwPalette::TEXT_MUTED),
                        );
                        return;
                    }

                    ui.spacing_mut().item_spacing.y = 4.0;
                    let mut last_kind: Option<LookupKind> = None;
                    for entry in filtered.iter().take(120) {
                        if state.id_lookup_filter.kind == LookupKindFilter::All
                            && last_kind != Some(entry.kind)
                        {
                            if last_kind.is_some() {
                                ui.add_space(4.0);
                            }
                            section_header(ui, entry.kind.label());
                            last_kind = Some(entry.kind);
                        }
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = vec2(5.0, 2.0);
                            let kind_color = match entry.kind {
                                LookupKind::Shop => AqwPalette::GOLD_SOFT,
                                LookupKind::Quest => AqwPalette::CLASS_CYAN,
                            };
                            aqw_pill(
                                ui,
                                &format!("{} #{}", entry.kind.label(), entry.id),
                                kind_color,
                            );

                            let (ver_icon, ver_label, ver_color) = match entry.verification {
                                LookupVerification::LiveVerified => (
                                    StatusIcon::Ok,
                                    s.badge_live_verified,
                                    AqwPalette::ONLINE_GREEN,
                                ),
                                LookupVerification::Advisory => (
                                    StatusIcon::Info,
                                    s.badge_advisory,
                                    AqwPalette::LATENCY_YELLOW,
                                ),
                            };
                            aqw_status_badge(ui, ver_icon, ver_label, ver_color);

                            ui.add(
                                Label::new(
                                    RichText::new(&entry.name)
                                        .size(11.0)
                                        .strong()
                                        .color(Color32::WHITE),
                                )
                                .wrap(),
                            );
                            if let Some(map) = &entry.map
                                && ui
                                    .add_enabled_ui(logged_in, |ui| aqw_map_jump_btn(ui, map))
                                    .inner
                                    .clicked()
                            {
                                bot.spawn_flash_action(
                                    "joinMap",
                                    vec![
                                        FlashArg::from(map.as_str()),
                                        FlashArg::from("Enter"),
                                        FlashArg::from("Spawn"),
                                    ],
                                );
                            }
                        });

                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = vec2(5.0, 2.0);
                            ui.add_enabled_ui(logged_in, |ui| match entry.kind {
                                LookupKind::Shop => {
                                    if aqw_secondary_btn(ui, s.btn_lookup_load_shop, false, 20.0)
                                        .clicked()
                                    {
                                        bot.spawn_flash_action(
                                            "loadShop",
                                            vec![FlashArg::from(entry.id as i32)],
                                        );
                                        bridge.push_toast(
                                            ToastLevel::Info,
                                            format!("{} #{}", s.btn_lookup_load_shop, entry.id),
                                        );
                                    }
                                }
                                LookupKind::Quest => {
                                    if aqw_secondary_btn(ui, s.btn_accept_quest, false, 20.0)
                                        .clicked()
                                    {
                                        bot.spawn_flash_action(
                                            "acceptQuest",
                                            vec![FlashArg::from(entry.id as i32)],
                                        );
                                        bridge.push_toast(
                                            ToastLevel::Info,
                                            format!("{} #{}", s.btn_accept_quest, entry.id),
                                        );
                                    }
                                }
                            });
                            if aqw_secondary_btn(ui, s.btn_copy_id, false, 20.0).clicked() {
                                ctx.copy_text(entry.id.to_string());
                                bridge.push_toast(
                                    ToastLevel::Info,
                                    format!("{} #{}", s.btn_copy_id, entry.id),
                                );
                            }
                        });
                        ui.separator();
                    }
                });
        });
    });
}

fn show_centralized_logs(ui: &mut Ui, bot: &Arc<Bot>, state: &mut PanelState, s: &Strings) {
    section_header(ui, s.sec_live_logs);
    aqw_card(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 5.0;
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

        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
            for (tab, label) in [
                (LogTab::Debug, s.tab_log_debug),
                (LogTab::Script, s.tab_log_script),
                (LogTab::Chat, s.tab_log_chat),
            ] {
                if aqw_secondary_btn(ui, label, state.log_tab == tab, 22.0).clicked() {
                    state.log_tab = tab;
                }
            }

            if aqw_secondary_btn(ui, s.btn_copy_logs, false, 22.0).clicked() {
                ui.ctx().copy_text(filtered.join("\n"));
            }
            if aqw_secondary_btn(ui, s.btn_clear, false, 22.0).clicked() {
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

        aqw_inset_box(ui, |ui| {
            ScrollArea::vertical()
                .id_salt(("grimforge_tools_logs_scroll", state.log_tab))
                .max_height(320.0)
                .stick_to_bottom(true)
                .show(ui, |ui| {
                    if filtered.is_empty() {
                        ui.label(RichText::new(s.msg_no_logs).size(11.5).color(Color32::GRAY));
                    } else {
                        for line in &filtered {
                            ui.add(
                                egui::Label::new(
                                    RichText::new(line)
                                        .monospace()
                                        .size(11.0)
                                        .color(AqwPalette::TEXT_SECONDARY),
                                )
                                .wrap(),
                            );
                        }
                    }
                });
        });
    });
}
