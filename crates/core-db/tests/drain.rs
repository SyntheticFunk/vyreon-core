//! C-077: a worker release drains the old build's running day blocks instead of ending them. The
//! hand-over carries every queued job as before, and the days after a running block's current day; the
//! block finishes that day under its lease (published, done, its reference check with core) and its
//! lease then ends; a block that does not finish within the bound is stopped and its day carried. Real
//! sessions (the engine's calendar), the real slice of 2025-12-10 published as each day. Run with
//! `cargo test -- --ignored`.
use core_db::publish::publish_for_lease;
use core_db::refcheck::{self, SCHEMA};
use core_db::work::{self, Claim, Kind, LeaseError};
use core_db::{build, migrate, universe};
use flate2::{Compression, write::GzEncoder};
use serde_json::{Value, json};
use std::io::Write;
use test_support::Scratch;
use test_support::slice::{BASE, DERIVED, bundle, day_local_parts, inventories, parts, with_day_local};
use tokio_postgres::Client;

const PROFILE: &str = "FREE_REPORT_64";
const HOUR: f64 = 3600.0;
const DAYS: [&str; 5] = ["2025-12-08", "2025-12-09", "2025-12-10", "2025-12-11", "2025-12-12"];

async fn ready(test: &str) -> (Scratch, Client) {
    let scratch = Scratch::new(test).await;
    let mut client = scratch.client().await;
    migrate::apply(&mut client, &migrate::embedded().unwrap()).await.unwrap();
    work::load_calendar(&mut client, &serde_json::from_str(test_support::CALENDAR).unwrap()).await.unwrap();
    let fixtures = test_support::fixtures();
    let doc = universe::read_responses(&fixtures.join("engine-v1-PROFILE.json"), &fixtures.join("intrinio-universe")).unwrap();
    universe::store(&mut client, &doc).await.unwrap();
    (scratch, client)
}

/// A build named `name` publishing every profile of the slice (one image, every layer), registered.
async fn registered(client: &mut Client, name: &str) -> String {
    let slots: Vec<Value> = inventories().iter().flat_map(|i| i["slots"].as_array().unwrap().clone()).collect();
    build::register(client, &with_day_local(json!({"engine_build": name, "slots": slots}))).await.unwrap();
    name.to_owned()
}

async fn admit(client: &Client, build: &str) {
    build::admit(client, build, &json!({"checklist": "drain test", "by": "cargo test"})).await.unwrap();
}

fn unique(name: &str) -> String {
    static SENT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    format!("{name}-{}", SENT.fetch_add(1, std::sync::atomic::Ordering::Relaxed))
}

/// `day`'s base and day-local revisions under the block's lease, as a day block sends them; not yet done.
async fn publish_day(client: &mut Client, build: &str, claim: &Claim, day: &str) -> Result<(i64, i64), String> {
    let (mut h, s, f) = parts(BASE);
    (h.represented_date, h.engine_build) = (day.into(), build.into());
    let path = bundle(&unique(&format!("c077-{day}-{}", claim.job_id)), &h, &s, &f);
    let base = publish_for_lease(client, &path, &claim.token).await;
    std::fs::remove_file(&path).unwrap();
    let base = base.map_err(|e| e.to_string())?.revision_id;
    let (h, s, f) = day_local_parts(build, day, base);
    let path = bundle(&unique(&format!("c077-local-{day}")), &h, &s, &f);
    let local = publish_for_lease(client, &path, &claim.token).await;
    std::fs::remove_file(&path).unwrap();
    Ok((base, local.map_err(|e| e.to_string())?.revision_id))
}

/// The day's reference check as its worker reports it (one that timed out: the account alone).
fn check(day: &str, base: i64, local: i64) -> refcheck::Checked {
    let a = json!({
        "schema": SCHEMA, "session": day, "outcome": "TIMEOUT", "why": "its process group was killed",
        "wall_seconds": 10.0, "suite_seconds": 9.0, "cpu_seconds": null, "cpu_complete": false, "jobs": 6, "deadline_seconds": 7200,
        "revisions": [base, local], "counts": null, "summary": null,
    });
    let mut gz = GzEncoder::new(Vec::new(), Compression::default());
    gz.write_all(a.to_string().as_bytes()).unwrap();
    refcheck::check(gz.finish().unwrap(), day).unwrap()
}

