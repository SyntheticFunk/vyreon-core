//! C-216 (fix list X67; engine D-740, owner 2026-11-18: "an image's differences are explained: float noise (about 1e-12)
//! is reported, anything larger is tied to a decision, no state changes silently, a changed flag is explained"): two
//! images' published values compared. An image is an engine build (`core.engine_build`, the worker image's binary
//! identity); its published values on a day are its latest revision of each layer of the day, PUBLISHED or SUPERSEDED (the
//! canary's reading, `coverage::Revisions::OfBuild`), every slot's body and product stream. The census's "every value that
//! moved explained" runs on it (plan 6.1, 6.5).
//!
//! Each reading (a measurement of an object) is flattened into its leaves by path, and the two images' leaves compared:
//! * a number (a JSON number, or the engine's 16-hex-digit IEEE 754 bit pattern) the same, within float noise
//!   (|a − b| ≤ 1e-12 · max(1, |a|, |b|): reported with the largest such difference), or MOVED;
//! * any other leaf (a state, a reason, a flag, a unit, a date) the same or CHANGED; a leaf in one image only ADDED or
//!   REMOVED;
//! * provenance is not a value and is not compared: digests and ids (a key ending `sha256`, `_id`, `_ids`, or `id`, a
//!   string holding a run of 16 or more hex digits that is not a bit pattern alone), times of capture (a string starting
//!   with a date and `T`), and the labels of the method (`method_version`, `science_version`, `schema`), which the
//!   reading's own label pair states once.
//!
//! A reading that moved, changed or reshaped is tied to the decisions its label change names: the decision ids written
//! into the new method or science version and not in the old (`…@4-D-572`), and every decision whose entry in the given
//! records names the new method version, or a part of a composite one that changed, exactly. A measurement with differences and no such decision is UNEXPLAINED
//! unless the explanations file ties it (`[{"measurement": "VS-Q01", "decision": "D-575", "why": "…"}]`: a value that
//! moved because its inputs did, with its method unchanged), each decision checked to exist in the records. The command
//! fails while any is unexplained. Product streams are compared event by event under their groups' labels (a coordinate
//! by its id, a vector element by its role and axis key); one whose events' digest is the same is not read.
use flate2::read::GzDecoder;
use serde::Deserialize;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::io::{BufRead, BufReader};
use tokio_postgres::GenericClient;

/// Float noise (D-740: "about 1e-12"), relative to the larger magnitude, absolute below 1.
pub const NOISE: f64 = 1e-12;

#[derive(Debug, Clone, PartialEq)]
pub enum Leaf {
    Number(f64),
    Label(String),
}

fn hex(c: u8) -> bool {
    c.is_ascii_digit() || (b'a'..=b'f').contains(&c)
}

fn is_date(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() == 10 && b[4] == b'-' && b[7] == b'-' && b.iter().enumerate().all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit())
}

fn provenance_key(key: &str) -> bool {
    key.ends_with("sha256") || key.ends_with("_id") || key.ends_with("_ids") || key == "id" || matches!(key, "method_version" | "science_version" | "schema")
}

/// A leaf of `key`, or None for provenance.
fn leaf(key: &str, v: &Value) -> Option<Leaf> {
    if provenance_key(key) {
        return None;
    }
    Some(match v {
        Value::Number(n) => Leaf::Number(n.as_f64()?),
        Value::String(s) => {
            let b = s.as_bytes();
            if b.len() == 16 && b.iter().all(|&c| hex(c)) {
                return Some(Leaf::Number(f64::from_bits(u64::from_str_radix(s, 16).ok()?)));
            }
            if b.len() > 10 && b[10] == b'T' && is_date(&s[..10]) {
                return None;
            }
            let mut run = 0;
            for &c in b {
                run = if hex(c) { run + 1 } else { 0 };
                if run >= 16 {
                    return None;
                }
            }
            Leaf::Label(s.clone())
        }
        other => Leaf::Label(other.to_string()),
    })
}

