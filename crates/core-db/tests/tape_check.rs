//! C-059 (owner decision 2026-11-20): the tape caches stored before the verdicts are verified by a
//! sample of their sessions. A verify job's worker downloads a session's replay files again,
//! recomputes each member's cache and runs the tape reader on it; core compares the recomputed
//! cache's digest with the one it holds and keeps the verdict beside the stored cache only when they
//! are equal. Everything here is the cluster's own (4.12.6): AAPL's cache of 2025-12-01 as core
//! stores it (`test_support::TAPE_AAPL_2025_12_01`, frozen unaltered) and the verify jobs' checks
//! 748 and 1768 of it (`test_support::TAPE_CHECK_AAPL_FAIL`, `_PASS`), as sent. No DIFFER and no
//! NOT_COMPARED ever occurred on the cluster (every `core.tape_check` row is MATCH, read-only
//! 2026-11-30): those paths are untested. Run with `cargo test -- --ignored`.
use core_contract::sha256_hex;
use core_db::tape::{self, Cache};
use core_db::watch::{self, Settings};
use core_db::work::{self, Kind};
use core_db::{build, migrate, refcheck, universe};
use serde_json::{Value, json};
use test_support::slice::inventories;
use test_support::{Scratch, TAPE_AAPL_2025_12_01, TAPE_CHECK_AAPL_FAIL, TAPE_CHECK_AAPL_PASS, TAPE_METHOD_2025_12_01 as V};

const S: &str = "2025-12-01";
const P: &str = "FREE_REPORT_64";
const LATER: &str = "2099-01-01T00:00:00Z";

/// The builds whose readers judged the frozen checks, registered and admitted at their recorded
/// times on the cluster (`core.engine_build`, read 2026-11-21): 3b85b4f6 (the reader of the FAIL,
/// 05:20:17.79Z) before cdf58be2 (the corrected reader of the PASS, 06:27:50.78Z). Their slot
/// inventory is the slice's (the order is what the verdicts need).
async fn reader_builds(client: &mut tokio_postgres::Client) {
    for (build, at) in [("3b85b4f6+96356aa79bd5", "2026-11-20 05:20:17.790723+00"), ("cdf58be2+96356aa79bd5", "2026-11-20 06:27:50.776257+00")] {
        let mut inventory = inventories()[0].clone();
        inventory["engine_build"] = json!(build);
        build::register(client, &inventory).await.unwrap();
        build::admit(client, build, &json!({"checklist": "tape reader order test"})).await.unwrap();
        client.execute("UPDATE core.engine_build SET registered_at = $2::text::timestamptz, admitted_at = $2::text::timestamptz WHERE engine_build = $1", &[&build, &at]).await.unwrap();
    }
}

fn parsed(v: &Value, asset: &str) -> tape::Check {
    tape::check_check(&serde_json::to_vec(v).unwrap(), asset, S, V).unwrap()
}

