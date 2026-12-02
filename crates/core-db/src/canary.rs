//! C-111 (plan line 5.7; AGENTS.md "Running the build": "every merge into the engine's release line computes one real
//! day on one node before it can ship, and is compared with the last good build (engine faults, reference result,
//! memory peak, time)"): the canary as one command. `run` queues a named set of days as one-day blocks on a build;
//! `report` prints, for the same days, the build against the last good build: the census's scorecard (plan line 6.0,
//! `coverage`) of each, by day and by sensor, the engine-fault readings, the reference check's result, the memory peak,
//! the download and compute time, and the day's node-hours priced at the worker's list price (plan line 5.6).
//!
//! Each build's day is its latest revision of each layer, PUBLISHED or SUPERSEDED (`coverage::Revisions::OfBuild`): a
//! canary's days supersede the last good build's, whose revisions are then read as they stood. The report reads one
//! statement per build (`STATEMENT`), whose answer is one JSON document, so it can be computed from documents read any
//! other way (`--sql` prints the statements; `--from` reads their answers). Reading writes nothing.
use crate::coverage::{self, Projection, Scorecard};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use tokio_postgres::{Client, GenericClient};

fn db(e: tokio_postgres::Error) -> String {
    e.as_db_error().map_or_else(|| e.to_string(), |d| d.message().to_owned())
}

/// One day's run of a build, from its stored revisions: the base revision's run report and its reference check.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct Facts {
    pub day: String,
    pub base_revision: Option<i64>,
    /// The sum of the report's stages and of its download by category (seconds).
    pub compute_seconds: Option<f64>,
    pub download_seconds: Option<f64>,
    /// The worker container's peak so far and the largest child's peak (MiB), from the report's `memory`.
    pub container_peak_mib: Option<i64>,
    pub child_peak_mib: Option<i64>,
    /// C-123 (release audit 2026-11-30, core's triage, missed by the auditor): the node time of the day's other runs,
    /// from their leases (granted to ended, every attempt): the build's ordered pass of the day (None until a pass of it
    /// is DONE and none is unfinished), and the standalone reference checks of its base revision (C-119: four to seven
    /// node-hours a day; None while one is queued or running; 0 when none was queued: a check inside the day block is
    /// in its stages).
    #[serde(default)]
    pub ordered_seconds: Option<f64>,
    #[serde(default)]
    pub refcheck_seconds: Option<f64>,
    /// The reference check of that base revision and of the day-local revision on it (C-123, release audit 2026-11-30,
    /// core R1: bound to the pair as `refcheck::completed_for_pair` is, so a republished day-local revision is not shown
    /// the old pair's result), the latest: its outcome, comparisons, failures and the failures its rulings do not explain.
    pub refcheck_outcome: Option<String>,
    pub refcheck_checked: Option<i64>,
    pub refcheck_failed: Option<i64>,
    pub refcheck_unexplained: Option<i64>,
}

/// What one build's report is computed from.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct Read {
    pub build: String,
    pub projection: Projection,
    pub facts: Vec<Facts>,
}