/// A body's leaves by path.
pub fn flatten(v: &Value) -> BTreeMap<String, Leaf> {
    fn walk(v: &Value, path: &mut String, key: &str, out: &mut BTreeMap<String, Leaf>) {
        match v {
            Value::Object(m) => {
                for (k, x) in m {
                    let n = path.len();
                    path.push('/');
                    path.push_str(k);
                    walk(x, path, k, out);
                    path.truncate(n);
                }
            }
            Value::Array(a) => {
                for (i, x) in a.iter().enumerate() {
                    let n = path.len();
                    path.push('/');
                    path.push_str(&i.to_string());
                    walk(x, path, key, out);
                    path.truncate(n);
                }
            }
            _ => {
                if let Some(l) = leaf(key, v) {
                    out.insert(path.clone(), l);
                }
            }
        }
    }
    let mut out = BTreeMap::new();
    walk(v, &mut String::new(), "", &mut out);
    out
}

#[derive(Deserialize)]
struct Event {
    kind: String,
    #[serde(default)]
    labels: Option<Vec<String>>,
    #[serde(default)]
    coordinate_id: Option<String>,
    #[serde(default)]
    role_id: Option<String>,
    #[serde(default)]
    key: Option<Vec<Value>>,
    #[serde(flatten)]
    rest: serde_json::Map<String, Value>,
}

/// A product stream's leaves by path (its events, gzip-compressed JSON lines): a group by its labels, a coordinate by its
/// id, a vector element by its role and the axis key before it (else its index), anything else by its kind.
pub fn flatten_stream(gzip: &[u8]) -> Result<BTreeMap<String, Leaf>, String> {
    let (mut out, mut used) = (BTreeMap::new(), std::collections::HashSet::new());
    let (mut group, mut role, mut key, mut index) = (String::new(), String::new(), None::<String>, 0usize);
    for line in BufReader::new(GzDecoder::new(gzip)).lines() {
        let line = line.map_err(|e| format!("a stream's events: {e}"))?;
        let e: Event = serde_json::from_str(&line).map_err(|e| format!("a stream's event: {e}"))?;
        let at = match e.kind.as_str() {
            "BEGIN" => {
                group = e.labels.unwrap_or_default().join("/");
                format!("{group}/BEGIN")
            }
            "COORDINATE" => format!("{group}/{}", e.coordinate_id.unwrap_or_default()),
            "VECTOR_BEGIN" => {
                (role, key, index) = (e.role_id.unwrap_or_default(), None, 0);
                format!("{group}/{role}")
            }
            "AXIS_KEY" => {
                key = e.key.map(|k| k.iter().map(|x| x.as_str().map_or_else(|| x.to_string(), String::from)).collect::<Vec<_>>().join(","));
                continue;
            }
            "VECTOR_ELEMENT" => {
                index += 1;
                format!("{group}/{role}/{}", key.take().unwrap_or_else(|| (index - 1).to_string()))
            }
            other => format!("{group}/{other}"),
        };
        let mut at = at;
        while !used.insert(at.clone()) {
            at.push('+');
        }
        for (path, l) in flatten(&Value::Object(e.rest)) {
            out.insert(format!("{at}{path}"), l);
        }
    }
    Ok(out)
}

/// What two images' leaves of one reading, or of many, show.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Counts {
    pub readings: u64,
    pub same: u64,
    pub noise: u64,
    pub largest_noise: f64,
    pub moved: u64,
    pub changed: u64,
    pub added: u64,
    pub removed: u64,
    /// The first difference seen: `object path: a -> b`.
    pub example: Option<String>,
}

impl Counts {
    pub fn differs(&self) -> bool {
        self.moved + self.changed + self.added + self.removed > 0
    }

    fn add(&mut self, o: &Counts) {
        self.readings += o.readings;
        self.same += o.same;
        self.noise += o.noise;
        self.largest_noise = self.largest_noise.max(o.largest_noise);
        self.moved += o.moved;
        self.changed += o.changed;
        self.added += o.added;
        self.removed += o.removed;
        if self.example.is_none() {
            self.example.clone_from(&o.example);
        }
    }
}

fn show(l: Option<&Leaf>) -> String {
    match l {
        None => "(none)".into(),
        Some(Leaf::Number(x)) => format!("{x}"),
        Some(Leaf::Label(s)) => s.clone(),
    }
}

