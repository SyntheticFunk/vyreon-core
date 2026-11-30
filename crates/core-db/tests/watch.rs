//! The owner's channel (C-050): problems found from core's own rows (the engine's real calendar at
//! engine-v1, the slice's real revision header and bodies of 2025-12-10, a real faulted body, the
//! real refused day's evidence), each alerted once and resolved once; the deadlines across a
//! weekend, a Monday holiday, Good Friday and winter time; the digest's verdict in each state;
//! the 2,000-character limit. Run with `cargo test -- --ignored`.
use core_db::evidence::{self, SCHEMA};
use core_db::watch::{self, Settings};
use core_db::work::{self, Kind};
use core_db::{build, migrate, universe};
use flate2::{Compression, write::GzEncoder};
use serde_json::json;
use std::io::Write;
use test_support::slice::{inventories, listed_2025_12_10};
use test_support::{ENGINE_FAULT_BODY_XLB, Scratch, WORKER_LOG_REFUSED_DAY};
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

fn settings(from: Option<&str>) -> Settings {
    // the deadline hour of C-050 (10:00 MT): the mechanism is the same at any hour
    Settings { profile: PROFILE.into(), deadlines_from: from.map(str::to_owned), volume_bytes: None, deadline_hour: 10, daily: None, archive: None, refcheck_from: None, backup_days: None, spend: None, recompute: None, refcheck_rerun_hours: None, phase: None }
}

/// The slice's base revision header (2025-12-10) as the published revision of `day`, written as
/// core writes one, without its slots: the deadlines read only that a base revision is published.
async fn published(client: &Client, build: &str, day: &str, at: &str) {
    client
        .execute(
            "INSERT INTO vyreon.day_revision (represented_date, profile_id, profile_revision, engine_build, snapshot_cutoff, state, published_at, listed_members)
             VALUES ($1::text::date, $2, 'VYREON-RESEARCH-PROFILE-S64-3.0.0', $3, '2026-11-08T13:49:56.940739Z', 'PUBLISHED', $4::text::timestamptz, $5)",
            &[&day, &PROFILE, &build, &at, &listed_2025_12_10()],
        )
        .await
        .unwrap();
}

async fn check(client: &mut Client, s: &Settings, now: &str) -> watch::Change {
    watch::check(client, s, now).await.unwrap()
}

async fn posts(client: &Client) -> Vec<String> {
    client.query("SELECT message FROM core.notice WHERE post ORDER BY notice_id", &[]).await.unwrap().iter().map(|r| r.get(0)).collect()
}

fn opened(v: &[&str]) -> watch::Change {
    watch::Change { opened: v.iter().map(|s| s.to_string()).collect(), ..Default::default() }
}

/// Good Friday 2025 (2025-04-18, no session): Thursday is the week's last session, due Friday 10:00
/// and Sunday's report at risk from Saturday 12:00. A Friday a week before is late but its Sunday
/// is past: no report-at-risk for it. C-072: the owner's clock is UTC−6 in winter too, so 10:00
/// MT is 16:00 UTC all year (tz-database America/Edmonton, read before, made it 17:00 in winter).
// Origin (real failure): C-072: the owner's clock was computed by America/Edmonton (17:00 UTC in winter) where the owner keeps UTC-6 all year (owner correction)
#[tokio::test]
#[ignore = "requires a disposable PostgreSQL server (VYREON_CORE_TEST_PG)"]
async fn the_weeks_last_session_carries_sundays_report_and_the_owners_clock_stays_on_utc_minus_6() {
    let (scratch, mut client, b) = ready("good_friday").await;
    let s = settings(Some("2025-04-07"));
    for day in ["2025-04-07", "2025-04-08", "2025-04-09", "2025-04-10", "2025-04-14", "2025-04-15", "2025-04-16"] {
        published(&client, &b, day, &format!("{day} 20:00-06")).await;
    }
    assert_eq!(
        check(&mut client, &s, "2025-04-18 10:00:00-06").await,
        opened(&["Fri Apr 11 not published by its Sat 10:00 MT deadline", "Thu Apr 17 not published by its Fri 10:00 MT deadline"])
    );
    assert_eq!(check(&mut client, &s, "2025-04-19 12:00:00-06").await, opened(&["Sunday's report at risk: Thu Apr 17 still not published at Sat 12:00 MT"]));
    // the problem stays open past its Sunday until the session publishes
    assert_eq!(check(&mut client, &s, "2025-04-21 08:00:00-06").await, watch::Change::default());
    published(&client, &b, "2025-04-17", "2025-04-21 08:30:00-06").await;
    assert_eq!(check(&mut client, &s, "2025-04-21 09:00:00-06").await.resolved.len(), 2);

    // winter: Friday 2025-12-12 is due Saturday 10:00 MT, 16:00 UTC (not 17:00, as under UTC−7)
    let s = settings(Some("2025-12-08"));
    for day in ["2025-12-08", "2025-12-09", "2025-12-10", "2025-12-11"] {
        published(&client, &b, day, &format!("{day} 20:00-06")).await;
    }
    assert_eq!(check(&mut client, &s, "2025-12-13 15:59:59+00").await.opened, Vec::<String>::new());
    assert_eq!(check(&mut client, &s, "2025-12-13 16:00:00+00").await, opened(&["Fri Dec 12 not published by its Sat 10:00 MT deadline"]));
    scratch.drop().await;
}

