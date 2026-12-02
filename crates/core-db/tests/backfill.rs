//! C-086 (the backfill's day blocks ramp up, one at a time until the build has published a real day clean),
//! C-087 (the backfill's stop, one flag) and C-088 (core's downtime costs no lease), owner-approved
//! 2026-11-26. On the real slice of 2025-12-10 (its base and day-local revisions as a day block publishes
//! them, and the engine's real faulted slot of that day) and the engine's calendar. Run with
//! `cargo test -- --ignored`.
use core_db::publish::publish_for_lease;
use core_db::watch::{self};
use core_db::work::{self, Kind, LeaseError};
use core_db::{build, deaths, migrate, progress, universe};
use serde_json::{Value, json};
use test_support::slice::{BASE, bundle, day_local_parts, inventories, parts, with_day_local};
use test_support::{ENGINE_FAULT_BODY_XLB, Scratch};
use tokio_postgres::Client;

const PROFILE: &str = "FREE_REPORT_64";
const HOUR: f64 = 3600.0;
const DAY: &str = "2025-12-10";

/// A migrated database with the calendar, the universe and the slice's base build, admitted.
async fn ready(test: &str) -> (Scratch, Client, String) {
    let scratch = Scratch::new(test).await;
    let mut client = scratch.client().await;
    migrate::apply(&mut client, &migrate::embedded().unwrap()).await.unwrap();
    work::load_calendar(&mut client, &serde_json::from_str(test_support::CALENDAR).unwrap()).await.unwrap();
    let fixtures = test_support::fixtures();
    let doc = universe::read_responses(&fixtures.join("engine-v1-PROFILE.json"), &fixtures.join("intrinio-universe")).unwrap();
    universe::store(&mut client, &doc).await.unwrap();
    let base = build::register(&mut client, &with_day_local(inventories().remove(0))).await.unwrap().engine_build;
    build::admit(&client, &base, &json!({"checklist": "backfill test"})).await.unwrap();
    (scratch, client, base)
}

/// KEDA's own login (group `vyreon_scaler`), which may only execute the count.
async fn scaler(scratch: &Scratch, client: &Client, name: &str) -> Client {
    let login = format!("scaler_{name}_{}", std::process::id());
    client.batch_execute(&format!("DROP ROLE IF EXISTS {login}; CREATE ROLE {login} LOGIN PASSWORD 'scaler-test' IN ROLE vyreon_scaler")).await.unwrap();
    let mut config = scratch.config.clone();
    config.user(&login).password("scaler-test");
    test_support::connect(&config).await
}

async fn counted(scaler: &Client, kind: &str, build: &str, daily: Option<bool>) -> i64 {
    scaler.query_one("SELECT core.scaler_count($1, $2, $3)", &[&kind, &build, &daily]).await.unwrap().get(0)
}

async fn count(client: &Client, sql: &str) -> i64 {
    client.query_one(sql, &[]).await.unwrap().get(0)
}

/// Every backfill day-block lease granted `minutes` earlier than it was (the ramp's clock moved on).
async fn age_leases(client: &Client, minutes: i64) {
    client
        .execute(
            "UPDATE core.lease l SET granted_at = granted_at - make_interval(mins => $1::int) FROM core.job j WHERE j.job_id = l.job_id AND j.kind = 'DAY_BLOCK'",
            &[&(minutes as i32)],
        )
        .await
        .unwrap();
}

/// The slice's base and day-local revisions published under `token`, the day marked done: (base, local).
async fn publish_day(client: &mut Client, build: &str, token: &str, name: &str) -> (i64, i64) {
    let (header, scalars, files) = parts(BASE);
    let path = bundle(&format!("{name}-base"), &header, &scalars, &files);
    let base = publish_for_lease(client, &path, token).await.unwrap().revision_id;
    std::fs::remove_file(&path).unwrap();
    let (lh, ls, lf) = day_local_parts(build, DAY, base);
    let path = bundle(&format!("{name}-day-local"), &lh, &ls, &lf);
    let local = publish_for_lease(client, &path, token).await.unwrap().revision_id;
    std::fs::remove_file(&path).unwrap();
    work::day_done(client, token, DAY).await.unwrap();
    (base, local)
}

