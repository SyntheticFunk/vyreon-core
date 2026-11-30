//! C-074: a scoped recompute (engine D-104, D-462) on the real slice of 2025-12-10 (AAPL's M0-ANALYTICS
//! with its event stream, M0-GAMMA-CHANGE, VS-IVS01 with its reader scalar, VS-Q01; DLM-MAX-PAIN as the
//! day-local revision; the derived revision as the ordered pass's), the engine's calendar and the
//! engine's real republish plans (`test_support::REPUBLISH_PLANS`). Run with `cargo test -- --ignored`.
//!
//! The byte-identity gate's core half: a copy-forward revision holds the recomputed slots as sent and
//! every other slot of the layer byte for byte as the revision it replaces (body text and JSONB,
//! receipt, coordinates, versions, state, event stream, reader scalars), and a scoped recompute of the
//! day leaves exactly what a full recompute of the same day leaves when the engine sends the same
//! bodies (the engine half: `vyreon-cli/tests/republish.rs`).
use core_contract::Republish;
use core_db::publish::publish_for_lease;
use core_db::republish::{self as rp};
use core_db::work::{self, Kind, LeaseError};
use core_db::{build, migrate, refcheck, universe};
use serde_json::json;
use test_support::Scratch;
use test_support::slice::{BASE, DERIVED, bundle, day_local_parts, inventories, parts, reading, with_day_local};
use tokio_postgres::Client;

const PROFILE: &str = "FREE_REPORT_64";
const HOUR: f64 = 3600.0;
const DAY: &str = "2025-12-10";
const TODAY: &str = "2026-11-24";
const REASON: &str = "D-999: the gamma change's window (test)";

async fn ready(test: &str) -> (Scratch, Client, String, String) {
    let scratch = Scratch::new(test).await;
    let mut client = scratch.client().await;
    migrate::apply(&mut client, &migrate::embedded().unwrap()).await.unwrap();
    work::load_calendar(&mut client, &serde_json::from_str(test_support::CALENDAR).unwrap()).await.unwrap();
    let fixtures = test_support::fixtures();
    let doc = universe::read_responses(&fixtures.join("engine-v1-PROFILE.json"), &fixtures.join("intrinio-universe")).unwrap();
    universe::store(&mut client, &doc).await.unwrap();
    let mut inv = inventories();
    let derived = build::register(&mut client, &reading(inv.remove(1))).await.unwrap().engine_build;
    let base = build::register(&mut client, &test_support::with_republish(with_day_local(inv.remove(0)))).await.unwrap().engine_build;
    for b in [&base, &derived] {
        build::admit(&client, b, &json!({"checklist": "republish test"})).await.unwrap();
    }
    (scratch, client, base, derived)
}

async fn send(client: &mut Client, name: &str, parts: (core_contract::Header, core_contract::Scalars, Vec<core_contract::SlotFiles>), token: &str) -> Result<core_db::publish::Published, LeaseError> {
    static SENT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let name = format!("{name}-{}", SENT.fetch_add(1, std::sync::atomic::Ordering::SeqCst));
    let path = bundle(&name, &parts.0, &parts.1, &parts.2);
    let r = publish_for_lease(client, &path, token).await;
    std::fs::remove_file(&path).unwrap();
    r
}

/// 2025-12-10 published by a day block (base, day-local), then its history revision by an ordered pass.
async fn published_day(client: &mut Client, base_build: &str, derived_build: &str) -> (i64, i64, i64) {
    work::schedule(client, Kind::DayBlock, PROFILE, base_build, DAY, DAY, 30).await.unwrap();
    let block = work::claim(client, Kind::DayBlock, base_build, "w1", HOUR).await.unwrap().unwrap();
    let base = send(client, "rp-base", parts(BASE), &block.token).await.unwrap().revision_id;
    let local = send(client, "rp-local", day_local_parts(base_build, DAY, base), &block.token).await.unwrap().revision_id;
    work::day_done(client, &block.token, DAY).await.unwrap();
    work::finish(client, &block.token).await.unwrap();
    work::schedule(client, Kind::OrderedPass, PROFILE, derived_build, DAY, DAY, 1).await.unwrap();
    let pass = work::claim(client, Kind::OrderedPass, derived_build, "p1", HOUR).await.unwrap().unwrap();
    let (mut h, s, f) = parts(DERIVED);
    h.base_revision = Some(base);
    let hist = send(client, "rp-hist", (h, s, f), &pass.token).await.unwrap().revision_id;
    work::finish(client, &pass.token).await.unwrap();
    (base, local, hist)
}

