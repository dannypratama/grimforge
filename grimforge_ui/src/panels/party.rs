//! Party panel: 2-tab Ultra War Room (`OSS-06`, `OSS-07`, `OSS-11`) & Multi-Account Synergy /
//! Universal `.gbot` Patcher.
//!
//! `Ultra War Room` works standalone for a single account (never gated on `>= 2` tabs) and adapts
//! cleanly between Compact (`480px`) and Wide (`760px`) 2-column layouts.

use crate::actions;
use crate::bridge::{AccountAnalysis, FlashBridge, ToastLevel};
use crate::i18n::{Locale, Strings};
use crate::panels::{PanelState, PartySubTab};
use crate::rail::RailPanel;
use crate::theme::{
    AqwPalette, aqw_card, aqw_checkbox, aqw_dropdown, aqw_inset_box, aqw_map_jump_btn, aqw_pill,
    aqw_primary_btn, aqw_secondary_btn, aqw_tab_bar, help_tooltip, kv_row, responsive_two_columns,
    section_header,
};
use crate::{GbotDialogRequest, ShellOutput};
use egui::{
    Color32, Context, CornerRadius, Grid, Label, Margin, RichText, ScrollArea, Stroke, Ui, vec2,
};
use grimforge_core::{
    BotAdaptContext, ConsumableStockStatus, GameCatalog, LfgCalloutInput, NormalizedSnapshot,
    PresetKey, RoleKey, TaskCadence, TauntCueKind, UltraBossEntry,
    detect_default_filled_slots_for_slots, evaluate_ultra_consumables_for_comp,
    format_lfg_callout_for_comp, patch_gbot, plan_synergy, plan_synergy_for_ultra_slots,
    resolve_ultra_variant,
};
use grimlite_bot::Bot;
use grimlite_bot::host::FlashArg;
use std::collections::HashSet;
use std::sync::Arc;

fn war_pill(ui: &mut Ui, text: &str, accent: Color32) -> egui::Response {
    aqw_pill(ui, text, accent)
}

fn cue_color(cue: TauntCueKind) -> Color32 {
    match cue {
        TauntCueKind::Taunt | TauntCueKind::Nuke => AqwPalette::DANGER_RED,
        TauntCueKind::Truth => AqwPalette::CLASS_CYAN,
        TauntCueKind::Listen | TauntCueKind::Zone => AqwPalette::GOLD_SOFT,
        TauntCueKind::Decay => AqwPalette::XP_PURPLE,
        TauntCueKind::Warning => AqwPalette::LATENCY_YELLOW,
        TauntCueKind::Heal => AqwPalette::ONLINE_GREEN,
    }
}

fn cell_text_color(cell: &str, default_col: Color32) -> (Color32, bool) {
    let upper = cell.to_ascii_uppercase();
    if upper.contains("TAUNT") || upper.contains("STOP HEAL") || upper.contains("NO 3") {
        (AqwPalette::DANGER_RED, true)
    } else if upper.contains("IN ZONE") || upper.contains("SEAL") || upper.contains("HOLD") {
        (AqwPalette::LATENCY_YELLOW, true)
    } else if upper.contains("DECAY") {
        (AqwPalette::XP_PURPLE, true)
    } else if upper.contains("SYNC HEAL") || upper.contains("HEAL") {
        (AqwPalette::ONLINE_GREEN, false)
    } else if upper.contains("FOCUS BLADE") || upper.contains("CLEAVE") {
        (AqwPalette::GOLD_SOFT, true)
    } else {
        (default_col, false)
    }
}

