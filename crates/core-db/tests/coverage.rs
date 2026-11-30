//! C-103: coverage counted by complete readings (`coverage::read`, the `scorecard` command and the digest's
//! line) and the sensor that goes dark across assets (`coverage::dark`, the watch's SENSOR_WENT_DARK).
//!
//! The data are real and frozen: the slice's base revision of 2025-12-10 (AAPL, four sensors, nothing withheld),
//! published for each session of a test as the watch's tests publish it, and three bodies of the 2026-11-24/25
//! nightlies as production published them (`test_support::CENSUS_BODIES_2026_11_25`): SPY's M0-PRINT-SIZE
//! (supported, states no withholding), AAPL's M0-PRINT-SIZE (withheld whole, NO_EXECUTION_SCOPE) and TSM's
//! CDD-EVENTS01 (one coordinate EMPTY_DELIVERED_POPULATION, two NOT_APPLICABLE); and the engine's real faulted
//! slot (`ENGINE_FAULT_BODY_XLB`). No value in a body is made here. What a test arranges is which members and
//! which sessions a real body is stored under (core's counts read a body's stated withholdings, never its date
//! or its object), as the ramp's and the digest's tests store XLB's faulted body. Run with `cargo test -- --ignored`.
use core_db::coverage::{self, Scorecard};
use core_db::publish::publish_file;
use core_db::watch::{self, Settings};
use core_db::{build, migrate, runview, universe, work};
use serde_json::Value;
use test_support::slice::{BASE, bundle, inventories, listed_2025_12_10, parts};
use test_support::{ENGINE_FAULT_BODY_XLB, Scratch};
use tokio_postgres::Client;

const PROFILE: &str = "FREE_REPORT_64";
const PRINT: &str = "M0-PRINT-SIZE";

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

fn settings() -> Settings {
    Settings { profile: PROFILE.into(), deadlines_from: None, volume_bytes: None, deadline_hour: 10, daily: None, archive: None, refcheck_from: None, backup_days: None, spend: None, recompute: None, refcheck_rerun_hours: None, phase: None }
}

/// The slice's real base revision of 2025-12-10 published as the base revision of `day`.
async fn publish(client: &mut Client, test: &str, day: &str) {
    let (mut h, sc, f) = parts(BASE);
    h.represented_date = day.into();
    let path = bundle(&format!("coverage-{test}-{day}"), &h, &sc, &f);
    publish_file(client, &path).await.unwrap();
    std::fs::remove_file(&path).unwrap();
}

