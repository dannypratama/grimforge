//! Language-agnostic knowledge catalog loader and schema validation for `data/*.json`.

use crate::CoreError;
use crate::loadout::{PresetKey, RoleKey};
use crate::types::{CombatRole, EnhanceableSlot, Priority};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::sync::OnceLock;

const CLASSES_JSON: &str = include_str!("../../data/classes.json");
const ENHANCEMENTS_JSON: &str = include_str!("../../data/enhancements.json");
const IODA_PICKS_JSON: &str = include_str!("../../data/ioda-picks.json");
const MILESTONES_JSON: &str = include_str!("../../data/milestones.json");
const SECRETS_JSON: &str = include_str!("../../data/secrets.json");
const SHOPS_JSON: &str = include_str!("../../data/shops.json");

const MISSION_BBOA_ARANX_JSON: &str = include_str!("../../data/missions/bboa-aranx.json");
const MISSION_ICESTORMARENA_CP_JSON: &str =
    include_str!("../../data/missions/icestormarena-cp.json");
const MISSION_SHADOWBATTLEON_EXP_JSON: &str =
    include_str!("../../data/missions/shadowbattleon-exp.json");

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProvenanceSource {
    #[serde(rename = "live-dump")]
    LiveDump,
    #[serde(rename = "wiki")]
    Wiki,
    #[serde(rename = "upstream-gbot")]
    UpstreamGbot,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Provenance {
    pub verified: bool,
    pub source: ProvenanceSource,
    pub verified_at: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct YearsPlayedMilestone {
    pub years: u16,
    pub badge_name: String,
    pub rewards: Vec<String>,
    pub check_any_item: Vec<String>,
    pub highlight: String,
    pub priority: Priority,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MilestonesCatalog {
    pub schema_version: u32,
    pub provenance: Provenance,
    pub years_played: Vec<YearsPlayedMilestone>,
    pub upholder_badge_years: BTreeMap<String, u16>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StandardEnhancement {
    pub pattern_id: u16,
    pub shop_id: u32,
    pub verified: bool,
    pub unlock: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AweEnhancement {
    pub slot: EnhanceableSlot,
    pub shop_id: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wizard_shop_id: Option<u32>,
    pub verified: bool,
    pub unlock: String,
    pub summary: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ForgeEnhancement {
    pub slot: EnhanceableSlot,
    pub min_blacksmithing_rank: u8,
    pub verified: bool,
    pub unlock: String,
    pub summary: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EnhancementTiers {
    pub standard: BTreeMap<String, StandardEnhancement>,
    pub awe: BTreeMap<String, AweEnhancement>,
    pub forge: BTreeMap<String, ForgeEnhancement>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClassSlotRecipe {
    pub standard: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecipeSlot {
    pub standard: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub awe: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub forge: Option<Vec<String>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EnhancementRecipe {
    pub label: String,
    #[serde(rename = "ar")]
    pub class_slot: ClassSlotRecipe,
    #[serde(rename = "Weapon")]
    pub weapon_slot: RecipeSlot,
    #[serde(rename = "he")]
    pub helm_slot: RecipeSlot,
    #[serde(rename = "ba")]
    pub cape_slot: RecipeSlot,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EnhancementsCatalog {
    pub schema_version: u32,
    pub provenance: Provenance,
    pub patterns: BTreeMap<String, String>,
    /// Verified `ProcID` -> enhancement name mappings (empty until live-dump verified).
    #[serde(default)]
    pub proc_ids: BTreeMap<String, String>,
    /// Verified Forge `EnhPatternID` -> enhancement name mappings (empty until live-dump verified).
    #[serde(default)]
    pub forge_pattern_ids: BTreeMap<String, String>,
    pub tiers: EnhancementTiers,
    pub recipes: BTreeMap<String, EnhancementRecipe>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ClassTier {
    Mid,
    CoreSupport,
    Endgame,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SkillStep {
    pub index: String,
    pub text: String,
    #[serde(rename = "type", default, skip_serializing_if = "Option::is_none")]
    pub skill_type: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub s_type: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub safe_value: Option<i32>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClassCatalogEntry {
    pub name: String,
    pub tier: ClassTier,
    pub roles: Vec<CombatRole>,
    pub role_priority: BTreeMap<String, f64>,
    pub enhancement_recipe_id: String,
    pub prerequisites: Vec<String>,
    pub skill_rotation: Vec<SkillStep>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClassesCatalog {
    pub schema_version: u32,
    pub provenance: Provenance,
    pub classes: Vec<ClassCatalogEntry>,
    pub utility_pets: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShopEntry {
    pub id: u32,
    pub name: String,
    pub category: String,
    pub verified: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShopsCatalog {
    pub schema_version: u32,
    pub provenance: Provenance,
    pub shops: Vec<ShopEntry>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SecretPredicate {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_level: Option<u16>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_level: Option<u16>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_estimated_years: Option<u16>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub has_any_item: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub missing_any_item: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_owned_dmg_all: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SecretEntry {
    pub id: String,
    pub title: String,
    pub category: String,
    pub priority: Priority,
    pub advice: String,
    pub when: SecretPredicate,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SecretsCatalog {
    pub schema_version: u32,
    pub provenance: Provenance,
    pub secrets: Vec<SecretEntry>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IodaRecommendedPick {
    pub name: String,
    pub category: String,
    pub owned_item_check: Vec<String>,
    pub why: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IodaPicksCatalog {
    pub schema_version: u32,
    pub provenance: Provenance,
    pub anti_regret_rules: Vec<String>,
    pub recommended_picks: Vec<IodaRecommendedPick>,
}

fn default_cell() -> String {
    "Enter".to_string()
}

fn default_pad() -> String {
    "Spawn".to_string()
}

fn default_monster() -> String {
    "*".to_string()
}

const fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum MissionStep {
    EnsureMap {
        map: String,
        #[serde(default = "default_cell")]
        cell: String,
        #[serde(default = "default_pad")]
        pad: String,
    },
    EnsureCell {
        cell: String,
        #[serde(default = "default_pad")]
        pad: String,
    },
    Kill {
        #[serde(default = "default_monster")]
        monster: String,
    },
    #[serde(rename = "killFor")]
    KillFor {
        #[serde(default = "default_monster")]
        monster: String,
        #[serde(rename = "itemName")]
        item_name: String,
        quantity: String,
        #[serde(rename = "isTemp", default)]
        is_temp: bool,
    },
    AcceptQuest {
        #[serde(rename = "questId")]
        quest_id: u32,
    },
    CompleteQuest {
        #[serde(rename = "questId")]
        quest_id: u32,
        #[serde(rename = "itemId", default, skip_serializing_if = "Option::is_none")]
        item_id: Option<String>,
    },
    MapItem {
        #[serde(rename = "itemId")]
        item_id: u32,
    },
    Rest {
        #[serde(default = "default_true")]
        full: bool,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MissionSpec {
    pub schema_version: u32,
    pub id: String,
    pub name: String,
    pub description: String,
    pub provenance: Provenance,
    pub role: RoleKey,
    pub recommended_preset: PresetKey,
    pub map: String,
    #[serde(default = "default_cell")]
    pub cell: String,
    #[serde(default = "default_pad")]
    pub pad: String,
    #[serde(default)]
    pub quests: Vec<u32>,
    #[serde(default)]
    pub drops: Vec<String>,
    pub steps: Vec<MissionStep>,
}

/// Complete validated GrimForge knowledge catalog.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GameCatalog {
    pub milestones: MilestonesCatalog,
    pub enhancements: EnhancementsCatalog,
    pub classes: ClassesCatalog,
    pub shops: ShopsCatalog,
    pub secrets: SecretsCatalog,
    pub ioda_picks: IodaPicksCatalog,
    pub missions: Vec<MissionSpec>,
}

/// Compact counts of verified entries loaded into the embedded catalog.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CatalogSummary {
    pub classes: usize,
    pub recipes: usize,
    pub milestones: usize,
    pub shops: usize,
    pub secrets: usize,
    pub ioda_picks: usize,
    pub missions: usize,
}

impl GameCatalog {
    pub fn summary(&self) -> CatalogSummary {
        CatalogSummary {
            classes: self.classes.classes.len(),
            recipes: self.enhancements.recipes.len(),
            milestones: self.milestones.years_played.len(),
            shops: self.shops.shops.len(),
            secrets: self.secrets.secrets.len(),
            ioda_picks: self.ioda_picks.recommended_picks.len(),
            missions: self.missions.len(),
        }
    }
}

/// Raw JSON payloads passed to [`parse_game_catalog`].
pub struct RawCatalogJson<'a> {
    pub milestones: &'a str,
    pub enhancements: &'a str,
    pub classes: &'a str,
    pub shops: &'a str,
    pub secrets: &'a str,
    pub ioda_picks: &'a str,
    pub missions: &'a [(&'static str, &'a str)],
}

fn parse_json<T: for<'de> Deserialize<'de>>(name: &'static str, raw: &str) -> Result<T, CoreError> {
    serde_json::from_str(raw).map_err(|source| CoreError::CatalogParse { name, source })
}

fn check_schema_version(name: &'static str, version: u32) -> Result<(), CoreError> {
    if version == 1 {
        Ok(())
    } else {
        Err(CoreError::UnsupportedSchemaVersion { name, version })
    }
}

/// Parses and validates a complete bundle of JSON catalog payloads.
pub fn parse_game_catalog(raw: &RawCatalogJson<'_>) -> Result<GameCatalog, CoreError> {
    let milestones: MilestonesCatalog = parse_json("milestones.json", raw.milestones)?;
    check_schema_version("milestones.json", milestones.schema_version)?;

    let enhancements: EnhancementsCatalog = parse_json("enhancements.json", raw.enhancements)?;
    check_schema_version("enhancements.json", enhancements.schema_version)?;

    let classes: ClassesCatalog = parse_json("classes.json", raw.classes)?;
    check_schema_version("classes.json", classes.schema_version)?;

    let shops: ShopsCatalog = parse_json("shops.json", raw.shops)?;
    check_schema_version("shops.json", shops.schema_version)?;

    let secrets: SecretsCatalog = parse_json("secrets.json", raw.secrets)?;
    check_schema_version("secrets.json", secrets.schema_version)?;

    let ioda_picks: IodaPicksCatalog = parse_json("ioda-picks.json", raw.ioda_picks)?;
    check_schema_version("ioda-picks.json", ioda_picks.schema_version)?;

    let mut missions = Vec::with_capacity(raw.missions.len());
    for &(name, json) in raw.missions {
        let spec: MissionSpec = parse_json(name, json)?;
        check_schema_version(name, spec.schema_version)?;
        missions.push(spec);
    }

    validate_catalog_integrity(&enhancements, &classes, &shops)?;

    Ok(GameCatalog {
        milestones,
        enhancements,
        classes,
        shops,
        secrets,
        ioda_picks,
        missions,
    })
}

fn validate_catalog_integrity(
    enhancements: &EnhancementsCatalog,
    classes: &ClassesCatalog,
    shops: &ShopsCatalog,
) -> Result<(), CoreError> {
    if !enhancements.recipes.contains_key("physical_lucky") {
        return Err(CoreError::CatalogValidation(
            "enhancements.json must define the fallback 'physical_lucky' recipe".to_string(),
        ));
    }

    for class in &classes.classes {
        if !enhancements
            .recipes
            .contains_key(&class.enhancement_recipe_id)
        {
            return Err(CoreError::CatalogValidation(format!(
                "class '{}' references missing enhancement recipe '{}'",
                class.name, class.enhancement_recipe_id
            )));
        }
    }

    for (recipe_id, recipe) in &enhancements.recipes {
        if !enhancements
            .tiers
            .standard
            .contains_key(&recipe.class_slot.standard)
        {
            return Err(CoreError::CatalogValidation(format!(
                "recipe '{recipe_id}' class slot references unknown standard enhancement '{}'",
                recipe.class_slot.standard
            )));
        }
        for (slot_label, slot) in [
            ("Weapon", &recipe.weapon_slot),
            ("he", &recipe.helm_slot),
            ("ba", &recipe.cape_slot),
        ] {
            if !enhancements.tiers.standard.contains_key(&slot.standard) {
                return Err(CoreError::CatalogValidation(format!(
                    "recipe '{recipe_id}' {slot_label} references unknown standard enhancement '{}'",
                    slot.standard
                )));
            }
            if let Some(awe_name) = &slot.awe
                && !enhancements.tiers.awe.contains_key(awe_name)
            {
                return Err(CoreError::CatalogValidation(format!(
                    "recipe '{recipe_id}' {slot_label} references unknown awe enhancement '{awe_name}'"
                )));
            }
            if let Some(forge_names) = &slot.forge {
                for forge_name in forge_names {
                    if !enhancements.tiers.forge.contains_key(forge_name) {
                        return Err(CoreError::CatalogValidation(format!(
                            "recipe '{recipe_id}' {slot_label} references unknown forge enhancement '{forge_name}'"
                        )));
                    }
                }
            }
        }
    }

    let shop_verified: HashMap<u32, bool> =
        shops.shops.iter().map(|s| (s.id, s.verified)).collect();
    for (name, meta) in &enhancements.tiers.standard {
        let Some(&shop_ok) = shop_verified.get(&meta.shop_id) else {
            return Err(CoreError::CatalogValidation(format!(
                "standard enhancement '{name}' references unknown shopId {}",
                meta.shop_id
            )));
        };
        if meta.verified && !shop_ok {
            return Err(CoreError::CatalogValidation(format!(
                "standard enhancement '{name}' is verified=true but shopId {} is verified=false in shops.json",
                meta.shop_id
            )));
        }
    }
    for (name, meta) in &enhancements.tiers.awe {
        for sid in std::iter::once(meta.shop_id).chain(meta.wizard_shop_id) {
            let Some(&shop_ok) = shop_verified.get(&sid) else {
                return Err(CoreError::CatalogValidation(format!(
                    "awe enhancement '{name}' references unknown shopId {sid}"
                )));
            };
            if meta.verified && !shop_ok {
                return Err(CoreError::CatalogValidation(format!(
                    "awe enhancement '{name}' is verified=true but shopId {sid} is verified=false in shops.json"
                )));
            }
        }
    }

    Ok(())
}

/// Returns a process-wide cached reference to the embedded `data/*.json` catalog.
pub fn embedded_catalog() -> Result<&'static GameCatalog, &'static CoreError> {
    static CATALOG: OnceLock<Result<GameCatalog, CoreError>> = OnceLock::new();
    CATALOG.get_or_init(load_embedded_catalog).as_ref()
}

/// Loads all embedded `data/*.json` catalogs and `data/missions/*.json` mission specs.
pub fn load_embedded_catalog() -> Result<GameCatalog, CoreError> {
    const EMBEDDED_MISSIONS: &[(&str, &str)] = &[
        ("missions/bboa-aranx.json", MISSION_BBOA_ARANX_JSON),
        (
            "missions/icestormarena-cp.json",
            MISSION_ICESTORMARENA_CP_JSON,
        ),
        (
            "missions/shadowbattleon-exp.json",
            MISSION_SHADOWBATTLEON_EXP_JSON,
        ),
    ];

    parse_game_catalog(&RawCatalogJson {
        milestones: MILESTONES_JSON,
        enhancements: ENHANCEMENTS_JSON,
        classes: CLASSES_JSON,
        shops: SHOPS_JSON,
        secrets: SECRETS_JSON,
        ioda_picks: IODA_PICKS_JSON,
        missions: EMBEDDED_MISSIONS,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_catalogs_parse_cleanly() {
        let catalog = load_embedded_catalog().expect("all embedded data/*.json must parse");
        let summary = catalog.summary();

        assert!(summary.classes >= 15);
        assert!(summary.recipes >= 6);
        assert!(summary.milestones >= 7);
        assert!(summary.shops >= 14);
        assert!(summary.secrets >= 9);
        assert!(summary.ioda_picks >= 5);
        assert_eq!(summary.missions, 3);
    }

    #[test]
    fn every_class_references_an_existing_enhancement_recipe() {
        let catalog = load_embedded_catalog().expect("embedded catalog must parse");
        for class in &catalog.classes.classes {
            assert!(
                catalog
                    .enhancements
                    .recipes
                    .contains_key(&class.enhancement_recipe_id),
                "class '{}' references missing enhancement recipe '{}'",
                class.name,
                class.enhancement_recipe_id
            );
        }
    }

    #[test]
    fn rejects_unsupported_schema_version() {
        let bad_shops = SHOPS_JSON.replace("\"schemaVersion\": 1", "\"schemaVersion\": 99");
        let err = parse_game_catalog(&RawCatalogJson {
            milestones: MILESTONES_JSON,
            enhancements: ENHANCEMENTS_JSON,
            classes: CLASSES_JSON,
            shops: &bad_shops,
            secrets: SECRETS_JSON,
            ioda_picks: IODA_PICKS_JSON,
            missions: &[],
        })
        .expect_err("schemaVersion 99 must fail validation");

        assert!(matches!(
            err,
            CoreError::UnsupportedSchemaVersion {
                name: "shops.json",
                version: 99
            }
        ));
    }
}
