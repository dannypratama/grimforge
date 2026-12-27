//! Searchable Quest & Shop ID Lookup (`OSS-19`) and User-Friendly Packet Presets (`OSS-20`).
//!
//! Pure Rust module: merges curated lookup entries, embedded `shops.json`, embedded verified
//! mission quests, and live [`ProtocolRecordLog`] captures with strict `Live-Verified` vs
//! `Advisory` provenance badges.

use crate::CoreError;
use crate::catalog::{GameCatalog, MissionStep, Provenance};
use crate::protocol_recorder::ProtocolRecordLog;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::OnceLock;

const LOOKUP_INDEX_JSON: &str = include_str!("../../data/lookup-index.json");
const PACKET_PRESETS_JSON: &str = include_str!("../../data/packet-presets.json");

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LookupKind {
    Shop,
    Quest,
}

impl LookupKind {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Shop => "Shop",
            Self::Quest => "Quest",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LookupVerification {
    LiveVerified,
    Advisory,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LookupCatalogEntry {
    pub kind: LookupKind,
    pub id: u32,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub map: Option<String>,
    pub category: String,
    #[serde(default)]
    pub verified: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LookupIndexCatalog {
    pub schema_version: u32,
    pub provenance: Provenance,
    pub entries: Vec<LookupCatalogEntry>,
}

/// Unified entry returned by [`build_unified_lookup`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LookupEntry {
    pub kind: LookupKind,
    pub id: u32,
    pub name: String,
    pub map: Option<String>,
    pub category: String,
    pub verification: LookupVerification,
    pub source_note: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LookupKindFilter {
    #[default]
    All,
    Shops,
    Quests,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LookupFilter {
    pub kind: LookupKindFilter,
    pub verified_only: bool,
    pub search: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PacketPresetCategory {
    Utility,
    Quest,
    Crafting,
}

impl PacketPresetCategory {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Utility => "Utility",
            Self::Quest => "Quest",
            Self::Crafting => "Crafting",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PacketPreset {
    pub id: String,
    pub name: String,
    pub category: PacketPresetCategory,
    pub description: String,
    pub template: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub param1_label: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub param1_default: Option<String>,
    #[serde(default)]
    pub requires_room: bool,
    pub safe_note: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PacketPresetsCatalog {
    pub schema_version: u32,
    pub provenance: Provenance,
    pub presets: Vec<PacketPreset>,
}

/// Parses and validates `data/lookup-index.json`.
pub fn parse_lookup_index(raw: &str) -> Result<LookupIndexCatalog, CoreError> {
    let cat: LookupIndexCatalog =
        serde_json::from_str(raw).map_err(|source| CoreError::CatalogParse {
            name: "lookup-index.json",
            source,
        })?;
    if cat.schema_version != 1 {
        return Err(CoreError::UnsupportedSchemaVersion {
            name: "lookup-index.json",
            version: cat.schema_version,
        });
    }
    for entry in &cat.entries {
        if entry.id == 0 || entry.name.trim().is_empty() {
            return Err(CoreError::CatalogValidation(
                "lookup-index.json contains an entry with id 0 or empty name".to_string(),
            ));
        }
    }
    Ok(cat)
}

/// Returns cached embedded `data/lookup-index.json`.
pub fn embedded_lookup_index() -> Result<&'static LookupIndexCatalog, CoreError> {
    static CACHE: OnceLock<Result<LookupIndexCatalog, String>> = OnceLock::new();
    match CACHE.get_or_init(|| parse_lookup_index(LOOKUP_INDEX_JSON).map_err(|e| e.to_string())) {
        Ok(cat) => Ok(cat),
        Err(msg) => Err(CoreError::CatalogValidation(msg.clone())),
    }
}

/// Parses and validates `data/packet-presets.json`.
pub fn parse_packet_presets(raw: &str) -> Result<PacketPresetsCatalog, CoreError> {
    let cat: PacketPresetsCatalog =
        serde_json::from_str(raw).map_err(|source| CoreError::CatalogParse {
            name: "packet-presets.json",
            source,
        })?;
    if cat.schema_version != 1 {
        return Err(CoreError::UnsupportedSchemaVersion {
            name: "packet-presets.json",
            version: cat.schema_version,
        });
    }
    if cat.presets.is_empty() {
        return Err(CoreError::CatalogValidation(
            "packet-presets.json must contain at least one preset".to_string(),
        ));
    }
    for preset in &cat.presets {
        if preset.id.trim().is_empty()
            || preset.name.trim().is_empty()
            || !preset.template.starts_with("%xt%zm%")
        {
            return Err(CoreError::CatalogValidation(format!(
                "packet-presets.json has invalid preset '{}'",
                preset.id
            )));
        }
    }
    Ok(cat)
}

/// Returns cached embedded `data/packet-presets.json`.
pub fn embedded_packet_presets() -> Result<&'static PacketPresetsCatalog, CoreError> {
    static CACHE: OnceLock<Result<PacketPresetsCatalog, String>> = OnceLock::new();
    match CACHE.get_or_init(|| parse_packet_presets(PACKET_PRESETS_JSON).map_err(|e| e.to_string()))
    {
        Ok(cat) => Ok(cat),
        Err(msg) => Err(CoreError::CatalogValidation(msg.clone())),
    }
}

/// Merges `shops.json`, verified `missions/*.json` quests, curated `lookup-index.json`,
/// and live `ProtocolRecordLog` captures into a deduplicated searchable list.
///
/// Any entry observed in `recorded` is automatically upgraded to `LiveVerified`.
#[must_use]
pub fn build_unified_lookup(
    catalog: &GameCatalog,
    extra_index: Option<&LookupIndexCatalog>,
    recorded: Option<&ProtocolRecordLog>,
) -> Vec<LookupEntry> {
    let mut map: BTreeMap<(LookupKind, u32), LookupEntry> = BTreeMap::new();

    // 1. Curated advisory entries first (lowest priority; upgraded by verified sources).
    if let Some(index) = extra_index {
        for e in &index.entries {
            let verification = if e.verified {
                LookupVerification::LiveVerified
            } else {
                LookupVerification::Advisory
            };
            map.insert(
                (e.kind, e.id),
                LookupEntry {
                    kind: e.kind,
                    id: e.id,
                    name: e.name.clone(),
                    map: e.map.clone(),
                    category: e.category.clone(),
                    verification,
                    source_note: "lookup-index".to_string(),
                },
            );
        }
    }

    // 2. Embedded shops.json (preserves verified: true for live-dumped enhancement shops).
    for shop in &catalog.shops.shops {
        let verification = if shop.verified {
            LookupVerification::LiveVerified
        } else {
            LookupVerification::Advisory
        };
        map.insert(
            (LookupKind::Shop, shop.id),
            LookupEntry {
                kind: LookupKind::Shop,
                id: shop.id,
                name: shop.name.clone(),
                map: None,
                category: shop.category.clone(),
                verification,
                source_note: "shops.json".to_string(),
            },
        );
    }

    // 3. Verified quest IDs extracted from embedded missions/*.json.
    for mission in &catalog.missions {
        let mut mission_map: Option<String> = None;
        for step in &mission.steps {
            match step {
                MissionStep::EnsureMap { map: m, .. } => {
                    if mission_map.is_none() {
                        mission_map = Some(m.clone());
                    }
                }
                MissionStep::AcceptQuest { quest_id }
                | MissionStep::CompleteQuest { quest_id, .. }
                    if *quest_id > 0 =>
                {
                    let key = (LookupKind::Quest, *quest_id);
                    let should_insert = map.get(&key).is_none_or(|existing| {
                        existing.verification != LookupVerification::LiveVerified
                    });
                    if should_insert {
                        map.insert(
                            key,
                            LookupEntry {
                                kind: LookupKind::Quest,
                                id: *quest_id,
                                name: mission.name.clone(),
                                map: mission_map.clone(),
                                category: format!("{:?}", mission.category).to_ascii_lowercase(),
                                verification: LookupVerification::LiveVerified,
                                source_note: format!("mission:{}", mission.id),
                            },
                        );
                    }
                }
                _ => {}
            }
        }
    }

    // 4. Live Protocol Recorder captures (highest priority — always LiveVerified).
    if let Some(rec) = recorded {
        for shop in rec.shops.values() {
            if shop.shop_id == 0 {
                continue;
            }
            let key = (LookupKind::Shop, shop.shop_id);
            let fallback_name = map
                .get(&key)
                .map(|e| e.name.clone())
                .unwrap_or_else(|| format!("Shop #{}", shop.shop_id));
            let name = if shop.name.trim().is_empty() {
                fallback_name
            } else {
                shop.name.clone()
            };
            let existing_map = map.get(&key).and_then(|e| e.map.clone()).or_else(|| {
                let loc = shop.location.trim();
                (!loc.is_empty()).then(|| loc.to_string())
            });
            map.insert(
                key,
                LookupEntry {
                    kind: LookupKind::Shop,
                    id: shop.shop_id,
                    name,
                    map: existing_map,
                    category: "recorded".to_string(),
                    verification: LookupVerification::LiveVerified,
                    source_note: "protocol-recorder".to_string(),
                },
            );
        }

        for quest in rec.quests.values() {
            if quest.quest_id == 0 {
                continue;
            }
            let key = (LookupKind::Quest, quest.quest_id);
            let fallback_name = map
                .get(&key)
                .map(|e| e.name.clone())
                .unwrap_or_else(|| format!("Quest #{}", quest.quest_id));
            let name = if quest.name.trim().is_empty() {
                fallback_name
            } else {
                quest.name.clone()
            };
            let existing_map = map.get(&key).and_then(|e| e.map.clone());
            map.insert(
                key,
                LookupEntry {
                    kind: LookupKind::Quest,
                    id: quest.quest_id,
                    name,
                    map: existing_map,
                    category: "recorded".to_string(),
                    verification: LookupVerification::LiveVerified,
                    source_note: "protocol-recorder".to_string(),
                },
            );
        }
    }

    let mut entries: Vec<LookupEntry> = map.into_values().collect();
    entries.sort_by(|a, b| {
        let ver_rank = |v: LookupVerification| match v {
            LookupVerification::LiveVerified => 0u8,
            LookupVerification::Advisory => 1u8,
        };
        ver_rank(a.verification)
            .cmp(&ver_rank(b.verification))
            .then_with(|| a.kind.cmp(&b.kind))
            .then_with(|| a.id.cmp(&b.id))
    });
    entries
}

/// Filters unified lookup entries by kind, verification status, and search query.
#[must_use]
pub fn filter_lookup_entries<'a>(
    entries: &'a [LookupEntry],
    filter: &LookupFilter,
) -> Vec<&'a LookupEntry> {
    let q = filter.search.trim().to_ascii_lowercase();
    entries
        .iter()
        .filter(|e| {
            match filter.kind {
                LookupKindFilter::All => {}
                LookupKindFilter::Shops => {
                    if e.kind != LookupKind::Shop {
                        return false;
                    }
                }
                LookupKindFilter::Quests => {
                    if e.kind != LookupKind::Quest {
                        return false;
                    }
                }
            }
            if filter.verified_only && e.verification != LookupVerification::LiveVerified {
                return false;
            }
            if q.is_empty() {
                return true;
            }
            e.id.to_string().contains(&q)
                || crate::acronyms::matches_with_acronyms(&q, &e.name)
                || crate::acronyms::matches_with_acronyms(&q, &e.category)
                || e.map
                    .as_deref()
                    .is_some_and(|m| crate::acronyms::matches_with_acronyms(&q, m))
        })
        .collect()
}

/// Renders a [`PacketPreset`] into a concrete `%xt%zm%...%` packet string.
///
/// Rejects missing/invalid room IDs or unsafe parameter characters (`%`, `\r`, `\n`).
pub fn render_packet_preset(
    preset: &PacketPreset,
    room_id: Option<i64>,
    param1: &str,
) -> Result<String, String> {
    let mut rendered = preset.template.clone();

    if preset.requires_room || rendered.contains("{room}") {
        let Some(rid) = room_id.filter(|&id| id > 0) else {
            return Err("Active in-game Room ID required (enter a map first).".to_string());
        };
        rendered = rendered.replace("{room}", &rid.to_string());
    }

    if preset.param1_label.is_some() || rendered.contains("{param1}") {
        let trimmed = param1.trim();
        if trimmed.is_empty() {
            return Err(format!(
                "{} is required.",
                preset.param1_label.as_deref().unwrap_or("Parameter")
            ));
        }
        if trimmed.contains('%') || trimmed.contains('\r') || trimmed.contains('\n') {
            return Err("Parameter cannot contain '%', CR, or LF characters.".to_string());
        }
        rendered = rendered.replace("{param1}", trimmed);
    }

    Ok(rendered)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::load_embedded_catalog;
    use crate::protocol_recorder::{RecordedQuest, RecordedShop};

    #[test]
    fn embedded_lookup_and_packet_presets_parse_cleanly() {
        let lookup = embedded_lookup_index().expect("lookup-index.json");
        assert!(lookup.entries.len() >= 15);
        assert!(lookup.entries.iter().all(|e| !e.verified));

        let presets = embedded_packet_presets().expect("packet-presets.json");
        assert!(presets.presets.len() >= 6);
    }

    #[test]
    fn unified_lookup_merges_sources_and_upgrades_live_captures() {
        let catalog = load_embedded_catalog().expect("catalog");
        let extra = embedded_lookup_index().expect("extra");
        let mut recorded = ProtocolRecordLog::default();
        recorded.shops.insert(
            211,
            RecordedShop {
                shop_id: 211,
                name: "Undead Legion Merge".to_string(),
                location: "underworld".to_string(),
                items: BTreeMap::new(),
            },
        );
        recorded.quests.insert(
            5660,
            RecordedQuest {
                quest_id: 5660,
                name: "Void Highlord's Challenge".to_string(),
                slot: None,
                value: None,
            },
        );

        let unified = build_unified_lookup(&catalog, Some(extra), Some(&recorded));
        // Shop 763 from shops.json is LiveVerified.
        let s763 = unified
            .iter()
            .find(|e| e.kind == LookupKind::Shop && e.id == 763)
            .expect("shop 763");
        assert_eq!(s763.verification, LookupVerification::LiveVerified);

        // Shop 211 was Advisory in lookup-index.json, upgraded by live Protocol Recorder.
        let s211 = unified
            .iter()
            .find(|e| e.kind == LookupKind::Shop && e.id == 211)
            .expect("shop 211");
        assert_eq!(s211.verification, LookupVerification::LiveVerified);
        assert_eq!(s211.source_note, "protocol-recorder");

        // Quest 802 stays Advisory until recorded.
        let q802 = unified
            .iter()
            .find(|e| e.kind == LookupKind::Quest && e.id == 802)
            .expect("quest 802");
        assert_eq!(q802.verification, LookupVerification::Advisory);

        let filter = LookupFilter {
            kind: LookupKindFilter::Quests,
            verified_only: true,
            search: "5660".to_string(),
        };
        let filtered = filter_lookup_entries(&unified, &filter);
        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].id, 5660);
    }

    #[test]
    fn renders_packet_presets_and_rejects_injection_or_missing_room() {
        let presets = embedded_packet_presets().expect("presets");
        let load_shop = presets
            .presets
            .iter()
            .find(|p| p.id == "load-shop")
            .expect("load-shop");

        assert!(render_packet_preset(load_shop, None, "763").is_err());
        assert!(render_packet_preset(load_shop, Some(12345), "763%inject").is_err());
        assert_eq!(
            render_packet_preset(load_shop, Some(12345), "763").expect("valid packet"),
            "%xt%zm%loadShop%12345%763%"
        );
    }
}
