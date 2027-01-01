use grimforge_core::catalog::{RawCatalogJson, parse_game_catalog};
use grimforge_core::{
    AccountPreferences, BotAdaptContext, NormalizeOptions, PlanEnhancementsInput,
    RawTelemetryBundle, SolveLoadoutsInput, compile_mission_spec, load_embedded_catalog,
    normalize_telemetry, plan_enhancements, solve_loadouts,
};
use serde_json::Value;

const VETERAN_FIXTURE: &str = include_str!("../../tests/fixtures/veteran-mid.raw.json");

#[test]
fn validates_all_tracked_data_json_catalogs_into_typed_game_catalog() {
    let catalog = load_embedded_catalog().expect("all embedded data/*.json must parse");

    assert_eq!(
        catalog.enhancements.patterns.get("9").map(String::as_str),
        Some("Lucky")
    );
    assert_eq!(
        catalog.enhancements.patterns.get("6").map(String::as_str),
        Some("Wizard")
    );
    assert_eq!(
        catalog.enhancements.patterns.get("2").map(String::as_str),
        Some("Fighter")
    );
    assert!(
        catalog
            .milestones
            .years_played
            .iter()
            .any(|m| m.years == 11)
    );
    assert!(
        catalog
            .classes
            .classes
            .iter()
            .any(|c| c.name == "ArchFiend")
    );
    assert!(
        catalog
            .classes
            .classes
            .iter()
            .any(|c| c.name == "Blaze Binder")
    );
    assert!(catalog.secrets.secrets.len() >= 5);
    assert!(catalog.ioda_picks.anti_regret_rules.len() >= 2);
    assert!(catalog.boost_ladder.dmg_all_ladder.len() >= 5);
    assert!(catalog.boost_ladder.racial_ladder.len() >= 5);
    assert!(
        catalog
            .factions
            .factions
            .iter()
            .any(|f| f.name == "Blacksmithing")
    );
    assert!(catalog.dailies_weeklies.tasks.len() >= 10);
    assert!(
        catalog
            .ultras
            .ultras
            .iter()
            .any(|u| u.id == "ultra-speaker")
    );
}

#[test]
fn validates_and_compiles_every_embedded_mission_spec() {
    let catalog = load_embedded_catalog().unwrap();
    assert_eq!(catalog.missions.len(), 26);

    let v: Value = serde_json::from_str(VETERAN_FIXTURE).unwrap();
    let bundle: RawTelemetryBundle = serde_json::from_value(v.clone()).unwrap();
    let snapshot = normalize_telemetry(
        &bundle,
        &NormalizeOptions {
            captured_at: v["capturedAt"].as_str().unwrap().to_string(),
            char_page_badges: v["charPageBadges"]
                .as_array()
                .unwrap()
                .iter()
                .filter_map(|x| x.as_str().map(ToOwned::to_owned))
                .collect(),
            char_page_badge_details: Vec::new(),
        },
    );
    let preferences = AccountPreferences::for_username("hero_alpha");
    let enhancement_plan = plan_enhancements(&PlanEnhancementsInput {
        snapshot: &snapshot,
        preferences: &preferences,
        catalog: &catalog,
        target_item_names: &[],
    });
    let loadouts = solve_loadouts(&SolveLoadoutsInput {
        snapshot: &snapshot,
        preferences: &preferences,
        catalog: &catalog,
        enhancement_plan: &enhancement_plan,
    });
    let ctx = BotAdaptContext {
        catalog: &catalog,
        snapshot: &snapshot,
        preferences: &preferences,
        loadouts: &loadouts,
        role: None,
        preset_key: None,
        class_override: None,
        combat_mode: None,
        auto_attach_boosts: true,
    };

    for mission in &catalog.missions {
        let compiled = compile_mission_spec(mission, &ctx)
            .unwrap_or_else(|e| panic!("mission '{}' failed to compile: {e}", mission.id));
        assert!(
            compiled.validation.valid,
            "mission '{}' produced invalid .gbot: {:?}",
            mission.id, compiled.validation.errors
        );
    }
}

#[test]
fn rejects_malformed_catalog_input_with_clear_error() {
    let err = parse_game_catalog(&RawCatalogJson {
        milestones: "{}",
        enhancements: "{}",
        classes: "{}",
        shops: "{}",
        secrets: "{}",
        ioda_picks: "{}",
        boost_ladder: "{}",
        factions: "{}",
        dailies_weeklies: "{}",
        ultras: "{}",
        drop_rates: "{}",
        prerequisites: "{}",
        missions: &[],
    })
    .expect_err("malformed catalog must error");

    assert!(err.to_string().contains("milestones.json"));
}
