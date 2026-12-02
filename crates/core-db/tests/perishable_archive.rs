//! The perishable archive (C-052) in the database: a day block asks to archive one object of a day
//! it published, core records the request and signs an upload URL for a content-addressed key,
//! reads the object back before it is KEPT, keeps another version beside the first until the
//! session's archive is final, never stores the URL, and counts what is missing. The objects are
//! real files core treats as opaque bytes (AAPL's reduced tape of 2025-12-10 and the macro capture
//! of 2025-12-03, as in the input-capture tests); the day is the real slice of 2025-12-10. Run with
//! `cargo test -- --ignored`.
use core_db::archive::{self, Answer, Head, Request, Spaces};
use core_db::publish::publish_for_lease;
use core_db::watch::{self, ArchiveWatch, Settings};
use core_db::work::{self, Kind, LeaseError};
use core_db::{build, migrate, universe};
use md5::{Digest, Md5};
use serde_json::{Value, json};
use test_support::slice::{BASE, bundle, inventories, parts};
use test_support::{MACRO_CAPTURE, Scratch, TAPE_AAPL};
use tokio_postgres::Client;

const PROFILE: &str = "FREE_REPORT_64";
const HOUR: f64 = 3600.0;
const SECRET: &str = "the-spaces-secret-of-this-test";

fn spaces() -> Spaces {
    // never contacted here: the read-back is given as a `Head`
    Spaces::new("https://nyc3.digitaloceanspaces.com", "nyc3", "vyreon-data", "DO00ARCHIVETESTKEY", SECRET).unwrap()
}

fn request(category: &str, session: &str, bytes: &[u8]) -> Request {
    let md5: String = Md5::digest(bytes).iter().map(|b| format!("{b:02x}")).collect();
    Request { category: category.into(), session: session.into(), bytes: bytes.len() as i64, sha256: core_contract::sha256_hex(bytes), md5 }
}

/// What the bucket answers for an object holding `bytes` uploaded with the signed headers.
fn head_of(bytes: &[u8]) -> Head {
    let r = request("act01-auto", "2025-12-10", bytes);
    Head { status: 200, bytes: Some(r.bytes), etag: Some(format!("\"{}\"", r.md5)), sha256: Some(r.sha256) }
}

async fn at(client: &Client, sql: &str) -> String {
    client.query_one(&format!("SELECT ({sql})::text"), &[]).await.unwrap().get(0)
}

