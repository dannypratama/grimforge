//! Pure real-time Session Farming Monitor (`OSS-12`) & Near-Cap Alert evaluator.
//!
//! Zero I/O, zero Npcap, zero panics: consumes typed inbound SmartFox JSON events
//! (`addGoldExp`, `dropItem`) or snapshot deltas and computes active-time rates,
//! empirical drop rates, 90% CDF next-drop estimates, and Near-Cap warnings.

use crate::types::{EquipmentSlot, ItemLocation, NormalizedSnapshot};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

/// Maximum gap (seconds) between consecutive events counted toward active farming time.
/// Idle gaps longer than 60s are excluded so AFK time never depresses `/hr` rates.
pub const ACTIVE_GAP_CAP_SECS: f64 = 60.0;

/// Minimum active seconds before `/hr` and `/min` rates are displayed (avoids first-kill spikes).
pub const RATE_WARMUP_SECS: f64 = 10.0;

/// Official AQW Gold cap (`100,000,000`) and Near-Cap warning threshold (`90,000,000`).
pub const AQW_GOLD_CAP: i64 = 100_000_000;
pub const NEAR_CAP_GOLD_THRESHOLD: i64 = 90_000_000;

/// Minimum `max_stack` for an item to qualify for Near-Cap alerts (excludes `1/1` gear).
pub const NEAR_CAP_MIN_STACK: i64 = 10;

/// Inbound AQW server packet event relevant to live farming telemetry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ServerPacketEvent {
    GoldExp {
        gold: i64,
        exp: i64,
        rep: i64,
        is_monster_kill: bool,
    },
    ItemDrop {
        item_id: i64,
        name: String,
        quantity: i64,
    },
}

/// Fast, panic-free parser for inbound SmartFox JSON packets (`addGoldExp` and `dropItem`).
///
/// Always performs a cheap substring pre-filter before calling `serde_json::from_str`
/// so hot-path packet interceptors spend near-zero CPU on unrelated combat/movement frames.
#[must_use]
pub fn parse_server_packet_events(raw: &str) -> Vec<ServerPacketEvent> {
    let has_gold_exp = raw.contains("\"addGoldExp\"");
    let has_drop = raw.contains("\"dropItem\"");
    if !has_gold_exp && !has_drop {
        return Vec::new();
    }

    let Ok(val) = serde_json::from_str::<Value>(raw) else {
        return Vec::new();
    };
    let Some(o) = val
        .get("b")
        .and_then(|b| b.get("o"))
        .and_then(Value::as_object)
        .or_else(|| val.as_object())
    else {
        return Vec::new();
    };
    let Some(cmd) = o.get("cmd").and_then(Value::as_str) else {
        return Vec::new();
    };

    match cmd {
        "addGoldExp" => {
            let gold = json_i64(o.get("intGold")).unwrap_or(0).max(0);
            let exp = json_i64(o.get("intExp")).unwrap_or(0).max(0);
            let rep = json_i64(o.get("iRep")).unwrap_or(0).max(0);
            let is_monster_kill = o
                .get("typ")
                .and_then(Value::as_str)
                .is_some_and(|t| t.eq_ignore_ascii_case("m"));
            if gold == 0 && exp == 0 && rep == 0 && !is_monster_kill {
                return Vec::new();
            }
            vec![ServerPacketEvent::GoldExp {
                gold,
                exp,
                rep,
                is_monster_kill,
            }]
        }
        "dropItem" => {
            let Some(items) = o.get("items").and_then(Value::as_object) else {
                return Vec::new();
            };
            let mut out = Vec::with_capacity(items.len());
            for (key, item_val) in items {
                let Some(item_obj) = item_val.as_object() else {
                    continue;
                };
                let item_id = json_i64(item_obj.get("ItemID"))
                    .or_else(|| key.trim().parse::<i64>().ok())
                    .unwrap_or(0);
                let Some(name) = item_obj
                    .get("sName")
                    .and_then(Value::as_str)
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                else {
                    continue;
                };
                let quantity = json_i64(item_obj.get("iQty")).unwrap_or(1).max(1);
                out.push(ServerPacketEvent::ItemDrop {
                    item_id,
                    name: name.to_string(),
                    quantity,
                });
            }
            out
        }
        _ => Vec::new(),
    }
}

