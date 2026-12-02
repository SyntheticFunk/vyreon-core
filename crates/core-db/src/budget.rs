//! The shared Intrinio request budget (migration 0006, ARCHITECTURE 6). Workers draw short
//! leases of requests and report what they used, by category.
//!
//! The rule: at any moment, the leases that could still put a request inside the last rolling
//! minute sum to no more than the ceiling. A lease counts from its grant until 60 seconds after
//! its end (its validity, or its release if earlier, each with the requests' way to the provider,
//! `TRANSIT_SECONDS`): at its full size while open, at what was used once released.
//!
//! C-076: this is a sliding-window reservation (the sliding-log limiter, kept per lease), and it
//! bounds every rolling 60 s window, not a calendar minute: of the leases whose requests fall in a
//! window [a, a + 60 s], take the last granted, at t <= a + 60 s; every other one was granted before
//! it and ended at or after a >= t - 60 s, so the grant at t counted it, and the grant was made only
//! with the sum within the ceiling. The calendar minutes of `core.request_usage` are a ledger booked at
//! release, not the rule.
use serde_json::Value;
use tokio_postgres::Client;

fn db(e: tokio_postgres::Error) -> String {
    e.as_db_error().map_or_else(|| e.to_string(), |d| d.message().to_owned())
}

/// The budget's settings.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Budget {
    /// Requests a minute core allows the account (below Intrinio's 2,000).
    pub per_minute: i32,
    /// How long a lease may be used.
    pub lease_seconds: f64,
    /// The largest lease.
    pub max_lease: i32,
    /// C-095: requests a minute kept free for the daily session's work (priority 1) while it is drawing:
    /// the backfill's draws see the ceiling less this.
    pub daily_reserve: i32,
    /// C-099: the most requests granted in any rolling second, over all workers; 0 for no such bound.
    pub per_second: i32,
    /// C-140: replay files granted in any trailing hour, over all workers (`VYREON_CORE_REPLAY_FILES_PER_HOUR`).
    pub replay_files_per_hour: i32,
}

impl Default for Budget {
    fn default() -> Budget {
        Budget { per_minute: 1800, lease_seconds: 30.0, max_lease: 600, daily_reserve: 0, per_second: 0, replay_files_per_hour: 12 }
    }
}

/// C-095: how long after the provider's last refusal (HTTP 429) the ceiling is back at its full size.
pub const BACKOFF_SECONDS: f64 = 300.0;
/// C-095: the daily session's work counts as drawing while one of its workers drew within this long.
pub const DAILY_DRAWING_SECONDS: f64 = 120.0;

/// C-095: the ceiling a draw is held to now. After a refusal by the provider the ceiling is halved and comes
/// back linearly over `BACKOFF_SECONDS` (multiplicative decrease on the congestion signal, additive increase
/// after it: RFC 5681's shape, section 3.1, for a request rate). `refused_ago`: seconds since the last 429, if
/// within `BACKOFF_SECONDS`. `reserve`: the daily session's reserve, taken off for a backfill worker while the
/// daily session's work is drawing.
pub fn ceiling(per_minute: i32, refused_ago: Option<f64>, reserve: i32) -> i32 {
    let backed_off = match refused_ago {
        Some(ago) if ago < BACKOFF_SECONDS => (f64::from(per_minute) * (0.5 + 0.5 * ago.max(0.0) / BACKOFF_SECONDS)).floor() as i32,
        _ => per_minute,
    };
    (backed_off - reserve.max(0)).max(0)
}

