-- C-123 (release audit 2026-11-30, core R6, core.agy 8.1): a discovered option adjustment (C-118) reported again for the
-- same asset, ex-date and kind with another figure no longer leaves the first figure with the second report's earlier
-- `first_seen` and drops the second in silence: the kept row stays as it was (figure, first sighting, lease), the other
-- report is kept beside it here, and the watch says it (ADJUSTMENT_CONFLICT) until the owner rules. Which figure is
-- served stays the first arrival's: core judges no figure (the engine's record is the measurement).
SET LOCAL lock_timeout = '10s';
SET LOCAL statement_timeout = '60s';

CREATE TABLE core.adjustment_conflict (
    asset_key     text        NOT NULL,
    ex_date       date        NOT NULL,
    kind          text        NOT NULL,
    n             float8,
    strike_offset float8,
    root          text,
    first_seen    date        NOT NULL,
    source        text        NOT NULL,
    lease_id      bigint      NOT NULL REFERENCES core.lease,
    reported_at   timestamptz NOT NULL DEFAULT clock_timestamp(),
    FOREIGN KEY (asset_key, ex_date, kind) REFERENCES core.adjustment_discovered
);

ALTER TABLE core.problem DROP CONSTRAINT problem_kind_check;
ALTER TABLE core.problem ADD CONSTRAINT problem_kind_check
    CHECK (kind IN ('SESSION_LATE', 'REPORT_AT_RISK', 'QUEUE_PAUSED', 'JOB_FAILED', 'PROVIDER_AUTH',
                    'PROVIDER_ERRORS', 'DATABASE_FULL', 'CALENDAR_END', 'NOT_DERIVED', 'DAILY_STOPPED',
                    'ARCHIVE_MISSING', 'REFCHECK_DISAGREES', 'REFCHECK_NOT_RUN', 'STALLED', 'CLAIMS_EMPTY',
                    'WAL_ARCHIVING', 'BACKUP_STALE', 'WATCH_FAILING', 'JOB_THRASHING', 'NO_PROGRESS', 'DAY_REFUSED',
                    'SPEND', 'STOP_RULE', 'PROVIDER_THROTTLED', 'SENSOR_WENT_DARK', 'SHARE_DEPARTED', 'TAPE_BINS_DEPARTED', 'TAPE_CAPTURE_LOW',
                    'ADJUSTMENT_CONFLICT'));
