//! C-058 (engine D-370 amended 2026-11-20): the tape worker's verdict on each tape cache it
//! stores, kept once beside the cache, served with it, and judged: a FAIL on an asset-session's
//! newest cache is a disagreement (REFCHECK_DISAGREES), none a cache not verified (the digest and
//! `show`). The cache and the verdict are the cluster's own (4.12.6): AAPL's cache of 2025-12-01 as
//! core stores it (`test_support::TAPE_AAPL_2025_12_01`, frozen unaltered) and the FAIL verdict of
//! the reader of 3b85b4f6 on it (inside check 748, `test_support::TAPE_CHECK_AAPL_FAIL`), as sent; the
//! corrected reader's PASS (check 1768) is refused beside it. Its resolution by that PASS is
//! `tape_check.rs`. No NOT_RUN verdict and no verdict on a stated absence occurred: untested. Run with
//! `cargo test -- --ignored`.
use core_db::refcheck;
use core_db::tape::{self, Cache};
use core_db::watch::{self, Settings};
use core_db::{migrate, work};
use serde_json::{Value, json};
use test_support::{Scratch, TAPE_AAPL_2025_12_01, TAPE_CHECK_AAPL_FAIL, TAPE_CHECK_AAPL_PASS, TAPE_METHOD_2025_12_01 as V, tape_verdict};

const S: &str = "2025-12-01";
const LATER: &str = "2099-01-01T00:00:00Z";

fn bytes(v: &Value) -> Vec<u8> {
    serde_json::to_vec(v).unwrap()
}

async fn problems(client: &tokio_postgres::Client) -> Vec<(String, String)> {
    client
        .query("SELECT kind, summary FROM core.problem WHERE resolved_at IS NULL AND kind LIKE 'REFCHECK%' ORDER BY kind", &[])
        .await
        .unwrap()
        .iter()
        .map(|r| (r.get(0), r.get(1)))
        .collect()
}

// Origin (real failure): C-058, the cluster of 2026-11-20: the reader of 3b85b4f6 FAILED AAPL's cache of 2025-12-01 (check 748, kept beside the cache: "conditional_last_rejected reader 38, cache 39")
#[tokio::test]
#[ignore = "requires a disposable PostgreSQL server (VYREON_CORE_TEST_PG)"]
async fn a_verdict_is_kept_once_beside_its_cache_and_a_failure_is_a_disagreement() {
    let scratch = Scratch::new("tape_verdict").await;
    let mut client = scratch.client().await;
    migrate::apply(&mut client, &migrate::embedded().unwrap()).await.unwrap();
    work::load_calendar(&mut client, &serde_json::from_str(test_support::CALENDAR).unwrap()).await.unwrap();
    let check = |v: &Value| tape::check_verdict(&bytes(v), "AAPL", S, V).unwrap();
    let (fail, pass) = (tape_verdict(TAPE_CHECK_AAPL_FAIL), tape_verdict(TAPE_CHECK_AAPL_PASS));

    // no cache, no verdict
    let e = tape::put_verdict(&client, "AAPL", S, V, &check(&fail)).await.unwrap_err();
    assert!(e.contains("no tape cache is stored to judge"), "{e}");

    // the real cache: with no verdict it is not verified (the digest says so) and no problem
    assert!(tape::put(&client, "AAPL", S, V, &Cache::Body(TAPE_AAPL_2025_12_01.to_vec()), None).await.unwrap());
    let settings = Settings { profile: "FREE_REPORT_64".into(), deadlines_from: None, volume_bytes: None, deadline_hour: watch::DEADLINE_HOUR, daily: None, archive: None, refcheck_from: None, backup_days: None, spend: None, recompute: None, refcheck_rerun_hours: None, phase: None };
    let now: String = client.query_one("SELECT (now() + interval '1 minute')::text", &[]).await.unwrap().get(0);
    assert_eq!(refcheck::tape_digest_line(&client, &now).await.unwrap().unwrap(), "Tape caches stored in the last 24 hours: 1 (0 verified by the tape reader, 0 disagree, 0 withheld whole, 1 not verified)");
    assert!(watch::check(&mut client, &settings, &now).await.unwrap().opened.iter().all(|l| !l.starts_with("Reference check")));

    // the real FAIL: kept once; the same document again changes nothing; the corrected reader's PASS is refused
    assert!(tape::put_verdict(&client, "AAPL", S, V, &check(&fail)).await.unwrap());
    assert!(!tape::put_verdict(&client, "AAPL", S, V, &check(&fail)).await.unwrap());
    let e = tape::put_verdict(&client, "AAPL", S, V, &check(&pass)).await.unwrap_err();
    assert!(e.contains("a verdict is already stored for this cache"), "{e}");
    assert_eq!(tape::verdicts_of_session(&client, S, V).await.unwrap(), vec![("AAPL".to_owned(), fail.clone())]);
    assert!(tape::verdicts_of_session(&client, S, "engine-v2").await.unwrap().is_empty());

    // a FAIL on the newest cache is a disagreement to look at
    let state = refcheck::state(&client, "FREE_REPORT_64", None, LATER).await.unwrap();
    assert_eq!((state.tape_failed, state.tape_failed_oldest.as_deref()), (1, Some(S)));
    let said = "Reference check: the tape reader disagrees with the engine's tape cache on 1 asset-session, the oldest 2025-12-01";
    assert_eq!(state.disagree_summary().as_deref(), Some(said));
    let now: String = client.query_one("SELECT (now() + interval '1 minute')::text", &[]).await.unwrap().get(0);
    let opened: Vec<String> = watch::check(&mut client, &settings, &now).await.unwrap().opened.into_iter().filter(|l| l.starts_with("Reference check")).collect();
    assert_eq!(opened, [said]);
    assert_eq!(problems(&client).await, [("REFCHECK_DISAGREES".to_owned(), said.to_owned())]);
    let line = refcheck::tape_digest_line(&client, &now).await.unwrap().unwrap();
    assert_eq!(line, "Tape caches stored in the last 24 hours: 1 (0 verified by the tape reader, 1 disagree, 0 withheld whole, 0 not verified)");
    assert!(watch::digest(&mut client, &settings, &now).await.unwrap().contains(&line));
    let show = refcheck::tape_show(&client, S).await.unwrap();
    assert_eq!((show["caches"].as_i64(), show["counts"].clone()), (Some(1), json!({"FAIL": 1})));
    // the real FAIL lists no bin differences (its reason names the field)
    assert_eq!((show["not_passed"][0]["differences"].clone(), show["not_passed"][0]["why"].as_str()), (json!(0), Some("the reference reader's bins differ from the engine's cache: conditional_last_rejected reader 38, cache 39")));
    scratch.drop().await;
}
