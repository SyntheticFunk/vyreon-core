//! C-103 (owner, 2026-11-28): coverage counted by complete readings, and a sensor that goes dark across assets.
//!
//! A reading is one measurement of one object on one session. It is complete when the published base revision
//! states no withholding in it at any grain: `core.withheld_tally` (C-097, the watch's count of every published
//! revision) has no entry for it. Coverage is counted per sensor for every object, never as an average: the floor
//! is `FLOOR_PCT` of the sessions a sensor published for an object, `PREFERRED_PCT` preferred. An object a sensor
//! does not apply to is left out (`NOT_APPLICABLE_REASONS`).
//!
//! Everything here reads the counts and the rows' keys of `vyreon.measurement`; no body is read. A revision
//! not counted yet is left out and said, never read as complete. Nothing here schedules, leases or publishes.
use tokio_postgres::{Client, GenericClient};

fn db(e: tokio_postgres::Error) -> String {
    e.as_db_error().map_or_else(|| e.to_string(), |d| d.message().to_owned())
}

/// The stated reasons that mean "this does not apply here", not "this is missing". A piece (a role, a
/// coordinate, a cell, an array) stating one does not make its reading incomplete; a reading withheld whole for
/// one is left out of the count. One list, to grow as the engine names more.
pub const NOT_APPLICABLE_REASONS: [&str; 1] = ["NOT_APPLICABLE"];
/// C-107 (plan line 6.0 (f), fixed before the canary): a concept the filer did not report (the engine's
/// NOT_REPORTED_BY_FILER, which the company owners state with the state NOT_APPLICABLE) is ABSENT, not NOT
/// APPLICABLE: the input did not arrive. A piece stating it makes its reading incomplete, and it is never added to
/// `NOT_APPLICABLE_REASONS` (a unit test fails if it is). What is not applicable to a filer is decided by a dated
/// outside fact (its filing regime, `FILING_REGIMES`), never by the engine's own reading of the day's data (6.0 (d)).
pub const FILER_ABSENCE_REASONS: [&str; 1] = ["NOT_REPORTED_BY_FILER"];
/// The census class of a piece stating one of `FILER_ABSENCE_REASONS` (6.0's word).
pub const FILER_ABSENCE_CLASS: &str = "ABSENT";
/// C-108 (engine D-574, plan lines 4.5.2 and 4.2.7 (b), settlement T7; plan 6.0 (d)): a day on which no qualifying
/// cohort exists for an asset that has options (the engine's NO_QUALIFYING_COHORT: T-5's chain admits fewer than two
/// eligible expiries) is UNDEFINED ON THE DAY: the measurement applies (the asset has options), there was nothing to
/// compute that day, and the reading counts against coverage in its own class. It is never added to
/// `NOT_APPLICABLE_REASONS` (a unit test fails if it is): NOT APPLICABLE needs a dated outside fact (a listing table
/// stating fewer than two expiries listed at all), which core does not hold today (`core.option_listing` holds first
/// listing sessions only), never the engine's reading of the day's own chain.
pub const UNDEFINED_ON_THE_DAY_REASONS: [&str; 1] = ["NO_QUALIFYING_COHORT"];
/// The census class of a piece stating one of `UNDEFINED_ON_THE_DAY_REASONS` (6.0's words).
pub const UNDEFINED_ON_THE_DAY_CLASS: &str = "UNDEFINED ON THE DAY";
/// C-107 (plan line 6.0 (f), (d); engine D-573, plan line 4.6.6): the filing regimes of the company filers, outside
/// facts read from each issuer's own filings (the latest periodic report's form, 17 CFR 240.13a-11(b) and
/// 240.13a-16): a 20-F filer reports annually and furnishes its results on Form 6-K, so its quarterly-only pieces
/// (`*.sequential_difference` of CDD-FND01) and the 8-K release anchor are NOT APPLICABLE and the 6-K anchor applies;
/// every other company filer of the profile reports on Forms 10-K, 10-Q and 8-K, the converse. Each row: the asset,
/// the form, and the first day of the span the row holds for, as the kept captures show it: the company capture of
/// 2024-07-09 (input capture 471, the first build's first day) shows BABA's latest periodic report a 20-F accepted
/// 2024-05-23 and TSM's one accepted 2024-04-18, and that of 2026-11-27 (921) their 20-Fs of 2026-05-20 and
/// 2026-04-16: one span over every first-build day. Days before 2024-07-09 are not established here; a change of
/// regime is a new row, dated by the filing that shows it.
pub const FILING_REGIMES: [(&str, &str, &str); 2] = [("BABA", "20-F", "2024-07-09"), ("TSM", "20-F", "2024-07-09")];
/// C-105 (engine D-571, plan line 4.8.3, S6): the sensors that serve no role to readers (the engine's sensor
/// table, `vyreon-sensors/src/lib.rs:248-249`: FIELD-SUB01 and FIELD-DIM01 are `Reader::Other`). They stay outside
/// the coverage count and are reported in a private column (`Scorecard::private`), as the census reports them.
pub const PRIVATE_SENSORS: [&str; 2] = ["FIELD-DIM01", "FIELD-SUB01"];
/// The owner's floor ("one day per week") and the preferred share of complete readings, per sensor and object.
pub const FLOOR_PCT: i64 = 80;
pub const PREFERRED_PCT: i64 = 90;
/// The objects named on a sensor's line, and the sensors named on the digest's line.
pub const WORST_OBJECTS: i64 = 3;
pub const WORST_SENSORS: usize = 3;

