-- C-119 (plan line 5.4): the reference check as its own queued job (REFCHECK, C-073) on a sample of the build's days, every
-- nightly day and every canary day, the in-block check off by the workers' setting (VYREON_REFCHECK=off). Until a profile's
-- plan says `sample`, every published day is expected to be checked, as before.
SET LOCAL lock_timeout = '10s';
SET LOCAL statement_timeout = '60s';

-- The profile's reference-check plan: `sample` once the operator chose the sample (`vyreon-core refcheck sample`).
CREATE TABLE core.refcheck_plan (
    profile_id text        PRIMARY KEY,
    mode       text        NOT NULL CHECK (mode IN ('all', 'sample')),
    seed       bigint,
    chosen_at  timestamptz NOT NULL DEFAULT clock_timestamp()
);

-- The sampled sessions and why each: `random` (stratified across months, the plan's seed), `unusual` (a day the engine's
-- DLM-UNUSUALNESS flags on some asset), `canary` (a canary day, plan 6.6).
CREATE TABLE core.refcheck_sample (
    profile_id text        NOT NULL,
    session    date        NOT NULL,
    reason     text        NOT NULL CHECK (reason IN ('random', 'unusual', 'canary')),
    seed       bigint,
    chosen_at  timestamptz NOT NULL DEFAULT clock_timestamp(),
    PRIMARY KEY (profile_id, session, reason)
);

-- Whether the published day `p_day` of base revision `p_base` is expected to be checked: every day while the profile's plan
-- is not `sample`; under it, a sampled day, or a nightly day (its base published by a daily block, priority 1).
CREATE FUNCTION core.refcheck_expected(p_profile text, p_day date, p_base bigint) RETURNS boolean LANGUAGE sql STABLE AS $$
    SELECT NOT EXISTS (SELECT FROM core.refcheck_plan p WHERE p.profile_id = p_profile AND p.mode = 'sample')
        OR EXISTS (SELECT FROM core.refcheck_sample s WHERE s.profile_id = p_profile AND s.session = p_day)
        OR EXISTS (SELECT FROM core.lease_revision lr JOIN core.lease l USING (lease_id) JOIN core.job j USING (job_id)
                   WHERE lr.revision_id = p_base AND j.kind = 'DAY_BLOCK' AND j.priority = 1)
$$;