// Origin (real failure): C-058 amended 2026-11-21, the cluster's sequence of 2026-11-20 on AAPL's cache of 2025-12-01: check 748 (reader of 3b85b4f6) FAILED it, check 1768 (corrected reader of cdf58be2) PASSED the same bytes
/// C-058 amended 2026-11-21, on the cluster's sequence of 2026-11-20 for AAPL's cache of 2025-12-01:
/// the reader of 3b85b4f6 FAILED it (kept beside the cache), the corrected reader of cdf58be2 then
/// PASSED the same recomputed bytes (not kept: the first stands). The disagreement opens on the first
/// and resolves on the second; the day workers are served the current verdict.
#[tokio::test]
#[ignore = "requires a disposable PostgreSQL server (VYREON_CORE_TEST_PG)"]
async fn an_old_readers_fail_is_superseded_by_a_fixed_readers_pass_on_the_same_bytes() {
    let scratch = Scratch::new("tape_reader_order").await;
    let mut client = scratch.client().await;
    migrate::apply(&mut client, &migrate::embedded().unwrap()).await.unwrap();
    work::load_calendar(&mut client, &serde_json::from_str(test_support::CALENDAR).unwrap()).await.unwrap();
    let fixtures = test_support::fixtures();
    let doc = universe::read_responses(&fixtures.join("engine-v1-PROFILE.json"), &fixtures.join("intrinio-universe")).unwrap();
    universe::store(&mut client, &doc).await.unwrap();
    let b = build::register(&mut client, &inventories()[0]).await.unwrap().engine_build;
    build::admit(&client, &b, &json!({"checklist": "tape reader order test"})).await.unwrap();
    reader_builds(&mut client).await;
    let settings = Settings { profile: P.into(), deadlines_from: None, volume_bytes: None, deadline_hour: watch::DEADLINE_HOUR, daily: None, archive: None, refcheck_from: None, backup_days: None, spend: None, recompute: None, refcheck_rerun_hours: None, phase: None };
    assert!(tape::put(&client, "AAPL", S, V, &Cache::Body(TAPE_AAPL_2025_12_01.to_vec()), None).await.unwrap());
    // the frozen cache is the one the checks judged
    let whole = sha256_hex(TAPE_AAPL_2025_12_01);
    assert_eq!(test_support::tape_check(TAPE_CHECK_AAPL_FAIL)["recomputed_sha256"], json!(whole));
    assert_eq!(test_support::tape_check(TAPE_CHECK_AAPL_PASS)["verdict"]["cache_sha256"], json!(whole));
    let send = async |client: &mut tokio_postgres::Client, real: &str| {
        let jobs = work::schedule_verify(client, P, &b, &[S]).await.unwrap();
        let claim = work::claim(client, Kind::Tape, &b, "verify", 3600.0).await.unwrap().unwrap();
        let checked = tape::put_check(client, &claim.token, S, "AAPL", V, &parsed(&test_support::tape_check(real), "AAPL")).await.unwrap();
        work::cancel(client, &jobs).await.unwrap();
        checked
    };
    let opened = "Reference check: the tape reader disagrees with the engine's tape cache on 1 asset-session, the oldest 2025-12-01";
    let ours = |v: Vec<String>| v.into_iter().filter(|l| l.starts_with("Reference check")).collect::<Vec<_>>();
    let minute = async |c: &tokio_postgres::Client| -> String { c.query_one("SELECT (now() + interval '1 minute')::text", &[]).await.unwrap().get(0) };

    // the old reader's FAIL, kept beside the cache: a disagreement
    let c = send(&mut client, TAPE_CHECK_AAPL_FAIL).await;
    assert_eq!((c.outcome.as_str(), c.verdict_kept), ("MATCH", true));
    let now = minute(&client).await;
    assert_eq!(ours(watch::check(&mut client, &settings, &now).await.unwrap().opened), [opened]);
    // the corrected reader's PASS on the same bytes: the kept FAIL stands as evidence, the
    // disagreement resolves, and `refcheck show` says PASS
    let c = send(&mut client, TAPE_CHECK_AAPL_PASS).await;
    assert_eq!((c.outcome.as_str(), c.verdict_kept, c.why.as_deref()), ("MATCH", false, Some("a FAIL verdict already stored beside the cache stands")));
    let state = refcheck::state(&client, P, None, LATER).await.unwrap();
    assert_eq!((state.tape_failed, state.disagree_summary()), (0, None));
    let now = minute(&client).await;
    assert_eq!(ours(watch::check(&mut client, &settings, &now).await.unwrap().resolved), [opened]);
    assert_eq!(refcheck::tape_show(&client, S).await.unwrap()["counts"], json!({"PASS": 1}));
    let kept: String = client.query_one("SELECT outcome FROM core.tape_verdict WHERE session = $1::text::date AND asset_key = 'AAPL'", &[&S]).await.unwrap().get(0);
    assert_eq!(kept, "FAIL", "the kept verdict is unchanged");
    // the day workers read the current verdict: the fixed reader's PASS, as it sent it
    let served = tape::verdicts_of_session(&client, S, V).await.unwrap();
    assert_eq!(served, vec![("AAPL".to_owned(), test_support::tape_verdict(TAPE_CHECK_AAPL_PASS))]);
    scratch.drop().await;
}