/// What decides the ceiling for `worker` now: seconds since the provider's last 429 (within `BACKOFF_SECONDS`),
/// whether `worker` holds a job of the daily session (priority 1), and whether such a worker drew, or asked to
/// (C-098 4: `core.budget_daily_ask`; before, only a grant counted, so after an idle gap the nightly's first draw
/// met the backfill at the full ceiling), within `DAILY_DRAWING_SECONDS`. C-098 3: it starts from the few live
/// leases of the daily session and reads `core.budget_lease` through its `valid_until` index (the table is
/// never pruned; unbounded, the scan was 15 ms at 98,051 rows inside the lock, 0.06 ms bounded).
const CEILING: &str = "SELECT (SELECT EXTRACT(EPOCH FROM clock_timestamp() - max(at))::float8 FROM core.provider_refusal
                               WHERE status = 429 AND at > clock_timestamp() - make_interval(secs => $2)),
                              EXISTS (SELECT FROM core.lease l JOIN core.job j USING (job_id)
                                      WHERE l.worker = $1 AND l.ended_at IS NULL AND j.priority = 1),
                              EXISTS (SELECT FROM core.lease l JOIN core.job j USING (job_id)
                                      WHERE l.ended_at IS NULL AND j.priority = 1
                                        AND (EXISTS (SELECT FROM core.budget_lease b
                                                     WHERE b.worker = l.worker AND b.valid_until > now() - interval '10 minutes'
                                                       AND b.granted_at > clock_timestamp() - make_interval(secs => $3))
                                             OR EXISTS (SELECT FROM core.budget_daily_ask a
                                                        WHERE a.worker = l.worker AND a.asked_at > clock_timestamp() - make_interval(secs => $3))))";

/// Seconds core counts a lease beyond the validity it tells the worker: the worker starts its
/// `valid_seconds` when the answer reaches it, after core has recorded the grant, so core's end of
/// the lease must not come before the worker's. A plain allowance for the answer's way back (on
/// the cluster's own network, well under a second), not a measured one; an answer later than this
/// could still let requests fall outside core's count.
pub const TRANSIT_SECONDS: f64 = 5.0;

#[derive(Debug, Clone, PartialEq)]
pub enum Grant {
    Granted { budget_lease_id: i64, requests: i32, valid_seconds: f64 },
    /// Nothing is free now; ask again after this many seconds.
    Wait { seconds: f64 },
}

/// The sum the open and recently ended leases hold against the ceiling.
/// C-076: a released lease ends `TRANSIT_SECONDS` after its release reached core (a request its worker
/// was permitted just before still travels to the provider); an open one at its validity, which holds
/// that allowance already.
/// C-098 3: read through the `valid_until` index (0006), not the whole never-pruned table (14 ms at 98,051 rows
/// inside the lock, 0.06 ms so): a lease whose validity ended over ten minutes ago made its last request over
/// ten minutes ago, whenever its release reached core (the latest release on record came 2.5 s BEFORE its
/// lease's validity ended), so it holds nothing against the last rolling minute.
const COMMITTED: &str = "SELECT COALESCE(sum(COALESCE(used, granted)), 0)::int,
                                EXTRACT(EPOCH FROM min(COALESCE(released_at + interval '5 seconds', valid_until)) + interval '60 seconds' - now())::float8
                         FROM core.budget_lease
                         WHERE valid_until > now() - interval '10 minutes'
                           AND COALESCE(released_at + interval '5 seconds', valid_until) > now() - interval '60 seconds'";

/// C-099: what was granted in the last rolling second, and how long until the oldest of those grants is a second
/// old (read through the `valid_until` index: a lease granted within a second is valid for half a minute yet).
const SECOND: &str = "SELECT COALESCE(sum(granted), 0)::int,
                             EXTRACT(EPOCH FROM min(granted_at) + interval '1 second' - clock_timestamp())::float8
                      FROM core.budget_lease
                      WHERE valid_until > now() - interval '10 minutes' AND granted_at > clock_timestamp() - interval '1 second'";

