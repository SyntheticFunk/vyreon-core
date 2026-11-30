-- C-112 (plan line 5.2, reads 4.12.4): the tally of recorded observations beside the withheld tally. The watch's count
-- (`runview::count_uncounted`) writes, in the same statement batch as `core.withheld_tally`, one row per revision,
-- measurement, grain, state and reason of every piece of visibility OBSERVATION (what a check measured, served
-- `EXPORT_OBSERVATION`, engine D-570): how many were recorded, and how many were absent and why. A revision counted
-- before this migration has no rows here (no revision published before engine D-570 carries an observation role).
SET LOCAL lock_timeout = '10s';
SET LOCAL statement_timeout = '60s';

CREATE TABLE core.observation_tally (
    revision_id    bigint  NOT NULL REFERENCES vyreon.day_revision ON DELETE CASCADE,
    measurement_id text    NOT NULL,
    grain          text    NOT NULL CHECK (grain IN ('role', 'coordinate', 'array')),
    -- the piece's own state (SUPPORTED when recorded) and its reason ('' when it states none)
    state          text    NOT NULL,
    reason         text    NOT NULL,
    n              integer NOT NULL CHECK (n > 0),
    objects        text[]  NOT NULL CHECK (cardinality(objects) > 0),
    PRIMARY KEY (revision_id, measurement_id, grain, state, reason)
);
