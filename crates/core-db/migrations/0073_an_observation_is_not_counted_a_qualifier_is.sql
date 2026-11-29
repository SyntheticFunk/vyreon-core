-- C-104 (engine D-570, plan line 4.12.4): the counts (`census::stated`) state a SUPPORTED value role carrying
-- BELOW_75_COMPLETE at a grain of its own, `qualifier`, and no longer state a role of visibility OBSERVATION.
-- Additive: no revision counted before carries either (no published body has a qualifier or an observation role),
-- so nothing is counted again. It locks only core's own small table.
SET LOCAL lock_timeout = '10s';
SET LOCAL statement_timeout = '60s';

ALTER TABLE core.withheld_tally DROP CONSTRAINT withheld_tally_grain_check;
ALTER TABLE core.withheld_tally ADD CONSTRAINT withheld_tally_grain_check
    CHECK (grain IN ('slot', 'role', 'coordinate', 'cell', 'array', 'qualifier'));
