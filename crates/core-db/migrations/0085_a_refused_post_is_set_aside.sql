-- C-125 (fix list C3, finding of 2026-11-23 (C-069) confirmed in code 2026-12-01): a post Discord refuses for its own
-- content (a 4xx naming the request: 400, 413, 422) stayed first in its channel's order and was sent again every 15 s
-- forever, so no later post on that channel, the 09:00 digest included, ever went out. Such a post is now set aside
-- (`refused_at`), its text kept here, and the order moves on. A refusal of the webhook itself (401, 403, 404) refuses
-- every post alike and keeps the order (nothing to gain by skipping).
SET LOCAL lock_timeout = '10s';
SET LOCAL statement_timeout = '60s';

ALTER TABLE core.notice ADD COLUMN refused_at timestamptz;