/// A sensor counts as dark only when it was complete on at least this many objects the session before: a sensor
/// that is routinely partial, or that lives on one object (a FIELD), is not judged by this check.
pub const DARK_MIN_OBJECTS: i64 = 16;
/// "Nearly every object": this share of the objects it was complete on the session before state the same reason.
/// Nine in ten leaves room for a few assets with a state of their own that day and still needs a common cause.
pub const DARK_SHARE_PCT: i64 = 90;

/// One sensor's line of the scorecard.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sensor {
    pub measurement_id: String,
    pub sessions: i64,
    pub objects: i64,
    pub readings: i64,
    pub complete: i64,
    /// Objects whose complete readings are under the floor, and under the preferred share.
    pub under_floor: i64,
    pub under_preferred: i64,
    /// Up to `WORST_OBJECTS` objects with a reading that is not complete, the lowest share first: (object,
    /// complete readings, readings).
    pub worst: Vec<(String, i64, i64)>,
    /// The reason stated on the most incomplete readings.
    pub reason: Option<String>,
}

/// The scorecard: the sessions read, the published base revisions left out because their withholdings are not
/// counted yet, and each sensor, the worst first.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Scorecard {
    pub sessions: i64,
    pub uncounted: i64,
    pub sensors: Vec<Sensor>,
    /// C-105: the `PRIVATE_SENSORS` read, outside the count (no floor, no digest line), by name.
    pub private: Vec<Sensor>,
}

impl Scorecard {
    /// The sensors with every object at `pct` or more.
    pub fn at_least(&self, pct: i64) -> usize {
        self.sensors.iter().filter(|s| if pct == FLOOR_PCT { s.under_floor == 0 } else { s.under_preferred == 0 }).count()
    }
}

/// A share in percent, cut (never rounded up) to one decimal: 79.96% reads "79.9", not "80.0".
pub fn pct(complete: i64, readings: i64) -> String {
    if readings <= 0 {
        return "-".to_owned();
    }
    let tenths = complete * 1000 / readings;
    format!("{}.{}", tenths / 10, tenths % 10)
}

/// A share in whole percent, cut the same way.
fn whole_pct(complete: i64, readings: i64) -> i64 {
    if readings <= 0 { 0 } else { complete * 100 / readings }
}

