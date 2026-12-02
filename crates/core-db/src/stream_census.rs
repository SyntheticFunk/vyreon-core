//! X3 (C-150, fix list S5): what a body's product stream states. The M0 owners (M0-ANALYTICS, M0-IV-PROFILE,
//! M0-IV-CHANGE, M0-GAMMA, M0-GAMMA-CHANGE) publish a body that holds counts and a product stream
//! (`vyreon.measurement_stream`, the engine's `h4_product_stream`) that holds the reading: one group per axis (`BEGIN`
//! with its labels, e.g. the asset, the expiry, the right and the bucket), its coordinates (`COORDINATE`, each with its
//! `result`: state, reason, value) and its vectors (`VECTOR_BEGIN`, then one `VECTOR_ELEMENT` per cell, each with its
//! state and reason). The census read the bodies only, so every M0 reading counted complete whatever its axes withheld.
//!
//! The rule is `census::stated`'s: a piece that states a reason is a withholding where it is stated; a SUPPORTED one, and a
//! NOT_APPLICABLE without a reason (a fixed mask of the group's kind: a term group's slope coordinates, the provider-IV
//! total variance, engine D-082 and `iv_profile_groups.rs`), state nothing. A piece in a provider-IV unit is private
//! (`vyreon-coordinates` `provider_iv_unit`, as `census::stated` reads it). The grains, apart from the bodies' so the
//! census can read them per object: `axis` (a coordinate), `axis_cell` (a vector element), `axis_private` (either, in a
//! provider-IV unit) and `axis_expiry` (a NOT_APPLICABLE the axis's own expiry label shows, `coverage::EXPIRY_FACTS`).
use crate::coverage::{EXPIRY_FACTS, Expiry};
use serde::Deserialize;
use std::borrow::Cow;
use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Read};

pub const AXIS: &str = "axis";
pub const AXIS_CELL: &str = "axis_cell";
pub const AXIS_PRIVATE: &str = "axis_private";
pub const AXIS_EXPIRY: &str = "axis_expiry";
/// The grains a product stream's pieces are stated at (the tally's `stream_tally`).
pub const GRAINS: [&str; 4] = [AXIS, AXIS_CELL, AXIS_PRIVATE, AXIS_EXPIRY];

#[derive(Deserialize)]
struct Event<'a> {
    #[serde(borrow)]
    kind: Cow<'a, str>,
    #[serde(default, borrow)]
    labels: Option<Vec<Cow<'a, str>>>,
    #[serde(default, borrow)]
    unit: Option<Cow<'a, str>>,
    #[serde(default, borrow)]
    result: Option<Piece<'a>>,
    #[serde(default, borrow)]
    value: Option<Element<'a>>,
}

#[derive(Deserialize)]
struct Piece<'a> {
    #[serde(default, borrow)]
    state: Option<Cow<'a, str>>,
    #[serde(default, borrow)]
    reason: Option<Cow<'a, str>>,
}

/// A vector element's `value`: its state and reason (an `AXIS_KEY`'s is not an object and states nothing).
#[derive(Deserialize)]
#[serde(untagged)]
enum Element<'a> {
    Piece(#[serde(borrow)] Piece<'a>),
    Other(serde::de::IgnoredAny),
}

fn is_date(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() == 10 && b[4] == b'-' && b[7] == b'-' && b.iter().enumerate().all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit())
}

/// The grain of a withheld piece in the group labelled `labels`, of unit `unit`, stating `reason` on `day`.
fn grain(labels: &[String], unit: &str, reason: &str, day: &str, cell: bool) -> &'static str {
    if unit.starts_with("provider_iv") {
        return AXIS_PRIVATE;
    }
    if let Some((_, relation, _)) = EXPIRY_FACTS.iter().find(|(r, _, _)| *r == reason) {
        let shown = labels.iter().filter(|l| is_date(l)).any(|expiry| match relation {
            Expiry::Before => expiry.as_str() < day,
            Expiry::On => expiry.as_str() == day,
        });
        if shown {
            return AXIS_EXPIRY;
        }
    }
    if cell { AXIS_CELL } else { AXIS }
}

