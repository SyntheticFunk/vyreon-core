//! C-216 (fix list X67; engine D-740): two images' published values compared, float noise reported, each larger
//! difference tied to a decision. Run with `cargo test -- --ignored` (needs VYREON_REFERENCE_SUITE: the engine's
//! tools/reference, whose repository's docs/DECISIONS.md is the record the labels are tied by).
use core_db::image_diff::{self, Decisions, Explanation};
use core_db::{build, migrate};
use serde_json::{Value, json};
use std::io::Read;
use test_support::Scratch;
use test_support::slice::inventories;

const P: &str = "FREE_REPORT_64";
const A: &str = "760a8760+93486ee1fd46";
const B: &str = "33eb278a+f3d75c96c2a2";

// Origin (real witness): production's published values of TIP on 2024-07-09 under two images, the first build 760a8760
// (SUPERSEDED) and the canary build 33eb278a (PUBLISHED 2026-12-01, job 30157), every slot of the three layers and the
// five M0 product streams (read-only 2026-12-02): VS-Q02 differs in digests only; PATH-L01's minimum_eligible moved 95 to 1
// under PATH-L01-…@4-D-572; VS-Q01's counts moved with its label h2-q01-0.1.0 unchanged (its inputs requoted, D-575)
#[tokio::test]
#[ignore = "requires a disposable PostgreSQL server (VYREON_CORE_TEST_PG)"]
async fn two_images_values_are_compared_and_each_move_tied_to_a_decision() {
    let scratch = Scratch::new("image_diff").await;
    let mut client = scratch.client().await;
    migrate::apply(&mut client, &migrate::embedded().unwrap()).await.unwrap();
    let slots = inventories()[0]["slots"].clone();
    for b in [A, B] {
        build::register(&mut client, &json!({"engine_build": b, "slots": slots})).await.unwrap();
    }
    client.query_one("SELECT vyreon.ensure_months('2024-07-01', '2024-07-31')", &[]).await.unwrap();
    let mut text = String::new();
    flate2::read::GzDecoder::new(std::fs::File::open(test_support::fixtures().join("image-diff-TIP-2024-07-09.jsonl.gz")).unwrap()).read_to_string(&mut text).unwrap();
    let rows: Vec<Value> = text.lines().map(|l| serde_json::from_str(l).unwrap()).collect();
    for b in [A, B] {
        let mut base = None;
        for layer in ["base", "day-local", "history"] {
            let id: i64 = client
                .query_one(
                    "INSERT INTO vyreon.day_revision (represented_date, profile_id, profile_revision, engine_build, snapshot_cutoff, state, base_revision, day_local, listed_members)
                     VALUES ('2024-07-09', $1, $1 || '-' || $3, $2, now(), 'SUPERSEDED', $4, $3 = 'day-local', ARRAY['TIP']) RETURNING revision_id",
                    &[&P, &b, &layer, &base],
                )
                .await
                .unwrap()
                .get(0);
            base = base.or(Some(id));
            for r in rows.iter().filter(|r| r["engine_build"] == b && r["layer"] == layer) {
                let body = r["body_text"].as_str().unwrap();
                client
                    .execute(
                        "INSERT INTO vyreon.measurement (revision_id, measurement_id, object_id, represented_date, slot_state, science_version, method_version, body_sha256, body_text, body, receipt)
                         VALUES ($1, $2, $3, '2024-07-09', $4, $5, $6, $7, $8::text, $8::text::jsonb, '{}')",
                        &[&id, &r["measurement_id"].as_str(), &r["object_id"].as_str(), &r["slot_state"].as_str(), &r["science_version"].as_str(), &r["method_version"].as_str(),
                          &core_contract::sha256_hex(format!("{body}\n").as_bytes()), &body],
                    )
                    .await
                    .unwrap();
                if let Some(s) = r["stream"].as_object() {
                    use base64::Engine as _;
                    let bytes = |k: &str| base64::engine::general_purpose::STANDARD.decode(s[k].as_str().unwrap().replace('\n', "")).unwrap();
                    client
                        .execute(
                            "INSERT INTO vyreon.measurement_stream (revision_id, measurement_id, object_id, represented_date, root_sha256, root_bytes, events_sha256, event_count, byte_length, events_gzip)
                             VALUES ($1, $2, $3, '2024-07-09', $4, $5, $6, $7, $8, $9)",
                            &[&id, &r["measurement_id"].as_str(), &r["object_id"].as_str(), &s["root_sha256"].as_str(), &bytes("root"), &s["events_sha256"].as_str(),
                              &s["event_count"].as_i64(), &s["byte_length"].as_i64(), &bytes("events_gzip")],
                        )
                        .await
                        .unwrap();
                }
            }
        }
    }
    let suite = std::env::var("VYREON_REFERENCE_SUITE").expect("VYREON_REFERENCE_SUITE: the engine's tools/reference");
    let record = std::fs::read_to_string(std::path::Path::new(&suite).join("../../docs/DECISIONS.md")).unwrap();
    let decisions = Decisions::parse(&[record]);
    let days = ["2024-07-09".to_owned()];
    let report = image_diff::diff(&client, P, A, B, &days, &decisions, &[]).await.unwrap();
    let line = |layer: &str, m: &str| report.lines[&(layer.to_owned(), m.to_owned())].clone();
    // digests and ids only: nothing to explain
    let q02 = line("base", "VS-Q02");
    assert_eq!((q02.counts.readings, q02.counts.differs(), q02.unexplained()), (1, false, false));
    // moved under a label naming its decision
    let l01 = line("base", "PATH-L01");
    assert!(l01.counts.moved > 0 && l01.decisions.contains("D-572"), "{l01:?}");
    // moved with the label unchanged: unexplained, until tied by hand
    let q01 = line("base", "VS-Q01");
    assert!(q01.counts.moved > 0 && q01.unexplained(), "{q01:?}");
    assert!(report.unexplained().contains(&&("base".to_owned(), "VS-Q01".to_owned())));
    let tie = [Explanation { measurement: "VS-Q01".into(), decision: "D-575".into(), why: "its inputs requoted under the overlay rules".into() }];
    let report = image_diff::diff(&client, P, A, B, &days, &decisions, &tie).await.unwrap();
    assert!(!report.lines[&("base".to_owned(), "VS-Q01".to_owned())].unexplained());
    // a tie to a decision the records do not hold is refused
    let wrong = [Explanation { measurement: "VS-Q01".into(), decision: "D-99999".into(), why: String::new() }];
    assert!(image_diff::diff(&client, P, A, B, &days, &decisions, &wrong).await.is_err());
    print!("{}", report.text());
    scratch.drop().await;
}
