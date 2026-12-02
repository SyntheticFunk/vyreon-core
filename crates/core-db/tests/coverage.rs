//! Coverage counted by complete readings (C-103, `coverage::scorecard`) and what core's counts read from real bodies:
//! observations (C-104), FIELD's private column (C-105, C-121), a filer's regime (C-120) and conditional roles (C-121) and the
//! roles whose reason is undefined on the day (C-205).
//! The bodies are real and frozen, each named at its test. What a test arranges is which session a real body is stored
//! under (core's counts read a body's stated withholdings, never its date), the slice's base revision of 2025-12-10
//! (AAPL, four sensors, nothing withheld) published as that session. Run with `cargo test -- --ignored`.
use core_db::coverage::{self, Scorecard};
use core_db::publish::publish_file;
use core_db::watch;
use core_db::{build, migrate, runview, universe, work};
use serde_json::Value;
use test_support::slice::{BASE, bundle, inventories, parts};
use test_support::Scratch;
use tokio_postgres::Client;

const PROFILE: &str = "FREE_REPORT_64";

/// A migrated database with the calendar, the universe and the slice's builds; returns the base build.
async fn ready(test: &str) -> (Scratch, Client, String) {
    let scratch = Scratch::new(test).await;
    let mut client = scratch.client().await;
    migrate::apply(&mut client, &migrate::embedded().unwrap()).await.unwrap();
    work::load_calendar(&mut client, &serde_json::from_str(test_support::CALENDAR).unwrap()).await.unwrap();
    let fixtures = test_support::fixtures();
    let doc = universe::read_responses(&fixtures.join("engine-v1-PROFILE.json"), &fixtures.join("intrinio-universe")).unwrap();
    universe::store(&mut client, &doc).await.unwrap();
    let mut builds = Vec::new();
    for inventory in inventories() {
        builds.push(build::register(&mut client, &inventory).await.unwrap().engine_build);
    }
    client.query_one("SELECT vyreon.ensure_months('2025-12-01', '2025-12-31')", &[]).await.unwrap();
    (scratch, client, builds.remove(0))
}

/// The slice's real base revision of 2025-12-10 published as the base revision of `day`.
async fn publish(client: &mut Client, test: &str, day: &str) {
    let (mut h, sc, f) = parts(BASE);
    h.represented_date = day.into();
    let path = bundle(&format!("coverage-{test}-{day}"), &h, &sc, &f);
    publish_file(client, &path).await.unwrap();
    std::fs::remove_file(&path).unwrap();
}

/// Stores a real body as `measurement`'s slot of each of `objects` in `day`'s published base revision.
async fn store(client: &Client, day: &str, measurement: &str, body: &str, objects: &[String]) {
    let json: Value = serde_json::from_str(body).unwrap();
    let n = client
        .execute(
            "INSERT INTO vyreon.measurement (revision_id, measurement_id, object_id, represented_date, slot_state, science_version, method_version,
                                             body_sha256, body_text, body, receipt)
             SELECT d.revision_id, $2, o, d.represented_date, 'DELIVERED', 'as-published', 'as-published', $3, $4, $5::text::jsonb, '{}'
             FROM vyreon.day_revision d, unnest($6::text[]) o
             WHERE d.represented_date = $1::text::date AND d.base_revision IS NULL AND d.state = 'PUBLISHED'",
            &[&day, &measurement, &core_contract::sha256_hex(format!("{body}\n").as_bytes()), &body, &json.to_string(), &objects],
        )
        .await
        .unwrap();
    assert_eq!(n as usize, objects.len(), "{day} {measurement}");
}

/// Counts what every published revision withholds (the watch's own count, C-097) and reads which sensors went
/// dark, as the watch's minute does after its posts; returns the database's now.
async fn count(client: &mut Client) -> String {
    let now = watch::now(client).await.unwrap();
    assert!(runview::count_uncounted(client, PROFILE, &now, None).await.unwrap());
    coverage::refresh_dark(client, PROFILE, &now).await.unwrap();
    now
}

fn lines(card: &Scorecard) -> Vec<String> {
    card.sensors.iter().map(coverage::sensor_line).collect()
}

