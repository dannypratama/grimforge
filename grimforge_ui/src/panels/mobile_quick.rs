//! Premium Android-exclusive AQW Quick Command Deck (`RailPanel::Quick`).
//!
//! Replaces the desktop top command bar on mobile/Android with a forged obsidian-and-gold
//! touch command deck: live map/cell telemetry, 2x2 hero controls (Bot Start/Pause,
//! Auto Attack, Maid, Open Bank), Floating Keys overlay toggle, Cell & Pad Jump,
//! and 1-tap `/join` Fast Travel with hot destinations.

use crate::ShellOutput;
use crate::actions;
use crate::bridge::{FlashBridge, ToastLevel};
use crate::i18n::Strings;
use crate::panels::{PanelState, ToolsSubTab};
use crate::rail::RailPanel;
use crate::theme::{
    AqwPalette, aqw_card, aqw_checkbox, aqw_dropdown, aqw_map_jump_btn, aqw_primary_btn,
    aqw_secondary_btn, aqw_text_input, paint_vertical_gradient, section_header,
};
use egui::{
    Color32, Context, CornerRadius, FontId, Margin, Pos2, Rect, RichText, Sense, Stroke,
    StrokeKind, Ui, pos2, vec2,
};
use grimforge_core::GameCatalog;
use grimlite_bot::Bot;
use grimlite_bot::host::FlashArg;
use std::sync::Arc;

const PADS: &[&str] = &[
    "Spawn", "Left", "Right", "Center", "Up", "Down", "Top", "Bottom",
];

const HOT_MAPS: &[&str] = &[
    "battleon",
    "yulgar",
    "forge",
    "museum",
    "doom",
    "shadowbattleon",
    "icestormunder",
    "tercessuinotlim",
    "timeinn",
    "ultraspeaker",
];

#[derive(Clone, Copy)]
enum HeroIcon {
    Bot,
    Swords,
    Maid,
    Bank,
}

