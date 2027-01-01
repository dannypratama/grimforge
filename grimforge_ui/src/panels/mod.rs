//! Left-docked AQW slide-over panel container (`455px` default, `760px` wide on client panels)
//! with click-outside auto-close, optional pin toggle, and native inline tool hosting.

mod audit;
mod bot_panel;
mod codex;
mod loadout;
mod maid;
mod mobile_quick;
mod options;
mod packets;
pub(crate) mod party;
mod tools;

use crate::ShellOutput;
use crate::actions;
use crate::bot_pack_downloader::BotPackManager;
use crate::bot_pack_index::{BotPackScanner, IndexedBotFile};
use crate::bridge::{BridgeStatus, FlashBridge};
use crate::i18n::Strings;
use crate::rail::RailPanel;
use crate::release_checker::ReleaseChecker;
use crate::storage::BotRecoveryMetadata;
use crate::theme::{
    AqwPalette, aqw_primary_btn, aqw_secondary_btn, aqw_secondary_button, display_font,
    paint_vertical_gradient,
};
use egui::{
    Area, Color32, Context, CornerRadius, Id, Margin, Order, Rect, RichText, ScrollArea, Shadow,
    Stroke, Ui, pos2, vec2,
};
use grimforge_core::{
    AccountPreferences, CombatMode, CompiledBotResult, GameCatalog, MissionCategory,
    NormalizedSnapshot, PrerequisiteCategory, PresetKey, RoleKey, SessionMonitor, SynergyPlan,
};
use grimlite_bot::Bot;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

/// Default left dock width (`480px`) — balanced for 4-tab headers and side-by-side controls.
pub const DOCK_WIDTH_COMPACT: f32 = 480.0;

