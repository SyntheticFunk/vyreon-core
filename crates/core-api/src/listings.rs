//! C-170 (fix list X33; engine D-700): each member's listing exchange by date, sent in every claim beside the dated
//! tickers. The provider's security record states one listing exchange, its current one (`listing_exchange_mic`), and its
//! daily pages repeat it for every past session: Intrinio moved ARKK's from ARCX to BATS on 2026-11-24 for all of ARKK's
//! history (P-25), though ARKK was NYSE Arca-listed until 2025-03-28. The tape reader takes the listing market of a
//! Network-B security's session from that statement where the tape names none (engine D-412, D-472), so a re-captured
//! Arca-era session would be read under Cboe BZX's auctions. A listing transfer is a dated fact of the security, as a
//! ticker change is: core states it, and the engine reads a session's listing exchange here before the page.
//!
//! The record is committed data (`data/listings.json`), compiled into the binary as the OCC ledger is (C-055): every claim
//! a core build answers carries the same record, a change is a reviewed commit. An asset is in it only where its listing
//! exchange moved inside the dated history (a transfer, evidenced); an asset it does not name is read under the provider's
//! statement, as before. Each span is `{"exchange_mic", "from", "to"?, "evidence"}`: dated sessions, inclusive, in order,
//! not overlapping; only the last may be open (no `to`: to today). The engine's schema is `VYREON-LISTINGS@1`
//! (`h3_replay::capture::LISTINGS_FILE`).
use core_contract::is_date;
use serde_json::{Map, Value};
use std::sync::OnceLock;

pub const SCHEMA: &str = "VYREON-LISTINGS@1";

/// The committed record.
pub const RECORD_FILE: &str = include_str!("../data/listings.json");

/// The listing exchanges a span may name: the ISO 10383 operating MICs of the US listing markets the consolidated tape
/// plans name (CTS v2.11b §4.3: NYSE, NYSE Arca, NYSE American, Cboe BZX, NYSE Texas as XCHI, IEX; the UTP plan's Nasdaq).
const MICS: [&str; 7] = ["XNYS", "ARCX", "XASE", "BATS", "XCHI", "IEXG", "XNAS"];

/// Checks a record against the engine's reader and the rules above.
pub fn check(doc: &Value) -> Result<(), String> {
    if doc["schema"] != SCHEMA {
        return Err(format!("not {SCHEMA}"));
    }
    let assets = doc["assets"].as_object().ok_or("no assets object")?;
    for (asset, spans) in assets {
        let spans = spans.as_array().filter(|l| l.len() >= 2).ok_or_else(|| format!("{asset}: not a list of two or more spans (a transfer)"))?;
        let mut last: Option<(String, Option<String>)> = None;
        for (i, s) in spans.iter().enumerate() {
            let s = s.as_object().ok_or_else(|| format!("{asset}: a span that is not an object"))?;
            if let Some(k) = s.keys().find(|k| !["exchange_mic", "from", "to", "evidence"].contains(&k.as_str())) {
                return Err(format!("{asset}: a field the engine does not read ({k})"));
            }
            let mic = s.get("exchange_mic").and_then(Value::as_str).filter(|m| MICS.contains(m)).ok_or_else(|| format!("{asset}: a span without a listing exchange's MIC"))?;
            let from = s.get("from").and_then(Value::as_str).filter(|d| is_date(d)).ok_or_else(|| format!("{asset} {mic}: no from date"))?;
            let to = match s.get("to") {
                Some(t) => Some(t.as_str().filter(|d| is_date(d) && *d >= from).ok_or_else(|| format!("{asset} {mic} {from}: to is not a date on or after from"))?.to_owned()),
                None if i + 1 == spans.len() => None,
                None => return Err(format!("{asset} {mic} {from}: only the last span is open")),
            };
            if s.get("evidence").and_then(Value::as_str).is_none_or(str::is_empty) {
                return Err(format!("{asset} {mic} {from}: no evidence"));
            }
            if let Some((prev_mic, prev_to)) = &last {
                if prev_to.as_deref().is_none_or(|t| t >= from) {
                    return Err(format!("{asset} {from}: out of order or overlapping"));
                }
                if prev_mic == mic {
                    return Err(format!("{asset} {from}: no transfer (the same exchange as the span before)"));
                }
            }
            last = Some((mic.to_owned(), to));
        }
    }
    Ok(())
}

