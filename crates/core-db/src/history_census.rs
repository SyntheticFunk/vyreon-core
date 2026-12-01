//! C-106 (engine D-572, plan line 4.7.2; settlement H12): the census class of a history reading with nothing
//! eligible. A history statistic (a level percentile against its own 126 or 252 sessions, the 21-session prior
//! mean of DLM-OPTIONS-VOLUME, a robust z over 63 sessions) that is withheld because none of its window's
//! sessions holds an eligible value is one of two things:
//! - BEFORE_DATA_BEGINS: the series has no earlier observed session on its basis: every session of the window is
//!   before the store's first published day, before the asset's listing (core's ticker spans), or, for a reading
//!   of options, before the asset's first option session (`core.option_listing`, C-057). Nothing was missed.
//! - ABSENT: earlier sessions of the series exist inside the window and are missing or withheld.
//! The members `M` are the window's calendar sessions on or after the latest of those starts (H1: one rule for every
//! window); a reading with nothing eligible is BEFORE_DATA_BEGINS when M = 0, else ABSENT (H22: IBIT's options
//! before 2024-11-19 are BEFORE_DATA_BEGINS). A reading withheld for today's own value (DEPENDENCY_WITHHELD and the
//! like) is not a history reading and is not classed here. Reads bodies; writes nothing; judges nothing else.
use serde_json::Value;
use std::collections::BTreeMap;

/// The two classes (the census table's words, `6.0/census-tables-6.0.md`).
pub const BEFORE_DATA_BEGINS: &str = "BEFORE_DATA_BEGINS";
pub const ABSENT: &str = "ABSENT";

/// The reasons a history statistic states when its window holds nothing eligible (engine D-572: each statistic's
/// arithmetic minimum is one eligible value, so these mean "none"), and D-273's other-method reason (earlier
/// sessions exist, of another method version).
pub const HISTORY_REASONS: [&str; 4] =
    ["INSUFFICIENT_LEVEL_HISTORY", "INSUFFICIENT_WINDOW_SUPPORT", "INSUFFICIENT_HISTORY", "HISTORY_OF_ANOTHER_METHOD_VERSION"];

/// The derived owners whose readings are of options: their series begins at the asset's first option session.
/// C-123 (release audit 2026-11-30, Gemini 3.1, 3.2): every history owner of `coverage::OPTION_SENSORS`, DLM-IV30,
/// DLM-OI-CHANGE, DLM-IV-RV and DLM-IV-TERM among them (on the asset's first option session a history piece of theirs had
/// the store's start, not the option listing's).
pub const OPTION_OWNERS: [&str; 9] =
    ["DLM-PCR-OI", "DLM-PCR-VOLUME", "DLM-OPTIONS-VOLUME", "DLM-PCR-HISTORY", "DLM-IV-CONTEXT", "DLM-IV30", "DLM-OI-CHANGE", "DLM-IV-RV", "DLM-IV-TERM"];
const LEVEL_OWNERS: [&str; 5] = ["DLM-PCR-OI", "DLM-PCR-VOLUME", "DLM-OPTIONS-VOLUME", "DLM-HV-CONTEXT", "DLM-IV-CONTEXT"];

/// What the classes are judged against: the trading calendar (ascending), the store's first published session, each
/// asset's first listed session (the first of its ticker spans) and its first option session (where core holds one).
#[derive(Debug, Clone, Default)]
pub struct Starts {
    pub calendar: Vec<String>,
    pub store_first: String,
    pub listed: BTreeMap<String, String>,
    pub options: BTreeMap<String, String>,
}

/// One classed reading.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reading {
    pub owner: String,
    pub object: String,
    pub role: String,
    pub class: &'static str,
    /// The members of its window (M).
    pub members: usize,
}

impl Reading {
    /// The JSONL line `hist_assert.py census` reads.
    pub fn line(&self) -> String {
        serde_json::json!({"owner": self.owner, "object": self.object, "role": self.role, "class": self.class, "members": self.members}).to_string()
    }
}

impl Starts {
    /// The members of a window of `w` sessions before `t` for `owner`'s reading of `object`.
    pub fn members(&self, owner: &str, object: &str, t: &str, w: usize) -> Result<usize, String> {
        let at = self.calendar.binary_search_by(|s| s.as_str().cmp(t)).map_err(|_| format!("{t} is not a calendar session"))?;
        let window = &self.calendar[at.saturating_sub(w)..at];
        let mut start = self.store_first.as_str();
        if let Some(l) = self.listed.get(object) {
            start = start.max(l.as_str());
        }
        if OPTION_OWNERS.contains(&owner) {
            if let Some(o) = self.options.get(object) {
                start = start.max(o.as_str());
            }
        }
        Ok(window.iter().filter(|s| s.as_str() >= start).count())
    }
}

