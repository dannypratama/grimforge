use grimforge_core::{
    AccountPreferences, AuditInput, NormalizeOptions, PlanEnhancementsInput, RawTelemetryBundle,
    SolveLoadoutsInput, TelemetrySource, audit_account, load_embedded_catalog, normalize_telemetry,
    plan_enhancements, render_audit_markdown, solve_loadouts,
};
use serde_json::Value;

const VETERAN_FIXTURE: &str = include_str!("../../tests/fixtures/veteran-mid.raw.json");
const PARTIAL_FIXTURE: &str = include_str!("../../tests/fixtures/partial-telemetry.raw.json");

fn run_audit(raw_json: &str) -> grimforge_core::AuditReport {
    let catalog = load_embedded_catalog().unwrap();
    let v: Value = serde_json::from_str(raw_json).unwrap();
    let bundle: RawTelemetryBundle = serde_json::from_value(v.clone()).unwrap();
    let snapshot = normalize_telemetry(
        &bundle,
        &NormalizeOptions {
            captured_at: v["capturedAt"].as_str().unwrap().to_string(),
            char_page_badges: v["charPageBadges"]
                .as_array()
                .map(|a| {
                    a.iter()
                        .filter_map(|x| x.as_str().map(ToOwned::to_owned))
                        .collect()
                })
                .unwrap_or_default(),
        },
    );
    let preferences = AccountPreferences::for_username(bundle.username);
    let enhancements = plan_enhancements(&PlanEnhancementsInput {
        snapshot: &snapshot,
        preferences: &preferences,
        catalog: &catalog,
        target_item_names: &[],
    });
    let loadouts = solve_loadouts(&SolveLoadoutsInput {
        snapshot: &snapshot,
        preferences: &preferences,
        catalog: &catalog,
        enhancement_plan: &enhancements,
    });
    audit_account(&AuditInput {
        snapshot: &snapshot,
        previous_snapshot: None,
        preferences: &preferences,
        catalog: &catalog,
        loadouts: &loadouts,
        enhancements: &enhancements,
    })
}

#[test]
fn audits_book_of_lore_milestones_missing_meta_classes_and_filters_secrets_and_ioda_picks() {
    let report = run_audit(VETERAN_FIXTURE);

    assert_eq!(report.estimated_years_played, Some(11));
    assert!(report.unclaimed_milestones.iter().any(|m| m.years == 11));

    let owned_names: Vec<&str> = report
        .owned_meta_classes
        .iter()
        .map(|c| c.name.as_str())
        .collect();
    assert!(owned_names.contains(&"ArchFiend"));
    assert!(owned_names.contains(&"Void Highlord"));

    let missing_names: Vec<&str> = report
        .missing_core_classes
        .iter()
        .map(|c| c.name.as_str())
        .collect();
    assert!(missing_names.contains(&"Lord of Order"));
    assert!(missing_names.contains(&"Legion Revenant"));

    let secret_ids: Vec<&str> = report
        .applicable_secrets
        .iter()
        .map(|s| s.id.as_str())
        .collect();
    assert!(secret_ids.contains(&"bol-11y-free-dmgall"));
    assert!(secret_ids.contains(&"bboa-30-dmgall"));
    assert!(secret_ids.contains(&"ultra-consumables-prep"));
    assert!(!secret_ids.contains(&"legion-120ac-trick"));
    assert!(!secret_ids.contains(&"nsod-variants-multi-forge"));

    let ioda_names: Vec<&str> = report
        .ioda_advice
        .filtered_picks
        .iter()
        .map(|p| p.name.as_str())
        .collect();
    assert!(!ioda_names.contains(&"Bright Paragon Pet"));
    assert!(ioda_names.contains(&"10k AC Rare Collection Chests"));

    let md = render_audit_markdown(&report);
    assert!(md.contains("# Account Audit — `hero_alpha`"));
    assert!(md.contains("11 Years Played"));
    assert!(md.contains("Enhancement Advisor"));
    assert!(md.contains("Beleen's DragonBlade"));
    assert!(md.contains("Account-Aware Secrets"));
    assert!(md.contains("IoDA Strategy"));
}

