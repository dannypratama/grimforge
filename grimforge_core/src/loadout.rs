//! Smart loadout solver (Inventory + Bank boost stacks, EnhLvl safety guard, AC-only auto-bank)
//! and deterministic Lua 5.4 manifest renderer.

use crate::catalog::GameCatalog;
use crate::enhancements::{
    EnhancementPlan, EnhancementStep, EnhancementTier, plan_single_item_enhancement,
};
use crate::types::{
    AccountPreferences, BoostCategory, CombatRole, EnhanceableSlot, EquipmentSlot, ItemLocation,
    NormalizedItem, NormalizedSnapshot,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum GearSlot {
    Weapon,
    #[serde(rename = "co")]
    Armor,
    #[serde(rename = "he")]
    Helm,
    #[serde(rename = "ba")]
    Cape,
    #[serde(rename = "pe")]
    Pet,
}

impl GearSlot {
    pub const ALL: [Self; 5] = [Self::Weapon, Self::Armor, Self::Helm, Self::Cape, Self::Pet];

    pub const fn as_code(self) -> &'static str {
        match self {
            Self::Weapon => "Weapon",
            Self::Armor => "co",
            Self::Helm => "he",
            Self::Cape => "ba",
            Self::Pet => "pe",
        }
    }

    const fn from_equipment_slot(slot: EquipmentSlot) -> Option<Self> {
        match slot {
            EquipmentSlot::Weapon => Some(Self::Weapon),
            EquipmentSlot::Armor => Some(Self::Armor),
            EquipmentSlot::Helm => Some(Self::Helm),
            EquipmentSlot::Cape => Some(Self::Cape),
            EquipmentSlot::Pet => Some(Self::Pet),
            _ => None,
        }
    }

    const fn to_enhanceable_slot(self) -> Option<EnhanceableSlot> {
        match self {
            Self::Weapon => Some(EnhanceableSlot::Weapon),
            Self::Helm => Some(EnhanceableSlot::Helm),
            Self::Cape => Some(EnhanceableSlot::Cape),
            Self::Armor | Self::Pet => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PresetKey {
    All,
    Undead,
    Dragonkin,
    Chaos,
    Elemental,
    Human,
    ExpCp,
    Rep,
    Gold,
}

impl PresetKey {
    pub const ALL: [Self; 9] = [
        Self::All,
        Self::Undead,
        Self::Dragonkin,
        Self::Chaos,
        Self::Elemental,
        Self::Human,
        Self::ExpCp,
        Self::Rep,
        Self::Gold,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::All => "all",
            Self::Undead => "undead",
            Self::Dragonkin => "dragonkin",
            Self::Chaos => "chaos",
            Self::Elemental => "elemental",
            Self::Human => "human",
            Self::ExpCp => "exp_cp",
            Self::Rep => "rep",
            Self::Gold => "gold",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RoleKey {
    Farm,
    Solo,
    Support,
}

impl RoleKey {
    pub const ALL: [Self; 3] = [Self::Farm, Self::Solo, Self::Support];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Farm => "farm",
            Self::Solo => "solo",
            Self::Support => "support",
        }
    }

    const fn to_combat_role(self) -> CombatRole {
        match self {
            Self::Farm => CombatRole::Farm,
            Self::Solo => CombatRole::Solo,
            Self::Support => CombatRole::Support,
        }
    }

    const fn title_case(self) -> &'static str {
        match self {
            Self::Farm => "Farm",
            Self::Solo => "Solo",
            Self::Support => "Support",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "camelCase")]
pub enum GearReadiness {
    #[default]
    Ready,
    NeedsAutoEnhance {
        target_enhancement: String,
        target_tier: EnhancementTier,
        target_level: u16,
        shop_id: u32,
        estimated_gold: i64,
    },
    ManualEnhanceRequired {
        target_enhancement: String,
        target_level: u16,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        shop_id: Option<u32>,
        reason: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SelectedGearItem {
    pub name: String,
    #[serde(default)]
    pub item_id: i64,
    pub slot: GearSlot,
    pub location: ItemLocation,
    pub is_ac: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enh_level: Option<u16>,
    pub boost_summary: String,
    #[serde(default)]
    pub readiness: GearReadiness,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EffectiveMultipliers {
    pub damage: f64,
    pub dmg_all: f64,
    pub racial: f64,
    pub exp: f64,
    pub cp: f64,
    pub rep: f64,
    pub gold: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LoadoutPreset {
    pub key: String,
    pub label: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub class_name: Option<String>,
    pub slots: BTreeMap<GearSlot, SelectedGearItem>,
    pub effective_multipliers: EffectiveMultipliers,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EnhancementCandidate {
    pub name: String,
    #[serde(default)]
    pub item_id: i64,
    pub slot: EnhanceableSlot,
    pub location: ItemLocation,
    pub current_enh_level: u16,
    pub reference_level: u16,
    pub max_boost_multiplier: f64,
    pub has_dmg_all: bool,
    pub boost_summary: String,
    #[serde(default)]
    pub target_enhancement: String,
    #[serde(default = "default_standard_tier")]
    pub target_tier: EnhancementTier,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shop_id: Option<u32>,
    #[serde(default)]
    pub verified: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub estimated_gold: Option<i64>,
}

const fn default_standard_tier() -> EnhancementTier {
    EnhancementTier::Standard
}

impl EnhancementCandidate {
    /// Converts a low-EnhLvl boost item into an [`EnhancementStep`] for 1-click Unbank -> Enhance.
    pub fn to_enhancement_step(&self) -> EnhancementStep {
        EnhancementStep {
            item_name: self.name.clone(),
            item_id: self.item_id,
            char_item_id: None,
            slot: self.slot,
            location: self.location,
            current_pattern: "Outdated".to_string(),
            current_special: None,
            current_level: self.current_enh_level,
            target_enhancement: self.target_enhancement.clone(),
            target_tier: self.target_tier,
            target_level: self.reference_level,
            level_gap: self.reference_level.saturating_sub(self.current_enh_level),
            needs_level_upgrade: true,
            needs_pattern_change: false,
            shop_id: self.shop_id,
            verified: self.verified,
            protected_forge: false,
            estimated_gold: self.estimated_gold,
            reason: format!(
                "Boost gear ({}) Lv {} -> {} Lv {}",
                self.boost_summary,
                self.current_enh_level,
                self.target_enhancement,
                self.reference_level
            ),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProtectionPolicySummary {
    pub allow_auto_bank: bool,
    pub protected_items: Vec<String>,
    pub protected_types: Vec<String>,
    pub auto_bank_candidates: Vec<String>,
}

/// Summary of Inventory slot usage split into free-bankable AC items, protected AC items, and Non-AC items.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BagBreakdown {
    pub total_inventory: usize,
    pub ac_bankable_candidates: Vec<String>,
    pub ac_protected_count: usize,
    pub non_ac_count: usize,
    pub equipped_count: usize,
}

/// Computes a safe bag breakdown and exact list of unprotected, unequipped AC (`bCoins == true`)
/// inventory items eligible for 1-click bank sweeping.
#[must_use]
pub fn compute_bag_breakdown(
    snapshot: &NormalizedSnapshot,
    protection: &ProtectionPolicySummary,
) -> BagBreakdown {
    let candidate_set: HashSet<&str> = protection
        .auto_bank_candidates
        .iter()
        .map(String::as_str)
        .collect();
    let mut breakdown = BagBreakdown::default();
    let mut seen_candidates: HashSet<String> = HashSet::new();

    for item in snapshot
        .items
        .iter()
        .filter(|i| i.location == ItemLocation::Inventory)
    {
        breakdown.total_inventory += 1;
        if item.is_equipped {
            breakdown.equipped_count += 1;
        }
        if !item.is_ac {
            breakdown.non_ac_count += 1;
            continue;
        }
        if !item.is_equipped && candidate_set.contains(item.name.as_str()) {
            if seen_candidates.insert(item.name.clone()) {
                breakdown.ac_bankable_candidates.push(item.name.clone());
            }
        } else {
            breakdown.ac_protected_count += 1;
        }
    }

    breakdown.ac_bankable_candidates.sort();
    breakdown
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LoadoutBundle {
    pub schema_version: u32,
    pub username: String,
    pub generated_at: String,
    pub reference_level: u16,
    pub max_enh_level_delta: u16,
    pub auto_match_map_race: bool,
    pub presets: BTreeMap<PresetKey, LoadoutPreset>,
    pub role_presets: BTreeMap<RoleKey, LoadoutPreset>,
    pub needs_enhancement_first: Vec<EnhancementCandidate>,
    pub protection_policy: ProtectionPolicySummary,
    pub enhancement_plan: EnhancementPlan,
}

pub struct SolveLoadoutsInput<'a> {
    pub snapshot: &'a NormalizedSnapshot,
    pub preferences: &'a AccountPreferences,
    pub catalog: &'a GameCatalog,
    pub enhancement_plan: &'a EnhancementPlan,
}

#[derive(Clone, Copy)]
enum ResourceTarget {
    ExpCp,
    Rep,
    Gold,
}

#[derive(Clone, Copy)]
struct PresetSpec {
    key: PresetKey,
    label: &'static str,
    race: Option<BoostCategory>,
    resource: Option<ResourceTarget>,
}

const PRESET_SPECS: [PresetSpec; 9] = [
    PresetSpec {
        key: PresetKey::All,
        label: "All Monsters (dmgAll)",
        race: None,
        resource: None,
    },
    PresetSpec {
        key: PresetKey::Undead,
        label: "Undead",
        race: Some(BoostCategory::Undead),
        resource: None,
    },
    PresetSpec {
        key: PresetKey::Dragonkin,
        label: "Dragonkin",
        race: Some(BoostCategory::Dragonkin),
        resource: None,
    },
    PresetSpec {
        key: PresetKey::Chaos,
        label: "Chaos",
        race: Some(BoostCategory::Chaos),
        resource: None,
    },
    PresetSpec {
        key: PresetKey::Elemental,
        label: "Elemental",
        race: Some(BoostCategory::Elemental),
        resource: None,
    },
    PresetSpec {
        key: PresetKey::Human,
        label: "Human",
        race: Some(BoostCategory::Human),
        resource: None,
    },
    PresetSpec {
        key: PresetKey::ExpCp,
        label: "XP & Class Points",
        race: None,
        resource: Some(ResourceTarget::ExpCp),
    },
    PresetSpec {
        key: PresetKey::Rep,
        label: "Reputation",
        race: None,
        resource: Some(ResourceTarget::Rep),
    },
    PresetSpec {
        key: PresetKey::Gold,
        label: "Gold",
        race: None,
        resource: Some(ResourceTarget::Gold),
    },
];

fn boost_category_label(cat: BoostCategory) -> &'static str {
    match cat {
        BoostCategory::DmgAll => "dmgAll",
        BoostCategory::Undead => "Undead",
        BoostCategory::Dragonkin => "Dragonkin",
        BoostCategory::Chaos => "Chaos",
        BoostCategory::Elemental => "Elemental",
        BoostCategory::Human => "Human",
        BoostCategory::Orc => "Orc",
        BoostCategory::Drakath => "Drakath",
        BoostCategory::Exp => "exp",
        BoostCategory::Cp => "cp",
        BoostCategory::Rep => "rep",
        BoostCategory::Gold => "gold",
    }
}

fn format_boost_summary(item: &NormalizedItem) -> String {
    item.boosts
        .iter()
        .map(|(&cat, &val)| {
            let pct = ((val - 1.0) * 100.0).round() as i64;
            format!("+{pct}% {}", boost_category_label(cat))
        })
        .collect::<Vec<_>>()
        .join(", ")
}

fn is_safe_to_auto_equip(item: &NormalizedItem, reference_level: u16, max_delta: u16) -> bool {
    if !item.enhanceable {
        return true;
    }
    let Some(enh_level) = item.enh_level else {
        return false;
    };
    reference_level.saturating_sub(enh_level) <= max_delta
}

fn relevant_dimensions(spec: PresetSpec) -> Vec<BoostCategory> {
    // Full-5-Slot Multi-Objective Stacking: always consider all complementary boost dimensions
    // so Armor, Helm, Cape, and Pet fill in max XP/CP/Rep/Gold/Damage stacks alongside the primary goal.
    let mut dims = vec![BoostCategory::DmgAll];
    if let Some(race) = spec.race {
        dims.push(race);
    }
    for extra in [
        BoostCategory::Exp,
        BoostCategory::Cp,
        BoostCategory::Rep,
        BoostCategory::Gold,
    ] {
        if !dims.contains(&extra) {
            dims.push(extra);
        }
    }
    dims
}

fn item_tie_rank(item: &NormalizedItem) -> f64 {
    let mut score = 0.0;
    if item.is_equipped {
        score += 100.0;
    } else if item.location == ItemLocation::Inventory {
        score += 50.0;
    }
    if !item.enhanceable {
        score += 20.0;
    }
    if let Some(lvl) = item.enh_level {
        score += f64::from(lvl) * 0.01;
    }
    score
}

fn prune_slot_candidates<'a>(
    items: &[&'a NormalizedItem],
    dims: &[BoostCategory],
) -> Vec<Option<&'a NormalizedItem>> {
    let useful: Vec<&'a NormalizedItem> = items
        .iter()
        .copied()
        .filter(|item| {
            dims.iter()
                .any(|d| item.boosts.get(d).copied().unwrap_or(1.0) > 1.0)
        })
        .collect();
    if useful.is_empty() {
        return vec![None];
    }

    let mut best_by_vector: HashMap<String, &'a NormalizedItem> = HashMap::new();
    for item in useful {
        let key = dims
            .iter()
            .map(|d| format!("{:.4}", item.boosts.get(d).copied().unwrap_or(1.0)))
            .collect::<Vec<_>>()
            .join("|");
        best_by_vector
            .entry(key)
            .and_modify(|existing| {
                if item_tie_rank(item) > item_tie_rank(existing) {
                    *existing = item;
                }
            })
            .or_insert(item);
    }

    let deduped: Vec<&'a NormalizedItem> = best_by_vector.into_values().collect();
    let mut pareto: Vec<&'a NormalizedItem> = deduped
        .iter()
        .copied()
        .filter(|&a| {
            !deduped.iter().any(|&b| {
                if std::ptr::eq(a, b) {
                    return false;
                }
                let mut strictly_better = false;
                for d in dims {
                    let av = a.boosts.get(d).copied().unwrap_or(1.0);
                    let bv = b.boosts.get(d).copied().unwrap_or(1.0);
                    if bv < av {
                        return false;
                    }
                    if bv > av {
                        strictly_better = true;
                    }
                }
                strictly_better
            })
        })
        .collect();

    pareto.sort_by(|a, b| {
        let a_max = dims
            .iter()
            .map(|d| a.boosts.get(d).copied().unwrap_or(1.0))
            .fold(1.0_f64, f64::max);
        let b_max = dims
            .iter()
            .map(|d| b.boosts.get(d).copied().unwrap_or(1.0))
            .fold(1.0_f64, f64::max);
        b_max
            .total_cmp(&a_max)
            .then_with(|| item_tie_rank(b).total_cmp(&item_tie_rank(a)))
            .then_with(|| a.name.cmp(&b.name))
    });

    // Guarantee the strongest candidate for every active boost dimension survives pruning
    // while keeping per-slot breadth bounded (<= 6) so 5-slot combinations stay instant on mobile.
    let mut kept: Vec<&'a NormalizedItem> = Vec::with_capacity(pareto.len().min(6));
    for dim in dims {
        if let Some(&best_for_dim) = pareto
            .iter()
            .filter(|item| item.boosts.get(dim).copied().unwrap_or(1.0) > 1.0)
            .max_by(|a, b| {
                let av = a.boosts.get(dim).copied().unwrap_or(1.0);
                let bv = b.boosts.get(dim).copied().unwrap_or(1.0);
                av.total_cmp(&bv)
                    .then_with(|| item_tie_rank(a).total_cmp(&item_tie_rank(b)))
                    .then_with(|| b.name.cmp(&a.name))
            })
            && !kept.iter().any(|&k| std::ptr::eq(k, best_for_dim))
        {
            kept.push(best_for_dim);
        }
    }
    for item in pareto {
        if kept.len() >= 6 {
            break;
        }
        if !kept.iter().any(|&k| std::ptr::eq(k, item)) {
            kept.push(item);
        }
    }

    let mut out = Vec::with_capacity(1 + kept.len());
    out.push(None);
    out.extend(kept.into_iter().map(Some));
    out
}

#[derive(Clone, Copy)]
struct ComboEval {
    primary: f64,
    secondary: f64,
    swap_cost: f64,
    multipliers: EffectiveMultipliers,
}

fn evaluate_combo(
    combo: &[Option<&NormalizedItem>; 5],
    spec: PresetSpec,
    reference_level: u16,
    max_delta: u16,
) -> ComboEval {
    let mut dmg_all = 1.0_f64;
    let mut racial = 1.0_f64;
    let mut exp = 1.0_f64;
    let mut cp = 1.0_f64;
    let mut rep = 1.0_f64;
    let mut gold = 1.0_f64;

    let mut swap_cost = 0.0_f64;

    for item in combo.iter().flatten() {
        dmg_all = dmg_all.max(
            item.boosts
                .get(&BoostCategory::DmgAll)
                .copied()
                .unwrap_or(1.0),
        );
        if let Some(race) = spec.race {
            racial = racial.max(item.boosts.get(&race).copied().unwrap_or(1.0));
        }
        exp = exp.max(item.boosts.get(&BoostCategory::Exp).copied().unwrap_or(1.0));
        cp = cp.max(item.boosts.get(&BoostCategory::Cp).copied().unwrap_or(1.0));
        rep = rep.max(item.boosts.get(&BoostCategory::Rep).copied().unwrap_or(1.0));
        gold = gold.max(
            item.boosts
                .get(&BoostCategory::Gold)
                .copied()
                .unwrap_or(1.0),
        );

        swap_cost += 1.0;
        if !item.is_equipped {
            swap_cost += 0.4;
        }
        if item.enhanceable {
            swap_cost += 0.15;
            if !is_safe_to_auto_equip(item, reference_level, max_delta) {
                swap_cost += 0.35;
            }
        }
        if item.location == ItemLocation::Bank {
            swap_cost += 0.2;
        }
    }

    let damage = ((dmg_all * racial) * 1_000_000.0).round() / 1_000_000.0;
    let resource_stack = ((exp - 1.0) + (cp - 1.0) + (rep - 1.0) + (gold - 1.0)).max(0.0);
    let (primary, secondary) = match spec.resource {
        Some(ResourceTarget::ExpCp) => ((exp + cp) / 2.0, damage + resource_stack * 0.1),
        Some(ResourceTarget::Rep) => (rep, damage + resource_stack * 0.1),
        Some(ResourceTarget::Gold) => (gold, damage + resource_stack * 0.1),
        None => (damage, resource_stack),
    };

    ComboEval {
        primary,
        secondary,
        swap_cost,
        multipliers: EffectiveMultipliers {
            damage,
            dmg_all,
            racial,
            exp,
            cp,
            rep,
            gold,
        },
    }
}

fn compute_gear_readiness(
    item: &NormalizedItem,
    snapshot: &NormalizedSnapshot,
    preferences: &AccountPreferences,
    catalog: &GameCatalog,
    reference_level: u16,
    max_delta: u16,
) -> GearReadiness {
    if !item.enhanceable || is_safe_to_auto_equip(item, reference_level, max_delta) {
        return GearReadiness::Ready;
    }
    let Some(step) = plan_single_item_enhancement(snapshot, preferences, catalog, item) else {
        return GearReadiness::ManualEnhanceRequired {
            target_enhancement: "Standard".to_string(),
            target_level: reference_level,
            shop_id: None,
            reason: format!(
                "EnhLvl {} is behind Lv {reference_level}",
                item.enh_level.unwrap_or(0)
            ),
        };
    };
    if step.protected_forge {
        return GearReadiness::Ready;
    }
    if step.verified
        && let Some(shop_id) = step.shop_id
    {
        GearReadiness::NeedsAutoEnhance {
            target_enhancement: step.target_enhancement,
            target_tier: step.target_tier,
            target_level: step.target_level,
            shop_id,
            estimated_gold: step.estimated_gold.unwrap_or(0),
        }
    } else {
        GearReadiness::ManualEnhanceRequired {
            target_enhancement: step.target_enhancement,
            target_level: step.target_level,
            shop_id: step.shop_id,
            reason: if step.target_tier == EnhancementTier::Forge {
                "Forge enhancement requires manual visit to /join forge".to_string()
            } else {
                "Enhancement shop not yet verified for auto-enhance".to_string()
            },
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn solve_single_preset(
    candidates_by_slot: &BTreeMap<GearSlot, Vec<&NormalizedItem>>,
    spec: PresetSpec,
    snapshot: &NormalizedSnapshot,
    preferences: &AccountPreferences,
    catalog: &GameCatalog,
    reference_level: u16,
    max_delta: u16,
) -> LoadoutPreset {
    let dims = relevant_dimensions(spec);
    let empty: Vec<&NormalizedItem> = Vec::new();
    let cand_w = prune_slot_candidates(
        candidates_by_slot.get(&GearSlot::Weapon).unwrap_or(&empty),
        &dims,
    );
    let cand_co = prune_slot_candidates(
        candidates_by_slot.get(&GearSlot::Armor).unwrap_or(&empty),
        &dims,
    );
    let cand_he = prune_slot_candidates(
        candidates_by_slot.get(&GearSlot::Helm).unwrap_or(&empty),
        &dims,
    );
    let cand_ba = prune_slot_candidates(
        candidates_by_slot.get(&GearSlot::Cape).unwrap_or(&empty),
        &dims,
    );
    let cand_pe = prune_slot_candidates(
        candidates_by_slot.get(&GearSlot::Pet).unwrap_or(&empty),
        &dims,
    );

    let mut best_combo: [Option<&NormalizedItem>; 5] = [None; 5];
    let mut best_eval = evaluate_combo(&best_combo, spec, reference_level, max_delta);
    let eps = 1e-6;

    for &w in &cand_w {
        for &co in &cand_co {
            for &he in &cand_he {
                for &ba in &cand_ba {
                    for &pe in &cand_pe {
                        let combo = [w, co, he, ba, pe];
                        let current = evaluate_combo(&combo, spec, reference_level, max_delta);

                        let better_primary = current.primary > best_eval.primary + eps;
                        let same_primary = (current.primary - best_eval.primary).abs() <= eps;
                        let better_secondary =
                            same_primary && current.secondary > best_eval.secondary + eps;
                        let same_secondary =
                            same_primary && (current.secondary - best_eval.secondary).abs() <= eps;
                        let cheaper_swap =
                            same_secondary && current.swap_cost < best_eval.swap_cost - eps;

                        if better_primary || better_secondary || cheaper_swap {
                            best_combo = combo;
                            best_eval = current;
                        }
                    }
                }
            }
        }
    }

    let mut slots = BTreeMap::new();
    for (slot, chosen) in GearSlot::ALL.into_iter().zip(best_combo) {
        if let Some(item) = chosen {
            let readiness = compute_gear_readiness(
                item,
                snapshot,
                preferences,
                catalog,
                reference_level,
                max_delta,
            );
            slots.insert(
                slot,
                SelectedGearItem {
                    name: item.name.clone(),
                    item_id: item.item_id,
                    slot,
                    location: item.location,
                    is_ac: item.is_ac,
                    enh_level: item.enh_level,
                    boost_summary: format_boost_summary(item),
                    readiness,
                },
            );
        }
    }

    LoadoutPreset {
        key: spec.key.as_str().to_string(),
        label: spec.label.to_string(),
        class_name: None,
        slots,
        effective_multipliers: best_eval.multipliers,
    }
}

fn pick_best_owned_class_for_role(
    role: RoleKey,
    snapshot: &NormalizedSnapshot,
    preferences: &AccountPreferences,
    catalog: &GameCatalog,
    reference_level: u16,
    max_delta: u16,
) -> Option<String> {
    let is_member = snapshot.is_member.unwrap_or(false);
    let mut owned_class_map: HashMap<String, &NormalizedItem> = HashMap::new();
    for item in &snapshot.items {
        if item.slot == EquipmentSlot::Class && (!item.is_member_only || is_member) {
            owned_class_map.insert(item.name.to_ascii_lowercase(), item);
        }
    }

    let preferred = match role {
        RoleKey::Farm => preferences.role_classes.farm.as_deref(),
        RoleKey::Solo => preferences.role_classes.solo.as_deref(),
        RoleKey::Support => preferences.role_classes.support.as_deref(),
    };
    if let Some(pref_name) = preferred
        && let Some(owned) = owned_class_map.get(&pref_name.to_ascii_lowercase())
    {
        return Some(owned.name.clone());
    }

    let target_role = role.to_combat_role();
    let role_key_str = role.as_str();
    let mut best_ready: Option<(String, f64)> = None;
    let mut best_fallback: Option<(String, f64)> = None;

    for cls in &catalog.classes.classes {
        if !cls.roles.contains(&target_role) {
            continue;
        }
        let Some(&owned) = owned_class_map.get(&cls.name.to_ascii_lowercase()) else {
            continue;
        };
        let score = cls.role_priority.get(role_key_str).copied().unwrap_or(0.0);
        let ready = owned.class_rank == Some(10)
            && is_safe_to_auto_equip(owned, reference_level, max_delta);
        if ready {
            if best_ready.as_ref().is_none_or(|(_, s)| score > *s) {
                best_ready = Some((owned.name.clone(), score));
            }
        } else if best_fallback.as_ref().is_none_or(|(_, s)| score > *s) {
            best_fallback = Some((owned.name.clone(), score));
        }
    }
    best_ready.or(best_fallback).map(|(name, _)| name)
}

/// Solves optimal Inventory + Bank boost stacks, flags low-EnhLvl gear for enhancement first,
/// builds Farm/Solo/Support role presets, and compiles the AC-only Protection Policy.
pub fn solve_loadouts(input: &SolveLoadoutsInput<'_>) -> LoadoutBundle {
    let snapshot = input.snapshot;
    let preferences = input.preferences;
    let catalog = input.catalog;
    let enhancement_plan = input.enhancement_plan;

    let reference_level = enhancement_plan.reference_level;
    let max_delta = preferences.loadout_policy.max_enh_level_delta;

    let mut candidates_by_slot: BTreeMap<GearSlot, Vec<&NormalizedItem>> = BTreeMap::new();
    for slot in GearSlot::ALL {
        candidates_by_slot.insert(slot, Vec::new());
    }

    let mut needs_enhancement_first = Vec::new();
    let mut seen_needs_enh: HashSet<String> = HashSet::new();

    let is_member = snapshot.is_member.unwrap_or(false);
    for item in &snapshot.items {
        if item.is_member_only && !is_member {
            continue;
        }
        let Some(slot) = GearSlot::from_equipment_slot(item.slot) else {
            continue;
        };
        let has_boost = !item.boosts.is_empty();
        if has_boost && let Some(bucket) = candidates_by_slot.get_mut(&slot) {
            bucket.push(item);
        }

        if has_boost
            && !is_safe_to_auto_equip(item, reference_level, max_delta)
            && let Some(enh_slot) = slot.to_enhanceable_slot()
        {
            let dedupe_key = item.name.to_ascii_lowercase();
            if seen_needs_enh.insert(dedupe_key) {
                let max_boost_multiplier = item.boosts.values().copied().fold(1.0_f64, f64::max);
                let planned = plan_single_item_enhancement(snapshot, preferences, catalog, item);
                needs_enhancement_first.push(EnhancementCandidate {
                    name: item.name.clone(),
                    item_id: item.item_id,
                    slot: enh_slot,
                    location: item.location,
                    current_enh_level: item.enh_level.unwrap_or(0),
                    reference_level,
                    max_boost_multiplier,
                    has_dmg_all: item
                        .boosts
                        .get(&BoostCategory::DmgAll)
                        .copied()
                        .unwrap_or(1.0)
                        > 1.0,
                    boost_summary: format_boost_summary(item),
                    target_enhancement: planned
                        .as_ref()
                        .map(|s| s.target_enhancement.clone())
                        .unwrap_or_else(|| "Lucky".to_string()),
                    target_tier: planned
                        .as_ref()
                        .map(|s| s.target_tier)
                        .unwrap_or(EnhancementTier::Standard),
                    shop_id: planned.as_ref().and_then(|s| s.shop_id),
                    verified: planned.as_ref().is_some_and(|s| s.verified),
                    estimated_gold: planned.as_ref().and_then(|s| s.estimated_gold),
                });
            }
        }
    }

    needs_enhancement_first.sort_by(|a, b| {
        let score_a = if a.has_dmg_all { 10.0 } else { 0.0 } + a.max_boost_multiplier;
        let score_b = if b.has_dmg_all { 10.0 } else { 0.0 } + b.max_boost_multiplier;
        if (score_b - score_a).abs() > 1e-6 {
            score_b.total_cmp(&score_a)
        } else {
            a.name.cmp(&b.name)
        }
    });

    let mut presets = BTreeMap::new();
    for spec in PRESET_SPECS {
        presets.insert(
            spec.key,
            solve_single_preset(
                &candidates_by_slot,
                spec,
                snapshot,
                preferences,
                catalog,
                reference_level,
                max_delta,
            ),
        );
    }

    let mut role_presets = BTreeMap::new();
    for role in RoleKey::ALL {
        let Some(class_name) = pick_best_owned_class_for_role(
            role,
            snapshot,
            preferences,
            catalog,
            reference_level,
            max_delta,
        ) else {
            continue;
        };
        let mut base = presets[&PresetKey::All].clone();
        base.key = role.as_str().to_string();
        base.label = format!("Role: {} ({class_name})", role.title_case());
        base.class_name = Some(class_name);
        role_presets.insert(role, base);
    }

    let utility_pet_set: HashSet<String> = catalog
        .classes
        .utility_pets
        .iter()
        .map(|p| p.to_ascii_lowercase())
        .collect();
    let mut protected_set: BTreeSet<String> = BTreeSet::new();

    for pinned in &preferences.pinned_items {
        protected_set.insert(pinned.clone());
    }

    for preset in presets.values().chain(role_presets.values()) {
        if let Some(cls) = &preset.class_name {
            protected_set.insert(cls.clone());
        }
        for sel in preset.slots.values() {
            protected_set.insert(sel.name.clone());
        }
    }

    for item in &snapshot.items {
        if item.is_equipped
            || item.slot == EquipmentSlot::Class
            || item.item_type == "ServerUse"
            || item.slot == EquipmentSlot::Misc
            || matches!(item.item_type.as_str(), "Quest Item" | "Resource" | "Misc")
            || (item.slot == EquipmentSlot::Pet
                && (utility_pet_set.contains(&item.name.to_ascii_lowercase())
                    || item
                        .raw_meta
                        .as_deref()
                        .unwrap_or("")
                        .to_ascii_lowercase()
                        .contains("bank")))
        {
            protected_set.insert(item.name.clone());
        }
    }

    let protected_lower: HashSet<String> = protected_set
        .iter()
        .map(|n| n.to_ascii_lowercase())
        .collect();
    let mut auto_bank_set: BTreeSet<String> = BTreeSet::new();
    for item in &snapshot.items {
        if item.location != ItemLocation::Inventory || !item.is_ac || item.is_equipped {
            continue;
        }
        if GearSlot::from_equipment_slot(item.slot).is_none() {
            continue;
        }
        if protected_lower.contains(&item.name.to_ascii_lowercase()) {
            continue;
        }
        auto_bank_set.insert(item.name.clone());
    }

    LoadoutBundle {
        schema_version: 1,
        username: snapshot.username.clone(),
        generated_at: snapshot.captured_at.clone(),
        reference_level,
        max_enh_level_delta: max_delta,
        auto_match_map_race: preferences.loadout_policy.auto_match_map_race,
        presets,
        role_presets,
        needs_enhancement_first,
        protection_policy: ProtectionPolicySummary {
            allow_auto_bank: preferences.loadout_policy.allow_auto_bank,
            protected_items: protected_set.into_iter().collect(),
            protected_types: vec![
                "Class".to_string(),
                "ServerUse".to_string(),
                "Resource".to_string(),
                "Quest Item".to_string(),
                "Misc".to_string(),
            ],
            auto_bank_candidates: auto_bank_set.into_iter().collect(),
        },
        enhancement_plan: enhancement_plan.clone(),
    }
}

fn lua_quote(value: &str) -> String {
    let escaped = value
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\r', "\\r")
        .replace('\n', "\\n")
        .replace('\0', "\\0");
    format!("\"{escaped}\"")
}

fn enh_slot_code(slot: EnhanceableSlot) -> &'static str {
    match slot {
        EnhanceableSlot::Class => "ar",
        EnhanceableSlot::Weapon => "Weapon",
        EnhanceableSlot::Helm => "he",
        EnhanceableSlot::Cape => "ba",
    }
}

fn render_preset_lua(preset: &LoadoutPreset, indent: &str) -> String {
    let mut lines = Vec::new();
    lines.push(format!("{indent}[{}] = {{", lua_quote(&preset.key)));
    lines.push(format!("{indent}  label = {},", lua_quote(&preset.label)));
    if let Some(class_name) = &preset.class_name {
        lines.push(format!("{indent}  className = {},", lua_quote(class_name)));
    }
    lines.push(format!("{indent}  slots = {{"));
    for slot in GearSlot::ALL {
        if let Some(sel) = preset.slots.get(&slot) {
            lines.push(format!(
                "{indent}    {} = {},",
                slot.as_code(),
                lua_quote(&sel.name)
            ));
        }
    }
    lines.push(format!("{indent}  }},"));
    let m = preset.effective_multipliers;
    lines.push(format!(
        "{indent}  multipliers = {{ damage = {}, exp = {}, cp = {}, rep = {}, gold = {} }},",
        m.damage, m.exp, m.cp, m.rep, m.gold
    ));
    lines.push(format!("{indent}}},"));
    lines.join("\n")
}

/// Renders a deterministic, escaped Lua 5.4 Loadout Manifest matching `plugins/grimforge.lua`.
pub fn render_lua_manifest(bundle: &LoadoutBundle) -> String {
    let mut lines = Vec::new();
    lines.push(
        "-- Auto-generated by GrimForge. Do not edit manually; re-run `grimforge sync`."
            .to_string(),
    );
    lines.push("return {".to_string());
    lines.push(format!("  schemaVersion = {},", bundle.schema_version));
    lines.push(format!("  username = {},", lua_quote(&bundle.username)));
    lines.push(format!(
        "  generatedAt = {},",
        lua_quote(&bundle.generated_at)
    ));
    lines.push(format!("  referenceLevel = {},", bundle.reference_level));
    lines.push(format!(
        "  autoMatchMapRace = {},",
        bundle.auto_match_map_race
    ));

    lines.push("  presets = {".to_string());
    for spec in PRESET_SPECS {
        if let Some(preset) = bundle.presets.get(&spec.key) {
            lines.push(render_preset_lua(preset, "    "));
        }
    }
    lines.push("  },".to_string());

    lines.push("  rolePresets = {".to_string());
    for role in RoleKey::ALL {
        if let Some(preset) = bundle.role_presets.get(&role) {
            lines.push(render_preset_lua(preset, "    "));
        }
    }
    lines.push("  },".to_string());

    lines.push("  protectionPolicy = {".to_string());
    lines.push(format!(
        "    allowAutoBank = {},",
        bundle.protection_policy.allow_auto_bank
    ));
    lines.push("    protectedItems = {".to_string());
    for name in &bundle.protection_policy.protected_items {
        lines.push(format!("      [{}] = true,", lua_quote(name)));
    }
    lines.push("    },".to_string());
    lines.push("    autoBankCandidates = {".to_string());
    for name in &bundle.protection_policy.auto_bank_candidates {
        lines.push(format!("      [{}] = true,", lua_quote(name)));
    }
    lines.push("    },".to_string());
    lines.push("  },".to_string());

    lines.push("  enhancementPlan = {".to_string());
    let active_cls_lua = bundle
        .enhancement_plan
        .active_class
        .as_deref()
        .map(lua_quote)
        .unwrap_or_else(|| "nil".to_string());
    lines.push(format!("    activeClass = {active_cls_lua},"));
    lines.push(format!(
        "    recipeLabel = {},",
        lua_quote(&bundle.enhancement_plan.recipe_label)
    ));
    lines.push(format!(
        "    autoEnhanceReady = {},",
        bundle.enhancement_plan.auto_enhance_ready
    ));
    lines.push("    steps = {".to_string());
    for step in &bundle.enhancement_plan.steps {
        if !step.needs_level_upgrade && !step.needs_pattern_change {
            continue;
        }
        let tier = match step.target_tier {
            crate::enhancements::EnhancementTier::Standard => "standard",
            crate::enhancements::EnhancementTier::Awe => "awe",
            crate::enhancements::EnhancementTier::Forge => "forge",
        };
        let char_item_lua = step
            .char_item_id
            .map(|id| id.to_string())
            .unwrap_or_else(|| "nil".to_string());
        let shop_id_lua = step
            .shop_id
            .map(|id| id.to_string())
            .unwrap_or_else(|| "nil".to_string());
        lines.push("      {".to_string());
        lines.push(format!(
            "        itemName = {},",
            lua_quote(&step.item_name)
        ));
        lines.push(format!("        itemId = {},", step.item_id));
        lines.push(format!("        charItemId = {char_item_lua},"));
        lines.push(format!(
            "        slot = {},",
            lua_quote(enh_slot_code(step.slot))
        ));
        lines.push(format!(
            "        currentPattern = {},",
            lua_quote(
                step.current_special
                    .as_deref()
                    .unwrap_or(&step.current_pattern)
            )
        ));
        lines.push(format!("        currentLevel = {},", step.current_level));
        lines.push(format!(
            "        targetEnhancement = {},",
            lua_quote(&step.target_enhancement)
        ));
        lines.push(format!("        targetTier = {},", lua_quote(tier)));
        lines.push(format!("        targetLevel = {},", step.target_level));
        lines.push(format!("        shopId = {shop_id_lua},"));
        lines.push(format!("        verified = {},", step.verified));
        lines.push(format!("        reason = {},", lua_quote(&step.reason)));
        lines.push("      },".to_string());
    }
    lines.push("    },".to_string());
    lines.push("  },".to_string());
    lines.push("}".to_string());
    lines.push(String::new());
    lines.join("\n")
}
