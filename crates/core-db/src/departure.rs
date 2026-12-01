//! What departs from its own record is said, and a day queued again once (plan lines 5.9, 5.10, 5.13).
//!
//! - C-115 (5.9; engine D-577, owner 2.10b "publish a hollow day but state it"): each published base revision's
//!   final-slot shares (`report.final_slots`: the engine-fault share and the provider-input-missing share, never
//!   merged) are judged once against the record of the store's published base revisions before it. A share above
//!   every share of that record departs: SHARE_DEPARTED on the alerts channel, and the day is queued again once
//!   (a one-day block of the revision's build, when it runs and the backfill is not stopped).
//! - C-116 (5.10, C-075): a day the engine's input plan refused and core held is queued again by itself once, a
//!   provider's late delivery being the one cause a later attempt can find changed; refused again, it stays held.
//! - C-117 (5.13; engine D-574, plan line 4.2.4b): per tape day and asset, bins present of bins scheduled and the
//!   capture ratio (PCR-UACT-I01's observations, `core.tape_bins`); the digest says them for the newest session,
//!   TAPE_BINS_DEPARTED says the assets missing more bins that session than on any session of their own record, and
//!   TAPE_CAPTURE_LOW those whose capture ratio is below its Shewhart lower control limit on their own record.
//!
//! No fixed share decides anything here: each figure is judged against its own record. The record's length is an
//! operations setting (`RECORD_SESSIONS`, how far back "its own recent record" reaches), not science; so is the
//! refused day's wait (`REFUSAL_RETRY_HOURS`). Nothing here alters a measurement.
use crate::watch::{Found, one_line};
use tokio_postgres::{Client, GenericClient};

fn db(e: tokio_postgres::Error) -> String {
    e.as_db_error().map_or_else(|| e.to_string(), |d| d.message().to_owned())
}

/// An operations setting: the record a figure is judged against is the latest this many sessions before it (of the
/// store for a day's shares; of the asset for its bins). Twenty sessions is a trading month, as runview's usual day.
pub const RECORD_SESSIONS: i64 = 20;
/// An operations setting: a held refused day is queued again by itself this long after its refusal (a provider's late
/// delivery is the cause a later attempt can find changed; the next day's capture is the usual time it shows).
pub const REFUSAL_RETRY_HOURS: f64 = 24.0;
/// The control chart's limit in standard deviations (Shewhart's 3-sigma convention: Montgomery, Introduction to
/// Statistical Quality Control, cited from memory), and the factor that makes the MAD a consistent estimate of the
/// standard deviation under normality (1.4826 = 1 / Phi^-1(0.75)). Under normality a session falls below the limit by
/// chance about 0.13% of the time per asset.
pub const SPC_SIGMAS: f64 = 3.0;
pub const MAD_TO_SIGMA: f64 = 1.4826;
/// How many unjudged revisions one minute judges.
const JUDGE_BATCH: i64 = 50;

/// The tape day's per-asset figures the watch's count writes (`runview::count_uncounted`), from PCR-UACT-I01's
/// observation roles of the revisions `$1`, where the body keeps its roles (`measurement.value` or top level).
pub const TAPE_BINS_INSERT: &str = "
INSERT INTO core.tape_bins (revision_id, represented_date, object_id, bins_scheduled, trades_present, quotes_present, capture_ratio)
WITH r AS (SELECT m.revision_id, m.represented_date, m.object_id,
                  (SELECT jsonb_object_agg(e->>'role_id', e->'value')
                   FROM jsonb_array_elements(CASE WHEN jsonb_typeof(m.body->'measurement'->'value'->'roles') = 'array' THEN m.body->'measurement'->'value'->'roles'
                                                  WHEN jsonb_typeof(m.body->'roles') = 'array' THEN m.body->'roles' ELSE '[]'::jsonb END) e
                   WHERE e->>'state' = 'SUPPORTED'
                     AND e->>'role_id' IN ('tape.bins_scheduled', 'tape.trades.bins_present', 'tape.quotes.bins_present', 'day_volume.tape_to_official_ratio')) AS v
           FROM vyreon.measurement m WHERE m.revision_id = ANY($1) AND m.measurement_id = 'PCR-UACT-I01')
