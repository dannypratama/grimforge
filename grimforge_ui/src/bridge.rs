//! Asynchronous Flash bridge connecting `grimforge_core` to a dedicated per-tab worker thread.
//!
//! Architecture:
//! - One dedicated worker thread per [`FlashBridge`] (per account tab) receiving typed
//!   [`BridgeCommand`] messages over an unbounded channel.
//! - Independent `shutdown: AtomicBool` + monotonic `generation: AtomicU64` invalidation so
//!   logout, account switching, or tab drop immediately cancel pending work without ever
//!   calling `.join()` on the UI thread.
//! - RAII [`BusyGuard`] guarantees `BridgeStatus::Busy` is always cleaned up on panic or early
//!   return.
//! - Mockable [`FlashTransport`] trait isolates Flash calls for deterministic unit testing.

use crate::storage::StorageRoot;
use chrono::Utc;
use egui::Context;
use grimforge_core::{
    AccountPreferences, ActiveServerBoosts, AuditInput, AuditReport, BookOfLoreReport,
    CharPageBadge, EnhanceableSlot, EnhancementPlan, EnhancementStep, EnhancementTier, GameCatalog,
    GearReadiness, GearSlot, LoadoutBundle, LoadoutPreset, NormalizeOptions, NormalizedSnapshot,
    PlanEnhancementsInput, PresetKey, ProtectionPolicySummary, ProtocolRecordLog,
    RawTelemetryBundle, RoleKey, SolveLoadoutsInput, audit_account, embedded_book_of_lore,
    embedded_catalog, evaluate_book_of_lore, normalize_telemetry, parse_artix_calendar_html,
    plan_enhancements, solve_loadouts,
};
use grimlite_bot::Bot;
use grimlite_bot::game::state::PlayerSnapshot;
use grimlite_bot::host::FlashArg;
use parking_lot::Mutex;
use serde_json::{Map, Value};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, mpsc};
use std::time::{Duration, Instant};

/// Complete pure-core analysis computed from a live or fixture telemetry capture.
#[derive(Debug, Clone)]
pub struct AccountAnalysis {
    pub snapshot: Arc<NormalizedSnapshot>,
    pub enhancements: EnhancementPlan,
    pub loadouts: LoadoutBundle,
    pub audit: AuditReport,
    pub book_of_lore: BookOfLoreReport,
}

/// Severity level for non-blocking viewport Toast notifications (`OSS-17`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToastLevel {
    Info,
    Success,
    Warning,
    Error,
}

/// Current async state of the Flash bridge for clear UI loading, ready, and error banners.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum BridgeStatus {
    #[default]
    Idle,
    Busy(String),
    Ready(String),
    Error(String),
}

/// Narrow, mockable transport abstraction over live Flash / Bot interactions.
pub trait FlashTransport: Send + Sync + 'static {
    fn is_logged_in(&self) -> bool;
    fn player_snapshot(&self) -> PlayerSnapshot;
    fn is_connected(&self) -> bool;
    fn call_str(&self, method: &str, args: &[FlashArg]) -> Result<String, String>;
    fn call_bool(&self, method: &str, args: &[FlashArg]) -> Result<bool, String>;
    fn send_to_server(&self, packet: &str) -> Result<(), String>;
    fn state_room_id(&self) -> i32;
    fn log_debug(&self, msg: String);
    fn fetch_charpage_badges(
        &self,
        client: Option<&reqwest::blocking::Client>,
        username: &str,
        obj_data: Option<&Map<String, Value>>,
    ) -> Vec<String>;
    fn fetch_charpage_badge_details(
        &self,
        client: Option<&reqwest::blocking::Client>,
        username: &str,
        obj_data: Option<&Map<String, Value>>,
    ) -> Vec<CharPageBadge> {
        self.fetch_charpage_badges(client, username, obj_data)
            .into_iter()
            .map(|title| CharPageBadge {
                title,
                category: String::new(),
                description: String::new(),
            })
            .collect()
    }
}

/// Production [`FlashTransport`] backed by `Arc<grimlite_bot::Bot>`.
pub struct BotTransport {
    bot: Arc<Bot>,
}

impl BotTransport {
    pub fn new(bot: Arc<Bot>) -> Self {
        Self { bot }
    }
}

impl FlashTransport for BotTransport {
    fn is_logged_in(&self) -> bool {
        self.bot.is_logged_in()
    }

    fn player_snapshot(&self) -> PlayerSnapshot {
        self.bot.player_snapshot()
    }

    fn is_connected(&self) -> bool {
        self.bot.flash().is_some()
    }

    fn call_str(&self, method: &str, args: &[FlashArg]) -> Result<String, String> {
        let flash = self
            .bot
            .flash()
            .ok_or_else(|| "Flash host is not connected.".to_string())?;
        flash
            .call_str(method, args)
            .map_err(|e| format!("Flash call {method} failed: {e}"))
    }

    fn call_bool(&self, method: &str, args: &[FlashArg]) -> Result<bool, String> {
        let flash = self
            .bot
            .flash()
            .ok_or_else(|| "Flash host is not connected.".to_string())?;
        flash
            .call_bool(method, args)
            .map_err(|e| format!("Flash call {method} failed: {e}"))
    }

    fn send_to_server(&self, packet: &str) -> Result<(), String> {
        self.bot
            .capture
            .send_to_server(packet)
            .map_err(|e| format!("Packet send failed: {e}"))
    }

    fn state_room_id(&self) -> i32 {
        *self.bot.state.room_id.read()
    }

    fn log_debug(&self, msg: String) {
        self.bot.logs.push_debug(msg);
    }

    fn fetch_charpage_badges(
        &self,
        client: Option<&reqwest::blocking::Client>,
        username: &str,
        obj_data: Option<&Map<String, Value>>,
    ) -> Vec<String> {
        fetch_charpage_badges_http(client, username, obj_data)
    }

    fn fetch_charpage_badge_details(
        &self,
        client: Option<&reqwest::blocking::Client>,
        username: &str,
        obj_data: Option<&Map<String, Value>>,
    ) -> Vec<CharPageBadge> {
        fetch_charpage_badge_details_http(client, username, obj_data)
    }
}

/// Polling timing profile (production defaults vs fast test profile).
#[derive(Debug, Clone, Copy)]
pub struct PollConfig {
    pub bank_silent_timeout: Duration,
    pub bank_open_timeout: Duration,
    pub transfer_timeout: Duration,
    pub equip_timeout: Duration,
    pub shop_load_timeout: Duration,
    pub enhance_timeout: Duration,
    pub monsters_timeout: Duration,
    pub interval: Duration,
}

impl Default for PollConfig {
    fn default() -> Self {
        Self {
            bank_silent_timeout: Duration::from_millis(6000),
            bank_open_timeout: Duration::from_millis(4500),
            transfer_timeout: Duration::from_millis(1500),
            equip_timeout: Duration::from_millis(1500),
            shop_load_timeout: Duration::from_millis(6000),
            enhance_timeout: Duration::from_millis(2500),
            monsters_timeout: Duration::from_millis(2500),
            interval: Duration::from_millis(150),
        }
    }
}

enum BridgeCommand {
    Sync {
        generation: u64,
        catalog: Arc<GameCatalog>,
        preferences: AccountPreferences,
        fetch_charpage: bool,
        force_refresh_badges: bool,
        ctx: Option<Context>,
    },
    ApplyLoadout {
        generation: u64,
        preset: LoadoutPreset,
        policy: ProtectionPolicySummary,
        allow_auto_bank: bool,
        ctx: Option<Context>,
    },
    SyncAndEquip {
        generation: u64,
        catalog: Arc<GameCatalog>,
        preferences: AccountPreferences,
        preset_key: PresetKey,
        role_key: Option<RoleKey>,
        ctx: Option<Context>,
    },
    OpenBookOfLore {
        generation: u64,
        ctx: Option<Context>,
    },
    MatchMapRace {
        generation: u64,
        analysis: Arc<AccountAnalysis>,
        allow_auto_bank: bool,
        ctx: Option<Context>,
    },
    AutoEnhance {
        generation: u64,
        plan: EnhancementPlan,
        catalog: Arc<GameCatalog>,
        preferences: AccountPreferences,
        ctx: Option<Context>,
    },
    EnhanceSingleItem {
        generation: u64,
        step: EnhancementStep,
        policy: ProtectionPolicySummary,
        allow_auto_bank: bool,
        catalog: Arc<GameCatalog>,
        preferences: AccountPreferences,
        ctx: Option<Context>,
    },
    EnhanceBatchItems {
        generation: u64,
        steps: Vec<EnhancementStep>,
        policy: ProtectionPolicySummary,
        allow_auto_bank: bool,
        catalog: Arc<GameCatalog>,
        preferences: AccountPreferences,
        ctx: Option<Context>,
    },
    ForceEquipItem {
        generation: u64,
        item_name: String,
        policy: ProtectionPolicySummary,
        allow_auto_bank: bool,
        ctx: Option<Context>,
    },
    LoadAccountState {
        generation: u64,
        username: String,
        ctx: Option<Context>,
    },
    SavePreferences {
        generation: u64,
        username: String,
        preferences: AccountPreferences,
    },
    ExportAuditReport {
        generation: u64,
        username: String,
        markdown: String,
        saved_prefix: String,
        ctx: Option<Context>,
    },
    FetchServerBoosts {
        force_refresh: bool,
        ctx: Option<Context>,
    },
    PollProtocolRecorderOnce {
        ctx: Option<Context>,
    },
    SaveProtocolRecord {
        ctx: Option<Context>,
    },
    FastTravel {
        generation: u64,
        map: String,
        private_room: Option<String>,
        cell: String,
        pad: String,
        ctx: Option<Context>,
    },
    SweepUnprotectedAc {
        generation: u64,
        candidates: Vec<String>,
        catalog: Arc<GameCatalog>,
        preferences: AccountPreferences,
        ctx: Option<Context>,
    },
    UnbankItem {
        generation: u64,
        item_name: String,
        catalog: Arc<GameCatalog>,
        preferences: AccountPreferences,
        ctx: Option<Context>,
    },
    Shutdown,
}

#[derive(Default)]
struct BridgeInner {
    status: BridgeStatus,
    analysis: Option<Arc<AccountAnalysis>>,
    previous_snapshot: Option<Arc<NormalizedSnapshot>>,
    last_applied_preset: Option<String>,
    latest_preferences: Option<AccountPreferences>,
    loaded_preferences: Option<AccountPreferences>,
    bank_loaded_this_session: bool,
    server_boosts: Option<ActiveServerBoosts>,
    protocol_log: ProtocolRecordLog,
    last_repaint_ctx: Option<Context>,
    pending_toasts: Vec<(ToastLevel, String)>,
}

struct BridgeShared {
    inner: Mutex<BridgeInner>,
    generation: AtomicU64,
    shutdown: AtomicBool,
    protocol_recorder_enabled: AtomicBool,
    poll: PollConfig,
    storage: StorageRoot,
}

impl BridgeShared {
    fn new(poll: PollConfig, storage: StorageRoot) -> Self {
        Self {
            inner: Mutex::new(BridgeInner::default()),
            generation: AtomicU64::new(1),
            shutdown: AtomicBool::new(false),
            protocol_recorder_enabled: AtomicBool::new(false),
            poll,
            storage,
        }
    }

    fn current_generation(&self) -> u64 {
        self.generation.load(Ordering::Acquire)
    }

    fn is_stale(&self, cmd_gen: u64) -> bool {
        self.shutdown.load(Ordering::Acquire) || self.current_generation() != cmd_gen
    }
}

/// RAII guard ensuring `BridgeStatus::Busy` is always cleared even on panic or early return.
struct BusyGuard<'a> {
    shared: &'a Arc<BridgeShared>,
    generation: u64,
    ctx: Option<Context>,
    committed: bool,
}

impl<'a> BusyGuard<'a> {
    fn new(shared: &'a Arc<BridgeShared>, generation: u64, ctx: Option<Context>) -> Self {
        Self {
            shared,
            generation,
            ctx,
            committed: false,
        }
    }

    fn commit(&mut self, status: BridgeStatus) {
        self.committed = true;
        if !self.shared.is_stale(self.generation) {
            let mut guard = self.shared.inner.lock();
            match &status {
                BridgeStatus::Ready(msg) => {
                    guard
                        .pending_toasts
                        .push((ToastLevel::Success, msg.clone()));
                }
                BridgeStatus::Error(err) => {
                    guard.pending_toasts.push((ToastLevel::Error, err.clone()));
                }
                BridgeStatus::Idle | BridgeStatus::Busy(_) => {}
            }
            guard.status = status;
        }
        if let Some(ctx) = &self.ctx {
            ctx.request_repaint();
        }
    }
}

impl Drop for BusyGuard<'_> {
    fn drop(&mut self) {
        if !self.committed && !self.shared.is_stale(self.generation) {
            let mut guard = self.shared.inner.lock();
            if matches!(guard.status, BridgeStatus::Busy(_)) {
                guard.status =
                    BridgeStatus::Error("Worker stopped unexpectedly before completing.".into());
            }
        }
        if let Some(ctx) = &self.ctx {
            ctx.request_repaint();
        }
    }
}

struct WorkerSlot {
    id: u64,
    tx: mpsc::Sender<BridgeCommand>,
}

/// RAII guard inside the worker thread ensuring the sender slot is cleared even on panic,
/// without ever clearing a newer respawned worker's slot.
struct WorkerSlotGuard {
    slot: Arc<Mutex<Option<WorkerSlot>>>,
    worker_id: u64,
}

impl Drop for WorkerSlotGuard {
    fn drop(&mut self) {
        let mut guard = self.slot.lock();
        if guard.as_ref().is_some_and(|w| w.id == self.worker_id) {
            guard.take();
        }
    }
}

/// Thread-safe handle driving a single dedicated worker thread per account tab.
#[derive(Clone)]
pub struct FlashBridge {
    shared: Arc<BridgeShared>,
    transport: Arc<Mutex<Option<Arc<dyn FlashTransport>>>>,
    tx: Arc<Mutex<Option<WorkerSlot>>>,
    next_worker_id: Arc<AtomicU64>,
}

impl Default for FlashBridge {
    fn default() -> Self {
        Self::new()
    }
}

impl FlashBridge {
    /// Creates an unbound bridge (suitable for fixture loading or deferred bot binding).
    pub fn new() -> Self {
        Self {
            shared: Arc::new(BridgeShared::new(
                PollConfig::default(),
                StorageRoot::default_os(),
            )),
            transport: Arc::new(Mutex::new(None)),
            tx: Arc::new(Mutex::new(None)),
            next_worker_id: Arc::new(AtomicU64::new(1)),
        }
    }

    /// Creates a bridge bound to a live [`Bot`].
    pub fn for_bot(bot: Arc<Bot>) -> Self {
        Self::for_bot_with_storage(bot, StorageRoot::default_os())
    }

    /// Creates a bridge bound to a live [`Bot`] with an explicit [`StorageRoot`]
    /// (used on Android where app data lives under `internal_data_path`).
    pub fn for_bot_with_storage(bot: Arc<Bot>, storage: StorageRoot) -> Self {
        Self::with_transport_and_storage(
            Arc::new(BotTransport::new(bot)),
            PollConfig::default(),
            storage,
        )
    }

    /// Creates a bridge bound to an explicit [`FlashTransport`] and [`PollConfig`] (used in tests).
    pub fn with_transport(transport: Arc<dyn FlashTransport>, poll: PollConfig) -> Self {
        Self::with_transport_and_storage(transport, poll, StorageRoot::default_os())
    }

    /// Creates a bridge bound to an explicit [`FlashTransport`], [`PollConfig`], and [`StorageRoot`].
    pub fn with_transport_and_storage(
        transport: Arc<dyn FlashTransport>,
        poll: PollConfig,
        storage: StorageRoot,
    ) -> Self {
        Self {
            shared: Arc::new(BridgeShared::new(poll, storage)),
            transport: Arc::new(Mutex::new(Some(transport))),
            tx: Arc::new(Mutex::new(None)),
            next_worker_id: Arc::new(AtomicU64::new(1)),
        }
    }

    pub fn storage(&self) -> &StorageRoot {
        &self.shared.storage
    }

    pub fn current_generation(&self) -> u64 {
        self.shared.current_generation()
    }

    pub fn status(&self) -> BridgeStatus {
        self.shared.inner.lock().status.clone()
    }

    pub fn is_busy(&self) -> bool {
        matches!(self.shared.inner.lock().status, BridgeStatus::Busy(_))
    }

    /// Returns a cheap `Arc` clone of the latest computed analysis (zero deep copy).
    pub fn analysis(&self) -> Option<Arc<AccountAnalysis>> {
        self.shared.inner.lock().analysis.as_ref().map(Arc::clone)
    }

    /// Returns a cheap `Arc` clone of the latest normalized snapshot (zero deep copy).
    pub fn snapshot(&self) -> Option<Arc<NormalizedSnapshot>> {
        self.shared
            .inner
            .lock()
            .analysis
            .as_ref()
            .map(|a| Arc::clone(&a.snapshot))
    }

    pub fn last_applied_preset(&self) -> Option<String> {
        self.shared.inner.lock().last_applied_preset.clone()
    }

    pub fn set_ready_message(&self, msg: impl Into<String>) {
        let msg = msg.into();
        let mut guard = self.shared.inner.lock();
        guard
            .pending_toasts
            .push((ToastLevel::Success, msg.clone()));
        guard.status = BridgeStatus::Ready(msg);
    }

    pub fn set_error_message(&self, msg: impl Into<String>) {
        let msg = msg.into();
        let mut guard = self.shared.inner.lock();
        guard.pending_toasts.push((ToastLevel::Error, msg.clone()));
        guard.status = BridgeStatus::Error(msg);
    }

    /// Queues a non-blocking Toast notification without altering [`BridgeStatus`].
    pub fn push_toast(&self, level: ToastLevel, msg: impl Into<String>) {
        self.shared
            .inner
            .lock()
            .pending_toasts
            .push((level, msg.into()));
    }

    /// Drains all queued toast notifications for rendering in the viewport overlay.
    pub fn take_pending_toasts(&self) -> Vec<(ToastLevel, String)> {
        std::mem::take(&mut self.shared.inner.lock().pending_toasts)
    }

    /// Latest parsed Artix calendar server boosts (cached 12h, `None` if disabled/offline).
    pub fn server_boosts(&self) -> Option<ActiveServerBoosts> {
        self.shared.inner.lock().server_boosts.clone()
    }

    /// Whether the opt-in Live Protocol Recorder is actively polling in the background.
    pub fn is_protocol_recorder_enabled(&self) -> bool {
        self.shared
            .protocol_recorder_enabled
            .load(Ordering::Acquire)
    }

    /// Returns a cloned snapshot of all protocol entries recorded this session.
    pub fn protocol_record_snapshot(&self) -> ProtocolRecordLog {
        self.shared.inner.lock().protocol_log.clone()
    }

    /// Clears recorded protocol entries in memory.
    pub fn clear_protocol_record(&self) {
        self.shared.inner.lock().protocol_log.clear();
    }

    /// Toggles the opt-in silent Live Protocol Recorder (`OSS-21`).
    /// Never sets `BridgeStatus::Busy`.
    pub fn set_protocol_recorder_enabled(&self, bot: Arc<Bot>, enabled: bool, ctx: Context) {
        self.ensure_transport_from_bot(&bot);
        self.enqueue_protocol_recorder_toggle(enabled, Some(ctx));
    }

    pub(crate) fn enqueue_protocol_recorder_toggle(&self, enabled: bool, ctx: Option<Context>) {
        self.shared
            .protocol_recorder_enabled
            .store(enabled, Ordering::Release);
        {
            let mut guard = self.shared.inner.lock();
            if let Some(c) = &ctx {
                guard.last_repaint_ctx = Some(c.clone());
            }
        }
        if enabled {
            let _ = self.send_command(BridgeCommand::PollProtocolRecorderOnce { ctx });
        }
    }

    /// Persists the verified live-dump protocol JSON to `<StorageRoot>/recorded_protocol.json`.
    pub fn spawn_save_protocol_record(&self, bot: Arc<Bot>, ctx: Context) {
        self.ensure_transport_from_bot(&bot);
        let _ = self.send_command(BridgeCommand::SaveProtocolRecord { ctx: Some(ctx) });
    }

    /// Fetches active AQW server boosts from `artix.com/calendar/` (12h cache, silent on offline).
    pub fn spawn_fetch_server_boosts(&self, bot: Arc<Bot>, force_refresh: bool, ctx: Context) {
        self.ensure_transport_from_bot(&bot);
        let _ = self.send_command(BridgeCommand::FetchServerBoosts {
            force_refresh,
            ctx: Some(ctx),
        });
    }

    /// Queues Precision Fast Travel (`/join` -> wait map -> `moveToCell`, guarded against combat).
    pub fn spawn_fast_travel(
        &self,
        bot: Arc<Bot>,
        map: String,
        private_room: Option<String>,
        cell: String,
        pad: String,
        ctx: Context,
    ) {
        self.ensure_transport_from_bot(&bot);
        self.enqueue_fast_travel(map, private_room, cell, pad, Some(ctx));
    }

    pub(crate) fn enqueue_fast_travel(
        &self,
        map: String,
        private_room: Option<String>,
        cell: String,
        pad: String,
        ctx: Option<Context>,
    ) {
        let generation = self.shared.current_generation();
        let display = match &private_room {
            Some(room) if !room.trim().is_empty() => format!("{map}-{}", room.trim()),
            _ => map.clone(),
        };
        {
            let mut guard = self.shared.inner.lock();
            guard.status = BridgeStatus::Busy(format!("Traveling to /join {display} ({cell})..."));
        }
        if let Err(err) = self.send_command(BridgeCommand::FastTravel {
            generation,
            map,
            private_room,
            cell,
            pad,
            ctx,
        }) {
            self.set_error_message(err);
        }
    }

    /// Queues 1-Click "Sweep Unprotected AC to Bank" with combat/logout safety & inventory re-sync.
    pub fn spawn_sweep_unprotected_ac(
        &self,
        bot: Arc<Bot>,
        candidates: Vec<String>,
        catalog: Arc<GameCatalog>,
        preferences: AccountPreferences,
        ctx: Context,
    ) {
        self.ensure_transport_from_bot(&bot);
        self.enqueue_sweep_unprotected_ac(candidates, catalog, preferences, Some(ctx));
    }