/// Runs `build`'s claimable ordered pass, if any; returns its day.
async fn run_pass(client: &mut Client, build: &str) -> Option<String> {
    let pass = work::claim(client, Kind::OrderedPass, build, "pass", HOUR).await.unwrap()?;
    let day = pass.sessions[0].clone();
    let base: i64 = client
        .query_one(
            "SELECT revision_id FROM vyreon.day_revision WHERE represented_date = $1::text::date AND state = 'PUBLISHED' AND base_revision IS NULL",
            &[&day],
        )
        .await
        .unwrap()
        .get(0);
    let (mut h, s, f) = parts(DERIVED);
    (h.represented_date, h.base_revision, h.engine_build) = (day.clone(), Some(base), build.into());
    let path = bundle(&unique(&format!("c077-derive-{day}")), &h, &s, &f);
    publish_for_lease(client, &path, &pass.token).await.unwrap();
    std::fs::remove_file(&path).unwrap();
    work::finish(client, &pass.token).await.unwrap();
    Some(day)
}

async fn count(client: &Client, sql: &str) -> i64 {
    client.query_one(sql, &[]).await.unwrap().get(0)
}

async fn job(client: &Client, job: i64) -> (String, String, String, Option<String>) {
    let r = client.query_one("SELECT state, first_session::text, last_session::text, next_session::text FROM core.job WHERE job_id = $1", &[&job]).await.unwrap();
    (r.get(0), r.get(1), r.get(2), r.get(3))
}

async fn notices(client: &Client) -> Vec<String> {
    client.query("SELECT message FROM core.notice ORDER BY notice_id", &[]).await.unwrap().iter().map(|r| r.get(0)).collect()
}