/// Compares one reading's leaves in the two images.
pub fn compare(object: &str, a: &BTreeMap<String, Leaf>, b: &BTreeMap<String, Leaf>) -> Counts {
    let mut c = Counts { readings: 1, ..Counts::default() };
    let paths: BTreeSet<&String> = a.keys().chain(b.keys()).collect();
    for p in paths {
        let (x, y) = (a.get(p), b.get(p));
        let differs = match (x, y) {
            (Some(Leaf::Number(x)), Some(Leaf::Number(y))) => {
                let d = (x - y).abs();
                if x.to_bits() == y.to_bits() || x == y || (x.is_nan() && y.is_nan()) {
                    c.same += 1;
                    false
                } else if d <= NOISE * x.abs().max(y.abs()).max(1.0) {
                    c.noise += 1;
                    c.largest_noise = c.largest_noise.max(d / x.abs().max(y.abs()).max(1.0));
                    false
                } else {
                    c.moved += 1;
                    true
                }
            }
            (Some(x), Some(y)) if x == y => {
                c.same += 1;
                false
            }
            (Some(_), Some(_)) => {
                c.changed += 1;
                true
            }
            (None, _) => {
                c.added += 1;
                true
            }
            (_, None) => {
                c.removed += 1;
                true
            }
        };
        if differs && c.example.is_none() {
            c.example = Some(format!("{object} {p}: {} -> {}", show(x), show(y)));
        }
    }
    c
}

/// The decision records (`## D-NNN …` or `## C-NNN …` entries): each id with its entry's text.
pub struct Decisions(Vec<(String, String)>);

fn decision_ids(text: &str, prefix: char) -> BTreeSet<String> {
    let b = text.as_bytes();
    let mut ids = BTreeSet::new();
    for i in 0..b.len().saturating_sub(2) {
        if b[i] == prefix as u8 && b[i + 1] == b'-' && (i == 0 || !b[i - 1].is_ascii_alphanumeric()) {
            let digits: String = text[i + 2..].chars().take_while(char::is_ascii_digit).collect();
            if !digits.is_empty() {
                ids.insert(format!("{prefix}-{digits}"));
            }
        }
    }
    ids
}

impl Decisions {
    pub fn parse(texts: &[String]) -> Decisions {
        let mut out = Vec::new();
        for text in texts {
            for entry in text.split("\n## ").skip(1) {
                let id: String = entry.chars().take_while(|c| *c != ' ' && *c != '\n').collect();
                if (id.starts_with("D-") || id.starts_with("C-")) && id[2..].chars().all(|c| c.is_ascii_digit()) && id.len() > 2 {
                    out.push((id, entry.to_owned()));
                }
            }
        }
        Decisions(out)
    }

    pub fn has(&self, id: &str) -> bool {
        self.0.iter().any(|(d, _)| d == id)
    }

    /// The decisions a label change names: ids new in the label, and entries naming the new method version whole.
    pub fn tie(&self, old: &[&str], new: &[&str]) -> BTreeSet<String> {
        let before: BTreeSet<String> = old.iter().flat_map(|l| decision_ids(l, 'D')).collect();
        let mut ids: BTreeSet<String> = new.iter().flat_map(|l| decision_ids(l, 'D')).filter(|d| !before.contains(d)).collect();
        // a composite method version (`DLM-PCR-OI@1.0.0+DLM-LEVEL-HISTORY@4.0.0`) by each part that changed
        let was: BTreeSet<&str> = old.first().map(|l| l.split('+').collect()).unwrap_or_default();
        for label in new.first().map(|l| l.split('+').filter(|p| !was.contains(p)).collect::<Vec<_>>()).unwrap_or_default() {
            for (id, text) in &self.0 {
                let mut from = 0;
                while let Some(i) = text[from..].find(label) {
                    let end = from + i + label.len();
                    if !text[end..].starts_with(|c: char| c.is_ascii_alphanumeric() || matches!(c, '.' | '@' | '-' | '_')) {
                        ids.insert(id.clone());
                        break;
                    }
                    from = end;
                }
            }
        }
        ids
    }
}