/// Per-item drop statistics accumulated during the active farming session.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DropItemStat {
    pub name: String,
    pub drop_count: u64,
    pub total_quantity: i64,
    pub drops_per_hour: Option<f64>,
    pub empirical_rate: Option<f64>,
    pub kills_until_90: Option<u64>,
}

/// Snapshot of computed session farming rates and drop metrics.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionMetrics {
    pub active_secs: f64,
    pub is_paused: bool,
    pub is_idle_paused: bool,
    pub rates_ready: bool,
    pub kills: u64,
    pub total_gold: i64,
    pub total_exp: i64,
    pub total_rep: i64,
    pub kills_per_min: Option<f64>,
    pub gold_per_hour: Option<f64>,
    pub exp_per_hour: Option<f64>,
    pub rep_per_hour: Option<f64>,
    pub drops: Vec<DropItemStat>,
}

#[derive(Debug, Clone, Default)]
struct RawDropEntry {
    name: String,
    drop_count: u64,
    total_quantity: i64,
    last_event_secs: f64,
}

/// Pure, deterministic session farming monitor with Active-Time Clock (60s idle cap)
/// and warm-up protection (< 10s active).
#[derive(Debug, Clone, Default)]
pub struct SessionMonitor {
    active_secs: f64,
    last_event_secs: Option<f64>,
    paused: bool,
    kills: u64,
    total_gold: i64,
    total_exp: i64,
    total_rep: i64,
    drops: BTreeMap<String, RawDropEntry>,
}

impl SessionMonitor {
    /// Creates an empty session monitor.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_paused(&self) -> bool {
        self.paused
    }

    pub fn set_paused(&mut self, paused: bool) {
        self.paused = paused;
        if paused {
            // Do not bridge time across manual pause when resumed.
            self.last_event_secs = None;
        }
    }

    pub fn has_activity(&self) -> bool {
        self.kills > 0
            || self.total_gold > 0
            || self.total_exp > 0
            || self.total_rep > 0
            || !self.drops.is_empty()
    }

    pub fn reset(&mut self) {
        self.active_secs = 0.0;
        self.last_event_secs = None;
        self.kills = 0;
        self.total_gold = 0;
        self.total_exp = 0;
        self.total_rep = 0;
        self.drops.clear();
    }

    /// Records a single inbound server packet event at monotonic timestamp `now_secs`.
    pub fn record_event(&mut self, event: &ServerPacketEvent, now_secs: f64) {
        if self.paused || !now_secs.is_finite() || now_secs < 0.0 {
            return;
        }

        if let Some(prev) = self.last_event_secs {
            let delta = (now_secs - prev).max(0.0);
            if delta <= ACTIVE_GAP_CAP_SECS {
                self.active_secs += delta;
            }
        }
        self.last_event_secs = Some(now_secs);

        match event {
            ServerPacketEvent::GoldExp {
                gold,
                exp,
                rep,
                is_monster_kill,
            } => {
                self.total_gold = self.total_gold.saturating_add(*gold);
                self.total_exp = self.total_exp.saturating_add(*exp);
                self.total_rep = self.total_rep.saturating_add(*rep);
                if *is_monster_kill {
                    self.kills = self.kills.saturating_add(1);
                }
            }
            ServerPacketEvent::ItemDrop { name, quantity, .. } => {
                let key = name.trim().to_ascii_lowercase();
                if key.is_empty() {
                    return;
                }
                let entry = self.drops.entry(key).or_insert_with(|| RawDropEntry {
                    name: name.trim().to_string(),
                    drop_count: 0,
                    total_quantity: 0,
                    last_event_secs: now_secs,
                });
                entry.drop_count = entry.drop_count.saturating_add(1);
                entry.total_quantity = entry.total_quantity.saturating_add((*quantity).max(1));
                entry.last_event_secs = now_secs;
            }
        }
    }

    /// Computes live metrics as of monotonic timestamp `now_secs`.
    #[must_use]
    pub fn metrics(&self, now_secs: f64) -> SessionMetrics {
        let mut effective_active = self.active_secs;
        let mut is_idle_paused = false;

        if !self.paused
            && let Some(prev) = self.last_event_secs
            && now_secs.is_finite()
            && now_secs >= prev
        {
            let tail = now_secs - prev;
            if tail <= ACTIVE_GAP_CAP_SECS {
                effective_active += tail;
            } else {
                is_idle_paused = true;
            }
        }

        let rates_ready = effective_active >= RATE_WARMUP_SECS;
        let hours = effective_active / 3600.0;
        let mins = effective_active / 60.0;

        let kills_per_min = (rates_ready && mins > 0.0).then(|| self.kills as f64 / mins);
        let gold_per_hour = (rates_ready && hours > 0.0).then(|| self.total_gold as f64 / hours);
        let exp_per_hour = (rates_ready && hours > 0.0).then(|| self.total_exp as f64 / hours);
        let rep_per_hour = (rates_ready && hours > 0.0).then(|| self.total_rep as f64 / hours);

        let mut drops: Vec<DropItemStat> = self
            .drops
            .values()
            .map(|entry| {
                let drops_per_hour =
                    (rates_ready && hours > 0.0).then(|| entry.total_quantity as f64 / hours);
                let empirical_rate = if self.kills > 0 && entry.drop_count > 0 {
                    Some((entry.drop_count as f64 / self.kills as f64).min(1.0))
                } else {
                    None
                };
                let kills_until_90 = empirical_rate.and_then(kills_for_90_percent_cdf);
                DropItemStat {
                    name: entry.name.clone(),
                    drop_count: entry.drop_count,
                    total_quantity: entry.total_quantity,
                    drops_per_hour,
                    empirical_rate,
                    kills_until_90,
                }
            })
            .collect();

        // Most recently dropped / highest drop count first.
        drops.sort_by(|a, b| {
            b.drop_count
                .cmp(&a.drop_count)
                .then_with(|| b.total_quantity.cmp(&a.total_quantity))
                .then_with(|| a.name.cmp(&b.name))
        });

        SessionMetrics {
            active_secs: effective_active,
            is_paused: self.paused,
            is_idle_paused,
            rates_ready,
            kills: self.kills,
            total_gold: self.total_gold,
            total_exp: self.total_exp,
            total_rep: self.total_rep,
            kills_per_min,
            gold_per_hour,
            exp_per_hour,
            rep_per_hour,
            drops,
        }
    }
}

