//! Runtime `FlashHost` guard decorator for Context-Aware Bot Options Guard (Q1/Q3/Q4/Q6)
//! and Disconnect-Only Tiered Server Auto-Relogin (Q6–Q10).
//!
//! Installed once per tab in `app/src/player.rs` around the upstream `RuffleFlashHost`.
//! Never modifies `bot/` or `host/`.

use grimforge_core::{
    AppliedOptionsGuard, ReloginPollDecision, TieredReloginState, UserBotOptionPrefs,
    should_allow_relogin,
};
use grimlite_bot::Bot;
use grimlite_bot::host::{BotError, FlashArg, FlashHost};
use parking_lot::Mutex;
use std::sync::{Arc, Weak};
use std::time::{Duration, Instant};

/// Shared per-tab guard and tiered relogin state.
#[derive(Debug)]
pub struct GuardRuntimeState {
    pub user_prefs: UserBotOptionPrefs,
    pub effective_skip_cutscenes: Option<bool>,
    pub relogin: TieredReloginState,
    pub manual_logout: bool,
    pub was_afk_logout: bool,
    pub last_logged_in: bool,
    pub last_bot_running: bool,
    pub guard_enabled: bool,
    epoch: Instant,
}

impl Default for GuardRuntimeState {
    fn default() -> Self {
        Self {
            user_prefs: UserBotOptionPrefs::default(),
            effective_skip_cutscenes: None,
            relogin: TieredReloginState::default(),
            manual_logout: false,
            was_afk_logout: false,
            last_logged_in: false,
            last_bot_running: false,
            guard_enabled: true,
            epoch: Instant::now(),
        }
    }
}

impl GuardRuntimeState {
    fn elapsed(&self) -> Duration {
        self.epoch.elapsed()
    }
}

type GuardRegistryEntry = (Weak<Bot>, Arc<Mutex<GuardRuntimeState>>);
static REGISTRY: Mutex<Vec<GuardRegistryEntry>> = Mutex::new(Vec::new());

/// Returns (or creates) the shared [`GuardRuntimeState`] bound to a specific `Arc<Bot>` tab.
/// Uses `Weak::ptr_eq` so dropped tabs are pruned automatically with zero pointer-reuse risk.
#[must_use]
pub fn shared_guard_state(bot: &Arc<Bot>) -> Arc<Mutex<GuardRuntimeState>> {
    let mut reg = REGISTRY.lock();
    reg.retain(|(weak, _)| weak.strong_count() > 0);
    if let Some((_, existing)) = reg
        .iter()
        .find(|(weak, _)| weak.as_ptr() == Arc::as_ptr(bot))
    {
        return Arc::clone(existing);
    }
    let state = Arc::new(Mutex::new(GuardRuntimeState::default()));
    reg.push((Arc::downgrade(bot), Arc::clone(&state)));
    state
}

/// Returns the user's current guarded bot option preferences for `bot`.
#[must_use]
pub fn user_prefs_for_bot(bot: &Arc<Bot>) -> UserBotOptionPrefs {
    shared_guard_state(bot).lock().user_prefs.clone()
}

/// Updates the user's live guarded bot option preferences for `bot`.
pub fn sync_user_prefs(bot: &Arc<Bot>, prefs: UserBotOptionPrefs) {
    let state_arc = shared_guard_state(bot);
    let mut state = state_arc.lock();
    state.user_prefs = prefs;
}

/// Synchronizes `GuardedFlashHost` immediately from `bot.options` whenever the user toggles
/// live gameplay/render controls in either GrimForge Options or inline `GameOptionsWindow`,
/// preventing the guard from silently reverting explicit user toggles (e.g. Lag Killer).
pub fn sync_from_live_bot_options(bot: &Arc<Bot>) {
    let live = bot.options.get();
    let state_arc = shared_guard_state(bot);
    let mut state = state_arc.lock();
    state.user_prefs.provoke_monsters = live.provoke_monsters;
    state.user_prefs.lag_killer = live.lag_killer;
    state.user_prefs.hide_players = live.hide_players;
    state.user_prefs.disable_animations = live.disable_animations;
    state.user_prefs.walk_speed_enabled = live.walk_speed_enabled;
    state.user_prefs.walk_speed = live.walk_speed.clamp(1, 99);
    state.effective_skip_cutscenes = Some(live.skip_cutscenes);
}

