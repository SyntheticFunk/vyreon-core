//! C-096: the census of what the published days withhold, for the phase-1 catalog. A reading states its
//! withholding at several grains, and the census counts each where it is stated (`stated`): the slot, a role of
//! it, a coordinate of it, a cell of a FIELD array, a company array. It reads the published revisions as they
//! are and judges nothing: the class is the stated reason's (`watch::ENGINE_REASONS` are the engine's own
//! faults; every other reason is a stated absence, the provider's or the method's).
//!
//! C-098 (audit 2026-11-26, core 9): a body states its withholdings where its schema keeps them, as the engine's
//! own reader of them does (`vyreon-coordinates`): `H4-INLINE-MEASUREMENT@1` and
//! `H5-DIRECT-OWNER-MEASUREMENT@1` under `measurement.value` (its `roles`, its `coordinates`, and the direct
//! schema's `array_ref_coordinates` not already among the roles); `H4-V03-MEASUREMENT@1` and
//! `H4-EXQ-TEMPORAL-MEASUREMENT@1` in top-level `roles`; `H4-PRINT-MEASUREMENT@1` in top-level `coordinates` and
//! `support_reason`; `H5-COMPANY-OWNER-RESULT@1` in `terminal_reason`, each coordinate's `support` and its
//! arrays' states; a FIELD body (no schema) in `coordinates` and each array's `cells`. The first version read
//! `measurement.value` alone and missed the rest (on 2026-11-25's three revisions: 61 lines and 21,224 statements for 83 and 22,210).
use tokio_postgres::Client;

fn db(e: tokio_postgres::Error) -> String {
    e.as_db_error().map_or_else(|| e.to_string(), |d| d.message().to_owned())
}

/// One line of the census: a measurement's withholdings for one reason at one grain.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    pub measurement_id: String,
    /// `slot`, `role`, `coordinate`, `cell` (of a FIELD array) or `array` (a company array).
    pub grain: String,
    pub reason: String,
    /// Whether the reason is one of the engine's own faults.
    pub engine: bool,
    pub count: i64,
    pub assets: i64,
    pub days: i64,
    pub first: String,
    pub last: String,
    /// Up to five assets, by name.
    pub examples: Vec<String>,
}

/// The days the census read: published days of `profile` in the range (of `build`, if given), and their slots.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Read {
    pub days: i64,
    pub slots: i64,
}

/// The published revisions of `profile` in the range ($1, $2, $3).
const KEPT: &str = "SELECT d.revision_id, d.represented_date, d.engine_build FROM vyreon.day_revision d
                    WHERE d.state = 'PUBLISHED' AND d.profile_id = $1 AND d.represented_date BETWEEN $2::text::date AND $3::text::date";

/// The kept revisions' rows that `build` ($4) computed, or every row when no build is asked. C-098 (audit
/// 2026-11-26, core 13): a row a later build's revision carried forward byte for byte
/// (`carried_from_revision`) is the build's that computed it, not the build's that carried it; the first
/// version filtered on the publishing revision's build, so a carried row counted for the wrong one.
const ROWS: &str = "SELECT m.revision_id, m.measurement_id, m.object_id, m.represented_date, m.body AS b
                    FROM kept k JOIN vyreon.measurement m ON m.revision_id = k.revision_id AND m.represented_date = k.represented_date
                    WHERE $4::text IS NULL
                       OR COALESCE((SELECT o.engine_build FROM vyreon.day_revision o WHERE o.revision_id = m.carried_from_revision), k.engine_build) = $4";