fn data(r: &Value) -> &Value {
    match r.get("value") {
        Some(v) if v.get("data").is_some() => &v["data"],
        Some(v) => v,
        None => &Value::Null,
    }
}

/// The classes of one stored derived body's history readings with nothing eligible.
pub fn classes(body: &Value, starts: &Starts) -> Result<Vec<Reading>, String> {
    let v = &body["measurement"]["value"];
    let (Some(owner), Some(object), Some(t)) = (v["measurement_id"].as_str(), v["object_id"].as_str(), v["represented_date"].as_str()) else {
        return Ok(Vec::new());
    };
    let roles: BTreeMap<&str, &Value> =
        v["roles"].as_array().into_iter().flatten().filter_map(|r| Some((r["role_id"].as_str()?, r))).collect();
    let count = |id: &str| roles.get(id).and_then(|r| data(r).as_i64());
    let mut out = Vec::new();
    let mut class = |role: &str, eligible: Option<i64>, w: usize| -> Result<(), String> {
        let Some(r) = roles.get(role) else { return Ok(()) };
        let withheld_for_history = r["state"] != "SUPPORTED" && r["reason"].as_str().is_some_and(|x| HISTORY_REASONS.contains(&x));
        if !withheld_for_history || eligible.unwrap_or(0) != 0 {
            return Ok(());
        }
        let members = starts.members(owner, object, t, w)?;
        out.push(Reading {
            owner: owner.into(),
            object: object.into(),
            role: role.into(),
            class: if members == 0 { BEFORE_DATA_BEGINS } else { ABSENT },
            members,
        });
        Ok(())
    };
    if LEVEL_OWNERS.contains(&owner) {
        for w in [126, 252] {
            let id = format!("level_percentile_{w}");
            class(&id, count(&format!("{id}.reference_count")), w)?;
        }
    }
    if owner == "DLM-OPTIONS-VOLUME" {
        class("prior_21_mean", count("prior_21_mean.eligible_count"), 21)?;
    }
    if owner == "DLM-UNUSUALNESS" {
        let keys: Vec<&str> = roles.keys().filter_map(|id| id.strip_suffix("/robust_z_63")).collect();
        for key in keys {
            // a body of a build before D-572 states no count beside a withheld z: not classed
            if let Some(n) = count(&format!("{key}/eligible_63")) {
                class(&format!("{key}/robust_z_63"), Some(n), 63)?;
            }
        }
    }
    Ok(out)
}

/// The starts from the database: the calendar (`core.session`), each asset's first listed session (the earliest
/// of its ticker spans) and its first option session (`core.option_listing`); `store_first` is the store's first
/// published session, given by the caller (the replay names its store).
pub async fn starts(client: &tokio_postgres::Client, store_first: &str) -> Result<Starts, String> {
    let e = |e: tokio_postgres::Error| e.to_string();
    let calendar = client.query("SELECT session::text FROM core.session ORDER BY 1", &[]).await.map_err(e)?.iter().map(|r| r.get(0)).collect();
    let listed = client
        // keyed by the asset key a body's `object_id` names (C-110: the spans are keyed by the provider's security id,
        // which is not the asset key, so the first version's lookup never matched)
        .query("SELECT m.asset_key, min(lower(t.during))::text FROM core.member m JOIN core.ticker_span t USING (security_id) GROUP BY 1", &[])
        .await
        .map_err(e)?
        .iter()
        .map(|r| (r.get(0), r.get(1)))
        .collect();
    let options =
        client.query("SELECT asset_key, first_session::text FROM core.option_listing", &[]).await.map_err(e)?.iter().map(|r| (r.get(0), r.get(1))).collect();
    Ok(Starts { calendar, listed, options, store_first: store_first.to_owned() })
}

/// The stored bodies of a replay's output: a directory of `<OBJ>--<MID>/body.json` (`vyreon-worker ordered-day`),
/// or a JSONL file of `{"body": ...}` lines.
pub fn read_bodies(path: &std::path::Path) -> Result<Vec<Value>, String> {
    let mut out = Vec::new();
    if path.is_dir() {
        let mut files = Vec::new();
        for entry in std::fs::read_dir(path).map_err(|e| format!("{}: {e}", path.display()))? {
            let p = entry.map_err(|e| e.to_string())?.path().join("body.json");
            if p.is_file() {
                files.push(p);
            }
        }
        files.sort();
        for f in files {
            let text = std::fs::read_to_string(&f).map_err(|e| format!("{}: {e}", f.display()))?;
            out.push(serde_json::from_str(&text).map_err(|e| format!("{}: {e}", f.display()))?);
        }
    } else {
        let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        for line in text.lines().filter(|l| !l.trim().is_empty()) {
            let v: Value = serde_json::from_str(line).map_err(|e| format!("{}: {e}", path.display()))?;
            out.push(v.get("body").cloned().unwrap_or(v));
        }
    }
    Ok(out)
}