/// The release of 2026-11-24 deleted 8 running blocks' first days (hours each). Now: two blocks of the old
/// build run when the release hands over, one on the second day of three (its first published), one on
/// the first of two. The hand-over withdraws the old build and carries the passes and each block's days
/// after its current one at once; both leases go on. The first finishes its day: done says it was the
/// last, its reference check ends its lease and the job is DONE; a further publish under it is refused
/// as gone. The second never finishes: at the bound it is stopped and its day carried to the successor.
/// The successor computes the rest, and the passes run in date order once each day is published.
// Origin (real failure): C-077: the release of 2026-11-24 deleted 8 running blocks' first days (hours each)
#[tokio::test]
#[ignore = "requires a disposable PostgreSQL server (VYREON_CORE_TEST_PG)"]
async fn a_release_lets_running_blocks_finish_their_day() {
    let (scratch, mut client) = ready("c077_drain").await;
    let old = registered(&mut client, "slice-old-image").await;
    admit(&client, &old).await;
    work::schedule(&mut client, Kind::DayBlock, PROFILE, &old, DAYS[0], DAYS[4], 3).await.unwrap();
    work::schedule(&mut client, Kind::OrderedPass, PROFILE, &old, DAYS[0], DAYS[4], 1).await.unwrap();
    let a = work::claim(&mut client, Kind::DayBlock, &old, "pod-a", HOUR).await.unwrap().unwrap();
    let b = work::claim(&mut client, Kind::DayBlock, &old, "pod-b", HOUR).await.unwrap().unwrap();
    assert_eq!((a.sessions.len(), b.sessions.len()), (3, 2));
    publish_day(&mut client, &old, &a, DAYS[0]).await.unwrap();
    assert!(!work::day_done(&mut client, &a.token, DAYS[0]).await.unwrap(), "days remain in the block");

    // the release: the successor registered, the hand-over previewed and done
    let new = registered(&mut client, "slice-new-image").await;
    let preview = build::hand_over(&mut client, &old, &new, "release 3", true, None).await.unwrap();
    let draining: Vec<(i64, &str, &str)> = preview.draining.iter().map(|d| (d.job, d.worker.as_str(), d.session.as_str())).collect();
    assert_eq!(draining, [(a.job_id, "pod-a", DAYS[1]), (b.job_id, "pod-b", DAYS[3])]);
    let carried: Vec<(String, String, String, String)> = preview.carried.iter().map(|c| (c.kind.clone(), c.state.clone(), c.first.clone(), c.last.clone())).collect();
    let mut expected = vec![
        ("DAY_BLOCK".to_owned(), "DRAINING".to_owned(), DAYS[2].to_owned(), DAYS[2].to_owned()),
        ("DAY_BLOCK".to_owned(), "DRAINING".to_owned(), DAYS[4].to_owned(), DAYS[4].to_owned()),
    ];
    expected.extend(DAYS.iter().map(|d| ("ORDERED_PASS".to_owned(), "QUEUED".to_owned(), d.to_string(), d.to_string())));
    assert_eq!(carried, expected);
    assert_eq!(job(&client, a.job_id).await.2, DAYS[2], "a preview changes nothing");
    let handed = build::hand_over(&mut client, &old, &new, "release 3", false, Some(&preview.token)).await.unwrap();
    assert!(handed.withdrew && handed.hand_over_id.is_some());
    // both blocks still hold their leases, cut to their current day; the old build claims nothing more
    assert_eq!(job(&client, a.job_id).await, ("LEASED".into(), DAYS[0].into(), DAYS[1].into(), Some(DAYS[1].into())));
    assert_eq!(job(&client, b.job_id).await, ("LEASED".into(), DAYS[3].into(), DAYS[3].into(), Some(DAYS[3].into())));
    assert!(work::heartbeat(&mut client, &a.token, HOUR).await.is_ok() && work::heartbeat(&mut client, &b.token, HOUR).await.is_ok());
    let live = build::drains(&client).await.unwrap();
    assert_eq!(live.iter().map(|d| d["worker"].as_str().unwrap()).collect::<Vec<_>>(), ["pod-a", "pod-b"]);
    assert!(notices(&client).await.iter().any(|n| n.contains("2 running day blocks finishing their day first")));
    let refused = build::hand_over(&mut client, &old, &new, "again", true, None).await.unwrap_err();
    assert!(refused.contains("no unfinished work"), "{refused}");
    admit(&client, &new).await;

    // the successor starts on the carried days at once
    let n1 = work::claim(&mut client, Kind::DayBlock, &new, "pod-c", HOUR).await.unwrap().unwrap();
    assert_eq!(n1.sessions, [DAYS[2]]);
    // the first pass runs; the second waits for the draining day
    assert_eq!(run_pass(&mut client, &new).await.as_deref(), Some(DAYS[0]));
    assert_eq!(run_pass(&mut client, &new).await, None, "the pass of a day a draining block computes waits for it");

    // block a finishes its day: its last; the lease lives on for the day's check
    let (base, local) = publish_day(&mut client, &old, &a, DAYS[1]).await.unwrap();
    assert!(work::day_done(&mut client, &a.token, DAYS[1]).await.unwrap(), "the draining block's day is its last");
    assert!(work::heartbeat(&mut client, &a.token, HOUR).await.is_ok());
    assert_eq!(run_pass(&mut client, &new).await.as_deref(), Some(DAYS[1]), "the day is published: its pass runs");
    refcheck::put(&mut client, &a.token, &check(DAYS[1], base, local)).await.unwrap();
    assert_eq!(job(&client, a.job_id).await.0, "DONE");
    assert!(matches!(work::heartbeat(&mut client, &a.token, HOUR).await, Err(LeaseError::Gone)), "its lease ended with the check");
    // a worker of an engine before C-077 goes on to its next day: refused, nothing written
    let gone = publish_day(&mut client, &old, &a, DAYS[2]).await.unwrap_err();
    assert!(gone.to_lowercase().contains("lease"), "{gone}");
    assert_eq!(count(&client, "SELECT count(*) FROM vyreon.day_revision WHERE represented_date = '2025-12-10'").await, 0);

    // block b never finishes: at the bound it is stopped and its day is the successor's
    work::sweep(&mut client).await.unwrap();
    assert_eq!(job(&client, b.job_id).await.0, "LEASED", "within its bound it runs on");
    client.execute("UPDATE core.drain SET until = now() - interval '1 second' WHERE lease_id = (SELECT lease_id FROM core.lease WHERE job_id = $1)", &[&b.job_id]).await.unwrap();
    work::sweep(&mut client).await.unwrap();
    assert_eq!(job(&client, b.job_id).await.0, "CANCELLED");
    assert!(matches!(work::heartbeat(&mut client, &b.token, HOUR).await, Err(LeaseError::Gone)));
    let carried: (i64, String) = {
        let r = client
            .query_one("SELECT d.carried_job, j.engine_build FROM core.drain d JOIN core.job j ON j.job_id = d.carried_job WHERE d.job_id = $1", &[&b.job_id])
            .await
            .unwrap();
        (r.get(0), r.get(1))
    };
    assert_eq!(carried.1, new);
    assert_eq!(job(&client, carried.0).await, ("QUEUED".into(), DAYS[3].into(), DAYS[3].into(), Some(DAYS[3].into())));
    assert_eq!(count(&client, "SELECT count(*) FROM core.drain WHERE settled_at IS NULL").await, 0, "both drains settled");
    let log = notices(&client).await;
    assert!(log.iter().any(|n| n.contains(&format!("Draining day block job {} of build {old} finished {}", a.job_id, DAYS[1]))), "{log:?}");
    assert!(log.iter().any(|n| n.contains(&format!("Draining day block job {} stopped at its bound", b.job_id))), "{log:?}");
    assert!(log.iter().any(|n| n.contains(&format!("the day is build {new}'s, job {}", carried.0))), "{log:?}");
    assert!(build::drains(&client).await.unwrap().is_empty());

    // the successor computes the rest; the passes run in date order
    publish_day(&mut client, &new, &n1, DAYS[2]).await.unwrap();
    work::day_done(&mut client, &n1.token, DAYS[2]).await.unwrap();
    work::finish(&mut client, &n1.token).await.unwrap();
    while let Some(block) = work::claim(&mut client, Kind::DayBlock, &new, "pod-d", HOUR).await.unwrap() {
        for day in block.sessions.clone() {
            publish_day(&mut client, &new, &block, &day).await.unwrap();
            work::day_done(&mut client, &block.token, &day).await.unwrap();
        }
        work::finish(&mut client, &block.token).await.unwrap();
    }
    let mut ran = Vec::new();
    while let Some(day) = run_pass(&mut client, &new).await {
        ran.push(day);
    }
    assert_eq!(ran, &DAYS[2..]);
    scratch.drop().await;
}

