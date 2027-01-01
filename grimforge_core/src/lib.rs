//! Pure Rust domain core for GrimForge.
//!
//! Zero UI, Ruffle, or filesystem coupling: deterministic JSON in, structured data out.

pub mod acronyms;
pub mod ai_bridge;
pub mod auditor;
pub mod book_of_lore;
pub mod bot_pack;
pub mod bot_resolver;
pub mod catalog;
pub mod enhancements;
pub mod events;
pub mod gbot;
pub mod hard_farms;
pub mod loadout;
pub mod lookup;
pub mod prerequisites;
pub mod protocol_recorder;
pub mod relogin;
pub mod session;
pub mod story_resume;
pub mod swf_patch;
pub mod synergy;
pub mod telemetry;
pub mod types;
pub mod updater;
pub mod war_room;

use thiserror::Error;

/// Errors returned by pure `grimforge_core` parsers and planners.
#[derive(Debug, Error)]
pub enum CoreError {
    #[error("failed to parse catalog '{name}': {source}")]
    CatalogParse {
        name: &'static str,
        #[source]
        source: serde_json::Error,
    },
    #[error("unsupported schemaVersion {version} in catalog '{name}' (expected 1)")]
    UnsupportedSchemaVersion { name: &'static str, version: u32 },
    #[error("catalog integrity validation failed: {0}")]
    CatalogValidation(String),
    #[error("cannot patch invalid .gbot: {0}")]
    InvalidGbot(String),
    #[error("invalid mission spec: {0}")]
    InvalidMissionSpec(String),
    #[error("Synergy planning requires at least 2 accounts (got {0}).")]
    InsufficientSynergyAccounts(usize),
}

pub use acronyms::{
    AcronymCategory, AcronymEntry, AcronymsCatalog, embedded_acronyms, expand_query_terms,
    matches_with_acronyms, parse_acronyms_catalog, search_acronyms,
};
pub use ai_bridge::{
    AiStrategyPlan, ImportedAiPlan, export_ai_context_prompt, export_ai_context_prompt_with_goal,
    extract_json_block, parse_and_compile_ai_plan,
};
pub use auditor::{
    AccountCounts, ApplicableSecret, AuditInput, AuditReport, DynamicTip, IodaAdvice,
    IodaPickSummary, MissingCoreClass, OwnedMetaClass, TipAction, UnclaimedMilestone, YearsSource,
    audit_account, render_audit_markdown,
};
pub use book_of_lore::{
    BadgeCategory, BadgeClaimStatus, BadgeMappingEntry, BadgeVaultEntry, BonusPackageAdviceEntry,
    BonusPackageStatus, BookOfLoreCatalog, BookOfLoreReport, FarmableBadgeEntry,
    FarmableBadgeStatus, FreeAcEventEntry, HonourableHeroSummary, MembershipAcMilestone,
    ValenciaCodeEntry, ValenciaCodeStatus, WIODA_TREASURE_POTION_TARGET, WheelOfDoomProgress,
    classify_badge_category, classify_badge_category_with_desc, embedded_book_of_lore,
    evaluate_book_of_lore,
};
pub use bot_pack::{
    BotPackEntry, BotPackManifest, BotPackSearchFilter, BotPackStatusFilter, BotPackUpdateDecision,
    GRIMFORGE_PACK_MANIFEST_URL, GRIMFORGE_PACK_ZIP_URL, collect_bot_pack_categories,
    evaluate_bot_pack_update, extract_bot_pack_metadata, filter_bot_pack_entries,
    parse_bot_pack_manifest, parse_conversion_report_csv,
};
pub use bot_resolver::{
    BotLinkRule, BotLinksCatalog, NextBestBot, ResolvedBotMatch, load_embedded_bot_links,
    resolve_best_bot_for_query, resolve_bot_for_target, resolve_next_best_bot, score_bot_match,
};
pub use catalog::{
    BoostLadderCatalog, CatalogSummary, ClassConsumablesSpec, ConsumableKind,
    DailiesWeekliesCatalog, DailyWeeklyTask, DmgAllLadderEntry, DropRateEntry, DropRatesCatalog,
    FactionCatalogEntry, FactionsCatalog, GameCatalog, MissionCategory, MissionFactionTarget,
    MissionSpec, MissionStep, PrerequisiteCategory, PrerequisiteCondition, PrerequisiteTarget,
    PrerequisitesCatalog, Provenance, ProvenanceSource, RacialLadderEntry, TaskCadence,
    TauntCueKind, UltraBossEntry, UltraBossSlot, UltraCompVariant, UltraConsumableSpec,
    UltraTauntChart, UltraTauntRow, UltrasCatalog, embedded_catalog, load_embedded_catalog,
};
pub use enhancements::{
    EnhancementPlan, EnhancementStep, EnhancementTier, LockedForgeUpgrade, OutdatedClassEntry,
    PlanEnhancementsInput, detect_unlocked_forge_from_snapshot, estimate_enhancement_gold,
    plan_enhancements, plan_single_item_enhancement,
};
pub use events::{
    ActiveServerBoosts, BoostStackOpportunity, CalendarBoostEvent, OwnedPersonalBoost,
    SeasonalReminder, ServerBoostKind, ServerResetCountdown, active_seasonal_reminders,
    compute_est_resets, evaluate_boost_stack_opportunities, format_countdown,
    parse_artix_calendar_html,
};
pub use gbot::{
    AdaptiveCombatTier, AppliedOptionsGuard, BotAdaptContext, BotCategory, CompiledBotResult,
    CompiledBotSummary, DailySkipReason, EvaluatedDailyTask, GbotNormalizationReport,
    GbotValidationResult, MissionReadiness, PrepareGbotOptions, PreparedGbot, UserBotOptionPrefs,
    apply_options_guard, classify_bot_story, compile_daily_bundle, compile_mission_spec,
    detect_adaptive_combat_tier, evaluate_daily_tasks, evaluate_mission_readiness,
    find_matching_server_boosts, inspect_cmd_packet_safety, normalize_gbot_for_engine, patch_gbot,
    prepare_gbot_for_engine, validate_gbot,
};
pub use hard_farms::{
    EvaluatedHardFarm, EvaluatedMaterial, HardFarmCategory, HardFarmFilter, HardFarmMaterialSpec,
    HardFarmTargetSpec, HardFarmsCatalog, embedded_hard_farms, evaluate_hard_farms,
    load_embedded_hard_farms, normalize_wiki_item_name, parse_hard_farms_catalog,
};
pub use loadout::{
    BagBreakdown, EffectiveMultipliers, EnhancementCandidate, GearReadiness, GearSlot,
    LoadoutBundle, LoadoutPreset, PresetKey, ProtectionPolicySummary, RoleKey, SelectedGearItem,
    SolveLoadoutsInput, compute_bag_breakdown, render_lua_manifest, solve_loadouts,
};
pub use lookup::{
    LookupCatalogEntry, LookupEntry, LookupFilter, LookupIndexCatalog, LookupKind,
    LookupKindFilter, LookupVerification, PacketPreset, PacketPresetCategory, PacketPresetsCatalog,
    build_unified_lookup, embedded_lookup_index, embedded_packet_presets, filter_lookup_entries,
    parse_lookup_index, parse_packet_presets, render_packet_preset,
};
pub use prerequisites::{
    EvaluatedPrereqNode, EvaluatedPrereqTarget, TriState, evaluate_prerequisite_tree,
    set_story_completed,
};
pub use protocol_recorder::{
    ProtocolDumpProvenance, ProtocolRecordLog, RecordedItemEnhancement, RecordedQuest,
    RecordedShop, RecordedShopItem,
};
pub use relogin::{
    CANONICAL_SERVERS, PRIMARY_SERVERS, RELOGIN_TIER_TIMEOUT, ReloginPollDecision,
    TieredReloginState, build_relogin_tier_order, should_allow_relogin,
};
pub use session::{
    ACTIVE_GAP_CAP_SECS, AQW_GOLD_CAP, DropItemStat, NEAR_CAP_GOLD_THRESHOLD, NEAR_CAP_MIN_STACK,
    NearCapAlerts, NearCapItemAlert, RATE_WARMUP_SECS, ServerPacketEvent, SessionMetrics,
    SessionMonitor, evaluate_near_cap_alerts, format_active_duration, format_rate_per_hour,
    kills_for_90_percent_cdf, normalize_item_lookup_key, parse_server_packet_events,
};
pub use story_resume::{
    StoryResumeReport, detect_story_segment_qids, prune_completed_story_segments,
};
pub use swf_patch::{
    FALLBACK_LOGIN_TITLE, LEGACY_LOGIN_TITLE, format_login_title_slot, parse_gameversion_title,
    patch_swf_payload_login_title,
};
pub use synergy::{
    FollowerMaidOutput, MaidRemakeConfig, PartyAssignment, PartyRole,
    ProgressionSplitRecommendation, SynergyPlan, UltraQuartetCoverage, plan_synergy,
    plan_synergy_at, plan_synergy_for_ultra_slots, render_synergy_markdown,
};
pub use telemetry::{NormalizeOptions, RawTelemetryBundle, diff_snapshots, normalize_telemetry};
pub use types::{
    AccountPreferences, BoostCategory, BoostMap, CharPageBadge, CombatMode, CombatRole,
    ENHANCEABLE_SLOTS, EnhanceableSlot, EnhancementOverride, EquipmentSlot, ItemLocation,
    LoadoutPolicy, MonsterRace, NormalizedFaction, NormalizedItem, NormalizedSnapshot, Priority,
    RoleClassPreferences, SnapshotDiff, TelemetrySource,
};
pub use updater::{
    GRIMFORGE_RELEASE_VERSION, GRIMFORGE_RELEASES_API, GRIMFORGE_RELEASES_PAGE,
    GitHubReleaseSummary, ReleaseUpdateDecision, evaluate_release_update, is_newer_semver,
    is_valid_sha256_hex, parse_github_release_json, parse_semver, parse_sha256_for_asset,
};
pub use war_room::{
    ConsumableStockStatus, EvaluatedConsumable, LfgCalloutInput, ResolvedUltraComp,
    UltraConsumablesReport, abbreviate_class_name, detect_default_filled_slots,
    detect_default_filled_slots_for_slots, evaluate_ultra_consumables,
    evaluate_ultra_consumables_for_comp, format_lfg_callout, format_lfg_callout_for_comp,
    resolve_ultra_variant, ultra_variant_options,
};
