-- C-115 (plan line 5.9), C-116 (5.10), C-117 (5.13). Additive: core's own tables and the problems' constraint.
SET LOCAL lock_timeout = '10s';
SET LOCAL statement_timeout = '60s';

-- C-117: what each tape day recorded per asset (engine D-574, plan line 4.2.4b: PCR-UACT-I01's observations), written by
-- the watch's count beside the tallies: bins scheduled, bins with trade messages, bins with quote messages, and the
-- capture ratio (D-569's tape-counted day volume over the official, NULL when absent).
CREATE TABLE core.tape_bins (
    revision_id      bigint  NOT NULL REFERENCES vyreon.day_revision ON DELETE CASCADE,
    represented_date date    NOT NULL,
    object_id        text    NOT NULL,
    bins_scheduled   integer NOT NULL CHECK (bins_scheduled >= 0),
    trades_present   integer NOT NULL CHECK (trades_present >= 0),
    quotes_present   integer NOT NULL CHECK (quotes_present >= 0),
    capture_ratio    float8,
    PRIMARY KEY (revision_id, object_id)
);
CREATE INDEX tape_bins_by_object ON core.tape_bins (object_id, represented_date);

-- C-115: each published base revision's final-slot shares (engine D-577 `report.final_slots`) judged once against the
-- record of the base revisions before it; a departing day queued for a retry once.
CREATE TABLE core.share_judged (
    revision_id            bigint      PRIMARY KEY REFERENCES vyreon.day_revision ON DELETE CASCADE,
    represented_date       date        NOT NULL,
    profile_id             text        NOT NULL,
    engine_fault_share     float8      NOT NULL,
    missing_share          float8      NOT NULL,
    -- the record's maxima and its size (NULL maxima: no record yet, not judged)
    record_sessions        integer     NOT NULL,
    record_fault_max       float8,
    record_missing_max     float8,
    departed               boolean     NOT NULL,
    retry_job              bigint      REFERENCES core.job,
    judged_at              timestamptz NOT NULL DEFAULT clock_timestamp()
);
CREATE INDEX share_judged_by_day ON core.share_judged (profile_id, represented_date);

-- C-116: a held refused day queued again by itself, once per day and profile.
CREATE TABLE core.refusal_retry (
    profile_id text        NOT NULL,
    session    date        NOT NULL,
    job_id     bigint      NOT NULL REFERENCES core.job,
    retried_at timestamptz NOT NULL DEFAULT clock_timestamp(),
    PRIMARY KEY (profile_id, session)
);

ALTER TABLE core.problem DROP CONSTRAINT problem_kind_check;
ALTER TABLE core.problem ADD CONSTRAINT problem_kind_check
    CHECK (kind IN ('SESSION_LATE', 'REPORT_AT_RISK', 'QUEUE_PAUSED', 'JOB_FAILED', 'PROVIDER_AUTH',
                    'PROVIDER_ERRORS', 'DATABASE_FULL', 'CALENDAR_END', 'NOT_DERIVED', 'DAILY_STOPPED',
                    'ARCHIVE_MISSING', 'REFCHECK_DISAGREES', 'REFCHECK_NOT_RUN', 'STALLED', 'CLAIMS_EMPTY',
                    'WAL_ARCHIVING', 'BACKUP_STALE', 'WATCH_FAILING', 'JOB_THRASHING', 'NO_PROGRESS', 'DAY_REFUSED',
                    'SPEND', 'STOP_RULE', 'PROVIDER_THROTTLED', 'SENSOR_WENT_DARK', 'SHARE_DEPARTED', 'TAPE_BINS_DEPARTED', 'TAPE_CAPTURE_LOW'));