// Origin (real witness): PCR-UACT-I01 of SPY 2025-04-11 as engine eng-s5 computes it from that day's frozen tape cache (test_support::UACT_OBSERVATION_BODIES_2025_04_11, "as published"), C-104
/// C-104 (engine D-570, plan line 4.12.4; its assertion's B6 and D5). PCR-UACT-I01's real stored body of SPY
/// 2025-04-11 (`test_support::UACT_OBSERVATION_BODIES_2025_04_11`, "as published", the engine's), on its own session
/// and object: its three day-volume figures are observations, which state nothing, so the reading is complete and
/// nothing is tallied. 4.12.6: the variants that altered the body or its capture (official volume removed,
/// BELOW_75_COMPLETE and THIN_INPUT written in, the absent figures set back to EXPORT) are deleted; an absent official
/// volume and the BELOW_75_COMPLETE qualifier are untested until a real day states them (none in the cluster's tally,
/// read-only 2026-11-30).
#[tokio::test]
#[ignore = "requires a disposable PostgreSQL server (VYREON_CORE_TEST_PG)"]
async fn an_observation_leaves_a_reading_complete() {
    let (scratch, mut client, _) = ready("coverage_observations").await;
    client.query_one("SELECT vyreon.ensure_months('2025-04-01', '2025-04-30')", &[]).await.unwrap();
    let bodies: Vec<Value> = serde_json::from_str(test_support::UACT_OBSERVATION_BODIES_2025_04_11).unwrap();
    assert_eq!(bodies[0]["variant"], "as published");
    let published = bodies[0]["body_text"].as_str().unwrap();
    let day = "2025-04-11";
    publish(&mut client, "observations", day).await;
    const UACT: &str = "PCR-UACT-I01";
    store(&client, day, UACT, published, &["SPY".to_owned()]).await;
    count(&mut client).await;
    let stated: i64 = client.query_one("SELECT count(*) FROM core.withheld_tally WHERE measurement_id = $1", &[&UACT]).await.unwrap().get(0);
    assert_eq!(stated, 0);
    let card = coverage::scorecard(&client, PROFILE, None, None).await.unwrap();
    let uact = card.sensors.iter().find(|s| s.measurement_id == UACT).unwrap();
    assert_eq!((uact.objects, uact.readings, uact.complete), (1, 1, 1));
    // the census says the same, read from the counts and from the bodies (a build asked)
    let (_, lines) = core_db::census::withheld(&client, PROFILE, day, day, None).await.unwrap();
    assert!(lines.iter().all(|l| l.measurement_id != UACT));
    let build: String = client.query_one("SELECT engine_build FROM vyreon.day_revision WHERE represented_date = $1::text::date", &[&day]).await.unwrap().get(0);
    let (_, read) = core_db::census::withheld(&client, PROFILE, day, day, Some(&build)).await.unwrap();
    assert!(read.iter().all(|l| l.measurement_id != UACT));
    drop(client);
    scratch.drop().await;
}

// Origin (real witness): the first build's (760a8760) FIELD bodies of 2024-07-09, revision 268 (test_support::FIELD_BODIES_2024_07_09) as published, C-105 and C-121
/// C-105 (engine D-571, plan line 4.8.3, its B6) and C-121. The first build's real FIELD bodies of 2024-07-09
/// (revision 268, `test_support::FIELD_BODIES_2024_07_09`) as published, in one session: their member state
/// cells are counted (DIST01 1, OPTBR01 16, SUP01 18, M0-FIELD-ANALYTICS's group arrays 4), and FIELD-DIM01, FIELD-SUB01
/// and FIELD-SUP01 are read into the private column only. 4.12.6: the sessions that edited the bodies (D-571's
/// OBSERVATION visibility written in, a withheld M0 group coordinate, an observation array removed) are deleted; FIELD
/// observations stating nothing and a withheld group coordinate are untested until a real D-571 body (the canary).
#[tokio::test]
#[ignore = "requires a disposable PostgreSQL server (VYREON_CORE_TEST_PG)"]
async fn field_bodies_are_counted_and_the_private_ones_read_apart() {
    let (scratch, mut client, _) = ready("coverage_field").await;
    let bodies: Vec<Value> = serde_json::from_str(test_support::FIELD_BODIES_2024_07_09).unwrap();
    let body = |id: &str| -> Value {
        let b = bodies.iter().find(|b| b["measurement_id"] == id).unwrap();
        let text = b["body_text"].as_str().unwrap();
        assert_eq!(core_contract::sha256_hex(format!("{text}\n").as_bytes()), b["body_sha256"].as_str().unwrap());
        serde_json::from_str(text).unwrap()
    };
    const OWNERS: [&str; 6] = ["FIELD-DIST01", "FIELD-OPTBR01", "FIELD-SUP01", "M0-FIELD-ANALYTICS", "FIELD-DIM01", "FIELD-SUB01"];
    let field = ["FIELD.CORE64".to_owned()];
    // stored under the slice's session (ETHA, not listed on 2024-07-09, is in the slice's bundle): the counts read a
    // body's stated withholdings, never its date
    let day = "2025-12-10";
    publish(&mut client, "field", day).await;
    for id in OWNERS {
        store(&client, day, id, &body(id).to_string(), &field).await;
    }
    count(&mut client).await;
    let rows = client
        .query(
            "SELECT w.measurement_id, w.n FROM core.withheld_tally w
             WHERE w.measurement_id = ANY($1::text[]) AND w.measurement_id NOT IN ('FIELD-DIM01', 'FIELD-SUB01')",
            &[&OWNERS.to_vec()],
        )
        .await
        .unwrap();
    let n = |id: &str| rows.iter().filter(|r| r.get::<_, String>(0) == id).map(|r| r.get::<_, i32>(1)).sum::<i32>();
    assert_eq!((n("FIELD-DIST01"), n("FIELD-OPTBR01"), n("FIELD-SUP01"), n("M0-FIELD-ANALYTICS")), (1, 16, 18, 4));
    let card = coverage::scorecard(&client, PROFILE, None, None).await.unwrap();
    let line = |id: &str| card.sensors.iter().find(|s| s.measurement_id == id).map(|s| s.readings);
    assert_eq!((line("FIELD-DIST01"), line("FIELD-OPTBR01"), line("M0-FIELD-ANALYTICS")), (Some(1), Some(1), Some(1)));
    // C-121: FIELD-SUP01, served to no reader, is in the private column beside DIM01 and SUB01
    for private in ["FIELD-DIM01", "FIELD-SUB01", "FIELD-SUP01"] {
        assert_eq!(line(private), None);
    }
    assert_eq!(card.private.iter().map(|s| s.measurement_id.as_str()).collect::<Vec<_>>(), ["FIELD-DIM01", "FIELD-SUB01", "FIELD-SUP01"]);
    assert!(coverage::header(&card, None, None).ends_with("; outside the count (private column): FIELD-DIM01, FIELD-SUB01, FIELD-SUP01"));
    drop(client);
    scratch.drop().await;
}

