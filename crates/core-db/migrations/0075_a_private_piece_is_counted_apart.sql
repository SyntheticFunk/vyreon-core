-- C-110 (plan line 6.0 (c), line 5.3): the counts (`census::stated`) state a withheld piece of a visibility a reader is
-- never served (PRIVATE, PERSIST, PERSIST_SUPPORT) at a grain of its own, `private`; the scorecard reports it in its own
-- column outside the coverage count. Additive: a revision counted before keeps its counts (its private pieces stay at
-- `role`, `coordinate` or `cell`), so nothing is counted again. It locks only core's own small table.
SET LOCAL lock_timeout = '10s';
SET LOCAL statement_timeout = '60s';

ALTER TABLE core.withheld_tally DROP CONSTRAINT withheld_tally_grain_check;
ALTER TABLE core.withheld_tally ADD CONSTRAINT withheld_tally_grain_check
    CHECK (grain IN ('slot', 'role', 'coordinate', 'cell', 'array', 'qualifier', 'private'));
