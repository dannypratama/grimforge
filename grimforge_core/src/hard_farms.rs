//! Hard-Farm & Merge Material Calculator (`OSS-03`), Collection Filter (`OSS-04`),
//! and Wiki Name Normalization (`OSS-05`).
//!
//! Pure Rust module: evaluates embedded hard-farm recipes against a live
//! [`NormalizedSnapshot`] (Inventory + Bank + Classes + House) using
//! [`crate::session::normalize_item_lookup_key`] without any UI or I/O.

use crate::CoreError;
use crate::catalog::Provenance;
use crate::session::normalize_item_lookup_key;
use crate::types::NormalizedSnapshot;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::OnceLock;

const HARD_FARMS_JSON: &str = include_str!("../../data/hard-farms.json");

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HardFarmCategory {
    EndgameClass,
    BoostWeapon,
    BoostArmor,
    UtilitySet,
    Forge,
}

impl HardFarmCategory {
    pub const ALL: [Self; 5] = [
        Self::EndgameClass,
        Self::BoostWeapon,
        Self::BoostArmor,
        Self::UtilitySet,
        Self::Forge,
    ];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::EndgameClass => "Endgame Class",
            Self::BoostWeapon => "+51% / Boost Weapon",
            Self::BoostArmor => "Boost Armor",
            Self::UtilitySet => "Utility / Set",
            Self::Forge => "Forge Unlock",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HardFarmMaterialSpec {
    pub name: String,
    pub needed: u32,
    pub map: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HardFarmTargetSpec {
    pub id: String,
    pub name: String,
    pub category: HardFarmCategory,
    pub summary: String,
    pub target_item: String,
    pub action_map: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mission_id: Option<String>,
    #[serde(default)]
    pub ac: bool,
    #[serde(default)]
    pub requires_member: bool,
    #[serde(default)]
    pub rare: bool,
    #[serde(default)]
    pub seasonal: bool,
    pub materials: Vec<HardFarmMaterialSpec>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HardFarmsCatalog {
    pub schema_version: u32,
    pub provenance: Provenance,
    pub targets: Vec<HardFarmTargetSpec>,
}

/// Collection filter for `OSS-04` (automatically aligns `non_legend` with `snapshot.is_member`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct HardFarmFilter {
    pub non_legend: bool,
    pub ac_only: bool,
    pub non_rare: bool,
    pub non_seasonal: bool,
    pub hide_completed: bool,
    pub category: Option<HardFarmCategory>,
    pub search: String,
}

impl HardFarmFilter {
    /// Builds default filter settings aligned with the live account's membership status.
    #[must_use]
    pub fn for_snapshot(snapshot: &NormalizedSnapshot) -> Self {
        Self {
            non_legend: !snapshot.is_member.unwrap_or(false),
            ac_only: false,
            non_rare: true,
            non_seasonal: false,
            hide_completed: false,
            category: None,
            search: String::new(),
        }
    }
}

/// Evaluated quantity status for a single reagent/prerequisite item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EvaluatedMaterial {
    pub name: String,
    pub needed: u32,
    pub owned_inv: u32,
    pub owned_bank: u32,
    pub owned_total: u32,
    pub missing: u32,
    pub map: String,
    pub note: Option<String>,
}

impl EvaluatedMaterial {
    #[must_use]
    pub const fn is_satisfied(&self) -> bool {
        self.missing == 0
    }
}

/// Evaluated hard-farm target with Inv + Bank material counts and completion metrics.
#[derive(Debug, Clone, PartialEq)]
pub struct EvaluatedHardFarm {
    pub id: String,
    pub name: String,
    pub category: HardFarmCategory,
    pub summary: String,
    pub target_item: String,
    pub action_map: String,
    pub mission_id: Option<String>,
    pub ac: bool,
    pub requires_member: bool,
    pub rare: bool,
    pub seasonal: bool,
    pub target_owned: bool,
    pub materials: Vec<EvaluatedMaterial>,
    pub satisfied_materials: usize,
    pub total_materials: usize,
    pub completion_pct: f32,
}

/// Parses and validates a `hard-farms.json` payload.
pub fn parse_hard_farms_catalog(raw: &str) -> Result<HardFarmsCatalog, CoreError> {
    let catalog: HardFarmsCatalog =
        serde_json::from_str(raw).map_err(|source| CoreError::CatalogParse {
            name: "hard-farms.json",
            source,
        })?;
    if catalog.schema_version != 1 {
        return Err(CoreError::UnsupportedSchemaVersion {
            name: "hard-farms.json",
            version: catalog.schema_version,
        });
    }
    if catalog.targets.is_empty() {
        return Err(CoreError::CatalogValidation(
            "hard-farms.json must contain at least one target".to_string(),
        ));
    }
    for target in &catalog.targets {
        if target.id.trim().is_empty() || target.name.trim().is_empty() {
            return Err(CoreError::CatalogValidation(
                "hard-farms.json contains a target with empty id or name".to_string(),
            ));
        }
        if target.materials.is_empty() {
            return Err(CoreError::CatalogValidation(format!(
                "hard-farms.json target '{}' has no materials",
                target.id
            )));
        }
        for mat in &target.materials {
            if mat.name.trim().is_empty() || mat.needed == 0 {
                return Err(CoreError::CatalogValidation(format!(
                    "hard-farms.json target '{}' has invalid material '{}'",
                    target.id, mat.name
                )));
            }
        }
    }
    Ok(catalog)
}

/// Loads and validates the embedded `data/hard-farms.json` catalog.
pub fn load_embedded_hard_farms() -> Result<HardFarmsCatalog, CoreError> {
    parse_hard_farms_catalog(HARD_FARMS_JSON)
}

/// Returns a process-wide cached reference to the embedded hard-farms catalog.
pub fn embedded_hard_farms() -> Result<&'static HardFarmsCatalog, CoreError> {
    static CACHE: OnceLock<Result<HardFarmsCatalog, String>> = OnceLock::new();
    match CACHE.get_or_init(|| load_embedded_hard_farms().map_err(|e| e.to_string())) {
        Ok(cat) => Ok(cat),
        Err(msg) => Err(CoreError::CatalogValidation(msg.clone())),
    }
}

