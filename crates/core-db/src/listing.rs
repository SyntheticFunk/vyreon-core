//! C-215 (fix list X52; C-170): the provider's statement of each member's listing exchange against core's dated record.
//! The provider's security record states one listing exchange, its current one, and its pages repeat it for every past
//! session; Intrinio restated ARKK's from ARCX to BATS for its whole history on 2026-11-24 (P-25), seen only by an agent
//! looking. Core reads each member's record once a day (`core_api::listings::Provider`) and keeps the statement here with
//! the open span of its own record; the watch says a member whose newest statement disagrees (LISTING_DISAGREES): for a
//! member the record names, with its open span (the record or the provider is behind); for one it does not, with the
//! first statement kept (a transfer the record does not hold yet: the tape reader would read every re-captured session of
//! it under the new exchange). It resolves when they agree again: a new span committed, or the provider's statement back.
use tokio_postgres::GenericClient;

fn db(e: tokio_postgres::Error) -> String {
    e.as_db_error().map_or_else(|| e.to_string(), |d| d.message().to_owned())
}

/// Keeps one member's reading: the provider's statement (`Ok(None)`: the record states none) or why it could not be
/// read, beside the open span's exchange of the record (None: the record does not name the asset).
pub async fn put(c: &impl GenericClient, asset: &str, security_id: &str, stated: Result<Option<&str>, &str>, recorded: Option<&str>) -> Result<(), String> {
    let (mic, error) = match stated {
        Ok(m) => (m, None),
        Err(e) => (None, Some(e)),
    };
    c.execute(
        "INSERT INTO core.listing_reading (asset_key, security_id, stated_mic, recorded_mic, error) VALUES ($1, $2, $3, $4, $5)",
        &[&asset, &security_id, &mic, &recorded, &error],
    )
    .await
    .map_err(db)?;
    Ok(())
}

/// The watch's part: one LISTING_DISAGREES per member whose newest read statement disagrees. Err (the watch says it
/// failing) when the newest reading of every member read is an error: the check cannot look.
pub async fn found(c: &impl GenericClient) -> Result<Vec<crate::watch::Found>, String> {
    let rows = c
        .query(
            "WITH newest AS (SELECT DISTINCT ON (asset_key) asset_key, stated_mic, recorded_mic, error, read_at FROM core.listing_reading
                             ORDER BY asset_key, read_at DESC, reading_id DESC),
                  first AS (SELECT DISTINCT ON (asset_key) asset_key, stated_mic AS first_mic, read_at AS first_at FROM core.listing_reading
                            WHERE stated_mic IS NOT NULL ORDER BY asset_key, read_at, reading_id)
             SELECT n.asset_key, n.stated_mic, n.recorded_mic, n.error, f.first_mic, to_char(f.first_at AT TIME ZONE 'UTC', 'YYYY-MM-DD')
             FROM newest n LEFT JOIN first f USING (asset_key) ORDER BY n.asset_key",
            &[],
        )
        .await
        .map_err(db)?;
    if !rows.is_empty() && rows.iter().all(|r| r.get::<_, Option<String>>(3).is_some()) {
        return Err(format!("the provider's security records could not be read ({})", rows[0].get::<_, String>(3)));
    }
    let mut found = Vec::new();
    for r in rows {
        let (asset, stated, recorded, first, since): (String, Option<String>, Option<String>, Option<String>, Option<String>) = (r.get(0), r.get(1), r.get(2), r.get(4), r.get(5));
        let Some(stated) = stated else { continue };
        let summary = match (recorded, first) {
            (Some(rec), _) if rec != stated => format!("Listing exchange of {asset}: the provider states {stated} now, core's listing record {rec} (its open span)"),
            (None, Some(first)) if first != stated => {
                format!("Listing exchange of {asset}: the provider states {stated} now, {first} when first read ({}); core's listing record names no transfer", since.unwrap_or_default())
            }
            _ => continue,
        };
        found.push(crate::watch::Found { kind: "LISTING_DISAGREES", key: asset, summary, command: "vyreon-core listings".into(), detail: None });
    }
    Ok(found)
}