/// The scorecard of `profile`'s published base revisions: of the sessions `first..=last` (every session when
/// None), of the rows `build` computed (every row when None; a row a later build carried forward is the build's
/// that computed it, as in the census, C-098 13), published by `now` (None: whenever). One statement.
pub async fn read(c: &impl GenericClient, profile: &str, range: Option<(&str, &str)>, build: Option<&str>, now: Option<&str>) -> Result<Scorecard, String> {
    let not_applicable: Vec<&str> = NOT_APPLICABLE_REASONS.to_vec();
    let (first, last) = (range.map(|r| r.0), range.map(|r| r.1));
    // with no build asked, only the key's columns of `vyreon.measurement` are read (its primary key's index
    // holds them all); with one, each row's `carried_from_revision` as well
    let computed_by = match build {
        Some(_) => "COALESCE((SELECT o.engine_build FROM vyreon.day_revision o WHERE o.revision_id = m.carried_from_revision), k.engine_build) = $4",
        None => "$4::text IS NULL",
    };
    let rows = c
        .query(
            &format!("WITH kept AS (SELECT d.revision_id, d.represented_date, d.engine_build,
                                  EXISTS (SELECT FROM core.withheld_counted k WHERE k.revision_id = d.revision_id) AS counted
                           FROM vyreon.day_revision d
                           WHERE d.state = 'PUBLISHED' AND d.base_revision IS NULL AND d.profile_id = $1
                             AND ($2::text IS NULL OR d.represented_date >= $2::text::date)
                             AND ($3::text IS NULL OR d.represented_date <= $3::text::date)
                             AND ($6::text IS NULL OR d.published_at <= $6::text::timestamptz)),
                  t AS MATERIALIZED (SELECT w.revision_id, w.measurement_id, o AS object_id, w.grain, w.reason
                                     FROM kept k JOIN core.withheld_tally w USING (revision_id), unnest(w.objects) o WHERE k.counted),
                  bad AS (SELECT revision_id, measurement_id, object_id,
                                 bool_or(grain = 'slot' AND reason = ANY($5::text[])) AS not_applicable,
                                 bool_or(reason <> ALL($5::text[])) AS incomplete
                          FROM t GROUP BY 1, 2, 3),
                  r AS MATERIALIZED (
                        SELECT m.revision_id, m.measurement_id, m.object_id, k.represented_date, COALESCE(b.incomplete, false) AS incomplete
                        FROM kept k JOIN vyreon.measurement m ON m.revision_id = k.revision_id AND m.represented_date = k.represented_date
                             LEFT JOIN bad b ON b.revision_id = m.revision_id AND b.measurement_id = m.measurement_id AND b.object_id = m.object_id
                        WHERE k.counted AND NOT COALESCE(b.not_applicable, false)
                          AND {computed_by}),
                  per AS (SELECT measurement_id, object_id, count(*) AS readings, count(*) FILTER (WHERE NOT incomplete) AS complete FROM r GROUP BY 1, 2),
                  days AS (SELECT measurement_id, count(DISTINCT represented_date) AS sessions FROM r GROUP BY 1),
                  why AS (SELECT DISTINCT ON (measurement_id) measurement_id, reason
                          FROM (SELECT t.measurement_id, t.reason, count(DISTINCT (t.revision_id, t.object_id)) AS n
                                FROM t JOIN r USING (revision_id, measurement_id, object_id)
                                WHERE r.incomplete AND t.reason <> ALL($5::text[]) GROUP BY 1, 2) x
                          ORDER BY measurement_id, n DESC, reason),
                  low AS (SELECT measurement_id, object_id, complete, readings,
                                 row_number() OVER (PARTITION BY measurement_id ORDER BY complete::numeric / readings, object_id) AS place
                          FROM per WHERE complete < readings)
             SELECT p.measurement_id, d.sessions, count(*), sum(p.readings)::bigint, sum(p.complete)::bigint,
                    count(*) FILTER (WHERE p.complete * 100 < p.readings * $7::bigint),
                    count(*) FILTER (WHERE p.complete * 100 < p.readings * $8::bigint),
                    COALESCE((SELECT array_agg(l.object_id ORDER BY l.place) FROM low l WHERE l.measurement_id = p.measurement_id AND l.place <= $9::bigint), '{{}}'),
                    COALESCE((SELECT array_agg(l.complete ORDER BY l.place) FROM low l WHERE l.measurement_id = p.measurement_id AND l.place <= $9::bigint), '{{}}'),
                    COALESCE((SELECT array_agg(l.readings ORDER BY l.place) FROM low l WHERE l.measurement_id = p.measurement_id AND l.place <= $9::bigint), '{{}}'),
                    w.reason
             FROM per p JOIN days d USING (measurement_id) LEFT JOIN why w USING (measurement_id)
             GROUP BY p.measurement_id, d.sessions, w.reason
             UNION ALL
             SELECT NULL, (SELECT count(DISTINCT represented_date) FROM kept WHERE counted), (SELECT count(*) FROM kept WHERE NOT counted),
                    NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL"),
            &[&profile, &first, &last, &build, &not_applicable, &now, &FLOOR_PCT, &PREFERRED_PCT, &WORST_OBJECTS],
        )
        .await
        .map_err(db)?;
    let mut card = Scorecard::default();
    for r in &rows {
        let Some(measurement_id) = r.get::<_, Option<String>>(0) else {
            (card.sessions, card.uncounted) = (r.get(1), r.get(2));
            continue;
        };
        let (objects, complete, readings): (Vec<String>, Vec<i64>, Vec<i64>) = (r.get(7), r.get(8), r.get(9));
        card.sensors.push(Sensor {
            measurement_id,
            sessions: r.get(1),
            objects: r.get(2),
            readings: r.get(3),
            complete: r.get(4),
            under_floor: r.get(5),
            under_preferred: r.get(6),
            worst: objects.into_iter().zip(complete).zip(readings).map(|((o, c), n)| (o, c, n)).collect(),
            reason: r.get(10),
        });
    }
    // C-105: the private column, outside the count
    let (private, counted): (Vec<Sensor>, Vec<Sensor>) =
        std::mem::take(&mut card.sensors).into_iter().partition(|s| PRIVATE_SENSORS.contains(&s.measurement_id.as_str()));
    card.sensors = counted;
    card.private = private;
    card.private.sort_by(|a, b| a.measurement_id.cmp(&b.measurement_id));
    // the worst first: the largest share of its objects under the floor, then the lowest share of complete
    // readings (both compared exactly, as cross products), then by name
    card.sensors.sort_by(|a, b| {
        (b.under_floor * a.objects)
            .cmp(&(a.under_floor * b.objects))
            .then_with(|| (a.complete as i128 * b.readings as i128).cmp(&(b.complete as i128 * a.readings as i128)))
            .then_with(|| a.measurement_id.cmp(&b.measurement_id))
    });
    Ok(card)
}