/// The explanations file: a measurement's moved values tied by hand to a decision.
#[derive(Debug, Clone, Deserialize)]
pub struct Explanation {
    pub measurement: String,
    pub decision: String,
    pub why: String,
}

/// One measurement of one layer over the days compared.
#[derive(Debug, Clone, Default)]
pub struct Line {
    pub counts: Counts,
    /// The method versions of the two images (the first seen when they vary).
    pub labels: (String, String),
    pub decisions: BTreeSet<String>,
    pub why: Vec<String>,
}

impl Line {
    pub fn unexplained(&self) -> bool {
        self.counts.differs() && self.decisions.is_empty()
    }
}

/// The comparison: by (layer, measurement).
#[derive(Debug, Default)]
pub struct Report {
    pub a: String,
    pub b: String,
    pub days: Vec<String>,
    pub lines: BTreeMap<(String, String), Line>,
    /// A day either image did not publish a layer of: (day, layer, which image lacks it).
    pub missing: Vec<(String, String, String)>,
}

impl Report {
    pub fn unexplained(&self) -> Vec<&(String, String)> {
        self.lines.iter().filter(|(_, l)| l.unexplained()).map(|(k, _)| k).collect()
    }

    pub fn text(&self) -> String {
        let mut s = format!("image {} -> {} on {}\n", self.a, self.b, self.days.join(" "));
        for (day, layer, lacks) in &self.missing {
            s += &format!("{day} {layer}: not published by {lacks}\n");
        }
        let mut total = Counts::default();
        for ((layer, m), l) in &self.lines {
            total.add(&l.counts);
            let c = &l.counts;
            let label = if l.labels.0 == l.labels.1 { l.labels.1.clone() } else { format!("{} -> {}", l.labels.0, l.labels.1) };
            let verdict = if !c.differs() {
                "unchanged".to_owned()
            } else if l.decisions.is_empty() {
                format!("UNEXPLAINED (e.g. {})", c.example.as_deref().unwrap_or(""))
            } else {
                format!("tied to {}{}", l.decisions.iter().cloned().collect::<Vec<_>>().join(", "), l.why.iter().map(|w| format!("; {w}")).collect::<String>())
            };
            s += &format!(
                "{layer}\t{m}\t{label}\t{} readings\t{} same, {} noise (largest {:.1e}), {} moved, {} changed, {} added, {} removed\t{verdict}\n",
                c.readings, c.same, c.noise, c.largest_noise, c.moved, c.changed, c.added, c.removed
            );
        }
        s += &format!(
            "total: {} readings, {} leaves the same, {} float noise (largest {:.1e}), {} moved, {} changed, {} added, {} removed; {} measurements unexplained\n",
            total.readings, total.same, total.noise, total.largest_noise, total.moved, total.changed, total.added, total.removed, self.unexplained().len()
        );
        s
    }
}

fn db(e: tokio_postgres::Error) -> String {
    e.as_db_error().map_or_else(|| e.to_string(), |d| d.message().to_owned())
}

/// The latest revision of each layer of `day` an image published (PUBLISHED or SUPERSEDED), by layer.
async fn revisions(c: &impl GenericClient, profile: &str, build: &str, day: &str) -> Result<BTreeMap<String, i64>, String> {
    let rows = c
        .query(
            "SELECT DISTINCT ON (2) revision_id, CASE WHEN base_revision IS NULL THEN 'base' WHEN day_local THEN 'day-local' ELSE 'history' END
             FROM vyreon.day_revision WHERE profile_id = $1 AND engine_build = $2 AND represented_date = $3::text::date AND state IN ('PUBLISHED', 'SUPERSEDED')
             ORDER BY 2, revision_id DESC",
            &[&profile, &build, &day],
        )
        .await
        .map_err(db)?;
    Ok(rows.iter().map(|r| (r.get::<_, String>(1), r.get::<_, i64>(0))).collect())
}

/// One image's readings of a revision: object -> (method version, science version, body, stream events' digest).
type Readings = BTreeMap<(String, String), (String, String, String, Option<String>)>;

