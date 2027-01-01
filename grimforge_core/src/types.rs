//! Canonical domain types shared across GrimForge core modules.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Equippable AQW item slot code (`sES` from Flash telemetry).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum EquipmentSlot {
    Weapon,
    #[serde(rename = "ar")]
    Class,
    #[serde(rename = "co")]
    Armor,
    #[serde(rename = "he")]
    Helm,
    #[serde(rename = "ba")]
    Cape,
    #[serde(rename = "pe")]
    Pet,
    #[serde(rename = "am")]
    Amulet,
    #[serde(rename = "mi")]
    Misc,
    None,
}

/// The four equipment slots that carry an enhancement level and pattern.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum EnhanceableSlot {
    #[serde(rename = "ar")]
    Class,
    Weapon,
    #[serde(rename = "he")]
    Helm,
    #[serde(rename = "ba")]
    Cape,
}

pub const ENHANCEABLE_SLOTS: [EnhanceableSlot; 4] = [
    EnhanceableSlot::Class,
    EnhanceableSlot::Weapon,
    EnhanceableSlot::Helm,
    EnhanceableSlot::Cape,
];

/// Monster races targeted by racial boost gear.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum MonsterRace {
    Undead,
    Dragonkin,
    Chaos,
    Elemental,
    Human,
}

/// Single bonus dimension carried by AQW gear.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum BoostCategory {
    #[serde(rename = "dmgAll")]
    DmgAll,
    Undead,
    Dragonkin,
    Chaos,
    Elemental,
    Human,
    Orc,
    Drakath,
    #[serde(rename = "exp")]
    Exp,
    #[serde(rename = "cp")]
    Cp,
    #[serde(rename = "rep")]
    Rep,
    #[serde(rename = "gold")]
    Gold,
}

/// Deterministic ordered map of boost category to multiplier value (e.g. `1.51` for +51%).
pub type BoostMap = BTreeMap<BoostCategory, f64>;

/// Combat role used for class selection, loadout presets, and mission compilation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CombatRole {
    Farm,
    Solo,
    Support,
    Ultra,
}

/// Action urgency used across milestones, secrets, and audit gaps.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Priority {
    Critical,
    High,
    Medium,
    Low,
}

/// Raw telemetry sources captured from a live Flash session.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TelemetrySource {
    Objdata,
    Factions,
    Inventory,
    Bank,
    House,
}

/// Where an item currently resides on an account.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ItemLocation {
    Inventory,
    Bank,
    House,
}

/// Normalized representation of an AQW item from inventory, bank, or house telemetry.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NormalizedItem {
    pub item_id: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub char_item_id: Option<i64>,
    pub name: String,
    pub slot: EquipmentSlot,
    #[serde(rename = "type")]
    pub item_type: String,
    pub location: ItemLocation,
    pub is_ac: bool,
    #[serde(default)]
    pub is_member_only: bool,
    pub is_equipped: bool,
    pub quantity: i64,
    pub max_stack: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub class_points: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub class_rank: Option<u8>,
    pub enhanceable: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enh_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enh_level: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enh_pattern_id: Option<u16>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proc_id: Option<u16>,
    pub boosts: BoostMap,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub raw_meta: Option<String>,
}

/// Normalized reputation standing for an AQW faction.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NormalizedFaction {
    pub faction_id: i64,
    pub name: String,
    pub rank: u8,
    pub rep: i64,
}

/// Rich metadata for a single badge fetched from `CharPage/Badges?ccid={id}`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CharPageBadge {
    pub title: String,
    #[serde(default)]
    pub category: String,
    #[serde(default)]
    pub description: String,
}