/// Computes `ceil(ln(1 - 0.9) / ln(1 - p))` with strict guards against `NaN`/`inf`.
///
/// - `p <= 0.0` or non-finite -> `None` (`"-"`)
/// - `p >= 1.0` -> `Some(1)`
#[must_use]
pub fn kills_for_90_percent_cdf(p: f64) -> Option<u64> {
    if !p.is_finite() || p <= 0.0 {
        return None;
    }
    if p >= 1.0 {
        return Some(1);
    }
    let denom = (1.0 - p).ln();
    if !denom.is_finite() || denom >= 0.0 {
        return Some(1);
    }
    let val = (0.1_f64.ln() / denom).ceil();
    if !val.is_finite() || val < 1.0 {
        return Some(1);
    }
    Some(val.min(u64::MAX as f64) as u64)
}

/// Near-Cap alert for a single stackable item (`max_stack >= 10`, `>= 95%`, excluding Class items).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NearCapItemAlert {
    pub name: String,
    pub location: ItemLocation,
    pub quantity: i64,
    pub max_stack: i64,
    pub percent: u8,
    pub is_full: bool,
}

/// Near-Cap alerts evaluated from a live account snapshot and optional real-time Gold figure.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NearCapAlerts {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gold: Option<i64>,
    pub gold_is_full: bool,
    pub inventory_items: Vec<NearCapItemAlert>,
    pub bank_items: Vec<NearCapItemAlert>,
}

impl NearCapAlerts {
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.gold.is_none() && self.inventory_items.is_empty() && self.bank_items.is_empty()
    }
}

