//! The request budget, and tape caches with a real one (`fixtures/tape-cache-AAPL-2025-12-10.tar.gz`:
//! AAPL's reduced tape of 2025-12-10 from the droplet, packed as its four files). Run with
//! `cargo test -- --ignored`.
use test_support::Scratch;
use test_support::slice::inventories;
use core_db::budget::{self, Budget, Grant};
use core_db::work::{self, Kind};
use core_db::{build, migrate, universe};
use serde_json::{Value, json};
use tokio_postgres::Client;

async fn migrated(test: &str) -> (Scratch, Client) {
    let scratch = Scratch::new(test).await;
    let mut client = scratch.client().await;
    migrate::apply(&mut client, &migrate::embedded().unwrap()).await.unwrap();
    (scratch, client)
}

fn granted(grant: Grant) -> (i64, i32) {
    match grant {
        Grant::Granted { budget_lease_id, requests, .. } => (budget_lease_id, requests),
        Grant::Wait { seconds } => panic!("told to wait {seconds} s"),
    }
}

/// C-076 (phase 1, 2026-11-24: Intrinio answered 429 while the calendar minutes of the usage ledger
/// held 1,589-1,845 of 1,900): the ceiling holds over every rolling 60 s window, never a calendar minute.
/// A full ceiling used in the last seconds of one minute holds the next minute's first draws until those
/// requests are 60 s old at the provider; the ledger's minutes are where releases were booked.
// Origin (real failure): C-076: phase 1 2026-11-24, Intrinio answered 429 while the ledger's calendar minutes held 1,589-1,845 of 1,900
#[tokio::test]
#[ignore = "requires a disposable PostgreSQL server (VYREON_CORE_TEST_PG)"]
async fn the_ceiling_holds_over_every_rolling_minute() {
    let (scratch, mut client) = migrated("budget_rolling").await;
    let budget = Budget { per_minute: 1900, ..Budget::default() };
    let mut ids = Vec::new();
    for w in ["w1", "w2", "w3", "w4"] {
        ids.push(granted(budget::draw(&mut client, budget, w, 600).await.unwrap()));
    }
    assert_eq!(ids.iter().map(|(_, n)| n).sum::<i32>(), 1900);
    for ((id, n), w) in ids.iter().zip(["w1", "w2", "w3", "w4"]) {
        budget::release(&mut client, *id, w, &json!({"options": n})).await.unwrap();
    }
    // used in the last ten seconds of the previous calendar minute: a new minute frees nothing
    let shift = |secs: i32| format!(
        "UPDATE core.budget_lease SET granted_at = granted_at - make_interval(secs => {secs}), released_at = released_at - make_interval(secs => {secs}),
                valid_until = valid_until - make_interval(secs => {secs})"
    );
    client.execute(&shift(10), &[]).await.unwrap();
    assert!(matches!(budget::draw(&mut client, budget, "w5", 1).await.unwrap(), Grant::Wait { .. }));
    // 50 s on: still inside a rolling minute of them (with their way to the provider)
    client.execute(&shift(50), &[]).await.unwrap();
    match budget::draw(&mut client, budget, "w5", 1).await.unwrap() {
        Grant::Wait { seconds } => assert!(seconds > 0.0 && seconds <= 6.0, "{seconds}"),
        other => panic!("{other:?}"),
    }
    // past it: the whole ceiling again
    client.execute(&shift(6), &[]).await.unwrap();
    assert_eq!(granted(budget::draw(&mut client, budget, "w5", 600).await.unwrap()).1, 600);
    scratch.drop().await;
}

