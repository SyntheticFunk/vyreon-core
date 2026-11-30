-- C-109 (plan line 5.8, owner 2026-11-28 decision 2.10c: "core no longer takes a published base down; the day stays
-- published, is marked incomplete, and its second part is queued again"). C-063/C-064 (migration 0039) superseded a
-- day's published base when its day block ended for good before its day-local revision was published on it. The base
-- is the day's own data (wrong against what?): it now stays PUBLISHED, the day is recorded here as incomplete, and the
-- day is queued again (a failed block's day once, as its own one-day block; a drained block's day is carried to the
-- successor's job as before). `core.dropped_base` keeps its rows (none on the first build's cluster: read 2026-11-29)
-- and gains none.
SET LOCAL lock_timeout = '10s';
SET LOCAL statement_timeout = '60s';

CREATE TABLE core.incomplete_base (
    incomplete_id    bigint      GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    revision_id      bigint      NOT NULL REFERENCES vyreon.day_revision,
    -- the day block that ended without the day-local revision
    job_id           bigint      NOT NULL REFERENCES core.job,
    represented_date date        NOT NULL,
    profile_id       text        NOT NULL,
    -- how the block ended: FAILED (set aside), CANCELLED (by hand) or DRAINED (carried to a successor's job)
    ended            text        NOT NULL CHECK (ended IN ('FAILED', 'CANCELLED', 'DRAINED')),
    -- the job that computes the day again (a requeued one-day block, or the successor's carried block); NULL when
    -- none was queued (a cancellation, or a requeue that itself failed: the day stands incomplete for the operator)
    requeued_job     bigint      REFERENCES core.job,
    marked_at        timestamptz NOT NULL DEFAULT clock_timestamp()
);
-- one row each time a block ends so (a block queued again that ends again adds its own)
CREATE INDEX incomplete_base_by_job ON core.incomplete_base (job_id);
CREATE INDEX incomplete_base_by_day ON core.incomplete_base (represented_date, profile_id);
CREATE INDEX incomplete_base_by_requeue ON core.incomplete_base (requeued_job) WHERE requeued_job IS NOT NULL;

-- A failed day's cause (0039), its detail opening with the base its job left published and incomplete. A base that
-- 0039 superseded keeps its words.
CREATE OR REPLACE FUNCTION core.job_failure_cause(p_job bigint) RETURNS jsonb LANGUAGE sql STABLE AS $$
    SELECT CASE WHEN i.revision_id IS NOT NULL
                THEN jsonb_set(c.cause, '{detail}', to_jsonb('base revision ' || i.revision_id
                                                             || ' published, its day-local revision not: the day stands incomplete'
                                                             || COALESCE(' (queued again as job ' || i.requeued_job || ')', '')
                                                             || '; ' || (c.cause->>'detail')))
                WHEN d.revision_id IS NOT NULL
                THEN jsonb_set(c.cause, '{detail}', to_jsonb('base revision ' || d.revision_id
                                                             || ' superseded, no day-local revision was published on it; ' || (c.cause->>'detail')))
                ELSE c.cause
           END
    FROM (SELECT core.failure_cause(COALESCE(
              (SELECT COALESCE(e.message, l.failure) FROM core.lease l LEFT JOIN core.job_evidence e ON e.lease_id = l.lease_id
               WHERE l.job_id = p_job AND l.outcome IN ('FAILED', 'EXPIRED') ORDER BY l.lease_id DESC LIMIT 1),
              'no reason recorded')) AS cause) c
    LEFT JOIN LATERAL (SELECT b.revision_id FROM core.dropped_base b WHERE b.job_id = p_job ORDER BY b.revision_id DESC LIMIT 1) d ON true
    LEFT JOIN LATERAL (SELECT b.revision_id, b.requeued_job FROM core.incomplete_base b WHERE b.job_id = p_job ORDER BY b.incomplete_id DESC LIMIT 1) i ON true
$$;

-- What the reader states on a published session whose base has no published day-local revision on it (C-109): the
-- day is incomplete, `{code, detail}`; NULL on every other session. Read from the revisions' states, so it holds
-- whatever ended the block (and a base published by hand); the job that computes the day again is named when one is
-- queued or running.
CREATE FUNCTION core.session_incomplete(p_session date) RETURNS jsonb LANGUAGE sql STABLE AS $$
    SELECT jsonb_build_object('code', 'DAY_LOCAL_NOT_PUBLISHED',
                              'detail', 'base revision ' || b.revision_id || ' is published; no day-local derived revision is published on it'
                                        || COALESCE((SELECT ', job ' || j.job_id || ' computes the day again'
                                                     FROM core.job j
                                                     WHERE j.kind = 'DAY_BLOCK' AND j.profile_id = b.profile_id AND j.state IN ('QUEUED', 'LEASED')
                                                       AND p_session BETWEEN j.first_session AND j.last_session
                                                     ORDER BY j.job_id DESC LIMIT 1), ''))
    FROM vyreon.day_revision b
    WHERE b.represented_date = p_session AND b.state = 'PUBLISHED' AND b.base_revision IS NULL
      AND NOT EXISTS (SELECT FROM vyreon.day_revision l
                      WHERE l.base_revision = b.revision_id AND l.represented_date = b.represented_date AND l.state = 'PUBLISHED' AND l.day_local)
    ORDER BY b.revision_id DESC LIMIT 1
$$;