/// The real refused day's account (`job_evidence.rs`), gzipped with its real log as the worker sends it.
fn document(session: &str, message: &str) -> Vec<u8> {
    let account = json!({"schema": SCHEMA, "stage": format!("day {session}"), "message": message, "session": session,
                         "refusals": [{"input": "close_quotes", "session": session, "role": "T", "status": "missing", "blocking": true,
                                       "reason": "14016 published option attempts without a quote file"}]});
    let mut gz = GzEncoder::new(Vec::new(), Compression::default());
    gz.write_all(format!("{account}\n{WORKER_LOG_REFUSED_DAY}").as_bytes()).unwrap();
    gz.finish().unwrap()
}

/// One attempt of a one-day block that leaves its evidence and fails.
async fn failed_attempt(client: &mut Client, b: &str, message: &str) -> i64 {
    let claim = work::claim(client, Kind::DayBlock, b, "w1", 3600.0).await.unwrap().unwrap();
    let day = claim.sessions[0].clone();
    evidence::put(client, &claim.token, &evidence::check(document(&day, message)).unwrap()).await.unwrap();
    work::fail(client, &claim.token, &format!("day {day}"), message, "").await.unwrap();
    claim.job_id
}

/// C-095: a refusal for the request rate that a worker reported is a problem while one came in the last half
/// hour, said with what core had counted and the provider's words; it resolves by itself.
// Origin (real failure): C-095: the nightly of 2026-11-25 lost 28 assets' ACT01 capture to HTTP 429; a refusal is said
#[tokio::test]
#[ignore = "requires a disposable PostgreSQL server (VYREON_CORE_TEST_PG)"]
async fn the_providers_rate_refusals_are_said() {
    let (scratch, mut client, b) = ready("throttled").await;
    build::admit(&client, &b, &json!({"checklist": "watch test"})).await.unwrap();
    let s = settings(None);
    let report = json!({"category": "act01", "endpoint": "/options/trades", "status": 429, "message": "1 Minute Call Limit Reached"});
    core_db::budget::refusal(&client, "day-block-daily-1", &report).await.unwrap();
    core_db::budget::refusal(&client, "day-block-2", &report).await.unwrap();
    // C-098 (audit 2026-11-26, core 1, 6, 7): a message with a line end and a NUL is stored as one line (the NUL
    // failed the insert; the line end failed the summary and, with it, the whole check until core restarted),
    // one that may hold a credential is not kept; and a row another client stored with a line end is said by its
    // first line
    let odd = json!({"category": "act01", "endpoint": "/options/trades", "status": 429, "message": "Limit\r\nreached\u{0}", "headers": {"retry-after": "1\n2"}});
    core_db::budget::refusal(&client, "day-block-3", &odd).await.unwrap();
    let keyed = json!({"category": "act01", "endpoint": "/options/trades", "status": 503, "message": "no access for api_key=0123456789abcdef"});
    core_db::budget::refusal(&client, "day-block-3", &keyed).await.unwrap();
    let kept: Vec<(Option<String>, String)> = client
        .query("SELECT message, headers::text FROM core.provider_refusal WHERE worker = 'day-block-3' ORDER BY provider_refusal_id", &[])
        .await
        .unwrap()
        .iter()
        .map(|r| (r.get(0), r.get(1)))
        .collect();
    assert_eq!(kept, [(Some("Limit  reached".to_owned()), r#"{"retry-after": "1 2"}"#.to_owned()), (Some("(not kept: it may hold a credential)".to_owned()), "{}".to_owned())]);
    client.execute("DELETE FROM core.provider_refusal WHERE worker = 'day-block-3'", &[]).await.unwrap();
    client
        .execute(
            "INSERT INTO core.provider_refusal (at, worker, category, endpoint, status, message, committed)
             VALUES (clock_timestamp(), 'day-block-2', 'act01', '/options/trades', 429, E'1 Minute Call Limit Reached\nsecond line', 0)",
            &[],
        )
        .await
        .unwrap();
    let now = watch::now(&client).await.unwrap();
    let summary = "The provider (Intrinio) refused at least 3 requests for their rate (HTTP 429) on 2 workers in the last 30 minutes, while core held 0 to 0 requests against its ceiling (leases granted, spent or not); its words: \"1 Minute Call Limit Reached\"";
    assert_eq!(check(&mut client, &s, &now).await, opened(&[summary]));
    assert!(posts(&client).await.iter().any(|p| p.contains("refused at least 3 requests")));
    let in_an_hour = later_text(&client, 1).await;
    assert_eq!(check(&mut client, &s, &in_an_hour).await.resolved, [summary.to_owned()]);
    scratch.drop().await;
}

/// Audit 2026-11-22 opsurface (ops.md) 10, C-068: an earlier attempt left the provider's 502 as its
/// evidence, the final one stopped with no evidence (its worker out of disk); the alert named the
/// 502, the reader the final stop. Both now name the final lease's cause.
// Origin (real failure): C-068 opsurface 10: an earlier attempt's 502 named while the final attempt stopped out of disk
#[tokio::test]
#[ignore = "requires a disposable PostgreSQL server (VYREON_CORE_TEST_PG)"]
async fn a_final_failure_is_named_by_its_final_lease() {
    let (scratch, mut client, b) = ready("final_cause").await;
    build::admit(&client, &b, &json!({"checklist": "watch test"})).await.unwrap();
    let s = settings(None);
    work::schedule(&mut client, Kind::DayBlock, PROFILE, &b, "2024-07-16", "2024-07-16", 1).await.unwrap();
    client.execute("UPDATE core.job SET max_attempts = 2", &[]).await.unwrap();
    let provider = r#"options 2024-07-16 GLD: Retryable("exit 3: == failed capture /work/h5-acq/GLD/options/2023-12-19/capture: option acquisition:Transport(\"HttpStatus(502)\")")"#;
    failed_attempt(&mut client, &b, provider).await;
    let last = work::claim(&mut client, Kind::DayBlock, &b, "w2", 3600.0).await.unwrap().unwrap();
    assert!(!work::fail(&mut client, &last.token, "day 2024-07-16", "worker ran out of disk", "").await.unwrap());
    let now = watch::now(&client).await.unwrap();
    let change = check(&mut client, &s, &now).await;
    assert_eq!(change.opened, ["Day 2024-07-16 failed for the last time: day 2024-07-16: worker ran out of disk".to_owned()]);
    let _ = &last;
    let reader: String = client.query_one("SELECT core.session_cause('2024-07-16', $1)->>'detail'", &[&PROFILE]).await.unwrap().get(0);
    assert!(reader.contains("worker ran out of disk") && !change.opened[0].contains("502"), "{reader}");
    scratch.drop().await;
}

async fn later_text(client: &Client, hours: i32) -> String {
    client.query_one("SELECT (now() + make_interval(hours => $1))::text", &[&hours]).await.unwrap().get(0)
}

/// (engine investigation, 2026-11-25) a slot is an engine fault by its stated reason (the body's terminal
/// reason or a role's), never by the withheld slot's result id, which ends `/engine-fault` for a provider's
/// absence too. Three real bodies: XLB's SAI-EXQ01 of 2025-12-10 (terminal reason ENGINE_FAULT), ARKK's
/// PCR-UPATH-I01 of 2024-08-15 (its roles' reason ENGINE_FAULT) and IBIT's M0-GAMMA of 2024-08-15 (withheld
/// whole, EMPTY_DELIVERED_POPULATION: a provider absence, which the digest named as an engine fault).
// Origin (real failure): engine investigation 2026-11-25: the digest named IBIT's provider absence (M0-GAMMA 2024-08-15) as an engine fault; real bodies XLB SAI-EXQ01 2025-12-10, ARKK PCR-UPATH-I01 2024-08-15, IBIT M0-GAMMA 2024-08-15
#[tokio::test]
#[ignore = "requires a disposable PostgreSQL server (VYREON_CORE_TEST_PG)"]
async fn an_engine_fault_is_one_by_its_stated_reason() {
    let scratch = Scratch::new("tally_reason").await;
    let client = scratch.client().await;
    let cases = [
        (ENGINE_FAULT_BODY_XLB, "SAI-EXQ01", "XLB", "2025-12-10", true),
        (test_support::ENGINE_FAULT_BODY_ARKK, "PCR-UPATH-I01", "ARKK", "2024-08-15", true),
        (test_support::PROVIDER_ABSENCE_BODY_IBIT, "M0-GAMMA", "IBIT", "2024-08-15", false),
    ];
    for (body, measurement, object, day, fault) in cases {
        let body = body.trim();
        let row = client
            .query_one(
                &format!(
                    "SELECT {}, strpos(m.body_text, m.measurement_id || '/' || m.object_id || '/' || $4 || '/engine-fault\"') > 0
                     FROM (SELECT $1::text::jsonb AS body, $1::text AS body_text, $2::text AS measurement_id, $3::text AS object_id) m",
                    watch::FAULT
                ),
                &[&body, &measurement, &object, &day],
            )
            .await
            .unwrap();
        let (is_fault, whole): (bool, bool) = (row.get(0), row.get(1));
        assert_eq!(is_fault, fault, "{measurement} {object}");
        if object != "XLB" {
            assert!(whole, "{measurement} {object}: withheld whole, its result id ending /engine-fault whatever its reason");
        }
    }
    scratch.drop().await;
}
