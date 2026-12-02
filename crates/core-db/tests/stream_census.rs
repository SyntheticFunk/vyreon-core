//! C-150 (fix list X3): an M0 product stream's per-axis states, read as the census counts them.
use std::collections::BTreeMap;

// Origin (real witness): production's M0-IV-CHANGE of AAPL 2025-09-23 (revision 347, build 760a8760): 88 axes; the expiry
// before T (2025-09-19) NOT_APPLICABLE EXPIRED_BEFORE_T, their provider-IV slopes private; INSUFFICIENT_ELIGIBLE
// on 134 pieces, 42 of them in the provider-IV unit; the provider-IV total variance's NOT_APPLICABLE without a reason (D-082's
// mask) states nothing. Counted by an independent reading of the same events (Python, 2026-12-01).
#[test]
fn an_m0_streams_axes_are_counted_by_grain() {
    let events = std::fs::read(test_support::fixtures().join("m0-iv-change-AAPL-2025-09-23.events.gz")).unwrap();
    let said = core_db::stream_census::statements(flate2::read::GzDecoder::new(events.as_slice()), "2025-09-23").unwrap();
    let want: BTreeMap<(&str, String), i64> = [
        (("axis", "INSUFFICIENT_ELIGIBLE"), 92),
        (("axis_expiry", "EXPIRED_BEFORE_T"), 12),
        (("axis_private", "EXPIRED_BEFORE_T"), 2),
        (("axis_private", "INSUFFICIENT_ELIGIBLE"), 42),
    ]
    .into_iter()
    .map(|((g, r), n)| ((g, r.to_owned()), n))
    .collect();
    assert_eq!(said, want);
}
