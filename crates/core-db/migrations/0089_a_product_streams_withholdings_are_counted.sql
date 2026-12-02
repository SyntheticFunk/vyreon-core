-- C-150 (fix list X3): the M0 owners' per-axis states live in their product streams (`vyreon.measurement_stream`), which
-- the count never read, so every M0 reading counted complete. The watch's count now reads each stream as well
-- (`stream_census`) and keeps what it states per object, at grains of their own: `axis` (a coordinate), `axis_cell` (a
-- vector element), `axis_private` (a piece in a provider-IV unit) and `axis_expiry` (a NOT_APPLICABLE its axis's own
-- expiry shows). `core.tally` reads the bodies' counts and the streams' together, as every reader of the counts did
-- `core.withheld_tally`. A revision counted before had no stream read: its counts (core's own, made from the store) are
-- dropped here so the watch counts it again, bodies and streams, newest first (198 revisions on production, 2026-12-01).
-- It locks only core's own tables.
SET LOCAL lock_timeout = '10s';
SET LOCAL statement_timeout = '60s';

CREATE TABLE core.stream_tally (
    revision_id    bigint  NOT NULL REFERENCES vyreon.day_revision ON DELETE CASCADE,
    measurement_id text    NOT NULL,
    object_id      text    NOT NULL,
    grain          text    NOT NULL CHECK (grain IN ('axis', 'axis_cell', 'axis_private', 'axis_expiry')),
    reason         text    NOT NULL,
    n              integer NOT NULL CHECK (n > 0),
    PRIMARY KEY (revision_id, measurement_id, object_id, grain, reason)
);

CREATE VIEW core.tally AS
    SELECT revision_id, measurement_id, grain, reason, n, objects FROM core.withheld_tally
    UNION ALL
    SELECT revision_id, measurement_id, grain, reason, sum(n)::integer, array_agg(object_id ORDER BY object_id)
    FROM core.stream_tally GROUP BY revision_id, measurement_id, grain, reason;

CREATE TEMPORARY TABLE recount ON COMMIT DROP AS
    SELECT c.revision_id FROM core.withheld_counted c
    WHERE EXISTS (SELECT FROM vyreon.measurement_stream s WHERE s.revision_id = c.revision_id);
DELETE FROM core.withheld_tally WHERE revision_id IN (SELECT revision_id FROM recount);
DELETE FROM core.observation_tally WHERE revision_id IN (SELECT revision_id FROM recount);
DELETE FROM core.tape_bins WHERE revision_id IN (SELECT revision_id FROM recount);
DELETE FROM core.withheld_counted WHERE revision_id IN (SELECT revision_id FROM recount);