/// C-095 (the nightly of 2026-11-25: 28 assets' ACT01 capture lost to HTTP 429 with 1,540 to 1,770 requests
/// counted in the minute, eight backfill blocks drawing beside it). A refusal the worker reports is stored with
/// what core had committed, its endpoint without the query; it halves the ceiling, which comes back over five
/// minutes; and while the daily session's worker draws, a backfill worker is held to the ceiling less the reserve.
// Origin (real failure): C-095: the nightly of 2026-11-25 lost 28 assets' ACT01 capture to HTTP 429 with 1,540-1,770 counted
#[tokio::test]
#[ignore = "requires a disposable PostgreSQL server (VYREON_CORE_TEST_PG)"]
async fn a_refusal_halves_the_ceiling_and_the_daily_session_keeps_a_reserve() {
    let (scratch, mut client) = migrated("budget_refusal").await;
    let budget = Budget { per_minute: 1900, daily_reserve: 600, ..Budget::default() };
    // the provider's own words of a refusal (Intrinio's 429 body and Retry-After, as the worker sends them)
    let report = json!({"category": "act01", "endpoint": "/options/trades/by_contract?api_key=SECRET", "status": 429,
                        "retry_after_seconds": 12, "message": "1 Minute Call Limit Reached", "headers": {"retry-after": "12"}});
    granted(budget::draw(&mut client, budget, "day-a", 600).await.unwrap());
    budget::refusal(&client, "day-a", &report).await.unwrap();
    let r = client.query_one("SELECT endpoint, status, retry_after_seconds, message, committed, headers::text FROM core.provider_refusal", &[]).await.unwrap();
    assert_eq!((r.get::<_, String>(0), r.get::<_, i32>(1), r.get::<_, Option<i32>>(2), r.get::<_, Option<String>>(3), r.get::<_, i32>(4)),
               ("/options/trades/by_contract".to_owned(), 429, Some(12), Some("1 Minute Call Limit Reached".to_owned()), 600));
    assert!(!r.get::<_, String>(5).contains("SECRET"));
    assert!(budget::refusal(&client, "day-a", &json!({"endpoint": "/x"})).await.is_err(), "no status");
    // just refused: the ceiling is 950, 600 are held, so 350 are free
    assert_eq!(granted(budget::draw(&mut client, budget, "day-b", 600).await.unwrap()).1, 350);
    assert!(matches!(budget::draw(&mut client, budget, "day-c", 1).await.unwrap(), Grant::Wait { .. }));
    // five minutes on, the ceiling is whole again: 1,900 less the 950 held
    client.execute("UPDATE core.provider_refusal SET at = at - interval '5 minutes'", &[]).await.unwrap();
    assert_eq!(granted(budget::draw(&mut client, budget, "day-c", 600).await.unwrap()).1, 600);
    assert_eq!(granted(budget::draw(&mut client, budget, "day-d", 600).await.unwrap()).1, 350);
    let listed = budget::refusals(&client, 1.0).await.unwrap();
    assert_eq!((listed.len(), listed[0].0.as_str(), listed[0].2, listed[0].4), (1, "/options/trades/by_contract", 1, 600));
    // the reserve: the daily session's worker holds a job of priority 1 and draws
    client.execute("DELETE FROM core.budget_lease", &[]).await.unwrap();
    let fixtures = test_support::fixtures();
    let calendar: Value = serde_json::from_str(test_support::CALENDAR).unwrap();
    work::load_calendar(&mut client, &calendar).await.unwrap();
    let doc = universe::read_responses(&fixtures.join("engine-v1-PROFILE.json"), &fixtures.join("intrinio-universe")).unwrap();
    universe::store(&mut client, &doc).await.unwrap();
    let b = build::register(&mut client, &inventories()[0]).await.unwrap().engine_build;
    build::admit(&client, &b, &json!({"checklist": "budget test"})).await.unwrap();
    work::schedule(&mut client, Kind::Tape, "FREE_REPORT_64", &b, "2025-12-10", "2025-12-11", 1).await.unwrap();
    client.execute("UPDATE core.job SET priority = 1 WHERE first_session = '2025-12-11'", &[]).await.unwrap();
    work::claim_as(&mut client, Kind::Tape, &b, "tape-daily-1", 3600.0, true).await.unwrap().unwrap();
    work::claim(&mut client, Kind::Tape, &b, "tape-1", 3600.0).await.unwrap().unwrap();
    // the daily worker has not drawn yet: the backfill has the whole ceiling
    assert_eq!(granted(budget::draw(&mut client, budget, "tape-1", 600).await.unwrap()).1, 600);
    assert_eq!(granted(budget::draw(&mut client, budget, "tape-daily-1", 100).await.unwrap()).1, 100);
    // now it draws: the backfill is held to 1,300 (700 are held), the daily worker to 1,900
    assert_eq!(granted(budget::draw(&mut client, budget, "tape-1", 600).await.unwrap()).1, 600);
    assert!(matches!(budget::draw(&mut client, budget, "tape-1", 600).await.unwrap(), Grant::Wait { .. }), "1,300 are held");
    assert_eq!(granted(budget::draw(&mut client, budget, "tape-daily-1", 600).await.unwrap()).1, 600);
    // C-098 (audit 2026-11-26, core 4): the reserve is on from the daily worker's ASK, granted or not. The budget
    // full, its draw waits; the leases gone a moment later (and its last grant with them), the backfill is still
    // held to 1,300: 600, 600, then 100 of the 600 it asks
    // (its earlier asks aged past the two minutes and its grants gone: the reserve is off, the backfill fills 1,900)
    client.execute("DELETE FROM core.budget_lease", &[]).await.unwrap();
    client.execute("UPDATE core.budget_daily_ask SET asked_at = asked_at - interval '3 minutes'", &[]).await.unwrap();
    for n in [600, 600, 600, 100] {
        assert_eq!(granted(budget::draw(&mut client, budget, "tape-1", 600).await.unwrap()).1, n);
    }
    assert!(matches!(budget::draw(&mut client, budget, "tape-daily-1", 600).await.unwrap(), Grant::Wait { .. }), "the budget is full");
    client.execute("DELETE FROM core.budget_lease", &[]).await.unwrap();
    for n in [600, 600, 100] {
        assert_eq!(granted(budget::draw(&mut client, budget, "tape-1", 600).await.unwrap()).1, n);
    }
    // an ask older than the two minutes switches it off again
    client.execute("DELETE FROM core.budget_lease", &[]).await.unwrap();
    client.execute("UPDATE core.budget_daily_ask SET asked_at = asked_at - interval '3 minutes'", &[]).await.unwrap();
    for n in [600, 600, 600, 100] {
        assert_eq!(granted(budget::draw(&mut client, budget, "tape-1", 600).await.unwrap()).1, n);
    }
    // C-098 3: a lease whose validity ended over ten minutes ago holds nothing, whenever it was released
    client.execute("DELETE FROM core.budget_lease", &[]).await.unwrap();
    client
        .execute("INSERT INTO core.budget_lease (worker, granted, granted_at, valid_until, used, released_at) VALUES ('old', 600, now() - interval '12 minutes', now() - interval '11 minutes', 600, now())", &[])
        .await
        .unwrap();
    assert_eq!(budget::committed(&client).await.unwrap(), 0);
    scratch.drop().await;
}

