-- C-123 (release audit 2026-11-30, core.agy 9.2): the job an incomplete day (C-109) names as computing it again is one still
-- to compute it: its cursor not past the day (`next_session`, as the re-run's `replacing` reads it), and not a compare-only
-- block, which publishes nothing. The original span named a block that had moved past the day. It locks only core's
-- own function.
SET LOCAL lock_timeout = '10s';
SET LOCAL statement_timeout = '60s';

CREATE OR REPLACE FUNCTION core.session_incomplete(p_session date) RETURNS jsonb LANGUAGE sql STABLE AS $$
    SELECT jsonb_build_object('code', 'DAY_LOCAL_NOT_PUBLISHED',
                              'detail', 'base revision ' || b.revision_id || ' is published; no day-local derived revision is published on it'
                                        || COALESCE((SELECT ', job ' || j.job_id || ' computes the day again'
                                                     FROM core.job j
                                                     WHERE j.kind = 'DAY_BLOCK' AND j.profile_id = b.profile_id AND j.state IN ('QUEUED', 'LEASED')
                                                       AND p_session BETWEEN j.next_session AND j.last_session
                                                       AND NOT COALESCE(j.scope @> '{"compare_only": true}', false)
                                                     ORDER BY j.job_id DESC LIMIT 1), ''))
    FROM vyreon.day_revision b
    WHERE b.represented_date = p_session AND b.state = 'PUBLISHED' AND b.base_revision IS NULL
      AND NOT EXISTS (SELECT FROM vyreon.day_revision l
                      WHERE l.base_revision = b.revision_id AND l.represented_date = b.represented_date AND l.state = 'PUBLISHED' AND l.day_local)
    ORDER BY b.revision_id DESC LIMIT 1
$$;
