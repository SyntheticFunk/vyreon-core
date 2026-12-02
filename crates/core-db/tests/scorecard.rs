//! C-110 (plan lines 5.3 and 6.0): the scorecard classes every reading of every layer by the census, on the first
//! build's real counts. Witness: build 760a8760's base, day-local and history revisions of 2024-07-09 (the store's
//! first session: 268, 269, 270), 2024-07-10 (275, 277, 279) and 2026-11-27 (454, 455, 459), their readings' keys and
//! every counted piece, read once from the cluster's database (read-only, 2026-11-29) by the scorecard's own statement
//! (`coverage::PROJECTION`) and frozen unaltered (`test_support/fixtures/scorecard-projection-760a8760-2024-07-09-10-
//! 2026-11-27.json.gz`; its uncompressed SHA-256 89e5ccfb…, `evidence/phase1-rebuild/5.3/first-build/`). The expected
//! lines are the independent oracle's (`evidence/phase1-rebuild/5.3/oracle.py`, written from the plan's text; stepped for
//! C-123 in `audits/2026-11-30-release/core/fixes/oracle.py`: a reading before its sensor's declared start is BEFORE DATA
//! BEGINS whole, so IBIT's two pre-option readings of each option sensor leave the count, 190 readings becoming 188).
use core_db::coverage::{self, Projection};
use std::io::Read;

fn witness() -> Projection {
    let f = test_support::fixtures().join("scorecard-projection-760a8760-2024-07-09-10-2026-11-27.json.gz");
    let mut text = String::new();
    flate2::read::GzDecoder::new(std::fs::File::open(f).unwrap()).read_to_string(&mut text).unwrap();
    assert_eq!(core_contract::sha256_hex(text.as_bytes()), "89e5ccfbf2333de7a8f4505e7a20e8a6baaf672b50184b2f0aaec8bf02c511f8");
    serde_json::from_str(&text).unwrap()
}