/// The one statement a build's part of the report is read with: `coverage::PROJECTION`'s parameters ($7 the build, $8
/// its days) and the days' facts. Its answer is one JSON document, a `Read` less its build.
pub fn statement() -> String {
    format!(
        "SELECT json_build_object(
            'projection', ({projection})::json,
            'facts', COALESCE((SELECT json_agg(json_build_object(
                         'day', b.represented_date::text, 'base_revision', b.revision_id,
                         'compute_seconds', (SELECT sum((s->>'seconds')::float8) FROM jsonb_array_elements(CASE WHEN jsonb_typeof(b.report->'stages') = 'array' THEN b.report->'stages' ELSE '[]'::jsonb END) s
                                             WHERE jsonb_typeof(s->'seconds') = 'number'),
                         'download_seconds', (SELECT sum(e.value::text::float8) FROM jsonb_each(CASE WHEN jsonb_typeof(b.report->'fill_seconds') = 'object' THEN b.report->'fill_seconds' ELSE '{{}}'::jsonb END) e
                                              WHERE jsonb_typeof(e.value) = 'number'),
                         'container_peak_mib', (b.report->'memory'->>'container_peak_mib_so_far')::bigint,
                         'child_peak_mib', (b.report->'memory'->>'largest_child_peak_resident_mib')::bigint,
                         'ordered_seconds', (SELECT sum(EXTRACT(EPOCH FROM le.ended_at - le.granted_at))::float8 FROM core.job j JOIN core.lease le USING (job_id)
                                             WHERE j.kind = 'ORDERED_PASS' AND j.profile_id = $1 AND j.engine_build = b.engine_build
                                               AND j.first_session = b.represented_date AND le.ended_at IS NOT NULL
                                             HAVING bool_or(j.state = 'DONE') AND NOT bool_or(j.state IN ('QUEUED', 'LEASED'))),
                         'refcheck_seconds', CASE WHEN NOT EXISTS (SELECT FROM core.job j WHERE j.kind = 'REFCHECK' AND j.scope->>'base_revision' = b.revision_id::text
                                                                     AND j.state IN ('QUEUED', 'LEASED'))
                                                  THEN COALESCE((SELECT sum(EXTRACT(EPOCH FROM le.ended_at - le.granted_at))::float8 FROM core.job j JOIN core.lease le USING (job_id)
                                                                 WHERE j.kind = 'REFCHECK' AND j.scope->>'base_revision' = b.revision_id::text AND le.ended_at IS NOT NULL), 0) END,
                         'refcheck_outcome', r.outcome, 'refcheck_checked', r.checked, 'refcheck_failed', r.failed, 'refcheck_unexplained', r.failed_unexplained)
                         ORDER BY b.represented_date)
                       FROM vyreon.day_revision b
                       LEFT JOIN LATERAL (SELECT max(l.revision_id) AS revision_id FROM vyreon.day_revision l
                                          WHERE l.base_revision = b.revision_id AND l.day_local AND l.state IN ('PUBLISHED', 'SUPERSEDED')) dl ON true
                       LEFT JOIN LATERAL (SELECT x.outcome, x.checked, x.failed, x.failed_unexplained FROM core.refcheck_report x
                                          WHERE x.base_revision = b.revision_id AND x.day_local_revision IS NOT DISTINCT FROM dl.revision_id
                                          ORDER BY x.refcheck_report_id DESC LIMIT 1) r ON true
                       WHERE b.profile_id = $1 AND b.engine_build = $7 AND b.represented_date::text = ANY($8::text[]) AND b.base_revision IS NULL
                         AND b.state IN ('PUBLISHED', 'SUPERSEDED')
                         AND b.revision_id = (SELECT max(y.revision_id) FROM vyreon.day_revision y
                                              WHERE y.engine_build = b.engine_build AND y.represented_date = b.represented_date AND y.profile_id = b.profile_id
                                                AND y.base_revision IS NULL AND y.state IN ('PUBLISHED', 'SUPERSEDED'))), '[]'::json))::text",
        projection = coverage::PROJECTION.trim().trim_end_matches("::text")
    )
}

/// `statement` as psql runs it, for `build` and `days` (`vyreon-core canary ... --sql`): a prepared statement and its
/// execution, the parameters written as literals (dates and identifiers checked before).
pub fn psql(profile: &str, build: &str, days: &[String]) -> Result<String, String> {
    let ok = |s: &str| s.chars().all(|c| c.is_ascii_alphanumeric() || "+-_.".contains(c));
    if !ok(profile) || !ok(build) || days.iter().any(|d| !core_contract::is_date(d)) {
        return Err("a profile, build or day that is not plain".into());
    }
    let list = days.iter().map(|d| format!("'{d}'")).collect::<Vec<_>>().join(",");
    Ok(format!(
        "PREPARE canary(text, text, text, text, text, text, text, text[]) AS {};\nEXECUTE canary('{profile}', NULL, NULL, NULL, NULL, NULL, '{build}', ARRAY[{list}]::text[]);\nDEALLOCATE canary;\n",
        statement()
    ))
}

/// Reads one build's part of the report (one statement, read-only).
pub async fn read(c: &impl GenericClient, profile: &str, build: &str, days: &[String]) -> Result<Read, String> {
    let none: Option<&str> = None;
    // as `coverage::project`: no JIT compilation of the statement (C-110)
    c.batch_execute("SET LOCAL jit = off").await.map_err(db)?;
    let text: String = c.query_one(&statement(), &[&profile, &none, &none, &none, &none, &none, &build, &days.to_vec()]).await.map_err(db)?.get(0);
    parse(build, &text)
}