#[allow(clippy::too_many_arguments)]
pub fn show(
    ctx: &Context,
    ui: &mut Ui,
    bot: &Arc<Bot>,
    catalog: Option<&Arc<GameCatalog>>,
    bridge: &FlashBridge,
    analysis: Option<&AccountAnalysis>,
    all_tab_snapshots: &[Arc<NormalizedSnapshot>],
    state: &mut PanelState,
    wide_mode: bool,
    _locale: Locale,
    s: &Strings,
    output: &mut ShellOutput,
) {
    // Responsive 2-Tab switcher: Ultra War Room (works for 1 account) | Synergy & Patcher
    let party_tabs = [
        (PartySubTab::UltraWarRoom, s.tab_party_war_room),
        (PartySubTab::SynergyPatcher, s.tab_party_synergy),
    ];
    aqw_tab_bar(ui, &party_tabs, &mut state.party_sub_tab, 25.0);

    ui.add_space(4.0);

    match state.party_sub_tab {
        PartySubTab::UltraWarRoom => {
            show_ultra_war_room(
                ctx, ui, bot, catalog, bridge, analysis, state, wide_mode, s, output,
            );
        }
        PartySubTab::SynergyPatcher => {
            show_synergy_and_patcher(
                ui,
                bot,
                catalog.map(Arc::as_ref),
                bridge,
                analysis,
                all_tab_snapshots,
                state,
                wide_mode,
                s,
                output,
            );
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn show_ultra_war_room(
    ctx: &Context,
    ui: &mut Ui,
    bot: &Arc<Bot>,
    catalog: Option<&Arc<GameCatalog>>,
    bridge: &FlashBridge,
    analysis: Option<&AccountAnalysis>,
    state: &mut PanelState,
    wide_mode: bool,
    s: &Strings,
    output: &mut ShellOutput,
) {
    let Some(cat) = catalog else {
        aqw_card(ui, |ui| {
            ui.label(RichText::new(s.catalog_error).color(AqwPalette::DANGER_RED));
        });
        return;
    };

    if cat.ultras.ultras.is_empty() {
        return;
    }

    let selected_idx = cat
        .ultras
        .ultras
        .iter()
        .position(|u| u.id == state.selected_ultra_id)
        .unwrap_or(0);
    let ultra: &UltraBossEntry = &cat.ultras.ultras[selected_idx];
    if state.selected_ultra_id != ultra.id {
        state.selected_ultra_id = ultra.id.clone();
        state.selected_taunt_chart_idx = 0;
    }

    let active_class = analysis
        .and_then(|a| a.enhancements.active_class.as_deref())
        .or_else(|| {
            analysis.and_then(|a| {
                a.snapshot
                    .items
                    .iter()
                    .find(|i| i.is_equipped && i.slot == grimforge_core::EquipmentSlot::Class)
                    .map(|i| i.name.as_str())
            })
        });

    let owned_classes_lower: HashSet<String> = analysis
        .map(|a| {
            a.snapshot
                .items
                .iter()
                .filter(|i| {
                    i.slot == grimforge_core::EquipmentSlot::Class
                        || i.item_type.eq_ignore_ascii_case("Class")
                })
                .map(|i| i.name.trim().to_ascii_lowercase())
                .collect()
        })
        .unwrap_or_default();

    let selected_variant_id = state
        .selected_ultra_variants
        .get(&ultra.id)
        .map(String::as_str);
    let comp = resolve_ultra_variant(ultra, selected_variant_id);
    let lfg_key = match comp.variant_id {
        Some(vid) => format!("{}::{vid}", ultra.id),
        None => ultra.id.clone(),
    };

    // Boss Selector & Mechanics Header
    section_header(ui, s.sec_ultra_war_room);
    aqw_card(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 5.0;
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 4.0);
            let prev_id = state.selected_ultra_id.clone();
            let join_est = (ultra.map.len() as f32 * 6.5 + 32.0).max(76.0);
            aqw_dropdown(
                ui,
                "gf_ultra_boss_selector",
                &ultra.name,
                (ui.available_width() - join_est - 12.0).clamp(150.0, 360.0),
                |ui| {
                    for entry in &cat.ultras.ultras {
                        let cadence_tag = match entry.cadence {
                            TaskCadence::Daily => s.lbl_daily,
                            TaskCadence::Weekly => s.lbl_weekly,
                        };
                        let label = format!("{cadence_tag} · {}", entry.name);
                        let selected = entry.id == state.selected_ultra_id;
                        if ui.selectable_label(selected, label).clicked() {
                            state.selected_ultra_id = entry.id.clone();
                            if state.selected_ultra_id != prev_id {
                                state.selected_taunt_chart_idx = 0;
                            }
                        }
                    }
                },
            );

            if aqw_map_jump_btn(ui, &ultra.map).clicked() {
                bot.spawn_flash_action(
                    "joinMap",
                    vec![
                        FlashArg::from(ultra.map.as_str()),
                        FlashArg::from("Enter"),
                        FlashArg::from("Spawn"),
                    ],
                );
            }
        });

        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(5.0, 3.0);
            let (cad_lbl, cad_col) = match ultra.cadence {
                TaskCadence::Daily => (s.badge_daily, AqwPalette::CLASS_CYAN),
                TaskCadence::Weekly => (s.badge_weekly, AqwPalette::GOLD_SOFT),
            };
            war_pill(ui, cad_lbl, cad_col);
            war_pill(
                ui,
                &format!("{} {}+", s.lbl_rec_lv, ultra.recommended_level),
                AqwPalette::TEXT_SECONDARY,
            );
            if comp.slots.iter().any(|sl| sl.taunt) {
                war_pill(ui, s.badge_taunt_req, AqwPalette::DANGER_RED);
            }
            if !comp.taunt_charts.is_empty() {
                war_pill(ui, s.badge_taunt_chart, AqwPalette::ONLINE_GREEN);
            }
        });

        // Multi-comp Strategy Variant selector (when the boss offers multiple team strategies)
        if ultra.variants.len() > 1 {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(4.0, 3.0);
                ui.label(
                    RichText::new(format!("{}:", s.lbl_strategy_variant))
                        .size(10.5)
                        .strong()
                        .color(AqwPalette::GOLD_TEXT),
                );
                for variant in &ultra.variants {
                    let active = comp.variant_id == Some(variant.id.as_str());
                    if aqw_secondary_btn(ui, &variant.name, active, 21.0).clicked() {
                        state
                            .selected_ultra_variants
                            .insert(ultra.id.clone(), variant.id.clone());
                        state.selected_taunt_chart_idx = 0;
                    }
                }
            });
            if !comp.summary.trim().is_empty() {
                ui.add(
                    Label::new(
                        RichText::new(comp.summary)
                            .size(10.5)
                            .color(AqwPalette::GOLD_SOFT),
                    )
                    .wrap(),
                );
            }
        }

        aqw_inset_box(ui, |ui| {
            ui.add(
                Label::new(
                    RichText::new(&ultra.key_mechanics)
                        .size(11.5)
                        .color(AqwPalette::TEXT_PRIMARY),
                )
                .wrap(),
            );
        });
    });

    // Side-by-side in Wide mode: 4-Slot Composition (left) | Consumables Advisor (right)
    let consumables = evaluate_ultra_consumables_for_comp(
        comp.slots,
        comp.consumables,
        cat,
        analysis.map(|a| a.snapshot.as_ref()),
        active_class,
    );

    responsive_two_columns(ui, wide_mode, |ui, col| {
        if col == 0 {
            let filled_slots = state
                .lfg_filled_slots
                .entry(lfg_key.clone())
                .or_insert_with(|| detect_default_filled_slots_for_slots(comp.slots, active_class));
            if filled_slots.len() != comp.slots.len() {
                *filled_slots = detect_default_filled_slots_for_slots(comp.slots, active_class);
            }

            section_header(ui, s.sec_ultra_comp);
            aqw_card(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 5.0;
                for (idx, slot) in comp.slots.iter().enumerate() {
                    let owned = owned_classes_lower.contains(&slot.class_name.to_ascii_lowercase());
                    aqw_inset_box(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 2.0;
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = vec2(6.0, 2.0);
                            aqw_checkbox(ui, &mut filled_slots[idx], "");
                            ui.label(RichText::new(&slot.class_name).size(12.0).strong().color(
                                if owned {
                                    AqwPalette::ONLINE_GREEN
                                } else {
                                    Color32::WHITE
                                },
                            ));
                            if owned {
                                war_pill(ui, s.badge_owned, AqwPalette::ONLINE_GREEN);
                            }
                            if slot.taunt {
                                war_pill(ui, "TAUNT", AqwPalette::DANGER_RED);
                            }
                            ui.label(
                                RichText::new(&slot.role)
                                    .size(11.0)
                                    .color(AqwPalette::GOLD_SOFT),
                            );
                        });
                        if !slot.required_enhancements.is_empty() {
                            ui.add(
                                Label::new(
                                    RichText::new(format!(
                                        "Enh: {}",
                                        slot.required_enhancements.join(" / ")
                                    ))
                                    .size(10.5)
                                    .color(AqwPalette::CLASS_CYAN),
                                )
                                .wrap(),
                            );
                        }
                        ui.add(
                            Label::new(
                                RichText::new(&slot.notes)
                                    .size(10.5)
                                    .color(AqwPalette::TEXT_SECONDARY),
                            )
                            .wrap(),
                        );
                    });
                }
            });
        } else {
            section_header(ui, s.sec_consumables);
            aqw_card(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 5.0;

                if analysis.is_none() {
                    ui.add(
                        Label::new(
                            RichText::new(s.msg_sync_consumables)
                                .size(11.0)
                                .color(AqwPalette::TEXT_MUTED),
                        )
                        .wrap(),
                    );
                }

                if consumables.critical_taunt_missing {
                    let banner_frame = egui::Frame::new()
                        .fill(Color32::from_rgba_unmultiplied(150, 24, 24, 55))
                        .stroke(Stroke::new(1.2, AqwPalette::DANGER_RED))
                        .corner_radius(CornerRadius::same(3))
                        .inner_margin(Margin::symmetric(8, 6));
                    banner_frame.show(ui, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = vec2(6.0, 4.0);
                            let msg = if consumables.scroll_of_enrage_in_bank {
                                s.alert_taunt_in_bank
                            } else {
                                s.alert_taunt_missing
                            };
                            ui.add(
                                Label::new(
                                    RichText::new(msg)
                                        .size(11.0)
                                        .strong()
                                        .color(AqwPalette::DANGER_RED),
                                )
                                .wrap(),
                            );
                            if consumables.scroll_of_enrage_in_bank {
                                ui.add_enabled_ui(!bridge.is_busy(), |ui| {
                                    if aqw_primary_btn(ui, s.btn_unbank_scroll, 22.0).clicked() {
                                        actions::unbank_consumable(
                                            ctx,
                                            bot,
                                            Some(cat),
                                            bridge,
                                            state,
                                            "Scroll of Enrage".to_string(),
                                        );
                                    }
                                });
                            } else if aqw_secondary_btn(ui, "/join spellcraft", false, 21.0)
                                .clicked()
                            {
                                bot.spawn_flash_action(
                                    "joinMap",
                                    vec![
                                        FlashArg::from("spellcraft"),
                                        FlashArg::from("Enter"),
                                        FlashArg::from("Spawn"),
                                    ],
                                );
                            }
                        });
                    });
                }

                let busy = bridge.is_busy();
                for item in &consumables.items {
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = vec2(6.0, 3.0);
                        let (status_txt, status_col) = if analysis.is_none() {
                            (s.badge_unsynced.to_string(), AqwPalette::TEXT_MUTED)
                        } else {
                            match item.status {
                                ConsumableStockStatus::Ready => (
                                    format!("x{} {}", item.inv_qty, s.loc_inv),
                                    AqwPalette::ONLINE_GREEN,
                                ),
                                ConsumableStockStatus::LowStock => (
                                    format!("{} x{} {}", s.badge_low_inv, item.inv_qty, s.loc_inv),
                                    AqwPalette::LATENCY_YELLOW,
                                ),
                                ConsumableStockStatus::BankOnly => (
                                    format!("x{} {}", item.bank_qty, s.loc_bank),
                                    AqwPalette::LATENCY_YELLOW,
                                ),
                                ConsumableStockStatus::Missing => {
                                    (s.badge_missing.to_string(), AqwPalette::DANGER_RED)
                                }
                            }
                        };

                        war_pill(ui, &status_txt, status_col);
                        ui.label(
                            RichText::new(&item.name)
                                .size(11.5)
                                .strong()
                                .color(AqwPalette::TEXT_PRIMARY),
                        )
                        .on_hover_text(&item.note);
                        war_pill(ui, item.kind.label(), AqwPalette::TEXT_SECONDARY);

                        if analysis.is_some() && item.can_unbank {
                            ui.add_enabled_ui(!busy, |ui| {
                                if aqw_secondary_btn(ui, s.btn_unbank, false, 20.0)
                                    .on_hover_text(format!(
                                        "{} (x{} {})",
                                        item.name, item.bank_qty, s.loc_bank
                                    ))
                                    .clicked()
                                {
                                    actions::unbank_consumable(
                                        ctx,
                                        bot,
                                        Some(cat),
                                        bridge,
                                        state,
                                        item.name.clone(),
                                    );
                                }
                            });
                        }
                    });
                }
            });
        }
    });

    // Attack Pattern & Taunt Chart (`OSS-06`)
    if !comp.taunt_charts.is_empty() {
        section_header(ui, s.sec_taunt_chart);
        aqw_card(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 5.0;
            let chart_idx = state
                .selected_taunt_chart_idx
                .min(comp.taunt_charts.len().saturating_sub(1));
            state.selected_taunt_chart_idx = chart_idx;

            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(6.0, 4.0);
                if comp.taunt_charts.len() > 1 {
                    for (idx, chart) in comp.taunt_charts.iter().enumerate() {
                        let short_lbl = if chart.name.contains("2-Taunt") {
                            "2-Taunt Fast"
                        } else if chart.name.contains("3/4-Taunt") {
                            "3/4-Taunt Safe"
                        } else {
                            chart.name.as_str()
                        };
                        if aqw_secondary_btn(ui, short_lbl, idx == chart_idx, 22.0).clicked() {
                            state.selected_taunt_chart_idx = idx;
                        }
                    }
                } else {
                    ui.label(
                        RichText::new(&comp.taunt_charts[chart_idx].name)
                            .size(11.5)
                            .strong()
                            .color(AqwPalette::GOLD_SOFT),
                    );
                }

                if !wide_mode
                    && aqw_secondary_btn(ui, s.btn_expand_wide, false, 22.0)
                        .on_hover_text(s.tip_expand_wide)
                        .clicked()
                {
                    output.request_wide_mode = Some(true);
                }
            });

            let chart = &comp.taunt_charts[chart_idx];
            ui.add(
                Label::new(
                    RichText::new(&chart.notes)
                        .size(10.5)
                        .color(AqwPalette::TEXT_SECONDARY),
                )
                .wrap(),
            );

            ScrollArea::horizontal()
                .id_salt(("gf_ultra_taunt_chart", &lfg_key, chart_idx))
                .show(ui, |ui| {
                    Grid::new(("gf_ultra_taunt_grid", &lfg_key, chart_idx))
                        .striped(true)
                        .spacing(vec2(10.0, 5.0))
                        .show(ui, |ui| {
                            ui.label(
                                RichText::new("CUE")
                                    .size(10.0)
                                    .strong()
                                    .color(AqwPalette::GOLD_TEXT),
                            );
                            for col in &chart.columns {
                                ui.label(
                                    RichText::new(col)
                                        .size(10.5)
                                        .strong()
                                        .color(AqwPalette::GOLD_SOFT),
                                );
                            }
                            ui.end_row();

                            for row in &chart.rows {
                                war_pill(ui, row.cue.label(), cue_color(row.cue));
                                for (c_idx, cell) in row.cells.iter().enumerate() {
                                    let base_col = if c_idx == 0 {
                                        Color32::WHITE
                                    } else {
                                        AqwPalette::TEXT_PRIMARY
                                    };
                                    let (col, bold) = cell_text_color(cell, base_col);
                                    let mut rt = RichText::new(cell).size(10.5).color(col);
                                    if bold {
                                        rt = rt.strong();
                                    }
                                    ui.label(rt);
                                }
                                ui.end_row();
                            }
                        });
                });
        });
    }

    // 1-Click Copy LFG / SOS Callout (`OSS-11`)
    section_header(ui, s.sec_lfg_callout);
    aqw_card(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 5.0;
        let live_snap = bot.player_snapshot();
        let live_map_name = live_snap
            .map
            .split('-')
            .next()
            .map(str::trim)
            .filter(|m| !m.is_empty());
        let live_room_num = bot
            .state
            .room_number()
            .trim()
            .parse::<i64>()
            .ok()
            .or_else(|| {
                live_snap
                    .map
                    .split_once('-')
                    .and_then(|(_, r)| r.trim().parse::<i64>().ok())
            });
        let level = u16::try_from(live_snap.level)
            .ok()
            .filter(|&l| l > 0)
            .or_else(|| analysis.map(|a| a.enhancements.reference_level));

        let filled_snapshot = state
            .lfg_filled_slots
            .get(&lfg_key)
            .cloned()
            .unwrap_or_else(|| detect_default_filled_slots_for_slots(comp.slots, active_class));
        let variant_label = (!comp.is_default).then_some(comp.variant_name);
        let callout = format_lfg_callout_for_comp(
            &LfgCalloutInput {
                ultra,
                live_server: None,
                preferences: &state.preferences,
                live_map: live_map_name,
                live_room_id: live_room_num,
                active_class,
                level,
                filled_slots: &filled_snapshot,
            },
            comp.slots,
            variant_label,
        );

        aqw_inset_box(ui, |ui| {
            ui.add(
                Label::new(
                    RichText::new(&callout)
                        .monospace()
                        .size(10.5)
                        .color(AqwPalette::GOLD_SOFT),
                )
                .wrap(),
            );
        });

        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 4.0);
            if aqw_primary_btn(ui, s.btn_copy_lfg, 24.0).clicked() {
                ctx.copy_text(callout);
                bridge.push_toast(
                    ToastLevel::Success,
                    format!("{}: {}", s.btn_copy_lfg, ultra.name),
                );
            }
            if aqw_secondary_btn(ui, s.btn_reset_roles, false, 24.0).clicked() {
                state.lfg_filled_slots.insert(
                    lfg_key.clone(),
                    detect_default_filled_slots_for_slots(comp.slots, active_class),
                );
            }
        });
    });
}