// Origin (real witness): the real slice 2025-12-10, AAPL tape and macro capture: a published day's perishables requested, verified, kept and frozen (C-052)
#[tokio::test]
#[ignore = "requires a disposable PostgreSQL server (VYREON_CORE_TEST_PG)"]
async fn a_published_days_perishables_are_requested_verified_kept_and_frozen() {
    let scratch = Scratch::new("archive").await;
    let mut client = scratch.client().await;
    migrate::apply(&mut client, &migrate::embedded().unwrap()).await.unwrap();
    work::load_calendar(&mut client, &serde_json::from_str(test_support::CALENDAR).unwrap()).await.unwrap();
    let fixtures = test_support::fixtures();
    let doc = universe::read_responses(&fixtures.join("engine-v1-PROFILE.json"), &fixtures.join("intrinio-universe")).unwrap();
    universe::store(&mut client, &doc).await.unwrap();
    let mut builds = Vec::new();
    for (i, inventory) in inventories().into_iter().enumerate() {
        // the base build publishes the day's day-local revision as well (C-031)
        let inventory = if i == 0 { test_support::slice::with_day_local(inventory) } else { test_support::slice::reading(inventory) };
        let b = build::register(&mut client, &inventory).await.unwrap().engine_build;
        build::admit(&client, &b, &json!({"checklist": "archive test"})).await.unwrap();
        builds.push(b);
    }
    let (base_build, derived_build) = (builds[0].clone(), builds[1].clone());
    work::schedule(&mut client, Kind::DayBlock, PROFILE, &base_build, "2025-12-10", "2025-12-10", 30).await.unwrap();
    work::schedule(&mut client, Kind::OrderedPass, PROFILE, &derived_build, "2025-12-10", "2025-12-10", 1).await.unwrap();
    let block = work::claim(&mut client, Kind::DayBlock, &base_build, "w1", HOUR).await.unwrap().unwrap();
    let s = spaces();
    let refused = |r: Result<Answer, LeaseError>, says: &str| assert!(matches!(r, Err(LeaseError::Refused(ref m)) if m.contains(says)), "{r:?} should say {says}");

    // a day not published archives nothing
    let early = "2025-12-11 21:00:00+00";
    refused(archive::request(&mut client, &s, &block.token, &request("act01-auto", "2025-12-10", TAPE_AAPL), early).await, "has published");
    // C-096: its logs are kept all the same (a day that never publishes is the one whose logs are wanted), for
    // a session of the block only; and its steps are kept as a history, a change of progress words not a step
    let logs = request(archive::RUN_LOGS, "2025-12-10", TAPE_AAPL);
    let Answer::Upload { key: log_key, .. } = archive::request(&mut client, &s, &block.token, &logs, early).await.unwrap() else { panic!("an upload") };
    assert_eq!(log_key, format!("perishables/run-logs/2025-12-10/{}.tar.zst", logs.sha256));
    refused(archive::request(&mut client, &s, &block.token, &request(archive::RUN_LOGS, "2025-12-11", TAPE_AAPL), early).await, "not a session of day block");
    assert!(archive::missing(&client, PROFILE, None, "2025-12-12 21:00:00+00").await.unwrap().is_empty(), "logs not kept are no missing perishable");
    // (the perishables' own counts below are read without it)
    client.execute("DELETE FROM core.perishable_archive WHERE category = 'run-logs'", &[]).await.unwrap();
    work::report_step_with(&mut client, &block.token, "download 2025-12-10", None, None, None).await.unwrap();
    work::report_step_with(&mut client, &block.token, "download 2025-12-10", None, None, Some("options 3 of 64")).await.unwrap();
    work::report_step_with(&mut client, &block.token, "compute 2025-12-10", None, None, None).await.unwrap();
    let job: i64 = client.query_one("SELECT job_id FROM core.lease WHERE worker = 'w1'", &[]).await.unwrap().get(0);
    let steps = core_db::census::steps(&client, job).await.unwrap();
    assert_eq!(steps.iter().map(|s| (s.2.as_str(), s.5.is_some())).collect::<Vec<_>>(), [("download 2025-12-10", true), ("compute 2025-12-10", false)]);
    let (header, scalars, files) = parts(BASE);
    let path = bundle("archive-base", &header, &scalars, &files);
    let base = publish_for_lease(&mut client, &path, &block.token).await.unwrap().revision_id;
    std::fs::remove_file(&path).unwrap();
    let (h, s2, f) = test_support::slice::day_local_parts(&base_build, "2025-12-10", base);
    let path = bundle("archive-day-local", &h, &s2, &f);
    publish_for_lease(&mut client, &path, &block.token).await.unwrap();
    std::fs::remove_file(&path).unwrap();
    // published, not yet done (audit round x, 9): the block's current day is not one it has
    // published until it says so; the worker archives after `day_done`
    refused(archive::request(&mut client, &s, &block.token, &request("act01-auto", "2025-12-10", TAPE_AAPL), early).await, "has published");
    work::day_done(&mut client, &block.token, "2025-12-10").await.unwrap();
    // C-096: the census reads the published day as it is (the real slice's AAPL day): its five bodies state nothing
    let (read, lines) = core_db::census::withheld(&client, PROFILE, "2025-12-10", "2025-12-10", None).await.unwrap();
    assert_eq!((read, lines.len()), (core_db::census::Read { days: 1, slots: 5 }, 0));
    // C-097: the watch counts what each published revision withholds, once; the census then reads the counts. C-150 (fix
    // list X3): the count reads the M0 bodies' product streams too, where their axes state what they withhold. Origin (real
    // witness): AAPL 2025-12-10, M0-ANALYTICS' sixth group withheld on its six model coordinates (MODEL_INPUT_UNAVAILABLE)
    // and M0-GAMMA-CHANGE's two of nine groups on their five (INCOMPATIBLE_COMMON_SUPPORT); both counted complete before.
    // The day has no flag (its build has no earlier day to compare), and the run and the timings read its stored report
    let counted_at = watch::now(&client).await.unwrap();
    assert!(core_db::runview::count_uncounted(&mut client, PROFILE, &counted_at, None).await.unwrap());
    let counted: i64 = client.query_one("SELECT count(*) FROM core.withheld_counted", &[]).await.unwrap().get(0);
    let published: i64 = client.query_one("SELECT count(*) FROM vyreon.day_revision WHERE published_at IS NOT NULL", &[]).await.unwrap().get(0);
    assert_eq!((counted, counted > 0), (published, true));
    assert!(core_db::runview::count_uncounted(&mut client, PROFILE, &counted_at, None).await.unwrap(), "counted once");
    let (counted_read, lines) = core_db::census::withheld(&client, PROFILE, "2025-12-10", "2025-12-10", None).await.unwrap();
    let said: Vec<(&str, &str, &str, i64)> = lines.iter().map(|l| (l.measurement_id.as_str(), l.grain.as_str(), l.reason.as_str(), l.count)).collect();
    assert_eq!(
        (counted_read, said),
        (read, vec![("M0-GAMMA-CHANGE", "axis", "INCOMPATIBLE_COMMON_SUPPORT", 10), ("M0-ANALYTICS", "axis", "MODEL_INPUT_UNAVAILABLE", 6)])
    );
    // the census of the build reads the same per object (the bodies, and the streams' counts)
    assert_eq!(core_db::census::withheld(&client, PROFILE, "2025-12-10", "2025-12-10", Some(&base_build)).await.unwrap().1, lines);
    let card = core_db::coverage::scorecard(&client, PROFILE, Some(("2025-12-10", "2025-12-10")), None).await.unwrap();
    // and the scorecard classes both readings ABSENT (each counted complete before)
    let m0: Vec<(&str, i64, i64, i64)> =
        card.sensors.iter().filter(|x| x.measurement_id.starts_with("M0-")).map(|x| (x.measurement_id.as_str(), x.readings, x.complete, x.absent)).collect();
    assert_eq!(m0, [("M0-ANALYTICS", 1, 0, 1), ("M0-GAMMA-CHANGE", 1, 0, 1)]);
    assert_eq!(core_db::runview::day_flags(&client, base).await.unwrap(), (core_db::runview::DayFlags::default(), true));
    let run = core_db::runview::run(&client, PROFILE, &counted_at).await.unwrap();
    assert_eq!((run.published, run.refusals, run.withheld.len()), (1, 0, 2));
    let timings = core_db::runview::timings(&client, PROFILE, None).await.unwrap();
    eprintln!("RUNVIEW {run:?} {timings:?}");

    // the request is recorded and answered with an upload URL for its content-addressed key,
    // valid ten minutes from the database's now, signing the length, Content-MD5 and SHA-256
    let first = request("act01-auto", "2025-12-10", TAPE_AAPL);
    let now = "2025-12-11 13:00:00+00";
    let Answer::Upload { archive_id, key, url, headers, expires_seconds } = archive::request(&mut client, &s, &block.token, &first, now).await.unwrap() else { panic!("an upload") };
    assert_eq!(key, format!("perishables/act01-auto/2025-12-10/{}.tar.zst", first.sha256));
    assert_eq!(expires_seconds, 600);
    assert!(url.starts_with(&format!("https://nyc3.digitaloceanspaces.com/vyreon-data/{key}?X-Amz-Algorithm=AWS4-HMAC-SHA256&")), "{url}");
    for part in ["X-Amz-Date=20251211T130000Z&", "X-Amz-Expires=600&", "X-Amz-SignedHeaders=content-length%3Bcontent-md5%3Bhost%3Bx-amz-meta-sha256&", "X-Amz-Signature="] {
        assert!(url.contains(part), "{part}");
    }
    let md5_b64 = headers.iter().find(|(k, _)| k == "content-md5").unwrap().1.clone();
    assert_eq!(md5_b64.len(), 24);
    assert_eq!(headers.iter().find(|(k, _)| k == archive::META_SHA256).unwrap().1, first.sha256);
    // the debug form never shows the URL
    assert!(!format!("{:?}", archive::request(&mut client, &s, &block.token, &first, now).await.unwrap()).contains("X-Amz-Signature"));
    let (state, issued, valid): (String, i32, f64) = {
        let r = client
            .query_one("SELECT state, urls_issued, extract(epoch FROM url_expires_at - requested_at)::float8 FROM core.perishable_archive WHERE archive_id = $1", &[&archive_id])
            .await
            .unwrap();
        (r.get(0), r.get(1), r.get(2))
    };
    assert_eq!((state.as_str(), issued, valid), ("REQUESTED", 2, 600.0));
    // the URL (a credential) is stored nowhere
    let signature = url.rsplit_once("X-Amz-Signature=").unwrap().1.to_owned();
    let everything = at(&client, "SELECT string_agg(row_to_json(a)::text, ' ') FROM core.perishable_archive a").await;
    assert!(!everything.contains(&signature) && !everything.contains("X-Amz") && !everything.contains(SECRET));

    // read back: kept only when the bucket holds the archive requested
    let t = archive::target(&client, &block.token, archive_id).await.unwrap();
    assert_eq!(archive::verify(&t, &head_of(TAPE_AAPL)), Ok(()));
    assert!(archive::verify(&t, &head_of(MACRO_CAPTURE)).is_err());
    assert!(archive::record(&mut client, &block.token, &t, &archive::verify(&t, &head_of(TAPE_AAPL)), "2025-12-11 13:01:00+00").await.unwrap());
    // kept: the same archive again is answered kept, with no URL; a late failure report does not undo it
    assert_eq!(archive::request(&mut client, &s, &block.token, &first, now).await.unwrap(), Answer::Kept { archive_id, key: key.clone() });
    assert!(archive::record(&mut client, &block.token, &t, &Err("late".into()), now).await.unwrap());

    // another version within the session's first 14 days is another object, beside the first
    let second = request("act01-auto", "2025-12-10", MACRO_CAPTURE);
    let Answer::Upload { archive_id: second_id, key: second_key, .. } = archive::request(&mut client, &s, &block.token, &second, "2025-12-12 13:00:00+00").await.unwrap() else { panic!("an upload") };
    assert_ne!(second_key, key);
    // the bucket holds something else under its key: FAILED, with what was found
    let t2 = archive::target(&client, &block.token, second_id).await.unwrap();
    let wrong = archive::verify(&t2, &head_of(TAPE_AAPL));
    assert!(wrong.as_ref().unwrap_err().contains("bytes"), "{wrong:?}");
    assert!(!archive::record(&mut client, &block.token, &t2, &wrong, "2025-12-12 13:01:00+00").await.unwrap());
    // a worker's failure carrying the URL is not kept as it was said
    let said = format!("PUT {url}: 403");
    assert!(!archive::record(&mut client, &block.token, &t2, &Err(format!("the worker: {said}")), "2025-12-12 13:02:00+00").await.unwrap());
    let failure = at(&client, &format!("SELECT failure FROM core.perishable_archive WHERE archive_id = {second_id}")).await;
    assert_eq!(failure, "(the reason is not kept: it carried a credential pattern)");
    // asked again, a new URL; the same SHA-256 with another size is refused
    let again = archive::request(&mut client, &s, &block.token, &second, "2025-12-12 14:00:00+00").await.unwrap();
    assert!(matches!(again, Answer::Upload { archive_id, .. } if archive_id == second_id), "{again:?}");
    refused(archive::request(&mut client, &s, &block.token, &Request { bytes: second.bytes + 1, ..second.clone() }, now).await, "this request differs");
    // more than 14 days after the session, with a version kept, the archive is final
    let today = at(&client, "now()").await;
    assert_eq!(archive::request(&mut client, &s, &block.token, &second, &today).await.unwrap(), Answer::Frozen { key: key.clone() });

    // what is refused: another category, a bad digest, an empty archive, a day not published, a
    // pass's lease, a gone lease
    refused(archive::request(&mut client, &s, &block.token, &request("company-capture", "2025-12-10", TAPE_AAPL), now).await, "not a perishable category");
    refused(archive::request(&mut client, &s, &block.token, &Request { sha256: "A".repeat(64), ..first.clone() }, now).await, "lowercase hex");
    refused(archive::request(&mut client, &s, &block.token, &Request { bytes: 0, ..first.clone() }, now).await, "1 to");
    refused(archive::request(&mut client, &s, &block.token, &request("exq01-events", "2025-12-09", TAPE_AAPL), now).await, "has published");
    assert_eq!(archive::request(&mut client, &s, "not-a-lease", &first, now).await, Err(LeaseError::Gone));

    // missing: what was requested and never kept (the second version is FAILED, but its
    // category has a kept version: nothing is missing), then, expected from 2025-12-10, the
    // day's cohort prints that were never requested
    let later = at(&client, "now() + interval '3 days'").await;
    assert_eq!(archive::missing(&client, PROFILE, None, &later).await.unwrap(), []);
    let expected = archive::missing(&client, PROFILE, Some("2025-12-10"), &later).await.unwrap();
    assert_eq!(expected.iter().map(|m| (m.session.as_str(), m.category.as_str())).collect::<Vec<_>>(), [("2025-12-10", "exq01-events")]);
    assert!((3 * 86_400 - 60..=3 * 86_400 + 600).contains(&expected[0].age), "{expected:?}");
    // within the grace after publishing, nothing is missing yet
    assert_eq!(archive::missing(&client, PROFILE, Some("2025-12-10"), &at(&client, "now() + interval '10 minutes'").await).await.unwrap(), []);
    let listed = archive::list(&client, Some("2025-12-10"), 10).await.unwrap();
    assert_eq!(listed.iter().map(|r| r["state"].as_str().unwrap()).collect::<Vec<_>>(), ["KEPT", "REQUESTED"]);
    assert!(archive::list(&client, Some("yesterday"), 10).await.is_err());

    // the watch: counted in the digest; a problem only past the configured age, resolved once kept
    let mut settings = Settings { profile: PROFILE.into(), deadlines_from: None, volume_bytes: None, deadline_hour: watch::DEADLINE_HOUR, daily: None, archive: None, refcheck_from: None, backup_days: None, spend: None, recompute: None, refcheck_rerun_hours: None, phase: None };
    settings.archive = Some(ArchiveWatch { expected_from: Some("2025-12-10".into()), alert_days: None });
    let digest = watch::digest(&mut client, &settings, &later).await.unwrap();
    assert!(digest.contains("Perishable archive: 1 missing (the oldest 2025-12-10 exq01-events, 3 days)"), "{digest}");
    // (the engine-v1 calendar's end is near at `later`: only the archive's problem is looked at)
    let archive_lines = |lines: Vec<String>| lines.into_iter().filter(|l| l.contains("Perishable archive")).collect::<Vec<_>>();
    assert!(archive_lines(watch::check(&mut client, &settings, &later).await.unwrap().opened).is_empty());
    settings.archive = Some(ArchiveWatch { expected_from: Some("2025-12-10".into()), alert_days: Some(4) });
    assert!(archive_lines(watch::check(&mut client, &settings, &later).await.unwrap().opened).is_empty(), "3 days is not past 4");
    settings.archive = Some(ArchiveWatch { expected_from: Some("2025-12-10".into()), alert_days: Some(2) });
    let opened = archive_lines(watch::check(&mut client, &settings, &later).await.unwrap().opened);
    assert_eq!(opened.len(), 1);
    assert!(opened[0].contains("Perishable archive: 1 missing for more than 2 days, the oldest 2025-12-10 exq01-events"), "{opened:?}");
    let prints = request("exq01-events", "2025-12-10", MACRO_CAPTURE);
    let Answer::Upload { archive_id: prints_id, .. } = archive::request(&mut client, &s, &block.token, &prints, &later).await.unwrap() else { panic!("an upload") };
    let t3 = archive::target(&client, &block.token, prints_id).await.unwrap();
    assert!(archive::record(&mut client, &block.token, &t3, &Ok(()), &later).await.unwrap());
    assert_eq!(archive_lines(watch::check(&mut client, &settings, &later).await.unwrap().resolved).len(), 1);
    assert!(watch::digest(&mut client, &settings, &later).await.unwrap().contains("Perishable archive: nothing missing"));

    // only the requesting job's live lease reports; a day block's lease ended reports nothing
    // the worker archives after `day_done`: the block's last day done, its lease still asks
    assert_eq!(archive::request(&mut client, &s, &block.token, &first, now).await.unwrap(), Answer::Kept { archive_id, key: key.clone() });
    work::finish(&mut client, &block.token).await.unwrap();
    assert_eq!(archive::record(&mut client, &block.token, &t, &Ok(()), &later).await, Err(LeaseError::Gone));
    let pass = work::claim(&mut client, Kind::OrderedPass, &derived_build, "p1", HOUR).await.unwrap().unwrap();
    refused(archive::request(&mut client, &s, &pass.token, &first, now).await, "not a day block");
    assert!(matches!(archive::target(&client, &pass.token, archive_id).await, Err(LeaseError::Refused(ref m)) if m.contains("not one job")));
    drop(client);
    scratch.drop().await;
}

