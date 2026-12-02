//! The job queue on real sessions (the engine's calendar at engine-v1, `fixtures/engine-v1-sessions.json`),
//! the real builds of the droplet's 2025-12-10 and, for the ordered pass, that day's slice
//! published. Run with `cargo test -- --ignored`.
use test_support::Scratch;
use test_support::slice::{inventories, reading, with_day_local};
use core_db::work::{self, Kind};
use core_db::{build, migrate, universe, watch};
use serde_json::{Value, json};
use tokio_postgres::Client;

const PROFILE: &str = "FREE_REPORT_64";
const HOUR: f64 = 3600.0;

/// A migrated database with the calendar and the slice's two builds; returns their ids (base, derived).
/// The base build publishes each day's day-local revision as well (C-031), as a day block does; the
/// derived build registers the profiles its pass reads (`reading`).
async fn ready(test: &str) -> (Scratch, Client, String, String) {
    let scratch = Scratch::new(test).await;
    let mut client = scratch.client().await;
    migrate::apply(&mut client, &migrate::embedded().unwrap()).await.unwrap();
    let calendar: Value = serde_json::from_str(test_support::CALENDAR).unwrap();
    assert_eq!(work::load_calendar(&mut client, &calendar).await.unwrap(), 2261);
    // a published day is checked against the universe's members listed that day
    let fixtures = test_support::fixtures();
    let doc = universe::read_responses(&fixtures.join("engine-v1-PROFILE.json"), &fixtures.join("intrinio-universe")).unwrap();
    universe::store(&mut client, &doc).await.unwrap();
    let mut builds = Vec::new();
    for (i, inventory) in inventories().into_iter().enumerate() {
        let inventory = if i == 0 { with_day_local(inventory) } else { reading(inventory) };
        builds.push(build::register(&mut client, &inventory).await.unwrap().engine_build);
    }
    let derived = builds.pop().unwrap();
    (scratch, client, builds.pop().unwrap(), derived)
}

async fn admit(client: &Client, build: &str) {
    build::admit(client, build, &json!({"checklist": "queue test", "by": "cargo test"})).await.unwrap();
}

async fn count(client: &Client, sql: &str) -> i64 {
    client.query_one(sql, &[]).await.unwrap().get(0)
}

/// `pods` claims of tape work at the same moment (each on its own connection, released together by
/// a barrier); returns what each got.
async fn claim_at_once(scratch: &Scratch, b: &str, pods: usize) -> Vec<Option<i64>> {
    let barrier = std::sync::Arc::new(tokio::sync::Barrier::new(pods));
    let mut claims = Vec::new();
    for i in 0..pods {
        let (mut worker, b, barrier) = (scratch.client().await, b.to_owned(), barrier.clone());
        claims.push(tokio::spawn(async move {
            barrier.wait().await;
            work::claim(&mut worker, Kind::Tape, &b, &format!("pod-{i}"), HOUR).await.unwrap().map(|c| c.job_id)
        }));
    }
    let mut got = Vec::new();
    for claim in claims {
        got.push(claim.await.unwrap());
    }
    got
}

/// C-065 (the claim race of 2026-11-22: 24 tape pods claiming at once, about half found "no job to
/// claim" while 195 were claimable). Many claims at once over N claimable jobs lease exactly
/// min(N, claims) distinct jobs: none finds nothing while a job is left, and none is leased twice.
/// The real calendar's sessions 2020-01-02 to 2026-12-31, a tape job each (1,759: a queue as long as
/// a full build's, so each claim's look at it takes as long as on the cluster, where the race showed);
/// several rounds, since the race needs one claim's snapshot taken before another's commit and its
/// row lock after it. Then the last 10 jobs under 32 claims: exactly 10 leased.
// Origin (real failure): C-065: the claim race of 2026-11-22, 24 tape pods claiming at once, about half found 'no job to claim' while 195 were claimable
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "requires a disposable PostgreSQL server (VYREON_CORE_TEST_PG)"]
async fn claims_at_once_each_lease_a_job_while_any_is_claimable() {
    let (scratch, mut client, b, _) = ready("claim_race").await;
    admit(&client, &b).await;
    work::schedule(&mut client, Kind::Tape, PROFILE, &b, "2020-01-02", "2026-12-31", 1).await.unwrap();
    let total = count(&client, "SELECT count(*) FROM core.job WHERE kind = 'TAPE' AND state = 'QUEUED'").await;
    assert_eq!(total, 1759);
    let pods = 32;
    let mut leased = Vec::new();
    for round in 0..8 {
        let got = claim_at_once(&scratch, &b, pods).await;
        let jobs: Vec<i64> = got.iter().flatten().copied().collect();
        assert_eq!(jobs.len(), pods, "round {round}: {pods} claims at once over {} claimable jobs each lease one", total as usize - leased.len());
        leased.extend(jobs);
    }
    assert_eq!(count(&client, "SELECT count(*) FROM core.claim_miss").await, 0, "no claim found nothing while work waited");
    // all but the last 10 claimable jobs cancelled: 32 claims at once lease exactly those 10
    let gone = count(&client, "WITH c AS (UPDATE core.job SET state = 'CANCELLED' WHERE state = 'QUEUED'
                                          AND job_id NOT IN (SELECT job_id FROM core.job WHERE state = 'QUEUED' ORDER BY job_id DESC LIMIT 10) RETURNING 1)
                                SELECT count(*) FROM c").await;
    assert_eq!(gone, total - 8 * pods as i64 - 10);
    let got = claim_at_once(&scratch, &b, pods).await;
    let last: Vec<i64> = got.iter().flatten().copied().collect();
    assert_eq!(last.len(), 10, "32 claims over the last 10 jobs lease all 10");
    leased.extend(last);
    assert_eq!(count(&client, "SELECT count(*) FROM core.claimable_job").await, 0);
    let mut distinct = leased.clone();
    distinct.sort();
    distinct.dedup();
    assert_eq!(distinct.len(), leased.len(), "no job leased twice");
    assert_eq!(count(&client, "SELECT count(*) FROM core.lease WHERE ended_at IS NULL").await, leased.len() as i64);
    scratch.drop().await;
}