/// One of the frozen census bodies, as published: its text, checked against its stored digest.
fn census_body(measurement: &str, object: &str) -> String {
    let bodies: Vec<Value> = serde_json::from_str(test_support::CENSUS_BODIES_2026_11_25).unwrap();
    let b = bodies.iter().find(|b| b["measurement_id"] == measurement && b["object_id"] == object).expect("a frozen body");
    let text = b["body_text"].as_str().unwrap().to_owned();
    assert_eq!(core_contract::sha256_hex(format!("{text}\n").as_bytes()), b["body_sha256"].as_str().unwrap());
    text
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

/// The owner's counting rule (2026-11-28): a reading is complete when nothing in it is withheld; coverage is per
/// sensor for every object. Five sessions (Mon 2025-12-08 to Fri 12-12): M0-PRINT-SIZE on the 64 members is
/// complete on the 8th and 9th, withheld whole on all 64 on the 10th, withheld on AAPL and AMD on the 11th and
/// complete on the 12th; TSM's CDD-EVENTS01 of the 12th states a withheld coordinate and two event anchors with no
/// event; the slice's four sensors withhold nothing. A sixth session published and not counted yet is left out and
/// said, never read as complete. C-110 (plan 6.0, enforced by the scorecard): the print bodies stand on sessions
/// before the declared first print capture (2026-10-23, 6.0 (g)), so the readings withheld whole are BEFORE DATA
/// BEGINS, outside the count (66), and the event anchors are a conditional role (6.0 (h)): the statement reads the
/// layers, the counted revisions, the range and the build as the census requires.
#[tokio::test]
#[ignore = "requires a disposable PostgreSQL server (VYREON_CORE_TEST_PG)"]
async fn coverage_is_counted_by_complete_readings_per_sensor_and_object() {
    let (scratch, mut client, base_build) = ready("coverage_scorecard").await;
    let members = listed_2025_12_10();
    let (supported, withheld) = (census_body(PRINT, "SPY"), census_body(PRINT, "AAPL"));
    let two = ["AAPL".to_owned(), "AMD".to_owned()];
    let rest: Vec<String> = members.iter().filter(|m| !two.contains(m)).cloned().collect();
    for day in ["2025-12-08", "2025-12-09", "2025-12-10", "2025-12-11", "2025-12-12"] {
        publish(&mut client, "scorecard", day).await;
    }
    for day in ["2025-12-08", "2025-12-09", "2025-12-12"] {
        store(&client, day, PRINT, &supported, &members).await;
    }
    store(&client, "2025-12-10", PRINT, &withheld, &members).await;
    store(&client, "2025-12-11", PRINT, &withheld, &two).await;
    store(&client, "2025-12-11", PRINT, &supported, &rest).await;
    store(&client, "2025-12-12", "CDD-EVENTS01", &census_body("CDD-EVENTS01", "TSM"), &["TSM".to_owned()]).await;

    // nothing counted yet: nothing is read as complete
    let before = coverage::scorecard(&client, PROFILE, None, None).await.unwrap();
    assert_eq!((before.sessions, before.uncounted, before.sensors.len()), (0, 5, 0));
    assert_eq!(coverage::digest_line(&before), None);

    count(&mut client).await;
    // a sixth session, published after the count
    publish(&mut client, "scorecard", "2025-12-15").await;
    let card = coverage::scorecard(&client, PROFILE, None, None).await.unwrap();
    assert_eq!(
        coverage::header(&card, None, None),
        "every session: 5 published sessions read, 1 revision left out (not counted yet); 5 of 6 sensors (by layer) at 95% or more complete readings \
         on every object, the gate (plan 6.4); 99.6% of 275 readings complete (census, plan 6.0)"
    );
    assert_eq!(
        lines(&card),
        [
            "CDD-EVENTS01\tbase\t1\t1\t1\t0\t0.0\t1\t0\t0\t0\t0\t1\t0\t1\tTSM 0.0%\tEMPTY_DELIVERED_POPULATION",
            "M0-ANALYTICS\tbase\t5\t1\t5\t5\t100.0\t0\t0\t0\t0\t0\t0\t0\t0\t-\t-",
            "M0-GAMMA-CHANGE\tbase\t5\t1\t5\t5\t100.0\t0\t0\t0\t0\t0\t0\t0\t0\t-\t-",
            "M0-PRINT-SIZE\tbase\t5\t64\t254\t254\t100.0\t0\t0\t0\t0\t66\t0\t0\t0\t-\t-",
            "VS-IVS01\tbase\t5\t1\t5\t5\t100.0\t0\t0\t0\t0\t0\t0\t0\t0\t-\t-",
            "VS-Q01\tbase\t5\t1\t5\t5\t100.0\t0\t0\t0\t0\t0\t0\t0\t0\t-\t-",
        ]
    );
    // the counts hold what the bodies state: TSM's two NOT_APPLICABLE coordinates are counted, and are not what
    // makes its reading incomplete (a conditional role, `coverage::CONDITIONAL_ROLES`)
    let stated: Vec<(String, i32)> = client
        .query("SELECT reason, n FROM core.withheld_tally WHERE measurement_id = 'CDD-EVENTS01' ORDER BY 1", &[])
        .await
        .unwrap()
        .iter()
        .map(|r| (r.get(0), r.get(1)))
        .collect();
    assert_eq!(stated, [("EMPTY_DELIVERED_POPULATION".to_owned(), 1), ("NOT_APPLICABLE".to_owned(), 2)]);

    // a range: the two sessions before the sensor was withheld
    let early = coverage::scorecard(&client, PROFILE, Some(("2025-12-08", "2025-12-09")), None).await.unwrap();
    assert_eq!((early.sessions, early.uncounted), (2, 0));
    assert_eq!(lines(&early)[0], "M0-ANALYTICS\tbase\t2\t1\t2\t2\t100.0\t0\t0\t0\t0\t0\t0\t0\t0\t-\t-");
    assert!(lines(&early).contains(&"M0-PRINT-SIZE\tbase\t2\t64\t128\t128\t100.0\t0\t0\t0\t0\t0\t0\t0\t0\t-\t-".to_owned()));
    // a build: the rows it computed (here every row), and none of a build that computed nothing
    assert_eq!(coverage::scorecard(&client, PROFILE, None, Some(&base_build)).await.unwrap(), card);
    assert!(coverage::scorecard(&client, PROFILE, None, Some("0000000+none")).await.unwrap().sensors.is_empty());

    // the digest's line, alone and in the digest
    let line = "Coverage (census, plan 6.0): 5 of 6 sensors at the 95% gate on every asset (plan 6.4); worst: CDD-EVENTS01 (0%, 1 of 1 assets under) \
                (1 published revision not counted yet)";
    assert_eq!(coverage::digest_line(&card).unwrap(), line);
    let now = watch::now(&client).await.unwrap();
    assert_eq!(coverage::digest_block(&mut client, PROFILE, &now).await.unwrap(), line);
    assert_eq!(runview::run_block(&mut client, PROFILE, &now).await.last().unwrap(), line);
    let digest = watch::digest(&mut client, &settings(), &now).await.unwrap();
    assert!(digest.lines().any(|l| l == line), "{digest}");
    drop(client);
    scratch.drop().await;
}

async fn dark_open(client: &Client) -> Vec<(String, String, String)> {
    client
        .query("SELECT key, summary, command FROM core.problem WHERE kind = 'SENSOR_WENT_DARK' AND resolved_at IS NULL ORDER BY key", &[])
        .await
        .unwrap()
        .iter()
        .map(|r| (r.get(0), r.get(1), r.get(2)))
        .collect()
}

async fn posts(client: &Client) -> Vec<String> {
    client.query("SELECT message FROM core.notice WHERE post ORDER BY notice_id", &[]).await.unwrap().iter().map(|r| r.get(0)).collect()
}

/// The gap of 2026-11-24 (part of CDD-MACRO01 withheld on all 64 assets for four days, said by nothing): a sensor
/// complete across assets on one session and withheld for one reason on nearly all of them on the next opens
/// SENSOR_WENT_DARK once, is restated without a post while it lasts, and resolves when it publishes again.
/// Sessions are compared by the date they represent: a session published before the one before it is judged
/// when that one is published. It never fires for what is not counted yet, for a sensor withheld on the same
/// members every day (XLB's real faulted slot stored on 20 members each day), or for one complete on fewer than
/// `DARK_MIN_OBJECTS` members.
#[tokio::test]
#[ignore = "requires a disposable PostgreSQL server (VYREON_CORE_TEST_PG)"]
async fn a_sensor_that_goes_dark_across_assets_is_said_once_and_resolves() {
    let (scratch, mut client, _) = ready("coverage_dark").await;
    let s = settings();
    let members = listed_2025_12_10();
    let (supported, withheld) = (census_body(PRINT, "SPY"), census_body(PRINT, "AAPL"));
    let fault = ENGINE_FAULT_BODY_XLB.trim_end();
    let routine: Vec<String> = members[..20].to_vec();
    let two = ["AAPL".to_owned(), "AMD".to_owned()];
    let rest: Vec<String> = members.iter().filter(|m| !two.contains(m)).cloned().collect();
    let dark_of = |c: &watch::Change| -> (Vec<String>, Vec<String>, Vec<String>) {
        let only = |v: &[String]| v.iter().filter(|x| x.starts_with("Sensor went dark")).cloned().collect::<Vec<_>>();
        (only(&c.opened), only(&c.restated), only(&c.resolved))
    };
    let none = (Vec::new(), Vec::new(), Vec::new());

    // two sessions complete on all 64: nothing
    for day in ["2025-12-08", "2025-12-09"] {
        publish(&mut client, "dark", day).await;
        store(&client, day, PRINT, &supported, &members).await;
        store(&client, day, "SAI-EXQ01", fault, &routine).await;
    }
    let now = count(&mut client).await;
    assert_eq!(dark_of(&watch::check(&mut client, &s, &now).await.unwrap()), none);

    // the 10th: withheld whole on all 64. Not counted yet: nothing is said
    publish(&mut client, "dark", "2025-12-10").await;
    store(&client, "2025-12-10", PRINT, &withheld, &members).await;
    store(&client, "2025-12-10", "SAI-EXQ01", fault, &routine).await;
    let now = watch::now(&client).await.unwrap();
    coverage::refresh_dark(&mut client, PROFILE, &now).await.unwrap();
    assert_eq!(dark_of(&watch::check(&mut client, &s, &now).await.unwrap()), none);
    // counted: one problem, one alert; the sensor withheld on the same 20 members every day is none
    let now = count(&mut client).await;
    let first = "Sensor went dark: M0-PRINT-SIZE is withheld (no execution scope) on 64 of the 64 assets it was complete on the session before, since Dec 10, 2025 (1 session so far)";
    assert_eq!(dark_of(&watch::check(&mut client, &s, &now).await.unwrap()), (vec![first.to_owned()], vec![], vec![]));
    assert_eq!(dark_open(&client).await, [("M0-PRINT-SIZE 2025-12-10".to_owned(), first.to_owned(), format!("vyreon-core scorecard {PROFILE} 2025-12-10 2025-12-10"))]);
    let alert = watch::posted_alert("SENSOR_WENT_DARK", first, "");
    assert!(alert.starts_with("⚠️ Problem: Sensor went dark: M0-PRINT-SIZE is withheld (no execution scope) on 64 of the 64 assets"), "{alert}");
    assert!(alert.contains("\nPublished numbers affected: that sensor's readings are withheld with their stated reason on those assets until it publishes again."), "{alert}");
    assert_eq!(posts(&client).await.iter().filter(|p| **p == alert).count(), 1, "{:?}", posts(&client).await);
    // the same minute again: nothing more
    assert_eq!(dark_of(&watch::check(&mut client, &s, &now).await.unwrap()), none);

    // the 11th, still withheld on all: the open problem says what holds now, and nothing is posted
    publish(&mut client, "dark", "2025-12-11").await;
    store(&client, "2025-12-11", PRINT, &withheld, &members).await;
    store(&client, "2025-12-11", "SAI-EXQ01", fault, &routine).await;
    let now = count(&mut client).await;
    let second = "Sensor went dark: M0-PRINT-SIZE is withheld (no execution scope) on 64 of the 64 assets it was complete on the session before, since Dec 10, 2025 (2 sessions so far, the latest Dec 11, 2025)";
    assert_eq!(dark_of(&watch::check(&mut client, &s, &now).await.unwrap()), (vec![], vec![second.to_owned()], vec![]));
    assert_eq!(dark_open(&client).await[0].2, format!("vyreon-core scorecard {PROFILE} 2025-12-10 2025-12-11"));
    assert_eq!(posts(&client).await.iter().filter(|p| p.contains("Sensor went dark")).count(), 1);

    // the 12th: it publishes again on 62 of the 64: resolved
    publish(&mut client, "dark", "2025-12-12").await;
    store(&client, "2025-12-12", PRINT, &withheld, &two).await;
    store(&client, "2025-12-12", PRINT, &supported, &rest).await;
    store(&client, "2025-12-12", "SAI-EXQ01", fault, &routine).await;
    let now = count(&mut client).await;
    assert_eq!(dark_of(&watch::check(&mut client, &s, &now).await.unwrap()), (vec![], vec![], vec![second.to_owned()]));
    assert!(dark_open(&client).await.is_empty());
    assert!(posts(&client).await.iter().any(|p| p.starts_with("✅ Resolved: Sensor went dark: M0-PRINT-SIZE")));

    // out of order, as the backfill publishes: the 16th (withheld on all) before the 15th. With no published
    // session before it, it is compared with nothing
    publish(&mut client, "dark", "2025-12-16").await;
    store(&client, "2025-12-16", PRINT, &withheld, &members).await;
    let now = count(&mut client).await;
    assert_eq!(dark_of(&watch::check(&mut client, &s, &now).await.unwrap()), none);
    // the 15th published after it, complete on all: the 16th is judged against it, by the dates they represent.
    // Here by the watch's own minute: it counts and reads after its check, so the next minute's check says it
    publish(&mut client, "dark", "2025-12-15").await;
    store(&client, "2025-12-15", PRINT, &supported, &members).await;
    let third = "Sensor went dark: M0-PRINT-SIZE is withheld (no execution scope) on 64 of the 64 assets it was complete on the session before, since Dec 16, 2025 (1 session so far)";
    let now = watch::now(&client).await.unwrap();
    assert_eq!(dark_of(&watch::tick(&mut client, &s, &now).await.unwrap()), none);
    assert_eq!(dark_of(&watch::tick(&mut client, &s, &now).await.unwrap()), (vec![third.to_owned()], vec![], vec![]));
    // the read failing is a problem of its own (here: its own record gone), and the open one stays as it is
    client.batch_execute("ALTER TABLE core.sensor_dark_read RENAME TO sensor_dark_read_away").await.unwrap();
    let failing = watch::tick(&mut client, &s, &now).await.unwrap();
    assert!(failing.opened.iter().any(|o| o.starts_with("Watch failing: cannot read which sensors went dark across assets")), "{failing:?}");
    assert_eq!(dark_open(&client).await.len(), 1);
    client.batch_execute("ALTER TABLE core.sensor_dark_read_away RENAME TO sensor_dark_read").await.unwrap();
    let back = watch::tick(&mut client, &s, &now).await.unwrap();
    assert_eq!(back.resolved.iter().filter(|r| r.starts_with("Watch failing: cannot read which sensors went dark")).count(), 1, "{back:?}");
    // a minute in which nothing was published or counted reads nothing again
    let read_at: String = client.query_one("SELECT read_at::text FROM core.sensor_dark_read", &[]).await.unwrap().get(0);
    let later: String = client.query_one("SELECT ($1::text::timestamptz + interval '1 minute')::text", &[&now]).await.unwrap().get(0);
    coverage::refresh_dark(&mut client, PROFILE, &later).await.unwrap();
    assert_eq!(client.query_one("SELECT read_at::text FROM core.sensor_dark_read", &[]).await.unwrap().get::<_, String>(0), read_at);
    // the 17th: complete again, on 15 members only (the others have no reading): the 16th's resolves
    let fifteen: Vec<String> = members[..15].to_vec();
    publish(&mut client, "dark", "2025-12-17").await;
    store(&client, "2025-12-17", PRINT, &supported, &fifteen).await;
    let now = count(&mut client).await;
    assert_eq!(dark_of(&watch::check(&mut client, &s, &now).await.unwrap()), (vec![], vec![], vec![third.to_owned()]));
    // the 18th: withheld on those 15. Fewer than DARK_MIN_OBJECTS were complete the session before: not judged
    assert!((fifteen.len() as i64) < coverage::DARK_MIN_OBJECTS);
    publish(&mut client, "dark", "2025-12-18").await;
    store(&client, "2025-12-18", PRINT, &withheld, &fifteen).await;
    let now = count(&mut client).await;
    assert_eq!(dark_of(&watch::check(&mut client, &s, &now).await.unwrap()), none);
    assert!(coverage::dark(&client, PROFILE, &now).await.unwrap().is_empty());
    drop(client);
    scratch.drop().await;
}

/// C-104 (engine D-570, plan line 4.12.4; its assertion's B6 and D5). PCR-UACT-I01's real stored body of SPY
/// 2025-04-11 (`test_support::UACT_OBSERVATION_BODIES_2025_04_11`, the engine's) under five members of one session:
/// SPY as published (complete); QQQ with the official volume absent: its two absent observations (the official
/// figure and the ratio) leave the reading complete; IWM, the published body with BELOW_75_COMPLETE on its
/// SUPPORTED `volume.total`: counted incomplete at the grain `qualifier`; DIA the same with THIN_INPUT: complete
/// (no other code keeps a value out of coverage); XLK, QQQ's body with the two absent figures' visibility set back
/// to EXPORT (the positive control: as values they make the reading incomplete). Each variant alters one field of
/// the real body.
#[tokio::test]
#[ignore = "requires a disposable PostgreSQL server (VYREON_CORE_TEST_PG)"]
async fn an_absent_observation_leaves_a_reading_complete_and_below_75_complete_does_not() {
    let (scratch, mut client, _) = ready("coverage_observations").await;
    let bodies: Vec<Value> = serde_json::from_str(test_support::UACT_OBSERVATION_BODIES_2025_04_11).unwrap();
    let (published, absent) = (bodies[0]["body_text"].as_str().unwrap(), bodies[1]["body_text"].as_str().unwrap());
    let edited = |text: &str, edit: &dyn Fn(&mut Value)| {
        let mut b: Value = serde_json::from_str(text).unwrap();
        edit(&mut b);
        b.to_string()
    };
    let qualified = |code: &'static str| edited(published, &move |b| b["measurement"]["value"]["roles"][0]["qualifiers"] = serde_json::json!([code]));
    let as_values = edited(absent, &|b| {
        for i in [15, 16] {
            b["measurement"]["value"]["roles"][i]["visibility"] = "EXPORT".into();
        }
    });
    let day = "2025-12-08";
    publish(&mut client, "observations", day).await;
    const UACT: &str = "PCR-UACT-I01";
    for (object, body) in [("SPY", published.to_owned()), ("QQQ", absent.to_owned()), ("IWM", qualified("BELOW_75_COMPLETE")), ("DIA", qualified("THIN_INPUT")), ("XLK", as_values)] {
        store(&client, day, UACT, &body, &[object.to_owned()]).await;
    }
    count(&mut client).await;
    let stated: Vec<(String, String, i32, Vec<String>)> = client
        .query("SELECT grain, reason, n, objects FROM core.withheld_tally WHERE measurement_id = $1 ORDER BY 1, 2", &[&UACT])
        .await
        .unwrap()
        .iter()
        .map(|r| (r.get(0), r.get(1), r.get(2), r.get(3)))
        .collect();
    assert_eq!(stated, [
        ("qualifier".to_owned(), "BELOW_75_COMPLETE".to_owned(), 1, vec!["IWM".to_owned()]),
        ("role".to_owned(), "OFFICIAL_VOLUME_UNAVAILABLE".to_owned(), 2, vec!["XLK".to_owned()]),
    ]);
    let card = coverage::scorecard(&client, PROFILE, None, None).await.unwrap();
    let uact = card.sensors.iter().find(|s| s.measurement_id == UACT).unwrap();
    assert_eq!((uact.objects, uact.readings, uact.complete), (5, 5, 3));
    let mut worst: Vec<&str> = uact.worst.iter().map(|w| w.0.as_str()).collect();
    worst.sort();
    assert_eq!(worst, ["IWM", "XLK"]);
    // the census says the same, read from the counts and from the bodies (a build asked)
    let (_, lines) = core_db::census::withheld(&client, PROFILE, day, day, None).await.unwrap();
    let mine: Vec<(String, String, i64)> = lines.iter().filter(|l| l.measurement_id == UACT).map(|l| (l.grain.clone(), l.reason.clone(), l.count)).collect();
    assert_eq!(mine, [("role".to_owned(), "OFFICIAL_VOLUME_UNAVAILABLE".to_owned(), 2), ("qualifier".to_owned(), "BELOW_75_COMPLETE".to_owned(), 1)]);
    let build: String = client.query_one("SELECT engine_build FROM vyreon.day_revision WHERE represented_date = $1::text::date", &[&day]).await.unwrap().get(0);
    let (_, read) = core_db::census::withheld(&client, PROFILE, day, day, Some(&build)).await.unwrap();
    let from_bodies: Vec<(String, String, i64)> = read.iter().filter(|l| l.measurement_id == UACT).map(|l| (l.grain.clone(), l.reason.clone(), l.count)).collect();
    assert_eq!(from_bodies, mine);
    drop(client);
    scratch.drop().await;
}

/// C-105 (engine D-571, plan line 4.8.3, its B6; S6, S7, S15, S21). The first build's real FIELD bodies of 2024-07-09
/// (revision 268, `test_support::FIELD_BODIES_2024_07_09`) in one session, each with one field altered as stated:
/// with D-571's visibilities (the member state arrays of DIST01, OPTBR01 and SUP01 marked OBSERVATION, as the
/// engine now writes them) they state nothing: DIST01, OPTBR01 and SUP01 are complete; M0-FIELD-ANALYTICS states
/// its group arrays' 4 withheld cells (its value arrays are counted, S21) and no group coordinate. A second session
/// holds the same bodies with one M0 group coordinate set WITHHELD (counted at the grain `coordinate`, which the
/// census missed before) and OPTBR01 without one of its observation arrays (no complete or applicable count moves).
/// FIELD-DIM01 and FIELD-SUB01 are read into the private column only. A third session holds the bodies as first
/// published (no visibility): their member state cells are counted, as before.
#[tokio::test]
#[ignore = "requires a disposable PostgreSQL server (VYREON_CORE_TEST_PG)"]
async fn field_observations_state_nothing_and_groups_are_read() {
    let (scratch, mut client, _) = ready("coverage_field").await;
    let bodies: Vec<Value> = serde_json::from_str(test_support::FIELD_BODIES_2024_07_09).unwrap();
    let body = |id: &str| -> Value {
        let b = bodies.iter().find(|b| b["measurement_id"] == id).unwrap();
        let text = b["body_text"].as_str().unwrap();
        assert_eq!(core_contract::sha256_hex(format!("{text}\n").as_bytes()), b["body_sha256"].as_str().unwrap());
        serde_json::from_str(text).unwrap()
    };
    let observed = |id: &str| -> Value {
        let mut b = body(id);
        for a in b["arrays"].as_array_mut().unwrap() {
            let role = a["role"].as_str().unwrap().to_owned();
            if role == "object_return_state" || role.ends_with(".object_value_state") || role == "support_tensor" {
                a["visibility"] = "OBSERVATION".into();
            }
        }
        b
    };
    const OWNERS: [&str; 6] = ["FIELD-DIST01", "FIELD-OPTBR01", "FIELD-SUP01", "M0-FIELD-ANALYTICS", "FIELD-DIM01", "FIELD-SUB01"];
    let field = ["FIELD.CORE64".to_owned()];
    let (d1, d2, d3) = ("2025-12-08", "2025-12-09", "2025-12-10");
    for day in [d1, d2, d3] {
        publish(&mut client, "field", day).await;
    }
    for id in OWNERS {
        store(&client, d1, id, &observed(id).to_string(), &field).await;
        let mut second = observed(id);
        if id == "M0-FIELD-ANALYTICS" {
            let c = &mut second["groups"][0]["coordinates"][4];
            (c["state"], c["reason"], c["value"]) = ("WITHHELD".into(), "MISSING_REQUIRED_INPUT".into(), Value::Null);
        }
        if id == "FIELD-OPTBR01" {
            let arrays = second["arrays"].as_array_mut().unwrap();
            let k = arrays.iter().position(|a| a["role"] == "oi_call_share.object_value_state").unwrap();
            arrays.remove(k);
        }
        store(&client, d2, id, &second.to_string(), &field).await;
        store(&client, d3, id, &body(id).to_string(), &field).await;
    }
    count(&mut client).await;
    let tally = |day: &'static str| {
        let client = &client;
        async move {
            let rows = client
                .query(
                    "SELECT w.measurement_id, w.grain, w.reason, w.n FROM core.withheld_tally w JOIN vyreon.day_revision d USING (revision_id)
                     WHERE d.represented_date = $1::text::date AND w.measurement_id = ANY($2::text[]) AND w.measurement_id NOT IN ('FIELD-DIM01', 'FIELD-SUB01')
                     ORDER BY 1, 2, 3",
                    &[&day, &OWNERS.to_vec()],
                )
                .await
                .unwrap();
            rows.iter().map(|r| (r.get::<_, String>(0), r.get::<_, String>(1), r.get::<_, String>(2), r.get::<_, i32>(3))).collect::<Vec<_>>()
        }
    };
    let m0 = |grain: &str, reason: &str, n: i32| ("M0-FIELD-ANALYTICS".to_owned(), grain.to_owned(), reason.to_owned(), n);
    assert_eq!(tally(d1).await, [m0("cell", "EMPTY_DELIVERED_POPULATION", 2), m0("cell", "MISSING_REQUIRED_INPUT", 2)]);
    assert_eq!(tally(d2).await, [m0("cell", "EMPTY_DELIVERED_POPULATION", 2), m0("cell", "MISSING_REQUIRED_INPUT", 2), m0("coordinate", "MISSING_REQUIRED_INPUT", 1)]);
    let first = tally(d3).await;
    let n = |id: &str| first.iter().filter(|r| r.0 == id).map(|r| r.3).sum::<i32>();
    assert_eq!((n("FIELD-DIST01"), n("FIELD-OPTBR01"), n("FIELD-SUP01"), n("M0-FIELD-ANALYTICS")), (1, 16, 18, 4));
    let card = coverage::scorecard(&client, PROFILE, Some((d1, d2)), None).await.unwrap();
    let line = |id: &str| card.sensors.iter().find(|s| s.measurement_id == id).map(|s| (s.readings, s.complete));
    assert_eq!(line("FIELD-DIST01"), Some((2, 2)));
    assert_eq!(line("FIELD-OPTBR01"), Some((2, 2)));
    assert_eq!(line("M0-FIELD-ANALYTICS"), Some((2, 0)));
    // C-121: FIELD-SUP01, served to no reader, is in the private column beside DIM01 and SUB01, its observations still
    // stating nothing
    for private in ["FIELD-DIM01", "FIELD-SUB01", "FIELD-SUP01"] {
        assert_eq!(line(private), None);
    }
    assert_eq!(card.private.iter().map(|s| s.measurement_id.as_str()).collect::<Vec<_>>(), ["FIELD-DIM01", "FIELD-SUB01", "FIELD-SUP01"]);
    assert_eq!(card.private.iter().find(|s| s.measurement_id == "FIELD-SUP01").map(|s| (s.readings, s.complete)), Some((2, 2)));
    assert!(coverage::header(&card, Some((d1, d2)), None).ends_with("; outside the count (private column): FIELD-DIM01, FIELD-SUB01, FIELD-SUP01"));
    drop(client);
    scratch.drop().await;
}

