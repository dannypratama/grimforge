//! Options panel: 4 structured sub-tabs (`Gameplay` with 1-Click Presets, `GrimForge`
//! centralized AccountPreferences, `Guide` GrimForge Codex, and `Advanced` inline game_options).
//! Adapts cleanly between Compact (`480px`) single-column and Wide (`760px`) 2-column layouts.

use crate::ShellOutput;
use crate::actions;
use crate::bridge::{FlashBridge, ToastLevel};
use crate::i18n::{Locale, Strings};
use crate::panels::{OptionsSubTab, PanelState, codex, host_inline_tool_sized};
use crate::release_checker::{ApkUpdateState, ReleaseChecker};
use crate::theme::{
    AqwPalette, aqw_card, aqw_checkbox, aqw_collapsible_toggle, aqw_dropdown, aqw_inset_box,
    aqw_pill, aqw_primary_btn, aqw_secondary_btn, aqw_tab_bar, aqw_text_input, help_tooltip,
    responsive_two_columns, section_header,
};
use egui::{Color32, Context, Label, RichText, Slider, Ui, vec2};
use grimforge_core::{CombatMode, GRIMFORGE_RELEASES_PAGE, GameCatalog, ReleaseUpdateDecision};
use grimlite_bot::Bot;
use std::sync::Arc;

pub(crate) const CANONICAL_SERVERS: &[&str] = &[
    "Alteon",
    "Artix",
    "Gravelyn",
    "Sepulchure",
    "Yokai (SEA)",
    "Yorumi",
];

const WEAPON_FORGE: &[&str] = &[
    "Acheron",
    "Arcana's Concerto",
    "Dauntless",
    "Elysium",
    "Lacerate",
    "Praxis",
    "Ravenous",
    "Smite",
    "Valiance",
];
const HELM_FORGE: &[&str] = &["Anima", "Examen", "Hearty", "Pneuma", "Vim"];
const CAPE_FORGE: &[&str] = &["Absolution", "Avarice", "Lament", "Penitence", "Vainglory"];

#[allow(clippy::too_many_arguments)]
pub fn show(
    ctx: &Context,
    ui: &mut Ui,
    bot: &Arc<Bot>,
    catalog: Option<&Arc<GameCatalog>>,
    bridge: &FlashBridge,
    release_checker: &ReleaseChecker,
    state: &mut PanelState,
    wide: bool,
    locale: Locale,
    s: &Strings,
    output: &mut ShellOutput,
) {
    let opt_tabs = [
        (OptionsSubTab::Gameplay, s.tab_opt_gameplay),
        (OptionsSubTab::GrimForge, s.tab_opt_grimforge),
        (OptionsSubTab::Guide, s.tab_opt_guide),
    ];
    aqw_tab_bar(ui, &opt_tabs, &mut state.options_sub_tab, 25.0);

    ui.add_space(4.0);

    match state.options_sub_tab {
        OptionsSubTab::Gameplay => show_gameplay_tab(ui, bot, bridge, state, wide, s, output),
        OptionsSubTab::GrimForge => {
            show_grimforge_prefs_tab(
                ctx,
                ui,
                bot,
                catalog,
                bridge,
                release_checker,
                state,
                wide,
                s,
            );
        }
        OptionsSubTab::Guide => codex::show(ui, bot, state, locale, s, output),
    }
}