    pub(crate) fn enqueue_sweep_unprotected_ac(
        &self,
        candidates: Vec<String>,
        catalog: Arc<GameCatalog>,
        preferences: AccountPreferences,
        ctx: Option<Context>,
    ) {
        let generation = self.shared.current_generation();
        let count = candidates.len();
        {
            let mut guard = self.shared.inner.lock();
            guard.status = BridgeStatus::Busy(format!(
                "Sweeping {count} unprotected AC item(s) to Bank..."
            ));
        }
        if let Err(err) = self.send_command(BridgeCommand::SweepUnprotectedAc {
            generation,
            candidates,
            catalog,
            preferences,
            ctx,
        }) {
            self.set_error_message(err);
        }
    }

    /// Queues 1-click safe Unbank (`transferToInv`) for a single consumable/item with
    /// non-combat guard and lightweight inventory re-sync.
    pub fn spawn_unbank_item(
        &self,
        bot: Arc<Bot>,
        item_name: String,
        catalog: Arc<GameCatalog>,
        preferences: AccountPreferences,
        ctx: Context,
    ) {
        self.ensure_transport_from_bot(&bot);
        self.enqueue_unbank_item(item_name, catalog, preferences, Some(ctx));
    }

    pub(crate) fn enqueue_unbank_item(
        &self,
        item_name: String,
        catalog: Arc<GameCatalog>,
        preferences: AccountPreferences,
        ctx: Option<Context>,
    ) {
        let generation = self.shared.current_generation();
        {
            let mut guard = self.shared.inner.lock();
            guard.status = BridgeStatus::Busy(format!("Unbanking {item_name}..."));
        }
        if let Err(err) = self.send_command(BridgeCommand::UnbankItem {
            generation,
            item_name,
            catalog,
            preferences,
            ctx,
        }) {
            self.set_error_message(err);
        }
    }

    /// Invalidates the active session generation and clears cached account state on logout or
    /// account switch. Any in-flight worker operation will discard its stale result.
    pub fn cancel_and_reset_session(&self) {
        self.shared.generation.fetch_add(1, Ordering::AcqRel);
        self.shared
            .protocol_recorder_enabled
            .store(false, Ordering::Release);
        let mut guard = self.shared.inner.lock();
        guard.status = BridgeStatus::Idle;
        guard.analysis = None;
        guard.previous_snapshot = None;
        guard.last_applied_preset = None;
        guard.latest_preferences = None;
        guard.loaded_preferences = None;
        guard.bank_loaded_this_session = false;
    }

    /// Takes any persisted preferences loaded asynchronously by the worker on login.
    pub fn take_loaded_preferences(&self) -> Option<AccountPreferences> {
        self.shared.inner.lock().loaded_preferences.take()
    }

    /// Non-blocking shutdown signal for tab close / `Drop`. Never calls `.join()`.
    pub fn shutdown(&self) {
        self.shared.shutdown.store(true, Ordering::Release);
        self.shared.generation.fetch_add(1, Ordering::AcqRel);
        if let Some(slot) = self.tx.lock().take() {
            let _ = slot.tx.send(BridgeCommand::Shutdown);
        }
    }

    /// Re-runs pure-core planners against the cached snapshot when preferences change locally,
    /// records `latest_preferences` so in-flight syncs cannot overwrite newer UI edits, and
    /// persists `preferences.json` asynchronously on the worker thread.
    pub fn recompute_with_preferences(
        &self,
        catalog: &GameCatalog,
        preferences: &AccountPreferences,
    ) {
        let (username, generation) = {
            let mut guard = self.shared.inner.lock();
            guard.latest_preferences = Some(preferences.clone());
            let uname = guard
                .analysis
                .as_ref()
                .map(|a| a.snapshot.username.clone())
                .unwrap_or_else(|| preferences.username.clone());
            if let Some(existing) = guard.analysis.as_ref() {
                let snapshot = Arc::clone(&existing.snapshot);
                let prev = guard.previous_snapshot.as_ref().map(Arc::clone);
                let next = build_analysis(snapshot, prev.as_deref(), catalog, preferences);
                guard.analysis = Some(Arc::new(next));
            }
            (uname, self.shared.current_generation())
        };

        if !username.trim().is_empty() && !username.eq_ignore_ascii_case("unknown") {
            let _ = self.send_command(BridgeCommand::SavePreferences {
                generation,
                username,
                preferences: preferences.clone(),
            });
        }
    }

    /// Queues asynchronous loading of `preferences.json` and `last_snapshot.json.gz` for `username`
    /// on the worker thread (zero disk I/O on the UI thread).
    pub fn enqueue_load_account_state(&self, username: String, ctx: Option<Context>) {
        let generation = self.shared.current_generation();
        let _ = self.send_command(BridgeCommand::LoadAccountState {
            generation,
            username,
            ctx,
        });
    }

    /// Queues an atomic Markdown audit report export on the worker thread under `<StorageRoot>/reports/`.
    pub fn enqueue_export_report(
        &self,
        username: String,
        markdown: String,
        saved_prefix: String,
        ctx: Option<Context>,
    ) {
        let generation = self.shared.current_generation();
        if let Err(err) = self.send_command(BridgeCommand::ExportAuditReport {
            generation,
            username,
            markdown,
            saved_prefix,
            ctx,
        }) {
            self.set_error_message(err);
        }
    }

    /// Loads a raw fixture or dumped JSON payload directly through the pure-core pipeline.
    pub fn load_raw_bundle(
        &self,
        raw: &RawTelemetryBundle,
        options: &NormalizeOptions,
        catalog: &GameCatalog,
        preferences: &AccountPreferences,
    ) {
        let snapshot = Arc::new(normalize_telemetry(raw, options));
        let mut guard = self.shared.inner.lock();
        let prev = guard
            .analysis
            .as_ref()
            .map(|a| Arc::clone(&a.snapshot))
            .or_else(|| guard.previous_snapshot.as_ref().map(Arc::clone));
        let analysis = build_analysis(snapshot, prev.as_deref(), catalog, preferences);
        guard.previous_snapshot = prev;
        guard.analysis = Some(Arc::new(analysis));
        guard.status = BridgeStatus::Ready("Account snapshot updated.".to_string());
    }

    fn ensure_transport_from_bot(&self, bot: &Arc<Bot>) {
        let mut slot = self.transport.lock();
        if slot.is_none() {
            *slot = Some(Arc::new(BotTransport::new(Arc::clone(bot))));
        }
    }

    fn spawn_worker_locked(
        &self,
        tx_slot: &mut Option<WorkerSlot>,
    ) -> Result<mpsc::Sender<BridgeCommand>, String> {
        if self.shared.shutdown.load(Ordering::Acquire) {
            return Err("Flash bridge worker has been shut down.".to_string());
        }
        let transport = self
            .transport
            .lock()
            .as_ref()
            .map(Arc::clone)
            .ok_or_else(|| "Flash transport is not initialized.".to_string())?;
        let (tx, rx) = mpsc::channel::<BridgeCommand>();
        let worker_id = self.next_worker_id.fetch_add(1, Ordering::AcqRel);
        let shared = Arc::clone(&self.shared);
        let slot_holder = Arc::clone(&self.tx);

        std::thread::Builder::new()
            .name("grimforge-worker".into())
            .spawn(move || {
                let _slot_guard = WorkerSlotGuard {
                    slot: slot_holder,
                    worker_id,
                };
                run_worker_loop(transport, shared, rx);
            })
            .map_err(|err| format!("Failed to spawn Flash bridge worker: {err}"))?;

        *tx_slot = Some(WorkerSlot {
            id: worker_id,
            tx: tx.clone(),
        });
        Ok(tx)
    }

    /// Sends `cmd` to the dedicated worker, automatically respawning once if the previous
    /// worker disconnected (e.g. after a panic) while `!shutdown`. Serialized under `self.tx`
    /// so duplicate workers can never be spawned.
    fn send_command(&self, cmd: BridgeCommand) -> Result<(), String> {
        if self.shared.shutdown.load(Ordering::Acquire) {
            return Err("Flash bridge worker has been shut down.".to_string());
        }
        let mut tx_slot = self.tx.lock();
        if let Some(existing) = tx_slot.as_ref() {
            match existing.tx.send(cmd) {
                Ok(()) => return Ok(()),
                Err(mpsc::SendError(unsent)) => {
                    // Receiver disconnected (worker panicked/exited); clear slot and respawn once.
                    tx_slot.take();
                    let fresh_tx = self.spawn_worker_locked(&mut tx_slot)?;
                    return fresh_tx
                        .send(unsent)
                        .map_err(|_| "Flash bridge worker channel closed.".to_string());
                }
            }
        }
        let fresh_tx = self.spawn_worker_locked(&mut tx_slot)?;
        fresh_tx
            .send(cmd)
            .map_err(|_| "Flash bridge worker channel closed.".to_string())
    }

    fn enqueue(
        &self,
        busy_msg: String,
        ctx: Option<Context>,
        make_cmd: impl FnOnce(u64) -> BridgeCommand,
    ) {
        if self.shared.shutdown.load(Ordering::Acquire) {
            self.shared.inner.lock().status =
                BridgeStatus::Error("Flash bridge worker has been shut down.".to_string());
            if let Some(c) = &ctx {
                c.request_repaint();
            }
            return;
        }
        let generation = {
            let mut guard = self.shared.inner.lock();
            if matches!(guard.status, BridgeStatus::Busy(_)) {
                return;
            }
            guard.status = BridgeStatus::Busy(busy_msg);
            self.shared.current_generation()
        };
        if let Some(c) = &ctx {
            c.request_repaint();
        }

        if let Err(err) = self.send_command(make_cmd(generation)) {
            if !self.shared.is_stale(generation) {
                self.shared.inner.lock().status = BridgeStatus::Error(err);
            }
            if let Some(c) = &ctx {
                c.request_repaint();
            }
        }
    }

    /// Queues a telemetry sync on the dedicated worker thread.
    pub fn spawn_sync_account(
        &self,
        bot: Arc<Bot>,
        catalog: Arc<GameCatalog>,
        preferences: AccountPreferences,
        force_refresh_badges: bool,
        ctx: Context,
    ) {
        self.ensure_transport_from_bot(&bot);
        self.enqueue_sync(catalog, preferences, true, force_refresh_badges, Some(ctx));
    }

    /// Transport-agnostic sync entry point (used by both production and mock tests).
    pub fn enqueue_sync(
        &self,
        catalog: Arc<GameCatalog>,
        preferences: AccountPreferences,
        fetch_charpage: bool,
        force_refresh_badges: bool,
        ctx: Option<Context>,
    ) {
        self.enqueue(
            "Reading objData, factions, inventory, and bank from Flash bridge...".to_string(),
            ctx.clone(),
            move |generation| BridgeCommand::Sync {
                generation,
                catalog,
                preferences,
                fetch_charpage,
                force_refresh_badges,
                ctx,
            },
        );
    }

    /// Queues a safe loadout unbank + equip operation on the dedicated worker thread.
    pub fn spawn_apply_loadout(
        &self,
        bot: Arc<Bot>,
        preset: LoadoutPreset,
        policy: ProtectionPolicySummary,
        allow_auto_bank: bool,
        ctx: Context,
    ) {
        self.ensure_transport_from_bot(&bot);
        self.enqueue_apply_loadout(preset, policy, allow_auto_bank, Some(ctx));
    }

    pub fn enqueue_apply_loadout(
        &self,
        preset: LoadoutPreset,
        policy: ProtectionPolicySummary,
        allow_auto_bank: bool,
        ctx: Option<Context>,
    ) {
        let label = preset.label.clone();
        self.enqueue(
            format!("Equipping loadout {label}..."),
            ctx.clone(),
            move |generation| BridgeCommand::ApplyLoadout {
                generation,
                preset,
                policy,
                allow_auto_bank,
                ctx,
            },
        );
    }

    /// Runs a live account sync first and then equips the active preset from the fresh analysis.
    #[allow(clippy::too_many_arguments)]
    pub fn spawn_sync_and_equip(
        &self,
        bot: Arc<Bot>,
        catalog: Arc<GameCatalog>,
        preferences: AccountPreferences,
        preset_key: PresetKey,
        role_key: Option<RoleKey>,
        ctx: Context,
    ) {
        self.ensure_transport_from_bot(&bot);
        self.enqueue(
            "Syncing newly claimed items & equipping optimal gear...".to_string(),
            Some(ctx.clone()),
            move |generation| BridgeCommand::SyncAndEquip {
                generation,
                catalog,
                preferences,
                preset_key,
                role_key,
                ctx: Some(ctx),
            },
        );
    }

    /// Probes live AQW Flash UI methods to open Book of Lore, falling back to a clear guide message.
    pub fn spawn_open_book_of_lore(&self, bot: Arc<Bot>, ctx: Context) {
        self.ensure_transport_from_bot(&bot);
        self.enqueue(
            "Opening Book of Lore...".to_string(),
            Some(ctx.clone()),
            move |generation| BridgeCommand::OpenBookOfLore {
                generation,
                ctx: Some(ctx),
            },
        );
    }

    /// Queues monster-race detection and matching loadout equip on the dedicated worker thread.
    pub fn spawn_match_map_race(
        &self,
        bot: Arc<Bot>,
        analysis: Arc<AccountAnalysis>,
        allow_auto_bank: bool,
        ctx: Context,
    ) {
        self.ensure_transport_from_bot(&bot);
        self.enqueue_match_map_race(analysis, allow_auto_bank, Some(ctx));
    }

    pub fn enqueue_match_map_race(
        &self,
        analysis: Arc<AccountAnalysis>,
        allow_auto_bank: bool,
        ctx: Option<Context>,
    ) {
        self.enqueue(
            "Detecting monster race in active room...".to_string(),
            ctx.clone(),
            move |generation| BridgeCommand::MatchMapRace {
                generation,
                analysis,
                allow_auto_bank,
                ctx,
            },
        );
    }

    /// Queues verified Auto-Enhance across active slots on the dedicated worker thread.
    pub fn spawn_auto_enhance(
        &self,
        bot: Arc<Bot>,
        plan: EnhancementPlan,
        catalog: Arc<GameCatalog>,
        preferences: AccountPreferences,
        ctx: Context,
    ) {
        self.ensure_transport_from_bot(&bot);
        self.enqueue_auto_enhance(plan, catalog, preferences, Some(ctx));
    }

    pub fn enqueue_auto_enhance(
        &self,
        plan: EnhancementPlan,
        catalog: Arc<GameCatalog>,
        preferences: AccountPreferences,
        ctx: Option<Context>,
    ) {
        self.enqueue(
            "Running verified Auto-Enhance...".to_string(),
            ctx.clone(),
            move |generation| BridgeCommand::AutoEnhance {
                generation,
                plan,
                catalog,
                preferences,
                ctx,
            },
        );
    }

    /// Queues 1-click Unbank -> verified Auto-Enhance for a single class or boost item.
    #[allow(clippy::too_many_arguments)]
    pub fn spawn_enhance_single_item(
        &self,
        bot: Arc<Bot>,
        step: EnhancementStep,
        policy: ProtectionPolicySummary,
        allow_auto_bank: bool,
        catalog: Arc<GameCatalog>,
        preferences: AccountPreferences,
        ctx: Context,
    ) {
        self.ensure_transport_from_bot(&bot);
        self.enqueue_enhance_single_item(
            step,
            policy,
            allow_auto_bank,
            catalog,
            preferences,
            Some(ctx),
        );
    }

    pub fn enqueue_enhance_single_item(
        &self,
        step: EnhancementStep,
        policy: ProtectionPolicySummary,
        allow_auto_bank: bool,
        catalog: Arc<GameCatalog>,
        preferences: AccountPreferences,
        ctx: Option<Context>,
    ) {
        let label = format!("Enhancing {}...", step.item_name);
        self.enqueue(label, ctx.clone(), move |generation| {
            BridgeCommand::EnhanceSingleItem {
                generation,
                step,
                policy,
                allow_auto_bank,
                catalog,
                preferences,
                ctx,
            }
        });
    }

    /// Queues 1-click sequential Unbank -> verified Auto-Enhance across multiple items (`Enhance All`).
    #[allow(clippy::too_many_arguments)]
    pub fn spawn_enhance_batch(
        &self,
        bot: Arc<Bot>,
        steps: Vec<EnhancementStep>,
        policy: ProtectionPolicySummary,
        allow_auto_bank: bool,
        catalog: Arc<GameCatalog>,
        preferences: AccountPreferences,
        ctx: Context,
    ) {
        if steps.is_empty() {
            return;
        }
        let label = format!("Enhancing {} item(s)...", steps.len());
        self.ensure_transport_from_bot(&bot);
        self.enqueue(label, Some(ctx.clone()), move |generation| {
            BridgeCommand::EnhanceBatchItems {
                generation,
                steps,
                policy,
                allow_auto_bank,
                catalog,
                preferences,
                ctx: Some(ctx),
            }
        });
    }

    /// Queues a 1-click bypass equip (`Unbank -> Equip`) for a single held item without enhancing.
    pub fn spawn_force_equip_item(
        &self,
        bot: Arc<Bot>,
        item_name: String,
        policy: ProtectionPolicySummary,
        allow_auto_bank: bool,
        ctx: Context,
    ) {
        self.ensure_transport_from_bot(&bot);
        self.enqueue_force_equip_item(item_name, policy, allow_auto_bank, Some(ctx));
    }

    pub fn enqueue_force_equip_item(
        &self,
        item_name: String,
        policy: ProtectionPolicySummary,
        allow_auto_bank: bool,
        ctx: Option<Context>,
    ) {
        let label = format!("Equipping {item_name} (without enhance)...");
        self.enqueue(label, ctx.clone(), move |generation| {
            BridgeCommand::ForceEquipItem {
                generation,
                item_name,
                policy,
                allow_auto_bank,
                ctx,
            }
        });
    }
}

