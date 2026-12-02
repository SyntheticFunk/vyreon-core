//! Provider captures kept between runs (migration 0092, C-160; fix list X15). Every nightly and every day block
//! downloaded the bulk option-EOD file and the closing options snapshot of each of its window's 224 sessions from an
//! empty disk (C-151), the repeated downloads Intrinio asked us to stop (their email of 2026-12-01). A worker keeps what
//! it captured of the provider, per session and asset, in the private bucket under one deletable prefix
//! (`provider/intrinio/`): `option-eod` (a chain's acquisition context and capture pages) and `close-quotes` (its
//! closing-quote file). A later run lists what core keeps for its window, reads each object through a GET URL core signs
//! and checks its SHA-256, and fetches from the provider only what core lacks.
//!
//! The upload is C-052's: core decides the content-addressed key, signs a PUT for its length, MD5 and SHA-256, and marks
//! the object KEPT only when it reads it back (`archive::verify`). The first version KEPT for (kind, session, asset, root,
//! method) is the one served; core never deletes one. URLs are credentials: never stored or logged.
use crate::archive::{Spaces, Target, failure_text, signing_time};
use crate::work::{self, LeaseError};
use base64::Engine;
use tokio_postgres::{Client, GenericClient};

pub const KINDS: [&str; 2] = ["option-eod", "close-quotes"];
/// The bucket prefix of every provider capture: provider data, deletable as one (a provider switch).
pub const PREFIX: &str = "provider/intrinio/";
/// How long an upload URL is valid.
pub const PUT_SECONDS: i32 = 600;
/// How long a read URL is valid: a run reads a few sessions' objects per listing.
pub const GET_SECONDS: i32 = 1800;
/// The largest object taken (a chain's pages gzipped: SPY's 9 MB of pages are about 1 MB).
pub const MAX_OBJECT_BYTES: i64 = 256 << 20;
/// The most sessions one listing covers.
pub const MAX_LISTED_SESSIONS: i32 = 400;

fn db(e: tokio_postgres::Error) -> String {
    e.as_db_error().map_or_else(|| e.to_string(), |d| d.message().to_owned())
}

fn is_hex(text: &str, len: usize) -> bool {
    text.len() == len && text.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// A plain name (an asset key, a root): no path separator, no space, no control character.
fn is_name(text: &str) -> bool {
    !text.is_empty() && text.len() <= 100 && text.bytes().all(|b| b.is_ascii_graphic() && b != b'/' && b != b'\\' && b != b'?' && b != b'#')
}

pub fn object_key(kind: &str, session: &str, asset: &str, sha256: &str) -> String {
    format!("{PREFIX}{kind}/{session}/{asset}/{sha256}.tar.gz")
}

/// What a worker offers to keep: one object of one session and asset.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
    pub kind: String,
    pub session: String,
    pub asset: String,
    pub root: String,
    pub method: String,
    pub bytes: i64,
    pub sha256: String,
    pub md5: String,
    /// C-174 (fix list X19; engine D-720): an option chain's delivered native expiries, as its admission recorded them.
    pub expiries: Option<Vec<String>>,
}

/// The most expiries an option chain's offer may name (SPY's chains list about 35).
pub const MAX_EXPIRIES: usize = 1000;

/// Core's answer: kept already (this or the first version), or where to PUT it.
#[derive(Clone, PartialEq, Eq)]
pub enum Answer {
    Kept { id: i64, sha256: String },
    Upload { id: i64, key: String, url: String, headers: Vec<(String, String)> },
}

impl std::fmt::Debug for Answer {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Answer::Kept { id, sha256 } => write!(f, "Kept {{ id: {id}, sha256: {sha256} }}"),
            Answer::Upload { id, key, .. } => write!(f, "Upload {{ id: {id}, key: {key}, url: (not shown) }}"),
        }
    }
}

impl Answer {
    pub fn reply(&self) -> serde_json::Value {
        match self {
            Answer::Kept { id, sha256 } => serde_json::json!({"state": "kept", "id": id, "sha256": sha256}),
            Answer::Upload { id, key, url, headers } => serde_json::json!({
                "state": "upload", "id": id, "key": key, "url": url, "expires_seconds": PUT_SECONDS,
                "headers": headers.iter().map(|(k, v)| (k.clone(), serde_json::json!(v))).collect::<serde_json::Map<_, _>>(),
            }),
        }
    }
}