/// `read` for the command, in one snapshot under the watch's limits for a counting statement.
pub async fn scorecard(client: &Client, profile: &str, range: Option<(&str, &str)>, build: Option<&str>) -> Result<Scorecard, String> {
    client.batch_execute("BEGIN ISOLATION LEVEL REPEATABLE READ READ ONLY").await.map_err(db)?;
    let read = read(client, profile, range, build, None).await;
    let ended = client.batch_execute("ROLLBACK").await.map_err(db);
    let read = read?;
    ended?;
    Ok(read)
}

/// The command's first line: what was read, what was left out, and the sensors at the floor and the preferred share.
pub fn header(card: &Scorecard, range: Option<(&str, &str)>, build: Option<&str>) -> String {
    let sessions = |n: i64| if n == 1 { "1 published session".to_owned() } else { format!("{} published sessions", crate::progress::thousands(n)) };
    let mut text = format!("{}: {} read", range.map_or_else(|| "every session".to_owned(), |(a, b)| format!("{a}..{b}")), sessions(card.sessions));
    if let Some(b) = build {
        text.push_str(&format!(" (build {b})"));
    }
    if card.uncounted > 0 {
        text.push_str(&format!(", {} left out (not counted yet)", if card.uncounted == 1 { "1 revision".to_owned() } else { format!("{} revisions", crate::progress::thousands(card.uncounted)) }));
    }
    text.push_str(&format!(
        "; {} of {} sensors at {FLOOR_PCT}% or more complete readings on every object, {} at {PREFERRED_PCT}% or more",
        card.at_least(FLOOR_PCT),
        card.sensors.len(),
        card.at_least(PREFERRED_PCT)
    ));
    if !card.private.is_empty() {
        let names: Vec<&str> = card.private.iter().map(|s| s.measurement_id.as_str()).collect();
        text.push_str(&format!("; outside the count (private column): {}", names.join(", ")));
    }
    text
}

/// C-105: the private column's heading, printed before its lines.
pub const PRIVATE_HEADING: &str = "# private column (served to no reader; outside the coverage count)";

/// The command's column names, tab-separated like its lines.
pub const COLUMNS: &str = "measurement\tsessions\tobjects\treadings\tcomplete\tcomplete_pct\tobjects_under_80\tobjects_under_90\tworst_objects\tcommonest_reason";

/// One sensor as the command prints it (tab-separated; "-" for nothing).
pub fn sensor_line(s: &Sensor) -> String {
    let worst: Vec<String> = s.worst.iter().map(|(o, c, n)| format!("{o} {}%", pct(*c, *n))).collect();
    format!(
        "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
        s.measurement_id,
        s.sessions,
        s.objects,
        s.readings,
        s.complete,
        pct(s.complete, s.readings),
        s.under_floor,
        s.under_preferred,
        if worst.is_empty() { "-".to_owned() } else { worst.join(", ") },
        s.reason.as_deref().unwrap_or("-")
    )
}

