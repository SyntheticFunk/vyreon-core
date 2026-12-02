-- C-151 (fix list X4): a day block (and a republish that reads the tapes) waits only for the tape jobs of the sessions its
-- days read: the engine's tape history, the 252 calendar sessions before its first day (D-310: INT-TEMP-EVC01's baseline,
-- `vyreon-cli/src/day_inputs.rs` TAPE_HISTORY_SESSIONS, "No other reader opens a tape before T's"), through its last. Before,
-- it waited for every unfinished tape job up to its last session (C-025): during a tape backfill reaching back to
-- 2023-05-24, the nightly would wait for all of it (about 1,800 replay files at C-140's 12 an hour, six days). The claim takes
-- the tape jobs inside a queued nightly's window first (`work::claim_as`).
SET LOCAL lock_timeout = '10s';
SET LOCAL statement_timeout = '60s';

-- The first session of the tape history of a day block starting on `p_first`: the 252nd calendar session before it, or
-- -infinity when the calendar holds fewer before it.
CREATE FUNCTION core.tape_history_start(p_first date) RETURNS date
LANGUAGE sql STABLE AS $$
    SELECT COALESCE((SELECT s.session FROM core.session s WHERE s.session < p_first ORDER BY s.session DESC OFFSET 251 LIMIT 1), '-infinity'::date)
$$;

CREATE OR REPLACE VIEW core.claimable_job AS
    SELECT j.*
    FROM core.job j JOIN core.engine_build b USING (engine_build)
    WHERE j.state = 'QUEUED' AND j.next_session IS NOT NULL
      AND b.admitted_at IS NOT NULL AND b.withdrawn_at IS NULL
      AND NOT (SELECT paused FROM core.queue_control)
      -- (C-074, release-2 audit, Codex 9: a republish that reads the tapes waits for them as a day block does)
      -- C-151 (fix list X4): only the tapes its days read, the 252 sessions before its first through its last (engine
      -- D-310, `core.tape_history_start`); before, every unfinished tape job up to its last session, the whole tape backfill
      -- C-101: a tape job that FAILED for the last time holds nothing back: the block's own fill captures the
      -- tapes core holds no cache of (engine D-358), and the failed job is JOB_FAILED's to say
      AND ((j.kind <> 'DAY_BLOCK' AND NOT (j.kind = 'REPUBLISH' AND COALESCE(j.scope->'categories' ? 'consolidated', false))) OR NOT EXISTS (
              SELECT FROM core.job t
              WHERE t.kind = 'TAPE' AND t.first_session BETWEEN core.tape_history_start(j.first_session) AND j.last_session
                AND t.state NOT IN ('DONE', 'CANCELLED', 'FAILED')
                AND NOT COALESCE(t.scope @> '{"verify": true}', false)))
      AND (j.kind <> 'ORDERED_PASS' OR (
              core.day_published(j.first_session, j.profile_id, j.engine_build)
              AND NOT EXISTS (SELECT FROM core.job o
                              WHERE o.kind = 'ORDERED_PASS' AND o.profile_id = j.profile_id
                                AND o.first_session < j.first_session AND o.state NOT IN ('DONE', 'CANCELLED')
                                AND core.build_runs(o.engine_build)
                                AND (core.day_published(o.first_session, o.profile_id, o.engine_build)
                                     OR EXISTS (SELECT FROM core.job p
                                                WHERE p.kind = 'DAY_BLOCK' AND p.profile_id = o.profile_id AND p.state IN ('QUEUED', 'LEASED')
                                                  AND o.first_session BETWEEN p.first_session AND p.last_session)
                                     OR NOT (EXISTS (SELECT FROM core.job c
                                                     WHERE c.kind = 'DAY_BLOCK' AND c.profile_id = o.profile_id
                                                       AND o.first_session BETWEEN c.first_session AND c.last_session
                                                       AND core.build_runs(c.engine_build)
                                                       AND (c.state <> 'DONE'
                                                            OR EXISTS (SELECT FROM vyreon.day_revision r
                                                                       WHERE r.represented_date = o.first_session AND r.profile_id = o.profile_id
                                                                         AND r.state = 'PUBLISHED' AND r.base_revision IS NULL)))
                                             OR EXISTS (SELECT FROM core.omitted_session m
                                                        WHERE m.session = o.first_session AND m.profile_id = o.profile_id
                                                          AND core.omission_current(m.omission_id)))))
              AND NOT EXISTS (SELECT FROM core.job d
                              WHERE d.kind = 'DAY_BLOCK' AND d.profile_id = j.profile_id
                                AND d.state NOT IN ('DONE', 'CANCELLED', 'FAILED') AND d.next_session <= j.first_session)
              AND NOT EXISTS (SELECT FROM core.job r
                              WHERE r.kind = 'REPUBLISH' AND r.profile_id = j.profile_id
                                AND r.state IN ('QUEUED', 'LEASED') AND r.first_session <= j.first_session
                                AND core.build_runs(r.engine_build))));