fn check(r: &Request) -> Result<(), LeaseError> {
    let refuse = |m: String| Err(LeaseError::Refused(m));
    if !KINDS.contains(&r.kind.as_str()) {
        return refuse(format!("{} is not a kind of provider capture ({})", r.kind, KINDS.join(", ")));
    }
    if !core_contract::is_date(&r.session) {
        return refuse(format!("{} is not a date written YYYY-MM-DD", r.session));
    }
    // the asset is a part of the object's key; the method is only recorded (a quote file's is its schema token, `#…@3`)
    let method_ok = !r.method.is_empty() && r.method.len() <= 100 && r.method.bytes().all(|b| b.is_ascii_graphic());
    if !is_name(&r.asset) || !is_name(&r.root) || !method_ok {
        return refuse("the asset and root are plain names, the method printable text".into());
    }
    if !(1..=MAX_OBJECT_BYTES).contains(&r.bytes) {
        return refuse(format!("an object is 1 to {MAX_OBJECT_BYTES} bytes; this one is {}", r.bytes));
    }
    if !is_hex(&r.sha256, 64) || !is_hex(&r.md5, 32) {
        return refuse("sha256 and md5 are lowercase hex digests".into());
    }
    if let Some(e) = &r.expiries {
        if r.kind != "option-eod" || e.len() > MAX_EXPIRIES || !e.iter().all(|d| core_contract::is_date(d)) {
            return refuse(format!("expiries are an option chain's, at most {MAX_EXPIRIES} dates written YYYY-MM-DD"));
        }
    }
    Ok(())
}

/// The lease's job may keep and read provider captures: a run that fills inputs (a day block, a reference-check re-run, a
/// republish), or an operator's seeding lease (`SEED`, C-173), for an asset of its profile.
async fn may(tx: &impl GenericClient, lease: &work::Held, asset: Option<&str>) -> Result<(), LeaseError> {
    if !matches!(lease.kind.as_str(), "DAY_BLOCK" | "REFCHECK" | "REPUBLISH" | SEED) {
        return Err(LeaseError::Refused(format!("job {} ({}) fills no option inputs", lease.job_id, lease.kind)));
    }
    if let Some(asset) = asset {
        let member = tx
            .query_opt("SELECT FROM core.member WHERE profile_id = $1 AND asset_key = $2", &[&lease.profile_id, &asset])
            .await
            .map_err(|e| LeaseError::Failed(db(e)))?;
        if member.is_none() {
            return Err(LeaseError::Refused(format!("{asset} is not a member of profile {}", lease.profile_id)));
        }
    }
    Ok(())
}