/// The committed record, checked once; a record that fails its check answers every claim with the error (the test
/// checks it before a build ships).
pub fn record() -> Result<&'static Value, String> {
    static RECORD: OnceLock<Result<Value, String>> = OnceLock::new();
    RECORD
        .get_or_init(|| {
            let doc: Value = serde_json::from_str(RECORD_FILE).map_err(|e| format!("listings.json: {e}"))?;
            check(&doc).map_err(|e| format!("listings.json: {e}"))?;
            Ok(doc)
        })
        .as_ref()
        .map_err(Clone::clone)
}

/// The claim's `listings`: the record's spans of the given asset keys (the claim's members), as the engine's `assets`
/// object. An object, empty when none has a transfer.
pub fn for_members<'a>(members: impl IntoIterator<Item = &'a str>) -> Result<Value, String> {
    let assets = &record()?["assets"];
    let mut out = Map::new();
    for key in members {
        if let Some(spans) = assets.get(key) {
            out.insert(key.to_owned(), spans.clone());
        }
    }
    Ok(Value::Object(out))
}

/// C-215 (fix list X52): the exchange of the asset's open span (its listing today in the record); None when the record does
/// not name the asset.
pub fn open_span(asset: &str) -> Result<Option<String>, String> {
    Ok(record()?["assets"].get(asset).and_then(Value::as_array).and_then(|spans| spans.last()).filter(|s| s.get("to").is_none()).and_then(|s| s["exchange_mic"].as_str()).map(String::from))
}

/// C-215: the listing exchange a provider security record (`/securities/{identifier}`) states, its `listing_exchange_mic`.
pub fn stated_mic(security: &Value) -> Option<&str> {
    security["listing_exchange_mic"].as_str().filter(|m| !m.is_empty())
}

/// C-215 (fix list X52): Intrinio's API.
pub const PROVIDER_API: &str = "https://api-v2.intrinio.com";
/// How often the members' records are read (the first at once, so a release's record is compared at its start).
pub const EVERY: std::time::Duration = std::time::Duration::from_secs(24 * 3600);
/// One request a second: 64 a day, beside the 1,800 a minute the workers' leases share (`VYREON_CORE_INTRINIO_PER_MINUTE`
/// leaves 200 of the provider's 2,000 outside the leases).
const PACE: std::time::Duration = std::time::Duration::from_secs(1);

/// C-215: the provider's security records, read with the account's key from the file `VYREON_CORE_INTRINIO_KEY_FILE`
/// names, at each request (never printed, never logged; sent as a bearer header, never in a URL).
pub struct Provider {
    http: reqwest::Client,
    key: std::path::PathBuf,
    api: String,
}

impl Provider {
    pub fn new(key: std::path::PathBuf, api: &str) -> Result<Provider, String> {
        let http = reqwest::Client::builder().redirect(reqwest::redirect::Policy::none()).timeout(std::time::Duration::from_secs(30)).build().map_err(|e| e.to_string())?;
        Ok(Provider { http, key, api: api.trim_end_matches('/').to_owned() })
    }

    /// The statement of one security (`Ok(None)`: its record states none), or why it could not be read.
    pub async fn stated(&self, security_id: &str) -> Result<Option<String>, String> {
        let key = std::fs::read_to_string(&self.key).ok().map(|k| k.trim().to_owned()).filter(|k| !k.is_empty()).ok_or("the Intrinio key is missing")?;
        let path = format!("/securities/{security_id}");
        let r = self.http.get(format!("{}{path}", self.api)).bearer_auth(key).send().await.map_err(|e| format!("GET {path}: {}", e.without_url()))?;
        let status = r.status();
        if !status.is_success() {
            return Err(format!("GET {path}: the provider answered {status}"));
        }
        let v: Value = r.json().await.map_err(|e| format!("GET {path}: {}", e.without_url()))?;
        Ok(stated_mic(&v).map(String::from))
    }
}

