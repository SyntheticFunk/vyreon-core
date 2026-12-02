-- C-140 (owner, 2026-12-01 17:15 MT, after Intrinio's bulk-download warning of the same day: 2,802 tape attempts over
-- 883 sessions since 2026-11-17): a worker asks core before it opens each replay file, and core grants it against a
-- trailing hour (`VYREON_CORE_REPLAY_FILES_PER_HOUR`, 12) or answers wait. A grant is one file downloaded (the grant
-- table is the daily "replay files downloaded" line's source). A file resumed after its presigned link expired is the
-- same download and asks nothing. The daily session's work (priority 1) asking holds every other asker back.
SET LOCAL lock_timeout = '10s';
SET LOCAL statement_timeout = '60s';

CREATE TABLE core.replay_grant (
    replay_grant_id bigint      GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    worker          text        NOT NULL,
    job_id          bigint      NOT NULL REFERENCES core.job,
    object          text        NOT NULL,          -- the tape and the session, as the worker names them
    priority        smallint    NOT NULL,
    granted_at      timestamptz NOT NULL DEFAULT clock_timestamp()
);
CREATE INDEX replay_grant_by_time ON core.replay_grant (granted_at);

-- the askers told to wait, each worker's latest ask (a priority-1 ask within `budget::REPLAY_ASK_SECONDS` holds
-- the others back)
CREATE TABLE core.replay_ask (
    worker   text        PRIMARY KEY,
    priority smallint    NOT NULL,
    asked_at timestamptz NOT NULL
);