/// Every stored byte of a revision's slots, keyed by slot: the row (state, versions, digest, body text
/// and JSONB, receipt, coordinates), its event stream and its reader scalars.
async fn slots(client: &Client, revision: i64) -> Vec<(String, String)> {
    client
        .query(
            "SELECT m.measurement_id || '/' || m.object_id,
                    concat_ws(' | ', m.slot_state, m.science_version, m.method_version, m.body_sha256, m.body_text, m.body::text, m.receipt::text,
                              COALESCE(m.coordinates::text, '-'),
                              COALESCE((SELECT concat_ws(',', s.root_sha256, encode(s.root_bytes, 'hex'), s.events_sha256, s.event_count, s.byte_length, md5(s.events_gzip))
                                        FROM vyreon.measurement_stream s WHERE (s.revision_id, s.measurement_id, s.object_id) = (m.revision_id, m.measurement_id, m.object_id)), '-'),
                              COALESCE((SELECT string_agg(r.role_id || '=' || r.value::text, ',' ORDER BY r.role_id) FROM vyreon.reader_scalar r
                                        WHERE (r.revision_id, r.measurement_id, r.object_id) = (m.revision_id, m.measurement_id, m.object_id)), '-'))
             FROM vyreon.measurement m WHERE m.revision_id = $1 ORDER BY 1",
            &[&revision],
        )
        .await
        .unwrap()
        .iter()
        .map(|r| (r.get(0), r.get(1)))
        .collect()
}

async fn state(client: &Client, revision: i64) -> String {
    client.query_one("SELECT state FROM vyreon.day_revision WHERE revision_id = $1", &[&revision]).await.unwrap().get(0)
}

async fn carried(client: &Client, revision: i64) -> Vec<(String, Option<i64>)> {
    client
        .query("SELECT measurement_id, carried_from_revision FROM vyreon.measurement WHERE revision_id = $1 ORDER BY 1", &[&revision])
        .await
        .unwrap()
        .iter()
        .map(|r| (r.get(0), r.get(1)))
        .collect()
}

fn scope(job: i64, replaces: i64, measurements: &[&str], recomputed: &[&str], changed: &[&str]) -> Republish {
    let v = |x: &[&str]| x.iter().map(|m| (*m).to_owned()).collect::<Vec<_>>();
    Republish { job, replaces, families: vec![], measurements: v(measurements), recomputed: v(recomputed), value_changed: v(changed), reason: REASON.into() }
}

/// The slice's base revision narrowed to `keep`, as a copy-forward base bundle.
fn base_of(keep: &[&str], republish: Republish) -> (core_contract::Header, core_contract::Scalars, Vec<core_contract::SlotFiles>) {
    let (mut h, mut s, mut f) = parts(BASE);
    let kept: Vec<bool> = h.slots.iter().map(|slot| keep.contains(&slot.measurement_id.as_str())).collect();
    let mut i = 0;
    h.slots.retain(|_| (kept[i], i += 1).0);
    let mut i = 0;
    f.retain(|_| (kept[i], i += 1).0);
    s.reader_scalar.retain(|x| keep.contains(&x.measurement_id.as_str()));
    h.republish = Some(republish);
    (h, s, f)
}