#[test]
fn infers_account_age_from_upholder_badge_on_partial_telemetry_and_surfaces_pending_warning() {
    let report = run_audit(PARTIAL_FIXTURE);

    assert_eq!(report.estimated_years_played, Some(11));
    assert_eq!(
        report.missing_sources,
        vec![
            TelemetrySource::Objdata,
            TelemetrySource::Factions,
            TelemetrySource::House,
        ]
    );

    let secret_ids: Vec<&str> = report
        .applicable_secrets
        .iter()
        .map(|s| s.id.as_str())
        .collect();
    assert!(secret_ids.contains(&"bol-11y-free-dmgall"));
    assert!(secret_ids.contains(&"legion-120ac-trick"));
    assert!(!secret_ids.contains(&"ultra-consumables-prep"));

    let md = render_audit_markdown(&report);
    assert!(md.contains("Pending Telemetry"));
}

#[test]
fn detects_years_played_from_live_badge_us_date_as3_date_and_milestone_items() {
    use grimforge_core::YearsSource;

    // 1. Live CharPage "15 Years Played" badge without dCreated or Upholder
    let badge_json = r#"{
        "username": "f2p_vet",
        "capturedAt": "2026-12-15T00:00:00Z",
        "charPageBadges": ["15 Years Played", "Blade of Awe"],
        "objData": { "intLevel": 90 },
        "inventory": []
    }"#;
    let r1 = run_audit(badge_json);
    assert_eq!(r1.estimated_years_played, Some(15));
    assert_eq!(r1.years_source, YearsSource::YearsPlayedBadge);
    assert!(r1.unclaimed_milestones.iter().any(|m| m.years == 15));
    assert!(r1.unclaimed_milestones.iter().any(|m| m.years == 11));

    // 2. US date format dCreated ("6/10/2015 12:00:00 PM")
    let us_date_json = r#"{
        "username": "us_date_acc",
        "capturedAt": "2026-12-15T00:00:00Z",
        "charPageBadges": [],
        "objData": { "intLevel": 85, "dCreated": "6/10/2015 12:00:00 PM" },
        "inventory": []
    }"#;
    let r2 = run_audit(us_date_json);
    assert_eq!(r2.estimated_years_played, Some(11));
    assert_eq!(r2.years_source, YearsSource::DCreated);

    // 3. AS3 Date.toString() format ("Wed Jun 10 12:00:00 GMT+0000 2015")
    let as3_date_json = r#"{
        "username": "as3_date_acc",
        "capturedAt": "2026-12-15T00:00:00Z",
        "charPageBadges": [],
        "objData": { "intLevel": 85, "dCreated": "Wed Jun 10 12:00:00 GMT+0000 2015" },
        "inventory": []
    }"#;
    let r3 = run_audit(as3_date_json);
    assert_eq!(r3.estimated_years_played, Some(11));
    assert_eq!(r3.years_source, YearsSource::DCreated);

    // 4. Double-space Upholder badge ("7th  Upholder")
    let dbl_space_json = r#"{
        "username": "upholder_space",
        "capturedAt": "2026-12-15T00:00:00Z",
        "charPageBadges": ["7th  Upholder"],
        "objData": { "intLevel": 80 },
        "inventory": []
    }"#;
    let r4 = run_audit(dbl_space_json);
    assert_eq!(r4.estimated_years_played, Some(11));
    assert_eq!(r4.years_source, YearsSource::UpholderBadge);

    // 5. Offline Book of Lore item fallback (owning HighSeas Commander => >= 10 years)
    let item_fallback_json = r#"{
        "username": "offline_vet",
        "capturedAt": "2026-12-15T00:00:00Z",
        "charPageBadges": [],
        "objData": { "intLevel": 80 },
        "inventory": [
            { "ItemID": 1, "sName": "HighSeas Commander", "sES": "ar", "sType": "Class", "bCoins": true, "iQty": 1 }
        ]
    }"#;
    let r5 = run_audit(item_fallback_json);
    assert_eq!(r5.estimated_years_played, Some(10));
    assert_eq!(r5.years_source, YearsSource::MilestoneItem);
}
