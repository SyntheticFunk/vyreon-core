//! C-118 (plan line 5.5; engine D-575 4.10.6): the option adjustments workers discovered, kept and served back in every
//! claim, in the engine's contract: `{SYM: [{ex_date, kind: split|shift|root, n | strike_offset | root, first_seen,
//! source: "provider split ratio"|"chain"}]}`; C-210 (E28b-1, engine D-790): a root with `shares` and `cash` where its
//! quotes confirmed its terms. Core checks the form and keeps the earliest sighting; it judges nothing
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
    /// C-210: an adjusted root's deliverable (shares, cash per contract), where its quotes confirmed it.
    pub terms: Option<(f64, f64)>,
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
            // C-123 (release audit 2026-11-30, core.agy 8.2): a figure stated but not what it must be (a number above 0, a
            // root not empty) is refused, never read as absent (a split stating strike_offset -1 passed as a split)
            let stated = |k: &str| e.get(k).is_some_and(|v| !v.is_null());
            if (stated("n") && positive("n").is_none()) || (stated("strike_offset") && positive("strike_offset").is_none()) || (stated("root") && s("root").is_none_or(|r| r.is_empty())) {
                return Err(format!("{asset} {ex_date}: n and strike_offset are numbers above 0 and root a name, where stated"));
            }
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
            // C-210: a root's terms, both or neither: shares above 0, cash 0 or more
            let terms = match (e.get("shares").filter(|v| !v.is_null()), e.get("cash").filter(|v| !v.is_null())) {
                (None, None) => None,
                (Some(n), Some(c)) if kind == "root" => match (n.as_f64().filter(|x| x.is_finite() && *x > 0.0), c.as_f64().filter(|x| x.is_finite() && *x >= 0.0)) {
                    (Some(n), Some(c)) => Some((n, c)),
                    _ => return Err(format!("{asset} {ex_date}: a root's shares are a number above 0 and its cash a number 0 or more")),
                },
                _ => return Err(format!("{asset} {ex_date}: only a root states terms, shares and cash both")),
            };
            out.push(Discovery { asset_key: asset.clone(), ex_date, kind, n, strike_offset, root, terms, first_seen, source });
        }
    }
    Ok(out)
}

/// Keeps `found` under `lease`: a new one is stored; one already kept with the same figure takes the earlier
/// `first_seen` (C-210: and a root's terms where it had none, stated terms being part of the figure). C-123 (release audit 2026-11-30, core R6, core.agy 8.1): one already kept with another figure is left as
/// it was and the report is kept in `core.adjustment_conflict`, which the watch says (`conflicts_found`). Returns how
/// many were new.
pub async fn keep(c: &impl GenericClient, lease: i64, found: &[Discovery]) -> Result<u64, String> {
    let mut new = 0;
    for d in found {
        let row = c
            .query_opt(
                "INSERT INTO core.adjustment_discovered (asset_key, ex_date, kind, n, strike_offset, root, first_seen, source, lease_id, shares, cash)
                 VALUES ($1, $2::text::date, $3, $4, $5, $6, $7::text::date, $8, $9, $10, $11)
                 ON CONFLICT (asset_key, ex_date, kind) DO UPDATE SET first_seen = LEAST(core.adjustment_discovered.first_seen, EXCLUDED.first_seen),
                   shares = COALESCE(core.adjustment_discovered.shares, EXCLUDED.shares), cash = COALESCE(core.adjustment_discovered.cash, EXCLUDED.cash)
                 WHERE core.adjustment_discovered.n IS NOT DISTINCT FROM EXCLUDED.n
                   AND core.adjustment_discovered.strike_offset IS NOT DISTINCT FROM EXCLUDED.strike_offset
                   AND core.adjustment_discovered.root IS NOT DISTINCT FROM EXCLUDED.root
                   AND (core.adjustment_discovered.shares IS NULL OR EXCLUDED.shares IS NULL
                        OR (core.adjustment_discovered.shares = EXCLUDED.shares AND core.adjustment_discovered.cash = EXCLUDED.cash))
                 RETURNING xmax = 0",
                &[&d.asset_key, &d.ex_date, &d.kind, &d.n, &d.strike_offset, &d.root, &d.first_seen, &d.source, &lease, &d.terms.map(|t| t.0), &d.terms.map(|t| t.1)],
            )
            .await
            .map_err(db)?;
        match row {
            Some(r) if r.get::<_, bool>(0) => new += 1,
            Some(_) => {}
            None => {
                c.execute(
                    "INSERT INTO core.adjustment_conflict (asset_key, ex_date, kind, n, strike_offset, root, first_seen, source, lease_id, shares, cash)
                     VALUES ($1, $2::text::date, $3, $4, $5, $6, $7::text::date, $8, $9, $10, $11)",
                    &[&d.asset_key, &d.ex_date, &d.kind, &d.n, &d.strike_offset, &d.root, &d.first_seen, &d.source, &lease, &d.terms.map(|t| t.0), &d.terms.map(|t| t.1)],
                )
                .await
                .map_err(db)?;
            }
        }
    }
    Ok(new)
}

