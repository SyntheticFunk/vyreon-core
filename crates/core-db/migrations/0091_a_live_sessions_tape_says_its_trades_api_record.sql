-- C-152 (fix list X11; engine D-682, plan line 5.15): a tape cache keeps the engine build of the tape job that stored it and
-- what it holds of the trades API (`tape::trades_api_of`: `recorded`, `absent` for a capture's body without the record,
-- `withheld_whole`), read from the packed archive's entry names when it is stored. The watch says a live session whose
-- caches lack the record (TRADES_API_NOT_RECORDED), for the tape jobs of builds registered after this migration (an
-- earlier build asks the API nothing). NULL for every cache stored before, and for a stated absence. Additive; it locks
-- only core's own tables.
SET LOCAL lock_timeout = '10s';
SET LOCAL statement_timeout = '60s';

ALTER TABLE core.tape_cache ADD COLUMN stored_by text;
ALTER TABLE core.tape_cache ADD COLUMN trades_api text CHECK (trades_api IN ('recorded', 'absent', 'withheld_whole'));

ALTER TABLE core.problem DROP CONSTRAINT problem_kind_check;
ALTER TABLE core.problem ADD CONSTRAINT problem_kind_check
    CHECK (kind IN ('SESSION_LATE', 'REPORT_AT_RISK', 'QUEUE_PAUSED', 'JOB_FAILED', 'PROVIDER_AUTH',
                    'PROVIDER_ERRORS', 'DATABASE_FULL', 'CALENDAR_END', 'NOT_DERIVED', 'DAILY_STOPPED',
                    'ARCHIVE_MISSING', 'REFCHECK_DISAGREES', 'REFCHECK_NOT_RUN', 'STALLED', 'CLAIMS_EMPTY',
                    'WAL_ARCHIVING', 'BACKUP_STALE', 'WATCH_FAILING', 'JOB_THRASHING', 'NO_PROGRESS', 'DAY_REFUSED',
                    'SPEND', 'STOP_RULE', 'PROVIDER_THROTTLED', 'SENSOR_WENT_DARK', 'SHARE_DEPARTED', 'TAPE_BINS_DEPARTED', 'TAPE_CAPTURE_LOW',
                    'ADJUSTMENT_CONFLICT', 'TRADES_API_NOT_RECORDED'));