fn show_gameplay_tab(
    ui: &mut Ui,
    bot: &Arc<Bot>,
    bridge: &FlashBridge,
    state: &mut PanelState,
    wide: bool,
    s: &Strings,
    output: &mut ShellOutput,
) {
    let mut opts = bot.options.get();
    let mut changed = false;

    // 1-Click Gameplay Presets
    section_header(ui, s.sec_gameplay_presets);
    aqw_card(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 4.0);
            if aqw_secondary_btn(ui, s.preset_potato, false, 24.0).clicked() {
                opts.lag_killer = true;
                opts.hide_players = true;
                opts.disable_animations = true;
                opts.skip_cutscenes = true;
                opts.fps = 15;
                bot.options.set_low_resource_mode(true);
                changed = true;
            }
            if aqw_secondary_btn(ui, s.preset_ultra, false, 24.0).clicked() {
                opts.infinite_range = true;
                opts.anti_counter = true;
                opts.skip_cutscenes = true;
                opts.lag_killer = false;
                opts.hide_players = false;
                opts.disable_animations = false;
                opts.fps = 30;
                bot.options.set_low_resource_mode(false);
                changed = true;
            }
            if aqw_secondary_btn(ui, s.preset_normal, false, 24.0).clicked() {
                opts.infinite_range = true;
                opts.skip_cutscenes = true;
                opts.lag_killer = false;
                opts.hide_players = false;
                opts.disable_animations = false;
                opts.anti_counter = false;
                opts.fps = 30;
                bot.options.set_low_resource_mode(false);
                changed = true;
            }
        });
    });

    aqw_text_input(
        ui,
        &mut state.options_search,
        s.ph_search_options,
        ui.available_width(),
    );
    let q = state.options_search.trim().to_ascii_lowercase();
    let matches_query = |label: &str| q.is_empty() || label.to_ascii_lowercase().contains(&q);

    responsive_two_columns(ui, wide, |ui, col| {
        if col == 0 {
            section_header(ui, s.sec_gameplay);
            aqw_card(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 5.0;
                if matches_query(s.opt_infinite_range) {
                    changed |=
                        aqw_checkbox(ui, &mut opts.infinite_range, s.opt_infinite_range).changed();
                }
                if matches_query(s.opt_provoke_monsters) {
                    changed |= aqw_checkbox(ui, &mut opts.provoke_monsters, s.opt_provoke_monsters)
                        .changed();
                }
                if matches_query(s.opt_enemy_magnet) {
                    changed |=
                        aqw_checkbox(ui, &mut opts.enemy_magnet, s.opt_enemy_magnet).changed();
                }
                if matches_query(s.opt_lag_killer) {
                    changed |= aqw_checkbox(ui, &mut opts.lag_killer, s.opt_lag_killer).changed();
                }
                if matches_query(s.opt_skip_cutscenes) {
                    changed |=
                        aqw_checkbox(ui, &mut opts.skip_cutscenes, s.opt_skip_cutscenes).changed();
                }
                if matches_query(s.opt_hide_players) {
                    changed |=
                        aqw_checkbox(ui, &mut opts.hide_players, s.opt_hide_players).changed();
                }
                if matches_query(s.opt_anti_counter) {
                    changed |=
                        aqw_checkbox(ui, &mut opts.anti_counter, s.opt_anti_counter).changed();
                }
                if matches_query(s.opt_disable_fx) {
                    changed |=
                        aqw_checkbox(ui, &mut opts.disable_animations, s.opt_disable_fx).changed();
                }
            });
        } else {
            section_header(ui, s.sec_speed_render);
            aqw_card(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 6.0;
                if matches_query(s.lbl_walk_speed) {
                    ui.horizontal_wrapped(|ui| {
                        changed |= aqw_checkbox(ui, &mut opts.walk_speed_enabled, s.lbl_walk_speed)
                            .changed();
                        if ui.add(Slider::new(&mut opts.walk_speed, 8..=50)).changed() {
                            opts.walk_speed_enabled = true;
                            changed = true;
                        }
                    });
                }
                if matches_query(s.lbl_stage_fps) {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(
                            RichText::new(s.lbl_stage_fps)
                                .size(12.0)
                                .color(AqwPalette::TEXT_PRIMARY),
                        );
                        if ui.add(Slider::new(&mut opts.fps, 10..=60)).changed() {
                            changed = true;
                        }
                    });
                }
                if matches_query(s.opt_low_resource) {
                    let mut low_res = bot.options.is_low_resource_mode();
                    if aqw_checkbox(ui, &mut low_res, s.opt_low_resource).changed() {
                        bot.options.set_low_resource_mode(low_res);
                    }
                }

                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(6.0, 4.0);
                    if aqw_primary_btn(ui, s.btn_set_spawn_point, 24.0).clicked() {
                        bot.spawn_flash_action("setSpawnPoint", vec![]);
                    }
                    if aqw_secondary_btn(ui, s.btn_about, false, 24.0).clicked() {
                        output.open_about = true;
                    }
                });
            });

            // Full-Server Sniper (Auto-Retry Full Server via Flash connectServer every 2.5s)
            section_header(ui, s.sec_server_sniper);
            aqw_card(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 5.0;
                ui.add(
                    Label::new(
                        RichText::new(s.msg_server_sniper_help)
                            .size(10.5)
                            .color(AqwPalette::TEXT_MUTED),
                    )
                    .wrap(),
                );
                let logged_in = bot.player_snapshot().logged_in;
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(6.0, 4.0);
                    let selected_sniper = state.sniper_server.clone();
                    aqw_dropdown(
                        ui,
                        "gf_server_sniper_select",
                        &selected_sniper,
                        136.0,
                        |ui| {
                            for &srv in CANONICAL_SERVERS {
                                let selected = state.sniper_server.eq_ignore_ascii_case(srv);
                                if ui.selectable_label(selected, srv).clicked() {
                                    state.sniper_server = srv.to_string();
                                }
                            }
                        },
                    );
                    if state.sniper_active {
                        if aqw_secondary_btn(ui, s.btn_stop_sniper, true, 23.0).clicked() {
                            state.sniper_active = false;
                            state.sniper_last_attempt_at = None;
                            bridge.push_toast(ToastLevel::Info, s.btn_stop_sniper);
                        }
                        aqw_pill(
                            ui,
                            &format!("{} #{}", s.lbl_sniper_retrying, state.sniper_attempts),
                            AqwPalette::LATENCY_YELLOW,
                        );
                    } else {
                        ui.add_enabled_ui(!logged_in, |ui| {
                            if aqw_primary_btn(ui, s.btn_start_sniper, 23.0)
                                .on_disabled_hover_text(s.tip_sniper_logout_first)
                                .clicked()
                            {
                                state.sniper_active = true;
                                state.sniper_attempts = 0;
                                state.sniper_last_attempt_at = None;
                                bridge.push_toast(
                                    ToastLevel::Info,
                                    format!("Server Sniper ON -> {}", state.sniper_server),
                                );
                            }
                        });
                    }
                });
            });
        }
    });

    // Collapsible Render, Graphics API, FPS Limit & Lag Killer Wallpaper (merged from Advanced tab)
    ui.add_space(4.0);
    aqw_card(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 4.0;
        aqw_collapsible_toggle(
            ui,
            s.sec_render_graphics,
            &mut state.render_settings_expanded,
        );
        if state.render_settings_expanded {
            host_inline_tool_sized(ui, "game_options", 320.0, output);
        }
    });

    if changed {
        bot.apply_live_options(opts.clone());
        crate::guarded_host::sync_from_live_bot_options(bot);
        // Dispatch immediate Flash actions so Gameplay toggles (especially Lag Killer) react instantly.
        use grimlite_bot::host::FlashArg;
        let logged_in = bot.player_snapshot().logged_in;
        let eff_lk = bot.options.effective_lag_killer(logged_in);
        bot.spawn_flash_action("setLagKiller", vec![FlashArg::Bool(eff_lk)]);
        bot.spawn_flash_action("setHidePlayers", vec![FlashArg::Bool(opts.hide_players)]);
        bot.spawn_flash_action(
            "setDisableAnimations",
            vec![FlashArg::Bool(opts.disable_animations)],
        );
        bot.spawn_flash_action("setEnemyMagnet", vec![FlashArg::Bool(opts.enemy_magnet)]);
        bot.spawn_flash_action(
            "setSkipCutscenes",
            vec![FlashArg::Bool(opts.skip_cutscenes)],
        );
        bot.spawn_flash_action(
            "setWalkSpeedOpt",
            vec![
                FlashArg::Bool(opts.walk_speed_enabled),
                FlashArg::from(opts.walk_speed.clamp(1, 99)),
            ],
        );
        bot.spawn_flash_action("setFPS", vec![FlashArg::from(opts.fps.clamp(10, 60))]);
        if opts.infinite_range {
            bot.spawn_flash_action("setInfiniteRange", vec![FlashArg::Bool(true)]);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn show_grimforge_prefs_tab(
    ctx: &Context,
    ui: &mut Ui,
    bot: &Arc<Bot>,
    catalog: Option<&Arc<GameCatalog>>,
    bridge: &FlashBridge,
    release_checker: &ReleaseChecker,
    state: &mut PanelState,
    wide: bool,
    s: &Strings,
) {
    let busy = bridge.is_busy();
    let mut prefs_changed = false;

    show_release_updates_card(ctx, ui, release_checker, bridge, s);

    responsive_two_columns(ui, wide, |ui, col| {
        if col == 0 {
            section_header(ui, s.sec_account_settings);
            aqw_card(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 6.0;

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
                    prefs_changed |= aqw_checkbox(
                        ui,
                        &mut state.preferences.loadout_policy.allow_auto_bank,
                        s.opt_allow_auto_bank,
                    )
                    .changed();
                    help_tooltip(ui, s.tip_auto_bank);
                });

                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(6.0, 4.0);
                    prefs_changed |= aqw_checkbox(
                        ui,
                        &mut state.preferences.fetch_live_server_boosts,
                        s.opt_fetch_server_boosts,
                    )
                    .changed();
                    if state.preferences.fetch_live_server_boosts
                        && aqw_secondary_btn(ui, s.btn_refresh_now, false, 21.0).clicked()
                    {
                        actions::refresh_server_boosts(ctx, bot, bridge, true);
                    }
                });

                prefs_changed |= aqw_checkbox(
                    ui,
                    &mut state.preferences.loadout_policy.auto_match_map_race,
                    s.opt_auto_match_race,
                )
                .changed();

                ui.horizontal_wrapped(|ui| {
                    prefs_changed |= aqw_checkbox(
                        ui,
                        &mut state.preferences.android_manual_sync_only,
                        s.opt_android_manual_sync,
                    )
                    .changed();
                    help_tooltip(ui, s.tip_android_manual_sync);
                });

                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(6.0, 4.0);
                    prefs_changed |= aqw_checkbox(
                        ui,
                        &mut state.preferences.char_page.enabled,
                        s.opt_charpage_sync,
                    )
                    .changed();
                    let can_refresh = !busy && state.preferences.char_page.enabled;
                    ui.add_enabled_ui(can_refresh, |ui| {
                        if aqw_secondary_btn(ui, s.btn_force_refresh_badges, false, 22.0).clicked()
                        {
                            actions::force_refresh_badges(ctx, bot, catalog, bridge, state);
                        }
                    });
                });

                if !state.preferences.char_page.enabled {
                    ui.add(
                        egui::Label::new(
                            RichText::new(s.note_charpage_disabled)
                                .size(11.0)
                                .color(AqwPalette::TEXT_MUTED),
                        )
                        .wrap(),
                    );
                }

                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        RichText::new(s.lbl_max_enh_delta)
                            .size(11.5)
                            .color(AqwPalette::TEXT_PRIMARY),
                    );
                    let mut delta = state.preferences.loadout_policy.max_enh_level_delta;
                    if ui.add(Slider::new(&mut delta, 0..=15)).changed() {
                        state.preferences.loadout_policy.max_enh_level_delta = delta;
                        prefs_changed = true;
                    }
                });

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
                            prefs_changed = true;
                        }
                    }
                    help_tooltip(ui, s.tip_forge_guard);
                });

                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
                    ui.label(
                        RichText::new(s.lbl_preferred_server)
                            .size(11.5)
                            .color(AqwPalette::GOLD_TEXT),
                    );
                    for &srv in CANONICAL_SERVERS {
                        let active = state.preferences.preferred_server.eq_ignore_ascii_case(srv);
                        if aqw_secondary_btn(ui, srv, active, 22.0).clicked() && !active {
                            state.preferences.preferred_server = srv.to_string();
                            let mut gp = crate::guarded_host::user_prefs_for_bot(bot);
                            gp.preferred_server = srv.to_string();
                            crate::guarded_host::sync_user_prefs(bot, gp);
                            prefs_changed = true;
                        }
                    }
                });

                // Pinned items (protected from Auto-Bank)
                let mut pinned_text = state.preferences.pinned_items.join(", ");
                ui.label(
                    RichText::new(s.lbl_pinned_items)
                        .size(11.5)
                        .color(AqwPalette::GOLD_TEXT),
                );
                if aqw_text_input(
                    ui,
                    &mut pinned_text,
                    s.hint_pinned_items,
                    ui.available_width(),
                )
                .lost_focus()
                {
                    let parsed: Vec<String> = pinned_text
                        .split(',')
                        .map(str::trim)
                        .filter(|x| !x.is_empty())
                        .map(ToString::to_string)
                        .collect();
                    if parsed != state.preferences.pinned_items {
                        state.preferences.pinned_items = parsed;
                        prefs_changed = true;
                    }
                }

                if state.preferences.quickstart_dismissed
                    && aqw_secondary_btn(ui, s.btn_reset_quickstart, false, 22.0).clicked()
                {
                    state.preferences.quickstart_dismissed = false;
                    prefs_changed = true;
                }

                ui.add_space(4.0);
                ui.label(
                    RichText::new(s.lbl_custom_bot_pack)
                        .size(11.5)
                        .color(AqwPalette::GOLD_TEXT),
                );
                ui.horizontal(|ui| {
                    let mut pack_path = state.preferences.bot_pack_path.clone().unwrap_or_default();
                    let clear_w = crate::theme::measure_button_width(ui, s.btn_clear, 54.0);
                    let input_w = (ui.available_width() - clear_w - 8.0).max(120.0);
                    if aqw_text_input(ui, &mut pack_path, s.ph_custom_bot_pack, input_w)
                        .lost_focus()
                    {
                        let trimmed = pack_path.trim();
                        let next = (!trimmed.is_empty()).then(|| trimmed.to_string());
                        if next != state.preferences.bot_pack_path {
                            state.preferences.bot_pack_path = next;
                            state.quick_load_scanned = false;
                            prefs_changed = true;
                        }
                    }
                    if aqw_secondary_btn(ui, s.btn_clear, false, 22.0).clicked()
                        && state.preferences.bot_pack_path.is_some()
                    {
                        state.preferences.bot_pack_path = None;
                        state.quick_load_scanned = false;
                        prefs_changed = true;
                    }
                });
            });
        } else {
            // Full 19-Forge Unlocks Checklist grouped by Weapon / Helm / Cape with auto-detect + AE Lorepedia tooltips
            section_header(ui, s.lbl_unlocked_forge);
            let auto_detected_forge: Vec<String> = catalog
                .zip(bridge.analysis())
                .map(|(cat, a)| {
                    grimforge_core::detect_unlocked_forge_from_snapshot(&a.snapshot, cat)
                })
                .unwrap_or_default();
            aqw_card(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 5.0;
                ui.add(
                    Label::new(
                        RichText::new(s.lbl_unlocked_forge_hint)
                            .size(10.5)
                            .color(AqwPalette::TEXT_MUTED),
                    )
                    .wrap(),
                );
                if !auto_detected_forge.is_empty() {
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = vec2(4.0, 3.0);
                        aqw_pill(
                            ui,
                            &format!(
                                "{}: {}",
                                s.badge_auto_detected,
                                auto_detected_forge.join(", ")
                            ),
                            AqwPalette::ONLINE_GREEN,
                        );
                    });
                }
                for (group_label, names) in [
                    (s.lbl_weapon_forge, WEAPON_FORGE),
                    (s.lbl_helm_forge, HELM_FORGE),
                    (s.lbl_cape_forge, CAPE_FORGE),
                ] {
                    ui.label(
                        RichText::new(group_label)
                            .size(11.0)
                            .strong()
                            .color(AqwPalette::GOLD_SOFT),
                    );
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
                        for &forge_name in names {
                            let manual_unlocked = state
                                .preferences
                                .unlocked_forge
                                .iter()
                                .any(|f| f.eq_ignore_ascii_case(forge_name));
                            let detected = auto_detected_forge
                                .iter()
                                .any(|f| f.eq_ignore_ascii_case(forge_name));
                            let unlocked = manual_unlocked || detected;
                            let btn_label = if detected && !manual_unlocked {
                                format!("{forge_name} ({})", s.badge_auto_detected)
                            } else {
                                forge_name.to_string()
                            };
                            let mut resp = aqw_secondary_btn(ui, &btn_label, unlocked, 22.0);
                            if let Some(summary) = catalog
                                .and_then(|c| c.enhancements.tiers.forge.get(forge_name))
                                .map(|m| m.summary.as_str())
                            {
                                resp = resp.on_hover_text(summary);
                            }
                            if resp.clicked() {
                                if manual_unlocked {
                                    state
                                        .preferences
                                        .unlocked_forge
                                        .retain(|f| !f.eq_ignore_ascii_case(forge_name));
                                    bridge.push_toast(
                                        ToastLevel::Info,
                                        format!("{forge_name} OFF (Loadout updated)"),
                                    );
                                } else {
                                    state
                                        .preferences
                                        .unlocked_forge
                                        .push(forge_name.to_string());
                                    bridge.push_toast(
                                        ToastLevel::Success,
                                        format!("{forge_name} ON (Loadout updated)"),
                                    );
                                }
                                prefs_changed = true;
                            }
                        }
                    });
                }
            });
        }
    });

    if prefs_changed && let Some(cat) = catalog {
        bridge.recompute_with_preferences(cat, &state.preferences);
    }
}

