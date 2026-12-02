-- C-190 (fix list X64; census 6.0 (d), (f)): the counts (`census::stated`) state CDD-FND01's quarterly-only piece of an
-- annual-only filer (`<base>.sequential_difference`, NOT_APPLICABLE with a NOT_APPLICABLE comparison) at a grain of its own,
-- `regime_10q`, which the scorecard classes by the filer's dated regime (`coverage::FILING_REGIMES`). Additive: a revision
-- counted before keeps its counts (the piece stays at `coordinate`, NOT APPLICABLE by `NOT_APPLICABLE_FACTS`' CDD-FND01 row);
-- on production every such piece is BABA's or TSM's (read-only 2026-12-02: 130 sessions each, 2022-06-06..2026-11-30), both
-- 20-F filers on every stored session, so a recount would class nothing differently. It locks only core's own small table.
SET LOCAL lock_timeout = '10s';
SET LOCAL statement_timeout = '60s';

ALTER TABLE core.withheld_tally DROP CONSTRAINT withheld_tally_grain_check;
ALTER TABLE core.withheld_tally ADD CONSTRAINT withheld_tally_grain_check
    CHECK (grain IN ('slot', 'role', 'coordinate', 'cell', 'array', 'qualifier', 'private', 'conditional', 'before', 'regime_8k', 'regime_6k', 'regime_10q', 'insider', 'undefined'));
