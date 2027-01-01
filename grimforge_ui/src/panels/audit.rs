//! Audit panel: structured 4-tab AQW progression inspector
//! (`Overview` | `Book of Lore` | `Gaps` | `Bot Builder`) with GrimForge Toolkit,
//! Progress Diff, IoDA Advisor, and strict text wrapping with zero overflow.

use crate::actions;
use crate::bridge::{AccountAnalysis, FlashBridge, ToastLevel};
use crate::i18n::Strings;
use crate::panels::{AuditTab, BadgeVaultFilter, BookOfLoreSubTab, GoalsSubTab, PanelState};
use crate::rail::RailPanel;
use crate::theme::{
    AqwPalette, StatusIcon, aqw_card, aqw_checkbox, aqw_collapsible_header, aqw_collapsible_toggle,
    aqw_dropdown, aqw_inset_box, aqw_map_jump_btn, aqw_metric_tile, aqw_pill, aqw_primary_btn,
    aqw_primary_button, aqw_secondary_btn, aqw_secondary_button, aqw_status_badge, aqw_status_icon,
    aqw_tab_bar, aqw_text_input, help_tooltip, kv_row, responsive_two_columns, section_header,
};
use crate::{GbotDialogRequest, ShellOutput};
use chrono::Utc;
use egui::{
    Color32, Context, CornerRadius, Label, Margin, Response, RichText, ScrollArea, Stroke,
    TextEdit, Ui, vec2,
};
use grimforge_core::catalog::{ClassTier, MissionStep};
use grimforge_core::{
    AdaptiveCombatTier, BadgeCategory, BadgeClaimStatus, BotAdaptContext, CombatMode, CombatRole,
    DailySkipReason, DropRateEntry, EnhanceableSlot, EquipmentSlot, EvaluatedPrereqNode,
    GameCatalog, HardFarmCategory, HardFarmFilter, ItemLocation, MissionCategory, MissionReadiness,
    PrerequisiteCategory, PresetKey, Priority, SnapshotDiff, TaskCadence, TipAction, TriState,
    YearsSource, active_seasonal_reminders, compile_daily_bundle, compile_mission_spec,
    compute_bag_breakdown, compute_est_resets, embedded_hard_farms,
    evaluate_boost_stack_opportunities, evaluate_daily_tasks, evaluate_hard_farms,
    evaluate_mission_readiness, evaluate_near_cap_alerts, evaluate_prerequisite_tree,
    export_ai_context_prompt_with_goal, format_active_duration, format_countdown,
    format_rate_per_hour, matches_with_acronyms, parse_and_compile_ai_plan, set_story_completed,
};
use grimlite_bot::Bot;
use grimlite_bot::host::FlashArg;
use std::collections::HashSet;
use std::sync::Arc;

fn slot_label(slot: EnhanceableSlot) -> &'static str {
    match slot {
        EnhanceableSlot::Class => "Class",
        EnhanceableSlot::Weapon => "Weapon",
        EnhanceableSlot::Helm => "Helm",
        EnhanceableSlot::Cape => "Cape",
    }
}

fn priority_style(priority: Priority, s: &Strings) -> (&'static str, Color32) {
    match priority {
        Priority::Critical => (s.prio_critical, AqwPalette::DANGER_RED),
        Priority::High => (s.prio_high, AqwPalette::LATENCY_YELLOW),
        Priority::Medium => (s.prio_medium, AqwPalette::CLASS_CYAN),
        Priority::Low => (s.prio_low, AqwPalette::TEXT_SECONDARY),
    }
}

fn category_label(raw: &str, s: &Strings) -> &'static str {
    match raw {
        "book_of_lore" => "Book of Lore",
        "freebies" => s.cat_account_check,
        "ac_saving" => s.cat_ac_saving,
        "boost_gear" => s.cat_boost_gear,
        "combat_meta" => s.cat_combat_meta,
        "daily_shortcut" => s.cat_daily_shortcut,
        "membership" => s.cat_membership,
        _ => s.cat_progression,
    }
}

fn role_label(role: CombatRole) -> &'static str {
    match role {
        CombatRole::Farm => "Farm",
        CombatRole::Solo => "Solo",
        CombatRole::Support => "Support",
        CombatRole::Ultra => "Ultra",
    }
}

fn years_source_text(src: YearsSource, s: &Strings) -> &'static str {
    match src {
        YearsSource::DCreated => s.src_dcreated,
        YearsSource::YearsPlayedBadge => s.src_charpage_badge,
        YearsSource::UpholderBadge => s.src_upholder,
        YearsSource::MilestoneItem => s.src_item_hint,
        YearsSource::Unknown => s.src_unknown,
    }
}

fn class_tier_style(tier: ClassTier) -> (&'static str, Color32) {
    match tier {
        ClassTier::Endgame => ("Endgame", AqwPalette::GOLD_SOFT),
        ClassTier::Chrono => ("Chrono", Color32::from_rgb(196, 148, 255)),
        ClassTier::CoreSupport => ("Core Support", AqwPalette::ONLINE_GREEN),
        ClassTier::Mid => ("Mid", AqwPalette::CLASS_CYAN),
        ClassTier::Early => ("Early", AqwPalette::TEXT_SECONDARY),
    }
}

fn pill(ui: &mut Ui, text: &str, color: Color32) -> Response {
    aqw_pill(ui, text, color)
}

fn wrap_label(ui: &mut Ui, text: RichText) {
    ui.add(Label::new(text).wrap());
}

fn diff_has_changes(diff: &SnapshotDiff) -> bool {
    diff.level_delta.is_some_and(|d| d != 0)
        || diff.gold_delta.is_some_and(|d| d != 0)
        || diff.acs_delta.is_some_and(|d| d != 0)
        || !diff.new_classes.is_empty()
        || !diff.ranked_up_classes.is_empty()
        || !diff.new_boost_items.is_empty()
        || !diff.rep_rank_ups.is_empty()
        || !diff.enh_level_upgrades.is_empty()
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
            ui.label(
                RichText::new(s.status_offline)
                    .strong()
                    .color(AqwPalette::TEXT_MUTED),
            );
            wrap_label(
                ui,
                RichText::new(s.empty_login_audit)
                    .size(12.0)
                    .color(AqwPalette::TEXT_SECONDARY),
            );
        });
        return;
    }

    // Compact "Today in AQW" strip: EST Daily/Weekly Reset, Live Server Boosts + 4x Stacker, & Seasonal Reminders.
    show_today_in_aqw_strip(ctx, ui, bot, bridge, analysis, state, s);

    let Some(data) = analysis else {
        aqw_card(ui, |ui| {
            kv_row(ui, s.lbl_account, &snap.username, AqwPalette::GOLD_SOFT);
            kv_row(ui, s.lbl_level, &snap.level.to_string(), Color32::WHITE);
            let loc = if snap.map.is_empty() {
                "-".to_string()
            } else {
                format!("{} / {} ({})", snap.map, snap.cell, snap.pad)
            };
            kv_row(ui, s.lbl_map_cell, &loc, AqwPalette::CLASS_CYAN);
            ui.add_space(4.0);
            let msg = if bridge.is_busy() {
                s.lbl_auto_sync
            } else {
                s.empty_sync_audit
            };
            wrap_label(
                ui,
                RichText::new(msg)
                    .size(12.0)
                    .color(AqwPalette::TEXT_SECONDARY),
            );
        });
        return;
    };

    let report = &data.audit;
    let unclaimed_count = report.unclaimed_milestones.len();
    let gaps_count = report.missing_core_classes.len()
        + report.dynamic_tips.len()
        + report.applicable_secrets.len();

    let bol_tab_label = if unclaimed_count > 0 {
        format!("{} ({unclaimed_count})", s.tab_audit_bol)
    } else {
        s.tab_audit_bol.to_string()
    };
    let gaps_tab_label = if gaps_count > 0 {
        format!("{} ({gaps_count})", s.tab_audit_gaps)
    } else {
        s.tab_audit_gaps.to_string()
    };

    let audit_tabs = [
        (AuditTab::Overview, s.tab_audit_overview),
        (AuditTab::BookOfLore, bol_tab_label.as_str()),
        (AuditTab::Gaps, gaps_tab_label.as_str()),
        (AuditTab::Builder, s.tab_audit_builder),
    ];
    aqw_tab_bar(ui, &audit_tabs, &mut state.audit_tab, 25.0);

    ui.add_space(4.0);

    match state.audit_tab {
        AuditTab::Overview => {
            show_overview_tab(ctx, ui, bot, catalog, bridge, data, state, wide, s, output);
        }
        AuditTab::BookOfLore => {
            show_book_of_lore_tab(ctx, ui, bot, catalog, bridge, data, state, wide, s);
        }
        AuditTab::Gaps => {
            show_gaps_tab(ctx, ui, bot, catalog, bridge, data, state, wide, s, output)
        }
        AuditTab::Builder => {
            show_builder_tab(
                ui,
                bot,
                catalog.map(Arc::as_ref),
                bridge,
                data,
                state,
                wide,
                s,
                output,
            );
        }
    }
}

fn show_today_in_aqw_strip(
    ctx: &Context,
    ui: &mut Ui,
    bot: &Arc<Bot>,
    bridge: &FlashBridge,
    analysis: Option<&Arc<AccountAnalysis>>,
    state: &mut PanelState,
    s: &Strings,
) {
    let resets = compute_est_resets(Utc::now());
    let daily_str = format_countdown(resets.daily_remaining_secs);
    let weekly_str = format_countdown(resets.weekly_remaining_secs);
    let boosts = bridge.server_boosts();

    aqw_card(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 5.0;

        // Row 1: Header + Clear Reset Timers + Refresh
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 3.0);
            ui.label(
                RichText::new(s.sec_today_aqw)
                    .size(10.5)
                    .strong()
                    .color(AqwPalette::GOLD_SOFT),
            );
            pill(
                ui,
                &format!("{}: {daily_str}", s.lbl_daily_reset),
                AqwPalette::CLASS_CYAN,
            )
            .on_hover_text(format!(
                "AQW EST: {} ({})",
                resets.est_now_display, s.tip_daily_reset
            ));
            pill(
                ui,
                &format!("{}: {weekly_str}", s.lbl_weekly_reset),
                AqwPalette::GOLD_TEXT,
            )
            .on_hover_text(s.tip_weekly_reset);

            if state.preferences.fetch_live_server_boosts
                && aqw_secondary_btn(ui, s.btn_refresh, false, 20.0)
                    .on_hover_text(s.tip_refresh_boosts)
                    .clicked()
            {
                actions::refresh_server_boosts(ctx, bot, bridge, true);
            }
        });

        // Row 2: Active Server Boosts (labeled clearly for new players)
        if let Some(active_boosts) = &boosts {
            if !active_boosts.active.is_empty() {
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(5.0, 3.0);
                    ui.label(
                        RichText::new(format!("{}:", s.lbl_server_boost))
                            .size(10.5)
                            .strong()
                            .color(AqwPalette::TEXT_MUTED),
                    );
                    if let Some(data) = analysis {
                        let opps =
                            evaluate_boost_stack_opportunities(active_boosts, &data.snapshot);
                        for opp in opps {
                            let color = if opp.is_four_x_ready {
                                AqwPalette::ONLINE_GREEN
                            } else if opp.kind.is_core() {
                                AqwPalette::GOLD_SOFT
                            } else {
                                AqwPalette::LATENCY_YELLOW
                            };
                            let label = if opp.is_four_x_ready {
                                format!("{} ({})", opp.kind.label(), s.lbl_4x_ready)
                            } else {
                                opp.kind.label().to_string()
                            };
                            pill(ui, &label, color).on_hover_text(&opp.summary);
                            if let Some(mission_id) = opp.recommended_mission_id
                                && aqw_secondary_btn(ui, s.btn_build_boost_bot, false, 20.0)
                                    .on_hover_text(format!(
                                        "{}: '{mission_id}'",
                                        s.btn_build_mission
                                    ))
                                    .clicked()
                            {
                                state.selected_mission_id = mission_id;
                                state.audit_tab = AuditTab::Builder;
                            }
                        }
                    } else {
                        for ev in &active_boosts.active {
                            pill(ui, ev.kind.label(), AqwPalette::GOLD_SOFT)
                                .on_hover_text(&ev.name);
                        }
                    }
                });
            } else if let Some(next_ev) = active_boosts.upcoming.first() {
                ui.add(
                    Label::new(
                        RichText::new(format!(
                            "{}: {} (next: {} in {}d, {})",
                            s.lbl_server_boost,
                            s.lbl_no_server_boost,
                            next_ev.kind.label(),
                            next_ev.days_until_start,
                            next_ev.start_date
                        ))
                        .size(10.5)
                        .color(AqwPalette::TEXT_MUTED),
                    )
                    .wrap(),
                );
            }
        }

        // Row 3: Seasonal Reminders with crisp vector map jump chip
        if let Some(data) = analysis {
            let reminders = active_seasonal_reminders(resets.est_month, &data.snapshot);
            for rem in reminders.into_iter().filter(|r| !r.already_owned) {
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(5.0, 2.0);
                    pill(ui, &rem.month_label, AqwPalette::LATENCY_YELLOW)
                        .on_hover_text(&rem.reason);
                    ui.label(
                        RichText::new(format!("{} {}", s.lbl_missing_seasonal, rem.item_name))
                            .size(11.0)
                            .color(AqwPalette::TEXT_PRIMARY),
                    );
                    if aqw_map_jump_btn(ui, &rem.map).clicked() {
                        bot.spawn_flash_action(
                            "joinMap",
                            vec![
                                FlashArg::from(rem.map.as_str()),
                                FlashArg::from("Enter"),
                                FlashArg::from("Spawn"),
                            ],
                        );
                    }
                });
            }
        }
    });
}

fn show_daily_hub_card(
    ui: &mut Ui,
    bot: &Arc<Bot>,
    cat: &Arc<GameCatalog>,
    bridge: &FlashBridge,
    data: &AccountAnalysis,
    state: &mut PanelState,
    s: &Strings,
) {
    let evaluated = evaluate_daily_tasks(cat, &data.snapshot);
    let mut dailies: Vec<_> = evaluated
        .into_iter()
        .filter(|d| d.task.cadence == TaskCadence::Daily)
        .collect();
    dailies.sort_by(|a, b| {
        a.task
            .name
            .to_ascii_lowercase()
            .cmp(&b.task.name.to_ascii_lowercase())
    });
    if dailies.is_empty() {
        return;
    }

    if !state.daily_ids_initialized {
        state.daily_ids_initialized = true;
        state.selected_daily_ids.clear();
        for d in &dailies {
            if d.bot_eligible {
                state.selected_daily_ids.insert(d.task.id.clone());
            }
        }
    }

    let pending_count = dailies
        .iter()
        .filter(|d| {
            !matches!(
                d.skip_reason,
                Some(
                    DailySkipReason::AlreadyOwned { .. }
                        | DailySkipReason::MaxStacked { .. }
                        | DailySkipReason::RequiresMember
                )
            )
        })
        .count();
    let eligible_selected: Vec<String> = dailies
        .iter()
        .filter(|d| d.bot_eligible && state.selected_daily_ids.contains(&d.task.id))
        .map(|d| d.task.id.clone())
        .collect();

    aqw_card(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 4.0;
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 3.0);
            let toggle_lbl = format!("{} ({pending_count} {})", s.lbl_daily_hub, s.lbl_pending);
            aqw_collapsible_toggle(ui, &toggle_lbl, &mut state.daily_hub_expanded);

            let build_lbl = format!("{} ({})", s.btn_build_daily_gbot, eligible_selected.len());
            ui.add_enabled_ui(!eligible_selected.is_empty(), |ui| {
                if aqw_primary_btn(ui, &build_lbl, 21.0)
                    .on_hover_text(s.tip_build_daily_gbot)
                    .clicked()
                {
                    let adapt_ctx = BotAdaptContext {
                        catalog: cat.as_ref(),
                        snapshot: &data.snapshot,
                        preferences: &state.preferences,
                        loadouts: &data.loadouts,
                        role: Some(grimforge_core::RoleKey::Farm),
                        preset_key: state.builder_preset_override,
                        class_override: state.builder_class_override.clone(),
                        combat_mode: state
                            .builder_mode_override
                            .or(Some(state.preferences.combat_mode)),
                        auto_attach_boosts: state.builder_auto_attach_boosts,
                    };
                    match compile_daily_bundle(&eligible_selected, &adapt_ctx) {
                        Ok(compiled) => {
                            let pretty = serde_json::to_string_pretty(&compiled.gbot)
                                .unwrap_or_else(|_| "{}".to_string());
                            match crate::gbot_gate::prepare_and_load_gbot_str(
                                bot,
                                "grimforge_daily_bundle.gbot",
                                &pretty,
                                Some(false),
                            ) {
                                Ok(prepared) => {
                                    let note = prepared
                                        .status_note()
                                        .map(|n| format!(" [{n}]"))
                                        .unwrap_or_default();
                                    bridge.push_toast(
                                        ToastLevel::Success,
                                        format!(
                                            "{} ({}){note}",
                                            s.btn_build_daily_gbot,
                                            eligible_selected.len()
                                        ),
                                    );
                                }
                                Err(err) => {
                                    bridge.push_toast(
                                        ToastLevel::Error,
                                        format!("Daily load failed: {err}"),
                                    );
                                }
                            }
                            state.compiled_gbot = Some(compiled);
                            state.compiled_gbot_pretty = Some(pretty);
                        }
                        Err(err) => {
                            bridge.push_toast(ToastLevel::Warning, err.to_string());
                        }
                    }
                }
            });
        });

        if !state.daily_hub_expanded {
            return;
        }

        ScrollArea::vertical()
            .id_salt("gf_daily_hub_scroll")
            .max_height(185.0)
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 4.0;
                for entry in &dailies {
                    let (badge_txt, badge_col) = match &entry.skip_reason {
                        None => (s.badge_bot_ready.to_string(), AqwPalette::ONLINE_GREEN),
                        Some(DailySkipReason::AlreadyOwned { .. }) => {
                            (s.badge_owned.to_string(), AqwPalette::CLASS_CYAN)
                        }
                        Some(DailySkipReason::MaxStacked { owned, max, .. }) => {
                            (format!("MAX {owned}/{max}"), AqwPalette::CLASS_CYAN)
                        }
                        Some(DailySkipReason::RequiresMember) => {
                            (s.badge_member.to_string(), AqwPalette::TEXT_MUTED)
                        }
                        Some(DailySkipReason::ManualOnly) => {
                            (s.badge_manual.to_string(), AqwPalette::LATENCY_YELLOW)
                        }
                    };

                    let row_frame = egui::Frame::new()
                        .fill(AqwPalette::BG_ROW)
                        .stroke(Stroke::new(1.0, AqwPalette::BORDER_HAIR))
                        .corner_radius(CornerRadius::same(3))
                        .inner_margin(Margin::symmetric(8, 4));
                    let row_w = (ui.available_width() - row_frame.total_margin().sum().x)
                        .floor()
                        .max(120.0);
                    row_frame.show(ui, |ui| {
                        ui.set_width(row_w);
                        ui.set_max_width(row_w);
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            if entry.bot_eligible {
                                let mut checked = state.selected_daily_ids.contains(&entry.task.id);
                                if aqw_checkbox(ui, &mut checked, "").changed() {
                                    if checked {
                                        state.selected_daily_ids.insert(entry.task.id.clone());
                                    } else {
                                        state.selected_daily_ids.remove(&entry.task.id);
                                    }
                                }
                            }
                            let (badge_icon, status_col) = match entry.skip_reason {
                                None => (StatusIcon::Ok, badge_col),
                                Some(DailySkipReason::ManualOnly) => {
                                    (StatusIcon::Manual, badge_col)
                                }
                                Some(_) => (StatusIcon::Info, badge_col),
                            };
                            aqw_status_badge(ui, badge_icon, &badge_txt, status_col);

                            let map_w = (entry.task.map.len() as f32 * 6.5 + 30.0).max(64.0);
                            let text_w = (ui.available_width() - map_w - 8.0).max(80.0);
                            ui.vertical(|ui| {
                                ui.set_max_width(text_w);
                                ui.spacing_mut().item_spacing.y = 1.0;
                                ui.add(
                                    Label::new(RichText::new(&entry.task.name).size(11.0).color(
                                        if entry.bot_eligible {
                                            AqwPalette::TEXT_PRIMARY
                                        } else {
                                            AqwPalette::TEXT_SECONDARY
                                        },
                                    ))
                                    .wrap(),
                                )
                                .on_hover_text(&entry.task.summary);

                                if let (Some(owned), Some(max)) =
                                    (entry.owned_stack_qty, entry.task.max_stack_qty)
                                    && entry.skip_reason.is_none()
                                {
                                    ui.label(
                                        RichText::new(format!("{owned}/{max}"))
                                            .size(9.8)
                                            .color(AqwPalette::TEXT_MUTED),
                                    );
                                }
                            });

                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if aqw_map_jump_btn(ui, &entry.task.map).clicked() {
                                        bot.spawn_flash_action(
                                            "joinMap",
                                            vec![
                                                FlashArg::from(entry.task.map.as_str()),
                                                FlashArg::from("Enter"),
                                                FlashArg::from("Spawn"),
                                            ],
                                        );
                                    }
                                },
                            );
                        });
                    });
                }
            });
    });
}