/// Draws up to `requests` for `worker`. A smaller lease than asked is granted when that is all
/// that is free.
pub async fn draw(client: &mut Client, budget: Budget, worker: &str, requests: i32) -> Result<Grant, String> {
    if requests < 1 {
        return Err("a budget lease is for at least one request".into());
    }
    let tx = client.transaction().await.map_err(db)?;
    tx.execute("SELECT pg_advisory_xact_lock(hashtextextended('core.budget_lease', 0))", &[]).await.map_err(db)?;
    let row = tx.query_one(COMMITTED, &[]).await.map_err(db)?;
    let (committed, frees_in): (i32, Option<f64>) = (row.get(0), row.get(1));
    let c = tx.query_one(CEILING, &[&worker, &BACKOFF_SECONDS, &DAILY_DRAWING_SECONDS]).await.map_err(db)?;
    let (refused_ago, daily, daily_drawing): (Option<f64>, bool, bool) = (c.get(0), c.get(1), c.get(2));
    if daily {
        // C-098 4: the daily session's worker asked: the reserve is on from now, granted or not
        tx.execute(
            "INSERT INTO core.budget_daily_ask (worker, asked_at) VALUES ($1, clock_timestamp())
             ON CONFLICT (worker) DO UPDATE SET asked_at = EXCLUDED.asked_at",
            &[&worker],
        )
        .await
        .map_err(db)?;
    }
    let reserve = if !daily && daily_drawing { budget.daily_reserve } else { 0 };
    let free = ceiling(budget.per_minute, refused_ago, reserve) - committed;
    if free < 1 {
        // C-073: the wait is recorded, by minute: the scaler starts no pod that calls the provider
        // while one came within `PRESSURE_MINUTES` (`core.scaler_count`)
        tx.execute(
            "INSERT INTO core.budget_wait (minute, waits, last_at) VALUES (date_trunc('minute', clock_timestamp()), 1, clock_timestamp())
             ON CONFLICT (minute) DO UPDATE SET waits = core.budget_wait.waits + 1, last_at = EXCLUDED.last_at",
            &[],
        )
        .await
        .map_err(db)?;
        tx.commit().await.map_err(db)?;
        return Ok(Grant::Wait { seconds: frees_in.unwrap_or(1.0).max(0.1) });
    }
    let mut granted = requests.min(free).min(budget.max_lease);
    if budget.per_second > 0 {
        // C-099 (2026-11-27: Intrinio refused 228 requests with 753 to 1,599 counted in the minute, while single
        // leases of 67 were used within half a second): the grants of any rolling second sum to no more than
        // `per_second`, so no worker is handed a burst the provider's shorter window refuses. A lease's requests
        // are sent after its grant, so bounding the grants bounds the sends a little late, never early.
        let s = tx.query_one(SECOND, &[]).await.map_err(db)?;
        let (in_second, frees_in): (i32, Option<f64>) = (s.get(0), s.get(1));
        let room = budget.per_second - in_second;
        if room < 1 {
            tx.commit().await.map_err(db)?;
            return Ok(Grant::Wait { seconds: frees_in.unwrap_or(0.1).clamp(0.05, 1.0) });
        }
        granted = granted.min(room);
    }
    // the clock, not the transaction's start (which is before the lock was had), plus the answer's
    // way to the worker
    let id: i64 = tx
        .query_one(
            "INSERT INTO core.budget_lease (worker, granted, granted_at, valid_until)
             VALUES ($1, $2, clock_timestamp(), clock_timestamp() + make_interval(secs => $3)) RETURNING budget_lease_id",
            &[&worker, &granted, &(budget.lease_seconds + TRANSIT_SECONDS)],
        )
        .await
        .map_err(db)?
        .get(0);
    tx.commit().await.map_err(db)?;
    Ok(Grant::Granted { budget_lease_id: id, requests: granted, valid_seconds: budget.lease_seconds })
}

/// Releases a lease with what was used, by category (`{"daily": 12, "options": 300}`). The usage
/// is added to the worker's minute. A lease is released once, by its worker. More than was granted
/// is counted as reported, and the release then answers with an error saying so.
pub async fn release(client: &mut Client, budget_lease_id: i64, worker: &str, used: &Value) -> Result<i32, String> {
    let categories = used.as_object().ok_or("usage is a JSON object of category: requests")?;
    let mut total: i64 = 0;
    for (category, n) in categories {
        total += n.as_i64().filter(|n| *n >= 0).ok_or_else(|| format!("usage of {category} is not a count"))?;
    }
    let tx = client.transaction().await.map_err(db)?;
    let granted: i32 = tx
        .query_opt("SELECT granted FROM core.budget_lease WHERE budget_lease_id = $1 AND worker = $2 AND released_at IS NULL FOR UPDATE", &[&budget_lease_id, &worker])
        .await
        .map_err(db)?
        .ok_or_else(|| format!("{worker} has no open budget lease {budget_lease_id}"))?
        .get(0);
    // more than granted is recorded as it was reported, and counted in full: the ceiling's margin
    // is for this, and the next grants see it (migration 0015; the column held at most the grant)
    let counted = total.min(i64::from(i32::MAX)) as i32;
    tx.execute("UPDATE core.budget_lease SET used = $2, released_at = now() WHERE budget_lease_id = $1", &[&budget_lease_id, &counted]).await.map_err(db)?;
    tx.execute(
        "INSERT INTO core.request_usage (minute, worker, category, requests)
         SELECT date_trunc('minute', now()), $1, key, value::bigint FROM jsonb_each_text($2::text::jsonb) WHERE value::bigint > 0
         ON CONFLICT (minute, worker, category) DO UPDATE SET requests = core.request_usage.requests + EXCLUDED.requests",
        &[&worker, &used.to_string()],
    )
    .await
    .map_err(db)?;
    tx.commit().await.map_err(db)?;
    if total > i64::from(granted) {
        return Err(format!("{worker} reports {total} requests on a lease of {granted}"));
    }
    Ok(counted)
}