/// C-120 (plan line 6.0 (d), (f); engine D-582 row 14 as amended): a 20-F filer's public float is NOT APPLICABLE by its
/// filing regime, a dated outside fact (`coverage::FILING_REGIMES`), not ABSENT. Witness: TSM's real CDD-CAPVAL01 of
/// 2026-11-27 as the engine's `eng-s8` computes it (`test_support::CAPVAL_TSM_2026_11_27`), which states the float
/// NOT_REPORTED_BY_FILER with the state NOT_APPLICABLE; stored as a session of TSM's 20-F span (2025-12-10): the tally
/// keeps the engine's reason and the reading is complete, the float in the NOT APPLICABLE column.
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
    assert_eq!(capval, "CDD-CAPVAL01\tbase\t1\t1\t1\t1\t100.0\t0\t0\t0\t1\t0\t0\t0\t0\t-\t-");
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
            "VS-O04\tbase\t1\t1\t1\t0\t0.0\t1\t1\t0\t0\t0\t0\t0\t1\tETHA 0.0%\tNO_PRIOR_HISTORY",
            "VS-O02\tbase\t1\t2\t2\t1\t50.0\t1\t1\t0\t0\t0\t1\t0\t1\tETHA 0.0%\tNO_PRIOR_HISTORY",
            "PATH-L01\tbase\t1\t1\t1\t1\t100.0\t0\t0\t0\t0\t0\t1\t0\t0\t-\t-",
            "PATH-L03-L07\tbase\t1\t1\t1\t1\t100.0\t0\t0\t0\t0\t0\t1\t0\t0\t-\t-",
            "VS-L01\tbase\t1\t1\t1\t1\t100.0\t0\t0\t0\t0\t0\t1\t0\t0\t-\t-",
            "VS-P01\tbase\t1\t1\t1\t1\t100.0\t0\t0\t0\t0\t0\t1\t0\t0\t-\t-",
        ]
    );
    drop(client);
    scratch.drop().await;
}
