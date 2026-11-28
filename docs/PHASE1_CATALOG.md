# Phase-1 catalog

What the characterization run finds, for the one fix pass after it (owner, 2026-11-26: one frozen build over
2024-07-09..2026-11-20; faults are data; fix all afterwards, recompute selectively if possible, fully if necessary).
One line per item: what, the evidence, where it is recorded. Nothing here is worked during the run unless it is the
run itself struggling (memory deaths, stalls, throttling, cost, days failing). Criteria for the read are written
before the population is read (below, to be agreed with the owner before the run ends).

**Kinds:** SCIENCE (a sensor's rule or method), CHECKER (the reference suite), OPS (core, cluster, scripts),
TESTS (a test that does not prove what it claims), PROVIDER (goes to `PROVIDER_FAULTS.md` too).
**Status:** OPEN unless marked. Proven = verified in code or data by the coordinator or a second reader;
hypothesis = not yet.

## Rules for the run (owner, 2026-11-26 evening: "all sensible and authorized")
- **The pre-canary line:** after the C-095/C-096 and D-564..D-566 batch, a change goes in before or during the run
  only if it prevents losing evidence that cannot be had again, or stops days publishing. Everything else is a line
  here, whoever thinks of it.
- The audit of that batch runs beside the canary, not before it.
- **Checkpoint after the first 10–20 days publish:** the run's record works (logs in the archive, step history,
  the census, refusals recorded). The run does not pause for it.
- Numeric stop conditions are proposed after the first day, from measured rates.
- **The derived (history-reading) measurements have never run on a populated history** (owner, 2026-11-26: "the
  derived measurements all require history, so effectively none of those have been tested"). Their first real
  test is the ordered passes after the day layer is built; that pass is part of the characterization, read with
  the census like the day layer, and its faults are catalog lines too.
- A fresh session once phase 1 runs.
- **Approved by the owner for after the run starts** (2026-11-26: "you shouldn't have to go looking"; core only,
  from stored data, so not before the canary): (1) a timing and fault summary in the daily digest (median day,
  share by stage, a block's first day, the census's top lines); (2) alerts from thresholds, not judgment (a day
  at twice the median, a sensor's coverage under its own norm; the numeric stop conditions are the first);
  (3) every thing found only by looking becomes a check. The list of those, so far: the nightly's idle hour
  (no alert yet); ACT01 lost to throttling (PROVIDER_THROTTLED, C-095); the recompute blocks queued by a new
  build's methods (said in the log only).

## Proposals for the fix pass (NOT decided; discussed with the owner 2026-11-26, to be confirmed before use)
These came out of conversation while the run was being prepared. None is a ruling. Read them as options to put to
the owner when the fix pass is planned.
1. Let a gated sensor publish and record the gate: where a rule withholds a value that exists, publish the value and
   record, by name, each gate that would have withheld it, so the census can count how often a gate fires and what
   the values were. A literal missing input stays an absence.
2. Define a sensor to survive incomplete input where the mathematics allows: a ratio (a VWAP, a share) may hold under
   random message loss; a total (volume) does not, and could come from the official bar. Untested.
3. Recompute the gated sensors that way before the catalog is read, from the tapes core already caches.
4. A candidate standard for a day's own input: D-404 takes 40 CFR Part 50 for history windows (75% of the sessions,
   computed on what is available, stated); the tape's volume check is 2% (D-089). Whether the same completeness
   logic fits a same-day input is a question for the population.
5. Treat a recorded provider fault as a claim to test on the population, not as settled.
6. Classify a withholding by whether a second source for the same session agrees. A provider fault: the provider
   disagrees with itself or with an official figure (a tape short against official volume, a file that changes on
   re-download, an absent input), usually on the provider's calendar and across all assets. A market condition:
   the sources agree while the values move (spreads wide on the tape and on an independent book; volume changing
   in the tape and the official figure alike), usually uneven across assets and tied to stress or events. Where
   the sources agree the sensor should publish. Open: several inputs have one source only, and there is no
   adequate second source yet.
   Options for a second source, in the order leaned to (not decided): (a) what is free for the purpose: the
   official daily volume already delivered, Cboe's bars as in the 2026-11-20 investigation, the exchanges' daily
   summaries; (b) Intrinio against itself on the nightlies: the trades API (last 7 days) beside the tick file, each
   day, as a running record (D-411 already has live days reconcile against the trades API: first establish what
   the nightly does today); (c) a paid second feed only as a last step, with the vendor's permission in writing.

## The stance on the provider (owner, 2026-11-27; recorded at the owner's word)
"Trust, but verify." Intrinio is the provider and the default source: "unless data is literally missing from
intrinio, we have to assume that its market data." The external references are what verifies (the reference
suite, official figures, public benchmarks). A recorded provider fault is a claim to test, not a reason to distrust
the provider in general; "the provider is untrusted" is not a rule.
Applied to the known cases (figures from `PROVIDER_FAULTS.md`, not re-measured): November 2026's wider spreads and
heavier quote traffic are present data: market data, published (D-567). No quote messages before 2025-09-04 is
literally missing: a stated absence. OPEN, for the owner: a tape that is present but short (33–77% of official
volume before 2025-11-26; 1–10% short from 2026-11-06). Proposed reading, not decided: what is present is used,
the shortfall is stated beside the value, and only an absent input withholds.

## Evidence that a sensor is ready for publication (proposed 2026-11-27; recorded at the owner's word so it is not
lost; to be confirmed before the scorecard is run)
A series is one sensor on one asset. The owner's preference: all 64 assets publish cleanly for a sensor to count
as ready (the strict reading of "across all asset histories").
1. Coverage: published on at least 80% of asset-days, per asset. (Needs the withholding record to count what
   publishes as well as what is withheld.)
2. Continuity: no more than about one missing day a week; a history-based reading has at least 75% of its window
   (D-404).
