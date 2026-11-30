//! C-106 (engine D-572, plan line 4.7.2 B5; settlement H12, H22): the census class of each history reading with
//! nothing eligible, BEFORE_DATA_BEGINS or ABSENT, on the first build's real derived bodies of the store's first five
//! sessions, 2024-07-09 .. 2024-07-15 (`test_support/fixtures/history-census`, the level and options-volume owners of
//! revisions 270, 279, 308, 323 and 344, frozen from `4.7/first-build/derived-<rev>.jsonl.gz`). A reading with
//! nothing eligible states the same reason under every build of the floor (D-572 changes only readings with one
//! eligible value or more), so these bodies give the classes the replay's will. Judged against: the store's first
//! session 2024-07-09, the engine's calendar (`test_support::CALENDAR`), core's ticker spans' first sessions of the two
//! members listed after the store's start (IBIT 2024-01-11, ETHA 2024-07-23: `4.7/first-build/spans.json`) and
//! `core.option_listing` (IBIT 2024-11-19, ETHA 2025-04-11, migration 0027).
use core_db::history_census::{self, ABSENT, BEFORE_DATA_BEGINS, Starts};
use serde_json::Value;
use std::collections::BTreeMap;
use std::io::{BufRead, BufReader};

fn starts() -> Starts {
    let calendar: Value = serde_json::from_str(test_support::CALENDAR).unwrap();
    Starts {
        calendar: calendar["sessions"].as_array().unwrap().iter().map(|s| s.as_str().unwrap().to_owned()).collect(),
        store_first: "2024-07-09".into(),
        listed: BTreeMap::from([("IBIT".into(), "2024-01-11".into()), ("ETHA".into(), "2024-07-23".into())]),
        options: BTreeMap::from([("IBIT".into(), "2024-11-19".into()), ("ETHA".into(), "2025-04-11".into())]),
    }
}

fn day(date: &str) -> Vec<history_census::Reading> {
    let f = test_support::fixtures().join(format!("history-census/derived-{date}.jsonl.gz"));
    let gz = flate2::read::GzDecoder::new(std::fs::File::open(&f).unwrap());
    let starts = starts();
    let mut out = Vec::new();
    for line in BufReader::new(gz).lines() {
        let v: Value = serde_json::from_str(&line.unwrap()).unwrap();
        out.extend(history_census::classes(&v["body"], &starts).unwrap());
    }
    if let Some(dir) = std::env::var_os("VYREON_BUILT_OUT") {
        let path = std::path::Path::new(&dir).join(format!("history-census-{date}.jsonl"));
        std::fs::write(path, out.iter().map(|r| r.line() + "\n").collect::<String>()).unwrap();
    }
    out
}

fn class_of<'a>(readings: &'a [history_census::Reading], owner: &str, object: &str, role: &str) -> Option<&'a history_census::Reading> {
    readings.iter().find(|r| r.owner == owner && r.object == object && r.role == role)
}

// Origin (real witness): C-106 on the first build's real derived bodies of 2024-07-09..07-15: BEFORE_DATA_BEGINS on the store's first day, IBIT before its option listing, AVGO ABSENT on its ex-date
#[test]
fn a_history_reading_with_nothing_eligible_is_before_data_begins_or_absent() {
    // the store's first session: no window holds a session of the store, every class BEFORE_DATA_BEGINS
    let first = day("2024-07-09");
    assert_eq!(first.len(), 683);
    assert!(first.iter().all(|r| r.class == BEFORE_DATA_BEGINS && r.members == 0));
    assert_eq!(class_of(&first, "DLM-PCR-OI", "SPY", "level_percentile_126").map(|r| r.class), Some(BEFORE_DATA_BEGINS));
    // IBIT's options before its first option session (2024-11-19): its prior mean has no member (H22)
    for date in ["2024-07-10", "2024-07-11", "2024-07-12", "2024-07-15"] {
        let readings = day(date);
        assert_eq!(readings.len(), if date == "2024-07-15" { 2 } else { 1 }, "{date}");
        let ibit = class_of(&readings, "DLM-OPTIONS-VOLUME", "IBIT", "prior_21_mean").unwrap();
        assert_eq!((ibit.class, ibit.members), (BEFORE_DATA_BEGINS, 0), "{date}");
        // a reading of a listed asset with sessions of the store in its window and none eligible is ABSENT
        assert!(readings.iter().all(|r| (r.class == ABSENT) == (r.members > 0)), "{date}");
        if date == "2024-07-15" {
            // AVGO's contract counts restart at its 2024-07-15 ex-date (D-170): its four earlier sessions exist
            let avgo = class_of(&readings, "DLM-OPTIONS-VOLUME", "AVGO", "prior_21_mean").unwrap();
            assert_eq!((avgo.class, avgo.members), (ABSENT, 4));
        }
    }
}
