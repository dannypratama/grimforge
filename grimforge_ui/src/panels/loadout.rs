//! Loadout panel: Target Goal & Role Presets, AC-only Auto-Bank, Auto-Match Map Race,
//! Computed Boost Stack (Inventory & Bank), Prepare & Equip pipeline, Enhancement Advisor,
//! Locked Forge Roadmap, Outdated Classes, and 4-slot Auto-Enhance.
//!
//! Adapts cleanly between Compact (`480px`) single-column and Wide (`760px`) 2-column layouts.

use crate::ShellOutput;
use crate::actions;
use crate::bridge::{AccountAnalysis, FlashBridge};
use crate::i18n::Strings;
use crate::panels::{OptionsSubTab, PanelState};
use crate::theme::{
    AqwPalette, aqw_card, aqw_checkbox, aqw_inset_box, aqw_primary_btn, aqw_secondary_btn,
    help_tooltip, kv_row, responsive_two_columns, section_header,
};
use egui::{Color32, Context, Label, RichText, Ui, vec2};
use grimforge_core::{
    CombatMode, EnhanceableSlot, GameCatalog, GearReadiness, GearSlot, ItemLocation, PresetKey,
    RoleKey, compute_bag_breakdown,
};
use grimlite_bot::Bot;
use grimlite_bot::host::FlashArg;
use std::sync::Arc;

fn preset_label(key: PresetKey, s: &Strings) -> &'static str {
    match key {
        PresetKey::All => s.goal_all_damage,
        PresetKey::Undead => "Undead",
        PresetKey::Dragonkin => "Dragonkin",
        PresetKey::Chaos => "Chaos",
        PresetKey::Elemental => "Elemental",
        PresetKey::Human => "Human",
        PresetKey::ExpCp => s.goal_xp_cp,
        PresetKey::Rep => s.goal_reputation,
        PresetKey::Gold => s.goal_gold,
    }
}

fn slot_name(slot: GearSlot) -> &'static str {
    match slot {
        GearSlot::Weapon => "Weapon",
        GearSlot::Armor => "Armor",
        GearSlot::Helm => "Helm",
        GearSlot::Cape => "Cape",
        GearSlot::Pet => "Pet",
    }
}

fn enh_slot_name(slot: EnhanceableSlot) -> &'static str {
    match slot {
        EnhanceableSlot::Class => "Class",
        EnhanceableSlot::Weapon => "Weapon",
        EnhanceableSlot::Helm => "Helm",
        EnhanceableSlot::Cape => "Cape",
    }
}

fn loc_name(loc: ItemLocation, s: &Strings) -> &'static str {
    match loc {
        ItemLocation::Inventory => s.loc_inv,
        ItemLocation::Bank => s.loc_bank,
        ItemLocation::House => s.loc_house,
    }
}

fn fmt_pct(mult: f64) -> String {
    let pct = ((mult - 1.0) * 1000.0).round() / 10.0;
    if pct > 0.0 {
        format!("+{pct}%")
    } else {
        "0%".to_string()
    }
}

