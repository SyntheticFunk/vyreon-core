-- C-118 (plan line 5.5; engine D-575 4.10.6): the option adjustments a worker discovered from the provider's split
-- ratio or the chain, kept by core and sent back in every claim (`adjustments_discovered`), so a later block reads what
-- an earlier one found. One row per asset, ex-date and kind; the earliest `first_seen` stands (a session reads a
-- discovery only from its first sighting on, engine `Universe::adjustments_on`, so block order changes no body).
SET LOCAL lock_timeout = '10s';
SET LOCAL statement_timeout = '60s';

CREATE TABLE core.adjustment_discovered (
    asset_key     text        NOT NULL,
    ex_date       date        NOT NULL,
    kind          text        NOT NULL CHECK (kind IN ('split', 'shift', 'root')),
    n             float8      CHECK (n > 0),
    strike_offset float8      CHECK (strike_offset > 0),
    root          text,
    first_seen    date        NOT NULL CHECK (first_seen >= ex_date),
    source        text        NOT NULL CHECK (source IN ('provider split ratio', 'chain')),
    lease_id      bigint      NOT NULL REFERENCES core.lease,
    reported_at   timestamptz NOT NULL DEFAULT clock_timestamp(),
    PRIMARY KEY (asset_key, ex_date, kind),
    CHECK ((kind = 'split') = (n IS NOT NULL) AND (kind = 'shift') = (strike_offset IS NOT NULL) AND (kind = 'root') = (root IS NOT NULL))
);