#[allow(clippy::too_many_arguments)]
fn show_overview_tab(
    ctx: &Context,
    ui: &mut Ui,
    bot: &Arc<Bot>,
    catalog: Option<&Arc<GameCatalog>>,
    bridge: &FlashBridge,
    data: &Arc<AccountAnalysis>,
    state: &mut PanelState,
    wide: bool,
    s: &Strings,
    output: &mut ShellOutput,
) {
    let report = &data.audit;
    let enh_gap_count = actions::enhancement_gaps(data);

    // First-Run Quickstart Checklist (3 contextual steps, auto-checks & dismissable to storage.rs)
    if let Some(cat) = catalog {
        show_daily_hub_card(ui, bot, cat, bridge, data, state, s);
        show_next_best_bot_card(ui, bot, cat, bridge, data, state, s, output);
    }

    if !state.preferences.quickstart_dismissed {
        let step1_done = true;
        let step2_done = bridge.last_applied_preset().is_some() || enh_gap_count == 0;
        let step3_done = state.compiled_gbot.is_some();
        if !(step1_done && step2_done && step3_done) {
            section_header(ui, s.sec_quickstart);
            aqw_card(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 4.0;
                for (done, text) in [
                    (step1_done, s.qs_step1),
                    (step2_done, s.qs_step2),
                    (step3_done, s.qs_step3),
                ] {
                    let (icon, color) = if done {
                        (StatusIcon::Ok, AqwPalette::ONLINE_GREEN)
                    } else {
                        (StatusIcon::Info, AqwPalette::TEXT_PRIMARY)
                    };
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;
                        aqw_status_icon(ui, icon, color);
                        wrap_label(ui, RichText::new(text).size(11.5).color(color));
                    });
                }
                ui.add_space(2.0);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(5.0, 4.0);
                    if !step2_done && aqw_secondary_btn(ui, s.rail_loadout, false, 22.0).clicked() {
                        output.switch_panel = Some(RailPanel::Loadout);
                    }
                    if !step3_done
                        && aqw_secondary_btn(ui, s.tab_audit_builder, false, 22.0).clicked()
                    {
                        state.audit_tab = AuditTab::Builder;
                    }
                    if aqw_secondary_btn(ui, s.btn_dismiss, false, 22.0).clicked() {
                        state.preferences.quickstart_dismissed = true;
                        if let Some(cat) = catalog {
                            bridge.recompute_with_preferences(cat, &state.preferences);
                        }
                    }
                });
            });
        }
    }

    ui.columns(3, |cols| {
        let years_val = report
            .estimated_years_played
            .map(|y| format!("{y}+"))
            .unwrap_or_else(|| "?".to_string());
        let years_col = if report.estimated_years_played.is_some() {
            AqwPalette::GOLD_SOFT
        } else {
            AqwPalette::LATENCY_YELLOW
        };
        aqw_metric_tile(&mut cols[0], s.metric_years, &years_val, years_col);

        let gaps_color = if enh_gap_count > 0 {
            AqwPalette::LATENCY_YELLOW
        } else {
            AqwPalette::ONLINE_GREEN
        };
        aqw_metric_tile(
            &mut cols[1],
            s.metric_gaps,
            &enh_gap_count.to_string(),
            gaps_color,
        );

        let forge_val = report
            .blacksmithing_rank
            .map(|r| format!("R{r}/10"))
            .unwrap_or_else(|| "-".to_string());
        aqw_metric_tile(
            &mut cols[2],
            s.metric_forge,
            &forge_val,
            AqwPalette::XP_PURPLE,
        );
    });

    // Inventory Health: Bag Breakdown + 1-Click "Sweep Unprotected AC to Bank"
    let bag = compute_bag_breakdown(&data.snapshot, &data.loadouts.protection_policy);
    let sweep_count = bag.ac_bankable_candidates.len();
    let busy = bridge.is_busy();
    aqw_card(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 4.0);
            ui.label(
                RichText::new(format!(
                    "{}: {}  |  {}: {}  |  {}: {}  |  {}: {}",
                    s.lbl_bag,
                    bag.total_inventory,
                    s.lbl_ac_bankable,
                    sweep_count,
                    s.lbl_protected_ac,
                    bag.ac_protected_count,
                    s.lbl_non_ac,
                    bag.non_ac_count
                ))
                .size(11.0)
                .color(AqwPalette::TEXT_SECONDARY),
            );
            if sweep_count == 0 {
                state.sweep_ac_confirm_pending = false;
            }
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
                            bag.ac_bankable_candidates.clone(),
                        );
                    }
                    if aqw_secondary_btn(ui, s.btn_cancel, false, 22.0).clicked() {
                        state.sweep_ac_confirm_pending = false;
                    }
                } else {
                    let lbl = format!("{} ({sweep_count})", s.btn_sweep_ac_bank);
                    if aqw_secondary_btn(ui, &lbl, false, 22.0)
                        .on_hover_text(s.tip_sweep_ac)
                        .clicked()
                    {
                        state.sweep_ac_confirm_pending = true;
                    }
                }
            });
        });
    });

    // Near-Cap Alerts Card (Gold >= 90M & stackable items >= 95%, Class excluded; Bank secondary).
    let live_gold = bot.state.snapshot().gold;
    let near_cap = evaluate_near_cap_alerts(&data.snapshot, (live_gold > 0).then_some(live_gold));
    if !near_cap.is_empty() {
        aqw_card(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 4.0;
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new(s.sec_near_cap)
                        .size(10.5)
                        .strong()
                        .color(AqwPalette::LATENCY_YELLOW),
                );
                ui.label(
                    RichText::new(s.lbl_near_cap_sub)
                        .size(10.5)
                        .color(AqwPalette::TEXT_MUTED),
                );
            });

            if let Some(gold) = near_cap.gold {
                let (tag, col) = if near_cap.gold_is_full {
                    (s.badge_full, AqwPalette::DANGER_RED)
                } else {
                    (s.badge_near_cap, AqwPalette::LATENCY_YELLOW)
                };
                ui.horizontal_wrapped(|ui| {
                    pill(ui, tag, col);
                    ui.label(
                        RichText::new(format!("Gold: {:.2}M / 100.00M", gold as f64 / 1_000_000.0))
                            .size(11.0)
                            .color(col),
                    );
                });
            }

            for item in &near_cap.inventory_items {
                let (tag, col) = if item.is_full {
                    (s.badge_full.to_string(), AqwPalette::DANGER_RED)
                } else {
                    (format!("{}%", item.percent), AqwPalette::LATENCY_YELLOW)
                };
                ui.horizontal_wrapped(|ui| {
                    pill(ui, &tag, col);
                    ui.label(
                        RichText::new(format!(
                            "{} ({} / {})",
                            item.name, item.quantity, item.max_stack
                        ))
                        .size(11.0)
                        .color(AqwPalette::TEXT_PRIMARY),
                    );
                });
            }

            if !near_cap.bank_items.is_empty() {
                let shown: Vec<String> = near_cap
                    .bank_items
                    .iter()
                    .take(4)
                    .map(|it| {
                        let tag = if it.is_full {
                            s.badge_full.to_string()
                        } else {
                            format!("{}%", it.percent)
                        };
                        format!("{} ({}/{}, {tag})", it.name, it.quantity, it.max_stack)
                    })
                    .collect();
                let extra = near_cap.bank_items.len().saturating_sub(4);
                let line = if extra > 0 {
                    format!("{} {} (+{extra})", s.lbl_bank_near_cap, shown.join(", "))
                } else {
                    format!("{} {}", s.lbl_bank_near_cap, shown.join(", "))
                };
                let full_tip = near_cap
                    .bank_items
                    .iter()
                    .map(|it| format!("{} ({}/{})", it.name, it.quantity, it.max_stack))
                    .collect::<Vec<_>>()
                    .join("\n");
                ui.add(
                    Label::new(RichText::new(line).size(10.5).color(AqwPalette::TEXT_MUTED)).wrap(),
                )
                .on_hover_text(full_tip);
            }
        });
    }

    // Compact 1-line Live Farm Monitor summary (shown once session activity starts).
    if state.session_monitor.has_activity() {
        let metrics = state.session_monitor.metrics(state.session_now_secs);
        let dur_str = format_active_duration(metrics.active_secs);
        let rate_summary = if metrics.rates_ready {
            let gph = metrics
                .gold_per_hour
                .map(format_rate_per_hour)
                .unwrap_or_else(|| "0/hr".to_string());
            let kpm = metrics
                .kills_per_min
                .map(|v| format!("{v:.1}/m"))
                .unwrap_or_else(|| "0.0/m".to_string());
            format!(
                "{} {dur_str} | {kpm} {} | Gold {gph} | {} {}",
                s.lbl_session,
                s.lbl_kills,
                metrics.drops.len(),
                s.lbl_drops
            )
        } else {
            format!(
                "{} {dur_str} | {} {} | {}g | {} {} ({})",
                s.lbl_session,
                metrics.kills,
                s.lbl_kills,
                metrics.total_gold,
                metrics.drops.len(),
                s.lbl_drops,
                s.lbl_warming_up
            )
        };
        aqw_card(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(6.0, 3.0);
                pill(ui, s.badge_farm_live, AqwPalette::ONLINE_GREEN);
                ui.label(
                    RichText::new(rate_summary)
                        .size(11.0)
                        .color(AqwPalette::TEXT_PRIMARY),
                );
                if aqw_secondary_btn(ui, s.btn_details, false, 20.0).clicked() {
                    state.farm_monitor_expanded = true;
                    output.switch_panel = Some(RailPanel::Bot);
                }
            });
        });
    }

    // Responsive 2-column body in Wide mode (760px)
    responsive_two_columns(ui, wide, |ui, col| {
        if col == 0 {
            // Left column: Toolkit + Progress Diff + Account Card
            section_header(ui, s.sec_toolkit);
            aqw_card(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 5.0;

                ui.columns(2, |cols| {
                    let w0 = cols[0].available_width().max(40.0);
                    let enh_label = if enh_gap_count > 0 {
                        format!("{} ({enh_gap_count})", s.act_enhance)
                    } else {
                        s.act_enhance_none.to_string()
                    };
                    cols[0].add_enabled_ui(!busy, |ui| {
                        let enh_resp = if enh_gap_count > 0 {
                            aqw_primary_button(ui, &enh_label, vec2(w0, 26.0))
                        } else {
                            aqw_secondary_button(ui, &enh_label, false, vec2(w0, 26.0))
                        };
                        if enh_resp.on_hover_text(s.qa_enhance_tip).clicked() {
                            if enh_gap_count > 0 {
                                actions::auto_enhance(ctx, bot, catalog, bridge, state, data);
                            } else {
                                output.switch_panel = Some(RailPanel::Loadout);
                            }
                        }
                    });

                    let w1 = cols[1].available_width().max(40.0);
                    cols[1].add_enabled_ui(!busy, |ui| {
                        if aqw_primary_button(ui, s.btn_equip_loadout, vec2(w1, 26.0))
                            .on_hover_text(s.tip_loadout)
                            .clicked()
                        {
                            actions::equip_loadout(ctx, bot, bridge, state, data);
                        }
                    });
                });

                ui.columns(2, |cols| {
                    let w0 = cols[0].available_width().max(40.0);
                    cols[0].add_enabled_ui(!busy, |ui| {
                        if aqw_secondary_button(ui, s.btn_match_race_now, false, vec2(w0, 25.0))
                            .on_hover_text(s.tip_race)
                            .clicked()
                        {
                            actions::match_race(ctx, bot, bridge, state, data);
                        }
                    });

                    let w1 = cols[1].available_width().max(40.0);
                    if aqw_secondary_button(&mut cols[1], s.act_build_bot, false, vec2(w1, 25.0))
                        .on_hover_text(s.tip_build_bot)
                        .clicked()
                    {
                        state.audit_tab = AuditTab::Builder;
                        if state.compiled_gbot.is_none() {
                            rebuild_selected_mission(catalog.map(Arc::as_ref), data, state, bridge);
                        }
                    }
                });

                ui.columns(2, |cols| {
                    let w0 = cols[0].available_width().max(40.0);
                    if aqw_secondary_button(&mut cols[0], s.act_party, false, vec2(w0, 25.0))
                        .on_hover_text(s.tip_party)
                        .clicked()
                    {
                        output.switch_panel = Some(RailPanel::Party);
                    }

                    let w1 = cols[1].available_width().max(40.0);
                    if aqw_secondary_button(&mut cols[1], s.act_export, false, vec2(w1, 25.0))
                        .on_hover_text(s.tip_export)
                        .clicked()
                    {
                        actions::export_report(ctx, data, bridge, s);
                    }
                });
            });

            if let Some(diff) = &report.diff
                && diff_has_changes(diff)
            {
                section_header(ui, s.sec_progress);
                aqw_card(ui, |ui| {
                    if let Some(dl) = diff.level_delta
                        && dl != 0
                    {
                        kv_row(
                            ui,
                            s.lbl_level,
                            &format!("{dl:+}"),
                            AqwPalette::ONLINE_GREEN,
                        );
                    }
                    if let Some(dg) = diff.gold_delta
                        && dg != 0
                    {
                        kv_row(
                            ui,
                            s.lbl_gold,
                            &format_signed(dg),
                            if dg > 0 {
                                AqwPalette::GOLD_BRIGHT
                            } else {
                                AqwPalette::DANGER_RED
                            },
                        );
                    }
                    if let Some(da) = diff.acs_delta
                        && da != 0
                    {
                        kv_row(
                            ui,
                            s.lbl_acs,
                            &format_signed(da),
                            if da > 0 {
                                AqwPalette::CLASS_CYAN
                            } else {
                                AqwPalette::DANGER_RED
                            },
                        );
                    }
                    if !diff.new_classes.is_empty() {
                        kv_row(
                            ui,
                            s.lbl_new_classes,
                            &diff.new_classes.join(", "),
                            AqwPalette::CLASS_CYAN,
                        );
                    }
                    if !diff.new_boost_items.is_empty() {
                        kv_row(
                            ui,
                            s.lbl_new_boosts,
                            &diff.new_boost_items.join(", "),
                            AqwPalette::GOLD_SOFT,
                        );
                    }
                    if !diff.enh_level_upgrades.is_empty() {
                        let items: Vec<String> = diff
                            .enh_level_upgrades
                            .iter()
                            .map(|u| format!("{} (Lv {} -> {})", u.name, u.from_level, u.to_level))
                            .collect();
                        kv_row(
                            ui,
                            s.lbl_enh_upgrades,
                            &items.join(", "),
                            AqwPalette::ONLINE_GREEN,
                        );
                    }
                    if !diff.ranked_up_classes.is_empty() {
                        let items: Vec<String> = diff
                            .ranked_up_classes
                            .iter()
                            .map(|r| format!("{} R{}->R{}", r.name, r.from_rank, r.to_rank))
                            .collect();
                        kv_row(
                            ui,
                            s.lbl_class_rank_ups,
                            &items.join(", "),
                            AqwPalette::CLASS_CYAN,
                        );
                    }
                    if !diff.rep_rank_ups.is_empty() {
                        let items: Vec<String> = diff
                            .rep_rank_ups
                            .iter()
                            .map(|r| format!("{} R{}->R{}", r.name, r.from_rank, r.to_rank))
                            .collect();
                        kv_row(ui, s.lbl_rank_ups, &items.join(", "), AqwPalette::XP_PURPLE);
                    }
                });
            }

            ui.add_space(4.0);
            aqw_card(ui, |ui| {
                kv_row(
                    ui,
                    s.lbl_account,
                    &format!("{} (Lv {})", report.username, report.reference_level),
                    AqwPalette::GOLD_SOFT,
                );
                if let Some(gold) = report.gold {
                    kv_row(
                        ui,
                        s.lbl_gold,
                        &format_number(gold),
                        AqwPalette::GOLD_BRIGHT,
                    );
                }
                if let Some(acs) = report.acs {
                    kv_row(ui, s.lbl_acs, &format_number(acs), AqwPalette::CLASS_CYAN);
                }
                kv_row(
                    ui,
                    s.metric_years,
                    &format!(
                        "{} ({})",
                        report
                            .estimated_years_played
                            .map(|y| format!("{y}+ {}", s.unit_years_short))
                            .unwrap_or_else(|| "?".to_string()),
                        years_source_text(report.years_source, s)
                    ),
                    AqwPalette::TEXT_PRIMARY,
                );
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(6.0, 2.0);
                    ui.label(
                        RichText::new(format!("{}:", s.lbl_legion_status))
                            .size(11.5)
                            .color(AqwPalette::TEXT_MUTED),
                    );
                    let (status_txt, status_col) = if report.is_legion_member {
                        let txt = match &report.legion_evidence {
                            Some(ev) => format!("{} ({ev})", s.val_legion_joined),
                            None => s.val_legion_joined.to_string(),
                        };
                        (txt, AqwPalette::ONLINE_GREEN)
                    } else {
                        (s.val_legion_not_joined.to_string(), AqwPalette::TEXT_MUTED)
                    };
                    ui.label(
                        RichText::new(status_txt)
                            .size(11.5)
                            .strong()
                            .color(status_col),
                    );
                    if !report.is_legion_member {
                        if aqw_secondary_btn(ui, s.btn_mark_legion, false, 20.0).clicked() {
                            state.preferences.legion_member_override = Some(true);
                            if let Some(cat) = catalog {
                                bridge.recompute_with_preferences(cat, &state.preferences);
                            }
                        }
                    } else if state.preferences.legion_member_override.is_some()
                        && aqw_secondary_btn(ui, s.btn_reset_legion, false, 20.0).clicked()
                    {
                        state.preferences.legion_member_override = None;
                        if let Some(cat) = catalog {
                            bridge.recompute_with_preferences(cat, &state.preferences);
                        }
                    }
                });
            });
        } else {
            // Right column: Enhancement Level Audit + Owned Meta Classes
            section_header(ui, s.sec_enh_audit);
            aqw_card(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 6.0;
                for step in &report.enhancements.steps {
                    let needs = step.needs_level_upgrade || step.needs_pattern_change;
                    let status_col = if step.needs_level_upgrade {
                        AqwPalette::DANGER_RED
                    } else if needs || step.current_level < step.target_level {
                        AqwPalette::LATENCY_YELLOW
                    } else {
                        AqwPalette::ONLINE_GREEN
                    };
                    aqw_inset_box(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 3.0;
                        ui.horizontal_wrapped(|ui| {
                            pill(ui, slot_label(step.slot), AqwPalette::GOLD_TEXT);
                            ui.label(
                                RichText::new(&step.item_name)
                                    .size(12.0)
                                    .strong()
                                    .color(Color32::WHITE),
                            );
                        });
                        let cur_name = step
                            .current_special
                            .as_deref()
                            .unwrap_or(&step.current_pattern);
                        wrap_label(
                            ui,
                            RichText::new(format!(
                                "{cur_name} Lv {}  ->  {} Lv {}",
                                step.current_level, step.target_enhancement, step.target_level
                            ))
                            .size(11.5)
                            .color(status_col),
                        );
                    });
                }
            });

            if !report.owned_meta_classes.is_empty() {
                section_header(
                    ui,
                    &format!(
                        "{} ({})",
                        s.sec_owned_classes,
                        report.owned_meta_classes.len()
                    ),
                );
                let tier_rank = |tier: ClassTier| match tier {
                    ClassTier::Endgame => 0u8,
                    ClassTier::Chrono => 1u8,
                    ClassTier::CoreSupport => 2u8,
                    ClassTier::Mid => 3u8,
                    ClassTier::Early => 4u8,
                };
                let mut sorted_owned: Vec<_> = report.owned_meta_classes.iter().collect();
                sorted_owned.sort_by(|a, b| {
                    tier_rank(a.tier).cmp(&tier_rank(b.tier)).then_with(|| {
                        a.name
                            .to_ascii_lowercase()
                            .cmp(&b.name.to_ascii_lowercase())
                    })
                });
                aqw_card(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 5.0;
                    let mut idx = 0usize;
                    while idx < sorted_owned.len() {
                        let tier = sorted_owned[idx].tier;
                        let (tier_name, color) = class_tier_style(tier);
                        let start = idx;
                        while idx < sorted_owned.len() && sorted_owned[idx].tier == tier {
                            idx += 1;
                        }
                        if start > 0 {
                            ui.add_space(2.0);
                        }
                        ui.label(
                            RichText::new(format!("{tier_name} ({})", idx - start))
                                .size(10.5)
                                .strong()
                                .color(color),
                        );
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
                            for cls in &sorted_owned[start..idx] {
                                let roles = cls
                                    .roles
                                    .iter()
                                    .map(|r| role_label(*r))
                                    .collect::<Vec<_>>()
                                    .join(" / ");
                                let loc = match cls.location {
                                    ItemLocation::Bank => s.loc_bank,
                                    ItemLocation::Inventory => s.loc_inv,
                                    ItemLocation::House => s.loc_house,
                                };
                                let tip = format!(
                                    "{} (Rank {})\nTier: {tier_name} | Roles: {roles}\nEnh Lv {} | {loc}",
                                    cls.name, cls.rank, cls.enh_level
                                );
                                pill(ui, &format!("{} R{}", cls.name, cls.rank), color)
                                    .on_hover_text(tip);
                            }
                        });
                    }
                });
            }
        }
    });
}

