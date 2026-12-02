-- C-210 (fix list E28b-1; engine D-790): a discovered adjusted root carries the terms its quotes confirmed (shares and cash
-- per contract, the deliverable: BABA2 2025-06-12, 100 and 95), so the surface's specials come from core's discoveries
-- (was the engine's hand-kept adjusted-roots.json). A root whose terms were pending states none; only a root states them.
-- Both tables are empty on production (read-only 2026-12-02); the columns are added, nothing is rewritten.
SET LOCAL lock_timeout = '10s';
SET LOCAL statement_timeout = '60s';

ALTER TABLE core.adjustment_discovered
    ADD COLUMN shares float8 CHECK (shares > 0),
    ADD COLUMN cash float8 CHECK (cash >= 0),
    ADD CONSTRAINT adjustment_discovered_terms_check CHECK ((shares IS NULL) = (cash IS NULL) AND (shares IS NULL OR kind = 'root'));
ALTER TABLE core.adjustment_conflict
    ADD COLUMN shares float8,
    ADD COLUMN cash float8;