/// C-099 (2026-11-27 10:01 MT: Intrinio refused 228 requests while core counted 753 to 1,599 in the minute; single
/// leases of 67 requests had been used within half a second). With a bound a second, the grants of any rolling
/// second sum to no more than it: a worker asking 600 gets 30, the next asker waits under a second, and that wait
/// is not the minute's pressure (the scaler goes on starting pods).
// Origin (real failure): C-099: 2026-11-27 10:01 MT Intrinio refused 228 requests while core counted 753-1,599; leases of 67 used in half a second
#[tokio::test]
#[ignore = "requires a disposable PostgreSQL server (VYREON_CORE_TEST_PG)"]
async fn the_grants_of_a_second_are_bounded() {
    let (scratch, mut client) = migrated("budget_second").await;
    let budget = Budget { per_minute: 1800, per_second: 30, ..Budget::default() };
    assert_eq!(granted(budget::draw(&mut client, budget, "day-a", 600).await.unwrap()).1, 30);
    match budget::draw(&mut client, budget, "day-b", 600).await.unwrap() {
        Grant::Wait { seconds } => assert!((0.05..=1.0).contains(&seconds), "{seconds}"),
        g => panic!("the second's room is used: {g:?}"),
    }
    let now: String = client.query_one("SELECT now()::text", &[]).await.unwrap().get(0);
    assert!(budget::pressed(&client, &now).await.unwrap().is_none(), "a second's wait is not the minute's pressure");
    tokio::time::sleep(std::time::Duration::from_millis(1100)).await;
    assert_eq!(granted(budget::draw(&mut client, budget, "day-b", 12).await.unwrap()).1, 12);
    assert_eq!(granted(budget::draw(&mut client, budget, "day-a", 600).await.unwrap()).1, 18, "what the second has left");
    // off (0): as before
    let off = Budget { per_minute: 1800, ..Budget::default() };
    assert_eq!(granted(budget::draw(&mut client, off, "day-c", 600).await.unwrap()).1, 600);
    scratch.drop().await;
}

