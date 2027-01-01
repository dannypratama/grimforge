//! Pure-Rust Book of Lore & Account Value engine.
//!
//! Evaluates live CharPage badges (`sTitle`, `sCategory`, `sDesc`), cross-checks
//! Inventory/Bank/House ownership for curated badge shops, tracks Wheel of Doom
//! Treasure Potions toward WIoDA, advises on Bonus Packages, checks free Valencia
//! Museum codes, tracks Honourable Hero + yearly 1,500 free ACs, and surfaces
//! Membership / Total AC tier milestones.

use crate::catalog::Provenance;
use crate::types::{AccountPreferences, CharPageBadge, NormalizedSnapshot};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::OnceLock;

const BOOK_OF_LORE_JSON: &str = include_str!("../../data/book-of-lore.json");

pub const WIODA_TREASURE_POTION_TARGET: u32 = 1_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BadgeCategory {
    YearsAndUpholder,
    HeroMart,
    Lqs,
    BonusPackage,
    Support,
    Epic,
    Other,
}

impl BadgeCategory {
    pub const ALL: [Self; 7] = [
        Self::YearsAndUpholder,
        Self::HeroMart,
        Self::Lqs,
        Self::BonusPackage,
        Self::Support,
        Self::Epic,
        Self::Other,
    ];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BadgeClaimStatus {
    /// Mapped key reward item found in Inventory/Bank/House or manually marked claimed.
    Claimed,
    /// Mapped badge whose key reward item is NOT yet in Inventory/Bank/House.
    Unclaimed,
    /// Owned cosmetic/general badge without a deterministic single-item mapping.
    BadgeOwned,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BadgeMappingEntry {
    pub id: String,
    pub badge_pattern: String,
    pub category: String,
    pub highlight: String,
    #[serde(default)]
    pub check_any_item: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub map: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BonusPackageAdviceEntry {
    pub id: String,
    pub name: String,
    pub tier: String,
    pub role: String,
    pub why: String,
    #[serde(default)]
    pub check_any_item: Vec<String>,
    #[serde(default)]
    pub check_any_badge: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ValenciaCodeEntry {
    pub code: String,
    pub reward_hint: String,
    #[serde(default)]
    pub check_any_item: Vec<String>,
    pub note: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FreeAcEventEntry {
    pub id: String,
    pub month: u8,
    pub event_name: String,
    pub amount: u32,
    pub note: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FarmableBadgeEntry {
    pub id: String,
    pub title: String,
    pub category: String,
    pub map: String,
    #[serde(default)]
    pub member_only: bool,
    pub hint: String,
    #[serde(default)]
    pub check_any_badge: Vec<String>,
    #[serde(default)]
    pub check_any_item: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FarmableBadgeStatus {
    pub id: String,
    pub title: String,
    pub category: String,
    pub map: String,
    pub member_only: bool,
    pub hint: String,
    pub owned: bool,
    pub matched_by: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BookOfLoreCatalog {
    pub schema_version: u32,
    pub provenance: Provenance,
    #[serde(default)]
    pub badge_mappings: Vec<BadgeMappingEntry>,
    #[serde(default)]
    pub bonus_packages: Vec<BonusPackageAdviceEntry>,
    #[serde(default)]
    pub valencia_codes: Vec<ValenciaCodeEntry>,
    #[serde(default)]
    pub free_ac_calendar: Vec<FreeAcEventEntry>,
    #[serde(default)]
    pub farmable_badges: Vec<FarmableBadgeEntry>,
}

pub fn embedded_book_of_lore() -> &'static BookOfLoreCatalog {
    static CACHE: OnceLock<BookOfLoreCatalog> = OnceLock::new();
    CACHE.get_or_init(|| {
        serde_json::from_str(BOOK_OF_LORE_JSON).unwrap_or_else(|_| BookOfLoreCatalog {
            schema_version: 1,
            provenance: Provenance {
                verified: false,
                source: crate::catalog::ProvenanceSource::Wiki,
                verified_at: String::new(),
                notes: None,
            },
            badge_mappings: Vec::new(),
            bonus_packages: Vec::new(),
            valencia_codes: Vec::new(),
            free_ac_calendar: Vec::new(),
            farmable_badges: Vec::new(),
        })
    })
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BadgeVaultEntry {
    pub title: String,
    pub raw_category: String,
    pub category: BadgeCategory,
    pub description: String,
    pub status: BadgeClaimStatus,
    pub manually_claimed: bool,
    pub highlight: Option<String>,
    pub matched_item: Option<String>,
    pub map: Option<String>,
    pub recorded_shop_id: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WheelOfDoomProgress {
    pub treasure_potions: u32,
    pub target: u32,
    pub remaining: u32,
    pub percent: f32,
    pub ready_for_wioda: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BonusPackageStatus {
    pub id: String,
    pub name: String,
    pub tier: String,
    pub role: String,
    pub why: String,
    pub owned: bool,
    pub matched_by: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ValenciaCodeStatus {
    pub code: String,
    pub reward_hint: String,
    pub note: String,
    pub owned: bool,
    pub matched_item: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HonourableHeroSummary {
    pub badges_owned: Vec<String>,
    pub latest_year: Option<u16>,
    pub free_ac_calendar: Vec<FreeAcEventEntry>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MembershipAcMilestone {
    pub title: String,
    pub kind: String,
    pub description: String,
    pub status: BadgeClaimStatus,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BookOfLoreReport {
    pub total_badges: usize,
    pub unclaimed_mapped_count: usize,
    pub claimed_mapped_count: usize,
    pub category_counts: BTreeMap<String, usize>,
    pub badge_vault: Vec<BadgeVaultEntry>,
    pub wheel_of_doom: WheelOfDoomProgress,
    pub bonus_packages: Vec<BonusPackageStatus>,
    pub recommended_bonus_package: Option<String>,
    pub valencia_codes: Vec<ValenciaCodeStatus>,
    pub honourable_hero: HonourableHeroSummary,
    pub membership_ac_milestones: Vec<MembershipAcMilestone>,
    pub farmable_badges: Vec<FarmableBadgeStatus>,
}

fn parse_mapping_category(raw: &str) -> BadgeCategory {
    match raw.trim().to_ascii_lowercase().as_str() {
        "upholder" | "years" | "years_and_upholder" => BadgeCategory::YearsAndUpholder,
        "heromart" => BadgeCategory::HeroMart,
        "lqs" => BadgeCategory::Lqs,
        "bonus_package" | "special_offer" => BadgeCategory::BonusPackage,
        "support" => BadgeCategory::Support,
        "epic" | "epic_journey" => BadgeCategory::Epic,
        _ => BadgeCategory::Other,
    }
}

pub fn classify_badge_category(raw_category: &str, title: &str) -> BadgeCategory {
    classify_badge_category_with_desc(raw_category, title, "")
}

/// Classifies an AQW CharPage badge using its real `sCategory`, `sTitle`, and `sDesc`.
#[must_use]
pub fn classify_badge_category_with_desc(
    raw_category: &str,
    title: &str,
    description: &str,
) -> BadgeCategory {
    let cat_l = raw_category.trim().to_ascii_lowercase();
    let title_l = title.trim().to_ascii_lowercase();
    let desc_l = description.trim().to_ascii_lowercase();

    if title_l.contains("years played") || title_l.contains("upholder") {
        return BadgeCategory::YearsAndUpholder;
    }
    if cat_l.contains("heromart") || title_l.contains("heromart") || title_l.contains("calendar") {
        return BadgeCategory::HeroMart;
    }
    // AQW places all LQS badges inside `Exclusive` with "Limited Quantity" or "purchasing one of <count>" in `sDesc`.
    if cat_l.contains("lqs")
        || cat_l.contains("limited quantity")
        || title_l.contains("lqs")
        || title_l.contains("limited quantity")
        || desc_l.contains("limited quantity")
        || desc_l.contains("limited-quantity")
        || (cat_l == "exclusive" && desc_l.contains("purchasing one of"))
    {
        return BadgeCategory::Lqs;
    }
    // Collection Chests, Bonus Packages, and Support upgrade armor sets.
    if cat_l.contains("special offer")
        || cat_l.contains("bonus")
        || cat_l.contains("package")
        || title_l.contains("collection chest")
        || title_l.contains("collection")
        || title_l.contains("bonus package")
        || desc_l.contains("collection chest")
        || desc_l.contains("bonus package")
        || desc_l.contains("upgrade package")
        || (cat_l == "support"
            && (desc_l.contains("rare armor set")
                || desc_l.contains("armor set by supporting")
                || desc_l.contains("set by supporting")
                || desc_l.contains("set when you")))
    {
        return BadgeCategory::BonusPackage;
    }
    if cat_l == "epic hero" || cat_l.contains("epic") {
        return BadgeCategory::Epic;
    }
    if cat_l.contains("support")
        || cat_l.contains("artix entertainment")
        || title_l.contains("upgraded")
        || title_l.contains("adventurecoins")
        || title_l.contains("honourable hero")
        || title_l.contains("honorable hero")
        || title_l.contains("guardian")
        || title_l.contains("dragonlord")
        || title_l.contains("star captain")
    {
        return BadgeCategory::Support;
    }
    // Remaining `Exclusive` badges (often limited-time chest/shop exclusives) map to Lqs/BonusPackage if
    // they mention purchasing/chest, otherwise keep as Other instead of mislabeling as Epic Hero.
    if cat_l == "exclusive" && (desc_l.contains("chest") || desc_l.contains("purchas")) {
        return BadgeCategory::BonusPackage;
    }
    BadgeCategory::Other
}

fn is_shop_bearing_badge(category: BadgeCategory, raw_category: &str, desc: &str) -> bool {
    let cat_l = raw_category.trim().to_ascii_lowercase();
    let desc_l = desc.trim().to_ascii_lowercase();
    if cat_l == "battle" || cat_l == "legendary" {
        return false;
    }
    match category {
        BadgeCategory::Lqs | BadgeCategory::HeroMart | BadgeCategory::BonusPackage => true,
        BadgeCategory::Epic => true,
        BadgeCategory::Support => {
            desc_l.contains("armor set")
                || desc_l.contains("badge shop")
                || desc_l.contains("set by supporting")
                || desc_l.contains("set when you")
                || desc_l.contains("purchasing")
        }
        BadgeCategory::YearsAndUpholder | BadgeCategory::Other => false,
    }
}

fn extract_set_search_needle(title: &str) -> Option<String> {
    const STOP_WORDS: &[&str] = &[
        "lqs",
        "collection",
        "chest",
        "badge",
        "set",
        "pack",
        "package",
        "shop",
        "hero",
        "the",
        "of",
        "and",
        "birthday",
        "limited",
        "quantity",
    ];
    let cleaned_tokens: Vec<String> = title
        .split(|c: char| !c.is_ascii_alphanumeric() && c != '\'')
        .filter(|tok| !tok.is_empty())
        .filter(|tok| !(tok.len() == 4 && tok.chars().all(|c| c.is_ascii_digit())))
        .map(|tok| tok.to_ascii_lowercase())
        .filter(|tok| !STOP_WORDS.contains(&tok.as_str()))
        .collect();
    let needle = cleaned_tokens.join(" ");
    if needle.len() >= 5 {
        Some(needle)
    } else {
        None
    }
}

fn category_key(cat: BadgeCategory) -> &'static str {
    match cat {
        BadgeCategory::YearsAndUpholder => "years_and_upholder",
        BadgeCategory::HeroMart => "heromart",
        BadgeCategory::Lqs => "lqs",
        BadgeCategory::BonusPackage => "bonus_package",
        BadgeCategory::Support => "support",
        BadgeCategory::Epic => "epic",
        BadgeCategory::Other => "other",
    }
}

fn is_membership_or_ac_milestone(title: &str, desc: &str) -> Option<&'static str> {
    let t = title.to_ascii_lowercase();
    let d = desc.to_ascii_lowercase();
    if t.contains("months upgraded")
        || t.contains("month member")
        || t.contains("months member")
        || t.contains("upholder")
        || t.contains("founder")
        || d.contains("months of membership")
        || d.contains("upgraded")
    {
        return Some("Membership");
    }
    if t.contains("adventurecoin")
        || t.contains("acs purchased")
        || t.contains("k acs")
        || t.contains("million ac")
        || t.contains("mindbreaker")
        || d.contains("adventurecoins")
        || d.contains("purchased ac")
    {
        return Some("Total ACs");
    }
    None
}

fn extract_year_from_text(text: &str) -> Option<u16> {
    text.split(|c: char| !c.is_ascii_digit())
        .filter(|tok| tok.len() == 4)
        .filter_map(|tok| tok.parse::<u16>().ok())
        .find(|&y| (2008..=2035).contains(&y))
}

/// Evaluates the full Book of Lore & Account Value report purely from snapshot + preferences.
#[must_use]
pub fn evaluate_book_of_lore(
    snapshot: &NormalizedSnapshot,
    preferences: &AccountPreferences,
    catalog: &BookOfLoreCatalog,
    recorded_shops_by_name: &HashMap<String, u32>,
) -> BookOfLoreReport {
    // 1. Owned item index (case-insensitive) + Treasure Potion count
    let mut owned_items_lower: HashMap<String, String> = HashMap::new();
    let mut treasure_potions: u32 = 0;

    for item in &snapshot.items {
        let lower = item.name.trim().to_ascii_lowercase();
        if !lower.is_empty() {
            owned_items_lower
                .entry(lower.clone())
                .or_insert_with(|| item.name.clone());
        }
        if lower == "treasure potion" {
            let qty = item.quantity.max(1) as u32;
            treasure_potions = treasure_potions.saturating_add(qty);
        }
    }

    // 2. Build unified badge list (prefer rich details; fall back to title-only list)
    let mut badges: Vec<CharPageBadge> = Vec::new();
    let mut seen_titles: HashSet<String> = HashSet::new();

    for detail in &snapshot.char_page_badge_details {
        let clean = detail.title.trim();
        let key = clean.to_ascii_lowercase();
        if !clean.is_empty() && seen_titles.insert(key) {
            badges.push(CharPageBadge {
                title: clean.to_string(),
                category: detail.category.trim().to_string(),
                description: detail.description.trim().to_string(),
            });
        }
    }
    for title in &snapshot.char_page_badges {
        let clean = title.trim();
        let key = clean.to_ascii_lowercase();
        if !clean.is_empty() && seen_titles.insert(key) {
            badges.push(CharPageBadge {
                title: clean.to_string(),
                category: String::new(),
                description: String::new(),
            });
        }
    }

    let claimed_manual_lower: HashSet<String> = preferences
        .claimed_badges
        .iter()
        .map(|b| b.trim().to_ascii_lowercase())
        .collect();

    // 3. Evaluate Badge Vault + Membership/AC milestones + Honourable Hero
    let mut badge_vault = Vec::with_capacity(badges.len());
    let mut category_counts: BTreeMap<String, usize> = BTreeMap::new();
    let mut unclaimed_mapped_count = 0usize;
    let mut claimed_mapped_count = 0usize;
    let mut honourable_badges: Vec<String> = Vec::new();
    let mut honourable_latest_year: Option<u16> = None;
    let mut membership_ac_milestones: Vec<MembershipAcMilestone> = Vec::new();

    for badge in &badges {
        let title_l = badge.title.to_ascii_lowercase();
        let manually_claimed = claimed_manual_lower.contains(&title_l);

        // Honourable Hero tracking
        if title_l.contains("honourable hero") || title_l.contains("honorable hero") {
            honourable_badges.push(badge.title.clone());
            if let Some(yr) = extract_year_from_text(&badge.title)
                .or_else(|| extract_year_from_text(&badge.description))
            {
                honourable_latest_year = Some(honourable_latest_year.map_or(yr, |cur| cur.max(yr)));
            }
        }

        // Match curated badge mapping
        let mapping = catalog
            .badge_mappings
            .iter()
            .find(|m| title_l.contains(&m.badge_pattern.to_ascii_lowercase()));

        let category = if let Some(m) = mapping {
            parse_mapping_category(&m.category)
        } else {
            classify_badge_category_with_desc(&badge.category, &badge.title, &badge.description)
        };

        let shop_bearing = mapping.is_some()
            || is_shop_bearing_badge(category, &badge.category, &badge.description);

        let matched_item = mapping
            .and_then(|m| {
                m.check_any_item.iter().find_map(|candidate| {
                    let c_l = candidate.to_ascii_lowercase();
                    owned_items_lower.get(&c_l).cloned().or_else(|| {
                        owned_items_lower
                            .iter()
                            .find(|(owned_k, _)| owned_k.contains(&c_l))
                            .map(|(_, orig)| orig.clone())
                    })
                })
            })
            .or_else(|| {
                if !shop_bearing {
                    return None;
                }
                let needle = extract_set_search_needle(&badge.title)?;
                owned_items_lower.get(&needle).cloned().or_else(|| {
                    owned_items_lower
                        .iter()
                        .find(|(owned_k, _)| owned_k.contains(&needle))
                        .map(|(_, orig)| orig.clone())
                })
            });

        let status = if manually_claimed || matched_item.is_some() {
            if shop_bearing {
                claimed_mapped_count += 1;
            }
            BadgeClaimStatus::Claimed
        } else if shop_bearing {
            unclaimed_mapped_count += 1;
            BadgeClaimStatus::Unclaimed
        } else {
            BadgeClaimStatus::BadgeOwned
        };

        let recorded_shop_id = recorded_shops_by_name
            .iter()
            .find(|(shop_name, _)| {
                let sn = shop_name.to_ascii_lowercase();
                sn.contains(&title_l) || title_l.contains(&sn)
            })
            .map(|(_, &sid)| sid);

        *category_counts
            .entry(category_key(category).to_string())
            .or_insert(0) += 1;

        if let Some(kind) = is_membership_or_ac_milestone(&badge.title, &badge.description) {
            membership_ac_milestones.push(MembershipAcMilestone {
                title: badge.title.clone(),
                kind: kind.to_string(),
                description: badge.description.clone(),
                status,
            });
        }

        badge_vault.push(BadgeVaultEntry {
            title: badge.title.clone(),
            raw_category: badge.category.clone(),
            category,
            description: badge.description.clone(),
            status,
            manually_claimed,
            highlight: mapping.map(|m| m.highlight.clone()),
            matched_item,
            map: mapping.and_then(|m| m.map.clone()),
            recorded_shop_id,
        });
    }

    // Sort Badge Vault: Unclaimed first, then Claimed, then BadgeOwned; alphabetical within group
    badge_vault.sort_by(|a, b| {
        let rank = |s: BadgeClaimStatus| match s {
            BadgeClaimStatus::Unclaimed => 0u8,
            BadgeClaimStatus::Claimed => 1u8,
            BadgeClaimStatus::BadgeOwned => 2u8,
        };
        rank(a.status).cmp(&rank(b.status)).then_with(|| {
            a.title
                .to_ascii_lowercase()
                .cmp(&b.title.to_ascii_lowercase())
        })
    });

    // 4. Wheel of Doom -> WIoDA Tracker
    let remaining = WIODA_TREASURE_POTION_TARGET.saturating_sub(treasure_potions);
    let percent =
        ((treasure_potions as f32 / WIODA_TREASURE_POTION_TARGET as f32) * 100.0).clamp(0.0, 100.0);
    let wheel_of_doom = WheelOfDoomProgress {
        treasure_potions,
        target: WIODA_TREASURE_POTION_TARGET,
        remaining,
        percent,
        ready_for_wioda: treasure_potions >= WIODA_TREASURE_POTION_TARGET,
    };

    // 5. Bonus Package Advisor
    let badge_titles_lower: Vec<String> = badges
        .iter()
        .map(|b| b.title.to_ascii_lowercase())
        .collect();
    let mut bonus_packages = Vec::with_capacity(catalog.bonus_packages.len());
    let mut recommended_bonus_package: Option<String> = None;

    for pkg in &catalog.bonus_packages {
        let matched_item = pkg.check_any_item.iter().find_map(|cand| {
            let c_l = cand.to_ascii_lowercase();
            owned_items_lower.get(&c_l).cloned().or_else(|| {
                owned_items_lower
                    .iter()
                    .find(|(k, _)| k.contains(&c_l))
                    .map(|(_, v)| v.clone())
            })
        });
        let matched_badge = pkg.check_any_badge.iter().find_map(|cand| {
            let c_l = cand.to_ascii_lowercase();
            badge_titles_lower
                .iter()
                .position(|b| b.contains(&c_l))
                .map(|idx| badges[idx].title.clone())
        });
        let matched_by = matched_item
            .map(|i| format!("Item: {i}"))
            .or_else(|| matched_badge.map(|b| format!("Badge: {b}")));
        let owned = matched_by.is_some();

        if !owned && recommended_bonus_package.is_none() {
            recommended_bonus_package = Some(pkg.name.clone());
        }

        bonus_packages.push(BonusPackageStatus {
            id: pkg.id.clone(),
            name: pkg.name.clone(),
            tier: pkg.tier.clone(),
            role: pkg.role.clone(),
            why: pkg.why.clone(),
            owned,
            matched_by,
        });
    }

    // 6. Free Valencia Codes Checklist
    let valencia_codes = catalog
        .valencia_codes
        .iter()
        .map(|entry| {
            let matched_item = entry.check_any_item.iter().find_map(|cand| {
                let c_l = cand.to_ascii_lowercase();
                owned_items_lower.get(&c_l).cloned().or_else(|| {
                    owned_items_lower
                        .iter()
                        .find(|(k, _)| k.contains(&c_l))
                        .map(|(_, v)| v.clone())
                })
            });
            ValenciaCodeStatus {
                code: entry.code.clone(),
                reward_hint: entry.reward_hint.clone(),
                note: entry.note.clone(),
                owned: matched_item.is_some(),
                matched_item,
            }
        })
        .collect();

    // 7. Farmable Non-Rare Badges Roadmap (Epic Hero, Core/Story, Forge/Ultra)
    let unlocked_forge_lower: HashSet<String> = preferences
        .unlocked_forge
        .iter()
        .map(|f| f.trim().to_ascii_lowercase())
        .collect();
    let farmable_badges = catalog
        .farmable_badges
        .iter()
        .map(|fb| {
            let matched_badge = fb.check_any_badge.iter().find_map(|cand| {
                let c_l = cand.to_ascii_lowercase();
                badge_titles_lower
                    .iter()
                    .position(|b| b.contains(&c_l))
                    .map(|idx| badges[idx].title.clone())
            });
            let matched_item = fb.check_any_item.iter().find_map(|cand| {
                let c_l = cand.to_ascii_lowercase();
                owned_items_lower.get(&c_l).cloned().or_else(|| {
                    owned_items_lower
                        .iter()
                        .find(|(k, _)| k.contains(&c_l))
                        .map(|(_, v)| v.clone())
                })
            });
            let matched_forge = if fb.category == "forge_ultra" {
                fb.check_any_badge.iter().find_map(|cand| {
                    let c_l = cand.to_ascii_lowercase();
                    unlocked_forge_lower
                        .contains(&c_l)
                        .then(|| format!("Forge: {cand}"))
                })
            } else {
                None
            };
            let matched_by = matched_badge
                .map(|b| format!("Badge: {b}"))
                .or_else(|| matched_item.map(|i| format!("Item: {i}")))
                .or(matched_forge);
            FarmableBadgeStatus {
                id: fb.id.clone(),
                title: fb.title.clone(),
                category: fb.category.clone(),
                map: fb.map.clone(),
                member_only: fb.member_only,
                hint: fb.hint.clone(),
                owned: matched_by.is_some(),
                matched_by,
            }
        })
        .collect();

    honourable_badges.sort();
    honourable_badges.reverse();

    BookOfLoreReport {
        total_badges: badges.len(),
        unclaimed_mapped_count,
        claimed_mapped_count,
        category_counts,
        badge_vault,
        wheel_of_doom,
        bonus_packages,
        recommended_bonus_package,
        valencia_codes,
        honourable_hero: HonourableHeroSummary {
            badges_owned: honourable_badges,
            latest_year: honourable_latest_year,
            free_ac_calendar: catalog.free_ac_calendar.clone(),
        },
        membership_ac_milestones,
        farmable_badges,
    }
}
