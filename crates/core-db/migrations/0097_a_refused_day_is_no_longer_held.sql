-- C-193 (fix list X75; engine D-670): no input refuses a day any more (the engine publishes it, the readers of what it
-- lacks withheld), so C-075's hold of a refused day and C-116's one retry of it are retired, and their two tables with them.
-- Both are empty on production (read-only 2026-12-02: no day was ever held or retried on record); a table that is not
-- empty stops this migration, so nothing kept is dropped. It locks only these two tables of core's.
SET LOCAL lock_timeout = '10s';
SET LOCAL statement_timeout = '60s';

DO $$
BEGIN
    IF EXISTS (SELECT FROM core.day_refusal) OR EXISTS (SELECT FROM core.refusal_retry) THEN
        RAISE EXCEPTION 'core.day_refusal or core.refusal_retry holds rows: not dropped (C-193)';
    END IF;
END $$;
DROP TABLE core.refusal_retry;
DROP TABLE core.day_refusal;
