# Milestones

Current state only. Pruned 2026-11-28: the two 2026-11-26 handoff sections removed (superseded by the stop and
the plan below; they are in tag `milestones-2026-11-28`). A deeper prune of the first-build section is OWED:
it still holds run detail of a build that is being replaced. The record before that is tag
`milestones-2026-11-26` (tag 31aca20 on commit edeaf00);
the one before it is `milestones-2026-11-21` (f0d2b98); git history holds the rest. Read top to bottom: Terms,
Resume here (the plan of record), the first build and the decisions behind the plan, the steps, what waits on the owner, the standing rulings, then reference lists.
Decisions: core `docs/DECISIONS.md` (C-numbers), engine `docs/DECISIONS.md` (D-numbers); plan
`docs/ARCHITECTURE.md`; provider faults `docs/PROVIDER_FAULTS.md` (P-numbers); runbook `deploy/k8s/README.md`.
Paths under `~/claude-artifacts/` are on the laptop (`checks/`, `audits/`, `cluster-scratch/`).
Times are MT = the owner's clock, UTC−6 year-round (owner, 2026-11-24), unless marked UTC. Write a time only
after `date`. Record each item as it lands, with its commit; prune again by tagging first.

## Terms (agreed with the owner 2026-11-21; define a word here before using it in a plan)
- **Phase 1:** the database build back far enough for the MVP reports: 2024-07-09..2026-11-20 (C-060).
- **One pass (owner, 2026-11-22):** the BASE layer computed successfully the first time (downloads,
  tapes, hours a day: expensive to redo). The DERIVED layer is expected to be recomputed: it can only be
  judged on the built store, and a re-run of the ordered passes is cheap (no provider calls).
