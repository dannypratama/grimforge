use grimforge_core::{
    AccountPreferences, EnhanceableSlot, EnhancementOverride, EnhancementTier, NormalizeOptions,
    PlanEnhancementsInput, RawTelemetryBundle, load_embedded_catalog, normalize_telemetry,
    plan_enhancements,
};
use serde_json::Value;

const VETERAN_FIXTURE: &str = include_str!("../../tests/fixtures/veteran-mid.raw.json");
const PARTIAL_FIXTURE: &str = include_str!("../../tests/fixtures/partial-telemetry.raw.json");

fn load_snapshot(raw_json: &str) -> grimforge_core::NormalizedSnapshot {
    let v: Value = serde_json::from_str(raw_json).unwrap();
    let bundle: RawTelemetryBundle = serde_json::from_value(v.clone()).unwrap();
    let opts = NormalizeOptions {
        captured_at: v["capturedAt"].as_str().unwrap().to_string(),
        char_page_badges: v["charPageBadges"]
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|x| x.as_str().map(ToOwned::to_owned))
                    .collect()
            })
            .unwrap_or_default(),
        char_page_badge_details: Vec::new(),
    };
    normalize_telemetry(&bundle, &opts)
}

#[test]
fn audits_all_4_enhanceable_slots_ignores_armor_and_pet_and_recommends_unlocked_awe_standard() {
    let catalog = load_embedded_catalog().unwrap();
    let snapshot = load_snapshot(VETERAN_FIXTURE);
    let preferences = AccountPreferences::for_username("hero_alpha");

    let plan = plan_enhancements(&PlanEnhancementsInput {
        snapshot: &snapshot,
        preferences: &preferences,
        catalog: &catalog,
        target_item_names: &[],
    });

    assert_eq!(plan.active_class.as_deref(), Some("ArchFiend"));
    assert_eq!(plan.reference_level, 92);
    assert!(plan.awe_unlocked);

    assert!(!plan.steps.iter().any(|s| s.item_name == "Armor of Awe"));
    assert!(!plan.steps.iter().any(|s| s.item_name == "Sir Ver Bank Pet"));

    let class_step = plan
        .steps
        .iter()
        .find(|s| s.slot == EnhanceableSlot::Class && s.item_name == "ArchFiend")
        .expect("ArchFiend step");
    assert_eq!(class_step.current_pattern, "Wizard");
    assert_eq!(class_step.current_level, 68);
    assert_eq!(class_step.target_enhancement, "Lucky");
    assert_eq!(class_step.target_tier, EnhancementTier::Standard);
    assert_eq!(class_step.target_level, 92);
    assert!(class_step.needs_level_upgrade);
    assert!(class_step.needs_pattern_change);
    assert_eq!(class_step.shop_id, Some(763));
    assert!(class_step.verified);

    let weapon_step = plan
        .steps
        .iter()
        .find(|s| s.slot == EnhanceableSlot::Weapon && s.item_name == "Blinding Light of Destiny")
        .expect("BLoD step");
    assert_eq!(weapon_step.target_enhancement, "Health Vamp");
    assert_eq!(weapon_step.target_tier, EnhancementTier::Awe);
    assert!(weapon_step.needs_pattern_change);

    let helm_step = plan
        .steps
        .iter()
        .find(|s| s.slot == EnhanceableSlot::Helm)
        .expect("Helm step");
    assert_eq!(helm_step.target_enhancement, "Lucky");
    assert!(helm_step.needs_pattern_change);

    assert!(
        plan.locked_forge_upgrades
            .iter()
            .any(|u| u.enhancement == "Vim")
    );
    assert!(
        plan.locked_forge_upgrades
            .iter()
            .any(|u| u.enhancement == "Vainglory")
    );
    assert!(
        plan.locked_forge_upgrades
            .iter()
            .any(|u| u.enhancement == "Valiance")
    );
}