/// Updates the runtime guard after a `.gbot` passes through `prepare_gbot_for_engine`.
pub fn record_bot_loaded(bot: &Arc<Bot>, guard: &AppliedOptionsGuard) {
    let state_arc = shared_guard_state(bot);
    let mut state = state_arc.lock();
    state.effective_skip_cutscenes = Some(guard.skip_cutscenes);
    if !guard.effective_server.trim().is_empty() {
        state.user_prefs.preferred_server = guard.effective_server.clone();
    }
    // Loading a bot must never trigger or continue a stale relogin cycle.
    state.relogin.reset();
    state.manual_logout = false;
    state.was_afk_logout = false;
}

/// Marks whether the user explicitly logged out (suppresses auto-relogin per Q10).
pub fn mark_manual_logout(bot: &Arc<Bot>, manual: bool) {
    let state_arc = shared_guard_state(bot);
    let mut state = state_arc.lock();
    state.manual_logout = manual;
    if manual {
        state.relogin.reset();
    }
}

/// Resets relogin state cleanly when the bot stops (Q6).
/// Note: `Externalizer.aggroMonsters()` takes 0 arguments in AS3, so we never pass `Bool(false)`.
pub fn on_bot_stopped(bot: &Arc<Bot>) {
    let state_arc = shared_guard_state(bot);
    let mut state = state_arc.lock();
    state.relogin.reset();
    state.last_bot_running = false;
}

/// Decorator around an upstream [`FlashHost`] that enforces the Options Guard and
/// disconnect-only tiered auto-relogin at runtime (including for `CmdLoadBot` sub-bots).
pub struct GuardedFlashHost {
    inner: Arc<dyn FlashHost>,
    bot: Weak<Bot>,
    state: Arc<Mutex<GuardRuntimeState>>,
}

impl GuardedFlashHost {
    #[must_use]
    pub fn new(inner: Arc<dyn FlashHost>, bot: Arc<Bot>) -> Self {
        let state = shared_guard_state(&bot);
        Self {
            inner,
            bot: Arc::downgrade(&bot),
            state,
        }
    }

    #[cfg(test)]
    pub(crate) fn with_state(
        inner: Arc<dyn FlashHost>,
        bot: Arc<Bot>,
        state: Arc<Mutex<GuardRuntimeState>>,
    ) -> Self {
        Self {
            inner,
            bot: Arc::downgrade(&bot),
            state,
        }
    }

    fn push_debug(&self, msg: String) {
        if let Some(bot) = self.bot.upgrade() {
            bot.logs.push_debug(msg);
        }
    }

    fn bot_is_running(&self) -> bool {
        self.bot.upgrade().is_some_and(|b| b.runner.is_running())
    }

    fn afk_relogin_allowed(&self) -> bool {
        self.bot.upgrade().is_some_and(|b| {
            let cfg = b.runner.config();
            cfg.auto_relogin && cfg.auto_relogin_any
        })
    }

    fn handle_stop_transition_if_needed(&self, running: bool) {
        let transitioned_to_stop = {
            let mut st = self.state.lock();
            let was = st.last_bot_running;
            st.last_bot_running = running;
            if was && !running {
                st.relogin.reset();
                true
            } else {
                false
            }
        };
        if transitioned_to_stop {
            // `Externalizer.aggroMonsters()` takes 0 args; cancel target instead of triggering AS3 Error #1063.
            let _ = self.inner.call("cancelTarget", &[]);
        }
    }

    fn arg_str(arg: Option<&FlashArg>) -> String {
        match arg {
            Some(FlashArg::String(s)) => s.clone(),
            _ => String::new(),
        }
    }

