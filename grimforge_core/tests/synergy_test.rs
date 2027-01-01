use grimforge_core::{
    NormalizeOptions, NormalizedSnapshot, PartyRole, RawTelemetryBundle, load_embedded_catalog,
    normalize_telemetry, plan_synergy, render_synergy_markdown,
};
use serde_json::{Map, Value, json};

fn make_account_snapshot(username: &str, level: u16, class_names: &[&str]) -> NormalizedSnapshot {
    let obj_data: Map<String, Value> = serde_json::from_value(json!({
        "strUsername": username,
        "intLevel": level,
        "intGold": 100000,
        "intCoins": 500
    }))
    .unwrap();
    let factions: Vec<Map<String, Value>> = vec![
        serde_json::from_value(json!({
            "FactionID": 46,
            "sName": "Blacksmithing",
            "iRank": 4,
            "iRep": 15000
        }))
        .unwrap(),
    ];
    let inventory: Vec<Map<String, Value>> = class_names
        .iter()
        .enumerate()
        .map(|(idx, &name)| {
            serde_json::from_value(json!({
                "ItemID": 50000 + idx,
                "CharItemID": 800000 + idx,
                "sName": name,
                "sES": "ar",
                "sType": "Class",
                "bCoins": true,
                "bEquip": idx == 0,
                "bBank": false,
                "iQty": 302500,
                "iStk": 302500,
                "EnhLvl": level,
                "EnhPatternID": 9
            }))
            .unwrap()
        })
        .collect();

    normalize_telemetry(
        &RawTelemetryBundle {
            username: username.to_string(),
            obj_data: Some(obj_data),
            factions: Some(factions),
            inventory: Some(inventory),
            bank: Some(Vec::new()),
            house: Some(Vec::new()),
        },
        &NormalizeOptions {
            captured_at: "2026-12-15T00:00:00Z".to_string(),
            char_page_badges: Vec::new(),
            char_page_badge_details: Vec::new(),
        },
    )
}

#[test]
fn assigns_complementary_roles_tracks_ultra_quartet_and_builds_maid_configs() {
    let catalog = load_embedded_catalog().unwrap();
    let acc1 = make_account_snapshot(
        "hero_main",
        100,
        &[
            "Void Highlord",
            "ArchPaladin",
            "StoneCrusher",
            "LightCaster",
        ],
    );
    let acc2 = make_account_snapshot(
        "hero_alt",
        85,
        &["Lord of Order", "ArchPaladin", "Master Ranger"],
    );
    let acc3 = make_account_snapshot("hero_third", 90, &["StoneCrusher", "Blaze Binder"]);

    let plan = plan_synergy(&[acc1, acc2, acc3], &catalog).expect("plan_synergy succeeds");

    assert_eq!(plan.leader, "hero_main");
    assert_eq!(plan.assignments.len(), 3);

    let a1 = plan
        .assignments
        .iter()
        .find(|a| a.username == "hero_main")
        .unwrap();
    let a2 = plan
        .assignments
        .iter()
        .find(|a| a.username == "hero_alt")
        .unwrap();
    let a3 = plan
        .assignments
        .iter()
        .find(|a| a.username == "hero_third")
        .unwrap();

    assert_eq!(a1.party_role, PartyRole::LeaderDps);
    assert_eq!(a1.assigned_class.as_deref(), Some("Void Highlord"));
    assert_eq!(a2.party_role, PartyRole::FollowerSupport);
    assert_eq!(a2.assigned_class.as_deref(), Some("Lord of Order"));
    assert_eq!(a3.party_role, PartyRole::FollowerSupport);
    assert_eq!(a3.assigned_class.as_deref(), Some("StoneCrusher"));

    assert!(
        plan.ultra_quartet
            .covered
            .contains(&"Lord of Order".to_string())
    );
    assert!(
        plan.ultra_quartet
            .covered
            .contains(&"ArchPaladin".to_string())
    );
    assert!(
        plan.ultra_quartet
            .covered
            .contains(&"StoneCrusher".to_string())
    );
    assert_eq!(
        plan.ultra_quartet.missing_team_wide,
        vec!["Legion Revenant"]
    );

    assert_eq!(plan.maid_configs.len(), 2);
    let alt_maid = plan
        .maid_configs
        .iter()
        .find(|m| m.username == "hero_alt")
        .unwrap();
    assert_eq!(alt_maid.config.Target, "hero_main");
    assert!(alt_maid.config.PartyCmd);
    assert!(alt_maid.config.AntiCounter);
    assert_eq!(alt_maid.config.SkillList, "1,2,3,4");

    let md = render_synergy_markdown(&plan);
    assert!(md.contains("# Multi-Account Synergy Plan"));
    assert!(md.contains("hero_main"));
    assert!(md.contains("hero_alt"));
    assert!(md.contains("Lord of Order"));
    assert!(md.contains("Legion Revenant"));
}

#[test]
fn returns_clear_error_when_fewer_than_2_accounts_provided() {
    let catalog = load_embedded_catalog().unwrap();
    let acc1 = make_account_snapshot("hero_solo", 92, &["Void Highlord"]);
    let err = plan_synergy(&[acc1], &catalog).expect_err("must reject < 2 accounts");
    assert!(err.to_string().to_ascii_lowercase().contains("at least 2"));
}
