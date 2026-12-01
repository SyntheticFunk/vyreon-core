//! C-119 (plan line 5.4): the full build's reference-check sample, drawn on the first build's real published sessions
//! (760a8760's 94 base sessions, read from the cluster's database read-only 2026-11-30:
//! `test_support/fixtures/first-build-760a8760-base-sessions.txt`): 60 across its 18 months with a recorded seed.
//! C-122 (plan line 2.20): the stride during the build, on the same build's real publication order
//! (`first-build-760a8760-built-order.txt`, `refcheck::BUILT_ORDER`'s rows).
use std::collections::BTreeMap;

fn days() -> Vec<String> {
    std::fs::read_to_string(test_support::fixtures().join("first-build-760a8760-base-sessions.txt")).unwrap().lines().map(str::to_owned).collect()
}

// Origin (real witness): the first build 760a8760's 94 real base sessions (cluster read-only 2026-11-30): the reference-check sample of 60 across its 18 months drawn with the recorded seed 20261130 (C-119)
#[test]
fn sixty_days_are_drawn_across_every_month_with_a_recorded_seed() {
    let days = days();
    assert_eq!(days.len(), 94);
    let chosen = core_db::refcheck::choose(&days, core_db::refcheck::SAMPLE_RANDOM, 20261130);
    assert_eq!(chosen.len(), 60);
    if let Some(dir) = std::env::var_os("VYREON_BUILT_OUT") {
        std::fs::write(std::path::Path::new(&dir).join("refcheck-sample-760a8760-seed-20261130.txt"), chosen.iter().map(|d| format!("{d}\n")).collect::<String>()).unwrap();
    }
    assert!(chosen.iter().all(|d| days.contains(d)));
    let count = |v: &[String]| v.iter().fold(BTreeMap::<String, usize>::new(), |mut m, d| {
        *m.entry(d[..7].to_owned()).or_default() += 1;
        m
    });
    let (held, taken) = (count(&days), count(&chosen));
    // every month is drawn from; a month holding fewer days than the round reached gives them all; the others 4, and the
    // last 4 draws to 4 months first in the seed's order that hold more
    assert_eq!(taken.len(), 18);
    for (m, n) in &held {
        let t = taken[m];
        assert!(t == *n.min(&4) || t == 5, "{m}: {t} of {n}");
    }
    assert_eq!(taken.values().filter(|t| **t == 5).count(), 4);
    // reproducible by its seed, another seed another draw
    assert_eq!(core_db::refcheck::choose(&days, 60, 20261130), chosen);
    assert_ne!(core_db::refcheck::choose(&days, 60, 7), chosen);
}

// Origin (real witness): the first build 760a8760's 93 real built days in publication order (`refcheck::BUILT_ORDER` run on the cluster read-only 2026-11-30; its nightly day 2026-11-27 aside): the stride of 50 samples its 50th, 2025-12-05 (C-122)
#[test]
fn every_fiftieth_built_day_is_sampled_in_publication_order() {
    let order: Vec<String> = std::fs::read_to_string(test_support::fixtures().join("first-build-760a8760-built-order.txt")).unwrap().lines().map(str::to_owned).collect();
    assert_eq!(order.len(), 93);
    assert_eq!(core_db::refcheck::stride(&order, 50), [(50, "2025-12-05".to_owned())]);
}

// Origin (real failure): release audit 2026-11-30 (core 7): on the first build's 94 real sessions, seeds 20261129 and 20261130 each draw 60 days and, recorded one after the other, unioned to 76 (C-123)
#[tokio::test]
#[ignore = "requires a disposable PostgreSQL server (VYREON_CORE_TEST_PG)"]
async fn a_second_draw_replaces_the_first_only_when_asked() {
    use core_db::{migrate, refcheck, work};
    let scratch = test_support::Scratch::new("sample_replace").await;
    let mut client = scratch.client().await;
    migrate::apply(&mut client, &migrate::embedded().unwrap()).await.unwrap();
    work::load_calendar(&mut client, &serde_json::from_str(test_support::CALENDAR).unwrap()).await.unwrap();
    let days = days();
    let (a, b) = (refcheck::choose(&days, refcheck::SAMPLE_RANDOM, 20261129), refcheck::choose(&days, refcheck::SAMPLE_RANDOM, 20261130));
    assert_eq!(a.iter().filter(|d| b.contains(d)).count(), 44);
    assert_eq!(refcheck::record_sample(&mut client, "FREE_REPORT_64", &a, &[], 20261129, false).await.unwrap(), 60);
    assert_eq!(refcheck::record_sample(&mut client, "FREE_REPORT_64", &a, &[], 20261129, false).await.unwrap(), 0, "the same seed again changes nothing");
    let refused = refcheck::record_sample(&mut client, "FREE_REPORT_64", &b, &[], 20261130, false).await.unwrap_err();
    assert!(refused.contains("seed 20261129") && refused.contains("--replace"), "{refused}");
    assert_eq!(random(&client).await, (60, 1), "the first draw stands");
    assert_eq!(refcheck::record_sample(&mut client, "FREE_REPORT_64", &b, &[], 20261130, true).await.unwrap(), 60);
    assert_eq!(random(&client).await, (60, 1), "replaced, not unioned (76 before)");
    scratch.drop().await;
}

async fn random(c: &tokio_postgres::Client) -> (i64, i64) {
    let r = c.query_one("SELECT count(*), count(DISTINCT seed) FROM core.refcheck_sample WHERE reason = 'random'", &[]).await.unwrap();
    (r.get(0), r.get(1))
}