/// The withholdings a product stream (its events, one JSON object a line, as the engine wrote them) states for a reading
/// of `day`, counted by (grain, reason).
pub fn statements(events: impl Read, day: &str) -> Result<BTreeMap<(&'static str, String), i64>, String> {
    let mut out: BTreeMap<(&'static str, String), i64> = BTreeMap::new();
    let (mut labels, mut unit): (Vec<String>, String) = (Vec::new(), String::new());
    let mut lines = BufReader::with_capacity(1 << 20, events);
    let mut line = Vec::new();
    let mut n = 0usize;
    loop {
        line.clear();
        if lines.read_until(b'\n', &mut line).map_err(|e| format!("the product stream does not read: {e}"))? == 0 {
            break;
        }
        n += 1;
        if line.iter().all(u8::is_ascii_whitespace) {
            continue;
        }
        let e: Event = serde_json::from_slice(&line).map_err(|e| format!("the product stream's event {n} is not one: {e}"))?;
        let (piece, cell) = match e.kind.as_ref() {
            "BEGIN" => {
                labels = e.labels.unwrap_or_default().into_iter().map(Cow::into_owned).collect();
                continue;
            }
            "VECTOR_BEGIN" => {
                unit = e.unit.map(Cow::into_owned).unwrap_or_default();
                continue;
            }
            "COORDINATE" => (e.result, false),
            "VECTOR_ELEMENT" => (
                match e.value {
                    Some(Element::Piece(p)) => Some(p),
                    _ => None,
                },
                true,
            ),
            _ => continue,
        };
        let Some(Piece { state, reason: Some(reason) }) = piece else { continue };
        if state.as_deref() == Some("SUPPORTED") {
            continue;
        }
        let of_unit = if cell { unit.as_str() } else { e.unit.as_deref().unwrap_or("") };
        *out.entry((grain(&labels, of_unit, &reason, day, cell), reason.into_owned())).or_default() += 1;
    }
    Ok(out)
}

fn db(e: tokio_postgres::Error) -> String {
    e.as_db_error().map_or_else(|| e.to_string(), |d| d.message().to_owned())
}

/// Counts the product streams of `revisions` into `core.stream_tally`, one row per (revision, measurement, object, grain,
/// reason), in the caller's transaction (the watch's count, `runview::count_uncounted`, with the bodies'). The streams
/// are read one row at a time (a day's M0-GAMMA streams are about 76 MB gzipped, 480 MB of events), never all at once.
pub async fn count(c: &impl tokio_postgres::GenericClient, revisions: &[i64]) -> Result<(), String> {
    use futures_util::TryStreamExt;
    let rows = c
        .query_raw(
            "SELECT revision_id, measurement_id, object_id, represented_date::text, events_gzip FROM vyreon.measurement_stream WHERE revision_id = ANY($1)",
            [&revisions as &(dyn tokio_postgres::types::ToSql + Sync)],
        )
        .await
        .map_err(db)?;
    futures_util::pin_mut!(rows);
    let (mut rev, mut m, mut o, mut g, mut r, mut n): (Vec<i64>, Vec<String>, Vec<String>, Vec<&str>, Vec<String>, Vec<i32>) = Default::default();
    while let Some(row) = rows.try_next().await.map_err(db)? {
        let (revision, measurement, object, day, gzip): (i64, String, String, String, &[u8]) = (row.get(0), row.get(1), row.get(2), row.get(3), row.get(4));
        let said = statements(flate2::read::GzDecoder::new(gzip), &day).map_err(|e| format!("{measurement} {object} {day} (revision {revision}): {e}"))?;
        for ((grain, reason), count) in said {
            rev.push(revision);
            m.push(measurement.clone());
            o.push(object.clone());
            g.push(grain);
            r.push(reason);
            n.push(i32::try_from(count).map_err(|_| format!("{measurement} {object} {day}: {count} pieces"))?);
        }
    }
    if !rev.is_empty() {
        c.execute(
            "INSERT INTO core.stream_tally (revision_id, measurement_id, object_id, grain, reason, n)
             SELECT * FROM unnest($1::bigint[], $2::text[], $3::text[], $4::text[], $5::text[], $6::int[])",
            &[&rev, &m, &o, &g, &r, &n],
        )
        .await
        .map_err(db)?;
    }
    Ok(())
}