/// release.sh's query (C-172, step 5's `nightly_stopped`) of the nightly leases a hand-over from `old` to `new` would stop,
/// as the script sends it.
async fn nightly_stopped(client: &Client, old: &str, new: &str) -> Vec<(i64, String)> {
    let script = include_str!("../../../deploy/k8s/ops/release.sh");
    let body = script.split("nightly_stopped() {").nth(1).and_then(|b| b.split("\n}").next()).expect("release.sh's nightly_stopped");
    let sql = body.split("sql \"").nth(1).and_then(|b| b.rsplit_once('"')).expect("its query").0;
    let sql = sql.replace("\\\"", "\"").replace("$OLD", old).replace("$BUILD", new);
    client.query(sql.as_str(), &[]).await.unwrap().iter().map(|r| (r.get(0), r.get(1))).collect()
}

/// X18 (C-172): the release of 2026-11-24 21:02 UTC withdrew build 5f637983 under the nightly of 2026-11-23 and ended its
/// day block's lease (job 20563, granted 14:03): 7 hours of the day lost, computed again under the successor 1ae946f7,
/// which read what 5f637983 published (`core.reads_days_of`). Now: the nightly queued by core itself (priority 1) for its
/// own build; while its tape capture runs, release.sh's step 5 waits for it (the hand-over would stop it); its day block
/// running under the daily worker drains: the hand-over carries the nightly's history pass and lets the block finish
/// the day, which publishes under the old build; the successor's pass then runs on it.
// Origin (real failure): 2026-11-24 21:02 UTC: a release cancelled the 2026-11-23 nightly's day block, job 20563 (7 h)
#[tokio::test]
#[ignore = "requires a disposable PostgreSQL server (VYREON_CORE_TEST_PG)"]
async fn a_release_lets_the_running_nightly_publish() {
    const NIGHT: &str = "2026-11-23";
    let (scratch, mut client) = ready("c172_nightly").await;
    let old = registered(&mut client, "slice-5f637983").await;
    admit(&client, &old).await;
    let daily = core_db::daily::Daily { profile: PROFILE.into(), build: old.clone(), from: NIGHT.into() };
    let queued = core_db::daily::queue_due(&mut client, &daily, "2026-11-24 14:00:00+00").await.unwrap();
    assert_eq!(queued.iter().map(|q| (q.session.as_str(), q.jobs.len())).collect::<Vec<_>>(), [(NIGHT, 3)]);
    let new = registered(&mut client, "slice-1ae946f7").await;

    // its tape capture runs: the hand-over would stop it, so release.sh waits
    let tape = work::claim_as(&mut client, Kind::Tape, &old, "tape-h2x4s-bsb64", HOUR, true).await.unwrap().unwrap();
    assert_eq!(nightly_stopped(&client, &old, &new).await, [(tape.job_id, "TAPE".to_owned())]);
    client.execute("UPDATE core.job SET state = 'DONE', next_session = NULL, finished_at = now() WHERE job_id = $1", &[&tape.job_id]).await.unwrap();
    client.execute("UPDATE core.lease SET ended_at = now(), outcome = 'DONE' WHERE job_id = $1", &[&tape.job_id]).await.unwrap();

    // its day block runs under the daily worker: the drain takes it, release.sh does not wait
    let nightly = work::claim_as(&mut client, Kind::DayBlock, &old, "day-block-daily-pxpsn-grtjr", HOUR, true).await.unwrap().unwrap();
    assert_eq!(nightly.sessions, [NIGHT]);
    assert!(nightly_stopped(&client, &old, &new).await.is_empty());
    let preview = build::hand_over(&mut client, &old, &new, "release of 2026-11-24", true, None).await.unwrap();
    assert_eq!(preview.draining.iter().map(|d| (d.job, d.session.as_str())).collect::<Vec<_>>(), [(nightly.job_id, NIGHT)]);
    let carried: Vec<(String, String)> = preview.carried.iter().map(|c| (c.kind.clone(), c.first.clone())).collect();
    assert_eq!(carried, [("ORDERED_PASS".to_owned(), NIGHT.to_owned())]);
    build::hand_over(&mut client, &old, &new, "release of 2026-11-24", false, Some(&preview.token)).await.unwrap();
    admit(&client, &new).await;
    assert_eq!(run_pass(&mut client, &new).await, None, "the nightly's pass waits for its day");

    // the nightly finishes its day under the withdrawn build and publishes it; the successor's pass runs on it
    publish_day(&mut client, &old, &nightly, NIGHT).await.unwrap();
    assert!(work::day_done(&mut client, &nightly.token, NIGHT).await.unwrap());
    work::finish(&mut client, &nightly.token).await.unwrap();
    assert_eq!(job(&client, nightly.job_id).await.0, "DONE");
    assert_eq!(run_pass(&mut client, &new).await.as_deref(), Some(NIGHT));
    let published: i64 = count(&client, "SELECT count(*) FROM vyreon.day_revision WHERE represented_date = '2026-11-23' AND state = 'PUBLISHED'").await;
    assert_eq!(published, 3, "base, day-local and history");
    scratch.drop().await;
}