/// Dated, cleaned snapshot of a single account's progression state.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NormalizedSnapshot {
    pub schema_version: u32,
    pub username: String,
    pub captured_at: String,
    pub level: Option<u16>,
    pub gold: Option<i64>,
    pub acs: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_member: Option<bool>,
    pub created_at: Option<String>,
    pub char_page_badges: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub char_page_badge_details: Vec<CharPageBadge>,
    pub missing_sources: Vec<TelemetrySource>,
    pub items: Vec<NormalizedItem>,
    pub factions: Vec<NormalizedFaction>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RankUpgrade {
    pub name: String,
    pub from_rank: u8,
    pub to_rank: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EnhLevelUpgrade {
    pub name: String,
    pub from_level: u16,
    pub to_level: u16,
}

/// Deterministic delta computed between two dated `NormalizedSnapshot` records.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SnapshotDiff {
    pub previous_captured_at: String,
    pub current_captured_at: String,
    pub level_delta: Option<i32>,
    pub gold_delta: Option<i64>,
    pub acs_delta: Option<i64>,
    pub new_classes: Vec<String>,
    pub ranked_up_classes: Vec<RankUpgrade>,
    pub new_boost_items: Vec<String>,
    pub rep_rank_ups: Vec<RankUpgrade>,
    pub enh_level_upgrades: Vec<EnhLevelUpgrade>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CharPageSettings {
    #[serde(default)]
    pub enabled: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoleClassPreferences {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub farm: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub solo: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub support: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EnhancementOverride {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pattern: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub special: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LoadoutPolicy {
    #[serde(default = "default_max_enh_level_delta")]
    pub max_enh_level_delta: u16,
    #[serde(default = "default_true")]
    pub allow_auto_bank: bool,
    #[serde(default)]
    pub auto_match_map_race: bool,
    #[serde(default = "default_true")]
    pub auto_close_bank_after_sync: bool,
}

impl Default for LoadoutPolicy {
    fn default() -> Self {
        Self {
            max_enh_level_delta: default_max_enh_level_delta(),
            allow_auto_bank: true,
            auto_match_map_race: false,
            auto_close_bank_after_sync: true,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CombatMode {
    #[default]
    Farm,
    Solo,
    Ultra,
}

impl CombatMode {
    pub const ALL: [Self; 3] = [Self::Farm, Self::Solo, Self::Ultra];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Farm => "farm",
            Self::Solo => "solo",
            Self::Ultra => "ultra",
        }
    }
}

/// Non-secret, player-owned configuration for an account workspace.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountPreferences {
    pub username: String,
    #[serde(default = "default_server")]
    pub preferred_server: String,
    #[serde(default)]
    pub combat_mode: CombatMode,
    #[serde(default)]
    pub char_page: CharPageSettings,
    #[serde(default)]
    pub role_classes: RoleClassPreferences,
    #[serde(default)]
    pub pinned_items: Vec<String>,
    #[serde(default)]
    pub enhancement_overrides: BTreeMap<String, EnhancementOverride>,
    #[serde(default)]
    pub unlocked_forge: Vec<String>,
    #[serde(default)]
    pub loadout_policy: LoadoutPolicy,
    #[serde(default)]
    pub quickstart_dismissed: bool,
    /// Years-Played Book of Lore milestones explicitly marked as claimed by the player.
    #[serde(default)]
    pub claimed_milestones: Vec<u16>,
    /// Book of Lore badge titles explicitly marked as claimed by the player.
    #[serde(default)]
    pub claimed_badges: Vec<String>,
    /// Optional explicit override for Undead Legion membership detection.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub legion_member_override: Option<bool>,
    /// Whether to fetch active AQW server boosts from `artix.com/calendar/` (cached 12h, opt-out).
    #[serde(default = "default_true")]
    pub fetch_live_server_boosts: bool,
    /// Storyline IDs explicitly marked completed by the player in the Tri-State Dependency Tree.
    #[serde(default)]
    pub completed_stories: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bot_pack_path: Option<String>,
    #[serde(default = "default_true")]
    pub auto_adapt_bot_on_load: bool,
    /// Android Light Mode: skip automatic post-login sync until user taps Sync manually.
    #[serde(default)]
    pub android_manual_sync_only: bool,
}

impl AccountPreferences {
    pub fn for_username(username: impl Into<String>) -> Self {
        Self {
            username: username.into(),
            preferred_server: default_server(),
            combat_mode: CombatMode::default(),
            char_page: CharPageSettings::default(),
            role_classes: RoleClassPreferences::default(),
            pinned_items: Vec::new(),
            enhancement_overrides: BTreeMap::new(),
            unlocked_forge: Vec::new(),
            loadout_policy: LoadoutPolicy::default(),
            quickstart_dismissed: false,
            claimed_milestones: Vec::new(),
            claimed_badges: Vec::new(),
            legion_member_override: None,
            fetch_live_server_boosts: true,
            completed_stories: Vec::new(),
            bot_pack_path: None,
            auto_adapt_bot_on_load: true,
            android_manual_sync_only: false,
        }
    }
}

fn default_server() -> String {
    "Yorumi".to_string()
}

const fn default_max_enh_level_delta() -> u16 {
    5
}

const fn default_true() -> bool {
    true
}