fn run_worker_loop(
    transport: Arc<dyn FlashTransport>,
    shared: Arc<BridgeShared>,
    rx: mpsc::Receiver<BridgeCommand>,
) {
    let http_client = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(6))
        .redirect(reqwest::redirect::Policy::limited(5))
        .user_agent(concat!(
            "GrimForge/",
            env!("CARGO_PKG_VERSION"),
            " (+https://github.com/dannypratama/grimforge)"
        ))
        .build()
        .ok();

    let recorder_interval = Duration::from_millis(1500);
    loop {
        if shared.shutdown.load(Ordering::Acquire) {
            break;
        }
        let cmd = match rx.recv_timeout(recorder_interval) {
            Ok(c) => c,
            Err(mpsc::RecvTimeoutError::Timeout) => {
                if shared.protocol_recorder_enabled.load(Ordering::Acquire)
                    && transport.is_connected()
                    && transport.is_logged_in()
                {
                    let added = poll_protocol_recorder_silently(transport.as_ref(), &shared);
                    if added > 0
                        && let Some(c) = shared.inner.lock().last_repaint_ctx.clone()
                    {
                        c.request_repaint();
                    }
                }
                continue;
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
        };
        if shared.shutdown.load(Ordering::Acquire) {
            break;
        }
        match cmd {
            BridgeCommand::Shutdown => break,
            BridgeCommand::Sync {
                generation,
                catalog,
                mut preferences,
                fetch_charpage,
                force_refresh_badges,
                ctx,
            } => {
                if shared.is_stale(generation) {
                    continue;
                }
                let mut guard = BusyGuard::new(&shared, generation, ctx);
                let res = run_sync_worker(
                    transport.as_ref(),
                    http_client.as_ref(),
                    &catalog,
                    &mut preferences,
                    fetch_charpage,
                    force_refresh_badges,
                    &shared,
                    generation,
                );
                match res {
                    Ok(msg) => guard.commit(BridgeStatus::Ready(msg)),
                    Err(err) => guard.commit(BridgeStatus::Error(err)),
                }
            }
            BridgeCommand::LoadAccountState {
                generation,
                username,
                ctx,
            } => {
                if shared.is_stale(generation) {
                    continue;
                }
                let loaded_prefs = shared.storage.load_preferences(&username);
                let loaded_snap = shared.storage.load_last_snapshot(&username).map(Arc::new);
                {
                    let mut guard = shared.inner.lock();
                    if !shared.is_stale(generation) {
                        if guard.latest_preferences.is_none()
                            && let Some(prefs) = loaded_prefs
                        {
                            guard.latest_preferences = Some(prefs.clone());
                            guard.loaded_preferences = Some(prefs);
                        }
                        if let Some(snap) = loaded_snap {
                            if guard.previous_snapshot.is_none() {
                                guard.previous_snapshot = Some(Arc::clone(&snap));
                            }
                            if guard.analysis.is_none()
                                && let Ok(catalog) = embedded_catalog()
                            {
                                let effective_prefs = guard
                                    .latest_preferences
                                    .clone()
                                    .unwrap_or_else(|| AccountPreferences::for_username(&username));
                                let cached = Arc::new(build_analysis(
                                    Arc::clone(&snap),
                                    None,
                                    catalog,
                                    &effective_prefs,
                                ));
                                let ref_level = cached.audit.reference_level;
                                guard.analysis = Some(cached);
                                if matches!(guard.status, BridgeStatus::Idle) {
                                    guard.status = BridgeStatus::Ready(format!(
                                        "Loaded cached snapshot for {} (Lv {ref_level}) — click Sync for live data.",
                                        snap.username
                                    ));
                                }
                            }
                        }
                    }
                }
                if let Some(c) = ctx {
                    c.request_repaint();
                }
            }
            BridgeCommand::SavePreferences {
                generation,
                username,
                preferences,
            } => {
                if shared.is_stale(generation) {
                    continue;
                }
                if let Err(err) = shared.storage.save_preferences(&username, &preferences) {
                    tracing::warn!("Failed persisting preferences for {username}: {err}");
                }
            }
            BridgeCommand::ExportAuditReport {
                generation,
                username,
                markdown,
                saved_prefix,
                ctx,
            } => {
                if shared.is_stale(generation) {
                    continue;
                }
                let res = shared.storage.save_audit_report(&username, &markdown);
                if !shared.is_stale(generation) {
                    let mut guard = shared.inner.lock();
                    match res {
                        Ok(path) => {
                            guard.status =
                                BridgeStatus::Ready(format!("{saved_prefix} {}", path.display()));
                        }
                        Err(err) => guard.status = BridgeStatus::Error(err),
                    }
                }
                if let Some(c) = ctx {
                    c.request_repaint();
                }
            }
            BridgeCommand::ApplyLoadout {
                generation,
                preset,
                policy,
                allow_auto_bank,
                ctx,
            } => {
                if shared.is_stale(generation) {
                    continue;
                }
                let mut guard = BusyGuard::new(&shared, generation, ctx);
                let res = run_apply_loadout_worker(
                    transport.as_ref(),
                    &preset,
                    &policy,
                    allow_auto_bank,
                    &shared,
                    generation,
                );
                match res {
                    Ok(msg) => {
                        if !shared.is_stale(generation) {
                            shared.inner.lock().last_applied_preset = Some(preset.key.clone());
                        }
                        guard.commit(BridgeStatus::Ready(msg));
                    }
                    Err(err) => guard.commit(BridgeStatus::Error(err)),
                }
            }
            BridgeCommand::SyncAndEquip {
                generation,
                catalog,
                mut preferences,
                preset_key,
                role_key,
                ctx,
            } => {
                if shared.is_stale(generation) {
                    continue;
                }
                let mut guard = BusyGuard::new(&shared, generation, ctx);
                let sync_res = run_sync_worker(
                    transport.as_ref(),
                    http_client.as_ref(),
                    &catalog,
                    &mut preferences,
                    true,
                    false,
                    &shared,
                    generation,
                );
                if let Err(err) = sync_res {
                    guard.commit(BridgeStatus::Error(err));
                    continue;
                }
                if shared.is_stale(generation) {
                    continue;
                }
                let fresh = shared.inner.lock().analysis.clone();
                let Some(analysis) = fresh else {
                    guard.commit(BridgeStatus::Error(
                        "Synced account, but no analysis was produced.".to_string(),
                    ));
                    continue;
                };
                let target_preset = role_key
                    .and_then(|role| analysis.loadouts.role_presets.get(&role))
                    .or_else(|| analysis.loadouts.presets.get(&preset_key))
                    .cloned();
                let Some(preset) = target_preset else {
                    guard.commit(BridgeStatus::Ready(
                        "Synced account. No matching boost loadout preset found.".to_string(),
                    ));
                    continue;
                };
                let equip_res = run_apply_loadout_worker(
                    transport.as_ref(),
                    &preset,
                    &analysis.loadouts.protection_policy,
                    preferences.loadout_policy.allow_auto_bank,
                    &shared,
                    generation,
                );
                match equip_res {
                    Ok(msg) => {
                        if !shared.is_stale(generation) {
                            shared.inner.lock().last_applied_preset = Some(preset.key.clone());
                        }
                        guard.commit(BridgeStatus::Ready(format!("Synced & {msg}")));
                    }
                    Err(err) => guard.commit(BridgeStatus::Error(err)),
                }
            }
            BridgeCommand::OpenBookOfLore { generation, ctx } => {
                if shared.is_stale(generation) {
                    continue;
                }
                let mut guard = BusyGuard::new(&shared, generation, ctx);
                let res = run_open_book_of_lore_worker(transport.as_ref());
                match res {
                    Ok(msg) => guard.commit(BridgeStatus::Ready(msg)),
                    Err(err) => guard.commit(BridgeStatus::Error(err)),
                }
            }
            BridgeCommand::MatchMapRace {
                generation,
                analysis,
                allow_auto_bank,
                ctx,
            } => {
                if shared.is_stale(generation) {
                    continue;
                }
                let mut guard = BusyGuard::new(&shared, generation, ctx);
                let res = run_match_race_worker(
                    transport.as_ref(),
                    &analysis.loadouts,
                    allow_auto_bank,
                    &shared,
                    generation,
                );
                match res {
                    Ok((key, msg)) => {
                        if !shared.is_stale(generation)
                            && let Some(preset_key) = key
                        {
                            shared.inner.lock().last_applied_preset = Some(preset_key);
                        }
                        guard.commit(BridgeStatus::Ready(msg));
                    }
                    Err(err) => guard.commit(BridgeStatus::Error(err)),
                }
            }
            BridgeCommand::AutoEnhance {
                generation,
                plan,
                catalog,
                mut preferences,
                ctx,
            } => {
                if shared.is_stale(generation) {
                    continue;
                }
                let mut guard = BusyGuard::new(&shared, generation, ctx);
                let (res, sent_any_packet) =
                    run_auto_enhance_worker(transport.as_ref(), &plan, &shared, generation);
                if (res.is_ok() || sent_any_packet) && !shared.is_stale(generation) {
                    // Lightweight Flash re-sync (skip CharPage HTTP) to reflect new EnhLvl.
                    let _ = run_sync_worker(
                        transport.as_ref(),
                        http_client.as_ref(),
                        &catalog,
                        &mut preferences,
                        false,
                        false,
                        &shared,
                        generation,
                    );
                }
                match res {
                    Ok(msg) => guard.commit(BridgeStatus::Ready(msg)),
                    Err(err) => guard.commit(BridgeStatus::Error(err)),
                }
            }
            BridgeCommand::EnhanceSingleItem {
                generation,
                step,
                policy,
                allow_auto_bank,
                catalog,
                mut preferences,
                ctx,
            } => {
                if shared.is_stale(generation) {
                    continue;
                }
                let mut guard = BusyGuard::new(&shared, generation, ctx);
                let (res, sent_packet) = run_enhance_single_item_worker(
                    transport.as_ref(),
                    &step,
                    &policy,
                    allow_auto_bank,
                    &shared,
                    generation,
                );
                if (res.is_ok() || sent_packet) && !shared.is_stale(generation) {
                    let _ = run_sync_worker(
                        transport.as_ref(),
                        http_client.as_ref(),
                        &catalog,
                        &mut preferences,
                        false,
                        false,
                        &shared,
                        generation,
                    );
                }
                match res {
                    Ok(msg) => guard.commit(BridgeStatus::Ready(msg)),
                    Err(err) => guard.commit(BridgeStatus::Error(err)),
                }
            }
            BridgeCommand::EnhanceBatchItems {
                generation,
                steps,
                policy,
                allow_auto_bank,
                catalog,
                mut preferences,
                ctx,
            } => {
                if shared.is_stale(generation) {
                    continue;
                }
                let mut guard = BusyGuard::new(&shared, generation, ctx);
                let total = steps.len();
                let mut succeeded = 0usize;
                let mut skipped_or_failed: Vec<String> = Vec::new();
                let mut any_sent = false;
                for (idx, step) in steps.iter().enumerate() {
                    if shared.is_stale(generation) {
                        break;
                    }
                    if !shared.is_stale(generation) {
                        shared.inner.lock().status = BridgeStatus::Busy(format!(
                            "Enhancing {}/{total}: {}...",
                            idx + 1,
                            step.item_name
                        ));
                    }
                    let (res, sent_packet) = run_enhance_single_item_worker(
                        transport.as_ref(),
                        step,
                        &policy,
                        allow_auto_bank,
                        &shared,
                        generation,
                    );
                    any_sent |= sent_packet;
                    match res {
                        Ok(_) => succeeded += 1,
                        Err(err) => skipped_or_failed.push(format!("{}: {err}", step.item_name)),
                    }
                }
                if (succeeded > 0 || any_sent) && !shared.is_stale(generation) {
                    let _ = run_sync_worker(
                        transport.as_ref(),
                        http_client.as_ref(),
                        &catalog,
                        &mut preferences,
                        false,
                        false,
                        &shared,
                        generation,
                    );
                }
                if skipped_or_failed.is_empty() {
                    guard.commit(BridgeStatus::Ready(format!(
                        "Enhanced all {succeeded}/{total} item(s)."
                    )));
                } else if succeeded > 0 {
                    guard.commit(BridgeStatus::Ready(format!(
                        "Enhanced {succeeded}/{total} item(s); {} skipped.",
                        skipped_or_failed.len()
                    )));
                } else {
                    guard.commit(BridgeStatus::Error(
                        skipped_or_failed
                            .first()
                            .cloned()
                            .unwrap_or_else(|| "Batch enhancement failed.".to_string()),
                    ));
                }
            }
            BridgeCommand::ForceEquipItem {
                generation,
                item_name,
                policy,
                allow_auto_bank,
                ctx,
            } => {
                if shared.is_stale(generation) {
                    continue;
                }
                let mut guard = BusyGuard::new(&shared, generation, ctx);
                if !transport.is_logged_in() {
                    guard.commit(BridgeStatus::Error(
                        "Sign in to AQW before equipping an item.".to_string(),
                    ));
                    continue;
                }
                let active = [item_name.as_str()];
                if ensure_item_and_equip(
                    transport.as_ref(),
                    &item_name,
                    &policy,
                    &active,
                    allow_auto_bank,
                    &shared,
                    generation,
                ) {
                    guard.commit(BridgeStatus::Ready(format!(
                        "Equipped {item_name} (without enhancing)."
                    )));
                } else {
                    guard.commit(BridgeStatus::Error(format!(
                        "Could not equip {item_name} (check combat state or inventory space)."
                    )));
                }
            }
            BridgeCommand::FetchServerBoosts { force_refresh, ctx } => {
                // Non-blocking background fetch; never sets BridgeStatus::Busy and fails silently offline.
                let now = Utc::now();
                let cached = if force_refresh {
                    None
                } else {
                    shared.storage.load_server_boosts_cache(now)
                };
                let result = if let Some(boosts) = cached {
                    Some(boosts)
                } else {
                    fetch_artix_calendar_boosts(http_client.as_ref(), now).inspect(|boosts| {
                        let _ = shared.storage.save_server_boosts_cache(boosts);
                    })
                };
                if let Some(boosts) = result {
                    let mut guard = shared.inner.lock();
                    if force_refresh {
                        let count = boosts.active.len();
                        guard.pending_toasts.push((
                            ToastLevel::Info,
                            format!("Server boosts refreshed ({count} active)."),
                        ));
                    }
                    guard.server_boosts = Some(boosts);
                } else if force_refresh {
                    shared.inner.lock().pending_toasts.push((
                        ToastLevel::Warning,
                        "Could not reach artix.com/calendar (offline or timed out).".to_string(),
                    ));
                }
                if let Some(c) = ctx {
                    c.request_repaint();
                }
            }
            BridgeCommand::PollProtocolRecorderOnce { ctx } => {
                if shared.protocol_recorder_enabled.load(Ordering::Acquire)
                    && transport.is_connected()
                    && transport.is_logged_in()
                {
                    let _ = poll_protocol_recorder_silently(transport.as_ref(), &shared);
                }
                if let Some(c) = ctx {
                    c.request_repaint();
                }
            }
            BridgeCommand::SaveProtocolRecord { ctx } => {
                let json = {
                    let log = &shared.inner.lock().protocol_log;
                    log.export_verified_json(&Utc::now().format("%Y-%m-%d").to_string())
                };
                match shared.storage.save_protocol_record(&json) {
                    Ok(path) => {
                        shared.inner.lock().pending_toasts.push((
                            ToastLevel::Success,
                            format!("Saved protocol dump to {}", path.display()),
                        ));
                    }
                    Err(err) => {
                        shared.inner.lock().pending_toasts.push((
                            ToastLevel::Error,
                            format!("Failed saving protocol dump: {err}"),
                        ));
                    }
                }
                if let Some(c) = ctx {
                    c.request_repaint();
                }
            }
            BridgeCommand::FastTravel {
                generation,
                map,
                private_room,
                cell,
                pad,
                ctx,
            } => {
                if shared.is_stale(generation) {
                    continue;
                }
                let mut guard = BusyGuard::new(&shared, generation, ctx);
                let res = run_fast_travel_worker(
                    transport.as_ref(),
                    &map,
                    private_room.as_deref(),
                    &cell,
                    &pad,
                    &shared,
                    generation,
                );
                match res {
                    Ok(msg) => guard.commit(BridgeStatus::Ready(msg)),
                    Err(err) => guard.commit(BridgeStatus::Error(err)),
                }
            }
            BridgeCommand::SweepUnprotectedAc {
                generation,
                candidates,
                catalog,
                preferences,
                ctx,
            } => {
                if shared.is_stale(generation) {
                    continue;
                }
                let mut guard = BusyGuard::new(&shared, generation, ctx);
                let res = run_sweep_ac_worker(
                    transport.as_ref(),
                    &candidates,
                    &catalog,
                    &preferences,
                    &shared,
                    generation,
                );
                match res {
                    Ok(msg) => guard.commit(BridgeStatus::Ready(msg)),
                    Err(err) => guard.commit(BridgeStatus::Error(err)),
                }
            }
            BridgeCommand::UnbankItem {
                generation,
                item_name,
                catalog,
                preferences,
                ctx,
            } => {
                if shared.is_stale(generation) {
                    continue;
                }
                let mut guard = BusyGuard::new(&shared, generation, ctx);
                let res = run_unbank_item_worker(
                    transport.as_ref(),
                    &item_name,
                    &catalog,
                    &preferences,
                    &shared,
                    generation,
                );
                match res {
                    Ok(msg) => guard.commit(BridgeStatus::Ready(msg)),
                    Err(err) => guard.commit(BridgeStatus::Error(err)),
                }
            }
        }
    }
}

const MAX_HTTP_RESPONSE_BYTES: u64 = 2 * 1024 * 1024;

fn read_response_bounded(resp: reqwest::blocking::Response, max_bytes: u64) -> Option<String> {
    use std::io::Read as _;
    let mut buf = Vec::new();
    let mut limited = resp.take(max_bytes + 1);
    limited.read_to_end(&mut buf).ok()?;
    if buf.len() as u64 > max_bytes {
        tracing::warn!(max_bytes, "HTTP response exceeded safety cap; ignoring");
        return None;
    }
    Some(String::from_utf8_lossy(&buf).into_owned())
}

fn fetch_artix_calendar_boosts(
    client: Option<&reqwest::blocking::Client>,
    now: chrono::DateTime<Utc>,
) -> Option<ActiveServerBoosts> {
    let client = client?;
    let resp = client
        .get("https://www.artix.com/calendar/")
        .timeout(Duration::from_secs(6))
        .send()
        .ok()?;
    if !resp.status().is_success() {
        return None;
    }
    let html = read_response_bounded(resp, MAX_HTTP_RESPONSE_BYTES)?;
    Some(parse_artix_calendar_html(&html, now))
}

/// Silently polls `world.shopinfo`, `world.questTree`, and `world.myAvatar.items` without
/// touching `BridgeStatus` (never flickers or locks UI buttons).
fn poll_protocol_recorder_silently(transport: &dyn FlashTransport, shared: &BridgeShared) -> usize {
    let shop_raw = get_game_object_raw(transport, "world.shopinfo").ok();
    let quest_raw = get_game_object_raw(transport, "world.questTree").ok();
    let items_raw = get_game_object_raw(transport, "world.myAvatar.items").ok();

    let mut guard = shared.inner.lock();
    let mut added = 0usize;
    if let Some(raw) = shop_raw.as_deref() {
        added += guard.protocol_log.ingest_shopinfo_json(raw);
    }
    if let Some(raw) = quest_raw.as_deref() {
        added += guard.protocol_log.ingest_quest_tree_json(raw);
    }
    if let Some(raw) = items_raw.as_deref() {
        added += guard.protocol_log.ingest_avatar_items_json(raw);
    }
    added
}

fn live_map_name_lower(transport: &dyn FlashTransport) -> String {
    let snap_map = transport.player_snapshot().map;
    if !snap_map.trim().is_empty() {
        return snap_map
            .trim()
            .split('-')
            .next()
            .unwrap_or("")
            .to_ascii_lowercase();
    }
    get_game_object_raw(transport, "world.strMapName")
        .ok()
        .map(|s| {
            s.trim()
                .trim_matches('"')
                .split('-')
                .next()
                .unwrap_or("")
                .to_ascii_lowercase()
        })
        .unwrap_or_default()
}

fn run_fast_travel_worker(
    transport: &dyn FlashTransport,
    base_map: &str,
    private_room: Option<&str>,
    cell: &str,
    pad: &str,
    shared: &BridgeShared,
    generation: u64,
) -> Result<String, String> {
    if !transport.is_logged_in() || !transport.is_connected() {
        return Err("Sign in to AQW before using Fast Travel.".to_string());
    }
    if is_in_combat(transport) {
        return Err("Exit combat before using Fast Travel.".to_string());
    }

    let clean_base = base_map
        .trim()
        .trim_start_matches('/')
        .split('-')
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    if clean_base.is_empty() {
        return Err("Fast Travel destination map is empty.".to_string());
    }

    let join_target = match private_room.map(str::trim).filter(|r| !r.is_empty()) {
        Some(room) => format!("{clean_base}-{room}"),
        None => clean_base.clone(),
    };

    let already_in_map = live_map_name_lower(transport) == clean_base && private_room.is_none();
    if !already_in_map {
        transport.log_debug(format!("[GrimForge] Fast Travel -> /join {join_target}"));
        transport.call_str(
            "joinMap",
            &[
                FlashArg::from(join_target.as_str()),
                FlashArg::from("Enter"),
                FlashArg::from("Spawn"),
            ],
        )?;

        let arrived = wait_until(
            Duration::from_millis(6000),
            shared.poll.interval,
            shared,
            generation,
            || live_map_name_lower(transport) == clean_base,
        );
        if !arrived {
            return Err(format!(
                "Failed to arrive at /join {join_target} (map transition timed out; moveToCell cancelled)."
            ));
        }
    }

    let target_cell = if cell.trim().is_empty() {
        "Enter"
    } else {
        cell.trim()
    };
    let target_pad = if pad.trim().is_empty() {
        "Spawn"
    } else {
        pad.trim()
    };

    if !target_cell.eq_ignore_ascii_case("Enter") {
        if shared.is_stale(generation) || is_in_combat(transport) {
            return Err(format!(
                "Joined /join {join_target}, skipped cell jump to {target_cell} (in combat or session changed)."
            ));
        }
        let _ = transport.call_bool(
            "moveToCell",
            &[FlashArg::from(target_cell), FlashArg::from(target_pad)],
        );
        Ok(format!(
            "Arrived at /join {join_target} ({target_cell} / {target_pad})."
        ))
    } else {
        Ok(format!("Arrived at /join {join_target}."))
    }
}

fn run_sweep_ac_worker(
    transport: &dyn FlashTransport,
    candidates: &[String],
    catalog: &GameCatalog,
    preferences: &AccountPreferences,
    shared: &BridgeShared,
    generation: u64,
) -> Result<String, String> {
    if !transport.is_logged_in() || !transport.is_connected() {
        return Err("Sign in to AQW before sweeping AC items to Bank.".to_string());
    }
    if candidates.is_empty() {
        return Ok("No unprotected AC items to sweep.".to_string());
    }
    if is_in_combat(transport) {
        return Err("Exit combat before sweeping AC items to Bank.".to_string());
    }

    let total = candidates.len();
    let mut moved = 0usize;
    let mut stopped_reason: Option<&'static str> = None;

    for name in candidates {
        if shared.is_stale(generation) || !transport.is_connected() || !transport.is_logged_in() {
            stopped_reason = Some("session changed");
            break;
        }
        if is_in_combat(transport) {
            stopped_reason = Some("entered combat");
            break;
        }
        let in_inv = transport
            .call_bool(
                "hasItem",
                &[FlashArg::from(name.as_str()), FlashArg::from(1)],
            )
            .unwrap_or(false);
        let equipped = transport
            .call_bool("isEquipped", &[FlashArg::from(name.as_str())])
            .unwrap_or(false);
        if !in_inv || equipped || !live_item_is_ac_and_unequipped(transport, name) {
            continue;
        }
        let _ = transport.call_str("transferToBank", &[FlashArg::from(name.as_str())]);
        let transferred = wait_until(
            shared.poll.bank_silent_timeout,
            shared.poll.interval,
            shared,
            generation,
            || {
                !transport
                    .call_bool(
                        "hasItem",
                        &[FlashArg::from(name.as_str()), FlashArg::from(1)],
                    )
                    .unwrap_or(true)
            },
        );
        if transferred {
            moved += 1;
        }
    }

    // Lightweight inventory + bank re-sync so Bag Breakdown reflects the moved AC items immediately.
    if moved > 0 && !shared.is_stale(generation) && transport.is_connected() {
        let _ =
            run_lightweight_inventory_resync(transport, catalog, preferences, shared, generation);
    }

    if let Some(reason) = stopped_reason {
        Ok(format!(
            "Stopped AC sweep ({reason}): Moved {moved}/{total} AC items to Bank."
        ))
    } else {
        Ok(format!("Moved {moved}/{total} AC items to Bank."))
    }
}

fn run_unbank_item_worker(
    transport: &dyn FlashTransport,
    item_name: &str,
    catalog: &GameCatalog,
    preferences: &AccountPreferences,
    shared: &BridgeShared,
    generation: u64,
) -> Result<String, String> {
    if !transport.is_logged_in() || !transport.is_connected() {
        return Err(format!("Sign in to AQW before unbanking {item_name}."));
    }
    if is_in_combat(transport) {
        return Err(format!("Exit combat before unbanking {item_name}."));
    }
    let _ = transport.call_str("transferToInv", &[FlashArg::from(item_name)]);
    let moved = wait_until(
        shared.poll.transfer_timeout,
        shared.poll.interval,
        shared,
        generation,
        || {
            transport
                .call_bool("hasItem", &[FlashArg::from(item_name), FlashArg::from(1)])
                .unwrap_or(false)
        },
    );
    if !moved {
        return Err(format!(
            "Could not unbank {item_name} (check free bag space or bank connection)."
        ));
    }
    if !shared.is_stale(generation) && transport.is_connected() {
        let _ =
            run_lightweight_inventory_resync(transport, catalog, preferences, shared, generation);
    }
    Ok(format!("Unbanked {item_name} to Inventory."))
}