/// The figure of a discovery as a line says it.
fn figure(n: Option<f64>, strike_offset: Option<f64>, root: Option<String>, shares: Option<f64>, cash: Option<f64>) -> String {
    match (n, strike_offset, root) {
        (Some(n), _, _) => format!("n {n}"),
        (_, Some(o), _) => format!("strike offset {o}"),
        (_, _, Some(r)) => match (shares, cash) {
            (Some(s), Some(c)) => format!("root {r} ({s} shares + {c} cash)"),
            _ => format!("root {r}"),
        },
        _ => "no figure".to_owned(),
    }
}

/// C-123: ADJUSTMENT_CONFLICT for each kept discovery of `profile`'s members another report gave another figure.
pub async fn conflicts_found(c: &impl GenericClient, profile: &str) -> Result<Vec<crate::watch::Found>, String> {
    let rows = c
        .query(
            "SELECT d.asset_key, d.ex_date::text, d.kind, d.n, d.strike_offset, d.root, d.first_seen::text, d.lease_id,
                    x.n, x.strike_offset, x.root, x.first_seen::text, x.lease_id, d.shares, d.cash, x.shares, x.cash
             FROM core.adjustment_conflict x JOIN core.adjustment_discovered d USING (asset_key, ex_date, kind)
             JOIN core.member m ON m.asset_key = d.asset_key AND m.profile_id = $1
             ORDER BY 1, 2, 3, x.reported_at",
            &[&profile],
        )
        .await
        .map_err(db)?;
    let mut found: Vec<crate::watch::Found> = Vec::new();
    for r in &rows {
        let (asset, ex, kind): (String, String, String) = (r.get(0), r.get(1), r.get(2));
        let key = format!("{asset} {ex} {kind}");
        let other = format!("{} (first seen {}, lease {})", figure(r.get(8), r.get(9), r.get(10), r.get(15), r.get(16)), r.get::<_, String>(11), r.get::<_, i64>(12));
        if let Some(f) = found.iter_mut().find(|f| f.key == key) {
            f.summary.push_str(&format!("; and {other}"));
            continue;
        }
        found.push(crate::watch::Found {
            kind: "ADJUSTMENT_CONFLICT",
            key,
            summary: format!(
                "Option adjustment of {asset} on {ex} ({kind}) reported two ways: kept {} (first seen {}, lease {}); also reported {other}",
                figure(r.get(3), r.get(4), r.get(5), r.get(13), r.get(14)),
                r.get::<_, String>(6),
                r.get::<_, i64>(7)
            ),
            command: format!("psql: SELECT * FROM core.adjustment_conflict WHERE asset_key = '{asset}'"),
            detail: None,
        });
    }
    Ok(found)
}

/// The kept discoveries of `profile`'s members, in the engine's contract (`{}` when none).
pub async fn for_profile(c: &impl GenericClient, profile: &str) -> Result<Value, String> {
    let rows = c
        .query(
            "SELECT d.asset_key, d.ex_date::text, d.kind, d.n, d.strike_offset, d.root, d.first_seen::text, d.source, d.shares, d.cash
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
        if let (Some(shares), Some(cash)) = (r.get::<_, Option<f64>>(8), r.get::<_, Option<f64>>(9)) {
            e["shares"] = json!(shares);
            e["cash"] = json!(cash);
        }
        out.entry(r.get::<_, String>(0)).or_insert_with(|| json!([])).as_array_mut().expect("a list").push(e);
    }
    Ok(Value::Object(out))
}
