//! Clean-room AQW community acronym directory (`data/acronyms.json`) and alias search helpers.
//!
//! Pure Rust module (zero UI, zero I/O): powers acronym-aware search across Hard-Farm
//! Calculator (`Audit`), Quest & Shop ID Lookup (`Tools`), and the live Codex glossary.

use crate::CoreError;
use crate::catalog::Provenance;
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

const ACRONYMS_JSON: &str = include_str!("../../data/acronyms.json");

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AcronymCategory {
    Class,
    Item,
    Ultra,
    Consumable,
    Term,
}

impl AcronymCategory {
    pub const ALL: [Self; 5] = [
        Self::Class,
        Self::Item,
        Self::Ultra,
        Self::Consumable,
        Self::Term,
    ];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Class => "Class",
            Self::Item => "Item",
            Self::Ultra => "Ultra",
            Self::Consumable => "Consumable",
            Self::Term => "Term",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AcronymEntry {
    pub code: String,
    pub expansion: String,
    pub category: AcronymCategory,
    #[serde(default)]
    pub note: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AcronymsCatalog {
    pub schema_version: u32,
    pub provenance: Provenance,
    pub entries: Vec<AcronymEntry>,
}

/// Parses and validates an `acronyms.json` payload.
pub fn parse_acronyms_catalog(raw: &str) -> Result<AcronymsCatalog, CoreError> {
    let cat: AcronymsCatalog =
        serde_json::from_str(raw).map_err(|source| CoreError::CatalogParse {
            name: "acronyms.json",
            source,
        })?;
    if cat.schema_version != 1 {
        return Err(CoreError::UnsupportedSchemaVersion {
            name: "acronyms.json",
            version: cat.schema_version,
        });
    }
    if cat.entries.is_empty() {
        return Err(CoreError::CatalogValidation(
            "acronyms.json must contain at least one entry".to_string(),
        ));
    }
    for entry in &cat.entries {
        if entry.code.trim().is_empty() || entry.expansion.trim().is_empty() {
            return Err(CoreError::CatalogValidation(
                "acronyms.json contains an entry with empty code or expansion".to_string(),
            ));
        }
    }
    Ok(cat)
}

/// Returns a process-wide cached reference to the embedded `data/acronyms.json` catalog.
pub fn embedded_acronyms() -> Result<&'static AcronymsCatalog, CoreError> {
    static CACHE: OnceLock<Result<AcronymsCatalog, String>> = OnceLock::new();
    match CACHE.get_or_init(|| parse_acronyms_catalog(ACRONYMS_JSON).map_err(|e| e.to_string())) {
        Ok(cat) => Ok(cat),
        Err(msg) => Err(CoreError::CatalogValidation(msg.clone())),
    }
}

/// Expands a user query with matching AQW acronym expansions (or acronym codes when typing an expansion).
#[must_use]
pub fn expand_query_terms(query: &str) -> Vec<String> {
    let trimmed = query.trim().to_ascii_lowercase();
    if trimmed.is_empty() {
        return Vec::new();
    }

    let mut terms = vec![trimmed.clone()];
    let Ok(catalog) = embedded_acronyms() else {
        return terms;
    };

    for entry in &catalog.entries {
        let code_l = entry.code.to_ascii_lowercase();
        let exp_l = entry.expansion.to_ascii_lowercase();
        if code_l == trimmed {
            if !terms.contains(&exp_l) {
                terms.push(exp_l);
            }
        } else if trimmed.len() >= 4 && exp_l.contains(&trimmed) && !terms.contains(&code_l) {
            terms.push(code_l);
        }
    }

    terms
}

/// Returns `true` if `query` is empty or any expanded acronym term appears in `haystack` (case-insensitive).
#[must_use]
pub fn matches_with_acronyms(query: &str, haystack: &str) -> bool {
    let terms = expand_query_terms(query);
    if terms.is_empty() {
        return true;
    }
    let hay_l = haystack.to_ascii_lowercase();
    terms.iter().any(|t| hay_l.contains(t.as_str()))
}

/// Searches the embedded AQW acronym directory by text query and optional category filter.
#[must_use]
pub fn search_acronyms(
    query: &str,
    category: Option<AcronymCategory>,
) -> Vec<&'static AcronymEntry> {
    let Ok(catalog) = embedded_acronyms() else {
        return Vec::new();
    };
    let q = query.trim().to_ascii_lowercase();
    catalog
        .entries
        .iter()
        .filter(|entry| {
            if let Some(cat) = category
                && entry.category != cat
            {
                return false;
            }
            if q.is_empty() {
                return true;
            }
            entry.code.to_ascii_lowercase().contains(&q)
                || entry.expansion.to_ascii_lowercase().contains(&q)
                || entry.note.to_ascii_lowercase().contains(&q)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn embedded_acronyms_catalog_is_valid_unique_and_comprehensive() {
        let cat = embedded_acronyms().expect("embedded acronyms.json parses cleanly");
        assert!(
            cat.entries.len() >= 110,
            "expected comprehensive acronym catalog, got {}",
            cat.entries.len()
        );
        let mut seen = HashSet::new();
        for e in &cat.entries {
            let key = e.code.to_ascii_lowercase();
            assert!(
                seen.insert(key),
                "duplicate acronym code '{}' in acronyms.json",
                e.code
            );
        }
    }

    #[test]
    fn matches_with_acronyms_expands_common_community_shorthand() {
        assert!(matches_with_acronyms("LR", "Legion Revenant (Fealty 1-3)"));
        assert!(matches_with_acronyms(
            "ENNH",
            "Enchanted Nulgath Nation House"
        ));
        assert!(matches_with_acronyms("SoE", "Spellcraft Scroll of Enrage"));
        assert!(matches_with_acronyms("CAv", "Chaos Avenger"));
        assert!(matches_with_acronyms("NSoD", "Necrotic Sword of Doom"));
        assert!(matches_with_acronyms("", "anything matches empty query"));
        assert!(!matches_with_acronyms("ZZZZNOTREAL", "Legion Revenant"));
    }
}