/// The digest's line: "Coverage, complete readings: 71 of 86 sensors at 80% or more on every asset; worst:
/// CDD-MACRO01 (0%, 64 of 64 assets under), ...". None when no counted session holds a reading.
pub fn digest_line(card: &Scorecard) -> Option<String> {
    if card.sensors.is_empty() {
        return None;
    }
    let mut line = format!("Coverage, complete readings: {} of {} sensors at {FLOOR_PCT}% or more on every asset", card.at_least(FLOOR_PCT), card.sensors.len());
    let worst: Vec<String> = card
        .sensors
        .iter()
        .filter(|s| s.under_floor > 0)
        .take(WORST_SENSORS)
        .map(|s| format!("{} ({}%, {} of {} assets under)", crate::runview::said(&s.measurement_id), whole_pct(s.complete, s.readings), s.under_floor, s.objects))
        .collect();
    if !worst.is_empty() {
        line.push_str(&format!("; worst: {}", worst.join(", ")));
    }
    if card.uncounted > 0 {
        line.push_str(&format!(" ({} not counted yet)", if card.uncounted == 1 { "1 published day".to_owned() } else { format!("{} published days", crate::progress::thousands(card.uncounted)) }));
    }
    Some(line)
}

/// The digest's coverage line at `now`, read in a savepoint of its own under the watch's limits for a counting
/// statement (`watch::TALLY_LIMITS`): a failure is logged and says nothing (the digest goes on).
pub async fn digest_block(c: &mut impl GenericClient, profile: &str, now: &str) -> Option<String> {
    let read = match c.transaction().await {
        Ok(tx) => {
            let r = match tx.batch_execute(crate::watch::TALLY_LIMITS).await {
                Ok(()) => read(&tx, profile, None, None, Some(now)).await,
                Err(e) => Err(db(e)),
            };
            let _ = tx.rollback().await;
            r
        }
        Err(e) => Err(db(e)),
    };
    match read {
        Ok(card) => digest_line(&card),
        Err(e) => {
            eprintln!("vyreon-core: the digest's coverage line was not read (the digest goes on without it): {e}");
            None
        }
    }
}

/// A sensor that went dark across assets and has not published again.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dark {
    pub measurement_id: String,
    /// The reason stated on the objects it was lost on, the session it went dark.
    pub reason: String,
    /// The session it went dark, and the last published session of the same unbroken run of sessions.
    pub since: String,
    pub latest: String,
    /// Published sessions from `since` to `latest`.
    pub sessions: i64,
    /// The objects it was complete on the session before, and how many of them stated the reason on `since`.
    pub was_complete: i64,
    pub lost: i64,
}

