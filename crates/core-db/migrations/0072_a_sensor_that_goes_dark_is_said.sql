-- C-103 (owner, 2026-11-28): a sensor that goes dark across assets is a problem of its own. On 2026-11-24 the
-- macro sensor's industrial-production input changed base at the source and part of CDD-MACRO01 was withheld on
-- all 64 assets, every day for four days, and nothing said so. The watch now compares each published session
-- with the session before it (`coverage::dark`) and opens SENSOR_WENT_DARK. Additive: two small tables of core's
-- own and the problems' constraint.
SET LOCAL lock_timeout = '10s';
SET LOCAL statement_timeout = '60s';

-- The dark sensors as the watch last read them, after its minute's counting. The check reads only this (it holds
-- the problems' lock, under which no measurement is read).
CREATE TABLE core.sensor_dark (
    profile_id     text   NOT NULL,
    measurement_id text   NOT NULL,
    -- the session it went dark, and the last published session of the same unbroken run of sessions
    since          date   NOT NULL,
    latest         date   NOT NULL CHECK (latest >= since),
    sessions       bigint NOT NULL CHECK (sessions > 0),
    -- the reason stated on `since`, on `lost` of the `was_complete` objects complete the session before
    reason         text   NOT NULL,
    was_complete   bigint NOT NULL CHECK (was_complete > 0),
    lost           bigint NOT NULL CHECK (lost > 0 AND lost <= was_complete),
    PRIMARY KEY (profile_id, measurement_id, since)
);
-- What that read was made from (the published base revisions, the revisions counted, the calendar), so a minute
-- in which none of it changed reads nothing again.
CREATE TABLE core.sensor_dark_read (
    profile_id text        PRIMARY KEY,
    stands     text        NOT NULL,
    read_at    timestamptz NOT NULL
);

ALTER TABLE core.problem DROP CONSTRAINT problem_kind_check;
ALTER TABLE core.problem ADD CONSTRAINT problem_kind_check
    CHECK (kind IN ('SESSION_LATE', 'REPORT_AT_RISK', 'QUEUE_PAUSED', 'JOB_FAILED', 'PROVIDER_AUTH',
                    'PROVIDER_ERRORS', 'DATABASE_FULL', 'CALENDAR_END', 'NOT_DERIVED', 'DAILY_STOPPED',
                    'ARCHIVE_MISSING', 'REFCHECK_DISAGREES', 'REFCHECK_NOT_RUN', 'STALLED', 'CLAIMS_EMPTY',
                    'WAL_ARCHIVING', 'BACKUP_STALE', 'WATCH_FAILING', 'JOB_THRASHING', 'NO_PROGRESS', 'DAY_REFUSED',
                    'SPEND', 'STOP_RULE', 'PROVIDER_THROTTLED', 'SENSOR_WENT_DARK'));
