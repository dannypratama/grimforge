//! Pure Rust disconnect-only tiered server auto-relogin state machine.
//!
//! Tier order starts with the user's current preferred server, followed by the
//! canonical primary trio (`Artix -> Alteon -> Yorumi`), then the remaining
//! canonical AQW servers ("Any Available Server" fallback, always active).

use std::time::Duration;

/// Default per-tier timeout before advancing to the next fallback server (Q8).
pub const RELOGIN_TIER_TIMEOUT: Duration = Duration::from_secs(10);

/// Canonical primary fallback trio (Q7).
pub const PRIMARY_SERVERS: &[&str] = &["Artix", "Alteon", "Yorumi"];

/// Full canonical AQW server list for the always-active "Any Available Server" fallback (Q9).
pub const CANONICAL_SERVERS: &[&str] = &[
    "Artix",
    "Alteon",
    "Yorumi",
    "Gravelyn",
    "Espada",
    "Twilly",
    "Twig",
    "Sepulchure",
    "Safiria",
    "Galanoth",
    "Swordhaven (EU)",
    "Sir Ver",
    "Yokai (SEA)",
];

/// Builds the deduplicated tiered server fallback order starting from `user_server`.
///
/// Empty `user_server` starts with `Artix`. Extra servers from `available_servers`
/// (if provided from live Flash data) are appended at the end without duplicates.
#[must_use]
pub fn build_relogin_tier_order(user_server: &str, available_servers: &[String]) -> Vec<String> {
    let mut order: Vec<String> = Vec::with_capacity(CANONICAL_SERVERS.len() + 2);
    let mut push_unique = |name: &str| {
        let trimmed = name.trim();
        if trimmed.is_empty() {
            return;
        }
        if !order.iter().any(|s| s.eq_ignore_ascii_case(trimmed)) {
            order.push(trimmed.to_string());
        }
    };

    push_unique(user_server);
    for &srv in PRIMARY_SERVERS {
        push_unique(srv);
    }
    for &srv in CANONICAL_SERVERS {
        push_unique(srv);
    }
    for srv in available_servers {
        push_unique(srv);
    }
    order
}

/// Evaluates whether auto-relogin is permitted under Q10 (disconnect-only).
///
/// Returns `false` when the bot is stopped, when the player is still `InGame`,
/// when logout was manual, or when the logout was an AFK kick and AFK relogin is disabled.
#[must_use]
pub const fn should_allow_relogin(
    bot_running: bool,
    is_logged_in: bool,
    manual_logout: bool,
    afk_relogin_allowed: bool,
    was_afk_logout: bool,
) -> bool {
    if !bot_running || is_logged_in || manual_logout {
        return false;
    }
    if was_afk_logout && !afk_relogin_allowed {
        return false;
    }
    true
}

/// Decision emitted while polling `isLoggedIn` / `isMapLoading` during a relogin attempt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReloginPollDecision {
    Idle,
    Waiting,
    Connected {
        server: String,
    },
    SwitchServer {
        from: String,
        to: String,
        log_line: String,
    },
    CycleExhausted {
        last_server: String,
        next_cycle_server: String,
        log_line: String,
    },
}

/// Tracks the live tiered server fallback progression across relogin attempts.
#[derive(Debug, Clone)]
pub struct TieredReloginState {
    active: bool,
    tier_order: Vec<String>,
    tier_index: usize,
    attempt_started_at: Option<Duration>,
    timeout: Duration,
}

impl Default for TieredReloginState {
    fn default() -> Self {
        Self::new(RELOGIN_TIER_TIMEOUT)
    }
}

impl TieredReloginState {
    #[must_use]
    pub fn new(timeout: Duration) -> Self {
        Self {
            active: false,
            tier_order: Vec::new(),
            tier_index: 0,
            attempt_started_at: None,
            timeout,
        }
    }

    #[must_use]
    pub fn is_active(&self) -> bool {
        self.active
    }

    #[must_use]
    pub fn current_server(&self) -> Option<&str> {
        if !self.active {
            return None;
        }
        self.tier_order.get(self.tier_index).map(String::as_str)
    }

    #[must_use]
    pub fn tier_order(&self) -> &[String] {
        &self.tier_order
    }

    /// Starts (or continues on the next tier of) a relogin cycle.
    ///
    /// Returns the server name to attempt first.
    pub fn begin_or_advance(
        &mut self,
        user_server: &str,
        available_servers: &[String],
        now: Duration,
    ) -> String {
        if !self.active || self.tier_order.is_empty() {
            self.tier_order = build_relogin_tier_order(user_server, available_servers);
            self.tier_index = 0;
            self.active = true;
        }
        self.attempt_started_at = Some(now);
        self.tier_order
            .get(self.tier_index)
            .cloned()
            .unwrap_or_else(|| "Artix".to_string())
    }