/// The day-local revision on `base` carrying `keep` of its slots, as a copy-forward bundle.
fn local_of(build: &str, base: i64, keep: &[&str], republish: Republish) -> (core_contract::Header, core_contract::Scalars, Vec<core_contract::SlotFiles>) {
    let (mut h, mut s, mut f) = day_local_parts(build, DAY, base);
    let kept: Vec<bool> = h.slots.iter().map(|slot| keep.contains(&slot.measurement_id.as_str())).collect();
    let mut i = 0;
    h.slots.retain(|_| (kept[i], i += 1).0);
    let mut i = 0;
    f.retain(|_| (kept[i], i += 1).0);
    s.reader_scalar.retain(|x| keep.contains(&x.measurement_id.as_str()));
    h.republish = Some(republish);
    (h, s, f)
}

fn refused<T: std::fmt::Debug>(r: Result<T, LeaseError>, says: &str) {
    assert!(matches!(&r, Err(LeaseError::Refused(m)) if m.contains(says)), "{r:?} should say {says}");
}

/// The gate: a scoped recompute of M0-GAMMA-CHANGE (the engine's plan: base [M0-GAMMA-CHANGE], no
/// day-local member, history [DLM-UNUSUALNESS]) sends its one slot; core stages the base with the
/// other three slots copied byte for byte, publishes it with the carried day-local revision in one
/// transaction, and, no value having changed, leaves the history revision standing (D-104's narrowed
/// supersede). Every slot of both layers is then the published day's byte for byte, and a full
/// recompute of the day sending the same bodies leaves exactly the same slots. On the way: the scope's
/// bundles are refused when they carry another measurement, replace another revision, or change a
/// version without saying so; the day is not done before its day-local revision; the dump names the
/// day's revisions.
// Origin (real witness): the real slice 2025-12-10 and the engine's real plans: a scoped recompute of M0-GAMMA-CHANGE carries every other slot byte for byte and leaves the history standing (C-074, D-104)
#[tokio::test]
#[ignore = "requires a disposable PostgreSQL server (VYREON_CORE_TEST_PG)"]
async fn a_scoped_recompute_is_the_full_days_slots_and_carries_every_other_byte_for_byte() {
    let (scratch, mut client, b, d) = ready("rp_gate").await;
    let (base1, local1, hist1) = published_day(&mut client, &b, &d).await;
    let (base_bytes, local_bytes) = (slots(&client, base1).await, slots(&client, local1).await);
    assert_eq!(base_bytes.len(), 4);

    // the plan, from the engine's own graph
    let plan = rp::plan(&client, PROFILE, &b, &["M0-GAMMA-CHANGE"], DAY, DAY, 3, TODAY).await.unwrap();
    assert_eq!(plan.work.base.iter().map(String::as_str).collect::<Vec<_>>(), ["M0-GAMMA-CHANGE"]);
    assert!(plan.work.day_local.is_empty() && plan.work.history.contains("DLM-UNUSUALNESS") && plan.work.feeds.contains("M0-ANALYTICS"));
    assert_eq!((plan.sessions.clone(), plan.slots), (vec![DAY.to_owned()], (1, 5)));
    let made = rp::schedule(&mut client, PROFILE, &b, &plan.work, &plan.sessions, REASON).await.unwrap();
    assert!(rp::schedule(&mut client, PROFILE, &b, &plan.work, &plan.sessions, REASON).await.unwrap_err().contains("unfinished REPUBLISH job"));
    let job = made.jobs[0];
    let lease = work::claim(&mut client, Kind::Republish, &b, "r1", HOUR).await.unwrap().unwrap();
    assert_eq!((lease.job_id, lease.sessions.clone()), (job, vec![DAY.to_owned()]));

    // the dump: the day's published base and day-local revision
    let dump = std::env::temp_dir().join(format!("rp-dump-{}.tar", std::process::id()));
    refcheck::dump_to(&mut client, &lease.token, DAY, &dump).await.unwrap();
    let mut tar = tar::Archive::new(std::fs::File::open(&dump).unwrap());
    let mut revisions = String::new();
    for e in tar.entries().unwrap() {
        let mut e = e.unwrap();
        if e.path().unwrap().to_str() == Some("revisions.jsonl") {
            std::io::Read::read_to_string(&mut e, &mut revisions).unwrap();
        }
    }
    std::fs::remove_file(&dump).unwrap();
    let ids: Vec<i64> = revisions.lines().map(|l| serde_json::from_str::<serde_json::Value>(l).unwrap()["revision_id"].as_i64().unwrap()).collect();
    assert_eq!(ids, [base1, local1]);

    // refused: another measurement carried, another revision replaced, a version changed unsaid
    let m = ["M0-GAMMA-CHANGE"];
    refused(send(&mut client, "rp-x1", base_of(&["M0-GAMMA-CHANGE", "VS-Q01"], scope(job, base1, &m, &m, &[])), &lease.token).await, "the slots are not the inventory");
    let both = ["M0-GAMMA-CHANGE", "VS-Q01"];
    refused(send(&mut client, "rp-x2", base_of(&both, scope(job, base1, &m, &both, &[])), &lease.token).await, "recomputes [M0-GAMMA-CHANGE]");
    refused(send(&mut client, "rp-x3", base_of(&m, scope(job, local1, &m, &m, &[])), &lease.token).await, "but 2025-12-10's published base revision is now");
    let mut bumped = base_of(&m, scope(job, base1, &m, &m, &[]));
    bumped.0.slots[0].method_version.push_str("-next");
    refused(send(&mut client, "rp-x4", bumped, &lease.token).await, "but the bundle does not state M0-GAMMA-CHANGE changed");

    // the base: staged, its other slots copied; the reader still serves the day as it was
    let staged = send(&mut client, "rp-base2", base_of(&m, scope(job, base1, &m, &m, &[])), &lease.token).await.unwrap();
    assert!(staged.staged && staged.superseded == 0);
    let base2 = staged.revision_id;
    assert_eq!((state(&client, base2).await, state(&client, base1).await), ("STAGED".to_owned(), "PUBLISHED".to_owned()));
    assert_eq!(slots(&client, base2).await, base_bytes, "every slot byte for byte");
    assert_eq!(
        carried(&client, base2).await,
        [("M0-ANALYTICS".to_owned(), Some(base1)), ("M0-GAMMA-CHANGE".to_owned(), None), ("VS-IVS01".to_owned(), Some(base1)), ("VS-Q01".to_owned(), Some(base1))]
    );
    refused(work::day_done(&mut client, &lease.token, DAY).await, "has not published 2025-12-10's day-local revision");

    // the day-local revision on it, every slot carried: both published at once
    let local = send(&mut client, "rp-local2", local_of(&b, base2, &[], scope(job, local1, &m, &[], &[])), &lease.token).await.unwrap();
    assert!(!local.staged);
    let local2 = local.revision_id;
    for (r, s) in [(base1, "SUPERSEDED"), (local1, "SUPERSEDED"), (base2, "PUBLISHED"), (local2, "PUBLISHED"), (hist1, "PUBLISHED")] {
        assert_eq!(state(&client, r).await, s, "revision {r}");
    }
    assert_eq!(slots(&client, local2).await, local_bytes);
    assert_eq!(carried(&client, local2).await, [("DLM-MAX-PAIN".to_owned(), Some(local1))]);
    let recorded: serde_json::Value = serde_json::from_str(
        &client.query_one("SELECT republish_scope::text FROM vyreon.day_revision WHERE revision_id = $1", &[&base2]).await.unwrap().get::<_, String>(0),
    )
    .unwrap();
    assert_eq!((recorded["job"].as_i64(), recorded["replaces"].as_i64(), recorded["recomputed"].clone()), (Some(job), Some(base1), json!(["M0-GAMMA-CHANGE"])));
    assert_eq!(client.query_one("SELECT count(*) FROM core.job WHERE kind = 'ORDERED_PASS' AND state = 'QUEUED'", &[]).await.unwrap().get::<_, i64>(0), 0, "no value changed: nothing to derive again");
    work::day_done(&mut client, &lease.token, DAY).await.unwrap();
    work::finish(&mut client, &lease.token).await.unwrap();

    // a full recompute of the day sending the same bodies: core finds them to be the very revisions the
    // scoped recompute published (every slot's digest equal), so it answers them as published already
    work::schedule(&mut client, Kind::DayBlock, PROFILE, &b, DAY, DAY, 30).await.unwrap();
    let block = work::claim(&mut client, Kind::DayBlock, &b, "w2", HOUR).await.unwrap().unwrap();
    let full = send(&mut client, "rp-base3", parts(BASE), &block.token).await.unwrap();
    assert_eq!((full.already_published, full.revision_id), (true, base2));
    let full_local = send(&mut client, "rp-local3", day_local_parts(&b, DAY, base2), &block.token).await.unwrap();
    assert_eq!((full_local.already_published, full_local.revision_id), (true, local2));
    work::day_done(&mut client, &block.token, DAY).await.unwrap();
    assert_eq!((state(&client, base2).await, state(&client, local2).await, state(&client, hist1).await), ("PUBLISHED".into(), "PUBLISHED".into(), "PUBLISHED".into()));
    scratch.drop().await;
}

