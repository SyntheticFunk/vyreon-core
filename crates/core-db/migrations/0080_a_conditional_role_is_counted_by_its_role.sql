-- C-121 (plan line 4.12.9, census 6.0 (h)): the counts (`census::stated`) state a conditional role whose condition did not
-- hold (a continuation ratio over a zero prior change, VS-O04's path efficiency over no movement:
-- `coverage::CONDITIONAL_ROLE_SUFFIXES`) at a grain of its own, `conditional`, because the tally names no role; the
-- scorecard reads it outside the coverage count, in its own column. Additive: a revision counted before keeps its counts
-- (its continuation ratios stay at `role`), so nothing is counted again. It locks only core's own small table.
SET LOCAL lock_timeout = '10s';
SET LOCAL statement_timeout = '60s';

ALTER TABLE core.withheld_tally DROP CONSTRAINT withheld_tally_grain_check;
ALTER TABLE core.withheld_tally ADD CONSTRAINT withheld_tally_grain_check
    CHECK (grain IN ('slot', 'role', 'coordinate', 'cell', 'array', 'qualifier', 'private', 'conditional'));
