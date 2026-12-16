//! Pure Live Protocol Recorder data model & verified JSON export (`OSS-21`).
//!
//! Ingests raw Flash JSON from `world.shopinfo`, `world.questTree`, and `world.myAvatar.items`
//! without panicking on partial/malformed payloads, deduplicates records by protocol ID, and
//! exports structured `verified: true` live-dump JSON snippets for catalog verification.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

/// A single item observed inside `world.shopinfo.items`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecordedShopItem {
    pub item_id: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shop_item_id: Option<u32>,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enh_id: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enh_pattern_id: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proc_id: Option<u32>,
    pub is_ac: bool,
    pub cost: i64,
}

/// A shop observed from `world.shopinfo`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecordedShop {
    pub shop_id: u32,
    pub name: String,
    pub location: String,
    pub items: BTreeMap<u32, RecordedShopItem>,
}

/// A quest observed from `world.questTree`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecordedQuest {
    pub quest_id: u32,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slot: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<i32>,
}

/// An enhancement/proc signature observed directly on an item in `world.myAvatar.items`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecordedItemEnhancement {
    pub item_id: u32,
    pub name: String,
    pub slot: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enh_id: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enh_pattern_id: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proc_id: Option<u32>,
    pub enh_level: u16,
}

/// Export envelope carrying live-dump provenance metadata.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProtocolDumpProvenance {
    pub verified: bool,
    pub source: String,
    pub verified_at: String,
}

/// Deduplicated in-session protocol capture log.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProtocolRecordLog {
    pub shops: BTreeMap<u32, RecordedShop>,
    pub quests: BTreeMap<u32, RecordedQuest>,
    pub item_enhancements: BTreeMap<u32, RecordedItemEnhancement>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct VerifiedProtocolExport<'a> {
    schema_version: u32,
    provenance: ProtocolDumpProvenance,
    shops: &'a BTreeMap<u32, RecordedShop>,
    quests: &'a BTreeMap<u32, RecordedQuest>,
    item_enhancements: &'a BTreeMap<u32, RecordedItemEnhancement>,
}

impl ProtocolRecordLog {
    /// Total distinct shops, quests, and enhanced items recorded so far.
    #[must_use]
    pub fn total_entries(&self) -> usize {
        self.shops.len() + self.quests.len() + self.item_enhancements.len()
    }

    /// Clears all recorded entries.
    pub fn clear(&mut self) {
        self.shops.clear();
        self.quests.clear();
        self.item_enhancements.clear();
    }

    /// Ingests raw JSON from `world.shopinfo`. Returns number of new or updated shop items recorded.
    pub fn ingest_shopinfo_json(&mut self, raw: &str) -> usize {
        let Ok(value) = serde_json::from_str::<Value>(raw) else {
            return 0;
        };
        let Some(obj) = value.as_object() else {
            return 0;
        };
        let Some(shop_id) = read_u32(obj.get("ShopID").or_else(|| obj.get("shopID"))) else {
            return 0;
        };
        if shop_id == 0 {
            return 0;
        }

        let name = read_string(obj.get("sName")).unwrap_or_else(|| format!("Shop #{shop_id}"));
        let location = read_string(obj.get("Location")).unwrap_or_default();

        let shop = self.shops.entry(shop_id).or_insert_with(|| RecordedShop {
            shop_id,
            name: name.clone(),
            location: location.clone(),
            items: BTreeMap::new(),
        });
        if !name.is_empty() {
            shop.name = name;
        }
        if !location.is_empty() {
            shop.location = location;
        }

        let Some(items) = obj.get("items").and_then(Value::as_array) else {
            return 0;
        };

        let mut newly_added = 0usize;
        for entry in items {
            let Some(item_obj) = entry.as_object() else {
                continue;
            };
            let Some(item_id) = read_u32(item_obj.get("ItemID").or_else(|| item_obj.get("id")))
            else {
                continue;
            };
            if item_id == 0 {
                continue;
            }
            let record = RecordedShopItem {
                item_id,
                shop_item_id: read_nonzero_u32(item_obj.get("ShopItemID")),
                name: read_string(item_obj.get("sName"))
                    .unwrap_or_else(|| format!("Item #{item_id}")),
                enh_id: read_nonzero_u32(item_obj.get("EnhID")),
                enh_pattern_id: read_nonzero_u32(item_obj.get("EnhPatternID")),
                proc_id: read_nonzero_u32(item_obj.get("ProcID")),
                is_ac: read_bool(item_obj.get("bCoins")),
                cost: read_i64(item_obj.get("iCost")).unwrap_or(0),
            };
            if shop.items.get(&item_id) != Some(&record) {
                shop.items.insert(item_id, record);
                newly_added += 1;
            }
        }
        newly_added
    }