/// C-095: records a refusal by the provider that `worker` met (`report`: the worker's words, see the worker API),
/// with what core holds against the ceiling now. The endpoint is kept without its query.
pub async fn refusal(client: &Client, worker: &str, report: &Value) -> Result<(), String> {
    let status = report["status"].as_i64().filter(|s| (100..=599).contains(s)).ok_or("a refusal states the provider's HTTP status")? as i32;
    let cut = |v: &Value, n: usize| v.as_str().map(|s| refusal_text(s, n));
    // the path alone: the query, which may hold the key, is dropped before anything else reads the text
    let endpoint = report["endpoint"].as_str().map_or_else(String::new, |e| refusal_text(e.split('?').next().unwrap_or_default(), 300));
    let headers = match report["headers"].as_object() {
        Some(h) => Value::Object(h.iter().filter_map(|(k, v)| Some((refusal_text(k, 100), Value::String(refusal_text(v.as_str()?, 300))))).collect()),
        None => serde_json::json!({}),
    };
    let retry_after = report["retry_after_seconds"].as_i64().filter(|s| *s >= 0).map(|s| s.min(i64::from(i32::MAX)) as i32);
    // C-098 12: what core holds is read by the statement that stores the row, at the row's own instant
    client
        .execute(
            &format!(
                "INSERT INTO core.provider_refusal (worker, category, endpoint, status, retry_after_seconds, message, headers, committed)
                 VALUES ($1, $2, $3, $4, $5, $6, $7::text::jsonb, (SELECT c.n FROM ({COMMITTED}) c(n, frees)))"
            ),
            &[&worker, &cut(&report["category"], 60).unwrap_or_default(), &endpoint, &status, &retry_after, &cut(&report["message"], 300), &headers.to_string()],
        )
        .await
        .map_err(db)?;
    Ok(())
}

/// C-098 (audit 2026-11-26, core 1, 6, 7): a worker's words of a refusal as core stores and says them: one line
/// (a control character, NUL and a line end among them, is a space: a line end failed the alert's summary and
/// restarted core, a NUL failed the insert and lost the record), at most `max` characters, and nothing a
/// credential pattern matches (`evidence::unredacted`: the provider's answer is its own text, and could repeat
/// a key).
pub fn refusal_text(text: &str, max: usize) -> String {
    let line: String = text.chars().map(|c| if c.is_control() { ' ' } else { c }).take(max).collect();
    if crate::evidence::unredacted(&line).is_some() { "(not kept: it may hold a credential)".to_owned() } else { line.trim().to_owned() }
}

/// C-095: the provider's refusals of the last `hours` hours, by endpoint and status: how many, on how many
/// workers, the least and most core had committed when one came, and the provider's last words.
pub async fn refusals(client: &Client, hours: f64) -> Result<Vec<(String, i32, i64, i64, i32, i32, Option<String>)>, String> {
    let rows = client
        .query(
            "SELECT endpoint, status, count(*), count(DISTINCT worker), min(committed), max(committed),
                    (array_agg(message ORDER BY at DESC) FILTER (WHERE message IS NOT NULL))[1]
             FROM core.provider_refusal WHERE at > now() - make_interval(secs => $1::float8 * 3600)
             GROUP BY 1, 2 ORDER BY 3 DESC, 1",
            &[&hours],
        )
        .await
        .map_err(db)?;
    Ok(rows.iter().map(|r| (r.get(0), r.get(1), r.get(2), r.get(3), r.get(4), r.get(5), r.get(6))).collect())
}