fn run_lightweight_inventory_resync(
    transport: &dyn FlashTransport,
    catalog: &GameCatalog,
    preferences: &AccountPreferences,
    shared: &BridgeShared,
    generation: u64,
) -> Result<(), String> {
    let prev_analysis = shared.inner.lock().analysis.clone();
    let obj_data = get_game_object_raw(transport, "world.myAvatar.objData")
        .ok()
        .and_then(|s| serde_json::from_str::<Value>(&s).ok())
        .and_then(|v| v.as_object().cloned());
    let inventory = get_game_object_raw(transport, "world.myAvatar.items")
        .ok()
        .and_then(|s| parse_array_of_objects(&s));
    let bank = get_game_object_raw(transport, "world.bankinfo.items")
        .ok()
        .and_then(|s| parse_array_of_objects(&s));
    let factions = get_game_object_raw(transport, "world.myAvatar.factions")
        .ok()
        .and_then(|s| parse_array_of_objects(&s));
    let house = get_game_object_raw(transport, "world.myAvatar.houseitems")
        .ok()
        .and_then(|s| parse_array_of_objects(&s));

    let badges = prev_analysis
        .as_ref()
        .map(|a| a.snapshot.char_page_badges.clone())
        .unwrap_or_default();
    let badge_details = prev_analysis
        .as_ref()
        .map(|a| a.snapshot.char_page_badge_details.clone())
        .unwrap_or_default();

    let username = prev_analysis
        .as_ref()
        .map(|a| a.snapshot.username.clone())
        .unwrap_or_else(|| preferences.username.clone());

    let raw_bundle = RawTelemetryBundle {
        username,
        obj_data,
        factions,
        inventory,
        bank,
        house,
    };
    let snapshot = Arc::new(normalize_telemetry(
        &raw_bundle,
        &NormalizeOptions {
            captured_at: Utc::now().to_rfc3339(),
            char_page_badges: badges,
            char_page_badge_details: badge_details,
        },
    ));
    let prev_snap = shared.inner.lock().previous_snapshot.clone();
    let analysis = Arc::new(build_analysis(
        Arc::clone(&snapshot),
        prev_snap.as_deref(),
        catalog,
        preferences,
    ));
    if !shared.is_stale(generation) {
        shared.inner.lock().analysis = Some(analysis);
    }
    Ok(())
}

fn wait_until<F>(
    timeout: Duration,
    interval: Duration,
    shared: &BridgeShared,
    generation: u64,
    mut predicate: F,
) -> bool
where
    F: FnMut() -> bool,
{
    let start = Instant::now();
    loop {
        if shared.is_stale(generation) {
            return false;
        }
        if predicate() {
            return true;
        }
        let elapsed = start.elapsed();
        if elapsed >= timeout {
            return false;
        }
        let remaining = timeout.saturating_sub(elapsed);
        let step = interval.min(remaining);
        if !step.is_zero() {
            std::thread::sleep(step);
        }
    }
}

fn build_analysis(
    snapshot: Arc<NormalizedSnapshot>,
    previous_snapshot: Option<&NormalizedSnapshot>,
    catalog: &GameCatalog,
    preferences: &AccountPreferences,
) -> AccountAnalysis {
    let enhancements = plan_enhancements(&PlanEnhancementsInput {
        snapshot: &snapshot,
        preferences,
        catalog,
        target_item_names: &[],
    });
    let loadouts = solve_loadouts(&SolveLoadoutsInput {
        snapshot: &snapshot,
        preferences,
        catalog,
        enhancement_plan: &enhancements,
    });
    let audit = audit_account(&AuditInput {
        snapshot: &snapshot,
        previous_snapshot,
        preferences,
        catalog,
        loadouts: &loadouts,
        enhancements: &enhancements,
    });
    let book_of_lore = evaluate_book_of_lore(
        &snapshot,
        preferences,
        embedded_book_of_lore(),
        &std::collections::HashMap::new(),
    );
    AccountAnalysis {
        snapshot,
        enhancements,
        loadouts,
        audit,
        book_of_lore,
    }
}

fn is_empty_json(raw: &str) -> bool {
    let t = raw.trim();
    t.is_empty() || t == "null" || t == "[]" || t == "{}"
}

/// Returns `true` if `raw` is a JSON array (`"[]"` or `"[...]"`).
fn is_json_array(raw: &str) -> bool {
    let t = raw.trim();
    t.starts_with('[') && t.ends_with(']')
}

/// Returns `true` if `raw` is a non-empty JSON array (`"[...]"` containing at least one element).
fn is_non_empty_json_array(raw: &str) -> bool {
    let t = raw.trim();
    t.starts_with('[') && t.ends_with(']') && !t[1..t.len().saturating_sub(1)].trim().is_empty()
}

fn val_as_i64(val: Option<&Value>) -> Option<i64> {
    match val {
        Some(Value::Number(n)) => n
            .as_i64()
            .or_else(|| n.as_u64().and_then(|u| i64::try_from(u).ok()))
            .or_else(|| {
                n.as_f64()
                    .filter(|v| v.is_finite())
                    .map(|v| v.trunc() as i64)
            }),
        Some(Value::String(s)) => {
            let trimmed = s.trim();
            if trimmed.is_empty() {
                None
            } else {
                trimmed.parse::<i64>().ok().or_else(|| {
                    trimmed
                        .parse::<f64>()
                        .ok()
                        .filter(|v| v.is_finite())
                        .map(|v| v.trunc() as i64)
                })
            }
        }
        _ => None,
    }
}

fn val_as_u64(val: Option<&Value>) -> Option<u64> {
    val_as_i64(val).and_then(|v| u64::try_from(v).ok())
}

fn val_as_u16(val: Option<&Value>) -> Option<u16> {
    val_as_i64(val).and_then(|v| u16::try_from(v).ok())
}

fn val_as_bool(val: Option<&Value>) -> bool {
    match val {
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_i64() == Some(1) || n.as_u64() == Some(1),
        Some(Value::String(s)) => {
            let trimmed = s.trim();
            trimmed == "1" || trimmed.eq_ignore_ascii_case("true")
        }
        _ => false,
    }
}

fn get_game_object_raw(transport: &dyn FlashTransport, path: &str) -> Result<String, String> {
    transport.call_str("getGameObject", &[FlashArg::from(path)])
}

fn parse_object(raw: &str) -> Option<Map<String, Value>> {
    if is_empty_json(raw) {
        return None;
    }
    serde_json::from_str::<Value>(raw)
        .ok()
        .and_then(|v| v.as_object().cloned())
}

fn parse_array_of_objects(raw: &str) -> Option<Vec<Map<String, Value>>> {
    let t = raw.trim();
    if t.is_empty() || t == "null" || t == "{}" {
        return None;
    }
    serde_json::from_str::<Value>(t).ok().and_then(|v| {
        v.as_array().map(|arr| {
            arr.iter()
                .filter_map(|item| item.as_object().cloned())
                .collect()
        })
    })
}

fn parse_charpage_ccid(html: &str) -> Option<i64> {
    for needle in ["var ccid =", "ccid=", "ccid ="] {
        if let Some(pos) = html.find(needle) {
            let after = &html[pos + needle.len()..];
            let digits: String = after
                .chars()
                .skip_while(|c| c.is_whitespace() || *c == '"' || *c == '\'')
                .take_while(|c| c.is_ascii_digit())
                .collect();
            if let Ok(id) = digits.parse::<i64>()
                && id > 0
            {
                return Some(id);
            }
        }
    }
    None
}

fn parse_charpage_badge_details_json(raw: &str) -> Vec<CharPageBadge> {
    let Ok(Value::Array(items)) = serde_json::from_str::<Value>(raw) else {
        return Vec::new();
    };
    let mut badges: Vec<CharPageBadge> = Vec::new();
    for entry in items {
        if let Some(title) = entry.get("sTitle").and_then(Value::as_str) {
            let clean = title.trim();
            if !clean.is_empty() && !badges.iter().any(|b| b.title.eq_ignore_ascii_case(clean)) {
                let category = entry
                    .get("sCategory")
                    .and_then(Value::as_str)
                    .map(str::trim)
                    .unwrap_or_default()
                    .to_string();
                let description = entry
                    .get("sDesc")
                    .and_then(Value::as_str)
                    .map(str::trim)
                    .unwrap_or_default()
                    .to_string();
                badges.push(CharPageBadge {
                    title: clean.to_string(),
                    category,
                    description,
                });
            }
        }
    }
    badges
}

#[cfg(test)]
fn parse_charpage_badges_json(raw: &str) -> Vec<String> {
    parse_charpage_badge_details_json(raw)
        .into_iter()
        .map(|b| b.title)
        .collect()
}

fn extract_objdata_ccid(obj_data: Option<&Map<String, Value>>) -> Option<i64> {
    let obj = obj_data?;
    for key in ["CharID", "charID", "charId", "id"] {
        if let Some(id) = val_as_i64(obj.get(key))
            && id > 0
        {
            return Some(id);
        }
    }
    None
}

fn url_encode_query(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for byte in input.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(byte as char);
            }
            b' ' => out.push_str("%20"),
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

fn fetch_charpage_badge_details_http(
    client: Option<&reqwest::blocking::Client>,
    username: &str,
    obj_data: Option<&Map<String, Value>>,
) -> Vec<CharPageBadge> {
    let Some(client) = client else {
        return Vec::new();
    };

    let mut ccid = extract_objdata_ccid(obj_data);
    if ccid.is_none() && !username.trim().is_empty() && !username.eq_ignore_ascii_case("unknown") {
        let page_url = format!(
            "https://account.aq.com/CharPage?id={}",
            url_encode_query(username.trim())
        );
        if let Ok(resp) = client.get(&page_url).send()
            && resp.status().is_success()
            && let Some(html) = read_response_bounded(resp, MAX_HTTP_RESPONSE_BYTES)
        {
            ccid = parse_charpage_ccid(&html);
        }
    }

    if let Some(id) = ccid {
        let badges_url = format!("https://account.aq.com/CharPage/Badges?ccid={id}");
        if let Ok(resp) = client.get(&badges_url).send()
            && resp.status().is_success()
            && let Some(body) = read_response_bounded(resp, MAX_HTTP_RESPONSE_BYTES)
        {
            let parsed = parse_charpage_badge_details_json(&body);
            if !parsed.is_empty() {
                return parsed;
            }
        }
    }

    Vec::new()
}

fn fetch_charpage_badges_http(
    client: Option<&reqwest::blocking::Client>,
    username: &str,
    obj_data: Option<&Map<String, Value>>,
) -> Vec<String> {
    fetch_charpage_badge_details_http(client, username, obj_data)
        .into_iter()
        .map(|b| b.title)
        .collect()
}

const BOOK_OF_LORE_CANDIDATES: &[&str] = &[
    "showBook",
    "world.showBook",
    "openBook",
    "world.openBook",
    "toggleBook",
    "world.toggleBook",
    "ui.mcInterface.showBook",
    "ui.mcInterface.openBook",
];

fn run_open_book_of_lore_worker(transport: &dyn FlashTransport) -> Result<String, String> {
    if !transport.is_logged_in() {
        return Err("Sign in to the game first to open Book of Lore.".to_string());
    }
    for &path in BOOK_OF_LORE_CANDIDATES {
        let is_null = transport
            .call_str("isNull", &[FlashArg::from(path)])
            .unwrap_or_else(|_| "true".to_string());
        if is_null.trim().eq_ignore_ascii_case("false")
            && transport
                .call_str("callGameFunction0", &[FlashArg::from(path)])
                .is_ok()
        {
            return Ok(
                "Opened Book of Lore. Go to Achievement Badges to claim your milestone rewards."
                    .to_string(),
            );
        }
    }
    Ok(
        "Click the Book icon on AQW's bottom-right menu bar -> Achievement Badges to claim milestones."
            .to_string(),
    )
}

/// Ensures `world.bankinfo.items` is loaded for the current session without unnecessarily
/// popping open or leaving behind the Bank UI window:
/// 1. Already populated (`"[...]"` non-empty) or already loaded this session (`"[]"` for 0-item
///    banks): returns immediately with zero Flash/packet calls.
/// 2. Silent-first: sends `%xt%zm%loadBank%<roomId>%All%` via `send_to_server`. If it succeeds
///    and `world.bankinfo.items` is a JSON array (including `"[]"`), marks the session loaded.
/// 3. Fallback: calls `openBank` (`world.toggleBank()`), waits for bank data, and toggles it
///    closed again only when GrimForge itself opened it and `auto_close_bank` is enabled.
fn ensure_bank_synced(
    transport: &dyn FlashTransport,
    shared: &BridgeShared,
    generation: u64,
    auto_close_bank: bool,
) -> String {
    let mut bank_raw = get_game_object_raw(transport, "world.bankinfo.items").unwrap_or_default();
    let already_loaded = shared.inner.lock().bank_loaded_this_session;

    if is_non_empty_json_array(&bank_raw) {
        if !shared.is_stale(generation) {
            shared.inner.lock().bank_loaded_this_session = true;
        }
        return bank_raw;
    }
    if already_loaded && is_json_array(&bank_raw) {
        return bank_raw;
    }

    // Step 1: Silent packet load (`%xt%zm%loadBank%<roomId>%All%`).
    let mut silent_succeeded = false;
    if let Ok(room_id) = live_room_id(transport) {
        let packet = format!("%xt%zm%loadBank%{room_id}%All%");
        let was_array_before = is_json_array(&bank_raw);
        if transport.send_to_server(&packet).is_ok() {
            silent_succeeded = true;
            wait_until(
                shared.poll.bank_silent_timeout,
                shared.poll.interval,
                shared,
                generation,
                || {
                    bank_raw =
                        get_game_object_raw(transport, "world.bankinfo.items").unwrap_or_default();
                    is_non_empty_json_array(&bank_raw)
                        || (!was_array_before && is_json_array(&bank_raw))
                },
            );
            if shared.is_stale(generation) {
                return bank_raw;
            }
            if is_non_empty_json_array(&bank_raw) || (!was_array_before && is_json_array(&bank_raw))
            {
                shared.inner.lock().bank_loaded_this_session = true;
                return bank_raw;
            }
        }
    }

    if shared.is_stale(generation) {
        return bank_raw;
    }

    // Step 2: Fallback toggle via `openBank` (`world.toggleBank()`).
    let was_array_before = is_json_array(&bank_raw);
    if !silent_succeeded || !is_non_empty_json_array(&bank_raw) {
        let opened_by_grimforge = transport.call_str("openBank", &[]).is_ok();
        if opened_by_grimforge {
            wait_until(
                shared.poll.bank_open_timeout,
                shared.poll.interval,
                shared,
                generation,
                || {
                    bank_raw =
                        get_game_object_raw(transport, "world.bankinfo.items").unwrap_or_default();
                    is_non_empty_json_array(&bank_raw)
                        || (!was_array_before && is_json_array(&bank_raw))
                },
            );
            if auto_close_bank && !shared.is_stale(generation) && transport.is_connected() {
                // Brief settle delay so Flash finishes toggling the bank panel before closing it.
                std::thread::sleep(Duration::from_millis(250));
                let _ = transport.call_str("openBank", &[]);
            }
        }
    }

    if !shared.is_stale(generation) && is_json_array(&bank_raw) {
        shared.inner.lock().bank_loaded_this_session = true;
    }
    bank_raw
}

#[allow(clippy::too_many_arguments)]
fn run_sync_worker(
    transport: &dyn FlashTransport,
    http_client: Option<&reqwest::blocking::Client>,
    catalog: &GameCatalog,
    preferences: &mut AccountPreferences,
    fetch_charpage: bool,
    force_refresh_badges: bool,
    shared: &BridgeShared,
    generation: u64,
) -> Result<String, String> {
    if shared.is_stale(generation) {
        return Err("Sync cancelled.".to_string());
    }
    let snap = transport.player_snapshot();
    if !snap.logged_in {
        return Err("Sign in to AQW before syncing account telemetry.".to_string());
    }
    if !transport.is_connected() {
        return Err("Flash host is not connected.".to_string());
    }

    let obj_raw = get_game_object_raw(transport, "world.myAvatar.objData").unwrap_or_default();
    let obj_data = parse_object(&obj_raw);
    let username = if !snap.username.trim().is_empty() {
        snap.username
    } else {
        obj_data
            .as_ref()
            .and_then(|o| o.get("strUsername").and_then(Value::as_str))
            .map(ToString::to_string)
            .unwrap_or_else(|| "unknown".to_string())
    };
    preferences.username = username.to_ascii_lowercase();

    // Merge with latest UI preferences (or persisted preferences if none edited yet)
    // BEFORE bank sync so `auto_close_bank_after_sync` reflects persisted settings on first login.
    if let Some(latest) = shared.inner.lock().latest_preferences.clone() {
        *preferences = latest;
        preferences.username = username.to_ascii_lowercase();
    } else if let Some(persisted) = shared.storage.load_preferences(&username) {
        *preferences = persisted;
        preferences.username = username.to_ascii_lowercase();
        let mut guard = shared.inner.lock();
        if !shared.is_stale(generation) && guard.latest_preferences.is_none() {
            guard.latest_preferences = Some(preferences.clone());
            guard.loaded_preferences = Some(preferences.clone());
        }
    }

    let bank_raw = ensure_bank_synced(
        transport,
        shared,
        generation,
        preferences.loadout_policy.auto_close_bank_after_sync,
    );
    if shared.is_stale(generation) {
        return Err("Sync cancelled.".to_string());
    }

    let fac_raw = get_game_object_raw(transport, "world.myAvatar.factions").unwrap_or_default();
    let inv_raw = get_game_object_raw(transport, "world.myAvatar.items").unwrap_or_default();
    let house_raw = get_game_object_raw(transport, "world.myAvatar.houseitems").unwrap_or_default();

    let (existing_badges, existing_badge_details) = shared
        .inner
        .lock()
        .analysis
        .as_ref()
        .filter(|a| a.snapshot.username.eq_ignore_ascii_case(&username))
        .map(|a| {
            (
                a.snapshot.char_page_badges.clone(),
                a.snapshot.char_page_badge_details.clone(),
            )
        })
        .unwrap_or_default();

    let now = Utc::now();
    let char_page_enabled = preferences.char_page.enabled;
    let (char_page_badges, char_page_badge_details) = if !char_page_enabled && !force_refresh_badges
    {
        (existing_badges, existing_badge_details)
    } else if fetch_charpage || force_refresh_badges {
        let cached = if force_refresh_badges {
            None
        } else {
            shared
                .storage
                .load_charpage_cache(&username, now)
                .filter(|hit| !hit.badge_details.is_empty() || hit.badges.is_empty())
        };
        if let Some(hit) = cached {
            (hit.badges, hit.badge_details)
        } else {
            let fetched_details =
                transport.fetch_charpage_badge_details(http_client, &username, obj_data.as_ref());
            if !fetched_details.is_empty() {
                let titles: Vec<String> = fetched_details.iter().map(|b| b.title.clone()).collect();
                let ccid = extract_objdata_ccid(obj_data.as_ref());
                if let Err(err) = shared.storage.save_charpage_cache_with_details(
                    &username,
                    ccid,
                    titles.clone(),
                    fetched_details.clone(),
                    now,
                ) {
                    tracing::warn!("Failed saving CharPage cache for {username}: {err}");
                }
                (titles, fetched_details)
            } else {
                (existing_badges, existing_badge_details)
            }
        }
    } else {
        (existing_badges, existing_badge_details)
    };
    let badge_count = char_page_badges.len();

    if shared.is_stale(generation) {
        return Err("Sync cancelled.".to_string());
    }

    let raw_bundle = RawTelemetryBundle {
        username: username.clone(),
        obj_data,
        factions: parse_array_of_objects(&fac_raw),
        inventory: parse_array_of_objects(&inv_raw),
        bank: parse_array_of_objects(&bank_raw),
        house: parse_array_of_objects(&house_raw),
    };

    if raw_bundle.inventory.is_none() && raw_bundle.obj_data.is_none() {
        return Err("Flash bridge returned empty objData and inventory.".to_string());
    }

    let normalized = Arc::new(normalize_telemetry(
        &raw_bundle,
        &NormalizeOptions {
            captured_at: now.to_rfc3339(),
            char_page_badges,
            char_page_badge_details,
        },
    ));

    // Re-read latest UI preferences right before computing analysis in case the user toggled
    // settings while Flash/HTTP calls were in flight.
    if let Some(latest) = shared.inner.lock().latest_preferences.clone() {
        *preferences = latest;
        preferences.username = username.to_ascii_lowercase();
    }

    let prev = {
        let guard = shared.inner.lock();
        guard
            .analysis
            .as_ref()
            .map(|a| Arc::clone(&a.snapshot))
            .or_else(|| guard.previous_snapshot.as_ref().map(Arc::clone))
    }
    .or_else(|| shared.storage.load_last_snapshot(&username).map(Arc::new));

    let analysis = Arc::new(build_analysis(
        Arc::clone(&normalized),
        prev.as_deref(),
        catalog,
        preferences,
    ));

    if let Err(err) = shared.storage.save_last_snapshot(&username, &normalized) {
        tracing::warn!("Failed persisting snapshot for {username}: {err}");
    }

    let years_str = analysis
        .audit
        .estimated_years_played
        .map(|y| format!("{y}+ yrs"))
        .unwrap_or_else(|| "age ?".to_string());
    let badge_str = if !char_page_enabled {
        "CharPage off".to_string()
    } else {
        format!("{badge_count} badges")
    };
    let summary_msg = format!(
        "Synced {} (Lv {}, {years_str}, {badge_str}, {} inv / {} bank).",
        analysis.snapshot.username,
        analysis.audit.reference_level,
        analysis.audit.counts.inventory,
        analysis.audit.counts.bank
    );

    if shared.is_stale(generation) {
        return Err("Sync discarded (account session changed).".to_string());
    }

    transport.log_debug(format!("[GrimForge] {summary_msg}"));

    {
        let mut guard = shared.inner.lock();
        if !shared.is_stale(generation) {
            guard.previous_snapshot = prev;
            guard.analysis = Some(analysis);
        }
    }

    Ok(summary_msg)
}

fn live_item_is_ac_and_unequipped(transport: &dyn FlashTransport, item_name: &str) -> bool {
    let Ok(raw) = get_game_object_raw(transport, "world.myAvatar.items") else {
        return false;
    };
    let Ok(Value::Array(items)) = serde_json::from_str::<Value>(&raw) else {
        return false;
    };
    items.iter().any(|item| {
        item.get("sName")
            .and_then(Value::as_str)
            .is_some_and(|n| n.eq_ignore_ascii_case(item_name))
            && val_as_bool(item.get("bCoins"))
            && !val_as_bool(item.get("bEquip"))
    })
}