/// The rows a withholding is stated on, read from the relation `m` (its columns, among them the body `b`, are
/// carried, and `mv`, the body's `measurement.value`, beside them): one row per slot, role, coordinate, cell or
/// array that states a reason, with its `grain` and `reason`. The census and the watch's counts (`runview`)
/// share it. A stated SUPPORTED is no withholding (the company and temporal schemas write it as the reason of a
/// supported body). A company array states its state and no reason: the state stands for it.
///
/// C-104 (engine D-570, plan line 4.12.4): a role, array reference or coordinate of visibility `OBSERVATION` (what
/// a check measured, beside the values) is not a piece of the reading: its absence never makes the reading
/// incomplete, so it states nothing here. A SUPPORTED value role carrying a code of `INCOMPLETE_QUALIFIERS`
/// (BELOW_75_COMPLETE) is stated at the grain `qualifier`, with the code as its reason: published, and not complete.
/// No other qualifier changes anything here.
/// C-123 (release audit 2026-11-30, core R5, core.agy 2.1-2.3): the qualifier is read wherever a schema keeps a value's
/// qualifiers, a FIELD body's top-level and group coordinates (`state`, `qualifiers`: h5-field `output.rs` `Scalar`, its
/// SYNC01/MHDEP01 rows qualified in `daily.rs`) and a company body's coordinates (`support.state`, `qualifiers`: h5-company
/// `science/mod.rs` `Coordinate`, FND01's percentiles in `fnd.rs`) among them, which the first version missed (the
/// reading counted complete); a qualified piece of a private visibility is stated at the grain `private`, as a withheld
/// one is (it counted ABSENT); a FIELD group's withheld coordinates and cells of a private visibility likewise. Revisions
/// counted before keep their counts.
///
/// C-171 (fix list X45; engine D-570 as E41 extends it, `h5-field/src/output.rs` `Array::qualify`): a FIELD value array
/// (top-level or a group's) carries the qualifiers of the statistic it states, at the array, not per cell; one of
/// `INCOMPLETE_QUALIFIERS` is stated at the grain `qualifier` (`private` for an array of a private visibility), as a
/// coordinate's is. An observation array carries none.
///
/// C-121 (plan 6.0 (h), line 4.12.9): a role or array reference of a conditional role whose condition did not hold
/// (`coverage::CONDITIONAL_ROLE_SUFFIXES`: the sensor, the role id's suffix and the reason) is stated at the grain
/// `conditional`, ahead of `private`: the tally names no role, so the grain carries it to the scorecard.
///
/// C-205 (fix list B5): a role, array reference, coordinate or cell whose DEGENERATE_INPUT means an arithmetically undefined
/// result (`coverage::UNDEFINED_ROLES`: the sensor, the piece id's suffix, the reason; a cell by its array's role) is stated
/// at the grain `undefined`, after `private`: the scorecard reads it UNDEFINED ON THE DAY, where its reason alone is ABSENT.
///
/// C-126 (fix list C1, 6.0 (b), (c)): a role of `coverage::ROLE_STARTS` on a day before its source's start is stated at the
/// grain `before`, first; a role of the engine's own private table or in a provider-IV unit (`coverage::ENGINE_PRIVATE_ROLES`)
/// at the grain `private`, as a role of a private visibility is.
///
/// C-105 (engine D-571, plan line 4.8.3; S15): a FIELD body's (no schema) array cells are read except in an
/// array of visibility `OBSERVATION` (a member state array: DIST01 `object_return_state`, OPTBR01's
/// `*.object_value_state`, SUP01 `support_tensor`, S7 as narrowed by S21); each group's coordinates (grain
/// `coordinate`) and its arrays' cells (grain `cell`) are read too (M0-FIELD-ANALYTICS states its statistics per
/// carry branch); a top-level coordinate of visibility `OBSERVATION` states nothing. The first version read the
/// top-level arrays with no visibility filter and no group.
pub fn stated(m: &str) -> String {
    let array = |e: &str| format!("CASE WHEN jsonb_typeof({e}) = 'array' THEN {e} ELSE '[]'::jsonb END");
    let object = |e: &str| format!("CASE WHEN jsonb_typeof({e}) = 'object' THEN {e} ELSE '{{}}'::jsonb END");
    let undefined = |id: &str, reason: &str| {
        format!(
            "({})",
            crate::coverage::UNDEFINED_ROLES
                .iter()
                .map(|(m, suffix, r, _)| format!("(x.measurement_id = '{m}' AND {reason} = '{r}' AND right({id}, {}) = '{suffix}')", suffix.len()))
                .collect::<Vec<_>>()
                .join(" OR ")
        )
    };
    format!(
        "WITH x AS MATERIALIZED (SELECT v.*, v.b->'measurement'->'value' AS mv FROM {m} v)
         SELECT x.*, 'slot' AS grain, COALESCE(x.mv->>'terminal_reason', x.mv->>'failure_reason') AS reason
         FROM x
         WHERE COALESCE(x.mv->>'terminal_reason', x.mv->>'failure_reason') IS NOT NULL AND COALESCE(x.mv->>'terminal_reason', x.mv->>'failure_reason') <> 'SUPPORTED'
         UNION ALL
         SELECT x.*, 'slot', x.b->>'terminal_reason' FROM x
         WHERE x.mv IS NULL AND x.b->>'terminal_reason' IS NOT NULL AND x.b->>'terminal_reason' <> 'SUPPORTED' AND COALESCE(x.b->>'terminal_state', '') <> 'SUPPORTED'
         UNION ALL
         SELECT x.*, 'slot', x.b->>'support_reason' FROM x
         WHERE x.mv IS NULL AND x.b->>'support_reason' IS NOT NULL AND COALESCE(x.b->>'support_state', '') <> 'SUPPORTED'
         UNION ALL
         SELECT x.*, CASE WHEN {before} THEN 'before' WHEN {conditional} THEN 'conditional' WHEN {private_role} THEN 'private' WHEN {undefined_piece} THEN 'undefined' ELSE 'role' END, e->>'reason' FROM x,
                jsonb_array_elements({value_roles} || {top_roles}) e
         WHERE e->>'reason' IS NOT NULL AND {value_role}
         UNION ALL
         SELECT x.*, CASE WHEN {before} THEN 'before' WHEN {conditional} THEN 'conditional' WHEN {private_role} THEN 'private' WHEN {undefined_piece} THEN 'undefined' ELSE 'role' END, e->>'reason' FROM x, jsonb_array_elements({array_refs}) e
         WHERE e->>'reason' IS NOT NULL AND {value_role}
           AND NOT EXISTS (SELECT FROM jsonb_array_elements({value_roles}) r WHERE r->>'role_id' = e->>'role_id')
         UNION ALL
         SELECT x.*, CASE WHEN COALESCE(e->>'visibility', '') = ANY({private}) THEN 'private' WHEN {undefined_piece} THEN 'undefined' ELSE 'coordinate' END, e->>'reason' FROM x, jsonb_array_elements({value_coordinates}) e
         WHERE e->>'reason' IS NOT NULL AND {value_role}
         UNION ALL
         SELECT x.*, CASE WHEN {private_role} THEN 'private' ELSE 'qualifier' END, q.code
         FROM x, jsonb_array_elements({value_roles} || {top_roles} || {value_coordinates}
                                      || CASE WHEN x.mv IS NULL THEN {top_coordinates} || {all_group_coordinates} ELSE '[]'::jsonb END) e,
                jsonb_array_elements_text(CASE WHEN jsonb_typeof(e->'qualifiers') = 'array' THEN e->'qualifiers' ELSE '[]'::jsonb END) q(code)
         WHERE COALESCE(e->>'state', e->'support'->>'state') = 'SUPPORTED' AND {value_role} AND q.code = ANY({incomplete_codes})
         UNION ALL
         SELECT x.*, CASE WHEN COALESCE(a->>'visibility', '') = ANY({private}) THEN 'private' ELSE 'qualifier' END, q.code
         FROM x, jsonb_array_elements({top_arrays} || {all_group_arrays}) a,
                jsonb_array_elements_text(CASE WHEN jsonb_typeof(a->'qualifiers') = 'array' THEN a->'qualifiers' ELSE '[]'::jsonb END) q(code)
         WHERE x.mv IS NULL AND {value_array} AND q.code = ANY({incomplete_codes})
         UNION ALL
         SELECT x.*, CASE WHEN COALESCE(e->>'visibility', '') = ANY({private}) THEN 'private' {regime} WHEN {undefined_piece} THEN 'undefined' ELSE 'coordinate' END, COALESCE(e->>'reason', e->'support'->>'reason_code')
         FROM x, jsonb_array_elements({top_coordinates}) e
         WHERE x.mv IS NULL AND {value_role} AND (e->>'reason' IS NOT NULL
                                 OR (e->'support'->>'reason_code' IS NOT NULL AND COALESCE(e->'support'->>'state', '') <> 'SUPPORTED'))
         UNION ALL
         SELECT x.*, CASE WHEN COALESCE(a->>'visibility', '') = ANY({private}) THEN 'private' WHEN {undefined_cell} THEN 'undefined' ELSE 'cell' END, c->>'reason' FROM x,
                jsonb_array_elements({top_arrays}) a, jsonb_array_elements({cells}) c
         WHERE x.mv IS NULL AND {value_array} AND jsonb_typeof(c) = 'object' AND c->>'reason' IS NOT NULL
         UNION ALL
         SELECT x.*, CASE WHEN COALESCE(e->>'visibility', '') = ANY({private}) THEN 'private' WHEN {undefined_piece} THEN 'undefined' ELSE 'coordinate' END, e->>'reason' FROM x,
                jsonb_array_elements({groups}) g, jsonb_array_elements({group_coordinates}) e
         WHERE x.mv IS NULL AND {value_role} AND e->>'reason' IS NOT NULL
         UNION ALL
         SELECT x.*, CASE WHEN COALESCE(a->>'visibility', '') = ANY({private}) THEN 'private' WHEN {undefined_cell} THEN 'undefined' ELSE 'cell' END, c->>'reason' FROM x,
                jsonb_array_elements({groups}) g, jsonb_array_elements({group_arrays}) a, jsonb_array_elements({cells}) c
         WHERE x.mv IS NULL AND {value_array} AND jsonb_typeof(c) = 'object' AND c->>'reason' IS NOT NULL
         UNION ALL
         SELECT x.*, 'array', COALESCE(a.value->>'reason', a.value->>'state') FROM x,
                jsonb_each({named_arrays}) a
         WHERE x.mv IS NULL AND jsonb_typeof(a.value) = 'object' AND a.value->>'state' IS NOT NULL AND a.value->>'state' <> 'SUPPORTED'",
        value_roles = array("x.mv->'roles'"),
        private = format!("ARRAY[{}]::text[]", PRIVATE_VISIBILITIES.iter().map(|v| format!("'{v}'")).collect::<Vec<_>>().join(", ")),
        conditional = format!(
            "({})",
            crate::coverage::CONDITIONAL_ROLE_SUFFIXES
                .iter()
                .map(|(m, suffix, r, _)| format!("(x.measurement_id = '{m}' AND e->>'reason' = '{r}' AND right(COALESCE(e->>'role_id', ''), {}) = '{suffix}')", suffix.len()))
                .collect::<Vec<_>>()
                .join(" OR ")
        ),
        // C-205 (fix list B5): a role, coordinate or array reference of `coverage::UNDEFINED_ROLES` (the sensor, the piece id's
        // suffix, the reason), at the grain `undefined`; a cell by its array's role
        undefined_piece = undefined("COALESCE(e->>'role_id', e->>'coordinate_id', e->>'id', '')", "COALESCE(e->>'reason', e->'support'->>'reason_code')"),
        undefined_cell = undefined("COALESCE(a->>'role', a->>'id', '')", "c->>'reason'"),
        // C-126 (fix list C1, 6.0 (c)): a role the engine's sensor table keeps private, or in a provider-IV unit, is private
        // whatever visibility its body carries (`coverage::ENGINE_PRIVATE_ROLES`)
        private_role = format!(
            "(COALESCE(e->>'visibility', '') = ANY({}) OR COALESCE(e->>'unit', '') LIKE 'provider\\_iv%' OR (x.measurement_id, COALESCE(e->>'role_id', '')) IN ({}))",
            format!("ARRAY[{}]::text[]", PRIVATE_VISIBILITIES.iter().map(|v| format!("'{v}'")).collect::<Vec<_>>().join(", ")),
            crate::coverage::ENGINE_PRIVATE_ROLES.iter().map(|(m, r)| format!("('{m}', '{r}')")).collect::<Vec<_>>().join(", ")
        ),
        // C-126 (fix list C1, 6.0 (b)): a role before its own source's start (`coverage::ROLE_STARTS`), at the grain `before`
        before = format!(
            "({})",
            crate::coverage::ROLE_STARTS
                .iter()
                .map(|(m, roles, source, n)| format!(
                    "(x.measurement_id = '{m}' AND COALESCE(e->>'role_id', '') IN ({}) AND x.represented_date < core.source_start('{source}', {n}))",
                    roles.iter().map(|r| format!("'{r}'")).collect::<Vec<_>>().join(", ")
                ))
                .collect::<Vec<_>>()
                .join(" OR ")
        ),
        // C-129 (fix list B6, 6.0 (d), (f)): the release anchor of the other filing regime, at a grain of its own; C-130 (fix
        // list B7): an insider-filing coordinate likewise; C-190 (fix list X64): FND01's quarterly-only piece
        regime = crate::coverage::REGIME_ANCHORS
            .iter()
            .map(|(m, id, grain, _)| format!(
                "WHEN x.measurement_id = '{m}' AND e->>'coordinate_id' = '{id}' AND COALESCE(e->>'reason', e->'support'->>'reason_code') = 'NOT_APPLICABLE' THEN '{grain}'"
            ))
            .chain(std::iter::once({
                // C-190 (fix list X64): CDD-FND01's quarterly-only piece of an annual-only filer, marked by its comparison
                let (m, suffix, grain, _) = crate::coverage::REGIME_QUARTERLY;
                format!(
                    "WHEN x.measurement_id = '{m}' AND right(COALESCE(e->>'coordinate_id', ''), {}) = '{suffix}'
                          AND COALESCE(e->>'reason', e->'support'->>'reason_code') = 'NOT_APPLICABLE'
                          AND e->'comparison'->>'reason_code' = 'NOT_APPLICABLE' THEN '{grain}'",
                    suffix.len()
                )
            }))
            .chain(std::iter::once(format!(
                "WHEN x.measurement_id = '{}' AND e->>'coordinate_id' LIKE '{}%' THEN '{}'",
                crate::coverage::INSIDER_ROLES.0,
                crate::coverage::INSIDER_ROLES.1,
                crate::coverage::INSIDER_GRAIN
            )))
            .collect::<Vec<_>>()
            .join(" "),
        value_role = "COALESCE(e->>'visibility', '') <> 'OBSERVATION'",
        value_array = "COALESCE(a->>'visibility', '') <> 'OBSERVATION'",
        groups = array("x.b->'groups'"),
        group_coordinates = array("g->'coordinates'"),
        group_arrays = array("g->'arrays'"),
        all_group_coordinates = format!(
            "COALESCE((SELECT jsonb_agg(gc) FROM jsonb_array_elements({}) g, jsonb_array_elements({}) gc), '[]'::jsonb)",
            array("x.b->'groups'"),
            array("g->'coordinates'")
        ),
        all_group_arrays = format!(
            "COALESCE((SELECT jsonb_agg(ga) FROM jsonb_array_elements({}) g, jsonb_array_elements({}) ga), '[]'::jsonb)",
            array("x.b->'groups'"),
            array("g->'arrays'")
        ),
        incomplete_codes = format!("ARRAY[{}]::text[]", INCOMPLETE_QUALIFIERS.iter().map(|q| format!("'{q}'")).collect::<Vec<_>>().join(", ")),
        top_roles = format!("CASE WHEN x.mv IS NULL THEN {} ELSE '[]'::jsonb END", array("x.b->'roles'")),
        array_refs = array("x.mv->'array_ref_coordinates'"),
        value_coordinates = array("x.mv->'coordinates'"),
        top_coordinates = array("x.b->'coordinates'"),
        top_arrays = array("x.b->'arrays'"),
        cells = array("a->'cells'"),
        named_arrays = object("x.b->'arrays'"),
    )
}

