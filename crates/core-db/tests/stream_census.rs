//! C-150 (fix list X3): an M0 product stream's per-axis states, read as the census counts them.
use std::collections::BTreeMap;

// Origin (real witness): production's M0-IV-CHANGE of AAPL 2025-09-23 (revision 347, build 760a8760): 88 axes; the expiry
// before T (2025-09-19) NOT_APPLICABLE EXPIRED_BEFORE_T, their provider-IV slopes private; INSUFFICIENT_ELIGIBLE
// on 134 pieces, 42 of them in the provider-IV unit; the provider-IV total variance's NOT_APPLICABLE without a reason (D-082's
// mask) states nothing. Counted by an independent reading of the same events (Python, 2026-12-01).
#[test]
fn an_m0_streams_axes_are_counted_by_grain() {
    let events = std::fs::read(test_support::fixtures().join("m0-iv-change-AAPL-2025-09-23.events.gz")).unwrap();
    let said = core_db::stream_census::statements(flate2::read::GzDecoder::new(events.as_slice()), "2025-09-23", None).unwrap();
    let want: BTreeMap<(&str, String), i64> = [
        (("axis", "INSUFFICIENT_ELIGIBLE"), 92),
        (("axis_expiry", "EXPIRED_BEFORE_T"), 12),
        (("axis_private", "EXPIRED_BEFORE_T"), 2),
        (("axis_private", "INSUFFICIENT_ELIGIBLE"), 42),
    ]
    .into_iter()
    .map(|((g, r), n)| ((g, r.to_owned()), n))
    .collect();
    assert_eq!(said, want);
}

/// C-174 (fix list X19): M0-IV-CHANGE's NO_PRIOR_HISTORY on an expiry the provider first listed after T-5 is NOT APPLICABLE
/// by the kept chains' record of each session's delivered expiries; without T-5's own chain on record it stays ABSENT.
// Origin (real witness): production's M0-IV-CHANGE of SPY 2026-11-30 (revision 466, build 33eb278a): 112 NO_PRIOR_HISTORY
// pieces on 8 expiries; the droplet's retained SPY chains 2025-01-22..2026-11-30 list none of them by T-5 (2026-11-20):
// 2026-12-07 first on 11-23, 2027-01-08 on 11-25, 2027-05-28 and 2028-03-17 on 11-30. Expected counts from an independent
// reading of the same events and chains (Python, 2026-12-02).
#[tokio::test]
#[ignore = "requires a disposable PostgreSQL server (VYREON_CORE_TEST_PG)"]
async fn an_expiry_first_listed_after_the_reference_is_not_applicable() {
    use core_contract::sha256_hex;
    use core_db::{build, migrate, provider_capture, stream_census, universe, work};
    let scratch = test_support::Scratch::new("c174_expiries").await;
    let mut client = scratch.client().await;
    migrate::apply(&mut client, &migrate::embedded().unwrap()).await.unwrap();
    work::load_calendar(&mut client, &serde_json::from_str(test_support::CALENDAR).unwrap()).await.unwrap();
    let fixtures = test_support::fixtures();
    let doc = universe::read_responses(&fixtures.join("engine-v1-PROFILE.json"), &fixtures.join("intrinio-universe")).unwrap();
    universe::store(&mut client, &doc).await.unwrap();
    let b = build::register(&mut client, &test_support::slice::inventories().remove(0)).await.unwrap().engine_build;
    let seed = provider_capture::seed(&mut client, "FREE_REPORT_64", &b, "droplet-seed", 1.0).await.unwrap();
    let chains: serde_json::Value = serde_json::from_slice(&std::fs::read(fixtures.join("option-expiries-SPY-2025-01-22-2026-11-30.json")).unwrap()).unwrap();
    for (session, chain) in chains.as_object().unwrap() {
        let sha = sha256_hex(session.as_bytes());
        let expiries: Vec<String> = chain["delivered_native_expiries"].as_array().unwrap().iter().map(|e| e.as_str().unwrap().to_owned()).collect();
        client
            .execute(
                "INSERT INTO core.provider_capture (kind, session, asset_key, root, method, sha256, md5, bytes, endpoint, bucket, object_key, state,
                                                    requested_at, url_expires_at, kept_at, job_id, engine_build, worker, expiries)
                 VALUES ('option-eod', $1::text::date, 'SPY', 'SPY', 'INTRINIO-OPTION-EOD-STORED@3', $2, left($2, 32), 1, 'https://nyc3.digitaloceanspaces.com',
                         'vyreon-data', $3, 'KEPT', now(), now(), now(), $4, $5, 'droplet-seed', $6::text[]::date[])",
                &[session, &sha, &provider_capture::object_key("option-eod", session, "SPY", &sha), &seed.job_id, &b, &expiries],
            )
            .await
            .unwrap();
    }
    let events = std::fs::read(fixtures.join("m0-iv-change-SPY-2026-11-30.events.gz")).unwrap();
    let read = |listed: Option<&std::collections::BTreeSet<String>>| {
        core_db::stream_census::statements(flate2::read::GzDecoder::new(events.as_slice()), "2026-11-30", listed).unwrap()
    };
    let counts = |rows: &[(&'static str, &str, i64)]| -> BTreeMap<(&'static str, String), i64> { rows.iter().map(|(g, r, n)| ((*g, r.to_string()), *n)).collect() };
    let day = [("SPY".to_owned(), "2026-11-30".to_owned())];
    let listed = stream_census::listed_by_reference(&client, &day).await.unwrap();
    let common = [("axis_expiry", "EXPIRED_BEFORE_T", 60), ("axis_expiry", "EXPIRES_AT_THE_CLOSE", 14), ("axis_private", "EXPIRED_BEFORE_T", 10), ("axis_private", "EXPIRES_AT_THE_CLOSE", 2), ("axis_private", "NO_PRIOR_HISTORY", 16)];
    assert_eq!(read(listed.get(&day[0])), counts(&[common.as_slice(), &[("axis_expiry", "NO_PRIOR_HISTORY", 96)]].concat()));
    // without the record of T-5 (its chain not kept), the absence stays ABSENT
    client.execute("DELETE FROM core.provider_capture WHERE session = '2026-11-20'", &[]).await.unwrap();
    let listed = stream_census::listed_by_reference(&client, &day).await.unwrap();
    assert!(listed.is_empty());
    assert_eq!(read(None), counts(&[common.as_slice(), &[("axis", "NO_PRIOR_HISTORY", 96)]].concat()));
    drop(client);
    scratch.drop().await;
}
