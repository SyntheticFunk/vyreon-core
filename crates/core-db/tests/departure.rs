//! C-117 (plan line 5.13) and C-114 (engine D-577 4.0.5), on real bodies on their own sessions and objects:
//! - the engine's eng-s9 PCR-UACT-I01 of every asset on 2024-07-09, 2024-07-17 and 2024-09-18 (`vyreon-cli
//!   frozen_tape_day` on the first build's frozen tape caches, `evidence/phase1-rebuild/4.2/built-bodies/`, plan line
//!   4.2.4b's BUILT): every bin present on the two July days, and on 2024-09-18, the day the replay files start at
//!   13:53 ET, 8 of 26 bins on every asset (`test_support::UACT_BODIES_ENG_S9`);
//! - the engine's real FAILED company body (AAPL's CDD-FND01 of 2022-06-13, CONTROL_FAILED, from a real capture of
//!   2026-11-17; the engine's `h5-company` containment fixture, eb3fafbd) (`test_support::FND01_AAPL_CONTROL_FAILED`).
//! Run with `cargo test -- --ignored`.
use core_db::{build, coverage, departure, migrate, runview, universe, watch, work};
use serde_json::Value;
use std::collections::BTreeMap;
use std::io::BufRead;
use test_support::Scratch;
use test_support::slice::inventories;
use tokio_postgres::Client;

const PROFILE: &str = "FREE_REPORT_64";

async fn ready(test: &str) -> (Scratch, Client, String) {
    let scratch = Scratch::new(test).await;
    let mut client = scratch.client().await;
    migrate::apply(&mut client, &migrate::embedded().unwrap()).await.unwrap();
    work::load_calendar(&mut client, &serde_json::from_str(test_support::CALENDAR).unwrap()).await.unwrap();
    let fixtures = test_support::fixtures();
    let doc = universe::read_responses(&fixtures.join("engine-v1-PROFILE.json"), &fixtures.join("intrinio-universe")).unwrap();
    universe::store(&mut client, &doc).await.unwrap();
    let b = build::register(&mut client, &inventories().remove(0)).await.unwrap().engine_build;
    client.query_one("SELECT vyreon.ensure_months('2022-06-01', '2024-09-30')", &[]).await.unwrap();
    (scratch, client, b)
}

/// One published base revision of `day` holding `(measurement, object, body)` each as published.
async fn store(client: &Client, build: &str, day: &str, rows: &[(String, String, String)]) {
    let listed: Vec<String> = rows.iter().map(|r| r.1.clone()).collect();
    let revision: i64 = client
        .query_one(
            "INSERT INTO vyreon.day_revision (represented_date, profile_id, profile_revision, engine_build, snapshot_cutoff, state, published_at, listed_members)
             VALUES ($1::text::date, $2, 'VYREON-RESEARCH-PROFILE-S64-3.0.0', $3, '2026-11-28T14:29:53Z', 'PUBLISHED', now(), $4) RETURNING revision_id",
            &[&day, &PROFILE, &build, &listed],
        )
        .await
        .unwrap()
        .get(0);
    for (measurement, object, text) in rows {
        client
            .execute(
                "INSERT INTO vyreon.measurement (revision_id, measurement_id, object_id, represented_date, slot_state, science_version, method_version,
                                                 body_sha256, body_text, body, receipt)
                 VALUES ($1, $2, $3, $4::text::date, 'DELIVERED', 'as-published', 'as-published', $5, $6, $6::text::jsonb, '{}')",
                &[&revision, measurement, object, &day, &core_contract::sha256_hex(format!("{text}\n").as_bytes()), text],
            )
            .await
            .unwrap();
    }
}