/// C-120 (plan line 6.0 (d), (f); engine D-582 row 14 as amended): a 20-F filer's public float is NOT APPLICABLE by its
/// filing regime, a dated outside fact (`coverage::FILING_REGIMES`), not ABSENT. Witness: TSM's real CDD-CAPVAL01 of
/// 2026-11-27 as the engine's `eng-s8` computes it (`test_support::CAPVAL_TSM_2026_11_27`), which states the float
/// NOT_REPORTED_BY_FILER with the state NOT_APPLICABLE; stored as a session of TSM's 20-F span (2025-12-10): the tally
/// keeps the engine's reason and the reading is complete, the float in the NOT APPLICABLE column.
// Origin (real witness): TSM's real CDD-CAPVAL01 of 2026-11-27 (engine eng-s8 from capture 921, test_support::CAPVAL_TSM_2026_11_27): the float NOT_REPORTED_BY_FILER is NOT APPLICABLE by TSM's 20-F regime (C-120)
#[tokio::test]
#[ignore = "requires a disposable PostgreSQL server (VYREON_CORE_TEST_PG)"]
async fn a_20f_filers_float_is_not_applicable_by_its_regime() {
    let (scratch, mut client, _) = ready("coverage_filer_regime").await;
    publish(&mut client, "regime", "2025-12-10").await;
    let body = test_support::CAPVAL_TSM_2026_11_27.trim_end().to_owned();
    store(&client, "2025-12-10", "CDD-CAPVAL01", &body, &["TSM".to_owned()]).await;
    count(&mut client).await;
    let stated: Vec<(String, i32)> = client
        .query("SELECT reason, n FROM core.withheld_tally WHERE measurement_id = 'CDD-CAPVAL01' ORDER BY 1", &[])
        .await
        .unwrap()
        .iter()
        .map(|r| (r.get(0), r.get(1)))
        .collect();
    assert_eq!(stated.iter().map(|(r, _)| r.as_str()).collect::<Vec<_>>(), ["NOT_REPORTED_BY_FILER"], "{stated:?}");
    let card = coverage::scorecard(&client, PROFILE, None, None).await.unwrap();
    let capval = lines(&card).into_iter().find(|l| l.starts_with("CDD-CAPVAL01\t")).unwrap();
    assert_eq!(capval, "CDD-CAPVAL01\tbase\t1\t1\t1\t1\t100.0\t0\t0\t0\t0\t1\t0\t0\t0\t0\t-\t-");
    drop(client);
    scratch.drop().await;
}