#[allow(clippy::too_many_arguments)]
pub fn show(
    ctx: &Context,
    ui: &mut Ui,
    bot: &Arc<Bot>,
    catalog: Option<&Arc<GameCatalog>>,
    bridge: &FlashBridge,
    analysis: Option<&Arc<AccountAnalysis>>,
    state: &mut PanelState,
    wide: bool,
    s: &Strings,
    output: &mut ShellOutput,
) {
    let snap = bot.player_snapshot();

    if !snap.logged_in && analysis.is_none() {
        aqw_card(ui, |ui| {
            ui.add(
                Label::new(
                    RichText::new(s.empty_login_loadout)
                        .size(12.0)
                        .color(AqwPalette::TEXT_SECONDARY),
                )
                .wrap(),
            );
        });
        return;
    }

    let Some(data) = analysis else {
        aqw_card(ui, |ui| {
            let msg = if bridge.is_busy() {
                s.lbl_auto_sync
            } else {
                s.empty_sync_loadout
            };
            ui.add(
                Label::new(
                    RichText::new(msg)
                        .size(12.0)
                        .color(AqwPalette::TEXT_SECONDARY),
                )
                .wrap(),
            );
        });
        return;
    };

    let busy = bridge.is_busy();

    // Compact Account Settings summary bar (SSOT lives in Options -> GrimForge)
    aqw_card(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(8.0, 4.0);
            let server = if state.preferences.preferred_server.trim().is_empty() {
                "Artix"
            } else {
                state.preferences.preferred_server.as_str()
            };
            let unlocked_forge_count = data.enhancements.unlocked_forge.len();
            ui.label(
                RichText::new(format!(
                    "{} {}  ·  {}: {}/19  ·  {}: {}",
                    s.lbl_preferred_server,
                    server,
                    s.lbl_forge_short,
                    unlocked_forge_count,
                    s.lbl_pinned_short,
                    state.preferences.pinned_items.len(),
                ))
                .size(11.0)
                .color(AqwPalette::TEXT_SECONDARY),
            );
            if aqw_secondary_btn(ui, s.btn_open_account_settings, false, 21.0).clicked() {
                output.switch_options_sub_tab = Some(OptionsSubTab::GrimForge);
            }
        });
    });

    responsive_two_columns(ui, wide, |ui, col| {
        if col == 0 {
            // Left column: Target Goal & Role Preset + Computed Boost Stack + Boost Gear to Enhance
            section_header(ui, s.sec_role_goal);
            aqw_card(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
                    for key in PresetKey::ALL {
                        let active = state.selected_role.is_none() && state.selected_preset == key;
                        if aqw_secondary_btn(ui, preset_label(key, s), active, 24.0).clicked() {
                            state.selected_role = None;
                            state.selected_preset = key;
                        }
                    }
                });

                ui.add_space(6.0);
                ui.label(
                    RichText::new(s.lbl_role_preset)
                        .size(11.5)
                        .color(AqwPalette::TEXT_MUTED),
                );
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(5.0, 4.0);
                    for (role, label) in [
                        (RoleKey::Farm, s.role_farm),
                        (RoleKey::Solo, s.role_solo),
                        (RoleKey::Support, s.role_support),
                    ] {
                        let active = state.selected_role == Some(role);
                        let cls_hint = data
                            .loadouts
                            .role_presets
                            .get(&role)
                            .and_then(|p| p.class_name.as_deref());
                        let btn_text = match cls_hint {
                            Some(cls) => format!("{label}: {cls}"),
                            None => label.to_string(),
                        };
                        if aqw_secondary_btn(ui, &btn_text, active, 24.0).clicked() {
                            state.selected_role = if active { None } else { Some(role) };
                        }
                    }
                });

                ui.add_space(6.0);
                let mut prefs_changed = false;
                let bag = compute_bag_breakdown(&data.snapshot, &data.loadouts.protection_policy);
                let sweep_count = bag.ac_bankable_candidates.len();
                if sweep_count == 0 {
                    state.sweep_ac_confirm_pending = false;
                }

                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(6.0, 4.0);
                    prefs_changed |= aqw_checkbox(
                        ui,
                        &mut state.preferences.loadout_policy.allow_auto_bank,
                        s.opt_allow_auto_bank,
                    )
                    .changed();
                    help_tooltip(ui, s.tip_auto_bank);
                    ui.add_enabled_ui(!busy && sweep_count > 0, |ui| {
                        if state.sweep_ac_confirm_pending {
                            let confirm_lbl = format!("{} ({sweep_count})?", s.btn_confirm_sweep);
                            if aqw_secondary_btn(ui, &confirm_lbl, true, 22.0)
                                .on_hover_text(s.tip_confirm_sweep)
                                .clicked()
                            {
                                state.sweep_ac_confirm_pending = false;
                                actions::sweep_unprotected_ac(
                                    ctx,
                                    bot,
                                    catalog,
                                    bridge,
                                    state,
                                    bag.ac_bankable_candidates,
                                );
                            }
                            if aqw_secondary_btn(ui, s.btn_cancel, false, 22.0).clicked() {
                                state.sweep_ac_confirm_pending = false;
                            }
                        } else {
                            let lbl = format!("{} ({sweep_count})", s.btn_sweep_ac_short);
                            if aqw_secondary_btn(ui, &lbl, false, 22.0)
                                .on_hover_text(s.tip_sweep_ac)
                                .clicked()
                            {
                                state.sweep_ac_confirm_pending = true;
                            }
                        }
                    });
                });

                ui.horizontal_wrapped(|ui| {
                    prefs_changed |= aqw_checkbox(
                        ui,
                        &mut state.preferences.loadout_policy.auto_close_bank_after_sync,
                        s.opt_auto_close_bank,
                    )
                    .changed();
                    help_tooltip(ui, s.tip_auto_close_bank);
                });

                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(6.0, 4.0);
                    prefs_changed |= aqw_checkbox(
                        ui,
                        &mut state.preferences.loadout_policy.auto_match_map_race,
                        s.opt_auto_match_race,
                    )
                    .changed();
                    ui.add_enabled_ui(!busy, |ui| {
                        if aqw_secondary_btn(ui, s.btn_match_race_now, false, 22.0).clicked() {
                            actions::match_race(ctx, bot, bridge, state, data);
                        }
                    });
                });

                if prefs_changed && let Some(cat) = catalog {
                    bridge.recompute_with_preferences(cat, &state.preferences);
                }
            });

            // Computed Boost Stack (Inventory & Bank)
            let active_preset = actions::active_preset(data, state);
            section_header(ui, s.sec_solved_stack);
            aqw_card(ui, |ui| {
                if let Some(preset) = active_preset {
                    let m = preset.effective_multipliers;
                    ui.label(
                        RichText::new(s.lbl_five_slot_stack)
                            .size(10.5)
                            .color(AqwPalette::TEXT_MUTED),
                    );
                    kv_row(
                        ui,
                        s.lbl_effective_stack,
                        &format!(
                            "DMG {} | XP {} | CP {} | Rep {} | Gold {}",
                            fmt_pct(m.damage),
                            fmt_pct(m.exp),
                            fmt_pct(m.cp),
                            fmt_pct(m.rep),
                            fmt_pct(m.gold)
                        ),
                        AqwPalette::ONLINE_GREEN,
                    );
                    if let Some(cls) = &preset.class_name {
                        kv_row(ui, "Class", cls, AqwPalette::CLASS_CYAN);
                    }
                    for slot in GearSlot::ALL {
                        if let Some(sel) = preset.slots.get(&slot) {
                            let loc = loc_name(sel.location, s);
                            let (status_badge, status_color) = match &sel.readiness {
                                GearReadiness::Ready => {
                                    (s.lbl_ready.to_string(), AqwPalette::ONLINE_GREEN)
                                }
                                GearReadiness::NeedsAutoEnhance {
                                    target_enhancement,
                                    estimated_gold,
                                    ..
                                } => (
                                    format!(
                                        "{} {target_enhancement} (~{estimated_gold}g)",
                                        s.lbl_auto_enhance_to
                                    ),
                                    AqwPalette::LATENCY_YELLOW,
                                ),
                                GearReadiness::ManualEnhanceRequired {
                                    target_enhancement, ..
                                } => (
                                    format!("{} ({target_enhancement})", s.lbl_manual_enhance),
                                    AqwPalette::DANGER_RED,
                                ),
                            };
                            aqw_inset_box(ui, |ui| {
                                ui.spacing_mut().item_spacing.y = 3.0;
                                kv_row(
                                    ui,
                                    slot_name(slot),
                                    &format!("{} ({loc}) [{}]", sel.name, sel.boost_summary),
                                    AqwPalette::GOLD_SOFT,
                                );
                                ui.horizontal_wrapped(|ui| {
                                    ui.spacing_mut().item_spacing = vec2(5.0, 3.0);
                                    ui.label(
                                        RichText::new(&status_badge).size(11.0).color(status_color),
                                    );
                                    match &sel.readiness {
                                        GearReadiness::Ready => {}
                                        GearReadiness::NeedsAutoEnhance { shop_id, .. } => {
                                            ui.add_enabled_ui(!busy, |ui| {
                                                if aqw_secondary_btn(
                                                    ui,
                                                    s.btn_equip_without_enh,
                                                    false,
                                                    21.0,
                                                )
                                                .clicked()
                                                {
                                                    actions::force_equip_item(
                                                        ctx,
                                                        bot,
                                                        bridge,
                                                        state,
                                                        data,
                                                        sel.name.clone(),
                                                    );
                                                }
                                                if aqw_secondary_btn(
                                                    ui,
                                                    &format!("{} #{shop_id}", s.btn_open_shop),
                                                    false,
                                                    21.0,
                                                )
                                                .clicked()
                                                {
                                                    bot.spawn_flash_action(
                                                        "loadShop",
                                                        vec![FlashArg::from(*shop_id as i32)],
                                                    );
                                                }
                                            });
                                        }
                                        GearReadiness::ManualEnhanceRequired {
                                            shop_id,
                                            reason,
                                            ..
                                        } => {
                                            ui.add(
                                                Label::new(
                                                    RichText::new(reason)
                                                        .size(10.5)
                                                        .color(AqwPalette::TEXT_SECONDARY),
                                                )
                                                .wrap(),
                                            );
                                            ui.add_enabled_ui(!busy, |ui| {
                                                if aqw_secondary_btn(
                                                    ui,
                                                    s.btn_equip_without_enh,
                                                    false,
                                                    21.0,
                                                )
                                                .clicked()
                                                {
                                                    actions::force_equip_item(
                                                        ctx,
                                                        bot,
                                                        bridge,
                                                        state,
                                                        data,
                                                        sel.name.clone(),
                                                    );
                                                }
                                                if let Some(sid) = shop_id {
                                                    if aqw_secondary_btn(
                                                        ui,
                                                        &format!("{} #{sid}", s.btn_open_shop),
                                                        false,
                                                        21.0,
                                                    )
                                                    .clicked()
                                                    {
                                                        bot.spawn_flash_action(
                                                            "loadShop",
                                                            vec![FlashArg::from(*sid as i32)],
                                                        );
                                                    }
                                                } else if aqw_secondary_btn(
                                                    ui,
                                                    "/join forge",
                                                    false,
                                                    21.0,
                                                )
                                                .clicked()
                                                {
                                                    bot.spawn_flash_action(
                                                        "joinMap",
                                                        vec![
                                                            FlashArg::from("forge"),
                                                            FlashArg::from("Enter"),
                                                            FlashArg::from("Spawn"),
                                                        ],
                                                    );
                                                }
                                            });
                                        }
                                    }
                                });
                            });
                        }
                    }
                    ui.add_space(6.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.add_enabled_ui(!busy, |ui| {
                            if aqw_primary_btn(ui, s.btn_equip_loadout, 26.0).clicked() {
                                actions::equip_loadout(ctx, bot, bridge, state, data);
                            }
                        });
                        help_tooltip(ui, s.tip_prepare_equip);
                    });
                }
            });

            // Boost gear needing enhancement (1-click Enhance All or per-item Enhance / Open Shop)
            if !data.loadouts.needs_enhancement_first.is_empty() {
                section_header(ui, s.sec_blocked_gear);
                aqw_card(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 5.0;
                    let batch_boost_steps: Vec<_> = data
                        .loadouts
                        .needs_enhancement_first
                        .iter()
                        .filter(|item| item.verified && item.shop_id.is_some())
                        .map(|item| item.to_enhancement_step())
                        .collect();
                    if batch_boost_steps.len() >= 2 && catalog.is_some() {
                        let est_gold: i64 = batch_boost_steps
                            .iter()
                            .filter_map(|st| st.estimated_gold)
                            .sum();
                        let btn_lbl = format!(
                            "{} ({}, ~{}g)",
                            s.btn_enhance_all,
                            batch_boost_steps.len(),
                            est_gold
                        );
                        ui.add_enabled_ui(!busy, |ui| {
                            if aqw_primary_btn(ui, &btn_lbl, 23.0).clicked() {
                                actions::enhance_batch_items(
                                    ctx,
                                    bot,
                                    catalog,
                                    bridge,
                                    state,
                                    data,
                                    batch_boost_steps,
                                );
                            }
                        });
                    }
                    for item in data.loadouts.needs_enhancement_first.iter().take(6) {
                        let loc = loc_name(item.location, s);
                        aqw_inset_box(ui, |ui| {
                            ui.spacing_mut().item_spacing.y = 3.0;
                            ui.horizontal_wrapped(|ui| {
                                ui.spacing_mut().item_spacing = vec2(6.0, 3.0);
                                ui.label(
                                    RichText::new(format!("{} ({loc})", item.name))
                                        .size(11.5)
                                        .strong()
                                        .color(Color32::WHITE),
                                );
                                ui.add_enabled_ui(!busy, |ui| {
                                    if item.verified && item.shop_id.is_some() && catalog.is_some()
                                    {
                                        if aqw_secondary_btn(ui, s.btn_enhance_one, false, 21.0)
                                            .clicked()
                                        {
                                            actions::enhance_single_item(
                                                ctx,
                                                bot,
                                                catalog,
                                                bridge,
                                                state,
                                                data,
                                                item.to_enhancement_step(),
                                            );
                                        }
                                    } else if let Some(sid) = item.shop_id
                                        && aqw_secondary_btn(ui, s.btn_open_shop, false, 21.0)
                                            .clicked()
                                    {
                                        bot.spawn_flash_action(
                                            "loadShop",
                                            vec![FlashArg::from(sid as i32)],
                                        );
                                    }
                                });
                            });
                            ui.add(
                                Label::new(
                                    RichText::new(format!(
                                        "{} · EnhLvl {}/{} -> {}",
                                        item.boost_summary,
                                        item.current_enh_level,
                                        item.reference_level,
                                        item.target_enhancement
                                    ))
                                    .size(11.0)
                                    .color(AqwPalette::LATENCY_YELLOW),
                                )
                                .wrap(),
                            );
                        });
                    }
                });
            }
        } else {
            // Right column: Enhancement Advisor + Forge Roadmap + Outdated Classes
            section_header(ui, s.sec_enh_advisor);
            aqw_card(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(5.0, 4.0);
                    ui.label(
                        RichText::new(s.lbl_combat_mode)
                            .size(11.5)
                            .strong()
                            .color(AqwPalette::GOLD_TEXT),
                    );
                    for (mode, label) in [
                        (CombatMode::Farm, s.role_farm),
                        (CombatMode::Solo, s.role_solo),
                        (CombatMode::Ultra, "Ultra"),
                    ] {
                        let active = state.preferences.combat_mode == mode;
                        if aqw_secondary_btn(ui, label, active, 22.0).clicked() && !active {
                            state.preferences.combat_mode = mode;
                            if let Some(cat) = catalog {
                                bridge.recompute_with_preferences(cat, &state.preferences);
                            }
                        }
                    }
                    help_tooltip(ui, s.tip_forge_guard);
                });
                ui.add_space(3.0);
                ui.add(
                    Label::new(
                        RichText::new(&data.enhancements.recipe_label)
                            .size(11.5)
                            .color(AqwPalette::GOLD_SOFT),
                    )
                    .wrap(),
                );
                ui.add_space(3.0);
                for step in &data.enhancements.steps {
                    let needs = step.needs_level_upgrade || step.needs_pattern_change;
                    let color = if step.protected_forge {
                        AqwPalette::XP_PURPLE
                    } else if needs {
                        AqwPalette::LATENCY_YELLOW
                    } else {
                        AqwPalette::ONLINE_GREEN
                    };
                    let right_text = if step.protected_forge {
                        format!(
                            "{} ({}) Lv {}",
                            step.target_enhancement, s.lbl_forge_protected, step.current_level
                        )
                    } else {
                        format!(
                            "{} Lv {} -> {} Lv {}",
                            step.current_special
                                .as_deref()
                                .unwrap_or(&step.current_pattern),
                            step.current_level,
                            step.target_enhancement,
                            step.target_level
                        )
                    };
                    kv_row(
                        ui,
                        &format!("{} ({})", enh_slot_name(step.slot), step.item_name),
                        &right_text,
                        color,
                    );
                }

                ui.add_space(6.0);
                if catalog.is_some() {
                    ui.add_enabled_ui(!busy, |ui| {
                        if aqw_primary_btn(ui, s.btn_auto_enhance_all, 26.0).clicked() {
                            actions::auto_enhance(ctx, bot, catalog, bridge, state, data);
                        }
                    });
                }
            });

            // Forge Roadmap (Locked Upgrades)
            section_header(ui, s.sec_forge_roadmap);
            aqw_card(ui, |ui| {
                if data.enhancements.locked_forge_upgrades.is_empty() {
                    ui.add(
                        Label::new(
                            RichText::new(s.forge_none)
                                .size(12.0)
                                .color(AqwPalette::ONLINE_GREEN),
                        )
                        .wrap(),
                    );
                } else {
                    ui.spacing_mut().item_spacing.y = 5.0;
                    let mut sorted_upgrades: Vec<_> =
                        data.enhancements.locked_forge_upgrades.iter().collect();
                    sorted_upgrades.sort_by(|a, b| {
                        enh_slot_name(a.slot)
                            .to_ascii_lowercase()
                            .cmp(&enh_slot_name(b.slot).to_ascii_lowercase())
                            .then_with(|| {
                                a.enhancement
                                    .to_ascii_lowercase()
                                    .cmp(&b.enhancement.to_ascii_lowercase())
                            })
                    });
                    let mut last_slot: Option<&str> = None;
                    for upg in sorted_upgrades {
                        let slot_lbl = enh_slot_name(upg.slot);
                        if last_slot != Some(slot_lbl) {
                            if last_slot.is_some() {
                                ui.add_space(3.0);
                            }
                            section_header(ui, slot_lbl);
                            last_slot = Some(slot_lbl);
                        }
                        aqw_inset_box(ui, |ui| {
                            ui.spacing_mut().item_spacing.y = 2.0;
                            kv_row(
                                ui,
                                &format!("{} · {}", enh_slot_name(upg.slot), upg.enhancement),
                                &format!("{} {}", s.lbl_needs_rank, upg.min_blacksmithing_rank),
                                AqwPalette::XP_PURPLE,
                            );
                            ui.add(
                                Label::new(
                                    RichText::new(&upg.summary)
                                        .size(11.5)
                                        .color(AqwPalette::TEXT_SECONDARY),
                                )
                                .wrap(),
                            );
                        });
                    }
                }
            });

            // Owned Classes Behind on Enhancement (1-click Enhance All or per-class Enhance)
            if !data.enhancements.outdated_owned_classes.is_empty() {
                section_header(ui, s.sec_outdated_classes);
                aqw_card(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 5.0;
                    let batch_class_steps: Vec<_> = data
                        .enhancements
                        .outdated_owned_classes
                        .iter()
                        .filter(|cls| cls.verified && cls.shop_id.is_some())
                        .map(|cls| cls.to_enhancement_step())
                        .collect();
                    if batch_class_steps.len() >= 2 && catalog.is_some() {
                        let est_gold: i64 = batch_class_steps
                            .iter()
                            .filter_map(|st| st.estimated_gold)
                            .sum();
                        let btn_lbl = format!(
                            "{} ({}, ~{}g)",
                            s.btn_enhance_all,
                            batch_class_steps.len(),
                            est_gold
                        );
                        ui.add_enabled_ui(!busy, |ui| {
                            if aqw_primary_btn(ui, &btn_lbl, 23.0).clicked() {
                                actions::enhance_batch_items(
                                    ctx,
                                    bot,
                                    catalog,
                                    bridge,
                                    state,
                                    data,
                                    batch_class_steps,
                                );
                            }
                        });
                    }
                    let mut sorted_outdated: Vec<_> =
                        data.enhancements.outdated_owned_classes.iter().collect();
                    sorted_outdated.sort_by(|a, b| {
                        a.name
                            .to_ascii_lowercase()
                            .cmp(&b.name.to_ascii_lowercase())
                    });
                    for cls in sorted_outdated {
                        let loc = loc_name(cls.location, s);
                        aqw_inset_box(ui, |ui| {
                            ui.spacing_mut().item_spacing.y = 3.0;
                            ui.horizontal_wrapped(|ui| {
                                ui.spacing_mut().item_spacing = vec2(6.0, 3.0);
                                ui.label(
                                    RichText::new(format!("{} ({loc})", cls.name))
                                        .size(11.5)
                                        .strong()
                                        .color(Color32::WHITE),
                                );
                                ui.add_enabled_ui(!busy, |ui| {
                                    if cls.verified && cls.shop_id.is_some() && catalog.is_some() {
                                        if aqw_secondary_btn(ui, s.btn_enhance_one, false, 21.0)
                                            .clicked()
                                        {
                                            actions::enhance_single_item(
                                                ctx,
                                                bot,
                                                catalog,
                                                bridge,
                                                state,
                                                data,
                                                cls.to_enhancement_step(),
                                            );
                                        }
                                    } else if let Some(sid) = cls.shop_id
                                        && aqw_secondary_btn(ui, s.btn_open_shop, false, 21.0)
                                            .clicked()
                                    {
                                        bot.spawn_flash_action(
                                            "loadShop",
                                            vec![FlashArg::from(sid as i32)],
                                        );
                                    }
                                });
                            });
                            ui.add(
                                Label::new(
                                    RichText::new(format!(
                                        "{} Lv {} -> {} Lv {} (-{})",
                                        cls.current_pattern,
                                        cls.current_level,
                                        cls.target_pattern,
                                        cls.target_level,
                                        cls.level_gap
                                    ))
                                    .size(11.0)
                                    .color(AqwPalette::LATENCY_YELLOW),
                                )
                                .wrap(),
                            );
                        });
                    }
                });
            }
        }
    });
}
