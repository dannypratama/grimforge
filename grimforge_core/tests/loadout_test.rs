use grimforge_core::{
    AccountPreferences, GearReadiness, GearSlot, NormalizeOptions, PlanEnhancementsInput,
    PresetKey, RawTelemetryBundle, RoleKey, SolveLoadoutsInput, load_embedded_catalog,
    normalize_telemetry, plan_enhancements, render_lua_manifest, solve_loadouts,
};
use serde_json::{Value, json};

const VETERAN_FIXTURE: &str = include_str!("../../tests/fixtures/veteran-mid.raw.json");

fn solve_veteran() -> grimforge_core::LoadoutBundle {
    let catalog = load_embedded_catalog().unwrap();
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
    let mut preferences = AccountPreferences::for_username("hero_alpha");
    preferences.pinned_items = vec![
        "Sir Ver Bank Pet".to_string(),
        "Bright Paragon Pet".to_string(),
    ];
    let enhancement_plan = plan_enhancements(&PlanEnhancementsInput {
        snapshot: &snapshot,
        preferences: &preferences,
        catalog: &catalog,
        target_item_names: &[],
    });
    solve_loadouts(&SolveLoadoutsInput {
        snapshot: &snapshot,
        preferences: &preferences,
        catalog: &catalog,
        enhancement_plan: &enhancement_plan,
    })
}

#[test]
fn computes_multiplicative_dmgall_x_racial_stacks_across_inv_and_bank() {
    let bundle = solve_veteran();

    let undead = &bundle.presets[&PresetKey::Undead];
    assert_eq!(undead.class_name, None);
    assert_eq!(
        undead.slots[&GearSlot::Weapon].name,
        "Blinding Light of Destiny"
    );
    assert_eq!(undead.slots[&GearSlot::Armor].name, "Almost Visible Ninja");
    assert!((undead.effective_multipliers.damage - 1.8375).abs() < 1e-4);

    let chaos = &bundle.presets[&PresetKey::Chaos];
    assert_eq!(chaos.slots[&GearSlot::Weapon].name, "Burning Blade");
    assert_eq!(chaos.slots[&GearSlot::Armor].name, "Chaos Lord Alteon");
    assert!((chaos.effective_multipliers.damage - 1.38).abs() < 1e-4);

    let exp_cp = &bundle.presets[&PresetKey::ExpCp];
    assert_eq!(exp_cp.slots[&GearSlot::Armor].name, "Armor of Awe");
    assert_eq!(exp_cp.slots[&GearSlot::Weapon].name, "Burning Blade");
    assert_eq!(exp_cp.effective_multipliers.exp, 1.25);
    assert_eq!(exp_cp.effective_multipliers.cp, 1.25);
    assert_eq!(exp_cp.effective_multipliers.damage, 1.15);
}

#[test]
fn selects_best_boost_gear_with_prepare_and_equip_readiness() {
    let bundle = solve_veteran();

    // Prepare & Equip: Dragonkin preset now selects Beleen's DragonBlade (+75% Dragonkin)
    // even though it is EnhLvl 1 in Bank, marking it NeedsAutoEnhance instead of blocking it!
    let dragonkin = &bundle.presets[&PresetKey::Dragonkin];
    let weapon = &dragonkin.slots[&GearSlot::Weapon];
    assert_eq!(weapon.name, "Beleen's DragonBlade");
    assert!(matches!(
        weapon.readiness,
        GearReadiness::NeedsAutoEnhance {
            shop_id: 639,
            target_level: 92,
            ..
        }
    ));

    // Ready items keep GearReadiness::Ready.
    let undead_weapon = &bundle.presets[&PresetKey::Undead].slots[&GearSlot::Weapon];
    assert_eq!(undead_weapon.readiness, GearReadiness::Ready);

    assert_eq!(
        bundle.needs_enhancement_first[0].name,
        "Beleen's DragonBlade"
    );
    assert!(bundle.needs_enhancement_first[0].verified);
    assert!(
        bundle
            .needs_enhancement_first
            .iter()
            .any(|c| c.name == "DoomMage Helmet")
    );
}

#[test]
fn builds_role_presets_and_enforces_ac_only_protection_policy() {
    let bundle = solve_veteran();

    assert_eq!(
        bundle.role_presets[&RoleKey::Farm].class_name.as_deref(),
        Some("ArchFiend")
    );
    assert_eq!(
        bundle.role_presets[&RoleKey::Solo].class_name.as_deref(),
        Some("Void Highlord")
    );
    assert_eq!(
        bundle.role_presets[&RoleKey::Support].class_name.as_deref(),
        Some("ArchPaladin")
    );

    let protected = &bundle.protection_policy.protected_items;
    assert!(protected.contains(&"ArchFiend".to_string()));
    assert!(protected.contains(&"Void Highlord".to_string()));
    assert!(protected.contains(&"Sir Ver Bank Pet".to_string()));
    assert!(protected.contains(&"Bright Paragon Pet".to_string()));
    assert!(protected.contains(&"XP Boost! (1 hr)".to_string()));

    let auto_bank = &bundle.protection_policy.auto_bank_candidates;
    assert!(!auto_bank.contains(&"Spirit Orb".to_string()));
    assert!(auto_bank.contains(&"Random Cosmetic Cape".to_string()));
}