/// C-073: how long after a draw had to wait the scaler counts no work that calls the provider
/// (`core.scaler_count`, migration 0055, which states the same five minutes in its SQL). A wait means
/// the workers already ask for more than the ceiling; another pod would only wait in the budget, at
/// node cost. Five minutes is ten of KEDA's 30-second polls: long enough that a pod started at the
/// end of one burst does not meet the next (a day's download bursts for minutes, 2026-11-22), short
/// enough that a quiet budget is used again within the time a node takes to come up.
pub const PRESSURE_MINUTES: f64 = 5.0;

/// C-092: after `PRESSURE_MINUTES`, the backfill's provider work of a kind starts at most one pod a minute until this
/// many minutes have passed since the last wait (`core.scaler_count`, migration 0066, which states the numbers).
pub const SLOW_START_MINUTES: f64 = 30.0;

/// C-073: when the budget last made a draw wait, if within `PRESSURE_MINUTES` of `now` (as text, UTC),
/// and how many draws waited in the whole minutes inside that time (release audit, Codex 10: a minute
/// that began before it also held earlier waits; its count is left out, so the number is never more
/// than the waits in the time, and the CLI says "at least").
pub async fn pressed(client: &impl tokio_postgres::GenericClient, now: &str) -> Result<Option<(String, i64)>, String> {
    let r = client
        .query_one(
            "SELECT to_char(max(last_at) AT TIME ZONE 'UTC', 'YYYY-MM-DD HH24:MI:SS'),
                    COALESCE(sum(waits) FILTER (WHERE minute >= $1::text::timestamptz - make_interval(secs => $2::float8 * 60)), 0)::bigint
             FROM core.budget_wait
             WHERE last_at > $1::text::timestamptz - make_interval(secs => $2::float8 * 60) AND last_at <= $1::text::timestamptz",
            &[&now, &PRESSURE_MINUTES],
        )
        .await
        .map_err(db)?;
    Ok(r.get::<_, Option<String>>(0).map(|at| (at, r.get(1))))
}

/// What is committed against the ceiling now.
pub async fn committed(client: &Client) -> Result<i32, String> {
    Ok(client.query_one(COMMITTED, &[]).await.map_err(db)?.get(0))
}

/// One minute of the request ledger (C-068, audit opsurface ops.md 12; round 2, 17). Booked by the
/// minute each lease was GRANTED: `released` what its worker reported using, `unreleased` the full
/// size of the leases never released (a worker that died, or whose release never reached core).
/// A lease's requests are made between its grant and its end, at most `lease_seconds` (30) plus its
/// answer's way (5) later, so the requests made in a minute come only from leases granted in that
/// minute or the one before: `bound` (this minute's and the previous minute's leases, used or, if
/// unreleased, their full size) is an upper bound on the requests made in the minute. The minutes of
/// `core.request_usage` (booked at release) are not: two releases either side of a minute's end
/// split one minute's requests across two.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LedgerMinute {
    pub minute: String,
    pub released: i64,
    pub unreleased: i64,
    pub bound: i64,
    pub workers: i64,
}

/// The `top` minutes of the last `hours` hours with the highest `bound`, highest first.
pub async fn ledger(client: &Client, hours: f64, top: i64) -> Result<Vec<LedgerMinute>, String> {
    let rows = client
        .query(
            "WITH m AS (SELECT date_trunc('minute', granted_at) AS minute,
                               COALESCE(sum(used) FILTER (WHERE released_at IS NOT NULL), 0)::bigint AS released,
                               COALESCE(sum(granted) FILTER (WHERE released_at IS NULL), 0)::bigint AS unreleased,
                               count(DISTINCT worker) AS workers
                        FROM core.budget_lease WHERE granted_at > now() - make_interval(secs => $1::float8 * 3600) - interval '1 minute'
                        GROUP BY 1),
                  b AS (SELECT m.*, m.released + m.unreleased
                                    + COALESCE((SELECT p.released + p.unreleased FROM m p WHERE p.minute = m.minute - interval '1 minute'), 0) AS bound
                        FROM m)
             SELECT to_char(minute AT TIME ZONE 'UTC', 'YYYY-MM-DD HH24:MI'), released, unreleased, bound, workers FROM b
             WHERE minute > now() - make_interval(secs => $1::float8 * 3600)
             ORDER BY bound DESC, minute LIMIT $2",
            &[&hours, &top],
        )
        .await
        .map_err(db)?;
    Ok(rows.iter().map(|r| LedgerMinute { minute: r.get(0), released: r.get(1), unreleased: r.get(2), bound: r.get(3), workers: r.get(4) }).collect())
}