/// Takes a worker's offer of one object at `now` (the database's clock): kept already (the first version of its kind,
/// session, asset, root and method, whatever its bytes), or an upload URL for its content-addressed key, recorded.
pub async fn request(client: &mut Client, spaces: &Spaces, token: &str, r: &Request, now: &str) -> Result<Answer, LeaseError> {
    check(r)?;
    let failed = |e: tokio_postgres::Error| LeaseError::Failed(db(e));
    let tx = client.transaction().await.map_err(failed)?;
    let lease = work::held(&tx, token).await?;
    may(&tx, &lease, Some(&r.asset)).await?;
    if tx.query_opt("SELECT FROM core.session WHERE session = $1::text::date", &[&r.session]).await.map_err(failed)?.is_none() {
        return Err(LeaseError::Refused(format!("{} is not a session of the calendar core holds", r.session)));
    }
    let served = tx
        .query_opt(
            "SELECT provider_capture_id, sha256 FROM core.provider_capture
             WHERE kind = $1 AND session = $2::text::date AND asset_key = $3 AND root = $4 AND method = $5 AND state = 'KEPT'",
            &[&r.kind, &r.session, &r.asset, &r.root, &r.method],
        )
        .await
        .map_err(failed)?;
    if let Some(row) = served {
        // C-174: a chain kept before its offers named expiries gets them from an offer of the same bytes
        tx.execute(
            "UPDATE core.provider_capture SET expiries = $2::text[]::date[] WHERE provider_capture_id = $1 AND expiries IS NULL AND sha256 = $3 AND $2::text[] IS NOT NULL",
            &[&row.get::<_, i64>(0), &r.expiries, &r.sha256],
        )
        .await
        .map_err(failed)?;
        tx.commit().await.map_err(failed)?;
        return Ok(Answer::Kept { id: row.get(0), sha256: row.get(1) });
    }
    let key = object_key(&r.kind, &r.session, &r.asset, &r.sha256);
    let id: i64 = tx
        .query_one(
            "INSERT INTO core.provider_capture (kind, session, asset_key, root, method, sha256, md5, bytes, endpoint, bucket, object_key, state,
                                                requested_at, url_expires_at, job_id, engine_build, worker, expiries)
             VALUES ($1, $2::text::date, $3, $4, $5, $6, $7, $8, $9, $10, $11, 'REQUESTED', $12::text::timestamptz,
                     $12::text::timestamptz + make_interval(secs => $13::int), $14, $15, $16, $17::text[]::date[])
             ON CONFLICT (kind, session, asset_key, root, method, sha256) DO UPDATE
               SET state = 'REQUESTED', urls_issued = core.provider_capture.urls_issued + 1, url_expires_at = EXCLUDED.url_expires_at,
                   failure = NULL, md5 = EXCLUDED.md5, bytes = EXCLUDED.bytes, endpoint = EXCLUDED.endpoint, bucket = EXCLUDED.bucket,
                   job_id = EXCLUDED.job_id, engine_build = EXCLUDED.engine_build, worker = EXCLUDED.worker,
                   expiries = COALESCE(EXCLUDED.expiries, core.provider_capture.expiries)
             RETURNING provider_capture_id",
            &[
                &r.kind,
                &r.session,
                &r.asset,
                &r.root,
                &r.method,
                &r.sha256,
                &r.md5,
                &r.bytes,
                &spaces.endpoint(),
                &spaces.bucket(),
                &key,
                &now,
                &PUT_SECONDS,
                &lease.job_id,
                &lease.engine_build,
                &lease.worker,
                &r.expiries,
            ],
        )
        .await
        .map_err(failed)?
        .get(0);
    let at = signing_time(&tx, now).await.map_err(LeaseError::Failed)?;
    tx.commit().await.map_err(failed)?;
    let md5: Vec<u8> = (0..16).map(|i| u8::from_str_radix(&r.md5[2 * i..2 * i + 2], 16).unwrap_or(0)).collect();
    let headers = vec![("content-md5".to_owned(), base64::engine::general_purpose::STANDARD.encode(md5)), (crate::archive::META_SHA256.to_owned(), r.sha256.clone())];
    let length = r.bytes.to_string();
    let signed: Vec<(&str, &str)> = [("content-length", length.as_str())].into_iter().chain(headers.iter().map(|(k, v)| (k.as_str(), v.as_str()))).collect();
    Ok(Answer::Upload { id, url: spaces.presign_put(&key, &signed, at, PUT_SECONDS), key, headers })
}

/// The object `id`, requested by the job whose live lease `token` names, as `archive::verify` reads it back.
pub async fn target(client: &impl GenericClient, token: &str, id: i64) -> Result<Target, LeaseError> {
    let lease = work::identify(client, token).await?;
    let row = client
        .query_opt(
            "SELECT object_key, bytes, sha256, md5, state, endpoint, bucket FROM core.provider_capture WHERE provider_capture_id = $1 AND job_id = $2",
            &[&id, &lease.job_id],
        )
        .await
        .map_err(|e| LeaseError::Failed(db(e)))?
        .ok_or_else(|| LeaseError::Refused(format!("provider capture {id} is not one job {} requested", lease.job_id)))?;
    Ok(Target { archive_id: id, endpoint: row.get(5), bucket: row.get(6), key: row.get(0), bytes: row.get(1), sha256: row.get(2), md5: row.get(3), state: row.get(4) })
}