/// Evaluates Near-Cap alerts (`Gold >= 90M` and stackable items `max_stack >= 10` at `>= 95%`).
///
/// Explicitly excludes `EquipmentSlot::Class` and `item_type == "Class"` because AQW stores
/// accumulated Class Points (`302,500` for Rank 10) inside `iQty`.
#[must_use]
pub fn evaluate_near_cap_alerts(
    snapshot: &NormalizedSnapshot,
    live_gold_override: Option<i64>,
) -> NearCapAlerts {
    let effective_gold = live_gold_override.or(snapshot.gold).unwrap_or(0);
    let gold = (effective_gold >= NEAR_CAP_GOLD_THRESHOLD).then_some(effective_gold);
    let gold_is_full = effective_gold >= AQW_GOLD_CAP;

    let mut inventory_items = Vec::new();
    let mut bank_items = Vec::new();

    for item in &snapshot.items {
        // Guardrail: Class `iQty` stores Class Points (302,500 = Rank 10), never a stack count.
        if item.slot == EquipmentSlot::Class || item.item_type.eq_ignore_ascii_case("Class") {
            continue;
        }
        if item.max_stack < NEAR_CAP_MIN_STACK || item.quantity <= 0 {
            continue;
        }
        // Integer percentage check avoiding float rounding surprises: qty * 100 >= max * 95.
        let pct_i128 = (i128::from(item.quantity) * 100) / i128::from(item.max_stack);
        if pct_i128 < 95 {
            continue;
        }
        let is_full = item.quantity >= item.max_stack;
        let percent = pct_i128.clamp(95, 100) as u8;
        let alert = NearCapItemAlert {
            name: item.name.clone(),
            location: item.location,
            quantity: item.quantity,
            max_stack: item.max_stack,
            percent,
            is_full,
        };
        match item.location {
            ItemLocation::Inventory => inventory_items.push(alert),
            ItemLocation::Bank => bank_items.push(alert),
            ItemLocation::House => {}
        }
    }

    let sort_alerts = |list: &mut Vec<NearCapItemAlert>| {
        list.sort_by(|a, b| {
            b.is_full
                .cmp(&a.is_full)
                .then_with(|| b.percent.cmp(&a.percent))
                .then_with(|| a.name.cmp(&b.name))
        });
    };
    sort_alerts(&mut inventory_items);
    sort_alerts(&mut bank_items);

    NearCapAlerts {
        gold,
        gold_is_full,
        inventory_items,
        bank_items,
    }
}

/// Normalizes an AQW item name by lowercasing and stripping common Wiki qualifier suffixes
/// like `(0 AC)`, `(AC)`, `(Legend)`, `(Merge)`, `(Misc)`, `(Class)`, etc.
#[must_use]
pub fn normalize_item_lookup_key(name: &str) -> String {
    let mut s = name.trim().to_ascii_lowercase();
    const SUFFIXES: &[&str] = &[
        "(0 ac)",
        "(ac)",
        "(legend)",
        "(non-legend)",
        "(member)",
        "(merge)",
        "(rare)",
        "(seasonal)",
        "(class)",
        "(armor)",
        "(helm)",
        "(cape)",
        "(weapon)",
        "(pet)",
        "(misc)",
        "(item)",
        "(quest)",
        "(shop)",
        "(monster)",
    ];
    loop {
        let mut stripped = false;
        for suffix in SUFFIXES {
            if let Some(prefix) = s.strip_suffix(suffix) {
                s = prefix.trim_end().to_string();
                stripped = true;
                break;
            }
        }
        if !stripped {
            break;
        }
    }
    s
}

/// Formats compact session active duration (`"12m 05s"` or `"1h 14m"`).
#[must_use]
pub fn format_active_duration(secs: f64) -> String {
    let total = secs.max(0.0).round() as u64;
    let h = total / 3600;
    let m = (total % 3600) / 60;
    let s = total % 60;
    if h > 0 {
        format!("{h}h {m:02}m")
    } else if m > 0 {
        format!("{m}m {s:02}s")
    } else {
        format!("{s}s")
    }
}

/// Formats a large rate cleanly (e.g. `1_250_000.0` -> `"1.25M/hr"`, `45_200.0` -> `"45.2k/hr"`).
#[must_use]
pub fn format_rate_per_hour(val: f64) -> String {
    if !val.is_finite() || val <= 0.0 {
        return "0/hr".to_string();
    }
    if val >= 1_000_000.0 {
        format!("{:.2}M/hr", val / 1_000_000.0)
    } else if val >= 1_000.0 {
        format!("{:.1}k/hr", val / 1_000.0)
    } else {
        format!("{:.0}/hr", val)
    }
}