/// C-101 (owner, 2026-11-26: "the nightly should never get paused. that is a essential thing to keep going";
/// 2026-11-27: "the system needs to eventually function without you"). Until now a tape job out of attempts and
/// a bundle core refused each paused the whole queue until someone ran `queue resume`. Now each is contained to
/// its job and day: tape jobs failing one after another pause nothing, are alerted (JOB_FAILED), and no longer
/// hold the day blocks (a block's own fill captures the tapes core has no cache of); the nightly's work is
/// still handed out beside them; a refused bundle leaves its day one more attempt, and the second refusal sets
/// the day aside as any day out of attempts (C-094), the rest of the queue going on.
// Origin (real failure): C-101 (owner 2026-11-26: the nightly paused; 'should never get paused'): a failed tape job or refused bundle paused the whole queue until resumed by hand
#[tokio::test]
#[ignore = "requires a disposable PostgreSQL server (VYREON_CORE_TEST_PG)"]
async fn nothing_pauses_the_queue_by_itself() {
    let (scratch, mut client, b, _) = ready("no_pause").await;
    admit(&client, &b).await;
    let paused = "SELECT count(*) FROM core.queue_control WHERE paused";
    work::schedule(&mut client, Kind::Tape, PROFILE, &b, "2025-12-10", "2025-12-12", 1).await.unwrap();
    work::schedule(&mut client, Kind::DayBlock, PROFILE, &b, "2025-12-10", "2025-12-12", 1).await.unwrap();
    // the nightly's work: the last session's tape and day (priority 1, C-051)
    client.execute("UPDATE core.job SET priority = 1 WHERE first_session = '2025-12-12'", &[]).await.unwrap();
    assert!(work::claim(&mut client, Kind::DayBlock, &b, "day-1", HOUR).await.unwrap().is_none(), "the day blocks wait for the queued tapes");
    // two backfill tape jobs fail for the last time, one after the other (the backfill's are taken first by a
    // worker that is not the daily one only when no daily job is claimable: fail each by its session)
    let why = "replay_capture failed: the provider's listing of the session's tape is gone";
    for session in ["2025-12-10", "2025-12-11"] {
        loop {
            let job: i64 = client.query_one("SELECT job_id FROM core.job WHERE kind = 'TAPE' AND first_session = $1::text::date", &[&session]).await.unwrap().get(0);
            let state: String = client.query_one("SELECT state FROM core.job WHERE job_id = $1", &[&job]).await.unwrap().get(0);
            if state == "FAILED" {
                break;
            }
            // hold the other tapes back so this session's is the one claimed
            client.execute("UPDATE core.job SET state = 'CANCELLED' WHERE kind = 'TAPE' AND state = 'QUEUED' AND job_id <> $1", &[&job]).await.unwrap();
            let claim = work::claim(&mut client, Kind::Tape, &b, "tape-1", HOUR).await.unwrap().unwrap();
            client.execute("UPDATE core.job SET state = 'QUEUED' WHERE kind = 'TAPE' AND state = 'CANCELLED'", &[]).await.unwrap();
            assert_eq!(claim.job_id, job);
            work::fail(&mut client, &claim.token, &format!("tape {session}"), why, "").await.unwrap();
        }
        assert_eq!(count(&client, paused).await, 0, "a tape job out of attempts pauses nothing ({session})");
    }
    let said: Vec<String> = client
        .query("SELECT message FROM core.notice WHERE message LIKE 'Tape job for %' ORDER BY notice_id", &[])
        .await
        .unwrap()
        .iter()
        .map(|r| r.get(0))
        .collect();
    let job10: i64 = client.query_one("SELECT job_id FROM core.job WHERE kind = 'TAPE' AND first_session = '2025-12-10'", &[]).await.unwrap().get(0);
    assert_eq!(said.len(), 2);
    assert_eq!(
        said[0],
        format!("Tape job for 2025-12-10 failed for the last time (job {job10}): tape 2025-12-10: {why}. Nothing is paused: the day blocks capture that session's tapes themselves.")
    );
    // both are alerted, each once, and the queue is not a problem
    let s = watch::Settings { profile: PROFILE.into(), deadlines_from: None, volume_bytes: None, deadline_hour: 10, daily: None, archive: None, refcheck_from: None, backup_days: None, spend: None, recompute: None, refcheck_rerun_hours: None, phase: None };
    let now = watch::now(&client).await.unwrap();
    let change = watch::check(&mut client, &s, &now).await.unwrap();
    let failed: Vec<&String> = change.opened.iter().filter(|o| o.starts_with("Tape job for ")).collect();
    assert_eq!(failed.len(), 2, "{:?}", change.opened);
    assert!(failed[0].starts_with("Tape job for 2025-12-10 failed for the last time: "), "{failed:?}");
    assert!(!change.opened.iter().any(|o| o.starts_with("Work queue paused")), "{:?}", change.opened);
    // the nightly's tape job is still handed out while the failed ones stand
    let nightly = work::claim_as(&mut client, Kind::Tape, &b, "tape-daily", HOUR, true).await.unwrap().unwrap();
    assert_eq!(nightly.sessions, ["2025-12-12"]);
    // the failed tapes hold no day block: the first two days are claimable, the third waits for its running tape
    let day = work::claim(&mut client, Kind::DayBlock, &b, "day-1", HOUR).await.unwrap().unwrap();
    assert_eq!(day.sessions, ["2025-12-10"]);
    let next = work::claim(&mut client, Kind::DayBlock, &b, "day-2", HOUR).await.unwrap().unwrap();
    assert_eq!(next.sessions, ["2025-12-11"]);
    assert!(work::claim(&mut client, Kind::DayBlock, &b, "day-3", HOUR).await.unwrap().is_none(), "the nightly's day waits for its tape, which is running");

    // a bundle core refuses: the first refusal leaves the day one more attempt
    async fn refuse(client: &Client, token: String) -> bool {
        let held = work::held(client, &token).await.unwrap();
        work::bundle_refused(client, &held, "unreadable bundle: unexpected end of file").await.unwrap()
    }
    assert!(!refuse(&client, day.token.clone()).await, "not held at the first refusal");
    assert!(!refuse(&client, day.token.clone()).await, "the same lease's second bundle is the same refusal");
    assert_eq!(count(&client, "SELECT count(*) FROM core.bundle_refusal").await, 1);
    let stop = "stop: 2025-12-10 not published: refused by vyreon-core: 422 Unprocessable Entity: unreadable bundle: unexpected end of file";
    assert!(work::fail(&mut client, &day.token, "day 2025-12-10", stop, "").await.unwrap(), "queued once more");
    assert_eq!(count(&client, paused).await, 0);
    // the second attempt's bundle is refused too: the day is held and set aside, the queue goes on
    let again = work::claim(&mut client, Kind::DayBlock, &b, "day-1", HOUR).await.unwrap().unwrap();
    assert_eq!((again.job_id, again.sessions.clone()), (day.job_id, vec!["2025-12-10".to_owned()]));
    assert!(refuse(&client, again.token.clone()).await, "held at the second refusal");
    assert!(!work::fail(&mut client, &again.token, "day 2025-12-10", stop, "").await.unwrap(), "not queued again");
    let state: String = client.query_one("SELECT state FROM core.job WHERE job_id = $1", &[&day.job_id]).await.unwrap().get(0);
    assert_eq!(state, "FAILED");
    assert_eq!(count(&client, paused).await, 0, "a refused bundle pauses nothing");
    let log: Vec<String> = client
        .query("SELECT message FROM core.notice WHERE message LIKE 'Bundle of %' ORDER BY notice_id", &[])
        .await
        .unwrap()
        .iter()
        .map(|r| r.get(0))
        .collect();
    assert_eq!(
        log,
        [
            format!("Bundle of 2025-12-10 refused by core (job {}, day-1): unreadable bundle: unexpected end of file; the day is tried once more. Nothing is paused.", day.job_id),
            format!(
                "Bundle of 2025-12-10 refused by core (job {}, day-1): unreadable bundle: unexpected end of file; refused again: nothing more is tried on that day until a new build or `vyreon-core queue retry-failed`. Nothing is paused.",
                day.job_id
            ),
        ]
    );
    let now = watch::now(&client).await.unwrap();
    let change = watch::check(&mut client, &s, &now).await.unwrap();
    assert!(change.opened.iter().any(|o| o.starts_with("Day 2025-12-10 failed for the last time: ")), "{:?}", change.opened);
    // the other day's block is still running under its lease, untouched
    assert_eq!(count(&client, "SELECT count(*) FROM core.lease WHERE ended_at IS NULL AND worker = 'day-2'").await, 1);
    scratch.drop().await;
}

