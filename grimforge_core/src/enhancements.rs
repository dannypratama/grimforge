//! Enhancement advisor: Standard -> Awe -> Forge recipe planner and EnhLvl gap detector.

use crate::catalog::{EnhancementRecipe, GameCatalog, RecipeSlot};
use crate::types::{
    AccountPreferences, CombatMode, ENHANCEABLE_SLOTS, EnhanceableSlot, EquipmentSlot,
    ItemLocation, NormalizedItem, NormalizedSnapshot,
};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

const AWE_EVIDENCE_ITEMS: [&str; 5] = [
    "blade of awe",
    "armor of awe",
    "cape of awe",
    "helm of awe",
    "awethur's accoutrements",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EnhancementTier {
    Standard,
    Awe,
    Forge,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EnhancementStep {
    pub item_name: String,
    pub item_id: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub char_item_id: Option<i64>,
    pub slot: EnhanceableSlot,
    pub location: ItemLocation,
    pub current_pattern: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_special: Option<String>,
    pub current_level: u16,
    pub target_enhancement: String,
    pub target_tier: EnhancementTier,
    pub target_level: u16,
    pub level_gap: u16,
    pub needs_level_upgrade: bool,
    pub needs_pattern_change: bool,
    pub shop_id: Option<u32>,
    pub verified: bool,
    #[serde(default)]
    pub protected_forge: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub estimated_gold: Option<i64>,
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LockedForgeUpgrade {
    pub slot: EnhanceableSlot,
    pub enhancement: String,
    pub min_blacksmithing_rank: u8,
    pub summary: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OutdatedClassEntry {
    pub name: String,
    #[serde(default)]
    pub item_id: i64,
    #[serde(default = "default_inventory_loc")]
    pub location: ItemLocation,
    pub current_level: u16,
    pub current_pattern: String,
    pub target_pattern: String,
    #[serde(default)]
    pub target_level: u16,
    pub level_gap: u16,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shop_id: Option<u32>,
    #[serde(default)]
    pub verified: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub estimated_gold: Option<i64>,
}

const fn default_inventory_loc() -> ItemLocation {
    ItemLocation::Inventory
}

impl OutdatedClassEntry {
    /// Converts an outdated owned class into a single-slot [`EnhancementStep`] ready for
    /// 1-click Unbank -> verified Auto-Enhance.
    pub fn to_enhancement_step(&self) -> EnhancementStep {
        EnhancementStep {
            item_name: self.name.clone(),
            item_id: self.item_id,
            char_item_id: None,
            slot: EnhanceableSlot::Class,
            location: self.location,
            current_pattern: self.current_pattern.clone(),
            current_special: None,
            current_level: self.current_level,
            target_enhancement: self.target_pattern.clone(),
            target_tier: EnhancementTier::Standard,
            target_level: self.target_level,
            level_gap: self.level_gap,
            needs_level_upgrade: self.level_gap > 0,
            needs_pattern_change: !self
                .current_pattern
                .eq_ignore_ascii_case(&self.target_pattern),
            shop_id: self.shop_id,
            verified: self.verified,
            protected_forge: false,
            estimated_gold: self.estimated_gold,
            reason: format!(
                "Class {} Lv {} -> {} Lv {}",
                self.current_pattern, self.current_level, self.target_pattern, self.target_level
            ),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EnhancementPlan {
    pub active_class: Option<String>,
    #[serde(default)]
    pub combat_mode: CombatMode,
    pub recipe_id: String,
    pub recipe_label: String,
    pub reference_level: u16,
    pub level_estimated: bool,
    pub awe_unlocked: bool,
    pub unlocked_forge: Vec<String>,
    pub auto_enhance_ready: bool,
    pub steps: Vec<EnhancementStep>,
    pub locked_forge_upgrades: Vec<LockedForgeUpgrade>,
    pub outdated_owned_classes: Vec<OutdatedClassEntry>,
}

pub struct PlanEnhancementsInput<'a> {
    pub snapshot: &'a NormalizedSnapshot,
    pub preferences: &'a AccountPreferences,
    pub catalog: &'a GameCatalog,
    pub target_item_names: &'a [String],
}

struct ResolvedTarget {
    target_enhancement: String,
    target_tier: EnhancementTier,
    shop_id: Option<u32>,
    verified: bool,
}

fn to_enhanceable_slot(slot: EquipmentSlot) -> Option<EnhanceableSlot> {
    match slot {
        EquipmentSlot::Class => Some(EnhanceableSlot::Class),
        EquipmentSlot::Weapon => Some(EnhanceableSlot::Weapon),
        EquipmentSlot::Helm => Some(EnhanceableSlot::Helm),
        EquipmentSlot::Cape => Some(EnhanceableSlot::Cape),
        _ => None,
    }
}

fn resolve_reference_level(snapshot: &NormalizedSnapshot) -> (u16, bool) {
    if let Some(level) = snapshot.level
        && level > 0
    {
        return (level, false);
    }
    let max_enh = snapshot
        .items
        .iter()
        .filter(|i| i.enhanceable)
        .filter_map(|i| i.enh_level)
        .max()
        .unwrap_or(0);
    (if max_enh > 0 { max_enh } else { 1 }, true)
}

fn detect_awe_unlocked(snapshot: &NormalizedSnapshot) -> bool {
    if snapshot
        .char_page_badges
        .iter()
        .any(|b| b.to_ascii_lowercase().contains("blade of awe"))
    {
        return true;
    }
    snapshot.items.iter().any(|i| {
        let lower = i.name.to_ascii_lowercase();
        AWE_EVIDENCE_ITEMS.contains(&lower.as_str())
    })
}

fn pattern_name(catalog: &GameCatalog, pattern_id: Option<u16>) -> String {
    let Some(id) = pattern_id else {
        return "Unknown".to_string();
    };
    catalog
        .enhancements
        .patterns
        .get(&id.to_string())
        .cloned()
        .unwrap_or_else(|| format!("Pattern#{id}"))
}

fn recipe_slot_for(recipe: &EnhancementRecipe, slot: EnhanceableSlot) -> Option<&RecipeSlot> {
    match slot {
        EnhanceableSlot::Class => None,
        EnhanceableSlot::Weapon => Some(&recipe.weapon_slot),
        EnhanceableSlot::Helm => Some(&recipe.helm_slot),
        EnhanceableSlot::Cape => Some(&recipe.cape_slot),
    }
}

const LEGACY_LUCKY_SHOP_ID: u32 = 147;

/// Deterministic Gold estimate for UI previews (real live shop cost is still checked before packet send).
pub fn estimate_enhancement_gold(target_level: u16, tier: EnhancementTier) -> Option<i64> {
    let lvl = i64::from(target_level.max(1));
    match tier {
        EnhancementTier::Standard => Some(lvl * 125),
        EnhancementTier::Awe => Some(lvl * 250),
        EnhancementTier::Forge => None,
    }
}

/// Auto-detects Forge enhancements already present on any owned item (Equipped, Inventory, or Bank)
/// via verified `proc_id` mappings or known `enh_pattern_name` values.
#[must_use]
pub fn detect_unlocked_forge_from_snapshot(
    snapshot: &NormalizedSnapshot,
    catalog: &GameCatalog,
) -> Vec<String> {
    let mut detected: Vec<String> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();

    for item in &snapshot.items {
        if !item.enhanceable {
            continue;
        }
        let mut candidate: Option<String> = None;
        if let Some(pid) = item.proc_id
            && let Some(proc_name) = catalog.enhancements.proc_ids.get(&pid.to_string())
            && is_forge_enhancement_name(catalog, proc_name)
        {
            candidate = Some(proc_name.clone());
        }
        if candidate.is_none() {
            let pat = pattern_name(catalog, item.enh_pattern_id);
            if is_forge_enhancement_name(catalog, &pat) {
                candidate = Some(pat);
            }
        }
        if let Some(name) = candidate
            && let Some(canonical) = catalog
                .enhancements
                .tiers
                .forge
                .keys()
                .find(|k| k.eq_ignore_ascii_case(&name))
            && seen.insert(canonical.to_ascii_lowercase())
        {
            detected.push(canonical.clone());
        }
    }
    detected.sort_by_key(|a| a.to_ascii_lowercase());
    detected
}

fn effective_unlocked_forge(
    snapshot: &NormalizedSnapshot,
    preferences: &AccountPreferences,
    catalog: &GameCatalog,
) -> (Vec<String>, HashSet<String>) {
    let mut merged: Vec<String> = Vec::new();
    let mut set: HashSet<String> = HashSet::new();
    for name in preferences
        .unlocked_forge
        .iter()
        .cloned()
        .chain(detect_unlocked_forge_from_snapshot(snapshot, catalog))
    {
        let key = name.trim().to_ascii_lowercase();
        if !key.is_empty() && set.insert(key) {
            merged.push(name);
        }
    }
    merged.sort_by_key(|a| a.to_ascii_lowercase());
    (merged, set)
}

fn is_forge_enhancement_name(catalog: &GameCatalog, name: &str) -> bool {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return false;
    }
    catalog
        .enhancements
        .tiers
        .forge
        .keys()
        .any(|k| k.eq_ignore_ascii_case(trimmed))
}

fn resolve_standard_shop(
    catalog: &GameCatalog,
    std_name: &str,
    reference_level: u16,
) -> (Option<u32>, bool) {
    if reference_level < 50 {
        if std_name.eq_ignore_ascii_case("lucky") {
            let legacy_verified = catalog
                .shops
                .shops
                .iter()
                .find(|s| s.id == LEGACY_LUCKY_SHOP_ID)
                .is_some_and(|s| s.verified);
            return (Some(LEGACY_LUCKY_SHOP_ID), legacy_verified);
        }
        return (None, false);
    }
    let std_meta = catalog.enhancements.tiers.standard.get(std_name);
    (
        std_meta.map(|m| m.shop_id),
        std_meta.is_some_and(|m| m.verified),
    )
}

fn resolve_target_for_slot(
    slot: EnhanceableSlot,
    recipe: &EnhancementRecipe,
    catalog: &GameCatalog,
    awe_unlocked: bool,
    unlocked_forge_set: &HashSet<String>,
    reference_level: u16,
) -> ResolvedTarget {
    if slot == EnhanceableSlot::Class {
        let std_name = &recipe.class_slot.standard;
        let (shop_id, verified) = resolve_standard_shop(catalog, std_name, reference_level);
        return ResolvedTarget {
            target_enhancement: std_name.clone(),
            target_tier: EnhancementTier::Standard,
            shop_id,
            verified,
        };
    }

    let Some(slot_recipe) = recipe_slot_for(recipe, slot) else {
        let std_name = &recipe.class_slot.standard;
        let (shop_id, verified) = resolve_standard_shop(catalog, std_name, reference_level);
        return ResolvedTarget {
            target_enhancement: std_name.clone(),
            target_tier: EnhancementTier::Standard,
            shop_id,
            verified,
        };
    };
    if reference_level >= 60
        && let Some(forge_list) = &slot_recipe.forge
    {
        for forge_name in forge_list {
            if unlocked_forge_set.contains(&forge_name.to_ascii_lowercase()) {
                let forge_meta = catalog.enhancements.tiers.forge.get(forge_name);
                return ResolvedTarget {
                    target_enhancement: forge_name.clone(),
                    target_tier: EnhancementTier::Forge,
                    shop_id: None,
                    verified: forge_meta.is_some_and(|m| m.verified),
                };
            }
        }
    }

    if reference_level >= 50
        && awe_unlocked
        && let Some(awe_name) = &slot_recipe.awe
    {
        let awe_meta = catalog.enhancements.tiers.awe.get(awe_name);
        let use_wizard_awe = slot_recipe.standard.eq_ignore_ascii_case("wizard");
        let shop_id = if use_wizard_awe {
            awe_meta.and_then(|m| m.wizard_shop_id.or(Some(m.shop_id)))
        } else {
            awe_meta.map(|m| m.shop_id)
        };
        return ResolvedTarget {
            target_enhancement: awe_name.clone(),
            target_tier: EnhancementTier::Awe,
            shop_id,
            verified: awe_meta.is_some_and(|m| m.verified),
        };
    }

    let std_name = &slot_recipe.standard;
    let (shop_id, verified) = resolve_standard_shop(catalog, std_name, reference_level);
    ResolvedTarget {
        target_enhancement: std_name.clone(),
        target_tier: EnhancementTier::Standard,
        shop_id,
        verified,
    }
}

fn select_recipe_for_class<'a>(
    catalog: &'a GameCatalog,
    active_class: Option<&str>,
    combat_mode: CombatMode,
) -> (String, Option<&'a EnhancementRecipe>) {
    let class_catalog_entry = active_class.and_then(|active_name| {
        catalog
            .classes
            .classes
            .iter()
            .find(|c| c.name.eq_ignore_ascii_case(active_name))
    });
    let recipe_id = class_catalog_entry
        .and_then(|c| {
            c.mode_recipes
                .get(combat_mode.as_str())
                .cloned()
                .or_else(|| Some(c.enhancement_recipe_id.clone()))
        })
        .unwrap_or_else(|| match combat_mode {
            CombatMode::Ultra => "ultra_dps_physical".to_string(),
            CombatMode::Farm => "farm_lucky_hv".to_string(),
            CombatMode::Solo => "physical_lucky".to_string(),
        });
    let recipe = catalog
        .enhancements
        .recipes
        .get(&recipe_id)
        .or_else(|| catalog.enhancements.recipes.get("physical_lucky"))
        .or_else(|| catalog.enhancements.recipes.values().next());
    (recipe_id, recipe)
}

#[allow(clippy::too_many_arguments)]
fn build_step_for_item(
    item: &NormalizedItem,
    slot: EnhanceableSlot,
    recipe: &EnhancementRecipe,
    catalog: &GameCatalog,
    preferences: &AccountPreferences,
    awe_unlocked: bool,
    unlocked_forge_set: &HashSet<String>,
    reference_level: u16,
    max_delta: u16,
) -> EnhancementStep {
    let target = resolve_target_for_slot(
        slot,
        recipe,
        catalog,
        awe_unlocked,
        unlocked_forge_set,
        reference_level,
    );
    let current_level = item.enh_level.unwrap_or(0);
    let level_gap = reference_level.saturating_sub(current_level);
    let override_cfg = preferences
        .enhancement_overrides
        .iter()
        .find(|(k, _)| k.eq_ignore_ascii_case(&item.name))
        .map(|(_, v)| v);
    let detected_special = item
        .proc_id
        .and_then(|pid| catalog.enhancements.proc_ids.get(&pid.to_string()).cloned())
        .or_else(|| {
            item.enh_pattern_id.and_then(|pat| {
                catalog
                    .enhancements
                    .forge_pattern_ids
                    .get(&pat.to_string())
                    .cloned()
            })
        });
    let current_pattern = override_cfg
        .and_then(|o| o.pattern.clone())
        .unwrap_or_else(|| pattern_name(catalog, item.enh_pattern_id));
    let current_special = detected_special.or_else(|| override_cfg.and_then(|o| o.special.clone()));

    // Forge Protection Guard: never overwrite an existing Forge proc back to Standard or Awe.
    let existing_forge_name = current_special
        .as_deref()
        .filter(|s| is_forge_enhancement_name(catalog, s))
        .or_else(|| {
            is_forge_enhancement_name(catalog, &current_pattern).then_some(current_pattern.as_str())
        });
    if let Some(forge_name) = existing_forge_name
        && target.target_tier != EnhancementTier::Forge
    {
        return EnhancementStep {
            item_name: item.name.clone(),
            item_id: item.item_id,
            char_item_id: item.char_item_id,
            slot,
            location: item.location,
            current_pattern: current_pattern.clone(),
            current_special: Some(forge_name.to_string()),
            current_level,
            target_enhancement: forge_name.to_string(),
            target_tier: EnhancementTier::Forge,
            target_level: reference_level,
            level_gap,
            needs_level_upgrade: false,
            needs_pattern_change: false,
            shop_id: None,
            verified: false,
            protected_forge: true,
            estimated_gold: None,
            reason: format!(
                "Forge Protection Guard: keeping {forge_name} (never overwritten with Standard/Awe)"
            ),
        };
    }

    let needs_level_upgrade = level_gap > max_delta;
    let needs_pattern_change = match target.target_tier {
        EnhancementTier::Standard => {
            !current_pattern.eq_ignore_ascii_case(&target.target_enhancement)
        }
        EnhancementTier::Awe | EnhancementTier::Forge => !current_special
            .as_deref()
            .unwrap_or("")
            .eq_ignore_ascii_case(&target.target_enhancement),
    };

    let mut reasons = Vec::new();
    if needs_level_upgrade {
        reasons.push(format!(
            "EnhLvl {current_level} is {level_gap} levels behind Lv {reference_level}"
        ));
    }
    if needs_pattern_change {
        let current_desc = current_special.as_deref().unwrap_or(&current_pattern);
        let tier_label = match target.target_tier {
            EnhancementTier::Standard => "standard",
            EnhancementTier::Awe => "awe",
            EnhancementTier::Forge => "forge",
        };
        reasons.push(format!(
            "Current {current_desc} -> recommended {} ({tier_label})",
            target.target_enhancement
        ));
    }

    let estimated_gold = if needs_level_upgrade || needs_pattern_change {
        estimate_enhancement_gold(reference_level, target.target_tier)
    } else {
        None
    };

    EnhancementStep {
        item_name: item.name.clone(),
        item_id: item.item_id,
        char_item_id: item.char_item_id,
        slot,
        location: item.location,
        current_pattern,
        current_special,
        current_level,
        target_enhancement: target.target_enhancement,
        target_tier: target.target_tier,
        target_level: reference_level,
        level_gap,
        needs_level_upgrade,
        needs_pattern_change,
        shop_id: target.shop_id,
        verified: target.verified,
        protected_forge: false,
        estimated_gold,
        reason: if reasons.is_empty() {
            "Up to date".to_string()
        } else {
            reasons.join("; ")
        },
    }
}

/// Evaluates the exact enhancement step for a single owned enhanceable item (Inventory or Bank)
/// using the active class + combat mode recipe, `< Lv 50` scaling, and Forge Protection Guard.
pub fn plan_single_item_enhancement(
    snapshot: &NormalizedSnapshot,
    preferences: &AccountPreferences,
    catalog: &GameCatalog,
    item: &NormalizedItem,
) -> Option<EnhancementStep> {
    let slot = to_enhanceable_slot(item.slot)?;
    let (reference_level, _) = resolve_reference_level(snapshot);
    let awe_unlocked = detect_awe_unlocked(snapshot);
    let (_, unlocked_forge_set) = effective_unlocked_forge(snapshot, preferences, catalog);
    let max_delta = preferences.loadout_policy.max_enh_level_delta;
    let active_class = snapshot
        .items
        .iter()
        .find(|i| i.is_equipped && i.slot == EquipmentSlot::Class)
        .map(|i| i.name.as_str());
    let (_, recipe) = select_recipe_for_class(catalog, active_class, preferences.combat_mode);
    let recipe = recipe?;
    Some(build_step_for_item(
        item,
        slot,
        recipe,
        catalog,
        preferences,
        awe_unlocked,
        &unlocked_forge_set,
        reference_level,
        max_delta,
    ))
}

/// Evaluates all 4 enhanceable slots on active (and optionally targeted) items, producing
/// unlocked Standard/Awe/Forge recommendations and highlighting Forge unlocks and outdated classes.
pub fn plan_enhancements(input: &PlanEnhancementsInput<'_>) -> EnhancementPlan {
    let snapshot = input.snapshot;
    let preferences = input.preferences;
    let catalog = input.catalog;

    let (reference_level, level_estimated) = resolve_reference_level(snapshot);
    let awe_unlocked = detect_awe_unlocked(snapshot);
    let (merged_unlocked_forge, unlocked_forge_set) =
        effective_unlocked_forge(snapshot, preferences, catalog);
    let max_delta = preferences.loadout_policy.max_enh_level_delta;
    let combat_mode = preferences.combat_mode;

    let mut equipped_by_slot: HashMap<EnhanceableSlot, &NormalizedItem> = HashMap::new();
    for item in &snapshot.items {
        if item.is_equipped
            && let Some(enh_slot) = to_enhanceable_slot(item.slot)
        {
            equipped_by_slot.insert(enh_slot, item);
        }
    }

    let active_class = equipped_by_slot
        .get(&EnhanceableSlot::Class)
        .map(|i| i.name.clone());
    let (recipe_id, recipe_opt) =
        select_recipe_for_class(catalog, active_class.as_deref(), combat_mode);
    let Some(recipe) = recipe_opt else {
        return EnhancementPlan {
            active_class,
            combat_mode,
            recipe_id,
            recipe_label: "Default".to_string(),
            reference_level,
            level_estimated,
            awe_unlocked,
            unlocked_forge: merged_unlocked_forge,
            auto_enhance_ready: false,
            steps: Vec::new(),
            locked_forge_upgrades: Vec::new(),
            outdated_owned_classes: Vec::new(),
        };
    };

    let mut candidate_items: Vec<&NormalizedItem> = Vec::new();
    let mut seen_names: HashSet<String> = HashSet::new();

    for slot in ENHANCEABLE_SLOTS {
        if let Some(&equipped) = equipped_by_slot.get(&slot) {
            candidate_items.push(equipped);
            seen_names.insert(equipped.name.to_ascii_lowercase());
        }
    }

    for name in input.target_item_names {
        let lower = name.to_ascii_lowercase();
        if seen_names.contains(&lower) {
            continue;
        }
        if let Some(matched) = snapshot
            .items
            .iter()
            .find(|i| i.enhanceable && i.name.eq_ignore_ascii_case(name))
        {
            candidate_items.push(matched);
            seen_names.insert(lower);
        }
    }

    let mut steps = Vec::with_capacity(candidate_items.len());
    for item in candidate_items {
        let Some(slot) = to_enhanceable_slot(item.slot) else {
            continue;
        };
        steps.push(build_step_for_item(
            item,
            slot,
            recipe,
            catalog,
            preferences,
            awe_unlocked,
            &unlocked_forge_set,
            reference_level,
            max_delta,
        ));
    }

    let mut locked_forge_upgrades = Vec::new();
    for slot in [
        EnhanceableSlot::Weapon,
        EnhanceableSlot::Helm,
        EnhanceableSlot::Cape,
    ] {
        let Some(slot_recipe) = recipe_slot_for(recipe, slot) else {
            continue;
        };
        for forge_name in slot_recipe.forge.as_deref().unwrap_or(&[]) {
            if unlocked_forge_set.contains(&forge_name.to_ascii_lowercase()) {
                continue;
            }
            if let Some(meta) = catalog.enhancements.tiers.forge.get(forge_name) {
                locked_forge_upgrades.push(LockedForgeUpgrade {
                    slot,
                    enhancement: forge_name.clone(),
                    min_blacksmithing_rank: meta.min_blacksmithing_rank,
                    summary: meta.summary.clone(),
                });
            }
        }
    }

    let catalog_class_by_lower: HashMap<String, &crate::catalog::ClassCatalogEntry> = catalog
        .classes
        .classes
        .iter()
        .map(|c| (c.name.to_ascii_lowercase(), c))
        .collect();
    let mut outdated_owned_classes = Vec::new();
    for item in &snapshot.items {
        if item.slot != EquipmentSlot::Class {
            continue;
        }
        let Some(entry) = catalog_class_by_lower.get(&item.name.to_ascii_lowercase()) else {
            continue;
        };
        let cls_recipe_id = entry
            .mode_recipes
            .get(combat_mode.as_str())
            .unwrap_or(&entry.enhancement_recipe_id);
        let target_pattern = catalog
            .enhancements
            .recipes
            .get(cls_recipe_id)
            .map(|r| r.class_slot.standard.clone())
            .unwrap_or_else(|| "Lucky".to_string());
        let curr_level = item.enh_level.unwrap_or(0);
        let curr_pat = pattern_name(catalog, item.enh_pattern_id);
        let gap = reference_level.saturating_sub(curr_level);
        if gap > max_delta || !curr_pat.eq_ignore_ascii_case(&target_pattern) {
            let (shop_id, verified) =
                resolve_standard_shop(catalog, &target_pattern, reference_level);
            outdated_owned_classes.push(OutdatedClassEntry {
                name: item.name.clone(),
                item_id: item.item_id,
                location: item.location,
                current_level: curr_level,
                current_pattern: curr_pat,
                target_pattern,
                target_level: reference_level,
                level_gap: gap,
                shop_id,
                verified,
                estimated_gold: estimate_enhancement_gold(
                    reference_level,
                    EnhancementTier::Standard,
                ),
            });
        }
    }

    let actionable: Vec<&EnhancementStep> = steps
        .iter()
        .filter(|s| !s.protected_forge && (s.needs_level_upgrade || s.needs_pattern_change))
        .collect();
    let auto_enhance_ready =
        !actionable.is_empty() && actionable.iter().all(|s| s.verified && s.shop_id.is_some());

    EnhancementPlan {
        active_class,
        combat_mode,
        recipe_id,
        recipe_label: recipe.label.clone(),
        reference_level,
        level_estimated,
        awe_unlocked,
        unlocked_forge: merged_unlocked_forge,
        auto_enhance_ready,
        steps,
        locked_forge_upgrades,
        outdated_owned_classes,
    }
}