/// C-086: KEDA's count for the backfill's day blocks is at most 1, and 0 for `RAMP_MINUTES` after one was
/// leased; until the build has published one real day with no whole-measurement engine fault (its base and day-local
/// revisions counted by the watch), at most one backfill block runs at a time; once it has, one more every
/// `RAMP_MINUTES` whatever runs. A day with a measurement the engine faulted on every asset proves nothing; one
/// with a single asset's fault does (owner, 2026-11-26). The
/// daily session's block always counts; the claim itself is not gated (as C-073's budget).
// Origin (real failure): C-086 ramp after the phase-1 restarts of 2026-11-23..26 (AGENTS 'Running the build'); XLB's real faulted body stored under arranged days
#[tokio::test]
#[ignore = "requires a disposable PostgreSQL server (VYREON_CORE_TEST_PG)"]
async fn backfill_blocks_start_one_at_a_time_until_the_build_published_a_real_day_clean() {
    let (scratch, mut client, build) = ready("backfill_ramp").await;
    let keda = scaler(&scratch, &client, "ramp").await;
    work::schedule(&mut client, Kind::DayBlock, PROFILE, &build, DAY, "2025-12-16", 1).await.unwrap();
    assert_eq!(count(&client, &format!("SELECT core.claimable_count('DAY_BLOCK', '{build}')")).await, 5);
    assert_eq!(counted(&keda, "DAY_BLOCK", &build, Some(false)).await, 1, "one block, not five");
    assert_eq!(counted(&keda, "DAY_BLOCK", &build, None).await, 1);

    // the first block claims: nothing more for the ramp's minutes, nor after them while it is the only proof
    let first = work::claim(&mut client, Kind::DayBlock, &build, "day-block-1", HOUR).await.unwrap().unwrap();
    assert_eq!(first.sessions[0], DAY);
    assert_eq!(counted(&keda, "DAY_BLOCK", &build, Some(false)).await, 0, "leased within the ramp's minutes");
    age_leases(&client, work::RAMP_MINUTES + 1).await;
    assert_eq!(counted(&keda, "DAY_BLOCK", &build, Some(false)).await, 0, "the build has published no real day: one block at a time");
    // a daily session's block counts whatever the backfill does
    client.execute("UPDATE core.job SET priority = 1 WHERE kind = 'DAY_BLOCK' AND first_session = '2025-12-16'", &[]).await.unwrap();
    assert_eq!(counted(&keda, "DAY_BLOCK", &build, Some(true)).await, 1);
    assert_eq!(counted(&keda, "DAY_BLOCK", &build, None).await, 1);
    client.execute("UPDATE core.job SET priority = 0 WHERE kind = 'DAY_BLOCK' AND first_session = '2025-12-16'", &[]).await.unwrap();

    // the day published, with the engine's real faulted slot in its base: counted, it proves nothing
    let (base, local) = publish_day(&mut client, &build, &first.token, "ramp").await;
    let body = ENGINE_FAULT_BODY_XLB.trim_end();
    let body_json: Value = serde_json::from_str(body).unwrap();
    client
        .execute(
            "INSERT INTO vyreon.measurement (revision_id, measurement_id, object_id, represented_date, slot_state, science_version, method_version,
                                             body_sha256, body_text, body, receipt)
             SELECT $1, 'GATE-T', o, $2::text::date, 'DELIVERED', 'engine-fault', 'engine-fault', $3, $4, $5::text::jsonb, '{}' FROM unnest(ARRAY['XLB', 'XLE']) o",
            &[&base, &DAY, &core_contract::sha256_hex(ENGINE_FAULT_BODY_XLB.as_bytes()), &body, &body_json.to_string()],
        )
        .await
        .unwrap();
    assert_eq!(counted(&keda, "DAY_BLOCK", &build, Some(false)).await, 0, "not counted yet: not proven");
    watch::tally_batches(&mut client, &[base, local], None).await.unwrap();
    assert_eq!(count(&client, &format!("SELECT engine_faults::bigint FROM core.revision_tally WHERE revision_id = {base}")).await, 2);
    assert_eq!(counted(&keda, "DAY_BLOCK", &build, Some(false)).await, 0, "a day with a measurement faulted on every asset proves nothing");

    // the same day with one asset's fault left (owner, 2026-11-26: the test is "can the engine execute a small
    // block"; a local fault is a catalog line): proven, so one more block now, though the first still runs
    client.execute("DELETE FROM vyreon.measurement WHERE revision_id = $1 AND measurement_id = 'GATE-T' AND object_id = 'XLE'", &[&base]).await.unwrap();
    client.execute("DELETE FROM core.revision_tally WHERE revision_id = ANY($1)", &[&vec![base, local]]).await.unwrap();
    watch::tally_batches(&mut client, &[base, local], None).await.unwrap();
    // C-141: a day published clean is not enough; the build's canary must have passed (release.sh's last step records it)
    assert!(!client.query_one("SELECT core.build_proven($1)", &[&build]).await.unwrap().get::<_, bool>(0), "no canary recorded");
    core_db::canary::record(&client, &build, "the-last-good-build", &[DAY.to_owned()], &["# verdict: PASSED".to_owned()]).await.unwrap();
    assert!(client.query_one("SELECT core.build_proven($1)", &[&build]).await.unwrap().get::<_, bool>(0));
    assert_eq!(counted(&keda, "DAY_BLOCK", &build, Some(false)).await, 1, "proven: the next block may start");
    let second = work::claim(&mut client, Kind::DayBlock, &build, "day-block-2", HOUR).await.unwrap().unwrap();
    assert_eq!(counted(&keda, "DAY_BLOCK", &build, Some(false)).await, 0, "and the ramp holds the one after for its minutes");
    age_leases(&client, work::RAMP_MINUTES + 1).await;
    assert_eq!(counted(&keda, "DAY_BLOCK", &build, Some(false)).await, 1, "one at a time however many run");
    assert_eq!(count(&client, "SELECT count(*) FROM core.lease WHERE ended_at IS NULL").await, 2);

    // the claim is not gated: a pod already started still takes a block (KEDA's one window)
    assert!(work::claim(&mut client, Kind::DayBlock, &build, "day-block-3", HOUR).await.unwrap().is_some());
    work::finish(&mut client, &second.token).await.ok();
    scratch.drop().await;
}