/// C-151 (fix list X4): the nightly's day block waits only for the tapes its days read, the 252 sessions before it
/// (engine D-310), and those tapes are taken before the rest of a tape backfill. Before, it waited for every unfinished
/// tape job up to its session: 2026-11-25's nightly (job 30062) was held 2 h 50 min by 97 backfill tape jobs, and a tape
/// backfill back to 2023-05-24 would hold it for days. On the real calendar: the backfill's tape jobs 2023-05-24 to
/// 2026-11-24 and the nightly of 2026-11-25.
// Origin (real failure): 2026-11-25's nightly day block (job 30062) claimable only at 09:39 MT, after the last of 97 backfill tape jobs (C-151, read on production 2026-12-01)
#[tokio::test]
#[ignore = "requires a disposable PostgreSQL server (VYREON_CORE_TEST_PG)"]
async fn the_nightly_waits_only_for_the_tapes_it_reads_and_they_go_first() {
    let (scratch, mut client, b, _) = ready("tape_window").await;
    admit(&client, &b).await;
    work::schedule(&mut client, Kind::Tape, PROFILE, &b, "2023-05-24", "2026-11-25", 1).await.unwrap();
    work::schedule(&mut client, Kind::DayBlock, PROFILE, &b, "2026-11-25", "2026-11-25", 1).await.unwrap();
    client.execute("UPDATE core.job SET priority = 1 WHERE first_session = '2026-11-25'", &[]).await.unwrap();
    let from: String = client.query_one("SELECT core.tape_history_start('2026-11-25')::text", &[]).await.unwrap().get(0);
    let window = count(&client, &format!("SELECT count(*) FROM core.session WHERE session >= '{from}' AND session < '2026-11-25'")).await;
    assert_eq!((from.as_str(), window), ("2025-11-24", 252));
    // the day waits for its own tape and its window's
    let t = std::time::Instant::now();
    assert!(work::claim(&mut client, Kind::DayBlock, &b, "day-1", HOUR).await.unwrap().is_none(), "the nightly's tapes are not done");
    eprintln!("a day block's claim over {} tape jobs: {:?}", count(&client, "SELECT count(*) FROM core.job WHERE kind = 'TAPE'").await, t.elapsed());
    // the daily worker takes the nightly's own tape; a backfill worker the window's oldest, not the backfill's
    let nightly = work::claim_as(&mut client, Kind::Tape, &b, "tape-daily", HOUR, true).await.unwrap().unwrap();
    assert_eq!(nightly.sessions, ["2026-11-25"]);
    let first = work::claim(&mut client, Kind::Tape, &b, "tape-1", HOUR).await.unwrap().unwrap();
    assert_eq!(first.sessions, [from.clone()]);
    // the window's tapes done (the nightly's own still running): the day still waits for its own
    client.execute("UPDATE core.job SET state = 'DONE', finished_at = now() WHERE kind = 'TAPE' AND first_session BETWEEN $1::text::date AND '2026-11-24'", &[&from]).await.unwrap();
    assert!(work::claim(&mut client, Kind::DayBlock, &b, "day-1", HOUR).await.unwrap().is_none(), "its own tape is running");
    client.execute("UPDATE core.job SET state = 'DONE', finished_at = now() WHERE kind = 'TAPE' AND first_session = '2026-11-25'", &[]).await.unwrap();
    // and then claimable with the backfill's older tape jobs still queued
    let older = count(&client, &format!("SELECT count(*) FROM core.job WHERE kind = 'TAPE' AND state = 'QUEUED' AND first_session < '{from}'")).await;
    let day = work::claim(&mut client, Kind::DayBlock, &b, "day-1", HOUR).await.unwrap().unwrap();
    assert_eq!((day.sessions.clone(), older > 0), (vec!["2026-11-25".to_owned()], true), "{older} older tape jobs queued");
    scratch.drop().await;
}
