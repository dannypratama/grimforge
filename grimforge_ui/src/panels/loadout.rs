//! Loadout panel: Target Goal & Role Presets, AC-only Auto-Bank, Auto-Match Map Race,
//! Computed Boost Stack (Inventory & Bank), EnhLvl Safety Guard, Enhancement Advisor,
//! Locked Forge Roadmap, Outdated Classes, and 4-slot Auto-Enhance.

use crate::actions;
use crate::bridge::{AccountAnalysis, FlashBridge};
use crate::i18n::Strings;
use crate::panels::PanelState;
use crate::theme::{
    AqwPalette, aqw_card, aqw_checkbox, aqw_inset_box, aqw_primary_button, aqw_secondary_button,
    help_tooltip, kv_row, section_header,
};
use egui::{Color32, Context, Label, RichText, Ui, vec2};
use grimforge_core::{
    CombatMode, EnhanceableSlot, GameCatalog, GearReadiness, GearSlot, PresetKey, RoleKey,
    compute_bag_breakdown,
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
    s: &Strings,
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
    // Target Goal & Role Preset
    section_header(ui, s.sec_role_goal);
    aqw_card(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
            for key in PresetKey::ALL {
                let active = state.selected_role.is_none() && state.selected_preset == key;
                if aqw_secondary_button(ui, preset_label(key, s), active, vec2(96.0, 24.0))
                    .clicked()
                {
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
            ui.spacing_mut().item_spacing = vec2(6.0, 4.0);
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
                if aqw_secondary_button(ui, &btn_text, active, vec2(128.0, 24.0)).clicked() {
                    state.selected_role = if active { None } else { Some(role) };
                }
            }
        });

        ui.add_space(6.0);
        let mut prefs_changed = false;
        ui.horizontal(|ui| {
            prefs_changed |= aqw_checkbox(
                ui,
                &mut state.preferences.loadout_policy.allow_auto_bank,
                s.opt_allow_auto_bank,
            )
            .changed();
            help_tooltip(ui, s.tip_auto_bank);
            let bag = compute_bag_breakdown(&data.snapshot, &data.loadouts.protection_policy);
            let sweep_count = bag.ac_bankable_candidates.len();
            if sweep_count == 0 {
                state.sweep_ac_confirm_pending = false;
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add_enabled_ui(!busy && sweep_count > 0, |ui| {
                    if state.sweep_ac_confirm_pending {
                        if aqw_secondary_button(ui, "Cancel", false, vec2(56.0, 22.0)).clicked() {
                            state.sweep_ac_confirm_pending = false;
                        }
                        let confirm_lbl = format!("Confirm ({sweep_count})?");
                        if aqw_secondary_button(ui, &confirm_lbl, true, vec2(96.0, 22.0))
                            .on_hover_text(
                                "Confirm moving unprotected, unequipped AC items into Bank.",
                            )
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
                    } else {
                        let lbl = format!("Sweep {sweep_count} AC");
                        if aqw_secondary_button(ui, &lbl, false, vec2(106.0, 22.0))
                            .on_hover_text(
                                "Move unprotected, unequipped AC items to Bank (asks for confirmation first).",
                            )
                            .clicked()
                        {
                            state.sweep_ac_confirm_pending = true;
                        }
                    }
                });
            });
        });
        ui.horizontal(|ui| {
            prefs_changed |= aqw_checkbox(
                ui,
                &mut state.preferences.loadout_policy.auto_close_bank_after_sync,
                s.opt_auto_close_bank,
            )
            .changed();
            help_tooltip(ui, s.tip_auto_close_bank);
        });
        ui.horizontal(|ui| {
            prefs_changed |= aqw_checkbox(
                ui,
                &mut state.preferences.loadout_policy.auto_match_map_race,
                s.opt_auto_match_race,
            )
            .changed();
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add_enabled_ui(!busy, |ui| {
                    if aqw_secondary_button(ui, s.btn_match_race_now, false, vec2(126.0, 22.0))
                        .clicked()
                    {
                        actions::match_race(ctx, bot, bridge, state, data);
                    }
                });
            });
        });

        if prefs_changed && let Some(cat) = catalog {
            bridge.recompute_with_preferences(cat, &state.preferences);
        }
    });

    // Account Settings (Persisted Preferences: CharPage Sync, Preferred Server, Forge Unlocks, Pinned Items)
    section_header(ui, s.sec_account_settings);
    aqw_card(ui, |ui| {
        let mut settings_changed = false;

        ui.horizontal(|ui| {
            settings_changed |= aqw_checkbox(
                ui,
                &mut state.preferences.char_page.enabled,
                s.opt_charpage_sync,
            )
            .changed();
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let can_refresh = !busy && state.preferences.char_page.enabled;
                ui.add_enabled_ui(can_refresh, |ui| {
                    if aqw_secondary_button(
                        ui,
                        s.btn_force_refresh_badges,
                        false,
                        vec2(138.0, 22.0),
                    )
                    .clicked()
                    {
                        actions::force_refresh_badges(ctx, bot, catalog, bridge, state);
                    }
                });
            });
        });

        if !state.preferences.char_page.enabled {
            ui.label(
                RichText::new(s.note_charpage_disabled)
                    .size(11.0)
                    .color(AqwPalette::TEXT_MUTED),
            );
        }

        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
            ui.label(
                RichText::new(s.lbl_preferred_server)
                    .size(11.5)
                    .color(AqwPalette::TEXT_SECONDARY),
            );
            for srv in ["Yorumi", "Artix", "Yokai (SEA)", "Galanoth", "Safiria"] {
                let active = state.preferences.preferred_server.eq_ignore_ascii_case(srv);
                if aqw_secondary_button(ui, srv, active, vec2(74.0, 20.0)).clicked() {
                    state.preferences.preferred_server = srv.to_string();
                    settings_changed = true;
                }
            }
        });

        if let Some(cat) = catalog {
            ui.add_space(4.0);
            ui.label(
                RichText::new(s.lbl_unlocked_forge)
                    .size(11.5)
                    .color(AqwPalette::TEXT_SECONDARY),
            );
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
                for forge_name in cat.enhancements.tiers.forge.keys() {
                    let unlocked = state
                        .preferences
                        .unlocked_forge
                        .iter()
                        .any(|f| f.eq_ignore_ascii_case(forge_name));
                    if aqw_secondary_button(ui, forge_name, unlocked, vec2(78.0, 20.0)).clicked() {
                        if unlocked {
                            state
                                .preferences
                                .unlocked_forge
                                .retain(|f| !f.eq_ignore_ascii_case(forge_name));
                        } else {
                            state.preferences.unlocked_forge.push(forge_name.clone());
                        }
                        settings_changed = true;
                    }
                }
            });
        }

        ui.add_space(4.0);
        let mut pinned_csv = state.preferences.pinned_items.join(", ");
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(s.lbl_pinned_items)
                    .size(11.5)
                    .color(AqwPalette::TEXT_SECONDARY),
            );
            let resp = crate::theme::aqw_text_input(
                ui,
                &mut pinned_csv,
                s.hint_pinned_items,
                ui.available_width().max(120.0),
            );
            if resp.lost_focus() {
                let parsed: Vec<String> = pinned_csv
                    .split(',')
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(ToString::to_string)
                    .collect();
                if parsed != state.preferences.pinned_items {
                    state.preferences.pinned_items = parsed;
                    settings_changed = true;
                }
            }
        });

        if settings_changed && let Some(cat) = catalog {
            bridge.recompute_with_preferences(cat, &state.preferences);
        }
    });

    // Computed Boost Stack (Inventory & Bank)
    let active_preset = actions::active_preset(data, state);

    section_header(ui, s.sec_solved_stack);
    aqw_card(ui, |ui| {
        if let Some(preset) = active_preset {
            let m = preset.effective_multipliers;
            kv_row(
                ui,
                s.lbl_effective_stack,
                &format!(
                    "DMG {} | XP {} | Rep {} | Gold {}",
                    fmt_pct(m.damage),
                    fmt_pct(m.exp),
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
                    let loc = match sel.location {
                        grimforge_core::ItemLocation::Inventory => "Inv",
                        grimforge_core::ItemLocation::Bank => "Bank",
                        grimforge_core::ItemLocation::House => "House",
                    };
                    let (status_badge, status_color) = match &sel.readiness {
                        GearReadiness::Ready => (s.lbl_ready.to_string(), AqwPalette::ONLINE_GREEN),
                        GearReadiness::NeedsAutoEnhance {
                            target_enhancement,
                            estimated_gold,
                            ..
                        } => (
                            format!("Auto-Enhance -> {target_enhancement} (~{estimated_gold}g)"),
                            AqwPalette::LATENCY_YELLOW,
                        ),
                        GearReadiness::ManualEnhanceRequired {
                            target_enhancement, ..
                        } => (
                            format!("Manual Enhance ({target_enhancement})"),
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
                            ui.label(RichText::new(&status_badge).size(11.0).color(status_color));
                            match &sel.readiness {
                                GearReadiness::Ready => {}
                                GearReadiness::NeedsAutoEnhance { shop_id, .. } => {
                                    ui.add_enabled_ui(!busy, |ui| {
                                        if aqw_secondary_button(
                                            ui,
                                            s.btn_equip_without_enh,
                                            false,
                                            vec2(138.0, 20.0),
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
                                        if aqw_secondary_button(
                                            ui,
                                            &format!("{} #{shop_id}", s.btn_open_shop),
                                            false,
                                            vec2(104.0, 20.0),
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
                                    shop_id, reason, ..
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
                                        if aqw_secondary_button(
                                            ui,
                                            s.btn_equip_without_enh,
                                            false,
                                            vec2(138.0, 20.0),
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
                                            if aqw_secondary_button(
                                                ui,
                                                &format!("{} #{sid}", s.btn_open_shop),
                                                false,
                                                vec2(104.0, 20.0),
                                            )
                                            .clicked()
                                            {
                                                bot.spawn_flash_action(
                                                    "loadShop",
                                                    vec![FlashArg::from(*sid as i32)],
                                                );
                                            }
                                        } else if aqw_secondary_button(
                                            ui,
                                            "/join forge",
                                            false,
                                            vec2(88.0, 20.0),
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
            ui.horizontal(|ui| {
                ui.add_enabled_ui(!busy, |ui| {
                    if aqw_primary_button(ui, s.btn_equip_loadout, vec2(152.0, 26.0)).clicked() {
                        actions::equip_loadout(ctx, bot, bridge, state, data);
                    }
                });
                help_tooltip(ui, s.tip_prepare_equip);
            });
        }
    });

    // Boost gear needing enhancement (1-click Unbank -> Auto-Enhance or Open Shop)
    if !data.loadouts.needs_enhancement_first.is_empty() {
        section_header(ui, s.sec_blocked_gear);
        aqw_card(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 4.0;
            for item in data.loadouts.needs_enhancement_first.iter().take(6) {
                let loc = match item.location {
                    grimforge_core::ItemLocation::Inventory => "Inv",
                    grimforge_core::ItemLocation::Bank => "Bank",
                    grimforge_core::ItemLocation::House => "House",
                };
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new(format!("{} ({loc})", item.name))
                                .size(11.5)
                                .strong()
                                .color(Color32::WHITE),
                        );
                        ui.label(
                            RichText::new(format!(
                                "{} · EnhLvl {}/{} -> {}",
                                item.boost_summary,
                                item.current_enh_level,
                                item.reference_level,
                                item.target_enhancement
                            ))
                            .size(11.0)
                            .color(AqwPalette::LATENCY_YELLOW),
                        );
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.add_enabled_ui(!busy, |ui| {
                            if item.verified && item.shop_id.is_some() && catalog.is_some() {
                                if aqw_secondary_button(
                                    ui,
                                    s.btn_enhance_one,
                                    false,
                                    vec2(74.0, 22.0),
                                )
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
                                && aqw_secondary_button(
                                    ui,
                                    s.btn_open_shop,
                                    false,
                                    vec2(82.0, 22.0),
                                )
                                .clicked()
                            {
                                bot.spawn_flash_action(
                                    "loadShop",
                                    vec![FlashArg::from(sid as i32)],
                                );
                            }
                        });
                    });
                });
            }
        });
    }

    // Enhancement Advisor (Context-Aware Farm | Solo | Ultra + Forge Protection Guard)
    section_header(ui, s.sec_enh_advisor);
    aqw_card(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.label(
                RichText::new(s.lbl_combat_mode)
                    .size(11.5)
                    .strong()
                    .color(AqwPalette::GOLD_TEXT),
            );
            for (mode, label) in [
                (CombatMode::Farm, "Farm"),
                (CombatMode::Solo, "Solo"),
                (CombatMode::Ultra, "Ultra"),
            ] {
                let active = state.preferences.combat_mode == mode;
                if aqw_secondary_button(ui, label, active, vec2(66.0, 22.0)).clicked() && !active {
                    state.preferences.combat_mode = mode;
                    if let Some(cat) = catalog {
                        bridge.recompute_with_preferences(cat, &state.preferences);
                    }
                }
            }
            help_tooltip(ui, s.tip_forge_guard);
        });
        ui.add_space(3.0);
        ui.label(
            RichText::new(&data.enhancements.recipe_label)
                .size(11.5)
                .color(AqwPalette::GOLD_SOFT),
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
                if aqw_primary_button(ui, s.btn_auto_enhance_all, vec2(188.0, 26.0)).clicked() {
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
            for upg in &data.enhancements.locked_forge_upgrades {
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

    // Owned Classes Behind on Enhancement (1-click Unbank -> Enhance)
    if !data.enhancements.outdated_owned_classes.is_empty() {
        section_header(ui, s.sec_outdated_classes);
        aqw_card(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 4.0;
            for cls in &data.enhancements.outdated_owned_classes {
                let loc = match cls.location {
                    grimforge_core::ItemLocation::Inventory => "Inv",
                    grimforge_core::ItemLocation::Bank => "Bank",
                    grimforge_core::ItemLocation::House => "House",
                };
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new(format!("{} ({loc})", cls.name))
                                .size(11.5)
                                .strong()
                                .color(Color32::WHITE),
                        );
                        ui.label(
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
                        );
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.add_enabled_ui(!busy, |ui| {
                            if cls.verified && cls.shop_id.is_some() && catalog.is_some() {
                                if aqw_secondary_button(
                                    ui,
                                    s.btn_enhance_one,
                                    false,
                                    vec2(74.0, 22.0),
                                )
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
                                && aqw_secondary_button(
                                    ui,
                                    s.btn_open_shop,
                                    false,
                                    vec2(82.0, 22.0),
                                )
                                .clicked()
                            {
                                bot.spawn_flash_action(
                                    "loadShop",
                                    vec![FlashArg::from(sid as i32)],
                                );
                            }
                        });
                    });
                });
            }
        });
    }
}