#[test]
fn upgrades_recommendations_automatically_when_forge_enhancements_are_unlocked() {
    let catalog = load_embedded_catalog().unwrap();
    let snapshot = load_snapshot(VETERAN_FIXTURE);
    let mut preferences = AccountPreferences::for_username("hero_alpha");
    preferences.unlocked_forge = vec![
        "Vim".to_string(),
        "Vainglory".to_string(),
        "Valiance".to_string(),
    ];

    let plan = plan_enhancements(&PlanEnhancementsInput {
        snapshot: &snapshot,
        preferences: &preferences,
        catalog: &catalog,
        target_item_names: &[],
    });

    let weapon_step = plan
        .steps
        .iter()
        .find(|s| s.slot == EnhanceableSlot::Weapon)
        .unwrap();
    let helm_step = plan
        .steps
        .iter()
        .find(|s| s.slot == EnhanceableSlot::Helm)
        .unwrap();
    let cape_step = plan
        .steps
        .iter()
        .find(|s| s.slot == EnhanceableSlot::Cape)
        .unwrap();

    assert_eq!(weapon_step.target_enhancement, "Valiance");
    assert_eq!(weapon_step.target_tier, EnhancementTier::Forge);
    assert_eq!(helm_step.target_enhancement, "Vim");
    assert_eq!(helm_step.target_tier, EnhancementTier::Forge);
    assert_eq!(cape_step.target_enhancement, "Vainglory");
    assert_eq!(cape_step.target_tier, EnhancementTier::Forge);
}

#[test]
fn respects_enhancement_overrides_so_applied_awe_forge_gear_is_not_flagged() {
    let catalog = load_embedded_catalog().unwrap();
    let snapshot = load_snapshot(VETERAN_FIXTURE);
    let mut preferences = AccountPreferences::for_username("hero_alpha");
    preferences.enhancement_overrides.insert(
        "Blinding Light of Destiny".to_string(),
        EnhancementOverride {
            pattern: None,
            special: Some("Health Vamp".to_string()),
        },
    );

    let plan = plan_enhancements(&PlanEnhancementsInput {
        snapshot: &snapshot,
        preferences: &preferences,
        catalog: &catalog,
        target_item_names: &[],
    });

    let weapon_step = plan
        .steps
        .iter()
        .find(|s| s.item_name == "Blinding Light of Destiny")
        .unwrap();
    assert!(!weapon_step.needs_pattern_change);
    assert!(!weapon_step.needs_level_upgrade);
}

#[test]
fn falls_back_to_standard_weapon_enhancement_when_blade_of_awe_is_locked() {
    let catalog = load_embedded_catalog().unwrap();
    let snapshot = load_snapshot(PARTIAL_FIXTURE);
    let preferences = AccountPreferences::for_username("hero_partial");

    let plan = plan_enhancements(&PlanEnhancementsInput {
        snapshot: &snapshot,
        preferences: &preferences,
        catalog: &catalog,
        target_item_names: &[],
    });

    assert!(!plan.awe_unlocked);
    assert!(plan.level_estimated);
    assert_eq!(plan.reference_level, 65);
    let weapon_step = plan
        .steps
        .iter()
        .find(|s| s.slot == EnhanceableSlot::Weapon)
        .unwrap();
    assert_eq!(weapon_step.target_enhancement, "Lucky");
    assert_eq!(weapon_step.target_tier, EnhancementTier::Standard);
}

#[test]
fn detects_proc_id_awe_enhancement_and_matches_overrides_case_insensitively() {
    let mut catalog = load_embedded_catalog().unwrap();
    // Inject a synthetic test mapping (live catalog intentionally leaves unverified ProcIDs empty).
    catalog
        .enhancements
        .proc_ids
        .insert("999".to_string(), "Health Vamp".to_string());

    let mut snapshot = load_snapshot(VETERAN_FIXTURE);
    for item in &mut snapshot.items {
        if item.name == "Blinding Light of Destiny" {
            item.proc_id = Some(999);
        }
    }

    let mut preferences = AccountPreferences::for_username("hero_alpha");
    preferences.enhancement_overrides.insert(
        "archfiend".to_string(),
        EnhancementOverride {
            pattern: Some("Lucky".to_string()),
            special: None,
        },
    );

    let plan = plan_enhancements(&PlanEnhancementsInput {
        snapshot: &snapshot,
        preferences: &preferences,
        catalog: &catalog,
        target_item_names: &[],
    });

    let weapon_step = plan
        .steps
        .iter()
        .find(|s| s.item_name == "Blinding Light of Destiny")
        .unwrap();
    assert_eq!(weapon_step.current_special.as_deref(), Some("Health Vamp"));
    assert!(!weapon_step.needs_pattern_change);

    let class_step = plan
        .steps
        .iter()
        .find(|s| s.item_name == "ArchFiend")
        .unwrap();
    assert_eq!(class_step.current_pattern, "Lucky");
    assert!(!class_step.needs_pattern_change);
}

