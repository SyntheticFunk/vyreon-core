-- C-174 (fix list X19): M0-IV-CHANGE states NO_PRIOR_HISTORY on an axis whose expiry its reference session (T-5) did not
-- list; the census counted every such axis ABSENT, for want of a dated record of when each expiry was first listed (C-150).
-- A kept option chain (C-160) now states the native expiries the provider delivered in it (engine D-720: its admission's
-- `delivered_native_expiries`), so the kept chains are that record: an expiry no kept chain of the asset lists on or before
-- T-5, with T-5's chain kept, was first listed after T-5 (NOT APPLICABLE). NULL where the offer named none (a chain kept
-- before this, a quote file).
SET LOCAL lock_timeout = '10s';
SET LOCAL statement_timeout = '60s';

ALTER TABLE core.provider_capture ADD COLUMN expiries date[];
ALTER TABLE core.provider_capture ADD CONSTRAINT provider_capture_expiries_of_a_chain CHECK (kind = 'option-eod' OR expiries IS NULL);
CREATE INDEX provider_capture_chains_of_an_asset ON core.provider_capture (asset_key, session) WHERE kind = 'option-eod' AND state = 'KEPT';