/// The leases granted in the last `hours` hours that ended unreleased, and their requests (each
/// was held against the ceiling at its full size for its validity and a minute after, so the budget
/// never under-counted it; only the ledger misses what it used).
pub async fn unreleased(client: &Client, hours: f64) -> Result<(i64, i64), String> {
    let r = client
        .query_one(
            "SELECT count(*), COALESCE(sum(granted), 0)::bigint FROM core.budget_lease
             WHERE released_at IS NULL AND valid_until < now() AND granted_at > now() - make_interval(secs => $1::float8 * 3600)",
            &[&hours],
        )
        .await
        .map_err(db)?;
    Ok((r.get(0), r.get(1)))
}

/// C-140: a priority-1 (daily session) ask this recent holds every other asker of a replay file back. The worker
/// asks again at least every `REPLAY_POLL_SECONDS` while it waits, so a live ask is never older than that.
pub const REPLAY_ASK_SECONDS: f64 = 180.0;
/// C-140: the longest wait core tells a replay asker, so its ask stays live (`REPLAY_ASK_SECONDS`).
pub const REPLAY_POLL_SECONDS: f64 = 60.0;

/// C-140 (owner, 2026-12-01, after Intrinio's bulk-download warning): what core answers a worker asking to open a
/// replay file.
#[derive(Debug, Clone, PartialEq)]
pub enum ReplayGrant {
    Granted { replay_grant_id: i64 },
    /// Not now: ask again after this many seconds.
    Wait { seconds: f64 },
}

/// C-140: grants `worker` (holding job `job_id`) one replay file, `object` (its tape and session), when fewer than
/// `budget.replay_files_per_hour` were granted in the trailing hour and no daily-session worker (priority 1) is
/// waiting for one while this one is not; else answers wait (the asker is recorded as waiting). Every grant is one
/// download: a file resumed after its link expired asks nothing (the worker's side), so it is never granted twice.
pub async fn replay_draw(client: &mut Client, budget: Budget, worker: &str, job_id: i64, object: &str) -> Result<ReplayGrant, String> {
    let object = refusal_text(object, 100);
    let tx = client.transaction().await.map_err(db)?;
    tx.execute("SELECT pg_advisory_xact_lock(hashtextextended('core.replay_grant', 0))", &[]).await.map_err(db)?;
    let priority: i16 = tx
        .query_opt("SELECT priority FROM core.job WHERE job_id = $1", &[&job_id])
        .await
        .map_err(db)?
        .ok_or_else(|| format!("no job {job_id}"))?
        .get(0);
    let r = tx
        .query_one(
            "SELECT count(*)::int, EXTRACT(EPOCH FROM min(granted_at) + interval '1 hour' - clock_timestamp())::float8,
                    EXISTS (SELECT FROM core.replay_ask WHERE worker <> $1 AND priority > $2
                            AND asked_at > clock_timestamp() - make_interval(secs => $3))
             FROM core.replay_grant WHERE granted_at > clock_timestamp() - interval '1 hour'",
            &[&worker, &priority, &REPLAY_ASK_SECONDS],
        )
        .await
        .map_err(db)?;
    let (in_hour, frees_in, ahead): (i32, Option<f64>, bool) = (r.get(0), r.get(1), r.get(2));
    if in_hour >= budget.replay_files_per_hour || ahead {
        tx.execute(
            "INSERT INTO core.replay_ask (worker, priority, asked_at) VALUES ($1, $2, clock_timestamp())
             ON CONFLICT (worker) DO UPDATE SET priority = EXCLUDED.priority, asked_at = EXCLUDED.asked_at",
            &[&worker, &priority],
        )
        .await
        .map_err(db)?;
        tx.commit().await.map_err(db)?;
        let seconds = if in_hour >= budget.replay_files_per_hour { frees_in.unwrap_or(REPLAY_POLL_SECONDS) } else { 10.0 };
        return Ok(ReplayGrant::Wait { seconds: seconds.clamp(1.0, REPLAY_POLL_SECONDS) });
    }
    let id: i64 = tx
        .query_one(
            "INSERT INTO core.replay_grant (worker, job_id, object, priority) VALUES ($1, $2, $3, $4) RETURNING replay_grant_id",
            &[&worker, &job_id, &object, &priority],
        )
        .await
        .map_err(db)?
        .get(0);
    tx.execute("DELETE FROM core.replay_ask WHERE worker = $1", &[&worker]).await.map_err(db)?;
    tx.commit().await.map_err(db)?;
    Ok(ReplayGrant::Granted { replay_grant_id: id })
}