#[test]
fn renders_deterministic_properly_escaped_lua_54_loadout_manifest() {
    let bundle = solve_veteran();
    let lua = render_lua_manifest(&bundle);

    assert!(lua.contains("return {"));
    assert!(lua.contains("username = \"hero_alpha\""));
    assert!(lua.contains("[\"undead\"] = {"));
    assert!(lua.contains("Weapon = \"Blinding Light of Destiny\""));
    assert!(lua.contains("co = \"Almost Visible Ninja\""));
    assert!(lua.contains("[\"farm\"] = {"));
    assert!(lua.contains("className = \"ArchFiend\""));
    assert!(lua.contains("[\"Random Cosmetic Cape\"] = true"));
    assert!(lua.contains("autoEnhanceReady = true"));
}

#[test]
fn filters_member_only_gear_for_non_member_accounts_and_preserves_banked_51_dmgall() {
    let catalog = load_embedded_catalog().unwrap();
    let mut inv_items = Vec::new();
    // 10 different inventory weapons with minor racial/resource boosts (would evict Bank weapon under naive .take(8))
    for i in 0..10 {
        inv_items.push(json!({
            "ItemID": 1000 + i,
            "sName": format!("Inv Sword {i}"),
            "sES": "Weapon",
            "sType": "Sword",
            "sMeta": format!("Undead:1.{:02},exp:1.{:02}", 10 + i, 25 - i),
            "bCoins": 1,
            "bEquip": i == 0,
            "bUpg": 0,
            "iQty": 1,
            "iStk": 1,
            "EnhLvl": 100,
            "EnhPatternID": 9
        }));
    }
    // Member-only +75% dmgAll weapon (must be skipped for F2P / expired member)
    inv_items.push(json!({
        "ItemID": 2001,
        "sName": "Legend Exclusive Blade",
        "sES": "Weapon",
        "sType": "Sword",
        "sMeta": "dmgAll:1.75",
        "bCoins": 1,
        "bEquip": 0,
        "bUpg": 1,
        "iQty": 1,
        "iStk": 1,
        "EnhLvl": 100,
        "EnhPatternID": 9
    }));
    // Banked +51% dmgAll weapon (must survive Pareto pruning)
    let bank_items = vec![json!({
        "ItemID": 3001,
        "sName": "Necrotic Sword of Doom",
        "sES": "Weapon",
        "sType": "Sword",
        "sMeta": "dmgAll:1.51",
        "bCoins": 1,
        "bEquip": 0,
        "bUpg": 0,
        "iQty": 1,
        "iStk": 1,
        "EnhLvl": 100,
        "EnhPatternID": 9
    })];

    let raw = json!({
        "username": "hero_f2p",
        "objData": { "intLevel": 100, "iUpgDays": 0 },
        "factions": [],
        "inventory": inv_items,
        "bank": bank_items,
        "house": []
    });
    let bundle: RawTelemetryBundle = serde_json::from_value(raw).unwrap();
    let snapshot = normalize_telemetry(
        &bundle,
        &NormalizeOptions {
            captured_at: "2026-12-15T00:00:00Z".to_string(),
            char_page_badges: Vec::new(),
            char_page_badge_details: Vec::new(),
        },
    );
    assert_eq!(snapshot.is_member, Some(false));

    let preferences = AccountPreferences::for_username("hero_f2p");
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

    let all_weapon = &loadouts.presets[&PresetKey::All].slots[&GearSlot::Weapon];
    assert_eq!(all_weapon.name, "Necrotic Sword of Doom");
    assert_eq!(
        loadouts.presets[&PresetKey::All]
            .effective_multipliers
            .dmg_all,
        1.51
    );

    let bag = grimforge_core::compute_bag_breakdown(&snapshot, &loadouts.protection_policy);
    assert_eq!(
        bag.total_inventory,
        snapshot
            .items
            .iter()
            .filter(|i| i.location == grimforge_core::ItemLocation::Inventory)
            .count()
    );
    // Every AC bankable candidate must strictly be AC and unequipped in Inventory.
    for cand in &bag.ac_bankable_candidates {
        let item = snapshot.items.iter().find(|i| &i.name == cand).unwrap();
        assert!(item.is_ac);
        assert!(!item.is_equipped);
        assert_eq!(item.location, grimforge_core::ItemLocation::Inventory);
    }
}