#[allow(clippy::too_many_arguments)]
fn show_synergy_and_patcher(
    ui: &mut Ui,
    bot: &Arc<Bot>,
    catalog: Option<&GameCatalog>,
    bridge: &FlashBridge,
    analysis: Option<&AccountAnalysis>,
    all_tab_snapshots: &[Arc<NormalizedSnapshot>],
    state: &mut PanelState,
    wide_mode: bool,
    s: &Strings,
    output: &mut ShellOutput,
) {
    responsive_two_columns(ui, wide_mode, |ui, col| {
        if col == 0 {
            // Section 1: Universal .gbot Patcher
            section_header(ui, s.sec_gbot_patcher);
            aqw_card(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
                    for (role, label) in [
                        (RoleKey::Farm, s.role_farm),
                        (RoleKey::Solo, s.role_solo),
                        (RoleKey::Support, s.role_support),
                    ] {
                        if aqw_secondary_btn(ui, label, state.patch_role == role, 22.0).clicked() {
                            state.patch_role = role;
                        }
                    }
                });

                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
                    for (preset, label) in [
                        (PresetKey::All, s.goal_all_damage),
                        (PresetKey::Undead, "Undead"),
                        (PresetKey::Dragonkin, "Dragonkin"),
                        (PresetKey::Chaos, "Chaos"),
                        (PresetKey::Elemental, "Elemental"),
                        (PresetKey::Human, "Human"),
                        (PresetKey::ExpCp, s.goal_xp_cp),
                        (PresetKey::Rep, s.goal_reputation),
                        (PresetKey::Gold, s.goal_gold),
                    ] {
                        if aqw_secondary_btn(ui, label, state.patch_preset == preset, 22.0)
                            .clicked()
                        {
                            state.patch_preset = preset;
                        }
                    }
                });

                ui.add_space(4.0);
                aqw_checkbox(
                    ui,
                    &mut state.patch_auto_attach_boosts,
                    s.opt_auto_attach_boosts,
                );

                ui.add_space(6.0);
                if let (Some(cat), Some(data)) = (catalog, analysis) {
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = vec2(6.0, 4.0);
                        if aqw_primary_btn(ui, s.btn_patch_active_bot, 26.0).clicked() {
                            let cfg = bot.runner.config();
                            match cfg
                                .to_gbot_json()
                                .map_err(|e| e.to_string())
                                .and_then(|raw| {
                                    serde_json::from_str(&raw).map_err(|e| e.to_string())
                                }) {
                                Ok(raw_val) => apply_patch(
                                    bot,
                                    cat,
                                    data,
                                    state,
                                    bridge,
                                    &raw_val,
                                    "patched_active.gbot",
                                ),
                                Err(err) => bridge.set_error_message(err),
                            }
                        }

                        if aqw_secondary_btn(ui, s.btn_patch_file, false, 26.0).clicked() {
                            output.gbot_dialog_request = Some(GbotDialogRequest::PickForPatch);
                        }
                    });
                } else {
                    ui.add(
                        Label::new(
                            RichText::new(s.empty_sync_audit)
                                .size(12.0)
                                .color(AqwPalette::TEXT_SECONDARY),
                        )
                        .wrap(),
                    );
                }
            });
        } else {
            // Section 2: Multi-Account Synergy (Maid Coordinator)
            section_header(ui, s.sec_party_synergy);
            aqw_card(ui, |ui| {
                let Some(cat) = catalog else {
                    ui.label(RichText::new(s.catalog_error).color(AqwPalette::DANGER_RED));
                    return;
                };

                if all_tab_snapshots.len() < 2 {
                    ui.add(
                        Label::new(
                            RichText::new(s.empty_party_sync)
                                .size(12.0)
                                .color(AqwPalette::TEXT_SECONDARY),
                        )
                        .wrap(),
                    );
                    ui.add_space(4.0);
                    if aqw_secondary_btn(ui, s.title_maid, false, 24.0).clicked() {
                        output.switch_panel = Some(RailPanel::Maid);
                    }
                    return;
                }

                let active_ultra = cat
                    .ultras
                    .ultras
                    .iter()
                    .find(|u| u.id == state.selected_ultra_id)
                    .or_else(|| cat.ultras.ultras.first());
                let active_variant_id = active_ultra
                    .and_then(|u| state.selected_ultra_variants.get(&u.id).map(String::as_str));
                let active_comp = active_ultra.map(|u| resolve_ultra_variant(u, active_variant_id));

                if let (Some(u), Some(comp)) = (active_ultra, &active_comp) {
                    aqw_checkbox(
                        ui,
                        &mut state.synergy_match_active_ultra,
                        s.opt_match_active_ultra,
                    );
                    if state.synergy_match_active_ultra {
                        ui.label(
                            RichText::new(format!("{} · {}", u.name, comp.variant_name))
                                .size(10.5)
                                .color(AqwPalette::GOLD_SOFT),
                        );
                    }
                    ui.add_space(4.0);
                }

                let strategy_key = if state.synergy_match_active_ultra {
                    active_ultra
                        .zip(active_comp.as_ref())
                        .map(|(u, c)| format!("{}::{}", u.id, c.variant_id.unwrap_or("default")))
                        .unwrap_or_default()
                } else {
                    "standard".to_string()
                };
                let mut cache_key: Vec<(String, String)> = all_tab_snapshots
                    .iter()
                    .map(|snap| (snap.username.clone(), snap.captured_at.clone()))
                    .collect();
                cache_key.push(("__ultra_strategy__".to_string(), strategy_key));
                let needs_recompute = state
                    .cached_synergy
                    .as_ref()
                    .is_none_or(|(key, _)| *key != cache_key);
                let plan_result = if needs_recompute {
                    let owned_snaps: Vec<NormalizedSnapshot> =
                        all_tab_snapshots.iter().map(|s| (**s).clone()).collect();
                    let computed = if state.synergy_match_active_ultra
                        && let Some(comp) = active_comp.as_ref()
                    {
                        plan_synergy_for_ultra_slots(&owned_snaps, cat, comp.slots)
                    } else {
                        plan_synergy(&owned_snaps, cat)
                    };
                    match computed {
                        Ok(plan) => {
                            state.cached_synergy = Some((cache_key, plan));
                            Ok(())
                        }
                        Err(err) => {
                            state.cached_synergy = None;
                            Err(err.to_string())
                        }
                    }
                } else {
                    Ok(())
                };

                match plan_result.and_then(|()| {
                    state
                        .cached_synergy
                        .as_ref()
                        .map(|(_, plan)| plan)
                        .ok_or_else(|| "Synergy plan unavailable.".to_string())
                }) {
                    Ok(plan) => {
                        kv_row(ui, s.lbl_leader, &plan.leader, AqwPalette::GOLD_SOFT);
                        let covered = if plan.ultra_quartet.covered.is_empty() {
                            "-".to_string()
                        } else {
                            plan.ultra_quartet.covered.join(", ")
                        };
                        kv_row(ui, s.lbl_ultra_covered, &covered, AqwPalette::ONLINE_GREEN);
                        let missing = if plan.ultra_quartet.missing_team_wide.is_empty() {
                            s.val_none.to_string()
                        } else {
                            plan.ultra_quartet.missing_team_wide.join(", ")
                        };
                        kv_row(
                            ui,
                            s.lbl_ultra_missing,
                            &missing,
                            if plan.ultra_quartet.missing_team_wide.is_empty() {
                                AqwPalette::ONLINE_GREEN
                            } else {
                                AqwPalette::LATENCY_YELLOW
                            },
                        );

                        ui.add_space(4.0);
                        for a in &plan.assignments {
                            kv_row(
                                ui,
                                &format!("{} (Lv {})", a.username, a.level),
                                a.assigned_class.as_deref().unwrap_or("Flex"),
                                Color32::WHITE,
                            );
                        }

                        if !plan.maid_configs.is_empty() {
                            ui.add_space(6.0);
                            ui.horizontal_wrapped(|ui| {
                                if aqw_primary_btn(ui, s.btn_apply_maid_party, 26.0).clicked() {
                                    for m in &plan.maid_configs {
                                        output
                                            .apply_maid_configs
                                            .push((m.username.clone(), m.config.clone()));
                                    }
                                }
                                help_tooltip(ui, s.tip_maid_party);
                            });
                        }

                        // Progression Split recommendations
                        section_header(ui, s.sec_split);
                        if plan.ultra_quartet.split_recommendations.is_empty() {
                            ui.add(
                                Label::new(
                                    RichText::new(s.split_none)
                                        .size(12.0)
                                        .color(AqwPalette::ONLINE_GREEN),
                                )
                                .wrap(),
                            );
                        } else {
                            ui.spacing_mut().item_spacing.y = 5.0;
                            for rec in &plan.ultra_quartet.split_recommendations {
                                aqw_inset_box(ui, |ui| {
                                    kv_row(
                                        ui,
                                        &rec.username,
                                        &rec.target_class,
                                        AqwPalette::GOLD_SOFT,
                                    );
                                    ui.add(
                                        Label::new(
                                            RichText::new(&rec.reason)
                                                .size(11.5)
                                                .color(AqwPalette::TEXT_SECONDARY),
                                        )
                                        .wrap(),
                                    );
                                });
                            }
                        }
                    }
                    Err(err) => {
                        ui.label(RichText::new(err).color(AqwPalette::DANGER_RED));
                    }
                }
            });
        }
    });
}

