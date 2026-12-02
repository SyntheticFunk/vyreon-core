//! C-107 (engine D-573, plan line 4.6.1; settlement C1): the reading a base worker compares INDPRO's reference
//! year with. A worker is stateless and day blocks run in parallel, so "the previous reading in served order" is
//! not among its inputs: core serves it. The previous reading of session T is the latest published CDD-MACRO01
//! body before T (by represented date, the served order) whose `INDPRO.reference_year` observation is published;
//! its date and that year are answered. Core reads what it holds and alters no measurement: the worker records
//! what it was told (`INDPRO.previous_reference_year`, `INDPRO.previous_reading_date`) and marks the break itself.
//! Bodies published before D-573 state no reference year and are passed over (the first build's).
//! C-196 (fix list X70; engine D-772): CPIAUCNS's and FEDFUNDS's labels likewise: for each, the label (`<S>.native_unit`,
//! published) of the latest published reading before T that states one (`previous_units`), so the worker marks a
//! relabel BREAK_IN_SERIES on its first session only (engine D-660 compared every reading with the governed label).

/// The series whose previous label core serves (C-196); INDPRO's break is its reference year's.
pub const LABELLED: [&str; 2] = ["CPIAUCNS", "FEDFUNDS"];
use serde_json::{Value, json};
use tokio_postgres::GenericClient;

fn db(e: tokio_postgres::Error) -> String {
    e.as_db_error().map_or_else(|| e.to_string(), |d| d.message().to_owned())
}

/// The INDPRO reference year a CDD-MACRO01 body publishes, or none.
pub fn reference_year(body: &Value) -> Option<i64> {
    let value = body.get("measurement").map_or(body, |m| &m["value"]);
    value["roles"]
        .as_array()?
        .iter()
        .find(|r| r["role_id"] == "INDPRO.reference_year" && r["state"] == "SUPPORTED")
        .and_then(|r| r["value"].as_i64())
}

/// `{session, previous: {represented_date, indpro_reference_year} | null, previous_units: {<series>: <label>}}` for
/// `profile`'s published days. One body per day is read (the day's CDD-MACRO01 bodies are built from one capture, alike
/// in every series), newest first, until one states a reference year; for each of `LABELLED`, until one states its label
/// (a series none states is left out).
pub async fn previous(c: &impl GenericClient, profile: &str, session: &str) -> Result<Value, String> {
    if !core_contract::is_date(session) {
        return Err(format!("{session} is not a date written YYYY-MM-DD"));
    }
    let row = c
        .query_opt(
            "SELECT d.represented_date::text, x.year
             FROM vyreon.day_revision d
             CROSS JOIN LATERAL (
                 SELECT (SELECT (r->>'value')::bigint FROM jsonb_array_elements(m.body->'measurement'->'value'->'roles') r
                         WHERE r->>'role_id' = 'INDPRO.reference_year' AND r->>'state' = 'SUPPORTED'
                           AND jsonb_typeof(r->'value') = 'number') AS year
                 FROM vyreon.measurement m
                 WHERE m.revision_id = d.revision_id AND m.represented_date = d.represented_date AND m.measurement_id = 'CDD-MACRO01'
                 ORDER BY m.object_id LIMIT 1) x
             WHERE d.state = 'PUBLISHED' AND d.profile_id = $1 AND d.represented_date < $2::text::date AND x.year IS NOT NULL
             ORDER BY d.represented_date DESC LIMIT 1",
            &[&profile, &session],
        )
        .await
        .map_err(db)?;
    let previous = row.map(|r| json!({"represented_date": r.get::<_, String>(0), "indpro_reference_year": r.get::<_, i64>(1)}));
    let mut units = serde_json::Map::new();
    for series in LABELLED {
        let label = c
            .query_opt(
                "SELECT x.label
                 FROM vyreon.day_revision d
                 CROSS JOIN LATERAL (
                     SELECT (SELECT r->>'value' FROM jsonb_array_elements(m.body->'measurement'->'value'->'roles') r
                             WHERE r->>'role_id' = $3 AND r->>'state' = 'SUPPORTED' AND jsonb_typeof(r->'value') = 'string') AS label
                     FROM vyreon.measurement m
                     WHERE m.revision_id = d.revision_id AND m.represented_date = d.represented_date AND m.measurement_id = 'CDD-MACRO01'
                     ORDER BY m.object_id LIMIT 1) x
                 WHERE d.state = 'PUBLISHED' AND d.profile_id = $1 AND d.represented_date < $2::text::date AND x.label IS NOT NULL
                 ORDER BY d.represented_date DESC LIMIT 1",
                &[&profile, &session, &format!("{series}.native_unit")],
            )
            .await
            .map_err(db)?;
        if let Some(r) = label {
            units.insert(series.to_owned(), Value::String(r.get(0)));
        }
    }
    Ok(json!({"session": session, "previous": previous, "previous_units": units}))
}