/// Alias for [`normalize_item_lookup_key`] (`OSS-05` Wiki `getBaseName` normalization).
#[must_use]
pub fn normalize_wiki_item_name(raw: &str) -> String {
    normalize_item_lookup_key(raw)
}

/// Evaluates all hard-farm targets in `catalog` against a live account snapshot.
///
/// Sums quantities across `Inventory`, `Bank`, and `House` items in `snapshot.items`
/// using Wiki-suffix-normalized matching (`OSS-05`).
#[must_use]
pub fn evaluate_hard_farms(
    catalog: &HardFarmsCatalog,
    snapshot: &NormalizedSnapshot,
    filter: &HardFarmFilter,
) -> Vec<EvaluatedHardFarm> {
    use crate::types::ItemLocation;

    // Build normalized lookup maps once: key -> inv_qty / bank_qty.
    let mut inv_counts: HashMap<String, u32> = HashMap::new();
    let mut bank_counts: HashMap<String, u32> = HashMap::new();

    for item in &snapshot.items {
        let key = normalize_item_lookup_key(&item.name);
        if key.is_empty() {
            continue;
        }
        let qty = u32::try_from(item.quantity.max(1)).unwrap_or(u32::MAX);
        match item.location {
            ItemLocation::Bank => {
                let entry = bank_counts.entry(key).or_insert(0);
                *entry = entry.saturating_add(qty);
            }
            ItemLocation::Inventory | ItemLocation::House => {
                let entry = inv_counts.entry(key).or_insert(0);
                *entry = entry.saturating_add(qty);
            }
        }
    }

    let query = filter.search.trim().to_ascii_lowercase();
    let mut out = Vec::new();

    for target in &catalog.targets {
        if filter.non_legend && target.requires_member {
            continue;
        }
        if filter.ac_only && !target.ac {
            continue;
        }
        if filter.non_rare && target.rare {
            continue;
        }
        if filter.non_seasonal && target.seasonal {
            continue;
        }
        if let Some(cat) = filter.category
            && target.category != cat
        {
            continue;
        }

        let target_key = normalize_item_lookup_key(&target.target_item);
        let owned_by_item = inv_counts.get(&target_key).copied().unwrap_or(0) > 0
            || bank_counts.get(&target_key).copied().unwrap_or(0) > 0;
        let owned_by_badge = snapshot
            .char_page_badges
            .iter()
            .any(|b| normalize_item_lookup_key(b) == target_key);
        let target_owned = owned_by_item || owned_by_badge;

        if filter.hide_completed && target_owned {
            continue;
        }

        if !query.is_empty() {
            let matches_header = crate::acronyms::matches_with_acronyms(&query, &target.name)
                || crate::acronyms::matches_with_acronyms(&query, &target.summary)
                || crate::acronyms::matches_with_acronyms(&query, &target.action_map)
                || crate::acronyms::matches_with_acronyms(&query, &target.target_item);
            let matches_material = target
                .materials
                .iter()
                .any(|m| crate::acronyms::matches_with_acronyms(&query, &m.name));
            if !matches_header && !matches_material {
                continue;
            }
        }

        let mut materials = Vec::with_capacity(target.materials.len());
        let mut satisfied_materials = 0usize;
        let mut ratio_sum = 0.0_f32;

        for mat in &target.materials {
            let mat_key = normalize_item_lookup_key(&mat.name);
            let owned_inv = inv_counts.get(&mat_key).copied().unwrap_or(0);
            let owned_bank = bank_counts.get(&mat_key).copied().unwrap_or(0);
            let owned_total = owned_inv.saturating_add(owned_bank);
            let missing = mat.needed.saturating_sub(owned_total);
            if missing == 0 {
                satisfied_materials += 1;
            }
            let ratio = if mat.needed == 0 {
                1.0
            } else {
                (owned_total.min(mat.needed) as f32) / (mat.needed as f32)
            };
            ratio_sum += ratio;

            materials.push(EvaluatedMaterial {
                name: mat.name.clone(),
                needed: mat.needed,
                owned_inv,
                owned_bank,
                owned_total,
                missing,
                map: mat.map.clone(),
                note: mat.note.clone(),
            });
        }

        let total_materials = materials.len();
        let completion_pct = if target_owned {
            100.0
        } else if total_materials == 0 {
            0.0
        } else {
            ((ratio_sum / (total_materials as f32)) * 100.0).clamp(0.0, 100.0)
        };

        out.push(EvaluatedHardFarm {
            id: target.id.clone(),
            name: target.name.clone(),
            category: target.category,
            summary: target.summary.clone(),
            target_item: target.target_item.clone(),
            action_map: target.action_map.clone(),
            mission_id: target.mission_id.clone(),
            ac: target.ac,
            requires_member: target.requires_member,
            rare: target.rare,
            seasonal: target.seasonal,
            target_owned,
            materials,
            satisfied_materials,
            total_materials,
            completion_pct,
        });
    }

    // Sort: incomplete high-progress farms first, completed targets last.
    out.sort_by(|a, b| {
        a.target_owned.cmp(&b.target_owned).then_with(|| {
            b.completion_pct
                .partial_cmp(&a.completion_pct)
                .unwrap_or(std::cmp::Ordering::Equal)
        })
    });

    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{BoostMap, EquipmentSlot, ItemLocation, NormalizedItem};

    fn make_item(name: &str, qty: i64, loc: ItemLocation) -> NormalizedItem {
        NormalizedItem {
            item_id: 1,
            char_item_id: None,
            name: name.to_string(),
            slot: EquipmentSlot::Misc,
            item_type: "Item".to_string(),
            location: loc,
            is_ac: false,
            is_member_only: false,
            is_equipped: false,
            quantity: qty,
            max_stack: 9999,
            class_points: None,
            class_rank: None,
            enhanceable: false,
            enh_id: None,
            enh_level: None,
            enh_pattern_id: None,
            proc_id: None,
            boosts: BoostMap::default(),
            raw_meta: None,
        }
    }

    fn base_snapshot(is_member: bool) -> NormalizedSnapshot {
        NormalizedSnapshot {
            schema_version: 1,
            captured_at: "2026-12-26T00:00:00Z".to_string(),
            username: "Tester".to_string(),
            level: Some(100),
            gold: Some(5_000_000),
            acs: Some(2000),
            is_member: Some(is_member),
            created_at: None,
            char_page_badges: Vec::new(),
            char_page_badge_details: Vec::new(),
            missing_sources: Vec::new(),
            items: Vec::new(),
            factions: Vec::new(),
        }
    }

    #[test]
    fn embedded_hard_farms_catalog_has_32_valid_targets_including_utility_set() {
        let cat = load_embedded_hard_farms().expect("embedded hard-farms.json parses cleanly");
        assert_eq!(cat.targets.len(), 32);
        assert!(cat.targets.iter().any(|t| t.id == "nsod"));
        assert!(cat.targets.iter().any(|t| t.id == "rgow"));
        assert!(
            cat.targets
                .iter()
                .any(|t| t.id == "sdka" && t.requires_member)
        );
        assert!(
            cat.targets
                .iter()
                .any(|t| t.id == "ennh" && t.category == HardFarmCategory::UtilitySet)
        );
    }

    #[test]
    fn sums_inventory_and_bank_with_wiki_suffix_normalization() {
        let cat = load_embedded_hard_farms().expect("catalog");
        let mut snap = base_snapshot(false);
        snap.items
            .push(make_item("Void Aura (0 AC)", 2500, ItemLocation::Inventory));
        snap.items
            .push(make_item("Void Aura (Merge)", 5000, ItemLocation::Bank));
        snap.items
            .push(make_item("Barium of Doom", 2, ItemLocation::Bank));

        let filter = HardFarmFilter {
            search: "nsod".to_string(),
            ..HardFarmFilter::for_snapshot(&snap)
        };
        let evaluated = evaluate_hard_farms(&cat, &snap, &filter);
        assert!(
            !evaluated.is_empty() && evaluated.iter().any(|t| t.id == "nsod"),
            "expected 'nsod' acronym search to match NSoD and its variants"
        );
        let nsod = evaluated
            .iter()
            .find(|t| t.id == "nsod")
            .expect("NSoD entry");
        assert!(!nsod.target_owned);

        let va = nsod
            .materials
            .iter()
            .find(|m| m.name == "Void Aura")
            .expect("Void Aura");
        assert_eq!(va.owned_inv, 2500);
        assert_eq!(va.owned_bank, 5000);
        assert_eq!(va.owned_total, 7500);
        assert_eq!(va.missing, 0);
        assert!(va.is_satisfied());

        let barium = nsod
            .materials
            .iter()
            .find(|m| m.name == "Barium of Doom")
            .expect("Barium");
        assert_eq!(barium.owned_bank, 2);
        assert_eq!(barium.missing, 2);
    }

    #[test]
    fn collection_filter_auto_hides_member_only_targets_for_free_accounts() {
        let cat = load_embedded_hard_farms().expect("catalog");
        let free_snap = base_snapshot(false);
        let free_filter = HardFarmFilter::for_snapshot(&free_snap);
        assert!(free_filter.non_legend);
        let free_list = evaluate_hard_farms(&cat, &free_snap, &free_filter);
        assert!(!free_list.iter().any(|t| t.id == "sdka"));

        let mem_snap = base_snapshot(true);
        let mem_filter = HardFarmFilter::for_snapshot(&mem_snap);
        assert!(!mem_filter.non_legend);
        let mem_list = evaluate_hard_farms(&cat, &mem_snap, &mem_filter);
        assert!(mem_list.iter().any(|t| t.id == "sdka"));
    }
}
