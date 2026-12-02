//! C-107 (engine D-573, plan line 4.6.1; settlement C1): core serves the base worker the reading INDPRO's reference
//! year is compared with: the latest published CDD-MACRO01 reading before the session, by represented date, that
//! states the year. The bodies are real (`test_support::MACRO_BODIES_D573`): the engine's own CDD-MACRO01 of SPY from
//! the macro captures core kept, 317 (2024-09-04, reference year 2017) and 322 (2026-11-23, 2022), and the first build's
//! published body of 2024-09-04 (no reference year: CDD-MACRO01-RESULT@1). What a test arranges is which published
//! session a real body is stored under, as the coverage tests do. Run with `cargo test -- --ignored`.
use core_db::{build, macro_context, migrate, universe, work};
use serde_json::{Value, json};
use test_support::Scratch;
use test_support::slice::inventories;
use tokio_postgres::Client;

const PROFILE: &str = "FREE_REPORT_64";

async fn ready(test: &str) -> (Scratch, Client, String) {
    let scratch = Scratch::new(test).await;
    let mut client = scratch.client().await;
    migrate::apply(&mut client, &migrate::embedded().unwrap()).await.unwrap();
    work::load_calendar(&mut client, &serde_json::from_str(test_support::CALENDAR).unwrap()).await.unwrap();
    let fixtures = test_support::fixtures();
    let doc = universe::read_responses(&fixtures.join("engine-v1-PROFILE.json"), &fixtures.join("intrinio-universe")).unwrap();
    universe::store(&mut client, &doc).await.unwrap();
    let mut builds = Vec::new();
    for inventory in inventories() {
        builds.push(build::register(&mut client, &inventory).await.unwrap().engine_build);
    }
    client.query_one("SELECT vyreon.ensure_months('2024-09-01', '2026-11-30')", &[]).await.unwrap();
    (scratch, client, builds.remove(0))
}

fn bodies() -> Vec<Value> {
    serde_json::from_str::<Vec<Value>>(test_support::MACRO_BODIES_D573).unwrap().into_iter().map(|b| b["body"].clone()).collect()
}

/// A revision of `day` in `state`, with `body` as SPY's and QQQ's CDD-MACRO01.
async fn store(client: &Client, build: &str, day: &str, state: &str, body: &Value) {
    let row = client
        .query_one(
            "INSERT INTO vyreon.day_revision (represented_date, profile_id, profile_revision, engine_build, snapshot_cutoff, state, published_at, listed_members)
             VALUES ($1::text::date, $2, 'VYREON-RESEARCH-PROFILE-S64-3.0.0', $3, '2026-11-28T14:29:53Z', $4, now(), $5) RETURNING revision_id",
            &[&day, &PROFILE, &build, &state, &vec!["SPY".to_owned(), "QQQ".to_owned()]],
        )
        .await
        .unwrap();
    let revision: i64 = row.get(0);
    let text = body.to_string();
    for object in ["SPY", "QQQ"] {
        client
            .execute(
                "INSERT INTO vyreon.measurement (revision_id, measurement_id, object_id, represented_date, slot_state, science_version, method_version,
                                                 body_sha256, body_text, body, receipt)
                 VALUES ($1, 'CDD-MACRO01', $2, $3::text::date, 'DELIVERED', 'as-published', 'as-published', $4, $5, $5::text::jsonb, '{}')",
                &[&revision, &object, &day, &core_contract::sha256_hex(format!("{text}\n").as_bytes()), &text],
            )
            .await
            .unwrap();
    }
}

// Origin (real witness): C-107: the engine's eng-s8 CDD-MACRO01 bodies of SPY from captures 317 and 322 and the first build's 2024-09-04 body: the previous reading served is the latest one stating INDPRO's reference year; the CPI and FEDFUNDS labels the latest stating each (C-196)
#[tokio::test]
#[ignore = "requires a disposable PostgreSQL server (VYREON_CORE_TEST_PG)"]
async fn the_previous_reading_is_the_latest_published_one_that_states_its_year() {
    let (scratch, client, build) = ready("macro_previous").await;
    let [old_base, new_base, first_build] = <[Value; 3]>::try_from(bodies()).unwrap();
    assert_eq!(macro_context::reference_year(&old_base), Some(2017));
    assert_eq!(macro_context::reference_year(&new_base), Some(2022));
    assert_eq!(macro_context::reference_year(&first_build), None);
    let previous = |v: Value| v["previous"].clone();
    // nothing published yet
    assert_eq!(previous(macro_context::previous(&client, PROFILE, "2024-09-05").await.unwrap()), Value::Null);
    store(&client, &build, "2024-09-04", "PUBLISHED", &old_base).await;
    assert_eq!(previous(macro_context::previous(&client, PROFILE, "2024-09-05").await.unwrap()),
        json!({"represented_date": "2024-09-04", "indpro_reference_year": 2017}));
    // strictly before the session
    assert_eq!(previous(macro_context::previous(&client, PROFILE, "2024-09-04").await.unwrap()), Value::Null);
    // a later published reading that states no year (a body published before D-573) is passed over
    store(&client, &build, "2024-09-06", "PUBLISHED", &first_build).await;
    assert_eq!(previous(macro_context::previous(&client, PROFILE, "2024-09-09").await.unwrap())["represented_date"], "2024-09-04");
    // a superseded revision is not served
    store(&client, &build, "2026-11-20", "SUPERSEDED", &new_base).await;
    assert_eq!(previous(macro_context::previous(&client, PROFILE, "2026-11-23").await.unwrap())["represented_date"], "2024-09-04");
    // the new base's reading, once published, is the previous one for the days after it
    store(&client, &build, "2026-11-23", "PUBLISHED", &new_base).await;
    assert_eq!(macro_context::previous(&client, PROFILE, "2026-11-24").await.unwrap(),
        json!({"session": "2026-11-24", "previous": {"represented_date": "2026-11-23", "indpro_reference_year": 2022},
               "previous_units": {"CPIAUCNS": "Index 1982-1984=100", "FEDFUNDS": "Percent"}}));
    // C-196 (fix list X70): the labels are each the latest published reading's that states one, a body published before
    // D-573 included (the first build's of 2024-09-06, which states no reference year)
    let before = macro_context::previous(&client, PROFILE, "2024-09-09").await.unwrap();
    assert_eq!(before["previous_units"], json!({"CPIAUCNS": "Index 1982-1984=100", "FEDFUNDS": "Percent"}));
    assert_eq!(macro_context::previous(&client, PROFILE, "2024-09-04").await.unwrap()["previous_units"], json!({}));
    assert_eq!(previous(macro_context::previous(&client, PROFILE, "2026-11-23").await.unwrap())["indpro_reference_year"], 2017);
    // another profile has none; a malformed session is refused
    assert_eq!(previous(macro_context::previous(&client, "OTHER", "2026-11-24").await.unwrap()), Value::Null);
    assert!(macro_context::previous(&client, PROFILE, "x").await.is_err());
    drop(client);
    scratch.drop().await;
}
