use grimforge_core::{
    AccountPreferences, BadgeCategory, BadgeClaimStatus, BoostMap, CharPageBadge, EquipmentSlot,
    ItemLocation, NormalizedItem, NormalizedSnapshot, embedded_book_of_lore, embedded_catalog,
    evaluate_book_of_lore,
};
use std::collections::HashMap;

fn make_item(name: &str, quantity: i64) -> NormalizedItem {
    NormalizedItem {
        item_id: 0,
        char_item_id: None,
        name: name.to_string(),
        slot: EquipmentSlot::Misc,
        item_type: "Item".to_string(),
        location: ItemLocation::Inventory,
        is_ac: true,
        is_member_only: false,
        is_equipped: false,
        quantity,
        max_stack: 1000,
        class_rank: None,
        class_points: None,
        enhanceable: false,
        enh_id: None,
        enh_level: None,
        enh_pattern_id: None,
        proc_id: None,
        boosts: BoostMap::default(),
        raw_meta: None,
    }
}

fn empty_snapshot() -> NormalizedSnapshot {
    NormalizedSnapshot {
        schema_version: 1,
        username: "tester".to_string(),
        captured_at: "2026-12-31T00:00:00Z".to_string(),
        level: Some(100),
        gold: Some(10_000_000),
        acs: Some(2_000),
        is_member: Some(true),
        created_at: Some("2010-01-01".to_string()),
        char_page_badges: Vec::new(),
        char_page_badge_details: Vec::new(),
        missing_sources: Vec::new(),
        items: Vec::new(),
        factions: Vec::new(),
    }
}

#[test]
fn embedded_book_of_lore_and_expanded_milestones_load_cleanly() {
    let bol = embedded_book_of_lore();
    assert!(!bol.badge_mappings.is_empty());
    assert!(!bol.bonus_packages.is_empty());
    assert!(!bol.valencia_codes.is_empty());
    assert_eq!(bol.free_ac_calendar.len(), 3);
    assert!(bol.farmable_badges.len() >= 25);

    let cat = embedded_catalog().expect("embedded catalog");
    let years: Vec<u16> = cat
        .milestones
        .years_played
        .iter()
        .map(|m| m.years)
        .collect();
    for expected in [6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18] {
        assert!(
            years.contains(&expected),
            "expected Year {expected} milestone in data/milestones.json"
        );
    }
}