/// C-088 (2026-11-26: core down 20 minutes, the daily block's lease ended for the heartbeats core did not
/// answer, about 3 h lost): a lease whose expiry passed while core was down gets the lease period from
/// core's start; its worker's next heartbeat renews it and the sweep ends nothing. A lease with longer to
/// run is not shortened. Without it the heartbeat is refused and the sweep ends the lease.
// Origin (real failure): C-088: 2026-11-26 core down 20 minutes, the daily block's lease ended for unanswered heartbeats, about 3 h lost
#[tokio::test]
#[ignore = "requires a disposable PostgreSQL server (VYREON_CORE_TEST_PG)"]
async fn core_downtime_costs_no_lease() {
    let (scratch, mut client, build) = ready("backfill_grace").await;
    work::schedule(&mut client, Kind::DayBlock, PROFILE, &build, DAY, "2025-12-11", 1).await.unwrap();
    let daily = work::claim(&mut client, Kind::DayBlock, &build, "day-block-daily-1", 300.0).await.unwrap().unwrap();
    let long = work::claim(&mut client, Kind::DayBlock, &build, "day-block-1", 4.0 * HOUR).await.unwrap().unwrap();
    // core was down 20 minutes: the daily block's last renewal ran out 15 minutes ago
    client.execute("UPDATE core.lease SET expires_at = now() - interval '15 minutes' WHERE job_id = $1", &[&daily.job_id]).await.unwrap();
    let long_expiry = "SELECT expires_at::text FROM core.lease WHERE job_id = $1";
    let before: String = client.query_one(long_expiry, &[&long.job_id]).await.unwrap().get(0);
    assert!(matches!(work::heartbeat(&mut client, &daily.token, 300.0).await, Err(LeaseError::Gone)), "the heartbeat refused, as on 2026-11-26");

    let lapsed = work::grace_on_start(&mut client, 300.0).await.unwrap();
    let lease: i64 = client.query_one("SELECT lease_id FROM core.lease WHERE job_id = $1", &[&daily.job_id]).await.unwrap().get(0);
    assert_eq!(lapsed, [lease]);
    assert_eq!(work::sweep(&mut client).await.unwrap(), 0, "the sweep ends nothing");
    assert!(work::heartbeat(&mut client, &daily.token, 300.0).await.is_ok(), "the worker renews");
    assert_eq!(client.query_one(long_expiry, &[&long.job_id]).await.unwrap().get::<_, String>(0), before, "a longer lease is not shortened");
    let logged: String = client.query_one("SELECT message FROM core.notice ORDER BY notice_id DESC LIMIT 1", &[]).await.unwrap().get(0);
    assert_eq!(logged, format!("Core started with 1 live leases past their expiry (core was not answering their heartbeats): each given 300 s to renew, leases {lease}."));
    assert_eq!(progress::short_notice(&logged), None, "housekeeping, kept by the log");

    // a worker really gone is found one lease period later
    client.execute("UPDATE core.lease SET expires_at = now() - interval '1 second' WHERE job_id = $1", &[&daily.job_id]).await.unwrap();
    assert_eq!(work::sweep(&mut client).await.unwrap(), 1);
    scratch.drop().await;
}