/// C-190 (fix list X64; 6.0 (d), (f)): a 20-F filer's quarterly-only FND01 pieces are NOT APPLICABLE by its dated regime
/// (`coverage::REGIME_QUARTERLY`, `FILING_REGIMES`), not by the sensor; the banking template's bases stay NOT APPLICABLE by
/// `NOT_APPLICABLE_FACTS`. Witness: BABA's real published CDD-FND01 of 2026-11-30 (`test_support::FND01_BABA_2026_11_30`),
/// stored as a session of BABA's 20-F span: the eleven sequential differences at the grain `regime_10q` (the template's two
/// bases' coordinates and arrays at theirs), the reading complete.
// Origin (real witness): BABA's CDD-FND01 of 2026-11-30 as published on production (revision 466, read-only 2026-12-02): its sequential differences NOT_APPLICABLE as an annual-only filer's (C-190, fix list X64)
#[tokio::test]
#[ignore = "requires a disposable PostgreSQL server (VYREON_CORE_TEST_PG)"]
async fn a_20f_filers_quarterly_pieces_are_not_applicable_by_its_regime() {
    let (scratch, mut client, _) = ready("coverage_quarterly_regime").await;
    publish(&mut client, "quarterly", "2025-12-10").await;
    let body = test_support::FND01_BABA_2026_11_30.trim_end();
    assert!(core_contract::sha256_hex(format!("{body}\n").as_bytes()).starts_with("30d32ac5"), "the body as published");
    store(&client, "2025-12-10", "CDD-FND01", body, &["BABA".to_owned()]).await;
    count(&mut client).await;
    let stated: Vec<(String, String, i32)> = client
        .query("SELECT grain, reason, n FROM core.withheld_tally WHERE measurement_id = 'CDD-FND01' ORDER BY 1, 2", &[])
        .await
        .unwrap()
        .iter()
        .map(|r| (r.get(0), r.get(1), r.get(2)))
        .collect();
    assert_eq!(stated, [("array".to_owned(), "NOT_APPLICABLE".to_owned(), 2), ("coordinate".to_owned(), "NOT_APPLICABLE".to_owned(), 12), ("regime_10q".to_owned(), "NOT_APPLICABLE".to_owned(), 11)]);
    let card = coverage::scorecard(&client, PROFILE, None, None).await.unwrap();
    let s = card.sensors.iter().find(|s| s.measurement_id == "CDD-FND01").unwrap();
    assert_eq!((s.readings, s.complete, s.absent, s.not_applicable), (1, 1, 0, 1));
    drop(client);
    scratch.drop().await;
}