/// The sensors of `profile` dark at `now`, by measurement and the session it began.
///
/// Sessions are compared by the date they represent, never by when they were published (the backfill publishes
/// many eras at once): a session is compared with the trading session before it in the calendar, and only when
/// both have a published base revision whose withholdings are counted. A sensor went dark on session T when it
/// was complete on at least `DARK_MIN_OBJECTS` objects on the session before and at least `DARK_SHARE_PCT` of
/// those objects state one same reason on T. It stays dark while, on the last published session of the unbroken
/// run of published sessions from T, that share of those objects is still not complete; when the run's last
/// session is complete again on more than the rest, nothing is returned for it (the problem resolves). Of
/// several onsets of a sensor in one run, the latest is the one said.
///
/// What a block's first session lacks is never compared with a session not published yet, and a session at the
/// start of the store has none before it. Read from the counts and the rows' keys only; the pieces are told
/// apart by their reason (the counts do not name a role or a coordinate).
pub async fn dark(c: &impl GenericClient, profile: &str, now: &str) -> Result<Vec<Dark>, String> {
    let not_applicable: Vec<&str> = NOT_APPLICABLE_REASONS.to_vec();
    let rows = c
        .query(
            "WITH rev AS (SELECT d.revision_id, d.represented_date AS day,
                                 EXISTS (SELECT FROM core.withheld_counted k WHERE k.revision_id = d.revision_id) AS counted
                          FROM vyreon.day_revision d
                          WHERE d.state = 'PUBLISHED' AND d.base_revision IS NULL AND d.profile_id = $1 AND d.published_at <= $2::text::timestamptz),
                  pub AS (SELECT day FROM rev GROUP BY day HAVING bool_and(counted)),
                  cal AS (SELECT s.session AS day, p.day IS NOT NULL AS has,
                                 count(*) FILTER (WHERE p.day IS NULL) OVER (ORDER BY s.session) AS island
                          FROM core.session s LEFT JOIN pub p ON p.day = s.session
                          WHERE s.session BETWEEN (SELECT min(day) FROM pub) AND (SELECT max(day) FROM pub)),
                  run AS MATERIALIZED (SELECT day, lag(day) OVER (PARTITION BY island ORDER BY day) AS prev, max(day) OVER (PARTITION BY island) AS last
                                       FROM cal WHERE has),
                  -- a reason stated on enough objects of a session to matter, less what the session before stated
                  -- the same way on the same objects (the routine withholdings, which lose nothing)
                  fresh AS (SELECT u.day, u.prev, u.last, w.measurement_id, w.reason, cardinality(w.objects) AS n
                            FROM run u JOIN rev r ON r.day = u.day JOIN core.withheld_tally w ON w.revision_id = r.revision_id
                                 LEFT JOIN rev rp ON rp.day = u.prev
                                 LEFT JOIN core.withheld_tally wp ON wp.revision_id = rp.revision_id AND wp.measurement_id = w.measurement_id
                                                                 AND wp.grain = w.grain AND wp.reason = w.reason AND wp.objects @> w.objects
                            WHERE u.prev IS NOT NULL AND w.reason <> ALL($3::text[])
                            GROUP BY u.day, u.prev, u.last, w.revision_id, w.measurement_id, w.grain, w.reason, w.objects
                            HAVING bool_and(wp.revision_id IS NULL)),
                  cand AS (SELECT day, prev, last, measurement_id, reason FROM fresh
                           GROUP BY 1, 2, 3, 4, 5 HAVING sum(n) * 100 >= $4::bigint * $5::bigint),
                  -- the objects complete on the session before
                  base AS (SELECT c.*,
                                  (SELECT array_agg(DISTINCT m.object_id)
                                   FROM rev rp JOIN vyreon.measurement m ON m.revision_id = rp.revision_id AND m.represented_date = rp.day
                                   WHERE rp.day = c.prev AND m.measurement_id = c.measurement_id
                                     AND NOT EXISTS (SELECT FROM rev rq JOIN core.withheld_tally wq ON wq.revision_id = rq.revision_id
                                                     WHERE rq.day = c.prev AND wq.measurement_id = c.measurement_id
                                                       AND (wq.reason <> ALL($3::text[]) OR wq.grain = 'slot') AND m.object_id = ANY(wq.objects))) AS was
                           FROM cand c),
                  lost AS (SELECT b.*,
                                  (SELECT count(DISTINCT o) FROM rev r JOIN core.withheld_tally w ON w.revision_id = r.revision_id, unnest(w.objects) o
                                   WHERE r.day = b.day AND w.measurement_id = b.measurement_id AND w.reason = b.reason AND o = ANY(b.was)) AS lost
                           FROM base b WHERE cardinality(b.was) >= $4::bigint),
                  onset AS (SELECT DISTINCT ON (measurement_id, last) * FROM lost
                            WHERE lost * 100 >= cardinality(was) * $5::bigint
                            ORDER BY measurement_id, last, day DESC, lost DESC, reason),
                  still AS (SELECT o.*,
                                   (SELECT count(DISTINCT x) FROM rev r JOIN core.withheld_tally w ON w.revision_id = r.revision_id, unnest(w.objects) x
                                    WHERE r.day = o.last AND w.measurement_id = o.measurement_id AND w.reason <> ALL($3::text[]) AND x = ANY(o.was)) AS dark_now,
                                   (SELECT count(*) FROM run u WHERE u.day BETWEEN o.day AND o.last) AS sessions
                            FROM onset o)
             SELECT measurement_id, reason, day::text, last::text, sessions, cardinality(was)::bigint, lost
             FROM still WHERE dark_now * 100 >= cardinality(was) * $5::bigint ORDER BY 1, 3",
            &[&profile, &now, &not_applicable, &DARK_MIN_OBJECTS, &DARK_SHARE_PCT],
        )
        .await
        .map_err(db)?;
    Ok(rows
        .iter()
        .map(|r| Dark { measurement_id: r.get(0), reason: r.get(1), since: r.get(2), latest: r.get(3), sessions: r.get(4), was_complete: r.get(5), lost: r.get(6) })
        .collect())
}

/// The dark sensors as last read and kept (`core.sensor_dark`), for the watch's check: it holds the problems'
/// lock, under which no measurement is read (`watch::post_once`; audit round w, 4).
pub async fn dark_kept(c: &impl GenericClient, profile: &str) -> Result<Vec<Dark>, String> {
    let rows = c
        .query(
            "SELECT measurement_id, reason, since::text, latest::text, sessions, was_complete, lost FROM core.sensor_dark WHERE profile_id = $1 ORDER BY 1, 3",
            &[&profile],
        )
        .await
        .map_err(db)?;
    Ok(rows
        .iter()
        .map(|r| Dark { measurement_id: r.get(0), reason: r.get(1), since: r.get(2), latest: r.get(3), sessions: r.get(4), was_complete: r.get(5), lost: r.get(6) })
        .collect())
}

