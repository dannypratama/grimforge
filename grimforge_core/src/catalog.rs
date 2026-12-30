//! Language-agnostic knowledge catalog loader and schema validation for `data/*.json`.

use crate::CoreError;
use crate::loadout::{PresetKey, RoleKey};
use crate::types::{CombatRole, EnhanceableSlot, Priority};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::OnceLock;

const CLASSES_JSON: &str = include_str!("../../data/classes.json");
const ENHANCEMENTS_JSON: &str = include_str!("../../data/enhancements.json");
const IODA_PICKS_JSON: &str = include_str!("../../data/ioda-picks.json");
const MILESTONES_JSON: &str = include_str!("../../data/milestones.json");
const SECRETS_JSON: &str = include_str!("../../data/secrets.json");
const SHOPS_JSON: &str = include_str!("../../data/shops.json");
const BOOST_LADDER_JSON: &str = include_str!("../../data/boost-ladder.json");
const FACTIONS_JSON: &str = include_str!("../../data/factions.json");
const DAILIES_WEEKLIES_JSON: &str = include_str!("../../data/dailies-weeklies.json");
const ULTRAS_JSON: &str = include_str!("../../data/ultras.json");
const DROP_RATES_JSON: &str = include_str!("../../data/drop-rates.json");
const PREREQUISITES_JSON: &str = include_str!("../../data/prerequisites.json");

const MISSION_ARCHPALADIN_PREP_JSON: &str =
    include_str!("../../data/missions/archpaladin-prep.json");
const MISSION_BBOA_ARANX_JSON: &str = include_str!("../../data/missions/bboa-aranx.json");
const MISSION_BLADE_OF_AWE_JSON: &str = include_str!("../../data/missions/blade-of-awe.json");
const MISSION_BLOD_SPIRIT_ORBS_JSON: &str =
    include_str!("../../data/missions/blod-spirit-orbs.json");
const MISSION_FIREWAR_XP_GOLD_JSON: &str = include_str!("../../data/missions/firewar-xp-gold.json");
const MISSION_ICESTORMARENA_CP_JSON: &str =
    include_str!("../../data/missions/icestormarena-cp.json");
const MISSION_REP_ARCANGROVE_JSON: &str = include_str!("../../data/missions/rep-arcangrove.json");
const MISSION_REP_BLACKSMITHING_JSON: &str =
    include_str!("../../data/missions/rep-blacksmithing.json");
const MISSION_REP_BRIGHTOAK_JSON: &str = include_str!("../../data/missions/rep-brightoak.json");
const MISSION_REP_CHAOS_JSON: &str = include_str!("../../data/missions/rep-chaos.json");
const MISSION_REP_DOOMWOOD_JSON: &str = include_str!("../../data/missions/rep-doomwood.json");
const MISSION_REP_EVIL_JSON: &str = include_str!("../../data/missions/rep-evil.json");
const MISSION_REP_GOOD_JSON: &str = include_str!("../../data/missions/rep-good.json");
const MISSION_REP_MYTHSONG_JSON: &str = include_str!("../../data/missions/rep-mythsong.json");
const MISSION_REP_RAVENLOSS_JSON: &str = include_str!("../../data/missions/rep-ravenloss.json");
const MISSION_SEVENCIRCLESWAR_GOLD_JSON: &str =
    include_str!("../../data/missions/sevencircleswar-gold.json");
const MISSION_SHADOWBATTLEON_EXP_JSON: &str =
    include_str!("../../data/missions/shadowbattleon-exp.json");
const MISSION_STONECRUSHER_PREP_JSON: &str =
    include_str!("../../data/missions/stonecrusher-prep.json");
const MISSION_TIMEINN_EXALTED_JSON: &str =
    include_str!("../../data/missions/timeinn-exalted-apotheosis.json");
const MISSION_VOID_AURA_DAILY_JSON: &str = include_str!("../../data/missions/void-aura-daily.json");
const MISSION_LEGION_DARK_TOKEN_JSON: &str =
    include_str!("../../data/missions/legion-dark-token.json");
const MISSION_MALGOR_PRISMATIC_SEAMS_JSON: &str =
    include_str!("../../data/missions/malgor-prismatic-seams.json");
const MISSION_DARKON_ASTRAVIAN_MEDAL_JSON: &str =
    include_str!("../../data/missions/darkon-astravian-medal.json");
const MISSION_DARKON_ANCIENT_REMNANT_JSON: &str =
    include_str!("../../data/missions/darkon-ancient-remnant.json");
const MISSION_MALGOR_ACQUIESCENCE_JSON: &str =
    include_str!("../../data/missions/malgor-acquiescence.json");