#[allow(clippy::too_many_arguments)]
fn show_book_of_lore_tab(
    ctx: &Context,
    ui: &mut Ui,
    bot: &Arc<Bot>,
    catalog: Option<&Arc<GameCatalog>>,
    bridge: &FlashBridge,
    data: &AccountAnalysis,
    state: &mut PanelState,
    wide: bool,
    s: &Strings,
) {
    let report = &data.audit;
    let bol = &data.book_of_lore;
    let busy = bridge.is_busy();

    // 3-Sub-Tab Navigation Bar inside Book of Lore
    let badges_label = if bol.unclaimed_mapped_count > 0 {
        format!("{} ({})", s.bol_tab_badges, bol.unclaimed_mapped_count)
    } else {
        s.bol_tab_badges.to_string()
    };
    aqw_tab_bar(
        ui,
        &[
            (BookOfLoreSubTab::BadgesAndYears, badges_label.as_str()),
            (BookOfLoreSubTab::AccountValue, s.bol_tab_value),
            (BookOfLoreSubTab::IodaAdvisor, s.bol_tab_ioda),
        ],
        &mut state.bol_sub_tab,
        24.0,
    );
    ui.add_space(6.0);

    match state.bol_sub_tab {
        BookOfLoreSubTab::BadgesAndYears => {
            show_bol_badges_and_years(ctx, ui, bot, catalog, bridge, data, state, wide, s, busy);
        }
        BookOfLoreSubTab::AccountValue => {
            show_bol_account_value(ctx, ui, bot, catalog, bridge, data, state, wide, s, busy);
        }
        BookOfLoreSubTab::IodaAdvisor => {
            show_bol_ioda_advisor(ui, report, wide, s);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn show_bol_badges_and_years(
    ctx: &Context,
    ui: &mut Ui,
    bot: &Arc<Bot>,
    catalog: Option<&Arc<GameCatalog>>,
    bridge: &FlashBridge,
    data: &AccountAnalysis,
    state: &mut PanelState,
    wide: bool,
    s: &Strings,
    busy: bool,
) {
    let report = &data.audit;
    let bol = &data.book_of_lore;
    let owned_lower: HashSet<String> = data
        .snapshot
        .items
        .iter()
        .map(|i| i.name.to_ascii_lowercase())
        .collect();

    responsive_two_columns(ui, wide, |ui, col| {
        if col == 0 {
            section_header(ui, s.sec_tier0);

            aqw_card(ui, |ui| {
                if let Some(years) = report.estimated_years_played {
                    ui.horizontal_wrapped(|ui| {
                        pill(
                            ui,
                            &format!("{years}+ {}", s.unit_years_long),
                            AqwPalette::GOLD_SOFT,
                        );
                        ui.label(
                            RichText::new(years_source_text(report.years_source, s))
                                .size(11.5)
                                .color(AqwPalette::TEXT_SECONDARY),
                        );
                    });
                    ui.add_space(3.0);
                    if report.unclaimed_milestones.is_empty() {
                        wrap_label(
                            ui,
                            RichText::new(s.all_milestones_claimed)
                                .size(12.0)
                                .color(AqwPalette::ONLINE_GREEN),
                        );
                    } else {
                        wrap_label(
                            ui,
                            RichText::new(s.bol_where_to_claim)
                                .size(11.5)
                                .color(AqwPalette::GOLD_TEXT),
                        );
                    }
                } else {
                    wrap_label(
                        ui,
                        RichText::new(s.bol_age_unknown)
                            .size(12.0)
                            .color(AqwPalette::LATENCY_YELLOW),
                    );
                }
            });

            if let Some(cat) = catalog.map(Arc::as_ref) {
                let mut entries: Vec<_> = cat
                    .milestones
                    .years_played
                    .iter()
                    .map(|m| {
                        let manually_claimed =
                            state.preferences.claimed_milestones.contains(&m.years);
                        let auto_claimed = m
                            .check_any_item
                            .iter()
                            .any(|item| owned_lower.contains(&item.to_ascii_lowercase()));
                        let claimed = manually_claimed || auto_claimed;
                        let state_rank = if claimed {
                            1
                        } else if report
                            .estimated_years_played
                            .is_some_and(|years| m.years <= years)
                        {
                            0
                        } else {
                            2
                        };
                        (m, state_rank, manually_claimed)
                    })
                    .collect();
                entries.sort_by_key(|(m, rank, _)| (*rank, std::cmp::Reverse(m.years)));

                ui.add_space(4.0);
                aqw_card(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 6.0;
                    for (m, state_rank, manually_claimed) in entries {
                        let (badge_txt, badge_col) = match state_rank {
                            0 => (s.bol_unclaimed, priority_style(m.priority, s).1),
                            1 => (s.bol_claimed, AqwPalette::ONLINE_GREEN),
                            _ => (s.bol_locked, AqwPalette::TEXT_MUTED),
                        };

                        let border_col = if state_rank == 0 {
                            badge_col
                        } else {
                            AqwPalette::BORDER_CTRL
                        };
                        let frame = egui::Frame::new()
                            .fill(AqwPalette::BG_INPUT)
                            .stroke(Stroke::new(1.0, border_col))
                            .corner_radius(CornerRadius::same(3))
                            .inner_margin(Margin::same(8));
                        let target_w = (ui.available_width() - frame.total_margin().sum().x)
                            .floor()
                            .max(60.0);
                        frame.show(ui, |ui| {
                            ui.set_width(target_w);
                            ui.set_max_width(target_w);
                            ui.spacing_mut().item_spacing.y = 3.0;
                            ui.horizontal_wrapped(|ui| {
                                pill(ui, badge_txt, badge_col);
                                ui.label(RichText::new(&m.badge_name).size(12.0).strong().color(
                                    if state_rank == 2 {
                                        AqwPalette::TEXT_MUTED
                                    } else {
                                        Color32::WHITE
                                    },
                                ));
                            });
                            wrap_label(
                                ui,
                                RichText::new(&m.highlight)
                                    .size(11.5)
                                    .color(if state_rank == 2 {
                                        AqwPalette::TEXT_MUTED
                                    } else {
                                        AqwPalette::TEXT_SECONDARY
                                    }),
                            );
                            if state_rank == 0 && !m.rewards.is_empty() {
                                wrap_label(
                                    ui,
                                    RichText::new(m.rewards.join(" + "))
                                        .size(11.0)
                                        .color(AqwPalette::GOLD_SOFT),
                                );
                            }
                            if state_rank == 0 {
                                ui.add_space(3.0);
                                ui.horizontal_wrapped(|ui| {
                                    ui.spacing_mut().item_spacing = vec2(5.0, 4.0);
                                    if m.shop_verified
                                        && let Some(sid) = m.shop_id
                                    {
                                        if aqw_secondary_btn(
                                            ui,
                                            &format!("{} #{sid}", s.btn_open_shop),
                                            false,
                                            22.0,
                                        )
                                        .clicked()
                                        {
                                            bot.spawn_flash_action(
                                                "loadShop",
                                                vec![FlashArg::from(sid as i32)],
                                            );
                                        }
                                    } else if let Some(map) = &m.map {
                                        let label = format!("/join {map}");
                                        if aqw_secondary_btn(ui, &label, false, 22.0).clicked() {
                                            bot.spawn_flash_action(
                                                "joinMap",
                                                vec![
                                                    FlashArg::from(map.as_str()),
                                                    FlashArg::from("Enter"),
                                                    FlashArg::from("Spawn"),
                                                ],
                                            );
                                        }
                                    } else if aqw_secondary_btn(ui, s.btn_open_bol, false, 22.0)
                                        .clicked()
                                    {
                                        actions::open_book_of_lore(ctx, bot, bridge);
                                    }

                                    ui.add_enabled_ui(!busy, |ui| {
                                        if aqw_secondary_btn(
                                            ui,
                                            s.btn_sync_equip_reward,
                                            false,
                                            22.0,
                                        )
                                        .clicked()
                                        {
                                            actions::sync_and_equip(
                                                ctx, bot, catalog, bridge, state,
                                            );
                                        }
                                    });

                                    if aqw_secondary_btn(ui, s.btn_mark_claimed, false, 22.0)
                                        .clicked()
                                    {
                                        if !state.preferences.claimed_milestones.contains(&m.years)
                                        {
                                            state.preferences.claimed_milestones.push(m.years);
                                        }
                                        bridge.recompute_with_preferences(cat, &state.preferences);
                                    }
                                });
                            } else if state_rank == 1 && manually_claimed {
                                ui.add_space(2.0);
                                if aqw_secondary_btn(ui, s.btn_unmark_claimed, false, 20.0)
                                    .clicked()
                                {
                                    state
                                        .preferences
                                        .claimed_milestones
                                        .retain(|&y| y != m.years);
                                    bridge.recompute_with_preferences(cat, &state.preferences);
                                }
                            }
                        });
                    }
                });
            }
        } else {
            // Badge Vault & Unclaimed Shop Scanner
            section_header(ui, s.sec_badge_vault);

            aqw_card(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 6.0;
                ui.horizontal_wrapped(|ui| {
                    pill(
                        ui,
                        &format!("{} Badges", bol.total_badges),
                        AqwPalette::GOLD_SOFT,
                    );
                    if bol.unclaimed_mapped_count > 0 {
                        pill(
                            ui,
                            &format!("{} {}", bol.unclaimed_mapped_count, s.bol_unclaimed),
                            AqwPalette::LATENCY_YELLOW,
                        );
                    }
                    ui.add_enabled_ui(!busy, |ui| {
                        if aqw_secondary_btn(ui, s.btn_load_charpage_badges, false, 22.0).clicked()
                        {
                            actions::force_refresh_badges(ctx, bot, catalog, bridge, state);
                        }
                    });
                });

                if bol.badge_vault.is_empty() {
                    wrap_label(
                        ui,
                        RichText::new(s.bol_badges_not_loaded)
                            .size(11.5)
                            .color(AqwPalette::TEXT_SECONDARY),
                    );
                } else {
                    let search_w = ui.available_width().max(120.0);
                    aqw_text_input(
                        ui,
                        &mut state.bol_badge_search,
                        s.bol_badge_search_hint,
                        search_w,
                    );

                    let count_cat =
                        |k: &str| -> usize { bol.category_counts.get(k).copied().unwrap_or(0) };
                    let filters: [(BadgeVaultFilter, String); 8] = [
                        (
                            BadgeVaultFilter::All,
                            format!("{} ({})", s.bol_filter_all, bol.total_badges),
                        ),
                        (
                            BadgeVaultFilter::Unclaimed,
                            format!(
                                "{} ({})",
                                s.bol_filter_unclaimed, bol.unclaimed_mapped_count
                            ),
                        ),
                        (
                            BadgeVaultFilter::YearsAndUpholder,
                            format!(
                                "{} ({})",
                                s.bol_filter_years,
                                count_cat("years_and_upholder")
                            ),
                        ),
                        (
                            BadgeVaultFilter::HeroMart,
                            format!("{} ({})", s.bol_filter_heromart, count_cat("heromart")),
                        ),
                        (
                            BadgeVaultFilter::Lqs,
                            format!("{} ({})", s.bol_filter_lqs, count_cat("lqs")),
                        ),
                        (
                            BadgeVaultFilter::BonusPackage,
                            format!("{} ({})", s.bol_filter_bonus, count_cat("bonus_package")),
                        ),
                        (
                            BadgeVaultFilter::Support,
                            format!("{} ({})", s.bol_filter_support, count_cat("support")),
                        ),
                        (
                            BadgeVaultFilter::Epic,
                            format!("{} ({})", s.bol_filter_epic, count_cat("epic")),
                        ),
                    ];
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
                        for (flt, lbl) in &filters {
                            let active = state.bol_badge_filter == *flt;
                            if aqw_secondary_btn(ui, lbl, active, 21.0).clicked() {
                                state.bol_badge_filter = *flt;
                            }
                        }
                    });

                    let query = state.bol_badge_search.trim().to_ascii_lowercase();
                    let filtered: Vec<_> = bol
                        .badge_vault
                        .iter()
                        .filter(|entry| {
                            let cat_ok = match state.bol_badge_filter {
                                BadgeVaultFilter::All => true,
                                BadgeVaultFilter::Unclaimed => {
                                    entry.status == BadgeClaimStatus::Unclaimed
                                }
                                BadgeVaultFilter::YearsAndUpholder => {
                                    entry.category == BadgeCategory::YearsAndUpholder
                                }
                                BadgeVaultFilter::HeroMart => {
                                    entry.category == BadgeCategory::HeroMart
                                }
                                BadgeVaultFilter::Lqs => entry.category == BadgeCategory::Lqs,
                                BadgeVaultFilter::BonusPackage => {
                                    entry.category == BadgeCategory::BonusPackage
                                }
                                BadgeVaultFilter::Support => {
                                    entry.category == BadgeCategory::Support
                                }
                                BadgeVaultFilter::Epic => entry.category == BadgeCategory::Epic,
                            };
                            if !cat_ok {
                                return false;
                            }
                            if query.is_empty() {
                                return true;
                            }
                            entry.title.to_ascii_lowercase().contains(&query)
                                || entry.raw_category.to_ascii_lowercase().contains(&query)
                                || entry.description.to_ascii_lowercase().contains(&query)
                                || entry
                                    .highlight
                                    .as_deref()
                                    .is_some_and(|h| h.to_ascii_lowercase().contains(&query))
                        })
                        .collect();

                    if filtered.is_empty() {
                        wrap_label(
                            ui,
                            RichText::new(s.bol_no_matching_badges)
                                .size(11.5)
                                .color(AqwPalette::TEXT_MUTED),
                        );
                    } else {
                        for entry in filtered {
                            let (status_txt, status_col) = match entry.status {
                                BadgeClaimStatus::Unclaimed => {
                                    (s.bol_unclaimed, AqwPalette::LATENCY_YELLOW)
                                }
                                BadgeClaimStatus::Claimed => {
                                    (s.bol_claimed, AqwPalette::ONLINE_GREEN)
                                }
                                BadgeClaimStatus::BadgeOwned => {
                                    (s.bol_badge_owned, AqwPalette::TEXT_SECONDARY)
                                }
                            };
                            let border_col = if entry.status == BadgeClaimStatus::Unclaimed {
                                AqwPalette::LATENCY_YELLOW
                            } else {
                                AqwPalette::BORDER_CTRL
                            };
                            let frame = egui::Frame::new()
                                .fill(AqwPalette::BG_INPUT)
                                .stroke(Stroke::new(1.0, border_col))
                                .corner_radius(CornerRadius::same(3))
                                .inner_margin(Margin::same(7));
                            let target_w = (ui.available_width() - frame.total_margin().sum().x)
                                .floor()
                                .max(60.0);
                            frame.show(ui, |ui| {
                                ui.set_width(target_w);
                                ui.set_max_width(target_w);
                                ui.spacing_mut().item_spacing.y = 3.0;
                                ui.horizontal_wrapped(|ui| {
                                    pill(ui, status_txt, status_col);
                                    ui.label(
                                        RichText::new(&entry.title)
                                            .size(11.5)
                                            .strong()
                                            .color(Color32::WHITE),
                                    );
                                    if !entry.raw_category.is_empty() {
                                        pill(ui, &entry.raw_category, AqwPalette::TEXT_MUTED);
                                    }
                                });
                                if let Some(hl) = &entry.highlight {
                                    wrap_label(
                                        ui,
                                        RichText::new(hl).size(11.0).color(AqwPalette::GOLD_SOFT),
                                    );
                                } else if !entry.description.is_empty() {
                                    wrap_label(
                                        ui,
                                        RichText::new(&entry.description)
                                            .size(11.0)
                                            .color(AqwPalette::TEXT_SECONDARY),
                                    );
                                }
                                if let Some(matched) = &entry.matched_item {
                                    wrap_label(
                                        ui,
                                        RichText::new(format!("Item: {matched}"))
                                            .size(10.5)
                                            .color(AqwPalette::ONLINE_GREEN),
                                    );
                                }
                                ui.horizontal_wrapped(|ui| {
                                    ui.spacing_mut().item_spacing = vec2(5.0, 3.0);
                                    if let Some(sid) = entry.recorded_shop_id
                                        && aqw_secondary_btn(
                                            ui,
                                            &format!("{} #{sid}", s.btn_open_shop),
                                            false,
                                            20.0,
                                        )
                                        .clicked()
                                    {
                                        bot.spawn_flash_action(
                                            "loadShop",
                                            vec![FlashArg::from(sid as i32)],
                                        );
                                    }
                                    if let Some(map) = &entry.map
                                        && aqw_map_jump_btn(ui, map).clicked()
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
                                    if entry.status != BadgeClaimStatus::Claimed
                                        && aqw_secondary_btn(ui, s.btn_open_bol, false, 20.0)
                                            .clicked()
                                    {
                                        actions::open_book_of_lore(ctx, bot, bridge);
                                    }
                                    if let Some(cat) = catalog.map(Arc::as_ref) {
                                        if entry.manually_claimed {
                                            if aqw_secondary_btn(
                                                ui,
                                                s.btn_unmark_claimed,
                                                false,
                                                20.0,
                                            )
                                            .clicked()
                                            {
                                                state.preferences.claimed_badges.retain(|b| {
                                                    !b.eq_ignore_ascii_case(&entry.title)
                                                });
                                                bridge.recompute_with_preferences(
                                                    cat,
                                                    &state.preferences,
                                                );
                                            }
                                        } else if entry.status != BadgeClaimStatus::Claimed
                                            && aqw_secondary_btn(
                                                ui,
                                                s.btn_mark_claimed,
                                                false,
                                                20.0,
                                            )
                                            .clicked()
                                        {
                                            if !state
                                                .preferences
                                                .claimed_badges
                                                .iter()
                                                .any(|b| b.eq_ignore_ascii_case(&entry.title))
                                            {
                                                state
                                                    .preferences
                                                    .claimed_badges
                                                    .push(entry.title.clone());
                                            }
                                            bridge.recompute_with_preferences(
                                                cat,
                                                &state.preferences,
                                            );
                                        }
                                    }
                                });
                            });
                        }
                    }
                }
            });
        }
    });
}