/// Records what became of the object `read` at `now`: KEPT (Ok), or FAILED with the reason; one kept first in the same
/// place (another version of the same kind, session, asset, root and method) leaves this one FAILED. Whether it is kept,
/// and the failure recorded.
pub async fn record(client: &mut Client, token: &str, read: &Target, outcome: &Result<(), String>, now: &str) -> Result<(bool, Option<String>), LeaseError> {
    let failed = |e: tokio_postgres::Error| LeaseError::Failed(db(e));
    let tx = client.transaction().await.map_err(failed)?;
    let lease = work::held(&tx, token).await?;
    let first = tx
        .query_opt(
            "SELECT k.sha256 FROM core.provider_capture p JOIN core.provider_capture k USING (kind, session, asset_key, root, method)
             WHERE p.provider_capture_id = $1 AND k.state = 'KEPT' AND k.provider_capture_id <> p.provider_capture_id",
            &[&read.archive_id],
        )
        .await
        .map_err(failed)?;
    let outcome = match (outcome, first) {
        (Ok(()), Some(row)) => Err(format!("another version ({}) was kept first", row.get::<_, String>(0))),
        (o, _) => o.clone(),
    };
    let failure = outcome.as_ref().err().map(|e| failure_text(e));
    let row = tx
        .query_opt(
            "UPDATE core.provider_capture SET state = CASE WHEN $3::text IS NULL THEN 'KEPT' ELSE 'FAILED' END,
                    kept_at = CASE WHEN $3::text IS NULL THEN $4::text::timestamptz END, failure = $3
             WHERE provider_capture_id = $1 AND job_id = $2 AND state <> 'KEPT' AND endpoint = $5 AND bucket = $6 AND object_key = $7
             RETURNING state",
            &[&read.archive_id, &lease.job_id, &failure, &now, &read.endpoint, &read.bucket, &read.key],
        )
        .await
        .map_err(failed)?;
    let kept = match row {
        Some(r) => r.get::<_, String>(0) == "KEPT",
        None => read.state == "KEPT",
    };
    tx.commit().await.map_err(failed)?;
    Ok((kept, failure))
}

/// One kept object, as a run restores it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Kept {
    pub id: i64,
    pub session: String,
    pub asset: String,
    pub root: String,
    pub method: String,
    pub sha256: String,
    pub bytes: i64,
    pub key: String,
}

/// The objects of `kind` core serves for the sessions `first`..=`last` (at most `MAX_LISTED_SESSIONS`) of the lease's
/// profile's members, kept where core signs now, oldest session first.
pub async fn kept(client: &impl GenericClient, spaces: &Spaces, token: &str, kind: &str, first: &str, last: &str) -> Result<Vec<Kept>, LeaseError> {
    if !KINDS.contains(&kind) || !core_contract::is_date(first) || !core_contract::is_date(last) {
        return Err(LeaseError::Refused(format!("a listing names a kind ({}) and two dates written YYYY-MM-DD", KINDS.join(", "))));
    }
    let lease = work::identify(client, token).await?;
    may(client, &lease, None).await?;
    let failed = |e: tokio_postgres::Error| LeaseError::Failed(db(e));
    let span: i32 = client.query_one("SELECT count(*)::int FROM core.session WHERE session BETWEEN $1::text::date AND $2::text::date", &[&first, &last]).await.map_err(failed)?.get(0);
    if span > MAX_LISTED_SESSIONS {
        return Err(LeaseError::Refused(format!("a listing covers at most {MAX_LISTED_SESSIONS} sessions; {first}..{last} holds {span}")));
    }
    let rows = client
        .query(
            "SELECT p.provider_capture_id, p.session::text, p.asset_key, p.root, p.method, p.sha256, p.bytes, p.object_key
             FROM core.provider_capture p JOIN core.member m ON m.profile_id = $5 AND m.asset_key = p.asset_key
             WHERE p.kind = $1 AND p.state = 'KEPT' AND p.session BETWEEN $2::text::date AND $3::text::date AND p.bucket = $4 AND p.endpoint = $6
             ORDER BY p.session, p.asset_key, p.provider_capture_id",
            &[&kind, &first, &last, &spaces.bucket(), &lease.profile_id, &spaces.endpoint()],
        )
        .await
        .map_err(failed)?;
    Ok(rows
        .iter()
        .map(|r| Kept { id: r.get(0), session: r.get(1), asset: r.get(2), root: r.get(3), method: r.get(4), sha256: r.get(5), bytes: r.get(6), key: r.get(7) })
        .collect())
}

/// C-173 (fix list X29): the job kind of an operator's seeding lease. A home that already holds provider captures (the
/// droplet's retained one: option chains and quote files from 2025-01-22 for every asset) offers them to core with the
/// engine's `vyreon-inputs keep FIRST LAST` under a lease; without one the first cluster runs of each window would
/// download what the droplet holds (about 2,280 bulk files for the phase-1 range at 12 a trailing hour, C-161). A
/// SEED job is opened LEASED by the operator (`seed`), is never queued, claimed, scaled or handed over (no next session),
/// and is closed by `seed_end` (a lease that expires leaves it DONE, as a job with no session left: `work::requeue`).
pub const SEED: &str = "SEED";
/// The longest a seeding lease is granted for (the whole retained home's estimate is in C-173).
pub const SEED_MAX_HOURS: f64 = 24.0;

