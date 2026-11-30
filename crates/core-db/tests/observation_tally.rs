//! C-112 (plan line 5.2, reads 4.12.4): the watch's count tallies the recorded observations beside the withholdings.
//! The bodies are real and stand on their own sessions and objects: the engine's eng-s8 CDD-MACRO01 of SPY from the
//! macro captures core kept, 317 (2024-09-04: INDPRO's reference year and unit check recorded, the previous reading's
//! year and date absent, no earlier reading stating one) and 322 (2026-11-23: all four recorded), and the engine's
//! eng-s8 CDD-CAPVAL01 of TSM of 2026-11-27 (four observation coordinates recorded, the preferred equity as reported
//! absent). `test_support::MACRO_BODIES_D573`, `CAPVAL_TSM_2026_11_27`. Run with `cargo test -- --ignored`.
use core_db::{build, migrate, runview, universe, watch, work};
use serde_json::Value;
use test_support::Scratch;
use test_support::slice::inventories;
use tokio_postgres::Client;

const PROFILE: &str = "FREE_REPORT_64";

/// A published revision of `day` holding `body` as `object`'s `measurement`.
async fn store(client: &Client, build: &str, day: &str, measurement: &str, object: &str, text: &str) {
    let revision: i64 = client
        .query_one(
            "INSERT INTO vyreon.day_revision (represented_date, profile_id, profile_revision, engine_build, snapshot_cutoff, state, published_at, listed_members)
             VALUES ($1::text::date, $2, 'VYREON-RESEARCH-PROFILE-S64-3.0.0', $3, '2026-11-28T14:29:53Z', 'PUBLISHED', now(), $4) RETURNING revision_id",
            &[&day, &PROFILE, &build, &vec![object.to_owned()]],
        )
        .await
        .unwrap()
        .get(0);
    client
        .execute(
            "INSERT INTO vyreon.measurement (revision_id, measurement_id, object_id, represented_date, slot_state, science_version, method_version,
                                             body_sha256, body_text, body, receipt)
             VALUES ($1, $2, $3, $4::text::date, 'DELIVERED', 'as-published', 'as-published', $5, $6, $6::text::jsonb, '{}')",
            &[&revision, &measurement, &object, &day, &core_contract::sha256_hex(format!("{text}\n").as_bytes()), &text],
        )
        .await
        .unwrap();
}

// Origin (real witness): C-112 on real bodies on their own sessions: SPY's eng-s8 CDD-MACRO01 (captures 317, 322) and TSM's eng-s8 CDD-CAPVAL01 of 2026-11-27: observations tallied beside the withholdings
#[tokio::test]
#[ignore = "requires a disposable PostgreSQL server (VYREON_CORE_TEST_PG)"]
async fn recorded_observations_are_tallied_beside_the_withholdings() {
    let scratch = Scratch::new("observation_tally").await;
    let mut client = scratch.client().await;
    migrate::apply(&mut client, &migrate::embedded().unwrap()).await.unwrap();
    work::load_calendar(&mut client, &serde_json::from_str(test_support::CALENDAR).unwrap()).await.unwrap();
    let fixtures = test_support::fixtures();
    let doc = universe::read_responses(&fixtures.join("engine-v1-PROFILE.json"), &fixtures.join("intrinio-universe")).unwrap();
    universe::store(&mut client, &doc).await.unwrap();
    let b = build::register(&mut client, &inventories().remove(0)).await.unwrap().engine_build;
    client.query_one("SELECT vyreon.ensure_months('2024-09-01', '2026-11-30')", &[]).await.unwrap();
    let macro_bodies: Vec<Value> = serde_json::from_str(test_support::MACRO_BODIES_D573).unwrap();
    store(&client, &b, "2024-09-04", "CDD-MACRO01", "SPY", &macro_bodies[0]["body"].to_string()).await;
    store(&client, &b, "2026-11-23", "CDD-MACRO01", "SPY", &macro_bodies[1]["body"].to_string()).await;
    store(&client, &b, "2026-11-27", "CDD-CAPVAL01", "TSM", test_support::CAPVAL_TSM_2026_11_27.trim_end()).await;
    let now = watch::now(&client).await.unwrap();
    assert!(runview::count_uncounted(&mut client, PROFILE, &now, None).await.unwrap());
    let rows: Vec<(String, String, String, String, String, i32, Vec<String>)> = client
        .query(
            "SELECT d.represented_date::text, t.measurement_id, t.grain, t.state, t.reason, t.n, t.objects
             FROM core.observation_tally t JOIN vyreon.day_revision d USING (revision_id) ORDER BY 1, 2, 3, 4, 5",
            &[],
        )
        .await
        .unwrap()
        .iter()
        .map(|r| (r.get(0), r.get(1), r.get(2), r.get(3), r.get(4), r.get(5), r.get(6)))
        .collect();
    let row = |d: &str, m: &str, g: &str, s: &str, r: &str, n: i32, o: &str| (d.into(), m.into(), g.into(), s.into(), r.into(), n, vec![o.to_owned()]);
    assert_eq!(
        rows,
        [
            row("2024-09-04", "CDD-MACRO01", "role", "SUPPORTED", "", 2, "SPY"),
            row("2024-09-04", "CDD-MACRO01", "role", "WITHHELD", "MISSING_REQUIRED_INPUT", 2, "SPY"),
            row("2026-11-23", "CDD-MACRO01", "role", "SUPPORTED", "", 4, "SPY"),
            row("2026-11-27", "CDD-CAPVAL01", "coordinate", "SUPPORTED", "", 4, "TSM"),
            row("2026-11-27", "CDD-CAPVAL01", "coordinate", "WITHHELD", "MISSING_REQUIRED_INPUT", 1, "TSM"),
        ]
    );
    // the observations state nothing against coverage: none is in the withheld tally
    let withheld: i64 = client
        .query_one("SELECT count(*) FROM core.withheld_tally WHERE reason = 'MISSING_REQUIRED_INPUT' AND measurement_id IN ('CDD-MACRO01', 'CDD-CAPVAL01')", &[])
        .await
        .unwrap()
        .get(0);
    assert_eq!(withheld, 0);
    let (uncounted, tally) = core_db::census::observed_tally(&client, PROFILE, "2024-09-04", "2026-11-27").await.unwrap();
    // over the range, by measurement, grain, state and reason: CDD-MACRO01's recorded roles of both days first
    assert_eq!((uncounted, tally.len(), tally[0].measurement_id.as_str(), tally[0].count, tally[0].days), (0, 4, "CDD-MACRO01", 6, 2));
    drop(client);
    scratch.drop().await;
}