#[allow(clippy::too_many_arguments)]
fn show_bol_account_value(
    ctx: &Context,
    ui: &mut Ui,
    bot: &Arc<Bot>,
    catalog: Option<&Arc<GameCatalog>>,
    bridge: &FlashBridge,
    data: &AccountAnalysis,
    state: &PanelState,
    wide: bool,
    s: &Strings,
    busy: bool,
) {
    let bol = &data.book_of_lore;

    responsive_two_columns(ui, wide, |ui, col| {
        if col == 0 {
            // 1. Wheel of Doom -> WIoDA Tracker
            section_header(ui, s.sec_wheel_of_doom);
            aqw_card(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 6.0;
                let wod = &bol.wheel_of_doom;
                ui.horizontal_wrapped(|ui| {
                    pill(
                        ui,
                        &format!("{} / {} TP", wod.treasure_potions, wod.target),
                        if wod.ready_for_wioda {
                            AqwPalette::ONLINE_GREEN
                        } else {
                            AqwPalette::GOLD_SOFT
                        },
                    );
                    ui.label(
                        RichText::new(format!("{:.1}%", wod.percent))
                            .size(11.5)
                            .strong()
                            .color(Color32::WHITE),
                    );
                    if aqw_map_jump_btn(ui, "doom").clicked() {
                        bot.spawn_flash_action(
                            "joinMap",
                            vec![
                                FlashArg::from("doom"),
                                FlashArg::from("Enter"),
                                FlashArg::from("Spawn"),
                            ],
                        );
                    }
                });
                let frac = (wod.percent / 100.0).clamp(0.0, 1.0);
                ui.add(
                    egui::ProgressBar::new(frac)
                        .fill(if wod.ready_for_wioda {
                            AqwPalette::ONLINE_GREEN
                        } else {
                            AqwPalette::GOLD_SOFT
                        })
                        .desired_height(10.0),
                );
                if wod.ready_for_wioda {
                    wrap_label(
                        ui,
                        RichText::new(s.bol_wioda_ready)
                            .size(11.5)
                            .color(AqwPalette::ONLINE_GREEN),
                    );
                } else {
                    wrap_label(
                        ui,
                        RichText::new(format!("{} {}", wod.remaining, s.bol_wioda_remaining))
                            .size(11.5)
                            .color(AqwPalette::TEXT_SECONDARY),
                    );
                }
            });

            ui.add_space(6.0);

            // 2. Free 1,500 AC/Year & Honourable Hero Tracker
            section_header(ui, s.sec_free_ac_tracker);
            aqw_card(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 5.0;
                if bol.honourable_hero.badges_owned.is_empty() {
                    wrap_label(
                        ui,
                        RichText::new(s.bol_honourable_none)
                            .size(11.5)
                            .color(AqwPalette::TEXT_SECONDARY),
                    );
                } else {
                    ui.horizontal_wrapped(|ui| {
                        pill(
                            ui,
                            &format!(
                                "{} ({})",
                                s.bol_honourable_owned,
                                bol.honourable_hero.badges_owned.len()
                            ),
                            AqwPalette::ONLINE_GREEN,
                        );
                        if let Some(yr) = bol.honourable_hero.latest_year {
                            pill(ui, &format!("Latest: {yr}"), AqwPalette::GOLD_SOFT);
                        }
                    });
                }
                for ev in &bol.honourable_hero.free_ac_calendar {
                    aqw_inset_box(ui, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            pill(ui, &format!("+{} ACs", ev.amount), AqwPalette::GOLD_SOFT);
                            ui.label(
                                RichText::new(&ev.event_name)
                                    .size(11.5)
                                    .strong()
                                    .color(Color32::WHITE),
                            );
                        });
                        wrap_label(
                            ui,
                            RichText::new(&ev.note)
                                .size(11.0)
                                .color(AqwPalette::TEXT_SECONDARY),
                        );
                    });
                }
            });

            ui.add_space(6.0);

            // 3. Membership & Total AC Milestones
            section_header(ui, s.sec_member_ac_milestones);
            aqw_card(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 5.0;
                if bol.membership_ac_milestones.is_empty() {
                    wrap_label(
                        ui,
                        RichText::new(s.bol_member_ac_empty)
                            .size(11.5)
                            .color(AqwPalette::TEXT_SECONDARY),
                    );
                    ui.add_enabled_ui(!busy, |ui| {
                        if aqw_secondary_btn(ui, s.btn_load_charpage_badges, false, 22.0).clicked()
                        {
                            actions::force_refresh_badges(ctx, bot, catalog, bridge, state);
                        }
                    });
                } else {
                    for ms in &bol.membership_ac_milestones {
                        aqw_inset_box(ui, |ui| {
                            ui.horizontal_wrapped(|ui| {
                                pill(ui, &ms.kind, AqwPalette::GOLD_SOFT);
                                ui.label(
                                    RichText::new(&ms.title)
                                        .size(11.5)
                                        .strong()
                                        .color(Color32::WHITE),
                                );
                            });
                            if !ms.description.is_empty() {
                                wrap_label(
                                    ui,
                                    RichText::new(&ms.description)
                                        .size(11.0)
                                        .color(AqwPalette::TEXT_SECONDARY),
                                );
                            }
                        });
                    }
                    if aqw_secondary_btn(ui, s.btn_open_bol, false, 22.0).clicked() {
                        actions::open_book_of_lore(ctx, bot, bridge);
                    }
                }
            });
        } else {
            // 4. Bonus Package Advisor ($9.95+)
            section_header(ui, s.sec_bonus_packages);
            aqw_card(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 5.0;
                if let Some(next_pick) = &bol.recommended_bonus_package {
                    aqw_inset_box(ui, |ui| {
                        wrap_label(
                            ui,
                            RichText::new(format!("{}: {next_pick}", s.bol_bonus_next_pick))
                                .size(11.5)
                                .strong()
                                .color(AqwPalette::GOLD_SOFT),
                        );
                    });
                } else {
                    wrap_label(
                        ui,
                        RichText::new(s.bol_bonus_all_top_owned)
                            .size(11.5)
                            .color(AqwPalette::ONLINE_GREEN),
                    );
                }

                for pkg in &bol.bonus_packages {
                    aqw_inset_box(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 3.0;
                        ui.horizontal_wrapped(|ui| {
                            pill(
                                ui,
                                &format!("Tier {}", pkg.tier),
                                if pkg.tier == "S" {
                                    AqwPalette::GOLD_SOFT
                                } else {
                                    AqwPalette::TEXT_SECONDARY
                                },
                            );
                            pill(
                                ui,
                                if pkg.owned { s.bol_claimed } else { "PICK" },
                                if pkg.owned {
                                    AqwPalette::ONLINE_GREEN
                                } else {
                                    AqwPalette::LATENCY_YELLOW
                                },
                            );
                            ui.label(
                                RichText::new(&pkg.name)
                                    .size(11.5)
                                    .strong()
                                    .color(Color32::WHITE),
                            );
                        });
                        wrap_label(
                            ui,
                            RichText::new(format!("{} — {}", pkg.role, pkg.why))
                                .size(11.0)
                                .color(AqwPalette::TEXT_SECONDARY),
                        );
                        if let Some(matched) = &pkg.matched_by {
                            wrap_label(
                                ui,
                                RichText::new(matched)
                                    .size(10.5)
                                    .color(AqwPalette::ONLINE_GREEN),
                            );
                        }
                    });
                }
            });

            ui.add_space(6.0);

            // 5. Free Valencia Codes Checklist (/join museum)
            section_header(ui, s.sec_valencia_codes);
            aqw_card(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 5.0;
                ui.horizontal_wrapped(|ui| {
                    wrap_label(
                        ui,
                        RichText::new(s.bol_valencia_hint)
                            .size(11.5)
                            .color(AqwPalette::TEXT_SECONDARY),
                    );
                    if aqw_map_jump_btn(ui, "museum").clicked() {
                        bot.spawn_flash_action(
                            "joinMap",
                            vec![
                                FlashArg::from("museum"),
                                FlashArg::from("Enter"),
                                FlashArg::from("Spawn"),
                            ],
                        );
                    }
                });
                for vc in &bol.valencia_codes {
                    aqw_inset_box(ui, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            pill(
                                ui,
                                if vc.owned {
                                    s.bol_claimed
                                } else {
                                    s.bol_unclaimed
                                },
                                if vc.owned {
                                    AqwPalette::ONLINE_GREEN
                                } else {
                                    AqwPalette::LATENCY_YELLOW
                                },
                            );
                            ui.label(
                                RichText::new(&vc.code)
                                    .size(12.0)
                                    .strong()
                                    .monospace()
                                    .color(AqwPalette::GOLD_SOFT),
                            );
                            if aqw_secondary_btn(ui, "Copy", false, 20.0).clicked() {
                                ui.ctx().copy_text(vc.code.clone());
                                bridge.push_toast(
                                    ToastLevel::Info,
                                    format!("Copied code: {}", vc.code),
                                );
                            }
                        });
                        wrap_label(
                            ui,
                            RichText::new(&vc.reward_hint)
                                .size(11.0)
                                .color(AqwPalette::TEXT_SECONDARY),
                        );
                    });
                }
            });
        }
    });
}