/// Expanded left dock width (`760px`) — unlocks 2-column responsive layouts and full-width native tools.
pub const DOCK_WIDTH_WIDE: f32 = 760.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum AuditTab {
    #[default]
    Overview,
    BookOfLore,
    Gaps,
    Builder,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum BookOfLoreSubTab {
    #[default]
    BadgesAndYears,
    AccountValue,
    IodaAdvisor,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum GoalsSubTab {
    #[default]
    Priorities,
    FarmsAndPrereqs,
    Factions,
    Badges,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum BadgeVaultFilter {
    #[default]
    All,
    Unclaimed,
    YearsAndUpholder,
    HeroMart,
    Lqs,
    BonusPackage,
    Support,
    Epic,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum BotSubTab {
    #[default]
    BotManager,
    SmartBot,
}

impl BotSubTab {
    pub const ALL: [Self; 2] = [Self::BotManager, Self::SmartBot];

    pub const fn label(self, s: &Strings) -> &'static str {
        match self {
            Self::BotManager => s.tab_bot_manager,
            Self::SmartBot => s.tab_bot_smart,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum PartySubTab {
    #[default]
    UltraWarRoom,
    SynergyPatcher,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum PacketSubTab {
    #[default]
    Sniffer,
    Spammer,
    Tamperer,
    Presets,
}

impl PacketSubTab {
    pub const ALL: [Self; 4] = [Self::Sniffer, Self::Spammer, Self::Tamperer, Self::Presets];

    pub const fn tool_key(self) -> &'static str {
        match self {
            Self::Sniffer => "packet_logger",
            Self::Spammer => "packet_spammer",
            Self::Tamperer => "packet_tamperer",
            Self::Presets => "",
        }
    }

    pub const fn label(self, s: &Strings) -> &'static str {
        match self {
            Self::Sniffer => s.tab_pkt_sniffer,
            Self::Spammer => s.tab_pkt_spammer,
            Self::Tamperer => s.tab_pkt_tamperer,
            Self::Presets => s.tab_pkt_presets,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ToolsSubTab {
    #[default]
    QuickTools,
    Loaders,
    Travel,
    Plugins,
    Hotkeys,
    FloatingKeys,
    Cosmetics,
    SmartCombat,
    Logs,
    Accounts,
}

impl ToolsSubTab {
    pub const ALL: [Self; 10] = [
        Self::QuickTools,
        Self::Loaders,
        Self::Travel,
        Self::Plugins,
        Self::Hotkeys,
        Self::FloatingKeys,
        Self::Cosmetics,
        Self::SmartCombat,
        Self::Logs,
        Self::Accounts,
    ];

    pub const fn tool_key(self) -> &'static str {
        match self {
            Self::QuickTools => "",
            Self::Loaders => "loaders",
            Self::Travel => "fast_travel",
            Self::Plugins => "plugins",
            Self::Hotkeys => "hotkeys",
            Self::FloatingKeys => "floating_keys",
            Self::Cosmetics => "cosmetics",
            Self::SmartCombat => "smart_combat",
            Self::Logs => "logs",
            Self::Accounts => "accounts",
        }
    }

    pub const fn label(self, s: &Strings) -> &'static str {
        match self {
            Self::QuickTools => s.tab_tool_quick,
            Self::Loaders => s.tab_tool_loaders,
            Self::Travel => s.tab_tool_travel,
            Self::Plugins => s.tab_tool_plugins,
            Self::Hotkeys => s.tab_tool_hotkeys,
            Self::FloatingKeys => s.tab_tool_floating,
            Self::Cosmetics => s.tab_tool_cosmetics,
            Self::SmartCombat => s.tab_tool_smart,
            Self::Logs => s.tab_tool_logs,
            Self::Accounts => s.tab_tool_accounts,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum OptionsSubTab {
    #[default]
    Gameplay,
    GrimForge,
    Guide,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum LogTab {
    #[default]
    Debug,
    Script,
    Chat,
}

/// Interactive panel state preserved per account tab across frames.
pub struct PanelState {
    pub audit_tab: AuditTab,
    pub preferences: AccountPreferences,
    pub selected_mission_id: String,
    pub builder_category_filter: Option<MissionCategory>,
    pub daily_hub_expanded: bool,
    pub selected_daily_ids: HashSet<String>,
    pub daily_ids_initialized: bool,
    pub builder_class_override: Option<String>,
    pub builder_preset_override: Option<PresetKey>,
    pub builder_mode_override: Option<CombatMode>,
    pub builder_auto_attach_boosts: bool,
    pub ai_goal_input: String,
    pub ai_plan_input: String,
    pub ai_plan_summary: Option<String>,
    pub ai_plan_warnings: Vec<String>,
    pub compiled_gbot: Option<CompiledBotResult>,
    /// Cached pretty-printed JSON for `compiled_gbot` so we never serialize per frame.
    pub compiled_gbot_pretty: Option<String>,
    pub gbot_preview_json: bool,
    /// Cached multi-account synergy plan keyed by `(username, captured_at)` of synced tabs.
    pub cached_synergy: Option<(Vec<(String, String)>, SynergyPlan)>,
    pub selected_preset: PresetKey,
    pub selected_role: Option<RoleKey>,
    pub patch_role: RoleKey,
    pub patch_preset: PresetKey,
    pub patch_auto_attach_boosts: bool,
    pub patcher_expanded: bool,
    pub bot_sub_tab: BotSubTab,
    pub packet_sub_tab: PacketSubTab,
    pub tools_sub_tab: ToolsSubTab,
    pub quick_jump_category: usize,
    pub quick_jumps_expanded: bool,
    pub fast_travel_private: bool,
    pub fast_travel_room: String,
    pub protocol_recorder_expanded: bool,
    pub session_monitor: SessionMonitor,
    pub session_now_secs: f64,
    pub farm_monitor_expanded: bool,
    pub quick_load_expanded: bool,
    pub quick_load_expanded_initialized: bool,
    pub quick_load_search: String,
    pub bot_pack_category_filter: Option<String>,
    pub bot_pack_status_filter: grimforge_core::BotPackStatusFilter,
    pub bot_pack_entries: Vec<IndexedBotFile>,
    pub bot_pack_scanner: BotPackScanner,
    pub bot_pack_manager: BotPackManager,
    pub quick_load_scanned: bool,
    pub last_loaded_bot_path: Option<String>,
    pub pending_bot_recovery: Option<BotRecoveryMetadata>,
    pub prereq_category_filter: Option<PrerequisiteCategory>,
    pub prereq_hide_completed: bool,
    pub prereq_expanded_targets: HashSet<String>,
    pub hard_farm_filter: grimforge_core::HardFarmFilter,
    pub hard_farm_filter_initialized: bool,
    pub hard_farm_expanded_targets: HashSet<String>,
    pub id_lookup_expanded: bool,
    pub id_lookup_filter: grimforge_core::LookupFilter,
    pub packet_preset_params: HashMap<String, String>,
    pub sweep_ac_confirm_pending: bool,
    pub party_sub_tab: PartySubTab,
    pub selected_ultra_id: String,
    pub selected_ultra_variants: HashMap<String, String>,
    pub synergy_match_active_ultra: bool,
    pub selected_taunt_chart_idx: usize,
    pub lfg_filled_slots: HashMap<String, Vec<bool>>,
    pub faction_roadmap_expanded: bool,
    pub faction_show_low_priority: bool,
    pub faction_search: String,
    pub options_sub_tab: OptionsSubTab,
    pub options_search: String,
    pub render_settings_expanded: bool,
    pub sniper_server: String,
    pub sniper_active: bool,
    pub sniper_attempts: u32,
    pub sniper_last_attempt_at: Option<std::time::Instant>,
    /// Memoized Hard-Farm results keyed by `(captured_at, filter)` — prevents O(N*M) scans per frame.
    pub cached_hard_farms: Option<(
        String,
        grimforge_core::HardFarmFilter,
        Vec<grimforge_core::EvaluatedHardFarm>,
    )>,
    /// Memoized Prerequisite Tree keyed by `(captured_at, completed_stories_len, category_filter)`.
    pub cached_prereqs: Option<(
        String,
        Vec<String>,
        Vec<grimforge_core::EvaluatedPrereqTarget>,
    )>,
    /// Memoized ID Lookup results keyed by `(recorded_total, filter)`.
    pub cached_lookup: Option<(
        usize,
        grimforge_core::LookupFilter,
        usize,
        Vec<grimforge_core::LookupEntry>,
    )>,
    pub codex_search: String,
    pub codex_category: Option<codex::CodexCategory>,
    pub codex_expanded_chapters: HashSet<String>,
    pub codex_acronym_category: Option<grimforge_core::AcronymCategory>,
    pub logs_filter: String,
    pub log_tab: LogTab,
    pub bol_sub_tab: BookOfLoreSubTab,
    pub bol_badge_filter: BadgeVaultFilter,
    pub bol_badge_search: String,
    pub goals_sub_tab: GoalsSubTab,
    pub farmable_badges_hide_owned: bool,
    pub quick_cell: String,
    pub quick_pad: String,
    pub quick_map_input: String,
    pub quick_map_private: bool,
    pub floating_keys_visible: bool,
}

impl Default for PanelState {
    fn default() -> Self {
        Self {
            audit_tab: AuditTab::Overview,
            preferences: AccountPreferences::for_username("unknown"),
            selected_mission_id: "bboa-aranx".to_string(),
            builder_category_filter: None,
            daily_hub_expanded: false,
            selected_daily_ids: HashSet::new(),
            daily_ids_initialized: false,
            builder_class_override: None,
            builder_preset_override: None,
            builder_mode_override: None,
            builder_auto_attach_boosts: true,
            ai_goal_input: String::new(),
            ai_plan_input: String::new(),
            ai_plan_summary: None,
            ai_plan_warnings: Vec::new(),
            compiled_gbot: None,
            compiled_gbot_pretty: None,
            gbot_preview_json: false,
            cached_synergy: None,
            selected_preset: PresetKey::All,
            selected_role: None,
            patch_role: RoleKey::Farm,
            patch_preset: PresetKey::All,
            patch_auto_attach_boosts: true,
            patcher_expanded: false,
            bot_sub_tab: BotSubTab::BotManager,
            packet_sub_tab: PacketSubTab::Sniffer,
            tools_sub_tab: ToolsSubTab::QuickTools,
            quick_jump_category: 0,
            quick_jumps_expanded: false,
            fast_travel_private: false,
            fast_travel_room: "9999".to_string(),
            protocol_recorder_expanded: false,
            session_monitor: SessionMonitor::new(),
            session_now_secs: 0.0,
            farm_monitor_expanded: false,
            quick_load_expanded: false,
            quick_load_expanded_initialized: false,
            quick_load_search: String::new(),
            bot_pack_category_filter: None,
            bot_pack_status_filter: grimforge_core::BotPackStatusFilter::All,
            bot_pack_entries: Vec::new(),
            bot_pack_scanner: BotPackScanner::default(),
            bot_pack_manager: BotPackManager::default(),
            quick_load_scanned: false,
            last_loaded_bot_path: None,
            pending_bot_recovery: None,
            prereq_category_filter: None,
            prereq_hide_completed: false,
            prereq_expanded_targets: HashSet::new(),
            hard_farm_filter: grimforge_core::HardFarmFilter::default(),
            hard_farm_filter_initialized: false,
            hard_farm_expanded_targets: HashSet::new(),
            id_lookup_expanded: false,
            id_lookup_filter: grimforge_core::LookupFilter::default(),
            packet_preset_params: HashMap::new(),
            sweep_ac_confirm_pending: false,
            party_sub_tab: PartySubTab::UltraWarRoom,
            selected_ultra_id: "ultra-speaker".to_string(),
            selected_ultra_variants: HashMap::new(),
            synergy_match_active_ultra: true,
            selected_taunt_chart_idx: 0,
            lfg_filled_slots: HashMap::new(),
            faction_roadmap_expanded: false,
            faction_show_low_priority: false,
            faction_search: String::new(),
            options_sub_tab: OptionsSubTab::Gameplay,
            options_search: String::new(),
            render_settings_expanded: false,
            sniper_server: "Artix".to_string(),
            sniper_active: false,
            sniper_attempts: 0,
            sniper_last_attempt_at: None,
            cached_hard_farms: None,
            cached_prereqs: None,
            cached_lookup: None,
            codex_search: String::new(),
            codex_category: None,
            codex_expanded_chapters: HashSet::new(),
            codex_acronym_category: None,
            logs_filter: String::new(),
            log_tab: LogTab::Debug,
            bol_sub_tab: BookOfLoreSubTab::BadgesAndYears,
            bol_badge_filter: BadgeVaultFilter::All,
            bol_badge_search: String::new(),
            goals_sub_tab: GoalsSubTab::Priorities,
            farmable_badges_hide_owned: false,
            quick_cell: "Enter".to_string(),
            quick_pad: "Spawn".to_string(),
            quick_map_input: String::new(),
            quick_map_private: false,
            floating_keys_visible: false,
        }
    }
}

/// Allocates the remaining dock height for an inline hosted native tool and registers it on `output`.
pub(crate) fn host_inline_tool(ui: &mut Ui, tool_key: &'static str, output: &mut ShellOutput) {
    let avail = ui.available_rect_before_wrap().intersect(ui.clip_rect());
    let size = vec2(avail.width().max(100.0), avail.height().max(40.0));
    let (slot_rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
    output.hosted_tool = Some((tool_key, slot_rect.intersect(ui.clip_rect())));
}

/// Allocates a fixed-height inline slot inside a scrollable GrimForge panel for a hosted tool.
pub(crate) fn host_inline_tool_sized(
    ui: &mut Ui,
    tool_key: &'static str,
    height: f32,
    output: &mut ShellOutput,
) {
    let width = ui.available_width().max(120.0);
    let (slot_rect, _) = ui.allocate_exact_size(vec2(width, height), egui::Sense::hover());
    let clipped = slot_rect.intersect(ui.clip_rect());
    if clipped.width() >= 40.0 && clipped.height() >= 24.0 {
        output.hosted_tool = Some((tool_key, clipped));
    }
}

/// Renders the collapsible left overlay dock immediately right of the `64px` left rail.
/// Returns the occupied dock rectangle so the shell can auto-close when clicking outside.
#[allow(clippy::too_many_arguments)]
pub fn show_dock_panel(
    ctx: &Context,
    rail_rect: Rect,
    bot: &Arc<Bot>,
    catalog: Option<&Arc<GameCatalog>>,
    bridge: &FlashBridge,
    release_checker: &ReleaseChecker,
    all_tab_snapshots: &[Arc<NormalizedSnapshot>],
    state: &mut PanelState,
    active_panel: RailPanel,
    wide_mode: &mut bool,
    dock_pinned: &mut bool,
    dock_open: &mut bool,
    locale: crate::i18n::Locale,
    s: &Strings,
    output: &mut ShellOutput,
) -> Option<Rect> {
    if !*dock_open {
        return None;
    }

    let content_rect = ctx.content_rect();
    let max_dock_w = (content_rect.right() - rail_rect.right() - 4.0).max(180.0);
    let can_wide = max_dock_w >= 580.0;
    let desired_w = if *wide_mode && can_wide {
        DOCK_WIDTH_WIDE
    } else {
        DOCK_WIDTH_COMPACT
    };
    let width = desired_w.min(max_dock_w);
    let height = rail_rect.height().max(240.0);
    let origin = pos2(rail_rect.right(), rail_rect.top());
    let is_wide_layout = width >= 620.0;

    let analysis = bridge.analysis();
    let status = bridge.status();

    let uses_inline_host = (active_panel == RailPanel::Bot
        && state.bot_sub_tab == BotSubTab::BotManager)
        || active_panel == RailPanel::Maid
        || (active_panel == RailPanel::Packets && state.packet_sub_tab != PacketSubTab::Presets)
        || (active_panel == RailPanel::Tools
            && !matches!(
                state.tools_sub_tab,
                ToolsSubTab::Logs | ToolsSubTab::QuickTools
            ));

    let area_resp = Area::new(Id::new("grimforge_left_dock_overlay"))
        .order(Order::Middle)
        .fixed_pos(origin)
        .interactable(true)
        .show(ctx, |ui| {
            egui::Frame::new()
                .fill(AqwPalette::BG_CHROME)
                .inner_margin(Margin::ZERO)
                .stroke(Stroke::new(1.5, AqwPalette::GOLD_TRIM))
                .corner_radius(CornerRadius {
                    nw: 0,
                    ne: 4,
                    sw: 0,
                    se: 4,
                })
                .shadow(Shadow {
                    offset: [6, 0],
                    blur: 18,
                    spread: 0,
                    color: Color32::from_black_alpha(150),
                })
                .show(ui, |ui| {
                    ui.set_min_size(vec2(width, height));
                    ui.set_max_size(vec2(width, height));
                    ui.spacing_mut().item_spacing.y = 0.0;

                    show_dock_header(
                        ctx,
                        ui,
                        bot,
                        catalog,
                        bridge,
                        state,
                        active_panel,
                        can_wide,
                        wide_mode,
                        dock_pinned,
                        dock_open,
                        s,
                    );

                    show_status_banner(ui, &status);

                    let footer_h = 24.0;
                    let body_avail_h = (ui.available_height() - footer_h).max(120.0);
                    let (body_rect, _) =
                        ui.allocate_exact_size(vec2(width, body_avail_h), egui::Sense::hover());
                    let mut body_ui = ui.new_child(
                        egui::UiBuilder::new()
                            .max_rect(body_rect)
                            .layout(egui::Layout::top_down(egui::Align::LEFT)),
                    );
                    body_ui.set_clip_rect(body_rect);

                    if uses_inline_host {
                        let inner_rect = body_rect.shrink2(vec2(8.0, 6.0));
                        let mut host_ui = body_ui.new_child(
                            egui::UiBuilder::new()
                                .max_rect(inner_rect)
                                .layout(egui::Layout::top_down(egui::Align::LEFT)),
                        );
                        host_ui.set_clip_rect(inner_rect);
                        host_ui.spacing_mut().item_spacing.y = 6.0;
                        match active_panel {
                            RailPanel::Bot => {
                                bot_panel::show(
                                    &mut host_ui,
                                    bot,
                                    catalog,
                                    bridge,
                                    analysis.as_deref(),
                                    state,
                                    s,
                                    output,
                                );
                            }
                            RailPanel::Packets => {
                                packets::show(ctx, &mut host_ui, bot, bridge, state, s, output);
                            }
                            RailPanel::Tools => {
                                tools::show(
                                    ctx,
                                    &mut host_ui,
                                    bot,
                                    catalog,
                                    bridge,
                                    state,
                                    is_wide_layout,
                                    s,
                                    output,
                                );
                            }
                            RailPanel::Maid => maid::show(&mut host_ui, bot, s, output),
                            RailPanel::Options => {
                                options::show(
                                    ctx,
                                    &mut host_ui,
                                    bot,
                                    catalog,
                                    bridge,
                                    release_checker,
                                    state,
                                    is_wide_layout,
                                    locale,
                                    s,
                                    output,
                                );
                            }
                            _ => {}
                        }
                    } else {
                        let inner_rect = body_rect.shrink2(vec2(12.0, 8.0));
                        let mut scroll_host = body_ui.new_child(
                            egui::UiBuilder::new()
                                .max_rect(inner_rect)
                                .layout(egui::Layout::top_down(egui::Align::LEFT)),
                        );
                        ScrollArea::vertical()
                            .id_salt(("grimforge_dock_scroll", active_panel))
                            .max_height(inner_rect.height().max(80.0))
                            .auto_shrink([false, false])
                            .show(&mut scroll_host, |ui| {
                                ui.set_max_width((inner_rect.width() - 4.0).max(200.0));
                                ui.spacing_mut().item_spacing.y = 6.0;
                                match active_panel {
                                    RailPanel::Audit => audit::show(
                                        ctx,
                                        ui,
                                        bot,
                                        catalog,
                                        bridge,
                                        analysis.as_ref(),
                                        state,
                                        is_wide_layout,
                                        s,
                                        output,
                                    ),
                                    RailPanel::Loadout => loadout::show(
                                        ctx,
                                        ui,
                                        bot,
                                        catalog,
                                        bridge,
                                        analysis.as_ref(),
                                        state,
                                        is_wide_layout,
                                        s,
                                        output,
                                    ),
                                    RailPanel::Party => party::show(
                                        ctx,
                                        ui,
                                        bot,
                                        catalog,
                                        bridge,
                                        analysis.as_deref(),
                                        all_tab_snapshots,
                                        state,
                                        is_wide_layout,
                                        locale,
                                        s,
                                        output,
                                    ),
                                    RailPanel::Bot => bot_panel::show(
                                        ui,
                                        bot,
                                        catalog,
                                        bridge,
                                        analysis.as_deref(),
                                        state,
                                        s,
                                        output,
                                    ),
                                    RailPanel::Packets => {
                                        packets::show(ctx, ui, bot, bridge, state, s, output);
                                    }
                                    RailPanel::Tools => {
                                        tools::show(
                                            ctx,
                                            ui,
                                            bot,
                                            catalog,
                                            bridge,
                                            state,
                                            is_wide_layout,
                                            s,
                                            output,
                                        );
                                    }
                                    RailPanel::Options => {
                                        options::show(
                                            ctx,
                                            ui,
                                            bot,
                                            catalog,
                                            bridge,
                                            release_checker,
                                            state,
                                            is_wide_layout,
                                            locale,
                                            s,
                                            output,
                                        );
                                    }
                                    RailPanel::Quick => {
                                        mobile_quick::show(
                                            ctx, ui, bot, catalog, bridge, state, s, output,
                                        );
                                    }
                                    _ => {}
                                }
                            });
                    }

                    show_dock_footer(ui, bot, bridge, s);
                });
        });

    Some(area_resp.response.rect)
}

#[allow(clippy::too_many_arguments)]
fn show_dock_header(
    ctx: &Context,
    ui: &mut Ui,
    bot: &Arc<Bot>,
    catalog: Option<&Arc<GameCatalog>>,
    bridge: &FlashBridge,
    state: &PanelState,
    active_panel: RailPanel,
    can_wide: bool,
    wide_mode: &mut bool,
    dock_pinned: &mut bool,
    dock_open: &mut bool,
    s: &Strings,
) {
    let header_h = 40.0;
    let (header_rect, _) = ui.allocate_exact_size(
        vec2(ui.available_width().max(1.0), header_h),
        egui::Sense::hover(),
    );
    paint_vertical_gradient(ui, header_rect, AqwPalette::BG_PANEL, AqwPalette::BG_CARD);
    ui.painter().line_segment(
        [
            pos2(header_rect.left(), header_rect.bottom()),
            pos2(header_rect.right(), header_rect.bottom()),
        ],
        Stroke::new(1.5, AqwPalette::GOLD_TRIM),
    );

    let compact_header = header_rect.width() < 390.0;
    let very_narrow_header = header_rect.width() < 340.0;
    let inner = header_rect.shrink2(vec2(if compact_header { 8.0 } else { 12.0 }, 6.0));
    let mut header_ui = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(inner)
            .layout(egui::Layout::right_to_left(egui::Align::Center)),
    );
    header_ui.spacing_mut().item_spacing.x = if compact_header { 3.5 } else { 5.0 };

    if aqw_secondary_button(&mut header_ui, "X", false, vec2(26.0, 24.0))
        .on_hover_text(s.hide_panel)
        .clicked()
    {
        *dock_open = false;
    }
    if !very_narrow_header {
        let pin_label = if *dock_pinned {
            s.pinned_panel
        } else {
            s.pin_panel
        };
        if aqw_secondary_btn(&mut header_ui, pin_label, *dock_pinned, 24.0)
            .on_hover_text(s.pin_panel_tip)
            .clicked()
        {
            *dock_pinned = !*dock_pinned;
        }
    }
    if can_wide {
        let (wide_label, wide_tip) = if *wide_mode {
            (s.compact, s.compact_tip)
        } else {
            (s.wider, s.wider_tip)
        };
        if aqw_secondary_btn(&mut header_ui, wide_label, *wide_mode, 24.0)
            .on_hover_text(wide_tip)
            .clicked()
        {
            *wide_mode = !*wide_mode;
        }
    }
    if matches!(
        active_panel,
        RailPanel::Audit | RailPanel::Loadout | RailPanel::Party
    ) && catalog.is_some()
    {
        let busy = bridge.is_busy();
        let sync_label = if busy { s.syncing } else { s.sync_short };
        header_ui.add_enabled_ui(!busy, |ui| {
            if aqw_primary_btn(ui, sync_label, 24.0)
                .on_hover_text(s.qa_sync_tip)
                .clicked()
            {
                actions::sync(ctx, bot, catalog, bridge, state);
            }
        });
    }

    let title_size = if compact_header { 15.0 } else { 17.5 };
    header_ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
        ui.add(
            egui::Label::new(
                RichText::new(active_panel.panel_title(s))
                    .font(display_font(ctx, title_size))
                    .color(AqwPalette::GOLD_SOFT),
            )
            .truncate(),
        );
    });
}

fn show_status_banner(ui: &mut Ui, status: &BridgeStatus) {
    let (accent, text) = match status {
        BridgeStatus::Idle => return,
        BridgeStatus::Busy(msg) => (AqwPalette::LATENCY_YELLOW, msg.as_str()),
        BridgeStatus::Ready(msg) => (AqwPalette::ONLINE_GREEN, msg.as_str()),
        BridgeStatus::Error(msg) => (AqwPalette::DANGER_RED, msg.as_str()),
    };

    let frame = egui::Frame::new()
        .fill(AqwPalette::BG_INPUT)
        .stroke(Stroke::new(1.0, accent))
        .inner_margin(Margin::symmetric(10, 5));
    let target_w = (ui.available_width() - frame.total_margin().sum().x)
        .floor()
        .max(60.0);
    frame.show(ui, |ui| {
        ui.set_width(target_w);
        ui.set_max_width(target_w);
        ui.add(egui::Label::new(RichText::new(text).size(11.5).color(accent)).wrap());
    });
}

/// Compact runtime status pill in the dock footer displaying live `map · cell / pad` (`OSS-17`).
fn show_dock_footer(ui: &mut Ui, bot: &Arc<Bot>, bridge: &FlashBridge, s: &Strings) {
    let footer_h = 24.0;
    let (rect, _) = ui.allocate_exact_size(
        vec2(ui.available_width().max(1.0), footer_h),
        egui::Sense::hover(),
    );
    ui.painter()
        .rect_filled(rect, CornerRadius::ZERO, AqwPalette::BG_PANEL);
    ui.painter().line_segment(
        [
            pos2(rect.left(), rect.top()),
            pos2(rect.right(), rect.top()),
        ],
        Stroke::new(1.0, AqwPalette::BORDER_CTRL),
    );

    let snap = bot.player_snapshot();
    let loc_text = if !snap.logged_in || snap.map.trim().is_empty() {
        s.footer_offline.to_string()
    } else {
        let cell = if snap.cell.trim().is_empty() {
            "Enter"
        } else {
            snap.cell.trim()
        };
        let pad = if snap.pad.trim().is_empty() {
            "Spawn"
        } else {
            snap.pad.trim()
        };
        format!("{} · {} / {}", snap.map.trim(), cell, pad)
    };
    let loc_color = if snap.logged_in && !snap.map.trim().is_empty() {
        AqwPalette::CLASS_CYAN
    } else {
        AqwPalette::TEXT_MUTED
    };

    let inner = rect.shrink2(vec2(10.0, 2.0));
    let mut row = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(inner)
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
    );
    row.add(egui::Label::new(RichText::new(loc_text).size(10.5).color(loc_color)).truncate());
    if bridge.is_protocol_recorder_enabled() {
        row.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                RichText::new("REC")
                    .size(10.0)
                    .strong()
                    .color(AqwPalette::DANGER_RED),
            );
        });
    }
}