pub(crate) fn apply_patch(
    bot: &Arc<Bot>,
    cat: &GameCatalog,
    data: &AccountAnalysis,
    state: &PanelState,
    bridge: &FlashBridge,
    raw_val: &serde_json::Value,
    name: &str,
) {
    let ctx = BotAdaptContext {
        catalog: cat,
        snapshot: &data.snapshot,
        preferences: &state.preferences,
        loadouts: &data.loadouts,
        role: Some(state.patch_role),
        preset_key: Some(state.patch_preset),
        class_override: None,
        combat_mode: Some(state.preferences.combat_mode),
        auto_attach_boosts: state.patch_auto_attach_boosts,
    };
    match patch_gbot(raw_val, &ctx) {
        Ok(compiled) => match serde_json::to_string_pretty(&compiled.gbot) {
            Ok(pretty) => {
                match crate::gbot_gate::prepare_and_load_gbot_str(bot, name, &pretty, None) {
                    Ok(prepared) => {
                        let mut msg = format!(
                            "Patched `{name}` ({}) and loaded into Bot.",
                            compiled.summary.chosen_class.as_deref().unwrap_or("keep")
                        );
                        if let Some(note) = prepared.status_note() {
                            msg.push_str(&format!(" [{note}]"));
                        }
                        if !compiled.summary.sanitized_replacements.is_empty() {
                            msg.push_str(&format!(
                                " [{}]",
                                compiled.summary.sanitized_replacements.join("; ")
                            ));
                        }
                        bridge.set_ready_message(msg);
                    }
                    Err(err) => bridge.set_error_message(err),
                }
            }
            Err(err) => bridge.set_error_message(err.to_string()),
        },
        Err(err) => bridge.set_error_message(err.to_string()),
    }
}