// Origin (real witness): the engine's eng-s9 PCR-UACT-I01 bodies of every asset on 2024-07-09, 2024-07-17 and 2024-09-18 on their own sessions (replay files start 13:53 ET on 2024-09-18: 8 of 26 bins) (C-117)
#[tokio::test]
#[ignore = "requires a disposable PostgreSQL server (VYREON_CORE_TEST_PG)"]
async fn a_late_starting_tape_day_is_said_and_its_assets_depart_from_their_record() {
    let (scratch, mut client, b) = ready("departure_tape_bins").await;
    let gz = flate2::read::GzDecoder::new(test_support::UACT_BODIES_ENG_S9);
    let mut days: BTreeMap<String, Vec<(String, String, String)>> = BTreeMap::new();
    for line in std::io::BufReader::new(gz).lines() {
        let v: Value = serde_json::from_str(&line.unwrap()).unwrap();
        let s = |k: &str| v[k].as_str().unwrap().to_owned();
        days.entry(s("represented_date")).or_default().push((s("measurement_id"), s("object_id"), s("body_text")));
    }
    for (day, rows) in &days {
        store(&client, &b, day, rows).await;
    }
    let now = watch::now(&client).await.unwrap();
    assert!(runview::count_uncounted(&mut client, PROFILE, &now, None).await.unwrap());
    let n: i64 = client.query_one("SELECT count(*) FROM core.tape_bins", &[]).await.unwrap().get(0);
    assert_eq!(n, 190);
    let (day, bins) = departure::bins(&client, PROFILE).await.unwrap().unwrap();
    assert_eq!(day, "2024-09-18");
    assert_eq!(
        departure::bins_line(&day, &bins).unwrap(),
        "Tape bins, Sep 18, 2024: every scheduled bin on 0 of 64 assets; fewest 8 of 26 (64 assets); capture ratio median 0.303, lowest UNG 0.156; \
         63 assets missing more bins than on any session of their own record; 45 assets with a capture ratio below its control limit"
    );
    // ETHA has no record (listed 2024-07-23): not judged
    assert!(bins.iter().any(|b| b.object_id == "ETHA" && b.record_sessions == 0 && !b.departs()));
    let found = departure::bins_found(&client, PROFILE).await.unwrap();
    assert_eq!(found.len(), 2);
    // C-117 amended (SPC, the Shewhart 3-sigma limit on median and 1.4826 x MAD of its own record): 45 of the 63
    // assets with a record fall below their limit on the late-starting day (AAPL 0.312 against 0.555)
    assert_eq!(found[1].kind, "TAPE_CAPTURE_LOW");
    assert!(found[1].summary.starts_with("Tape capture ratio below its control limit on Sep 18, 2024: 45 of 64 assets (AAPL 0.312 (its limit 0.555 over 2 sessions);"), "{}", found[1].summary);
    assert_eq!((found[0].kind, found[0].key.as_str()), ("TAPE_BINS_DEPARTED", "day 2024-09-18"));
    assert!(
        found[0].summary.starts_with(
            "Tape bins missing beyond their own record on Sep 18, 2024: 63 of 64 assets (AAPL 8 of 26 bins present (its record: at most 0 missing over 2 sessions, capture ratio 0.312);"
        ),
        "{}",
        found[0].summary
    );
    // the digest carries the line
    let lines = runview::run_block(&mut client, PROFILE, &now).await;
    assert!(lines.iter().any(|l| l.starts_with("Tape bins, Sep 18, 2024: ")), "{lines:?}");
    drop(client);
    scratch.drop().await;
}

// Origin (real witness): the engine's real FAILED body AAPL CDD-FND01 2022-06-13 (CONTROL_FAILED, real capture of 2026-11-17) on its own session: an engine fault, never an absence (C-114)
#[tokio::test]
#[ignore = "requires a disposable PostgreSQL server (VYREON_CORE_TEST_PG)"]
async fn a_failed_control_is_an_engine_fault() {
    let (scratch, mut client, b) = ready("departure_control_failed").await;
    let text = test_support::FND01_AAPL_CONTROL_FAILED.trim_end().to_owned();
    store(&client, &b, "2022-06-13", &[("CDD-FND01".into(), "AAPL".into(), text)]).await;
    let now = watch::now(&client).await.unwrap();
    assert!(runview::count_uncounted(&mut client, PROFILE, &now, None).await.unwrap());
    let card = coverage::scorecard(&client, PROFILE, None, None).await.unwrap();
    let s = card.sensors.iter().find(|s| s.measurement_id == "CDD-FND01").unwrap();
    // withheld whole for CONTROL_FAILED and on its 79 coordinates: one reading, an engine fault, never an absence
    assert_eq!((s.readings, s.complete, s.engine_fault, s.absent, s.reason.as_deref()), (1, 0, 1, 0, Some("CONTROL_FAILED")));
    drop(client);
    scratch.drop().await;
}