fn show_bol_ioda_advisor(
    ui: &mut Ui,
    report: &grimforge_core::AuditReport,
    wide: bool,
    s: &Strings,
) {
    responsive_two_columns(ui, wide, |ui, col| {
        if col == 0 {
            section_header(ui, s.sec_ioda);
            aqw_card(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 6.0;
                if !report.ioda_advice.anti_regret_rules.is_empty() {
                    ui.label(
                        RichText::new(s.sec_ioda_rules)
                            .size(10.5)
                            .strong()
                            .color(AqwPalette::LATENCY_YELLOW),
                    );
                    aqw_inset_box(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 3.0;
                        for rule in &report.ioda_advice.anti_regret_rules {
                            wrap_label(
                                ui,
                                RichText::new(format!("• {rule}"))
                                    .size(11.5)
                                    .color(AqwPalette::TEXT_SECONDARY),
                            );
                        }
                    });
                }
            });
        } else {
            section_header(ui, s.sec_ioda_picks);
            aqw_card(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 6.0;
                if report.ioda_advice.filtered_picks.is_empty() {
                    wrap_label(
                        ui,
                        RichText::new(s.ioda_none)
                            .size(12.0)
                            .color(AqwPalette::ONLINE_GREEN),
                    );
                } else {
                    let ioda_cat_label = |raw: &str| -> String {
                        match raw.trim().to_ascii_lowercase().as_str() {
                            "collection_chest" => "Collection Chests".to_string(),
                            "rare_cosmetic" => "Rare Cosmetics".to_string(),
                            "rare_farming_pet" => "Rare Farming Pets".to_string(),
                            other => other
                                .split('_')
                                .filter(|w| !w.is_empty())
                                .map(|w| {
                                    let mut chars = w.chars();
                                    match chars.next() {
                                        Some(first) => {
                                            format!(
                                                "{}{}",
                                                first.to_ascii_uppercase(),
                                                chars.as_str()
                                            )
                                        }
                                        None => String::new(),
                                    }
                                })
                                .collect::<Vec<_>>()
                                .join(" "),
                        }
                    };
                    let mut sorted_picks: Vec<_> =
                        report.ioda_advice.filtered_picks.iter().collect();
                    sorted_picks.sort_by(|a, b| {
                        ioda_cat_label(&a.category)
                            .to_ascii_lowercase()
                            .cmp(&ioda_cat_label(&b.category).to_ascii_lowercase())
                            .then_with(|| {
                                a.name
                                    .to_ascii_lowercase()
                                    .cmp(&b.name.to_ascii_lowercase())
                            })
                    });
                    let mut last_pick_cat: Option<String> = None;
                    for pick in sorted_picks {
                        let cat_lbl = ioda_cat_label(&pick.category);
                        if last_pick_cat.as_deref() != Some(cat_lbl.as_str()) {
                            if last_pick_cat.is_some() {
                                ui.add_space(4.0);
                            }
                            section_header(ui, &cat_lbl);
                            last_pick_cat = Some(cat_lbl);
                        }
                        aqw_inset_box(ui, |ui| {
                            ui.spacing_mut().item_spacing.y = 3.0;
                            ui.label(
                                RichText::new(&pick.name)
                                    .size(12.0)
                                    .strong()
                                    .color(Color32::WHITE),
                            );
                            wrap_label(
                                ui,
                                RichText::new(&pick.why)
                                    .size(11.5)
                                    .color(AqwPalette::TEXT_SECONDARY),
                            );
                        });
                    }
                }
            });
        }
    });
}

#[allow(clippy::too_many_arguments)]
fn show_gaps_tab(
    ctx: &Context,
    ui: &mut Ui,
    bot: &Arc<Bot>,
    catalog: Option<&Arc<GameCatalog>>,
    bridge: &FlashBridge,
    data: &AccountAnalysis,
    state: &mut PanelState,
    wide: bool,
    s: &Strings,
    output: &mut ShellOutput,
) {
    let report = &data.audit;
    let missing_farmable_badges = data
        .book_of_lore
        .farmable_badges
        .iter()
        .filter(|b| !b.owned)
        .count();
    let badges_tab_lbl = if missing_farmable_badges > 0 {
        format!("{} ({missing_farmable_badges})", s.goals_tab_badges)
    } else {
        s.goals_tab_badges.to_string()
    };

    aqw_tab_bar(
        ui,
        &[
            (GoalsSubTab::Priorities, s.goals_tab_priorities),
            (GoalsSubTab::FarmsAndPrereqs, s.goals_tab_farms),
            (GoalsSubTab::Factions, s.goals_tab_factions),
            (GoalsSubTab::Badges, badges_tab_lbl.as_str()),
        ],
        &mut state.goals_sub_tab,
        24.0,
    );
    ui.add_space(6.0);

    match state.goals_sub_tab {
        GoalsSubTab::FarmsAndPrereqs => {
            if let Some(cat) = catalog {
                responsive_two_columns(ui, wide, |ui, col| {
                    if col == 0 {
                        show_hard_farm_calculator_section(ui, bot, cat, data, state, s);
                    } else {
                        show_prerequisite_tree_section(
                            ui, bot, cat, bridge, data, state, s, output,
                        );
                    }
                });
            }
            return;
        }
        GoalsSubTab::Factions => {
            if let Some(cat) = catalog {
                state.faction_roadmap_expanded = true;
                show_faction_roadmap_section(ui, bot, cat, bridge, data, state, s);
            }
            return;
        }
        GoalsSubTab::Badges => {
            show_farmable_badges_section(ui, bot, data, state, wide, s);
            return;
        }
        GoalsSubTab::Priorities => {}
    }

    responsive_two_columns(ui, wide, |ui, col| {
        if col == 0 {
            if let Some(cat) = catalog {
                show_next_best_bot_card(ui, bot, cat, bridge, data, state, s, output);
                ui.add_space(6.0);
            }
            section_header(ui, s.sec_missing_classes);
            aqw_card(ui, |ui| {
                if report.missing_core_classes.is_empty() {
                    wrap_label(
                        ui,
                        RichText::new(s.all_core_classes_owned)
                            .size(12.0)
                            .color(AqwPalette::ONLINE_GREEN),
                    );
                } else {
                    ui.spacing_mut().item_spacing.y = 6.0;
                    let mut sorted_classes: Vec<_> = report.missing_core_classes.iter().collect();
                    sorted_classes.sort_by(|a, b| {
                        a.name
                            .to_ascii_lowercase()
                            .cmp(&b.name.to_ascii_lowercase())
                    });
                    for cls in sorted_classes {
                        aqw_inset_box(ui, |ui| {
                            ui.spacing_mut().item_spacing.y = 3.0;
                            ui.horizontal_wrapped(|ui| {
                                ui.label(
                                    RichText::new(&cls.name)
                                        .size(12.0)
                                        .strong()
                                        .color(Color32::WHITE),
                                );
                                for &role in &cls.roles {
                                    pill(ui, role_label(role), AqwPalette::GOLD_TEXT);
                                }
                            });
                            if !cls.prerequisites.is_empty() {
                                wrap_label(
                                    ui,
                                    RichText::new(cls.prerequisites.join(" · "))
                                        .size(11.0)
                                        .color(AqwPalette::TEXT_SECONDARY),
                                );
                            }
                        });
                    }
                }
            });
        } else {
            section_header(ui, s.sec_account_tips);
            aqw_card(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 6.0;
                let busy = bridge.is_busy();
                for tip in &report.dynamic_tips {
                    let (prio_txt, prio_col) = priority_style(tip.priority, s);
                    aqw_inset_box(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 4.0;
                        ui.horizontal_wrapped(|ui| {
                            pill(ui, prio_txt, prio_col);
                            pill(ui, &tip.category, AqwPalette::GOLD_TEXT);
                        });
                        wrap_label(
                            ui,
                            RichText::new(&tip.title)
                                .size(12.0)
                                .strong()
                                .color(Color32::WHITE),
                        );
                        wrap_label(
                            ui,
                            RichText::new(&tip.message)
                                .size(11.5)
                                .color(AqwPalette::TEXT_SECONDARY),
                        );
                        ui.add_space(2.0);
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = vec2(6.0, 4.0);
                            ui.add_enabled_ui(!busy, |ui| {
                                if aqw_secondary_btn(ui, tip.action.label(), false, 22.0).clicked()
                                {
                                    match &tip.action {
                                        TipAction::OpenShop { shop_id, .. } => {
                                            bot.spawn_flash_action(
                                                "loadShop",
                                                vec![FlashArg::from(*shop_id as i32)],
                                            );
                                        }
                                        TipAction::JoinMap { map, .. } => {
                                            bot.spawn_flash_action(
                                                "joinMap",
                                                vec![
                                                    FlashArg::from(map.as_str()),
                                                    FlashArg::from("Enter"),
                                                    FlashArg::from("Spawn"),
                                                ],
                                            );
                                        }
                                        TipAction::OpenMissionBuilder { mission_id, .. } => {
                                            state.selected_mission_id = mission_id.clone();
                                            state.audit_tab = AuditTab::Builder;
                                            rebuild_selected_mission(
                                                catalog.map(Arc::as_ref),
                                                data,
                                                state,
                                                bridge,
                                            );
                                        }
                                        TipAction::RunAutoEnhance { .. } => {
                                            actions::auto_enhance(
                                                ctx, bot, catalog, bridge, state, data,
                                            );
                                        }
                                        TipAction::OpenBookOfLore { .. } => {
                                            actions::open_book_of_lore(ctx, bot, bridge);
                                            state.audit_tab = AuditTab::BookOfLore;
                                        }
                                    }
                                }
                            });
                            if tip.id == "dynamic-acs-legion"
                                && aqw_secondary_btn(ui, s.btn_mark_legion, false, 22.0).clicked()
                            {
                                state.preferences.legion_member_override = Some(true);
                                if let Some(cat) = catalog {
                                    bridge.recompute_with_preferences(cat, &state.preferences);
                                }
                            }
                        });
                    });
                }
                for secret in &report.applicable_secrets {
                    let (prio_txt, prio_col) = priority_style(secret.priority, s);
                    aqw_inset_box(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 4.0;
                        ui.horizontal_wrapped(|ui| {
                            pill(ui, prio_txt, prio_col);
                            pill(
                                ui,
                                category_label(&secret.category, s),
                                AqwPalette::TEXT_MUTED,
                            );
                        });
                        wrap_label(
                            ui,
                            RichText::new(&secret.title)
                                .size(12.0)
                                .strong()
                                .color(Color32::WHITE),
                        );
                        wrap_label(
                            ui,
                            RichText::new(&secret.advice)
                                .size(11.5)
                                .color(AqwPalette::TEXT_SECONDARY),
                        );
                        if secret.id == "bboa-30-dmgall" {
                            ui.add_space(2.0);
                            if aqw_secondary_btn(ui, s.btn_build_gbot, false, 22.0).clicked() {
                                state.selected_mission_id = "bboa-aranx".to_string();
                                state.audit_tab = AuditTab::Builder;
                                rebuild_selected_mission(
                                    catalog.map(Arc::as_ref),
                                    data,
                                    state,
                                    bridge,
                                );
                            }
                        } else if secret.id == "legion-120ac-trick" {
                            ui.add_space(2.0);
                            if aqw_secondary_btn(ui, s.btn_mark_legion, false, 22.0).clicked() {
                                state.preferences.legion_member_override = Some(true);
                                if let Some(cat) = catalog {
                                    bridge.recompute_with_preferences(cat, &state.preferences);
                                }
                            }
                        }
                    });
                }
            });
        }
    });
}

fn show_farmable_badges_section(
    ui: &mut Ui,
    bot: &Arc<Bot>,
    data: &AccountAnalysis,
    state: &mut PanelState,
    wide: bool,
    s: &Strings,
) {
    let all = &data.book_of_lore.farmable_badges;
    let total = all.len();
    let owned_count = all.iter().filter(|b| b.owned).count();

    section_header(ui, s.sec_farmable_badges);
    aqw_card(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 5.0;
        ui.horizontal_wrapped(|ui| {
            pill(
                ui,
                &format!("{owned_count} / {total} Owned"),
                if owned_count >= total && total > 0 {
                    AqwPalette::ONLINE_GREEN
                } else {
                    AqwPalette::GOLD_SOFT
                },
            );
            aqw_checkbox(
                ui,
                &mut state.farmable_badges_hide_owned,
                s.lbl_hide_owned_badges,
            );
        });
        wrap_label(
            ui,
            RichText::new(s.farmable_badges_intro)
                .size(11.5)
                .color(AqwPalette::TEXT_SECONDARY),
        );
    });

    ui.add_space(6.0);

    let groups: [(&str, &str); 3] = [
        ("epic_hero", "EPIC HERO (ENDGAME)"),
        ("core_story", "CORE & STORYLINE"),
        ("forge_ultra", "FORGE & ULTRA"),
    ];

    responsive_two_columns(ui, wide, |ui, col| {
        let slice = if col == 0 { &groups[..1] } else { &groups[1..] };
        for &(cat_key, heading) in slice {
            let items: Vec<_> = all
                .iter()
                .filter(|b| b.category == cat_key)
                .filter(|b| !state.farmable_badges_hide_owned || !b.owned)
                .collect();
            if items.is_empty() {
                continue;
            }
            section_header(ui, heading);
            aqw_card(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 5.0;
                for fb in items {
                    aqw_inset_box(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 3.0;
                        ui.horizontal_wrapped(|ui| {
                            pill(
                                ui,
                                if fb.owned { "OWNED" } else { "MISSING" },
                                if fb.owned {
                                    AqwPalette::ONLINE_GREEN
                                } else {
                                    AqwPalette::LATENCY_YELLOW
                                },
                            );
                            if fb.member_only {
                                pill(ui, "Member", AqwPalette::GOLD_SOFT);
                            }
                            ui.label(
                                RichText::new(&fb.title)
                                    .size(12.0)
                                    .strong()
                                    .color(Color32::WHITE),
                            );
                            if !fb.owned && aqw_map_jump_btn(ui, &fb.map).clicked() {
                                bot.spawn_flash_action(
                                    "joinMap",
                                    vec![
                                        FlashArg::from(fb.map.as_str()),
                                        FlashArg::from("Enter"),
                                        FlashArg::from("Spawn"),
                                    ],
                                );
                            }
                        });
                        wrap_label(
                            ui,
                            RichText::new(&fb.hint)
                                .size(11.0)
                                .color(AqwPalette::TEXT_SECONDARY),
                        );
                        if let Some(matched) = &fb.matched_by {
                            wrap_label(
                                ui,
                                RichText::new(matched)
                                    .size(10.5)
                                    .color(AqwPalette::ONLINE_GREEN),
                            );
                        }
                    });
                }
            });
            ui.add_space(6.0);
        }
    });
}

fn tri_state_color(status: TriState) -> Color32 {
    match status {
        TriState::Satisfied => AqwPalette::ONLINE_GREEN,
        TriState::Missing => AqwPalette::DANGER_RED,
        TriState::ManualCheck => AqwPalette::LATENCY_YELLOW,
    }
}

fn cached_bot_links() -> &'static grimforge_core::BotLinksCatalog {
    static LINKS: std::sync::OnceLock<grimforge_core::BotLinksCatalog> = std::sync::OnceLock::new();
    LINKS.get_or_init(grimforge_core::load_embedded_bot_links)
}

fn load_resolved_bot_for_review(
    bot: &Arc<Bot>,
    cat: &Arc<GameCatalog>,
    bridge: &FlashBridge,
    data: &AccountAnalysis,
    state: &mut PanelState,
    entry_index: usize,
    output: &mut ShellOutput,
) {
    let Some(indexed) = state.bot_pack_entries.get(entry_index).cloned() else {
        bridge.push_toast(
            ToastLevel::Warning,
            "Bot entry is no longer indexed; click Rescan.",
        );
        return;
    };
    let e = &indexed.entry;
    match crate::gbot_gate::hydrate_and_load_gbot_file(
        bot,
        std::path::Path::new(&indexed.path),
        &e.name,
        Some(e.is_story),
        e.recommended_role,
        state.preferences.auto_adapt_bot_on_load,
        Some(cat.as_ref()),
        Some(&data.snapshot),
        Some(&state.preferences),
        Some(&data.loadouts),
    ) {
        Ok(res) => {
            state.last_loaded_bot_path = Some(indexed.path.clone());
            let mut details = Vec::new();
            if let Some(cls) = res.adapted_class {
                details.push(format!("class: {cls}"));
            }
            if let Some(sr) = res.story_resume
                && !sr.skipped_qids.is_empty()
            {
                let next_s = sr
                    .resume_qid
                    .map(|q| format!("Q{q}"))
                    .unwrap_or_else(|| "end".to_string());
                details.push(format!(
                    "resumed at {next_s} (skipped {})",
                    sr.skipped_qids.len()
                ));
            }
            let suffix = if details.is_empty() {
                String::new()
            } else {
                format!(" [{}]", details.join(" | "))
            };
            bridge.push_toast(
                ToastLevel::Success,
                format!("Loaded '{}'{} for review (not started).", e.name, suffix),
            );
            output.switch_panel = Some(RailPanel::Bot);
        }
        Err(err) => {
            bridge.push_toast(
                ToastLevel::Error,
                format!("Failed to load '{}': {err}", e.name),
            );
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn show_next_best_bot_card(
    ui: &mut Ui,
    bot: &Arc<Bot>,
    cat: &Arc<GameCatalog>,
    bridge: &FlashBridge,
    data: &AccountAnalysis,
    state: &mut PanelState,
    s: &Strings,
    output: &mut ShellOutput,
) {
    if state.bot_pack_entries.is_empty() {
        return;
    }
    let pack_entries: Vec<grimforge_core::BotPackEntry> = state
        .bot_pack_entries
        .iter()
        .map(|i| i.entry.clone())
        .collect();
    let prereq_cache_key = format!(
        "{}|{}|{}",
        data.snapshot.captured_at, data.enhancements.reference_level, data.audit.is_legion_member
    );
    let needs_prereq_recompute = state.cached_prereqs.as_ref().is_none_or(|(k, stories, _)| {
        *k != prereq_cache_key || *stories != state.preferences.completed_stories
    });
    if needs_prereq_recompute {
        let computed = evaluate_prerequisite_tree(
            cat,
            &data.snapshot,
            &state.preferences,
            data.enhancements.reference_level,
            data.audit.is_legion_member,
        );
        state.cached_prereqs = Some((
            prereq_cache_key,
            state.preferences.completed_stories.clone(),
            computed,
        ));
    }
    let tree = state
        .cached_prereqs
        .as_ref()
        .map(|(_, _, t)| t.clone())
        .unwrap_or_default();
    let Some(best) =
        grimforge_core::resolve_next_best_bot(cached_bot_links(), &tree, &pack_entries)
    else {
        return;
    };
    let best_idx = best.entry_index;
    let bot_name = best.entry.name.clone();
    let target_label = best.target_label;
    let reason = best.reason;

    section_header(ui, s.sec_next_best_bot);
    aqw_card(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 3.0);
            ui.label(
                RichText::new(&bot_name)
                    .size(12.0)
                    .strong()
                    .color(AqwPalette::GOLD_TEXT),
            );
            pill(ui, &target_label, AqwPalette::CLASS_CYAN);
            if aqw_primary_btn(ui, s.btn_adapt_run_bot, 22.0)
                .on_hover_text(s.tip_adapt_run_bot)
                .clicked()
            {
                load_resolved_bot_for_review(bot, cat, bridge, data, state, best_idx, output);
            }
        });
        if !reason.is_empty() {
            ui.label(
                RichText::new(format!("{} {reason}", s.lbl_matched_via))
                    .size(10.0)
                    .color(AqwPalette::TEXT_MUTED),
            );
        }
    });
}

