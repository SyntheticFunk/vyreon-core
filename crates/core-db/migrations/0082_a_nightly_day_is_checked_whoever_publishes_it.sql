-- C-123 (release audit 2026-11-30, core 2, core.agy 4.4, 5.1, 5.2): a nightly day is a session the daily scheduler handled
-- (`core.daily_session`, C-051), whoever publishes its base: the daily block, its retry (C-115, C-116) or a republish
-- (C-074). C-119 judged it by the lease of the base's publisher (a DAY_BLOCK at priority 1), so a retried or republished
-- nightly day was no longer expected to be checked. The lease's test is kept beside it. It locks only core's own functions.
SET LOCAL lock_timeout = '10s';
SET LOCAL statement_timeout = '60s';

CREATE FUNCTION core.refcheck_nightly(p_profile text, p_day date) RETURNS boolean LANGUAGE sql STABLE AS $$
    SELECT EXISTS (SELECT FROM core.daily_session d WHERE d.profile_id = p_profile AND d.session = p_day)
$$;

CREATE OR REPLACE FUNCTION core.refcheck_expected(p_profile text, p_day date, p_base bigint) RETURNS boolean LANGUAGE sql STABLE AS $$
    SELECT NOT EXISTS (SELECT FROM core.refcheck_plan p WHERE p.profile_id = p_profile AND p.mode = 'sample')
        OR EXISTS (SELECT FROM core.refcheck_sample s WHERE s.profile_id = p_profile AND s.session = p_day)
        OR core.refcheck_nightly(p_profile, p_day)
        OR EXISTS (SELECT FROM core.lease_revision lr JOIN core.lease l USING (lease_id) JOIN core.job j USING (job_id)
                   WHERE lr.revision_id = p_base AND j.kind = 'DAY_BLOCK' AND j.priority = 1)
$$;
