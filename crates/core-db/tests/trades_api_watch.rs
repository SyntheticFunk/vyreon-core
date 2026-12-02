//! C-152 (fix list X11; engine D-682): a live session's tape caches without the trades API's record are said on the alerts
//! channel. Run with `cargo test -- --ignored`.
use core_db::tape::{self, Cache};
use core_db::watch::{self, Settings};
use core_db::{build, migrate, universe, work};
use serde_json::json;
use test_support::slice::inventories;
use test_support::{Scratch, TAPE_AAPL_2025_12_01, TAPE_METHOD_2025_12_01};

const P: &str = "FREE_REPORT_64";

// Origin (real witness): production's tape cache of TIP 2026-11-30, stored 2026-12-01 13:25:50 UTC while the trades API held
// the session, without its record (build 7587ce8d predates D-682); AAPL's cache of 2025-12-01, stored after the API dropped it
#[tokio::test]
#[ignore = "requires a disposable PostgreSQL server (VYREON_CORE_TEST_PG)"]
async fn a_live_sessions_tape_without_the_trades_api_record_is_said() {
    let scratch = Scratch::new("trades_api_watch").await;
    let mut client = scratch.client().await;
    migrate::apply(&mut client, &migrate::embedded().unwrap()).await.unwrap();
    work::load_calendar(&mut client, &serde_json::from_str(test_support::CALENDAR).unwrap()).await.unwrap();
    let fixtures = test_support::fixtures();
    let doc = universe::read_responses(&fixtures.join("engine-v1-PROFILE.json"), &fixtures.join("intrinio-universe")).unwrap();
    universe::store(&mut client, &doc).await.unwrap();
    // a build registered after the check came in: its tape jobs are expected to record the trades API
    let b = build::register(&mut client, &inventories()[0]).await.unwrap().engine_build;
    build::admit(&client, &b, &json!({"checklist": "trades api watch test"})).await.unwrap();
    let tip = std::fs::read(fixtures.join("tape-cache-TIP-2026-11-30.tar.gz")).unwrap();
    let method = "VYREON-REPLAY-CONSOLIDATED@16+h3-replay-reader/sha256:8fca5a0503f782bdb5c4e2a3631e7648";
    assert_eq!(tape::trades_api_of(&tip), Some("absent"));
    assert!(tape::put(&client, "TIP", "2026-11-30", method, &Cache::Body(tip), Some(&b)).await.unwrap());
    client
        .execute("UPDATE core.tape_cache SET stored_at = '2026-12-01 13:25:50.842255+00' WHERE asset_key = 'TIP' AND session = '2026-11-30'", &[])
        .await
        .unwrap();
    // stored now, long after the API dropped its session: judged, and said nothing of
    assert!(tape::put(&client, "AAPL", "2025-12-01", TAPE_METHOD_2025_12_01, &Cache::Body(TAPE_AAPL_2025_12_01.to_vec()), Some(&b)).await.unwrap());
    let found = tape::trades_api_found(&client, P).await.unwrap();
    let said: Vec<(&str, &str, &str)> = found.iter().map(|f| (f.kind, f.key.as_str(), f.summary.as_str())).collect();
    assert_eq!(
        said,
        [("TRADES_API_NOT_RECORDED", "day 2026-11-30", "Trades API not recorded for 1 of 1 assets' tape on Nov 30, 2026 (TIP); the API keeps that session until Dec 7, 2026")]
    );
    // the watch opens it on the alerts channel
    let s = Settings { profile: P.into(), deadlines_from: None, volume_bytes: None, deadline_hour: 20, daily: None, archive: None, refcheck_from: None, backup_days: None, spend: None, recompute: None, refcheck_rerun_hours: None, phase: None };
    let now = watch::now(&client).await.unwrap();
    let change = watch::check(&mut client, &s, &now).await.unwrap();
    assert!(change.opened.iter().any(|o| o.starts_with("Trades API not recorded for 1 of 1 assets' tape on Nov 30, 2026 (TIP)")), "{:?}", change.opened);
    scratch.drop().await;
}