#[allow(clippy::too_many_arguments)]
fn show_prerequisite_tree_section(
    ui: &mut Ui,
    bot: &Arc<Bot>,
    cat: &Arc<GameCatalog>,
    bridge: &FlashBridge,
    data: &AccountAnalysis,
    state: &mut PanelState,
    s: &Strings,
    output: &mut ShellOutput,
) {
    let prereq_cache_key = format!(
        "{}|{}|{}",
        data.snapshot.captured_at, data.enhancements.reference_level, data.audit.is_legion_member
    );
    let needs_prereq_recompute = state.cached_prereqs.as_ref().is_none_or(|(k, stories, _)| {
        *k != prereq_cache_key || *stories != state.preferences.completed_stories
    });
    if needs_prereq_recompute {
        let computed = evaluate_prerequisite_tree(
            cat,
            &data.snapshot,
            &state.preferences,
            data.enhancements.reference_level,
            data.audit.is_legion_member,
        );
        state.cached_prereqs = Some((
            prereq_cache_key,
            state.preferences.completed_stories.clone(),
            computed,
        ));
    }
    let tree = state
        .cached_prereqs
        .as_ref()
        .map(|(_, _, t)| t.clone())
        .unwrap_or_default();

    section_header(ui, s.sec_prereq_tree);
    aqw_card(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 5.0;

        // Category filter strip + Hide Completed toggle.
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
            if aqw_secondary_btn(ui, s.btn_all, state.prereq_category_filter.is_none(), 21.0)
                .clicked()
            {
                state.prereq_category_filter = None;
            }
            for category in PrerequisiteCategory::ALL {
                let lbl = category.label();
                if aqw_secondary_btn(
                    ui,
                    lbl,
                    state.prereq_category_filter == Some(category),
                    21.0,
                )
                .clicked()
                {
                    state.prereq_category_filter = Some(category);
                }
            }
        });

        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(8.0, 3.0);
            aqw_checkbox(ui, &mut state.prereq_hide_completed, s.opt_hide_completed);
            if aqw_secondary_btn(ui, s.btn_check_story_live, false, 21.0)
                .on_hover_text(s.tip_check_story_live)
                .clicked()
            {
                if !bot.is_logged_in() {
                    bridge.push_toast(ToastLevel::Warning, s.msg_login_story_check);
                } else {
                    let pack_entries: Vec<grimforge_core::BotPackEntry> = state
                        .bot_pack_entries
                        .iter()
                        .map(|i| i.entry.clone())
                        .collect();
                    let links = cached_bot_links();
                    let mut verified_count = 0usize;
                    let mut changed = false;
                    for target in &tree {
                        for node in &target.nodes {
                            if node.status != TriState::ManualCheck {
                                continue;
                            }
                            let Some(story_id) = node.story_id.as_deref() else {
                                continue;
                            };
                            let Some(matched) = grimforge_core::resolve_bot_for_target(
                                links,
                                story_id,
                                &node.label,
                                (!target.action_map.trim().is_empty())
                                    .then_some(target.action_map.as_str()),
                                &pack_entries,
                            ) else {
                                continue;
                            };
                            if matched.entry.completion_quest_ids.is_empty() {
                                continue;
                            }
                            let done_set = crate::gbot_gate::query_completed_quests_live(
                                bot,
                                &matched.entry.completion_quest_ids,
                            );
                            if matched
                                .entry
                                .completion_quest_ids
                                .iter()
                                .all(|q| done_set.contains(q))
                            {
                                verified_count += 1;
                                grimforge_core::set_story_completed(
                                    &mut state.preferences,
                                    story_id,
                                    true,
                                );
                                changed = true;
                            }
                        }
                    }
                    if changed {
                        let user = state.preferences.username.clone();
                        if !user.trim().is_empty() {
                            let _ = bridge.storage().save_preferences(&user, &state.preferences);
                        }
                    }
                    bridge.push_toast(
                        ToastLevel::Info,
                        format!("{}: {verified_count}", s.btn_check_story_live),
                    );
                }
            }
        });

        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 2.0);
            aqw_status_badge(
                ui,
                StatusIcon::Ok,
                s.lbl_prereq_met_short,
                AqwPalette::ONLINE_GREEN,
            );
            aqw_status_badge(
                ui,
                StatusIcon::Missing,
                s.lbl_prereq_need_short,
                AqwPalette::DANGER_RED,
            );
            aqw_status_badge(
                ui,
                StatusIcon::Manual,
                s.lbl_prereq_check_short,
                AqwPalette::LATENCY_YELLOW,
            );
        });

        let mut story_toggles: Vec<(String, bool)> = Vec::new();
        let mut shown_count = 0usize;

        let mut sorted_tree: Vec<_> = tree
            .iter()
            .filter(|target| {
                if let Some(filter) = state.prereq_category_filter
                    && target.category != filter
                {
                    return false;
                }
                let is_completed = target.already_completed || target.status == TriState::Satisfied;
                !(state.prereq_hide_completed && is_completed)
            })
            .collect();
        sorted_tree.sort_by(|a, b| {
            let cat_a = a.category.label().to_ascii_lowercase();
            let cat_b = b.category.label().to_ascii_lowercase();
            cat_a.cmp(&cat_b).then_with(|| {
                a.name
                    .to_ascii_lowercase()
                    .cmp(&b.name.to_ascii_lowercase())
            })
        });

        let mut last_prereq_cat: Option<PrerequisiteCategory> = None;
        for target in sorted_tree {
            shown_count += 1;
            let is_completed = target.already_completed || target.status == TriState::Satisfied;
            if state.prereq_category_filter.is_none() && last_prereq_cat != Some(target.category) {
                if last_prereq_cat.is_some() {
                    ui.add_space(4.0);
                }
                section_header(ui, target.category.label());
                last_prereq_cat = Some(target.category);
            }

            let mut expanded = state.prereq_expanded_targets.contains(&target.id);
            let (header_icon, status_col) =
                if target.already_completed || target.status == TriState::Satisfied {
                    (StatusIcon::Ok, AqwPalette::ONLINE_GREEN)
                } else if target.missing_count > 0 {
                    (StatusIcon::Missing, tri_state_color(target.status))
                } else {
                    (StatusIcon::Manual, AqwPalette::LATENCY_YELLOW)
                };
            let total_prereqs = target.ok_count + target.missing_count + target.manual_count;
            let progress_badge = if target.already_completed {
                s.badge_done.to_string()
            } else {
                format!("{}/{}", target.ok_count, total_prereqs.max(1))
            };
            let badge_tip = format!(
                "{} {}, {} {}, {} {}",
                target.ok_count,
                s.lbl_prereq_met_short,
                target.missing_count,
                s.lbl_prereq_need_short,
                target.manual_count,
                s.lbl_prereq_check_short
            );

            let matched_bot_idx = if !is_completed && !state.bot_pack_entries.is_empty() {
                let pack_entries: Vec<grimforge_core::BotPackEntry> = state
                    .bot_pack_entries
                    .iter()
                    .map(|i| i.entry.clone())
                    .collect();
                grimforge_core::resolve_bot_for_target(
                    cached_bot_links(),
                    &target.id,
                    &target.name,
                    (!target.action_map.trim().is_empty()).then_some(target.action_map.as_str()),
                    &pack_entries,
                )
                .map(|m| (m.entry_index, m.entry.name.clone()))
            } else {
                None
            };

            let was_expanded = expanded;
            aqw_collapsible_header(
                ui,
                &target.name,
                &mut expanded,
                Some((header_icon, &progress_badge, status_col)),
            )
            .on_hover_text(badge_tip);
            if expanded != was_expanded {
                if expanded {
                    state.prereq_expanded_targets.insert(target.id.clone());
                } else {
                    state.prereq_expanded_targets.remove(&target.id);
                }
            }

            if expanded {
                aqw_inset_box(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 5.0;
                    wrap_label(
                        ui,
                        RichText::new(&target.summary)
                            .size(11.0)
                            .color(AqwPalette::TEXT_SECONDARY),
                    );

                    // Direct action shortcuts for this target.
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = vec2(5.0, 3.0);
                        if aqw_map_jump_btn(ui, &target.action_map).clicked() {
                            bot.spawn_flash_action(
                                "joinMap",
                                vec![
                                    FlashArg::from(target.action_map.as_str()),
                                    FlashArg::from("Enter"),
                                    FlashArg::from("Spawn"),
                                ],
                            );
                        }
                        if let Some(mid) = &target.mission_id
                            && aqw_secondary_btn(ui, s.btn_build_mission, false, 20.0).clicked()
                        {
                            state.selected_mission_id = mid.clone();
                            state.audit_tab = AuditTab::Builder;
                            rebuild_selected_mission(Some(cat.as_ref()), data, state, bridge);
                        }
                        if let Some((matched_idx, matched_name)) = matched_bot_idx {
                            let bot_tip = format!("{}: '{matched_name}'", s.btn_adapt_run_bot);
                            if aqw_secondary_btn(ui, s.btn_run_bot, false, 20.0)
                                .on_hover_text(bot_tip)
                                .clicked()
                            {
                                load_resolved_bot_for_review(
                                    bot,
                                    cat,
                                    bridge,
                                    data,
                                    state,
                                    matched_idx,
                                    output,
                                );
                            }
                        }
                        if target.category == PrerequisiteCategory::Forge
                            && aqw_secondary_btn(ui, s.btn_open_forge, false, 20.0).clicked()
                        {
                            output.switch_panel = Some(RailPanel::Loadout);
                        }
                    });

                    // Structured 2-zone checklist rows (deduplicates parent action_map).
                    for node in &target.nodes {
                        render_prereq_node(
                            ui,
                            bot,
                            node,
                            0,
                            Some(target.action_map.as_str()),
                            &mut story_toggles,
                        );
                    }
                });
            }
        }

        if shown_count == 0 {
            wrap_label(
                ui,
                RichText::new(s.msg_all_targets_done)
                    .size(11.5)
                    .color(AqwPalette::ONLINE_GREEN),
            );
        }

        if !story_toggles.is_empty() {
            for (story_id, completed) in story_toggles {
                set_story_completed(&mut state.preferences, &story_id, completed);
            }
            bridge.recompute_with_preferences(cat, &state.preferences);
        }
    });
}

fn render_prereq_node(
    ui: &mut Ui,
    bot: &Arc<Bot>,
    node: &EvaluatedPrereqNode,
    depth: usize,
    parent_map: Option<&str>,
    story_toggles: &mut Vec<(String, bool)>,
) {
    let indent = (depth as f32) * 14.0;
    let col = tri_state_color(node.status);
    let status_icon = match node.status {
        TriState::Satisfied => StatusIcon::Ok,
        TriState::Missing => StatusIcon::Missing,
        TriState::ManualCheck => StatusIcon::Manual,
    };

    // Only show a row-level map jump button when the requirement points to a distinct map.
    let row_map = node.action_map.as_deref().filter(|m| {
        !m.trim().is_empty() && !parent_map.is_some_and(|pm| pm.eq_ignore_ascii_case(m.trim()))
    });

    ui.horizontal(|ui| {
        if indent > 0.0 {
            ui.add_space(indent);
        }
        let frame = egui::Frame::new()
            .fill(AqwPalette::BG_ROW)
            .stroke(Stroke::new(1.0, AqwPalette::BORDER_HAIR))
            .corner_radius(CornerRadius::same(3))
            .inner_margin(Margin::symmetric(8, 5));
        let target_w = (ui.available_width() - frame.total_margin().sum().x)
            .floor()
            .max(120.0);
        frame.show(ui, |ui| {
            ui.set_width(target_w);
            ui.set_max_width(target_w);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 7.0;
                if let Some(story_id) = &node.story_id {
                    let mut checked = node.manual_override;
                    if aqw_checkbox(ui, &mut checked, "").changed() {
                        story_toggles.push((story_id.clone(), checked));
                    }
                }
                aqw_status_icon(ui, status_icon, col);

                let right_reserve =
                    row_map.map_or(0.0, |m| (m.len() as f32 * 6.5 + 32.0).max(66.0));
                let text_w = (ui.available_width() - right_reserve - 6.0).max(80.0);
                ui.vertical(|ui| {
                    ui.set_max_width(text_w);
                    ui.spacing_mut().item_spacing.y = 1.0;
                    wrap_label(
                        ui,
                        RichText::new(&node.label)
                            .size(11.5)
                            .color(AqwPalette::TEXT_PRIMARY),
                    );
                    if !node.detail.is_empty() {
                        wrap_label(
                            ui,
                            RichText::new(&node.detail)
                                .size(10.0)
                                .color(AqwPalette::TEXT_MUTED),
                        );
                    }
                });

                if let Some(map) = row_map {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if aqw_map_jump_btn(ui, map).clicked() {
                            bot.spawn_flash_action(
                                "joinMap",
                                vec![
                                    FlashArg::from(map),
                                    FlashArg::from("Enter"),
                                    FlashArg::from("Spawn"),
                                ],
                            );
                        }
                    });
                }
            });
        });
    });

    for child in &node.children {
        render_prereq_node(ui, bot, child, depth + 1, parent_map, story_toggles);
    }
}

