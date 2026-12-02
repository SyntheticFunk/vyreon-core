//! C-141 (fix list C5): the canary's verdict, on the real reads of two builds' 2024-07-09 (production, read-only,
//! 2026-12-01; the fixture `canary-2024-07-09`, kept outside git: VYREON_FIXTURE_CANARY_2024_07_09 names its directory).
use core_db::canary::{self, Verdict};

fn read(build: &str) -> Option<canary::Read> {
    let Some(dir) = std::env::var_os("VYREON_FIXTURE_CANARY_2024_07_09") else {
        eprintln!("skipped: VYREON_FIXTURE_CANARY_2024_07_09 unset (the fixture canary-2024-07-09)");
        return None;
    };
    let text = std::fs::read_to_string(std::path::Path::new(&dir).join(format!("{build}.json"))).unwrap();
    Some(canary::parse(build, &text).unwrap())
}

// Origin (real witness): the fix-pass canary's day 2024-07-09 (owner 2026-12-01): 33eb278a published it at 16:32 MT with no
// engine-fault reading and its reference check not yet run, so its verdict waits; the first build 760a8760's own
// reference check of that day (2,300 failures, 32 its rulings do not explain) refuses it in the same seat.
#[test]
fn the_canary_waits_for_its_reference_check_and_refuses_unexplained_failures() {
    let (Some(fix), Some(first)) = (read("33eb278a+f3d75c96c2a2"), read("760a8760+93486ee1fd46")) else { return };
    let days = ["2024-07-09".to_owned()];
    assert_eq!(canary::verdict(&fix, &first, &days), Verdict::Pending(vec!["2024-07-09: no reference check yet".into()]));
    assert_eq!(
        canary::verdict(&first, &fix, &days),
        Verdict::Refused(vec!["2024-07-09: the reference check found 32 failures its rulings do not explain".into()])
    );
}