SELECT revision_id, represented_date, object_id, (v->>'tape.bins_scheduled')::int, (v->>'tape.trades.bins_present')::int,
       (v->>'tape.quotes.bins_present')::int, (v->>'day_volume.tape_to_official_ratio')::float8
FROM r WHERE v ? 'tape.bins_scheduled' AND v ? 'tape.trades.bins_present' AND v ? 'tape.quotes.bins_present'
ON CONFLICT DO NOTHING";

/// One asset's bins on the newest tape session, against its own record.
#[derive(Debug, Clone, PartialEq)]
pub struct Bins {
    pub object_id: String,
    pub scheduled: i64,
    /// Bins with both trade and quote messages (the fewer of the two counts).
    pub present: i64,
    pub capture_ratio: Option<f64>,
    /// The record: its sessions, the most bins missing on any of them, and its capture ratios.
    pub record_sessions: i64,
    pub record_missing_max: Option<i64>,
    pub record_ratios: Vec<f64>,
}

impl Bins {
    /// More bins missing than on any session of its record (a record of one session or more).
    pub fn departs(&self) -> bool {
        self.record_missing_max.is_some_and(|m| self.scheduled - self.present > m)
    }
    /// The lower control limit of its capture ratio (statistical process control, the Shewhart chart's 3-sigma limit on
    /// a robust centre and scale: median - 3 x 1.4826 x MAD of its record's ratios); None when the record holds no ratio
    /// or its MAD is zero (a record of one session, or all equal: the bins rule covers a hard drop).
    pub fn ratio_limit(&self) -> Option<f64> {
        let m = median(self.record_ratios.clone())?;
        let mad = median(self.record_ratios.iter().map(|x| (x - m).abs()).collect())?;
        (mad > 0.0).then(|| m - SPC_SIGMAS * MAD_TO_SIGMA * mad)
    }
    /// The newest session's capture ratio below its lower control limit.
    pub fn ratio_low(&self) -> bool {
        matches!((self.capture_ratio, self.ratio_limit()), (Some(r), Some(l)) if r < l)
    }
}

/// The newest tape session of `profile`'s published revisions and each asset's bins on it, with its record (the
/// asset's latest `RECORD_SESSIONS` sessions before it). Reads core's own table only.
pub async fn bins(c: &impl GenericClient, profile: &str) -> Result<Option<(String, Vec<Bins>)>, String> {
    let rows = c
        .query(
            "WITH cur AS (SELECT b.* FROM core.tape_bins b JOIN vyreon.day_revision d USING (revision_id) WHERE d.state = 'PUBLISHED' AND d.profile_id = $1),
                  last AS (SELECT max(represented_date) AS day FROM cur)
             SELECT l.day::text, t.object_id, t.bins_scheduled::bigint, LEAST(t.trades_present, t.quotes_present)::bigint, t.capture_ratio,
                    r.n, r.missing_max, r.ratios
             FROM last l JOIN cur t ON t.represented_date = l.day
             LEFT JOIN LATERAL (SELECT count(*) AS n, max(x.bins_scheduled - LEAST(x.trades_present, x.quotes_present))::bigint AS missing_max,
                                       COALESCE(array_agg(x.capture_ratio) FILTER (WHERE x.capture_ratio IS NOT NULL), '{}') AS ratios
                                FROM (SELECT * FROM cur c WHERE c.object_id = t.object_id AND c.represented_date < l.day
                                      ORDER BY c.represented_date DESC LIMIT $2) x) r ON true
             ORDER BY t.object_id",
            &[&profile, &RECORD_SESSIONS],
        )
        .await
        .map_err(db)?;
    let Some(day) = rows.first().map(|r| r.get::<_, String>(0)) else { return Ok(None) };
    Ok(Some((
        day,
        rows.iter()
            .map(|r| Bins {
                object_id: r.get(1),
                scheduled: r.get(2),
                present: r.get(3),
                capture_ratio: r.get(4),
                record_sessions: r.get(5),
                record_missing_max: r.get(6),
                record_ratios: r.get(7),
            })
            .collect(),
    )))
}