    /// Intercepts `connectServer(requested)`: starts a cycle if needed and returns the
    /// active tier server to actually connect to.
    pub fn select_server_for_connect(
        &mut self,
        requested: &str,
        user_server: &str,
        available_servers: &[String],
        now: Duration,
    ) -> String {
        let seed = if !user_server.trim().is_empty() {
            user_server
        } else {
            requested
        };
        if !self.active || self.tier_order.is_empty() {
            self.tier_order = build_relogin_tier_order(seed, available_servers);
            self.tier_index = 0;
            self.active = true;
        }
        self.attempt_started_at = Some(now);
        self.tier_order
            .get(self.tier_index)
            .cloned()
            .unwrap_or_else(|| "Artix".to_string())
    }

    /// Advances the state machine when the runner polls `isLoggedIn` / `isMapLoading`.
    pub fn on_login_poll(
        &mut self,
        logged_in: bool,
        map_loading: bool,
        now: Duration,
    ) -> ReloginPollDecision {
        if !self.active {
            return ReloginPollDecision::Idle;
        }

        if logged_in && !map_loading {
            let server = self
                .tier_order
                .get(self.tier_index)
                .cloned()
                .unwrap_or_else(|| "Artix".to_string());
            self.reset();
            return ReloginPollDecision::Connected { server };
        }

        let Some(started) = self.attempt_started_at else {
            self.attempt_started_at = Some(now);
            return ReloginPollDecision::Waiting;
        };

        if now.saturating_sub(started) < self.timeout {
            return ReloginPollDecision::Waiting;
        }

        let from = self
            .tier_order
            .get(self.tier_index)
            .cloned()
            .unwrap_or_else(|| "Artix".to_string());
        let next_idx = self.tier_index + 1;
        if next_idx < self.tier_order.len() {
            self.tier_index = next_idx;
            self.attempt_started_at = Some(now);
            let to = self.tier_order[next_idx].clone();
            let log_line = format!("[AutoRelogin] {from} gagal → {to}");
            ReloginPollDecision::SwitchServer { from, to, log_line }
        } else {
            self.tier_index = 0;
            self.attempt_started_at = Some(now);
            let next_cycle_server = self
                .tier_order
                .first()
                .cloned()
                .unwrap_or_else(|| "Artix".to_string());
            let log_line =
                format!("[AutoRelogin] {from} gagal → retry cycle ({next_cycle_server})");
            ReloginPollDecision::CycleExhausted {
                last_server: from,
                next_cycle_server,
                log_line,
            }
        }
    }

    pub fn reset(&mut self) {
        self.active = false;
        self.tier_order.clear();
        self.tier_index = 0;
        self.attempt_started_at = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tier_order_starts_with_user_server_and_dedups_canonical_list() {
        let order = build_relogin_tier_order("Yorumi", &["Custom".to_string()]);
        assert_eq!(order[0], "Yorumi");
        assert_eq!(order[1], "Artix");
        assert_eq!(order[2], "Alteon");
        assert!(
            order
                .iter()
                .filter(|s| s.eq_ignore_ascii_case("Yorumi"))
                .count()
                == 1
        );
        assert!(order.contains(&"Safiria".to_string()));
        assert!(order.contains(&"Custom".to_string()));

        let default_order = build_relogin_tier_order("", &[]);
        assert_eq!(default_order[0], "Artix");
        assert_eq!(default_order[1], "Alteon");
        assert_eq!(default_order[2], "Yorumi");
    }

    #[test]
    fn relogin_guard_blocks_ingame_stopped_and_manual_logout() {
        assert!(!should_allow_relogin(false, false, false, true, false));
        assert!(!should_allow_relogin(true, true, false, true, false));
        assert!(!should_allow_relogin(true, false, true, true, false));
        assert!(!should_allow_relogin(true, false, false, false, true));
        assert!(should_allow_relogin(true, false, false, false, false));
        assert!(should_allow_relogin(true, false, false, true, true));
    }

    #[test]
    fn timeout_advances_through_tiers_and_ends_at_any_available_server() {
        let mut state = TieredReloginState::new(Duration::from_secs(10));
        let first = state.select_server_for_connect("Artix", "Artix", &[], Duration::from_secs(0));
        assert_eq!(first, "Artix");

        assert_eq!(
            state.on_login_poll(false, true, Duration::from_secs(9)),
            ReloginPollDecision::Waiting
        );

        let mut seen = vec![first];
        let mut t = 10;
        loop {
            match state.on_login_poll(false, true, Duration::from_secs(t)) {
                ReloginPollDecision::SwitchServer { from, to, log_line } => {
                    assert!(log_line.contains(&format!("[AutoRelogin] {from} gagal → {to}")));
                    seen.push(to);
                    t += 10;
                }
                ReloginPollDecision::CycleExhausted {
                    next_cycle_server, ..
                } => {
                    assert_eq!(next_cycle_server, "Artix");
                    break;
                }
                other => panic!("unexpected decision: {other:?}"),
            }
        }
        assert_eq!(seen.len(), CANONICAL_SERVERS.len());
        assert_eq!(&seen[..3], &["Artix", "Alteon", "Yorumi"]);

        assert_eq!(
            state.on_login_poll(true, false, Duration::from_secs(t + 2)),
            ReloginPollDecision::Connected {
                server: "Artix".to_string()
            }
        );
        assert!(!state.is_active());
    }
}