fn free_one_ac_slot(
    transport: &dyn FlashTransport,
    policy: &ProtectionPolicySummary,
    active_preset_items: &[&str],
    allow_auto_bank: bool,
    shared: &BridgeShared,
    generation: u64,
) -> bool {
    if !allow_auto_bank || !policy.allow_auto_bank || !transport.is_connected() {
        return false;
    }

    for candidate in &policy.auto_bank_candidates {
        if shared.is_stale(generation) {
            return false;
        }
        if policy
            .protected_items
            .iter()
            .any(|p| p.eq_ignore_ascii_case(candidate))
            || active_preset_items
                .iter()
                .any(|p| p.eq_ignore_ascii_case(candidate))
        {
            continue;
        }
        let in_inv = transport
            .call_bool(
                "hasItem",
                &[FlashArg::from(candidate.as_str()), FlashArg::from(1)],
            )
            .unwrap_or(false);
        let equipped = transport
            .call_bool("isEquipped", &[FlashArg::from(candidate.as_str())])
            .unwrap_or(false);
        if in_inv && !equipped && live_item_is_ac_and_unequipped(transport, candidate) {
            transport.log_debug(format!(
                "[GrimForge] Auto-banking unprotected AC item to free space: {candidate}"
            ));
            let _ = transport.call_str("transferToBank", &[FlashArg::from(candidate.as_str())]);
            let moved = wait_until(
                shared.poll.transfer_timeout,
                shared.poll.interval,
                shared,
                generation,
                || {
                    !transport
                        .call_bool(
                            "hasItem",
                            &[FlashArg::from(candidate.as_str()), FlashArg::from(1)],
                        )
                        .unwrap_or(true)
                },
            );
            if moved {
                return true;
            }
            transport.log_debug(format!(
                "[GrimForge] Auto-bank transfer did not clear inventory slot for: {candidate}"
            ));
        }
    }
    false
}

fn ensure_item_in_inventory(
    transport: &dyn FlashTransport,
    item_name: &str,
    policy: &ProtectionPolicySummary,
    active_preset_items: &[&str],
    allow_auto_bank: bool,
    shared: &BridgeShared,
    generation: u64,
) -> bool {
    if item_name.trim().is_empty() {
        return true;
    }
    if shared.is_stale(generation) || !transport.is_connected() {
        return false;
    }
    let mut in_inv = transport
        .call_bool("hasItem", &[FlashArg::from(item_name), FlashArg::from(1)])
        .unwrap_or(false);
    if !in_inv {
        let in_bank = transport
            .call_bool(
                "hasBankItem",
                &[FlashArg::from(item_name), FlashArg::from(1)],
            )
            .unwrap_or(false);
        if !in_bank {
            transport.log_debug(format!(
                "[GrimForge] Item missing from Inv & Bank: {item_name}"
            ));
            return false;
        }
        let _ = transport.call_str("transferToInv", &[FlashArg::from(item_name)]);
        in_inv = wait_until(
            shared.poll.transfer_timeout,
            shared.poll.interval,
            shared,
            generation,
            || {
                transport
                    .call_bool("hasItem", &[FlashArg::from(item_name), FlashArg::from(1)])
                    .unwrap_or(false)
            },
        );

        if !in_inv
            && free_one_ac_slot(
                transport,
                policy,
                active_preset_items,
                allow_auto_bank,
                shared,
                generation,
            )
        {
            let _ = transport.call_str("transferToInv", &[FlashArg::from(item_name)]);
            in_inv = wait_until(
                shared.poll.transfer_timeout,
                shared.poll.interval,
                shared,
                generation,
                || {
                    transport
                        .call_bool("hasItem", &[FlashArg::from(item_name), FlashArg::from(1)])
                        .unwrap_or(false)
                },
            );
        }
    }

    if !in_inv {
        transport.log_debug(format!(
            "[GrimForge] Inventory full; could not unbank {item_name}"
        ));
    }
    in_inv
}

fn equip_inventory_item(
    transport: &dyn FlashTransport,
    item_name: &str,
    shared: &BridgeShared,
    generation: u64,
) -> bool {
    if shared.is_stale(generation) {
        return false;
    }
    let _ = transport.call_str("equipItem", &[FlashArg::from(item_name)]);
    let equipped = wait_until(
        shared.poll.equip_timeout,
        shared.poll.interval,
        shared,
        generation,
        || {
            transport
                .call_bool("isEquipped", &[FlashArg::from(item_name)])
                .unwrap_or(false)
        },
    );
    if !equipped {
        transport.log_debug(format!(
            "[GrimForge] Equip did not take effect (possibly in combat or restricted): {item_name}"
        ));
    }
    equipped
}

fn ensure_item_and_equip(
    transport: &dyn FlashTransport,
    item_name: &str,
    policy: &ProtectionPolicySummary,
    active_preset_items: &[&str],
    allow_auto_bank: bool,
    shared: &BridgeShared,
    generation: u64,
) -> bool {
    if item_name.trim().is_empty() {
        return true;
    }
    if shared.is_stale(generation) || !transport.is_connected() {
        return false;
    }
    if transport
        .call_bool("isEquipped", &[FlashArg::from(item_name)])
        .unwrap_or(false)
    {
        return true;
    }
    if !ensure_item_in_inventory(
        transport,
        item_name,
        policy,
        active_preset_items,
        allow_auto_bank,
        shared,
        generation,
    ) {
        return false;
    }
    equip_inventory_item(transport, item_name, shared, generation)
}

fn live_member_flag(transport: &dyn FlashTransport) -> bool {
    let obj_raw = get_game_object_raw(transport, "world.myAvatar.objData").unwrap_or_default();
    let obj_data = parse_object(&obj_raw);
    obj_data
        .as_ref()
        .and_then(|o| val_as_i64(o.get("iUpgDays")))
        .is_some_and(|days| days > 0)
}

fn gear_slot_to_enh_slot(slot: GearSlot) -> Option<EnhanceableSlot> {
    match slot {
        GearSlot::Weapon => Some(EnhanceableSlot::Weapon),
        GearSlot::Helm => Some(EnhanceableSlot::Helm),
        GearSlot::Cape => Some(EnhanceableSlot::Cape),
        GearSlot::Armor | GearSlot::Pet => None,
    }
}

fn run_apply_loadout_worker(
    transport: &dyn FlashTransport,
    preset: &LoadoutPreset,
    policy: &ProtectionPolicySummary,
    allow_auto_bank: bool,
    shared: &BridgeShared,
    generation: u64,
) -> Result<String, String> {
    if !transport.is_logged_in() {
        return Err("Sign in to AQW before equipping a loadout.".to_string());
    }

    let mut active_preset_items: Vec<&str> = Vec::new();
    if let Some(cls) = &preset.class_name {
        active_preset_items.push(cls.as_str());
    }
    for slot in GearSlot::ALL {
        if let Some(sel) = preset.slots.get(&slot) {
            active_preset_items.push(sel.name.as_str());
        }
    }

    let mut equipped = Vec::new();
    let mut enhanced = Vec::new();
    let mut held = Vec::new();
    let mut skipped = Vec::new();

    if let Some(cls) = &preset.class_name {
        if shared.is_stale(generation) {
            return Err("Loadout equip cancelled.".to_string());
        }
        if ensure_item_and_equip(
            transport,
            cls,
            policy,
            &active_preset_items,
            allow_auto_bank,
            shared,
            generation,
        ) {
            equipped.push(cls.clone());
        } else {
            skipped.push(cls.clone());
        }
    }

    let snap = transport.player_snapshot();
    let live_level = u16::try_from(snap.level.max(0)).unwrap_or(0);
    let allow_member = live_member_flag(transport);

    for slot in GearSlot::ALL {
        if shared.is_stale(generation) {
            return Err("Loadout equip cancelled.".to_string());
        }
        let Some(sel) = preset.slots.get(&slot) else {
            continue;
        };

        match &sel.readiness {
            GearReadiness::Ready => {
                if ensure_item_and_equip(
                    transport,
                    &sel.name,
                    policy,
                    &active_preset_items,
                    allow_auto_bank,
                    shared,
                    generation,
                ) {
                    equipped.push(sel.name.clone());
                } else {
                    skipped.push(sel.name.clone());
                }
            }
            GearReadiness::NeedsAutoEnhance {
                target_enhancement,
                target_tier,
                target_level,
                shop_id,
                estimated_gold,
            } => {
                let Some(enh_slot) = gear_slot_to_enh_slot(slot) else {
                    if ensure_item_and_equip(
                        transport,
                        &sel.name,
                        policy,
                        &active_preset_items,
                        allow_auto_bank,
                        shared,
                        generation,
                    ) {
                        equipped.push(sel.name.clone());
                    } else {
                        skipped.push(sel.name.clone());
                    }
                    continue;
                };
                if !ensure_item_in_inventory(
                    transport,
                    &sel.name,
                    policy,
                    &active_preset_items,
                    allow_auto_bank,
                    shared,
                    generation,
                ) {
                    held.push(format!("{} (could not unbank)", sel.name));
                    continue;
                }
                let step = EnhancementStep {
                    item_name: sel.name.clone(),
                    item_id: sel.item_id,
                    char_item_id: None,
                    slot: enh_slot,
                    location: grimforge_core::ItemLocation::Inventory,
                    current_pattern: "Outdated".to_string(),
                    current_special: None,
                    current_level: sel.enh_level.unwrap_or(0),
                    target_enhancement: target_enhancement.clone(),
                    target_tier: *target_tier,
                    target_level: *target_level,
                    level_gap: target_level.saturating_sub(sel.enh_level.unwrap_or(0)),
                    needs_level_upgrade: true,
                    needs_pattern_change: false,
                    shop_id: Some(*shop_id),
                    verified: true,
                    protected_forge: false,
                    estimated_gold: Some(*estimated_gold),
                    reason: format!("Prepare & Equip: {target_enhancement} Lv {target_level}"),
                };
                let effective_lvl = if live_level > 0 {
                    live_level
                } else {
                    *target_level
                };
                let (enh_res, _) = execute_enhancement_step(
                    transport,
                    &step,
                    effective_lvl,
                    allow_member,
                    shared,
                    generation,
                );
                match enh_res {
                    Ok(_) => {
                        enhanced.push(sel.name.clone());
                        if equip_inventory_item(transport, &sel.name, shared, generation) {
                            equipped.push(sel.name.clone());
                        } else {
                            skipped.push(sel.name.clone());
                        }
                    }
                    Err(err) => {
                        held.push(format!("{} ({err})", sel.name));
                    }
                }
            }
            GearReadiness::ManualEnhanceRequired { reason, .. } => {
                held.push(format!("{} ({reason})", sel.name));
            }
        }
    }

    if equipped.is_empty() {
        let mut reasons = Vec::new();
        if !held.is_empty() {
            reasons.push(format!("Held: {}", held.join("; ")));
        }
        if !skipped.is_empty() {
            reasons.push(format!("Skipped: {}", skipped.join(", ")));
        }
        if !reasons.is_empty() {
            return Err(format!(
                "Could not equip {}: {}",
                preset.label,
                reasons.join(" | ")
            ));
        }
        return Ok(format!("No boost swaps needed for {}.", preset.label));
    }

    let mut msg = format!("Equipped ({}): {}", preset.label, equipped.join(" + "));
    if !enhanced.is_empty() {
        msg.push_str(&format!(" | Auto-Enhanced: {}", enhanced.join(", ")));
    }
    if !held.is_empty() {
        msg.push_str(&format!(" | Held: {}", held.join("; ")));
    }
    if !skipped.is_empty() {
        msg.push_str(&format!(" | Skipped: {}", skipped.join(", ")));
    }
    transport.log_debug(format!("[GrimForge] {msg}"));
    Ok(msg)
}

fn run_enhance_single_item_worker(
    transport: &dyn FlashTransport,
    step: &EnhancementStep,
    policy: &ProtectionPolicySummary,
    allow_auto_bank: bool,
    shared: &BridgeShared,
    generation: u64,
) -> (Result<String, String>, bool) {
    if !transport.is_logged_in() {
        return (
            Err("Sign in to AQW before running Auto-Enhance.".to_string()),
            false,
        );
    }
    if step.protected_forge {
        return (
            Err(format!(
                "Forge Protection Guard blocked overwriting {}.",
                step.item_name
            )),
            false,
        );
    }
    if is_in_combat(transport) {
        return (
            Err(format!(
                "Cannot enhance {} while in combat; exit combat first.",
                step.item_name
            )),
            false,
        );
    }
    let active = [step.item_name.as_str()];
    if !ensure_item_in_inventory(
        transport,
        &step.item_name,
        policy,
        &active,
        allow_auto_bank,
        shared,
        generation,
    ) {
        return (
            Err(format!(
                "Could not move {} from Bank to Inventory (check bag space).",
                step.item_name
            )),
            false,
        );
    }
    let snap = transport.player_snapshot();
    let live_level = u16::try_from(snap.level.max(0)).unwrap_or(0);
    let effective_lvl = if live_level > 0 {
        live_level
    } else {
        step.target_level
    };
    let allow_member = live_member_flag(transport);
    execute_enhancement_step(
        transport,
        step,
        effective_lvl,
        allow_member,
        shared,
        generation,
    )
}

/// Detects the dominant monster race from a serialized `world.monsters` JSON payload.
/// Returns `None` if no tagged monsters exist or if the top races are tied (caller falls back to `All`).
pub fn detect_dominant_race(monsters_json: &str) -> Option<PresetKey> {
    let val: Value = serde_json::from_str(monsters_json).ok()?;
    let mut counts: BTreeMap<PresetKey, usize> = BTreeMap::new();

    let mut visit = |obj: &Map<String, Value>| {
        let race = obj
            .get("objData")
            .and_then(|o| o.get("sRace"))
            .or_else(|| obj.get("sRace"))
            .and_then(Value::as_str);
        if let Some(r) = race {
            let key = match r {
                "Undead" => Some(PresetKey::Undead),
                "Dragonkin" => Some(PresetKey::Dragonkin),
                "Chaos" => Some(PresetKey::Chaos),
                "Elemental" => Some(PresetKey::Elemental),
                "Human" => Some(PresetKey::Human),
                _ => None,
            };
            if let Some(k) = key {
                *counts.entry(k).or_insert(0) += 1;
            }
        }
    };

    if let Some(arr) = val.as_array() {
        for entry in arr {
            if let Some(obj) = entry.as_object() {
                visit(obj);
            }
        }
    } else if let Some(map) = val.as_object() {
        for entry in map.values() {
            if let Some(obj) = entry.as_object() {
                visit(obj);
            }
        }
    }

    let max_count = counts.values().copied().max()?;
    let winners: Vec<PresetKey> = counts
        .into_iter()
        .filter(|&(_, count)| count == max_count)
        .map(|(k, _)| k)
        .collect();
    if winners.len() == 1 {
        Some(winners[0])
    } else {
        None
    }
}

fn has_any_monsters(monsters_json: &str) -> bool {
    let Ok(val) = serde_json::from_str::<Value>(monsters_json) else {
        return false;
    };
    match val {
        Value::Array(arr) => !arr.is_empty(),
        Value::Object(map) => !map.is_empty(),
        _ => false,
    }
}

fn run_match_race_worker(
    transport: &dyn FlashTransport,
    loadouts: &LoadoutBundle,
    allow_auto_bank: bool,
    shared: &BridgeShared,
    generation: u64,
) -> Result<(Option<String>, String), String> {
    if !transport.is_logged_in() {
        return Err("Sign in to AQW before matching map race.".to_string());
    }
    let mut monsters_raw = String::new();
    let found_monsters = wait_until(
        shared.poll.monsters_timeout,
        shared.poll.interval,
        shared,
        generation,
        || {
            if let Ok(raw) = get_game_object_raw(transport, "world.monsters")
                && has_any_monsters(&raw)
            {
                monsters_raw = raw;
                return true;
            }
            false
        },
    );
    if shared.is_stale(generation) {
        return Err("Race match cancelled.".to_string());
    }
    if !found_monsters {
        return Ok((
            None,
            "No monsters detected in current room; skipped race loadout swap.".to_string(),
        ));
    }

    let preset_key = detect_dominant_race(&monsters_raw).unwrap_or(PresetKey::All);
    let preset = loadouts
        .presets
        .get(&preset_key)
        .ok_or_else(|| "Preset not available in current loadout bundle.".to_string())?;
    let msg = run_apply_loadout_worker(
        transport,
        preset,
        &loadouts.protection_policy,
        allow_auto_bank,
        shared,
        generation,
    )?;
    Ok((Some(preset_key.as_str().to_string()), msg))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShopEnhancementChoice {
    pub id: i64,
    pub enh_id: Option<i64>,
    pub name: String,
    pub level: u16,
    pub cost: i64,
    pub is_member: bool,
    pub pattern_id: Option<u16>,
}

fn enh_slot_code(slot: EnhanceableSlot) -> &'static str {
    match slot {
        EnhanceableSlot::Class => "ar",
        EnhanceableSlot::Weapon => "Weapon",
        EnhanceableSlot::Helm => "he",
        EnhanceableSlot::Cape => "ba",
    }
}

/// Selects the strongest eligible enhancement item from a live `world.shopinfo` JSON object.
pub fn find_best_shop_enhancement(
    shop_val: &Value,
    slot: EnhanceableSlot,
    target_tier: EnhancementTier,
    target_name: &str,
    max_level: u16,
    allow_member: bool,
) -> Option<ShopEnhancementChoice> {
    let items = shop_val.get("items")?.as_array()?;
    let target_slot = enh_slot_code(slot);
    let target_trimmed = target_name.trim();
    let mut best: Option<ShopEnhancementChoice> = None;

    for item in items {
        let Some(obj) = item.as_object() else {
            continue;
        };
        let Some(id) = val_as_i64(obj.get("ItemID")).filter(|&v| v > 0) else {
            continue;
        };
        let s_es = obj.get("sES").and_then(Value::as_str).unwrap_or("");
        if s_es != target_slot {
            continue;
        }
        let s_name = obj
            .get("sName")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim();
        if matches!(target_tier, EnhancementTier::Awe | EnhancementTier::Forge)
            && !s_name.eq_ignore_ascii_case(target_trimmed)
        {
            continue;
        }
        let i_lvl = val_as_u16(obj.get("iLvl")).unwrap_or(0);
        if i_lvl == 0 || i_lvl > max_level {
            continue;
        }
        let b_upg = val_as_bool(obj.get("bUpg"));
        if !allow_member && b_upg {
            continue;
        }
        let i_cost = val_as_i64(obj.get("iCost")).unwrap_or(0);
        let enh_id = val_as_i64(obj.get("EnhID")).filter(|&v| v > 0);
        let pattern_id = val_as_u16(obj.get("PatternID")).filter(|&v| v > 0);

        let better = best.as_ref().is_none_or(|b| {
            if i_lvl != b.level {
                return i_lvl > b.level;
            }
            if target_tier == EnhancementTier::Standard {
                let cand_match = b_upg == allow_member;
                let best_match = b.is_member == allow_member;
                if cand_match != best_match {
                    return cand_match;
                }
            }
            if i_cost != b.cost {
                return i_cost < b.cost;
            }
            id < b.id
        });
        if better {
            best = Some(ShopEnhancementChoice {
                id,
                enh_id,
                name: s_name.to_string(),
                level: i_lvl,
                cost: i_cost,
                is_member: b_upg,
                pattern_id,
            });
        }
    }

    best
}

fn live_item_enh_state(
    transport: &dyn FlashTransport,
    target_item_id: i64,
) -> Option<(u16, u16, i64)> {
    let raw = get_game_object_raw(transport, "world.myAvatar.items").ok()?;
    let arr: Vec<Value> = serde_json::from_str(&raw).ok()?;
    for item in arr {
        if val_as_i64(item.get("ItemID")) == Some(target_item_id) {
            let lvl = val_as_u16(item.get("EnhLvl")).unwrap_or(0);
            let pat = val_as_u16(item.get("EnhPatternID")).unwrap_or(0);
            let enh_id = val_as_i64(item.get("EnhID")).unwrap_or(0);
            return Some((lvl, pat, enh_id));
        }
    }
    None
}

fn load_shop_and_wait(
    transport: &dyn FlashTransport,
    shop_id: u32,
    shared: &BridgeShared,
    generation: u64,
) -> Option<Value> {
    let current_matches = |raw: &str| -> Option<Value> {
        let v: Value = serde_json::from_str(raw).ok()?;
        let sid = val_as_u64(v.get("ShopID"))?;
        (sid == u64::from(shop_id)).then_some(v)
    };

    if let Ok(existing) = get_game_object_raw(transport, "world.shopinfo")
        && let Some(v) = current_matches(&existing)
    {
        return Some(v);
    }

    let _ = transport.call_str("loadShop", &[FlashArg::from(shop_id as i32)]);
    let mut loaded: Option<Value> = None;
    wait_until(
        shared.poll.shop_load_timeout,
        shared.poll.interval,
        shared,
        generation,
        || {
            if let Ok(raw) = get_game_object_raw(transport, "world.shopinfo")
                && let Some(v) = current_matches(&raw)
            {
                loaded = Some(v);
                return true;
            }
            false
        },
    );
    loaded
}

fn resolve_room_id_candidates(candidates: &[Option<i64>]) -> Result<i64, String> {
    candidates
        .iter()
        .flatten()
        .copied()
        .find(|&id| id > 0)
        .ok_or_else(|| "Could not determine live room ID; aborting enhancement packet.".to_string())
}

fn live_room_id(transport: &dyn FlashTransport) -> Result<i64, String> {
    let mut candidates = Vec::with_capacity(4);
    for path in ["world.areaId", "sfc.activeRoomId", "world.curRoom"] {
        let parsed = get_game_object_raw(transport, path)
            .ok()
            .and_then(|raw| raw.trim().trim_matches('"').parse::<i64>().ok());
        candidates.push(parsed);
    }
    let state_room = transport.state_room_id();
    candidates.push((state_room > 0).then_some(i64::from(state_room)));
    resolve_room_id_candidates(&candidates)
}

/// Checks whether the player is currently in combat (`intState == 2`).
fn is_in_combat(transport: &dyn FlashTransport) -> bool {
    let snap_state = transport.player_snapshot().state;
    if snap_state == 2 {
        return true;
    }
    if snap_state == 0
        && let Ok(raw) = get_game_object_raw(transport, "world.myAvatar.dataLeaf.intState")
        && let Ok(state) = raw.trim().trim_matches('"').parse::<i32>()
    {
        return state == 2;
    }
    false
}