#[allow(clippy::too_many_arguments)]
pub fn show(
    ctx: &Context,
    ui: &mut Ui,
    bot: &Arc<Bot>,
    catalog: Option<&Arc<GameCatalog>>,
    bridge: &FlashBridge,
    state: &mut PanelState,
    s: &Strings,
    output: &mut ShellOutput,
) {
    let snap = bot.player_snapshot();
    let bot_running = bot.runner.is_running();
    let bot_paused = bot_running && bot.runner.is_paused();
    let has_cmds = bot.runner.has_commands();
    let aa_on = bot.auto_attack.is_running();
    let maid_on = bot.maid.is_running();
    let busy = bridge.is_busy();

    // Auto-sync default jump cell/pad from current player location when empty
    if state.quick_cell.trim().is_empty() {
        state.quick_cell = if snap.cell.is_empty() {
            "Enter".to_string()
        } else {
            snap.cell.clone()
        };
    }
    if state.quick_pad.trim().is_empty() {
        state.quick_pad = if snap.pad.is_empty() {
            "Spawn".to_string()
        } else {
            snap.pad.clone()
        };
    }

    // 1. Forged Hero Telemetry Banner
    let banner_frame = egui::Frame::new()
        .fill(AqwPalette::BG_CARD)
        .stroke(Stroke::new(1.5, AqwPalette::GOLD_TRIM))
        .corner_radius(CornerRadius::same(4))
        .inner_margin(Margin::symmetric(10, 8));
    banner_frame.show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                let map_title = if snap.logged_in && !snap.map.is_empty() {
                    snap.map.as_str()
                } else if snap.logged_in {
                    "In Game"
                } else {
                    "Login Screen"
                };
                ui.horizontal(|ui| {
                    let dot_col = if bot_running || maid_on || aa_on {
                        AqwPalette::ONLINE_GREEN
                    } else if snap.logged_in {
                        AqwPalette::GOLD_SOFT
                    } else {
                        AqwPalette::TEXT_MUTED
                    };
                    let (dot_rect, _) = ui.allocate_exact_size(vec2(10.0, 10.0), Sense::hover());
                    ui.painter().circle_filled(dot_rect.center(), 4.2, dot_col);
                    ui.label(RichText::new(map_title).size(14.0).strong().color(
                        if snap.logged_in {
                            AqwPalette::GOLD_SPECULAR
                        } else {
                            AqwPalette::TEXT_SECONDARY
                        },
                    ));
                });
                let loc_sub = if snap.logged_in {
                    let c = if snap.cell.is_empty() {
                        "Enter"
                    } else {
                        snap.cell.as_str()
                    };
                    let p = if snap.pad.is_empty() {
                        "Spawn"
                    } else {
                        snap.pad.as_str()
                    };
                    format!("Cell: {c}  ·  Pad: {p}")
                } else {
                    s.quick_login_hint.to_string()
                };
                ui.label(
                    RichText::new(loc_sub)
                        .size(11.0)
                        .monospace()
                        .color(AqwPalette::TEXT_SECONDARY),
                );
            });

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add_enabled_ui(!busy && snap.logged_in, |ui| {
                    if aqw_secondary_btn(ui, s.sync_short, false, 28.0).clicked() {
                        actions::sync(ctx, bot, catalog, bridge, state);
                    }
                });
            });
        });
    });

    ui.add_space(8.0);

    // 2. Primary 2x2 Forged Command Matrix
    section_header(ui, s.sec_quick_controls);
    aqw_card(ui, |ui| {
        ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
        let avail_w = ui.available_width().max(220.0);
        let half_w = ((avail_w - 6.0) / 2.0).floor().max(100.0);

        // Row 1: [Pause + Start/Stop Bot] | [Auto Attack]
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;

            let pause_w = 38.0;
            let bot_w = (half_w - pause_w - 4.0).max(70.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                ui.add_enabled_ui(bot_running, |ui| {
                    let pause_lbl = if bot_paused { "▶" } else { "⏸" };
                    if forged_action_tile(
                        ui,
                        vec2(pause_w, 42.0),
                        pause_lbl,
                        None,
                        None,
                        bot_paused,
                        false,
                        bot_running,
                    )
                    .clicked()
                    {
                        bot.toggle_bot_pause();
                    }
                });

                let bot_lbl = if bot_running {
                    "Stop Bot"
                } else if has_cmds {
                    "Start Bot"
                } else {
                    "Setup Bot"
                };
                if forged_action_tile(
                    ui,
                    vec2(bot_w, 42.0),
                    bot_lbl,
                    Some(if bot_running { "ACTIVE" } else { "BOT" }),
                    Some(HeroIcon::Bot),
                    bot_running,
                    bot_running,
                    true,
                )
                .clicked()
                {
                    if bot_running {
                        bot.stop_bot();
                    } else if has_cmds {
                        bot.start_bot();
                    } else {
                        output.switch_panel = Some(RailPanel::Bot);
                    }
                }
            });

            if forged_action_tile(
                ui,
                vec2(half_w, 42.0),
                if aa_on { "Auto: ON" } else { "Auto Attack" },
                Some(if aa_on { "RUNNING" } else { "COMBAT" }),
                Some(HeroIcon::Swords),
                aa_on,
                false,
                true,
            )
            .clicked()
            {
                bot.auto_attack.toggle(Arc::clone(bot));
            }
        });

        // Row 2: [Start/Stop Maid] | [Open Bank]
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;

            if forged_action_tile(
                ui,
                vec2(half_w, 42.0),
                if maid_on { "Maid: ON" } else { "Start Maid" },
                Some(if maid_on { "ACTIVE" } else { "SUPPORT" }),
                Some(HeroIcon::Maid),
                maid_on,
                false,
                true,
            )
            .clicked()
            {
                bot.maid.toggle(Arc::clone(bot));
            }

            if forged_action_tile(
                ui,
                vec2(half_w, 42.0),
                s.btn_quick_open_bank,
                Some("VAULT"),
                Some(HeroIcon::Bank),
                false,
                false,
                snap.logged_in,
            )
            .clicked()
            {
                bot.spawn_flash_action("openBank", vec![]);
                bridge.push_toast(ToastLevel::Info, "Opening Bank...".to_string());
            }
        });

        // Row 3: Android Floating Keys Toggle & Config
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            let keys_on = state.floating_keys_visible;
            if aqw_secondary_btn(
                ui,
                if keys_on {
                    "Keys Overlay: ON"
                } else {
                    "Keys Overlay: OFF"
                },
                keys_on,
                30.0,
            )
            .clicked()
            {
                output.toggle_floating_keys_overlay = true;
            }
            if aqw_secondary_btn(ui, "Configure Floating Keys...", false, 30.0).clicked() {
                state.tools_sub_tab = ToolsSubTab::FloatingKeys;
                output.switch_panel = Some(RailPanel::Tools);
            }
        });
    });

    ui.add_space(8.0);

    // 3. Cell & Pad Jump Card
    section_header(ui, s.sec_cell_pad_jump);
    aqw_card(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 6.0;
        ui.add_enabled_ui(snap.logged_in, |ui| {
            let cells = bot.state.cell_list();
            let avail_pads = bot.state.available_pads_snapshot();
            let avail_w = ui.available_width().max(220.0);
            let go_w = 52.0;
            let ref_w = 34.0;
            let dd_total = (avail_w - go_w - ref_w - 18.0).max(120.0);
            let cell_w = (dd_total * 0.56).floor().max(64.0);
            let pad_w = (dd_total - cell_w).floor().max(56.0);

            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 5.0;

                aqw_dropdown(
                    ui,
                    "gf_mobile_quick_cell",
                    &state.quick_cell.clone(),
                    cell_w,
                    |ui| {
                        if cells.is_empty() {
                            ui.selectable_value(
                                &mut state.quick_cell,
                                "Enter".to_string(),
                                "Enter",
                            );
                        } else {
                            for c in &cells {
                                if ui
                                    .selectable_value(&mut state.quick_cell, c.clone(), c)
                                    .changed()
                                {
                                    bot.smart_jump_to_cell(&state.quick_cell, &state.quick_pad);
                                }
                            }
                        }
                    },
                );

                aqw_dropdown(
                    ui,
                    "gf_mobile_quick_pad",
                    &state.quick_pad.clone(),
                    pad_w,
                    |ui| {
                        for &p in PADS {
                            let is_safe = avail_pads.contains(&p.to_ascii_lowercase());
                            let lbl = if is_safe {
                                RichText::new(p).color(AqwPalette::ONLINE_GREEN).strong()
                            } else {
                                RichText::new(p)
                            };
                            if ui
                                .selectable_value(&mut state.quick_pad, p.to_string(), lbl)
                                .changed()
                            {
                                bot.smart_jump_to_cell(&state.quick_cell, &state.quick_pad);
                            }
                        }
                    },
                );

                if aqw_primary_btn(ui, "Go", 30.0).clicked() {
                    bot.smart_jump_to_cell(&state.quick_cell, &state.quick_pad);
                }

                if aqw_secondary_btn(ui, "↻", false, 30.0)
                    .on_hover_text("Refresh map cells")
                    .clicked()
                {
                    bot.refresh_map_cells();
                    if !snap.cell.is_empty() {
                        state.quick_cell = snap.cell.clone();
                    }
                    if !snap.pad.is_empty() {
                        state.quick_pad = snap.pad.clone();
                    }
                }
            });
        });
    });

    ui.add_space(8.0);

    // 4. Fast Map Travel (/join) Card
    section_header(ui, s.sec_quick_travel);
    aqw_card(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 6.0;
        ui.add_enabled_ui(snap.logged_in, |ui| {
            let avail_w = ui.available_width().max(200.0);
            let input_w = (avail_w - 64.0).max(100.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                let resp = aqw_text_input(
                    ui,
                    &mut state.quick_map_input,
                    "map (e.g. shadowbattleon)",
                    input_w,
                );
                let enter_pressed =
                    resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                if (aqw_primary_btn(ui, "Join", 28.0).clicked() || enter_pressed)
                    && !state.quick_map_input.trim().is_empty()
                {
                    let raw = state.quick_map_input.trim().trim_start_matches("/join ");
                    let dest = if state.quick_map_private && !raw.contains('-') {
                        format!("{raw}-9999")
                    } else {
                        raw.to_string()
                    };
                    bot.spawn_flash_action(
                        "joinMap",
                        vec![
                            FlashArg::from(dest.as_str()),
                            FlashArg::from("Enter"),
                            FlashArg::from("Spawn"),
                        ],
                    );
                    bridge.push_toast(ToastLevel::Info, format!("Joining /join {dest}..."));
                }
            });

            aqw_checkbox(ui, &mut state.quick_map_private, "Private room (-9999)");

            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(5.0, 5.0);
                for &map in HOT_MAPS {
                    if aqw_map_jump_btn(ui, map).clicked() {
                        let dest = if state.quick_map_private {
                            format!("{map}-9999")
                        } else {
                            map.to_string()
                        };
                        bot.spawn_flash_action(
                            "joinMap",
                            vec![
                                FlashArg::from(dest.as_str()),
                                FlashArg::from("Enter"),
                                FlashArg::from("Spawn"),
                            ],
                        );
                    }
                }
            });
        });
    });
}

