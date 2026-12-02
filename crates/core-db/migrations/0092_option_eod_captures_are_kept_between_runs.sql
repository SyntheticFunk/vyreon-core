-- C-160 (fix list X15; Intrinio's email of 2026-12-01 asked us to stop downloading the same files again): every nightly and
-- every day block downloaded the bulk option-EOD file and the closing options snapshot of each of its window's 224
-- sessions from an empty disk (C-151). A worker now keeps what it captured of the provider, per session and asset, in the
-- private Spaces bucket under one prefix (`provider/intrinio/`), and a later run restores what core keeps and fetches
-- only the sessions it lacks. Core is the store of record: one row per object, the object content-addressed, the upload
-- through a URL core signs (C-052's machinery), KEPT only when read back; a worker reads a kept object through a GET URL
-- core signs and checks its SHA-256. The first version KEPT for (kind, session, asset, root, method) is the one served.
SET LOCAL lock_timeout = '10s';
SET LOCAL statement_timeout = '60s';

CREATE TABLE core.provider_capture (
    provider_capture_id bigint      GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    -- option-eod: the chain's acquisition context and its capture pages; close-quotes: the chain's closing-quote file
    kind           text        NOT NULL CHECK (kind IN ('option-eod', 'close-quotes')),
    session        date        NOT NULL REFERENCES core.session,
    asset_key      text        NOT NULL,
    -- the option root the chain was requested under that session
    root           text        NOT NULL CHECK (root <> ''),
    -- the engine's capture method (binding and rendering); a run restores only the methods it reads
    method         text        NOT NULL CHECK (method <> ''),
    sha256         text        NOT NULL CHECK (sha256 ~ '^[0-9a-f]{64}$'),
    md5            text        NOT NULL CHECK (md5 ~ '^[0-9a-f]{32}$'),
    bytes          bigint      NOT NULL CHECK (bytes > 0),
    endpoint       text        NOT NULL,
    bucket         text        NOT NULL,
    object_key     text        NOT NULL,
    state          text        NOT NULL CHECK (state IN ('REQUESTED', 'KEPT', 'FAILED')),
    urls_issued    integer     NOT NULL DEFAULT 1 CHECK (urls_issued > 0),
    requested_at   timestamptz NOT NULL,
    url_expires_at timestamptz NOT NULL,
    kept_at        timestamptz,
    failure        text,
    job_id         bigint      NOT NULL REFERENCES core.job,
    engine_build   text        NOT NULL REFERENCES core.engine_build,
    worker         text        NOT NULL,
    UNIQUE (kind, session, asset_key, root, method, sha256),
    UNIQUE (bucket, object_key),
    CHECK ((state = 'KEPT') = (kept_at IS NOT NULL)),
    CHECK (state <> 'FAILED' OR failure IS NOT NULL)
);
-- one version served: the first KEPT
CREATE UNIQUE INDEX provider_capture_served ON core.provider_capture (kind, session, asset_key, root, method) WHERE state = 'KEPT';