fn show_release_updates_card(
    ctx: &Context,
    ui: &mut Ui,
    release_checker: &ReleaseChecker,
    bridge: &FlashBridge,
    s: &Strings,
) {
    let snap = release_checker.snapshot();

    section_header(ui, s.sec_release_updates);
    aqw_card(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 5.0;
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 3.0);
            aqw_pill(
                ui,
                &format!("{}: v{}", s.lbl_current_version, snap.current_version),
                AqwPalette::GOLD_SOFT,
            );

            if snap.checking {
                aqw_pill(ui, s.lbl_checking_updates, AqwPalette::LATENCY_YELLOW);
            } else {
                match &snap.decision {
                    ReleaseUpdateDecision::UpdateAvailable(rel) => {
                        aqw_pill(
                            ui,
                            &format!("{}: {}", s.lbl_update_available, rel.tag_name),
                            AqwPalette::ONLINE_GREEN,
                        );
                    }
                    ReleaseUpdateDecision::Skipped(ver) => {
                        aqw_pill(
                            ui,
                            &format!("{}: v{ver}", s.lbl_update_skipped),
                            AqwPalette::TEXT_SECONDARY,
                        );
                    }
                    ReleaseUpdateDecision::UpToDate => {
                        aqw_pill(ui, s.lbl_up_to_date, AqwPalette::CLASS_CYAN);
                    }
                }
            }
        });

        if let Some(err) = &snap.last_error {
            ui.add(Label::new(RichText::new(err).size(10.5).color(AqwPalette::DANGER_RED)).wrap());
        }

        // Live in-app APK update status & progress bar (Android)
        match &snap.apk_state {
            ApkUpdateState::Idle => {}
            ApkUpdateState::Downloading {
                downloaded_bytes,
                total_bytes,
            } => {
                let dl_mb = *downloaded_bytes as f64 / (1024.0 * 1024.0);
                let (frac, text) = match total_bytes {
                    Some(total) if *total > 0 => {
                        let tot_mb = *total as f64 / (1024.0 * 1024.0);
                        (
                            (*downloaded_bytes as f32 / *total as f32).clamp(0.0, 1.0),
                            format!("{} ({dl_mb:.1} / {tot_mb:.1} MB)", s.lbl_update_downloading),
                        )
                    }
                    _ => (0.0, format!("{} ({dl_mb:.1} MB)", s.lbl_update_downloading)),
                };
                ui.add(egui::ProgressBar::new(frac).text(text).desired_height(18.0));
            }
            ApkUpdateState::Verifying => {
                ui.label(
                    RichText::new(s.lbl_update_verifying)
                        .size(11.0)
                        .color(AqwPalette::LATENCY_YELLOW),
                );
            }
            ApkUpdateState::Installing => {
                ui.label(
                    RichText::new(s.lbl_update_installing)
                        .size(11.0)
                        .color(AqwPalette::CLASS_CYAN),
                );
            }
            ApkUpdateState::Installed => {
                ui.label(
                    RichText::new(s.lbl_update_installed)
                        .size(11.0)
                        .color(AqwPalette::ONLINE_GREEN),
                );
            }
            ApkUpdateState::Failed(err) => {
                ui.add(
                    Label::new(RichText::new(err).size(10.5).color(AqwPalette::DANGER_RED)).wrap(),
                );
            }
        }

        if let ReleaseUpdateDecision::UpdateAvailable(rel) = &snap.decision {
            aqw_inset_box(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 3.0;
                ui.label(
                    RichText::new(&rel.title)
                        .size(11.5)
                        .strong()
                        .color(Color32::WHITE),
                );
                if !rel.notes_excerpt.is_empty() {
                    ui.add(
                        Label::new(
                            RichText::new(&rel.notes_excerpt)
                                .size(10.5)
                                .color(AqwPalette::TEXT_SECONDARY),
                        )
                        .wrap(),
                    );
                }
                if let Some(sha) = &rel.sha256_hex {
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = vec2(5.0, 2.0);
                        ui.label(
                            RichText::new(format!("{}: {}...", s.lbl_sha256_hash, &sha[..16]))
                                .monospace()
                                .size(10.0)
                                .color(AqwPalette::ONLINE_GREEN),
                        );
                        if aqw_secondary_btn(ui, s.btn_copy_sha256, false, 20.0).clicked() {
                            ctx.copy_text(sha.clone());
                            bridge.push_toast(ToastLevel::Info, s.btn_copy_sha256);
                        }
                    });
                }
            });
        }

        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 3.0);
            ui.add_enabled_ui(!snap.checking, |ui| {
                if aqw_secondary_btn(ui, s.btn_check_updates, false, 22.0).clicked() {
                    release_checker.check_now(ctx.clone());
                }
            });

            let release_url = match &snap.decision {
                ReleaseUpdateDecision::UpdateAvailable(rel) => rel.html_url.as_str(),
                _ => snap
                    .latest
                    .as_ref()
                    .map_or(GRIMFORGE_RELEASES_PAGE, |r| r.html_url.as_str()),
            };
            let can_direct_install = release_checker.can_install_apk()
                && matches!(
                    &snap.decision,
                    ReleaseUpdateDecision::UpdateAvailable(rel)
                        if rel.android_asset_download_url.is_some()
                );
            if can_direct_install {
                ui.add_enabled_ui(!snap.apk_state.is_busy(), |ui| {
                    if aqw_primary_btn(ui, s.btn_install_update, 22.0).clicked() {
                        release_checker.download_and_install_android_apk(ctx.clone());
                    }
                });
                if aqw_secondary_btn(ui, s.btn_open_release, false, 22.0).clicked() {
                    ctx.open_url(egui::OpenUrl::new_tab(release_url));
                }
            } else if aqw_primary_btn(ui, s.btn_open_release, 22.0).clicked() {
                ctx.open_url(egui::OpenUrl::new_tab(release_url));
            }

            if let ReleaseUpdateDecision::UpdateAvailable(rel) = &snap.decision
                && aqw_secondary_btn(ui, s.btn_skip_version, false, 22.0).clicked()
            {
                release_checker.skip_version(&rel.version);
            } else if snap.skipped_version.is_some()
                && aqw_secondary_btn(ui, s.btn_clear_skip, false, 22.0).clicked()
            {
                release_checker.clear_skip();
            }
        });
    });
}
