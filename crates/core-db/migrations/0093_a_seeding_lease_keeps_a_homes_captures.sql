-- C-173 (fix list X29): an operator's seeding lease. The droplet's retained home holds the provider captures of every asset
-- from 2025-01-22 (option chains and quote files); the engine's `vyreon-inputs keep FIRST LAST` offers a home's captures to
-- core (C-160) under a lease of a run that fills inputs, which an operator seeding core does not hold. A SEED job is
-- opened LEASED by `vyreon-core captures seed` and closed by `captures seed-end`: never queued, claimed, scaled or handed
-- over (it has no next session), and an expired lease leaves it DONE.
SET LOCAL lock_timeout = '10s';
SET LOCAL statement_timeout = '60s';

ALTER TABLE core.job DROP CONSTRAINT job_kind_check;
ALTER TABLE core.job ADD CONSTRAINT job_kind_check CHECK (kind IN ('TAPE', 'DAY_BLOCK', 'ORDERED_PASS', 'REFCHECK', 'REPUBLISH', 'SEED'));