/// C-110 (plan line 6.0 (c): "private roles are reported in their own column"): the visibilities of a piece a reader
/// is never served (the engine's `vyreon-coordinates` projects each to PERSIST, never to an export disposition). A
/// withheld piece of one is stated at the grain `private`, which the scorecard reports in its own column outside the
/// count. The engine's sensor table also keeps some roles private whatever their visibility (`private_roles`): core holds
/// them (`coverage::ENGINE_PRIVATE_ROLES`, C-126).
pub const PRIVATE_VISIBILITIES: [&str; 3] = ["PRIVATE", "PERSIST", "PERSIST_SUPPORT"];

/// C-112 (plan line 5.2, reads 4.12.4): the pieces of visibility OBSERVATION read from the relation `m` (as `stated`
/// reads it): one row per role, array reference or coordinate a check recorded, with its `grain`, its `state`
/// (SUPPORTED when recorded) and its `reason` ('' when it states none). Where the schemas keep them: `measurement.value`'s
/// roles, array references and coordinates; a top-level schema's roles and coordinates; a FIELD body's arrays.
pub fn observed(m: &str) -> String {
    let array = |e: &str| format!("CASE WHEN jsonb_typeof({e}) = 'array' THEN {e} ELSE '[]'::jsonb END");
    let obs = "e->>'visibility' = 'OBSERVATION'";
    format!(
        "WITH x AS MATERIALIZED (SELECT v.*, v.b->'measurement'->'value' AS mv FROM {m} v)
         SELECT x.*, 'role' AS grain, COALESCE(e->>'state', '') AS state, COALESCE(e->>'reason', '') AS reason FROM x,
                jsonb_array_elements({value_roles} || CASE WHEN x.mv IS NULL THEN {top_roles} ELSE '[]'::jsonb END) e WHERE {obs}
         UNION ALL
         SELECT x.*, 'role', COALESCE(e->>'state', ''), COALESCE(e->>'reason', '') FROM x, jsonb_array_elements({array_refs}) e
         WHERE {obs} AND NOT EXISTS (SELECT FROM jsonb_array_elements({value_roles}) r WHERE r->>'role_id' = e->>'role_id')
         UNION ALL
         SELECT x.*, 'coordinate', COALESCE(e->>'state', e->'support'->>'state', ''),
                CASE WHEN COALESCE(e->>'state', e->'support'->>'state', '') = 'SUPPORTED' THEN '' ELSE COALESCE(e->>'reason', e->'support'->>'reason_code', '') END FROM x,
                jsonb_array_elements({value_coordinates} || CASE WHEN x.mv IS NULL THEN {top_coordinates} ELSE '[]'::jsonb END) e WHERE {obs}
         UNION ALL
         SELECT x.*, 'array', COALESCE(e->>'state', ''), COALESCE(e->>'reason', '') FROM x, jsonb_array_elements({top_arrays}) e
         WHERE x.mv IS NULL AND {obs}",
        value_roles = array("x.mv->'roles'"),
        top_roles = array("x.b->'roles'"),
        array_refs = array("x.mv->'array_ref_coordinates'"),
        value_coordinates = array("x.mv->'coordinates'"),
        top_coordinates = array("x.b->'coordinates'"),
        top_arrays = array("x.b->'arrays'"),
    )
}