- **Final:** a value that building further back would not change. At the live date every value of
  the current week is final (C-060's chain: 596 sessions behind it).
- **Warm-up:** the sessions at the start of a build whose derived values are not final (TA-Lib's
  lookback and unstable period); stored, never reported as current.
- **Live:** the date we declare the database up; from it every new session is computed by the daily
  runs (C-051) and reports publish each Sunday.
- **Block:** a DAY_BLOCK job, consecutive sessions one worker computes (15 in phase 1).
- **Ordered pass:** the history-derived pass of one session (unusualness, windows over the store); runs
  once per session, in date order, after the blocks (C-046).
- **Test block:** the first block run alone (2024-07-09..07-22) before the rest; what "tranche" meant
  in the 2026-11-18 gate. "Tranche" is retired.
- **Checks beside the product (restated 2026-11-28 night; cold review #21):** (a) the reference check, as its
  own queued job on a sample after the base build plus a thin check during it (plan 5.4, 2.20); (b) the Cboe
  bands; (c) EDGAR; (d) after the history pass, the history reference check and the flag-agreement test. Each
  REPORTS and never stops the build (priority 1). What stops the build is in "Running the build" (systematic
  breakage, runaway cost) and the coverage gates (plan 6.4, 8.4).
- **Failed day:** a day out of attempts; a missing date in every window, stated with its cause
  (C-061). **Omitted:** a failed day we drop on purpose, with its reason (provider faults only).
- **Coverage (restated by the owner, 2026-11-28):** a sensor's share of COMPLETE readings (nothing in the
  reading withheld), per sensor FOR EVERY ASSET it applies to, from the date its data begins: 80% is the floor
  (one day a week), 95% the gate for the full build (raised from 90% 2026-11-29). Not an average over assets. **Window floor (75%, D-404):**
  what the code still runs at 760a8760; DECIDED TO CHANGE, NOT BUILT (owner, 2026-11-28): a history statistic
  publishes from its arithmetic minimum with its count, and "below 75% complete" becomes a label on it. **Day hold (10%):** per day, a rule (`exports.rs`).

## Resume here: THE PLAN OF RECORD, phase 1 rebuild (owner, 2026-11-28 evening: "make it the plan of record. yes go ahead")

**IN FLIGHT (2026-11-28 night):** line 4.12.4's assertion v2 is written after its second reader returned v1
(`~/claude-artifacts/evidence/phase1-rebuild/4.12.4/`); v3 closed its review; BUILT on engine `eng-s5` (D-570, dc2b8c6e..d912fac1) and core `core-s11`
(C-104, 892f609..b5788b8), B1-B8 passing on frozen real slices; not merged; VERIFIED waits for the canary
(V1-V3). In flight: line 4.8 (FIELD): assertions at v3, review closed (S27-S29); 4.8.1, 4.8.3-4.8.5 BUILT on engine `eng-s6` (D-571) and core `core-s12` (C-105);
label bump and the suite's FIELD mirror built too; 4.8.2 waits for F1. BUILT since: 4.2.8 (`eng-s9`), 4.10 second and third passes (`eng-s10`), 4.4.3-4.4.8 (`eng-s11`), 4.0/4.9 (`eng-s12`), core 5.2/5.3/5.6/5.7/5.8/5.11/5.12 (`core-s16`); censuses 4.12.6 and 4.12.7 done read-only. In flight (2026-11-30 small hours): 4.4.1/4.4.2 (`eng-s11`, laptop); 4.12.7 fix units U2-U15, U17 (`eng-s13` from eng-s12, droplet); core 5.9/5.10/5.13/5.5 (`core-s16`, droplet). Left: U1 and U16 (after 4.4.1), 4.10.4/4.10.5/4.10.8, 4.11, 4.12.1/4.12.2/4.12.3/4.12.5/4.12.8, 5.14, the release (merge, the test prune of 4.12.6, audits). Implementation starts after that report, on a new engine branch from `eng-s4`.
Witness map: `evidence/phase1-rebuild/WITNESSES.md`.

**STOP POINT (owner, 2026-11-29: "We should try to get everything up to the canary done and then evaluate before the
canary because i finally got a mobilization call").** Work runs through every line before section 6: the engine fix
pass (section 4), core (section 5), the release and its audits. It STOPS before the canary runs. The canary starts
only after the owner has evaluated the state with the coordinator. **Audits are split (owner, same day):** the
release gets one read-only Codex and Gemini audit of the ENGINE and a separate one of CORE, each triaged and every real
finding fixed, plus the decided-not-built sweep.

**State in three lines.** The first build (engine 760a8760) was stopped by the owner at 93 days on 2026-11-28
12:09 MT; only the nightly runs (06:30 MT, old build). Nothing below is built except section 3. A fresh
session starts with the alignment talk (AGENTS "Working memory"), then works this plan line by line.

**Where things are.** The lens and priority 1: `AGENTS.md` here and the engine's; the engine's
`docs/PRODUCT_INTENT.md`. Evidence behind every line: `docs/PHASE1_CATALOG.md` (dated entries) and the files
named in section 0. The day's decisions in the owner's words: the next section. This plan was drafted in
`~/claude-artifacts/plans/phase1-rebuild-plan-2026-11-28.md`; THIS copy governs and is the one amended.
The record before this prune: tag `milestones-2026-11-28`.

**Drafts waiting on the owner (2026-11-28 evening, Codex read-only, each spot-checked; none approved):** under
`~/claude-artifacts/evidence/phase1-rebuild/`, each folder with an `INDEX.md`: `plan-cold-review/` (30 findings;
rows 2, 3, 27 led to the amendment of ccd78a7), `assertions-draft/` and `<line>/assertion.draft-codex.md` for 4.12.4,
4.0.1-4.0.8, 4.1.1-4.1.4 (all INCOMPLETE: no named witness case), `6.0/` (the two census tables), `1.4/` (the twenty
rulings: 8 named, 12 candidates). Scopes used: `_scopes/`.

### 0. How to read this

**Goal.** One build of the phase-1 database with every sensor publishing, on an engine that does not judge
the market. Gate before the full build: every sensor at 95% complete readings or better on every asset (raised from 90% by the
owner, 2026-11-29), on a
canary of days reused from the first build.

**The test for every line.** A reading is withheld only when it is absent, stamped for another day or
instrument, or arithmetically undefined. Everything else publishes as measured, with what was observed
recorded beside it. Never publish what was not measured (no fill, default, carry-forward, substitution).
Authority: engine `docs/PRODUCT_INTENT.md`, engine `AGENTS.md` (the lens), core `AGENTS.md` priority 1.

**Each line carries:** what changes / where / needs (line numbers that land first) / wrong against what /
proof on a real day / state. States: DECIDED (owner said so today), PROPOSED (follows from a ruling; the owner
confirms in section 2), BUILT (commit and test), VERIFIED (real day). Nothing below is VERIFIED.

**Sources, by short name.** AUDIT = `~/claude-artifacts/checks/decision-audit/consolidated.md` (row ids V01,
O01, T01 …). SPLIT = `checks/split-methodology-verification-2026-11-28.md` (E1..E10, F1..F5). FD =
`checks/reconciliation-field-derived-2026-11-28.md`. RECON-x = `checks/reconciliation-{pilot-vs,tape-intraday,
option-activity,company-macro}-2026-11-28.md`. TRI-D / TRI-R = `audits/2026-11-28-optimization/triage/
{day-block,reference-suite}.md`. ENG = `/home/diggz/vyreon-engine-worker` (branch `worker`). CORE =
`/home/diggz/vyreon-core`.

**This plan is a fixed acceptance baseline (owner, 2026-11-28).** The implementing session does not redefine
a requirement while building it. A line's "what changes", "wrong against what" and "proof" are changed only by
an entry in the amendment log at the foot of this file. Two kinds (amended 2026-11-28 night; the owner: "the whole
point of doing this was for me to stop making random human led decisions. We are attempting to be instrument
engineers"): (1) a correction of fact, citation, arithmetic or proof, or a case settled by AGENTS.md priority 1
(the lens) or 2 (standards, market structure), is made by the coordinator, logged with its basis, and reported
in the next status (priority 6); (2) a change that spends money, deletes data, or falls under AGENTS.md "Never
without the owner" needs the owner's words. Where a choice costs nothing, the zero-cost option is taken and said.
An implementer never edits a requirement or an assertion; a line found impossible or wrong is reported to the
coordinator, not quietly rewritten. Adding a line the plan missed is an amendment too.

**VERIFIED needs machine-captured evidence.** A line is marked VERIFIED only with: the build id, the command
run, the real date(s), and a stored output file (path and sha256) showing the stated proof: a scorecard row, a
query result, a diff of two published days. Evidence lives in `~/claude-artifacts/evidence/phase1-rebuild/
<line>/`. A sentence from an agent, a passing unit test, or "it should" is BUILT at most. `tools/plan/evidence-status` prints every line with
the evidence on disk for it (assertion, second reader, BUILT, VERIFIED with hashes checked) and flags a
VERIFIED claim without its evidence as a contradiction; a status request starts from its output. The canary (section
6) produces most of this evidence in one run; line 5.7 makes it one command.

**The assertion comes before the implementation (owner's outside review, 2026-11-28).** A stored output and
its hash prove which file was produced, not that the test asked the right question. So for each line, before
any code: its acceptance assertion is written from the line's "proof" as a command or query and the exact
result expected (which roles, which states, which figures, on which real day and asset), committed to
`~/claude-artifacts/evidence/phase1-rebuild/<line>/assertion.md`, and read against the line by someone other
than its implementer (the owner, or the read-only Codex and Gemini audit). The implementer does not edit an
assertion; a wrong one is an amendment. VERIFIED = that assertion, unchanged, passing on the stated build.

**Working method from 2026-11-29 (owner: "is it possible to just code this normally but produce evidence that each
line in the plan was completed" ... "yeah, then blast").** Lines are coded directly, without a separate assertion and
second reader per line. Before coding a line, the implementer commits a short WITNESS note in the line's evidence
folder (`<line>/witness.md`: the first-build witness day and asset, what fails there today, the expected result after
the change, how it will be checked), then codes, then records BUILT with: the commits, a test on real frozen data,
and the witness's before and after. The independent checks are the release audit (Codex and Gemini read the code and
each line's evidence together), the canary (each line measured on real days against the first build), the coverage
gate and the reference suite. Lines 4.12.4, 4.8 and 4.7 keep their full assertions; 4.6 and 4.2/4.5 use their drafts
as their witness notes.

**Working rules for the implementing session.** Fixes accumulate on unreleased branches; one image at the end.
One cargo process at a time on the laptop, at most three agents. Separate commits for code, tests, docs. Every
engine change gets a D-entry with its state; every superseded decision gets a status line in the same commit.
Agents' findings are verified before they are stated as fact. No provider calls or production queries by
agents unless the line says so. The reference suite mirrors every engine change in the same step (it is the
independent check, so its arithmetic stays its own).

---

### 1. Before any building: reading still owed

- [x] 1.1 `checks/decision-audit/remaining-2026-11-28.md` (REM below) is in: 220 engine decisions and core's
  log read; 56 engine guards beyond the audit's 140, 27 of them withholding on a ground other than a shown
  absence; in core one automatic take-down and two whole-day refusals. Its top lines are section 4.0 and 5.8
  to 5.12. Five of its code claims re-read by the coordinator (`exports.rs:765-777, 811-817`;
  `h5_surface.rs:252-262`; `day.rs:1147-1153`; `publish.rs:1573-1584`); the rest is the agent's.
- [x] 1.1b Firing counts (read 2026-11-28): `core.day_refusal` holds NO row for any build and
  `core.dropped_base` holds none: no day was held, refused or taken down on record. So section 4.0's
  whole-day guards and 5.8 are latent on these 93 days, not a cause of the coverage figures. Not read: failed
  leases (a hold that surfaced only as a failed attempt would be there).
- [x] 1.2a FIELD on the first build (`core.withheld_tally`, read 2026-11-28; 95 built days, 10 of them
  before ETHA's first bar): SYNC01, RMT01, DIM01 and DEP01's common-support reason are withheld on 24 days,
  2024-07-09 to 2025-02-18; the intraday FDRMT01, FDDIM01 and MHDEP01 on 50 days to 2025-10-01; FDSYNC01 on 76
  days to 2026-05-06; SUB01 for lack of history on 39 days to 2025-07-22. So the all-64 wall costs FIELD
  about a quarter of this sample directly and half or more for the intraday sensors: FD's claim holds in
  kind (its "half to two thirds" assumed a 2022 start). CONFIRMED as counting artefacts, every one of 94
  days: DEP01 NOT_APPLICABLE 320 cells (64 x 5 diagonals), MHDEP01 128, SUB01 its 2 always-withheld states:
  these are why those sensors read 0% complete (4.8.3, 6.0).
- [ ] 1.2 Bars across a gap (decides 4.9.5). The provider's `factor` is a ONE-DAY adjustment, not cumulative
  (EMB frozen slice: 2024-12-27 and 12-31 read 1.0, 12-30 reads 0.997149888017917), so the bars on either side
  of a missing bar cannot show the missing day's own adjustment. What can: the provider's adjustment records for
  the missing dates (splits and dividends, `/securities/{id}/prices/adjustments`, which the engine already
  reads). Settle on the canary: for each bar gap in one worker's downloads, whether the adjustment records cover
  the gap dates. FD's other unrun checks (E-2 to E-6) ride the canary too. (cold review #1; corrected 2026-11-28 night by the coordinator under the amended section 0)
- [x] 1.3 SPLIT's "unknown" paths spot-checked against the code (2026-11-28): seven of its citations re-read
  and all hold (`h5-derived/src/basis.rs:82-87`; `h5-derived/src/lib.rs:512-515` CORPORATE_ACTION_UNKNOWN;
  `close_quotes.rs:131-133` `possible()`; `h2-option-source/src/quote_overlay.rs:1234-1243`
  `ex_date_unknown`; `derive/archive.rs:199-206` returning `Adjustment::Unknown`; `views.rs:968`;
  `close_quotes.rs:1376`). Note the overlay's path: `h2-option-source/src/quote_overlay.rs`. The other seven
  paths and the twelve missed mechanisms are read by the implementer at 4.1 and 4.10, before their assertions.
- [x] 1.4a Where the unexplained disagreements are (`core.refcheck_report.summary`, 73 checks, read
  2026-11-28): M0-IV-CHANGE 7,550 of the 8,371 (on 72 of 73 days; 344,544 comparisons); DLM-EVENT-WINDOW 400
  (48 days); SURFACE-INPUTS 127; DLM-GAMMA-EXPOSURE 50; VS-O04 49; M0-GAMMA 49; VS-V03-CURRENT 21; everything
  else under 20. The other 152,642 failures are ones the suite attributes to a ruled definition difference
  (largest: VS-V02 66,367; D111-TEMP01 18,318; SAI-ACT01-INTRADAY 17,256; SAI-G01 16,757): those rulings
  are past rulings and are re-read under today's rule in 1.4.
- [x] 1.4b What the M0-IV-CHANGE disagreement IS (one stored report read, 2026-09-24: HYPOTHESIS that the
  other 71 days are the same): class "modeled change differs", 98 comparisons, all unruled, on AMD 40, XHB 28,
  EMB 12, DBA 9, XLRE 9. The example: the reference computes the value (expected -0.0667, SUPPORTED) and the
  engine published WITHHELD / INCOMPATIBLE_COMMON_SUPPORT. So it is not two numbers disagreeing: the
  independent reference can compute a reading the engine withholds. It belongs with 4.4.5 (new line 4.4.8).
- [ ] 1.4 The ruled definition differences, re-read under today's rule. On the report of 2026-09-24: 3,490
  ruled failures under 20 rulings. Two rulings carry 83%: D-107 13 (the D-083 B band kept as implemented: its
  parity forward, sigma <= 10) 1,454 and D-118 4 (cleared wins over a provider null in state counts) 1,432,
  both on VS-V02 1,005, SAI-G01 285, VS-Q05 92. Then D-110 12 (256, SAI-ACT01-INTRADAY), D-118 2 (64,
  DLM-DRAWDOWN), D-560 (54, SURFACE-FORWARD), D-106 2.11 (49), two candlestick rulings (42 each). Each of the
  20 is a past ruling that lets the engine and the reference differ: for each, either the two definitions
  are made one, or the difference is stated in `docs/SENSORS.md` as Vyreon's definition with its standard.
  Start with D-118 4: "cleared" readings counted in a state count is today's subject. State: owed, in the
  fix pass (4.12.5).
- [ ] 1.5 The tape review (owner, 2026-11-28: "we need to review the tape based things"). One table from the
  first build and `checks/reconciliation-tape-intraday-2026-11-28.md`: every tape guard (AUDIT T01 to T14,
  REM's tape rows, 4.0.6), what it compares, how often it fired on the 93 days, and what the figures were.
  The magnitudes are not stored today (only reason counts), so the canary runs with these guards RECORDING
  (4.2.2 to 4.2.5) and the review reads the recorded differences before the full build. It settles 2.4 and 2.5 (2.3 is settled). State: owed; needs the canary's records.
- [x] 1.5a How the tape is treated (owner, 2026-11-28: "i agree wholeheartedly with how the instrument
  engineer would treat it"). DECIDED. The tape is the raw signal (the only source of time resolution, and the
  provider's recording of the consolidated tape, not the exchanges' record); the daily figure is a separate
  totaliser. (1) Each is published for what it measures, labelled: shape from the tape, level from the daily
  figure. (2) Tape volume over official volume is a calibration reading, recorded per asset-day, never a
  gate. (3) WHERE the loss sits is recorded: the bins with no messages, beside the day's ratio (a late start
  skews every share-of-day figure; even loss does not). (4) A bin with no data is absent; bins with data are
  valid. (5) A tape open/high/low/close and the official one are two definitions (sale conditions decide
  which trades set a price; the official open and close are usually auction prints): the difference is
  recorded, no winner picked. (6) The capture ratio is watched as its own series and a sustained shift is
  REPORTED; a break is marked only on evidence that the feed or its definition changed, because a market change
  must not restart a history (lens; cold review #15). (7) A file stamped for another day,
  or undecodable, is an absence. The review (1.5) is therefore a calibration study: the ratio by asset and
  month; where the loss falls on low-ratio days; each tape guard placed as comparison, gap or absence.
  HYPOTHESIS to test first: the capture ratio rose from about 0.5 (2024) to about 0.94 (2026) (three frozen
  days only).
- [ ] 1.6 The zero and NaN review (owner: "review zero or NaN counts"). Every ZERO_DENOMINATOR and undefined
  reading on the first build, case by case: is the denominator zero because the thing cannot exist that day
  (not applicable), because the day's data says zero (publish or withhold by 2.9's rule), or because the
  definition divides by something that is routinely zero (rework the definition). First reading
  (`core.withheld_tally`, 2026-11-28; sensor, days, assets): PATH-L03-L07 on all 94 days and all 64 assets;
  SAI-ACT01 and its intraday twin on 59 days, 7 assets; VS-V02 24 days, 2 assets; CDD-FND01 16 days, 1 asset;
  VS-O06 25 days, 3 assets; VS-P01 8 days, 9 assets; VS-L01 9 days, 8 assets. CORRECTION and first case (read 2026-11-28,
  three days' bodies): PATH-L03-L07 is not undefined for every asset every day; the tally counts it on every
  day because some asset has it each day. The role is `maximum_drawdown.change5_difference.continuation_ratio`
  (21 of 128 asset-days, 16%) and the same ratio on `current_drawdown` (3 of 128): today's five-session change
  divided by the previous one. A maximum drawdown is a running extreme that stays flat for long stretches, so
  its previous change is zero by construction: case 3, a definition that divides by a routinely zero
  quantity. It is NOT closed by a label (outside review; 6.0): the reading is UNDEFINED ON THE DAY and stays
  in the coverage count. Before the canary: read the design for what the ratio was meant to show and whether
  that quantity is computable when the previous change is zero (a difference, or a ratio against a non-step
  denominator); if so it is a definition change brought to the owner, if not the role's worth is the family
  review's question and the sensor misses the gate visibly. DESIGN READ (2026-11-28): the original spec
  defines it so (`market-research/VYREON_BACKEND_SPEC_BU.md:3911-3914`: "when it is zero or either change is
  missing, emit local null"; "quantitative geometry, not a trend or forecast") and calls continuation ratios
  PRIVATE evidence (`PAID_SYNTHESIS_SCIENCE_REQUIREMENTS.md:88`); the engine publishes a bounded form (engine
  DECISIONS line 2897). So the quantity is undefined by design when the previous change is zero: there is
  nothing to compute. What remains is a census question for 6.0: whether a private role counts toward a
  sensor's coverage (the stored role's `visibility` is null on the first build). Draft: coverage is read on
  the roles a reader is served; private roles are reported in their own column. To the owner with 6.0. The other cases, read from every first-build
  body: (a) the same continuation ratio on other sensors, rare: VS-P01 10, VS-L01 9, PATH-L01 5, VS-O02 1
  (PATH-L03-L07: maximum drawdown 2,073 on 64 assets, current drawdown 354 on 62). (b) Shares of an empty
  population: SAI-ACT01, 14 roles on 5 to 7 assets (46 to 72 readings: no qualifying trades that day); VS-V02's
  five `eligible_fraction` roles on 2 assets for 30 days; VS-O06 on 2 assets. By 6.0 these are UNDEFINED ON
  THE DAY unless the applicability table says the asset had no options listed then (to check for the two
  assets: if IBIT and ETHA before their options began, they are BEFORE DATA BEGINS). Review complete except
  that check and the PATH design read.

### 2. The owner's decisions, in one pass

**2A. Read as settled by today's rulings (confirm or strike each):**

- [x] 2.1 AUDIT QC: history minimums = arithmetic minimum with the count shown. DECIDED.
- [x] 2.2 AUDIT Q22: option-trade capture margin 30 minutes. DECIDED.
- [x] 2.3 Missing 15-minute bins: DECIDED (owner, 2026-11-28: "its one bin of many, its a hole in an
  otherwise continuous sampling"; "The proposed settlement will work and is sufficient"). (1) A bin is present
  or absent; nothing is filled, interpolated, scaled up or carried. (2) Every summary arithmetically defined
  on the bins present is published, with the count and the list of missing bins. (3) Totals and extremes over
  a day with a missing bin are labelled as bounds. (4) A reading tied to one bin (the close's spread) is
  absent when that bin is; a path statistic uses the measured move across the gap. (5) A summary counts as
  TEMPORALLY complete at 75% of scheduled bins or more: 20 of 26, 11 of 14 on a half day
  (the EPA completeness rule for a daily value from sub-daily samples, 40 CFR 50; from memory: re-read and
  cite it in the D-entry). No rule for which bins: the missing-bin list and the capture ratio carry that to
  the family review. TWO dimensions, never merged (amendment, outside review): temporal completeness (bins
  with usable observations) and capture completeness (tape volume over the official volume, where the scopes
  match): all 26 bins can be present on a tape holding half the day's volume. Coverage counts the temporal
  one; the capture ratio is reported beside it with no threshold. Bounds have a DIRECTION: a volume total and
  an observed maximum are lower bounds; an observed minimum is an upper bound; a VWAP or average over the
  bins present is a statistic of a partial sample, not a bound.
- [ ] 2.4 Tape prices against the official bar: not a reason to withhold (owner: "intrinios tape is not
  necessarily the exchanges tape"), but the tape-based guards as a group go to the tape review (1.5). For the
  canary: recorded, not withheld, so the review has the figures.
- [ ] 2.5 A tape cache under a listing statement the provider later changed: tape review (1.5).
- [x] 2.6 A share count jumping with no split, a non-whole depositary ratio: publish as reported, flagged
  (owner: "shares can literally be printed on a whim by companies, this sort of thing is part of market
  data"). DECIDED.
- [x] 2.7 Price to book: negative common equity gives a defined signed ratio, published with a qualifier; zero
  equity has no finite ratio and is UNDEFINED ON THE DAY (6.0). DECIDED. (cold review #10; corrected 2026-11-28 night by the coordinator under the amended section 0)
- [ ] 2.8 A role that cannot exist that day is NOT APPLICABLE with the reason stated: DECIDED for the form
  (owner: "not applicable and state why makes sense tho i am sus about zero denominators"). Which zero
  denominators qualify is NOT decided: the zero and NaN review (1.6) goes case by case.
- [x] 2.9 An offered, unbid contract beyond the last bid of its right publishes its premium as 0 with the
  `LOWER_BOUND` qualifier (4.12.4), its ask recorded beside it: no one bids, so 0 is what a seller receives and
  the value lies between 0 and the ask. The code's zero (D-077, `h5-derived/src/chain.rs:425-440`) stays; the
  qualifier is the change. DECIDED (owner, 2026-11-28; amended, see the log: the earlier answer "stays
  WITHHELD ... no change to the code" did not match the code, which already published 0).

**2B. Was open; now DECIDED as recommended (owner, 2026-11-28: "The defaults and recommendations sound
sensible, i think write it all into the plan as per recommendations under an instrumentation engineering
lens"), except where a line says it waits:** 2.10c: core no longer takes a published base down; the day stays
published, is marked incomplete, and its second part is queued again (5.8). 2.12: M0-IV-PROFILE's local fit
is kept under the three-quote minimum. 2.13: expiries that do not bracket a maturity stay undefined; the 7,
14 and 180-day term readings stay private. 2.14: a contract with no sigma of its own stays withheld. 2.15: a
chain reporting open interest on no contract is an absence. 2.16: a locked or crossed book at a bin's close
publishes as measured, flagged; the last-valid replacement goes (it is a substitution): NEW engine line
4.2.8. 2.17: no volume-weighted twins; that era is a stated absence. 2.20: a thin reference check of a day or
two a week runs during the build as an early warning. 4.12.4: no qualifier besides BELOW_75_COMPLETE keeps a
value out of coverage. STILL WAITING: 2.10 (spend, after the canary), 2.18 and 2.19 (family review), 2.21
(the owner's word at the time), 2.22 (outside the build).

- [x] 2.10 Spend: the ceiling is $1,000 (owner, 2026-11-28 night: "throw the ceiling at $1000 just so that its fine
  for now. We arent going to spend until things r ready to go"); applied live to core
  (`VYREON_CORE_SPEND_CEILING_USD=1000`, rollout done) and in `deploy/k8s/20-core.yaml`. The canary still measures
  the real cost before the full build.
- [x] 2.10b Whole-day holds (4.0.1, 4.0.2): DECIDED (owner, 2026-11-28: "yes publish a hollow day but state
  it so we can assess after phase 1"). The day publishes with its absences and the missing share stated; core
  alerts and queues a retry (5.9); the hollow days are listed for the family review (9.1).
- [x] 2.10c Core's automatic take-down of a published base that has no day-local revision (5.8; C-064,
  C-077): keep (consistency for readers) or leave the base published and mark it incomplete. Open.
- [x] 2.11 FIELD on the members present, count and roster stated (4.8.1): DECIDED (owner, 2026-11-28: "FIELD
  has to be robust to this sort of thing or its going to be a problem so yes").
- [x] 2.12 AUDIT Q1: M0-IV-PROFILE's per-expiry local fit: kept under the three-quote minimum (default in
  this plan) or replaced by pooled-surface readings.
- [x] 2.13 A maturity with no bracketing expiries: where one expiry lies within 21-45 days the 30-day reading is
  that slice's variance scaled to 30 days (the code today, `h3-iv-surface/src/lib.rs:240, 832`), published with
  THIN_INPUT and the slice's days recorded as an observation; with no expiry in range it is ABSENT. Basis:
  priority 1 ("thin or sparse inputs ... give a value with a wider stated uncertainty, not a blank"); total
  variance linear in time is the convention of the Cboe VIX method. The 7, 14 and 180-day term readings stay
  private (family review). DECIDED. (cold review #9; corrected 2026-11-28 night by the coordinator under the amended section 0)
- [x] 2.14 AUDIT Q4: a contract with no sigma of its own stays withheld (default: giving it another's is a
  fill).
- [x] 2.15 AUDIT Q6: a chain reporting open interest on no contract: default in this plan is an absence (the
  data did not arrive).
- [x] 2.16 AUDIT Q9: a locked or crossed book at a bin's close: default publish as measured, flagged (the
  last-valid replacement is a substitution).
- [x] 2.17 No volume-weighted twins of ACT01. Trade counts begin 2024-11-26 (engine DECISIONS 8839-8848), INSIDE
  the build's range (which begins 2024-07-09): for the count readings those sessions are BEFORE DATA BEGINS by
  the declared first date (6.0), not ABSENT. DECIDED. (cold review #19; corrected 2026-11-28 night by the coordinator under the amended section 0)
- [ ] 2.18 AUDIT Q17, Q19, Q20, Q21: unusual-contract floor, candlestick thresholds, the paid baseline's 95%
  rule, winsorizing inside FIELD-RMT01: all to the family review (3b), unchanged for the rebuild.
- [ ] 2.19 Volume scope (regular session or whole consolidated day); macro as levels, rates or both: family
  review. Rules in force 15 ("history is not rewritten") and 7 (point-in-time against "as captured"): wording.
- [x] 2.20 A thin early-warning reference check of a day or two a week runs during the build (decided with
  2B); it reports and never stops the build (priority 1: verification happens beside the product). DECIDED.
  (cold review #21; corrected 2026-11-28 night by the coordinator under the amended section 0)
- [x] 2.21 Deleting the old builds' data (line 7.2): the owner's word at the time, on a preview. No backup of
  it (owner, 2026-11-28: "i dont think its worth backing up data we know is bad"). What is kept is listed in
  7.1 and is not touched.
  Deferred (owner, 2026-11-28 night: "dw about deleting the old builds for now"): section 7 waits.
- [ ] 2.22 Outside the build: a neutral question to Intrinio on what its daily volume contains; a way to
  check BABA/TSM insider filings: the SEC contact header EXISTS (`sec-contact.txt` at core's root, git-ignored, read by `tools/external/edgar.py`; corrected 2026-11-28 night).

### 3. What exists today

- [x] 3.1 ENG `eng-s4` head 09a98494 (pushed, not merged): D-569, the 2% day-volume check withholds nothing;
  tape count, official volume and ratio recorded on PCR-UACT-I01 and DLM-VWAP. BUILT, not verified.
- [x] 3.2 CORE `core-s7` (C-100), `core-s8` (C-101), `core-s9` (C-102: `VYREON_REFCHECK_JOBS=6`), `core-s10`
  (C-103: scorecard command, digest line, sensor-went-dark alert; base layer only; 285 tests by the agent's
  report). BUILT, unreleased, not verified.
- [x] 3.3 The lens and priority 1 in both repositories; engine "Rules in force" 1, 2, 4, 6 rewritten. Done.

### 4. Engine fix pass (branch per group off `worker`; the suite mirrored in each)

Order: 4.12.4 (the shape of a recorded observation), 4.0 and 4.1 first (they remove blanks and change no
arithmetic), then 4.2 to 4.9 in any order, then 4.10
(splits, the largest), then 4.11 (speed), then 4.12 (paperwork).
Within that order, effort goes first where the first build measured the most withheld readings (catalog,
2026-11-28 night; the coordinator's ordering, engineering sense, no change to any line): FIELD 4.8.1-4.8.3
(1.28M cells), history minimums 4.7.1 (about 100k), INDPRO 4.6.1 (50k), certificates 4.2.7 and 4.5.1 (55k),
gate 2 4.2.2 (28k), open interest and splits 4.3, 4.1, 4.10 (14k). The whole-day holds 4.0 never fired on the
95 days: they stay decided and are built, but they do not move coverage.

#### 4.0 A whole day or a whole asset lost to one input (REM; none of this was in the audit)
- [ ] 4.0.1 The missing-input hold: more than 10% of final slots lacking a provider input holds the whole
  day. `vyreon-cli/src/exports.rs:769-777`, default 0.10 at `:811-817`, env `VYREON_MISSING_HOLD_THRESHOLD`
  (1 never holds). No derivation for the number. DECIDED: publish, state the share. Cheapest form: the setting at 1 on the worker,
  the share recorded, core alerting (5.9).
- [ ] 4.0.2 The fault-share hold beside it (`exports.rs:765-768`): same question, same needs.
- [ ] 4.0.3 One unobserved short curve tenor withholds all 64 surfaces (`h3-iv-surface/src/bin/
  h5_surface.rs:252-275`; D-192 amended, against the owner's D-106 2.2 "only the readings that need it").
  Change: the spread from the assets whose maturities are observed; only readings that read the missing tenor
  are absent. Also the one-expiry asset on an unobserved DGS2/DGS3 (`:296-313`).
- [ ] 4.0.4 A session with no fetchable closing snapshot refuses the day (D-254; `plan.rs:801-827`; the
  named case is 2023, outside the range). Confirm the code still refuses; if so the option readings are
  absent and the rest of the day publishes.
- [ ] 4.0.5 A refused company body refuses the whole day (`exports.rs:846`); a page without the expected
  continuation form is "not delivered" (`h5-company/src/bin/capture.rs:311-326`). Change: the company
  readings are absent with the reason; the day publishes.
- [ ] 4.0.6 One problem tape session fails the asset's EVC history (`day.rs:1147-1153`): that session is a
  missing sample (same rule as 4.2.4, 4.8.2).
- [ ] 4.0.7 A daily bar missing anywhere in the 1,096-day reach leaves the asset without a surface
  (`acq.rs:250-293`); a refused chain in T-4..T-1 withholds the ACT01 family on T (`views.rs:1686-1716`); a
  clean split not crossed across a refused past session (`views.rs:766-772`, NVDA, about 1,600 readings):
  each becomes "that sample is missing", handled with 4.1 and 4.10.3.
- [ ] 4.0.8 REM rows 11 to 21 (smaller: the spot replaced by the daily close under D-282, which is a
  substitution and is checked first; rename-session open interest; CHARM_NOT_RESOLVED; ADR share counts;
  six never-observed guards): triage each to record / keep / family review.

#### 4.1 Unknown is not changed (SPLIT E2)
- [ ] 4.1.1 Derived: "no evidence" about the contract basis no longer restarts contract-unit histories.
  Where: `h5-derived/src/basis.rs:82-87`, `derive/archive.rs:199-220`. Against: not knowing is not a change.
  Proof: a day in 2025-12 to 2026-09 on XLE: DLM contract-unit readings present where blank today. DECIDED.
- [ ] 4.1.2 DLM-OI-CHANGE: CORPORATE_ACTION_UNKNOWN becomes a recorded flag. Where: `h5-derived/src/lib.rs:
  512-515`. Proof: same day. DECIDED.
- [ ] 4.1.3 History walks: a "possible" adjustment marker no longer ends the walk (AUDIT O06). Where:
  `close_quotes.rs:131-133` and callers `views.rs:761, 797`, `plan.rs:1118`, `split.rs:124`. Proof: VS-O02,
  O04, OIJ01, L01 lose WITHHELD_BY_CHALLENGE on a day with a marker in the window. DECIDED.
- [ ] 4.1.4 Open interest: `ex_date_unknown=` and `undated_adjustment=` no longer clear the book; the book
  publishes with the unknown share recorded and flagged, in place of the 1% unknown-share gate that withholds
  the session's open interest (PROVIDER_OI_INCOMPLETE; ENG `docs/DECISIONS.md:13054-13069`). Where:
  `quote_overlay.rs:1234-1243`; `views.rs:968` `unwrap_or(true)` becomes "not merged, unknown recorded"; the
  gate's code to be located. Proof: EWJ 2026-01-20 (its cause is `undated_adjustment=`; a valid proof only
  while core's ledger has no `EWJ 2025-12-16` entry): open interest published, unknown share recorded; and a
  real day carrying `ex_date_unknown=`, to be named. DECIDED (amended 2026-11-28, see the log).

#### 4.2 Tape-read intraday
- [ ] 4.2.1 Merge 3.1 (D-569). Needs: nothing. Proof: PCR-UACT-I01 on a 2024 day with ratio ~0.5. BUILT.
- [ ] 4.2.2 Gate 2 records, never withholds: the four OHLC differences beside the tape's values; the "more
  than 2% short" branch goes (AUDIT T03, T04, T05). Where: `official.rs` (`:398, :415`). Lands BEFORE the
  canary, so the canary records the differences the tape review (1.5) reads; 1.5 then settles 2.4 and 2.5 on
  that evidence. Proof: PCR-UPATH-I01 66.2% -> about 94% on the canary. DECIDED. (cold review #20; corrected 2026-11-28 night by the coordinator under the amended section 0)
- [ ] 4.2.3 The failed-restate fault goes once 4.2.2 records (AUDIT T06). Needs 4.2.2.
- [ ] 4.2.4 File evidence is a missing sample: a bin with no messages is absent; the rest of the day
  publishes; skipped-region share and the minute's share recorded (AUDIT T07, T08). A security with no
  decoded frame stays absent. DECIDED (tick-file ruling 1).
- [ ] 4.2.4b The recorded observation for a tape day carries the per-bin message presence (which bins
  have none) and the capture ratio (1.5a points 3 and 6). Needs 4.12.4. DECIDED.
- [ ] 4.2.5 Session summaries and session VWAP on the bins present, count stated (AUDIT T09, T10). By the five points of 2.3. DECIDED.
- [ ] 4.2.6 Verify, then leave: all 2,294 QUOTE_BOOK_ONE_SIDED are files with no quotes (AUDIT T12);
  whether a production reader still reaches the READ@1 session gate (AUDIT T14), remove if so.
- [ ] 4.2.8 A locked or crossed consolidated book at a bin's close is published as measured with a
  measured (the sign of the spread states it: zero or negative, T5; corrected 2026-11-29 from "with a
  qualifier"); the last-valid replacement is removed, AND the earlier stage that drops self-crossed exchange quotes
  and removes venues from consolidated conflicts records instead of removing (AUDIT T11; 2.16). Where: per
  RECON-tape-intraday. Wrong against: both put values from another moment or venue in place of the observed.
  Historical days: the raw tape is not retained, so the change applies only to tapes read after it ships; no
  recapture (it costs money; the zero-cost option, section 0). Old tape caches keep their reconstructed close,
  stated in the definition of record, and the first session read under the new reader carries BREAK_IN_SERIES
  (a change of instrument). To establish at build: whether a cache records which bins were replaced; if so,
  those bins carry a qualifier. Proof: a canary day captured after the change with a crossed close shows the
  crossed quote and the qualifier. DECIDED. (cold review #16; corrected 2026-11-28 night by the coordinator under the amended section 0)
- [ ] 4.2.7 Certificates, two cases (lens): (a) a captured cohort rejected by a feed comparison publishes
  its measured values with DIFFERS_FROM_REFERENCE and the comparison's figures as observations; (b) a session on
  which no qualifying cohort exists has nothing to compute: UNDEFINED ON THE DAY (as 4.5.2's two-expiry case).
  Where: per RECON-tape-intraday and RECON-option-activity. DECIDED. (cold review #6; corrected 2026-11-28 night by the coordinator under the amended section 0)

#### 4.3 Option open interest and volume
- [ ] 4.3.1 Unknown open-interest mass over 1%: publish the delivered total as a lower bound with the unknown
  share and count (AUDIT O01, O04). DECIDED in principle (lower-bound recording).
- [ ] 4.3.2 Presence rule: an established series absent from T's sources is counted beside the total, the
  book publishes (AUDIT O03). Same.
- [ ] 4.3.3 EOD standing in for a snapshot: equality with yesterday's count is NOT evidence of a copy (an
  unchanged position is real data), so no equality test. Where the independent snapshot shows the EOD book
  frozen (the 197 security-days of the investigation), that is a comparison: published with
  DIFFERS_FROM_REFERENCE and both figures recorded. The 0.5% agreement test goes (AUDIT O02). (cold review #5; corrected 2026-11-28 night by the coordinator under the amended section 0)
- [ ] 4.3.4 Volume: snapshot volume for rows the EOD chain omitted, counted; total as a lower bound with the
  missing share; one unknown row no longer clears the session (AUDIT O08, O09).
- [ ] 4.3.5 Trace why 52 delivered zeros read unknown on the worker; the guard over them then has nothing to
  guard (AUDIT O07).
- [ ] 4.3.6 SAI-G01 from one positive cell, thin-book label under 20 (AUDIT O11); provider-gamma coverage
  share recorded, not a 25% gate (AUDIT V20).
- [ ] 4.3.7 The second cause of the five sector funds' open-interest withholdings (2024-11-29..12-03,
  2025-02-13/18, 2026-04-24..05-06): hypothesis, an old adjustment forgotten after the 21-session lookback
  (ledger: XLE 2019-12-30). Confirm from the tally's objects before 4.10.6 claims to fix it.
  Proof for 4.3: OI sensors 95-98% -> about 99% on the canary.

#### 4.4 Volatility
- [ ] 4.4.1 VS-V03-CURRENT: level and skew read from the pooled surface at 30, 60, 90 days (AUDIT V01).
  Where: `h3-v03/src/lib.rs`, readers per RECON-pilot-vs. Standard: OptionMetrics standardized maturities.
  Proof: EMB, UUP, DBA publish on canary days; level corr against today's 0.995 on shared days. DECIDED.
- [ ] 4.4.2 VS-V03-MATCHED-NATIVE and INT-IVSC01 become five-session changes of 4.4.1;
  CHANGED_SELECTED_SLICE goes (AUDIT V02). Needs 4.4.1. DECIDED.
- [ ] 4.4.3 IV60, IV90 and the term reading no longer discarded on IV30's state; each on its own bracket
  with its own standard error (AUDIT V05). Where: `h3-iv-surface/src/body.rs:43-45`, `lib.rs:837-838`.
  DECIDED.
- [ ] 4.4.4 A level without a finite standard error publishes, "no finite standard error" recorded (AUDIT
  V06).
- [ ] 4.4.5 Any local fit that remains (M0-IV-PROFILE): three-quote minimum, per-side counts recorded, thin-
  chain label (AUDIT V03; `h3-v03/src/lib.rs:302`). DECIDED for the minimum; see 2.12.
- [ ] 4.4.8 M0-IV-CHANGE withholds INCOMPATIBLE_COMMON_SUPPORT where the reference suite computes the
  change (1.4b; 7,550 unexplained comparisons on 72 of 73 checks). FIRST trace the stored example (AMD
  2026-09-24) to its producing branch: INCOMPATIBLE_COMMON_SUPPORT has three named producers, and AUDIT V03 /
  D-128a's branch emits CHANGED_RECONSTRUCTION_SUPPORT instead. Then that branch publishes over the common
  support that exists, with THIN_INPUT and the support count. Proof: per coordinate, the traced branch no longer
  withholds on the canary, and the reference's value and the engine's agree. Needs 1.4. (cold review #26; corrected 2026-11-28 night by the coordinator under the amended section 0)
- [ ] 4.4.6 Forward from put-call parity (Cboe VIX methodology 3(a)(ii)) where no residual yield is
  identified or the projected forward lies outside the quotes' bounds; one unusable dividend record no longer
  removes the surface (AUDIT V10, V11, V16). Largest volatility item. Where the parity forward cannot be
  read, IV is computed over the range of forwards the quotes allow (D-560's model-free forward bounds) and
  published with that wider stated uncertainty and a qualifier; no residual yield is assumed. The former
  interim (price at the projected-dividend carry, which meant zero residual yield) is struck. DECIDED
  (amended 2026-11-28, see the log).
- [ ] 4.4.7 Closing snapshot matching under half the chain: publish over the quotes delivered, matched share
  recorded. A truncated multi-part file: the rows lost are ABSENT and the delivered rows publish (lens; D-253's
  real case lost 28 HOOD contracts with intact rows elsewhere); the `provider_cut` marker names what was cut
  (AUDIT V17; `h2-option-source/src/quote_overlay.rs:39-45`). Proof distinguishes lost rows from delivered rows
  of the same file. (cold review #8; corrected 2026-11-28 night by the coordinator under the amended section 0)

#### 4.5 Option activity and trades
- [ ] 4.5.1 Pooled feed check: the two ratios recorded beside the values; EXQ01 and M0-PRINT-SIZE record
  print volume against EOD volume (AUDIT A01). Proof: SAI-ACT01 67% -> about 77% (the rest is no trade counts
  before 2024-11-26, a real absence).
- [ ] 4.5.2 An asset without two eligible expiries is NOT APPLICABLE that day (AUDIT A02). Needs 2.8.
- [ ] 4.5.3 Citation corrected: the 48 at `h5-derived/src/unusual.rs:273-276` is a count of PRIOR SESSIONS for
  one series' robust z, handled by 4.7.1. FD rank 8 is the FIELD cross-section member minimum (51 of 64; 48 per
  branch), handled by 4.8.5. The unusual-contract floor of 100 contracts is in the family review (2.18). This
  line has no work of its own. (cold review #24; corrected 2026-11-28 night by the coordinator under the amended section 0)

#### 4.6 Company and macro
- [ ] 4.6.1 INDPRO: a rebase is a break. Read the reference year from the observations (the provider's unit
  label is stale); publish the value; mark the break; restart the history (AUDIT C01). Standard: SDMX
  observation status B. Proof: both vintages in served order, capture 317 (2024-09-04, taken 16:20Z, old base;
  corrected 2026-11-29, settlement C2: the 16:22Z one was not kept) and capture 322 (22:18Z, new base): both publish, the second carries BREAK_IN_SERIES, and no level comparison crosses
  the break. DECIDED. (cold review #23; corrected 2026-11-28 night by the coordinator under the amended section 0)
- [ ] 4.6.2 Revisions: values publish as captured with the capture date; a revision is recorded when a later
  capture differs. A value first captured AFTER the session it would describe (a forecast schedule fetched during
  a historical rebuild) is not that session's data: ABSENT for that session (priority 1, "stamped for another
  day"); the nightly's own captures publish as captured. Expected earnings: the provider returns none for past
  windows (AUDIT C13), so historical sessions are ABSENT by delivery and the case is mostly moot; to confirm at
  build. DECIDED. (cold review #7; corrected 2026-11-28 night by the coordinator under the amended section 0)
- [ ] 4.6.3 Foreign filers (BABA, TSM) on the provider's dollar basis, flagged, no conversion of ours (AUDIT
  C02). DECIDED.
- [ ] 4.6.4 Recorded instead of withheld: float ratio above 1.02 (C05); enterprise value where the two
  preferred lines disagree (C06); earnings yield on an irregular quarter (C07); latest release time where a
  later one may be missing (C08). Plus 2.6 and 2.7 if confirmed (C03, C04, Q15).
- [ ] 4.6.5 Zero denominators: per the outcome of 1.6, case by case (not a blanket NOT APPLICABLE).
  Needs 1.6. Also TSLA revenue reading 0: trace before the canary.
- [ ] 4.6.6 The earnings-release anchor reads the issuer's release form by filing regime: Form 8-K item 2.02 for
  domestic filers, Form 6-K for foreign private issuers (BABA, TSM). Standard: SEC forms. Today an 8-K-only anchor
  leaves FPIs without one. Proof: TSM's latest release instant published from its 6-K on a canary day.
  (added 2026-11-28 night by the coordinator, census question 7)
- [ ] 4.6.7 Verify the 2026 insider-reporting rule's effective and exempt dates for foreign private issuers
  (standards record lines 287-314); until verified their insider roles count against coverage. The SEC
  contact header is in place (`sec-contact.txt`, read by `tools/external/edgar.py`). (added 2026-11-28 night)

#### 4.7 History minimums (the derived layer and the four base histories)
- [ ] 4.7.1 Replace `completeness_floor` (`h1-numerics/src/lib.rs:97-99`, about a dozen call sites) with
  each statistic's arithmetic minimum; the count published beside the value; a "below 75% complete" label
  where the old line was (40 CFR 50 stays as the label's boundary). Covers AUDIT H01, H02, H03, H06. To
  settle while building: each statistic's minimum. A percentile against its own history is defined from ONE
  eligible prior (its published formula gives 0, 0.5 or 1 by ordering and ties); with none it is UNDEFINED ON
  THE DAY. A robust z needs a positive scale. Proof: on a store's first published sessions, each percentile
  publishes from its first eligible prior with its count, and is undefined before it. DECIDED. (cold review #13; corrected 2026-11-28 night by the coordinator under the amended section 0)
- [ ] 4.7.2 Sessions before the store's first published day are "not yet observed", not ineligible members
  (FD 8; `science.rs:108-112`, `lib.rs:165-167`). Follows 4.7.1.
- [ ] 4.7.3 `DEGENERATE_SCALE` (`unusual.rs:402-404`) goes: a fixed relative threshold that blanks a finite z
  (lens: no fixed threshold decides what is published). A positive scale gives a published z with the scale
  recorded as an observation; a zero scale is UNDEFINED ON THE DAY. The scale's definition (max of 1.4826 MAD and
  q90/1.6449, against D-065's MAD alone) is written as the definition of record with its standard (Iglewicz and
  Hoaglin); changing it is the family review's. (cold review #14; corrected 2026-11-28 night by the coordinator under the amended section 0)

#### 4.8 FIELD
- [ ] 4.8.1 FIELD is robust to missing data (owner, 2026-11-28 night: "FIELD eventually has to handle a varying
  asset count when we want to move beyond just the 64... but that is years down the road. At this stage we just
  need it robust enough to handle missing data"). The universe stays the 64 (`h5-field/src/profile.rs:4`
  unchanged as its definition); a member with no reading on a day or window (not yet listed, as ETHA before
  2024-07-23; a missing input) is a missing sample: each cross-asset statistic is computed on the members present
  over the window, with the count and roster stated (FD rank 1; AUDIT F03; `panel.rs:104-110`). NOT built: any
  machinery for a universe other than the 64. Wrong against: a member that did not exist is not a missing sample
  of the others. Witnesses (first build): FIELD-SYNC01, RMT01, DIM01 and DEP01 on 2024-07-09 to 07-22 (ETHA not
  yet listed; 10 published days) and to 2025-02-18 (the window still reaching back past ETHA's listing); NOT DEP01
  (its witnesses belong to 4.7.1 and the census's per-asset first date). Roster rule: evidence/phase1-rebuild/4.8/
  SETTLEMENTS.md S1' (a member in a window's roster when it has an observation on every scheduled session of that
  window, the practice of random-matrix studies of returns; no threshold; roster, N and R stated). Proof:
  those sensors publish on those days with the count and roster, and match the 64-member value on a day when all
  64 are present (2026-11-27). DECIDED.
- [ ] 4.8.2 One missing tape removes that member's session, not the member for 190 sessions (FD rank 4;
  `vyreon-cli/src/day.rs:1476-1484`, `intraday.rs:173-177`).
  Witnesses: NONE on the first build (corrected 2026-11-29 from the FIELD drafts: before 2025-09-04 the caches
  hold no quotes for any member, P-23; the TAPE_UNAVAILABLE cells were whole-market replay refusals on
  2025-01-10 and 01-13; no member was ever left out on the 54 quote-era days; the log line is not stored).
  Proof on the frozen D114 panel with one member's session removed. Covers a per-session engine fault too (S4).
- [ ] 4.8.3 What makes a FIELD reading complete: matrix diagonals and SUB01's k3/k5 are NOT APPLICABLE, not
  withheld (FD rank 2; `dep.rs:169-175`, `sub.rs:372-379`). Mostly a counting fix; pairs with 5.3.
- [ ] 4.8.4 SUB01 publishes its computed overlaps with an `admitted` flag, AND forms the trailing lengths
  that exist: today the 250-row check exits before any overlap is computed (FD rank 5; `sub.rs:312-322,
  340-346`). Proof (amended 2026-11-29, settlement S22): SUB01 publishes every computed quantity with `admitted`
  on the canary's days; the failed admission on the frozen D114 cut; one failed comparison absent alone. (cold review #25; corrected 2026-11-28 night by the coordinator under the amended section 0)
- [ ] 4.8.5 Supported-count minimums (51 of 64; 48 per branch) become the count beside the statistic (AUDIT
  F01); OPTBR01 per branch (AUDIT F02). Thin-input assertion required: with one to four nonzero contributors,
  FIELD-XCONC01's `ranked[..5]` must give a partial measurement with its count, not a failure. (cold review #25; corrected 2026-11-28 night by the coordinator under the amended section 0)

#### 4.9 Bars and technicals
- [ ] 4.9.5 A missing bar is a missing sample, not a restart (lens): the history continues across it when the
  gap dates' adjustment is known from the provider's adjustment records (1.2); a statistic over the window uses
  the bars present, count shown (4.7.1). Where the gap's adjustment is not known, the history restarts at the gap
  with BREAK_IN_SERIES (the basis is unknown, which is a change of instrument). `derive/archive.rs:382-396`.
  (cold review #1; corrected 2026-11-28 night by the coordinator under the amended section 0)
- [ ] 4.9.6 `beta_63` on the joint closes present, count stated (FD rank 9; `technical.rs:640-641`). The
  "change against the nearest eligible session" half is a definition change: family review.

#### 4.10 Splits and adjustments: one methodology (SPLIT 5.3; engine E, suite F)
- [ ] 4.10.1 E1 The adjustment record, cumulative factor and contract image; sources = the bar's split ratio
  and the chain only. New module beside `h3-asset/src/occ_split.rs`; `vyreon-cli/src/adjustments.rs`. Proof:
  a day with no record is byte-identical; unit checks on the real slices (AVGO, XLK, EMB, EWJ, ETHA).
- [ ] 4.10.2 F1 The same record read by one Python module; arithmetic independent. Needs 4.10.1.
- [ ] 4.10.3 E3 Histories and derived counts cross every whole split by the factor; VS-L01 crosses (AUDIT
  O10); the ex-date refusals in O02/O04/OIJ01 go. Where: `split.rs`, `h4_o02.rs:204-216`, `h4_o04.rs:107-
  112`, `h4_oij01.rs:92-97`, `h5-derived/src/basis.rs`, `unusual.rs:245-262`. Needs 4.10.1, 4.1.
- [ ] 4.10.4 E4 T against T-5 and the ACT01 cohort through the image map, strike reductions included. Proof:
  changes present on ex+1 to ex+4 for AVGO 2024-07 and on EWJ.
- [ ] 4.10.5 F2, F3 Suite histories, change windows and cohort through F1; the merge check no longer reloads
  sessions. Proof: a check of 2024-09-19 in ordinary time, timed before and after.
- [ ] 4.10.6 E6 Chain discoveries (root first seen, measured strike offset) persisted and served back by
  core, so they outlive the 21-session lookback. Two repositories: `occ.rs:1029-1071, 1121-1248`; CORE
  `core-api/src/adjustments.rs`, `worker.rs:217`. Output must not depend on block order (priority 5,
  deterministic): a block reads only discoveries dated on or before its sessions, and a discovery made by a later
  block is a republish of the earlier days through the existing scoped recompute. Proof: EWJ 2026-01-20 to 06-11
  clears with no hand-written entry, and a cold-start run in both block orders gives identical bodies.
  (cold review #17; corrected 2026-11-28 night by the coordinator under the amended section 0)
- [ ] 4.10.7 E7, F5 Special distributions for the surface from the measured offset, the clearing house's
  figure recorded beside it. `adjustments.rs:171-201`, `pipeline.rs:273-290`. Proof: EWJ 2025-12-16.
- [ ] 4.10.8 E5, F4 Adjusted contracts per OptionMetrics: no conversion, no merge into standard cells;
  flagged special settlement, no IV, counted separately. `quote_overlay.rs:1186-1230, 1665-1817`;
  `close_quotes.rs:1350-1389` becomes a verification record (relax the one-candidate rule at `:1376` there).
  First establish whether converted rows feed the surface today. Medium to large.
- [ ] 4.10.9 E8 The overlay on and after an ex-date: clearance by per-contract evidence only; no book-level
  trigger, no re-keying. `quote_overlay.rs:1101-1243, 1440-1501, 1510-1611, 1821-1965`. Large; last. Note
  XLK 2025-12-05: 74,180 of 584,784 contracts (12.7%) were on rows whose keys were not 2025-12-04's keys, so the
  ex-date book is mixed; the share NOT on image strikes was not measured. (cold review #30; corrected 2026-11-28 night by the coordinator under the amended section 0)
- [ ] 4.10.10 E9 The note beside each reading stored and served (engine bodies; core store and API).
- [ ] 4.10.11 E10 The two hand-kept files become verification fixtures compared beside the product
  (`assets/adjusted-roots.json`, CORE `core-api/data/occ-adjustments.json`, `tools/audit/`).
  Fallback if 4.10.8 to 4.10.10 cannot land before the canary: what remains is stated by its effect on the
  measurements, in the release note and the canary report: open interest and analytics still cleared on a
  confirmed ex-date; adjusted roots still renamed, rescaled and merged into standard cells; the hand-kept files
  still read. (cold review #4; corrected 2026-11-28 night by the coordinator under the amended section 0)

#### 4.11 Speed, values identical (after the correctness lines; each proven on the canary)
- [ ] 4.11.1 Suite: enter the chain cache scope around every chain load outside the history pool (TRI-R 1;
  `chain.py:822-824`, callers in `chain_ctx.py`, `surface/context.py`, `act01.py`). Estimate: slow checks
  from 8-9 h toward 1.5 h.
- [ ] 4.11.2 Suite: option-activity feed ratios once per run (TRI-R 2; `act01.py:557`).
- [ ] 4.11.3 Suite: the report's chain diagnostic while the chain is resident (TRI-R 3).
- [ ] 4.11.4 Suite: TRI-R rows 4 to 11, each small, as time allows.
- [ ] 4.11.5 Engine class A: markers pass only on what the fill wrote (TRI-D 1); intent B's plan in parallel
  (TRI-D 2); `Occ::files` bounded to the lookback (TRI-D 3); FIELD panel inventory hashed once (TRI-D 4).
- [ ] 4.11.6 Engine class B, before the one build: IV-change calendar built once (`iv_change.rs:311`, never
  in `h3-calendar`); one encoding per trace line on read with the canonical check kept (`trace_store.rs`);
  one traversal of the parent trace in IV-profile. Left out: text prefilter, dropping fsync, removing the
  lattice price. Proof: every measurement value in every M0 body identical; receipts differ only in the fields
  that authenticate the changed body (`method_sha256`, `result_content_sha256`; `group_owner_result.rs:201`).
  DECIDED. (cold review #29; corrected 2026-11-28 night by the coordinator under the amended section 0)
- [ ] 4.11.7 `VYREON_M0_THREADS` below 8 as a canary experiment (a setting).
- [ ] 4.11.8 Verify before touching: trimming the 223-session option window (older sessions can fault four
  sensors). Default: unchanged for the rebuild.

#### 4.12 Records
- [ ] 4.12.1 A status line on each of the 61 contradicting decisions (AUDIT section B), the two `## D-405`
  headings fixed, "Rules in force" 16 and 17 resolved.
- [ ] 4.12.2 `docs/SENSORS.md`: each sensor's definition of record as built, with its standard.
- [ ] 4.12.3 `docs/PROVIDER_FAULTS.md`: handling in the present tense only where the code does it.
- [ ] 4.12.5 The twenty rulings under which the reference suite accepts a difference (1.4): each resolved
  to one definition or stated in `docs/SENSORS.md`. Proof: the canary's checks show "ruled definition" only
  for stated definitions.
  Draft resolutions: `~/claude-artifacts/evidence/phase1-rebuild/1.4/reference-rulings-1.4.md` (16 converge, 1
  stated, 3 open). The three open, settled 2026-11-28 night by the coordinator: row 18 (FND01 `equity_to_assets`):
  CONVERGE on total equity including noncontrolling interests, the reference's primary, because the denominator
  is consolidated total assets and a ratio's two terms take one consolidation scope (IAS 1 / IFRS 10
  presentation; the research formula `total_equity / total_assets`); parent-attributable equity stays for
  CAPVAL's price to book, whose numerator is the parent's shares. Row 16 (VS-IVS01 point and bound counts):
  CONVERGE on counting the fit's actual inputs (a count has one answer); whether a Black-76 ask bound belongs on
  an American fit is a method question for the family review, stated in `docs/SENSORS.md` meanwhile. Row 10
  (20-F unit bridge): not a decision but missing evidence; the engine's stricter tag bridge stands and the
  difference is stated until a retained case separates the two (owed, read-only).
- [ ] 4.12.6 Real data only, enforced in code (owner, 2026-11-29: "drift like that seems harmless until youre 2 weeks
  later and 3 agents later and the boundaries again get tested with no memory of the original rule"). Every test
  fixture in the engine and core repositories (and the reference suite) carries a provenance record: either the
  source capture id and sha256 that core holds, or the Intrinio endpoint, symbol, date and fetch time. A check in the
  test suite fails on any fixture without provenance or whose bytes no longer match its recorded hash (so a real
  body edited by hand fails). Done with the audit of tests built under the withdrawn alteration allowance: each such
  fixture replaced by a real case or removed, its line stated "untested until a real day produces it". Proof: the
  check passes on the release branch and fails on one deliberately edited copy of a fixture in a scratch directory
  (never committed). Added by the coordinator (zero cost; the owner's rule made checkable). Also enforces the one IEEE
  754 boundary (owner, 2026-11-29: "an exception for testing the numerics module is sensible and shouldnt accidentally
  get turned into an agent trying to manufacture floating point errors"): any test code outside `h1-numerics` that
  references `f64::NAN`, `f64::INFINITY`, `f64::NEG_INFINITY`, `f64::MIN_POSITIVE`, `f64::EPSILON`-scaled constructed
  values or a literal division by zero fails the check (the reference suite likewise for `float('nan')`, `np.nan`,
  `np.inf`, `math.inf` in its tests). And the TEST rules (AGENTS.md, owner 2026-11-29: "2200 tests is absurd"): the
  check fails a new test without a one-line origin (witness, failure, or IEEE 754 conformance in h1-numerics) and flags
  new byte-pin or digest tests; a census of the existing tests (engine about 1,930, core about 300, plus the reference
  suite) tags each with its origin, DELETES those whose origin is a superseded decision or a retired rule, and DELETES those
  that cannot be traced to a real reason (owner, 2026-11-29: "a test that cannot be traced to a real reason should be
  removed"); tracing means looking (the test's commit message and decision entry, the real day it reads), and a test
  whose real reason is found in that search is kept with its origin written in.
  Proof: the census table (each test, origin, kept or deleted, why) and the count before and after.
- [ ] 4.12.8 One numerical-domain policy in code (owner, 2026-11-29: "we need to be able to handle numerical stability
  questions such as floating point error, denominators of zero, and infinite/quasi infinity (like 10^13 lol) in the
  sensor definitions themselves"). Shared functions in `h1-numerics`, used by every sensor for: division (a denominator
  below the floating-point resolution of its operands, a small multiple of machine epsilon times their magnitude, is
  zero: UNDEFINED ON THE DAY with the reason); differences of nearly equal values (a result below the operands'
  resolution is zero); non-finite results (inf, NaN, overflow: never published, UNDEFINED with the operation named);
  log and sqrt of non-positive inputs (UNDEFINED with the reason); long sums (compensated summation). A result that is
  large but resolvable is real and publishes: the policy separates "the instrument cannot resolve this" from "the market
  did something extreme". Basis: IEEE 754 and the standard numerical-analysis treatment of rounding and cancellation
  (Higham, Accuracy and Stability of Numerical Algorithms; from memory, cited when read). Nothing fitted to market data.
  First user: 4.7.3's correction (TIP 2024-07-11, real history). Then every ad-hoc zero test, epsilon or relative
  threshold in the sensor code paths is replaced by these functions; the guard census (4.12.7) checks that every
  "arithmetically undefined" goes through them; each sensor's definition of record (4.12.2) states its undefined
  cases in these terms. The reference suite applies the same policy, independently written. Proof: TIP's z undefined
  with the reason on its real history; a grep finds no ad-hoc epsilon or relative threshold left in the sensor paths;
  the census rows for "arithmetically undefined" all cite the shared functions. Added by the coordinator.
  Integration (owner, 2026-11-29: "IEE 754 is an excellent standard to adopt"; "we r going to need to ensure each
  sensor uses the same standard"): (1) one publication gate enforced by the type system: a value enters a body only
  through a constructor that publishes a finite value and turns NaN, infinity or overflow into UNDEFINED ON THE DAY
  naming the operation, so no sensor can publish a raw float; (2) resolution-aware zero from IEEE 754's
  correctly-rounded operations: a denominator or spread is zero below k x machine epsilon x its operands' magnitude,
  k set from the computation's length, never tuned on data; (3) the standard's sharp edges handled once: -0
  canonicalised to +0 at publication, ordering by IEEE 754's total order (`total_cmp`), compensated summation,
  shortest round-trip decimal output, no reordered or fused arithmetic changing results across machines; (4) every
  sensor adopts it (ad-hoc epsilons and thresholds replaced; 4.12.7 verifies none remain); the reference suite applies
  the same policy in numpy independently. Tests: NO boundary (owner, 2026-11-29: "we should use cases such as wherever the
  robust z was 10^13 to test"): each IEEE 754 edge is tested on the real case where it occurred (TIP 2024-07-11's
  sub-resolution spread; PATH-L03-L07's zero-over-zero continuation ratios; the engine's recorded real -0.0; members
  pinned at a bound for zero variance); an edge no real case shows (a true overflow, a subnormal, a NaN from a malformed input) is tested under
  AGENTS.md's one IEEE 754 conformance boundary: only in `h1-numerics`' own tests, only the standard's special
  values and the constants that produce them, never a sensor's input (owner, 2026-11-29: "for ensuring we match iee
  like we r going to have to use fake data for tests that dont show up in real data").
- [ ] 4.12.7 The guard census before the release (owner, 2026-11-29: the old decisions and gates "are not
  authoritative anymore, the point of this is to remove most or all of them and to get the numerical definitions for
  the sensors stable enough to run reliably without them (and ideally be able to publish every day that the provider
  provides something)"). On the merged release line: list every withholding reason the engine can emit (grep every
  reason code and WithholdReason variant), each with where it fires; classify each against the three grounds (absent;
  stamped for another day or instrument; arithmetically undefined, including conditional roles 6.0 (h)). Anything else
  is a fix before the canary, by the lens. Output: a table with every reason, its sites, its ground or its fix, and the
  first build's count where the tally has one. Proof: the table is complete against the grep and every row has a ground
  or a fix commit.
- [ ] 4.12.4 The shape of a recorded observation. BUILT 2026-11-28 night (engine `eng-s5` D-570, core `core-s11`
  C-104; evidence `~/claude-artifacts/evidence/phase1-rebuild/4.12.4/`); not verified on a real day. DECIDED (owner, 2026-11-28: "i agree with recorded
  observations following conventions, this is a big observability upgrade"). (a) The figures a check measured
  are roles marked as observations (as D-569 did: tape count, official, ratio): outside coverage and the
  unusualness score. (b) Each value role carries `qualifiers`, a list of codes, empty for most. (c) The states
  do not grow: published, absent with a reason, not applicable with a reason; no "suspect". Vocabulary (a new
  code needs a reason these cannot express): LOWER_BOUND, UPPER_BOUND, PARTIAL_SAMPLE, DIFFERS_FROM_REFERENCE,
  THIN_INPUT, BELOW_75_COMPLETE, BREAK_IN_SERIES, AS_CAPTURED, ADJUSTMENT_IN_WINDOW, SPECIAL_SETTLEMENT,
  PROVIDER_BASIS. Convention followed: a value with status codes and the test's figures beside it (SDMX
  observation status; sensor-network qualifier flags; from memory: cite when built). A format change through
  engine, core, API and suite: built FIRST, every later line writes into it. No code besides BELOW_75_COMPLETE
  keeps a value out of coverage (DECIDED).

### 5. Core
- [ ] 5.1 Release `core-s7` to `core-s10` (3.2) through the gate.
- [ ] 5.2 The tally of recorded observations (reads 4.12.4), beside the withheld tally.
- [ ] 5.3 Scorecard: day-local and history layers; NOT APPLICABLE out of the count; the digest line names
  the 95% gate; the went-dark alert quiet during a backfill of history.
- [ ] 5.4 Reference check as its own queued job after the base build: the sample of about 100 days (60
  random across months plus every unusual day), the in-block check off, every nightly day checked. Establish
  first whether the standalone job recomputes the day or only downloads (recorded: about four node-hours).
- [ ] 5.5 Store and serve discovered option adjustments (pairs with 4.10.6).
- [ ] 5.6 The spend line's rate fixed; the canary's cost reported per day.
- [ ] 5.7 The canary as a job: one command that runs a named set of days on a build and prints the scorecard
  against the last good build (AGENTS.md "Canary"; today it is done by hand).

- [ ] 5.8 The automatic take-down of a published base without a day-local revision
  (`core-db/src/publish.rs:1573-1600`) is removed: the base stays published, marked
  incomplete, the second part queued again. DECIDED (2.10c).
- [ ] 5.9 A day published with a large missing share is alerted and queued for a retry, so 4.0.1 loses
  nothing by publishing.
- [ ] 5.10 A parked day (input-plan refusal, C-075, `work.rs:1580-1630`) gets an automatic retry; a persistent
  one-asset gap faults that asset, not the day. 2024-07-23 is NOT the witness: D-463 found ETHA's cohort already
  contained there, and the day failed on a provider 429 for SPY's dividends (transient). Proof: a day with a
  persistent one-asset gap, to be named from the first build, publishes its other 63. (cold review #28; corrected 2026-11-28 night by the coordinator under the amended section 0)
- [ ] 5.11 Owner-facing numbers: "% of readings measured" counts whole-slot faults only
  (`progress.rs:764-767`) and the digest filters every reason containing INSUFFICIENT or HISTORY
  (`runview.rs:331`): both replaced by the scorecard's count (5.3).
- [ ] 5.12 Core's log: C-100 to C-103 reach `main` with 5.1; status lines on about 14 supersessions; the
  manifest's values match the log (ceiling 1,800 against 1,900; C-099's 30); decided-not-built marked
  (C-009, C-018, C-014b, C-060). The two whole-day refusals in core (a non-finite scalar,
  `publish.rs:1202-1207`; the 256 MiB entry limit) recorded as open, unchanged.

- [ ] 5.13 Observability gap (owner, 2026-11-28): how often bins are missing. Core reads the per-bin
  presence the engine records (4.2.4b) and reports, per day and per asset, bins present of bins scheduled and
  the capture ratio; a line in the daily digest; an alert to the alert channel when a day's missing-bin share
  or capture ratio departs from that asset's own recent record (no fixed number: by its own history). Proof:
  the digest line on a canary day with a known late-starting file.

- [ ] 5.14 State files overwritten in place, records appended (owner, 2026-11-29: "i think thats worth recording as a
  part of the plan", on the coordinator's measurement: this file is 2,159 lines, 211 KB, about 53k tokens read at
  every resume, and holds three things at once: the plan lines, an appended amendment log, and a 640-line record of
  the first build). The rule: a STATE file (this file, "Rules in force", status lines, a fault's handling) says only
  what is true now and is overwritten in place, git holding the history; a RECORD file (DECISIONS entries, the
  amendment log, the evidence folders) is append-only, looked up by id and never read whole at resume (the
  architecture-decision-record convention: an entry is superseded, not edited); no file is both. Done here, before the
  owner packs up and only after both running agents have reported (they cite line numbers): tag
  `milestones-<date>`; move the amendment log to `docs/plan-amendments.md` (its own file, so the trail reads without
  git; section 0 then names that file as the only way a line changes) and the first-build record to
  `docs/history/first-build-2026-11.md`; this file keeps Terms, section 0, the plan lines as they now stand, decisions
  waiting, standing rulings, machines and money, under a budget of about 400 lines. A prune commit deletes or moves
  only; it never also edits a line, so `git diff` shows exactly what left. AGENTS.md "Working memory" gains the
  two-kinds rule and the budget. Proof: the file under the budget; every plan line id present before and after
  (`tools/plan/evidence-status` lists the same ids and states); the tag named.

### 6. Canary and gate
- [ ] 6.1 Choose two sets from the first build's days, named before the run: REPRESENTATIVE, about 24 days
  drawn at random within its twelve date ranges (the gate is read on these); EDGE, about 12 days chosen on
  purpose: a split week (AVGO 2024-07-15, XLE 2025-12-05), EWJ 2025-12-16, EMB 2024-12-30 (ETHA 2026-10-06 was
  never published by the first build, so it is proven on its frozen chain in 4.10, not in this comparison; cold
  review #22),
  the INDPRO rebase capture, a slow-era check date (2024-09-19), a thin-chain cluster (EMB, UUP, DBA).
- [ ] 6.2 One release of the engine and core branches; audits (Codex and Gemini, read-only) on what it
  touched; every verified finding fixed; the decided-not-built sweep.
- [ ] 6.3 Run the canary on one node, then the rest.
- [ ] 6.0 The census definitions, fixed BEFORE the canary runs and enforced by the scorecard's code, not by
  labels chosen afterwards (outside review). Each reading is exactly one of: PUBLISHED; ABSENT (applicable,
  an input missing): counts against coverage; UNDEFINED ON THE DAY (applicable, arithmetically undefined on
  that day's data, such as a zero denominator): counts against coverage and is shown in its own column, so a
  definition that is often undefined shows as one; ENGINE FAULT (inputs complete, the computation failed): counts
  against coverage, in its own column, never presented as a provider gap (cold review #18); NOT APPLICABLE (the sensor or role cannot exist for that
  asset, by a declared table of facts outside the day's computation: no fundamentals for a fund, no second
  expiry listed): outside the count; BEFORE DATA BEGINS (a declared first date per sensor AND per asset where
  the asset's own data starts later, written down before the canary: options on IBIT from 2024-11-19, on ETHA
  from 2025-04-11, from core's option-listing table; cold review #19): outside the count. The two tables (applicability, first dates) are committed with the
  assertions. This supersedes the draft's "NOT APPLICABLE" for a zero denominator (2.8, 1.6): PATH-L03-L07's
  continuation ratio is UNDEFINED ON THE DAY and stays in the count until its definition is examined.
  How the census is applied (2026-11-28 night, the coordinator, from the draft tables in
  `~/claude-artifacts/evidence/phase1-rebuild/6.0/` and their eight questions; each by the rule named):
  (a) ENGINE FAULT includes PARENT_ENGINE_FAULT, attributed to the failed parent (arithmetic: one cause).
  (b) First dates are declared per sensor, per role where dependencies differ, and per asset where its data
  starts later; each keeps the raw source date, the lookback and the first eligible session apart (fact).
  (c) A complete reading is judged on the roles a reader is served, by the engine's declared visibility; private
  roles are reported in their own column (intent: published to the database is not published to readers). A
  reading with several causes counts once against coverage and appears in each cause's column.
  (d) NOT APPLICABLE needs a dated outside fact: a missing second expiry or an unlisted grid cell is
  NOT APPLICABLE only by the listing table; a listed contract with a missing input is ABSENT; an engine
  NOT_APPLICABLE derived from the day's own data is reclassified (SAI-G01 native cells, VS-O01 gap cells).
  (e) M0-FIELD-ANALYTICS is a partition by carry branch: an asset is counted on its own branch's cell only
  (arithmetic: a member belongs to one part).
  (f) A concept the filer did not report (CDD-FND01 NOT_REPORTED_BY_FILER) is ABSENT, not NOT APPLICABLE: the
  input did not arrive. Filing regimes are outside facts: quarterly-only roles are NOT APPLICABLE for an issuer
  that files annually (SEC Form 20-F), with effective spans in the table; an FPI's earnings release is a 6-K,
  not an 8-K (line 4.6.6). Insider roles for foreign private issuers stay counted until the 2026 rule's dates
  are verified (owed, line 4.6.7).
  (g) The print boundary is the declared first capture, 2026-10-23 (`0004_universe.sql`); company and model
  first inputs marked MISSING in Table B are established from the canary's downloads.
  (h) Conditional roles (decided by the owner):
  (h) Conditional roles. Some roles exist only when another role's condition holds: a share of a set that can be
  empty (DLM-UNUSUAL-CONTRACTS shares when nothing is flagged; 14 SAI-ACT01 shares with no qualifying trades),
  the date of the latest event when none fell in the window (CDD-EVENTS01's split anchor), a continuation ratio
  when the prior change is zero (PATH-L03-L07, 2,073 + 354 readings; by the spec "emit local null"). The
  measurement in each case is the condition role (the count is 0; no event; no prior move), published. Draft
  rule: a conditional role is required for a complete reading only when its condition holds, and the times it
  did not hold are reported in their own column. Recommended, because the cause is established and the quantity
  is not computable by definition. Against it: the outside review warned that a label must not make the
  scorecard pass; the column is the answer to that. DECIDED (owner, 2026-11-28 night: "i would agree that it
  doesnt count"): a conditional role is outside the completeness count when its condition does not hold, and
  those days are reported in their own column.
- [ ] 6.4 Scorecard by 6.0 on the day's own readings of every sensor, every asset, from the declared first
  date. Gate: 95% (raised from 90% by the owner, 2026-11-29), read on the REPRESENTATIVE days of 6.1; the edge days are reported separately (they answer
  "does it behave", not "how often"). History-layer readings cannot be measured from scattered canary days (a
  252-session statistic needs 252 contiguous sessions), so the same 95% bar is read on the history layer at
  8.4, after the history pass, and is a stop point before Reporter (9.2). A miss is reported with its reason;
  the bar is not moved quietly. (cold review #11; corrected 2026-11-28 night by the coordinator under the amended section 0)
- [ ] 6.5 Day by day against the first build: every value that changed is explained by a line above; nothing
  else moved.
- [ ] 6.6 Reference check on every canary day; time, memory and cost per day measured; disagreements
  compared with line 1.4.
- [ ] 6.7 Report to the owner: coverage, what moved, cost per day, the estimate for the full build. The
  owner decides to proceed and sets the ceiling (2.10).

### 7. Clear what the build replaces
- [ ] 7.1 Preview: exactly which builds, revisions and gigabytes go (2026-11-28: 26 builds, 452 revisions,
  32 GB of 246 GB). Keep the nightly captures, archived perishables, tape caches and run records.
- [ ] 7.2 The owner's word on the preview, then delete. No backup of the replaced builds (2.21). Check
  first that nothing in the keep list lives only inside what is deleted.

### 8. The build
- [ ] 8.1 Ramp through core only: one real day on one node, then what the request budget allows.
- [ ] 8.2 Base layer, about 600 days. Science frozen; only blocker and operations fixes ship.
- [ ] 8.3 Reference sample as queued jobs when the base build completes (5.4); the history-derived pass
  alongside (it reads only the database).
- [ ] 8.4 Coverage statistics on the history layer, same census (6.0), same 95% bar: the history gate (6.4).
  A miss stops before Reporter, with its reason.

### 9. After
- [ ] 9.1 Family review on the built database (step 3b): the lines marked "family review" above, the
  recorded observations' frequencies, what readers are shown.
- [ ] 9.1b Code reduction pass (owner, 2026-11-29: "as systems change over time ... they start to drag around a lot of
  technical debt ... our system has only had 1 or 2 code reduction passes. Perhaps after the canary we schedule
  something of the sort?"). Every rule, function and pathway must trace to a current reason; what does not is
  removed: dead code, duplicate pathways, leftovers of retired rules and decisions, the Python-era structure the
  product intent says not to preserve. Slot: after phase 1 is built (science is frozen during production; the built
  database is the oracle), unless the canary shows debt blocking, when it moves before the full build with the canary
  days as the oracle. SLOT CONFIRMED after phase 1 (owner, 2026-11-29: "after phase 1 is fine because we will have a
  database as an oracle and can be rather extreme. Thats a good use of time while im in the field as its a project
  that can just be mulled on"): with the whole built database as the oracle, the pass may be aggressive. Proof: every reading identical on the oracle days, and
  the line count and test count before and after. Before the canary, the guard census (4.12.7), the test census
  (4.12.6) and the numerics policy (4.12.8) already remove the debt that bears on correctness.
- [ ] 9.1c The same split in the engine and the rest (5.14's rule): the engine's `docs/DECISIONS.md` is 22,077 lines
  (2.0 MB, about 500k tokens, beyond any session's reading); its "Rules in force" moves to its own state file and the
  entries stay an append-only record; core's DECISIONS (4,095 lines) the same; memories and AGENTS.md pruned (AGENTS.md
  "Prune": after phase 1). Proof: every rule in force traced to its entry; sizes before and after.
- [ ] 9.2 Reporter on core's API; then the reader-facing work (citable free reports; the paid page).

### 9b. Standing answers from the owner (2026-11-28)
- The pilot date (issue 1 on 2027-01-10) does not reorder the plan: "worst case scenario i refund the pilot
  guy".
- The switch between the database and readers is the completion of everything and the reports going live;
  no separate mechanism is built before then.
- The build's length is "enough days such that the longest lookback sensors are set in stone before we
  publish": the longest NESTED chain of lookbacks plus the days to be published. Not the largest single
  window: C-060 traces 252 sessions of flag-line inputs, 63 more for their z-scores, 29 more for their moving
  averages, then a separate 252-session weekly baseline. The count of about 600 is re-derived from that chain in
  6.7, not assumed (cold review #12).
- The spend ceiling: to be determined after the canary.

### 10. Not established (do not treat as fact)
- What FIELD's 16 minutes are; the cause of the provider's 429 bursts; the cause of one memory refusal.
- Whether the split walk and one dear chain pass are the whole of the suite's slow era (about 65 minutes
  unexplained on the two worst days).
- What Intrinio's daily volume contains.
- That the replay's quote conditions 0, 3 and 4 are exactly the SIP's NBBO appendage (4.2.8 rests on the data, not on
  the provider's documentation; a question for Intrinio, not a fault).
- Every time and cost estimate in this file.

### Amendment log (the only way a line above changes)
- 2026-11-28: section 4.0 and lines 5.8 to 5.12 added from the last decision-log reading (owner: "we do need
  to incorporate what the last agent found"). 2.10b and 2.11 decided by the owner. The baseline and evidence
  rules added to section 0 (owner, relaying an outside review: "preserve this plan as a fixed acceptance
  baseline and require machine-captured evidence for each VERIFIED claim").
- 2026-11-28: 2A answered by the owner: 2.3, 2.6, 2.7, 2.9 decided (2.9 against the draft: an unbid contract
  stays withheld); 2.4 and 2.5 to a tape review (new line 1.5); 2.8's form decided, its zero denominators to a
  zero and NaN review (new line 1.6); 4.6.5 now waits on 1.6.
- 2026-11-28: the treatment of the tape decided by the owner (new 1.5a); line 4.2.4b added for it.
- 2026-11-28: 2.3 settled in five points by the owner; line 5.13 added (missing bins as an observability gap).
  Core `AGENTS.md` priority 2: market-structure knowledge counts as an established standard, cited.
- 2026-11-28: 1.1b, 1.4a and the first case of 1.6 done read-only; 7.2 and 2.21 no longer need a backup;
  section 9b added (the owner's answers on the pilot date, the reader switch, the build's length, spend).
- 2026-11-28: from the owner's outside review of the draft: assertions written and read before implementation
  (section 0); temporal and capture completeness kept apart, bounds given a direction (2.3); the census
  definitions fixed before the canary and a zero denominator counted, not relabelled (6.0, 1.6); the canary
  split into representative and edge days (6.1, 6.4). 4.12.4 decided by the owner, with UPPER_BOUND and
  PARTIAL_SAMPLE added to the vocabulary.
- 2026-11-28: section 2B's defaults and recommendations adopted by the owner; line 4.2.8 added (locked or
  crossed book); 5.8 decided.
- 2026-11-28: completeness checks 1.2a, 1.4b and the rest of 1.6 done read-only; line 4.4.8 added from 1.4b.
  Still owed before building: 1.2 (the `factor` check), 1.3, 1.4 (the 152,642 ruled differences), 1.5.
- 2026-11-28: read-only checks 1.3 and the PATH design read done; 1.2 moved to the canary (no bars in core's
  archive); 1.4 scoped to twenty rulings, line 4.12.5 added.
- 2026-11-28 (evening): three lines amended from the cold review of the plan (Codex, read-only,
  `~/claude-artifacts/evidence/phase1-rebuild/plan-cold-review/plan-cold-review.md` rows 2, 3, 27, each checked
  against its source by the coordinator). 2.9: the code already publishes 0 for an offered, unbid contract
  beyond the last bid; it now carries `LOWER_BOUND` (owner: "the recommendation for 2.9 makes sense. Im trying
  to lean towards "publish with flags" over the decisions' current bias towards "not publish""; the earlier
  answer, kept for the record: "a zero count is something to withhold, at least thats how i do it on my gamma
  data"). 4.4.6: the zero-residual-yield interim struck, replaced by IV over the quotes' forward bounds with the
  wider uncertainty stated (owner: "for 1) agree"). 4.1.4: widened to `undated_adjustment=`, the 1% gate's
  withholding replaced by the unknown share recorded, because its EWJ proof day fails on that marker, not on
  `ex_date_unknown=` (owner: "for 2) agree"). The owner's general direction, same exchange: "for decisions im
  coming at this with the lens of an instrumentation engineer. Established standards n measurements, then
  product intent, as a heirarchy for deciding. The old decisions are not authoritative we are trying to
  address problems caused directly by them."
- 2026-11-28 (night): the cold review's other 27 rows settled by the coordinator under section 0 as amended the
  same hour (the owner: "the whole point of doing this was for me to stop making random human led decisions. We
  are attempting to be instrument engineers, building instrumentation/sensors"). Corrections of fact, citation or
  proof (rows 1, 4, 12, 13, 17, 18, 19, 20, 22, 23, 24, 25, 26, 28, 29, 30): lines 1.2, 4.9.5, 4.10.6, 4.10.9,
  4.10.11, 4.5.3, 4.6.1, 4.7.1, 4.8.4, 4.8.5, 4.4.8, 4.11.6, 5.10, 6.0, 6.1, 9b, 4.2.2. Settled by the lens or a
  standard (rows 5, 6, 7, 8, 10, 14, 15, 21): 4.3.3, 4.2.7, 4.6.2, 4.4.7, 2.7, 4.7.3, 1.5a point 6, Terms and 2.20.
  The three first brought to the owner, now settled the same way: row 9 (2.13: one expiry within 21-45 days
  publishes scaled to 30 days with THIN_INPUT, by priority 1 and the Cboe convention; reverses the earlier
  "stay undefined"), row 11 (6.4, 8.4: the canary gates the day's own readings; the history layer is gated at
  8.4 by arithmetic, since a scattered sample cannot measure a 252-session statistic), row 16 (4.2.8: no tape
  recapture, the zero-cost option; old caches keep their close, stated; the new reader is a break). Source:
  `~/claude-artifacts/evidence/phase1-rebuild/plan-cold-review/plan-cold-review.md`; four rows (9, 14, 29, 7)
  re-read against the code by the coordinator.
- 2026-11-28 (night): the census tables' eight questions and the three open rulings settled by the coordinator
  (6.0 (a)-(g), 4.12.5, new lines 4.6.6 and 4.6.7), by arithmetic, outside facts (SEC filing regimes, the listing
  table) and the intent; one question left for the owner, 6.0 (h).
- 2026-11-28 (night): 4.8.1 scoped by the owner to missing data within the 64, not a varying universe; FIELD
  witnesses named for 4.8.1 and 4.8.2.
- 2026-11-28 (night): 4.12.4's assertion returned by its second reader (Codex, 19 findings; the coordinator
  re-read findings 1, 2, 3, 5, 6 against `eng-s4`: all hold) and rewritten as v2
  (`~/claude-artifacts/evidence/phase1-rebuild/4.12.4/assertion.md`). By the lens (1.5a point 2), D-569's
  figures become observations and NO qualifier attaches to a D-569 value: the tape-to-official ratio compares
  populations of different scope (474 of 762 historical discrepancies were ABOVE official), so it is a
  calibration reading, not a bound; LOWER_BOUND first appears where arithmetic establishes it (4.2.5). Stored
  bodies omit an empty `qualifiers`; served roles always carry the list. Core's census skips observation roles.
- 2026-11-28 (night): 4.12.4's assertion v2 re-read (round two: 2 applied, 17 partly, six new problems); v3 applies
  all six (no uniqueness rule, since it would withhold; a delivered official zero is published as 0 with the ratio
  conditional, the adapter's zero filter removed; the check on all three publication paths; per-route payloads;
  an exact comparison predicate; DLM coverage waits on 5.3). The coordinator closed the review at v3: the other
  "partly" items concern producers this step does not change (each gains `qualifiers` in the line that first gives
  it one, with its own assertion). Implementation starts on engine branch `eng-s5` from `eng-s4`.
- 2026-11-28 (night): 4.12.4 BUILT by an implementation agent against assertion v3 and checked by the coordinator
  (commits pushed; B1 and B3 re-run: pass). Two gaps it reported: (1) A2's control was impossible because
  `unusual.rs` still excluded D-569's six roles by name; the coordinator retired that rule (priority 4: the
  OBSERVATION visibility now does it), added the control to the B7 test and pointed D-569's test at the
  visibility (03c2645d, b361bd0b, d912fac1; h5-derived 69 tests pass). (2) B5's base-export containment is tested
  through `check_export`, not a whole `export_one` run: HYPOTHESIS that the containment path runs end to end,
  shown at the canary. Seen once by the agent and not yet compared on `eng-s4`: `vyreon-cli` `local_progress`
  failed 2 of 5 runs (a timing test in untouched code).
- 2026-11-29: FIELD's five assertions drafted (`evidence/phase1-rebuild/4.8/`, an agent; read-only SELECTs on the
  first build; its check script fails every "after" file on the first build's bodies). Its eleven OPEN items settled
  by the coordinator in `4.8/SETTLEMENTS.md`: one roster rule from 4.8.1's own text (a member in the roster when
  listed on every session of the window; complete cases over rows, Little and Rubin; no coverage threshold, the 75%
  being D-404's replaced floor), witnesses corrected for 4.8.1 and 4.8.2, engine faults and the raw-cell case in,
  member-state arrays as observations, THIN_INPUT below 51, the census start of quote-reading intraday FIELD at
  2025-09-04, and the canary to keep FIELD's panels (5.7) with six more edge days (6.1).
- 2026-11-29: FIELD's second reader returned the drafts. Its decisive finding: S1 gives zero complete rows when a
  listed member has no data in the window, so one member blanks the matrix. S1 replaced by S1' (members observed
  on every session of the window, the random-matrix literature's practice; no threshold) with S10-S15 (a failed
  null or comparison never discards its measurement; 4.8.2 waits for a frozen intraday panel from the first canary
  day; census first dates for quote-reading intraday FIELD; stricter checks; core census traversal). Drafts sent
  back to their author for re-derivation.
- 2026-11-29: FIELD's assertions re-derived as v2 under S1' (author's self-test 58 of 58 on real first-build bodies;
  an unchanged body fails every line). Its nine OPEN items settled as S16-S23 (a session no member recorded is out
  of the rows, not every member's gap; a not-listed cell is before data begins; the canary keeps commands, build
  ids and input digests and runs the old binaries on the same inputs; S1' governs faulted sessions in windowed
  matrices; a zero-median row is undefined, not substituted; 4.8.4's proof amended). Second reader, round two.
- 2026-11-29: FIELD's round-two reader returned v2 with eight blocking problems, nearly all in the drafts' checker and
  expected values (e.g. the outage controls still charged every member a miss, against S16; M0's value arrays marked
  observations, against S21; a substituted zero-median scale, against S22). Settled S24-S27 (an all-sessions outage
  gives undefined matrices; a constant member leaves the roster; full-day membership uses D-085's return; the review
  closes at the author's v3, with the canary as the arbiter of expected values). Author revising.
- 2026-11-28 22:00 MT: FIELD's assertions at v3 (all eight round-two problems and S24-S26 applied; the author's
  self-test 84 checks on the first build's stored bodies; checksums verified by the coordinator). Review closed (S27);
  S28 (a zero scale inside RMT01's null is moot under S25, else an engine fault of that null) and S29 (witness lists;
  B0 is `eng-s5`). Next: implementation of 4.8.1, 4.8.3, 4.8.4, 4.8.5 by a separate agent; 4.8.2 waits for F1.
- 2026-11-29 morning: 4.8.1, 4.8.3, 4.8.4, 4.8.5 BUILT on engine `eng-s6` (D-571; 11 commits from `eng-s5`) and core
  `core-s12` (C-105), checked by the coordinator (pushed; `cargo test -p h5-field` all pass; self-test 84 of 84). NOT
  yet built: the reference suite's FIELD mirror (the canary would otherwise show the suite disagreeing). Settled S30
  (method labels bumped, since values change by design), S31 (`minimum_eligible` changes with 4.7.1, one rule), S32
  (full-day FIELD before 2023-05-24 is before data begins). Sent back to the implementer: the label bump and the
  suite mirror. Seen by the implementer, predating this work: core `work.rs`
  `the_progress_channel_says_what_moved_every_half_hour` fails with its changes stashed.
- 2026-11-29 morning: S30's label bump (`H5-FIELD@4`, `H5-FIELD-OPTIONS@4`) and the reference suite's FIELD mirror
  built on `eng-s6` (2e772625..cc4341cc; core `SENSORS.md` b4ce8c2); the suite agrees with the build on the frozen D114
  cases and the 2025-12-10 exports (29 of 29; stored outputs' hashes verified by the coordinator). Not met: 4.8.1 B9's
  singular-W21 spectrum (no output carries it); full-day paths wait for F1. Next: line 4.7 (history minimums).
- 2026-11-29: 4.7's assertions drafted (`evidence/phase1-rebuild/4.7.*`; 94 references to the floor in 42 files grouped
  into 16 statistics, each with its arithmetic minimum; self-test 156 checks). Its twelve OPEN items settled in
  `4.7/SETTLEMENTS.md` H1-H12: one "not yet observed" rule for store start, listing and genuine breaks; S30's bumps
  apply; EVC01 and FND01 gain `qualifiers`; STEP_HISTORY ADDED to 4.7.3 (a positive-scale z publishes, AUDIT H14);
  `scale_63` on every z; canary EDGE adds 2024-09-18 and 2025-12-10; census: nothing eligible with no earlier
  observed session is before data begins, else absent. Second reader running.
- 2026-11-29: 4.7's second reader returned the drafts (fourteen blocking findings, mostly checks that accept a wrong
  value the self-test itself supplies). Settled H13-H17: a zero-variance correlation is undefined; 4.8 governs FIELD's
  rows and roster; each statistic has its own support (a percentile publishes where the z beside it is undefined);
  H6 binding in the checker; every expected value from an independent oracle on frozen inputs. Review closes at v3.
- 2026-11-29: 4.7 at v2 (self-test 182 checks; every expected value from an independent oracle on frozen inputs; the
  generator reproduces all 301 published level percentiles and means and EVC01 on GLD 2026-10-28 bit for bit). H18:
  the census's first two-prior percentile date corrected to 2024-07-10 (one eligible prior). H19: the canary keeps
  EVC01's prior caches and FIELD's panels. A real consequence of the lens, noted for the family review: once two-value
  histories are scored, near-zero scales give enormous z (TIP 2024-07-11 `DLM-TECHNICAL/stochastic_k`: scale 1.05e-14,
  z 5.1e13); it publishes as measured with its scale recorded beside it. Round-two reader running; v3 closes.
- 2026-11-29: 4.7's round-two reader returned v2 (four new blocking problems, mostly expectations and runnable inputs;
  three of v1's fourteen fully applied, the rest partly). Settled H20 (DEP01's pairwise minimum is 4.7.1's; every pair
  metric against the oracle), H21 (one label bump per owner per release), H22 (an empty history's count is 0; IBIT
  before its options began is before data begins; the 75% label exactly below ceil(0.75 x expected)). Author's v3
  closes the review.
- 2026-11-29 morning (owner: "can you work through the established plan at full pace?"): the coordinator's pacing
  (engineering, no change to any requirement): lines are drafted in parallel while one group is implemented (at most
  three agents; one cargo process at a time, since only implementers compile); ONE second-reader round per group
  from here (the author applies it, then implementation; the canary arbitrates expected values, as S27). A shared
  drafting brief carries the earlier rounds' lessons (`evidence/phase1-rebuild/_scopes/DRAFTING-BRIEF.md`). Drafting
  now: 4.6 (company and macro) and 4.2 with 4.5.1-4.5.2 (tape and certificates); 4.7 at v3.
- 2026-11-29: the working method changed by the owner (section 0): code each line directly with a committed witness
  note first and evidence after; independent checks at the release audit and the canary. 4.7's v3 is in (self-test
  218 checks); its implementation starts on engine `eng-s7` and core `core-s13` (from `eng-s6`, `core-s12`).
- 2026-11-29: 4.2 and 4.5.1-4.5.2 drafted (`evidence/phase1-rebuild/4.2/`: ten lines; an oracle reproducing 7,041
  first-build tape values bit for bit and 364 of 364 gate-2 verdicts; 4.2.6 verified now: all 2,294 one-sided UQTR
  readings lack a two-sided close; no reading reaches the READ@1 gate). Settled T1-T11 in `4.2/SETTLEMENTS.md`: a bin
  with messages is present; no qualifier where tape and official close differ (two definitions); no new qualifier
  code for locked or crossed closes (the spread's sign states it; 4.2.8 corrected); the option-activity feed ratios
  are observations with no 0.95 label (T6); 4.5.2 is undefined on the day; four canary edge days added.
- 2026-11-29: 4.6 drafted (`evidence/phase1-rebuild/4.6/`: oracle from core's kept captures reproduces all 573
  published macro values bit for bit; INDPRO's reference year derived from the observations: 2017, then 2022). Settled
  C1-C13 in `4.6/SETTLEMENTS.md`. Corrections of fact: the old-base INDPRO witness is capture 317 (4.6.1 amended);
  AUDIT C13 was wrong, the provider does return expected earnings for past windows (984 dates on 69 days become
  ABSENT under 4.6.2). Four provider faults recorded, not reported: P-35 BABA shares a factor of ten low, P-36 TSLA's
  zero revenue row, P-37 every BABA 6-K flagged as earnings, P-38 TSM's `twd`.
- 2026-11-29: provider reports go as ONE combined report (owner: "compile anything you have for intrinio and then when
  our implementation is complete and the canary is launched we can submit it as one bug report, rather than a spread
  of them"). Draft, regenerated from `docs/PROVIDER_FAULTS.md` by `tools/provider/compile-report`:
  `~/claude-artifacts/provider-report/intrinio-report-draft.md` (and .docx): 12 unreported
  faults (P-24, P-26..P-38). Before sending: each item re-checked, the two marked TO VERIFY confirmed or dropped, the
  evidence text cleaned of internal references, and the exact text approved by the owner. New faults are added to it
  as they are found.
- 2026-11-29: 4.7.1-4.7.3 BUILT on engine `eng-s7` (D-572, cc4341cc..da74f4dc) and core `core-s13` (C-106, a read-only
  `history-census` command), checked by the coordinator (pushed; evidence hashes verify; h5-derived's tests pass).
  Labels bumped once per changed owner (H21). Not yet built: 4.7.2 for the four option owners' CAP126 spans (sent back);
  4.7.1 B7 waits for F1. Accepted as engineering: the derived option-series start is read from the store (the ordered
  pass cannot read `core.option_listing`; the two agree on the first build). Next: 4.6.
- 2026-11-29: the owner set the stop point (everything up to the canary, then evaluate together before it runs) and
  split the release audit into one engine audit and one core audit (see the STOP POINT note at the top).
- 2026-11-29: 4.7.2 built for the option owners' CAP126 spans (ba08a972..c470cdb4); full `cargo test --workspace` on
  eng-s7 passes (1,906 tests, 0 failed). Sent back: the L01 listing test used constructed data (real data required),
  and the reference suite's mirror of the option-span rule. Then 4.6.
- 2026-11-29: 4.7's follow-ups built (eng-s7 at 5920547a): the VS-L01 listing test on real SPY history; the reference
  suite mirrors the option-span rule (309 passed, 0 failed). 4.7 is complete apart from B7 (waits for F1).
  4.6 implementation starts on `eng-s8` / `core-s14`.
- 2026-11-29: 4.6.1-4.6.6 and census 6.0 (f) BUILT on engine `eng-s8` (D-573, ba71f29f..0efea81d) and core
  `core-s14` (C-107: the read-only endpoint serving the last reading's reference year), checked by the coordinator
  (pushed; witness notes committed first; evidence hashes verify). Engine workspace 1,924 passed, 0 failed; suite
  332 passed. INDPRO publishes on both bases with BREAK_IN_SERIES across the rebase; BABA/TSM ratios on the
  provider's dollar basis; TSLA reads 23,329,000,000 (no zero denominator). Follow-ups sent back: TSLA's change across
  its tag rename publishes (like with like, else BREAK_IN_SERIES); derived readers take the 6-K anchor for BABA/TSM;
  a stale macro label. Side effect recorded: WMT now reads total revenues (FY2025 680,985M against net sales 674,538M).
- 2026-11-29: 4.6's follow-ups built (eng-s8 at 88dd55e6): TSLA's changes across its tag rename publish with
  BREAK_IN_SERIES (revenue -0.09094320187835336, the oracle's value); derived readers take the earnings anchor by
  filing regime (6-K for BABA/TSM); DLM-IV-CRUSH's role renamed `announcement_accepted_at` with an `announcement_form`
  observation (the coordinator's call: nothing is served yet, so renaming costs nothing now). Workspace 1,927 passed,
  0 failed. 4.6 complete. 4.2 and 4.5.1-4.5.2 implementation starts on `eng-s9` / `core-s15`.
- 2026-11-29: witness notes for 4.1, 4.3, 4.10 written (22 lines; `evidence/phase1-rebuild/4.10/`). Settled W1-W9 in
  `4.10/SETTLEMENTS.md`. Corrections of fact: 4.3.7's "forgotten adjustment" hypothesis is wrong; the funds' other
  withholdings are two separate patterns (A: from 2026-04-10, the five funds, open interest and volume; B: 2024-11 to
  2025-02, XLE/XLK and SPY), which 4.3.1-4.3.4 publish as lower bounds; 4.1.3's witness belongs to 4.10.3; 4.10.4's
  failing days are the ex-date and ex+5; XLK's ex-date book measured (4.10.9); EWJ's proof moves to 2026-02-11 and
  04-27. Open with the owner: W10 (a few provider requests outside the canary for NVDA and BABA test chains).
- 2026-11-29: witness notes for 4.4, 4.0, 4.9, 4.11 written (26 lines; `evidence/phase1-rebuild/4.4/`). Settled V1-V10 in
  `4.4/SETTLEMENTS.md`. Correction of fact: 4.4.8's M0-IV-CHANGE withholding (90% of the reference check's unexplained
  disagreements) is the two endpoints choosing different spot references (D-116's 0.3% switch), not thin common
  support: the change publishes with both branches recorded. Also: REM rows 20-21 did fire (the FEDFUNDS gate removed
  DBA/UUP surfaces on three days; an assumed release time in 198 bodies); beta_63 still needs exactly 64 closes (4.9.6
  builds it on the returns present); constructed absences in a real slice are allowed as the one stated alteration.
- 2026-11-29: W10 settled by the owner: "yes u are more than welcome to interrogate intrinio mcp for discovery,
  probing, etc. the system itself should use intrinio API". Probes go through the MCP; the NVDA and BABA test chains
  are frozen through the engine's own API tooling.
- 2026-11-29 evening (owner: "you have DO mcp, feel free to run stuff on the cloud"; "even 2 is fine at $1 an hour. Up
  to 5 if it helps"): builds may run on cloud machines. First, at no extra cost, the idle droplet `vyreon-engine`
  (load 0.00; its own capture and archive services run from /opt/vyreon and are untouched): `tools/dev/remote-cargo`
  copies only git-tracked files (no secrets) and builds in /root/build/<worktree>. Two groups now build in parallel:
  4.2/4.5 on the laptop (`eng-s9`), and 4.1, 4.3 and 4.10's engine side on the droplet (worktree `~/wt/eng-r1`,
  branch `eng-s10` from `eng-s8`; decision D-575). The two branches are merged into one release line before the
  release. More machines only if merges stay clean.
- 2026-11-29 evening: the coverage gate is 95%, not 90% (owner: "I think we go for 95%. We can always go back and say
  'oh this sensor has a problem, disable it here' but we cannot magic into existence a sensor that was not computed";
  "Whats most important is that we get the system publishing >95% coverage on all sensors on all assets... a day that
  counts towards coverage is one where no sensor readings are withheld"). Applies to the canary's day readings (6.4)
  and the history layer (8.4), per the census (6.0).
- 2026-11-29 evening: product intent updated (engine worker d94ccf69, core copy): the 95% gate; FIELD waits for every
  asset and computes on the members present. Tapes may be downloaded again from the provider for testing (owner:
  "feel free to redownload tapes for testing. use and abuse our intrinio requests budget. I know some tapes are only
  stored for a certain amount of time, the nightly may have those stored on DO spaces"). Consequence for 4.2.8:
  settlement T5's "no recapture, old caches keep their reconstructed close, a break when the new reader starts" was
  premised on recapture costing money; requests are not the constraint. For TESTING, real tapes are fetched freely.
  Whether the full build recaptures every historical tape (about 30 GB a session, so a time and storage question, not
  requests) is decided at the pre-canary evaluation with the canary's measured download time; the canary itself
  re-reads its days' tapes under the new reader.
- 2026-11-29 evening: REAL DATA ONLY, no exceptions (owner: "please try to keep it as 'only real data' because as you
  have experienced agents will bend at the boundaries and if we let it slip over time it will"). The coordinator's
  "one stated alteration of a real body" allowance is WITHDRAWN everywhere it was granted: settlements 4.8 S23, 4.7 H10
  and H22's tests, 4.10 W7, 4.4 V9, 4.6 C9. Owed: an audit of the tests already built under it (4.6.4 (b) and (c),
  4.8's constant-member and branch-routing fixtures, 4.7.3 B2, 4.12.4 B5's altered codes, and any other), each
  replaced by a real case or removed with the line's path stated "untested until a real day produces it".
- 2026-11-29 evening: the owner allowed building and pushing release images ("yes go ahead and build and deploy
  whatever u need to"). The coordinator keeps the cluster's deployed build unchanged until the canary: the nightly
  runs on whatever is deployed, so a deploy before the canary would run unverified code in production.
- 2026-11-29 evening: 4.7.3 CORRECTED (owner: "a 10E13 z score doesnt sound normal lol. z scores are already normalized
  for standard deviations"). TIP 2024-07-11 `DLM-TECHNICAL/stochastic_k` (scale 1.05e-14, z 5.1e13) is not a market
  reading: its two priors are both 100 to within floating-point rounding, so the "scale" is rounding error. Rule, by
  arithmetic and not a fitted threshold: a scale below the floating-point resolution of its values (a small multiple
  of machine epsilon, 2.2e-16, times the values' magnitude) is ZERO, so the z is UNDEFINED ON THE DAY with that
  reason; a genuinely small, resolvable scale still publishes. The coordinator's earlier note that it "publishes as
  measured" was wrong. Owed: a fix on the next engine branch (4.7 is built on eng-s7), tested on TIP's real
  2024-07-11 history; the reference suite mirrors it.
- 2026-11-29 evening: 4.2.2, 4.2.3, 4.2.4, 4.2.4b, 4.2.5, 4.2.7 (a), 4.5.2 BUILT on `eng-s9` (D-574; core `core-s15`
  C-108); tape checkers 0 failures over about 11,000 roles on eight real days; workspace 1,945 passed, 1 timing test
  known flaky. 4.5.1 deferred (a private control's redesign; observability only). The implementer's 4.2.3 deviation
  accepted (values read from the current archive are not withheld on a failed cache restatement). FINDING: read as
  quoted, 101 of 1,020 real closes on 2026-11-12 are locked or crossed under 4.2.8 (D-089 once measured 61% crossed);
  against Reg NMS Rule 610(d) that is our NBBO reconstruction from per-venue quotes, not the market (HYPOTHESIS:
  stale venue quotes). Owner: "nah dont hold it out. do it right": the reader builds the NBBO as the CTA and UTP
  specifications define it, verified on real tapes downloaded through the engine's API (2026-11-12, 2026-09-18), then
  4.2.8 is redone on it. Owed to core's list: check whether core would schedule recaptures of every historical tape
  under the new reader version (HYPOTHESIS from the implementer). Older constructed tests found (the D-460
  `upath-scenarios/cases.json` and others) go to the test census (4.12.6).
- 2026-11-29 evening: 4.1.1-4.1.4, 4.3.1-4.3.4, 4.3.6, 4.10.1, 4.10.2, 4.10.6 (engine side), 4.10.7 BUILT on `eng-s10`
  (D-575); 4.10.3 partly; not built: 4.3.5, 4.10.4, 4.10.5, 4.10.8-4.10.11, and 4.10.1's record is not yet wired into
  the overlay or walks. Remote workspace run: 22 failures, all environment (9 also fail on the base commit on the
  droplet; 13 a hard-coded fixture path), none from the change. Real-data finding: UNG 2024-06-10's eleven "lost
  merges" were caused by the 0.5% agreement test itself. Sent back for the rest with the second-pass list. The
  Intrinio MCP (owner: "query mcp and investigate. Intrinio is a licensed provider"): Tick History, the replay's source,
  is "Consolidated Tape (CTA/UTP)" with "NBBO quotes" and "Condition Codes"; interval bars give a Cboe-only closing
  bid/ask (SPY 2026-11-12 close 757.16/757.19), a sanity reference, not the NBBO; passed to the NBBO work.
- 2026-11-29 evening: lines 5.14 (state files overwritten in place, records appended; this file pruned to about 400
  lines before the owner packs up) and 9.1c (the same split for the engine's DECISIONS and the rest, after phase 1)
  added (owner: "i think thats worth recording as a part of the plan"). The amendment log goes to its own file
  (coordinator, zero cost: a readable trail without git).
- 2026-11-29 night: `eng-s10` second pass (5fedacdf..a97e23df, D-575 amended): 4.10.1 wired into the walks, split check
  and overlay; 4.10.3 finished (derived contract counts cross a whole split by its factor); 4.10.9 per-contract; 4.10.10
  engine side (core storage not built); 4.10.11 verification report only (the hand-kept files still read until 4.10.8).
  Second pass by the coordinator: push, 1,919 passed / 11 failed (9 environment, same on the base; 2 tests of retired
  rules, deleted), evidence hashes re-derived. Not built, with reasons in D-575: 4.10.4, 4.10.5, 4.10.8, 4.3.5. Sent back
  (lens, priority 1: withhold what is shown stamped for another instrument): 4.10.9 as built publishes the 76 in-bounds
  XLK 2025-12-05 quotes that P-11 proves belong to twice their stated strike. Labels are a property of the delivered
  file, so on a session the adjustment record marks with factor f, a file whose stated labels put quotes out of bounds
  while the f-mapping puts none is ABSENT whole, counts recorded; no threshold, no relabelling. 4.3.5 by a minimal fetch.
- 2026-11-29 night: 4.2.8 BUILT on `eng-s9` (c84277f1..e0254573, D-574 amended; core `core-s15` 773a649): the replay
  carries the SIP's national BBO as its own quote messages (condition 0, 3 or 4, tagged with the best venue), so the
  reader's book IS that NBBO (METHOD @16); nothing is rebuilt from the participants' quotes, which the files deliver
  conflated. Real downloads: locked or crossed closes 6 of 1,664 (2026-09-18) and 3 of 1,664 (2026-11-12), each the SIP's
  own and cleared within milliseconds to seconds, published as measured; the participants read as quoted gave 1,290 and
  351. Second pass by the coordinator: push, evidence hashes, workspace 1,947 passed / 0 failed, the counts and the code
  re-derived. HYPOTHESIS (section 10): that 0/3/4 are exactly the NBBO appendage indicator (resting on the data; the
  Intrinio FAQ does not say). The suite's 21 new tests include helper tests: pruned in 4.12.6.
- 2026-11-29 night: core `core-s16` (239f2d6..846b63d, C-109..C-113, migrations 0074-0076): 5.8 BUILT (the take-down
  removed; an incomplete base stays published, recorded, queued again once; no real witness: it never fired; the
  cancelled path untested); 5.3 and 5.11 BUILT (the scorecard on all three layers by the census in code, the 95% gate,
  the went-dark alert quiet in a backfill, "% of readings measured" and the digest filter replaced); 5.7 BUILT (`vyreon-core
  canary`, proven read-only on 760a8760 against 914ffed7; `--run` never run); 5.2 BUILT; 5.12 BUILT except C-100..C-103
  reaching main (5.1); 5.6 complete by C-100 plus the canary's cost per day. Not built: 5.13, 5.9, 5.10 (wait on the
  engine's 4.0 and per-bin shapes), 5.5, role-level first dates (6.0 (b)). Second pass by the coordinator: push, 296
  passed / 1 failed (an environment variable, same on core-s15), hashes, the scorecard equal to its independent oracle on
  all 94 rows, the recapture call sites. FIRST MEASUREMENT under census 6.0 and the 95% bar, the first build's 94 days:
  90.5% of 363,560 readings complete; 20 of 92 sensors (by layer) at 95% on every object. Recapture: core schedules
  none by itself (PROVEN, `tape.rs:639` called only by the operator command). Settled by (h)'s definition:
  SAI-ACT01-INTRADAY's shares join the conditional roles (zero qualifying trades, `intraday.rs:104-110`).
- 2026-11-29 night: 4.12.7 runs an EARLY read-only pass now, on the union of the engine branches, so its fixes are
  built before the release instead of piling up at it (coordinator, zero cost; the line's completeness check still runs
  on the merged line). Reason: the first measurement under the census shows withholding reasons no plan line names:
  WIDE_STRADDLE_QUOTE (DLM-EXPECTED-MOVE, 1,036 readings), GAMMA_REPRICING_FAILED (DLM-GREEK-EXPOSURE, 1,228),
  NO_UPCOMING_EARNINGS_DATE (DLM-EVENT-WINDOW, 602), TAPE_INCOMPLETE_AGAINST_OFFICIAL_BAR (PCR-UPATH-I01, 2,011) and
  others. Also noted for 6.1: DLM-OI-CHANGE withholds PRIOR_SESSION_NOT_PUBLISHED on scattered days, so a canary day
  needs its prior session in the run.
- 2026-11-29 night: `eng-s10` third pass (e653311a..ea0636a9): 4.10.9 BUILT as corrected: a delivered root/expiry file
  whose quotes fit their bounds only under the session's own adjustment mapping (`ex_image=` from the record) is absent
  whole, counts recorded (P-11), never relabelled; XLK 2025-12-05 152 checked / 76 outside as stated / 0 under x2 (on
  XLK's real daily bars, fetched and frozen), AVGO 2024-07-15 346 / 210 / 0 under x10; SPY 2025-04-09 loses none.
  Not built: P-11 as the role reason in VS-O02 and the other owners (a wholly absent book reads PROVIDER_OI_INCOMPLETE
  there). 4.3.5 traced on NVDA's real chains (2024-06-12/13, minimal slice frozen): the 52 zeros are a series first
  listed on 06-13 (EOD 0, snapshot 310/15); the 0.5% agreement test is NOT the cause (0.023%); they fall in the
  first-session rule (D-398/D-441/D-443); HYPOTHESIS: the prior-session marker went unwritten on the worker (D-453).
  Open. Second pass by the coordinator: push, 1,920 passed / 9 failed (exactly the base's environment failures),
  hashes, the witness counts in the tests. 4.10.4, 4.10.5, 4.10.8 stay open with D-575's reasons, for a fresh agent.
- 2026-11-29 night: `core-s16` follow-up (7dfa56e..504d240): SAI-ACT01-INTRADAY in (h); 5.6 complete (C-100 4 plus the
  canary's cost column); the scorecard's and canary's statements run with JIT off inside their transaction (production,
  read-only: 14 sessions with a build filter 9.3 s to 1.2 s, of which 7.9 s was JIT; the canary statement 0.4 s for 14
  days). Checked: push, the change, hashes. Also running: 4.0 and 4.9 (`eng-s12` from 88dd55e6, droplet).
- 2026-11-29 night: 4.12.7 early pass DONE read-only (`evidence/phase1-rebuild/4.12.7/`: CENSUS.md 208 reasons, FIXES.md,
  grep.txt with the completeness check: 614 grep codes, 0 missing). Classes: 68 absent, 40 undefined, 18 other
  day/instrument, 3 conditional, 6 outside the count, 18 retired by a built line, 20 being retired by 4.4, 3 planned,
  15 FIX (23 rows with a fix part). Fix units, by first-build coverage cost: U1 DLM-GREEK-EXPOSURE's flip withheld when
  any one contract's gamma fails at any of 81 grid points (`h3-iv-surface/src/stage.rs:705-711`, 1,240 roles; trace
  why repricing fails first: a sub-resolution gamma is 4.12.8's resolution-aware zero, otherwise the profile over the
  contracts that reprice with the unresolved share stated, as D-228's totals); U2 DLM-EXPECTED-MOVE's 25% half-spread
  cut (`chain.rs:390` STRADDLE_MAX_RELATIVE_HALF_SPREAD, 1,122 roles): the quoted straddle publishes with its half-spread
  as stated uncertainty; U3 DLM-IV-CRUSH's confirmed-event rule (93 roles, 0% complete); U4 FIELD-MHDEP01's 75% pair
  gate (a `completeness_floor` site 4.7.1 missed) and its INCOMPATIBLE_COMMON_SUPPORT label on quote-less days; U5 a
  fixed 100-contract cut; U6 MULTI_TAPE (investigate first); U7 a 3-contract cut; U8 DLM-ZERO-DTE whole sensor on one
  unknown volume (4.3.4's lower bound not applied); U9-U12 no first-build witness (500-value line minimum, SAI-G01 zero
  gamma cells, macro unit-label gate, M0 crossed quote and nonconvergence); U13 labels and private roles. Coordinator's
  re-check (2 of the 15 FIX rows re-read, both hold: U1 at stage.rs:705-711, U2 at chain.rs:390) and two settlements:
  (a) UNKNOWN_CLOCK (the census left it unclassified) is a ground: it fires only on a filing DATED T whose acceptance
  time is unknown (`events.rs:384`), so whether it belongs to T or T+1 is unknown; from T+1 it is known (V7). (b) NEW
  U14, ahead of U1 by cost: CDD-EVENTS01 withholds a filing dated BEFORE T whose acceptance is date-only (`events.rs:
  376-377`, D-503: 804 of its 1,039 absences). The event is known by T; only its instant is not. It publishes at the
  date's resolution, and a role whose value turns on the before- or after-close attribution states both sides
  (LOWER_BOUND/UPPER_BOUND); census class changes from absent to published. Test census item: `eng-s9:
  crates/h3-temporal/tests/d111_real.rs:180-190` edits real rows (4.12.6). The fix units are built after 4.4 frees the
  laptop (U1 touches 4.4's crate) and 4.0 frees the droplet.
- 2026-11-29 night: 6.1 DRAFTED for the evaluation (`evidence/phase1-rebuild/6.1/DRAFT.md`): 24 representative days drawn
  with seed 20261129, two per first-build range, kept as drawn; about 18 edge days from the plan's witnesses (5 need
  downloads); open: whether history readings need each day's prior session from the same build; cost about $45.
- 2026-11-29 night: 4.4.3-4.4.8 BUILT on `eng-s11` (88dd55e6..76a9b1e6, D-576): IV change publishes across a spot-reference
  switch (AMD 2026-09-24, 160 coordinates, the suite's value exactly); IV60/IV90 on their own brackets (EMB 2025-07-10
  iv90 publishes); a level without a finite band publishes (untested, no real case); forwards from put-call parity or
  the quotes' forward bounds, no residual yield assumed (TIP 2026-09-24 publishes, iv30 0.0581; XLP and UUP 2024-07-11,
  D-560's case, priced; oracle agrees); profile fits from three quotes with THIN_INPUT (DBA, XLRE); the under-half snapshot
  refusal retired (untested). Second pass by the coordinator: push, the TIP witness hash, TIP's parity forwards against
  its real close (104.30), the failures being the retired tests. Not built yet: 4.4.1, 4.4.2, sent back with two
  settlements: INT-IVSC01 publishes as a mirror of MATCHED's change readings (the line: "becomes a five-session change";
  scored once; the redundancy to the family review); V03 drops per-right roles (OptionMetrics' standardized surface
  pools OTM calls and puts; per-right local fits live in M0-IV-PROFILE). Guards met, for 4.12.7's list: M0-IV-CHANGE's
  method-mismatch withholding (a break in series by the lens), WITHHELD_BY_CHALLENGE across an ex-date (4.10.4), V03's
  equal-k rejection, NO_SURFACE_FIT on calendar violations, D-185's nearest-carry borrowing (a fill), D-399's whole-chain
  refusal on a later-stamped row. UUP 2026-09-23 needs its FEDFUNDS capture (left to the canary).
- 2026-11-29 night: a third build droplet was tried for the 4.12.7 fix units (owner: up to five at about $1 an hour); the
  DigitalOcean MCP's token refused droplet creation (403). Not worked around with another token: the fix units queue on
  the existing droplet after 4.0/4.9. 4.12.6's census half runs read-only now (`evidence/phase1-rebuild/4.12.6/`).
- 2026-11-29 night: 4.12.6 CENSUS DONE read-only (`evidence/phase1-rebuild/4.12.6/`: CENSUS.tsv, every one of 2,662 tests
  read by hand, 2,634 PROVEN; SUMMARY.md; CONSTRUCTED.tsv; IEEE_BOUNDARY.tsv; ALTERATION_ALLOWANCE.tsv). Engine 1,979,
  suite 383, core 300: KEEP 653, REPLACE on a named real case 524, MERGE into a witness test 42, DELETE 1,443 (constructed
  input 1,279 by class, untraceable 609, superseded 45, byte pins 33). The mechanical pass was wrong on keep/remove for
  29.5% of rows, hence the hand reading; the coordinator re-read 5 random rows (U, C, C-replace, W, S): all hold.
  Settled (coordinator): (1) a published standard's own test vectors (CTA/UTP sale-condition tables, OCC memos, OSI codes,
  the XNYS calendar, CPython libm vectors inside h1-numerics) are real reasons, kept with origin "standard vector:
  <document>" (priority 2); (3) the 75 KEEP tests that skip silently when their data is absent are frozen into the repo
  with provenance or deleted (a test that never runs tests nothing); (4) relabelling a stored cache's reader identity is
  an edit: those tests are re-fetched or deleted; (5) the two suite tests on D-108's withdrawn choices are deleted; (6)
  `a_daily_bar_missing_in_the_split_lookback_leaves_no_surface` is a whole-surface guard missing from 4.12.7: added to
  its list. EXECUTION: on the merged release line (6.2), before the audits, one crate per batch in dependency order;
  DELETE and MERGE first; a REPLACE is built only where its real case is already frozen or is a cheap one-asset fetch,
  otherwise it becomes a DELETE with its path stated untested (AGENTS.md). Doing it per branch would only make merge
  conflicts. WAITING ON THE OWNER (his own rule's scope): (2) operational behaviour he decided with no real occurrence
  (secrets never printed, Discord channel-only notices, the progress channel's wording, C-091): the rule as written
  deletes these tests; recommended: keep tests of standing owner rules in AGENTS.md (secrets, notifications), origin
  "owner rule: <quote>", because a broken one costs a leaked key, not a wrong number.
- 2026-11-29 night: 4.0 and 4.9 on `eng-s12` (727a0b5c..db226c0f, D-577): 4.0.1/4.0.2 BUILT (every whole-day hold gone;
  core reads `report.final_slots` {total, engine_fault, provider_input_missing, shares} on base revisions for 5.9; XLB
  2025-12-10's real faults 3 of 17 slots recorded, not an error); 4.0.3 BUILT untested (a contract on an unobserved
  tenor set aside, the rest inverted); 4.0.4 BUILT (the provider's real 2023-02-01 listing: option readers absent, the day
  runs); 4.0.5, 4.0.6 BUILT untested; 4.0.7 (b) untested and (c) BUILT (NVDA 2024-07-16), (a) NOT built (needs the
  provider's split records; no real gap); 4.0.8 row 21 BUILT (no release time assumed; WMT 2025-07-10), row 13 waits
  on the canary's DAILY_CLOSE count, row 20 is a GROUND (correction of fact against V7: the three firings delivered no
  FEDFUNDS value at all, WITHHELD_NOT_DELIVERED, so nothing to record); 4.9.5 partly (BREAK_IN_SERIES on a restart;
  continuing across a known-adjustment gap not built, line 1.2); 4.9.6 BUILT (beta_63 on joint returns; ETHA
  2024-09-18 40 returns, beta 2.9954673174990885; the coordinator re-ran the independent oracle on the frozen bars: equal).
  Second pass: push, 1,918 passed / 11 failed (9 base environment, 2 fixed and rerun), hashes. Rulings: labels ARE bumped
  where the method changed even if only never-seen days move (a label names the method; byte pins go in 4.12.6);
  holds have no suite mirror (the suite models none). New fix units for 4.12.7: U15 a missing macro or company capture
  refuses the whole day (`plan.rs:845,848`; the narrowest absence by 4.0's own rule); U16 D-184 faults every surface
  when no asset's joint fit has se(r) <= 0.005 (`h5_surface.rs:307`, a fixed threshold that can lose all 64); U17 a
  "not requoted" or doubly published option source refuses the day; core: `watch::ENGINE_REASONS` lacks CONTROL_FAILED.
- 2026-11-30 small hours: core `core-s16` (ce63b55..59a27e8, C-114..C-118, migrations 0077-0078): CONTROL_FAILED is an
  engine fault (AAPL 2022-06-13's real FAILED body); 5.9 BUILT (a day's final-slot shares above every one of the 20
  published base revisions before it raise SHARE_DEPARTED and one retry; untested until a report carries final_slots);
  5.10 BUILT (a refused day queued again once after 24 h; the real 2024-07-16); 5.13 BUILT (core.tape_bins from UACT's
  observations, the digest's tape line, TAPE_BINS_DEPARTED on the newest session; 2024-09-18's 13:53 ET late files: 8 of
  26 bins, 63 assets beyond their record); 5.5 BUILT core side (EWJ's real discovery kept; the worker does not send yet).
  Checked: push, 297 passed / 2 failed (the suite variable; a count test updated and rerun), hashes, cleanup. Settled:
  the capture-ratio alert uses the Shewhart 3-sigma robust control limit on the asset's own 20 sessions (statistical
  process control; about 0.08 alerts a day over 64 assets, against 3 a day for "below its own minimum"); sent back as a
  small follow-up. U18 added to the fix units: the input plan still parks a whole day for a stale input, a day-wide
  input missing (curve, manifest, carry), an absence naming no asset, or a refusing check (`plan.rs::withholdable`).
- 2026-11-30 small hours: 4.4.1 and 4.4.2 BUILT on `eng-s11` (12e7a82e..eac1be6b, D-576 amended): VS-V03-CURRENT reads the
  pooled surface at 30/60/90 (levels and bands mirror VS-IVS01, skew and slope its own; no per-right roles;
  VS-V03-CURRENT-POOLED-SURFACE@4); VS-V03-MATCHED-NATIVE is the five-session change (log ratio, delta-method error; skew
  and slope differences), INT-IVSC01 its mirror, scored once; CHANGED_SELECTED_SLICE retired. Witness DBA and UUP
  2026-09-24 against 09-17 (first build: withheld INSUFFICIENT_ELIGIBLE): all roles publish. Second pass by the
  coordinator: push, workspace 1,894 passed / 0 failed after the last code commit, witness hashes, and DBA's 30-day log
  ratio and its error re-derived from the two days' levels (-0.022032945530309784, 0.018264821238115694: equal). The
  trial merge with eng-s10 compiles (one conflict, resolved). Section 4.4 is complete except VERIFIED (the canary).
- 2026-11-30 small hours: core `core-s16` 629f227..37ede2f: TAPE_CAPTURE_LOW by the Shewhart limit (2024-09-18's late files:
  45 of 63 assets below their limit, AAPL 0.312 against 0.555); checked (push, hashes). In flight: `eng-int1`, the
  integration of eng-s9..s12 on 88dd55e6 (laptop), then U1 and U16 on `eng-s14` from it; 5.4 the queued reference check
  (core-s16, droplet); fix units U2-U15, U17, U18 (`eng-s13`, droplet). 4.10.4/4.10.5/4.10.8 wait for eng-int1 (4.10.4
  touches the volatility owners eng-s11 rewrote).
- 2026-11-30 small hours: 5.4 BUILT on `core-s16` (4b1b1d2..d1ec052, C-119, migration 0079): the standalone reference check
  RECOMPUTES the day (PROVEN: `vyreon-worker run refcheck`, publishing off; 4 to 7 node-hours a day on the cluster's two
  completed leases); a sample plan (60 days across months with a recorded seed, every day DLM-UNUSUALNESS flags, every
  nightly day, every canary day); the in-block check off in the manifests (not applied). Checked: push, 300 passed / 1
  failed (the suite variable), hashes, the 60-day draw. Untested: the nightly-day branch, `canary --run`'s sampling.
  For the evaluation (6.1 draft item 4): the in-block check is the cheaper way to check every canary day (about 1.2
  node-hours a day against 4 to 7). Core section 5 is built except 5.1 and 5.12's remainder (the release) and 5.14.

## The first build and the decisions of 2026-11-26 to 11-28 (the record the plan rests on; where it and the plan differ, the plan governs)

**PHASE 1, FIRST BUILD: STOPPED 2026-11-28 12:09 MT AT 93 DAYS BY THE EVALUATION (it ran from 2026-11-27 02:42 MT). The fix pass and a second build come next; only the nightly runs. Read this block first; the 2026-11-26 blocks below are history.**
- Running build: engine `760a8760+93486ee1fd46` (released 02:39 MT: stage 1 + D-564..D-568, the date gate
  retired, the evening audit's findings fixed); core image `9982f6a` (C-086..C-098). Ceiling 1,800; nightly
  reserve 600; recompute OFF for the run.
- Queue: 12 day blocks over 2024-07-09..2026-11-20, 597 sessions, blocks of 50 (the newest of 47). Job 30091
  (2026-09-17..2026-11-20, the newest block, pod day-block-5qhh8-trmwx) started 02:41 and is the build's first real
  day under core's gate; the other 11 blocks (550 sessions) are QUEUED and core starts them by itself once that
  day publishes clean, one every 20 minutes as the budget allows. Nothing is held out.
- **2026-11-27 07:27 MT: the build's first phase-1 day published clean** (2026-09-17: 2,853 base slots, 4
  counted withheld, 0 engine faults; 286 min as a block's cold first day). Core's gate opened by itself ("published
  a real day clean") and the second block started at 07:30; the ramp adds one about every 20 minutes as the budget
  allows. Day 2 (2026-09-18) went straight into compute: its download had run beside day 1.
- 10:01 and 10:07 MT: the first recorded provider refusals (228 on 3 workers, with 8 blocks running); the alert
  fired by itself; core halved the ceiling as designed; no job failed. Intrinio's body read (generic words, no
  headers; nothing fatal, no secret). The minute count does not explain them (core counted 753 to 1,599; the
  droplet idle). Catalogued, HIGH, with the hypothesis of a per-second limit. Not acted on.
- **PLAN OF RECORD AFTER THE DAY LAYER (owner, 2026-11-27; supersedes the older "one large fix pass" wording
  where they differ):**
  1. Populate the database (phase 1's day layer, then the history passes).
  2. Test-integrate Reporter against core and list the measurements that are blocked; an empty plot is blocking.
     It reads only, so it may start on the days already published, before step 1 ends (the history-based
     readings need the history passes).
  3. Build the single-sensor recompute (today a scoped recompute costs almost a full day each: catalog).
  4. Repair the blocked sensors in priority order: fix, then recompute that sensor (a gap from a one-off failure
     is recomputed straight away).
  5. The remaining catalogued issues.
  6. Evaluate the list of what needed an agent ("What needed an agent" in `docs/PHASE1_CATALOG.md`): each line
     becomes something the system does by itself, or a stated reason it stays by hand. The owner, 2026-11-27:
     "the system needs to eventually function without you".
  7. Settle the sweep's unresolved items: the 37 "not established" items and the 13 unchecked "Listed, not fixed"
     rows (the four files `~/claude-artifacts/checks/decided-not-built-2026-11-27*.md`, each under "Not
     established" / "Not checked"); most need the cluster or the owner's decision.
  **Evaluation at about 100 published days (owner, 2026-11-27):** decide then, on evidence, whether to stop this
  build and run a second pass with the gates turned into recorded flags (so every sensor's values are seen), the
  known time costs reduced (the reference check's wait first) and anything that blocks publishing fixed; or to
  let this build finish and repair sensors one at a time. The evidence: the scorecard draft, the census by era,
  the gate register with firing counts, the run's costs, and a size for the conversion work. Not decided: it is
  "a good plan if necessary". If a second pass is chosen, its list of changes is written down, and kept short,
  before work starts.
  Part of that evaluation (owner, 2026-11-27): a robust investigation of every base-layer sensor that is not at
  100% coverage (the owner first said under 95%, then tightened it: "That is a strict standard, but i mean look
  what we just found"): for each, the gate or cause with its origin and evidence base, the published standard
  that applies, and what it would take to reach 100% over the sample. Each investigation is scoped to one sensor
  and carries its evidence (see VS-V03 and CDD-MACRO01 in the catalog for the shape). A first draft over 23 days is in
  `~/claude-artifacts/checks/phase1-run/base-coverage-latest.tsv` (query beside it; it misses the company, FIELD
  and M0-PRINT-SIZE layouts: build the proper count from `core.withheld_tally` with totals before the evaluation).
  The owner's reason: the universe is meant to grow to the full market, so a sensor must cope with thin chains
  and sparse points, measuring in one standardized way over time.
  **EVALUATION DECIDED (owner, 2026-11-28, at 93 published days; "the evaluation is looking pretty well decided by
  the coverage statistics in my eyes"; "yes to draining the backfill, yes to recording these decisions"):**
  1. A second pass: ONE build of the database with all sensors publishing. This build (760a8760) is not carried
     to the end. Its 93 days (plus the nightlies) stay as the evidence for the fix pass.
  2. What withholds: a genuine provider absence. Everything else is market data and publishes; a check that
     fires is recorded as a flag beside the value (owner: "Genuine provider faults = withhold, but beyond that,
     market data is market data"). Not more guard rails: robust sensor definitions (owner).
  3. A canary-style small block before scaling again.
  4. The reference check on a random spread of dates, not every day.
  5. Built properly, not hurried (owner).
  **The coverage target for the fix pass (owner, 2026-11-28; gate raised to 95% on 2026-11-29):** 90% or better preferred; the floor is 80%, "one
  day per week". Counted by complete readings (a day counts only if the sensor's full reading published), and
  applied PER SENSOR FOR EVERY ASSET, not as an average over assets (owner: "the second is where im at
  internally because of the same product claim": one method across one consistent universe). An asset a sensor
  genuinely cannot apply to is stated not applicable and left out of the count. Each family with a coverage
  problem gets the reconciliation the VS pilot is trying out (as designed / as built / each difference a lesson,
  a guard without basis or a gap / the definition of record), with the aim of reaching the target; where a
  sensor struggles on an asset (UUP is the example), look at how others compute the same value. For VS-V03 the
  owner's direction: three eligible quotes at distinct moneyness is the minimum (the fewest for which level,
  slope and residual dispersion all exist), a thin chain publishing with a warning.
  **VS-V03: the October recommendation is adopted (owner, 2026-11-28; DECIDED, NOT BUILT).** Level and skew are
  read from the pooled same-day surface at fixed maturities (30, 60, 90 days) instead of a local fit on one
  monthly expiry; the matched and change sensors become five-session changes of those readings. Three lines of
  evidence, in the catalog: the October research (split-half of daily changes: surface level 0.96, skew 0.93,
  local estimators 0.60–0.81; `market-research/reports/IV_SURFACE_MEASUREMENT_RESEARCH.md` 14–34, 252–258); the
  built days (V03 against the surface: level correlation 0.995; slope 0.83; day-to-day skew moves agree on liquid
  names at about 0.85 and not on thin ones); vendor practice (OptionMetrics and SSVI pool across strikes and
  expiries and read at standard points; an agent's research). Open within it: what becomes of the per-expiry
  local fit (the research kept a per-expiry profile under M0-IV-PROFILE; the owner's three-quote minimum applies
  to any local fit that remains); IV60 and IV90 no longer discarded on IV30's state; the warning beside a thin
  name's value (EMB and UUP: the research's own test called their pooled values noise).
  **The pilot's method is the pattern for every other family (owner: "a good example of how to judge our
  correctness against our intent and past work"):** as designed (market-research, quoted) / as built (code) /
  each difference a lesson, a guard without basis, a gap or unclear / a measurement on the built days where one
  can decide it / how others compute it / the definition of record. Files:
  `~/claude-artifacts/checks/reconciliation-*-2026-11-28.md`.
  **Decided for the rebuild, 2026-11-28 afternoon (owner; each DECIDED, NOT BUILT unless a commit is named):**
  - The 2% tape-against-official volume check is removed ("it doesnt really come from anywhere and is just a
    arbitrary 2%"): the tape volume publishes with the official figure and their ratio recorded beside it. The
    check compared whole-day tape volume with the daily figure while the sensor publishes regular-hours bins;
    the tolerance was chosen by pass rate (0.1%, then 2%). Change it in `official::apply`, not in
    `consolidated.rs` (inside the reader's code identity). Measured effect on the 93 days: PCR-UACT-I01 43.0% to
    94.5%, no asset under 80%.
  - The reference check runs as a queued cluster job on its own nodes AFTER the base build, on a SAMPLE of about
    100 days (owner, 2026-11-28 evening: "i agree with the recommendation because the cost saving alone justifies
    it"; this settles the same day's back-and-forth between a random spread and every date; DECIDED, NOT BUILT as
    the default). The sample has two parts: about 60 days drawn at random across every month (no disagreement in
    60 random days rules out, at 95%, a fault on more than 5% of days: 1-(1-p)^n), and every unusual day on
    purpose (each split and adjustment date and the weeks after, the highest-volume and widest-spread sessions,
    the first day of each sensor's data). Every nightly day is checked from here on. It is the REFCHECK job that
    exists and judges what core holds stored (C-073; recorded at about four node-hours a checked day before the
    suite's cache fix: about $0.68, so about $70 against about $408 for every date; to be re-measured on the
    canary). The in-block check is off for the rebuild; the canary's days are checked before the full build.
    Not a one-way door: the database stays and inputs download again, so more dates can be checked later. NOT
    adopted: staging raw inputs in Spaces. What may be said to readers: verified against independent reference
    implementations on a stated sample with the comparison count and agreement rate published; NOT that every
    historical date was checked. TO DO in the fix pass: the disagreements themselves. First build, 73 completed
    checks on 760a8760 (`core.refcheck_report`, read 2026-11-28): 6,927,354 comparisons, 97.7% passed, 161,013
    failed of which 8,371 unexplained; every day had failures (median 20 measurements failing, median 86
    unexplained comparisons a day, 14 to 501).
  - Core: the coverage scorecard as a built-in command and digest line; a tally of recorded flags (once the
    engine's flag has a shape); an alert when a sensor goes from published to withheld on nearly every asset.
  - Restated values (owner): the provider's values publish as captured, with the capture date; a revision is
    recorded when a later capture of ours differs ("we are responsible for highlight revisions as we see them").
    Expected earnings fall under the same rule: shown where the provider has records (from about 2025-05 by an
    agent's reading), labelled as captured.
  - Foreign filers (BABA, TSM): published on the US-dollar basis the provider delivers (each period at the
    filer's own stated rate, P-07), named and flagged dollar-basis, one unit into FIELD; no conversion of ours at
    another date (owner: "keep the established standards, dont go converting at a different date if its already
    converted").
  - History and the backfill (owner, clarified): the history-DERIVED sensors are already apart from the day block
    (the ordered pass); base sensors that need history keep it. The four base sensors' own 126-session pieces
    stay where they are. To verify before anything is done: trimming the option-chain download window (223
    sessions) to what is read, starting from where 223 came from.
  - The decision log is audited against the product intent (owner, 2026-11-28: "yeah blast it"; this is the rule
    census of AGENTS.md, now with a test). Mechanical pass: the engine's `docs/DECISIONS.md` holds 468 entries
    (22,073 lines; 189 headings name an audit, 121 the owner); 154 mention a withholding or gate together with a
    number. Those go to read-only agents in six chunks, three at a time, each also skimming its number range for
    what the shortlist missed. Per rule: origin (owner / audit fix / agent / original spec), the number, the
    evidence the decision states, wrong against what, live or superseded or not built, verdict. Brief, shortlist
    and results: `~/claude-artifacts/checks/decision-audit/`. Chunks 1–3 (D-001..D-360) started 2026-11-28;
    4–6 follow. Core's 95 decisions are not in this pass. Findings are agents' until verified.
  - The short-tape boundary is settled (owner, 2026-11-28; it had been open since 11-27): a tick file that holds
    part of the day's volume is published as delivered, with the tape-to-official ratio beside the total, always
    ("we got what we got from the provider so we have to trust the provider"). The total is a lower bound and
    says so; the ratio is shown wherever the total is shown, not only in a detail view. On the frozen real days
    the ratio reads 0.51 (NVDA 2024-06-13), 0.52 (SPY 2025-04-11), 0.94 (SPY 2026-11-12). BUILT on engine branch
    `eng-s4` (D-569, head 09a98494, pushed, not merged): the 2% day-volume check withholds nothing; PCR-UACT-I01
    and DLM-VWAP record tape count, official volume and ratio. Not verified on a real day. Left as built unless
    the owner says otherwise: OFFICIAL_VOLUME_UNAVAILABLE also no longer withholds volume; the official-bar
    comparison (gate 2) is unchanged and still reads the 2% to choose between its two reasons.
  - How the decision audit's findings are resolved (owner, 2026-11-28): a published standard that applies to the
    case on its reasoning; then the product intent as written today; a past ruling is not an authority ("thats
    how im treating them today"). The facts a ruling established stay as evidence. Resolve with the data: the 93
    built days, under standards, product intent and engineering sense. Where neither a standard nor the intent
    settles a case it returns to the owner. The owner's plan: get all sensors publishing, complete phase 1, then
    go back and see how each sensor family performed.
    Audit totals, CORRECTED by the consolidation (2026-11-28; `~/claude-artifacts/checks/decision-audit/
    consolidated.md`, an agent's merge, its resolutions hypotheses until checked): the six chunks' 459 rows
    counted table rows, with no-guard entries and already superseded rules among them; merged, they are 140
    DISTINCT LIVE GUARDS (volatility 38, tape 20, history and derived 20, open interest/volume/overlay 19,
    company and macro 19, option activity 9, operations 6, FIELD 5, path and price 4); by origin owner 57, audit
    fix 51, agent or engineering 27, original spec 4, unstated 1; 31 never observed on unmodified real data when
    written. Its resolutions: KEEP AS ABSENCE 50, RECORD 33, TO THE OWNER 26 (7 of them the one history-minimum
    question), REDEFINE 16, ALREADY DECIDED 13, REMOVE 2; 53 to change before the rebuild, 41 after, 46 no
    change. Contradictions: 61 after de-duplication (19 superseded without a status line, 13 two live rules, 9
    text against code, 6 removed today but live in code, 5 misfiled or missing, 9 out of line when written).
    Still to read: about 150 decisions skimmed by heading (its section E); core's 95. Chunk files:
    `chunk-{1..6}.md` there.
  - History minimums (owner, 2026-11-28; replaces the 75% completeness floor of D-404, his ruling of 11-20;
    DECIDED, NOT BUILT): a history statistic publishes from its own arithmetic minimum, with the count of values
    it rests on shown beside it and a thin-history label below the old line ("using the arithmetic minimums make
    sense given our goals"). The 21 places a minimum is stated, most superseded and still reading as live, are in
    section C of `decision-audit/consolidated.md`; one function applies the floor today
    (`h1-numerics/src/lib.rs:88-105`). To settle when it is built: each statistic's arithmetic minimum.
  - The option-trade capture margin stays 30 minutes (owner: "30 is fine"; D-564 said 15 was approved).
  - The audit's other open questions are NOT decided one by one (owner: "this is how we ended up with so many
    decisions"; "check outstanding questions against our 93 data points and see what we learn"). Checked: they
    collapse into five situations (catalog, 2026-11-28): option contracts after a stock split; the three thinnest
    chains (EMB, UUP, DBA); newly listed options (IBIT, ETHA); day-wide tape events; three companies (BABA, TSM,
    GOOGL). About 14 of the 23 questions never occur in the 93 days and wait for data. Rule on a situation the
    data shows, once.
  - Tick files (owner, 2026-11-28; DECIDED, NOT BUILT beyond D-569):
    (1) Evidence from the file itself (it starts late, a minute holds no message for any security, bytes cannot be
    decoded) is "a missing data point in an otherwise continuous real time system": the missing minutes are
    absent and the rest of the day publishes, with what is missing stated. Today one absent bin withholds the
    session's summaries and damage over 0.1% of a security's messages withholds its day.
    (2) A comparison with an outside figure never withholds: "publish and note the discrepancy without assuming a
    reason (unless its literally in the data)". This is a conflict between the provider's data and itself (its
    tick files against its daily figure); with one provider, the daily figure is taken as the reference, being
    by the provider's own FAQ the exchanges' final end-of-day figures (catalog, 2026-11-28; its composition, and
    whether it covers off-exchange and extended-hours trading, is not established, and it is revised between
    about 17:00 and 19:00 ET). What cannot be seen with these sources (dark-pool volume, for one) is not
    explained by the engine.
  - Option contracts across a split: ONE central methodology (owner, 2026-11-28: "I do agree with building a
    central split handling methodology"; DECIDED, NOT BUILT; design in `~/claude-artifacts/checks/
    reconciliation-splits-2026-11-28.md`, an agent's, to be verified). The fact that a split occurred comes from
    the provider with the data feeds (owner: "ideally we get the fact a split occurred from intrinio … then we
    can trust but verify"): Intrinio's split ratio and ex-date (checked 2026-11-28: XLE 2025-12-05 ratio 0.5,
    AVGO 2024-07-15 ratio 0.1). For a whole split the clearing house's rule (OCC By-Laws Art. VI §11A, now Rule
    2803) gives the option terms from the ratio. The OCC memos become the verification beside the product, not an
    input. Adjusted (non-standard) contracts follow OptionMetrics (owner, 2026-11-28: "for robustness and so that
    people get the same number from us as others do"): stored as observed, flagged as special settlement, no
    implied volatility computed for them, the standard contracts carrying the surface. ONE methodology for the
    engine AND the reference suite (owner, on the suite's slow era: "one unified methodology for splits and …
    update the engine to handle them gracefully"): the suite re-walks every pre-split session of a 200-session
    window uncached, which is what made its checks of 2024-09 to 2025-02 take hours. "The proposal makes sense
    but we should check it": checked so far against the provider (catalog, 2026-11-28): ratios suffice for whole
    and reverse splits; for special distributions Intrinio states neither which part is special nor the option
    terms (EWJ: one record of 3.0614 against a strike reduction of 0.16), so those come from the chain itself or
    are marked a break. CHECKED against the code and real slices
    (`~/claude-artifacts/checks/split-methodology-verification-2026-11-28.md`; catalog): the design is changed in
    three places (the provider and the chain first, the clearing house as verification; adjusted contracts kept
    apart and flagged, not converted into standard cells; the reference suite included), and the owner adopted
    its three recommendations (2026-11-28: "yes go with recommendations"): (1) a special distribution's amount is
    the value measured from the chain, the clearing house's figure recorded beside it; (2) a whole split's
    ex-date is tested per contract: no book-level trigger, no re-keying; (3) workers discover an adjustment from
    the feed and the chain and core stores it, so it outlives the 21-session lookback; the two hand-kept files
    become verification only. Build list E1..E10 and F1..F5 in that file. Was open: adjustments Intrinio states no option terms for (strike reductions, non-whole splits, spin-offs);
    what happens to core's hand-committed OCC ledger and the engine's hand-kept adjusted-roots table; the second
    cause of the five sector funds' open-interest withholdings away from the split week.
  - Three speed changes to the M0 sensors, made BEFORE the one build so the method fingerprint has no seam
    inside the database (owner, 2026-11-28: "doing the three changes to m0 sensors now makes sense provided
    they make sense from an instrumentation engineers pov"; narrowed set confirmed; DECIDED, NOT BUILT): the
    IV-change calendar built once; one encoding per trace line on read, the canonical check kept; one traversal
    of the parent trace in IV-profile, verifying as it goes. Values identical, `method_sha256` moves. Left out:
    a text prefilter that skips per-line validation; dropping the per-chunk disk sync; removing the lattice
    price (values unproven). Triage: `~/claude-artifacts/audits/2026-11-28-optimization/triage/day-block.md`
    M1-M4, M7. Verified by one real day, every M0 body and receipt compared apart from the fingerprint.
  - Whole-day holds go (owner, 2026-11-28: "yes publish a hollow day but state it so we can assess after phase
    1"; DECIDED, NOT BUILT): the 10% missing-input hold (`vyreon-cli/src/exports.rs:769-777`, his of 11-13) and
    the fault-share hold beside it; the day publishes with its absences and the missing share stated, core
    alerts and retries. FIELD is computed on the members present with the count and roster stated ("FIELD has
    to be robust to this sort of thing or its going to be a problem so yes"; DECIDED, NOT BUILT; today 64 is
    hard-coded and ETHA's first bar is 2024-07-23).
  - The plan draft (`~/claude-artifacts/plans/phase1-rebuild-plan-2026-11-28.md`) is a fixed acceptance
    baseline: lines change only through its amendment log; VERIFIED needs machine-captured evidence (build,
    command, date, stored output with its hash). Not yet the plan of record.
  - The audit's questions answered (owner, 2026-11-28 evening; each DECIDED, NOT BUILT): a missing 15-minute bin
    does not withhold the day's summary ("a hole in an otherwise continuous sampling"; whether under 75% of bins
    withholds or labels is not settled); an unexplained share-count jump or non-whole depositary ratio
    publishes as reported, flagged ("shares can literally be printed on a whim"); price to book on non-positive
    equity publishes, flagged; a role that cannot exist that day is NOT APPLICABLE with its reason; an offered,
    unbid contract STAYS withheld ("a zero count is something to withhold"). Two reviews owed before the
    build: the tape-based guards as a group ("intrinios tape is not necessarily the exchanges tape"), and
    zero or NaN readings case by case (the owner is "sus about zero denominators": PATH-L03-L07 reads
    ZERO_DENOMINATOR on all 64 assets on all 94 days of the first build). Lines 1.5, 1.6 and 2.3 to 2.9 of the
    plan draft.
  - How the tape is treated (owner, 2026-11-28: "i agree wholeheartedly with how the instrument engineer would
    treat it"; DECIDED, NOT BUILT; plan draft line 1.5a): the tape is the raw signal, the daily figure a
    separate totaliser; each published for what it measures; the tape-to-official ratio a calibration reading,
    never a gate; where in the day the loss sits is recorded with it; two definitions of a price are recorded,
    no winner; a lasting shift in the capture ratio is a change of instrument and marks a break (hypothesis to
    test: about 0.5 in 2024, about 0.94 in 2026, from three days). The tape review is a calibration study.
  - Missing 15-minute bins settled (owner, 2026-11-28: "The proposed settlement will work and is sufficient";
    DECIDED, NOT BUILT; plan draft 2.3): (1) a bin is present or absent, nothing filled, interpolated, scaled
    up or carried; (2) every summary arithmetically defined on the bins present is published with the count
    and the list of missing bins; (3) totals and extremes over a day with a missing bin are labelled as bounds;
    (4) a reading tied to one bin is absent when that bin is; (5) a summary counts as complete at 75% of
    scheduled bins or more (20 of 26; 11 of 14 on a half day; the EPA rule for a daily value from sub-daily
    samples, from memory, to be re-read and cited when built). How often bins are missing is an observability
    gap to close in core (owner: "something that we can measure going forward"): plan draft 5.13.
  - Recorded observations follow the measurement convention (owner, 2026-11-28: "i agree with recorded
    observations following conventions, this is a big observability upgrade"; DECIDED, NOT BUILT; plan draft
    4.12.4): a check's figures are roles marked as observations; each value carries a list of qualifier codes
    from a small fixed vocabulary; the states do not grow (no "suspect"). Built first: it changes the stored
    format through engine, core, API and suite. From the owner's outside review of the draft, taken into it:
    acceptance assertions written and read before implementation; temporal and capture completeness kept
    apart; bounds given a direction; the coverage census fixed in code before the canary, a zero denominator
    counted as undefined and not relabelled; the canary split into representative and edge days.
  - NOT adopted: keeping intermediate results (it filled the owner's disk in earlier testing).
  - Being verified, not decided: whether taking the history pieces out of the backfill day also removes the
    first-day option download (39 min) and lets days run in any order.
  Still under discussion, NOT decided: which standards to adopt (volume scope: regular session or the whole
  consolidated day; the macro series as levels, rates of change or both; point-in-time vintages), and whether a
  few known-wrong cases stay withheld. The owner asked for a reading of `/home/diggz/market-research` (the
  product's original design) before choosing.
  **Backfill stopped 2026-11-28 12:09 MT** (`vyreon-core backfill stop`, the flag in `core.queue_control`): the
  twelve day blocks 30091–30102 cancelled as LEASED. NOTE: the owner approved a DRAIN (each worker finishing its
  day); core has no drain outside a build hand-over (C-077), so the stop ended the days in flight. The nightly
  (priority 1: 30110, 30111, 30103) is untouched. `backfill resume` clears the flag; blocks are scheduled again
  by hand.
  **IN FLIGHT AT 2026-11-28 15:00 MT (session paused on the weekly usage limit; nothing is being built):** the owner asked
  for ONE full plan, written here as "Resume here", so implementation can move to an Opus session; this file is
  to be tagged and pruned as part of it, and the plan shown to the owner before it becomes the plan of record.
  It waits on two read-only agents whose files may or may not exist yet: `~/claude-artifacts/checks/
  reconciliation-field-derived-2026-11-28.md` (FIELD and derived families) and `~/claude-artifacts/checks/
  decision-audit/remaining-2026-11-28.md` (the skimmed engine decisions and core's log). If a file is missing,
  that reading is still owed. Inputs for the build list: `decision-audit/consolidated.md` section A; the
  `reconciliation-*` files; `split-methodology-verification-2026-11-28.md` 5.3 (E1..E10, F1..F5); the two
  optimization triages. Each item: what changes, files, size, dependencies, wrong against what, the real-day
  evidence. Owner on its form: "as detailed as possible so that we can essentially blip through it line by
  line": one checkable line per unit of work, in build order, each ending in a state (decided / built with
  its commit and test / verified on a real day). Also owed in it: the cost against the $750 ceiling (month to date $435.43 at the 2026-11-28
  billing reading) and the owner's open decisions.
  **THE ORDER FROM HERE (owner, 2026-11-28; step 1 rewritten the same day when its scope had grown, and step 3b
  added: "we should make that step accurate"):**
  1. **The fix pass: stop the engine withholding the day's data.** The cut line for what belongs here: a guard
     changes BEFORE the rebuild if it withholds a value that is the day's data (the data arrived, it is for that
     day and instrument, and the number can be computed); whether a sensor's method is the best one waits for
     step 3b. It has six parts:
     a. Reconcile each sensor family, design against build (volatility, tape-read intraday, option activity and
        trades, company and macro: done 2026-11-28, files `~/claude-artifacts/checks/reconciliation-*`; cross-asset
        FIELD and the derived sensors: after these).
     b. Audit the decision log (the engine's 468 decisions: six chunks done and merged: 140 distinct live guards, 61
        contradictions;
        consolidation in progress; about 130 decisions only skimmed, and core's 95, still to read). Resolve by the
        rule recorded below (a standard that applies, then the intent, past rulings no authority, with the data).
     c. Build the changes: each guard that withholds the day's data is removed, turned into a recorded observation,
        or its definition reworked; decisions already made are listed under "Decided for the rebuild" below
        (built so far: D-569 on engine `eng-s4`). Write a status line on every superseded decision.
     d. Write each sensor's definition of record into `docs/SENSORS.md`.
     e. Core: the coverage scorecard and the sensor-went-dark alert (being built on `core-s10`), the tally of
        recorded observations (once the engine's record has a shape), the reference check as its own job over
        a sample of about 100 days after the base build, the store of discovered option adjustments,
        and the unreleased branches core-s7 to core-s9.
     f. Optimizations from the Codex and Gemini optimization audits, only those that leave every published value
        byte-identical, after the correctness changes, each proven on the canary.
  2. Build the full phase 1 once, with every sensor publishing: a canary block first, then scale; the reference
     check of the sample as queued jobs once the base build is complete.
     **The gate for starting it (raised to 95% by the owner 2026-11-29; first set 2026-11-28: "id like to see all sensors for all assets at 90%+ coverage
     before we go through phase 1"):** a canary sample on the new build shows every sensor at 90% or better on
     every asset, counted by complete readings, from the date each sensor's data begins (option trades: our first
     capture; quote spreads: 2025-09-04; option activity: 2024-11-26 unless a volume-based form is added;
     expected earnings: about 2025-05), leaving out assets it does not apply to. The canary reuses days of the
     first build, spread over its twelve date ranges (about 24 to 36 days), so each sensor's change is measured
     on the same days. A sensor that misses is reported with its reason; the bar is not moved quietly.
     **Clear what the build will replace, after the canary and before the full build (owner, 2026-11-28).** Delete
     from the cluster database the published days the new build is about to overwrite: the 93 days of 760a8760
     and the earlier test builds' revisions (2026-11-28: 26 builds, 452 revisions, 32 GB of a 246 GB volume),
     "so we dont mix stuff or accidentally eat our storage". After the canary, "so that we can access the data up
     until its not necessary" (the 93 days are the canary's "before"). KEEP: the nightly captures (the archived
     perishables above all), the tape caches, and the run's own records (leases, requests, problems). Workers
     keep no transient data, so there should be little else. NOT DONE, and not to be done on this entry alone:
     deleting data needs the owner's word at the time, on a preview of exactly what goes (builds, revisions,
     gigabytes), after a verified backup.
     **Published to the database is not published to readers (owner, 2026-11-28).** The push is for the database:
     "we can always go back and un-publish after phase 1 but we cannot publish a day we didnt compute"; the two
     have "different scope and risk profiles". So, when in doubt, the engine publishes what was measured and
     records what was observed; what readers are shown is decided later, per recorded observation, at the family
     review (3b) and in Reporter. The one limit: never publish what was not measured (no fill, default, carry-
     forward or substitution), since that cannot be told apart afterwards.
  3. Run the history passes on top of it, and examine the history layer by the same coverage statistics (complete
     readings, per sensor for every asset, the 80% floor and 90% preferred): owner, "We will have to do the same
     coverage statistics examination on the history passes too".
  3b. **Review each sensor family on the built database** (owner: "once phase 1 is complete we can go back and see
     how all of our sensor families performed"). For every family: coverage by complete readings per asset
     against the floor; what the recorded observations show (how often each check would have fired, and by how
     much); the values that look wrong and why. Decide for each sensor whether its definition stands, needs
     rework or needs a standard. Everything the fix pass marked "after the rebuild" is settled here (the audit's
     unclear and rework items among them). Changes that follow are applied by recomputing single sensors (the
     plan of record's step 3), not by a third build.
  4. Integrate Reporter against the built database and list what is blocked (an empty plot is blocking): step 2
     of the plan of record below.
  5. Then the reader-facing work: the free reports structured for direct citation; a marketing page for the paid
     reports built on their workflow relief (speed, signal triage, historical context).
  The plan of record's steps 3 to 7 below (single-sensor recompute, repairs in priority order, the catalogued
  issues, the "what needed an agent" list, the sweep's unsettled items) still stand; where they overlap this
  order, this order is the newer.
  **Method for the second pass (owner, 2026-11-28: "for all sensors for the next build we want to systematically
  go through and undo whatever guards are causing them to be withheld"; started the same day, before 100 days):**
  1. Sort every stated withholding reason (36 on the non-FIELD sensors over 92 days:
     `~/claude-artifacts/checks/phase1-run/withholding-reasons-latest.tsv`) into three classes, each with its code
     location, its decision and its evidence base, by reading the code and not the reason's name: (i) a guard (the
     data is present and the engine declines); (ii) missing on our side (an input not captured or fetched);
     (iii) missing at the provider (a stated absence). Read-only; three agents by family, results in
     `~/claude-artifacts/checks/reason-classes-2026-11-28-*.md`, each verified before it is used.
  2. Guards become recorded flags, so the value publishes; class (ii) is investigated; class (iii) stands.
  3. Rebuild, then judge each sensor on its published values (coverage by complete readings; FIELD apart, as a
     derived cross-section).
  Whether and when the rebuild happens is still the 100-day evaluation's decision.
  **The owner's directions for that fix pass (2026-11-28, on the three reason-class files; "something to be done
  for the after-100-counts fix pass"; "My ideal result is that we build the database anyway, then we can
  investigate oddities"):**
  1. QUOTE_BOOK_ONE_SIDED: a provider absence; it stands.
  2. The 2% volume check (SOURCE_VOLUME_RECONCILIATION_FAILED): goes.
  3. The "no certificate" reasons: publish and report honestly what could not be certified; still to investigate.
  4. Tape against the official bar: investigate before deciding.
  5. Option-chain reasons: an established standard where one exists; a maths or definition correction where it
     is a zero denominator.
  6. A rebased input series (the macro sensor): a robust, standard way to handle rebasing.
  7. Company sensors: examine how each withholding is classed; filings are sparse by nature.
  General (owner): "wherever we are having issues publishing data we need to look for established standards";
  the aim is generalizable sensors that can be turned on and left on. Standards research with sources:
  `~/claude-artifacts/checks/standards-2026-11-28.md` (in progress). The three class files are agents' readings:
  each row is verified before it is acted on (verified so far: the dates of rows 1 and 2, PATH-L03-L07's zero
  denominator, the macro input's change on 2026-11-24).
  The owner's aim: an MVP that publishes. Coverage of 80% per sensor allows about one missing day a week.
- **Fixes during the run (owner, 2026-11-27):** fixes are made on branches as found; nothing is released (no
  engine image, no core image) until phase 1's day layer is done, except the per-second request bound if provider
  refusals recur. **Unreleased fixes, kept current here:**
  - RELEASED 2026-11-27 11:56 MT (the agreed exception): core image 4789dcd = main + core-s6 (C-099), with
    `VYREON_CORE_INTRINIO_PER_SECOND` = 30, after provider refusals recurred (10:01, 10:07, 11:33, 11:45 MT; 393
    in all). The restart caught the twelfth block's pod in its first minute (day-block-dh8dc-csl9t, job 30102:
    "tape caches ... vyreon-core: error sending request", exit 1); its lease must expire before it is handed out
    again. core-s7 and core-s8 below do NOT contain a release of their own: they still sit on core-s6's commits and
    are unreleased.
  - core `core-s7` (same worktree, from core-s6, head 1f8fa6e): C-100, the channels' wording (holes where an id
    was stripped; the worker-death line; days published per progress post; the spend line's age and no negative
    rate; whole readings withheld beside the "% of readings"). Verified by the coordinator: full suite 283 passed,
    0 failed. Not run against production. Releases together with core-s6 (it contains it).
  - core `core-s8` (same worktree, from core-s7, head 54d55ff): C-101, nothing pauses the queue by itself: a tape
    job out of attempts and a refused bundle are contained to their job and day (migration 0071: table
    `core.bundle_refusal`; view `core.claimable_job` no longer holds day blocks behind a FAILED tape job). Verified
    by the coordinator 2026-11-27 11:38 MT: full suite 284 passed, 0 failed; the only remaining caller of
    `work::pause` is the operator's command (`vyreon-core/src/main.rs:458`). It changes what the queue hands out:
    NOT run on the cluster; a day block capturing its own tapes after a failed tape job has not been watched.
    Contains core-s6 and core-s7.
  - core `core-s9` (same worktree, from core-s8, head 514f57a): C-102, the reference suite runs 6 processes on a
    worker (`VYREON_REFCHECK_JOBS=6` in `50-keda.yaml` for `day-block`, `day-block-daily`, `refcheck`), after four
    workers were OOMKilled in a check (8 processes of ~1.5 GiB plus the worker against a 12 GiB pod). A manifest
    change only; it reaches workers started after it is applied. NOT applied, not run. Contains core-s8.
  - core `core-s10` (same worktree, from core-s9, head 7a6b6fa, pushed, not merged): C-103, built 2026-11-28 by
    an agent (its report: 285 tests of core-db, core-api and vyreon-core pass, 0 fail; not released; not verified
    on a real day; never read a production row). (1) `vyreon-core scorecard <profile> [<first> <last>] [<build>]`:
    coverage by complete readings per sensor for every object, from `core.withheld_tally` and the key columns of
    `vyreon.measurement` (no bodies; 10 s over 597 sessions of copied rows on the laptop), and one line in the
    digest's Run block. (2) Problem kind SENSOR_WENT_DARK (migration 0072): a sensor complete on at least 16
    objects the session before and stating one same reason on 90% of them opens a problem, resolved when it
    publishes again; compared by adjacent represented dates, whatever build published them. Open, to settle
    before release: the scorecard, line and alert read base revisions only (the day-local and history layers are
    to be added: the owner wants the same statistics on the history passes); the digest line names the 80% floor
    where the gate is 90%; each historical dark episode would alert as a backfill publishes it; the constants 16
    and 90% are untuned; the Terms line on the coverage goal below still says "over its asset-days".
  - TO DO (core, observability rule): a watch check for a measurement that goes from published to withheld on
    nearly every asset between two days (CDD-MACRO01's industrial-production input changed base on 2026-11-24 and
    part of the sensor was blank on all 64 for four days with no notice). TO DO (engine): the macro unit guard's
    governed base (the series now reads 2022 = 100 by an agent's provider read, to re-check), then re-capture.
  - TO DO (engine): the worker sizes the suite's process count from the memory it has; the suite's own log goes
    to the archive; profile the suite's single-process first stage (hours on the 2024-09..2025-02 dates).
  - TO DO, from the decided-not-built sweep (owner, 2026-11-27: "1-4 are very much to be done if possible";
    catalog entry "Decided and not built"): (1) the live-day trades-API capture, its use to be designed again
    under the 2026-11-26 direction (publish with the gate recorded, a robust definition) before it is built;
    (2) done: `PROVIDER_FAULTS.md` P-04 corrected; (3) D-404's skip-and-state for the EVC history view
    (`day.rs:1150`); (4) D-396's missing rows against the snapshot, first establishing whether it is the cause of
    VS-O04's unknown open interest (D-517); (5) the recompute rule (core's planner still selects by method
    version): before recompute is switched back on, or replaced by deliberate scoped recomputes. None started.
  - engine: none yet. Known and not started: the reference check's own log is in no archive (D-566 note); the
    stage-1 audit's leftover operations findings (catalog items 11–30).
- 11:26 MT: 11 blocks running, 1 queued, 3 days published on this build (2026-09-17, 2026-09-18, 2024-07-09), no
  restart, no refusal since 10:07. First pace inside a block: about 195 min a day (catalog).
- 12:18 MT: all 12 blocks running (job 30102 recovered by itself, attempt 2, pod day-block-fhj6v-85xnn); 5 days
  published on this build, 0 engine faults; no provider refusal since 11:45 with the per-second bound at 30 (the
  most granted in any second: 30; 1,200 to 1,620 requests a minute).
- 13:52 MT: 11 days published, 0 engine faults, 12 blocks running, no restart. Refusals returned at 13:49 and
  13:51 under the per-second bound (28, against 49 to 179 before it): the bound did not end them; cause still
  not known (catalog). Nothing failed.
- 14:55 MT: 14 days published, 0 engine faults, 12 blocks running, no restart, no failed job. A third episode of
  refusals under the per-second bound at 14:44 (175, 159 on `/options/interval`, three workers in the same stage):
  596 refusals in all today. Catalogued; nothing failed; not acted on.
- Run diagnostics are kept as data, one row per check (owner, 2026-11-27: "keep monitoring and cataloging run
  diagnostic information"): `~/claude-artifacts/checks/phase1-run/snapshot.sh` (read-only) appends to
  `snapshots.tsv` there: blocks by state, days published, engine faults, days in the last hour, refusals, worker
  deaths, pods and restarts, peak process memory, median compute and download minutes, requests and budget waits
  in the last hour, open problems. Run it at every check. Per-day detail stays in core (each day's run report,
  `vyreon-core steps <job>`, `vyreon-core timings`, `core.provider_refusal`).
- 16:28 MT: 22 days published, 0 engine faults, 12 blocks running, no restart; no refusal since 14:44. THREE
  blocks are idle waiting on long reference checks (2024-09-18's for 170 min; core raised NO_PROGRESS for job
  30093): catalogued, HIGH; not acted on (the checks are working, deadline 600 min).
- Found 2026-11-28 06:24 MT (`core.job` 30104–30108, `vyreon.day_revision`): five ordered passes DID run on this
  build, for 2024-07-09, -10, -11, -12 and -15. They were created Fri 11:11 MT and each ran when its day
  published, taking 1 to 4 min from the day's publication to the derived revision. How they came to be created
  (which command or automatic step, and why only these five) is not established; the days from 2024-07-16 are the
  17 the NOT_DERIVED problem lists. So the line below is true of every other session, not of these five.
- NOT scheduled yet: the ordered passes (the history layer). The plan says once, oldest-first, after the day layer;
  schedule them when the day layer is well under way (`vyreon-core schedule ordered-pass`), not before reading
  C-046/C-062.
- The two test days: canary 2025-12-10 on a51cb572 published 01:08 MT, 252 min, 0 engine faults, job DONE 02:40
  (reference check: 94,363 checked, 2,482 failed, 230 unexplained). Re-run of 2026-11-25 on c2397caa published
  02:12 MT, 281 min (download 127 with the 30-minute EXQ01 wait), revisions 261/262/263: 0 engine faults (168 on
  the afternoon's nightly), 9 provider absences; ACT01 back on all but 2 assets (LQD, MDY: MISSING_REQUIRED_INPUT
  on 2 roles); PCR-UQTR-I01 publishes (no date-gate reason left); `run-logs`, `act01-auto`, `exq01-events` KEPT;
  no provider refusal recorded. Its reference check was still running at 02:42 (job 30089, draining).
- 02:55 MT: the 11-25 re-run's pod was killed for memory 42 minutes into its reference check, after the day had
  published (job 30089 DONE; its reference report is missing; catalogued, HIGH; core alerted). Not acted on:
  nothing stops publishing. Watch the nightly's check (next session queued Sat 06:30 MT) and block pods.
- A release script still polls at its step 12 for those two pods' ends (detached; harmless; `--from 12` resumes
  it if it died).
- THE COORDINATOR'S JOB NOW: monitor, catalogue (`docs/PHASE1_CATALOG.md`), investigate only what stops days
  publishing or loses evidence. Fix anything real an audit finds. Owed: the checkpoint after 10–20 published days
  (logs kept, steps, census, refusals, draw latency); numeric stop conditions proposed after the first day; the
  stage-1 audit's leftover operations findings; at the first recorded provider refusal, read its body.

**STATE AT 2026-11-26 20:10 MT (read this first; it supersedes the NEXT steps further down where they differ).**
- The 11-25 nightly published 19:28 MT and ended 20:05 MT (job 30062; its ordered pass 30063 done). The queue is
  idle; nothing is released yet. Running build still 714e47a3; core image still the old one.
- Found on that nightly (catalog, "During the run"): the download idled 59.5 min for EXQ01's cutoff; ACT01 lost 28
  assets to HTTP 429 (140 engine faults) at 1,540–1,770 counted requests a minute. Intrinio's usage endpoint:
  one limit, 2,000 a fixed minute for the account. Which limit refused: NOT KNOWN.
- Owner's calls this evening: (1) EXQ01 wait shortened (done as 30 min, not the 15 approved: the largest capture
  on record took 18 min; engine D-564, fd319730, pushed on `worker`); (2) re-run 11-25 beside the canary to
  recover the 28 assets (trades data lasts to about 12-02); (3) budget: record refusals, back off, reserve for the
  nightly, every user under one count; ceiling stays 1,900 unless these give no answer (then 1,750 or 1,800);
  (4) instrumentation 1–5 before the run (logs kept, fuller per-day report, step history, fault census, provider
  ledger); (5) "stop reactively attacking issues": from here everything else is a catalog line.
- BUILT, NOT MERGED: core branch `core-s2` (worktree `/home/diggz/wt/core-s1`, head 7ae990c): C-095 (refusals
  recorded, ceiling halved 5 min after a 429, nightly reserve 600, PROVIDER_THROTTLED) and C-096 (`run-logs`
  archive category, `core.lease_step_log`, `vyreon-core faults` and `steps`); migrations 0067, 0068; suite 276
  passed, 0 failed. Engine: a fork works in `/home/diggz/wt/eng-s1` on E1 (refusal reports to core), E2 (ACT01
  retries up to 30 min on throttling), E3 (pack and upload `run-logs` per day), E4 (per-day report: download
  parts, idle waits, memory, refusals). Its report is not in yet: verify it before merging.
- NOT SOLVED: the droplet's capture (`vyreon-capture.timer`, 12:00 and 02:00 UTC; 12:00 ran 2 h 43 min on 11-26,
  ACT01 and EXQ01 included, paced by itself) uses the same key outside core's count. Core is ClusterIP: the
  droplet cannot draw from it. Options for the owner: retire the droplet's capture once the cluster's archive is
  verified to hold the same (recommended), or expose core. Catalogued; not worked.
- Owner, later the same evening: ceiling 1,800 (core-s2 2fe13a2: the droplet's capture cannot be counted); the
  droplet's capture stays through phase 1 (its purpose is the nightly's safety net; it held all 64 ACT01 assets
  for 11-25); the run's rules and criterion 0 are at the top of `docs/PHASE1_CATALOG.md` (authorized).
- `docs/SENSORS.md` (2026-11-26): the map of all 94 measurements (inputs, parents, withholding reasons, the
  11-25 census read against it). Read it before judging a sensor's withholding; add what the run teaches there.
- MERGED since: core-s2 into main (7e697a7); eng-s1 into `worker` (a51cb572, pushed; the coordinator reran the
  eight touched crates: 949 passed, 0 failed). Evidence: `~/claude-artifacts/cluster-scratch/evidence-a51cb572.json`.
  Owner: the self-reporting work (digest summary, per-day flags from thresholds) goes in BEFORE the canary, built
  while the worker image builds; core is rebuilt once at the end.
- **RELEASED 2026-11-26:** core image a0240d8 at 20:48 MT (C-086..C-096; ceiling 1,800); engine build
  `a51cb572+acffd2a117e3` at 20:52 MT (the old build withdrawn; daily build set). Backfill lane resumed 20:52 for
  two single-day blocks only: job 30086 = the CANARY on 2025-12-10, job 30087 = the re-run of 2026-11-25 behind it
  (core's gate runs one block at a time until a real day publishes clean; a parallel run would need the nightly's
  priority set by hand in SQL, not done). Nothing else is queued. Phase 1 is NOT queued.
- Audits of the evening batch started 20:53 MT (Codex and Gemini; scopes `core-evening.md`, `engine-evening.md` in
  `~/claude-artifacts/audits/scopes-2026-11-27/`; reports in `~/claude-artifacts/audits/2026-11-26-evening/`).
  Triage blockers only.
- **Engine build `c2397caa+3933cc2a6d95` released 21:26 MT (D-567: the date gate retired; verified by the
  coordinator: 755 passed, 0 failed; tape caches stay valid).** The hand-over moved the 11-25 re-run to it: job
  30089, running since about 21:28 beside the canary (job 30086 on a51cb572, draining: it finishes its day; the
  release script waits at its step 12 until then, background task). So: the canary proves a51cb572; 30089 is
  c2397caa's first real day and core's gate for it. Phase 1 is queued on c2397caa after 30089 publishes clean, with
  NOTHING held out (the gate is gone). Evidence `~/claude-artifacts/cluster-scratch/evidence-c2397caa.json`.
- **Owner's standing rule restated 2026-11-26 late: "fix anything you find in audits... I'd rather fix things asap
  than let them exist quietly."** The run's "catalogue, don't react" covers what the run shows about sensors, NOT
  audit findings. Triage of the evening batch: core 14 real of 17, engine 18 real of 20, no blocker. Two forks fix
  all of them: core branch `core-s4` (worktree `/home/diggz/wt/core-s1`, C-098), engine branch `eng-s3` (worktree
  `/home/diggz/wt/eng-s1`, D-568; operations only, no label may move). When verified: core ships at once; the
  engine ships as the build phase 1 is queued on (its first block under core's ramp is its real day). STILL OWED
  under the same rule: the stage-1 audit's catalogued real findings (catalog items 6–30): the operations ones
  next; the science ones need method versions and wait for the fix pass unless the owner says otherwise.
- **Core image 60bf58a released 22:08 MT (C-098, merged core-s4):** all 14 real core findings of the evening
  audit fixed plus the uncertain one (real); the coordinator reran the suite: 280 passed, 0 failed. Migration 0070
  (additive; truncates the withholding tally so the watch recounts). Two budget changes, both at findings: the
  nightly's reserve is on from its ask; a lease whose validity ended over 10 minutes ago no longer counts. Both
  running blocks kept their leases. Census after the fix on 11-25: 83 lines (61 before). Left, said by the fix:
  `core.budget_lease` is never pruned (deleting rows is the owner's call); `watch::FAULT` reads one body schema
  only, so an engine fault stated inside a company or FIELD body would not count for the stop rule or the gate
  (hypothesis; it touches the gate).
- **Engine fixes ready, NOT released (22:40 MT):** `worker` = 760a8760 (D-568: the evening audit's 18 real
  engine findings, operations only, no label moved; the coordinator reran the eight crates: 955 passed, 0 failed);
  image `vyreon-worker:760a8760` built; evidence `~/claude-artifacts/cluster-scratch/evidence-760a8760.json`.
  Core main also holds 48cafad (a republished day's logs accepted), not yet in a released image. RELEASE BOTH
  only after jobs 30086 and 30089 have ended (the c2397caa release script still waits at its step 12 for 30086 to
  finish its day; do not overlap releases). Then queue phase 1 on the 760a8760 build under the ramp.
- **CANARY PUBLISHED 2026-11-27 01:08 MT (job 30086, 2025-12-10, build a51cb572, one cold day): 252 min** =
  download 98, plan and surfaces 35, intents 30, intent B 89, publish 1. Base revision 259 (2,853 slots) and
  day-local 260 (1,105): 0 engine faults, 0 counted withheld; no restart; no provider refusal. `run-logs` KEPT
  (4.0 MB) and `act01-auto` KEPT; the run report carries the new fields (fill parts, cutoff wait 841 s, memory,
  refusals {}). Memory: the container's peak reads 12,291 MiB against a 12 GiB limit (the cgroup's figure counts
  file cache); the processes peaked at 6,268 MiB and the largest child at 7,002 MiB. Its reference check was
  running at 01:16. The engine can complete a block.
- Audit reports are in (21:24 MT; Codex and Gemini, core and engine); two fresh readers triage them into
  `~/claude-artifacts/audits/2026-11-26-evening/triage/`. D-567 and C-097 were NOT in the audited diffs.
- Proposals for the fix pass (not decided) and the cost of a single-sensor recompute are in
  `docs/PHASE1_CATALOG.md`.
- (superseded by the lines above) the date gate on replay quotes (D-411 gate 3, `QUOTE_UNVERIFIED_FROM`)
  "should not exist".** A fork prepares its retirement on engine branch `eng-s2` (worktree `/home/diggz/wt/eng-s1`,
  D-567), first establishing whether cached tapes before 2026-11-06 stay valid. Not merged. When phase 1 is
  queued, HOLD OUT 2026-11-06..2026-11-20 until that ships, so those sessions are computed once.
- **Core update released 20:57 MT: image d2c0bb2 (C-097, merged core-s3):** withholdings counted per revision,
  a "To watch" line for flagged days, the digest's Run lines, `vyreon-core timings`. The canary's lease (job
  30086, pod day-block-pzmdf-kfqkf, started 20:53) survived the restart. A waiter reports when 30086 ends.
- (done, superseded by the line above) core branch `core-s3` (worktree `/home/diggz/wt/core-s1`), a fork building C-097 (the tally of
  withholdings, per-day flags, the digest's Run block, `vyreon-core timings`); read-only over stored data; ships
  as a core update when verified.
- THEN: merge `core-s2` into main and eng-s1 into `worker`; build both images; core release, `backfill stop`, worker release with new evidence; canary on
  2025-12-10 and the 11-25 re-run in parallel, the Codex + Gemini audit of this batch beside them (blockers
  only); freeze; phase 1; the checkpoint after 10–20 days.
- **The handoff's "cluster runs only core plus the nightly" was false (proven, core log + core.recompute_plan):** at
  14:43 MT the billing token made spend known, which released C-079's held recompute (plan 7); at 14:44:48 it queued
  17 sessions as 8 full day blocks on 714e47a3 (2024-07-16..09-05, 2026-11-23..24). **Cancelled 2026-11-26 ~15:58 MT**
  (owner: "go ahead and cancel things"), jobs 30078..30085; the nightly (30062, pass 30063) untouched; pods gone in 90 s.
  C-079 plans once per build (plan 7 SCHEDULED, busy {}), so it does not re-queue them. core-s1's C-087/C-091 stop flag
  covers this ("no recompute is decided" while stopped). Into the audit brief as a real case of automations conflicting.
- **The owner's run model (2026-11-26, replaces plan steps 3–5 below where they differ):** the canary runs ON a golden
  day (one step, not two); once it passes the system is frozen, scaled through core, and computes all of phase 1 while
  monitored, recording ALL faults; at the end the catalog of faults is evaluated: fix all, then recompute selectively
  if possible, fully if necessary. Owner: "We keep getting trapped encountering and diagnosing small issues, random
  decisions" — so until the freeze only what blocks the canary is diagnosed; the rest is catalogued for the fix pass.
- **The run is a characterization run, not serial reactive debugging (owner, 2026-11-26):** one constant build over
  the whole domain; faults are data, recorded complete (reason, sensor, asset, date, queryable from the database:
  checked at the canary); criteria written before the catalog is read. **The coordinator's job during the run
  (owner):** keep the run alive and the record complete; monitor progress; watch for anomalies; search for ways to
  improve. Scope (owner: both "are potentially scope expanders at this stage"): an anomaly means the run itself
  struggling (memory deaths, stalls, throttling, cost, days failing): assessed when seen. Everything else, science
  oddities and improvement ideas included, is one catalog line with its evidence, not worked during the run. Only
  blocker and operations fixes ship mid-run.
- **UUP dividend: RESOLVED, not a blocker (verified in the code, 2026-11-26 ~16:40 MT).** The owner remembered
  right: D-154 (2026-11-02) projects a commodity pool's (DBA, UUP) distribution from the trailing fed funds rate;
  production applies it (`h5_surface.rs` `pool_income_of`). The test fixture was fed last year's 1.3171 raw, a path
  production never takes: the 44-day expiry's WITHHOLDING is that artifact. Under D-154 (0.9657 vs 0.9269 paid) no
  expiry is outside its bounds and IV30 is 0.0723 all the same (engine test, eng-s1 2026-11-26; my first note here
  said ≈0.064 from D-154's old record: wrong for this build). 0.0723 is the upper part of what UUP's thin book allows
  (5.8–7.3% by an at-the-money calculation): quote uncertainty, CATALOG. Where D-154 misses badly (2024-07-11: 1.84 projected, 1.3171 paid) D-560
  withholds the expiry: a stated absence, not a wrong number. CATALOG (fix pass): replace D-153/D-154's projections
  with the standard forward from put–call parity (Cboe VIX methodology §3(a)(ii)); UUP's thin book needs a fallback.
- **Reference-suite rulings census** (`~/claude-artifacts/checks/refsuite-rulings-standards-2026-11-26.md`, agent,
  spot-checked): 63 rulings: STANDARD 10, OWN 44, RETIRE 6, UNSURE 2, REPLACE 1 (#7 SAR: TA-Lib reverses on a touch, the
  engine on a cross; changes published SAR values: CATALOG). Hammer family (#6, #39) vs TA-Lib's CDLHAMMER: CATALOG
  (TA-Lib wholesale or our own, on the population). Owner, 2026-11-26: the amassed owner rulings are likely overfit to
  sparse, picked dates; the populated phase-1 dataset is where sensors get examined and reworked.
- **STEP 1 (integration) DONE 2026-11-26 16:45 MT; STEP 2 (the audit) RUNNING:**
  - **Engine candidate = branch `eng-s1`** (worktree `/home/diggz/wt/eng-s1`, head 42a5d083): eng-s1b merged in
    (a4c0e83e); M0 pins renewed (D-562); D-561's test corrected (it failed on eng-s1b as committed: the handoff's
    "verified" was wrong there; the engine code was right); UUP production case tested; six unused suite rulings retired
    (57 left). Tests: the ten changed crates pass with the retained fixtures copied to `workspace/fixtures` (git-ignored,
    489 MB, from `/home/diggz/vyreon-engine/workspace/fixtures`; without them 47 tests fail "missing fixture"), except
    `the_m0_lockstep_leaves_a_bounded_worker_room` (laptop-dependent, not in the diff: CATALOG). Reference pytest: 292
    pass, 107 SKIPPED for captures not on the laptop (golden dumps): not run anywhere for this batch; the canary's
    in-worker reference check is what covers them.
  - **Core candidate = branch `core-s1`** (head 4371627): main merged in (main's 20-core.yaml settings kept); C-093:
    every progress post ends with "Running now: …", and the morning database line keeps "% of readings measured"
    (owner). Unit tests and the 208 database tests pass.
  - **D-560 census:** running on 7 saved sessions → `~/claude-artifacts/checks/forward-bounds-census-2026-11-26.txt`.
  - **Audit:** Codex and Gemini on both candidates, scopes `~/claude-artifacts/audits/scopes-2026-11-27/`, reports
    `~/claude-artifacts/audits/2026-11-26-stage1/`. Then triage, fix every real finding, release core (after a nightly
    has published), the canary on golden day 2025-12-10.
  - **Golden days (hypothesis, from engine DECISIONS):** 2025-12-10, 2026-01-14, 2026-09-18, 2026-10-16.
  - **AUDIT DONE, TRIAGED, BLOCKERS FIXED (2026-11-26 17:30 MT):** reports and triage in
    `~/claude-artifacts/audits/2026-11-26-stage1/`. Engine (Codex; Gemini gave no report: headless permission denial):
    22 findings, 1 blocker fixed (VS-IVS01 receipts stamped H5-SURFACE@25, now the stage's own label; D-563, head
    c60e2085). Core (Codex + Gemini): 30 findings, 8 blockers at 5 sites fixed (C-094, head 95e8912; suite 273 ok):
    recompute OFF for the run; the fault count (never NULL, direct owners read, C-090's "every asset" amended); counted
    every minute; apply-core.sh refuses a lagging daily build; "Running now" counts every kind. Everything else:
    **`docs/PHASE1_CATALOG.md`** (30 items; the one file the owner opens).
  - **NEXT:** (1) the owner's two calls below; (2) merge core-s1 → main and eng-s1 → the release line; (3)
    `release.sh --core` once no nightly is mid-run, then `vyreon-core backfill stop "<reason>"`; (4) the engine through
    release.sh; (5) the canary: a one-day block on 2025-12-10, read as the plan of record says, plus the nightly on
    the new build and the record check (every fault, disagreement and absence queryable from the database); (6) freeze,
    schedule newest-first, the ramp. VYREON_CORE_RECOMPUTE goes back "on" only after the run.
  - **Owner's two calls, decided and landed (C-094 amended, 2026-11-26 ~17:40 MT):** the canary test is "can the
    engine execute a small block": the gate holds the ramp only for a measurement faulted on every asset (the
    coordinator's one addition); a local fault is a catalog line. No count of failed days pauses the queue ("the
    nightly should never get paused").
  - **Merged and built (17:50 MT):** core main 64fbe76 (image `vyreon-core:64fbe76`, release dry-run clean); engine
    release line `worker` = c60e2085 (image `vyreon-worker:c60e2085`); evidence for the worker release:
    `~/claude-artifacts/cluster-scratch/evidence-c60e2085.json`. WAITING for the 11-25 nightly and its pass to finish
    before `release.sh --core 64fbe76` (C-088 is in this release).
  - **The canary is also the benchmark (owner):** time by stage, memory peak by stage against 12 GiB (D-515's first
    real block), requests and throttling, where the node idles (download concurrency). Improvements found go to the
    catalog with their number; an operations-only setting may be proposed before scaling.
- **Owner request:** live jobs in the progress channel: done on core-s1 (C-093).

## Steps to the MVP (the list shown to the owner on a status request; keep it current)
**DATED COMMITMENT: the paid pilot (live on www.vyreonlabs.net/early-access, read 2026-11-16).**
One customer has paid USD 10 for four weekly email issues on Sundays **2027-01-10, 01-17, 01-24,
01-31** (sales close 01-09; automatic full refund if issue 1 is not sent by 23:59 ET on 01-10;
refunds on request to 02-07). Promised: all 64 securities; readings flagged when far from the
security's typical level AND in the top or bottom tenth of its last 63 sessions (the engine's
`unusual.rs` WINDOW = 63, robust z: matches); "what could not be measured, and why"; data through
the latest session; no signals or forecasts. So by 2027-01-09 we need: (1) history back at least 63
sessions before 2027-01-08 (phase 1 covers it); (2) **daily go-forward runs** computing each new
session from the build onward (built and running since 2026-11-23, C-051: core queues T at 07:30 New York the
next day; KEDA's `day-block-daily` starts it (C-066); CronJob `daily` suspended as the fallback (C-068); deadline
alerts from `VYREON_CORE_DEADLINES_FROM` 2026-11-30); (3) Reporter producing the paid issue from core's API, sent
through beehiiv. Owner, 2026-11-16: the deadline will be met; target free reports live in December
2026. Intrinio's Startup tier is required for redistribution rights and covers free and paid reports
(bought 2026-11-26, below); ideally free and paid are ready together. Google Ads all-time
(prototype): 1.58M impressions, 156k clicks (CTR 9.88%).

**Sequence (owner, 2026-11-21): phase 1 → verify phase 1 → Reporter → web; then the launch decision
and the ads.** The paid issues go by email, so they depend on Reporter, not on the web rebuild. Reporter starts once
the database progresses smoothly (seven ways, 2).

Done:
1. [2026-11-13] Two-day cluster trial (6 h 57 min cold). [11-16] Engine ready for the build (audit rounds a–k).
2. [2026-11-17/18] Cluster verification days; two-week sample 2026-11-02..13 (10/10; Cboe, EDGAR, Tiingo, FRED).
3. [2026-11-19] Bulk option files equal the API; tape caches verified by sample (C-059).
4. [2026-11-21] Three optimization passes; byte proof 11,870/11,874; D-412 close from the listing market's print.
5. [2026-11-22] Test block; KEDA + autoscaled pools; backups to Spaces with a passed restore drill (C-067).
6. [2026-11-23] Daily runs on; core watch, progress channel, plain-language Discord (C-065, C-072, release 4).
7. [2026-11-24/25] release.sh, REFCHECK re-runs, budget-aware KEDA, JOB_THRASHING, NO_PROGRESS (C-073); scoped
   recompute REPUBLISH (D-462/C-074); draining release (C-077); spend watch (C-078); recompute after a method change
   (C-079); fast reference check (D-466, ~12×).
8. [2026-11-25] Full-engine Codex audit remediated (D-469..D-514, ~116 findings); engine frozen at 93a04676; 880
   tapes re-captured under the new reader identity (C-083); two systematic faults caught by the one-day gate and
   hot-fixed (90e2f228, 714e47a3).

Next:
1. **Phase 1, the build** (plan of record above; range and depth C-060): stage 1, the gate, production newest-first
   under the ramp; ordered passes after; the whole-store gate. Range: 597 sessions, today's values final (warm-up
   chain 596 = flag-line pool 252 + z 63 + sma_30 29, then the 252-session weekly baseline).
2. **Verify phase 1** (owner, 2026-11-21: "We do phase 1, try to break it, fix what breaks, then move towards
   Reporter generating free+paid reports, and go live with web"; "worth proving this system as much as possible"):
   1. History reference check as the whole-store gate (`tools/reference`: z-scores, percentiles, one-year windows,
      flags, technicals, EVC baselines) and (d) the flag-agreement test (`tools/external/README.md` "Flag
      agreement": D-070's percentile half on the 14 Cboe pairs, both directions ≥ 0.80 with ≥ 10 index-extreme
      sessions; VXSLV/SLV and VXFXI/FXI on 63-session panels only). Bands are not moved after the fact.
   2. Continuity plots for the owner's eye: every sensor × asset (jumps the market did not make, breaks at
      code-change dates).
   3. Event walk around each real event: splits and reverse splits (NVDA, ETHA, AVGO), WMT's listing transfer
      2025-12-09, special dividends (EWJ 2025-12-16), every early close, the P-23 era boundary 2025-11-26, the
      bulk-file fault days (P-20, P-21), the 2025-12-05 ETF splits.
   4. Determinism at scale: random sessions re-run on another node, byte for byte with provenance masked
      (`~/claude-artifacts/checks/byteproof/compare.py`).
   5. Look-ahead audit: nothing uses data stamped after its cutoff (filings, macro releases, restated captures).
   6. Failure injection: kill a node mid-day; restart core during a publish.
   **Rule census (owner, 2026-11-16):** "with agent driven development on things of this scale ... we just sort of
   accumulate rules over time and the result can be an unfortunate agent stuck in spaghetti constraints". Never
   fired, fired only on its origin case, or contradicted by the population → retire or merge; prune agents'
   instructions the same way. No rule tracking is added ("feels like complexity that will cause problems ... If
   rules are being applied on some days but not others then we shouldnt be doing it"): the census reads the outputs
   (absences by reason, per sensor, asset, date; continuity). **Origin (owner, 2026-11-21):** every rule was
   written on ~40 sparse dates; the build is the first population. "We are building a measurement system, we don't
   want one-off handling, we want generalizable sensors." **The target (owner, 2026-11-22): patches fitted to a
   case, not standards applied to rare market events** (OCC adjustments, early closes, specials stay). Criteria
   written down before the census is read. The census covers the machinery too (job kinds, interacting
   automations; AGENTS). Event rules to census (owner, 2026-11-16): first chain, strike adjustment, OI outage, split
   and rename translation, receipt ratio, bank not-applicable, refused snapshot rows, capture failures, provider
   comparison classes; plus the whole-range missing-contract scan (raw deliveries, all 597 days). One sensor
   affected → single-sensor rebuild; many → full rebuild; decided from the evidence.
   **Coverage report (owner, 2026-11-23), with the census:** from the bodies: (1) overall share supported vs the
   80% goal; (2) by sensor × asset; (3) by reason class — structural, provider faults, ours; (4) monthly (era
   effects).
   **Phase-1 measurement report (owner, 2026-11-23), priority 1, 2, 3:** (1) right numbers (gate a's unexplained
   rate per day and sensor; gates b–d; determinism; no look-ahead); (2) continuity, incl. no step where the
   publishing build changed; (3) paid layer: flags per asset-week and week, calibration, persistence;
   (4) provider faults per 1,000 asset-sessions; (5) operations: time, cost, requests, retry rates, daily time to
   publish, alerts that needed a person.
   **Expected absences in range (not faults):** P-23 tape eras (before 2025-11-26 thin trades, before 2025-09-04 no
   quotes); replay quote widths withheld from 2026-11-06 (P-04, D-411); EVC01 quote-width flags from ~2026-06,
   volume flags from ~2026-09 only if P-04 is reconciled; QQQ 2026-09-28 (P-21); EMB histories short to ~2025-10
   (D-290); SAI-EXQ01 and M0-PRINT-SIZE EVENT_SOURCE_NOT_RETAINED before 2026-10-23; IBIT before 2024-11-19 and
   ETHA before its options (EMPTY_DELIVERED_POPULATION); ACT01 before the trade-count feed 2024-11-26.
   FIELD null-coordinates check (before launch, cheap): delivered FIELD-SUB01/SUP01/DIM01 and M0-FIELD-ANALYTICS
   slots have null reader coordinates — confirm intended (gap-scan finding 10).
3. **Reporter on the phase-1 database:** the gap scan's work list
   (`~/claude-artifacts/audits/2026-11-21-reporter-gap/reporter-gap.md`; 14 confirmed findings in today's Reporter,
   wrong numbers among them): 1. spec/profile reconciliation; 2. versioned ready-week manifests; 3. recorded core
   responses as fixtures (D-102); 4. projection outcomes failed / unavailable / private / stream-backed; 5. pinned
   week serving in core + paginated adapter; 6. free reports and FIELD panels repaired; 7. D-070 membership, 11
   rankings and peers in the engine; 8. weekly aggregates in the history pass; 9. 64 free editions + the paid email
   with the publish-time number check; 10. the headless job core calls; 11. core-owned delivery (web receipt,
   beehiiv); 12. qualification on two real weeks, then a full issue. Reporter branch `d397-own-analytics` (worktree
   `/home/diggz/wt/reporter-d397`, not pushed) is verified against a real revision before merging. Weekly comparison
   (owner, 2026-11-17): per sensor this week vs last on one chart, from derived-layer weekly aggregates. **Codex
   reviews the design too** (read-only): an accessibility pass and a utility pass. **Intrinio attribution required**
   on every page and issue that uses Intrinio data (below).
4. **Web rebuild:** the early-access site → the full free reports (64 per-asset pages), the paid product and its
   explainer. **Priority (owner, 2026-11-24): SEO/AEO first** — "ads is only a forcing function, it's not a natural
   draw"; requirements: (1) stable URLs, an evergreen page per asset plus dated weekly pages that accumulate; (2)
   answer-first summary, details and charts below; (3) schema.org structured data, sitemap each Sunday, fast static
   pages; (4) **derived measurements only — never raw Intrinio values or enough raw detail to reconstruct them**
   (Intrinio: "so long as our data isn't reproducible"); (5) explainer pages and reports linked both ways.
   **Maximum utility for human and machine readers; depth and accessibility (owner, 2026-11-23):** the product is
   the explained report, not the API; each measurement in one plain sentence, what is normal, what we cannot tell.
   **AEO and SEO both required** (owner, 2026-11-23); open: which AI crawlers to admit. **Page sketch (owner
   endorsed, 2026-11-23):** (1) summary: the week's 3-5 most notable readings by the flags' own scoring; (2)
   sections by theme, each opening with one plain sentence and one chart; (3) full detail incl. stated absences,
   with the structured data. Verification page (owner, 2026-11-18): each external check, its band, latest result,
   failures and fixes, plain voice (no "accurate", "audited", "institutional-grade"). Naming Cboe's indices waits on
   Cboe's permission reply (sent 2026-11-18); check Tiingo's and OCC's naming terms. Design inputs:
   `vyreon-reporter/docs/publication-design/`, `market-research/VYREON_PAID_CROSS_ASSET_PRODUCT_CONCEPT.md`,
   `~/claude-artifacts/website-plan-2026-10-12.md`, `~/claude-artifacts/literature/SYNTHESIS-*.md`.
5. **Launch decision:** proven unattended operation first (owner, 2026-11-22: explicit go-live
   criterion; the owner may be mobilized to field work for weeks): two weeks of daily runs, history
   passes and the Sunday issue with nobody touching the system, judged afterwards from the digest and
   the log; and the owner can restart the system after a bad day from the repository's runbooks, `health.sh`
   and Discord alone, with no agent (owner, 2026-11-22: not "the only one who knows how to run the system").
   Then security before launch, Reporter's output live on the web; then the ads (standing rulings).
   After it, or when wanted: deeper history (old snapshot layouts readable since D-251..D-254; the
   2023-01-18..03-07 gap needs a ruling), the FIELD campaign, social posting, CI.
   **Post-launch (owner, 2026-11-24):** automated social teasers of the week's top 1-3 unusualness readings (the top
   of the paid report's own ranking; deterministic templates; names that a flag fired and links to the report; never
   Intrinio data reposted). **Month-6 review (owner, 2026-11-24):** judged by trend on raw GA4 against the pre-launch
   baseline (~29 users/week): organic search growing 3 months running; readers returning; paid retained past months
   1-2; free → paid conversion; thresholds from observed months. First look early May 2027, before Intrinio's price
   doubles (~2027-05-24). Roadmap after launch (owner): repurposing research after phase 1, full history, then the
   forward-looking research and the no-signal line as PRODUCT_INTENT.md states them.

## Decisions waiting on the owner
- **Rulings census** (`~/claude-artifacts/rulings-census-2026-11-26.md`; 71 rulings: retire 24, engineering 24,
  intent 9, standard 8, keep 6, unsure 7).
  - The owner's five decisions are applied (8d0b685).
  - Next session, mechanical: retire the pure duplicates; turn the engineering items into C-numbers (11 already
    have one).
  - For the owner's glance: the 9 intent items (they go into PRODUCT_INTENT; the engine's copy is canonical, so sync
    both), the 8 standard items (4 citations were named from memory: Fowler "Two Hats", SRE book chapters, Saltzer &
    Schroeder, IEEE 1028; verify them before citing) and the 7 unsure.
- **Intrinio Startup — bought (owner, 2026-11-26 afternoon).** Intrinio moved the account to Startup effective
  2026-12-01 after our bug reports opened with untrue "commercial customer" wording (drafted on our side); since then
  bug reports state the data fault only — no company, customer or license wording — and the owner approves the text.
  Intrinio confirmed the deal by email as a 50% refund of the first six months' payments. The order form: 1-year
  term, auto-renews; $333/mo ×6, $666/mo ×6, then $999 (+5%/yr from month 25); billed quarterly in advance; +10%
  without auto-pay; 2,000 calls/min (unchanged: the plan's times stand); 3 websockets. Display to individual end
  users; commercializing the app is allowed when demand is not primarily the data and there is substantial
  analysis. **ATTRIBUTION REQUIRED: on any page where Intrinio data is used, the Intrinio logo or a reference with a
  follow backlink to intrinio.com** → Reporter, the web, the email issues and probably the social teasers.
  Advised the owner: get the refund into the order form or a signed addendum; ask whether email/social count as
  "the application", and about firms/institutions; ask about per-endpoint limits under 2,000/min (P-30). Email sent;
  replies delayed by the US holiday. Entitlements after the upgrade (access codes, 2026-11-26): all 16 of 2026-09-29
  kept, plus api, edi_otcb, historical_tick_otc_delayed. Also to ask Intrinio: an EEM 2023-12-20 dividend backfill and
  the by-day dividend/adjustment feeds (P-22).
  Drafted for the owner, 2026-11-26:
  - is there a concurrent, per-second or per-endpoint limit behind the 429s below 2,000/min? The owner suspects
    simultaneous requests;
  - can the REST limit be raised temporarily for the backfill? (Intrinio's FAQ: raised case by case.)
- The 7 forward offsets inside the parity band: verify before rule (1) lands; rule (3) drafted and tested first.
- RSS watchdog in place of the 2 GiB per-worker address-space cap (D-007; asked 2026-11-20).
- D-404's consecutive-gap limit (WMO uses 5 days): not ruled.
- D-495: surfaces before 2023-01-03 withheld until the calendar holds 2019 (outside phase 1).
- Optimization items that change an integrity rule or a diagnostic (Q01 source identity in history endpoints; the
  fill's A/B diagnostic; the prefetch nice switch). Low priority.
- Finer D-192 tenor containment (keep a one-year surface without its long expiries): an option, not done.
- Whether an absent dividend currency on a US listing may be read as USD (2026-11-16).
- The production droplet's 2025-12-10 store (177 withheld activity slots): rebind and republish on the owner's word;
  the droplet's retirement once the cluster's daily runs keep the perishable prints and its database is carried in.
- Deeper history: the 2023-01-18..03-07 snapshot gap. EEM 2023-12-20 (P-22): accepted and stated; the
  coverage-start rule (total-return windows before an asset's dividend coverage start are unknown basis) goes to the
  census.
- The day hold (10% of slots lacking a provider input): whether a held day publishes its good assets with the rest
  stated, judged on the build's held days.
- A tape-verify DIFFER (C-059), if one appears: recheck vs replace.
- After phase 1: every superseded old-build revision deleted in one cleanup (owner, 2026-11-22: "i would literally
  overwrite them or delete them"; preview first).

## Standing owner rulings that still govern the work
- **Spend:** ceiling **$500 in total** (2026-11-21, for phase 1 and its reruns; was $400);
  running total kept here, owner warned before a step passes it; billing alert declined
  (2026-11-21: "we will be watching"). Standing infrastructure is just "on". *[Retired 2026-11-26 (owner, census
  #6/#7): "worker nodes and test droplets … without asking"; slots scale only through core.]*
  *[Ceiling now $750 (owner, 2026-11-26): phase-1 brute force plus the fix pass; raise in steps rather than run
  unbounded. Worker slots scale only through core (AGENTS "Running the build").]*
- **Sequence (2026-11-21):** phase 1 → verify phase 1 → Reporter → web, Reporter work beside phase 1;
  phase 1 the priority (2026-11-17: "The database build is 10-ish days alone for phase 1. Then we can
  sprint towards live launch readiness."). Phase 1 = 2024-07-09..2026-11-20 (C-060, owner 2026-11-21; was the newest two weeks, then back to 2025-04-10);
  deeper history after launch (2026-11-16). Universe: the 64 for a long time, robust to renames and
  delistings (2026-11-14). FIELD campaign after the build; only structural changes before it.
  *[Reporter starts once the database is progressing smoothly (owner, 2026-11-26, seven ways 2).]*
- **Phase-1 QA (2026-11-21):** the plan, gates (2026-11-18; per day and whole store since 2026-11-21) and censuses in the launch brief;
  no rule tracking added (2026-11-16). *[The launch brief's QA plan, gates and census now live in Steps, Next 2.]*
- Free and paid together ideally, free first if need be (2026-11-14).
- **Reporter (2026-11-21):** a job core runs on the core node, called only when the week is
  published and checked; reads core's API inside the cluster; core pushes pages to the web and the
  paid issue to beehiiv; the web only receives and serves, holds no credential into core, never
  calls in (2026-11-17); not on the web droplet ("the public web is the attack surface"). Reports
  publish on Sundays without user intervention (2026-11-16).
- **End state (2026-11-21):** two permanent machines, core (always-on node: database, core service,
  scheduling, archive, Reporter) and web (serves what core pushes); workers on demand. The
  `vyreon-engine` droplet retires once daily runs are live on the cluster, its perishable captures
  archived through core and its database carried in.
- **Readable, checked reports:** verification in the marketing (2026-11-18: "we definitely need to
  expose what we are doing in the marketing. Major verification and checking areas should all be
  highlighted on vyreon-web eventually"); the explainer shows a real sample issue, price, refund
  terms and the verification record (2026-11-21); plain voice; a publish-time number check.
  Owner, 2026-11-21: the aim is reports that are readable and verifiable, not "not looking like AI"
  (that framing "is an absolute trap"); explain freely, never invent a number (vyreon-reporter
  README "Owner direction: readable and verifiable", 9e769bf).
- **Ads (2026-11-21), after free + paid are live:** free reports link to a paid-product explainer;
  ads advertise only the explainer (the prototype's lesson: a landing page with nothing real to
  show); judged on purchases and cost per sale in budget tranches, stop rule fixed before spending.
- **After the MVP (2026-11-21):** automated social posting of highlights and unusual measurements
  (same number guard and voice); CI as the home for agentic loops once there is revenue. First goal:
  the system producing money.
- **Change control:** byte identity retired (2026-11-18: "Byte identical is based on the assumption
  that the current system is perfect. We are repeatedly proving it is not"); image diff: float noise
  (~1e-12) reported, anything larger tied to a decision, no silent state change, changed flags
  explained; optimizations and value fixes in separate commits. *["phase 1 from one image" retired 2026-11-26
  (owner, census #35): blocker hotfixes through the gate are allowed (AGENTS).]*
  Optimization passes repeat while the measured gain pays for the effort ("reality judges").
  *[Production: science frozen, only blocker and operations fixes ship mid-run, each through the gate (AGENTS
  "Running the build", owner 2026-11-26).]*
- **Audits:** C-041: every verified finding fixed; only one above the cut line (a wrong number in the
  database, or only a full rebuild corrects it) holds the step; failure-surface audits after a real
  fault. At most three agents at once on the laptop. *[Retired 2026-11-26 (owner, census #40/#41): the
  operations-feature audit stop (its end condition was met) and "D-412's build cut", which was the coordinator's
  own (commit 769c911: "(mine)").]*
- **One audit per release (owner, 2026-11-24):** "make all changes, THEN audit once (both codex and gemini), then
  commit"; "fix everything the audits find … repeated audits is not helping. Time is not a valid reason to half ass
  things." ONE audit by both per release; EVERY real finding fixed (ordinary and rare), verified by tests and real
  data; no second audit round ("if it's rare that is converged": rare findings trigger no further round, they are
  not skipped). A rule for this stage (pre-launch), revisited after launch. "Every finding that we validate with our
  data is one less bug to go live." A finding claiming a wrong number gets an occurrence count in the published DB
  before it can justify a hand-over.
- **Data sources:** bulk option files where they exist and match the API (2026-11-19); provider
  analytics from the bulk files' first computation; readers get only the engine's own IV/Greeks
  (D-397); volume in whole contracts, exposure share-equivalent, each role stating its unit (D-390);
  CPI the unrevised `$CPIAUCNS`, INDPRO and expected earnings state their basis (2026-11-16); curve
  H.15 → Intrinio `$DGS*` → FRED API (D-105); close from the listing market's print (D-412).
  Stay on Intrinio (2026-11-22). Market conventions (2026-11-22: "Go with the market conventions for sure"):
  D-439..D-441, D-080.
- **History windows (2026-11-20, D-404):** compute over the sessions present, never interpolate,
  state each missing session, withhold only comparisons needing a missing endpoint; floor 75% of a
  fixed span (40 CFR Part 50 App. K §2.3, App. T §3.1; "scan back is going to produce weird
  behavior"); history-window sensors only. EVC01 189 of 252 plus its 20-sample minimum ("requiring
  75% coverage for the history required to compute a sensor requiring history is sensible"). The
  80% coverage target is a goal, not a rule.
- **Recompute (owner, 2026-11-26, census #58, replacing 2026-11-24's "OR a method version changes"):** recompute
  only where published values change. A day whose values do not change keeps its older method label (truthful).
  When it cannot be told whether values change, recompute. After phase 1: scoped recompute (D-104/D-462).
- **Reference checks:** on every computed day in the worker before raws are deleted (2026-11-18);
  tape owners by the tape worker's verdict; pre-verdict caches "cache code verified by sample".
- **Operations:** workers stateless and credential-free, core signs one-object upload URLs
  (2026-11-17); restatable captures kept write-once in core (C-043); Discord one alert per problem
  and a 09:00 MT verdict digest ("I want to open it and immediately know if i gotta go look at it or
  its running ok"), channel only; availability needs are minutes; no AI in the production path.
  Discord in plain language (2026-11-25): no job/lease/build/decision codes; 🔴 only when the owner is needed.
  Provider retries exponential with full jitter, honouring Retry-After (2026-11-24, D-461). Automation debts ride the
  next release rather than costing an extra hand-over (2026-11-24).
- **Standards (2026-11-14):** the published standard first, cited; an owner decision is the last
  resort; a rule built on sparse data is judged by the built population.

## Listed, not fixed
(About 25 items fixed since the last prune were dropped: the automation debts, claim race and retry, tape memory,
the reference-check regression, the D-458/VS-O04 validator, drains, ARKK caches, NO_PROGRESS alarms and the like.)
- **Operations:** a slow nightly on `day-intel` (11-24: 5.3 h vs ~2 h on AMD; node type, memory pressure or requote
  work); why a day needs ~13 GB (11-24 nightly peaked 6.5 GB); downloads bound by per-worker concurrency, not the
  budget (~800-1,270/min of 1,900) — candidate: more in-flight requests per worker; tape scaling oscillates (scaler
  stops priority-0 work 5 min after any budget wait) — smooth bursts or scale by headroom; P-30 throttling under
  budget unexplained (survivable since D-463/D-464).
- Ordered passes at full range: each loads the whole published store (est. ~1 GB peak); measure the last passes.
- **The 252-session weekly baseline (C-060)** in the review Reporter reads (unbounded in `vyreon-api`), before the
  first paid issue.
- After the build: fix the graph declarations C-060 lists; check every company's DLM-IV-CRUSH event lies inside it.
- **Trades-API switch before daily publishing** (owner, 2026-11-18: daily runs take trades from the trades API,
  quotes from the replay; D-089 amendment not built). Without it GLD's EVC01 volume baseline falls below 189 by
  ~mid-December 2026 (P-04).
- Deadline alerts on from 2026-11-30; then the engine droplet retires (end state).
- Frozen raw tape slice (D-102) for the close-selection tests; reader digest of non-test code only (h3-replay).
- `company_inputs.EARLY_CLOSES` lacks 2022-11-25, 2023-07-03, 2023-11-24, 2027-11-26 (fix before deeper history and
  before 2027-11).
- One-year-window census (owner, 2026-11-20): one definition of "a year" anchored on `return_1y`; census every
  1-year/52-week window, then one decision with before/after.
- D-404 remainder: daily P01/PATH views over a missing bar, `evc_history`, a DLM-PCR-OI-over-gap test;
  kernel-contract JSONs still say MIN63.
- Engine small: `Occ::quote_file` returns None silently on an unreadable file; the ordered derive fails the whole
  object on a population load failure; INT-IVSC01's `comparison_qualification` says METHOD_CONTINUITY_UNKNOWN.
- Dated reminder: the CPI/INDPRO release table (D-380) ends at November 2027 data; extend before then.
- OCC ledger (C-055): a new entry needs a new core image; specials with no memo listed, not entered; record the
  ledger's hash with each published day.
- Core `read` routes serve full bodies (by decision while only Reporter and the owner hold keys); API end-to-end
  before launch.
- Provider: bug report #3 sent 2026-11-21 (pre-2025-11-26 replay regeneration); Cboe permission reply pending;
  provider faults to log (not report): earnings_disclosed_at NY time with Z, sec_unique_id forms, macro page boundary.
- Test-suite audit (`~/claude-artifacts/audits/2026-11-21-test-census/tests.md`): gaps #1-#4, #7-#9; D-102
  rewrites #14, #15, #19; then mutation testing. Retained fixtures need a real build run (`tools/golden/fixture.py`).
- Engineering before go-live: `cargo audit`, `pip-audit`, an image scan, a secret scan of vyreon-core's public
  history. Security (owner, 2026-11-17): least-privilege tokens replace the full-access DO token; the reader API
  stays inside the cluster; a read-only exposure check and an attack-surface audit.
- D-412 left by reason: halted-ETP close, zero-volume `9`, S1–S3; ETP TWAP/T-WAM tiers; Network-B listing from the
  provider's current record.
- Options: ACT01 picks its cohort by raw strike, not translated across a strike reduction; a partial OI outage
  without an adjustment publishes; D-349's residual; `bulk_snapshot_absent` only measured; a refused bulk listing
  falls back to the API.
- Rounds i–k: a faulted reading with no value in its 63-session window is not stated in unusualness; FND02 roles
  equal FND01's on 72 of 81 pairs; a translation refusal publishes NO_GOVERNED_COHORT_CERTIFICATE, not its cause; a
  retained view's collision reads ENGINE_FAULT until `--rebind`; the collision guard sees only T−5's chain.
- INDPRO's 2025-12-03 macro capture stated WITHHELD_WRONG_UNIT (not looked into).
- Style items 3–7 (round a); round e; overlay 3, 5, 6, 7; a corrected official daily volume between two workers'
  captures; a missing macro capture's containment.
- Deeper history only: D-176's `unknown` 2020-01-02 ledger entry; no `source_coverage` rows for option intervals and
  trade counts; META's VS-P01 cold start after FB→META; D-441 debut zero inside the walk; the first 21 sessions after
  2022-05-27 withhold OI.
- Core: the claim does not send `max_attempts`; superseding a refused tape session means deleting its rows.
- `r2` against `p1`: 11 items to check (`day-r2-vs-p1.md`).
- The zero curve on a 2022–2024 date; the hold for a tenth of slots lacking a provider input (owner 2026-11-13); a
  tolerance for the Greek exposure's unsolved share (owner 2026-11-15).
- VS-O06 volume identifiability floor (D-455/D-456): census check against Cboe's per-contract EOD files.

## Machines and money
- **Spend:** DigitalOcean $351.57 month-to-date at 2026-11-25 22:14 MT (balance API); baseline $180.41 at
  2026-11-21 06:09 UTC, before phase 1. Ceiling **$750** (owner, 2026-11-26; live in core with the next release).
  Measured from now on by core's hourly billing read (C-078). Estimate, unproven: production ~7–8 days, ~$230–260 at
  $0.167/node-h. Warn the owner before crossing the ceiling.
- **Kubernetes cluster `vyreon`** (nyc1, id `5f56e6e0-1c74-4dc9-bfdb-962ee55ebff3`): pool `core` 1 ×
  `s-4vcpu-8gb-amd` with CloudNativePG (volume 250 GiB) and core `vyreon-core:8f4fdc9`; worker pools `day`
  (`s-8vcpu-16gb-amd`) and `day-intel` (`s-8vcpu-16gb-intel`, owner 2026-11-22), $0.167/h each, autoscaled 0..13;
  KEDA 2.21.1 ScaledJobs per kind (day-block max 8, ceiling 12 with the ramp). Full-day jobs request 12Gi, limit
  12Gi (C-085). Backups: Barman plugin to Spaces `vyreon-pg-backup` (weekly full + WAL, ~30 days; restore drill
  passed 2026-11-22). Secrets: `vyreon-worker`, `vyreon-core-webhook`, `vyreon-core-progress-webhook`,
  `vyreon-core-spaces`, the backup key, `vyreon-core-do-billing`. Registry `vyreon` (nyc3). Images with known
  defects must not be used: `ed66a433`, `76169889`. H5-FIELD is bit-identical on both pools.
- **Droplet `ssh vyreon-engine`** (8 vCPU, $112 a month): Postgres, the daily capture and archive
  (`vyreon-capture`, `vyreon-archive`: the option-trade cohort prints the provider will not serve
  again, to its 250 GB volume and Spaces `vyreon-data`); notices muted to
  `/var/log/vyreon-notices-muted.log`; health and heartbeat timers stopped (2026-11-17). Retires per
  the end state. Not checked since 2026-11-15: whether `/root/vyreon-engine-worker` and
  `/root/worker-proof` (57 GB) are still on it.
- **Droplets:** web (`Telemetry-Backend`), `vyreon-engine-shared-8vcpu-amd`, the cluster's nodes. Limit 30.
- **Spaces `vyreon-data`:** perishable archive; DataShop order `reference/cboe-datashop/order_000107661/`
  (laptop copy `~/claude-artifacts/datashop/`). Keys (gitignored, 600, never printed): `api.txt`,
  `spaces-storage-access-key.txt`, `tiingo.txt`, `~/fred-api.txt`, `do-full-token.txt`, `pg-backup-*.txt`, the
  billing token file.
- **Laptop:** worktrees `/home/diggz/wt/<name>`, cargo targets `/home/diggz/wt/target-<name>`
  (delete at merge; `du -sh /home/diggz/wt/target-*`); `/home/diggz/wt/target-worker` is the image build dir
  (deploy/worker/build.sh). Test droplets: `tools/testbed/tb` if one is needed again.

## Proven so far (on real data)
- 2026-11-09..15: laptop vs droplet within 1e-11; a day through core reads back identical; the
  worker path equals the droplet's; two-day cluster trial; containment of failed inputs; slots by
  date membership (D-164); split stages; the zero curve equals QuantLib to 2e-13.
- 2026-11-17..18: cluster verification days; refused provider sessions as stated absences (D-358);
  two-week sample 10/10; Cboe (14 pairs, all 140 sessions in band 1), EDGAR domestic filers bitwise,
  8-K times 765 exact, Tiingo, FRED; D-391 caught XLK 2025-12-05 with 0 false positives in 424,814.
- 2026-11-19..20: bulk files equal the API; historical tape caches 1,276/1,276 byte for byte; 0
  engine defects in the refcheck triage of real days; multi-day blocks with history reuse; the curve
  fallback bit-identical while H.15 was down.
- 2026-11-21: before/after (226 / 134 / 120 min); D-405 arena cap and D-407 trim on real days;
  refcheck beside the next day (0.0 min waits; 3 unexplained of 97,113); byte proof 11,870/11,874;
  D-412 tape samples @9..@13 256/256 PASS.
- 2026-11-22..24: backups and a restore drill (2 min 38 s, digests equal); KEDA starting work from a zero-node pool;
  daily runs from the queue; D-459 bounded tape memory with the carry-over gate 26/26 sessions byte for byte.
- 2026-11-25: H5-FIELD bit-identical across AMD (EPYC Zen 2) and Intel (Cascade Lake, i7-12700H): one d114 binary,
  digest 39bb103fbe457875. The one-day gate caught two systematic faults on one node (M0 source identity on
  93a04676, INT-IVSC01 on 90e2f228) instead of on 12 blocks. Tape re-capture of 880 tapes done under the new reader
  identity, 0 failed.

## Not yet proven
- 8+ blocks running at once without memory deaths (4 of 8 died 2026-11-26 before C-085/D-515); time per day at
  scale; whether presigned downloads count against the 2,000 a minute.
- The canary (AGENTS: every engine merge computes one real day on one node before shipping).
- The ramp, the one-real-day gate and the lease grace in core (C-086..C-088) on a real run.
- The history reference check over built histories; the flag-agreement test on the built store; refcheck across
  ~600 sessions.
- Deadline alerts (from 2026-11-30); the trades-API path; two weeks unattended.
- Scoped recompute vs full day byte identity on a real day (`ops/scoped-check.sql`, README §11).
- Reporter on core's API; the web's receiving end; the API end-to-end.
- Not run on values: the preferred-dividend subtraction (no real case); D-165/D-167 on a rename
  date; D-166 on a post-listing date; an early date before the tapes (2023-05-24), option intervals
  (2022-12-08) or trade counts (2024-11-26); the split-basis scores (need a built history).