// Origin (real witness): C-110 on the first build's real counts (760a8760; the three layers of 2024-07-09, 2024-07-10, 2026-11-27, frozen from the scorecard's statement): every reading classed by the census
#[test]
fn every_reading_of_every_layer_is_classed_by_the_census() {
    let card = coverage::classify(&witness());
    let lines: Vec<String> = card.sensors.iter().chain(&card.private).map(coverage::sensor_line).collect();
    if let Some(dir) = std::env::var_os("VYREON_BUILT_OUT") {
        std::fs::write(std::path::Path::new(&dir).join("scorecard-witness.tsv"), lines.iter().map(|l| format!("{l}\n")).collect::<String>()).unwrap();
    }
    let line = |m: &str, layer: &str| lines.iter().find(|l| l.starts_with(&format!("{m}\t{layer}\t"))).cloned().unwrap_or_default();
    // the history layer is read: on the store's first session a level percentile has no window member (BEFORE DATA
    // BEGINS, 64 objects); on 2024-07-10 and 2026-11-27 its window holds sessions of the store and nothing eligible
    // under the first build's minimums (ABSENT, C-106)
    assert_eq!(line("DLM-PCR-OI", "history"), "DLM-PCR-OI\thistory\t3\t64\t188\t62\t32.9\t126\t0\t0\t0\t0\t64\t0\t0\t64\tETHA 0.0%, IBIT 0.0%, AAPL 33.3%\tINSUFFICIENT_LEVEL_HISTORY");
    // C-123 (release audit 2026-11-30, core.agy 1, 3.1): IBIT's readings before its first option session (2024-11-19) are
    // BEFORE DATA BEGINS whole though withheld role by role (they counted complete), and DLM-IV-RV reads options: its two
    // DEPENDENCY_WITHHELD readings there were ABSENT, IBIT under the gate; now every object is at it
    assert_eq!(line("DLM-IV-RV", "history"), "DLM-IV-RV\thistory\t3\t64\t188\t188\t100.0\t0\t0\t0\t0\t0\t2\t0\t0\t0\t-\t-");
    // the option prints before the declared first capture (2026-10-23, 6.0 (g)) are BEFORE DATA BEGINS, withheld whole:
    // outside the count; 2026-11-27's 64 readings are counted
    assert_eq!(line("SAI-EXQ01", "base"), "SAI-EXQ01\tbase\t3\t64\t64\t63\t98.4\t1\t0\t0\t0\t0\t126\t0\t0\t1\tVGK 0.0%\tEMPTY_DELIVERED_POPULATION");
    // conditional roles (6.0 (h)) are in their own column, the reading complete: no flagged contract, a zero prior change
    assert_eq!(line("DLM-UNUSUAL-CONTRACTS", "day-local"), "DLM-UNUSUAL-CONTRACTS\tday-local\t3\t64\t188\t188\t100.0\t0\t0\t0\t0\t0\t2\t26\t0\t0\t-\t-");
    // SAI-ACT01-INTRADAY's shares with no qualifying trade (ZERO_DENOMINATOR exactly when the qualified total is 0) are
    // conditional as SAI-ACT01's are, on the same two readings (the coordinator, 2026-11-29, by (h)'s definition)
    assert_eq!(line("SAI-ACT01", "base"), "SAI-ACT01\tbase\t3\t64\t188\t63\t33.5\t125\t0\t0\t0\t0\t2\t2\t0\t62\tEMB 0.0%, MDY 0.0%, AAPL 33.3%\tMISSING_REQUIRED_INPUT");
    assert_eq!(line("SAI-ACT01-INTRADAY", "base"), "SAI-ACT01-INTRADAY\tbase\t3\t64\t188\t65\t34.5\t123\t0\t0\t0\t0\t2\t2\t0\t62\tAAPL 33.3%, AMD 33.3%, AMZN 33.3%\tMISSING_REQUIRED_INPUT");
    assert_eq!(line("PATH-L03-L07", "base"), "PATH-L03-L07\tbase\t3\t64\t190\t190\t100.0\t0\t0\t0\t0\t0\t0\t51\t0\t0\t-\t-");
    // NOT APPLICABLE by an outside fact (FIELD-DEP01's diagonals) leaves the reading to its other pieces
    assert_eq!(line("FIELD-DEP01", "base"), "FIELD-DEP01\tbase\t3\t1\t3\t1\t33.3\t2\t0\t0\t0\t3\t0\t0\t0\t1\tFIELD.CORE64 33.3%\tINCOMPATIBLE_COMMON_SUPPORT");
    // C-120 (6.0 (d), (f); engine D-582 row 14): a 20-F filer's public float (BABA's and TSM's NOT_REPORTED_BY_FILER) is
    // NOT APPLICABLE on its filing regime's dated span, 6 readings; TSM's three readings are complete, BABA's two of
    // three (2026-11-27's slot REPRESENTATION_INCOMPATIBLE stays ABSENT); a 10-K filer's absence stays ABSENT (FND01)
    assert_eq!(line("CDD-CAPVAL01", "base"), "CDD-CAPVAL01\tbase\t3\t17\t51\t41\t80.3\t10\t0\t0\t0\t9\t0\t0\t0\t6\tJPM 0.0%, MSTR 0.0%, BABA 66.6%\tMISSING_REQUIRED_INPUT");
    // C-121 (plan line 4.12.9 (7)): FIELD-SUP01, a FIELD body no reader is served (no projection), joins the private column
    // C-126 (fix list C1, B6): SAI-G01 and VS-Q05 are the engine's internal checks (`Reader::Internal`): private too
    assert_eq!(card.private.iter().map(|s| s.measurement_id.as_str()).collect::<Vec<_>>(), ["FIELD-DIM01", "FIELD-SUB01", "FIELD-SUP01", "SAI-G01", "VS-Q05"]);
    assert_eq!(
        coverage::header(&card, None, Some("760a8760+93486ee1fd46")).split("; ").next().unwrap(),
        "every session: 3 published sessions read (build 760a8760+93486ee1fd46)"
    );
    assert!(coverage::digest_line(&card).unwrap().starts_with("Coverage (census, plan 6.0): "));
}

/// A projection frozen unaltered from the cluster's database by the scorecard's own statement (`coverage::PROJECTION`,
/// main 2026-12-01, `Revisions::OfBuild`; read-only 2026-12-01), checked against its SHA-256.
fn frozen(name: &str, sha256: &str) -> Projection {
    let mut text = String::new();
    flate2::read::GzDecoder::new(std::fs::File::open(test_support::fixtures().join(name)).unwrap()).read_to_string(&mut text).unwrap();
    assert_eq!(core_contract::sha256_hex(text.as_bytes()), sha256);
    serde_json::from_str(&text).unwrap()
}

