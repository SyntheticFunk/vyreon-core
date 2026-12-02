-- C-230 (fix list X98; engine D-858, the coordinator's ruling 2026-12-02): a published day carrying an engine limitation
-- (TWO_ADJUSTMENTS_NOT_TRANSLATED: two OCC adjustments in an ACT01 window, which the engine does not yet translate) is a
-- problem posted to the alert channel, so the composition is built when a real case appears (AGENTS.md: an observability
-- gap becomes a notification).
ALTER TABLE core.problem DROP CONSTRAINT problem_kind_check;
ALTER TABLE core.problem ADD CONSTRAINT problem_kind_check
    CHECK (kind IN ('SESSION_LATE', 'REPORT_AT_RISK', 'QUEUE_PAUSED', 'JOB_FAILED', 'PROVIDER_AUTH',
                    'PROVIDER_ERRORS', 'DATABASE_FULL', 'CALENDAR_END', 'NOT_DERIVED', 'DAILY_STOPPED',
                    'ARCHIVE_MISSING', 'REFCHECK_DISAGREES', 'REFCHECK_NOT_RUN', 'STALLED', 'CLAIMS_EMPTY',
                    'WAL_ARCHIVING', 'BACKUP_STALE', 'WATCH_FAILING', 'JOB_THRASHING', 'NO_PROGRESS', 'DAY_REFUSED',
                    'SPEND', 'STOP_RULE', 'PROVIDER_THROTTLED', 'SENSOR_WENT_DARK', 'SHARE_DEPARTED', 'TAPE_BINS_DEPARTED', 'TAPE_CAPTURE_LOW',
                    'ADJUSTMENT_CONFLICT', 'TRADES_API_NOT_RECORDED', 'LISTING_DISAGREES', 'ENGINE_LIMIT_PUBLISHED'));