/// A build's part of the report from the statement's answer.
pub fn parse(build: &str, text: &str) -> Result<Read, String> {
    #[derive(Deserialize)]
    struct Answer {
        projection: Projection,
        facts: Vec<Facts>,
    }
    let a: Answer = serde_json::from_str(text.trim()).map_err(|e| format!("the canary's answer for {build} is not what it should be: {e}"))?;
    Ok(Read { build: build.to_owned(), projection: a.projection, facts: a.facts })
}

/// Both builds' reads in one snapshot (read-only).
pub async fn read_both(client: &Client, profile: &str, build: &str, good: &str, days: &[String]) -> Result<(Read, Read), String> {
    client.batch_execute("BEGIN ISOLATION LEVEL REPEATABLE READ READ ONLY").await.map_err(db)?;
    let r = async { Ok::<_, String>((read(client, profile, build, days).await?, read(client, profile, good, days).await?)) }.await;
    let ended = client.batch_execute("ROLLBACK").await.map_err(db);
    let r = r?;
    ended?;
    Ok(r)
}

/// A day's node time, every part measured (the day block's download and compute from its run report, the ordered pass's
/// and the reference check's leases), else None (C-123: a missing part is never read as zero).
pub fn day_seconds(f: &Facts) -> Option<f64> {
    Some(f.download_seconds? + f.compute_seconds? + f.ordered_seconds? + f.refcheck_seconds?)
}

fn hours(s: Option<f64>) -> String {
    s.map_or_else(|| "-".to_owned(), |s| format!("{:.2}", s / 3600.0))
}

fn opt<T: std::fmt::Display>(v: &Option<T>) -> String {
    v.as_ref().map_or_else(|| "-".to_owned(), |v| v.to_string())
}