    fn call_with_now(
        &self,
        name: &str,
        args: &[FlashArg],
        now: Duration,
    ) -> Result<String, BotError> {
        let running = self.bot_is_running();
        self.handle_stop_transition_if_needed(running);

        match name {
            "logout" => {
                let mut st = self.state.lock();
                if running && self.afk_relogin_allowed() {
                    st.was_afk_logout = true;
                } else {
                    st.manual_logout = true;
                    st.relogin.reset();
                }
                drop(st);
                self.inner.call(name, args)
            }
            "relogin" => {
                // Verify live login state directly so we NEVER relogin while InGame (Q10).
                let live_logged_in = self
                    .inner
                    .call("isLoggedIn", &[])
                    .ok()
                    .is_some_and(|s| s.trim().eq_ignore_ascii_case("true"));
                let (allowed, user_server) = {
                    let mut st = self.state.lock();
                    st.last_logged_in = live_logged_in;
                    let allow = should_allow_relogin(
                        running,
                        live_logged_in,
                        st.manual_logout,
                        self.afk_relogin_allowed(),
                        st.was_afk_logout,
                    );
                    let user_srv = st.user_prefs.preferred_server.clone();
                    if allow {
                        st.relogin.begin_or_advance(&user_srv, &[], now);
                    } else {
                        st.relogin.reset();
                    }
                    (allow, user_srv)
                };
                if !allowed {
                    self.push_debug(
                        "[AutoRelogin] Suppressed relogin (InGame, stopped, or manual logout)"
                            .to_string(),
                    );
                    return Ok("false".to_string());
                }
                self.push_debug(format!(
                    "[AutoRelogin] Starting tiered relogin from '{user_server}'"
                ));
                self.inner.call(name, args)
            }
            "connectServer" => {
                let requested = Self::arg_str(args.first());
                let (should_override, chosen) = {
                    let mut st = self.state.lock();
                    if st.relogin.is_active() || (running && !st.last_logged_in) {
                        let user_srv = st.user_prefs.preferred_server.clone();
                        let srv =
                            st.relogin
                                .select_server_for_connect(&requested, &user_srv, &[], now);
                        (true, srv)
                    } else {
                        (false, requested.clone())
                    }
                };
                if should_override {
                    if !chosen.eq_ignore_ascii_case(&requested) {
                        self.push_debug(format!(
                            "[AutoRelogin] connectServer '{requested}' → '{chosen}'"
                        ));
                    }
                    self.inner
                        .call("connectServer", &[FlashArg::String(chosen)])
                } else {
                    self.inner.call(name, args)
                }
            }
            "isLoggedIn" => {
                let res = self.inner.call(name, args)?;
                let logged_in = res.trim().eq_ignore_ascii_case("true");
                let mut st = self.state.lock();
                st.last_logged_in = logged_in;
                if logged_in {
                    st.manual_logout = false;
                    st.was_afk_logout = false;
                }
                Ok(res)
            }
            "isMapLoading" => {
                let res = self.inner.call(name, args)?;
                let map_loading = res.trim().eq_ignore_ascii_case("true");
                let decision = {
                    let mut st = self.state.lock();
                    let logged_in = st.last_logged_in;
                    st.relogin.on_login_poll(logged_in, map_loading, now)
                };
                match decision {
                    ReloginPollDecision::Idle | ReloginPollDecision::Waiting => {}
                    ReloginPollDecision::Connected { server } => {
                        self.push_debug(format!("[AutoRelogin] Connected to '{server}'"));
                    }
                    ReloginPollDecision::SwitchServer { to, log_line, .. } => {
                        self.push_debug(log_line);
                        let _ = self.inner.call("connectServer", &[FlashArg::String(to)]);
                    }
                    ReloginPollDecision::CycleExhausted { log_line, .. } => {
                        self.push_debug(log_line);
                    }
                }
                Ok(res)
            }
            // Runtime Options Guard (Q1/Q3/Q4/Q6) — protects against `.gbot` / `CmdLoadBot` overrides.
            "aggroMonsters" => {
                let is_explicit_disable = matches!(args.first(), Some(FlashArg::Bool(false)));
                if is_explicit_disable {
                    return self.inner.call(name, args);
                }
                let allow_provoke = {
                    let st = self.state.lock();
                    !st.guard_enabled || st.user_prefs.provoke_monsters
                };
                if allow_provoke {
                    self.inner.call(name, args)
                } else {
                    Ok("false".to_string())
                }
            }
            "setLagKiller" => {
                // Always allow Low Resource Mode / Eco mode to engage Lag Killer.
                let low_res = self
                    .bot
                    .upgrade()
                    .is_some_and(|b| b.options.is_low_resource_mode());
                let val = {
                    let st = self.state.lock();
                    if st.guard_enabled {
                        st.user_prefs.lag_killer || low_res
                    } else {
                        return self.inner.call(name, args);
                    }
                };
                self.inner.call(name, &[FlashArg::Bool(val)])
            }
            "setHidePlayers" => {
                let val = {
                    let st = self.state.lock();
                    if st.guard_enabled {
                        st.user_prefs.hide_players
                    } else {
                        return self.inner.call(name, args);
                    }
                };
                self.inner.call(name, &[FlashArg::Bool(val)])
            }
            "setDisableAnimations" => {
                let val = {
                    let st = self.state.lock();
                    if st.guard_enabled {
                        st.user_prefs.disable_animations
                    } else {
                        return self.inner.call(name, args);
                    }
                };
                self.inner.call(name, &[FlashArg::Bool(val)])
            }
            "setWalkSpeedOpt" => {
                let (enabled, speed) = {
                    let st = self.state.lock();
                    if st.guard_enabled {
                        (
                            st.user_prefs.walk_speed_enabled,
                            st.user_prefs.walk_speed.clamp(1, 99),
                        )
                    } else {
                        return self.inner.call(name, args);
                    }
                };
                self.inner
                    .call(name, &[FlashArg::Bool(enabled), FlashArg::from(speed)])
            }
            "setSkipCutscenes" => {
                let val_opt = {
                    let st = self.state.lock();
                    st.guard_enabled
                        .then_some(st.effective_skip_cutscenes)
                        .flatten()
                };
                if let Some(val) = val_opt {
                    self.inner.call(name, &[FlashArg::Bool(val)])
                } else {
                    self.inner.call(name, args)
                }
            }
            _ => self.inner.call(name, args),
        }
    }
}