/// C-121 (plan line 4.12.9, census 6.0 (h)): a conditional role is keyed by its role, not its sensor. Witness: seven real
/// bodies read once from the cluster's database (read-only, 2026-11-30) and frozen unaltered with their stored digests
/// (`test_support/fixtures/conditional-bodies-4129.json.gz`): the first build's (760a8760) continuation ratios withheld
/// ZERO_DENOMINATOR for a zero prior change, PATH-L03-L07 of VTV 2026-02-13 (both), VS-P01 of UUP 2024-09-20, VS-L01 of KRE
/// 2026-02-19, PATH-L01 of WMT 2024-11-27 and VS-O02 of VGK 2024-09-18; and ETHA's first option session 2025-04-11 (build
/// 1a532d8b), on which VS-O02's continuation ratios and VS-O04's path efficiency are withheld NO_PRIOR_HISTORY (not their
/// condition: counted), VS-O02's shares ZERO_ELIGIBLE_OI_MASS (an open-interest total of 0: UNDEFINED ON THE DAY) and
/// VS-O04's expiry and DTE-band shares ZERO_DENOMINATOR (shares, not the path efficiency: UNDEFINED ON THE DAY). Each body is
/// stored under its own object on one published session (the counts read a body's stated withholdings, never its date).
// Origin (real witness): seven real bodies frozen unaltered with their stored digests (conditional-bodies-4129.json.gz, cluster read-only 2026-11-30): the first build's ZERO_DENOMINATOR continuation ratios (VTV 2026-02-13 PATH-L03-L07, UUP 2024-09-20 VS-P01 (census 4.12.6)
#[tokio::test]
#[ignore = "requires a disposable PostgreSQL server (VYREON_CORE_TEST_PG)"]
async fn a_continuation_ratio_over_a_zero_prior_change_is_conditional_by_its_role() {
    use std::io::Read;
    let (scratch, mut client, _) = ready("coverage_conditional_roles").await;
    publish(&mut client, "conditional", "2025-12-10").await;
    let mut text = String::new();
    flate2::read::GzDecoder::new(std::fs::File::open(test_support::fixtures().join("conditional-bodies-4129.json.gz")).unwrap())
        .read_to_string(&mut text)
        .unwrap();
    let bodies: Vec<Value> = serde_json::from_str(&text).unwrap();
    assert_eq!(bodies.len(), 7);
    for b in &bodies {
        let body = b["body_text"].as_str().unwrap();
        assert_eq!(core_contract::sha256_hex(format!("{body}\n").as_bytes()), b["body_sha256"].as_str().unwrap(), "the body as published");
        store(&client, "2025-12-10", b["measurement_id"].as_str().unwrap(), body, &[b["object_id"].as_str().unwrap().to_owned()]).await;
    }
    count(&mut client).await;
    let said: Vec<String> = client
        .query(
            "SELECT measurement_id, grain, reason, n, objects FROM core.withheld_tally
             WHERE measurement_id IN ('PATH-L01', 'PATH-L03-L07', 'VS-L01', 'VS-O02', 'VS-O04', 'VS-P01') ORDER BY 1, 2, 3",
            &[],
        )
        .await
        .unwrap()
        .iter()
        .map(|r| format!("{} {} {} {} {}", r.get::<_, String>(0), r.get::<_, String>(1), r.get::<_, String>(2), r.get::<_, i32>(3), r.get::<_, Vec<String>>(4).join(",")))
        .collect();
    assert_eq!(
        said,
        [
            "PATH-L01 conditional ZERO_DENOMINATOR 1 WMT",
            "PATH-L03-L07 conditional ZERO_DENOMINATOR 2 VTV",
            "VS-L01 conditional ZERO_DENOMINATOR 1 KRE",
            "VS-O02 conditional ZERO_DENOMINATOR 1 VGK",
            "VS-O02 role NO_PRIOR_HISTORY 10 ETHA",
            "VS-O02 role ZERO_ELIGIBLE_OI_MASS 6 ETHA",
            "VS-O04 role NO_PRIOR_HISTORY 5 ETHA",
            "VS-O04 role ZERO_DENOMINATOR 2 ETHA",
            "VS-P01 conditional ZERO_DENOMINATOR 1 UUP",
        ]
    );
    let card = coverage::scorecard(&client, PROFILE, None, None).await.unwrap();
    let mine: Vec<String> = lines(&card).into_iter().filter(|l| ["PATH-L01\t", "PATH-L03-L07\t", "VS-L01\t", "VS-O02\t", "VS-O04\t", "VS-P01\t"].iter().any(|p| l.starts_with(p))).collect();
    assert_eq!(
        mine,
        [
            "VS-O04\tbase\t1\t1\t1\t0\t0.0\t1\t1\t0\t0\t0\t0\t0\t0\t1\tETHA 0.0%\tNO_PRIOR_HISTORY",
            "VS-O02\tbase\t1\t2\t2\t1\t50.0\t1\t1\t0\t0\t0\t0\t1\t0\t1\tETHA 0.0%\tNO_PRIOR_HISTORY",
            "PATH-L01\tbase\t1\t1\t1\t1\t100.0\t0\t0\t0\t0\t0\t0\t1\t0\t0\t-\t-",
            "PATH-L03-L07\tbase\t1\t1\t1\t1\t100.0\t0\t0\t0\t0\t0\t0\t1\t0\t0\t-\t-",
            "VS-L01\tbase\t1\t1\t1\t1\t100.0\t0\t0\t0\t0\t0\t0\t1\t0\t0\t-\t-",
            "VS-P01\tbase\t1\t1\t1\t1\t100.0\t0\t0\t0\t0\t0\t0\t1\t0\t0\t-\t-",
        ]
    );
    drop(client);
    scratch.drop().await;
}