/// An open seeding lease: its job, its token (a credential: the operator's to pass on, never stored or logged) and expiry.
pub struct Seed {
    pub job_id: i64,
    pub token: String,
    pub expires: String,
}

/// Opens a seeding lease for `worker` (who seeds: a name, as a worker's) under `build` (registered: the build whose
/// `vyreon-inputs` offers the captures) for the members of `profile`, for `hours`.
pub async fn seed(client: &mut Client, profile: &str, build: &str, worker: &str, hours: f64) -> Result<Seed, String> {
    work::worker_name(worker)?;
    if !(hours > 0.0 && hours <= SEED_MAX_HOURS) {
        return Err(format!("a seeding lease lasts more than 0 and at most {SEED_MAX_HOURS} hours"));
    }
    let tx = client.transaction().await.map_err(db)?;
    if tx.query_opt("SELECT FROM core.engine_build WHERE engine_build = $1", &[&build]).await.map_err(db)?.is_none() {
        return Err(format!("engine build {build} is not registered"));
    }
    if tx.query_opt("SELECT FROM core.member WHERE profile_id = $1 LIMIT 1", &[&profile]).await.map_err(db)?.is_none() {
        return Err(format!("profile {profile} has no members"));
    }
    // a job names a session: the calendar's last one up to today (the sessions it may keep are any of the calendar's)
    let job: i64 = tx
        .query_one(
            "INSERT INTO core.job (kind, profile_id, engine_build, first_session, last_session, next_session, state, attempts, max_attempts)
             SELECT $1, $2, $3, s, s, NULL, 'LEASED', 1, 1 FROM (SELECT max(session) AS s FROM core.session WHERE session <= current_date) x
             WHERE s IS NOT NULL RETURNING job_id",
            &[&SEED, &profile, &build],
        )
        .await
        .map_err(db)?
        .get(0);
    let lease = tx
        .query_one(
            "WITH t AS (SELECT replace(gen_random_uuid()::text || gen_random_uuid()::text, '-', '') AS token)
             INSERT INTO core.lease (job_id, worker, token_sha256, granted_at, expires_at)
             SELECT $1, $2, encode(sha256(convert_to(token, 'UTF8')), 'hex'), g.at, g.at + make_interval(secs => $3) FROM t, (SELECT clock_timestamp() AS at) g
             RETURNING (SELECT token FROM t), to_char(expires_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"')",
            &[&job, &worker, &(hours * 3600.0)],
        )
        .await
        .map_err(db)?;
    crate::notice::log(&tx, &format!("Seeding lease job {job} opened for {worker} under build {build} ({hours} h): a home's provider captures offered to core.")).await?;
    tx.commit().await.map_err(db)?;
    Ok(Seed { job_id: job, token: lease.get(0), expires: lease.get(1) })
}

/// Closes the seeding job `job`: its lease ended, the job DONE. Returns what it kept: (kind, objects, bytes), each kind.
pub async fn seed_end(client: &mut Client, job: i64) -> Result<Vec<(String, i64, i64)>, String> {
    let tx = client.transaction().await.map_err(db)?;
    let state: Option<String> = tx.query_opt("SELECT state FROM core.job WHERE job_id = $1 AND kind = $2 FOR UPDATE", &[&job, &SEED]).await.map_err(db)?.map(|r| r.get(0));
    match state.as_deref() {
        None => return Err(format!("job {job} is not a seeding job")),
        Some("LEASED") => {
            tx.execute("UPDATE core.lease SET ended_at = now(), outcome = 'DONE' WHERE job_id = $1 AND ended_at IS NULL", &[&job]).await.map_err(db)?;
            tx.execute("UPDATE core.job SET state = 'DONE', finished_at = now() WHERE job_id = $1", &[&job]).await.map_err(db)?;
        }
        Some(_) => {}
    }
    let kept = tx
        .query(
            "SELECT kind, count(*), COALESCE(sum(bytes), 0)::bigint FROM core.provider_capture WHERE job_id = $1 AND state = 'KEPT' GROUP BY 1 ORDER BY 1",
            &[&job],
        )
        .await
        .map_err(db)?
        .iter()
        .map(|r| (r.get(0), r.get(1), r.get(2)))
        .collect();
    tx.commit().await.map_err(db)?;
    Ok(kept)
}