fn median(mut v: Vec<f64>) -> Option<f64> {
    v.sort_by(|a, b| a.total_cmp(b));
    match v.len() {
        0 => None,
        n if n % 2 == 1 => Some(v[n / 2]),
        n => Some((v[n / 2 - 1] + v[n / 2]) / 2.0),
    }
}

/// The digest's line: "Tape bins, Sep 18, 2024: every scheduled bin on 0 of 64 assets; fewest 8 of 26 (64 assets);
/// capture ratio median 0.330, lowest EMB 0.236; 63 assets missing more bins than on any session of their own record".
pub fn bins_line(day: &str, bins: &[Bins]) -> Option<String> {
    if bins.is_empty() {
        return None;
    }
    let full = bins.iter().filter(|b| b.present >= b.scheduled).count();
    let mut line = format!("Tape bins, {}: every scheduled bin on {full} of {} assets", crate::progress::span(day, day), bins.len());
    if let Some(min) = bins.iter().filter(|b| b.present < b.scheduled).min_by_key(|b| b.present) {
        let n = bins.iter().filter(|b| b.present == min.present && b.scheduled == min.scheduled).count();
        line.push_str(&format!("; fewest {} of {} ({n} {})", min.present, min.scheduled, if n == 1 { "asset" } else { "assets" }));
    }
    let ratios: Vec<f64> = bins.iter().filter_map(|b| b.capture_ratio).collect();
    if let Some(m) = median(ratios) {
        line.push_str(&format!("; capture ratio median {m:.3}"));
        if let Some(low) = bins.iter().filter(|b| b.capture_ratio.is_some()).min_by(|a, b| a.capture_ratio.unwrap().total_cmp(&b.capture_ratio.unwrap())) {
            line.push_str(&format!(", lowest {} {:.3}", low.object_id, low.capture_ratio.unwrap()));
        }
    }
    let departing = bins.iter().filter(|b| b.departs()).count();
    if departing > 0 {
        line.push_str(&format!("; {departing} {} missing more bins than on any session of their own record", if departing == 1 { "asset" } else { "assets" }));
    }
    let low = bins.iter().filter(|b| b.ratio_low()).count();
    if low > 0 {
        line.push_str(&format!("; {low} {} with a capture ratio below its control limit", if low == 1 { "asset" } else { "assets" }));
    }
    Some(line)
}

/// The digest's tape line under a savepoint of its own: a failure is logged and says nothing.
pub async fn bins_block(c: &mut impl GenericClient, profile: &str) -> Option<String> {
    let read = match c.transaction().await {
        Ok(tx) => {
            let r = bins(&tx, profile).await;
            let _ = tx.rollback().await;
            r
        }
        Err(e) => Err(db(e)),
    };
    match read {
        Ok(Some((day, b))) => bins_line(&day, &b),
        Ok(None) => None,
        Err(e) => {
            eprintln!("vyreon-core: the digest's tape-bin line was not read (the digest goes on without it): {e}");
            None
        }
    }
}

