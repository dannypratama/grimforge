//! Party panel: Universal `.gbot` Patcher and Multi-Account Synergy (Maid Coordinator +
//! Ultra Quartet Progression Split).

use crate::bridge::{AccountAnalysis, FlashBridge};
use crate::i18n::Strings;
use crate::panels::PanelState;
use crate::rail::RailPanel;
use crate::theme::{
    AqwPalette, aqw_card, aqw_checkbox, aqw_inset_box, aqw_primary_button, aqw_secondary_button,
    help_tooltip, kv_row, section_header,
};
use crate::{GbotDialogRequest, ShellOutput};
use egui::{Color32, Label, RichText, Ui, vec2};
use grimforge_core::{
    BotAdaptContext, GameCatalog, NormalizedSnapshot, PresetKey, RoleKey, patch_gbot, plan_synergy,
};
use grimlite_bot::Bot;
use std::sync::Arc;

#[allow(clippy::too_many_arguments)]
pub fn show(
    ui: &mut Ui,
    bot: &Arc<Bot>,
    catalog: Option<&GameCatalog>,
    bridge: &FlashBridge,
    analysis: Option<&AccountAnalysis>,
    all_tab_snapshots: &[Arc<NormalizedSnapshot>],
    state: &mut PanelState,
    s: &Strings,
    output: &mut ShellOutput,
) {
    // Section 1: Universal .gbot Patcher
    section_header(ui, s.sec_gbot_patcher);
    aqw_card(ui, |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            for (role, label) in [
                (RoleKey::Farm, s.role_farm),
                (RoleKey::Solo, s.role_solo),
                (RoleKey::Support, s.role_support),
            ] {
                if aqw_secondary_button(ui, label, state.patch_role == role, vec2(78.0, 22.0))
                    .clicked()
                {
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
                if aqw_secondary_button(ui, label, state.patch_preset == preset, vec2(88.0, 22.0))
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
            ui.horizontal(|ui| {
                if aqw_primary_button(ui, s.btn_patch_active_bot, vec2(138.0, 26.0)).clicked() {
                    let cfg = bot.runner.config();
                    match cfg
                        .to_gbot_json()
                        .map_err(|e| e.to_string())
                        .and_then(|raw| serde_json::from_str(&raw).map_err(|e| e.to_string()))
                    {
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

                if aqw_secondary_button(ui, s.btn_patch_file, false, vec2(150.0, 26.0)).clicked() {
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
            if aqw_secondary_button(ui, s.title_maid, false, vec2(160.0, 24.0)).clicked() {
                output.switch_panel = Some(RailPanel::Maid);
            }
            return;
        }

        let cache_key: Vec<(String, String)> = all_tab_snapshots
            .iter()
            .map(|snap| (snap.username.clone(), snap.captured_at.clone()))
            .collect();
        let needs_recompute = state
            .cached_synergy
            .as_ref()
            .is_none_or(|(key, _)| *key != cache_key);
        let plan_result = if needs_recompute {
            let owned_snaps: Vec<NormalizedSnapshot> =
                all_tab_snapshots.iter().map(|s| (**s).clone()).collect();
            match plan_synergy(&owned_snaps, cat) {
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
                    "None".to_string()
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
                    ui.horizontal(|ui| {
                        if aqw_primary_button(ui, s.btn_apply_maid_party, vec2(180.0, 26.0))
                            .clicked()
                        {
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
                            kv_row(ui, &rec.username, &rec.target_class, AqwPalette::GOLD_SOFT);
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
            Ok(pretty) => match bot.load_gbot_str(name, &pretty) {
                Ok(()) => {
                    let mut msg = format!(
                        "Patched `{name}` ({}) and loaded into Bot.",
                        compiled.summary.chosen_class.as_deref().unwrap_or("keep")
                    );
                    if !compiled.summary.sanitized_replacements.is_empty() {
                        msg.push_str(&format!(
                            " [{}]",
                            compiled.summary.sanitized_replacements.join("; ")
                        ));
                    }
                    bridge.set_ready_message(msg);
                }
                Err(err) => bridge.set_error_message(err),
            },
            Err(err) => bridge.set_error_message(err.to_string()),
        },
        Err(err) => bridge.set_error_message(err.to_string()),
    }
}
