//! C-118 (plan line 5.5; engine D-575 4.10.6): the option adjustments workers discovered, kept and served back in every
//! claim, in the engine's contract: `{SYM: [{ex_date, kind: split|shift|root, n | strike_offset | root, first_seen,
//! source: "provider split ratio"|"chain"}]}`. Core checks the form and keeps the earliest sighting; it judges nothing
//! else (the engine's record is the measurement: the ratio from the provider's bar, the shift and root from the chain).
use serde_json::{Map, Value, json};
use tokio_postgres::GenericClient;

fn db(e: tokio_postgres::Error) -> String {
    e.as_db_error().map_or_else(|| e.to_string(), |d| d.message().to_owned())
}

/// One discovery, checked.
#[derive(Debug, Clone, PartialEq)]
pub struct Discovery {
    pub asset_key: String,
    pub ex_date: String,
    pub kind: String,
    pub n: Option<f64>,
    pub strike_offset: Option<f64>,
    pub root: Option<String>,
    pub first_seen: String,
    pub source: String,
}

/// The discoveries of a worker's report, checked: each kind with exactly its own figure, dates written YYYY-MM-DD,
/// first seen on or after the ex-date, a source the engine names, the asset a member of `members`.
pub fn parse(report: &Value, members: &[String]) -> Result<Vec<Discovery>, String> {
    let assets = report.as_object().ok_or("a report of discoveries is an object of assets")?;
    let mut out = Vec::new();
    for (asset, list) in assets {
        if !members.contains(asset) {
            return Err(format!("{asset} is no member of the lease's profile"));
        }
        for e in list.as_array().ok_or_else(|| format!("{asset}: a list of discoveries"))? {
            let s = |k: &str| e[k].as_str().map(str::to_owned);
            let (Some(ex_date), Some(kind), Some(first_seen), Some(source)) = (s("ex_date"), s("kind"), s("first_seen"), s("source")) else {
                return Err(format!("{asset}: a discovery states ex_date, kind, first_seen and source"));
            };
            if !core_contract::is_date(&ex_date) || !core_contract::is_date(&first_seen) || first_seen < ex_date {
                return Err(format!("{asset} {ex_date}: dates YYYY-MM-DD, first seen on or after the ex-date"));
            }
            if source != "provider split ratio" && source != "chain" {
                return Err(format!("{asset} {ex_date}: source is \"provider split ratio\" or \"chain\", not {source}"));
            }
            let positive = |k: &str| e[k].as_f64().filter(|x| x.is_finite() && *x > 0.0);
            let (n, strike_offset, root) = (positive("n"), positive("strike_offset"), s("root").filter(|r| !r.is_empty()));
            let ok = match kind.as_str() {
                "split" => n.is_some() && strike_offset.is_none() && root.is_none(),
                "shift" => strike_offset.is_some() && n.is_none() && root.is_none(),
                "root" => root.is_some() && n.is_none() && strike_offset.is_none(),
                _ => false,
            };
            if !ok {
                return Err(format!("{asset} {ex_date}: kind {kind} states exactly its own figure (split: n; shift: strike_offset; root: root)"));
            }
            out.push(Discovery { asset_key: asset.clone(), ex_date, kind, n, strike_offset, root, first_seen, source });
        }
    }
    Ok(out)
}

/// Keeps `found` under `lease`: a new one is stored; one already kept keeps its figures and takes the earlier
/// `first_seen`. Returns how many were new.
pub async fn keep(c: &impl GenericClient, lease: i64, found: &[Discovery]) -> Result<u64, String> {
    let mut new = 0;
    for d in found {
        let row = c
            .query_one(
                "INSERT INTO core.adjustment_discovered (asset_key, ex_date, kind, n, strike_offset, root, first_seen, source, lease_id)
                 VALUES ($1, $2::text::date, $3, $4, $5, $6, $7::text::date, $8, $9)
                 ON CONFLICT (asset_key, ex_date, kind) DO UPDATE SET first_seen = LEAST(core.adjustment_discovered.first_seen, EXCLUDED.first_seen)
                 RETURNING xmax = 0",
                &[&d.asset_key, &d.ex_date, &d.kind, &d.n, &d.strike_offset, &d.root, &d.first_seen, &d.source, &lease],
            )
            .await
            .map_err(db)?;
        if row.get::<_, bool>(0) {
            new += 1;
        }
    }
    Ok(new)
}

/// The kept discoveries of `profile`'s members, in the engine's contract (`{}` when none).
pub async fn for_profile(c: &impl GenericClient, profile: &str) -> Result<Value, String> {
    let rows = c
        .query(
            "SELECT d.asset_key, d.ex_date::text, d.kind, d.n, d.strike_offset, d.root, d.first_seen::text, d.source
             FROM core.adjustment_discovered d JOIN core.member m ON m.asset_key = d.asset_key AND m.profile_id = $1
             ORDER BY m.ordinal, d.ex_date, d.kind",
            &[&profile],
        )
        .await
        .map_err(db)?;
    let mut out = Map::new();
    for r in &rows {
        let mut e = json!({"ex_date": r.get::<_, String>(1), "kind": r.get::<_, String>(2), "first_seen": r.get::<_, String>(6), "source": r.get::<_, String>(7)});
        if let Some(n) = r.get::<_, Option<f64>>(3) {
            e["n"] = json!(n);
        }
        if let Some(o) = r.get::<_, Option<f64>>(4) {
            e["strike_offset"] = json!(o);
        }
        if let Some(root) = r.get::<_, Option<String>>(5) {
            e["root"] = json!(root);
        }
        out.entry(r.get::<_, String>(0)).or_insert_with(|| json!([])).as_array_mut().expect("a list").push(e);
    }
    Ok(Value::Object(out))
}