/// The watch's check (C-117): TAPE_BINS_DEPARTED for the newest tape session when an asset misses more bins than on
/// any session of its own record. Only the newest session is judged, so a backfill of history alerts nothing.
pub async fn bins_found(c: &impl GenericClient, profile: &str) -> Result<Vec<Found>, String> {
    let Some((day, bins)) = bins(c, profile).await? else { return Ok(Vec::new()) };
    let mut found = Vec::new();
    let departing: Vec<&Bins> = bins.iter().filter(|b| b.departs()).collect();
    if !departing.is_empty() {
        let named: Vec<String> = departing
            .iter()
            .take(4)
            .map(|b| {
                let ratio = b.capture_ratio.map_or_else(String::new, |r| format!(", capture ratio {r:.3}"));
                format!("{} {} of {} bins present (its record: at most {} missing over {} sessions{ratio})", b.object_id, b.present, b.scheduled, b.record_missing_max.unwrap_or(0), b.record_sessions)
            })
            .collect();
        let more = if departing.len() > 4 { format!(" and {} more", departing.len() - 4) } else { String::new() };
        found.push(Found {
            kind: "TAPE_BINS_DEPARTED",
            key: format!("day {day}"),
            summary: format!(
                "Tape bins missing beyond their own record on {}: {} of {} assets ({}{more})",
                crate::progress::span(&day, &day),
                departing.len(),
                bins.len(),
                named.join("; ")
            ),
            command: format!("vyreon-core faults {profile} {day} {day}"),
            detail: None,
        });
    }
    // C-117 amended (the coordinator, 2026-11-30): the capture ratio below its Shewhart lower control limit
    let low: Vec<&Bins> = bins.iter().filter(|b| b.ratio_low()).collect();
    if !low.is_empty() {
        let named: Vec<String> = low
            .iter()
            .take(4)
            .map(|b| format!("{} {:.3} (its limit {:.3} over {} sessions)", b.object_id, b.capture_ratio.unwrap_or(0.0), b.ratio_limit().unwrap_or(0.0), b.record_ratios.len()))
            .collect();
        let more = if low.len() > 4 { format!(" and {} more", low.len() - 4) } else { String::new() };
        found.push(Found {
            kind: "TAPE_CAPTURE_LOW",
            key: format!("day {day}"),
            summary: format!(
                "Tape capture ratio below its control limit on {}: {} of {} assets ({}{more})",
                crate::progress::span(&day, &day),
                low.len(),
                bins.len(),
                named.join("; ")
            ),
            command: format!("vyreon-core faults {profile} {day} {day}"),
            detail: None,
        });
    }
    Ok(found)
}