const MISSION_LAE_VINDICATOR_CREST_JSON: &str =
    include_str!("../../data/missions/lae-vindicator-crest.json");

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProvenanceSource {
    #[serde(rename = "live-dump")]
    LiveDump,
    #[serde(rename = "wiki")]
    Wiki,
    #[serde(rename = "upstream-gbot")]
    UpstreamGbot,
    #[serde(rename = "aqw-hub")]
    AqwHub,
    #[serde(rename = "aqwg")]
    Aqwg,
    #[serde(rename = "lorepedia")]
    Lorepedia,
    #[serde(rename = "aqwikitools-mit")]
    AqwikitoolsMit,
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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub map: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shop_id: Option<u32>,
    #[serde(default)]
    pub shop_verified: bool,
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
    Early,
    Mid,
    CoreSupport,
    Endgame,
    Chrono,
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

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClassConsumablesSpec {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub elixir: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tonic: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub potion: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClassCatalogEntry {
    pub name: String,
    pub tier: ClassTier,
    pub roles: Vec<CombatRole>,
    pub role_priority: BTreeMap<String, f64>,
    pub enhancement_recipe_id: String,
    #[serde(default)]
    pub mode_recipes: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub consumables: Option<ClassConsumablesSpec>,
    pub prerequisites: Vec<String>,
    pub skill_rotation: Vec<SkillStep>,
    #[serde(default)]
    pub mode_rotations: BTreeMap<String, Vec<SkillStep>>,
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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub requires_member: Option<bool>,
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

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DmgAllLadderEntry {
    pub id: String,
    pub item_name: String,
    pub boost_percent: u16,
    pub slot: String,
    pub min_level: u16,
    pub map: String,
    pub route: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mission_id: Option<String>,
    #[serde(default)]
    pub check_any_item: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RacialLadderEntry {
    pub id: String,
    pub item_name: String,
    pub race: String,
    pub boost_percent: u16,
    pub slot: String,
    pub min_level: u16,
    pub map: String,
    pub route: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mission_id: Option<String>,
    #[serde(default)]
    pub check_any_item: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BoostLadderCatalog {
    pub schema_version: u32,
    pub provenance: Provenance,
    pub dmg_all_ladder: Vec<DmgAllLadderEntry>,
    pub racial_ladder: Vec<RacialLadderEntry>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FactionCatalogEntry {
    pub name: String,
    pub priority: Priority,
    pub unlocks: Vec<String>,
    pub best_map: String,
    pub best_method: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mission_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FactionsCatalog {
    pub schema_version: u32,
    pub provenance: Provenance,
    pub factions: Vec<FactionCatalogEntry>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskCadence {
    Daily,
    Weekly,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DailyWeeklyTask {
    pub id: String,
    pub name: String,
    pub cadence: TaskCadence,
    pub priority: Priority,
    pub map: String,
    pub summary: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mission_id: Option<String>,
    #[serde(default)]
    pub completed_if_any_item: Vec<String>,
    #[serde(default)]
    pub requires_member: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_stack_item: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_stack_qty: Option<i64>,
    #[serde(default)]
    pub automatable: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DailiesWeekliesCatalog {
    pub schema_version: u32,
    pub provenance: Provenance,
    pub tasks: Vec<DailyWeeklyTask>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UltraBossSlot {
    pub role: String,
    pub class_name: String,
    pub taunt: bool,
    #[serde(default)]
    pub required_enhancements: Vec<String>,
    pub notes: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ConsumableKind {
    Scroll,
    Potion,
    Elixir,
    Tonic,
}

impl ConsumableKind {
    /// Minimum safe Inventory stack before flagging `LowStock` (`< 10` Scroll/Potion, `< 3` Elixir/Tonic).
    #[must_use]
    pub const fn low_stock_threshold(self) -> i64 {
        match self {
            Self::Scroll | Self::Potion => 10,
            Self::Elixir | Self::Tonic => 3,
        }
    }

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Scroll => "Scroll",
            Self::Potion => "Potion",
            Self::Elixir => "Elixir",
            Self::Tonic => "Tonic",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UltraConsumableSpec {
    pub name: String,
    pub kind: ConsumableKind,
    #[serde(default)]
    pub required_for_taunt: bool,
    pub note: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TauntCueKind {
    Taunt,
    Truth,
    Listen,
    Zone,
    Decay,
    Warning,
    Heal,
    Nuke,
}

impl TauntCueKind {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Taunt => "TAUNT",
            Self::Truth => "TRUTH",
            Self::Listen => "LISTEN",
            Self::Zone => "ZONE",
            Self::Decay => "DECAY",
            Self::Warning => "WARN",
            Self::Heal => "HEAL",
            Self::Nuke => "NUKE",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UltraTauntRow {
    pub cue: TauntCueKind,
    pub cells: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UltraTauntChart {
    pub name: String,
    pub notes: String,
    pub columns: Vec<String>,
    pub rows: Vec<UltraTauntRow>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UltraCompVariant {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub summary: String,
    pub slots: Vec<UltraBossSlot>,
    #[serde(default)]
    pub consumables: Vec<UltraConsumableSpec>,
    #[serde(default)]
    pub taunt_charts: Vec<UltraTauntChart>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UltraBossEntry {
    pub id: String,
    pub name: String,
    pub map: String,
    pub cadence: TaskCadence,
    pub recommended_level: u16,
    pub slots: Vec<UltraBossSlot>,
    pub key_mechanics: String,
    #[serde(default)]
    pub consumables: Vec<UltraConsumableSpec>,
    #[serde(default)]
    pub taunt_charts: Vec<UltraTauntChart>,
    #[serde(default)]
    pub variants: Vec<UltraCompVariant>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UltrasCatalog {
    pub schema_version: u32,
    pub provenance: Provenance,
    pub ultras: Vec<UltraBossEntry>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MissionFactionTarget {
    pub name: String,
    pub target_rank: u8,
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
    Unbank {
        #[serde(rename = "itemName")]
        item_name: String,
    },
    #[serde(rename = "buyItem")]
    BuyItem {
        #[serde(rename = "shopId")]
        shop_id: u32,
        #[serde(rename = "itemName")]
        item_name: String,
        #[serde(default = "default_buy_qty")]
        quantity: u32,
    },
    #[serde(rename = "stopWhenOwned")]
    StopWhenOwned {
        #[serde(rename = "itemName")]
        item_name: String,
        #[serde(default = "default_qty_one_str")]
        quantity: String,
    },
    Label {
        name: String,
    },
    #[serde(rename = "gotoLabel")]
    GotoLabel {
        label: String,
    },
}

const fn default_buy_qty() -> u32 {
    1
}

fn default_qty_one_str() -> String {
    "1".to_string()
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize,
)]
#[serde(rename_all = "lowercase")]
pub enum MissionCategory {
    Dailies,
    Classes,
    #[default]
    Endgame,
    Reputation,
    Boosts,
    Storylines,
    Seasonal,
}

impl MissionCategory {
    pub const ALL: [Self; 7] = [
        Self::Dailies,
        Self::Classes,
        Self::Endgame,
        Self::Reputation,
        Self::Boosts,
        Self::Storylines,
        Self::Seasonal,
    ];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Dailies => "Dailies",
            Self::Classes => "Classes",
            Self::Endgame => "Endgame",
            Self::Reputation => "Rep",
            Self::Boosts => "Boosts",
            Self::Storylines => "Story",
            Self::Seasonal => "Seasonal",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MissionSpec {
    #[serde(default = "default_mission_schema_version")]
    pub schema_version: u32,
    #[serde(default = "default_mission_id")]
    pub id: String,
    #[serde(default = "default_mission_name")]
    pub name: String,
    #[serde(default)]
    pub category: MissionCategory,
    #[serde(default)]
    pub description: String,
    #[serde(default = "default_mission_provenance")]
    pub provenance: Provenance,
    #[serde(default = "default_mission_role")]
    pub role: RoleKey,
    #[serde(default = "default_mission_preset")]
    pub recommended_preset: PresetKey,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_level: Option<u16>,
    #[serde(default)]
    pub target_items: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_faction: Option<MissionFactionTarget>,
    pub map: String,
    #[serde(default = "default_cell")]
    pub cell: String,
    #[serde(default = "default_pad")]
    pub pad: String,
    #[serde(default)]
    pub quests: Vec<u32>,
    #[serde(default)]
    pub drops: Vec<String>,
    #[serde(default)]
    pub unbank_items: Vec<String>,
    #[serde(default)]
    pub stop_when_target_owned: bool,
    #[serde(default)]
    pub exit_combat_before_quest: bool,
    pub steps: Vec<MissionStep>,
}

const fn default_mission_schema_version() -> u32 {
    2
}

fn default_mission_id() -> String {
    "custom-ai-mission".to_string()
}

fn default_mission_name() -> String {
    "Custom Multi-Stage Mission".to_string()
}

fn default_mission_provenance() -> Provenance {
    Provenance {
        verified: false,
        source: ProvenanceSource::Wiki,
        verified_at: "2026-12-31".to_string(),
        notes: Some("Generated via GrimForge Mission Builder v2".to_string()),
    }
}

const fn default_mission_role() -> RoleKey {
    RoleKey::Farm
}

const fn default_mission_preset() -> PresetKey {
    PresetKey::All
}

/// Single verified drop-rate entry from `data/drop-rates.json` (`OSS-02`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DropRateEntry {
    pub tier: String,
    pub rate: String,
    pub note: String,
}

/// Curated verified drop-rate catalog (`data/drop-rates.json`, MIT attributed).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DropRatesCatalog {
    pub schema_version: u32,
    pub provenance: Provenance,
    pub items: BTreeMap<String, DropRateEntry>,
}

/// Top-level endgame dependency category (`OSS-25`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PrerequisiteCategory {
    Forge,
    Classes,
    BoostGear,
    Ultras,
}

impl PrerequisiteCategory {
    pub const ALL: [Self; 4] = [Self::Forge, Self::Classes, Self::BoostGear, Self::Ultras];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Forge => "Forge",
            Self::Classes => "Classes",
            Self::BoostGear => "Boost Gear",
            Self::Ultras => "Ultras",
        }
    }
}

/// Recursive Tri-State prerequisite condition node (`OSS-25`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum PrerequisiteCondition {
    MinLevel {
        level: u16,
    },
    RequiresLegion,
    ClassOwned {
        name: String,
    },
    ItemOwned {
        name: String,
    },
    ForgeUnlocked {
        name: String,
    },
    FactionRank {
        name: String,
        rank: u8,
    },
    Story {
        id: String,
        label: String,
        map: String,
    },
    TargetRef {
        #[serde(rename = "targetId")]
        target_id: String,
    },
    AllOf {
        label: String,
        children: Vec<PrerequisiteCondition>,
    },
    AnyOf {
        label: String,
        children: Vec<PrerequisiteCondition>,
    },
}

/// Root endgame target in `data/prerequisites.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PrerequisiteTarget {
    pub id: String,
    pub name: String,
    pub category: PrerequisiteCategory,
    pub summary: String,
    pub action_map: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mission_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub completion_check: Option<PrerequisiteCondition>,
    pub requirements: Vec<PrerequisiteCondition>,
}

/// Endgame prerequisite dependency tree catalog (`data/prerequisites.json`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PrerequisitesCatalog {
    pub schema_version: u32,
    pub provenance: Provenance,
    pub targets: Vec<PrerequisiteTarget>,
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
    pub boost_ladder: BoostLadderCatalog,
    pub factions: FactionsCatalog,
    pub dailies_weeklies: DailiesWeekliesCatalog,
    pub ultras: UltrasCatalog,
    pub drop_rates: DropRatesCatalog,
    pub prerequisites: PrerequisitesCatalog,
    pub missions: Vec<MissionSpec>,
}

/// Compact counts of entries loaded into the embedded catalog.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CatalogSummary {
    pub classes: usize,
    pub recipes: usize,
    pub milestones: usize,
    pub shops: usize,
    pub secrets: usize,
    pub ioda_picks: usize,
    pub boost_ladder: usize,
    pub factions: usize,
    pub dailies_weeklies: usize,
    pub ultras: usize,
    pub drop_rates: usize,
    pub prerequisites: usize,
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
            boost_ladder: self.boost_ladder.dmg_all_ladder.len()
                + self.boost_ladder.racial_ladder.len(),
            factions: self.factions.factions.len(),
            dailies_weeklies: self.dailies_weeklies.tasks.len(),
            ultras: self.ultras.ultras.len(),
            drop_rates: self.drop_rates.items.len(),
            prerequisites: self.prerequisites.targets.len(),
            missions: self.missions.len(),
        }
    }

    /// Case-insensitive + Wiki-suffix-normalized lookup for verified drop rates (`OSS-02`).
    #[must_use]
    pub fn lookup_drop_rate(&self, item_name: &str) -> Option<&DropRateEntry> {
        if let Some(exact) = self.drop_rates.items.get(item_name) {
            return Some(exact);
        }
        let target = crate::session::normalize_item_lookup_key(item_name);
        if target.is_empty() {
            return None;
        }
        self.drop_rates
            .items
            .iter()
            .find(|(k, _)| crate::session::normalize_item_lookup_key(k) == target)
            .map(|(_, v)| v)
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
    pub boost_ladder: &'a str,
    pub factions: &'a str,
    pub dailies_weeklies: &'a str,
    pub ultras: &'a str,
    pub drop_rates: &'a str,
    pub prerequisites: &'a str,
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

    let boost_ladder: BoostLadderCatalog = parse_json("boost-ladder.json", raw.boost_ladder)?;
    check_schema_version("boost-ladder.json", boost_ladder.schema_version)?;

    let factions: FactionsCatalog = parse_json("factions.json", raw.factions)?;
    check_schema_version("factions.json", factions.schema_version)?;

    let dailies_weeklies: DailiesWeekliesCatalog =
        parse_json("dailies-weeklies.json", raw.dailies_weeklies)?;
    check_schema_version("dailies-weeklies.json", dailies_weeklies.schema_version)?;

    let ultras: UltrasCatalog = parse_json("ultras.json", raw.ultras)?;
    check_schema_version("ultras.json", ultras.schema_version)?;

    let drop_rates: DropRatesCatalog = parse_json("drop-rates.json", raw.drop_rates)?;
    check_schema_version("drop-rates.json", drop_rates.schema_version)?;

    let prerequisites: PrerequisitesCatalog = parse_json("prerequisites.json", raw.prerequisites)?;
    check_schema_version("prerequisites.json", prerequisites.schema_version)?;

    let mut missions = Vec::with_capacity(raw.missions.len());
    for &(name, json) in raw.missions {
        let spec: MissionSpec = parse_json(name, json)?;
        check_schema_version(name, spec.schema_version)?;
        missions.push(spec);
    }

    validate_catalog_integrity(
        &enhancements,
        &classes,
        &shops,
        &boost_ladder,
        &factions,
        &dailies_weeklies,
        &ultras,
        &prerequisites,
        &missions,
    )?;

    Ok(GameCatalog {
        milestones,
        enhancements,
        classes,
        shops,
        secrets,
        ioda_picks,
        boost_ladder,
        factions,
        dailies_weeklies,
        ultras,
        drop_rates,
        prerequisites,
        missions,
    })
}

#[allow(clippy::too_many_arguments)]
fn validate_catalog_integrity(
    enhancements: &EnhancementsCatalog,
    classes: &ClassesCatalog,
    shops: &ShopsCatalog,
    boost_ladder: &BoostLadderCatalog,
    factions: &FactionsCatalog,
    dailies_weeklies: &DailiesWeekliesCatalog,
    ultras: &UltrasCatalog,
    prerequisites: &PrerequisitesCatalog,
    missions: &[MissionSpec],
) -> Result<(), CoreError> {
    if !enhancements.recipes.contains_key("physical_lucky") {
        return Err(CoreError::CatalogValidation(
            "enhancements.json must define the fallback 'physical_lucky' recipe".to_string(),
        ));
    }

    let mut seen_classes = HashSet::new();
    for class in &classes.classes {
        let key = class.name.to_ascii_lowercase();
        if !seen_classes.insert(key) {
            return Err(CoreError::CatalogValidation(format!(
                "duplicate class entry '{}' in classes.json",
                class.name
            )));
        }
        if !enhancements
            .recipes
            .contains_key(&class.enhancement_recipe_id)
        {
            return Err(CoreError::CatalogValidation(format!(
                "class '{}' references missing enhancement recipe '{}'",
                class.name, class.enhancement_recipe_id
            )));
        }
        for (mode, recipe_id) in &class.mode_recipes {
            if !matches!(mode.as_str(), "farm" | "solo" | "ultra") {
                return Err(CoreError::CatalogValidation(format!(
                    "class '{}' has invalid modeRecipes key '{mode}' (expected farm|solo|ultra)",
                    class.name
                )));
            }
            if !enhancements.recipes.contains_key(recipe_id) {
                return Err(CoreError::CatalogValidation(format!(
                    "class '{}' mode '{mode}' references missing enhancement recipe '{recipe_id}'",
                    class.name
                )));
            }
        }
        for mode in class.mode_rotations.keys() {
            if !matches!(mode.as_str(), "farm" | "solo" | "ultra") {
                return Err(CoreError::CatalogValidation(format!(
                    "class '{}' has invalid modeRotations key '{mode}' (expected farm|solo|ultra)",
                    class.name
                )));
            }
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

    // Protocol-ID guardrail: verified:true ShopIDs require live-dump provenance.
    if shops.provenance.source != ProvenanceSource::LiveDump
        && shops.shops.iter().any(|s| s.verified)
    {
        return Err(CoreError::CatalogValidation(
            "shops.json marks shops verified=true without live-dump provenance".to_string(),
        ));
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

    let mut mission_ids = HashSet::new();
    for mission in missions {
        if !mission_ids.insert(mission.id.as_str()) {
            return Err(CoreError::CatalogValidation(format!(
                "duplicate mission id '{}' across data/missions/*.json",
                mission.id
            )));
        }
    }

    let faction_names: HashSet<String> = factions
        .factions
        .iter()
        .map(|f| f.name.to_ascii_lowercase())
        .collect();
    for mission in missions {
        if let Some(target) = &mission.target_faction
            && !faction_names.contains(&target.name.to_ascii_lowercase())
        {
            return Err(CoreError::CatalogValidation(format!(
                "mission '{}' references unknown faction '{}' in factions.json",
                mission.id, target.name
            )));
        }
    }

    for entry in &boost_ladder.dmg_all_ladder {
        if let Some(mid) = &entry.mission_id
            && !mission_ids.contains(mid.as_str())
        {
            return Err(CoreError::CatalogValidation(format!(
                "boost-ladder dmgAll entry '{}' references unknown missionId '{mid}'",
                entry.id
            )));
        }
    }
    for entry in &boost_ladder.racial_ladder {
        if let Some(mid) = &entry.mission_id
            && !mission_ids.contains(mid.as_str())
        {
            return Err(CoreError::CatalogValidation(format!(
                "boost-ladder racial entry '{}' references unknown missionId '{mid}'",
                entry.id
            )));
        }
    }
    for faction in &factions.factions {
        if let Some(mid) = &faction.mission_id
            && !mission_ids.contains(mid.as_str())
        {
            return Err(CoreError::CatalogValidation(format!(
                "faction '{}' references unknown missionId '{mid}'",
                faction.name
            )));
        }
    }
    for task in &dailies_weeklies.tasks {
        if let Some(mid) = &task.mission_id
            && !mission_ids.contains(mid.as_str())
        {
            return Err(CoreError::CatalogValidation(format!(
                "daily/weekly task '{}' references unknown missionId '{mid}'",
                task.id
            )));
        }
        if task.automatable && task.mission_id.is_none() {
            return Err(CoreError::CatalogValidation(format!(
                "automatable daily task '{}' must reference a verified missionId",
                task.id
            )));
        }
    }

    for ultra in &ultras.ultras {
        if ultra.slots.len() != 4 {
            return Err(CoreError::CatalogValidation(format!(
                "ultra boss '{}' must define a 4-class composition (got {})",
                ultra.id,
                ultra.slots.len()
            )));
        }
        for slot in &ultra.slots {
            if !seen_classes.contains(&slot.class_name.to_ascii_lowercase()) {
                return Err(CoreError::CatalogValidation(format!(
                    "ultra boss '{}' slot '{}' references unknown class '{}'",
                    ultra.id, slot.role, slot.class_name
                )));
            }
            for enh_name in &slot.required_enhancements {
                let exists = enhancements.tiers.standard.contains_key(enh_name)
                    || enhancements.tiers.awe.contains_key(enh_name)
                    || enhancements.tiers.forge.contains_key(enh_name);
                if !exists {
                    return Err(CoreError::CatalogValidation(format!(
                        "ultra boss '{}' slot '{}' references unknown enhancement '{enh_name}'",
                        ultra.id, slot.role
                    )));
                }
            }
        }
        for chart in &ultra.taunt_charts {
            if chart.columns.is_empty() {
                return Err(CoreError::CatalogValidation(format!(
                    "ultra boss '{}' taunt chart '{}' must define at least one column",
                    ultra.id, chart.name
                )));
            }
            for (row_idx, row) in chart.rows.iter().enumerate() {
                if row.cells.len() != chart.columns.len() {
                    return Err(CoreError::CatalogValidation(format!(
                        "ultra boss '{}' taunt chart '{}' row {} has {} cells (expected {})",
                        ultra.id,
                        chart.name,
                        row_idx,
                        row.cells.len(),
                        chart.columns.len()
                    )));
                }
            }
        }
        let mut seen_variant_ids = HashSet::new();
        for variant in &ultra.variants {
            if variant.id.trim().is_empty() || variant.name.trim().is_empty() {
                return Err(CoreError::CatalogValidation(format!(
                    "ultra boss '{}' has variant with empty id or name",
                    ultra.id
                )));
            }
            if !seen_variant_ids.insert(variant.id.as_str()) {
                return Err(CoreError::CatalogValidation(format!(
                    "ultra boss '{}' has duplicate variant id '{}'",
                    ultra.id, variant.id
                )));
            }
            if variant.slots.len() != 4 {
                return Err(CoreError::CatalogValidation(format!(
                    "ultra boss '{}' variant '{}' must define 4 slots (got {})",
                    ultra.id,
                    variant.id,
                    variant.slots.len()
                )));
            }
            for slot in &variant.slots {
                if !seen_classes.contains(&slot.class_name.to_ascii_lowercase()) {
                    return Err(CoreError::CatalogValidation(format!(
                        "ultra boss '{}' variant '{}' slot '{}' references unknown class '{}'",
                        ultra.id, variant.id, slot.role, slot.class_name
                    )));
                }
                for enh_name in &slot.required_enhancements {
                    let exists = enhancements.tiers.standard.contains_key(enh_name)
                        || enhancements.tiers.awe.contains_key(enh_name)
                        || enhancements.tiers.forge.contains_key(enh_name);
                    if !exists {
                        return Err(CoreError::CatalogValidation(format!(
                            "ultra boss '{}' variant '{}' slot '{}' references unknown enhancement '{enh_name}'",
                            ultra.id, variant.id, slot.role
                        )));
                    }
                }
            }
            for chart in &variant.taunt_charts {
                if chart.columns.is_empty() {
                    return Err(CoreError::CatalogValidation(format!(
                        "ultra boss '{}' variant '{}' taunt chart '{}' must define at least one column",
                        ultra.id, variant.id, chart.name
                    )));
                }
                for (row_idx, row) in chart.rows.iter().enumerate() {
                    if row.cells.len() != chart.columns.len() {
                        return Err(CoreError::CatalogValidation(format!(
                            "ultra boss '{}' variant '{}' taunt chart '{}' row {} has {} cells (expected {})",
                            ultra.id,
                            variant.id,
                            chart.name,
                            row_idx,
                            row.cells.len(),
                            chart.columns.len()
                        )));
                    }
                }
            }
        }
    }

    validate_prerequisites_integrity(prerequisites, enhancements, &seen_classes, &mission_ids)?;

    Ok(())
}

fn validate_prerequisites_integrity(
    prerequisites: &PrerequisitesCatalog,
    enhancements: &EnhancementsCatalog,
    seen_classes: &HashSet<String>,
    mission_ids: &HashSet<&str>,
) -> Result<(), CoreError> {
    let mut target_map: HashMap<&str, &PrerequisiteTarget> = HashMap::new();
    for target in &prerequisites.targets {
        if target_map.insert(target.id.as_str(), target).is_some() {
            return Err(CoreError::CatalogValidation(format!(
                "duplicate prerequisite target id '{}' in prerequisites.json",
                target.id
            )));
        }
        if let Some(mid) = &target.mission_id
            && !mission_ids.contains(mid.as_str())
        {
            return Err(CoreError::CatalogValidation(format!(
                "prerequisite target '{}' references unknown missionId '{mid}'",
                target.id
            )));
        }
    }

    let forge_keys_lower: HashSet<String> = enhancements
        .tiers
        .forge
        .keys()
        .map(|k| k.to_ascii_lowercase())
        .collect();

    fn validate_condition(
        owner_id: &str,
        cond: &PrerequisiteCondition,
        target_map: &HashMap<&str, &PrerequisiteTarget>,
        seen_classes: &HashSet<String>,
        forge_keys_lower: &HashSet<String>,
    ) -> Result<(), CoreError> {
        match cond {
            PrerequisiteCondition::ClassOwned { name } => {
                if !seen_classes.contains(&name.to_ascii_lowercase()) {
                    return Err(CoreError::CatalogValidation(format!(
                        "prerequisite target '{owner_id}' references unknown class '{name}'"
                    )));
                }
            }
            PrerequisiteCondition::ForgeUnlocked { name } => {
                if !forge_keys_lower.contains(&name.to_ascii_lowercase()) {
                    return Err(CoreError::CatalogValidation(format!(
                        "prerequisite target '{owner_id}' references unknown Forge '{name}'"
                    )));
                }
            }
            PrerequisiteCondition::TargetRef { target_id } => {
                if !target_map.contains_key(target_id.as_str()) {
                    return Err(CoreError::CatalogValidation(format!(
                        "prerequisite target '{owner_id}' references unknown targetId '{target_id}'"
                    )));
                }
            }
            PrerequisiteCondition::AllOf { label, children }
            | PrerequisiteCondition::AnyOf { label, children } => {
                if children.is_empty() {
                    return Err(CoreError::CatalogValidation(format!(
                        "prerequisite target '{owner_id}' composite '{label}' cannot be empty"
                    )));
                }
                for child in children {
                    validate_condition(
                        owner_id,
                        child,
                        target_map,
                        seen_classes,
                        forge_keys_lower,
                    )?;
                }
            }
            PrerequisiteCondition::Story { id, .. } => {
                if id.trim().is_empty() {
                    return Err(CoreError::CatalogValidation(format!(
                        "prerequisite target '{owner_id}' contains a story node with empty id"
                    )));
                }
            }
            PrerequisiteCondition::MinLevel { .. }
            | PrerequisiteCondition::RequiresLegion
            | PrerequisiteCondition::ItemOwned { .. }
            | PrerequisiteCondition::FactionRank { .. } => {}
        }
        Ok(())
    }

    for target in &prerequisites.targets {
        if let Some(check) = &target.completion_check {
            validate_condition(
                &target.id,
                check,
                &target_map,
                seen_classes,
                &forge_keys_lower,
            )?;
        }
        for req in &target.requirements {
            validate_condition(
                &target.id,
                req,
                &target_map,
                seen_classes,
                &forge_keys_lower,
            )?;
        }
    }

    // DFS cycle detection across `targetRef` dependency graph.
    fn collect_target_refs<'a>(cond: &'a PrerequisiteCondition, out: &mut Vec<&'a str>) {
        match cond {
            PrerequisiteCondition::TargetRef { target_id } => out.push(target_id.as_str()),
            PrerequisiteCondition::AllOf { children, .. }
            | PrerequisiteCondition::AnyOf { children, .. } => {
                for child in children {
                    collect_target_refs(child, out);
                }
            }
            _ => {}
        }
    }

    // 0 = unvisited, 1 = visiting (on active stack), 2 = visited
    let mut color: HashMap<&str, u8> = HashMap::new();
    fn dfs<'a>(
        node: &'a str,
        target_map: &HashMap<&'a str, &'a PrerequisiteTarget>,
        color: &mut HashMap<&'a str, u8>,
    ) -> Result<(), CoreError> {
        color.insert(node, 1);
        if let Some(target) = target_map.get(node) {
            let mut refs = Vec::new();
            if let Some(check) = &target.completion_check {
                collect_target_refs(check, &mut refs);
            }
            for req in &target.requirements {
                collect_target_refs(req, &mut refs);
            }
            for next in refs {
                match color.get(next).copied().unwrap_or(0) {
                    1 => {
                        return Err(CoreError::CatalogValidation(format!(
                            "cycle detected in prerequisites.json: '{node}' -> '{next}'"
                        )));
                    }
                    0 => dfs(next, target_map, color)?,
                    _ => {}
                }
            }
        }
        color.insert(node, 2);
        Ok(())
    }

    for target in &prerequisites.targets {
        if color.get(target.id.as_str()).copied().unwrap_or(0) == 0 {
            dfs(target.id.as_str(), &target_map, &mut color)?;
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
        (
            "missions/archpaladin-prep.json",
            MISSION_ARCHPALADIN_PREP_JSON,
        ),
        ("missions/bboa-aranx.json", MISSION_BBOA_ARANX_JSON),
        ("missions/blade-of-awe.json", MISSION_BLADE_OF_AWE_JSON),
        (
            "missions/blod-spirit-orbs.json",
            MISSION_BLOD_SPIRIT_ORBS_JSON,
        ),
        (
            "missions/firewar-xp-gold.json",
            MISSION_FIREWAR_XP_GOLD_JSON,
        ),
        (
            "missions/icestormarena-cp.json",
            MISSION_ICESTORMARENA_CP_JSON,
        ),
        ("missions/rep-arcangrove.json", MISSION_REP_ARCANGROVE_JSON),
        (
            "missions/rep-blacksmithing.json",
            MISSION_REP_BLACKSMITHING_JSON,
        ),
        ("missions/rep-brightoak.json", MISSION_REP_BRIGHTOAK_JSON),
        ("missions/rep-chaos.json", MISSION_REP_CHAOS_JSON),
        ("missions/rep-doomwood.json", MISSION_REP_DOOMWOOD_JSON),
        ("missions/rep-evil.json", MISSION_REP_EVIL_JSON),
        ("missions/rep-good.json", MISSION_REP_GOOD_JSON),
        ("missions/rep-mythsong.json", MISSION_REP_MYTHSONG_JSON),
        ("missions/rep-ravenloss.json", MISSION_REP_RAVENLOSS_JSON),
        (
            "missions/sevencircleswar-gold.json",
            MISSION_SEVENCIRCLESWAR_GOLD_JSON,
        ),
        (
            "missions/shadowbattleon-exp.json",
            MISSION_SHADOWBATTLEON_EXP_JSON,
        ),
        (
            "missions/stonecrusher-prep.json",
            MISSION_STONECRUSHER_PREP_JSON,
        ),
        (
            "missions/timeinn-exalted-apotheosis.json",
            MISSION_TIMEINN_EXALTED_JSON,
        ),
        (
            "missions/void-aura-daily.json",
            MISSION_VOID_AURA_DAILY_JSON,
        ),
        (
            "missions/legion-dark-token.json",
            MISSION_LEGION_DARK_TOKEN_JSON,
        ),
        (
            "missions/malgor-prismatic-seams.json",
            MISSION_MALGOR_PRISMATIC_SEAMS_JSON,
        ),
        (
            "missions/darkon-astravian-medal.json",
            MISSION_DARKON_ASTRAVIAN_MEDAL_JSON,
        ),
        (
            "missions/darkon-ancient-remnant.json",
            MISSION_DARKON_ANCIENT_REMNANT_JSON,
        ),
        (
            "missions/malgor-acquiescence.json",
            MISSION_MALGOR_ACQUIESCENCE_JSON,
        ),
        (
            "missions/lae-vindicator-crest.json",
            MISSION_LAE_VINDICATOR_CREST_JSON,
        ),
    ];

    parse_game_catalog(&RawCatalogJson {
        milestones: MILESTONES_JSON,
        enhancements: ENHANCEMENTS_JSON,
        classes: CLASSES_JSON,
        shops: SHOPS_JSON,
        secrets: SECRETS_JSON,
        ioda_picks: IODA_PICKS_JSON,
        boost_ladder: BOOST_LADDER_JSON,
        factions: FACTIONS_JSON,
        dailies_weeklies: DAILIES_WEEKLIES_JSON,
        ultras: ULTRAS_JSON,
        drop_rates: DROP_RATES_JSON,
        prerequisites: PREREQUISITES_JSON,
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

        assert!(
            summary.classes >= 60 && summary.classes <= 80,
            "expected 60-80 curated classes, got {}",
            summary.classes
        );
        assert!(summary.recipes >= 10);
        assert!(summary.milestones >= 7);
        assert!(summary.shops >= 17);
        assert!(summary.secrets >= 10);
        assert!(summary.ioda_picks >= 5);
        assert!(summary.boost_ladder >= 13);
        assert!(summary.factions >= 20);
        assert!(summary.dailies_weeklies >= 10);
        assert!(summary.ultras >= 13);
        assert!(summary.drop_rates >= 50);
        assert!(summary.prerequisites >= 20);
        assert!(catalog.lookup_drop_rate("diamond of nulgath").is_some());
        assert!(catalog.lookup_drop_rate("Tainted Gem (Misc)").is_some());
        assert!(
            summary.missions >= 25 && summary.missions <= 30,
            "expected 25-30 curated missions, got {}",
            summary.missions
        );
    }

    #[test]
    fn protocol_id_guardrail_keeps_unverified_forge_and_shops_gated() {
        let catalog = load_embedded_catalog().expect("embedded catalog must parse");

        // All 19 Forge enhancements (including Acheron) must remain verified=false until live-dump confirmed.
        assert_eq!(catalog.enhancements.tiers.forge.len(), 19);
        assert!(catalog.enhancements.tiers.forge.contains_key("Acheron"));
        for (name, meta) in &catalog.enhancements.tiers.forge {
            assert!(
                !meta.verified,
                "Forge enhancement '{name}' must remain verified=false without live-dump proof"
            );
        }

        // Only live-dump proven Standard/Awe shops may be verified=true.
        let allowed_verified_shops: HashSet<u32> = HashSet::from([147, 633, 636, 639, 763, 765]);
        for shop in &catalog.shops.shops {
            if shop.verified {
                assert!(
                    allowed_verified_shops.contains(&shop.id),
                    "Shop #{} ('{}') cannot be verified=true without live-dump proof",
                    shop.id,
                    shop.name
                );
            }
        }
        assert!(
            catalog.enhancements.proc_ids.is_empty()
                && catalog.enhancements.forge_pattern_ids.is_empty(),
            "No guessed ProcID or Forge EnhPatternID entries without live-dump proof"
        );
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
            for (mode, recipe_id) in &class.mode_recipes {
                assert!(
                    catalog.enhancements.recipes.contains_key(recipe_id),
                    "class '{}' mode '{mode}' references missing recipe '{recipe_id}'",
                    class.name
                );
            }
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
            boost_ladder: BOOST_LADDER_JSON,
            factions: FACTIONS_JSON,
            dailies_weeklies: DAILIES_WEEKLIES_JSON,
            ultras: ULTRAS_JSON,
            drop_rates: DROP_RATES_JSON,
            prerequisites: PREREQUISITES_JSON,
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

    #[test]
    fn rejects_broken_cross_catalog_references() {
        let bad_ultras = ULTRAS_JSON.replace("\"ArchPaladin\"", "\"NonExistentClass\"");
        let err = parse_game_catalog(&RawCatalogJson {
            milestones: MILESTONES_JSON,
            enhancements: ENHANCEMENTS_JSON,
            classes: CLASSES_JSON,
            shops: SHOPS_JSON,
            secrets: SECRETS_JSON,
            ioda_picks: IODA_PICKS_JSON,
            boost_ladder: BOOST_LADDER_JSON,
            factions: FACTIONS_JSON,
            dailies_weeklies: DAILIES_WEEKLIES_JSON,
            ultras: &bad_ultras,
            drop_rates: DROP_RATES_JSON,
            prerequisites: PREREQUISITES_JSON,
            missions: &[
                ("missions/bboa-aranx.json", MISSION_BBOA_ARANX_JSON),
                (
                    "missions/blod-spirit-orbs.json",
                    MISSION_BLOD_SPIRIT_ORBS_JSON,
                ),
                (
                    "missions/timeinn-exalted-apotheosis.json",
                    MISSION_TIMEINN_EXALTED_JSON,
                ),
                (
                    "missions/void-aura-daily.json",
                    MISSION_VOID_AURA_DAILY_JSON,
                ),
                (
                    "missions/legion-dark-token.json",
                    MISSION_LEGION_DARK_TOKEN_JSON,
                ),
                (
                    "missions/rep-blacksmithing.json",
                    MISSION_REP_BLACKSMITHING_JSON,
                ),
                ("missions/rep-arcangrove.json", MISSION_REP_ARCANGROVE_JSON),
                ("missions/rep-mythsong.json", MISSION_REP_MYTHSONG_JSON),
                ("missions/rep-brightoak.json", MISSION_REP_BRIGHTOAK_JSON),
                ("missions/rep-good.json", MISSION_REP_GOOD_JSON),
                ("missions/rep-evil.json", MISSION_REP_EVIL_JSON),
                ("missions/rep-doomwood.json", MISSION_REP_DOOMWOOD_JSON),
                ("missions/rep-chaos.json", MISSION_REP_CHAOS_JSON),
                ("missions/rep-ravenloss.json", MISSION_REP_RAVENLOSS_JSON),
            ],
        })
        .expect_err("unknown class in ultras.json must fail referential validation");

        assert!(err.to_string().contains("NonExistentClass"));
    }

    #[test]
    fn rejects_cyclic_prerequisites_graph() {
        let cyclic = r#"{
            "schemaVersion": 1,
            "provenance": { "verified": false, "source": "aqw-hub", "verifiedAt": "2026-12-16" },
            "targets": [
                {
                    "id": "node-a",
                    "name": "Node A",
                    "category": "forge",
                    "summary": "A",
                    "actionMap": "forge",
                    "requirements": [{ "type": "targetRef", "targetId": "node-b" }]
                },
                {
                    "id": "node-b",
                    "name": "Node B",
                    "category": "forge",
                    "summary": "B",
                    "actionMap": "forge",
                    "requirements": [{ "type": "targetRef", "targetId": "node-a" }]
                }
            ]
        }"#;
        let err = parse_game_catalog(&RawCatalogJson {
            milestones: MILESTONES_JSON,
            enhancements: ENHANCEMENTS_JSON,
            classes: CLASSES_JSON,
            shops: SHOPS_JSON,
            secrets: SECRETS_JSON,
            ioda_picks: IODA_PICKS_JSON,
            boost_ladder: BOOST_LADDER_JSON,
            factions: FACTIONS_JSON,
            dailies_weeklies: DAILIES_WEEKLIES_JSON,
            ultras: ULTRAS_JSON,
            drop_rates: DROP_RATES_JSON,
            prerequisites: cyclic,
            missions: &[
                ("missions/bboa-aranx.json", MISSION_BBOA_ARANX_JSON),
                (
                    "missions/blod-spirit-orbs.json",
                    MISSION_BLOD_SPIRIT_ORBS_JSON,
                ),
                (
                    "missions/timeinn-exalted-apotheosis.json",
                    MISSION_TIMEINN_EXALTED_JSON,
                ),
                (
                    "missions/void-aura-daily.json",
                    MISSION_VOID_AURA_DAILY_JSON,
                ),
                (
                    "missions/legion-dark-token.json",
                    MISSION_LEGION_DARK_TOKEN_JSON,
                ),
                (
                    "missions/rep-blacksmithing.json",
                    MISSION_REP_BLACKSMITHING_JSON,
                ),
                ("missions/rep-arcangrove.json", MISSION_REP_ARCANGROVE_JSON),
                ("missions/rep-mythsong.json", MISSION_REP_MYTHSONG_JSON),
                ("missions/rep-brightoak.json", MISSION_REP_BRIGHTOAK_JSON),
                ("missions/rep-good.json", MISSION_REP_GOOD_JSON),
                ("missions/rep-evil.json", MISSION_REP_EVIL_JSON),
                ("missions/rep-doomwood.json", MISSION_REP_DOOMWOOD_JSON),
                ("missions/rep-chaos.json", MISSION_REP_CHAOS_JSON),
                ("missions/rep-ravenloss.json", MISSION_REP_RAVENLOSS_JSON),
            ],
        })
        .expect_err("cyclic prerequisites graph must fail validation");
        assert!(err.to_string().contains("cycle detected"));
    }
}
