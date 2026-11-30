-- C-122 (plan line 2.20; owner, 2026-11-30: "about every 50th built day checked standalone as it lands"): under the
-- sample plan, while a build runs, every `stride`-th day its day blocks publish (in publication order within the build,
-- the nightly days aside: each of those is checked already) is sampled as `build_stride` when it publishes, so the
-- watch's re-run (C-073) checks it during the build, not after it. The stride is the plan's (an operations setting,
-- `vyreon-core refcheck stride`, 50 by default; NULL: off). It locks only core's own small tables.
SET LOCAL lock_timeout = '10s';
SET LOCAL statement_timeout = '60s';

ALTER TABLE core.refcheck_plan ADD COLUMN stride integer DEFAULT 50 CHECK (stride IS NULL OR stride >= 1);

ALTER TABLE core.refcheck_sample DROP CONSTRAINT refcheck_sample_reason_check;
ALTER TABLE core.refcheck_sample ADD CONSTRAINT refcheck_sample_reason_check
    CHECK (reason IN ('random', 'unusual', 'canary', 'build_stride'));
-- a `build_stride` day: the build that published it, its position in the build's publication order and the stride then
ALTER TABLE core.refcheck_sample ADD COLUMN engine_build text, ADD COLUMN position integer, ADD COLUMN stride integer;