async fn readings(c: &impl GenericClient, revision: i64, day: &str) -> Result<Readings, String> {
    let rows = c
        .query(
            "SELECT m.measurement_id, m.object_id, m.method_version, m.science_version, m.body_text, s.events_sha256
             FROM vyreon.measurement m LEFT JOIN vyreon.measurement_stream s USING (revision_id, measurement_id, object_id, represented_date)
             WHERE m.revision_id = $1 AND m.represented_date = $2::text::date",
            &[&revision, &day],
        )
        .await
        .map_err(db)?;
    Ok(rows.iter().map(|r| ((r.get(0), r.get(1)), (r.get(2), r.get(3), r.get(4), r.get(5)))).collect())
}

async fn stream(c: &impl GenericClient, revision: i64, day: &str, measurement: &str, object: &str) -> Result<BTreeMap<String, Leaf>, String> {
    let gzip: Vec<u8> = c
        .query_one(
            "SELECT events_gzip FROM vyreon.measurement_stream WHERE revision_id = $1 AND represented_date = $2::text::date AND measurement_id = $3 AND object_id = $4",
            &[&revision, &day, &measurement, &object],
        )
        .await
        .map_err(db)?
        .get(0);
    flatten_stream(&gzip)
}

/// Compares image `a`'s published values with image `b`'s on `days`.
pub async fn diff(c: &impl GenericClient, profile: &str, a: &str, b: &str, days: &[String], decisions: &Decisions, explained: &[Explanation]) -> Result<Report, String> {
    for e in explained {
        if !decisions.has(&e.decision) {
            return Err(format!("the explanation of {} names {}, which no record given holds", e.measurement, e.decision));
        }
    }
    let mut report = Report { a: a.into(), b: b.into(), days: days.to_vec(), ..Report::default() };
    for day in days {
        let (ra, rb) = (revisions(c, profile, a, day).await?, revisions(c, profile, b, day).await?);
        for layer in ra.keys().chain(rb.keys()).collect::<BTreeSet<_>>() {
            let (Some(&x), Some(&y)) = (ra.get(layer), rb.get(layer)) else {
                report.missing.push((day.clone(), layer.clone(), if ra.contains_key(layer) { b.into() } else { a.into() }));
                continue;
            };
            let (xa, xb) = (readings(c, x, day).await?, readings(c, y, day).await?);
            for key in xa.keys().chain(xb.keys()).collect::<BTreeSet<_>>() {
                let (m, object) = key;
                let line = report.lines.entry((layer.clone(), m.clone())).or_default();
                let empty = (String::new(), String::new(), "{}".to_owned(), None);
                let (pa, pb) = (xa.get(key).unwrap_or(&empty), xb.get(key).unwrap_or(&empty));
                if line.labels == Default::default() {
                    line.labels = (pa.0.clone(), pb.0.clone());
                }
                let parse = |t: &str| serde_json::from_str::<Value>(t).map(|v| flatten(&v)).map_err(|e| format!("{day} {m} {object}: {e}"));
                let mut counts = compare(object, &parse(&pa.2)?, &parse(&pb.2)?);
                if !xa.contains_key(key) || !xb.contains_key(key) {
                    counts.example.get_or_insert_with(|| format!("{object}: published by one image only"));
                }
                if pa.3 != pb.3 {
                    let sa = if pa.3.is_some() { stream(c, x, day, m, object).await? } else { BTreeMap::new() };
                    let sb = if pb.3.is_some() { stream(c, y, day, m, object).await? } else { BTreeMap::new() };
                    let mut s = compare(object, &sa, &sb);
                    s.readings = 0;
                    counts.add(&s);
                }
                if counts.differs() {
                    line.decisions.extend(decisions.tie(&[&pa.0, &pa.1], &[&pb.0, &pb.1]));
                }
                line.counts.add(&counts);
            }
        }
    }
    for ((_, m), line) in report.lines.iter_mut() {
        if line.counts.differs() {
            for e in explained.iter().filter(|e| &e.measurement == m) {
                line.decisions.insert(e.decision.clone());
                line.why.push(format!("{}: {}", e.decision, e.why));
            }
        }
    }
    Ok(report)
}