/// C-124 (engine D-585 (7), census 6.0 (h)): DLM-GREEK-EXPOSURE's gamma flip exists only when the profile changes sign
/// inside spot +/-20%; when it does not, its two flip roles are conditional, and the same roles withheld for another
/// reason count. Witness: two real bodies of the first build (760a8760) read once from the cluster's database
/// (read-only, 2026-11-30) and frozen unaltered with their stored digests (`greek-exposure-flip-META-2026-09.json`):
/// META 2026-09-25 (revision 420), both roles NO_SIGN_CHANGE_WITHIN_20_PERCENT; META 2026-09-28 (revision 451, D-579's
/// witness day), both GAMMA_REPRICING_FAILED (that build's method: one unresolved contract withheld the flip). Each is
/// stored under META on its own published session (the counts read a body's stated withholdings, never its date).
// Origin (real witness): META 2026-09-25 DLM-GREEK-EXPOSURE (rev 420) states NO_SIGN_CHANGE_WITHIN_20_PERCENT on gamma_flip_level/distance, META 2026-09-28 (rev 451) GAMMA_REPRICING_FAILED; cluster read-only 2026-11-30
#[tokio::test]
#[ignore = "requires a disposable PostgreSQL server (VYREON_CORE_TEST_PG)"]
async fn a_gamma_flip_without_a_sign_change_is_conditional_by_its_role() {
    let (scratch, mut client, _) = ready("coverage_gamma_flip").await;
    let bodies: Vec<Value> =
        serde_json::from_str(&std::fs::read_to_string(test_support::fixtures().join("greek-exposure-flip-META-2026-09.json")).unwrap()).unwrap();
    assert_eq!(bodies.len(), 2);
    for (b, day) in bodies.iter().zip(["2025-12-10", "2025-12-11"]) {
        let body = b["body_text"].as_str().unwrap();
        assert_eq!(core_contract::sha256_hex(format!("{body}\n").as_bytes()), b["body_sha256"].as_str().unwrap(), "the body as published");
        publish(&mut client, "gamma-flip", day).await;
        store(&client, day, "DLM-GREEK-EXPOSURE", body, &["META".to_owned()]).await;
    }
    count(&mut client).await;
    let said: Vec<String> = client
        .query("SELECT grain, reason, n, objects FROM core.withheld_tally WHERE measurement_id = 'DLM-GREEK-EXPOSURE' ORDER BY 1, 2", &[])
        .await
        .unwrap()
        .iter()
        .map(|r| format!("{} {} {} {}", r.get::<_, String>(0), r.get::<_, String>(1), r.get::<_, i32>(2), r.get::<_, Vec<String>>(3).join(",")))
        .collect();
    assert_eq!(said, ["conditional NO_SIGN_CHANGE_WITHIN_20_PERCENT 2 META", "role GAMMA_REPRICING_FAILED 2 META"]);
    let card = coverage::scorecard(&client, PROFILE, None, None).await.unwrap();
    let line = lines(&card).into_iter().find(|l| l.starts_with("DLM-GREEK-EXPOSURE\t")).unwrap();
    assert_eq!(line, "DLM-GREEK-EXPOSURE\tbase\t2\t1\t2\t1\t50.0\t1\t0\t0\t0\t0\t0\t1\t0\t1\tMETA 50.0%\tGAMMA_REPRICING_FAILED");
    drop(client);
    scratch.drop().await;
}