#[allow(clippy::too_many_arguments)]
fn forged_action_tile(
    ui: &mut Ui,
    size: egui::Vec2,
    label: &str,
    sublabel: Option<&str>,
    icon: Option<HeroIcon>,
    active: bool,
    crimson: bool,
    enabled: bool,
) -> egui::Response {
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, resp) = ui.allocate_exact_size(size, sense);
    let resp = if enabled {
        resp.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        resp
    };

    if ui.is_rect_visible(rect) {
        let hovered = enabled && resp.hovered();
        let (top_col, bot_col, border_col) = if !enabled {
            (
                AqwPalette::BG_INPUT,
                AqwPalette::BG_ROW,
                AqwPalette::BORDER_HAIR,
            )
        } else if crimson {
            (
                if hovered {
                    AqwPalette::CRIMSON_SHEEN
                } else {
                    AqwPalette::CRIMSON_TOP
                },
                AqwPalette::CRIMSON_MID,
                AqwPalette::GOLD_BRIGHT,
            )
        } else if active {
            (
                Color32::from_rgb(24, 62, 34),
                Color32::from_rgb(14, 38, 20),
                AqwPalette::ONLINE_GREEN,
            )
        } else {
            (
                if hovered {
                    AqwPalette::BG_PANEL
                } else {
                    AqwPalette::BG_CHROME
                },
                AqwPalette::BG_INPUT,
                if hovered {
                    AqwPalette::GOLD_BRIGHT
                } else {
                    AqwPalette::GOLD_DARK
                },
            )
        };

        paint_vertical_gradient(ui, rect.shrink(1.0), top_col, bot_col);
        ui.painter().rect_stroke(
            rect,
            CornerRadius::same(4),
            Stroke::new(if active || crimson { 1.5 } else { 1.0 }, border_col),
            StrokeKind::Inside,
        );

        let text_col = if !enabled {
            AqwPalette::TEXT_MUTED
        } else {
            Color32::WHITE
        };
        let accent_col = if !enabled {
            AqwPalette::TEXT_MUTED
        } else if active && !crimson {
            AqwPalette::ONLINE_GREEN
        } else {
            AqwPalette::GOLD_SOFT
        };

        if let Some(kind) = icon {
            let icon_center = pos2(rect.left() + 18.0, rect.center().y);
            draw_hero_icon(ui.painter(), icon_center, kind, accent_col);
            let text_x = rect.left() + 33.0;
            if let Some(sub) = sublabel {
                ui.painter().text(
                    pos2(text_x, rect.center().y - 6.0),
                    egui::Align2::LEFT_CENTER,
                    label,
                    FontId::proportional(12.0),
                    text_col,
                );
                ui.painter().text(
                    pos2(text_x, rect.center().y + 8.0),
                    egui::Align2::LEFT_CENTER,
                    sub,
                    FontId::proportional(9.0),
                    accent_col,
                );
            } else {
                ui.painter().text(
                    pos2(text_x, rect.center().y),
                    egui::Align2::LEFT_CENTER,
                    label,
                    FontId::proportional(12.0),
                    text_col,
                );
            }
        } else {
            ui.painter().text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                label,
                FontId::proportional(13.0),
                text_col,
            );
        }
    }

    resp
}