/// Reads the dark sensors at `now` (`dark`) and keeps them for the check, in one transaction of its own under the
/// watch's limits for a counting statement. The watch runs it each minute after its counting
/// (`watch::tick_within`), outside the problems' lock. The read is skipped while what it reads from stands as it
/// did at the last one (`core.sensor_dark_read`: the published base revisions, the revisions counted and the
/// calendar's sessions), so a minute in which nothing was published or counted costs one small statement.
pub async fn refresh_dark(c: &mut impl GenericClient, profile: &str, now: &str) -> Result<(), String> {
    let tx = c.transaction().await.map_err(db)?;
    tx.batch_execute(crate::watch::TALLY_LIMITS).await.map_err(db)?;
    let stands: String = tx
        .query_one(
            "SELECT concat_ws(' ', (SELECT count(*) FROM core.session),
                              (SELECT concat_ws(' ', count(*), max(d.revision_id), count(k.revision_id), max(k.counted_at))
                               FROM vyreon.day_revision d LEFT JOIN core.withheld_counted k USING (revision_id)
                               WHERE d.state = 'PUBLISHED' AND d.base_revision IS NULL AND d.profile_id = $1 AND d.published_at <= $2::text::timestamptz))",
            &[&profile, &now],
        )
        .await
        .map_err(db)?
        .get(0);
    let stood: Option<String> = tx.query_opt("SELECT stands FROM core.sensor_dark_read WHERE profile_id = $1", &[&profile]).await.map_err(db)?.map(|r| r.get(0));
    if stood.as_deref() != Some(stands.as_str()) {
        let read = dark(&tx, profile, now).await?;
        if read != dark_kept(&tx, profile).await? {
            tx.execute("DELETE FROM core.sensor_dark WHERE profile_id = $1", &[&profile]).await.map_err(db)?;
            for d in &read {
                tx.execute(
                    "INSERT INTO core.sensor_dark (profile_id, measurement_id, reason, since, latest, sessions, was_complete, lost)
                     VALUES ($1, $2, $3, $4::text::date, $5::text::date, $6, $7, $8)",
                    &[&profile, &d.measurement_id, &d.reason, &d.since, &d.latest, &d.sessions, &d.was_complete, &d.lost],
                )
                .await
                .map_err(db)?;
            }
        }
        tx.execute(
            "INSERT INTO core.sensor_dark_read (profile_id, stands, read_at) VALUES ($1, $2, $3::text::timestamptz)
             ON CONFLICT (profile_id) DO UPDATE SET stands = EXCLUDED.stands, read_at = EXCLUDED.read_at",
            &[&profile, &stands, &now],
        )
        .await
        .map_err(db)?;
    }
    tx.commit().await.map_err(db)
}

