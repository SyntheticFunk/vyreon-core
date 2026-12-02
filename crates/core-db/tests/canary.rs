//! C-141 (fix list C5): the canary's verdict, on the real reads of two builds' 2024-07-09 (production, read-only,
//! 2026-12-01; the fixture `canary-2024-07-09` in test-support's fixtures, fetched from Spaces by tools/fixtures.py).
use core_db::canary::{self, Verdict};

fn read(build: &str) -> canary::Read {
    let path = test_support::fixtures().join("canary-2024-07-09").join(format!("{build}.json"));
    canary::parse(build, &std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e} (tools/fixtures.py fetch)", path.display()))).unwrap()
}

// Origin (real witness): the fix-pass canary's day 2024-07-09 (owner 2026-12-01): 33eb278a published it at 16:32 MT with no
// engine-fault reading and its reference check not yet run, so its verdict waits; the first build 760a8760's own
// reference check of that day (2,300 failures, 32 its rulings do not explain) refuses it in the same seat.
#[test]
fn the_canary_waits_for_its_reference_check_and_refuses_unexplained_failures() {
    let (fix, first) = (read("33eb278a+f3d75c96c2a2"), read("760a8760+93486ee1fd46"));
    let days = ["2024-07-09".to_owned()];
    assert_eq!(canary::verdict(&fix, &first, &days), Verdict::Pending(vec!["2024-07-09: no reference check yet".into()]));
    assert_eq!(
        canary::verdict(&first, &fix, &days),
        Verdict::Refused(vec!["2024-07-09: the reference check found 32 failures its rulings do not explain".into()])
    );
}