fn json_i64(v: Option<&Value>) -> Option<i64> {
    let val = v?;
    if let Some(n) = val.as_i64() {
        Some(n)
    } else if let Some(n) = val.as_u64() {
        i64::try_from(n).ok()
    } else if let Some(s) = val.as_str() {
        s.trim().parse::<i64>().ok()
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{BoostMap, NormalizedItem};

    fn make_item(
        name: &str,
        slot: EquipmentSlot,
        item_type: &str,
        location: ItemLocation,
        quantity: i64,
        max_stack: i64,
    ) -> NormalizedItem {
        NormalizedItem {
            item_id: 1,
            char_item_id: None,
            name: name.to_string(),
            slot,
            item_type: item_type.to_string(),
            location,
            is_ac: true,
            is_member_only: false,
            is_equipped: false,
            quantity,
            max_stack,
            class_points: None,
            class_rank: None,
            enhanceable: false,
            enh_id: None,
            enh_level: None,
            enh_pattern_id: None,
            proc_id: None,
            boosts: BoostMap::new(),
            raw_meta: None,
        }
    }

    #[test]
    fn parses_add_gold_exp_and_drop_item_envelopes_and_skips_unrelated_packets() {
        assert!(parse_server_packet_events("%xt%zm%mv%1%200%300%8%").is_empty());

        let kill_pkt = r#"{"t":"xt","b":{"r":-1,"o":{"cmd":"addGoldExp","intGold":1250,"intExp":4500,"iRep":300,"typ":"m"}}}"#;
        let evs = parse_server_packet_events(kill_pkt);
        assert_eq!(
            evs,
            vec![ServerPacketEvent::GoldExp {
                gold: 1250,
                exp: 4500,
                rep: 300,
                is_monster_kill: true
            }]
        );

        let drop_pkt = r#"{"t":"xt","b":{"r":-1,"o":{"cmd":"dropItem","items":{"42":{"ItemID":42,"sName":"Diamond of Nulgath","iQty":2,"bCoins":1}}}}}"#;
        let drops = parse_server_packet_events(drop_pkt);
        assert_eq!(
            drops,
            vec![ServerPacketEvent::ItemDrop {
                item_id: 42,
                name: "Diamond of Nulgath".to_string(),
                quantity: 2
            }]
        );
    }

    #[test]
    fn session_monitor_excludes_afk_gaps_enforces_warmup_and_guards_cdf_math() {
        let mut mon = SessionMonitor::new();

        // Warm-up phase (< 10s active): rates must be None to prevent first-kill spikes.
        mon.record_event(
            &ServerPacketEvent::GoldExp {
                gold: 1000,
                exp: 2000,
                rep: 0,
                is_monster_kill: true,
            },
            0.0,
        );
        let early = mon.metrics(5.0);
        assert!(!early.rates_ready);
        assert!(early.gold_per_hour.is_none());
        assert_eq!(early.kills, 1);

        // Next kill at t=30s (within 60s active gap -> +30s active)
        mon.record_event(
            &ServerPacketEvent::GoldExp {
                gold: 1000,
                exp: 2000,
                rep: 500,
                is_monster_kill: true,
            },
            30.0,
        );
        mon.record_event(
            &ServerPacketEvent::ItemDrop {
                item_id: 42,
                name: "Diamond of Nulgath".to_string(),
                quantity: 1,
            },
            30.0,
        );

        // Simulate 5-minute AFK gap (t=330s -> delta 300s > 60s -> MUST NOT be added to active_secs!)
        mon.record_event(
            &ServerPacketEvent::GoldExp {
                gold: 1000,
                exp: 2000,
                rep: 0,
                is_monster_kill: true,
            },
            330.0,
        );
        // Active kill 30s later (t=360s -> +30s active, total active = 60s exact)
        mon.record_event(
            &ServerPacketEvent::GoldExp {
                gold: 1000,
                exp: 2000,
                rep: 0,
                is_monster_kill: true,
            },
            360.0,
        );

        let m = mon.metrics(360.0);
        assert!(m.rates_ready);
        assert!((m.active_secs - 60.0).abs() < 0.01);
        assert_eq!(m.kills, 4);
        assert_eq!(m.total_gold, 4000);
        assert!((m.kills_per_min.unwrap() - 4.0).abs() < 0.01);
        assert!((m.gold_per_hour.unwrap() - 240_000.0).abs() < 1.0);

        // Empirical drop rate: 1 drop / 4 kills = 0.25 -> ceil(ln(0.1)/ln(0.75)) = ceil(8.0039) = 9
        assert_eq!(m.drops.len(), 1);
        assert!((m.drops[0].empirical_rate.unwrap() - 0.25).abs() < 0.001);
        assert_eq!(m.drops[0].kills_until_90, Some(9));

        // CDF edge guards: p=0 -> None, p>=1 -> Some(1), NaN -> None
        assert_eq!(kills_for_90_percent_cdf(0.0), None);
        assert_eq!(kills_for_90_percent_cdf(-0.5), None);
        assert_eq!(kills_for_90_percent_cdf(f64::NAN), None);
        assert_eq!(kills_for_90_percent_cdf(1.0), Some(1));
        assert_eq!(kills_for_90_percent_cdf(1.5), Some(1));
    }

    #[test]
    fn near_cap_excludes_class_points_and_separates_inventory_vs_bank() {
        let snap = NormalizedSnapshot {
            schema_version: 1,
            username: "cap_tester".to_string(),
            captured_at: "2026-12-16T00:00:00Z".to_string(),
            level: Some(100),
            gold: Some(95_000_000),
            acs: Some(1000),
            is_member: Some(false),
            created_at: None,
            char_page_badges: Vec::new(),
            char_page_badge_details: Vec::new(),
            missing_sources: Vec::new(),
            factions: Vec::new(),
            items: vec![
                // Rank 10 Class with iQty = 302_500 must NEVER trigger Near-Cap!
                make_item(
                    "Legion Revenant",
                    EquipmentSlot::Class,
                    "Class",
                    ItemLocation::Inventory,
                    302_500,
                    302_500,
                ),
                // 1/1 gear must NEVER trigger Near-Cap!
                make_item(
                    "Exalted Apotheosis",
                    EquipmentSlot::Weapon,
                    "Sword",
                    ItemLocation::Inventory,
                    1,
                    1,
                ),
                // 95% reagent in Inventory -> yellow warning
                make_item(
                    "Tainted Gem",
                    EquipmentSlot::Misc,
                    "Resource",
                    ItemLocation::Inventory,
                    950,
                    1000,
                ),
                // 100% FULL reagent in Inventory -> red full warning
                make_item(
                    "Void Aura",
                    EquipmentSlot::Misc,
                    "Resource",
                    ItemLocation::Inventory,
                    7500,
                    7500,
                ),
                // 100% FULL reagent in Bank -> bank_items only (never triggers Toast)
                make_item(
                    "Legion Token",
                    EquipmentSlot::Misc,
                    "Resource",
                    ItemLocation::Bank,
                    50000,
                    50000,
                ),
            ],
        };

        let alerts = evaluate_near_cap_alerts(&snap, None);
        assert_eq!(alerts.gold, Some(95_000_000));
        assert!(!alerts.gold_is_full);
        assert_eq!(alerts.inventory_items.len(), 2);
        assert_eq!(alerts.inventory_items[0].name, "Void Aura");
        assert!(alerts.inventory_items[0].is_full);
        assert_eq!(alerts.inventory_items[1].name, "Tainted Gem");
        assert!(!alerts.inventory_items[1].is_full);
        assert_eq!(alerts.inventory_items[1].percent, 95);
        assert_eq!(alerts.bank_items.len(), 1);
        assert_eq!(alerts.bank_items[0].name, "Legion Token");
    }

    #[test]
    fn normalizes_wiki_item_suffixes_case_insensitively() {
        assert_eq!(
            normalize_item_lookup_key("Diamond of Nulgath (Misc)"),
            "diamond of nulgath"
        );
        assert_eq!(
            normalize_item_lookup_key("Burning Blade of Abezeth (0 AC)"),
            "burning blade of abezeth"
        );
    }
}