    /// Ingests raw JSON from `world.questTree`. Returns number of new or updated quests recorded.
    pub fn ingest_quest_tree_json(&mut self, raw: &str) -> usize {
        let Ok(value) = serde_json::from_str::<Value>(raw) else {
            return 0;
        };
        let Some(map) = value.as_object() else {
            return 0;
        };

        let mut newly_added = 0usize;
        for (key, entry) in map {
            let Some(q_obj) = entry.as_object() else {
                continue;
            };
            let quest_id = read_u32(q_obj.get("QuestID"))
                .or_else(|| key.trim().parse::<u32>().ok())
                .unwrap_or(0);
            if quest_id == 0 {
                continue;
            }
            let record = RecordedQuest {
                quest_id,
                name: read_string(q_obj.get("sName"))
                    .unwrap_or_else(|| format!("Quest #{quest_id}")),
                slot: read_i32(q_obj.get("iSlot")),
                value: read_i32(q_obj.get("iValue")),
            };
            if self.quests.get(&quest_id) != Some(&record) {
                self.quests.insert(quest_id, record);
                newly_added += 1;
            }
        }
        newly_added
    }

    /// Ingests raw JSON from `world.myAvatar.items`, recording any item carrying `ProcID` or
    /// `EnhPatternID` / `EnhID` so already-equipped Forge/Awe signatures are captured.
    pub fn ingest_avatar_items_json(&mut self, raw: &str) -> usize {
        let Ok(value) = serde_json::from_str::<Value>(raw) else {
            return 0;
        };
        let Some(items) = value.as_array() else {
            return 0;
        };

        let mut newly_added = 0usize;
        for entry in items {
            let Some(obj) = entry.as_object() else {
                continue;
            };
            let enh_pattern_id = read_nonzero_u32(obj.get("EnhPatternID"));
            let proc_id = read_nonzero_u32(obj.get("ProcID"));
            let enh_id = read_nonzero_u32(obj.get("EnhID"));
            if enh_pattern_id.is_none() && proc_id.is_none() && enh_id.is_none() {
                continue;
            }
            let Some(item_id) = read_u32(obj.get("ItemID")) else {
                continue;
            };
            if item_id == 0 {
                continue;
            }
            let record = RecordedItemEnhancement {
                item_id,
                name: read_string(obj.get("sName")).unwrap_or_else(|| format!("Item #{item_id}")),
                slot: read_string(obj.get("sES")).unwrap_or_default(),
                enh_id,
                enh_pattern_id,
                proc_id,
                enh_level: read_u32(obj.get("EnhLvl"))
                    .unwrap_or(0)
                    .min(u32::from(u16::MAX)) as u16,
            };
            if self.item_enhancements.get(&item_id) != Some(&record) {
                self.item_enhancements.insert(item_id, record);
                newly_added += 1;
            }
        }
        newly_added
    }

    /// Exports all captured records as a pretty-printed `verified: true` live-dump JSON snippet.
    #[must_use]
    pub fn export_verified_json(&self, verified_at: &str) -> String {
        let envelope = VerifiedProtocolExport {
            schema_version: 1,
            provenance: ProtocolDumpProvenance {
                verified: true,
                source: "live-dump".to_string(),
                verified_at: verified_at.to_string(),
            },
            shops: &self.shops,
            quests: &self.quests,
            item_enhancements: &self.item_enhancements,
        };
        serde_json::to_string_pretty(&envelope).unwrap_or_else(|_| "{}".to_string())
    }
}