/// C-115: judges the unjudged published base revisions of `profile` that carry `report.final_slots`, the oldest first,
/// and queues a departing day again once. Returns how many were judged. A part of the watch's tick (it may schedule).
///
/// C-123 (release audit 2026-11-30, core R4, core.agy 4.1, 4.2, 4.4): a revision is judged only once no unfinished
/// (QUEUED or LEASED) day block or republish spans its day: the backfill's multi-day block that published it is still
/// LEASED while it computes its later days, and a retry would then be refused, so the day was judged once with no retry.
/// A retry is not tried over a FAILED day block or a republish of the day either (`work::schedule` refuses both: the
/// refusal stopped the tick's part every minute), and a refusal that still comes is said, not raised. The retry is read
/// back whatever its state (a worker may claim it at once) and keeps the departing job's priority (a nightly day's retry
/// is the nightly's: daily workers take it, and its reference check stays expected).
pub async fn judge_shares(client: &mut Client, profile: &str, stopped: bool) -> Result<u64, String> {
    let rows = client
        .query(
            "SELECT d.revision_id, d.represented_date::text, d.engine_build,
                    (d.report->'final_slots'->>'engine_fault_share')::float8, (d.report->'final_slots'->>'provider_input_missing_share')::float8
             FROM vyreon.day_revision d
             WHERE d.profile_id = $1 AND d.state = 'PUBLISHED' AND d.base_revision IS NULL
               AND d.report->'final_slots'->>'schema' = 'VYREON-FINAL-SLOTS@1'
               AND NOT EXISTS (SELECT FROM core.share_judged j WHERE j.revision_id = d.revision_id)
               AND NOT EXISTS (SELECT FROM core.job b WHERE b.kind IN ('DAY_BLOCK', 'REPUBLISH') AND b.profile_id = $1 AND b.state IN ('QUEUED', 'LEASED')
                                 AND d.represented_date BETWEEN b.first_session AND b.last_session)
             ORDER BY d.represented_date, d.revision_id LIMIT $2",
            &[&profile, &JUDGE_BATCH],
        )
        .await
        .map_err(db)?;
    let mut judged = 0;
    for r in &rows {
        let (revision, day, build, fault, missing): (i64, String, String, Option<f64>, Option<f64>) = (r.get(0), r.get(1), r.get(2), r.get(3), r.get(4));
        let (fault, missing) = (fault.unwrap_or(0.0), missing.unwrap_or(0.0));
        let rec = client
            .query_one(
                "SELECT count(*)::int, max(f), max(m) FROM (
                    SELECT (d.report->'final_slots'->>'engine_fault_share')::float8 AS f, (d.report->'final_slots'->>'provider_input_missing_share')::float8 AS m
                    FROM vyreon.day_revision d
                    WHERE d.profile_id = $1 AND d.state = 'PUBLISHED' AND d.base_revision IS NULL AND d.represented_date < $2::text::date
                      AND d.report->'final_slots'->>'schema' = 'VYREON-FINAL-SLOTS@1'
                    ORDER BY d.represented_date DESC LIMIT $3) x",
                &[&profile, &day, &RECORD_SESSIONS],
            )
            .await
            .map_err(db)?;
        let (n, fmax, mmax): (i32, Option<f64>, Option<f64>) = (rec.get(0), rec.get(1), rec.get(2));
        let departed = n > 0 && (fmax.is_some_and(|f| fault > f) || mmax.is_some_and(|m| missing > m));
        let mut retry: Option<i64> = None;
        if departed && !stopped {
            // once per day and profile; never over a block of the day still to run; only on a build that runs
            let free: bool = client
                .query_one(
                    "SELECT NOT EXISTS (SELECT FROM core.share_judged j WHERE j.profile_id = $1 AND j.represented_date = $2::text::date AND j.retry_job IS NOT NULL)
                        AND NOT EXISTS (SELECT FROM core.job j WHERE j.kind IN ('DAY_BLOCK', 'REPUBLISH') AND j.profile_id = $1
                                          AND j.state IN ('QUEUED', 'LEASED', 'FAILED')
                                          AND $2::text::date BETWEEN j.first_session AND j.last_session)
                        AND core.build_runs($3)",
                    &[&profile, &day, &build],
                )
                .await
                .map_err(db)?
                .get(0);
            if free {
                match crate::work::schedule(client, crate::work::Kind::DayBlock, profile, &build, &day, &day, 1).await {
                    Ok(_) => {
                        retry = client
                            .query_one(
                                "SELECT max(job_id) FROM core.job WHERE kind = 'DAY_BLOCK' AND profile_id = $1 AND engine_build = $2
                                   AND first_session = $3::text::date AND last_session = $3::text::date",
                                &[&profile, &build, &day],
                            )
                            .await
                            .map_err(db)?
                            .get(0);
                        client
                            .execute(
                                "UPDATE core.job SET priority = (SELECT COALESCE(max(j.priority), 0) FROM core.lease_revision lr JOIN core.lease l USING (lease_id)
                                                                 JOIN core.job j ON j.job_id = l.job_id WHERE lr.revision_id = $2)
                                 WHERE job_id = $1",
                                &[&retry, &revision],
                            )
                            .await
                            .map_err(db)?;
                    }
                    Err(e) => crate::notice::log(&*client, &format!("Day {day} departed from its record; its retry was refused: {e}.")).await?,
                }
            }
        }
        client
            .execute(
                "INSERT INTO core.share_judged (revision_id, represented_date, profile_id, engine_fault_share, missing_share, record_sessions,
                                                record_fault_max, record_missing_max, departed, retry_job)
                 VALUES ($1, $2::text::date, $3, $4, $5, $6, $7, $8, $9, $10) ON CONFLICT DO NOTHING",
                &[&revision, &day, &profile, &fault, &missing, &n, &fmax, &mmax, &departed, &retry],
            )
            .await
            .map_err(db)?;
        if let Some(job) = retry {
            crate::notice::log(&*client, &format!("Day {day} published with a share of its slots beyond its record (engine faults {}, missing inputs {}): queued again once as job {job}.", pct(fault), pct(missing))).await?;
        }
        judged += 1;
    }
    Ok(judged)
}

fn pct(x: f64) -> String {
    format!("{:.2}%", x * 100.0)
}