/// C-089, C-091 (owner, 2026-11-26: the nightly is pilot-critical; worker deaths raised nothing): a worker that
/// stopped before its job was done (its lease lost, as the nightly's at 13:45 MT that day, or a failed attempt) is
/// said on the alerts channel once, with its cause and what happens next; those of one minute in one post; a
/// cancellation is no death.
// Origin (real failure): C-089/C-091: the nightly's lease lost at 13:45 MT 2026-11-26 and worker deaths raised nothing
#[tokio::test]
#[ignore = "requires a disposable PostgreSQL server (VYREON_CORE_TEST_PG)"]
async fn a_nightly_run_that_restarts_is_said_at_once() {
    let (scratch, mut client, build) = ready("backfill_nightly").await;
    work::schedule(&mut client, Kind::DayBlock, PROFILE, &build, DAY, "2025-12-12", 1).await.unwrap();
    client.execute("UPDATE core.job SET priority = 1 WHERE first_session = $1::text::date", &[&DAY]).await.unwrap();
    let posts = "SELECT message FROM core.notice WHERE post ORDER BY notice_id";
    let posted = async |c: &Client| c.query(posts, &[]).await.unwrap().iter().map(|r| r.get::<_, String>(0)).collect::<Vec<_>>();
    async fn say(c: &mut Client) {
        let pending = deaths::pending(&*c).await.unwrap();
        let said: Vec<(deaths::Death, String)> = pending.into_iter().map(|d| { let cause = deaths::cause(&d, None); (d, cause) }).collect();
        let tx = c.transaction().await.unwrap();
        deaths::say(&tx, &said).await.unwrap();
        tx.commit().await.unwrap();
    }
    let nightly = work::claim(&mut client, Kind::DayBlock, &build, "day-block-daily-1", 300.0).await.unwrap().unwrap();
    assert_eq!(nightly.sessions[0], DAY);
    client.execute("UPDATE core.lease SET expires_at = now() - interval '1 second'", &[]).await.unwrap();
    assert_eq!(work::sweep(&mut client).await.unwrap(), 1);
    say(&mut client).await;
    let said = posted(&client).await;
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(
        said[0].starts_with("⚠️ Problem: the nightly run of Dec 10 stopped at ") && said[0].ends_with(": lost contact with core (cause not known); it starts again by itself. Published numbers not affected. The coordinator is on it."),
        "{said:?}"
    );
    say(&mut client).await;
    assert_eq!(posted(&client).await.len(), 1, "said once");
    // two backfill blocks in one minute: one failed attempt, one cancelled (no death): one post
    let again = work::claim(&mut client, Kind::DayBlock, &build, "day-block-daily-2", 300.0).await.unwrap().unwrap();
    assert_eq!(again.job_id, nightly.job_id);
    let a = work::claim(&mut client, Kind::DayBlock, &build, "day-block-1", 300.0).await.unwrap().unwrap();
    let b = work::claim(&mut client, Kind::DayBlock, &build, "day-block-2", 300.0).await.unwrap().unwrap();
    assert!(work::fail(&mut client, &again.token, "fill", "fill: the provider refused", "log").await.unwrap());
    assert!(work::fail(&mut client, &a.token, "day 2025-12-11", "stop: 2025-12-11 not published: h5-surface: the lattice solver did not converge", "log").await.unwrap());
    work::cancel(&mut client, &[b.job_id]).await.unwrap();
    say(&mut client).await;
    let said = posted(&client).await;
    assert_eq!(said.len(), 2, "{said:?}");
    assert!(said[1].starts_with("⚠️ Problem: 2 workers stopped since ") && said[1].contains("the worker stopped: fill: the provider refused") && said[1].contains("the worker stopped: h5-surface: the lattice solver did not converge"), "{said:?}");
    assert!(said[1].contains("(the nightly run of Dec 10, Dec 11, 2025)") || said[1].contains("the nightly run of Dec 10"), "{said:?}");
    scratch.drop().await;
}