fn read_string(v: Option<&Value>) -> Option<String> {
    v.and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string)
}

fn read_u32(v: Option<&Value>) -> Option<u32> {
    let val = v?;
    if let Some(n) = val.as_u64() {
        u32::try_from(n).ok()
    } else if let Some(n) = val.as_i64() {
        u32::try_from(n).ok()
    } else if let Some(s) = val.as_str() {
        s.trim().parse::<u32>().ok()
    } else {
        None
    }
}

fn read_nonzero_u32(v: Option<&Value>) -> Option<u32> {
    read_u32(v).filter(|&n| n > 0)
}

fn read_i32(v: Option<&Value>) -> Option<i32> {
    let val = v?;
    if let Some(n) = val.as_i64() {
        i32::try_from(n).ok()
    } else if let Some(s) = val.as_str() {
        s.trim().parse::<i32>().ok()
    } else {
        None
    }
}

fn read_i64(v: Option<&Value>) -> Option<i64> {
    let val = v?;
    if let Some(n) = val.as_i64() {
        Some(n)
    } else if let Some(s) = val.as_str() {
        s.trim().parse::<i64>().ok()
    } else {
        None
    }
}

fn read_bool(v: Option<&Value>) -> bool {
    match v {
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_i64().unwrap_or(0) != 0,
        Some(Value::String(s)) => {
            let t = s.trim();
            t == "1" || t.eq_ignore_ascii_case("true")
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ingests_shop_quest_and_avatar_enhancements_and_exports_verified_json() {
        let mut log = ProtocolRecordLog::default();

        let shop_raw = r#"{
            "ShopID": "2142",
            "sName": "Forge Weapon Enhancements",
            "Location": "forge",
            "items": [
                { "ItemID": 70001, "ShopItemID": 41001, "sName": "Valiance", "EnhID": 55, "EnhPatternID": 9, "ProcID": 8, "bCoins": 1, "iCost": 50000 }
            ]
        }"#;
        let quest_raw = r#"{
            "8736": { "QuestID": 8736, "sName": "For Science!", "iSlot": 12, "iValue": 4 }
        }"#;
        let items_raw = r#"[
            { "ItemID": 1234, "sName": "Exalted Apotheosis", "sES": "Weapon", "EnhID": 55, "EnhPatternID": 9, "ProcID": 8, "EnhLvl": 100 },
            { "ItemID": 9999, "sName": "Gold Boost", "sES": "None", "EnhLvl": 0 }
        ]"#;

        assert_eq!(log.ingest_shopinfo_json(shop_raw), 1);
        assert_eq!(log.ingest_shopinfo_json(shop_raw), 0); // deduplicated
        assert_eq!(log.ingest_quest_tree_json(quest_raw), 1);
        assert_eq!(log.ingest_avatar_items_json(items_raw), 1);

        assert_eq!(log.shops.len(), 1);
        assert_eq!(log.quests.len(), 1);
        assert_eq!(log.item_enhancements.len(), 1);
        assert_eq!(log.item_enhancements[&1234].proc_id, Some(8));

        let exported = log.export_verified_json("2026-12-16");
        assert!(exported.contains("\"verified\": true"));
        assert!(exported.contains("\"source\": \"live-dump\""));
        assert!(exported.contains("\"Valiance\""));
        assert!(exported.contains("\"For Science!\""));
    }

    #[test]
    fn malformed_or_null_flash_json_never_panics() {
        let mut log = ProtocolRecordLog::default();
        assert_eq!(log.ingest_shopinfo_json("null"), 0);
        assert_eq!(log.ingest_shopinfo_json("{broken"), 0);
        assert_eq!(log.ingest_quest_tree_json("undefined"), 0);
        assert_eq!(log.ingest_avatar_items_json("[]"), 0);
        assert_eq!(log.total_entries(), 0);
    }
}