fn draw_hero_icon(painter: &egui::Painter, c: Pos2, kind: HeroIcon, color: Color32) {
    let st = Stroke::new(1.5, color);
    match kind {
        HeroIcon::Bot => {
            // Play/cog crest
            let r = Rect::from_center_size(c, vec2(12.0, 10.0));
            painter.rect_stroke(r, CornerRadius::same(2), st, StrokeKind::Inside);
            painter.line_segment([pos2(c.x, r.top()), pos2(c.x, r.top() - 3.0)], st);
            painter.circle_filled(pos2(c.x - 2.5, c.y), 1.2, color);
            painter.circle_filled(pos2(c.x + 2.5, c.y), 1.2, color);
        }
        HeroIcon::Swords => {
            // Crossed blades
            painter.line_segment([pos2(c.x - 6.0, c.y + 6.0), pos2(c.x + 6.0, c.y - 6.0)], st);
            painter.line_segment([pos2(c.x + 6.0, c.y + 6.0), pos2(c.x - 6.0, c.y - 6.0)], st);
        }
        HeroIcon::Maid => {
            // Crown / support star
            let pts = vec![
                pos2(c.x - 6.0, c.y + 4.0),
                pos2(c.x - 5.0, c.y - 4.0),
                pos2(c.x, c.y),
                pos2(c.x + 5.0, c.y - 4.0),
                pos2(c.x + 6.0, c.y + 4.0),
            ];
            painter.add(egui::Shape::closed_line(pts, st));
        }
        HeroIcon::Bank => {
            // Forged vault chest
            let chest = Rect::from_center_size(pos2(c.x, c.y + 1.0), vec2(13.0, 9.0));
            painter.rect_stroke(chest, CornerRadius::same(2), st, StrokeKind::Inside);
            painter.line_segment(
                [pos2(chest.left(), c.y), pos2(chest.right(), c.y)],
                Stroke::new(1.2, color),
            );
            painter.circle_filled(pos2(c.x, c.y + 1.0), 1.6, color);
        }
    }
}