/// The watch's check (C-115): SHARE_DEPARTED for each day whose published base revision departed from its record.
pub async fn shares_found(c: &impl GenericClient, profile: &str) -> Result<Vec<Found>, String> {
    let rows = c
        .query(
            "SELECT j.represented_date::text, j.engine_fault_share, j.missing_share, j.record_sessions, j.record_fault_max, j.record_missing_max,
                    (SELECT max(x.retry_job) FROM core.share_judged x WHERE x.profile_id = j.profile_id AND x.represented_date = j.represented_date)
             FROM core.share_judged j JOIN vyreon.day_revision d USING (revision_id)
             WHERE j.profile_id = $1 AND j.departed AND d.state = 'PUBLISHED' ORDER BY 1",
            &[&profile],
        )
        .await
        .map_err(db)?;
    Ok(rows
        .iter()
        .map(|r| {
            let (day, f, m, n, fmax, mmax, job): (String, f64, f64, i32, Option<f64>, Option<f64>, Option<i64>) =
                (r.get(0), r.get(1), r.get(2), r.get(3), r.get(4), r.get(5), r.get(6));
            let mut parts = Vec::new();
            if fmax.is_some_and(|x| f > x) {
                parts.push(format!("engine faults {} of its slots (at most {} over the {n} sessions before)", pct(f), pct(fmax.unwrap_or(0.0))));
            }
            if mmax.is_some_and(|x| m > x) {
                parts.push(format!("missing provider inputs {} (at most {} over the {n} sessions before)", pct(m), pct(mmax.unwrap_or(0.0))));
            }
            let retry = match job {
                Some(j) => format!("; queued again once (job {j})"),
                None => "; not queued again (already once, a block of the day pending, its build not running, or the backfill stopped)".to_owned(),
            };
            Found {
                kind: "SHARE_DEPARTED",
                key: format!("day {day}"),
                summary: one_line(&format!("Day {} published hollow beyond its record: {}{retry}", crate::progress::span(&day, &day), parts.join("; ")), 400),
                command: format!("vyreon-core scorecard {profile} {day} {day}"),
                detail: None,
            }
        })
        .collect())
}

/// C-116: queues again, once per day and profile, each held refused day whose day block stands FAILED
/// `REFUSAL_RETRY_HOURS` after its last refusal (as `queue retry-failed` does for that block: attempts afresh). A
/// part of the watch's tick. Returns the days queued.
pub async fn retry_refused(client: &mut Client, profile: &str, now: &str, stopped: bool) -> Result<Vec<String>, String> {
    if stopped {
        return Ok(Vec::new());
    }
    let tx = client.transaction().await.map_err(db)?;
    let rows = tx
        .query(
            "WITH last AS (SELECT DISTINCT ON (r.session) r.session, r.job_id, r.refused_at FROM core.day_refusal r
                           WHERE r.profile_id = $1 AND r.held ORDER BY r.session, r.refused_at DESC)
             UPDATE core.job j SET state = 'QUEUED', attempts = 0, finished_at = NULL, retried_at = clock_timestamp()
             FROM last l
             WHERE j.job_id = l.job_id AND j.state = 'FAILED' AND j.kind = 'DAY_BLOCK' AND j.next_session IS NOT NULL
               AND l.refused_at <= $2::text::timestamptz - make_interval(secs => $3::float8 * 3600)
               AND NOT EXISTS (SELECT FROM core.refusal_retry x WHERE x.profile_id = $1 AND x.session = l.session)
               AND core.build_runs(j.engine_build)
             RETURNING l.session::text, j.job_id",
            &[&profile, &now, &REFUSAL_RETRY_HOURS],
        )
        .await
        .map_err(db)?;
    let mut days = Vec::new();
    for r in &rows {
        let (day, job): (String, i64) = (r.get(0), r.get(1));
        tx.execute("INSERT INTO core.refusal_retry (profile_id, session, job_id) VALUES ($1, $2::text::date, $3)", &[&profile, &day, &job]).await.map_err(db)?;
        crate::notice::log(&tx, &format!("Day {day}, held after the engine's input plan refused it, is queued again once by itself (job {job}); refused again, it stays held.")).await?;
        days.push(day);
    }
    tx.commit().await.map_err(db)?;
    Ok(days)
}