/// C-140 (owner, 2026-12-01 17:15 MT, after Intrinio's warning of the same day: 2,802 tape attempts over 883 sessions
/// since 2026-11-17, most sessions downloaded 3-4 times). Replay files are granted 12 a trailing hour over all
/// workers; the 13th asker waits until the hour's oldest grant ages out; while the daily session's worker waits for one,
/// a backfill worker is held back and the nightly takes the next grant; the day's line counts the grants.
// Origin (real failure): Intrinio's bulk-download warning of 2026-12-01 (2,802 tape attempts over 883 sessions)
#[tokio::test]
#[ignore = "requires a disposable PostgreSQL server (VYREON_CORE_TEST_PG)"]
async fn replay_files_are_granted_twelve_a_trailing_hour_the_nightly_first() {
    let (scratch, mut client) = migrated("budget_replay").await;
    let budget = Budget::default();
    assert_eq!(budget.replay_files_per_hour, 12);
    let fixtures = test_support::fixtures();
    let calendar: Value = serde_json::from_str(test_support::CALENDAR).unwrap();
    work::load_calendar(&mut client, &calendar).await.unwrap();
    let doc = universe::read_responses(&fixtures.join("engine-v1-PROFILE.json"), &fixtures.join("intrinio-universe")).unwrap();
    universe::store(&mut client, &doc).await.unwrap();
    let b = build::register(&mut client, &inventories()[0]).await.unwrap().engine_build;
    build::admit(&client, &b, &json!({"checklist": "replay budget test"})).await.unwrap();
    work::schedule(&mut client, Kind::Tape, "FREE_REPORT_64", &b, "2025-12-10", "2025-12-11", 1).await.unwrap();
    client.execute("UPDATE core.job SET priority = 1 WHERE first_session = '2025-12-11'", &[]).await.unwrap();
    let nightly = work::claim_as(&mut client, Kind::Tape, &b, "tape-daily-1", 3600.0, true).await.unwrap().unwrap().job_id;
    let backfill = work::claim(&mut client, Kind::Tape, &b, "tape-1", 3600.0).await.unwrap().unwrap().job_id;
    let ask = |worker: &'static str, job: i64, object: String| (worker, job, object);
    let mut asks = Vec::new();
    for t in ["cta_a_delayed", "cta_b_delayed", "utp_delayed"] {
        for d in ["2025-12-01", "2025-12-02", "2025-12-03", "2025-12-04"] {
            asks.push(ask("tape-1", backfill, format!("{t} {d}")));
        }
    }
    for (w, j, o) in &asks {
        assert!(matches!(budget::replay_draw(&mut client, budget, w, *j, o).await.unwrap(), budget::ReplayGrant::Granted { .. }), "{o}");
    }
    // the hour's twelve granted: the nightly waits too, until the oldest is an hour old
    match budget::replay_draw(&mut client, budget, "tape-daily-1", nightly, "utp_delayed 2025-12-11").await.unwrap() {
        budget::ReplayGrant::Wait { seconds } => assert!((1.0..=budget::REPLAY_POLL_SECONDS).contains(&seconds), "{seconds}"),
        other => panic!("{other:?}"),
    }
    client.execute("UPDATE core.replay_grant SET granted_at = granted_at - interval '61 minutes' WHERE replay_grant_id = (SELECT min(replay_grant_id) FROM core.replay_grant)", &[]).await.unwrap();
    // one is free: the nightly waiting, the backfill is held back and the nightly takes it
    assert!(matches!(budget::replay_draw(&mut client, budget, "tape-1", backfill, "utp_delayed 2025-12-05").await.unwrap(), budget::ReplayGrant::Wait { .. }));
    assert!(matches!(budget::replay_draw(&mut client, budget, "tape-daily-1", nightly, "utp_delayed 2025-12-11").await.unwrap(), budget::ReplayGrant::Granted { .. }));
    // the day's line, from the grant table (the thirteen of today in the owner's zone, one of them the nightly's)
    let today: String = client.query_one("SELECT to_char((now() AT TIME ZONE 'Etc/GMT+6')::date, 'YYYY-MM-DD')", &[]).await.unwrap().get(0);
    client.execute("UPDATE core.replay_grant SET granted_at = granted_at + interval '61 minutes' WHERE granted_at < now() - interval '1 hour'", &[]).await.unwrap();
    let line = budget::replay_files_line(&client, budget, &today).await.unwrap();
    assert!(line.starts_with(&format!("Bulk files downloaded {today} (replay, option EOD and snapshot): 13 files (1 for the daily session)")), "{line}");
    scratch.drop().await;
}