fn show_hard_farm_calculator_section(
    ui: &mut Ui,
    bot: &Arc<Bot>,
    catalog: &GameCatalog,
    data: &AccountAnalysis,
    state: &mut PanelState,
    s: &Strings,
) {
    let Ok(hf_catalog) = embedded_hard_farms() else {
        return;
    };

    if !state.hard_farm_filter_initialized {
        state.hard_farm_filter = HardFarmFilter::for_snapshot(&data.snapshot);
        state.hard_farm_filter_initialized = true;
    }

    let needs_hf_recompute = state.cached_hard_farms.as_ref().is_none_or(|(cap, f, _)| {
        *cap != data.snapshot.captured_at || *f != state.hard_farm_filter
    });
    if needs_hf_recompute {
        let computed = evaluate_hard_farms(hf_catalog, &data.snapshot, &state.hard_farm_filter);
        state.cached_hard_farms = Some((
            data.snapshot.captured_at.clone(),
            state.hard_farm_filter.clone(),
            computed,
        ));
    }
    let evaluated = state
        .cached_hard_farms
        .as_ref()
        .map(|(_, _, v)| v.clone())
        .unwrap_or_default();

    section_header(ui, s.sec_hard_farm_calc);
    aqw_card(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 5.0;
        wrap_label(
            ui,
            RichText::new(s.lbl_hard_farm_hint)
                .size(10.5)
                .color(AqwPalette::TEXT_MUTED),
        );

        aqw_text_input(
            ui,
            &mut state.hard_farm_filter.search,
            s.ph_search_hard_farms,
            ui.available_width(),
        );

        // OSS-04 Collection filters (auto-aligned with live is_member on initial sync).
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 3.0);
            aqw_checkbox(
                ui,
                &mut state.hard_farm_filter.non_legend,
                s.opt_filter_non_legend,
            );
            aqw_checkbox(
                ui,
                &mut state.hard_farm_filter.ac_only,
                s.opt_filter_ac_only,
            );
            aqw_checkbox(
                ui,
                &mut state.hard_farm_filter.non_rare,
                s.opt_filter_non_rare,
            );
            aqw_checkbox(
                ui,
                &mut state.hard_farm_filter.non_seasonal,
                s.opt_filter_non_seasonal,
            );
            aqw_checkbox(
                ui,
                &mut state.hard_farm_filter.hide_completed,
                s.opt_hide_completed,
            );
        });

        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(4.0, 3.0);
            if aqw_secondary_btn(
                ui,
                s.btn_all,
                state.hard_farm_filter.category.is_none(),
                21.0,
            )
            .clicked()
            {
                state.hard_farm_filter.category = None;
            }
            for cat in HardFarmCategory::ALL {
                if aqw_secondary_btn(
                    ui,
                    cat.label(),
                    state.hard_farm_filter.category == Some(cat),
                    21.0,
                )
                .clicked()
                {
                    state.hard_farm_filter.category = Some(cat);
                }
            }
        });

        if evaluated.is_empty() {
            wrap_label(
                ui,
                RichText::new(s.msg_no_hard_farm_match)
                    .size(11.0)
                    .color(AqwPalette::TEXT_MUTED),
            );
            return;
        }

        let logged_in = bot.player_snapshot().logged_in;
        let mut sorted_evaluated: Vec<_> = evaluated.iter().collect();
        sorted_evaluated.sort_by(|a, b| {
            a.category
                .label()
                .to_ascii_lowercase()
                .cmp(&b.category.label().to_ascii_lowercase())
                .then_with(|| {
                    a.name
                        .to_ascii_lowercase()
                        .cmp(&b.name.to_ascii_lowercase())
                })
        });
        let mut last_hf_cat: Option<HardFarmCategory> = None;
        for target in sorted_evaluated {
            if state.hard_farm_filter.category.is_none() && last_hf_cat != Some(target.category) {
                if last_hf_cat.is_some() {
                    ui.add_space(4.0);
                }
                section_header(ui, target.category.label());
                last_hf_cat = Some(target.category);
            }
            let mut expanded = state.hard_farm_expanded_targets.contains(&target.id);
            let (badge_icon, badge_text, badge_color) = if target.target_owned {
                (
                    StatusIcon::Ok,
                    s.lbl_farm_owned.to_string(),
                    AqwPalette::ONLINE_GREEN,
                )
            } else {
                let pct_color = if target.completion_pct >= 75.0 {
                    AqwPalette::ONLINE_GREEN
                } else if target.completion_pct >= 30.0 {
                    AqwPalette::GOLD_SOFT
                } else {
                    AqwPalette::TEXT_SECONDARY
                };
                (
                    if target.completion_pct >= 75.0 {
                        StatusIcon::Info
                    } else {
                        StatusIcon::Missing
                    },
                    format!(
                        "{:.0}% · {}/{}",
                        target.completion_pct, target.satisfied_materials, target.total_materials
                    ),
                    pct_color,
                )
            };

            let was_expanded = expanded;
            aqw_collapsible_header(
                ui,
                &target.name,
                &mut expanded,
                Some((badge_icon, &badge_text, badge_color)),
            );
            if expanded != was_expanded {
                if expanded {
                    state.hard_farm_expanded_targets.insert(target.id.clone());
                } else {
                    state.hard_farm_expanded_targets.remove(&target.id);
                }
            }

            if !expanded {
                continue;
            }

            aqw_inset_box(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 5.0;
                wrap_label(
                    ui,
                    RichText::new(&target.summary)
                        .size(10.5)
                        .color(AqwPalette::TEXT_SECONDARY),
                );

                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(5.0, 3.0);
                    if target.requires_member {
                        pill(ui, "Legend", AqwPalette::LATENCY_YELLOW);
                    }
                    if target.ac {
                        pill(ui, "AC", AqwPalette::CLASS_CYAN);
                    }
                    ui.add_enabled_ui(logged_in, |ui| {
                        if aqw_map_jump_btn(ui, &target.action_map).clicked() {
                            bot.spawn_flash_action(
                                "joinMap",
                                vec![
                                    FlashArg::from(target.action_map.as_str()),
                                    FlashArg::from("Enter"),
                                    FlashArg::from("Spawn"),
                                ],
                            );
                        }
                    });
                    if let Some(mid) = &target.mission_id
                        && catalog.missions.iter().any(|m| m.id == *mid)
                        && aqw_primary_btn(ui, s.btn_open_builder_mission, 20.0).clicked()
                    {
                        state.selected_mission_id = mid.clone();
                        state.audit_tab = AuditTab::Builder;
                    }
                });

                for mat in &target.materials {
                    let (mat_icon, status_color) = if mat.is_satisfied() {
                        (StatusIcon::Ok, AqwPalette::ONLINE_GREEN)
                    } else if mat.owned_total > 0 {
                        (StatusIcon::Warn, AqwPalette::GOLD_SOFT)
                    } else {
                        (StatusIcon::Missing, AqwPalette::DANGER_RED)
                    };

                    let frame = egui::Frame::new()
                        .fill(AqwPalette::BG_ROW)
                        .stroke(Stroke::new(1.0, AqwPalette::BORDER_HAIR))
                        .corner_radius(CornerRadius::same(3))
                        .inner_margin(Margin::symmetric(8, 5));
                    let target_w = (ui.available_width() - frame.total_margin().sum().x)
                        .floor()
                        .max(120.0);
                    frame.show(ui, |ui| {
                        ui.set_width(target_w);
                        ui.set_max_width(target_w);
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 7.0;
                            aqw_status_icon(ui, mat_icon, status_color);

                            let show_map = mat.missing > 0
                                && !mat.map.trim().is_empty()
                                && !mat.map.eq_ignore_ascii_case(&target.action_map);
                            let right_reserve = if mat.missing > 0 {
                                let map_w = if show_map {
                                    (mat.map.len() as f32 * 6.5 + 32.0).max(66.0)
                                } else {
                                    0.0
                                };
                                map_w + 54.0
                            } else {
                                0.0
                            };
                            let text_w = (ui.available_width() - right_reserve - 6.0).max(80.0);

                            ui.vertical(|ui| {
                                ui.set_max_width(text_w);
                                ui.spacing_mut().item_spacing.y = 1.0;
                                let count_txt = if mat.owned_bank > 0 {
                                    format!(
                                        "{}/{} (Inv {} + Bank {})",
                                        mat.owned_total, mat.needed, mat.owned_inv, mat.owned_bank
                                    )
                                } else {
                                    format!("{}/{}", mat.owned_total, mat.needed)
                                };
                                ui.horizontal_wrapped(|ui| {
                                    ui.spacing_mut().item_spacing = vec2(6.0, 1.0);
                                    ui.label(
                                        RichText::new(&mat.name)
                                            .size(11.0)
                                            .strong()
                                            .color(Color32::WHITE),
                                    );
                                    ui.label(
                                        RichText::new(count_txt).size(10.5).color(status_color),
                                    );
                                });
                                if let Some(note) = &mat.note {
                                    wrap_label(
                                        ui,
                                        RichText::new(note).size(9.8).color(AqwPalette::TEXT_MUTED),
                                    );
                                }
                            });

                            if mat.missing > 0 {
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        ui.spacing_mut().item_spacing.x = 5.0;
                                        if show_map
                                            && ui
                                                .add_enabled_ui(logged_in, |ui| {
                                                    aqw_map_jump_btn(ui, &mat.map)
                                                })
                                                .inner
                                                .clicked()
                                        {
                                            bot.spawn_flash_action(
                                                "joinMap",
                                                vec![
                                                    FlashArg::from(mat.map.as_str()),
                                                    FlashArg::from("Enter"),
                                                    FlashArg::from("Spawn"),
                                                ],
                                            );
                                        }
                                        aqw_status_badge(
                                            ui,
                                            StatusIcon::Missing,
                                            &format!("-{}", mat.missing),
                                            AqwPalette::DANGER_RED,
                                        );
                                    },
                                );
                            }
                        });
                    });
                }
            });
        }
    });
}

fn show_faction_roadmap_section(
    ui: &mut Ui,
    bot: &Arc<Bot>,
    catalog: &GameCatalog,
    bridge: &FlashBridge,
    data: &AccountAnalysis,
    state: &mut PanelState,
    s: &Strings,
) {
    let rank_by_lower: std::collections::HashMap<String, u8> = data
        .snapshot
        .factions
        .iter()
        .map(|f| (f.name.trim().to_ascii_lowercase(), f.rank))
        .collect();
    let total_factions = catalog.factions.factions.len();
    let r10_count = catalog
        .factions
        .factions
        .iter()
        .filter(|f| rank_by_lower.get(&f.name.to_ascii_lowercase()).copied() == Some(10))
        .count();

    let badge_label = format!("{r10_count}/{total_factions} R10");
    let badge_color = if r10_count >= total_factions {
        AqwPalette::ONLINE_GREEN
    } else {
        AqwPalette::CLASS_CYAN
    };

    section_header(ui, s.sec_faction_roadmap);
    aqw_collapsible_header(
        ui,
        &format!("{} ({total_factions})", s.sec_faction_roadmap),
        &mut state.faction_roadmap_expanded,
        Some((StatusIcon::Info, &badge_label, badge_color)),
    );
    if !state.faction_roadmap_expanded {
        return;
    }

    aqw_card(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 4.0;
        aqw_text_input(
            ui,
            &mut state.faction_search,
            s.ph_search_factions,
            ui.available_width(),
        );
        aqw_checkbox(
            ui,
            &mut state.faction_show_low_priority,
            s.opt_show_low_factions,
        );

        let q = state.faction_search.trim().to_string();
        let searching = !q.is_empty();
        let mut matched: Vec<_> = catalog
            .factions
            .factions
            .iter()
            .filter(|f| {
                if !state.faction_show_low_priority && !searching && f.priority == Priority::Low {
                    return false;
                }
                if searching {
                    let unlocks_joined = f.unlocks.join(" ");
                    return matches_with_acronyms(&q, &f.name)
                        || matches_with_acronyms(&q, &f.best_map)
                        || matches_with_acronyms(&q, &unlocks_joined);
                }
                true
            })
            .collect();

        let prio_order = |p: Priority| match p {
            Priority::Critical => 0u8,
            Priority::High => 1u8,
            Priority::Medium => 2u8,
            Priority::Low => 3u8,
        };
        matched.sort_by(|a, b| {
            let a_r10 = rank_by_lower.get(&a.name.to_ascii_lowercase()).copied() == Some(10);
            let b_r10 = rank_by_lower.get(&b.name.to_ascii_lowercase()).copied() == Some(10);
            a_r10
                .cmp(&b_r10)
                .then_with(|| prio_order(a.priority).cmp(&prio_order(b.priority)))
                .then_with(|| {
                    a.name
                        .to_ascii_lowercase()
                        .cmp(&b.name.to_ascii_lowercase())
                })
        });

        if matched.is_empty() {
            wrap_label(
                ui,
                RichText::new(s.msg_no_faction_match)
                    .size(11.0)
                    .color(AqwPalette::TEXT_MUTED),
            );
            return;
        }

        let logged_in = bot.player_snapshot().logged_in;
        aqw_inset_box(ui, |ui| {
            ScrollArea::vertical()
                .id_salt("grimforge_audit_faction_roadmap_scroll")
                .max_height(260.0)
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 4.0;
                    for faction in matched {
                        let rank = rank_by_lower
                            .get(&faction.name.to_ascii_lowercase())
                            .copied()
                            .unwrap_or(0);
                        let (prio_txt, prio_col) = priority_style(faction.priority, s);
                        let rank_col = if rank >= 10 {
                            AqwPalette::ONLINE_GREEN
                        } else if rank >= 4 {
                            AqwPalette::LATENCY_YELLOW
                        } else {
                            AqwPalette::TEXT_MUTED
                        };

                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = vec2(5.0, 2.0);
                            pill(ui, &format!("R{rank}/10"), rank_col);
                            pill(ui, prio_txt, prio_col);
                            ui.label(RichText::new(&faction.name).size(11.5).strong().color(
                                if rank >= 10 {
                                    AqwPalette::ONLINE_GREEN
                                } else {
                                    Color32::WHITE
                                },
                            ));
                        });
                        if !faction.unlocks.is_empty() {
                            wrap_label(
                                ui,
                                RichText::new(faction.unlocks.join(" · "))
                                    .size(10.5)
                                    .color(AqwPalette::TEXT_SECONDARY),
                            );
                        }
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = vec2(5.0, 2.0);
                            if !faction.best_map.trim().is_empty()
                                && ui
                                    .add_enabled_ui(logged_in, |ui| {
                                        aqw_map_jump_btn(ui, &faction.best_map)
                                    })
                                    .inner
                                    .clicked()
                            {
                                bot.spawn_flash_action(
                                    "joinMap",
                                    vec![
                                        FlashArg::from(faction.best_map.as_str()),
                                        FlashArg::from("Enter"),
                                        FlashArg::from("Spawn"),
                                    ],
                                );
                            }
                            if let Some(mid) = &faction.mission_id
                                && aqw_secondary_btn(ui, s.btn_build_gbot, false, 20.0).clicked()
                            {
                                state.selected_mission_id = mid.clone();
                                state.audit_tab = AuditTab::Builder;
                                rebuild_selected_mission(Some(catalog), data, state, bridge);
                            }
                        });
                        ui.separator();
                    }
                });
        });
    });
}