/// A dark sensor in plain words, one line: "Sensor went dark: CDD-MACRO01 is withheld (invalid required input)
/// on 64 of the 64 assets it was complete on the session before, since Nov 24, 2026 (4 sessions so far, the
/// latest Nov 27, 2026)".
pub fn dark_summary(d: &Dark) -> String {
    let so_far = if d.sessions <= 1 {
        "1 session so far".to_owned()
    } else {
        format!("{} sessions so far, the latest {}", crate::progress::thousands(d.sessions), crate::progress::span(&d.latest, &d.latest))
    };
    format!(
        "Sensor went dark: {} is withheld ({}) on {} of the {} assets it was complete on the session before, since {} ({so_far})",
        crate::runview::said(&d.measurement_id),
        crate::runview::reason_words(&d.reason),
        d.lost,
        d.was_complete,
        crate::progress::span(&d.since, &d.since)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sensor(id: &str, objects: i64, readings: i64, complete: i64, under_floor: i64, under_preferred: i64) -> Sensor {
        Sensor { measurement_id: id.into(), sessions: readings / objects.max(1), objects, readings, complete, under_floor, under_preferred, worst: Vec::new(), reason: None }
    }

    /// C-107 (plan line 6.0 (f)): NOT_REPORTED_BY_FILER is ABSENT; it must never be read as not applicable.
    #[test]
    fn a_concept_the_filer_did_not_report_is_absent() {
        for r in FILER_ABSENCE_REASONS {
            assert!(!NOT_APPLICABLE_REASONS.contains(&r), "{r} would leave its reading complete");
        }
        assert_eq!(FILER_ABSENCE_CLASS, crate::history_census::ABSENT);
        assert!(FILING_REGIMES.iter().all(|(_, form, from)| *form == "20-F" && core_contract::is_date(from)));
    }

    /// C-108 (engine D-574, plan line 4.5.2 B3, settlement T7): NO_QUALIFYING_COHORT is UNDEFINED ON THE DAY, counted
    /// against coverage: never read as not applicable, never as the filer's absence.
    #[test]
    fn no_qualifying_cohort_is_undefined_on_the_day() {
        for r in UNDEFINED_ON_THE_DAY_REASONS {
            assert!(!NOT_APPLICABLE_REASONS.contains(&r) && !FILER_ABSENCE_REASONS.contains(&r), "{r}");
        }
        assert_eq!(UNDEFINED_ON_THE_DAY_CLASS, "UNDEFINED ON THE DAY");
    }

    /// A share is cut, never rounded up: a sensor under the floor never reads as at it.
    #[test]
    fn a_share_is_cut_not_rounded() {
        assert_eq!(pct(7_996, 10_000), "79.9");
        assert_eq!(pct(5, 5), "100.0");
        assert_eq!(pct(0, 5), "0.0");
        assert_eq!(pct(0, 0), "-");
        assert_eq!(whole_pct(7_996, 10_000), 79);
    }

    /// The digest's line: the count at the floor, the worst three by name; nothing to name when every sensor
    /// is at the floor; no line when nothing was read; the days not counted yet are said.
    #[test]
    fn the_digest_says_coverage_in_one_line() {
        assert_eq!(digest_line(&Scorecard::default()), None);
        let fine = Scorecard { sessions: 4, uncounted: 0, private: Vec::new(), sensors: vec![sensor("VS-Q01", 64, 256, 256, 0, 0), sensor("M0-GAMMA", 64, 256, 250, 0, 2)] };
        assert_eq!(digest_line(&fine).unwrap(), "Coverage, complete readings: 2 of 2 sensors at 80% or more on every asset");
        let card = Scorecard {
            sessions: 4,
            uncounted: 2,
            private: Vec::new(),
            sensors: vec![
                sensor("CDD-MACRO01", 64, 256, 0, 64, 64),
                sensor("PCR-UQTR-I01", 64, 256, 32, 64, 64),
                sensor("SAI-ACT01-INTRADAY", 64, 256, 183, 9, 12),
                sensor("M0-GAMMA", 64, 256, 250, 1, 2),
                sensor("VS-Q01", 64, 256, 256, 0, 0),
            ],
        };
        assert_eq!(
            digest_line(&card).unwrap(),
            "Coverage, complete readings: 1 of 5 sensors at 80% or more on every asset; worst: CDD-MACRO01 (0%, 64 of 64 assets under), \
             PCR-UQTR-I01 (12%, 64 of 64 assets under), SAI-ACT01-INTRADAY (71%, 9 of 64 assets under) (2 published days not counted yet)"
        );
        assert_eq!(
            header(&card, Some(("2026-11-23", "2026-11-27")), None),
            "2026-11-23..2026-11-27: 4 published sessions read, 2 revisions left out (not counted yet); 1 of 5 sensors at 80% or more complete readings on every object, 1 at 90% or more"
        );
    }

    /// A dark sensor's line, and the alert as the channel carries it: the measurement's name and the dates stay.
    #[test]
    fn a_dark_sensor_reads_in_plain_words() {
        let mut d = Dark { measurement_id: "CDD-MACRO01".into(), reason: "INVALID_REQUIRED_INPUT".into(), since: "2026-11-24".into(), latest: "2026-11-24".into(), sessions: 1, was_complete: 64, lost: 64 };
        assert_eq!(
            dark_summary(&d),
            "Sensor went dark: CDD-MACRO01 is withheld (invalid required input) on 64 of the 64 assets it was complete on the session before, since Nov 24, 2026 (1 session so far)"
        );
        (d.latest, d.sessions) = ("2026-11-27".into(), 4);
        let summary = dark_summary(&d);
        assert!(summary.ends_with("since Nov 24, 2026 (4 sessions so far, the latest Nov 27, 2026)"), "{summary}");
        assert_eq!(
            crate::watch::posted_alert("SENSOR_WENT_DARK", &summary, "vyreon-core scorecard FREE_REPORT_64 2026-11-24 2026-11-27"),
            "⚠️ Problem: Sensor went dark: CDD-MACRO01 is withheld (invalid required input) on 64 of the 64 assets it was complete on the session before, \
             since Nov 24, 2026 (4 sessions so far, the latest Nov 27, 2026).\nPublished numbers affected: that sensor's readings are withheld with their \
             stated reason on those assets until it publishes again. The coordinator is on it."
        );
    }
}