/// C-092 (owner, 2026-11-26: the tape scaler oscillated): after the budget made a draw wait, the backfill's tapes
/// start no pod for `PRESSURE_MINUTES`, then one a minute until `SLOW_START_MINUTES` from the wait, then as many as
/// are claimable; the daily session's tape always counts.
// Origin (real failure): C-092 (owner, 2026-11-26): the tape scaler oscillated after budget pressure
#[tokio::test]
#[ignore = "requires a disposable PostgreSQL server (VYREON_CORE_TEST_PG)"]
async fn provider_work_starts_slowly_after_the_budget_pressed() {
    let (scratch, mut client, build) = ready("backfill_slow_start").await;
    let keda = scaler(&scratch, &client, "slow").await;
    work::schedule(&mut client, Kind::Tape, PROFILE, &build, "2025-12-08", "2025-12-12", 1).await.unwrap();
    assert_eq!(counted(&keda, "TAPE", &build, Some(false)).await, 5, "no pressure: every claimable tape");
    // a draw waited a minute ago: nothing new starts
    let waited = async |c: &Client, minutes: f64| {
        c.execute("DELETE FROM core.budget_wait", &[]).await.unwrap();
        c.execute(
            "INSERT INTO core.budget_wait (minute, waits, last_at) VALUES (date_trunc('minute', now() - make_interval(secs => $1::float8 * 60)), 1, now() - make_interval(secs => $1::float8 * 60))",
            &[&minutes],
        )
        .await
        .unwrap();
    };
    waited(&client, 1.0).await;
    assert_eq!(counted(&keda, "TAPE", &build, Some(false)).await, 0);
    // past the pressure's minutes: one at a time, one a minute
    waited(&client, core_db::budget::PRESSURE_MINUTES + 1.0).await;
    assert_eq!(counted(&keda, "TAPE", &build, Some(false)).await, 1, "slow start: one");
    let t = work::claim(&mut client, Kind::Tape, &build, "tape-1", HOUR).await.unwrap().unwrap();
    assert_eq!(counted(&keda, "TAPE", &build, Some(false)).await, 0, "one leased this minute");
    client.execute("UPDATE core.lease SET granted_at = granted_at - interval '61 seconds' WHERE job_id = $1", &[&t.job_id]).await.unwrap();
    assert_eq!(counted(&keda, "TAPE", &build, Some(false)).await, 1, "the next minute, the next one");
    // a daily session's tape always counts
    client.execute("UPDATE core.job SET priority = 1 WHERE kind = 'TAPE' AND first_session = '2025-12-12'", &[]).await.unwrap();
    assert_eq!(counted(&keda, "TAPE", &build, Some(true)).await, 1);
    // the slow start over: every claimable backfill tape
    waited(&client, core_db::budget::SLOW_START_MINUTES + 1.0).await;
    assert_eq!(counted(&keda, "TAPE", &build, Some(false)).await, 3);
    scratch.drop().await;
}