/// Reads every member's record every `every` (the first at once) and keeps each statement, or why there was none,
/// beside its record's open span (`core_db::listing`).
pub fn spawn(app: std::sync::Arc<crate::App>, provider: Provider, profile: String, every: std::time::Duration) -> tokio::task::JoinHandle<()> {
    tokio::spawn(async move {
        let mut tick = tokio::time::interval(every);
        tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        loop {
            tick.tick().await;
            let Ok(client) = app.pool.get().await else {
                eprintln!("vyreon-core: listings: no database connection");
                continue;
            };
            let members = match client.query("SELECT asset_key, security_id FROM core.members_on($1, current_date) WHERE ticker IS NOT NULL", &[&profile]).await {
                Ok(rows) => rows.iter().map(|r| (r.get::<_, String>(0), r.get::<_, String>(1))).collect::<Vec<_>>(),
                Err(e) => {
                    eprintln!("vyreon-core: listings: {e}");
                    continue;
                }
            };
            for (asset, security_id) in members {
                let stated = provider.stated(&security_id).await;
                if let Err(e) = &stated {
                    eprintln!("vyreon-core: listings: {asset}: {e}");
                }
                let recorded = match open_span(&asset) {
                    Ok(r) => r,
                    Err(e) => {
                        eprintln!("vyreon-core: listings: {e}");
                        break;
                    }
                };
                if let Err(e) = core_db::listing::put(&**client, &asset, &security_id, stated.as_ref().map(|o| o.as_deref()).map_err(String::as_str), recorded.as_deref()).await {
                    eprintln!("vyreon-core: listings: {e}");
                }
                tokio::time::sleep(PACE).await;
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    // Origin (real witness): ARKK's listing transfer from NYSE Arca to Cboe BZX on 2025-03-31 (P-25; Intrinio restated every
    // past session BATS on 2026-11-24), and PLTR's and WMT's from NYSE to Nasdaq (production's tape caches, C-180): the
    // committed record passes, names only members, and a claim of ARKK carries it
    #[test]
    fn the_committed_record_states_each_transfer() {
        let doc = record().unwrap();
        let members = test_support::slice::listed_2025_12_10();
        for asset in doc["assets"].as_object().unwrap().keys() {
            assert!(members.contains(asset), "{asset} is not a member");
        }
        let spans: Vec<(&str, &str, Option<&str>)> = doc["assets"]["ARKK"].as_array().unwrap().iter().map(|s| (s["exchange_mic"].as_str().unwrap(), s["from"].as_str().unwrap(), s["to"].as_str())).collect();
        assert_eq!(spans, [("ARCX", "2014-10-31", Some("2025-03-28")), ("BATS", "2025-03-31", None)]);
        let moved = |a: &str| doc["assets"][a].as_array().unwrap().iter().map(|s| (s["exchange_mic"].as_str().unwrap().to_owned(), s["from"].as_str().unwrap().to_owned())).collect::<Vec<_>>();
        assert_eq!(moved("PLTR"), [("XNYS".to_owned(), "2020-09-30".to_owned()), ("XNAS".to_owned(), "2024-11-26".to_owned())]);
        assert_eq!(moved("WMT"), [("XNYS".to_owned(), "1972-08-25".to_owned()), ("XNAS".to_owned(), "2025-12-09".to_owned())]);
        let some = for_members(["ARKK", "AAPL"]).unwrap();
        assert_eq!(some.as_object().unwrap().keys().collect::<Vec<_>>(), ["ARKK"]);
    }
}