/// The progress headline counts a day published by any build once, against every session a backfill block was
/// scheduled over (live, 2026-11-25: "17 of 599" with 18 published: 2024-08-15 was published by job 21821, whose
/// remaining range a hand-over replaced, so it lay in no unfinished or done job).
// Origin (real failure): live 2026-11-25: the headline read '17 of 599' with 18 published (2024-08-15 by job 21821)
#[tokio::test]
#[ignore = "requires a disposable PostgreSQL server (VYREON_CORE_TEST_PG)"]
async fn a_day_published_by_a_replaced_block_counts_once() {
    let (scratch, mut client) = ready("c077_headline").await;
    let old = registered(&mut client, "slice-old-image").await;
    admit(&client, &old).await;
    work::schedule(&mut client, Kind::DayBlock, PROFILE, &old, DAYS[0], DAYS[2], 3).await.unwrap();
    let a = work::claim(&mut client, Kind::DayBlock, &old, "pod-a", HOUR).await.unwrap().unwrap();
    publish_day(&mut client, &old, &a, DAYS[0]).await.unwrap();
    work::day_done(&mut client, &a.token, DAYS[0]).await.unwrap();
    // the block's range replaced whole (as job 21821's): its published day lies in no live or done job
    client.execute("UPDATE core.lease SET ended_at = now(), outcome = 'CANCELLED' WHERE job_id = $1", &[&a.job_id]).await.unwrap();
    client.execute("UPDATE core.job SET state = 'CANCELLED', finished_at = now() WHERE job_id = $1", &[&a.job_id]).await.unwrap();
    let new = registered(&mut client, "slice-new-image").await;
    admit(&client, &new).await;
    work::schedule(&mut client, Kind::DayBlock, PROFILE, &new, DAYS[1], DAYS[2], 3).await.unwrap();
    let now: String = client.query_one("SELECT now()::text", &[]).await.unwrap().get(0);
    let post = core_db::progress::preview(&mut client, PROFILE, &now).await.unwrap().join("\n");
    // C-091: the database line counts the current build's days against every session a block covered, once
    assert!(post.starts_with("Database: 0 of 3 days kept (current build)"), "{post}");
    scratch.drop().await;
}