// Origin (real witness): build 760a8760's layers of 2025-09-23 (ETHA's two tapes: MULTI_TAPE on PCR-UACT/UPATH/UQTR and DLM-VWAP) and 2024-07-17 (INDA's degenerate bin: DEGENERATE_INPUT on PCR-UPATH-I01 and DLM-VWAP), frozen read-only 2026-12-01: C-127, fix list N1
#[test]
fn a_withholding_the_fix_list_removes_is_its_own_column() {
    let p = frozen("scorecard-projection-760a8760-2024-07-15-17-11-27-2025-09-23.json.gz", "638492c15f2af08e5dbfdd1ca99d005c62c7610f83adaf74b64d141fa56c6c12");
    let card = coverage::classify(&p);
    let ungrounded: Vec<(&str, &str, i64)> =
        card.sensors.iter().filter(|s| s.ungrounded > 0).map(|s| (s.measurement_id.as_str(), s.layer.as_str(), s.ungrounded)).collect();
    // the column (fix list E13, E17): the four tape owners on ETHA's two-tape day, UPATH and VWAP again on INDA's bin
    assert_eq!(ungrounded, [("DLM-VWAP", "day-local", 2), ("PCR-UACT-I01", "base", 1), ("PCR-UQTR-I01", "base", 1), ("PCR-UPATH-I01", "base", 2)]);
    let upath = card.sensors.iter().find(|s| s.measurement_id == "PCR-UPATH-I01").map(coverage::sensor_line).unwrap();
    assert_eq!(upath, "PCR-UPATH-I01\tbase\t4\t64\t254\t121\t47.6\t131\t0\t0\t2\t0\t0\t0\t0\t60\tBABA 0.0%, EWJ 0.0%, GLD 0.0%\tTAPE_INCOMPLETE_AGAINST_OFFICIAL_BAR");
    assert_eq!(coverage::piece_class(&p, "2025-09-23", "PCR-UPATH-I01", "ETHA", "role", "MULTI_TAPE"), coverage::UNGROUNDED);
}

// Origin (real witness): ETHA's first daily bar 2024-07-23 (build 1134003a; twelve owners state NO_PRIOR_HISTORY), IBIT 2024-11-27 (its sixth option session) and AVGO 2024-07-15 (its split, an adjustment day years after its option start) of build 760a8760, frozen read-only 2026-12-01: C-128, fix list C1
#[test]
fn no_prior_history_inside_a_declared_lookback_is_before_data_begins() {
    let p = frozen("scorecard-projection-1134003a-2024-07-23.json.gz", "6baed2bba5ad4519d40f749954d02fec38449b2d50101a050b02d6a71966256f");
    let card = coverage::classify(&p);
    let line = |m: &str| card.sensors.iter().find(|s| s.measurement_id == m && s.layer == "base").map(coverage::sensor_line).unwrap();
    // ETHA's first bar: its W21 path and prior-63 ratio cannot exist yet; the reading is BEFORE DATA BEGINS in that role
    // and complete (it was ABSENT, ETHA under the gate)
    assert_eq!(line("VS-P07"), "VS-P07\tbase\t1\t64\t64\t64\t100.0\t0\t0\t0\t0\t0\t1\t0\t0\t0\t-\t-");
    assert_eq!(line("PATH-L03-L07"), "PATH-L03-L07\tbase\t1\t64\t64\t64\t100.0\t0\t0\t0\t0\t0\t1\t31\t0\t0\t-\t-");
    let q = frozen("scorecard-projection-760a8760-2024-07-15-17-11-27-2025-09-23.json.gz", "638492c15f2af08e5dbfdd1ca99d005c62c7610f83adaf74b64d141fa56c6c12");
    // IBIT's sixth option session (2024-11-19 + 6): its ten-session continuations reach before its options
    assert_eq!(coverage::piece_class(&q, "2024-11-27", "VS-O02", "IBIT", "role", "NO_PRIOR_HISTORY"), coverage::BEFORE_DATA_BEGINS);
    // AVGO's split day: its options began years before, so the reference roles' NO_PRIOR_HISTORY is a loss
    assert_eq!(coverage::piece_class(&q, "2024-07-15", "VS-L01", "AVGO", "role", "NO_PRIOR_HISTORY"), coverage::ABSENT);
}