/// One line of the observation tally (C-112): a measurement's recorded observations in one state and reason.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Observed {
    pub measurement_id: String,
    pub grain: String,
    pub state: String,
    pub reason: String,
    pub count: i64,
    pub assets: i64,
    pub days: i64,
}

/// C-112: the observation tally over `first..=last` of `profile`'s published revisions (every layer), the most
/// frequent first, from the watch's counts (`core.observation_tally`); with the revisions read and those not counted.
pub async fn observed_tally(client: &Client, profile: &str, first: &str, last: &str) -> Result<(i64, Vec<Observed>), String> {
    let rows = client
        .query(
            &format!(
                "WITH kept AS ({KEPT}),
                      t AS (SELECT k.represented_date, w.* FROM kept k JOIN core.observation_tally w USING (revision_id)
                            WHERE EXISTS (SELECT FROM core.withheld_counted c WHERE c.revision_id = k.revision_id))
                 SELECT t.measurement_id, t.grain, t.state, t.reason, sum(t.n)::bigint, count(DISTINCT o), count(DISTINCT t.represented_date)
                 FROM t, unnest(t.objects) o GROUP BY 1, 2, 3, 4 ORDER BY 5 DESC, 1, 2, 3, 4"
            ),
            &[&profile, &first, &last],
        )
        .await
        .map_err(db)?;
    let uncounted: i64 = client
        .query_one(
            &format!("WITH kept AS ({KEPT}) SELECT count(*) FROM kept k WHERE NOT EXISTS (SELECT FROM core.withheld_counted w WHERE w.revision_id = k.revision_id)"),
            &[&profile, &first, &last],
        )
        .await
        .map_err(db)?
        .get(0);
    Ok((
        uncounted,
        rows.iter()
            .map(|r| Observed { measurement_id: r.get(0), grain: r.get(1), state: r.get(2), reason: r.get(3), count: r.get(4), assets: r.get(5), days: r.get(6) })
            .collect(),
    ))
}

