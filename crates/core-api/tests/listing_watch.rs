//! C-215 (fix list X52; C-170): a member whose listing exchange as the provider states it disagrees with core's listing
//! record is said on the alerts channel. Run with `cargo test -- --ignored`.
use core_api::listings;
use core_db::watch::{self, Settings};
use core_db::{listing, migrate, universe, work};
use serde_json::Value;
use test_support::Scratch;

const P: &str = "FREE_REPORT_64";

// Origin (real witness): Intrinio's security records of the 64 members as served on 2026-11-11 (the universe fixture,
// `GET /securities/{ticker}`): ARKK's states ARCX, before the provider restated it BATS on 2026-11-24 (P-25), against the
// open span BATS of core's record (the ARK 497 supplement, from 2025-03-31); PLTR's and WMT's state XNAS, their open spans
#[tokio::test]
#[ignore = "requires a disposable PostgreSQL server (VYREON_CORE_TEST_PG)"]
async fn a_statement_against_the_records_open_span_is_said() {
    let scratch = Scratch::new("listing_watch").await;
    let mut client = scratch.client().await;
    migrate::apply(&mut client, &migrate::embedded().unwrap()).await.unwrap();
    work::load_calendar(&mut client, &serde_json::from_str(test_support::CALENDAR).unwrap()).await.unwrap();
    let fixtures = test_support::fixtures();
    let doc = universe::read_responses(&fixtures.join("engine-v1-PROFILE.json"), &fixtures.join("intrinio-universe")).unwrap();
    universe::store(&mut client, &doc).await.unwrap();
    for m in doc["members"].as_array().unwrap() {
        let (asset, id) = (m["asset_key"].as_str().unwrap(), m["security_id"].as_str().unwrap());
        let record: Value = serde_json::from_slice(&std::fs::read(fixtures.join("intrinio-universe/security").join(format!("{asset}.json"))).unwrap()).unwrap();
        listing::put(&client, asset, id, Ok(listings::stated_mic(&record)), listings::open_span(asset).unwrap().as_deref()).await.unwrap();
    }
    let found = listing::found(&client).await.unwrap();
    let said: Vec<(&str, &str, &str)> = found.iter().map(|f| (f.kind, f.key.as_str(), f.summary.as_str())).collect();
    assert_eq!(said, [("LISTING_DISAGREES", "ARKK", "Listing exchange of ARKK: the provider states ARCX now, core's listing record BATS (its open span)")]);
    let s = Settings { profile: P.into(), deadlines_from: None, volume_bytes: None, deadline_hour: 20, daily: None, archive: None, refcheck_from: None, backup_days: None, spend: None, recompute: None, refcheck_rerun_hours: None, phase: None };
    let now = watch::now(&client).await.unwrap();
    let change = watch::check(&mut client, &s, &now).await.unwrap();
    assert!(change.opened.iter().any(|o| o.contains("Listing exchange of ARKK")), "{:?}", change.opened);
    scratch.drop().await;
}