impl FlashHost for GuardedFlashHost {
    fn call(&self, name: &str, args: &[FlashArg]) -> Result<String, BotError> {
        let now = self.state.lock().elapsed();
        self.call_with_now(name, args, now)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering};

    struct MockHost {
        logged_in: AtomicBool,
        map_loading: AtomicBool,
        calls: Mutex<Vec<(String, String)>>,
    }

    impl MockHost {
        fn new(logged_in: bool) -> Self {
            Self {
                logged_in: AtomicBool::new(logged_in),
                map_loading: AtomicBool::new(true),
                calls: Mutex::new(Vec::new()),
            }
        }

        fn take_calls(&self) -> Vec<(String, String)> {
            std::mem::take(&mut *self.calls.lock())
        }
    }

    impl FlashHost for MockHost {
        fn call(&self, name: &str, args: &[FlashArg]) -> Result<String, BotError> {
            let summary = args
                .iter()
                .map(|a| format!("{a:?}"))
                .collect::<Vec<_>>()
                .join(",");
            self.calls.lock().push((name.to_string(), summary));
            match name {
                "isLoggedIn" => Ok(if self.logged_in.load(Ordering::Acquire) {
                    "true"
                } else {
                    "false"
                }
                .to_string()),
                "isMapLoading" => Ok(if self.map_loading.load(Ordering::Acquire) {
                    "true"
                } else {
                    "false"
                }
                .to_string()),
                _ => Ok("true".to_string()),
            }
        }
    }

    #[test]
    fn suppresses_relogin_while_ingame_or_stopped() {
        let bot = Bot::new();
        let mock = Arc::new(MockHost::new(true));
        let state = Arc::new(Mutex::new(GuardRuntimeState::default()));
        let guarded = GuardedFlashHost::with_state(mock.clone(), Arc::clone(&bot), state);

        let res = guarded
            .call_with_now("relogin", &[], Duration::from_secs(0))
            .unwrap();
        assert_eq!(res, "false");
        let calls = mock.take_calls();
        assert!(!calls.iter().any(|(name, _)| name == "relogin"));
    }

