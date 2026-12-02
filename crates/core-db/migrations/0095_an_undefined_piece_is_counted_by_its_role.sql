-- C-205 (fix list B5, census 6.0): the counts (`census::stated`) state a piece whose DEGENERATE_INPUT means an arithmetically
-- undefined result on the day's data (`coverage::UNDEFINED_ROLES`: the sensor, the piece id's suffix, the reason) at a grain of
-- its own, `undefined`, because the tally names no role; the scorecard reads it UNDEFINED ON THE DAY. Additive: a revision
-- counted before keeps its counts (no body in the store states such a piece, read-only 2026-12-02). It locks only core's own
-- small table.
SET LOCAL lock_timeout = '10s';
SET LOCAL statement_timeout = '60s';

ALTER TABLE core.withheld_tally DROP CONSTRAINT withheld_tally_grain_check;
ALTER TABLE core.withheld_tally ADD CONSTRAINT withheld_tally_grain_check
    CHECK (grain IN ('slot', 'role', 'coordinate', 'cell', 'array', 'qualifier', 'private', 'conditional', 'before', 'regime_8k', 'regime_6k', 'insider', 'undefined'));