/// The report: a header (the gate, the share of complete readings, the engine-fault readings, the time and cost of each
/// build), the days of each build, then every sensor whose census differs between the two. `node_hour_usd`: the
/// worker's list price (None: not priced).
pub fn report(profile: &str, build: &Read, good: &Read, days: &[String], node_hour_usd: Option<f64>) -> Vec<String> {
    let (cb, cg) = (coverage::classify(&build.projection), coverage::classify(&good.projection));
    let faults = |c: &Scorecard| c.sensors.iter().map(|s| s.engine_fault).sum::<i64>();
    // C-123 (release audit 2026-11-30, core 9): a day's node time is priced only when every part of it is measured (the
    // day block's download and compute, the ordered pass, the reference check); a missing timing stays missing, never 0
    let measured = |r: &Read| -> (f64, usize) {
        r.facts.iter().filter_map(day_seconds).fold((0.0, 0), |(s, n), x| (s + x, n + 1))
    };
    let price = |s: f64| node_hour_usd.map_or_else(|| "not priced (VYREON_CORE_NODE_HOUR_USD unset)".to_owned(), |p| format!("${:.2}", s / 3600.0 * p));
    let side = |r: &Read, c: &Scorecard| {
        let (n, k) = c.totals();
        let (secs, whole) = measured(r);
        let cost = if whole == 0 {
            "no day with every part of its node time measured".to_owned()
        } else {
            let lacking = r.facts.len() - whole;
            format!(
                "{:.1} node-hours over the {whole} days measured whole (day block, ordered pass, reference check){}, {}",
                secs / 3600.0,
                if lacking > 0 { format!("; {lacking} days with a part unmeasured, not priced") } else { String::new() },
                price(secs)
            )
        };
        let uncounted = match r.projection.uncounted {
            0 => String::new(),
            u => format!("; {u} published revisions not counted yet (left out)"),
        };
        format!(
            "{}: {} of {} sensors (by layer) at the {}% gate on every object{}; {}% of {} readings complete; {} engine-fault readings{uncounted}; {} days read, {cost}",
            r.build,
            c.at_gate(),
            c.judged(),
            coverage::GATE_PCT,
            c.not_judged(),
            coverage::pct(k, n),
            crate::progress::thousands(n),
            faults(c),
            r.facts.len()
        )
    };
    let mut out = vec![
        format!("Canary of {} against the last good build {} on {} named days ({profile}; the census of plan 6.0, the gate of plan 6.4):", build.build, good.build, days.len()),
        format!("  build: {}", side(build, &cb)),
        format!("  last good: {}", side(good, &cg)),
        "# by day".to_owned(),
        "day\tbuild\tlayers\treadings\tcomplete\tcomplete_pct\tabsent\tundefined_on_the_day\tengine_fault\twithheld_without_a_ground\tnot_applicable\tbefore_data_begins\tconditional\tprivate_roles\trefcheck\tcontainer_peak_mib\tchild_peak_mib\tdownload_h\tcompute_h\tordered_pass_h\trefcheck_h\tcost".to_owned(),
    ];
    for day in days {
        for r in [build, good] {
            let d = coverage::by_day(&r.projection).into_iter().find(|d| &d.day == day);
            let f = r.facts.iter().find(|f| &f.day == day);
            // C-123 (release audit 2026-11-30, core 6): a revision published but not counted yet is said, never read as
            // a day the build did not compute or as a layer it lacks
            let pending: Vec<&str> = r.projection.uncounted_layers.iter().filter(|(d, _)| d == day).map(|(_, l)| l.as_str()).collect();
            let pending_said = if pending.is_empty() { String::new() } else { format!(" ({} published, not counted yet)", pending.join(",")) };
            let Some(d) = d else {
                if f.is_some() || !pending.is_empty() {
                    out.push(format!("{day}\t{}\tpublished, not counted yet{pending_said}", r.build));
                } else {
                    out.push(format!("{day}\t{}\tnot computed by this build", r.build));
                }
                continue;
            };
            let refcheck = f.and_then(|f| {
                f.refcheck_outcome.as_ref().map(|o| match o.as_str() {
                    "COMPLETED" => format!("COMPLETED {} checked, {} failed, {} unexplained", opt(&f.refcheck_checked), opt(&f.refcheck_failed), opt(&f.refcheck_unexplained)),
                    other => other.to_owned(),
                })
            });
            let secs = f.and_then(day_seconds);
            out.push(format!(
                "{day}\t{}\t{}{pending_said}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                r.build,
                d.layers.join(","),
                d.readings,
                d.complete,
                coverage::pct(d.complete, d.readings),
                d.absent,
                d.undefined,
                d.engine_fault,
                d.ungrounded,
                d.not_applicable,
                d.before,
                d.conditional,
                d.private_roles,
                refcheck.unwrap_or_else(|| "not run".to_owned()),
                f.map_or_else(|| "-".to_owned(), |f| opt(&f.container_peak_mib)),
                f.map_or_else(|| "-".to_owned(), |f| opt(&f.child_peak_mib)),
                hours(f.and_then(|f| f.download_seconds)),
                hours(f.and_then(|f| f.compute_seconds)),
                hours(f.and_then(|f| f.ordered_seconds)),
                hours(f.and_then(|f| f.refcheck_seconds)),
                secs.map_or_else(|| "-".to_owned(), price)
            ));
        }
    }
    out.push("# by sensor: every sensor (by layer) whose census differs between the two builds".to_owned());
    out.push("measurement\tlayer\tgood_readings\tgood_complete_pct\tbuild_readings\tbuild_complete_pct\tgood_engine_fault\tbuild_engine_fault\tgood_under_95\tbuild_under_95\tbuild_commonest_reason".to_owned());
    let key = |s: &coverage::Sensor| (s.measurement_id.clone(), s.layer.clone());
    let gm: BTreeMap<(String, String), &coverage::Sensor> = cg.sensors.iter().map(|s| (key(s), s)).collect();
    let bm: BTreeMap<(String, String), &coverage::Sensor> = cb.sensors.iter().map(|s| (key(s), s)).collect();
    let mut keys: Vec<&(String, String)> = gm.keys().chain(bm.keys()).collect();
    keys.sort();
    keys.dedup();
    for k in keys {
        let (g, b) = (gm.get(k), bm.get(k));
        let same = match (g, b) {
            (Some(g), Some(b)) => g.readings == b.readings && g.complete == b.complete && g.engine_fault == b.engine_fault && g.under_gate == b.under_gate,
            _ => false,
        };
        if same {
            continue;
        }
        let f = |s: Option<&&coverage::Sensor>, v: &dyn Fn(&coverage::Sensor) -> String| s.map_or_else(|| "-".to_owned(), |s| v(s));
        out.push(format!(
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            k.0,
            k.1,
            f(g, &|s| s.readings.to_string()),
            f(g, &|s| coverage::pct(s.complete, s.readings)),
            f(b, &|s| s.readings.to_string()),
            f(b, &|s| coverage::pct(s.complete, s.readings)),
            f(g, &|s| s.engine_fault.to_string()),
            f(b, &|s| s.engine_fault.to_string()),
            f(g, &|s| s.under_gate.to_string()),
            f(b, &|s| s.under_gate.to_string()),
            f(b, &|s| s.reason.clone().unwrap_or_else(|| "-".to_owned()))
        ));
    }
    out
}