/// Engine D-462 finishes the C-073 hotfix: a download that reports its progress is judged by it. While
/// its progress advances it is no stall; once it stops advancing, NO_PROGRESS alerts within the usual
/// 20 minutes, not the implicit 240-minute bound a download that reports none keeps.
// Origin (real failure): engine D-462 finishing the C-073 hotfix: live 2026-11-24, blocks alerted 'no progress' in their bulk download
#[tokio::test]
#[ignore = "requires a disposable PostgreSQL server (VYREON_CORE_TEST_PG)"]
async fn a_download_reporting_its_progress_is_judged_by_it() {
    use core_db::watch::{self, Settings};
    let (scratch, mut client, b, _) = ready("rp_progress").await;
    work::schedule(&mut client, Kind::DayBlock, PROFILE, &b, DAY, DAY, 30).await.unwrap();
    let block = work::claim(&mut client, Kind::DayBlock, &b, "day-1", 48.0 * HOUR).await.unwrap().unwrap();
    let settings = Settings {
        profile: PROFILE.into(), deadlines_from: None, volume_bytes: None, deadline_hour: watch::DEADLINE_HOUR, daily: None, archive: None,
        refcheck_from: None, backup_days: None, spend: None, recompute: None, refcheck_rerun_hours: None, phase: None,
    };
    let step = "download 2025-12-10: fill 2025-12-10: options";
    // reported now with its progress; the watch looks 10 and 30 minutes on (the report stands still)
    work::report_step_with(&mut client, &block.token, step, None, None, Some("bulk files 3 of 31")).await.unwrap();
    for (minutes, alerts) in [(10.0, 0), (30.0, 1)] {
        let t: String = client.query_one("SELECT (now() + make_interval(secs => $1::float8 * 60))::text", &[&minutes]).await.unwrap().get(0);
        watch::check(&mut client, &settings, &t).await.unwrap();
        assert_eq!(no_progress(&client).await, alerts, "at {minutes} min");
    }
    // advancing again: resolved at the next look
    work::report_step_with(&mut client, &block.token, step, None, None, Some("bulk files 4 of 31")).await.unwrap();
    let t: String = client.query_one("SELECT (now() + interval '5 minutes')::text", &[]).await.unwrap().get(0);
    watch::check(&mut client, &settings, &t).await.unwrap();
    assert_eq!(no_progress(&client).await, 0);
    scratch.drop().await;
}

async fn no_progress(c: &Client) -> i64 {
    c.query_one("SELECT count(*) FROM core.problem WHERE resolved_at IS NULL AND kind = 'NO_PROGRESS'", &[]).await.unwrap().get(0)
}

// ------------------------------------------------------------ the release-2 audit (C-074's table)