    #[test]
    fn enforces_options_guard_and_story_skip_cutscenes() {
        let bot = Bot::new();
        let mock = Arc::new(MockHost::new(true));
        let state = Arc::new(Mutex::new(GuardRuntimeState {
            user_prefs: UserBotOptionPrefs {
                provoke_monsters: false,
                lag_killer: false,
                hide_players: false,
                disable_animations: false,
                walk_speed_enabled: false,
                walk_speed: 8,
                ..UserBotOptionPrefs::default()
            },
            effective_skip_cutscenes: Some(false), // Story bot
            guard_enabled: true,
            ..GuardRuntimeState::default()
        }));
        let guarded = GuardedFlashHost::with_state(mock.clone(), Arc::clone(&bot), state);

        let _ = guarded.call("setLagKiller", &[FlashArg::Bool(true)]);
        let _ = guarded.call("setHidePlayers", &[FlashArg::Bool(true)]);
        let _ = guarded.call("setDisableAnimations", &[FlashArg::Bool(true)]);
        let _ = guarded.call(
            "setWalkSpeedOpt",
            &[FlashArg::Bool(true), FlashArg::from(20)],
        );
        let _ = guarded.call("setSkipCutscenes", &[FlashArg::Bool(true)]);
        let _ = guarded.call("aggroMonsters", &[]);

        let calls = mock.take_calls();
        assert!(calls.contains(&("setLagKiller".to_string(), "Bool(false)".to_string())));
        assert!(calls.contains(&("setHidePlayers".to_string(), "Bool(false)".to_string())));
        assert!(calls.contains(&(
            "setDisableAnimations".to_string(),
            "Bool(false)".to_string()
        )));
        assert!(calls.contains(&(
            "setWalkSpeedOpt".to_string(),
            "Bool(false),Number(8.0)".to_string()
        )));
        assert!(calls.contains(&("setSkipCutscenes".to_string(), "Bool(false)".to_string())));
        assert!(!calls.iter().any(|(name, _)| name == "aggroMonsters"));
    }

    #[test]
    fn stop_transition_cancels_target_without_invalid_aggro_arg() {
        let bot = Bot::new();
        let mock = Arc::new(MockHost::new(true));
        let state = Arc::new(Mutex::new(GuardRuntimeState {
            last_bot_running: true,
            ..GuardRuntimeState::default()
        }));
        let guarded = GuardedFlashHost::with_state(mock.clone(), Arc::clone(&bot), state);

        // bot.runner.is_running() is false -> transition true -> false calls cancelTarget (0 args).
        let _ = guarded.call("isLoggedIn", &[]);
        let calls = mock.take_calls();
        assert!(calls.contains(&("cancelTarget".to_string(), String::new())));
        assert!(!calls.iter().any(|(name, _)| name == "aggroMonsters"));
    }

    #[test]
    fn tiered_relogin_advances_after_timeout_on_disconnect() {
        let bot = Bot::new();
        let mock = Arc::new(MockHost::new(false));
        let state = Arc::new(Mutex::new(GuardRuntimeState {
            user_prefs: UserBotOptionPrefs {
                preferred_server: "Alteon".to_string(),
                ..UserBotOptionPrefs::default()
            },
            ..GuardRuntimeState::default()
        }));
        {
            let mut st = state.lock();
            st.relogin
                .begin_or_advance("Alteon", &[], Duration::from_secs(0));
        }
        let guarded = GuardedFlashHost::with_state(mock.clone(), Arc::clone(&bot), state);

        let _ = guarded.call_with_now(
            "connectServer",
            &[FlashArg::from("Twilly")],
            Duration::from_secs(0),
        );
        let _ = guarded.call_with_now("isLoggedIn", &[], Duration::from_secs(1));
        let _ = guarded.call_with_now("isMapLoading", &[], Duration::from_secs(11));

        let calls = mock.take_calls();
        assert!(calls.contains(&(
            "connectServer".to_string(),
            "String(\"Alteon\")".to_string()
        )));
        assert!(calls.contains(&("connectServer".to_string(), "String(\"Artix\")".to_string())));
    }
}