/// C-140: the progress channel's daily line of `day` (a date in the owner's zone, `watch::ZONE`), from the grant
/// table: the replay files downloaded, the daily session's among them, and the most granted in one clock hour.
pub async fn replay_files_line(client: &impl tokio_postgres::GenericClient, budget: Budget, day: &str) -> Result<String, String> {
    let r = client
        .query_one(
            "WITH g AS (SELECT priority, date_trunc('hour', granted_at) AS hour FROM core.replay_grant
                        WHERE granted_at >= $1::text::date::timestamp AT TIME ZONE $2
                          AND granted_at < ($1::text::date + 1)::timestamp AT TIME ZONE $2)
             SELECT count(*)::int, (count(*) FILTER (WHERE priority = 1))::int,
                    COALESCE((SELECT max(n) FROM (SELECT count(*)::int AS n FROM g GROUP BY hour) h), 0)::int
             FROM g",
            &[&day, &crate::watch::ZONE],
        )
        .await
        .map_err(db)?;
    let (all, daily, hour): (i32, i32, i32) = (r.get(0), r.get(1), r.get(2));
    let files = |n: i32| if n == 1 { "1 file".to_owned() } else { format!("{n} files") };
    Ok(format!(
        "Bulk files downloaded {day} (replay, option EOD and snapshot): {} ({} for the daily session); the most in one hour {hour} of the {} a trailing hour allows",
        files(all),
        daily,
        budget.replay_files_per_hour
    ))
}

/// C-140: queues yesterday's replay-files line (in the owner's zone) on the progress channel, once (its key holds
/// the day). Returns whether it was queued now.
pub async fn queue_replay_files_line(client: &impl tokio_postgres::GenericClient, budget: Budget) -> Result<bool, String> {
    let day: String = client
        .query_one("SELECT to_char((now() AT TIME ZONE $1)::date - 1, 'YYYY-MM-DD')", &[&crate::watch::ZONE])
        .await
        .map_err(db)?
        .get(0);
    let key = format!("replay-files-{day}");
    if crate::notice::queued(client, &key).await? {
        return Ok(false);
    }
    let line = replay_files_line(client, budget, &day).await?;
    crate::notice::progress(client, &key, &line).await
}

#[cfg(test)]
mod tests {
    use super::*;

    /// C-095: the ceiling is halved at a refusal, back in full after `BACKOFF_SECONDS`, and less the daily
    /// session's reserve for a backfill worker; never below nothing.
    // Origin (real failure): C-095: the nightly of 2026-11-25 (job 30062) lost 28 assets' ACT01 capture to HTTP 429; the ceiling halves at a refusal
    #[test]
    fn the_ceiling_after_a_refusal_and_with_the_reserve() {
        assert_eq!(ceiling(1900, None, 0), 1900);
        assert_eq!(ceiling(1900, Some(0.0), 0), 950);
        assert_eq!(ceiling(1900, Some(150.0), 0), 1425);
        assert_eq!(ceiling(1900, Some(300.0), 0), 1900);
        assert_eq!(ceiling(1900, None, 600), 1300);
        assert_eq!(ceiling(1900, Some(0.0), 600), 350);
        assert_eq!(ceiling(500, Some(0.0), 600), 0);
    }
}