#[test]
fn evaluates_badge_vault_claims_wioda_bonus_packages_valencia_and_honourable_hero() {
    let mut snap = empty_snapshot();
    snap.items = vec![
        make_item("Treasure Potion", 420),
        make_item("Infinity Titan", 1),
        make_item("Chrono ShadowSlayer", 1),
        make_item("Twilly's Wishbone", 1),
        make_item("Glacial Commander Armor", 1),
        make_item("Blinding Light of Destiny", 1),
    ];
    snap.char_page_badge_details = vec![
        CharPageBadge {
            title: "Chrono ShadowSlayer".to_string(),
            category: "HeroMart".to_string(),
            description: "2024 Calendar".to_string(),
        },
        CharPageBadge {
            title: "FireLord Summoner".to_string(),
            category: "Special Offer".to_string(),
            description: "Bonus Package".to_string(),
        },
        CharPageBadge {
            title: "Glacial Commander".to_string(),
            category: "Exclusive".to_string(),
            description: "You unlocked this badge by purchasing one of the Limited Quantity sets."
                .to_string(),
        },
        CharPageBadge {
            title: "Dreadspace".to_string(),
            category: "Exclusive".to_string(),
            description: "You unlocked this badge by purchasing one of the Limited Quantity sets."
                .to_string(),
        },
        CharPageBadge {
            title: "Artix Games Launcher Hero".to_string(),
            category: "Legendary".to_string(),
            description: "Battles through Lore on the Artix Games Launcher.".to_string(),
        },
        CharPageBadge {
            title: "Honourable Hero 2025".to_string(),
            category: "Support".to_string(),
            description: "Clean record in 2025".to_string(),
        },
        CharPageBadge {
            title: "12 Months Upgraded".to_string(),
            category: "Support".to_string(),
            description: "12 months of membership".to_string(),
        },
        CharPageBadge {
            title: "50k ACs Purchased".to_string(),
            category: "Support".to_string(),
            description: "Purchased 50,000 AdventureCoins".to_string(),
        },
    ];
    snap.char_page_badges = snap
        .char_page_badge_details
        .iter()
        .map(|b| b.title.clone())
        .collect();

    let mut prefs = AccountPreferences::for_username("tester");
    let report = evaluate_book_of_lore(&snap, &prefs, embedded_book_of_lore(), &HashMap::new());

    assert_eq!(report.total_badges, 8);
    // Unclaimed shop-bearing badges: FireLord Summoner + Dreadspace (LQS without owned item)
    assert_eq!(report.unclaimed_mapped_count, 2);
    // Claimed shop-bearing badges: Chrono ShadowSlayer + Glacial Commander (auto-detected via Glacial Commander Armor!)
    assert_eq!(report.claimed_mapped_count, 2);

    let css = report
        .badge_vault
        .iter()
        .find(|b| b.title == "Chrono ShadowSlayer")
        .expect("CSS badge");
    assert_eq!(css.category, BadgeCategory::HeroMart);
    assert_eq!(css.status, BadgeClaimStatus::Claimed);

    let firelord = report
        .badge_vault
        .iter()
        .find(|b| b.title == "FireLord Summoner")
        .expect("FireLord badge");
    assert_eq!(firelord.category, BadgeCategory::BonusPackage);
    assert_eq!(firelord.status, BadgeClaimStatus::Unclaimed);

    let glacial = report
        .badge_vault
        .iter()
        .find(|b| b.title == "Glacial Commander")
        .expect("Glacial Commander LQS badge");
    assert_eq!(glacial.category, BadgeCategory::Lqs);
    assert_eq!(glacial.status, BadgeClaimStatus::Claimed);

    let dreadspace = report
        .badge_vault
        .iter()
        .find(|b| b.title == "Dreadspace")
        .expect("Dreadspace LQS badge");
    assert_eq!(dreadspace.category, BadgeCategory::Lqs);
    assert_eq!(dreadspace.status, BadgeClaimStatus::Unclaimed);

    let launcher = report
        .badge_vault
        .iter()
        .find(|b| b.title == "Artix Games Launcher Hero")
        .expect("Artix Games Launcher Hero badge");
    assert_eq!(launcher.status, BadgeClaimStatus::BadgeOwned);

    // Farmable Non-Rare Badges: BLoD owned via item, NSoD missing
    let blod = report
        .farmable_badges
        .iter()
        .find(|b| b.id == "fb-blod")
        .expect("BLoD farmable badge");
    assert!(blod.owned);
    let nsod = report
        .farmable_badges
        .iter()
        .find(|b| b.id == "fb-nsod")
        .expect("NSoD farmable badge");
    assert!(!nsod.owned);

    // Wheel of Doom
    assert_eq!(report.wheel_of_doom.treasure_potions, 420);
    assert_eq!(report.wheel_of_doom.remaining, 580);
    assert!(!report.wheel_of_doom.ready_for_wioda);

    // Bonus Package Advisor: Infinity Titan & FireLord Summoner both covered (item / badge), next is Bank Pet!
    assert!(
        report
            .recommended_bonus_package
            .as_deref()
            .is_some_and(|n| n.contains("Bank Pet"))
    );

    // Valencia codes: W1shb0n3 detected via Twilly's Wishbone
    let wish = report
        .valencia_codes
        .iter()
        .find(|c| c.code == "W1shb0n3")
        .expect("W1shb0n3 code");
    assert!(wish.owned);

    // Honourable Hero & Membership/AC Milestones
    assert_eq!(report.honourable_hero.latest_year, Some(2025));
    assert_eq!(report.membership_ac_milestones.len(), 2);

    // Manual mark-claimed override turns FireLord Summoner into Claimed
    prefs.claimed_badges.push("FireLord Summoner".to_string());
    let report2 = evaluate_book_of_lore(&snap, &prefs, embedded_book_of_lore(), &HashMap::new());
    assert_eq!(report2.unclaimed_mapped_count, 1);
}
