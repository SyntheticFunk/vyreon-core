-- C-215 (fix list X52; C-170): once a day core reads each member's security record from the provider
-- (`/securities/{id}`, its `listing_exchange_mic`, `core_api::listings::Provider`) and keeps it here beside the open span of
-- core's dated listing record (`data/listings.json`) as that build knows it. The watch says a member whose newest
-- statement disagrees with the open span, or, for a member the record does not name, with the provider's first statement
-- kept here (LISTING_DISAGREES): the provider restated ARKK's listing for its whole history on 2026-11-24 (P-25) and only an
-- agent looking noticed. A read that failed is kept with why. Additive; it locks only core's own tables.
SET LOCAL lock_timeout = '10s';
SET LOCAL statement_timeout = '60s';

CREATE TABLE core.listing_reading (
    reading_id   bigint      GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    read_at      timestamptz NOT NULL DEFAULT clock_timestamp(),
    asset_key    text        NOT NULL,
    security_id  text        NOT NULL,
    -- the provider's `listing_exchange_mic`; NULL when the record states none or could not be read
    stated_mic   text,
    -- the open span's exchange in the build's listing record; NULL when the record does not name the asset
    recorded_mic text,
    -- why the record could not be read (no key, a refusal, no such field); NULL when read
    error        text,
    CHECK (error IS NULL OR stated_mic IS NULL)
);
CREATE INDEX listing_reading_by_asset ON core.listing_reading (asset_key, read_at);

ALTER TABLE core.problem DROP CONSTRAINT problem_kind_check;
ALTER TABLE core.problem ADD CONSTRAINT problem_kind_check
    CHECK (kind IN ('SESSION_LATE', 'REPORT_AT_RISK', 'QUEUE_PAUSED', 'JOB_FAILED', 'PROVIDER_AUTH',
                    'PROVIDER_ERRORS', 'DATABASE_FULL', 'CALENDAR_END', 'NOT_DERIVED', 'DAILY_STOPPED',
                    'ARCHIVE_MISSING', 'REFCHECK_DISAGREES', 'REFCHECK_NOT_RUN', 'STALLED', 'CLAIMS_EMPTY',
                    'WAL_ARCHIVING', 'BACKUP_STALE', 'WATCH_FAILING', 'JOB_THRASHING', 'NO_PROGRESS', 'DAY_REFUSED',
                    'SPEND', 'STOP_RULE', 'PROVIDER_THROTTLED', 'SENSOR_WENT_DARK', 'SHARE_DEPARTED', 'TAPE_BINS_DEPARTED', 'TAPE_CAPTURE_LOW',
                    'ADJUSTMENT_CONFLICT', 'TRADES_API_NOT_RECORDED', 'LISTING_DISAGREES'));