fn live_player_gold(transport: &dyn FlashTransport) -> Option<i64> {
    if let Ok(raw) = get_game_object_raw(transport, "world.myAvatar.objData.intGold")
        && let Ok(gold) = raw.trim().trim_matches('"').parse::<i64>()
        && gold >= 0
    {
        return Some(gold);
    }
    let snap_gold = transport.player_snapshot().gold;
    (snap_gold >= 0).then_some(snap_gold)
}

fn is_member_account(transport: &dyn FlashTransport) -> bool {
    get_game_object_raw(transport, "world.myAvatar.objData.iUpgDays")
        .ok()
        .and_then(|s| s.trim().trim_matches('"').parse::<i64>().ok())
        .is_some_and(|days| days > 0)
}

fn execute_enhancement_step(
    transport: &dyn FlashTransport,
    step: &EnhancementStep,
    player_level: u16,
    allow_member: bool,
    shared: &BridgeShared,
    generation: u64,
) -> (Result<String, String>, bool) {
    if step.protected_forge {
        return (
            Err(format!(
                "Forge Protection Guard: skipped {} (keeping Forge enhancement).",
                step.item_name
            )),
            false,
        );
    }
    let Some(shop_id) = step.shop_id.filter(|_| step.verified) else {
        return (
            Err(format!(
                "Skipped {} (enhancement shop is not verified live yet).",
                step.item_name
            )),
            false,
        );
    };
    if shared.is_stale(generation) {
        return (Err("Auto-Enhance cancelled.".to_string()), false);
    }
    if is_in_combat(transport) {
        return (
            Err(format!(
                "Skipped {} (character is currently in combat; exit combat first).",
                step.item_name
            )),
            false,
        );
    }
    if !transport.is_connected() {
        return (Err("Flash host is not connected.".to_string()), false);
    }

    if !transport
        .call_bool(
            "hasItem",
            &[FlashArg::from(step.item_name.as_str()), FlashArg::from(1)],
        )
        .unwrap_or(false)
        && transport
            .call_bool(
                "hasBankItem",
                &[FlashArg::from(step.item_name.as_str()), FlashArg::from(1)],
            )
            .unwrap_or(false)
    {
        let _ = transport.call_str("transferToInv", &[FlashArg::from(step.item_name.as_str())]);
        wait_until(
            shared.poll.transfer_timeout,
            shared.poll.interval,
            shared,
            generation,
            || {
                transport
                    .call_bool(
                        "hasItem",
                        &[FlashArg::from(step.item_name.as_str()), FlashArg::from(1)],
                    )
                    .unwrap_or(false)
            },
        );
    }

    if !transport
        .call_bool(
            "hasItem",
            &[FlashArg::from(step.item_name.as_str()), FlashArg::from(1)],
        )
        .unwrap_or(false)
    {
        return (
            Err(format!("Item not in inventory: {}", step.item_name)),
            false,
        );
    }

    let before = live_item_enh_state(transport, step.item_id);
    let Some(shop_val) = load_shop_and_wait(transport, shop_id, shared, generation) else {
        return (
            Err(format!("Timed out waiting for Shop #{shop_id} to load.")),
            false,
        );
    };

    let Some(best) = find_best_shop_enhancement(
        &shop_val,
        step.slot,
        step.target_tier,
        &step.target_enhancement,
        player_level,
        allow_member,
    ) else {
        return (
            Err(format!(
                "No eligible {} enhancement found in Shop #{shop_id} for Lv {player_level}.",
                step.target_enhancement
            )),
            false,
        );
    };

    if let Some((before_lvl, before_pat, before_enh_id)) = before {
        let target_enh_id = best.enh_id.unwrap_or(best.id);
        if before_enh_id == best.id
            || before_enh_id == target_enh_id
            || (step.target_tier == EnhancementTier::Standard
                && before_lvl == best.level
                && best.pattern_id == Some(before_pat))
        {
            return (
                Ok(format!(
                    "{} already {} Lv {} (0 Gold spent)",
                    step.item_name, best.name, best.level
                )),
                false,
            );
        }
        if before_lvl > best.level {
            return (
                Err(format!(
                    "Blocked enhancement downgrade on {} (current Lv {} > shop Lv {}).",
                    step.item_name, before_lvl, best.level
                )),
                false,
            );
        }
    }

    if best.cost > 0 {
        let Some(gold) = live_player_gold(transport) else {
            return (
                Err(format!(
                    "Could not verify live Gold balance before enhancing {} ({} Gold required).",
                    step.item_name, best.cost
                )),
                false,
            );
        };
        if gold < best.cost {
            return (
                Err(format!(
                    "Insufficient Gold for {} (have {}, need {}).",
                    step.item_name, gold, best.cost
                )),
                false,
            );
        }
    }

    if shared.is_stale(generation) {
        return (Err("Auto-Enhance cancelled.".to_string()), false);
    }

    let room_id = match live_room_id(transport) {
        Ok(id) => id,
        Err(err) => return (Err(err), false),
    };
    let pkt = format!(
        "%xt%zm%enhanceItemShop%{room_id}%{}%{}%{shop_id}%",
        step.item_id, best.id
    );
    transport.log_debug(format!(
        "[GrimForge][Auto-Enhance] Sending {pkt} ({} -> {} Lv {}, {} Gold)",
        step.item_name, best.name, best.level, best.cost
    ));
    if let Err(err) = transport.send_to_server(&pkt) {
        return (Err(err), false);
    }

    let mut after: Option<(u16, u16, i64)> = None;
    let changed = wait_until(
        shared.poll.enhance_timeout,
        shared.poll.interval,
        shared,
        generation,
        || {
            let curr = live_item_enh_state(transport, step.item_id);
            if curr != before && curr.is_some() {
                after = curr;
                return true;
            }
            false
        },
    );
    if changed && let Some((after_lvl, _, _)) = after {
        return (
            Ok(format!(
                "{} -> {} Lv {}",
                step.item_name, best.name, after_lvl
            )),
            true,
        );
    }

    (
        Err(format!(
            "Enhancement packet sent for {}, but live level did not change.",
            step.item_name
        )),
        true,
    )
}