3. Honest absences: every gap carries a reason that is a literal missing input or "does not apply".
4. Agreement with the independent check: no unexplained disagreement with the reference suite for that sensor.
5. Stability: no jump that lines up with something other than the market (a build change, a rule's start date, a
   change in the provider's files).
6. Reasonableness: values a practitioner would recognise; where a public benchmark exists, it tracks it.
7. It renders: its plot in Reporter is not empty and its explanation is true.
Rows 1 to 4 and 7 are mechanical: one scorecard from the database and Reporter, every sensor, pass or fail per
row with the reason. Rows 5 and 6 need a reader, only for sensors that passed the others. Outcomes: ready; a
repair candidate (fails only 1 or 2, with honest reasons: the single-sensor recompute); not ready (fails 4, 5 or
6, whatever its coverage).

## Criteria (the bar and criterion 0 are the owner's; the rest draft or proposed)
**The bar (owner, verbatim):** "My definition of functional is numerically stable across all asset histories with
>80% coverage, ideally 99%." Per sensor. The product is a data product: it requires functional sensors.
0. **The intent's own test** (`PRODUCT_INTENT.md`, "Continuous by construction", owner 2026-10-30): "each sensor
   publishes on at least 80% of asset-days, reached through numerical stability, never by filling; a miss is
   diagnosed (engine → rework, provider → stated absence, structural → not applicable). Sensors that read their
   own history (percentiles, unusualness, changes over time) can only be judged on the built database: their
   coverage is measured after the rebuild." Read per sensor over the population; the census needs each sensor's
   total (roles and coordinates published, not only withheld) to state that share: to add after the run, from
   stored data.
   Owner, 2026-11-26: during the first pass the test is read on the **base layer** ("everything should be
   populating"); the derived layer should be full too but cannot be assessed until the history exists.
   **How coverage is counted (owner, 2026-11-27; decided, not built):** by sensors with fully valid values on a
   day, not by the count of readings ("our coverage statistics should be based on # of sensors with full values,
   not the 4000-ish samples"). Three levels: (i) a reading (one sensor, one asset, one day) is complete when its
   required pieces are present; for a sensor whose reading is a series of intraday points, when at least 75% of
   that day's points are present; (ii) a sensor's coverage is the share of asset-days with a complete reading;
   (iii) the bar above is read on (ii), over all 64 assets. The 75% is the standard D-404 already cites for
   history windows, chosen by the owner here over "continuous through the day": 40 CFR Part 50 Appendix K
   §2.3(a) and (d), Appendix T §3.1(b) (as quoted in D-404; the appendix wording is to be re-read against the
   intraday case before it is built). Open, for when it is built: which pieces of a reading are required (a
   piece that is optional or not applicable by design must not make every reading incomplete); and whether a
   consecutive-gap limit is added (WMO-No. 1203 §4.4, noted in D-404 as not adopted). Scale, from a published day
   on build 760a8760: 94 measurement ids, about 4,700 readings a day (mostly 64 assets each, 17 for the company
   sensors, 1 for the cross-asset ones), a few to about 60 pieces in a reading. Today's headline ("% of readings
   published", about 99%) counts whole readings only; on the same 23 days the draft table has 55 of 64 base
   sensors at 95% or more.
1. (proposed tightening, not decided) An absence stands only where no robust definition could give a value: a
   literal missing input, or a case the measure does not apply to.
2. A rule that withholds on clean inputs, fires only on its origin dates, or is contradicted by the population:
   retire or replace by a published standard.
3. An engine fault: fixed, its days recomputed by method version.
4. A sensor is judged on its whole population: share measured, continuity, agreement with the reference check.
5. (proposed, not decided) The count of gates and rulings is reported before and after the fix pass; a new rule
   needs population evidence.
6. (proposed, not decided) The tape-read sensors before 2025-11-26: try a definition robust to the tape's shape
   first, tested against an independent bar on a handful of sessions; a late-2025 start or another source if that
   fails.

## Before the run (2026-11-26: integration, the stage-1 audit, the UUP check)
Sources: engine `docs/DECISIONS.md` D-562, D-563; core `docs/DECISIONS.md` C-094;
`~/claude-artifacts/audits/2026-11-26-stage1/triage/`; `~/claude-artifacts/checks/refsuite-rulings-standards-2026-11-26.md`.

### SCIENCE
1. **Dividend projections vs the parity forward.** D-153/D-154 project dividends; the standard (Cboe VIX methodology
   §3(a)(ii)) takes the forward from put–call parity and projects none. UUP 2024-07-11: 1.84 projected, 1.3171 paid
   (D-560 withholds that expiry). UUP 2025-12-03 IV30 0.0723 at D-154's amount, the upper part of what its thin book
   allows (5.8–7.3% by calculation). Proven (engine test, D-560 correction). Thin books need a fallback.
2. **D-560's gate reads eight two-sided strike pairs, not the full ladder.** On 2025-12-10, 6 of 316 admitted expiries
   lie outside full-ladder bounds; SPY and TSLA fronts have an EMPTY full-ladder interval (no forward satisfies every
   quote). A tolerance or a different construction is a population question. Proven by calculation on a saved capture.
3. **D-560 has no tolerance:** the census on 2025-12-10 withholds 7 of 1,018 expiries by 1–28 bp of spot (IBIT 9d by
   half a cent; HYG 16d and UNG 30d sit beside the 30-day point). Count per day in the run. Census file:
   `~/claude-artifacts/checks/forward-bounds-census-2026-11-26.txt` (not a pool replay: DBA/UUP use the file's amounts).
   Seven saved sessions (248 asset-days): 32 of 3,964 expiries withheld (0.8%); per day 7, 2, 0, 0, 0, 11, 12
   (12-10, 12-16, 12-22, 12-24, 12-26, 01-14, 03-20; the four middle days hold 14 assets each, the others 64).
4. **Parabolic SAR:** TA-Lib reverses on a touch, the engine on a cross (suite ruling #7 hides it); 4 cases in 13 saved
   days (EEM). Changes published SAR and trend values if adopted. Agent finding, TA-Lib source read; not re-verified.
5. **Hammer candlesticks** (rulings #6, #39): own rules vs TA-Lib's CDLHAMMER (10-bar averages). TA-Lib wholesale or
   ours, decided on the population.
6. **M0 trace on a refused expiry:** for a state-11 expiry M0 writes r, q, discount and forward and labels the
   coordinates OUTSIDE_SOLVER_DOMAIN; the solver never ran. Values are withheld correctly; the reason and trace are
   wrong. Proven by reading (triage).
7. **DLM-OI-CHANGE ignores expiries whose OI is wholly unknown** (reads known OI as a new listing). Rare; frequency
   unknown because VS-O04's unknown-OI cause is still open (D-517).
8. **The implied spot is chosen before D-560 rejects a fit** that may have moved it. Uncertain.
9. **European rows skip the forward bounds.** No European contract among the 64 (D-199/D-496).
10. **VS-L01 and VS-O04 reasons changed without a method bump** (D-561, by D-295): a recompute selected by method
    version misses old reasons. Matters only for days published before the frozen build (none kept in phase 1).

### CHECKER
11. A family can say RAN with no comparisons made (701 "no definition in this suite" skips on 2024-07-15; chain owners
    have no family entry). Reference errors are counted and reach core, so the run's record is not blind.
12. The referee's `engine_forward` discounts dividends at r; the engine at r − q (UUP 2025-12-10: 27.76724 vs 27.76877).
13. A damaged cached M0 stream is a SKIP, not a failure.
14. Three owners have no reference check: SAI-EXQ01, SAI-EXQ01-TEMPORAL, M0-PRINT-SIZE (by the owner's 2026-11-04
    decision; withheld on phase-1 history anyway).
15. Two suite readings deviate from the standard the engine follows: forward net of dividends (#33), downside
    deviation on simple returns (#38). Citations from memory: verify before use.
16. 44 suite rulings are our own decisions (no published standard found); judged on the population.
17. 107 of the suite's own tests skip without captures on the laptop; not run anywhere for this batch.

### OPS
18. D-515's memory gate trusts a small reading from a cached or interrupted fill (11 MiB + 2 GiB for a 5.6 GiB cold
    fill); it reads current RSS, not the peak. Not ordinary on fresh pods. WATCH IN THE RUN: memory deaths.
19. A download and the joined reference check can share the same headroom (rare).
20. D-520: a progressing company capture can still trip NO_PROGRESS (alert only).
21. RESOLVED (C-094 amended, owner 2026-11-26): the gate asks "can the engine complete a block"; only a
    whole-measurement fault on every asset holds the ramp.
22. PARTLY RESOLVED (C-094 amended, owner): failed DAYS never pause the queue. Still pausing the whole queue,
    the nightly included (verified 2026-11-27): a job that is not a day block out of attempts (a TAPE job;
    `work.rs` `pause` after the ordered-pass case) and a refused bundle (`core-api/src/worker.rs`, "bundle
    refused"). "The nightly is never paused" is decided, not built.
23. The stop flag does not cover REPUBLISH and TAPE jobs (by C-087; recompute is off for the run, C-094).
24. Core, rare or cosmetic (triage C3, C5, C9–C14, C16, C18, C19, G5, G11–G15): flag read outside the scheduling
    transaction; `vyreon-core queue` sweeping defeats the start grace; the stop rule ignores the history layer; digest
    wording beside a held recompute; a half-counted day in the readings share; release step 11 weak under holds.
25. Gemini's headless audit of the engine fails on a command permission (not quota); its settings are the owner's.
26. 47 engine tests need `workspace/fixtures` copied by hand (done twice now: missing automation).
27. `the_m0_lockstep_leaves_a_bounded_worker_room` fails on the 20-thread laptop (its uncapped case kept room).
28. `target-worker` is 96 GB on the laptop (image build cache): can it be trimmed.
31. A TAPE job out of attempts still pauses the whole queue, the nightly included (same shape as old item 22).
32. The core image build needs a hand-made Docker config on the laptop (Docker Desktop's credential helper fails:
    `DOCKER_CONFIG` at an empty `{}` plus `DOCKER_HOST`). Done by hand twice: missing automation.

### TESTS
29. D-518's and D-561's tests manufacture inputs (an empty store, a cleared endpoint): outside D-102's real-data rule.
30. D-522 validates the hash's form, not its members. D-515's tests accept the 11 MiB underestimate.

## During the run
(Empty until the canary passes. Each line: date seen, what, evidence, kind.)

Seen before the canary, on the 11-25 nightly (job 30062, build 714e47a3; logs copied from the pod, 2026-11-26):
- **The nightly's download idles an hour.** 168 min = 109 min of fetching (options 44, quotes 36, carry/macro/company/
  ACT01 19, EXQ01 8.5) + 59.5 min asleep until EXQ01's source cutoff (`exq01_cohort_capture` `DEFAULT_MARGIN_SECONDS`
  3600; the capture took 8.5 min; ACT01's window is 15 min, D-457). On the critical path of every nightly and of a
  block's first date where EXQ01 is captured. Proven (fill log, `fill::cutoff_wait`). OPS.
- **ACT01 lost 28 assets to HTTP 429** from Intrinio: three tries in 10 minutes, then given up (and the fill then
  slept the hour above). 140 engine faults on 11-25 (0 on 11-23 and 11-24); 177 of 2,853 readings withheld. Eight
  recompute blocks shared the budget at the time: 1,300–1,835 requests a minute in total, under core's 1,900
  ceiling. Hypothesis: the provider's real limit for those endpoints, or per second, is lower than 2,000 a minute.
  Count 429s per day in the run. OPS / PROVIDER.
- The 11-25 nightly's timings are not a clean benchmark: it shared the request budget with eight blocks.
- **The droplet's capture runs outside core's request count** (`vyreon-capture.timer`, 12:00 and 02:00 UTC; the
  12:00 run took 2 h 43 min on 11-26 and fetches ACT01 and EXQ01 as the cluster's nightly does). Not running when
  the 11-25 refusals came (21:07 UTC). Core is not reachable from the droplet. FOR THE OWNER: retire it once the
  cluster's archive is verified, or expose core. OPS.
- **Withholdings on most assets that are not about history** (census, 11-25 alone, one day is no population):
  PCR-UACT-I01 and DLM-VWAP / SOURCE_VOLUME_RECONCILIATION_FAILED on 55 assets; PCR-UQTR-I01 /
  QUOTE_COMPLETENESS_UNVERIFIED on 64; CDD-MACRO01 / INVALID_REQUIRED_INPUT on 64; VS-V03-MATCHED-NATIVE /
  INSUFFICIENT_ELIGIBLE on 25. All base layer except DLM-VWAP (day-local), by their revisions. If these hold
  across the run they are against criterion 0. SCIENCE.
- **The slot share ("% of readings") does not count role and coordinate withholdings.** The census on 11-25:
  DLM-UNUSUALNESS / role / INSUFFICIENT_HISTORY 13,657 on 64 assets, and 30+ further lines. What is expected on a
  nightly and what is not is a question for the population (`vyreon-core faults`). SCIENCE / OPS.
- A core test failed once under load and passed alone (`watch.rs::a_problem_opens_while_the_digest_counts`, a
  timing assertion). TESTS.
- **From the sensor trace** (`docs/SENSORS.md` section 4; the agent's reading unless marked verified). SCIENCE:
  - PCR-UQTR-I01 is withheld on every asset for every session from 2026-11-06 by a date constant (D-411 gate 3,
    provider fault P-04: the replay book's width is not verified). Verified in code
    (`h3-replay/src/official.rs:60`). 100% withheld on phase 1's last sessions and on every nightly until a
    quote-completeness check exists.
    NOT REMOVED (owner asked 2026-11-26, "if that's simple to remove"): the cause is ongoing, not one day.
    `PROVIDER_FAULTS.md` P-04: from 2026-11-06 the replay files' best bid/ask is about twice as wide as before
    (SPY median relative spread 1.36e-5 on 11-05, 2.63e-5 on 11-12) and carry 1–10% less volume; reported to
    Intrinio. Without the gate the published widths would be about double the real ones. It touches 11 of
    phase 1's 597 sessions and every nightly. The same fault is the SOURCE_VOLUME_RECONCILIATION_FAILED line
    below (the 2% gate fails 56–63 of 64 a day from 11-06, 3–9 before).
    OWNER, later the same evening: "the market has been under a lot of stress so bid-ask spreads widening and
    staying wide during what has essentially become a large market correction is not necessarily a provider
    fault. In fact this kind of change in the market data is exactly what we are here to try and reveal through
    our sensors." So the gate may be withholding the product's own signal. HIGH PRIORITY for the fix pass (the
    live product reads recent sessions): compare the replay spread with an independent quote source on both
    sides of 11-06 (P-04's record holds a midpoint comparison only); if it agrees, retire the date gate for a
    daily check that withholds only on disagreement. The volume deficit against official volume is a separate
    question the market does not explain. Not changed before the run: the tapes stay available, so the 11
    sessions and the nightlies can be recomputed; open questions: does the nightly take volume from the trades
    API as decided; is there a second Intrinio source for the best bid and ask.
  - SOURCE_VOLUME_RECONCILIATION_FAILED (PCR-UACT-I01, DLM-VWAP; 55 assets on 11-25) is the 2% day check against
    the official daily bar as first captured the night after; a preliminary bar is a recorded precedent (D-089).
    Is a nightly recomputed after the final bar: not established. Count it on history days.
  - CDD-MACRO01 / INVALID_REQUIRED_INPUT on 64 assets: 8 roles each points at one series (INDPRO), not delivered
    or failing a metadata gate that D-508 changed on 2026-11-25. Inferred.
  - DLM-IV-TERM / OUTSIDE_VALIDATED_SURFACE_WINDOW is unconditional for tenors 7, 14 and 180 (private roles):
    leave it out of coverage ratios.
  - DLM-EXPECTED-MOVE / WIDE_STRADDLE_QUOTE: a 25% half-spread limit plus a surface fallback a front expiry under
    7 days can never use.
  - DLM-PCR-HISTORY / HISTORY_OF_ANOTHER_METHOD_VERSION points at a VS-O06 label change between 11-24 and 11-25.
    Inferred.
- **PCR-UACT-I01's volume reconciliation fails on almost every asset on almost every published day, 2024 days
  included** (verified by query, 2026-11-26, 23 published base days: 62–64 of 63–64 assets carry
  SOURCE_VOLUME_RECONCILIATION_FAILED on at least one role on every 2024 day but one; 2024-09-05 has none;
  55–59 on the three nightlies). So it is not P-04 and not a nightly effect; the provider-fault record's "3–9 a
  day before 11-06" does not match the built days. A base-layer sensor against criterion 0. How many of its roles
  each asset loses, and why 2024-09-05 is clean: not established. SCIENCE, HIGH.
  CORRECTION (same evening, the coordinator had not read the record): this is `PROVIDER_FAULTS.md` P-23, known
  since 2026-11-20. Intrinio's replay files before 2025-11-26 hold 33–77% of the consolidated volume (median
  short by 37–57% to 2025-09-03, 59–66% to 10-22, 16–31% to 11-25, ~0.3% after), have almost no quotes before
  2025-09-04, and miss the closing auction print on 13–23% of sessions. D-411 withholds on it by the 2% day
  check (`consolidated.rs` `RECONCILIATION_TOLERANCE`), the official-bar equality and the two-sided-book rule.
  So for about 361 of phase 1's weekdays (to 2025-11-25) the tape-read sensors (PCR-UACT, DLM-VWAP, the tape
  price family where the close is missing, the spreads before 2025-09-04) will be withheld as provider absences:
  they cannot reach 80% over phase 1 on this source. The clean day 2024-09-05 is unexplained. FOR THE OWNER at
  the evaluation: these sensors' population is in effect 2025-11-26 onward unless another source is found.
- A rollback to an older core image is NOT one command: an older binary's migrate step refuses a database that
  holds migrations it lacks. A rollback needs a forward fix or a hand step. OPS.
- **One sensor over a range costs almost a full day each.** `vyreon-core republish ... --plan` on build a51cb572, 2024-07-09..12:
  PCR-UQTR-I01 (3.2% of the day's slots, 99 s of its own compute) is 2.7 node-h a day against 3.6 full; VS-IVS01
  and its dependants (40.9%) cost the full day. The overhead is the whole input download (5,796 s, options and
  quotes included for a tape sensor), intent A's history nodes (2,744 s) and one job per day. Proposed (not decided)
  as an early engineering item of the fix pass: fetch only the inputs a sensor reads (core caches the reduced tapes),
  skip the stages it does not depend on (`docs/SENSORS.md` section 3), run scoped days in blocks. OPS, HIGH.
- **Audit of the evening batch, core** (Codex and Gemini, 2026-11-26; triage
  `~/claude-artifacts/audits/2026-11-26-evening/triage/core-evening.triage.md`): 17 findings, 14 real, 2 by
  decision, 1 uncertain; NO BLOCKER. C-097 and engine D-567 were not in the audited diff. Catalogued, OPS:
  - The census reads only `body.measurement.value`, so it misses FIELD and company-schema withholdings
    (FIELD-FDDIM01, CDD-EVENTS01 on the frozen 2025-12-10 exports). Bodies are stored: recoverable; the tally
    (C-097) shares the path and needs a recount when fixed. READ THE CENSUS AS A LOWER BOUND until then.
  - A refusal message holding a newline or NUL would fail the watch's summary and restart core
    (`watch.rs:1104`); the released worker strips control characters, so it cannot send one. Fix with the next
    core release.
  - `budget::draw` scans the never-pruned `core.budget_lease` inside its lock; cost at the run's row counts is
    unmeasured. WATCH at the 10–20 day checkpoint (draw latency).
  - A pod evicted or killed for memory leaves no `run-logs` for its day in flight (the upload needs a live
    lease); its death, cause, steps and refusals are still recorded. Known and stated by D-566.
  - After a 429 the backfill may get little or nothing for minutes (ceiling halved, less the nightly's reserve):
    by decision (C-095); how long in practice is unmeasured.
- **Audit of the evening batch, engine** (Codex and Gemini; triage
  `.../2026-11-26-evening/triage/engine-evening.triage.md`, code read at a51cb572): 20 findings, 18 real, 1 by
  decision, 1 uncertain; NO BLOCKER, no point-in-time break, no number change. D-567 was not audited. Not yet
  written into the engine's DECISIONS (a commit there would move the release line off the released build): do it
  with the next engine change. Catalogued, OPS:
  - A refused request's body text enters the failure line and the retry classification (`retry.rs:303`, `:341`):
    it can crowd out the real failure, or turn a throttle fatal if Intrinio's 429 body holds words the classifier
    reads as fatal. Intrinio's 429 body has never been seen. AT THE FIRST RECORDED REFUSAL, READ ITS BODY
    (`vyreon-core budget`, `core.provider_refusal.message`): it settles this, and whether a body could hold a
    secret (no path found: the key travels as a Bearer header).
  - A `provider refusal:` stderr line can become the last line of a capture batch's output and hide its
    `"failed": N` at exit 0 (`fill.rs:2073`, `:1513`); the failure still surfaces, its per-chain class is lost.
  - ACT01 never carries a Retry-After (`act01_auto_source.rs:290`), so D-565's floor and stop do not apply to it.
  - Run logs are gathered before the perishables are archived (`vyreon-worker.rs:1104`): a stalled read or a
    full disk could delay the perishables' archive. Rare (37 MB of logs on job 30062).
  - EXQ01 could outrun its 30-minute margin under contention: by decision (D-564); the nightly's reserve is
    meant to prevent it.
- **Benchmark, the canary's download (job 30086, 2025-12-10, a cold single day, 2026-11-26 evening; from
  `vyreon-core steps`):** 98 min = options 39, quotes 35, carry/macro/company/ACT01 9, EXQ01 under 1, idle for the
  captures' cutoffs 14. The 11-25 nightly that afternoon: 168 min = 44, 36, 19, 8.5, 59.5. Options and quotes took
  the same time with and without eight other blocks sharing the budget: what limits them is not established. A
  history day still idles 14 min for ACT01's window (once per block, by D-457). OPS.
- **Why runtimes vary** (stored reports of the 23 published base days, 2026-11-26): compute is 86 to 328 min; the
  variation is all in two stages, intent B (40–164 min) and intent A's history nodes (21–140). Where task-minutes
  are stored (12 days), each stage's wall time is its task-minutes over about 7 on every day (intent B 6.9–7.3,
  intent A 7.0–7.5): the 8 threads stay busy, so it is not idle time or a queueing effect. What varies is the
  task-minutes themselves, for the same task list: intent B 277 to 589 (2024-07-23 against 2024-08-13, one
  build). Not established: whether a task takes longer because the node gives less CPU (shared vCPUs; a next
  day's download in the same pod) or because the day holds more work (contracts, expiries). The stored pair per
  task does not hold CPU-minutes; the worker's task-times log does (kept in `run-logs` from build a51cb572):
  compare CPU-minutes with task-minutes per stage on the run's first days. A later day of a block skips most of
  intent A (11–13 task-minutes against 283–598). OPS.
- **The canary day (2025-12-10, revisions 259/260, build a51cb572), census:** SAI-EXQ01 and M0-PRINT-SIZE
  EVENT_SOURCE_NOT_RETAINED on all 64 (a history day keeps no event source; by the owner's 2026-11-04 decision);
  CDD-MACRO01 INVALID_REQUIRED_INPUT on all 64 (so not a nightly effect: it is there on a 2025 day too);
  PCR-UACT-I01 and DLM-VWAP SOURCE_VOLUME_RECONCILIATION_FAILED on 7 assets (BABA, EFA, EWY, TLT, TSM and two
  more), as P-23's record says for the era after 2025-11-26; VS-V03 INSUFFICIENT_ELIGIBLE on 7. SCIENCE.
- **The "% of readings" figure does not count stated absences at slot level either:** on the canary day the tally
  says 0 of 2,853 withheld while SAI-EXQ01 and M0-PRINT-SIZE are withheld whole on 64 assets each (128 slots). The
  tally's "withheld" counts slots carrying the engine-fault marker (`watch.rs` `COUNTED`), not every withheld
  slot. So a day can read "100% of readings" with whole sensors absent. Read by the coordinator in the SQL and on
  this day; what the figure was meant to be is the owner's to say. OPS, HIGH (it is the owner's headline number).
- **Memory on the canary:** the container's cgroup peak is 12,291 MiB against its 12 GiB limit; it counts file
  cache, so it does not show how near the processes came to the limit (6,268 MiB the parent, 7,002 MiB the
  largest child; whether they overlapped is not recorded). No restart. WATCH memory deaths in the run. OPS.
- **2026-11-27 02:55 MT: a worker was killed for memory in a reference check** (pod day-block-kbrvz-8c6xp, job
  30089, the re-run of 2026-11-25 on c2397caa; OOMKilled, exit 137, 12 GiB limit). The day had published at 02:12
  and stays published; the kill came 42 minutes into its reference check (8 jobs), run alone on the block's last
  day. Core said it on the alerts channel ("killed for lack of memory"). Lost: that day's reference report (the
  list still shows the afternoon nightly's, job 30062) and the check's own log, which is in no archive (the
  evening audit's engine finding C7, documented, not fixed). The same session's check completed that afternoon
  in 35 minutes, when 28 assets had no ACT01 capture; the canary's (a 2025 day, no event source) took 91 minutes
  and completed. Hypothesis: the reference suite's work on a session with full ACT01 and EXQ01 captures needs
  more than the node gives at 8 jobs. If so the nightlies are the days at risk, and in a block a check runs
  beside the next day's work, so a kill there costs the day in progress and a cold start. Pod log kept:
  `~/claude-artifacts/checks/oom-2026-11-27/`. Re-runs of reference checks are off for the run. WATCH: every
  nightly's check; memory deaths in blocks. OPS, HIGH.
- **2026-11-27 10:01 and 10:07 MT: the first recorded provider refusals** (`core.provider_refusal`: 228 HTTP 429 on
  3 of 8 running blocks, two bursts of 179 and 49; PROVIDER_THROTTLED alerted by itself; no job failed). What the
  record shows:
  - Intrinio's words, the same on every one: "You have exceeded the limits for how frequently you can make API
    calls. Please contact support if you need a higher limit." No rate-limit header, no Retry-After. Nothing the
    failure classifier reads as fatal, no secret: the evening audit's worry about the body is settled.
  - Core's own count of requests in the minutes before: 1,340, 1,367, 1,341, 1,599, 1,399, then 753 in the minute
    of the first burst. Never near 2,000. Intrinio's usage endpoint read at 10:09 agreed with core's count for
    that minute (697 at 54 s against core's 736) and lists a one-minute limit of 2,000 per access code (`api`,
    `opra_historical_intervals`, `us_fundamentals`, ...), each far under.
  - The droplet's capture was not running (it finished at 12:02 UTC).
  - 126 of the 228 were on `/securities/{NVDA,MSFT,AMD}/prices`, each from a single worker within a minute.
  So the one-minute count does not explain the refusals, on this day or on 11-25. Hypothesis (not tested): a
  shorter window. A worker that gets a budget lease may send up to 600 requests at once, so several hundred can
  land in a second; core bounds the minute, nothing bounds the second. If so, lowering the minute ceiling does
  not help and pacing requests inside a lease would. Cost while it lasts: core halves the ceiling for five
  minutes after each refusal. WATCH: refusals per hour and whether any capture gives up. OPS / PROVIDER, HIGH.
- **The spend line lags by up to a day and can read backwards** (2026-11-27 10:36 MT): core's hourly readings all
  carry DigitalOcean's `generated_at` 2026-11-27 03:43 UTC (21:43 MT the evening before), and the month-to-date
  figure fell from 384.41 to 376.38 between two of them, so the line says "-$1.62 a day" with nine worker nodes
  running. Core reads what DigitalOcean serves; the figure is DigitalOcean's and is refreshed about daily. So a
  runaway cost shows a day late. By arithmetic, not measurement: 9 `s-8vcpu-16gb` nodes at $0.167/h are $1.50/h,
  12 are $2.00/h (about $48 a day), beside the core node and the database. OPS.
- Words on the channels (owner's paste, 2026-11-27): the plain-words rule (C-091) leaves holes where an id was
  ("release: (owner): ...", "Daily runs stopped: was withdrawn"); the memory kill's line says "about 52 min of work
  to redo; nothing left to redo"; the progress channel does not say when a day publishes. OPS.
- **The reference check's failed and unexplained comparisons are read once the database is full, not before**
  (owner, 2026-11-27: "something we need to investigate but only once we have a full database... Not something to
  investigate now, just record it."). Recorded so far on the frozen builds: the canary 2025-12-10 (job 30086):
  94,363 checked, 2,482 failed, 230 unexplained, 154 classes, 20 measurements, 8 reference errors. Each day's
  report is in core (`vyreon-core refcheck list`, `refcheck show <date>`); the REFCHECK_DISAGREES alert stays open
  through the run and is evidence, not an alarm. CHECKER / SCIENCE.
- **The live-day reconciliation against the trades API was decided and never built** (read-only trace,
  2026-11-27, `~/claude-artifacts/checks/nightly-volume-source-2026-11-27.md`; the coordinator verified the two
  key points). On a nightly every tape-read sensor takes its trades and volume from the replay file alone; no
  equity trades endpoint is called anywhere in the engine. The volume check compares the tape's own share count
  with the official daily bar at 2% (`consolidated.rs:447-453`). The engine's decision record says of the
  trades-API reconciliation "Live days (droplet phase, not built yet)" (`docs/DECISIONS.md:3467`); core's
  `PROVIDER_FAULTS.md` P-04 states it as the owner's decision. So since 2026-11-06 the nightlies withhold
  PCR-UACT-I01 and DLM-VWAP on most assets (55 of 64 on 11-25). ACT01 and EXQ01 are option captures (30-minute
  bars and trades of 20 contracts) and have nothing to do with equity volume. Tape and official volume are
  already kept per asset and day in each tape cache's `derived/derived.json`, so a daily record of the two needs
  no new capture. Not established: the size and sign of the difference on 11-25. For the MVP this is a candidate
  BLOCKER on recent days if the report needs intraday volume or VWAP. SCIENCE / OPS, HIGH.
- **Decided and not built: the sweep** (read-only, 2026-11-27,
  `~/claude-artifacts/checks/decided-not-built-2026-11-27.md`; 39 items settled: 8 decided and not built, 3 stated
  as fact and not true in code, 16 built since (stale text), 12 deferred on purpose; about 150 phrase hits not
  checked in detail and 7 not established, listed in the file). The consequential ones:
  1. The live-day trades-API reconciliation (above). Verified.
  2. `PROVIDER_FAULTS.md` P-04 still said the quote widths are withheld by the date rule; D-567 retired it.
     Corrected in that file 2026-11-27.
  3. Engine D-404's "skip and state" is not applied to the EVC history view: `vyreon-cli/src/day.rs:1150` fails on
     the first problem tape session. Code read by the coordinator; its effect on a day is not established.
  4. Engine D-396 (owner, 2026-11-19): a bulk option chain missing contracts the snapshot shows active should go
     to the API; only a count (`bulk_snapshot_absent`) exists. Its effect on open interest and volume: inferred.
  5. "Recompute only where published values change" (owner, 2026-11-26): core's planner still selects by method
     version; the commit cited as applying it (8d0b685) changed documents only. Verified. Recompute is off for the
     run, so nothing is affected yet; it matters before recompute is switched back on.
  Also: core's OCC volume check is a hand-run tool nothing schedules; `format=parquet` on the reader API is
  absent; there is no canary job and `release.sh` does not refuse without a real day; the D-140 rule on a missing
  bar is unimplemented. SCIENCE / OPS.
- **The pace inside a block, first measurement (job 30091, its second day 2026-09-18, 2026-11-27):** 195 min from
  one day's publication to the next day's start of compute: plan and surfaces 51, intents 9, intent B 104, then
  30 min waiting for the previous day's reference check to finish (it runs beside the day and is joined before
  the next day starts). The cold first day took 286 min. One day on one block, with other blocks starting beside
  it: not yet a rate. If it held, 50 days are about 6.8 days of wall time per block and the whole day layer
  about a week with 12 blocks, near 2,000 node-hours ($330 at $0.167/h, by arithmetic). The 30-minute join is a
  sixth of the cycle. OPS.
- **Decided and not built: the full sweep** (all phrase matches checked, 2026-11-27; four files
  `~/claude-artifacts/checks/decided-not-built-2026-11-27*.md`; about 330 entries read, most incidental). Beyond the
  first pass's items, labelled as the sweeps gave them unless marked verified:
  Affecting published values or the nightly:
  - Engine D-136 rule 2 (owner's dividend work): an actual ex-date replaces a projected one. The rule exists in the
    kernel but the dividend request ends at T, so no later ex-date ever reaches it. A dividend payer's surface,
    forwards, IV30 and Greeks rest on projected ex-dates (bears on catalog item 1, UUP). PROVEN for the request,
    inferred that no other path feeds it.
  - Core C-094: the whole queue still pauses on a TAPE job out of attempts and on a refused bundle (item 22).
    Verified. DURING THE RUN: either one stops every block and the nightly until `queue resume`.
  - Engine "Rules in force" 5: the company template is chosen by the ticker "JPM"
    (`h5-company/src/lib.rs`, `Template::for_ticker`). Verified. Ticker-specific handling.
  - Engine "Rules in force" 3: no production classifier of withholding causes exists; only a draft tool table,
    with 17 of 41 sampled reason codes unclassed (inferred). Bears on the census's ENGINE / STATED split.
  - Engine D-102: the trades-API tape as the intraday reference: only a coverage stub exists.
  - Engine D-274: longer P01/PATH views (still 153 captures). Inferred.
  - Engine note on D-162: a refused translation publishes a generic reason.
  - Core C-060: the weekly baseline fixed at 252 sessions; the engine's API still uses every earlier week. Inferred.
  Not affecting published values:
  - Core C-069: a post Discord refuses with a 4xx is retried forever ahead of every later post; background tasks'
    join handles are dropped. Core C-026: no login in the `vyreon_reader` role. Engine D-258: `/v1/review` omits
    the flag line's basis. Engine D-461: six tape-reader findings assigned to a later bundle and not done. Engine
    D-521: INT-IVSC01's end-to-end tests still ignored.
  - AGENTS.md states as fact what is only partly true: "8 worker nodes" (the manifests allow 12); "Scaling goes
    only through core" (hand Job manifests and `scale-pool.sh` still ship); the API's default detail.
  Not settled: 37 items across the three files, most needing the cluster or the owner; 13 "Listed, not fixed" rows
  in MILESTONES not checked. Stale text found: MILESTONES said the D-560 census stopped unfinished (it completed).

## What needed an agent (kept through the run; evaluated in step 6 of the plan of record)
Each line is something that happened only because an agent looked or acted. State as of 2026-11-27 noon.
| What | State |
|---|---|
| Resuming a paused queue after one job fails (a tape job out of attempts, a refused bundle) | being built on core `core-s8`, unreleased |
| Noticing provider throttling | alert built and working (C-095) |
| Reading why a worker died | alert built and working (C-091 `lease_death`) |
| Seeing when days publish | fixed on core `core-s7`, unreleased (C-100) |
| Slowing requests per second | built on core `core-s6`, unreleased (C-099); still needs someone to switch it on |
| Building images and running a release | by hand, with a Docker credential workaround for the core image |
| Queuing phase 1 in order (the newest block first, the rest once it was claimed) | by hand |
| Queuing the history passes after the day layer | by hand; not yet done |
| Re-running a day whose capture was lost | by hand (the 11-25 re-run) |
| Re-running a reference check that was killed | by hand; the automatic re-run is off for the run |
| Judging whether the run is healthy enough to continue | by hand; numeric stop conditions owed |
| Reading a pod's logs to explain a slow or lost step | by hand; `run-logs` are kept, nothing reads them |
| Checking what DigitalOcean actually charges against the spend line | by hand; the line lags a day |
- **A core restart kills a worker that is in its first minute** (2026-11-27 11:56 MT, the C-099 release): pod
  day-block-dh8dc-csl9t (job 30102, started 11:55) was fetching tape caches from core, got "error sending
  request" and exited 1. The eleven running blocks rode through the same restart (as they did five times before).
  The job waits for its dead lease to expire. A release during the ramp can hit a starting pod. OPS.
  RECOVERED BY ITSELF, no one acting (owner asked to be told): pod died 11:56; lease ended EXPIRED 12:06:12 and
  the job was queued again; core posted "a block (Jul 8 – Sep 16) ... stopped at 12:06: the worker exited with an
  error (code 1); about 11 min of work to redo; it starts again by itself" at 12:07; a new pod
  (day-block-fhj6v-85xnn) claimed it at 12:18:39, attempt 2. 23 minutes lost on one block: 10.5 for the lease to
  expire, 12.5 until the next pod claimed (the ramp's spacing and a pod's start).
- **The gate register** (read-only inventory, 2026-11-27, `~/claude-artifacts/checks/gate-register-2026-11-27.md`;
  the agent's reading: NOT yet verified by the coordinator; engine `worker` at 760a8760). 84 rows. Of 41
  candidate gates (thresholds 17, count minimums 12, consistency checks 10, dates 2): origin owner 12, a published
  standard 9 (six of them the one 40 CFR 50 citation of D-404), agent or engineering 20; evidence at origin none
  stated 10, one date 7, 2–5 dates 4, more 11, a standard instead of data 7, decision not read 2. About 140
  further reason codes named and not traced; 12 rows that fire in the census only partly traced. It judges
  nothing: it is what each gate is read against when the population exists. Firing counts in it are from 4 days
  and are not a rate. SCIENCE.
- **Refusals under the per-second bound (2026-11-27 13:49 and 13:51 MT):** 28 more (11 and 17) on 3 workers, with
  the grants of every second at 30 or less (`core.budget_lease`). Smaller than before the bound (179, 49, 105,
  59), not gone: one comparison, not a result. What the record rules out as the whole cause: the minute (1,590
  and 1,022 in the minutes before); a sustained rate (12:16 to 12:39 ran 24 minutes at about 1,600 a minute with
  none); the ten-minute total (15,090 before 13:49; it reached 16,170 without a refusal). Intrinio's usage report
  at 13:53 again shows only one-minute limits of 2,000 per access code, all far under. The refused requests are
  those of one stage of a worker's download (options intervals of ACT01, fundamentals, security prices, option
  snapshots), not the bulk of the traffic. Hypothesis, untested: a limit on those endpoints or on a short burst
  to one of them. No capture is known to have been lost. WATCH. OPS / PROVIDER.
  Concurrency is NOT ruled out (owner's question, 2026-11-27). From `core.budget_lease` since 07:30 MT, by how many
  workers were drawing in a minute: 1 worker, 137 minutes, none with refusals; 2 workers, 73 minutes, 1 with; 3
  workers, 56 minutes, 4 with; 4 workers, 32 minutes, 2 with; 5 workers, 2 minutes, none. Every refusal came with
  two or more workers downloading at once. Seven minutes with refusals in all: suggestive, not a result. Core
  counts requests granted; nothing records how many requests are in flight at one moment, which is what a
  concurrency limit would act on.
  14:44 MT, the largest episode under the per-second bound: 175 refusals on 3 workers in one minute, 159 of them
  on `/options/interval/<contract>` (ACT01's 30-minute option bars; Intrinio's access code
  `opra_historical_intervals`), the rest on price adjustments and fundamentals. All three workers were in the
  same stage of their download at once. Core had counted 1,590 to 1,650 a minute for the eight minutes before, by
  2 to 4 workers. So the bound on grants does not hold the episodes down (28, then 175), and the evidence now
  points at that endpoint when several workers call it together. No job failed; the days of the blocks hit so far
  publish with 0 engine faults. Pace over the last hour: 3 days published by 12 blocks. WATCH whether the
  episodes slow the run (each halves the ceiling for five minutes and sends ACT01 into its retries).
- **Blocks idle for hours waiting on a reference check (2026-11-27 16:28 MT; core raised NO_PROGRESS by itself for
  job 30093).** A day's reference check runs beside the next day and must finish before the day after starts
  ("joined"). Three of the twelve blocks were waiting on one with nothing else to do: 2024-09-18's block for 170
  min (its check of 2024-09-18 had run 213 min and was still working: 8 processes at 97% CPU, caches written
  minutes before; the pod held 10.4 of its 12 GiB), 2024-11-27's for 89 min, 2025-02-12's for 87 min. The seven
  checks that have completed on this build took 44 to 127 min (188 to 335 CPU-minutes). Earlier builds' records
  show the same split on 2024 days: 19 to 81 min for some, 192 to 358 min (1,300 to 2,150 CPU-minutes) for
  others; which family of checks is slow is not established. The check's deadline is 600 min. Cost: on such a day
  the block's cycle is the check, not the compute (2 h), so these blocks could run at half the pace or less.
  Memory during a check is near the limit: the one kill so far was in a check. WATCH: how long these three take;
  kills. OPS, HIGH (it bears on the finish date).
- **The records checkpoint at 23 days (2026-11-27 16:45 MT): the run leaves its records.** Of 23 published days:
  `run-logs` KEPT for 23, a full run report (`fill`, `memory`) for 23, the withholding tally for 23; step history
  for every lease; 644 refusals recorded. One thing does not scale: `vyreon-core faults` over the 23 days took
  121 s to print its first line (it took 0.6 s a day before the audit fix made it read every body schema; it re-reads the
  bodies instead of the stored tally). At that rate a census of 597 days is not usable. To fix on the unreleased
  core branch: the command reads `core.withheld_tally`. OPS.
  First of the three finished (2024-09-18, job 30093): the report says "suite 217 min, 396 CPU min"; the block
  waited 175 min after publishing its second day (13:38 to 16:33 MT) and then went on. 396 CPU-minutes is in the
  range of the quick checks (188 to 335), so this check was long in wall time, not in work: it ran beside the
  day's compute at the lowest priority and, by the record, did most of its work only afterwards. Why the last
  stretch took nearly three hours with eight processes busy is not established. The other two blocks were still
  waiting at 16:55 (115 and 114 min).
- **CDD-MACRO01: the industrial-production series is delivered and refused by a unit-label guard, on every asset
  on every day.** Verified 2026-11-27 in the published bodies (AAPL, 2024-07-09 and 2026-09-17, build 760a8760;
  `series_evidence`): CPIAUCNS and FEDFUNDS are SUPPORTED / MATCHED; INDPRO has 1,306 rows returned and
  `metadata_gate` = `support_state` = WITHHELD_WRONG_UNIT. From the stored tally: INVALID_REQUIRED_INPUT on 63 to
  64 assets on 23 of 23 published days. The guard (D-044, amended by D-508 on 2026-11-25; `h3-macro/src/lib.rs`
  about 292–338) accepts the unit label "Index 2017=100" or a check that the twelve 2017 values average within 0.5
  of 100. The data is present: this is a guard, not an absence. Which half of the guard fails, and since when,
  is not established. A candidate for the short list of any second pass: one input, one condition. SCIENCE, HIGH.
- **VS-V03 gives up on thin chains by a row count, not by its fit** (2026-11-27; the owner's intent for the
  sensor: "a robust local IV level by expiry, smile skew slope, and residual dispersion in log moneyness space.
  That should handle sparse chains"). In code (`h3-v03/src/lib.rs` 43–51 and the fit's comment at 124, read by
  the coordinator): one expiry (the first standard monthly 14 to 365 days out); a window in log-moneyness scaled
  by the strike spacing (the owner's D-086 and D-093; D-093 records 337 to 459 cells at 80%); then at least 3 rows
  with 1 each side for the level and at least 7 rows with 2 each side for the slope, else INSUFFICIENT_ELIGIBLE.
  The gate register traces 7, 2, 3 and 1 to D-029 (2026-09-29), an engineering choice on 12 assets over
  2026-08-14..09-18 with no reason stated for the numbers (the register's reading of the decision text). Fires
  so far on 9 assets over 4 days (DBA, EMB, HYG, INDA, TIP among them). The universe is meant to grow to the full
  market, so this does not generalise. Candidate published methods, FROM MEMORY, each to be checked against its
  source before use: at-the-money-forward IV interpolated in total variance between the bracketing strikes
  (level; needs two quotes); the 25-delta risk reversal and butterfly convention (needs quotes near 25 delta); SVI
  and SSVI (Gatheral; Gatheral and Jacquier: one fitted curve, SSVI pooling across expiries, the most forgiving;
  the owner's 2026-10-14 investigation used a pooled same-day SSVI); Cboe's VIX and SKEW methodology (needs a wide
  strip). Decision order: a published standard first. SCIENCE, HIGH.
  17:27 MT (snapshot row): 26 days published; four blocks waiting on a joined reference check (2024-11-27 for 147 min, 2025-02-12 for 145 min, 2025-07-10 for 2 min, 2026-04-24 for 18 min); no refusals since 16:39, no worker death.
  17:58 MT: 27 days published. The checks of 2025-07-10 and 2026-04-24 finished in 61 and 75 min (256 and 257 CPU-min). The two long ones still hold their blocks (178 and 176 min); NO_PROGRESS opened for job 30094. Looked at 30094's pod (read-only `ps`): the suite has run 221 min and is down to one busy Python process at 84% of a core, with the worker idle; its `refcheck.log` is empty (0 bytes), so what that process is doing cannot be read. HYPOTHESIS: these long checks end in a single-process stage that eight cores do not speed up. Not intervened: the check is working and its deadline is 600 min.
  18:29 MT: 29 days published; no refusals or deaths in 40 min. The two long checks still hold their blocks (209 and 207 min; NO_PROGRESS open on jobs 30094 and 30095). Checks that finished since: 2025-12-01 in 42 min (189 CPU-min), 2024-07-09 in 58 min (265). Precedent for a long one: an earlier build's check of 2024-07-09 (job 21814) took 366 min and 2,021 CPU-min.
- **Second memory kill, again in a reference check (2026-11-27 18:50 MT).** Job 30100 (block 2026-02-11), lease 3135, pod `day-block-j75pd-4rznp`: `core.lease_death` says "killed for lack of memory". Step history: it published and archived 2026-02-12 at 18:28, then sat 21 min at the step "reference check 2026-02-11 (joined) + reference check 2026-02-11" and died. The compute was over, so the check alone (or two checks at once, as that step text reads: HYPOTHESIS, not checked in code) exceeded the 12 GiB limit. Recovered by itself: lease 3143 on pod `day-block-hmt2q-f77ds` began 2026-02-13 at 18:49; both published days stand. Not intervened. Both kills so far (this and the 11-25 re-run) were in the reference check. OPS, HIGH.
  18:59 MT: 32 days published; 5 in the last hour; no refusals. The two long checks: 239 and 238 min.
  19:31 MT: 32 days published, 2 in the last hour. The check of 2025-02-12 finished: "suite 298 min, 668 CPU min"; its block waited about 265 min and went on (job 30095). 2024-11-27 still holds its block (271 min); 2024-09-19 is at 60 min. Job 30100 is downloading after its memory kill. No refusals, no new deaths.
  20:02 MT: 36 days published, 4 in the last hour. Six of twelve blocks are waiting on a joined reference check: 2024-11-27 (302 min), 2024-09-19 (91 min), 2025-07-11 (22), 2025-12-02 (17), 2026-04-27 (12), 2026-09-22 (3). No refusals, no new deaths.
  20:33 MT: 38 days published, 6 in the last hour. The four short waits of 20:02 cleared. Still waiting: 2024-11-27 (333 min), 2024-09-19 (122 min). No refusals, no new deaths.
  21:04 MT: 40 days published, 3 in the last hour. Still waiting: 2024-11-27 (364 min), 2024-09-19 (153 min). No refusals, no new deaths.
  21:35 MT: 41 days published, 3 in the last hour. A refusal episode: 275 in three bursts (21:07: 94 on 2 workers; 21:15: 144 on 3; 21:28: 37 on 1), total now 919; core raised PROVIDER_THROTTLED. Still waiting on reference checks: 2024-11-27 (395 min), 2024-09-19 (184 min; NO_PROGRESS open on job 30093). No new deaths. Note: the NO_PROGRESS problem for job 30094 shows "resolved 21:25" while its step is unchanged since 15:01: not looked into.
  22:06 MT: 43 days published, 3 in the last hour; no refusals since 21:28 (PROVIDER_THROTTLED closed), no new deaths. The check of 2024-09-19 finished: "suite 226 min, 462 CPU min"; its block went on. 2024-11-27 still holds its block (426 of a 600-min deadline). Long checks so far on this build: 217, 298, 226 min, all on 2024-09 to 2025-02 dates, and one unfinished.
  22:37 MT: 45 days published, 4 in the last hour; no refusals, no new deaths. 2024-11-27 still holds its block (457 of 600 min); 2025-02-13 is at 72 min on the block that had the 298-min check.
  23:08 MT: 46 days published, 3 in the last hour; no refusals, no new deaths. 2024-11-27 still holds its block (488 of 600 min); 2025-02-13 at 103 min.
- **Third memory kill, the same shape as the second (2026-11-27 23:31 MT).** Job 30102 (block 2026-07-08), lease 3139, pod `day-block-fhj6v-85xnn` OOMKilled: it published and archived 2026-07-13 at 23:12, then spent 19 min at "reference check 2026-07-10 (joined) + reference check 2026-07-10" and died. Recovered by itself: lease 3145 began 2026-07-14 at 23:31; its 4 published days stand; the check of 2026-07-10 has no report. On the step text (read in `vyreon-cli/src/days.rs:570` and `refcheck.rs:1112/1129`): it is two wait declarations for ONE check (the join, and the check starting or starting again after the join), not two suites: the earlier "two checks at once" hypothesis is not supported by the code. What the two kills share: the check started (or restarted) only after the join and died about 20 min into running alone. Three kills so far, all in the reference check. OPS, HIGH.
  23:39 MT: 52 days published, 7 in the last hour; no refusals. The check of 2024-11-27 finished by itself before its deadline: "suite 540 min, 1066 CPU min"; its block waited about 500 min and went on. 2025-02-13 is at 134 min.
  00:10 MT (11-28): 53 days published; no refusals, no new deaths. Job 30102 is downloading after its memory kill. Waiting on reference checks: 2025-02-13 (165 min), 2024-09-20 (42 min), 2025-07-15 (14 min).
  00:41 MT: 54 days published, 2 in the last hour; no refusals, no new deaths. Waiting on reference checks: 2025-02-13 (196 min; NO_PROGRESS open on job 30095), 2024-09-20 (73 min).
  01:12 MT: 55 days published, 2 in the last hour; no refusals, no new deaths. Four blocks waiting on reference checks: 2025-02-13 (227 min), 2024-09-20 (104 min), 2026-09-24 (23 min, in the "(joined) + reference check" state that preceded both recent memory kills), 2026-04-29 (19 min).
  01:43 MT: 58 days published, 4 in the last hour; no refusals, no new deaths. Five blocks waiting on reference checks: 2025-02-13 (258 min), 2024-09-20 (135 min), 2026-09-24 (54 min in the "(joined) + reference check" state, alive: that state is not always fatal), 2024-11-29 (29 min), 2025-09-24 (2 min).
- **A day stopped because the compute found too little memory to start (2026-11-28 01:58 MT); the block restarted by itself.** Job 30091 (block 2026-09-17), lease 3126, pod `day-block-5qhh8-trmwx` (status Error): `core.lease_death` "the worker stopped: intent b: the executor failed (exit 2)". The evidence core stored (`core.job_evidence`, job 30091; `intent-b.log` is one line): "H3 asset failed: resource capacity: one worker needs 335544320 memory bytes plus 805306368 headroom and 2147483648 scratch bytes; available memory 468283392". So intent B of 2026-09-25 refused to start with 0.47 GiB available, at 00:39 MT, after a 634 s plan. The reference check of 2026-09-24 had not started then (pod log: "0.0 CPU-min done beside the next day (not started before the join)"), and the fill of 2026-09-28 was running beside it; WHAT held the memory is not established. The worker then waited 76 min for that check, reported the stop, left its logs (run-logs 2026-09-25 KEPT, 3.6 MB) and the job was queued again: lease 3146 on `day-block-ntq8z-t6nfw` began 2026-09-25 again at 02:03. Its 6 published days stand. Not intervened. A fourth memory event, the first outside the reference check; if the same day stops the same way on the second attempt it is a blocker. OPS, HIGH.
  02:14 MT: 60 days published, 5 in the last hour; no refusals. Waiting on reference checks: 2025-02-13 (289 min), 2024-09-20 (166 min), 2024-11-29 (60 min), 2025-07-16 (19 min), 2026-02-13 (2 min). The check of 2026-09-24 finished in 67 min.
  02:46 MT: 60 days published, 2 in the last hour; no refusals, no new deaths. The check of 2024-09-20 finished: "suite 218 min, 475 CPU min". Still waiting: 2025-02-13 (321 min), 2024-11-29 (92 min), 2026-02-13 (34 min). Job 30091 is still downloading 2026-09-25 for its second attempt.
  03:17 MT: 63 days published, 3 in the last hour; no refusals, no new deaths. Five blocks waiting on reference checks: 2025-02-13 (352 min), 2024-11-29 (123 min), 2026-02-13 (65 min), 2026-04-30 (13 min), 2025-12-08 (5 min). Job 30091 still downloading 2026-09-25 (second attempt).
  03:48 MT: 64 days published (one more publishing), 4 in the last hour; no refusals, no new deaths. Waiting on reference checks: 2025-02-13 (383 min), 2024-11-29 (154 min), 2025-12-08 (35 min, alive in the "(joined) + reference check" state). Job 30091 has been downloading for its second attempt since 02:03 (a fresh worker downloads the whole window again).
  04:19 MT: 66 days published, 3 in the last hour; no refusals, no new deaths. Job 30091 reached the compute of 2026-09-25 on its second attempt (plan and surfaces, 12 min). Waiting on reference checks: 2025-02-13 (414 min), 2024-11-29 (185 min; NO_PROGRESS open on jobs 30095 and 30094), 2025-09-25 (17 min). Block 2025-04-25 has been in intent B of 2025-05-01 for 126 min.
  04:50 MT: 67 days published, 2 in the last hour; no refusals, no new deaths. Job 30091 is past the plan on its second attempt at 2026-09-25 (intents and acceptance, 13 min). Waiting on reference checks: 2025-02-13 (445 min), 2024-11-29 (216 min), 2024-09-23 (22 min). Block 2025-04-25: intent B of 2025-05-01 at 157 min; read-only `ps` shows it working (compute workers at 63 to 72%% of a core each) with the check of 2025-04-30 running beside it at about the same share (three suite processes of 0.6 GiB each); the pod counts 11.5 GiB against its 12 GiB limit (cgroup `memory.current`, page cache included). So the check beside the day competes with it for the processors here.
  05:22 MT: 69 days published, 3 in the last hour; no refusals, no new deaths. The retried day got through the point where it stopped: job 30091, second attempt, intent B of 2026-09-25 has been running 11 min (the first attempt was refused at its start for lack of memory), so that stop was not a property of the day. The check of 2025-02-13 finished: "suite 481 min, 1347 CPU min"; its block went on. Waiting: 2024-11-29 (248 min), 2024-09-23 (54 min), 2026-07-14 (21 min). Intent B of 2025-05-01 is at 189 min.
  05:53 MT: 72 days published, 5 in the last hour; no refusals, no new deaths. Waiting on reference checks: 2024-11-29 (279 min), 2024-09-23 (85 min), 2026-05-01 (33 min), 2025-07-18 (11 min), 2026-02-17 (3 min). The 2025-05-01 day: its intent B finished at 05:10 (the executor log), the step is now in acceptance (`build-h5-field-panel` at 99%% of a core, 17 min); the step label "intent B and acceptance" covers both, so its 220 min is not all intent B.
- **Five history passes ran on this build without my scheduling them (found 2026-11-28 06:24 MT).** `core.job` 30104–30108 (ORDERED_PASS, 2024-07-09/10/11/12/15), created Fri 11:11 MT, each DONE within 1 to 4 min of its day publishing (derived revisions at 11:13, 13:01, 16:02, 18:13, 20:27). First measured cost of a history pass on this build: minutes. Not established: what created them and why the next days (from 2024-07-16) have none. MILESTONES said the passes were not scheduled; corrected there. OPS.
  06:24 MT: 74 days published, 5 in the last hour; no refusals, no new deaths. Waiting on reference checks: 2024-11-29 (310 min), 2024-09-23 (116 min), 2025-12-08 (37 min), 2026-02-17 (34 min), 2025-04-30 (6 min). The nightly day block is not in the queue yet (due 06:30).
  06:50 MT: 77 days published, 5 in the last hour. The retried day published: 2026-09-25 at 06:46 on its second attempt (job 30091), so the memory stop cost one attempt (about 4.7 h of a node) and no data. The nightly for 2026-11-27 began at 06:30: TAPE job 30109 leased (16 min), day block 30110 and pass 30111 queued behind it. Six refusals at 06:31–06:32 on one worker (total 925), as the nightly started. Seven blocks waiting on reference checks, the longest 2024-11-29 (336 min) and 2024-09-23 (142 min). No new deaths.
  07:21 MT: 77 days published, 3 in the last hour; no refusals since 06:32, no new deaths. The nightly got its own node without displacing a block: TAPE 30109 DONE, day block 30110 leased and downloading 2026-11-27, 13 worker pods running, 14 nodes in the cluster (one more than before); the queue stayed unpaused (`core.queue_control`). The checks of 2024-11-29 and 2024-09-23 finished (their blocks moved on); waiting now: 2025-04-30 (63 min), 2025-02-14 (32 min).
- **The coverage table by complete readings exists (2026-11-28 07:55 MT; read-only, 6 s over 80 days).** Query `~/claude-artifacts/checks/phase1-run/sensor-coverage.sql`, output `sensor-coverage-latest.tsv` beside it: per sensor, readings, readings withheld whole, readings with any withheld piece, and the commonest reason, from `core.withheld_tally` against `vyreon.measurement`. It replaces the 23-day draft (`base-coverage.sql`), which missed three families. At 80 days, of 64 base sensors: 13 at 100%%, 24 at 95 to 99.9%%, 3 at 80 to 94.9%%, 24 under 80%%. It is the STRICT count: every withheld piece makes its reading incomplete, including pieces stated NOT_APPLICABLE (CDD-FND01, CDD-EVENTS01, FIELD-DEP01 read 0%% for that reason alone) and NO_PRIOR_HISTORY; the open question "which pieces are required" decides how many of the 24 are real. Not yet applied: the 75%% intraday rule. For the 100-day evaluation.
  07:52 MT: 80 days published, 3 in the last hour; one refusal at 07:44; no new deaths; queue unpaused. The nightly 30110 is downloading 2026-11-27. Waiting on reference checks: 2025-02-14 (64 min), 2026-07-15 (24 min), 2025-07-21 and 2026-05-04 (10 min).
  08:23 MT: 81 days published, 4 in the last hour; no new deaths; queue unpaused. A refusal episode at 08:01:15–08:01:59: 153 on 7 workers (total 1,079), 127 in `captures` (92 on `/options/interval/`), 23 `company`, 4 `api_json`; core held 769 to 1,775 at the refusals. The NIGHTLY worker (`day-block-daily-28p5x-fb4mh`) is not among the refused: none of its captures was refused. It is at the option-trade capture (exq01) of 2026-11-27. Waiting on reference checks: 2025-02-14 (94 min), 2025-07-21 (40 min).
  08:54 MT: 83 days published, 3 in the last hour; no refusals since 08:01, no new deaths; queue unpaused. The nightly 30110 finished its ACT01 capture (08:21) and its option-trade capture (exq01, 15 min, done 08:36) with no refusal on its worker, and is in the declared wait for the captures' source cutoffs (D-564's 30-min margin). Waiting on reference checks: 2025-02-14 (125 min), 2024-09-24 (16 min), 2025-09-29 (7 min).
  09:25 MT: 86 days published, 5 in the last hour; no refusals since 08:01, no new deaths; queue unpaused. The nightly 30110 is computing 2026-11-27 (plan and surfaces, 15 min). Waiting on reference checks: 2025-02-14 (156 min), 2024-09-24 (47 min), 2024-12-02 (9 min), 2026-02-18 (2 min). An oddity in the step text, not looked into: job 30092 still shows "reference check 2024-07-09 + …" on its tenth day, although that check reported at 18:29 on 11-27 (58 min); job 30099 likewise shows 2025-12-08 for hours. The step label may name a check that is over. OPS, LOW.
- **Reference check durations on this build, by month (2026-11-28 09:56 MT; `vyreon-core refcheck list`, 65 completed checks of jobs 30091–30102).** Wall time: median 68 min, 90th percentile 217, max 540; 10 of 65 over 120 min. By the date checked (count, median, max): 2024-07 (8, 61, 119); 2024-09 (4, 218, 226); 2024-11 (2, 460, 540); 2025-02 (2, 390, 481); 2025-04 (4, 81, 105); 2025-07 (9, 58, 113); 2025-09 (8, 63, 86); 2025-11 (1, 44, 44); 2025-12 (8, 58, 82); 2026-02 (2, 102, 107); 2026-04 (5, 68, 75); 2026-05 (2, 82, 90); 2026-07 (4, 63, 89); 2026-09 (6, 95, 127). EVERY completed check on the 2024-09, 2024-11 and 2025-02 blocks was long (8 of 8, 217 to 540 min), and none elsewhere passed 127: the long check is a property of those dates (or of those three workers), not chance. Those three blocks have published 6, 4 and 4 days against 7 to 10 on the others. Not established: what in those dates makes the suite slow. For the evaluation. OPS, HIGH.
  09:56 MT: 87 days published, 4 in the last hour; 38 refusals at 09:26 on 2 workers (total 1,117; alert raised); no new deaths; queue unpaused. The nightly is in intents and acceptance (13 min).
  10:27 MT: 89 days published, 3 in the last hour; no refusals since 09:26, no new deaths; queue unpaused. The nightly is in intent B of 2026-11-27 (15 min). Waiting on reference checks: 2025-02-14 (218 min), 2024-09-24 (109 min), 2024-12-02 (71 min), 2026-05-05 (25 min): the three slow-era blocks are all waiting again.
- **Fourth memory kill in a reference check (2026-11-28 10:50 MT), again on job 30091.** Pod `day-block-ntq8z-t6nfw` (lease 3146) OOMKilled at 10:50:04 (`kubectl get pod`), 11 min into "reference check 2026-09-25 (joined) + reference check 2026-09-25", after publishing and archiving 2026-09-28 at 10:38 (block: 8 days published). At 10:58 core had NOT yet recorded the death (`core.lease_death` has no row; the lease is still open): the three earlier kills were recorded within a minute. To watch: how long core takes to notice and requeue. Four of four memory kills came 11 to 21 min into a check that started only after the join. OPS, HIGH.
  10:58 MT: 91 days published, 4 in the last hour; no refusals since 09:26; queue unpaused. The nightly is in intent B (46 min). Waiting on reference checks: 2025-02-14 (249 min), 2024-09-24 (140 min), 2024-12-02 (102 min), 2025-07-22 (21 min).
  11:09 MT: core recorded the kill at 10:58:36, 8.5 min after the pod died at 10:50:04 and 14 s after the lease expired at 10:58:22 (`core.lease`, `core.lease_death`): core learns of a killed worker when its lease expires, not when the pod dies, so the delay is up to one lease term. The block restarted by itself: lease 3149 on `day-block-f9lvm-gml9f` began downloading 2026-09-29 at 10:59. 13 worker pods running. Not intervened.
- **Inside two long reference checks (2026-11-28 11:21 MT; read-only `ps`, the check's directory and the pod's cgroup counters).** (1) Memory: on `day-block-xdfgx-s9l5n` (check of 2025-02-14) the suite's parallel stage runs worker processes of about 1.5 GiB resident EACH (five listed at 1.53 GiB, 83 to 97%% of a core); with the configured 8 jobs that is about 12 GiB, the pod's limit; the pod's `memory.peak` reads 12.89e9 bytes, at the limit. This accounts for the kills without anything else running: 8 jobs × 1.5 GiB does not fit in 12 GiB. On the quicker dates the per-process size was 0.6 GiB (04:50 observation, check of 2025-04-30). (2) Time: on `day-block-sxggp-k4zrp` (check of 2024-12-02) the suite had run 160 min as ONE process at 82%% of a core, 0.95 GiB, with only its `dump` directory present; on the first pod `dump` is stamped 06:12 MT, `stream-cache` 09:36 and `ql-cache` 10:34, so about 3.4 h passed in the single-process stage before the parallel one began. So on these dates the long check is mostly a serial first stage that eight cores do not help. NOT established: what that stage does and why it is long on 2024-09 to 2025-02 (and why the processes are 2.5 times larger there). Candidate remedies for the fix pass, not decided: fewer suite jobs where memory is short (a setting), a memory budget per job, and profiling the serial stage. OPS, HIGH.
- **Spend, reconciled (2026-11-28 11:20 MT; `core.spend_reading`).** DigitalOcean's API gave core month-to-date 376.40 USD in its figure generated Thu 11-26 21:43 MT and 435.43 USD in the figure generated Sat 11-28 01:03 MT: 59.03 USD in 27.3 h, about 52 USD a day, which matches 12 to 13 nodes by arithmetic. Core's line "$6.98 a day" is wrong (it reads a rate across a figure that only moves when DigitalOcean regenerates it); the owner's dashboard showed 376.40 at about 11:20 MT on 11-28, the older figure. OPS: the spend line's rate needs fixing (already listed: the figure lags).
  The lever (2026-11-28 11:25 MT, read in code and manifest): the suite's process count is the worker's `VYREON_REFCHECK_JOBS` (`vyreon-cli/src/refcheck.rs:134`, default the machine's processors, 8); `deploy/k8s/50-keda.yaml` does not set it. Arithmetic on the observed sizes: the worker process itself holds about 1.7 GiB; 8 × 1.53 + 1.7 = 13.9 GiB, 7 × 1.53 + 1.7 = 12.4 GiB (still over the 12 GiB limit), 6 × 1.53 + 1.7 = 10.9 GiB. So 6, not 7, on these sizes (five processes sampled once: a thin basis). A pod reads the setting at start: the twelve running workers keep 8 until they end; only a restarted worker or the next pass would get the new value. The ScaledJobs roll out `gradual` (running jobs are not deleted on a change). There is no script that applies one worker setting; `release.sh` applies the manifest with a new image. TO DO for the fix pass: set it in the manifest for `day-block`, `day-block-daily` and `refcheck`; better, have the worker size the count from the memory it has. OPS.
  Coverage, recounted leaving out pieces stated NOT_APPLICABLE (same 80 days): unchanged in the bands: 13 at 100%%, 24 at 95 to 99.9%%, 3 at 80 to 94.9%%, 24 under 80%%. The 24: CDD-MACRO01, FIELD-SUB01, M0-PRINT-SIZE, SAI-EXQ01 (0); CDD-EVENTS01 (17), FIELD-FDSYNC01 (17), CDD-FND01 (36), PCR-UACT-I01 (42), FIELD-FDDIM01, FIELD-FDRMT01, FIELD-MHDEP01 (46), FIELD-OPTBR01 (49), PCR-UQTR-I01 (56), FIELD-SUP01 (59), PATH-L03-L07 (62), PCR-UPATH-I01 (66), SAI-ACT01 (67), SAI-ACT01-INTRADAY (69), CDD-CAPVAL01 (72), FIELD-DEP01, FIELD-DIM01, FIELD-RMT01, FIELD-SYNC01 (74), CDD-FND02 (76). By family: 10 cross-asset (FIELD), 5 company (CDD, incl. macro), 3 tape-read (PCR), 2 ACT01, 2 option-trade, 1 PATH, 1 macro counted in CDD. So "not applicable" does not explain the 24.
- **The reference check, profiled from its own stored stage timings (2026-11-28 11:29 MT; `core.refcheck_report.document`, the report's `stamps`; six reports of jobs 30092–30101; minutes as wall / CPU).**
  | Session | chain inputs | price, chain and FIELD owners | option | surface | intraday | report |
  |---|---|---|---|---|---|---|
  | 2024-07-09 | 25 / 107 | 9 / 8 | 7 / 54 | 8 / 59 | 4 / 33 | 4 / 4 |
  | 2025-12-01 | 20 / 76 | 5 / 5 | 5 / 39 | 5 / 39 | 3 / 26 | 3 / 3 |
  | 2026-04-24 | 28 / 95 | 23 / 23 | 6 / 47 | 7 / 52 | 5 / 35 | 4 / 4 |
  | 2024-09-19 | 31 / 104 | **163 / 163** | 6 / 45 | 10 / 78 | 12 / 70 | 3 / 3 |
  | 2024-11-27 | 36 / 113 | **224 / 224** | 8 / 56 | **110 / 162** | **116 / 465** | **46 / 46** |
  | 2025-02-13 | 28 / 104 | **198 / 198** | 7 / 52 | **81 / 224** | **101 / 703** | **65 / 65** |
  The long check is the stage "price, chain and FIELD owners": one process (wall equals CPU), 5 to 23 min on the quick dates and 163 to 224 min on the three slow-era dates. On the two worst the surface, intraday and report stages are also 10 to 30 times longer (intraday 465 and 703 CPU-min against about 30). Live, the suite's main process on a slow date had read 361 GB (`/proc/<pid>/io` rchar) in 166 min and 619 GB by 315 min on another; a quicker date's had read 124 GB when its parallel stage began. NOT established: what in that stage reads so much on 2024-09..2025-02 (the stage's code is `tools/reference/refcheck/__main__.py`, `run`, before line 552). The reports already carry these timings for every checked day: a per-stage table over the run is a query away. OPS, HIGH.
- **Reason classes, first of three files in (2026-11-28 11:39 MT): tape-read and option-activity reasons**, `~/claude-artifacts/checks/reason-classes-2026-11-28-tape-activity.md` (an agent's reading of the code at 760a8760; UNVERIFIED by the coordinator except the two date checks below). Its sort: GUARD: the 2%% volume check (PCR-UACT-I01, and its follow-on in PCR-UPATH-I01), the tape-against-official-bar comparison (both reasons), the dropout and lost-message thresholds, the feed-short route behind the "no certificate" reasons; PROVIDER: quotes absent from the file (QUOTE_BOOK_ONE_SIDED where the file has almost none), late start, a silent minute, option prints kept about 5 sessions, trade counts null before 2024-11-26; STRUCTURAL: zero trades in a cohort (0/0), no price to carry, options not listed yet. Date checks by the coordinator (`core.withheld_tally`, 92 days: 40 before 2025-09-04, 10 from then to 2025-11-25, 42 from 2025-11-26): QUOTE_BOOK_ONE_SIDED fired on 36 days, ALL before 2025-09-04, on all 64 assets (consistent with P-23: no quotes in the files before that date); the 2%% volume check fired on 82 of 92 days in every era (36, 10, 36; about 37 assets a day), so it is NOT confined to the short-tape era; the official-bar check on 59 days (36, 10, 13); NO_GOVERNED_COHORT_CERTIFICATE on 12 days spread over the whole range (2024-07-15 to 2026-05-06, about 44 assets a day).
- **Reason classes, second file in (2026-11-28 11:41 MT): the option-chain sensors**, `~/claude-artifacts/checks/reason-classes-2026-11-28-option-chain.md` (an agent's reading at 760a8760; UNVERIFIED except the PATH-L03-L07 row below; it ran no query, so its split of each count by producer is inferred). Its sort, in short: INSUFFICIENT_ELIGIBLE on VS-P01, PATH-L01, PATH-L03-L07, SAI-PD01, VS-P03, VS-L01, VS-O02, VS-O04, VS-OIJ01 is the 126-session percentile's floor of 95 eligible (D-404's 75%%: a history-window piece inside a base sensor, GUARD by the owner's ruling); VS-V03's row minimums GUARD; SAI-G01's 20-cell minimum GUARD with no decision found; ZERO_DENOMINATOR everywhere STRUCTURAL (0/0), to relabel; EMPTY_DELIVERED_POPULATION structural (options not listed yet) or provider (empty chain), not told apart by the code; PROVIDER_OI_INCOMPLETE and PROVIDER_VOLUME_INCOMPLETE part GUARD (1%% unknown mass, 0.5%% agreement) and part provider; CARRY_NOT_IDENTIFIED GUARD (3 two-sided call/put pairs, D-185, owner); the IV30/60/90 bracket reasons GUARD, convertible (nearest slice with its distance; IV60/IV90 are computed and discarded on IV30's state, D-086 "temporary"); PROVIDER_STRIKE_LABELS a guard to keep (the strikes are wrong when it fires).
  Verified by the coordinator in published bodies (PATH-L03-L07, DIA and XLK, 2025-07-10): the withheld roles are `current_drawdown.change5_difference.continuation_ratio` and `maximum_drawdown.change5_difference.continuation_ratio`, reason ZERO_DENOMINATOR. A drawdown's five-session change is exactly 0 whenever the asset sat at its high or its maximum drawdown did not move, which is common: the tally shows it on every one of 92 days, 5 to 55 assets a day (XLK on 55 days). So PATH-L03-L07's 62%% by complete readings comes from a secondary ratio that is undefined by arithmetic, not from a guard or missing data: it is the "which pieces are required" question in practice. Stating it NOT_APPLICABLE (or not counting it as required) lifts the sensor. SCIENCE, small.
- **Reason classes, third file in (2026-11-28 11:44 MT): company and macro**, `~/claude-artifacts/checks/reason-classes-2026-11-28-company-macro.md` (an agent's reading at 760a8760; UNVERIFIED except the macro transition below). The agent went beyond its brief: about 10 read-only SELECTs on the production database and 2 Intrinio requests through the MCP tool (`$INDPRO`, 2017 and 2018–2025), outside core's request budget; it wrote nothing but its file.
  **CDD-MACRO01 corrected: the unit guard was not always failing, and it is not an overfit rule.** Verified by the coordinator (`vyreon.measurement`, CDD-MACRO01 / AAPL, every stored revision): INDPRO read MATCHED on 74 revisions of 17 builds, captures 2026-11-12 to 2026-11-24 16:22Z, and WITHHELD_WRONG_UNIT on 116 revisions of 8 builds from the capture of 2026-11-24 22:18Z on; 5 revisions WITHHELD_NOT_DELIVERED. So the input changed between two captures six hours apart on 11-24, on builds from before D-508: D-508 did not cause it. The agent's account of the change (its own two provider reads, NOT re-checked by the coordinator): the 2017 values now average 98.890 against 99.99999 in the 2026-11-16 fixture, and the 2022 values average 100.00001: the series was rebased to 2022 = 100, so the guard's "2017 values average within 0.5 of 100" half fails on every capture taken since, and every backfilled day is captured now. The earlier catalog entry called this a guard that "is simply off"; that was wrong: it detected a real change of base. What is still wrong is the response: part of the sensor blank on every asset for four days with no notice. Under the rule that an observability gap becomes a notification: core should report a measurement that goes from published to withheld on (nearly) every asset between two days. The remedy is the governed base (2022 = 100, the checked year, a new real fixture) and a re-capture of macro for the stored days, not a flag. SCIENCE small; OPS a watch check.
  The file's other rows, unverified: most company "not applicable" pieces are structural by template (bank-only bases, 20-F filers, no dividend in 366 days) and should not make a reading incomplete; the bare reason WITHHELD on CDD-FND01 (644 = 7 companies × 92 days) is a history array's state tallied as a reason (`fnd.rs:2025`, core `census.rs:99`), worth 36.0 to 57.7 points of FND01's coverage by itself; guards with a named case: LLY float ratio above 1.02, the JPM/GOOGL price-to-book tag test, BABA/TSM currency and share-unit breaks; not settled: TSLA revenue reading 0 on 17 of 20 quarters, AVGO earnings yield, NVDA capital expenditure a year ago.
  11:56 MT: 93 days published, 2 in the last hour; no refusals since 09:26. The nightly published 2026-11-27 at 11:37 (base and day-local revisions); its history pass 30111 is queued. Correction: five catalog entries above carried times I had written without reading the clock (up to 80 min ahead); they now carry their commit times.
- **Standards research in (2026-11-28 12:01 MT):** `~/claude-artifacts/checks/standards-2026-11-28.md` (an agent's web research; its own VERIFIED marks mean it fetched and read the source; NOT re-checked by the coordinator). (1) Volume: CTS Pillar Output Specification v2.11b (sale condition table pp. 82–85) and UTP Data Feed Services Specification v4.1 §3.14.2: every sale condition updates consolidated volume except M, Q and 9; Form T/U, odd lots, average-price, contingent and QCT prints count in volume but not in last or high/low. No published reconciliation tolerance was found, and neither specification defines a vendor's "official daily volume". (2) Open/high/low/close: the same tables; M and Q never touch consolidated values; "9" is a listing-market corrected close; neither SIP defines a consolidated official open; NYSE Arca Rule 1.1 and Nasdaq's cross FAQ read; NYSE's own closing-price rule text not found. (3) Rebase: Federal Reserve G.17 "The 2026 Annual Revision", released 2026-11-24, "an update of the base year to 2022", announced in the preceding release; it also revised growth rates from 1972 forward, so it was NOT a pure re-reference; FRED INDPRO units read "Index 2022=100"; IMF Quarterly National Accounts Manual 2017 ¶8.92: "The reference period can be chosen freely without altering the rates of change in the series". This agrees with the capture evidence (the guard failing from 2026-11-24 22:18Z). (4) Zero denominators: SDMX CL_OBS_STATUS (M "data cannot exist") and the generic code _Z "Not applicable"; Census ACS annotations; "NM" is filer practice with no SEC definition; no source sets a near-zero threshold. (5) Filings: SEC Financial Statement Data Sets ("as filed", filed/accepted); 17 CFR 232.13 (filing-date cut-off); 17 CFR 240.13a-11(b), 13a-13(b), 13a-16 (foreign private issuers: no 8-K or 10-Q); no primary source found for carry-forward until the next filing. A finding against an assumption: 17 CFR 240.3a12-3(b) as amended 2026-03-03 exempts foreign private issuers from Sections 16(b) and 16(c) only, so their officers and directors are no longer outside Form 3/4/5 reporting (the start date rests on law-firm summaries): CDD-EVENTS01 treating insider filings as not applicable for 20-F filers needs re-reading.
- **The first build stopped by the evaluation (2026-11-28 12:09 MT).** `vyreon-core backfill stop`: twelve LEASED day blocks 30091–30102 cancelled; `core.queue_control.backfill_stopped` true, `paused` false. Verified 12:12 MT: no backfill worker pod running, the only open leases are the nightly's (day block 30110 in its reference check of 2026-11-27; ordered pass 30111 running; pass 30103 for 2026-11-25 ran). 93 phase-1 days published on 760a8760, 0 engine faults. The workers stopped within about two minutes of the cancel (D-473's lease check), ending the days in flight: core has no drain for a stop, only for a build hand-over (C-077). OPS, LOW: a drain option for `backfill stop`.
- **Contradictions with the new first priority (2026-11-28 12:18 MT):** `~/claude-artifacts/checks/contradictions-2026-11-28.md`: 14 items in the rule files (engine `AGENTS.md`, "Rules in force", product intent, core `AGENTS.md`); five direct (the proportional-gate rule, the day's-volume-off-official rule, "no wrong number" in the precedence, "a disagreement is a bug"), three overtaken by 2026-11-28's decisions, two the build does not meet (point in time for the macro series; history not rewritten). Nothing changed: the engine's rules say a contradiction is raised with the owner. The ~570 dated decisions were not read.
- **The original design, read from market-research (2026-11-28 12:19 MT):** `~/claude-artifacts/checks/market-research-design-2026-11-28.md` (an agent's reading with quotes and file:line; NOT verified by the coordinator). Its points that bear on the rebuild: the metrology design had five response levels (SUPPORTED, QUALIFIED "usable for a stated purpose with visible limitations", BOUNDED_ONLY, NOT_MEASURABLE, REVISION_PENDING), of which the frozen specification dropped the middle two; the 7-strike / 2-per-side slope gate dates from 2026-08-24, validated on seven scopes then six liquid names, and on all 64 supports 78.3% of 30-day snapshots against 94.3% for a minimal ATM bracket; a same-day SSVI fit over every strike's out-of-the-money quote met the 80% rule on 62 of 64 assets (60 at 95%) and the owner adopted its American variant on 2026-10-16; the owner's through-time rules there: "no strike is excluded from the option matrix (weighting is allowed)", "no smoothing, carry-forward, lead or lag"; the one withholding rule the research derived from data is a precision rule (relative standard error of the 30-day level at most 20%, which withholds EMB and UUP), weaker information being "a disclosure (status plus SE), not a reason to withhold or smooth"; the Cboe VIX method was tested as an IV level and rejected (split-half 0.43); the intraday activity sensor was designed NOT to be reconciled with daily volume ("This sensor is not reconciled to P07") and no 2% tolerance appears anywhere searched; the original intraday sensors read 15-minute bars from one interval source, not a tape, so the tape-based sensor is a different measurement under the same id; the macro sensor was designed as levels with the base year inside the series identity, vintages "not established", a rebase never considered; the certificate requirement was judged "an operational bottleneck, not science" on 2026-09-29; the research named its own failure mode: "generalizing bounded liquid-asset research and admission-only contracts into a broad population"; EPA 40 CFR 50, ALFRED, XBRL and the CTA/UTP specifications are not cited in that repo.
  12:20 MT: the five direct contradictions removed from the engine's standing rules (engine `worker` be5b0bb2: `AGENTS.md`, "Rules in force" intro, rules 2 and 6); the code at 760a8760 still withholds by them: decided, not built. Core `AGENTS.md` now points at the `worker` checkout for the engine's rules (the older checkout `/home/diggz/vyreon-engine` still carries the removed lines).
- **Pilot family coverage, three ways (2026-11-28 12:27 MT; `core.withheld_tally` against `vyreon.measurement`, 93 days, a reading complete when nothing in it is withheld).** VS-V03-MATCHED-NATIVE: 83.9% of asset-days; 17 of 64 assets at 100%, 30 at 95% or more, 18 under 80% (UUP 2, EMB 6, DBA 9, TIP 22, XLRE 34, VTV 53, HYG 53, VGK 54, ETHA 63, UNG 73, INDA 74, COIN, FXI, WMT 77, PLTR 78, BABA, IBIT, AVGO just under 80); days on which every asset is complete: 0 of 93. VS-V03-CURRENT: 91.1%; 41 at 100%, 9 under 80% (UUP 5, DBA 12, EMB 18, TIP 30, XLRE 44, VGK 66, VTV 66, HYG 69, INDA 77); all-assets days 0 of 93. VS-IVS01: 98.7%; 51 at 100%, 1 under 80% (UUP 77); all-assets days 39 of 93. INT-IVSC01: 98.9%; 52 at 100%, none under 80%; all-assets days 51 of 93. Engine rule changed the same hour (engine `worker`, `AGENTS.md` and Rules in force 1): implementation is no longer the guide (D-108 withdrawn, owner).
- **The volatility pilot is in (2026-11-28 12:35 MT):** `~/claude-artifacts/checks/reconciliation-pilot-vs-2026-11-28.md` (an agent's reconciliation of design against build for VS-V03, its matched form, VS-IVS01, INT-IVSC01 and the surface; 23 differences: 9 LESSON, 4 GUARD WITHOUT BASIS, 3 GAP IN THE ORIGINAL, 7 UNCLEAR). Verified by the coordinator in code and in the research text: (1) IV60, IV90 and the term ratio are withheld IV30_NOT_IDENTIFIED whenever the 30-day level is not identified (`h3-iv-surface/src/body.rs:43-45`, "D-086: 60/90-day readings and the term ratio only when the 30-day level is identified"), and their standard errors are computed and dropped (`lib.rs:837-838`, `.map(|r| r.0)`); (2) VS-V03's level needs 3 rows with 1 a side (`h3-v03/src/lib.rs:302`); (3) the October research recommended to the owner "Replace VS-V03-CURRENT's native-expiry landmark with the fixed-coordinate readings" from the surface, with MATCHED and INT-IVSC01 becoming 5-session changes of those (`market-research/reports/IV_SURFACE_MEASUREMENT_RESEARCH.md:252-258`); the same passage says "Without the gate, EMB and UUP get values that the split-half test shows are noise". NOT verified (the agent's): the production surface IS the adopted SSVI American fit (`am_full`); no decision rules on the recommendation to replace V03's landmark; the per-side conditions are not arithmetically required for any coordinate; the four guards without basis: V03's 3/1 and 7/2 minimums, withholding when the selected monthly is unsupported instead of reading another expiry, the IV60/IV90 discard, and no surface at all when no carry is identified (D-185); a 3-row reading's standard error is not defined (an interval exists from about 5 or 6 rows); the count of today's withheld V03 cases with at least 3 rows cannot be told from published bodies (a withheld role carries only state and reason) and needs a replay on stored projections; the change for the owner's 3-row minimum is medium overall (two constants, a replay gate, new roles and a body version, the reference suite's mirror, M0-IV-PROFILE shares the fit).
- **VS-V03's local fit against the surface's 30-day readings, measured on the built days (2026-11-28 12:41 MT; read-only, published bodies of VS-V03-CURRENT and VS-IVS01, 93 days; script `~/claude-artifacts/checks/phase1-run/v03-vs-surface.py`).** Asset-days with both levels 5,822, with both slopes 5,648. V03's level is the mean of the call and put `term_median_iv`; its slope the mean `theil_sen_slope` converted from per log-moneyness to per standardized moneyness (× σ√τ) to compare with `skew30`. LEVEL: V03 / iv30 median 1.017 (10th–90th percentile 0.980–1.090); correlation over all asset-days 0.995; cross-asset rank agreement per day median 0.997 (lowest day 0.969). SLOPE: correlation 0.831 (rank 0.876); converted slope / skew30 median 0.92 (0.22–1.48); cross-asset rank agreement per day median 0.86 (lowest 0.50). DAY-OVER-DAY CHANGES (consecutive sessions, same expiry; 4,907 level pairs, 4,723 slope pairs): level 0.643 (rank 0.732); slope 0.297 (rank 0.436); per asset the slope-change correlation has median 0.41 over 63 assets, highest IWM 0.86, META 0.86, SLV 0.85, TSLA 0.85, lowest EMB −0.23, DBA −0.11, XLRE −0.05, URA 0.09. Reading: the two agree on where an asset's level and skew sit and on the ranking across assets; they agree on day-to-day skew moves for liquid names and not for thin ones. This does not by itself say which of the two is the noise on thin names; the October research's split-half figures (surface skew 0.93, local estimators 0.60–0.81) say the local fit. Limits: V03 reads one monthly at 14 to 45 days, not 30; the unit conversion is approximate; one-day changes only, in blocks of about eight sessions.
- **How other vendors treat thin option chains (2026-11-28 12:42 MT):** `~/claude-artifacts/checks/thin-chain-practice-2026-11-28.md` (an agent's web research from methodology documents; its VERIFIED marks are its own; NOT re-checked by the coordinator; the IvyDB manual read is v5.0 of 2021 from a university host, FactSet's paper is 2017, Bloomberg's method is not public). Pooling: OptionMetrics enters every option of the security that day into every grid point through a vega-weighted kernel in log-maturity, delta and call/put (the agent's inference from the quoted text), publishing at standardized maturities and deltas; SSVI shares one ρ and one φ across expiries; IVolatility and the Cboe VIX method interpolate locally (two expiries, a few strikes); FactSet fits a parabola per maturity and falls back to a sector-composite skew; ORATS uses historical information when confidence is low; Cboe indices republish the last valid value. Minimums: OptionMetrics states no number ("if there exists enough option price data", −99.99 otherwise; inputs need vega ≥ 0.5; dispersion needs "at least two contracts"); FactSet is the only one with a number for a slope (30% of maturities with more than five options); neither SVI paper states a minimum number of quotes (an SSVI slice has 3 parameters). Quality beside the value: OptionMetrics (Dispersion per grid point), Cboe DataShop Volatility Surfaces (`conf_*`), ORATS (`confidence`, `error`, market width); not IVolatility, FactSet or the Cboe indices. No source read publishes a count of contracts used or an interpolated/extrapolated flag.
  12:43 MT: after the stop: the cluster is down to 1 node (core and the database); no open lease; the nightly for 2026-11-27 is complete (day block 30110 DONE 12:29, history pass 30111 DONE 12:12, its reference check 49 min, 277 CPU-min) and the pass for 2026-11-25 ran (30103 DONE 12:11); queue not paused, backfill flag set.
- **Where a built day's time goes (2026-11-28 12:55 MT; stored run reports of the 93 days, `vyreon.day_revision.report`; a block's first day apart).** Later days (81): download median 41 min (quotes 28.3, carry+macro+company+act01 9.2, options 1.1), compute median 77 min: intent B (T) 45 (90th percentile 63), FIELD 16, intent A (history nodes) 8, intent B plan 6, export index 3. A block's first day (12): download 84 min (options 38.7, quotes 31.0, carry etc. 13.6), compute 96 min (intent A 25, the rest alike). So the history nodes are about a tenth of a later day's compute and a quarter of a first day's; a block saves each later day about 38 min of option download and 17 min of history compute. HYPOTHESIS, not read in code: the 38-minute option download of a first day is the history window the history nodes read; if those pieces moved to the ordered pass (reading published values), a day would need neither and days could run in any order. To establish: what intent A's history endpoints read, and whether anything same-day depends on them.
- **The reference re-run job, as it is (2026-11-28 12:55 MT; `vyreon-cli/src/rerun.rs` header, read).** A REFCHECK job's worker reads core's dump of the day's revisions, takes the restatable captures core keeps, downloads the other inputs again through core's budget, COMPUTES THE DAY AGAIN without publishing, and judges the stored body. So a reference check on its own node exists today and costs a whole day's work again (by the medians above about 84 min of download and 96 of compute, then the suite, median 68 min): about four node-hours per checked day. On a sample that is affordable (a tenth of 597 days: about 240 node-hours, about $41 at $0.17/h) and takes the check out of the day block entirely (no wait, no shared memory).
- **The tape-read intraday reconciliation is in (2026-11-28 12:55 MT):** `~/claude-artifacts/checks/reconciliation-tape-intraday-2026-11-28.md` (an agent's; not verified by the coordinator except the coverage scenario below). Its points: the 2% check compares WHOLE-DAY tape volume (00:00–24:00 ET, Form T included) with Intrinio's daily volume while PCR-UACT-I01 publishes regular-hours bins only (`session.rs:769`, `uact.rs:131-133`): it does not test what the sensor publishes; the reader matches the CTS and UTP sale-condition tables row by row (`conditions.rs:235-257`), the one departure being that the files carry no cancels or corrections; the 2% must be changed in `official::apply`, not in `consolidated.rs`, which is inside the reader's code identity (editing it re-identifies every stored tape cache); the official-bar gate withholds all 26 bins for a field that reaches one reading (the open only the first increment, the close only the last, high/low only the range); the tape replaced Cboe One bars that carried a median 8.2% of consolidated bin volume (a lesson); verdicts: 2% GUARD WITHOUT BASIS (the tolerance was chosen by pass rate: 0.1% then 2%), TAPE_DIFFERS GUARD WITHOUT BASIS, the close-missing branch of TAPE_INCOMPLETE a LESSON with too wide a scope, the range branch UNCLEAR; the dropout (0.35) and lost-message (0.1%) lines guards to record; one absent bin withholds every session summary (a gap: a 75% completeness rule exists); D111-TEMP01 and INT-TEMP-EVC01 showing 100% in the tally is probably a counting artefact (cells inside arrays are not tallied: HYPOTHESIS).
  Coverage scenario run by the coordinator (`core.withheld_tally`, 93 days, complete readings, per sensor; 'under 80' counts assets): PCR-UACT-I01 now 43.0% (64 assets under 80) → 94.5% without the 2% reason (0 under 80); PCR-UPATH-I01 66.2% (60 under 80) → 94.2% without the two official-bar reasons (0 under 80; the 2% alone changes nothing for it); PCR-UQTR-I01 56.7% (64 under 80), unchanged by either: its gap is the era with no quotes in the files. From 2025-11-26 alone: UACT 92.8% now, 97.6% without the 2%; UPATH 94.1%, 97.1% without the bar reasons; UQTR 99.3%. CORRECTION to the entry of 11:39: the 2% check fires on most days in every era, but on far fewer assets a day from 2025-11-26 (the 37-assets-a-day figure was the all-era average).
- **The option-activity reconciliation is in (2026-11-28 12:57 MT):** `~/claude-artifacts/checks/reconciliation-option-activity-2026-11-28.md` (an agent's; not verified by the coordinator except the two queries below). Its points: "no certificate" is a relic name: the engine issues the certificate itself from T−5's chain, and the one reason covers three causes (the feed short: pooled option interval volume under 0.95 of both EOD and snapshot volume, `option_feed.rs:31,54-56`; an untranslatable OCC adjustment in [T−5, T]; fewer than two eligible expiries); the same interval-feed test withholds SAI-EXQ01 and M0-PRINT-SIZE, which read another endpoint (GUARD WITHOUT BASIS); SAI-G01's 20 cells comes from the frozen specification, evidenced on six liquid names where the smallest case had 1,054 rows, never binding, arithmetic minimum 1; for open interest and volume the ORIGINAL design was "Totals are lower bounds" with the missing count stated, and the day-wide clearing above 1% unknown mass came from an audit fix (D-079) with no evidence for the 1% or the 0.5%; a right with no trades is mislabelled MISSING_REQUIRED_INPUT; the 0/0 shares are arithmetic (D-129 is an engine precedent for NOT_APPLICABLE); trade counts are null before 2024-11-26 (D-237), and no volume-based reading is made for that era (a gap); SAI-EXQ01 and M0-PRINT-SIZE have no designed alternative source: they start on the first captured session.
  Run by the coordinator (`core.withheld_tally`, 93 days): the 12 certificate days are 8 universe-wide (2025-02-18, 2025-07-16/17/18/21, 2026-02-12, 2026-05-01, 2026-05-06: 63 or 64 assets) and 4 with few assets (2024-07-15 and -22: 1; 2025-12-05 and -12: 5). Coverage by complete readings, now → with 0/0 and no-prior-history as not applicable → also without the certificate, the 1% open-interest and volume gates and the minimum counts: SAI-ACT01 66.8% (64 assets under 80) → 67.7% → 76.5% (62 still under 80, nearly all at 77 to 78%); SAI-ACT01-INTRADAY 68.8% → 69.9% → 78.7% (60 under 80); VS-O04 95.1% (4 under 80) → 99.5% (0); VS-O02 95.2% → 99.4%; VS-OIJ01 95.4% → 99.3%; SAI-G01 97.6% (1) → 99.5%; VS-O03 and VS-O06 97.6% → 99.2% and 99.5%. The remaining 22% on SAI-ACT01 is uniform across assets: the days before 2024-11-26, when the provider delivers no trade counts (about 20 of the 93 built days). So on this source SAI-ACT01 either starts on 2024-11-26 or needs a volume-based reading for the earlier era.
- **The company and macro reconciliation is in (2026-11-28 12:58 MT):** `~/claude-artifacts/checks/reconciliation-company-macro-2026-11-28.md` (an agent's; its counts are taken from the earlier classification; NOT verified by the coordinator). Its points: the provider's INDPRO unit label reads "Index 2012=100" before and after the rebase (which is what D-044's override was written for), so the base year cannot be parsed from the unit with this provider: it proposes reading the reference year from the observations (the calendar year whose twelve values average 100), no year in the code, the provider's label published as delivered with the disagreement recorded; the 2017 mean check runs on rows that are not de-duplicated (`source_capture.rs:454,538`); the original macro design had no release lag and named CPIAUCSL; levels only, no rate of change (a gap); the as-captured values of a past T are today's vintage (labelled, not point in time: a gap); the ORIGINAL design said of the float ratio "a ratio above one is retained, not clipped" (`06_science_company.md:309`), against the LLY guard at 1.02 (an audit fix, one company, one date); the bank template is chosen by the literal ticker "JPM" (`h5-company/src/lib.rs:32-38`), original and against the one-rule-for-every-asset rule; price to book is withheld on a "preferred"-named tag by a substring test (JPM, GOOGL); the BABA/TSM currency case is a genuinely different quantity (a lesson); CDD-EVENTS01 is one reading for five unrelated event types (a gap for the coverage count) and its expected earnings are the forecast at capture, not T's data on a backfilled day; PATH-L03-L07's zero prior change is the original's arithmetic, not a guard. Its expectation under a complete-reading count that leaves out not-applicable pieces (inferred, to be measured): MACRO01 about 95%, FND02 about 99%, CAPVAL01 about 90% (JPM 0% and AVGO about 55% until fixed), FND01 15 of 17 companies at 80% or more (BABA and TSM at 0% while return on assets is withheld), EVENTS01 near 100% on the four factual slots. Owner calls it raises: where the break marker is computed; whether an as-captured level for a past T publishes with its label; BABA/TSM dollar-basis quantities; expected earnings on backfilled days.
- **The history-window download, traced in code (2026-11-28 13:03 MT; a read-only agent's reading of `vyreon-engine-worker/crates`, with file:line; not re-read by the coordinator).** For day T the `options` category fetches the option chains of 223 prior sessions plus T (`day_inputs.rs:125,133`: option_history 200 + ADJUSTMENT_LOOKBACK 21 + 2), from bulk day files, and daily bars of 379 prior sessions. A block starts with an empty home, so its first day downloads about 224 day files; later days lack only T's chain (the on-disk `h5-acq` archive is carried). The 200-session supply exists for intent A's history endpoints of VS-L01, VS-O02, VS-O04 and VS-OIJ01 (`views.rs:114`), which actually read only ord(T)−131..T (`h3-calendar/src/lib.rs:265-267`: "the owners ignore the older ones (the download reach is unchanged)"). `quotes` is also a window: closing snapshots for the same 224 sessions on day 1, then every day a rewrite of markers and a requote over a 201-session window × 64 symbols (`fill.rs:2601-2649`, "local work for many minutes"): the likely source of the flat 28 to 31 min a day (inferred). So the hypothesis holds in part: if the 126-session pieces left the day block, the 200/223-session chain window and the matching quote-file, marker and requote windows could go (inferred; the window constants are pinned together). What a day would still need: T; T−1..T−5 (VS-O03); T−5 (INT-IVSC01, the matched V03, M0 changes, ACT01's cohort, the T−5 surface, carry and macro); T−10 (VS-O04 path efficiency, VS-L01's prior change); about 23 sessions of quote files behind the earliest marker (to about T−28, inferred); the daily-bar windows and the 252-session tape caches. What ties a day to its block today beyond speed: `block-history`'s endpoint-cutoffs ledger (a reused endpoint keeps the cutoff it was first computed under, so a day's history bodies depend on its place in the block: semantic) and the retained T−5 results. The ordered pass already computes 12 history-derived sensors from PUBLISHED bodies (`derive/ordered.rs`), percentiles over 126 and 252 sessions among them; it does not compute the base sensors' own CAP126 pieces, which sit inside VS-L01/O02/O04/OIJ01's base bodies: moving them means new derived records or a change to those bodies' contract. Not determined: the per-step split of the daily quotes time.
- **The 223-session download window, verified (2026-11-28 13:19 MT; a read-only agent's trace of code and git history with file:line and commits; not re-read by the coordinator).** Provenance: 200 is D-077 (audit 2, 2026-10-12, db3c6690): "So that a withheld change cannot fail a day, the views supply up to 200 contiguous prior sessions and the L01/O04 scans … stop at their 126th eligible change" (it had been 131); the quote window followed the same day (349d8017); 223 is core E4/C-032/C-033 (2026-11-11, 233d7670): 200 + ADJUSTMENT_LOOKBACK 21 + 2; D-404 (2026-11-20, f45a96e5) retired the scan that 200 existed for and kept the reach, citing D-077 with no new reason. BUT the window is not unread: the kernels' arithmetic reads only T−131..T, while the walk (`views.rs:896`, `plan.rs:1089-1180`), the endpoint exports, the published inventory digests and the derive layer work over all 200 sessions. A capture gap or an endpoint fault anywhere in T−132..T−200 fails or faults the four history sensors (`split.rs:188`, `h4_history_endpoint.rs:1253`: the mechanism behind D-256's "ENGINE_FAULT on every session whose 200-session history holds 2024-12-30"); terminals and translations found in that range are published; a merge found only there withholds VS-O02's earlier HHI members (`views.rs:960`); D-365 treats the window's oldest session as no evidence of a listing; the derive layer assumes a walk covers 200 sessions (D-413). So trimming to 131 (154 captured) is NOT a pure operations change: it changes published inventory digests, some terminals and translations, removes some withholdings and faults that come from sessions the arithmetic never uses, and in one edge case changes VS-O02 values. To reduce it: two constants, about ten pinned tests and fixtures, the reference suite's `WALK_SESSIONS = 200`, and amendments to D-077, D-404, D-413, D-170 and core's C-032. Not measured: how often the edge cases occur. NOT DONE; a design item for the rebuild, with the observation that sessions the arithmetic ignores can today withhold or fault a sensor.
- **Decision audit, chunk 3 in (2026-11-28 13:26 MT; D-179 to D-360):** `~/claude-artifacts/checks/decision-audit/chunk-3.md` (an agent's; 70 rules from 29 assigned decisions and 23 more found by skimming; about 90 decisions in the range were only skimmed by heading and need a second reader, D-192, D-250, D-265, D-274, D-275, D-284, D-303, D-330, D-331, D-356, D-358 first). Tally: origin AUDIT FIX 44, OWNER 19, AGENT/ENGINEERING 7; against EXPECTATION 15, ABSENT 14, WRONG DAY/INSTRUMENT 13, ARITHMETIC 11, NOTHING STATED 8, STANDARD 7, INDEPENDENT REFERENCE 2; verdict KEEP 44, UNCLEAR 15, ALREADY REMOVED 5, CONVERT 3, REWORK 3; 60 of 70 state an evidence base under 10 dates or 10 assets, or none; 15 numbers have no derivation; only D-185 states a whole-population basis with the owner's word. Its five most damaging: D-359 (a closing snapshot quoting under half the chain makes the asset-session an absence, blanking every option reader; the one-half has no derivation; "not verified on real data"; verified live by the coordinator at `h2-option-source/src/quote_overlay.rs:39-45`); D-252/D-254 (one unreadable snapshot row refuses the whole security's quote file); D-255/D-291 (an all-zero open-interest chain within 21 sessions is called an outage: one asset-session, EMB 2024-12-30, which D-290 explains differently); D-184 (if no asset's joint fit qualifies, all 64 surfaces are engine faults: "never seen on a captured day"); D-203 (a bar with an unusable factor makes every earlier bar unusable, "over-withheld by choice", "a case no real bar has shown"). Ten contradictions, among them: D-259 reversed by D-260/D-261 without a status line; D-268, D-324, D-340, D-353 still describing the 2% gate; D-271's body says a minimum of 20 priors while the code requires 189 (`h3-temporal/src/evc01.rs:89-94`); D-184 and D-185 class two of the engine's own unidentified fits oppositely; D-252 and D-253 treat a bad row oppositely; D-203 and D-236 were against the old rule 6 when written.
- **Decision audit, chunk 2 in (2026-11-28 13:28 MT; D-086 to D-178):** `~/claude-artifacts/checks/decision-audit/chunk-2.md` (an agent's; 104 rules from 45 decisions; about 35 more in the range skimmed by heading only, D-091, D-142, D-149 (dividend-projection thresholds feeding every surface), D-167, D-120, D-177 named as unaudited guards; D-097, D-098 and D-178 are cited but have no entry). Tally: origin OWNER 66, AUDIT FIX 25, AGENT/ENGINEERING 13; against EXPECTATION 42, ABSENT 24, ARITHMETIC 18, WRONG DAY/INSTRUMENT 7, STANDARD 6, INDEPENDENT REFERENCE 4, NOTHING STATED 3; verdict KEEP 52, UNCLEAR 23, ALREADY REMOVED 12, REWORK 12, CONVERT 5; 83 of 104 state under 10 dates or 10 assets, or none; 34 numbers have no derivation; 68 live with a file:line. Its five most damaging: D-122 (a straddle wider than 0.25 is replaced by a model value or a blank on DLM-EXPECTED-MOVE and DLM-EVENT-WINDOW; the 0.25 is D-111's, set on one asset-date whose diagnosis D-122 later corrected; 288 wide front legs withheld, 23 asset-legs under 80%); D-157's 0.35 dropout bound (set between the two known events: the test is named `dropouts_occur_only_on_the_two_known_sessions`); D-175/D-125 (the overlay's 0.5% agreement and 1% unknown-mass thresholds: "Not verified on real data"); D-170 (one session without positive evidence restarts an asset's contract-count comparisons for up to 252 sessions); D-153 with D-116 (four thresholds on the dividend mark altering the surface input: "The 7 days was chosen after seeing the failures, on about eleven cases"). Fourteen contradictions, among them: D-108 (implementation is the guide) has no status line though withdrawn, nor do D-107, D-110, D-118, D-123 that rest on it; D-162 says 42 sessions while the code uses 48 (verified by the coordinator: `h5-derived/src/unusual.rs:273-276`, "48; was 42"); D-089's own measurement of 2026-11-07 found withholding VWAP by the day check "would be wrong more often than right" and D-411 then withheld by it; D-153 and D-157 set bounds after seeing the cases, against Rules in force 9 ("Declare the test before measuring"); D-095 changed what D-086's "identified" means without a status line. It also places the 2% check's code at `crates/h3-interval-source/src/consolidated.rs:97,447-451,499`.
- **Engine D-569 built (2026-11-28 13:30 MT; branch `eng-s4`, head 09a98494, pushed, NOT merged; an agent's work, its report not verified beyond the checks named here): the day-volume check withholds nothing and its observation is recorded.** `official::apply` clears SOURCE_VOLUME_RECONCILIATION_FAILED and OFFICIAL_VOLUME_UNAVAILABLE from each bin's volume gate (tape faults kept); PCR-UACT-I01 gains `day_volume.tape_counted`, `day_volume.official`, `day_volume.tape_to_official_ratio` (17 roles), DLM-VWAP the same three; read rule READ@12 and five method versions bumped; the reference suite's mirror keyed by publishing build (it pins commit c966fcb7: a squash or rebase breaks a test). The tape reader's identity is untouched (coordinator: `git diff origin/worker eng-s4` over `consolidated.rs`, `h3-interval-source`, `session.rs`, `conditions.rs`, `capture.rs`, `build.rs` is empty; the agent recomputed the digest on both trees: equal). Tests the agent ran: h3-temporal, h3-replay, h5-derived, vyreon-cli, h3-asset pass; workspace compiles; pytest 292 passed, 107 skipped; 7 ignored real-data tests and the full suite not run. State: built, not verified on a real day. On the frozen real caches the recorded ratio reads 0.513 (NVDA 2024-06-13), 0.518 (SPY 2025-04-11), 0.938 (SPY 2026-11-12): in the early era the tape holds about HALF the day's volume (P-23), and those bins now publish as supported with that ratio beside them. OPEN for the owner: whether a tape that is shown to hold half the day's trades is "the day's data" (the short-tape boundary, open since 2026-11-27); OFFICIAL_VOLUME_UNAVAILABLE also cleared (not named in the ruling); gate 2 still reads the 2% to choose between its two reasons.
- **Decision audit, chunk 1 in (2026-11-28 13:30 MT; D-001 to D-085):** `~/claude-artifacts/checks/decision-audit/chunk-1.md` (an agent's; 120 rules, D-079 alone 28). Origin AUDIT FIX 59, AGENT/ENGINEERING 30, OWNER 25, ORIGINAL SPEC 3, UNSTATED 3; against EXPECTATION 37, NOTHING STATED 28, IDENTITY 24, ARITHMETIC 14, ABSENT 11, INDEPENDENT REFERENCE 5, STANDARD 0; verdict KEEP 46, ALREADY REMOVED 41, UNCLEAR 20, CONVERT 11, REWORK 2; 56 with a thin evidence base, 53 numbers with no derivation; no withholding threshold in this chunk cites a published standard. Most damaging: the 0.95 option-feed check (all 64 assets' activity sensors on a short day); the 1% unknown open interest (D-080 records the knife edge: "0.9997% admitted against 1.009% coherent"); a snapshot under half the population; the 1.02 float ratio (two companies on one date); EVC01 needing 20 priors of the same session type (early closes withheld "until about 2033"). Fifteen contradictions: five decisions state a history minimum (126; 17 of 21; half the window; 126; 42) while the code follows D-404's 75% with no status line on any; two owner rulings three days apart disagree on a precision gate (D-080, D-084); D-085 describes hand-kept fault tables as in force that D-027's amendment deleted.
- **Optimization audits started (2026-11-28 13:30 MT; owner: "assemble the data into a dossier and get both reviewers going").** Two scopes with the run's measurements embedded (`~/claude-artifacts/audits/2026-11-28-optimization-scopes/`: the day block's download and compute; the reference suite), each to Codex (`tools/audit/run`) and Gemini (`tools/audit/run-agy`), read-only on a clean checkout of the engine's `worker` line; reports to `~/claude-artifacts/audits/2026-11-28-optimization/{codex,gemini}/`; data in `data/`. Every proposal must state OUTPUT-IDENTICAL or CHANGES OUTPUT; only the first kind is acted on, after the correctness fixes, proven on a canary. New from the data: the M0 family is nearly all of intent B (M0-ANALYTICS 126 task-minutes at the median, M0-IV-CHANGE 54, M0-GAMMA 50, M0-IV-PROFILE 43) with a far smaller second value (2.7 to 6.4): what those tasks wait on is the first question.
- **Decision audit, chunk 4 in (2026-11-28 13:32 MT; D-361 to D-410):** `~/claude-artifacts/checks/decision-audit/chunk-4.md` (an agent's; 40 rules, 12 of them no guard). Origin OWNER 17, AGENT/ENGINEERING 17, AUDIT FIX 6; against STANDARD 9, ABSENT 6, WRONG DAY/INSTRUMENT 5, EXPECTATION 3, INDEPENDENT REFERENCE 2, ARITHMETIC 1; verdict KEEP 30, UNCLEAR 7, CONVERT 1, ALREADY REMOVED 2; 13 thinly evidenced; 5 numbers with no derivation. Most damaging by its reading: D-404d (INT-TEMP-EVC01's q90 needs 189 of 252 priors, was 20: applied on a remark, after the same entry called 20 "a sample-size floor of a q90, not a completeness share"; stated effect 1,664 flags withheld on 2025-12-10 and midpoint-width flags withheld until about 2026-06-09); D-404b/c (the 75% floor on every history window, citing 40 CFR Part 50, an air-quality standard: INSUFFICIENT_ELIGIBLE on 15 sensors over 92 of 93 days, shared with other rules; an owner ruling, so the owner's to revisit); D-398b (a positive open interest on a contract the previous chain did not list becomes unknown and feeds the 1% gate; no owner named; amended four times since); D-404e (the 200-session reach kept on D-077's retired reason); D-382 (the latest earnings release withheld when a 10-Q or 10-K has no release evidence: five omitted 8-Ks at four companies). Contradictions (11): D-404's implementation text is filed under a second heading `## D-405` (two headings carry that id), and D-404's status line still says the engine runs MIN 63 of 126 while the code runs 95 (`h1-numerics/src/lib.rs:105`); D-101, D-275, D-117, D-029 lack status lines for their successors; D-398 contradicted D-365, written a day earlier, and D-406 found it withholding QQQ's whole open interest on 2026-09-30.
- **Decision audit, chunk 5 in (2026-11-28 13:38 MT; D-407 to D-458, the week before the run):** `~/claude-artifacts/checks/decision-audit/chunk-5.md` (an agent's; 69 rules). Origin AUDIT FIX 50, AGENT/ENGINEERING 12, OWNER 7; against WRONG DAY/INSTRUMENT 18, ABSENT 15, EXPECTATION 15, STANDARD 6, ARITHMETIC 5, INDEPENDENT REFERENCE 3, NOTHING STATED 7; verdict KEEP 36, CONVERT 15, ALREADY REMOVED 9, UNCLEAR 7, REWORK 2; 34 rules on under 10 dates or assets and 22 more on nothing from real data (a what-if or an edited fixture): 56 of 69. Most damaging: D-453a (one established series absent from both sources clears the whole book's open interest "whatever its size"; its one cited case reads as a what-if; a day later D-461 records it withholding every session of the lookback on 38 phantom rows of 34 assets); D-411 gate 2 (any one of open, high, low, close off the official bar by half a price step withholds every bin's price family: 1,597 + 61 readings; the bars were read for nine assets when it was decided); D-454/D-455/D-456 (one series or row clears the whole session's option volume: the decisions' own measurements are "0 of 497,880 real EOD rows" and "0 of 107 real asset-days"); D-451a, the "convergence rule": "Where the evidence is ambiguous, withhold; do not infer" (the opposite burden of proof to the product intent of 2026-11-28; verified by the coordinator at `DECISIONS.md:18855-18856`, D-451: "evidence is ambiguous, withhold; do not infer; prefer removing branches to adding them"); D-448/D-450 (a guard added in place of a non-robust reprice, on one asset-date with edited asks). Sixteen contradictions: D-089's 2026-11-07 measurement against D-411 verified at `DECISIONS.md:3486-3491`; rules adopted and retired the same day (D-442) or reversed within an audit round (D-412's open, D-452's gap rule); two live tolerances for one quantity (1% unknown allowed, an undelivered series allowed zero); D-451, D-453, D-454 against the old rule 6 when written. Also: the 0.1% lost-message constant is `SKIPPED_WANTED_MAX_SHARE = 0.001` at `h3-interval-source/src/consolidated.rs:103`.
- **Decision audit, chunk 6 in (2026-11-28 13:39 MT; D-459 to D-568, 2026-11-23 to 11-27), and the six chunks' totals.** `~/claude-artifacts/checks/decision-audit/chunk-6.md` (an agent's; the whole range read in full; 56 rules). Origin AUDIT FIX 44, AGENT/ENGINEERING 7, OWNER 5; verdict KEEP 38, UNCLEAR 9, CONVERT 4, REWORK 4, ALREADY REMOVED 1; of 55 rules that add or keep something, 54 state under 10 dates or assets or nothing, 31 name no occurrence on unmodified real data, and 29 of the 44 audit-fix rules had never been seen to fire before being added. Most damaging: D-460 item 1 (the price path and EVC01 inherit the 2% volume check: two asset-days with prints removed by hand); D-560 (an expiry whose forward lies outside its quotes' bounds is withheld: what the bounds refute is the engine's own projected forward, not the quotes; the entry names the replacement, a forward from put-call parity, and calls its own firing census incomplete); D-517 (a withholding over an engine defect of unknown cause: "Cause, open"); D-490 (carry needs 3 comparable pairs: UUP on two dates); the feed check's pool and its 0.95 (five audit rounds rewrote which contracts enter the totals; effect "not measured"). Eight contradictions: D-475 says "No rule is changed" for a case D-517 adds a withholding for the next day; D-460 item 1 against its own round 3; D-564 uses 30 minutes where the owner approved 15 (the coordinator's own change of 2026-11-26, told to the owner then).
  **TOTALS over the six chunks (agents' counts, summed by the coordinator; not verified row by row): 459 rules that withhold, exclude or limit a published value, in a log of 468 decisions.** Origin: AUDIT FIX 228, OWNER 139, AGENT/ENGINEERING 86, ORIGINAL SPEC 3, UNSTATED 3. Evidence: 322 state a base under 10 dates or 10 assets, or none. Verdict: KEEP 246, UNCLEAR 81, ALREADY REMOVED OR SUPERSEDED 70, CONVERT TO A RECORDED OBSERVATION 39, REWORK THE DEFINITION 23. Contradictions listed: 74. Not covered: about 130 decisions skimmed by heading only in chunks 2, 3 and 5 (named in those files); core's 95 decisions.
- **Optimization audits: two of four reports in (2026-11-28 13:42 MT; `~/claude-artifacts/audits/2026-11-28-optimization/`; reviewers' claims, NOT triaged).** Gemini on the day block: the run report's second per-task value is the longest single attempt, not CPU (`task_times.rs:106-121`): corrects the coordinator's brief; the five M0 sensors are about 92% of intent B's task-minutes; M0-ANALYTICS, M0-IV-PROFILE and M0-GAMMA run 128 instances a day (64 for T, 64 for T−5) because `T5_REUSABLE` holds only Q01–Q04, P01, V03; M0-IV-CHANGE and M0-GAMMA-CHANGE re-read and recompute the other M0 stores; 8 worker processes each given 8 M0 threads (64 compute threads on 8 vCPUs); an fsync on every 256-row chunk; the daily quotes fill makes three full passes over 201 sessions × 64 symbols (12,864 asset-sessions, about 99.5% unchanged from the previous session) and the day's plan a fourth, with a 128-entry chain cache shared by 8 threads that thrashes. Codex on the reference suite: the chain reader is called with its cache disabled outside the history pool (a marked contract can cause up to 20 older chains and snapshots to be read per contract; VS-O02 up to 200 pre-split chains per split security); each of the 8 intraday processes can scan the whole universe for the same three feed ratios; the report stage re-opens every symbol's chain; the retry after a memory stop deletes its caches and starts from the beginning; it notes that cumulative `rchar` does not identify the file or stage, that the slow-era trigger remains unproved (VS-O02's pre-split scan its first suspect), and that the brief's table 1 sums to 73 checks where its text says 65 (the table included checks finished after the count in the text). Both mark their proposals output-identical with a proof method; none acted on. Still running: Codex on the day block, Gemini on the reference suite.
- **CORRECTION to the audit totals (2026-11-28 13:55 MT).** The figure of 459 rules given to the owner and written above summed the chunks' table rows, which include entries with no guard and rules already superseded. The consolidation (`decision-audit/consolidated.md`) merges them to 140 distinct live guards and 61 contradictions. It also lists reader errors between chunks: the 0.1% lost-message constant reported "not found" by two readers is at `h3-interval-source/src/consolidated.rs:103`; chunk 1 described EVC01's superseded 20-prior minimum and a superseded crossed-book rule as live. The consolidation's own limits: it read three of the four reconciliations only in part (rows marked `[recon-partial]`), did not open the code, and its resolutions are its application of the owner's rule.
- **The outstanding questions checked against the 93 built days (2026-11-28 13:59 MT; `core.withheld_tally`, asset-days by reason and asset; owner: "I would check outstanding questions against our 93 data points and see what we learn").** The reasons behind the consolidation's open questions do not fire at random; they collapse into five situations. (1) OPTION CONTRACTS AFTER A STOCK SPLIT: PROVIDER_OI_INCOMPLETE (145 asset-days over 22 days; XLE 16, XLK 13, XLB, XLU, XLY 11 each), PROVIDER_VOLUME_INCOMPLETE (66; the same five sector funds, 10 each), WITHHELD_BY_CHALLENGE (36; AVGO, XLB, XLE, XLK, XLU, XLY, 6 each) and the few-asset "no certificate" days (AVGO on 2024-07-15 and -22; XLB, XLE, XLK, XLU, XLY on 2025-12-05 and -12) all sit on the same events: AVGO's split of July 2024 and the five sector funds' 2-for-1 of 2025-12-05. Several guards, one cause: how adjusted option contracts are carried across a split. (2) THE THREE THINNEST CHAINS: NO_30_DAY_BRACKET and IV30_NOT_IDENTIFIED (18 asset-days: EMB 9, UUP 8, DBA 1), NO_60 and NO_90 (EMB 4 and 4, UUP 1), CARRY_NOT_IDENTIFIED (UUP 15 of its 44, with FIELD 13), CHANGED_SELECTED_SLICE (EMB 10 of 33). (3) NEWLY LISTED OPTIONS: NO_ELIGIBLE_REFERENCE (37: IBIT 17, ETHA 14): history that does not exist yet. (4) DAY-WIDE TAPE EVENTS: TAPE_LATE_START (4 days, all 64 assets), TAPE_GAP (1 day, 58 assets), TAPE_CORRUPT_SEGMENT (3 days, about 20 assets). (5) THREE COMPANIES: REPRESENTATION_INCOMPATIBLE on BABA and TSM on all 93 days (the foreign-filer basis, decided today) and GOOGL on 31 (a tag change). Of the consolidation's 23 questions, about 14 have NO occurrence in the 93 days (the unbid premium, negative book equity, the locked book, the listing restatement, the 7/14/180-day readings and others): nothing to decide from data yet. What this says about method: rule on a situation the data shows, once, not on each guard that reacts to it.
- **What Intrinio says its daily prices are (2026-11-28 14:07 MT; its FAQ catalog through the MCP connector, feed "U.S. Historical Stock Prices"; four documentation searches, no data request).** Quoted: "data is available around 4:45pm - 5:00pm EST. Adjusted U.S. Stock prices are available around 7pm EST. Keep in mind these are estimated times and can go longer if exchanges take longer to send the pricing data out"; "No later than 7 pm EST. This can vary depending on the time the exchanges release their final figures … A good practice is to poll prices once at 5:30 and again at 7 pm"; and "Is Dark Pool data included in the U.S. Historical Prices product? No, Dark Pool data is currently only available in the 15 Minute Delayed SIP, Real-Time Stock Prices (Nasdaq Basic), and Tick History products." So: the daily figures are stated to come from the exchanges' end-of-day figures and to be revised between about 17:00 and 19:00 ET (which agrees with D-089's preliminary volumes 3.3% and 4.6% low on the night); nothing found says the daily volume is a snapshot total, or whether it is consolidated, or whether it covers extended hours. The dark-pool sentence does not fit the measurements if it meant off-exchange volume is left out of the daily figure: on complete tick files the tape counts about 0.94 to 1.0 of the daily volume, not well above it. NOT established: what "dark pool data" means in that sentence, and the composition of the daily volume. Wording to use: the provider's daily figure (from the exchanges, by its own FAQ), not "the authority".