/// C-098 (audit 2026-11-26, core 9): the census reads a withholding where each body schema states it. Seven
/// real bodies of the 2026-11-24/25 nightlies (`test_support::CENSUS_BODIES_2026_11_25`): the first version,
/// which read `measurement.value` alone, found only DBA's 29 role reasons among these; the counts here are the
/// ones production gives for the same rows.
// Origin (real witness): seven real bodies of the 2026-11-24/25 nightlies: the census reads each schema's withholdings (C-098 audit core 9: the first version found only DBA's 29 on these real rows)
#[tokio::test]
#[ignore = "requires a disposable PostgreSQL server (VYREON_CORE_TEST_PG)"]
async fn the_census_reads_every_schemas_withholdings() {
    let scratch = Scratch::new("census_schemas").await;
    let mut client = scratch.client().await;
    migrate::apply(&mut client, &migrate::embedded().unwrap()).await.unwrap();
    let bodies: Vec<Value> = serde_json::from_str(test_support::CENSUS_BODIES_2026_11_25).unwrap();
    let mut read: Vec<(String, String, String, String, i64)> = Vec::new();
    for b in &bodies {
        let (measurement, object, text) = (b["measurement_id"].as_str().unwrap(), b["object_id"].as_str().unwrap(), b["body_text"].as_str().unwrap());
        assert_eq!(core_contract::sha256_hex(format!("{text}\n").as_bytes()), b["body_sha256"].as_str().unwrap(), "{measurement} {object}: the body as published");
        let rows = client
            .query(
                &format!(
                    "WITH m AS (SELECT 1::bigint AS revision_id, $2::text AS measurement_id, $3::text AS object_id, '2026-11-25'::date AS represented_date, $1::text::jsonb AS b), r AS ({})
                     SELECT grain, reason, count(*) FROM r GROUP BY 1, 2 ORDER BY 1, 2",
                    core_db::census::stated("m")
                ),
                &[&text, &measurement, &object],
            )
            .await
            .unwrap();
        read.extend(rows.iter().map(|r| (measurement.to_owned(), object.to_owned(), r.get(0), r.get(1), r.get(2))));
    }
    let said: Vec<(&str, &str, &str, &str, i64)> = read.iter().map(|r| (r.0.as_str(), r.1.as_str(), r.2.as_str(), r.3.as_str(), r.4)).collect();
    assert_eq!(
        said,
        [
            ("CDD-CAPVAL01", "BABA", "coordinate", "NOT_REPORTED_BY_FILER", 4),
            ("CDD-CAPVAL01", "BABA", "coordinate", "REPRESENTATION_INCOMPATIBLE", 19),
            ("CDD-CAPVAL01", "BABA", "slot", "REPRESENTATION_INCOMPATIBLE", 1),
            ("CDD-EVENTS01", "TSM", "coordinate", "EMPTY_DELIVERED_POPULATION", 1),
            // C-129 (fix list B6): of TSM's two NOT_APPLICABLE coordinates, its 8-K release anchor (a 20-F filer's) is
            // counted at its own grain, the dated regime deciding it
            ("CDD-EVENTS01", "TSM", "coordinate", "NOT_APPLICABLE", 1),
            ("CDD-EVENTS01", "TSM", "regime_8k", "NOT_APPLICABLE", 1),
            ("FIELD-OPTBR01", "FIELD.CORE64", "cell", "CARRY_NOT_IDENTIFIED", 2),
            ("M0-PRINT-SIZE", "AAPL", "coordinate", "NO_EXECUTION_SCOPE", 15),
            ("M0-PRINT-SIZE", "AAPL", "slot", "NO_EXECUTION_SCOPE", 1),
            // (SPY's supported M0-PRINT-SIZE states none)
            // C-110 (plan 6.0 (c)): a withheld piece of a visibility no reader is served (PRIVATE, PERSIST, PERSIST_SUPPORT)
            // is stated at the grain `private`: DBA's 17 of its 29 and EMB's V03 role 11 of its 27
            ("SAI-ACT01-INTRADAY", "DBA", "private", "PARENT_ENGINE_FAULT", 17),
            ("SAI-ACT01-INTRADAY", "DBA", "role", "PARENT_ENGINE_FAULT", 12),
            ("VS-V03-CURRENT", "EMB", "private", "INSUFFICIENT_ELIGIBLE", 2),
            ("VS-V03-CURRENT", "EMB", "role", "INSUFFICIENT_ELIGIBLE", 25),
        ]
    );
    scratch.drop().await;
}