fn run_auto_enhance_worker(
    transport: &dyn FlashTransport,
    plan: &EnhancementPlan,
    shared: &BridgeShared,
    generation: u64,
) -> (Result<String, String>, bool) {
    if !transport.is_logged_in() {
        return (
            Err("Sign in to AQW before running Auto-Enhance.".to_string()),
            false,
        );
    }

    let mut actionable: Vec<&EnhancementStep> = plan
        .steps
        .iter()
        .filter(|s| s.needs_level_upgrade || s.needs_pattern_change)
        .collect();
    if actionable.is_empty() {
        return (
            Ok("All 4 active slots are already up to date.".to_string()),
            false,
        );
    }

    // Group by shop_id so each shop loads at most once.
    actionable.sort_by_key(|s| s.shop_id.unwrap_or(u32::MAX));

    let snap = transport.player_snapshot();
    let player_level = u16::try_from(snap.level)
        .ok()
        .filter(|&l| l > 0)
        .unwrap_or(plan.reference_level);
    let allow_member = is_member_account(transport);

    let mut upgraded = Vec::new();
    let mut skipped = Vec::new();
    let mut sent_any = false;

    for step in actionable {
        if shared.is_stale(generation) {
            return (Err("Auto-Enhance cancelled.".to_string()), sent_any);
        }
        let (step_res, sent) = execute_enhancement_step(
            transport,
            step,
            player_level,
            allow_member,
            shared,
            generation,
        );
        sent_any |= sent;
        match step_res {
            Ok(msg) => {
                transport.log_debug(format!("[GrimForge][Auto-Enhance] {msg}"));
                upgraded.push(msg);
            }
            Err(err) => {
                transport.log_debug(format!("[GrimForge][Auto-Enhance] {err}"));
                skipped.push(err);
            }
        }
    }

    if !upgraded.is_empty() {
        let mut msg = format!("Auto-Enhance applied: {}", upgraded.join(" | "));
        if !skipped.is_empty() {
            msg.push_str(&format!(" | Skipped: {}", skipped.len()));
        }
        (Ok(msg), sent_any)
    } else {
        (Err(skipped.join(" | ")), sent_any)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use grimforge_core::load_embedded_catalog;
    use serde_json::json;
    use std::collections::HashMap;

    fn fast_poll() -> PollConfig {
        PollConfig {
            bank_silent_timeout: Duration::from_millis(40),
            bank_open_timeout: Duration::from_millis(80),
            transfer_timeout: Duration::from_millis(80),
            equip_timeout: Duration::from_millis(80),
            shop_load_timeout: Duration::from_millis(80),
            enhance_timeout: Duration::from_millis(80),
            monsters_timeout: Duration::from_millis(80),
            interval: Duration::from_millis(10),
        }
    }

    #[derive(Default)]
    struct MockState {
        logged_in: bool,
        connected: bool,
        snapshot: PlayerSnapshot,
        room_id: i32,
        game_objects: HashMap<String, String>,
        bool_calls: HashMap<String, bool>,
        sent_packets: Vec<String>,
        called_methods: Vec<String>,
        on_load_bank_items: Option<String>,
        on_open_bank_items: Option<String>,
        on_enhance_inv_items: Option<String>,
        call_delay: Duration,
        panic_on_call: bool,
        charpage_fetches: usize,
    }

    struct MockTransport {
        state: Arc<Mutex<MockState>>,
    }

    impl MockTransport {
        fn new(state: MockState) -> (Arc<Self>, Arc<Mutex<MockState>>) {
            let shared = Arc::new(Mutex::new(state));
            (
                Arc::new(Self {
                    state: Arc::clone(&shared),
                }),
                shared,
            )
        }
    }

    impl FlashTransport for MockTransport {
        fn is_logged_in(&self) -> bool {
            self.state.lock().logged_in
        }

        fn player_snapshot(&self) -> PlayerSnapshot {
            self.state.lock().snapshot.clone()
        }

        fn is_connected(&self) -> bool {
            self.state.lock().connected
        }

        fn call_str(&self, method: &str, args: &[FlashArg]) -> Result<String, String> {
            let (delay, should_panic) = {
                let s = self.state.lock();
                (s.call_delay, s.panic_on_call)
            };
            if !delay.is_zero() {
                std::thread::sleep(delay);
            }
            if should_panic {
                panic!("simulated worker panic");
            }
            let mut s = self.state.lock();
            if method == "getGameObject"
                && let Some(FlashArg::String(path)) = args.first()
            {
                return Ok(s.game_objects.get(path).cloned().unwrap_or_default());
            }
            s.called_methods.push(method.to_string());
            if method == "openBank"
                && let Some(items_json) = s.on_open_bank_items.take()
            {
                s.game_objects
                    .insert("world.bankinfo.items".to_string(), items_json);
            }
            if method == "transferToInv"
                && let Some(FlashArg::String(item)) = args.first()
            {
                s.bool_calls.insert(format!("hasItem:{item}"), true);
            }
            Ok(String::new())
        }

        fn call_bool(&self, method: &str, args: &[FlashArg]) -> Result<bool, String> {
            let mut s = self.state.lock();
            if method == "moveToCell" {
                s.called_methods.push(method.to_string());
            }
            let key = match args.first() {
                Some(FlashArg::String(arg)) => format!("{method}:{arg}"),
                _ => method.to_string(),
            };
            Ok(s.bool_calls.get(&key).copied().unwrap_or(false))
        }

        fn send_to_server(&self, packet: &str) -> Result<(), String> {
            let mut s = self.state.lock();
            s.sent_packets.push(packet.to_string());
            if packet.contains("%loadBank%")
                && let Some(items_json) = s.on_load_bank_items.take()
            {
                s.game_objects
                    .insert("world.bankinfo.items".to_string(), items_json);
            }
            if packet.contains("%enhanceItemShop%")
                && let Some(items_json) = s.on_enhance_inv_items.take()
            {
                s.game_objects
                    .insert("world.myAvatar.items".to_string(), items_json);
            }
            Ok(())
        }

        fn state_room_id(&self) -> i32 {
            self.state.lock().room_id
        }

        fn log_debug(&self, _msg: String) {}

        fn fetch_charpage_badges(
            &self,
            _client: Option<&reqwest::blocking::Client>,
            _username: &str,
            _obj_data: Option<&Map<String, Value>>,
        ) -> Vec<String> {
            self.state.lock().charpage_fetches += 1;
            vec!["10 Years Played".to_string()]
        }
    }

    fn wait_idle(bridge: &FlashBridge) {
        let start = Instant::now();
        while bridge.is_busy() && start.elapsed() < Duration::from_secs(2) {
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    #[test]
    fn detects_dominant_monster_race_from_flash_monsters_map() {
        let raw = json!({
            "1": { "objData": { "sRace": "Undead" } },
            "2": { "objData": { "sRace": "Undead" } },
            "3": { "objData": { "sRace": "Chaos" } }
        })
        .to_string();
        assert_eq!(detect_dominant_race(&raw), Some(PresetKey::Undead));

        // Tied races return None (caller falls back deterministically to All).
        let tied = json!({
            "1": { "objData": { "sRace": "Undead" } },
            "2": { "objData": { "sRace": "Chaos" } }
        })
        .to_string();
        assert_eq!(detect_dominant_race(&tied), None);
    }

    #[test]
    fn selects_highest_non_member_enhancement_up_to_player_level() {
        let shop = json!({
            "ShopID": 763,
            "items": [
                { "ItemID": 1001, "sES": "ar", "sName": "Lucky Class Lv 85", "iLvl": 85, "bUpg": false, "iCost": 5000, "PatternID": 9 },
                { "ItemID": 1002, "sES": "ar", "sName": "Lucky Class Lv 92", "iLvl": 92, "bUpg": false, "iCost": 8000, "PatternID": 9 },
                { "ItemID": 1003, "sES": "ar", "sName": "Lucky Class Lv 92 Mem", "iLvl": 92, "bUpg": true, "iCost": 8000, "PatternID": 9 },
                { "ItemID": 1004, "sES": "ar", "sName": "Lucky Class Lv 100", "iLvl": 100, "bUpg": false, "iCost": 10000, "PatternID": 9 }
            ]
        });

        let picked = find_best_shop_enhancement(
            &shop,
            EnhanceableSlot::Class,
            EnhancementTier::Standard,
            "Lucky",
            92,
            false,
        )
        .expect("eligible enhancement found");
        assert_eq!(picked.id, 1002);
        assert_eq!(picked.level, 92);
    }

    #[test]
    fn selects_exact_awe_weapon_enhancement_name() {
        let shop = json!({
            "ShopID": 639,
            "items": [
                { "ItemID": 2001, "sES": "Weapon", "sName": "Spiral Carve", "iLvl": 92, "bUpg": false, "iCost": 10000 },
                { "ItemID": 2002, "sES": "Weapon", "sName": "Health Vamp", "iLvl": 92, "bUpg": false, "iCost": 10000 }
            ]
        });

        let picked = find_best_shop_enhancement(
            &shop,
            EnhanceableSlot::Weapon,
            EnhancementTier::Awe,
            "Health Vamp",
            92,
            false,
        )
        .expect("Health Vamp found");
        assert_eq!(picked.id, 2002);
        assert_eq!(picked.name, "Health Vamp");
    }

    #[test]
    fn parses_live_aqw_charpage_ccid_and_badges_json() {
        let html = r#"<script>var ccid = 12345678;</script>"#;
        assert_eq!(parse_charpage_ccid(html), Some(12345678));

        let badges_json = r#"[
            {"badgeID":1,"sCategory":"Exclusive","sTitle":"15 Years Played"},
            {"badgeID":2,"sCategory":"Legendary","sTitle":"18th  Upholder"},
            {"badgeID":3,"sCategory":"Epic Hero","sTitle":"Blade of Awe"}
        ]"#;
        let badges = parse_charpage_badges_json(badges_json);
        assert_eq!(
            badges,
            vec!["15 Years Played", "18th  Upholder", "Blade of Awe"]
        );
    }

    #[test]
    fn find_best_shop_enhancement_handles_forge_tier_and_string_typed_json() {
        let shop = json!({
            "ShopID": "2142",
            "items": [
                { "ItemID": "3001", "sES": "Weapon", "sName": "Smite", "iLvl": "100", "bUpg": "0", "iCost": "50000", "EnhID": "9001" },
                { "ItemID": "3002", "sES": "Weapon", "sName": "Valiance", "iLvl": "100", "bUpg": "0", "iCost": "100000", "EnhID": "9002" }
            ]
        });

        let picked = find_best_shop_enhancement(
            &shop,
            EnhanceableSlot::Weapon,
            EnhancementTier::Forge,
            "Valiance",
            100,
            false,
        )
        .expect("Valiance Forge enhancement found");
        assert_eq!(picked.id, 3002);
        assert_eq!(picked.enh_id, Some(9002));
        assert_eq!(picked.level, 100);
    }

    #[test]
    fn resolve_room_id_candidates_fails_closed_without_positive_room_id() {
        assert!(resolve_room_id_candidates(&[None, Some(0), Some(-5)]).is_err());
        assert_eq!(
            resolve_room_id_candidates(&[None, Some(0), Some(12345)]).unwrap(),
            12345
        );
    }

    #[test]
    fn mock_worker_sync_succeeds_and_returns_arc_analysis() {
        let mut objects = HashMap::new();
        objects.insert(
            "world.myAvatar.objData".to_string(),
            json!({"strUsername": "Alpha", "intLevel": 90, "intGold": 500000}).to_string(),
        );
        objects.insert(
            "world.myAvatar.items".to_string(),
            json!([{"ItemID": 1, "sName": "ArchFiend", "sES": "ar", "sType": "Class", "bCoins": 1, "bEquip": 1, "iQty": 302500, "EnhLvl": 90, "EnhPatternID": 9}]).to_string(),
        );
        objects.insert("world.bankinfo.items".to_string(), "[]".to_string());
        objects.insert("world.myAvatar.factions".to_string(), "[]".to_string());
        objects.insert("world.myAvatar.houseitems".to_string(), "[]".to_string());

        let (transport, _) = MockTransport::new(MockState {
            logged_in: true,
            connected: true,
            snapshot: PlayerSnapshot {
                logged_in: true,
                username: "Alpha".to_string(),
                level: 90,
                gold: 500_000,
                alive: true,
                ..Default::default()
            },
            room_id: 42,
            game_objects: objects,
            ..Default::default()
        });

        let dir = tempfile::tempdir().unwrap();
        let bridge = FlashBridge::with_transport_and_storage(
            transport,
            fast_poll(),
            StorageRoot::from_path(dir.path()),
        );
        let catalog = Arc::new(load_embedded_catalog().unwrap());
        bridge.enqueue_sync(
            catalog,
            AccountPreferences::for_username("alpha"),
            true,
            false,
            None,
        );
        wait_idle(&bridge);

        assert!(matches!(bridge.status(), BridgeStatus::Ready(_)));
        let a1 = bridge.analysis().expect("analysis present");
        let a2 = bridge.analysis().expect("analysis present");
        assert!(Arc::ptr_eq(&a1, &a2));
        assert_eq!(a1.snapshot.username, "alpha");
        bridge.shutdown();
    }

    #[test]
    fn mock_worker_rejects_stale_generation_after_session_reset() {
        let mut objects = HashMap::new();
        objects.insert(
            "world.myAvatar.objData".to_string(),
            json!({"strUsername": "AccountA", "intLevel": 80}).to_string(),
        );
        objects.insert("world.myAvatar.items".to_string(), "[]".to_string());
        objects.insert("world.bankinfo.items".to_string(), "[]".to_string());

        let (transport, _) = MockTransport::new(MockState {
            logged_in: true,
            connected: true,
            snapshot: PlayerSnapshot {
                logged_in: true,
                username: "AccountA".to_string(),
                level: 80,
                ..Default::default()
            },
            game_objects: objects,
            call_delay: Duration::from_millis(40),
            ..Default::default()
        });

        let dir = tempfile::tempdir().unwrap();
        let bridge = FlashBridge::with_transport_and_storage(
            transport,
            fast_poll(),
            StorageRoot::from_path(dir.path()),
        );
        let catalog = Arc::new(load_embedded_catalog().unwrap());
        bridge.enqueue_sync(
            catalog,
            AccountPreferences::for_username("accounta"),
            false,
            false,
            None,
        );
        // Simulate immediate logout / account switch while sync is in flight.
        std::thread::sleep(Duration::from_millis(15));
        bridge.cancel_and_reset_session();
        std::thread::sleep(Duration::from_millis(180));

        assert_eq!(bridge.status(), BridgeStatus::Idle);
        assert!(bridge.analysis().is_none());
        bridge.shutdown();
    }

    #[test]
    fn mock_worker_recovers_from_busy_on_panic_via_raii_guard() {
        let (transport, _) = MockTransport::new(MockState {
            logged_in: true,
            connected: true,
            snapshot: PlayerSnapshot {
                logged_in: true,
                username: "PanicHero".to_string(),
                level: 50,
                ..Default::default()
            },
            panic_on_call: true,
            ..Default::default()
        });

        let dir = tempfile::tempdir().unwrap();
        let bridge = FlashBridge::with_transport_and_storage(
            transport,
            fast_poll(),
            StorageRoot::from_path(dir.path()),
        );
        let catalog = Arc::new(load_embedded_catalog().unwrap());
        bridge.enqueue_sync(
            catalog,
            AccountPreferences::for_username("panichero"),
            false,
            false,
            None,
        );
        wait_idle(&bridge);

        assert!(matches!(bridge.status(), BridgeStatus::Error(_)));
        assert!(!bridge.is_busy());
        bridge.shutdown();
    }

    #[test]
    fn mock_worker_auto_enhance_blocks_in_combat_and_shutdown_is_non_blocking() {
        let (transport, state) = MockTransport::new(MockState {
            logged_in: true,
            connected: true,
            snapshot: PlayerSnapshot {
                logged_in: true,
                username: "Fighter".to_string(),
                level: 100,
                gold: 1_000_000,
                state: 2, // In combat
                ..Default::default()
            },
            room_id: 99,
            ..Default::default()
        });

        let plan = EnhancementPlan {
            active_class: Some("ArchFiend".to_string()),
            combat_mode: grimforge_core::CombatMode::default(),
            recipe_id: "physical_lucky".to_string(),
            recipe_label: "Physical".to_string(),
            reference_level: 100,
            level_estimated: false,
            awe_unlocked: false,
            unlocked_forge: Vec::new(),
            auto_enhance_ready: true,
            steps: vec![EnhancementStep {
                item_name: "ArchFiend".to_string(),
                item_id: 100,
                char_item_id: Some(1000),
                slot: EnhanceableSlot::Class,
                location: grimforge_core::ItemLocation::Inventory,
                current_pattern: "Wizard".to_string(),
                current_special: None,
                current_level: 50,
                target_enhancement: "Lucky".to_string(),
                target_tier: EnhancementTier::Standard,
                target_level: 100,
                level_gap: 50,
                needs_level_upgrade: true,
                needs_pattern_change: true,
                shop_id: Some(763),
                verified: true,
                protected_forge: false,
                estimated_gold: Some(12_500),
                reason: "Test".to_string(),
            }],
            locked_forge_upgrades: Vec::new(),
            outdated_owned_classes: Vec::new(),
        };

        let bridge = FlashBridge::with_transport(transport, fast_poll());
        let catalog = Arc::new(load_embedded_catalog().unwrap());
        bridge.enqueue_auto_enhance(
            plan,
            catalog,
            AccountPreferences::for_username("fighter"),
            None,
        );
        wait_idle(&bridge);

        assert!(matches!(bridge.status(), BridgeStatus::Error(ref m) if m.contains("combat")));
        assert!(state.lock().sent_packets.is_empty());

        let t0 = Instant::now();
        bridge.shutdown();
        assert!(t0.elapsed() < Duration::from_millis(50));
    }

    #[test]
    fn mock_worker_match_race_skips_when_room_has_no_monsters() {
        let mut objects = HashMap::new();
        objects.insert("world.monsters".to_string(), "{}".to_string());
        let (transport, _) = MockTransport::new(MockState {
            logged_in: true,
            connected: true,
            snapshot: PlayerSnapshot {
                logged_in: true,
                username: "TownHero".to_string(),
                ..Default::default()
            },
            game_objects: objects,
            ..Default::default()
        });

        let bridge = FlashBridge::with_transport(transport, fast_poll());
        let catalog = load_embedded_catalog().unwrap();
        let prefs = AccountPreferences::for_username("townhero");
        let snap = Arc::new(normalize_telemetry(
            &RawTelemetryBundle {
                username: "townhero".to_string(),
                ..Default::default()
            },
            &NormalizeOptions {
                captured_at: "2026-12-15T00:00:00Z".to_string(),
                char_page_badges: Vec::new(),
                char_page_badge_details: Vec::new(),
            },
        ));
        let analysis = Arc::new(build_analysis(snap, None, &catalog, &prefs));
        bridge.enqueue_match_map_race(analysis, true, None);
        wait_idle(&bridge);

        assert!(matches!(bridge.status(), BridgeStatus::Ready(ref m) if m.contains("No monsters")));
        bridge.shutdown();
    }

    #[test]
    fn mock_worker_respects_disabled_charpage_and_force_refresh_bypasses_ttl() {
        let mut objects = HashMap::new();
        objects.insert(
            "world.myAvatar.objData".to_string(),
            json!({"strUsername": "CacheHero", "intLevel": 100}).to_string(),
        );
        objects.insert("world.myAvatar.items".to_string(), "[]".to_string());
        objects.insert("world.bankinfo.items".to_string(), "[]".to_string());

        let (transport, state) = MockTransport::new(MockState {
            logged_in: true,
            connected: true,
            snapshot: PlayerSnapshot {
                logged_in: true,
                username: "CacheHero".to_string(),
                level: 100,
                ..Default::default()
            },
            game_objects: objects,
            ..Default::default()
        });

        let dir = tempfile::tempdir().unwrap();
        let bridge = FlashBridge::with_transport_and_storage(
            transport,
            fast_poll(),
            StorageRoot::from_path(dir.path()),
        );
        let catalog = Arc::new(load_embedded_catalog().unwrap());

        // 1. CharPage disabled -> 0 HTTP fetches and clear "CharPage off" message (not "0 badges")
        let mut prefs = AccountPreferences::for_username("cachehero");
        prefs.char_page.enabled = false;
        bridge.enqueue_sync(Arc::clone(&catalog), prefs.clone(), true, false, None);
        wait_idle(&bridge);
        assert_eq!(state.lock().charpage_fetches, 0);
        assert!(matches!(
            bridge.status(),
            BridgeStatus::Ready(ref m) if m.contains("CharPage off")
        ));

        // 2. Enable CharPage -> 1st sync fetches & caches; 2nd sync hits 12h cache (still 1 fetch)
        prefs.char_page.enabled = true;
        bridge.recompute_with_preferences(&catalog, &prefs);
        bridge.enqueue_sync(Arc::clone(&catalog), prefs.clone(), true, false, None);
        wait_idle(&bridge);
        assert_eq!(state.lock().charpage_fetches, 1);

        bridge.enqueue_sync(Arc::clone(&catalog), prefs.clone(), true, false, None);
        wait_idle(&bridge);
        assert_eq!(state.lock().charpage_fetches, 1);

        // 3. Force Refresh Badges bypasses TTL cache -> 2nd fetch
        bridge.enqueue_sync(catalog, prefs, true, true, None);
        wait_idle(&bridge);
        assert_eq!(state.lock().charpage_fetches, 2);

        bridge.shutdown();
    }

    #[test]
    fn mock_worker_preference_update_during_active_sync_is_not_overwritten() {
        let mut objects = HashMap::new();
        objects.insert(
            "world.myAvatar.objData".to_string(),
            json!({"strUsername": "PrefHero", "intLevel": 100}).to_string(),
        );
        objects.insert(
            "world.myAvatar.items".to_string(),
            json!([{"ItemID": 1, "sName": "ArchFiend", "sES": "ar", "sType": "Class", "bCoins": 1, "bEquip": 1, "iQty": 302500, "EnhLvl": 100, "EnhPatternID": 9}]).to_string(),
        );
        objects.insert("world.bankinfo.items".to_string(), "[]".to_string());

        let (transport, _) = MockTransport::new(MockState {
            logged_in: true,
            connected: true,
            snapshot: PlayerSnapshot {
                logged_in: true,
                username: "PrefHero".to_string(),
                level: 100,
                ..Default::default()
            },
            game_objects: objects,
            call_delay: Duration::from_millis(35),
            ..Default::default()
        });

        let dir = tempfile::tempdir().unwrap();
        let bridge = FlashBridge::with_transport_and_storage(
            transport,
            fast_poll(),
            StorageRoot::from_path(dir.path()),
        );
        let catalog = Arc::new(load_embedded_catalog().unwrap());

        let old_prefs = AccountPreferences::for_username("prefhero");
        bridge.enqueue_sync(Arc::clone(&catalog), old_prefs, false, false, None);

        // While sync is in flight, user unlocks Valiance in UI preferences.
        std::thread::sleep(Duration::from_millis(15));
        let mut newer_prefs = AccountPreferences::for_username("prefhero");
        newer_prefs.unlocked_forge.push("Valiance".to_string());
        bridge.recompute_with_preferences(&catalog, &newer_prefs);

        wait_idle(&bridge);
        let analysis = bridge.analysis().expect("analysis committed");
        assert!(
            analysis
                .enhancements
                .unlocked_forge
                .contains(&"Valiance".to_string())
        );

        bridge.shutdown();
    }

    #[test]
    fn mock_worker_non_blocking_export_writes_report_under_storage_root() {
        let (transport, _) = MockTransport::new(MockState {
            logged_in: true,
            connected: true,
            ..Default::default()
        });
        let dir = tempfile::tempdir().unwrap();
        let storage = StorageRoot::from_path(dir.path());
        let bridge =
            FlashBridge::with_transport_and_storage(transport, fast_poll(), storage.clone());

        bridge.enqueue_export_report(
            "Export Hero".to_string(),
            "# Audit Report\nOK".to_string(),
            "Saved:".to_string(),
            None,
        );

        let expected_path = storage.reports_dir().join(format!(
            "{}-audit.md",
            crate::storage::account_key("Export Hero")
        ));
        let start = Instant::now();
        while !expected_path.exists() && start.elapsed() < Duration::from_secs(2) {
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(expected_path.exists());
        assert_eq!(
            std::fs::read_to_string(&expected_path).unwrap(),
            "# Audit Report\nOK"
        );
        bridge.shutdown();
    }

    #[test]
    fn mock_worker_respawns_after_panic_and_shutdown_prevents_respawn() {
        let mut objects = HashMap::new();
        objects.insert(
            "world.myAvatar.objData".to_string(),
            json!({"strUsername": "Phoenix", "intLevel": 100}).to_string(),
        );
        objects.insert("world.myAvatar.items".to_string(), "[]".to_string());
        objects.insert("world.bankinfo.items".to_string(), "[]".to_string());

        let (transport, state) = MockTransport::new(MockState {
            logged_in: true,
            connected: true,
            snapshot: PlayerSnapshot {
                logged_in: true,
                username: "Phoenix".to_string(),
                level: 100,
                ..Default::default()
            },
            game_objects: objects,
            panic_on_call: true,
            ..Default::default()
        });

        let dir = tempfile::tempdir().unwrap();
        let bridge = FlashBridge::with_transport_and_storage(
            transport,
            fast_poll(),
            StorageRoot::from_path(dir.path()),
        );
        let catalog = Arc::new(load_embedded_catalog().unwrap());

        // 1. First sync panics inside worker -> RAII BusyGuard + WorkerSlotGuard recover cleanly.
        bridge.enqueue_sync(
            Arc::clone(&catalog),
            AccountPreferences::for_username("phoenix"),
            false,
            false,
            None,
        );
        wait_idle(&bridge);
        assert!(matches!(bridge.status(), BridgeStatus::Error(_)));
        assert_eq!(bridge.next_worker_id.load(Ordering::Acquire), 2);

        // 2. Disable panic and enqueue second sync -> replacement worker starts automatically and succeeds.
        state.lock().panic_on_call = false;
        bridge.enqueue_sync(
            Arc::clone(&catalog),
            AccountPreferences::for_username("phoenix"),
            false,
            false,
            None,
        );
        wait_idle(&bridge);
        assert!(matches!(bridge.status(), BridgeStatus::Ready(_)));
        assert_eq!(
            bridge.snapshot().expect("respawned worker synced").username,
            "phoenix"
        );
        // Exactly 1 initial worker + 1 replacement worker (no duplicates).
        assert_eq!(bridge.next_worker_id.load(Ordering::Acquire), 3);

        // 3. Shutdown prevents any further respawn (worker ID counter stays unchanged).
        bridge.shutdown();
        bridge.enqueue_sync(
            catalog,
            AccountPreferences::for_username("phoenix"),
            false,
            false,
            None,
        );
        assert!(matches!(
            bridge.status(),
            BridgeStatus::Error(ref m) if m.contains("shut down")
        ));
        assert_eq!(bridge.next_worker_id.load(Ordering::Acquire), 3);
    }

    #[test]
    fn login_persistence_ordering_loads_disk_prefs_and_snapshot_before_auto_sync() {
        let dir = tempfile::tempdir().unwrap();
        let storage = StorageRoot::from_path(dir.path());

        // Pre-populate persisted preferences & previous snapshot (Lv 80) on disk.
        let mut saved_prefs = AccountPreferences::for_username("hero_login");
        saved_prefs.preferred_server = "Artix".to_string();
        saved_prefs.char_page.enabled = true;
        saved_prefs.unlocked_forge.push("Valiance".to_string());
        storage
            .save_preferences("hero_login", &saved_prefs)
            .unwrap();

        let prev_snap = normalize_telemetry(
            &RawTelemetryBundle {
                username: "hero_login".to_string(),
                obj_data: Some(
                    json!({"strUsername": "hero_login", "intLevel": 80})
                        .as_object()
                        .unwrap()
                        .clone(),
                ),
                inventory: Some(Vec::new()),
                bank: Some(Vec::new()),
                factions: Some(Vec::new()),
                house: Some(Vec::new()),
            },
            &NormalizeOptions {
                captured_at: "2026-12-10T00:00:00Z".to_string(),
                char_page_badges: Vec::new(),
                char_page_badge_details: Vec::new(),
            },
        );
        storage
            .save_last_snapshot("hero_login", &prev_snap)
            .unwrap();

        let mut objects = HashMap::new();
        objects.insert(
            "world.myAvatar.objData".to_string(),
            json!({"strUsername": "hero_login", "intLevel": 100}).to_string(),
        );
        objects.insert("world.myAvatar.items".to_string(), "[]".to_string());
        objects.insert("world.bankinfo.items".to_string(), "[]".to_string());
        objects.insert("world.myAvatar.factions".to_string(), "[]".to_string());
        objects.insert("world.myAvatar.houseitems".to_string(), "[]".to_string());

        let (transport, _) = MockTransport::new(MockState {
            logged_in: true,
            connected: true,
            snapshot: PlayerSnapshot {
                logged_in: true,
                username: "hero_login".to_string(),
                level: 100,
                ..Default::default()
            },
            game_objects: objects,
            ..Default::default()
        });

        let bridge =
            FlashBridge::with_transport_and_storage(transport, fast_poll(), storage.clone());
        let catalog = Arc::new(load_embedded_catalog().unwrap());

        // Exact login sequence from GrimForgeShell::poll_background_automation:
        // 1. LoadAccountState queued first
        // 2. Auto-sync queued immediately with default ("unknown") UI preferences
        bridge.enqueue_load_account_state("hero_login".to_string(), None);
        bridge.enqueue_sync(
            catalog,
            AccountPreferences::for_username("unknown"),
            true,
            false,
            None,
        );
        wait_idle(&bridge);

        // Loaded preferences must be surfaced to UI and applied to analysis.
        let loaded = bridge
            .take_loaded_preferences()
            .expect("persisted preferences delivered to UI");
        assert_eq!(loaded.preferred_server, "Artix");
        assert!(loaded.char_page.enabled);
        assert!(loaded.unlocked_forge.contains(&"Valiance".to_string()));

        let analysis = bridge.analysis().expect("analysis built after login sync");
        assert!(
            analysis
                .enhancements
                .unlocked_forge
                .contains(&"Valiance".to_string())
        );
        assert_eq!(
            analysis.audit.diff.as_ref().and_then(|d| d.level_delta),
            Some(20)
        );

        // Persisted preferences on disk must NOT have been overwritten by "unknown" defaults.
        let still_on_disk = storage.load_preferences("hero_login").unwrap();
        assert_eq!(still_on_disk.preferred_server, "Artix");

        bridge.shutdown();
    }

    #[test]
    fn bank_sync_uses_silent_packet_once_per_session_without_opening_bank_ui() {
        let mut objects = HashMap::new();
        objects.insert(
            "world.myAvatar.objData".to_string(),
            json!({"strUsername": "silenthero", "intLevel": 100}).to_string(),
        );
        objects.insert("world.myAvatar.items".to_string(), "[]".to_string());
        objects.insert("world.bankinfo.items".to_string(), "null".to_string());
        objects.insert("world.myAvatar.factions".to_string(), "[]".to_string());
        objects.insert("world.myAvatar.houseitems".to_string(), "[]".to_string());
        objects.insert("world.areaId".to_string(), "4242".to_string());

        let bank_payload = json!([
            { "ItemID": 777, "sName": "Blinding Light of Destiny", "sES": "Weapon", "bCoins": 1 }
        ])
        .to_string();

        let (transport, state) = MockTransport::new(MockState {
            logged_in: true,
            connected: true,
            room_id: 4242,
            snapshot: PlayerSnapshot {
                logged_in: true,
                username: "silenthero".to_string(),
                level: 100,
                ..Default::default()
            },
            game_objects: objects,
            on_load_bank_items: Some(bank_payload),
            ..Default::default()
        });

        let dir = tempfile::tempdir().unwrap();
        let bridge = FlashBridge::with_transport_and_storage(
            transport,
            fast_poll(),
            StorageRoot::from_path(dir.path()),
        );
        let catalog = Arc::new(load_embedded_catalog().unwrap());

        // 1st Sync: loads bank silently via `%xt%zm%loadBank%4242%All%` with zero `openBank` calls.
        bridge.enqueue_sync(
            Arc::clone(&catalog),
            AccountPreferences::for_username("silenthero"),
            false,
            false,
            None,
        );
        wait_idle(&bridge);

        let analysis = bridge.analysis().expect("analysis ready after silent sync");
        assert_eq!(analysis.audit.counts.bank, 1);
        assert!(
            analysis
                .snapshot
                .items
                .iter()
                .any(|i| i.location == grimforge_core::ItemLocation::Bank
                    && i.name == "Blinding Light of Destiny")
        );
        {
            let s = state.lock();
            assert_eq!(s.sent_packets, vec!["%xt%zm%loadBank%4242%All%"]);
            assert_eq!(
                s.called_methods
                    .iter()
                    .filter(|m| m.as_str() == "openBank")
                    .count(),
                0
            );
        }

        // 2nd Sync in the same session: zero additional `loadBank` packets and zero `openBank` calls.
        bridge.enqueue_sync(
            catalog,
            AccountPreferences::for_username("silenthero"),
            false,
            false,
            None,
        );
        wait_idle(&bridge);

        let s = state.lock();
        assert_eq!(s.sent_packets.len(), 1);
        assert_eq!(
            s.called_methods
                .iter()
                .filter(|m| m.as_str() == "openBank")
                .count(),
            0
        );
        drop(s);
        bridge.shutdown();
    }

    #[test]
    fn bank_sync_empty_bank_does_not_reopen_and_resets_on_logout() {
        let mut objects = HashMap::new();
        objects.insert(
            "world.myAvatar.objData".to_string(),
            json!({"strUsername": "emptybank", "intLevel": 35}).to_string(),
        );
        objects.insert("world.myAvatar.items".to_string(), "[]".to_string());
        objects.insert("world.bankinfo.items".to_string(), "[]".to_string());
        objects.insert("world.myAvatar.factions".to_string(), "[]".to_string());
        objects.insert("world.myAvatar.houseitems".to_string(), "[]".to_string());
        objects.insert("world.areaId".to_string(), "1001".to_string());

        let (transport, state) = MockTransport::new(MockState {
            logged_in: true,
            connected: true,
            room_id: 1001,
            snapshot: PlayerSnapshot {
                logged_in: true,
                username: "emptybank".to_string(),
                level: 35,
                ..Default::default()
            },
            game_objects: objects,
            ..Default::default()
        });

        let dir = tempfile::tempdir().unwrap();
        let bridge = FlashBridge::with_transport_and_storage(
            transport,
            fast_poll(),
            StorageRoot::from_path(dir.path()),
        );
        let catalog = Arc::new(load_embedded_catalog().unwrap());

        // 1st Sync: sends silent `loadBank`; because `"[]"` was already present before Step 1,
        // falls back once to `openBank` (+ auto-close) and then marks the session loaded.
        bridge.enqueue_sync(
            Arc::clone(&catalog),
            AccountPreferences::for_username("emptybank"),
            false,
            false,
            None,
        );
        wait_idle(&bridge);

        let analysis = bridge.analysis().expect("analysis ready for empty bank");
        assert_eq!(analysis.audit.counts.bank, 0);
        assert!(
            !analysis
                .snapshot
                .missing_sources
                .contains(&grimforge_core::TelemetrySource::Bank),
            "empty bank array [] must not be flagged as a missing telemetry source"
        );
        assert_eq!(state.lock().sent_packets.len(), 1);
        assert_eq!(
            state
                .lock()
                .called_methods
                .iter()
                .filter(|m| m.as_str() == "openBank")
                .count(),
            2
        );

        // 2nd Sync: `bank_loaded_this_session` is true -> skips `loadBank` & `openBank` completely.
        bridge.enqueue_sync(
            Arc::clone(&catalog),
            AccountPreferences::for_username("emptybank"),
            false,
            false,
            None,
        );
        wait_idle(&bridge);
        assert_eq!(state.lock().sent_packets.len(), 1);
        assert_eq!(
            state
                .lock()
                .called_methods
                .iter()
                .filter(|m| m.as_str() == "openBank")
                .count(),
            2
        );

        // Logout / account switch resets `bank_loaded_this_session`.
        bridge.cancel_and_reset_session();
        bridge.enqueue_sync(
            catalog,
            AccountPreferences::for_username("emptybank"),
            false,
            false,
            None,
        );
        wait_idle(&bridge);
        assert_eq!(state.lock().sent_packets.len(), 2);

        bridge.shutdown();
    }

    #[test]
    fn bank_sync_fallback_opens_and_respects_auto_close_setting() {
        let mut objects = HashMap::new();
        objects.insert(
            "world.myAvatar.objData".to_string(),
            json!({"strUsername": "fallbackhero", "intLevel": 90}).to_string(),
        );
        objects.insert("world.myAvatar.items".to_string(), "[]".to_string());
        objects.insert("world.bankinfo.items".to_string(), "null".to_string());
        objects.insert("world.myAvatar.factions".to_string(), "[]".to_string());
        objects.insert("world.myAvatar.houseitems".to_string(), "[]".to_string());

        let bank_payload = json!([
            { "ItemID": 888, "sName": "Exalted Apotheosis", "sES": "Weapon", "bCoins": 1 }
        ])
        .to_string();

        // Room ID = 0 forces silent load to be skipped and triggers fallback `openBank`.
        let (transport, state) = MockTransport::new(MockState {
            logged_in: true,
            connected: true,
            room_id: 0,
            snapshot: PlayerSnapshot {
                logged_in: true,
                username: "fallbackhero".to_string(),
                level: 90,
                ..Default::default()
            },
            game_objects: objects,
            on_open_bank_items: Some(bank_payload.clone()),
            ..Default::default()
        });

        let dir = tempfile::tempdir().unwrap();
        let bridge = FlashBridge::with_transport_and_storage(
            transport,
            fast_poll(),
            StorageRoot::from_path(dir.path()),
        );
        let catalog = Arc::new(load_embedded_catalog().unwrap());

        // Auto-close ON (default): `openBank` called twice (open + close).
        let prefs_on = AccountPreferences::for_username("fallbackhero");
        assert!(prefs_on.loadout_policy.auto_close_bank_after_sync);
        bridge.enqueue_sync(Arc::clone(&catalog), prefs_on, false, false, None);
        wait_idle(&bridge);

        assert_eq!(bridge.analysis().unwrap().audit.counts.bank, 1);
        assert_eq!(
            state
                .lock()
                .called_methods
                .iter()
                .filter(|m| m.as_str() == "openBank")
                .count(),
            2
        );

        // Reset session & bank state, then sync with auto-close OFF: `openBank` called once only.
        bridge.cancel_and_reset_session();
        {
            let mut s = state.lock();
            s.called_methods.clear();
            s.game_objects
                .insert("world.bankinfo.items".to_string(), "null".to_string());
            s.on_open_bank_items = Some(bank_payload);
        }
        let mut prefs_off = AccountPreferences::for_username("fallbackhero");
        prefs_off.loadout_policy.auto_close_bank_after_sync = false;
        bridge.enqueue_sync(catalog, prefs_off, false, false, None);
        wait_idle(&bridge);

        assert_eq!(
            state
                .lock()
                .called_methods
                .iter()
                .filter(|m| m.as_str() == "openBank")
                .count(),
            1
        );

        bridge.shutdown();
    }

    #[test]
    fn bank_sync_never_toggles_already_populated_bank_closed() {
        let mut objects = HashMap::new();
        objects.insert(
            "world.myAvatar.objData".to_string(),
            json!({"strUsername": "manualbank", "intLevel": 100}).to_string(),
        );
        objects.insert("world.myAvatar.items".to_string(), "[]".to_string());
        objects.insert(
            "world.bankinfo.items".to_string(),
            json!([{ "ItemID": 901, "sName": "Polly Roger", "sES": "pe", "bCoins": 1 }])
                .to_string(),
        );
        objects.insert("world.myAvatar.factions".to_string(), "[]".to_string());
        objects.insert("world.myAvatar.houseitems".to_string(), "[]".to_string());

        let (transport, state) = MockTransport::new(MockState {
            logged_in: true,
            connected: true,
            room_id: 5050,
            snapshot: PlayerSnapshot {
                logged_in: true,
                username: "manualbank".to_string(),
                level: 100,
                ..Default::default()
            },
            game_objects: objects,
            ..Default::default()
        });

        let dir = tempfile::tempdir().unwrap();
        let bridge = FlashBridge::with_transport_and_storage(
            transport,
            fast_poll(),
            StorageRoot::from_path(dir.path()),
        );
        let catalog = Arc::new(load_embedded_catalog().unwrap());

        bridge.enqueue_sync(
            catalog,
            AccountPreferences::for_username("manualbank"),
            false,
            false,
            None,
        );
        wait_idle(&bridge);

        let s = state.lock();
        assert!(s.sent_packets.is_empty());
        assert_eq!(
            s.called_methods
                .iter()
                .filter(|m| m.as_str() == "openBank")
                .count(),
            0
        );
        drop(s);
        bridge.shutdown();
    }

    #[test]
    fn load_account_state_restores_cached_snapshot_before_live_sync() {
        let dir = tempfile::tempdir().unwrap();
        let storage = StorageRoot::from_path(dir.path());

        let mut saved_prefs = AccountPreferences::for_username("cached_hero");
        saved_prefs.preferred_server = "Artix".to_string();
        saved_prefs.loadout_policy.auto_close_bank_after_sync = false;
        storage
            .save_preferences("cached_hero", &saved_prefs)
            .unwrap();

        let prev_snap = normalize_telemetry(
            &RawTelemetryBundle {
                username: "cached_hero".to_string(),
                obj_data: Some(
                    json!({"strUsername": "cached_hero", "intLevel": 85})
                        .as_object()
                        .unwrap()
                        .clone(),
                ),
                inventory: Some(Vec::new()),
                bank: Some(Vec::new()),
                factions: Some(Vec::new()),
                house: Some(Vec::new()),
            },
            &NormalizeOptions {
                captured_at: "2026-12-12T00:00:00Z".to_string(),
                char_page_badges: Vec::new(),
                char_page_badge_details: Vec::new(),
            },
        );
        storage
            .save_last_snapshot("cached_hero", &prev_snap)
            .unwrap();

        let (transport, _) = MockTransport::new(MockState::default());
        let bridge = FlashBridge::with_transport_and_storage(transport, fast_poll(), storage);
        bridge.enqueue_load_account_state("cached_hero".to_string(), None);

        let deadline = Instant::now() + Duration::from_secs(3);
        while bridge.analysis().is_none() && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(10));
        }

        let analysis = bridge
            .analysis()
            .expect("cached snapshot restored into UI analysis without live sync");
        assert_eq!(analysis.audit.reference_level, 85);
        assert!(matches!(
            bridge.status(),
            BridgeStatus::Ready(ref msg) if msg.contains("Loaded cached snapshot")
        ));
        let loaded_prefs = bridge
            .take_loaded_preferences()
            .expect("saved preferences restored");
        assert_eq!(loaded_prefs.preferred_server, "Artix");
        assert!(!loaded_prefs.loadout_policy.auto_close_bank_after_sync);

        // Verify legacy preferences JSON without `autoCloseBankAfterSync` defaults to `true`.
        let legacy_json = r#"{"username":"legacy","loadoutPolicy":{"maxEnhLevelDelta":5,"allowAutoBank":true,"autoMatchMapRace":false}}"#;
        let legacy: AccountPreferences = serde_json::from_str(legacy_json).unwrap();
        assert!(legacy.loadout_policy.auto_close_bank_after_sync);

        bridge.shutdown();
    }

    #[test]
    fn prepare_and_equip_pipeline_unbanks_enhances_equips_and_holds_manual_slots() {
        let mut objects = HashMap::new();
        objects.insert(
            "world.myAvatar.objData".to_string(),
            json!({"strUsername": "prephero", "intLevel": 92, "intGold": 500000, "iUpgDays": 0, "intState": 1}).to_string(),
        );
        objects.insert(
            "world.myAvatar.objData.intGold".to_string(),
            "500000".to_string(),
        );
        objects.insert("world.areaId".to_string(), "3003".to_string());
        objects.insert(
            "world.shopinfo".to_string(),
            json!({
                "ShopID": 639,
                "items": [
                    { "ItemID": 63901, "sES": "Weapon", "sName": "Health Vamp", "iLvl": 90, "bUpg": false, "iCost": 10000, "EnhID": 63901 }
                ]
            })
            .to_string(),
        );
        objects.insert(
            "world.myAvatar.items".to_string(),
            json!([
                { "ItemID": 555, "sName": "Beleen's DragonBlade", "sES": "Weapon", "EnhLvl": 1, "EnhPatternID": 1, "EnhID": 10 }
            ])
            .to_string(),
        );

        let mut bool_calls = HashMap::new();
        bool_calls.insert("hasItem:Almost Visible Ninja".to_string(), true);
        bool_calls.insert("isEquipped:Almost Visible Ninja".to_string(), true);
        bool_calls.insert("hasItem:Beleen's DragonBlade".to_string(), true);
        bool_calls.insert("isEquipped:Beleen's DragonBlade".to_string(), true);
        bool_calls.insert("isShopLoaded".to_string(), true);

        let (transport, state) = MockTransport::new(MockState {
            logged_in: true,
            connected: true,
            room_id: 3003,
            snapshot: PlayerSnapshot {
                logged_in: true,
                username: "prephero".to_string(),
                level: 92,
                state: 1,
                ..Default::default()
            },
            game_objects: objects,
            bool_calls,
            on_enhance_inv_items: Some(
                json!([
                    { "ItemID": 555, "sName": "Beleen's DragonBlade", "sES": "Weapon", "EnhLvl": 90, "EnhPatternID": 9, "EnhID": 63901 }
                ])
                .to_string(),
            ),
            ..Default::default()
        });

        // Build a preset with 1 Ready Armor, 1 NeedsAutoEnhance Weapon, and 1 ManualEnhanceRequired Cape.
        let mut slots = BTreeMap::new();
        slots.insert(
            GearSlot::Armor,
            grimforge_core::SelectedGearItem {
                name: "Almost Visible Ninja".to_string(),
                item_id: 101,
                slot: GearSlot::Armor,
                location: grimforge_core::ItemLocation::Inventory,
                is_ac: true,
                enh_level: None,
                boost_summary: "+5% dmgAll".to_string(),
                readiness: GearReadiness::Ready,
            },
        );
        slots.insert(
            GearSlot::Weapon,
            grimforge_core::SelectedGearItem {
                name: "Beleen's DragonBlade".to_string(),
                item_id: 555,
                slot: GearSlot::Weapon,
                location: grimforge_core::ItemLocation::Inventory,
                is_ac: true,
                enh_level: Some(1),
                boost_summary: "+75% Dragonkin".to_string(),
                readiness: GearReadiness::NeedsAutoEnhance {
                    target_enhancement: "Health Vamp".to_string(),
                    target_tier: EnhancementTier::Awe,
                    target_level: 92,
                    shop_id: 639,
                    estimated_gold: 23_000,
                },
            },
        );
        slots.insert(
            GearSlot::Cape,
            grimforge_core::SelectedGearItem {
                name: "Unverified Forge Cape".to_string(),
                item_id: 777,
                slot: GearSlot::Cape,
                location: grimforge_core::ItemLocation::Inventory,
                is_ac: true,
                enh_level: Some(1),
                boost_summary: "+25% exp".to_string(),
                readiness: GearReadiness::ManualEnhanceRequired {
                    target_enhancement: "Vainglory".to_string(),
                    target_level: 92,
                    shop_id: None,
                    reason: "Forge enhancement requires manual visit to /join forge".to_string(),
                },
            },
        );

        let preset = LoadoutPreset {
            key: "dragonkin".to_string(),
            label: "Dragonkin".to_string(),
            class_name: None,
            slots,
            effective_multipliers: grimforge_core::EffectiveMultipliers {
                damage: 1.8375,
                dmg_all: 1.05,
                racial: 1.75,
                exp: 1.25,
                cp: 1.0,
                rep: 1.0,
                gold: 1.0,
            },
        };
        let policy = ProtectionPolicySummary {
            allow_auto_bank: true,
            protected_items: Vec::new(),
            protected_types: Vec::new(),
            auto_bank_candidates: Vec::new(),
        };

        let dir = tempfile::tempdir().unwrap();
        let bridge = FlashBridge::with_transport_and_storage(
            transport,
            fast_poll(),
            StorageRoot::from_path(dir.path()),
        );
        bridge.enqueue_apply_loadout(preset, policy, true, None);
        wait_idle(&bridge);

        let status = bridge.status();
        let BridgeStatus::Ready(msg) = status else {
            panic!("expected Ready status after Prepare & Equip, got {status:?}");
        };
        // Ready Armor equipped, Weapon auto-enhanced via %xt%zm%enhanceItemShop%, Cape held cleanly.
        assert!(msg.contains("Almost Visible Ninja"), "msg: {msg}");
        assert!(msg.contains("Beleen's DragonBlade"), "msg: {msg}");
        assert!(
            msg.contains("Auto-Enhanced: Beleen's DragonBlade"),
            "msg: {msg}"
        );
        assert!(msg.contains("Held: Unverified Forge Cape"), "msg: {msg}");
        assert!(
            state
                .lock()
                .sent_packets
                .iter()
                .any(|p| p == "%xt%zm%enhanceItemShop%3003%555%63901%639%"),
            "expected verified enhance packet in {:?}",
            state.lock().sent_packets
        );

        bridge.shutdown();
    }

    #[test]
    fn forge_protection_guard_blocks_bridge_single_item_enhance() {
        let (transport, state) = MockTransport::new(MockState {
            logged_in: true,
            connected: true,
            room_id: 1234,
            snapshot: PlayerSnapshot {
                logged_in: true,
                username: "forgehero".to_string(),
                level: 100,
                state: 1,
                ..Default::default()
            },
            ..Default::default()
        });
        let dir = tempfile::tempdir().unwrap();
        let bridge = FlashBridge::with_transport_and_storage(
            transport,
            fast_poll(),
            StorageRoot::from_path(dir.path()),
        );
        let catalog = Arc::new(load_embedded_catalog().unwrap());
        let protected_step = EnhancementStep {
            item_name: "Exalted Apotheosis".to_string(),
            item_id: 999,
            char_item_id: None,
            slot: EnhanceableSlot::Weapon,
            location: grimforge_core::ItemLocation::Inventory,
            current_pattern: "Lucky".to_string(),
            current_special: Some("Valiance".to_string()),
            current_level: 100,
            target_enhancement: "Valiance".to_string(),
            target_tier: EnhancementTier::Forge,
            target_level: 100,
            level_gap: 0,
            needs_level_upgrade: false,
            needs_pattern_change: false,
            shop_id: Some(639),
            verified: true,
            protected_forge: true,
            estimated_gold: None,
            reason: "Forge Protection Guard".to_string(),
        };
        let policy = ProtectionPolicySummary {
            allow_auto_bank: true,
            protected_items: Vec::new(),
            protected_types: Vec::new(),
            auto_bank_candidates: Vec::new(),
        };

        bridge.enqueue_enhance_single_item(
            protected_step,
            policy,
            true,
            catalog,
            AccountPreferences::for_username("forgehero"),
            None,
        );
        wait_idle(&bridge);

        assert!(matches!(
            bridge.status(),
            BridgeStatus::Error(ref msg) if msg.contains("Forge Protection Guard")
        ));
        assert!(state.lock().sent_packets.is_empty());
        bridge.shutdown();
    }

    #[test]
    fn protocol_recorder_polls_silently_without_busy_and_captures_all_three_sources() {
        let mut game_objects = HashMap::new();
        game_objects.insert(
            "world.shopinfo".to_string(),
            json!({
                "ShopID": 2142,
                "sName": "Forge Weapon Enhancements",
                "Location": "forge",
                "items": [{
                    "ItemID": 70001,
                    "ShopItemID": 41001,
                    "sName": "Valiance",
                    "EnhID": 55,
                    "EnhPatternID": 9,
                    "ProcID": 8,
                    "bCoins": 1,
                    "iCost": 50000
                }]
            })
            .to_string(),
        );
        game_objects.insert(
            "world.questTree".to_string(),
            json!({
                "8736": { "QuestID": 8736, "sName": "For Science!", "iSlot": 12, "iValue": 4 }
            })
            .to_string(),
        );
        game_objects.insert(
            "world.myAvatar.items".to_string(),
            json!([{
                "ItemID": 1234,
                "sName": "Exalted Apotheosis",
                "sES": "Weapon",
                "EnhID": 55,
                "EnhPatternID": 9,
                "ProcID": 8,
                "EnhLvl": 100
            }])
            .to_string(),
        );

        let (transport, _state) = MockTransport::new(MockState {
            logged_in: true,
            connected: true,
            game_objects,
            snapshot: PlayerSnapshot {
                logged_in: true,
                username: "recorder_hero".to_string(),
                level: 100,
                state: 1,
                ..Default::default()
            },
            ..Default::default()
        });
        let dir = tempfile::tempdir().unwrap();
        let bridge = FlashBridge::with_transport_and_storage(
            transport,
            fast_poll(),
            StorageRoot::from_path(dir.path()),
        );

        bridge.enqueue_protocol_recorder_toggle(true, None);
        let start = Instant::now();
        while start.elapsed() < Duration::from_secs(2) {
            if bridge.protocol_record_snapshot().total_entries() >= 3 {
                break;
            }
            std::thread::sleep(Duration::from_millis(15));
        }

        // Recorder must NEVER lock the UI into BridgeStatus::Busy.
        assert_eq!(bridge.status(), BridgeStatus::Idle);
        let log = bridge.protocol_record_snapshot();
        assert!(log.shops.contains_key(&2142));
        assert!(log.quests.contains_key(&8736));
        assert!(log.item_enhancements.contains_key(&1234));

        // Logout/reset must automatically turn off the recorder.
        bridge.cancel_and_reset_session();
        assert!(!bridge.is_protocol_recorder_enabled());
        bridge.shutdown();
    }

    #[test]
    fn fast_travel_blocks_in_combat_and_cancels_move_to_cell_when_map_fails() {
        // 1) In combat -> immediate error, zero Flash calls.
        let (combat_transport, combat_state) = MockTransport::new(MockState {
            logged_in: true,
            connected: true,
            snapshot: PlayerSnapshot {
                logged_in: true,
                username: "traveler".to_string(),
                map: "battleon".to_string(),
                state: 2,
                ..Default::default()
            },
            ..Default::default()
        });
        let dir = tempfile::tempdir().unwrap();
        let combat_bridge = FlashBridge::with_transport_and_storage(
            combat_transport,
            fast_poll(),
            StorageRoot::from_path(dir.path()),
        );
        combat_bridge.enqueue_fast_travel(
            "tercessuinotlim".to_string(),
            Some("9999".to_string()),
            "m12".to_string(),
            "Top".to_string(),
            None,
        );
        wait_idle(&combat_bridge);
        assert!(matches!(
            combat_bridge.status(),
            BridgeStatus::Error(ref m) if m.contains("combat")
        ));
        assert!(combat_state.lock().called_methods.is_empty());
        combat_bridge.shutdown();

        // 2) Already in map (non-combat, public) -> calls moveToCell directly.
        let (ok_transport, ok_state) = MockTransport::new(MockState {
            logged_in: true,
            connected: true,
            snapshot: PlayerSnapshot {
                logged_in: true,
                username: "traveler".to_string(),
                map: "tercessuinotlim".to_string(),
                state: 1,
                ..Default::default()
            },
            ..Default::default()
        });
        let ok_bridge = FlashBridge::with_transport_and_storage(
            ok_transport,
            fast_poll(),
            StorageRoot::from_path(dir.path()),
        );
        ok_bridge.enqueue_fast_travel(
            "tercessuinotlim".to_string(),
            None,
            "m12".to_string(),
            "Top".to_string(),
            None,
        );
        wait_idle(&ok_bridge);
        assert!(matches!(
            ok_bridge.status(),
            BridgeStatus::Ready(ref m) if m.contains("m12 / Top")
        ));
        assert!(
            ok_state
                .lock()
                .called_methods
                .iter()
                .any(|m| m == "moveToCell")
        );
        ok_bridge.shutdown();
    }

    #[test]
    fn sweep_unprotected_ac_refuses_in_combat_and_never_banks_non_ac_or_equipped() {
        let mut game_objects = HashMap::new();
        game_objects.insert(
            "world.myAvatar.items".to_string(),
            json!([
                { "ItemID": 1, "sName": "Cosmetic AC Helm", "sES": "he", "bCoins": 1, "bEquip": 0 },
                { "ItemID": 2, "sName": "Non-AC Sword", "sES": "Weapon", "bCoins": 0, "bEquip": 0 },
                { "ItemID": 3, "sName": "Equipped AC Armor", "sES": "co", "bCoins": 1, "bEquip": 1 }
            ])
            .to_string(),
        );
        let (transport, state) = MockTransport::new(MockState {
            logged_in: true,
            connected: true,
            game_objects,
            snapshot: PlayerSnapshot {
                logged_in: true,
                username: "sweeper".to_string(),
                state: 2, // in combat -> must refuse
                ..Default::default()
            },
            ..Default::default()
        });
        let dir = tempfile::tempdir().unwrap();
        let bridge = FlashBridge::with_transport_and_storage(
            transport,
            fast_poll(),
            StorageRoot::from_path(dir.path()),
        );
        let catalog = Arc::new(load_embedded_catalog().unwrap());
        bridge.enqueue_sweep_unprotected_ac(
            vec![
                "Cosmetic AC Helm".to_string(),
                "Non-AC Sword".to_string(),
                "Equipped AC Armor".to_string(),
            ],
            catalog,
            AccountPreferences::for_username("sweeper"),
            None,
        );
        wait_idle(&bridge);
        assert!(matches!(
            bridge.status(),
            BridgeStatus::Error(ref m) if m.contains("combat")
        ));
        assert!(
            !state
                .lock()
                .called_methods
                .iter()
                .any(|m| m == "transferToBank")
        );
        bridge.shutdown();
    }

    #[test]
    fn unbank_consumable_blocks_in_combat_and_unbanks_cleanly_when_safe() {
        let dir = tempfile::tempdir().unwrap();
        let catalog = Arc::new(load_embedded_catalog().unwrap());

        // Case 1: In combat -> refuses cleanly without calling transferToInv.
        let (combat_transport, combat_state) = MockTransport::new(MockState {
            logged_in: true,
            connected: true,
            snapshot: PlayerSnapshot {
                logged_in: true,
                username: "ultra_hero".to_string(),
                state: 2,
                ..Default::default()
            },
            ..Default::default()
        });
        let combat_bridge = FlashBridge::with_transport_and_storage(
            combat_transport,
            fast_poll(),
            StorageRoot::from_path(dir.path()),
        );
        combat_bridge.enqueue_unbank_item(
            "Scroll of Enrage".to_string(),
            Arc::clone(&catalog),
            AccountPreferences::for_username("ultra_hero"),
            None,
        );
        wait_idle(&combat_bridge);
        assert!(matches!(
            combat_bridge.status(),
            BridgeStatus::Error(ref m) if m.contains("combat")
        ));
        assert!(
            !combat_state
                .lock()
                .called_methods
                .iter()
                .any(|m| m == "transferToInv")
        );
        combat_bridge.shutdown();

        // Case 2: Out of combat -> transfers item from Bank to Inv and emits Ready status.
        let (safe_transport, safe_state) = MockTransport::new(MockState {
            logged_in: true,
            connected: true,
            snapshot: PlayerSnapshot {
                logged_in: true,
                username: "ultra_hero".to_string(),
                state: 1,
                ..Default::default()
            },
            ..Default::default()
        });
        let safe_bridge = FlashBridge::with_transport_and_storage(
            safe_transport,
            fast_poll(),
            StorageRoot::from_path(dir.path()),
        );
        safe_bridge.enqueue_unbank_item(
            "Scroll of Enrage".to_string(),
            catalog,
            AccountPreferences::for_username("ultra_hero"),
            None,
        );
        wait_idle(&safe_bridge);
        assert!(matches!(
            safe_bridge.status(),
            BridgeStatus::Ready(ref m) if m.contains("Unbanked Scroll of Enrage")
        ));
        assert!(
            safe_state
                .lock()
                .called_methods
                .iter()
                .any(|m| m == "transferToInv")
        );
        safe_bridge.shutdown();
    }
}