/// C-104 (engine D-570, plan line 4.12.4): the qualifier codes that keep a SUPPORTED value out of coverage. The
/// line: "No code besides BELOW_75_COMPLETE keeps a value out of coverage." Such a value is published; the count
/// states it at the grain `qualifier`, which the scorecard reads as it reads every stated piece (incomplete).
pub const INCOMPLETE_QUALIFIERS: [&str; 1] = ["BELOW_75_COMPLETE"];

/// The census over `first..=last`, the most frequent first. C-098 (audit 2026-11-26, core 11): its header and
/// its lines are read in one snapshot (a day published between two statements made them disagree).
pub async fn withheld(client: &Client, profile: &str, first: &str, last: &str, build: Option<&str>) -> Result<(Read, Vec<Line>), String> {
    client.batch_execute("BEGIN ISOLATION LEVEL REPEATABLE READ READ ONLY").await.map_err(db)?;
    let read = read_census(client, profile, first, last, build).await;
    let ended = client.batch_execute("ROLLBACK").await.map_err(db);
    let read = read?;
    ended?;
    Ok(read)
}

async fn read_census(client: &Client, profile: &str, first: &str, last: &str, build: Option<&str>) -> Result<(Read, Vec<Line>), String> {
    let read = client
        .query_one(
            &format!("WITH kept AS ({KEPT}), m AS ({ROWS}) SELECT count(DISTINCT represented_date), count(*) FROM m"),
            &[&profile, &first, &last, &build],
        )
        .await
        .map_err(db)?;
    // C-097: when every kept revision's withholdings are counted (`core.withheld_tally`, the watch's), the census
    // is a sum over the counts; else the bodies are read as before. The lines are the same either way. With a
    // build asked the bodies are read: the counts are a revision's, carried rows among them (C-098 13). C-150 (fix list X3): a
    // body's product stream is read from its counts per object (`core.stream_tally`), never from the stream here: a revision
    // the watch has not counted yet contributes its bodies only.
    let uncounted: i64 = client
        .query_one(
            &format!("WITH kept AS ({KEPT}) SELECT count(*) FROM kept k WHERE NOT EXISTS (SELECT FROM core.withheld_counted w WHERE w.revision_id = k.revision_id)"),
            &[&profile, &first, &last],
        )
        .await
        .map_err(db)?
        .get(0);
    let engine: Vec<&str> = crate::watch::ENGINE_REASONS.to_vec();
    let rows = if uncounted == 0 && build.is_none() {
        client
            .query(
                &format!(
                    "WITH kept AS ({KEPT}),
                          t AS (SELECT k.represented_date, w.* FROM kept k JOIN core.tally w USING (revision_id)),
                          s AS (SELECT measurement_id, grain, reason, sum(n)::bigint AS n, count(DISTINCT represented_date) AS days,
                                       min(represented_date)::text AS first, max(represented_date)::text AS last FROM t GROUP BY 1, 2, 3),
                          a AS (SELECT t.measurement_id, t.grain, t.reason, count(DISTINCT o) AS assets, (array_agg(DISTINCT o ORDER BY o))[1:5] AS examples
                                FROM t, unnest(t.objects) o GROUP BY 1, 2, 3)
                     SELECT s.measurement_id, s.grain, s.reason, s.reason = ANY($4::text[]), s.n, a.assets, s.days, s.first, s.last, a.examples
                     FROM s JOIN a USING (measurement_id, grain, reason) ORDER BY 5 DESC, 1, 2, 3"
                ),
                &[&profile, &first, &last, &engine],
            )
            .await
    } else {
        client
            .query(
                &format!(
                    "WITH kept AS ({KEPT}), m AS ({ROWS}),
                          r AS (SELECT s.measurement_id, s.object_id, s.represented_date, s.grain, s.reason, 1 AS n FROM ({stated}) s
                                UNION ALL
                                SELECT m.measurement_id, m.object_id, m.represented_date, t.grain, t.reason, t.n
                                FROM m JOIN core.stream_tally t ON t.revision_id = m.revision_id AND t.measurement_id = m.measurement_id AND t.object_id = m.object_id)
                     SELECT measurement_id, grain, reason, reason = ANY($5::text[]), sum(n)::bigint, count(DISTINCT object_id), count(DISTINCT represented_date),
                            min(represented_date)::text, max(represented_date)::text, (array_agg(DISTINCT object_id ORDER BY object_id))[1:5]
                     FROM r GROUP BY 1, 2, 3 ORDER BY 5 DESC, 1, 2, 3",
                    stated = stated("m"),
                ),
                &[&profile, &first, &last, &build, &engine],
            )
            .await
    }
    .map_err(db)?;
    let lines = rows
        .iter()
        .map(|r| Line {
            measurement_id: r.get(0),
            grain: r.get(1),
            reason: r.get(2),
            engine: r.get(3),
            count: r.get(4),
            assets: r.get(5),
            days: r.get(6),
            first: r.get(7),
            last: r.get(8),
            examples: r.get(9),
        })
        .collect();
    Ok((Read { days: read.get(0), slots: read.get(1) }, lines))
}

/// A lease's steps in order: the step, what it waited for, when it began and how many seconds it lasted (to the
/// next step, or to the lease's end; None while it is the current step of a running lease).
pub async fn steps(client: &Client, job_id: i64) -> Result<Vec<(i64, String, String, Option<String>, String, Option<f64>)>, String> {
    let rows = client
        .query(
            "SELECT s.lease_id, l.worker, s.step, s.reason, to_char(s.since AT TIME ZONE 'UTC', 'YYYY-MM-DD HH24:MI:SS'),
                    EXTRACT(EPOCH FROM COALESCE(lead(s.since) OVER (PARTITION BY s.lease_id ORDER BY s.since, s.lease_step_log_id), l.ended_at) - s.since)::float8
             FROM core.lease_step_log s JOIN core.lease l USING (lease_id)
             WHERE l.job_id = $1 ORDER BY s.lease_id, s.since, s.lease_step_log_id",
            &[&job_id],
        )
        .await
        .map_err(db)?;
    Ok(rows.iter().map(|r| (r.get(0), r.get(1), r.get(2), r.get(3), r.get(4), r.get(5))).collect())
}
