-- C-141 (fix list C5; AGENTS.md "Running the build": "every merge into the engine's release line computes one real day
-- on one node before it can ship, and is compared with the last good build"): the canary's verdict is recorded
-- (`vyreon-core canary ... --verdict --record`, run by release.sh's last step), and a build is proven (C-086: its
-- backfill ramps past one day block at a time) only once a passed canary is recorded for it, as well as one real day
-- published clean. Admission alone (C-014 (b): a non-empty evidence object) no longer lets a build reach many nodes.
SET LOCAL lock_timeout = '10s';
SET LOCAL statement_timeout = '60s';

CREATE TABLE core.build_canary (
    engine_build text        NOT NULL REFERENCES core.engine_build,
    good_build   text        NOT NULL,
    days         text[]      NOT NULL,
    report       text        NOT NULL,      -- the report as printed, the verdict's lines last
    recorded_at  timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (engine_build, recorded_at)
);

CREATE OR REPLACE FUNCTION core.build_proven(p_build text) RETURNS boolean
    LANGUAGE sql STABLE SET search_path = pg_catalog, pg_temp AS $$
    SELECT EXISTS (SELECT FROM core.build_canary c WHERE c.engine_build = p_build)
       AND EXISTS (
        SELECT FROM vyreon.day_revision d
        JOIN core.revision_tally td ON td.revision_id = d.revision_id
        JOIN vyreon.day_revision l ON l.base_revision = d.revision_id AND l.day_local AND l.state = 'PUBLISHED'
        JOIN core.revision_tally tl ON tl.revision_id = l.revision_id
        WHERE d.engine_build = p_build AND d.state = 'PUBLISHED' AND d.base_revision IS NULL AND d.republish_scope IS NULL
          AND td.slots > 0 AND cardinality(td.whole_faults) = 0 AND cardinality(tl.whole_faults) = 0)
$$;