#[allow(clippy::too_many_arguments)]
fn show_builder_tab(
    ui: &mut Ui,
    bot: &Arc<Bot>,
    catalog: Option<&GameCatalog>,
    bridge: &FlashBridge,
    data: &AccountAnalysis,
    state: &mut PanelState,
    wide: bool,
    s: &Strings,
    output: &mut ShellOutput,
) {
    let Some(cat) = catalog else {
        section_header(ui, s.sec_gbot_gen);
        aqw_card(ui, |ui| {
            wrap_label(
                ui,
                RichText::new(s.catalog_error).color(AqwPalette::DANGER_RED),
            );
        });
        return;
    };

    responsive_two_columns(ui, wide, |ui, col| {
        if col == 0 {
            section_header(ui, s.sec_gbot_gen);
            aqw_card(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 5.0;

                // Category filter pills for categorized mission library (`OSS-23`).
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(4.0, 3.0);
                    if aqw_secondary_btn(
                        ui,
                        s.btn_all,
                        state.builder_category_filter.is_none(),
                        20.0,
                    )
                    .clicked()
                    {
                        state.builder_category_filter = None;
                    }
                    for cat_filter in MissionCategory::ALL {
                        let count = cat
                            .missions
                            .iter()
                            .filter(|m| m.category == cat_filter)
                            .count();
                        if count == 0 {
                            continue;
                        }
                        let lbl = format!("{} ({count})", cat_filter.label());
                        if aqw_secondary_btn(
                            ui,
                            &lbl,
                            state.builder_category_filter == Some(cat_filter),
                            20.0,
                        )
                        .clicked()
                        {
                            state.builder_category_filter = Some(cat_filter);
                        }
                    }
                });

                // Scrollable categorized mission picker with live readiness badges (Ready | Need Lv X | Done).
                let mut sorted_missions: Vec<_> = cat
                    .missions
                    .iter()
                    .filter(|m| {
                        state
                            .builder_category_filter
                            .is_none_or(|filter| m.category == filter)
                    })
                    .collect();
                sorted_missions.sort_by(|a, b| {
                    a.category
                        .label()
                        .to_ascii_lowercase()
                        .cmp(&b.category.label().to_ascii_lowercase())
                        .then_with(|| {
                            a.name
                                .to_ascii_lowercase()
                                .cmp(&b.name.to_ascii_lowercase())
                        })
                });
                ScrollArea::vertical()
                    .id_salt("grimforge_mission_picker_scroll")
                    .max_height(168.0)
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 4.0;
                        let mut last_mission_cat: Option<MissionCategory> = None;
                        for mission in sorted_missions {
                            if state.builder_category_filter.is_none()
                                && last_mission_cat != Some(mission.category)
                            {
                                if last_mission_cat.is_some() {
                                    ui.add_space(3.0);
                                }
                                section_header(ui, mission.category.label());
                                last_mission_cat = Some(mission.category);
                            }
                            let active = state.selected_mission_id == mission.id;
                            let readiness = evaluate_mission_readiness(
                                mission,
                                &data.snapshot,
                                data.enhancements.reference_level,
                            );
                            let (badge_txt, badge_col) = match &readiness {
                                MissionReadiness::Ready => {
                                    (s.lbl_ready.to_string(), AqwPalette::ONLINE_GREEN)
                                }
                                MissionReadiness::NeedLevel { required, .. } => (
                                    format!("{} {required}", s.badge_need_lv),
                                    AqwPalette::LATENCY_YELLOW,
                                ),
                                MissionReadiness::AlreadyDone { .. } => {
                                    (s.badge_owned_done.to_string(), AqwPalette::CLASS_CYAN)
                                }
                            };
                            ui.horizontal(|ui| {
                                let btn_w = (ui.available_width() - 82.0).max(120.0);
                                if aqw_secondary_button(
                                    ui,
                                    &mission.name,
                                    active,
                                    vec2(btn_w, 24.0),
                                )
                                .clicked()
                                {
                                    state.selected_mission_id = mission.id.clone();
                                    state.ai_plan_summary = None;
                                    state.ai_plan_warnings.clear();
                                    rebuild_selected_mission(Some(cat), data, state, bridge);
                                }
                                pill(ui, &badge_txt, badge_col);
                            });
                        }
                    });

                // Verified Drop-Rate Badges (`OSS-02`) for selected mission target / farm items.
                if let Some(selected_mission) = cat
                    .missions
                    .iter()
                    .find(|m| m.id == state.selected_mission_id)
                {
                    let mut seen = HashSet::new();
                    let mut verified_items: Vec<(String, &DropRateEntry)> = Vec::new();
                    let step_items = selected_mission.steps.iter().filter_map(|step| match step {
                        MissionStep::KillFor { item_name, .. } => Some(item_name.as_str()),
                        _ => None,
                    });
                    for raw_name in selected_mission
                        .target_items
                        .iter()
                        .map(String::as_str)
                        .chain(selected_mission.drops.iter().map(String::as_str))
                        .chain(step_items)
                    {
                        let key = raw_name.trim().to_ascii_lowercase();
                        if key.is_empty() || !seen.insert(key) {
                            continue;
                        }
                        if let Some(entry) = cat.lookup_drop_rate(raw_name) {
                            verified_items.push((raw_name.trim().to_string(), entry));
                        }
                    }
                    if !verified_items.is_empty() {
                        ui.add_space(4.0);
                        aqw_inset_box(ui, |ui| {
                            ui.spacing_mut().item_spacing.y = 3.0;
                            ui.label(
                                RichText::new(s.lbl_verified_drop_rates)
                                    .size(11.0)
                                    .strong()
                                    .color(AqwPalette::GOLD_SOFT),
                            );
                            for (item_name, entry) in verified_items {
                                let tier_l = entry.tier.to_ascii_lowercase();
                                let badge_col =
                                    if tier_l.contains("guaranteed") || entry.rate == "100%" {
                                        AqwPalette::ONLINE_GREEN
                                    } else if tier_l.contains("ultra")
                                        || tier_l.contains("very low")
                                        || entry.rate.contains("0.")
                                    {
                                        AqwPalette::DANGER_RED
                                    } else if tier_l.contains("low") || tier_l.contains("rare") {
                                        AqwPalette::LATENCY_YELLOW
                                    } else {
                                        AqwPalette::CLASS_CYAN
                                    };
                                ui.horizontal_wrapped(|ui| {
                                    ui.spacing_mut().item_spacing = vec2(6.0, 2.0);
                                    ui.label(
                                        RichText::new(&item_name)
                                            .size(11.0)
                                            .color(AqwPalette::TEXT_PRIMARY),
                                    );
                                    pill(
                                        ui,
                                        &format!("{} · {}", entry.rate, entry.tier),
                                        badge_col,
                                    )
                                    .on_hover_text(&entry.note);
                                });
                            }
                        });
                    }
                }

                // Builder Overrides (Class, All 9 Gear Presets, Combat Mode, Auto-Attach Boosts)
                ui.add_space(4.0);
                aqw_inset_box(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 5.0;
                    ui.label(
                        RichText::new(s.lbl_builder_overrides)
                            .size(11.5)
                            .strong()
                            .color(AqwPalette::GOLD_TEXT),
                    );

                    let mut owned_classes: Vec<String> = data
                        .snapshot
                        .items
                        .iter()
                        .filter(|i| i.slot == EquipmentSlot::Class)
                        .map(|i| i.name.clone())
                        .collect();
                    owned_classes.sort_by_key(|a| a.to_ascii_lowercase());
                    owned_classes.dedup_by(|a, b| a.eq_ignore_ascii_case(b));

                    let mut override_changed = false;
                    let inner_w = ui.available_width();
                    let current_cls = state
                        .builder_class_override
                        .as_deref()
                        .unwrap_or(s.lbl_auto_best_owned);
                    aqw_dropdown(
                        ui,
                        "gf_builder_class_override",
                        &format!("Class: {current_cls}"),
                        (inner_w - 4.0).clamp(140.0, 320.0),
                        |ui| {
                            if ui
                                .selectable_label(
                                    state.builder_class_override.is_none(),
                                    s.lbl_auto_best_owned,
                                )
                                .clicked()
                            {
                                state.builder_class_override = None;
                                override_changed = true;
                            }
                            for cls in &owned_classes {
                                let selected = state.builder_class_override.as_deref() == Some(cls);
                                if ui.selectable_label(selected, cls).clicked() {
                                    state.builder_class_override = Some(cls.clone());
                                    override_changed = true;
                                }
                            }
                        },
                    );

                    let current_preset = state
                        .builder_preset_override
                        .map(|p| p.as_str())
                        .unwrap_or(s.lbl_auto);
                    let current_mode = state
                        .builder_mode_override
                        .map(|m| m.as_str())
                        .unwrap_or(s.lbl_account_default);
                    let half_w = ((inner_w - 14.0) * 0.5).clamp(104.0, 165.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = vec2(6.0, 4.0);
                        aqw_dropdown(
                            ui,
                            "gf_builder_preset_override",
                            &format!("Preset: {current_preset}"),
                            half_w,
                            |ui| {
                                if ui
                                    .selectable_label(
                                        state.builder_preset_override.is_none(),
                                        s.lbl_auto,
                                    )
                                    .clicked()
                                {
                                    state.builder_preset_override = None;
                                    override_changed = true;
                                }
                                for key in PresetKey::ALL {
                                    let selected = state.builder_preset_override == Some(key);
                                    if ui.selectable_label(selected, key.as_str()).clicked() {
                                        state.builder_preset_override = Some(key);
                                        override_changed = true;
                                    }
                                }
                            },
                        );

                        aqw_dropdown(
                            ui,
                            "gf_builder_mode_override",
                            &format!("Mode: {current_mode}"),
                            half_w,
                            |ui| {
                                if ui
                                    .selectable_label(
                                        state.builder_mode_override.is_none(),
                                        s.lbl_account_default,
                                    )
                                    .clicked()
                                {
                                    state.builder_mode_override = None;
                                    override_changed = true;
                                }
                                for mode in CombatMode::ALL {
                                    let selected = state.builder_mode_override == Some(mode);
                                    if ui.selectable_label(selected, mode.as_str()).clicked() {
                                        state.builder_mode_override = Some(mode);
                                        override_changed = true;
                                    }
                                }
                            },
                        );
                    });

                    if aqw_checkbox(
                        ui,
                        &mut state.builder_auto_attach_boosts,
                        s.opt_auto_attach_boosts,
                    )
                    .changed()
                    {
                        override_changed = true;
                    }

                    if override_changed && state.compiled_gbot.is_some() {
                        rebuild_selected_mission(Some(cat), data, state, bridge);
                    }
                });

                ui.add_space(2.0);
                if aqw_primary_btn(ui, s.btn_build_gbot, 26.0).clicked() {
                    state.ai_plan_summary = None;
                    state.ai_plan_warnings.clear();
                    rebuild_selected_mission(Some(cat), data, state, bridge);
                }

                if let Some(compiled) = &state.compiled_gbot {
                    ui.add_space(4.0);
                    if let Some(ai_summary) = &state.ai_plan_summary {
                        aqw_inset_box(ui, |ui| {
                            wrap_label(
                                ui,
                                RichText::new(format!("{}: {ai_summary}", s.lbl_ai_strategy))
                                    .size(11.5)
                                    .color(AqwPalette::GOLD_SOFT),
                            );
                        });
                    }
                    kv_row(
                        ui,
                        s.lbl_selected_class,
                        compiled.summary.chosen_class.as_deref().unwrap_or("-"),
                        AqwPalette::CLASS_CYAN,
                    );
                    let tier_label = match compiled.summary.combat_tier {
                        AdaptiveCombatTier::EarlyMidSustain => s.val_profile_sustain,
                        AdaptiveCombatTier::EndgameFast => s.val_profile_endgame,
                    };
                    kv_row(
                        ui,
                        s.lbl_combat_profile,
                        tier_label,
                        AqwPalette::ONLINE_GREEN,
                    );
                    let preflight_desc = if compiled.summary.preflight_items.is_empty() {
                        "-".to_string()
                    } else {
                        compiled.summary.preflight_items.join(", ")
                    };
                    kv_row(
                        ui,
                        s.lbl_preflight_gear,
                        &preflight_desc,
                        AqwPalette::GOLD_SOFT,
                    );
                    if !compiled.summary.attached_boosts.is_empty() {
                        kv_row(
                            ui,
                            s.lbl_attached_boosts,
                            &compiled.summary.attached_boosts.join(", "),
                            AqwPalette::XP_PURPLE,
                        );
                    }
                    if !compiled.summary.skipped_steps.is_empty() {
                        kv_row(
                            ui,
                            s.lbl_resumed_skipped,
                            &compiled.summary.skipped_steps.join("; "),
                            AqwPalette::ONLINE_GREEN,
                        );
                    }
                    kv_row(
                        ui,
                        s.lbl_target_server,
                        &compiled.summary.server,
                        Color32::WHITE,
                    );

                    for warn in compiled
                        .validation
                        .warnings
                        .iter()
                        .chain(state.ai_plan_warnings.iter())
                    {
                        wrap_label(
                            ui,
                            RichText::new(format!("! {warn}"))
                                .size(11.0)
                                .color(AqwPalette::LATENCY_YELLOW),
                        );
                    }

                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = vec2(5.0, 4.0);
                        if aqw_secondary_btn(ui, s.tab_steps, !state.gbot_preview_json, 22.0)
                            .clicked()
                        {
                            state.gbot_preview_json = false;
                        }
                        if aqw_secondary_btn(ui, s.tab_json, state.gbot_preview_json, 22.0)
                            .clicked()
                        {
                            state.gbot_preview_json = true;
                        }
                    });

                    aqw_inset_box(ui, |ui| {
                        ScrollArea::vertical()
                            .id_salt("grimforge_gbot_preview_scroll")
                            .max_height(180.0)
                            .show(ui, |ui| {
                                if state.gbot_preview_json {
                                    let pretty =
                                        state.compiled_gbot_pretty.as_deref().unwrap_or("{}");
                                    wrap_label(
                                        ui,
                                        RichText::new(pretty)
                                            .monospace()
                                            .size(11.0)
                                            .color(AqwPalette::TEXT_SECONDARY),
                                    );
                                } else if let Some(cmds) =
                                    compiled.gbot["Commands"]["$values"].as_array()
                                {
                                    for (idx, cmd) in cmds.iter().enumerate() {
                                        let raw_type = cmd["$type"].as_str().unwrap_or("Command");
                                        let short_type = raw_type
                                            .split(',')
                                            .next()
                                            .unwrap_or(raw_type)
                                            .rsplit('.')
                                            .next()
                                            .unwrap_or(raw_type);
                                        let detail = cmd["ItemName"]
                                            .as_str()
                                            .or_else(|| cmd["Map"].as_str())
                                            .or_else(|| cmd["Monster"].as_str())
                                            .or_else(|| cmd["Name"].as_str())
                                            .or_else(|| cmd["Cell"].as_str())
                                            .unwrap_or("");
                                        wrap_label(
                                            ui,
                                            RichText::new(format!(
                                                "{:>2}. {short_type} {detail}",
                                                idx + 1
                                            ))
                                            .monospace()
                                            .size(11.5)
                                            .color(AqwPalette::TEXT_PRIMARY),
                                        );
                                    }
                                }
                            });
                    });

                    ui.add_space(4.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = vec2(6.0, 4.0);
                        if aqw_primary_btn(ui, s.btn_load_into_bot, 26.0).clicked() {
                            let raw_json =
                                state.compiled_gbot_pretty.clone().unwrap_or_else(|| {
                                    serde_json::to_string_pretty(&compiled.gbot)
                                        .unwrap_or_else(|_| "{}".to_string())
                                });
                            let bot_name = format!("{}.gbot", state.selected_mission_id);
                            match crate::gbot_gate::prepare_and_load_gbot_str(
                                bot,
                                &bot_name,
                                &raw_json,
                                Some(false),
                            ) {
                                Ok(prepared) => {
                                    let note = prepared
                                        .status_note()
                                        .map(|n| format!(" [{n}]"))
                                        .unwrap_or_default();
                                    bridge.set_ready_message(format!(
                                        "Loaded `{bot_name}`{note} into Bot Manager."
                                    ));
                                }
                                Err(err) => bridge.set_error_message(err),
                            }
                        }

                        if aqw_secondary_btn(ui, s.btn_save_gbot, false, 26.0).clicked() {
                            let contents =
                                state.compiled_gbot_pretty.clone().unwrap_or_else(|| {
                                    serde_json::to_string_pretty(&compiled.gbot)
                                        .unwrap_or_else(|_| "{}".to_string())
                                });
                            output.gbot_dialog_request = Some(GbotDialogRequest::SaveCompiled {
                                suggested_name: format!("{}.gbot", state.selected_mission_id),
                                contents,
                            });
                        }
                    });
                }
            });
        } else {
            // AI Strategy Assistant (No API Key Required — Visible Account Context -> Validated Bot)
            section_header(ui, s.sec_ai_bridge);
            aqw_card(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 6.0;
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(6.0, 2.0);
                    wrap_label(
                        ui,
                        RichText::new(s.ai_bridge_intro)
                            .size(11.5)
                            .color(AqwPalette::TEXT_SECONDARY),
                    );
                    help_tooltip(ui, s.tip_ai_bridge);
                });

                ui.label(
                    RichText::new(s.lbl_ai_goal)
                        .size(11.0)
                        .strong()
                        .color(AqwPalette::GOLD_TEXT),
                );
                aqw_text_input(
                    ui,
                    &mut state.ai_goal_input,
                    s.ph_ai_goal,
                    ui.available_width(),
                );

                let context_prompt = export_ai_context_prompt_with_goal(
                    &data.audit,
                    cat,
                    Some(state.ai_goal_input.as_str()),
                );

                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(8.0, 4.0);
                    ui.label(
                        RichText::new(s.lbl_ai_context)
                            .size(11.0)
                            .strong()
                            .color(AqwPalette::GOLD_TEXT),
                    );
                    if aqw_secondary_btn(ui, s.btn_copy_ai_prompt, false, 22.0).clicked() {
                        ui.ctx().copy_text(context_prompt.clone());
                        bridge.set_ready_message(s.msg_ai_copied);
                    }
                });

                aqw_inset_box(ui, |ui| {
                    ScrollArea::vertical()
                        .id_salt("grimforge_ai_context_preview")
                        .max_height(104.0)
                        .show(ui, |ui| {
                            wrap_label(
                                ui,
                                RichText::new(&context_prompt)
                                    .monospace()
                                    .size(10.5)
                                    .color(AqwPalette::TEXT_SECONDARY),
                            );
                        });
                });

                ui.label(
                    RichText::new(s.lbl_ai_reply)
                        .size(11.0)
                        .strong()
                        .color(AqwPalette::GOLD_TEXT),
                );
                ui.add(
                    TextEdit::multiline(&mut state.ai_plan_input)
                        .desired_rows(4)
                        .desired_width(ui.available_width())
                        .code_editor()
                        .hint_text(s.ph_ai_reply),
                );
                if aqw_primary_btn(ui, s.btn_import_ai_plan, 26.0).clicked() {
                    const MAX_AI_PLAN_BYTES: usize = 256 * 1024;
                    if state.ai_plan_input.len() > MAX_AI_PLAN_BYTES {
                        bridge.set_error_message("AI reply exceeds 256 KB safety limit.");
                    } else {
                        let ctx = BotAdaptContext {
                            catalog: cat,
                            snapshot: &data.snapshot,
                            preferences: &state.preferences,
                            loadouts: &data.loadouts,
                            role: None,
                            preset_key: state.builder_preset_override,
                            class_override: state.builder_class_override.clone(),
                            combat_mode: state.builder_mode_override,
                            auto_attach_boosts: state.builder_auto_attach_boosts,
                        };
                        match parse_and_compile_ai_plan(&state.ai_plan_input, &ctx) {
                            Ok(imported) => {
                                state.compiled_gbot_pretty =
                                    serde_json::to_string_pretty(&imported.compiled.gbot).ok();
                                state.compiled_gbot = Some(imported.compiled);
                                if let Some(mid) = imported.plan.mission_id.clone() {
                                    state.selected_mission_id = mid;
                                } else if let Some(custom) = &imported.plan.custom_mission {
                                    state.selected_mission_id = custom.id.clone();
                                }
                                state.ai_plan_summary = Some(imported.plan.summary);
                                state.ai_plan_warnings = imported.warnings;
                                bridge.set_ready_message(s.msg_ai_compiled);
                            }
                            Err(err) => bridge.set_error_message(err.to_string()),
                        }
                    }
                }
            });
        }
    });
}

fn format_number(value: i64) -> String {
    let neg = value < 0;
    let digits = value.unsigned_abs().to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3 + usize::from(neg));
    if neg {
        out.push('-');
    }
    for (idx, ch) in digits.chars().enumerate() {
        let rem = digits.len() - idx;
        if idx > 0 && rem.is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

fn format_signed(value: i64) -> String {
    if value > 0 {
        format!("+{}", format_number(value))
    } else {
        format_number(value)
    }
}

fn rebuild_selected_mission(
    catalog: Option<&GameCatalog>,
    data: &AccountAnalysis,
    state: &mut PanelState,
    bridge: &FlashBridge,
) {
    let Some(cat) = catalog else {
        return;
    };
    let Some(spec) = cat
        .missions
        .iter()
        .find(|m| m.id == state.selected_mission_id)
        .or_else(|| cat.missions.first())
    else {
        return;
    };
    state.selected_mission_id = spec.id.clone();

    let ctx = BotAdaptContext {
        catalog: cat,
        snapshot: &data.snapshot,
        preferences: &state.preferences,
        loadouts: &data.loadouts,
        role: None,
        preset_key: state.builder_preset_override,
        class_override: state.builder_class_override.clone(),
        combat_mode: state.builder_mode_override,
        auto_attach_boosts: state.builder_auto_attach_boosts,
    };
    match compile_mission_spec(spec, &ctx) {
        Ok(res) => {
            state.compiled_gbot_pretty = serde_json::to_string_pretty(&res.gbot).ok();
            state.compiled_gbot = Some(res);
            bridge.set_ready_message(format!(
                "Compiled `{}` for {}.",
                spec.name, data.snapshot.username
            ));
        }
        Err(err) => bridge.set_error_message(err.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn owned_class_pills_wrap_atomically_without_vertical_collapse() {
        let ctx = Context::default();
        let classes = [
            "Void Highlord R10",
            "Legion Revenant R10",
            "ArchPaladin R10",
            "StoneCrusher R10",
            "LightCaster R10",
            "ArchFiend R10",
            "Arachnomancer R6",
            "Vampire Lord R10",
            "Blaze Binder R10",
            "Infinite Legion Dark Caster R10",
            "Master Ranger R10",
            "Chaos Slayer Berserker R10",
            "Lord of Order R10",
            "Dragon of Time R10",
            "Chaos Avenger R10",
            "Verus DoomKnight R10",
        ];

        let mut pill_rects = Vec::new();
        let mut container_right = 0.0_f32;
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            ui.set_max_width(420.0);
            aqw_card(ui, |ui| {
                container_right = ui.max_rect().right();
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
                    for label in classes {
                        let resp = pill(ui, label, AqwPalette::CLASS_CYAN);
                        pill_rects.push((label, resp.rect));
                    }
                });
            });
        });
        output.textures_delta.clear();

        assert_eq!(pill_rects.len(), classes.len());
        let mut distinct_rows = std::collections::BTreeSet::new();
        for (label, rect) in &pill_rects {
            assert!(
                rect.height() <= 24.0,
                "pill `{label}` collapsed vertically with height {}",
                rect.height()
            );
            assert!(
                rect.right() <= container_right + 1.0,
                "pill `{label}` overflowed container right ({} > {})",
                rect.right(),
                container_right
            );
            distinct_rows.insert(rect.top().round() as i32);
        }
        assert!(
            distinct_rows.len() >= 4,
            "expected 16 class pills in 420px card to wrap across >= 4 rows, got {}",
            distinct_rows.len()
        );
    }
}