#[test]
fn combat_mode_switches_recipes_dynamically_for_multi_role_classes() {
    let catalog = load_embedded_catalog().unwrap();
    let mut snapshot = load_snapshot(VETERAN_FIXTURE);
    for item in &mut snapshot.items {
        if item.name == "ArchFiend" {
            item.is_equipped = false;
        }
        if item.name == "ArchPaladin" {
            item.is_equipped = true;
        }
    }

    let mut prefs_solo = AccountPreferences::for_username("hero_alpha");
    prefs_solo.combat_mode = grimforge_core::CombatMode::Solo;
    let solo_plan = plan_enhancements(&PlanEnhancementsInput {
        snapshot: &snapshot,
        preferences: &prefs_solo,
        catalog: &catalog,
        target_item_names: &[],
    });
    assert_eq!(solo_plan.recipe_id, "physical_lucky");

    let mut prefs_ultra = AccountPreferences::for_username("hero_alpha");
    prefs_ultra.combat_mode = grimforge_core::CombatMode::Ultra;
    let ultra_plan = plan_enhancements(&PlanEnhancementsInput {
        snapshot: &snapshot,
        preferences: &prefs_ultra,
        catalog: &catalog,
        target_item_names: &[],
    });
    assert_eq!(ultra_plan.recipe_id, "ultra_support_lucky");
    let ultra_weapon = ultra_plan
        .steps
        .iter()
        .find(|s| s.slot == EnhanceableSlot::Weapon)
        .unwrap();
    assert_eq!(ultra_weapon.target_enhancement, "Awe Blast");
}

#[test]
fn level_below_50_uses_legacy_lucky_shop_147_and_gates_unverified_standard() {
    let catalog = load_embedded_catalog().unwrap();
    let mut snapshot = load_snapshot(VETERAN_FIXTURE);
    snapshot.level = Some(35);

    let prefs = AccountPreferences::for_username("hero_low");
    let plan = plan_enhancements(&PlanEnhancementsInput {
        snapshot: &snapshot,
        preferences: &prefs,
        catalog: &catalog,
        target_item_names: &[],
    });

    let class_step = plan
        .steps
        .iter()
        .find(|s| s.slot == EnhanceableSlot::Class)
        .unwrap();
    assert_eq!(class_step.target_enhancement, "Lucky");
    assert_eq!(class_step.shop_id, Some(147));
    assert!(class_step.verified);

    // Below Lv 50 must not try to use Lv 50+ Awe/Forge targets.
    let weapon_step = plan
        .steps
        .iter()
        .find(|s| s.slot == EnhanceableSlot::Weapon)
        .unwrap();
    assert_eq!(weapon_step.target_tier, EnhancementTier::Standard);
    assert_eq!(weapon_step.shop_id, Some(147));
}

#[test]
fn forge_protection_guard_never_overwrites_forge_gear_with_standard_or_awe() {
    let catalog = load_embedded_catalog().unwrap();
    let snapshot = load_snapshot(VETERAN_FIXTURE);

    let mut prefs = AccountPreferences::for_username("hero_alpha");
    // Player has Valiance equipped on BLoD, even though unlocked_forge list is empty.
    prefs.enhancement_overrides.insert(
        "Blinding Light of Destiny".to_string(),
        EnhancementOverride {
            pattern: None,
            special: Some("Valiance".to_string()),
        },
    );

    let plan = plan_enhancements(&PlanEnhancementsInput {
        snapshot: &snapshot,
        preferences: &prefs,
        catalog: &catalog,
        target_item_names: &[],
    });

    let weapon_step = plan
        .steps
        .iter()
        .find(|s| s.item_name == "Blinding Light of Destiny")
        .unwrap();
    assert!(weapon_step.protected_forge);
    assert!(!weapon_step.needs_pattern_change);
    assert!(!weapon_step.needs_level_upgrade);
    assert!(!weapon_step.verified);
    assert_eq!(weapon_step.shop_id, None);
    assert!(weapon_step.reason.contains("Forge Protection Guard"));
}
