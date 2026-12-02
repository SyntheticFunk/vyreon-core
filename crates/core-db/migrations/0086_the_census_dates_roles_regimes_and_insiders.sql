-- Fix list S5 (C-126 fix list C1, C-129 B6, C-130 B7; census 6.0 (b), (d), (f)): the option trade counts' first date, and
-- the count's grains for a role before its own source's start (`before`), the other filing regime's release anchor
-- (`regime_8k`, `regime_6k`) and an insider filing (`insider`). Additive: a revision counted before keeps its counts. It
-- locks only core's own small tables.
SET LOCAL lock_timeout = '10s';
SET LOCAL statement_timeout = '60s';

-- Intrinio's option intervals carry `trade_count: null` on every row before 2024-11-26 (engine D-237,
-- `h3-act01/src/lib.rs:116-132`; observed 2026-11-15 on SPY241220C00550000; census Table B, PROVEN).
INSERT INTO core.source_coverage VALUES
    ('option_trade_counts', '2024-11-26', 'Intrinio option interval trade counts: null on every row before (engine D-237)');

-- The first session of `p_source` plus `p_sessions` sessions of the calendar (the first a role reading that many sessions
-- of the source can be computed on); NULL when the calendar does not reach it or the source is not declared.
CREATE FUNCTION core.source_start(p_source text, p_sessions integer) RETURNS date
LANGUAGE sql STABLE AS $$
    SELECT s.session FROM core.session s
    WHERE s.session >= (SELECT first_date FROM core.source_coverage WHERE source = p_source)
    ORDER BY s.session OFFSET p_sessions LIMIT 1
$$;

ALTER TABLE core.withheld_tally DROP CONSTRAINT withheld_tally_grain_check;
ALTER TABLE core.withheld_tally ADD CONSTRAINT withheld_tally_grain_check
    CHECK (grain IN ('slot', 'role', 'coordinate', 'cell', 'array', 'qualifier', 'private', 'conditional', 'before', 'regime_8k', 'regime_6k', 'insider'));