/// C-141 (fix list C5; AGENTS.md "Running the build": the canary "is compared with the last good build (engine faults,
/// reference result, memory peak, time)"; owner 2026-12-01: "1 small single day block just to make sure everything is
/// working"): the canary's verdict on `build` against `good` over `days`. `Pending`: a day is not yet published by the
/// build, not yet counted, or its reference check has not completed. `Refused`: a day's reference check found failures
/// its rulings do not explain, or a sensor has more engine-fault readings than the last good build on the same days
/// (each named). `Passed` otherwise. Memory and time are reported (`report`), not judged.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Verdict {
    Pending(Vec<String>),
    Refused(Vec<String>),
    Passed,
}

pub fn verdict(build: &Read, good: &Read, days: &[String]) -> Verdict {
    let (mut pending, mut refused) = (Vec::new(), Vec::new());
    let by_day = coverage::by_day(&build.projection);
    for day in days {
        let layers = by_day.iter().find(|d| &d.day == day).map(|d| d.layers.clone()).unwrap_or_default();
        if !["base", "day-local"].iter().all(|l| layers.iter().any(|x| x == l)) {
            pending.push(format!("{day}: not published by {} (layers {})", build.build, if layers.is_empty() { "none".into() } else { layers.join(",") }));
        }
        if build.projection.uncounted_layers.iter().any(|(d, _)| d == day) {
            pending.push(format!("{day}: published, not counted yet"));
        }
        match build.facts.iter().find(|f| &f.day == day).and_then(|f| f.refcheck_outcome.as_deref().map(|o| (o, f))) {
            Some(("COMPLETED", f)) if f.refcheck_unexplained.unwrap_or(0) > 0 => {
                refused.push(format!("{day}: the reference check found {} failures its rulings do not explain", opt(&f.refcheck_unexplained)))
            }
            Some(("COMPLETED", _)) => {}
            Some((other, _)) => pending.push(format!("{day}: the reference check is {other}")),
            None => pending.push(format!("{day}: no reference check yet")),
        }
    }
    let (cb, cg) = (coverage::classify(&build.projection), coverage::classify(&good.projection));
    let good_faults: BTreeMap<(&str, &str), i64> = cg.sensors.iter().map(|s| ((s.measurement_id.as_str(), s.layer.as_str()), s.engine_fault)).collect();
    for s in &cb.sensors {
        let was = good_faults.get(&(s.measurement_id.as_str(), s.layer.as_str())).copied().unwrap_or(0);
        if s.engine_fault > was {
            refused.push(format!("{} ({}): {} engine-fault readings, the last good build {was}", s.measurement_id, s.layer, s.engine_fault));
        }
    }
    if !refused.is_empty() {
        Verdict::Refused(refused)
    } else if !pending.is_empty() {
        Verdict::Pending(pending)
    } else {
        Verdict::Passed
    }
}

/// C-141: records a passed canary of `build` (against `good`, on `days`), which `core.build_proven` reads: until one is
/// recorded the build's backfill runs one day block at a time (C-086), however many of its days publish.
pub async fn record(client: &impl GenericClient, build: &str, good: &str, days: &[String], report: &[String]) -> Result<(), String> {
    client
        .execute(
            "INSERT INTO core.build_canary (engine_build, good_build, days, report) VALUES ($1, $2, $3, $4)",
            &[&build, &good, &days, &report.join("\n")],
        )
        .await
        .map_err(db)?;
    crate::notice::log(client, &format!("Engine build {build}: its canary passed on {} against {good}; its backfill may ramp.", days.join(", "))).await
}

/// C-111: queues each of `days` as a one-day day block of `build` (`work::schedule`, as `vyreon-core schedule` does),
/// in date order. The scaler starts what the request budget allows (scaling goes only through core). Returns how many
/// jobs were queued.
pub async fn run(client: &mut Client, profile: &str, build: &str, days: &[String]) -> Result<u64, String> {
    let mut sorted = days.to_vec();
    sorted.sort();
    sorted.dedup();
    let mut jobs = 0;
    for day in &sorted {
        jobs += crate::work::schedule(client, crate::work::Kind::DayBlock, profile, build, day, day, 1).await?.jobs;
    }
    // C-119 (plan 6.6): a reference check on every canary day, as the standalone job once each day publishes
    crate::refcheck::sample_canary(&*client, profile, &sorted).await?;
    Ok(jobs)
}