/// C-205 (fix list B5): INSUFFICIENT_ELIGIBLE and DEGENERATE_INPUT are classed per piece (`coverage::UNDEFINED_ROLES`). A
/// piece of the table (PATH-L01's DEGENERATE_INPUT: a non-finite log return of validated bars) is counted at the grain
/// `undefined` and is UNDEFINED ON THE DAY; no real day states one yet (the store read 2026-12-02: DEGENERATE_INPUT only on
/// E17's DLM-VWAP and PCR-UPATH-I01), so that kind is untested until a real day. The kind kept ABSENT: PATH-L01's two
/// CAP126 percentiles withheld INSUFFICIENT_ELIGIBLE with 9 of the 126 references eligible (the first build's minimum of 95:
/// a count below a minimum, the references withheld), the same sensor the table names under another reason. Witness: the
/// real body of ETHA 2024-08-13 (revision 209, build 1134003a), frozen unaltered with its stored digest.
// Origin (real witness): PATH-L01 ETHA 2024-08-13 (revision 209) states INSUFFICIENT_ELIGIBLE on its gap and intraday percentiles; production read-only 2026-12-02: C-205, fix list B5
#[tokio::test]
#[ignore = "requires a disposable PostgreSQL server (VYREON_CORE_TEST_PG)"]
async fn too_few_eligible_references_stay_absent_beside_the_undefined_roles() {
    let (scratch, mut client, _) = ready("coverage_undefined_roles").await;
    let bodies: Vec<Value> = serde_json::from_str(
        &std::fs::read_to_string(test_support::fixtures().join("path-l01-ETHA-2024-08-13-insufficient-eligible.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(bodies.len(), 1);
    let body = bodies[0]["body_text"].as_str().unwrap();
    assert_eq!(core_contract::sha256_hex(format!("{body}\n").as_bytes()), bodies[0]["body_sha256"].as_str().unwrap(), "the body as published");
    publish(&mut client, "undefined", "2025-12-10").await;
    store(&client, "2025-12-10", "PATH-L01", body, &["ETHA".to_owned()]).await;
    count(&mut client).await;
    let said: Vec<String> = client
        .query("SELECT grain, reason, n, objects FROM core.withheld_tally WHERE measurement_id = 'PATH-L01' ORDER BY 1, 2", &[])
        .await
        .unwrap()
        .iter()
        .map(|r| format!("{} {} {} {}", r.get::<_, String>(0), r.get::<_, String>(1), r.get::<_, i32>(2), r.get::<_, Vec<String>>(3).join(",")))
        .collect();
    assert_eq!(said, ["role INSUFFICIENT_ELIGIBLE 2 ETHA"]);
    let card = coverage::scorecard(&client, PROFILE, None, None).await.unwrap();
    let line = lines(&card).into_iter().find(|l| l.starts_with("PATH-L01\t")).unwrap();
    assert_eq!(line, "PATH-L01\tbase\t1\t1\t1\t0\t0.0\t1\t0\t0\t0\t0\t0\t0\t0\t1\tETHA 0.0%\tINSUFFICIENT_ELIGIBLE");
    drop(client);
    scratch.drop().await;
}

/// The folder of a real slice kept out of git (owner, 2026-12-01: "we cant hard build intrinio data into our github"):
/// `$VYREON_FIXTURES_STAGING/<path>`, its files listed with their SHA-256 in its `MANIFEST`. None (the test is skipped,
/// saying so) when the variable is unset.
fn staged(path: &str) -> Option<std::path::PathBuf> {
    match std::env::var_os("VYREON_FIXTURES_STAGING") {
        Some(root) => Some(std::path::Path::new(&root).join(path)),
        None => {
            eprintln!("skipped: set VYREON_FIXTURES_STAGING to the folder holding {path} (claude-artifacts/fixtures-staging)");
            None
        }
    }
}

/// C-126 (fix list C1; census Table B, 6.0 (b)): Intrinio's option intervals carry no trade count before 2024-11-26, so
/// SAI-ACT01's and SAI-ACT01-INTRADAY's count roles are BEFORE DATA BEGINS before it (their five-session changes until
/// five sessions after it) and INT-ACT-TV15 is wholly; their volume and support roles stand. Witness: AAPL's real published
/// bodies (build 760a8760) of 2024-09-25 (the count roles withheld MISSING_REQUIRED_INPUT) and of 2024-12-03 (the current
/// count roles supported, the five-session changes still withheld), frozen unaltered (`fixtures-staging/s5/act-count-era`,
/// their SHA-256 the stored digests), each stored on its own session.
// Origin (real witness): AAPL's SAI-ACT01, SAI-ACT01-INTRADAY and INT-ACT-TV15 of 2024-09-25 and 2024-12-03 as published (revisions 431, 437; read-only 2026-12-01): C-126, fix list C1
#[tokio::test]
#[ignore = "requires a disposable PostgreSQL server (VYREON_CORE_TEST_PG)"]
async fn the_option_trade_counts_begin_on_2024_11_26() {
    let Some(dir) = staged("s5/act-count-era") else { return };
    let (scratch, mut client, _) = ready("coverage_trade_counts").await;
    client.query_one("SELECT vyreon.ensure_months('2024-09-01', '2024-12-31')", &[]).await.unwrap();
    let aapl = ["AAPL".to_owned()];
    for (day, digests) in [
        ("2024-09-25", [("SAI-ACT01", "ee33d171"), ("SAI-ACT01-INTRADAY", "8205c6f3"), ("INT-ACT-TV15", "5b4db413")].as_slice()),
        ("2024-12-03", [("SAI-ACT01", "fc7eaa5a"), ("SAI-ACT01-INTRADAY", "4a45731b")].as_slice()),
    ] {
        publish(&mut client, "counts", day).await;
        for (m, sha) in digests {
            let text = std::fs::read_to_string(dir.join(format!("{m}-AAPL-{day}.json"))).unwrap();
            assert!(core_contract::sha256_hex(text.as_bytes()).starts_with(sha), "{m} {day}");
            store(&client, day, m, text.trim_end(), &aapl).await;
        }
    }
    count(&mut client).await;
    let card = coverage::scorecard(&client, PROFILE, None, None).await.unwrap();
    let line = |m: &str| lines(&card).into_iter().find(|l| l.starts_with(&format!("{m}\t"))).unwrap();
    // two readings each, both complete: the count roles before their start, nothing else withheld
    assert_eq!(line("SAI-ACT01"), "SAI-ACT01\tbase\t2\t1\t2\t2\t100.0\t0\t0\t0\t0\t0\t2\t0\t0\t0\t-\t-");
    assert_eq!(line("SAI-ACT01-INTRADAY"), "SAI-ACT01-INTRADAY\tbase\t2\t1\t2\t2\t100.0\t0\t0\t0\t0\t0\t2\t0\t0\t0\t-\t-");
    // INT-ACT-TV15 reads counts only: its 2024-09-25 reading is outside the count whole
    assert!(card.sensors.iter().all(|s| s.measurement_id != "INT-ACT-TV15" || (s.readings, s.before) == (0, 1)));
    let grains: Vec<(String, String, String)> = client
        .query("SELECT measurement_id, grain, reason FROM core.withheld_tally WHERE measurement_id LIKE 'SAI-ACT01%' GROUP BY 1, 2, 3 ORDER BY 1, 2, 3", &[])
        .await
        .unwrap()
        .iter()
        .map(|r| (r.get(0), r.get(1), r.get(2)))
        .collect();
    assert!(grains.iter().all(|(_, g, r)| g == "before" && r == "MISSING_REQUIRED_INPUT"), "{grains:?}");
    drop(client);
    scratch.drop().await;
}

/// C-129 (fix list B6; 6.0 (d), (f); engine D-573): CDD-EVENTS01 states the release anchor of the regime an issuer does not
/// use NOT_APPLICABLE, read from the day's filings; core decides it by the dated regime (`coverage::FILING_REGIMES`): AAPL's
/// 6-K anchor (a 10-K filer) and BABA's 8-K anchor (a 20-F filer) are NOT APPLICABLE. Witness: their real published bodies
/// of 2024-07-09 (build 33eb278a, revision 460), frozen unaltered (`fixtures-staging/s5/events-regime-2024-07-09`), each
/// stored under its own object on one session of both regimes' spans.
// Origin (real witness): AAPL's and BABA's CDD-EVENTS01 of 2024-07-09 as published (build 33eb278a, read-only 2026-12-01): C-129 and C-130, fix list B6 and B7
#[tokio::test]
#[ignore = "requires a disposable PostgreSQL server (VYREON_CORE_TEST_PG)"]
async fn the_other_regimes_release_anchor_is_not_applicable_by_the_dated_regime() {
    let Some(dir) = staged("s5/events-regime-2024-07-09") else { return };
    let (scratch, mut client, _) = ready("coverage_events_regime").await;
    // stored on the slice's session (ETHA is listed in it; the counts read a body's withholdings, never its date)
    let (day, of) = ("2025-12-10", "2024-07-09");
    publish(&mut client, "events-regime", day).await;
    for (o, sha) in [("AAPL", "1affaeb8"), ("BABA", "f6e9a8a6")] {
        let text = std::fs::read_to_string(dir.join(format!("CDD-EVENTS01-{o}-{of}.json"))).unwrap();
        assert!(core_contract::sha256_hex(text.as_bytes()).starts_with(sha), "{o}");
        store(&client, day, "CDD-EVENTS01", text.trim_end(), &[o.to_owned()]).await;
    }
    count(&mut client).await;
    let grains: Vec<(String, String)> =
        client.query("SELECT grain, reason FROM core.withheld_tally WHERE grain LIKE 'regime%' ORDER BY 1", &[]).await.unwrap().iter().map(|r| (r.get(0), r.get(1))).collect();
    assert_eq!(grains, [("regime_6k".to_owned(), "NOT_APPLICABLE".to_owned()), ("regime_8k".to_owned(), "NOT_APPLICABLE".to_owned())]);
    let card = coverage::scorecard(&client, PROFILE, None, None).await.unwrap();
    // both readings incomplete for their expected earnings (ABSENT); the anchors NOT APPLICABLE, the split anchors conditional
    let s = card.sensors.iter().find(|s| s.measurement_id == "CDD-EVENTS01").unwrap();
    assert_eq!((s.readings, s.absent, s.not_applicable, s.conditional), (2, 2, 2, 2));
    // C-130 (fix list B7): BABA's latest insider filing (EMPTY_DELIVERED_POPULATION) is NOT APPLICABLE before 2026-03-18, the
    // day Section 16(a) began to apply to an FPI's directors and officers; counted from it
    let insider: Vec<(String, String)> =
        client.query("SELECT reason, objects::text FROM core.withheld_tally WHERE grain = 'insider'", &[]).await.unwrap().iter().map(|r| (r.get(0), r.get(1))).collect();
    assert_eq!(insider, [("EMPTY_DELIVERED_POPULATION".to_owned(), "{BABA}".to_owned())]);
    let p = coverage::Projection::default();
    assert_eq!(coverage::piece_class(&p, "2026-03-17", "CDD-EVENTS01", "BABA", "insider", "EMPTY_DELIVERED_POPULATION"), coverage::NOT_APPLICABLE);
    assert_eq!(coverage::piece_class(&p, "2026-03-18", "CDD-EVENTS01", "BABA", "insider", "EMPTY_DELIVERED_POPULATION"), coverage::ABSENT);
    drop(client);
    scratch.drop().await;
}
