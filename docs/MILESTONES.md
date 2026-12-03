# Milestones

Current state only: a STATE file, overwritten in place (line 5.14). Records live elsewhere and are not read whole at
resume: the plan's amendments `docs/plan-amendments.md` (append-only); the first build and the decisions of 2026-11-26 to
11-28 `docs/history/first-build-2026-11.md`. Pruned 2026-11-30 (tag `milestones-2026-11-30`), before that 2026-11-28
(`milestones-2026-11-28`), `milestones-2026-11-26` (31aca20 on edeaf00), `milestones-2026-11-21` (f0d2b98); git history
holds the rest. Read top to bottom: Terms, Resume here (the plan of record), the steps, what waits on the owner, the
standing rulings, then reference lists.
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
- **Done, for this stage = prepared for phase 1 (owner, 2026-12-01: "i just want to only do a canary when we are 'done' and
  done at this stage is 'prepared for phase 1'"; "get engine and core 'done', not start working on web or reporter"):** the
  engine and core only; every line of the fix list closed (built with commit and test, or removed by the owner's word).
  Reporter, the website and go-live presentation are not part of it. Only when done: the checkstop, then the canary.
- **Canary (owner, 2026-12-01: "canary was supposed to be 1 small single day block just to make sure everything is working"):**
  one real day on one node, the release's check that it runs (AGENTS.md "Running the build"). **Census:** the multi-day
  comparison and coverage gate of section 6 (6.1, 6.4-6.7: the representative and edge days), run on the release the
  build will use, after every outstanding and planned fix (owner, 2026-12-01). The word "canary" never names the census.
- **Failed day:** a day out of attempts; a missing date in every window, stated with its cause
  (C-061). **Omitted:** a failed day we drop on purpose, with its reason (provider faults only).
- **Coverage (restated by the owner, 2026-11-28):** a sensor's share of COMPLETE readings (nothing in the
  reading withheld), per sensor FOR EVERY ASSET it applies to, from the date its data begins: 80% is the floor
  (one day a week), 95% the gate for the full build (raised from 90% 2026-11-29). Not an average over assets. **Window floor (75%, D-404):**
  what the first build (760a8760) ran; BUILT on the release line (D-572, eng-rel1), not verified on a real day: a history
  statistic publishes from its arithmetic minimum with its count, and "below 75% complete" is a label on it. **Day hold
  (10%):** retired on the release line (D-577, 4.0.1): the day publishes with its missing and fault shares recorded.

**FIX PASS IN FLIGHT (2026-12-01, started about 18:05 MT).** Wave 1: S5 (core) and S6 (both repos) MERGED 2026-12-01 (core main 84 tests pass; engine eng-rel4 = s6 19654ed1); S1 (engine options/M0) MERGED into eng-rel4 6e38950c 2026-12-01; wave 2: S5b MERGED; S3 (engine history/derived, `s3`), S2 and S3 MERGED (eng-rel4 105ebd62; combined release run 550 passed, 2 failed: X50); S10 MERGED (eng-rel4 268f2420, core 77f9894; 347 passed, 0 failed); S5c and S8 MERGED (eng-rel4 2c1d7144; core b37b92e, 9e0800c); S4 MERGED (eng-rel4 54329fe7: full engine workspace green, 547 tests); S11 MERGED (eng-rel4 511667cd, core b08ffdf; engine 547, core 93, suite 172 passed); S13 MERGED (eng-rel4 6d6c9461, core dc4f3ea); S14/S14b MERGED (eng-rel4 3eb9eac2); S7b MERGED (eng-rel4 4fbfbf34, core 0c3d33f); S15 MERGED (eng-rel4 50584094, core 0e36c92; guard sweep passes); S16 MERGED (eng-rel4 46cc6af0); H5 MERGED (core 268fa7b); S17 MERGED (eng-rel4 5c11eaef, core e08952a; core 94, suite 174, sweep 0; no new lines). Release candidate = eng-rel4 5c11eaef + core main. Running: R2 audit (Codex + Gemini, 10 scopes, ~/claude-artifacts/audits/2026-12-03-rel5), R3 sweep, H5b. Then the CHECKSTOP with the owner (R1 release incl. its canary, X97 key mount); S14 (X87) and S7b next; S12 MERGED (eng-rel4 cf63b32e, core c631204); S7a MERGED (eng-rel4 c66ae0c4, core cffebe8); then S13, S7b (sweeps), the SENSORS refresh, the release; S6b MERGED (eng-rel4 96e5e9f9, core 0da07cb); S4 after S3; each an agent working from `~/claude-artifacts/checks/stream-brief.md`
and reporting in `~/claude-artifacts/checks/stream-<stream>.md`. Integration branches: engine `eng-rel4` (from eng-rel3
1ec95a6e), core `main`; the coordinator reviews and merges each stream and ticks the Fix list. Then wave 2 (S2, S3, S4),
then S7, S8, S9. Nothing is deployed or released until the one release before the checkstop.

**THE ONLY OPEN-WORK LIST IS THE SECTION "Fix list" (2026-12-01).** The plan sections' `- [ ]` boxes below are the plan
of record's history: each was classified on 2026-12-01 (`~/claude-artifacts/checks/fix-list-2026-12-01.md` section 2 and
the audits beside it): closed with its commit, verified by the census or build, or carried into the Fix list. Do not work
from them. Their prune (tag first) is a handoff line.

## Resume here: THE PLAN OF RECORD, phase 1 rebuild (owner, 2026-11-28 evening: "make it the plan of record. yes go ahead")

**IN FLIGHT (2026-11-28 night):** line 4.12.4's assertion v2 is written after its second reader returned v1
(`~/claude-artifacts/evidence/phase1-rebuild/4.12.4/`); v3 closed its review; BUILT on engine `eng-s5` (D-570, dc2b8c6e..d912fac1) and core `core-s11`
(C-104, 892f609..b5788b8), B1-B8 passing on frozen real slices; not merged; VERIFIED waits for the canary
(V1-V3). In flight: line 4.8 (FIELD): assertions at v3, review closed (S27-S29); 4.8.1, 4.8.3-4.8.5 BUILT on engine `eng-s6` (D-571) and core `core-s12` (C-105);
label bump and the suite's FIELD mirror built too; 4.8.2 waits for F1. CANARY PASSED; CENSUS DEFERRED TO AFTER THE FIX PASS (owner, 2026-12-01 16:39 MT: "make all outstanding and planned fixes, THEN do this census"; backfill STOPPED, 43 census blocks cancelled; the nightly runs on). Before that (2026-12-01: day 1 stopped 09:30 MT on three release blockers, engine D-591; eng-rel3 fast-forwarded to 33eb278a (D-591 + the three M0 pins D-590 left stale, found by the release audit); worker 33eb278a+f3d75c96c2a2 released 12:30-13:50 MT, all 12 steps (evidence `6.3/passed-33eb278a.json`, log `6.3/release-33eb278a.log`), the daily build on it (0a0514e); backfill resumed 11:36 MT and the 40 days requeued (`6.3/canary-run-33eb278a.log`), first block job 30157 (2024-07-09) PUBLISHED CLEAN 16:32 MT (126 min compute, revision 460, 2,810 slots; `core.build_proven` true: D-591 verified on a real day), its ordered pass 30198 done, the ramp opening the rest; the nightly 2026-11-30 (job 30153, old build) stopped at readback as the blockers predicted and core carried its day to the new build (job 30197); started 03:16 MT, owner approved about 02:45 MT, settlements in `docs/plan-amendments.md`). Released: core 2857954 (migrations to 0084), worker 7587ce8d+1470d281bb71 = `eng-rel3` 7587ce8d (D-590 added: the flip's cover wording); the old build 760a8760 withdrawn by the release (nothing queued; its published days readable as the comparison); the nightly on the new build; the in-block reference check ON (`50-keda.yaml`, off again before the sample plan). 40 one-day blocks queued (`~/claude-artifacts/evidence/phase1-rebuild/6.3/canary-days.txt`: 24 representative + 16 edge-only; the two pre-database days not run). NEXT, in order: (1) the fix pass: every line of the section "Fix list" below (161 open, 1 built, 2026-12-01; streams S1-S9, machinery first); (2) one release of it, audited; (2b) CHECKSTOP AND AGENT HANDOFF (owner, 2026-12-01: "planning an agent handoff at the same checkstop is a good idea"; "we should not have any active worktrees other than just main for both repos"): before it, each repository is one line, `main` (core: main; engine: `main` fast-forwarded to the final release line, which contains it; `worker`, `eng-rel*`, `eng-s*` and the rest merged or retired), every other worktree removed with its `~/wt/target-*` build folder, the droplet's `/root/build/<name>` folders of removed worktrees cleaned, AGENTS.md's pointer to `~/vyreon-engine-worker` as the current line corrected, and MILESTONES complete enough for a fresh session to start from it alone; then the discussion with the owner before any canary (owner, 2026-12-01: "please put in a checkstop before the canary. i.e. somewhere we have a discussion"): the coordinator brings the emptied fix list, the release and its audit, and waits, however long; nothing runs on the cluster for it meanwhile (the nightly runs on); (3) its canary, one day on one node, with one tape verify job under a low replay-file cap; (4) the census on that release (6.1's days, read with `vyreon-core canary FREE_REPORT_64 <build> 760a8760+93486ee1fd46 <days>`, 6.4-6.7) and its report to the owner; (5) section 7, then the build; read the comparison (6.4-6.7); the D-591 audit's fix list before section 8 (triage `~/claude-artifacts/audits/2026-12-01-d591/triage.md`, fresh reader, 2026-12-01: 14 real, none on the canary's path; Codex 13, the M0 pins, fixed in 33eb278a; the rest to fix: Gemini 2 and 4 (a day stops: restated cache's reader-break key; uncontained ivsc-history inventory), Codex 7 (D111 drops the official bar on a session withheld whole, undoing D-586 T5: ETHA 2025-09-23; guard confirmed by the coordinator at h4_d111.rs:215), Gemini 7 (EVC01 listing_key), Codex 1 (republish fallback), Codex 8, 9, Gemini 12, 11, Codex 10-11 (labels, qualifiers, receipt text), Codex 3/4 + Gemini 1 (unused detached reader); Gemini 13 (FDRMT01 minimum, by D-572) to the owner; the lockstep test's scheduling-dependent control; and (owner, 2026-12-01: "this would be something actually worth writing a test for") a replay-file budget (owner, 2026-12-01, after Intrinio's warning: "a per-file request budget set to like 12/hr"): the worker asks core before opening each replay file, core grants against a trailing hour (12, a core setting) or answers wait; a file resumed after its link expired is not a new file; the nightly first; every path that opens a replay file (tape jobs, day blocks' own captures, verify, republish); a daily files line on the progress channel; proven in the second canary by one tape verify job under a low cap; a second canary on the fix-pass release before section 8 (owner, 2026-12-01: "another canary before the build is necessary"); no Intrinio data in git (owner, 2026-12-01: fixtures as manifests in git, bytes in the private Spaces bucket under one prefix, fetched by name and hash, re-fetched from the API when missing; the history rewrite is the owner's separate call); one pin check over every stored hash (kernel-contract pins and M0 method pins against what they guard), one test replacing the Q05-only and M0 pin tests, the same function a worker command `release.sh` step 1 runs from the image and refuses on (D-591's and D-590's stale pins shipped because a release ran only some crates' tests); kernel-contract pins computed from their files at build time if nothing else reads the typed value (to confirm in the code), M0 method pins kept by hand (they force the label decision)). Not built (reasons in the amendments): 5.15 trades API (owner: build, before daily publishing); MULTI_TAPE; U10-U12, U15, U17, U18; 4.10.8's count role and P-11 reason; 4.10.11's remainder; 4.10.5's merge check; 4.11.4 and part of 4.11.5; SENSORS.md section 7's remaining withholdings; 240 tests tagged REPLACE pending (after the canary); Gemini's six missing engine scopes (quota).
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
an entry in `docs/plan-amendments.md` (append-only). Two kinds (amended 2026-11-28 night; the owner: "the whole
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
  2B); it reports and never stops the build (priority 1: verification happens beside the product). Form (owner,
  2026-11-30): every 50th built day checked standalone as it lands. BUILT on `core-s17` (C-122: 18cb74c, 9cb7710), not
  merged, not verified on a real day. (cold review #21; corrected 2026-11-28 night by the coordinator under the amended section 0)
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
  DONE 2026-11-30 (coordinator), except the budget: tag `milestones-2026-11-30`; the moves in f83ee55 (2,341 lines to
  1,286; every line id and every text line preserved, checked by script); section 0 and the header point at the new
  files; AGENTS.md "Working memory" carries the rule. CORRECTION of the coordinator's estimate: the plan lines alone are
  about 860 lines, so 400 cannot be reached by moves. The budget becomes: the plan lines plus about 400; a line closes to
  one sentence pointing at its evidence folder once verified (its detail lives in the evidence and the
  amendments), which is how the file shrinks as the canary verifies lines.

### 6. Canary and gate
- [x] 6.1 CENSUS SET, 20 DAYS (owner, 2026-12-01: "Lets do 20"; then "we should be doing censuses on like, days all
  sensors should publish if possible", option 2 "thats fine"; `~/claude-artifacts/evidence/phase1-rebuild/6.1/census-20.txt`):
  GATE, 14 days in the full-input window 2026-10-23..2026-11-20 (the prints' first capture is the last input to start):
  2026-11-12 (NBBO witness) + 13 drawn with seed 20261201; n=14, so the 95% gate means no miss on any sensor for any asset.
  ERA, 6 days reported apart (each era runs; inputs before their first dates are BEFORE DATA BEGINS): 2024-07-15 (AVGO
  split), 2024-09-19 (slow era), 2025-12-10 (DBA thin chain; B0/B1 proof day), 2025-12-16 (EWJ special distribution; in
  B0's report), 2026-04-24 (pattern A), 2026-09-28 (U1/U2, the control).
- [ ] (superseded) 6.1 Choose two sets from the first build's days, named before the run: REPRESENTATIVE, about 24 days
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

### Amendment log
Moved to `docs/plan-amendments.md` (2026-11-30, line 5.14): append-only, newest last; every change to a line above is
logged there. The record of the first build and the decisions of 2026-11-26 to 11-28 is `docs/history/first-build-2026-11.md`.
Both as they stood before the move: tag `milestones-2026-11-30`.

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
   quotes); replay quote widths published as measured from 2026-11-06 on the release line (D-411 retired: D-569/D-574); EVC01's
   quote-width and volume flags as the release line publishes them; QQQ 2026-09-28 (P-21); EMB histories short to ~2025-10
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

## Fix list (the definition of done for phase 1's preparation; owner rulings 2026-12-01)

A line closes only BUILT, with its commit and its test on a real case, or BUILT and stated "untested until a real day" where no real case exists, or by the owner's word; no census, comparison or build starts while a line is open. Machinery goes first, and an ungrounded withholding is removed wherever it appears.
Kinds: [machinery] a decided piece not yet built; [guard] an ungrounded withholding or substitution to remove; [defect] a wrong value, label or absence, or a day stopped; [tests]; [dead code]; [records]; [handoff]. Ids are from `~/claude-artifacts/checks/fix-list-2026-12-01.md` and its audits (`fix-audit-*.md`); N = new 2026-12-01. Engine paths are under `crates/` at eng-rel3 33eb278a.

Streams own code areas, so two agents never edit the same files. S7 lines that touch every crate (warnings, dead-code sweep, stale comments) run after S1-S4 merge. S9 runs last.

### S1 Options and M0 (h3-m0-*, h3-g01, h3-iv-surface, h1-numerics american*, h2-option-source, h2-engine, h2-q01, h3-o0x/oij01/l01/q0x/v02/v03/exq01; h3-asset's option/M0 files and kernel contracts; vyreon-cli occ.rs, close_quotes.rs, bulk_eod.rs, split.rs, adjustments.rs)
- [x] E28 [machinery] Production still reads the hand-kept `assets/adjusted-roots.json`. It reads the provider's records through the D-581 image instead (first recorded 2026-11-14; done: grep finds no production read; the EWJ 2025-12-16 real slice is unchanged; vyreon-cli/src/close_quotes.rs:1196, occ.rs:16, h3-iv-surface/src/lib.rs:36) BUILT branch s1 (the close-quote writer, markers, OCC detection, refused sessions and bulk capture no longer read adjusted-roots.json; BABA's dividend-candidate branch untested until a real day); its remainder, the surface specials, is E28b
- [x] E27 [machinery] The adjusted-root count is sealed only in the source identity. It becomes a role of VS-O02/O04/O06/OIJ01/SAI-G01, with PROVIDER_OI_INCOMPLETE replacing P-11 as the role reason (2026-11-28; done: the roles present on the ETHA1 2026-10-07, BABA 2025-07-18 and XLK 2025-12-05 real slices; h3-o02/o04/o06/oij01/g01) BUILT branch s1, merged eng-rel4 6e38950c (per-line commit, test or "untested until a real day": checks/stream-s1.md)
- [x] E31a [machinery] ADJUSTMENT_IN_WINDOW is defined but nothing produces it. The M0 and option-sensor change roles carry it when an adjustment falls in their window, two in one window included (2026-11-28; done: EWJ/AVGO real window days; two in one window untested until a real day; vyreon-sensors/src/lib.rs:117) BUILT branch s1, merged eng-rel4 6e38950c (per-line commit, test or "untested until a real day": checks/stream-s1.md)
- [x] B4 [machinery] Only O02/O04/OIJ01 carry the adjustment note. Every other contract-unit option reading carries it too; core already stores and serves the body (2026-11-28; done: AVGO 2024-07-15 real body; the `adjustment_note` writers in h3-o02/o04/oij01) BUILT branch s1, merged eng-rel4 6e38950c (per-line commit, test or "untested until a real day": checks/stream-s1.md)
- [x] E70-ov6 [machinery] D-461 item 26 (overlay-rules bundle): the order of a three-row duplicate merge. Item 27 rides the same bundle, and the bundle re-prepares every option source (2026-11-15; done: untested until a real day (0 duplicates in 941,100 real rows); h2-option-source/src/quote_overlay.rs OVERLAY_RULES) BUILT branch s1, merged eng-rel4 6e38950c (per-line commit, test or "untested until a real day": checks/stream-s1.md)
- [x] E14 [guard] A provider gamma of exactly 0 (GAMMA_ZERO/UNDERFLOW) makes SAI-G01's cell UNSUPPORTED. It publishes share 0 as measured, with the count it already stores (2026-11-29; done: untested until a real day (a SELECT on `gamma_zero_count` sizes it); h3-g01/src/lib.rs:324, result.rs:182-186) BUILT branch s1, merged eng-rel4 6e38950c (per-line commit, test or "untested until a real day": checks/stream-s1.md)
- [x] E24 [defect] SETTLED by the coordinator under the lens (2026-12-01; D-615 counted every asset on DAILY_CLOSE from 2022 to mid-2025, the provider's snapshot bars exist only from late 2025): the daily close is the same day's price of the same instrument, so it is kept with `spot_source` stated; what remains is to state the time offset between the close and the option snapshot beside the reading (reported at the checkstop) BUILT engine 8d6c40fe, 9b38b0cf, 96e5e9f9 (`spot_source` and `spot_offset_seconds` stated on the surface and VS-IVS01; H5-SURFACE@30; M0 pins renewed, labels kept); untested until a real day
- [x] E45a+b [guard] M0-IV-PROFILE's scenario gates (3/1, 7/2) and a missing member withhold a scenario group. Owner call 2: a refit on fewer members is the same measurement, published with its member count and THIN_INPUT (2026-11-30; done: DBA real staging; h3-m0-analytics/src/iv_profile.rs:544-548, 577-580) BUILT branch s1, merged eng-rel4 6e38950c (per-line commit, test or "untested until a real day": checks/stream-s1.md)
- [x] E46a+b [guard] M0-GAMMA's 1% scenario exclusion and its 20-positive-cell gate decide publication. They become one rule with its count (THIN_INPUT), following SAI-G01's one-cell ruling (2026-11-30; done: untested until a real day; h3-m0-gamma/src/lib.rs:261-262, 355, 423) BUILT branch s1, merged eng-rel4 6e38950c (per-line commit, test or "untested until a real day": checks/stream-s1.md)
- [x] E48a [guard] The fixed LOW_VEGA floor (`MIN_VEGA_PER_SPOT` 1e-4·S) blanks IVs. It is replaced by D-580's resolution: the sigma interval is stated, not withheld (2026-11-30; done: a real LOW_VEGA contract from a frozen slice; h1-numerics/src/american.rs:740-752) BUILT branch s1, merged eng-rel4 6e38950c (per-line commit, test or "untested until a real day": checks/stream-s1.md)
- [x] E49b [guard] A non-finite covariance (`pinv_jtj ?`) withholds the whole surface fit, levels included (against 4.4.4). The levels publish and the SE states undefined (2026-11-30; done: untested until a real day; h3-iv-surface/src/lib.rs:875, lsq.rs:217) BUILT branch s1, merged eng-rel4 6e38950c (per-line commit, test or "untested until a real day": checks/stream-s1.md)
- [x] E52a [guard] O02's `provider_fault` withholds the measured counts on provider-fault days. The counts publish with the fault stated (2026-11-30; done: E27's real slices; h3-o02/src/result.rs:138-139) BUILT branch s1, merged eng-rel4 6e38950c (per-line commit, test or "untested until a real day": checks/stream-s1.md)
- [x] E52c [guard] O04's efficiency is vetoed by `unknown_expiry_touches` from an expiry it never reads. The veto is removed (2026-11-30; done: untested until a real day; h3-o04/src/history_production.rs:123,232) BUILT branch s1, merged eng-rel4 6e38950c (per-line commit, test or "untested until a real day": checks/stream-s1.md)
- [x] E54.3 [guard] Strict identity: one bad or duplicate row faults the whole slot in Q03, O01, O04, OIJ01 and L01. Only that row is absent (2026-11-30; done: untested until a real day (never fired); h3-q03/src/lib.rs:93, h3-o01:139, h3-o04:121, h3-oij01:290, h3-l01:106) BUILT branch s1, merged eng-rel4 6e38950c (per-line commit, test or "untested until a real day": checks/stream-s1.md)
- [x] E54.5 [guard] VS-Q04 withholds on one invalid quote time. That quote is excluded and counted (2026-11-30; done: untested until a real day; h3-q04/src/lib.rs:96,162) BUILT branch s1, merged eng-rel4 6e38950c (per-line commit, test or "untested until a real day": checks/stream-s1.md)
- [x] E54.12 [guard] A sigma change across an adjustment with no contract image is WITHHELD_BY_CHALLENGE. Owner call 5: it is not a break; it publishes with the adjustment noted, unless an image shows another instrument (2026-11-30; done: a real imageless day from a frozen slice, else untested; probe_iv_change_full.rs:264, h4_m0_gamma_change.rs:276, h3-v03/src/result.rs:337) BUILT branch s1, merged eng-rel4 6e38950c (per-line commit, test or "untested until a real day": checks/stream-s1.md)
- [x] E54.15a [guard] M0-GAMMA-CHANGE's 1e-9 share-sum self-check withholds. A check records and never withholds; it goes into E35's D-580 domain (2026-11-30; done: untested until a real day; h3-m0-gamma/src/change.rs:126) BUILT branch s1, merged eng-rel4 6e38950c (per-line commit, test or "untested until a real day": checks/stream-s1.md)
- [x] E35 [guard] Narrowed by the audit to the ad-hoc epsilons that decide a withholding: OIJ01's CMI clamp -1e-12 and TV 1+1e-12, the surface's `intrinsic + 1e-9`, and `implied_b76` 1e-9. Each is replaced by D-580's domain test with k (2026-11-29; done: real witnesses where they exist, else untested; h3-oij01/src/lib.rs:99,211, deformation.rs:54,185, h3-iv-surface/src/lib.rs:216) BUILT branch s1, merged eng-rel4 6e38950c (per-line commit, test or "untested until a real day": checks/stream-s1.md)
- [x] E59a+E69b [defect] 1-2% of bulk chains lack contracts the snapshot shows active (241 of 12,861 in job 30153), and only the worker log says so. The count is recorded on the source and the bodies; nothing is withheld (2026-11-19; done: the count on a real day's bodies; h2-engine/src/requote.rs:99-105) BUILT branch s1, merged eng-rel4 6e38950c (per-line commit, test or "untested until a real day": checks/stream-s1.md)
- [x] E32a [defect] On a strike-reduction ex-date, M0-GAMMA prices the OI on unquoted old codes at the old strike (about 1.3% off, gamma-share TV 0.029 on EWJ; the size is a HYPOTHESIS). They are priced on the image basis (2026-11-30; done: EWJ 2025-12-16 frozen slice; h3-m0-gamma; DLM-GREEK-EXPOSURE's half is S3 E32b) BUILT branch s1, merged eng-rel4 6e38950c (per-line commit, test or "untested until a real day": checks/stream-s1.md)
- [x] E26 [defect] 52 delivered NVDA zeros (2024-06-12/13) read as unknown OI on the worker. The cause (HYPOTHESIS: prior-session marker unwritten, D-453) is traced and fixed (2026-11-26; done: test on the frozen slice `evidence/4.3.5/slice`; h2-option-source/src/quote_overlay.rs first-session match) BUILT branch s1, merged eng-rel4 6e38950c (per-line commit, test or "untested until a real day": checks/stream-s1.md)
- [x] E70-ov3 [defect] On split ex-dates the provider repeats an earlier session's volume on old codes (XLE 2025-12-05 P70). On ex+1 that keeps a dead old listing beside its image. EOD volume counts as traded only when its trade time is in T's session (2026-11-15; done: XLE 2025-12-05 real fixture; ex+1 untested until a real day; quote_overlay.rs:1699-1700) BUILT branch s1, merged eng-rel4 6e38950c (per-line commit, test or "untested until a real day": checks/stream-s1.md)
- [x] E16 [defect] A crossed option quote is refused as NO_MID, although its mid exists. It is read as measured with the crossing stated; non-convergence is already named (2026-11-29; done: untested until a real day; h3-m0-analytics/src/american.rs:211-212, american_kernel.rs:66) BUILT branch s1, merged eng-rel4 6e38950c (per-line commit, test or "untested until a real day": checks/stream-s1.md)
- [x] E49a [defect] An ask whose sigma lies above 5 drops the range's end, which understates the bound. The bound is solved or stated unbounded (2026-11-30; done: untested until a real day; h1-numerics/src/american_day.rs:857-865) BUILT branch s1, merged eng-rel4 6e38950c (per-line commit, test or "untested until a real day": checks/stream-s1.md)
- [x] E49c [defect] Dividend projection: the `< 364` filter disagrees with the 371-day `pattern_recur`, a latent wrong projected dividend. They are made to agree (2026-11-30; done: a real payer whose pattern crosses it, else untested; h3-iv-surface/src/pipeline.rs:649,793,842) BUILT branch s1, merged eng-rel4 6e38950c (per-line commit, test or "untested until a real day": checks/stream-s1.md)
- [x] E47 [defect] M0's range endpoints are computed only for a supported central row. Endpoints are computed independently; only the private trace is affected today (2026-11-30; done: untested until a real day; h3-m0-analytics/src/american_day.rs:176-179, trace.rs:470-485) BUILT branch s1, merged eng-rel4 6e38950c (per-line commit, test or "untested until a real day": checks/stream-s1.md)
- [x] E8 [defect] THIN_INPUT is dropped on V03 SUPPORT bands (only EXPORT gets it). The band carries the qualifier (2026-12-01; done: UUP 2026-09-24 real body; h3-v03/src/result.rs:182-183,299) BUILT branch s1, merged eng-rel4 6e38950c (per-line commit, test or "untested until a real day": checks/stream-s1.md)
- [x] E52b [defect] V03 says NO_SURFACE_FIT where IVS01 says INSUFFICIENT_SURFACE_QUOTES. They get one cause name (2026-11-30; done: untested until a real day; h3-v03/src/result.rs:160) BUILT branch s1, merged eng-rel4 6e38950c (per-line commit, test or "untested until a real day": checks/stream-s1.md)
- [x] E54.7 [defect] VS-O02/O06 entropy publishes 0 for 0/0, a value where it is undefined. It states UNDEFINED (2026-11-30; done: untested until a real day; h3-o02/src/lib.rs:256-260) BUILT branch s1, merged eng-rel4 6e38950c (per-line commit, test or "untested until a real day": checks/stream-s1.md)
- [x] E10 [defect] The kernel-contract texts disagree with the code: O02/O04/L01 say MIN95 (now min 1), OIJ01 says T_THEN_428_PRIOR (132 sources), V02 omits D-023's solver bound. The texts are corrected and the pins renewed; no value moves (2026-12-01; done: B3's pin check passes; h3-asset kernel-contract JSONs, catalogue.rs:306) BUILT branch s1, merged eng-rel4 6e38950c (per-line commit, test or "untested until a real day": checks/stream-s1.md)
- [x] E53b [defect] The close-quotes header does not name its asset (overlay 11). The asset is added (2026-11-30; done: untested (no witness); vyreon-cli/src/close_quotes.rs:307) BUILT branch s1, merged eng-rel4 6e38950c (per-line commit, test or "untested until a real day": checks/stream-s1.md)
- [x] E53d [defect] The overlay's provenance counts (overlay.agy 3.1(4)) are incomplete. Each count is recorded (2026-11-30; done: a real overlay's counts; h2-option-source/src/quote_overlay.rs) BUILT branch s1, merged eng-rel4 6e38950c (per-line commit, test or "untested until a real day": checks/stream-s1.md)
- [x] E12 [tests] The lockstep test's uncapped negative control depends on scheduling and fails under `--release`. The control is deleted and the capped case (D-405's real failure) kept (2026-11-26; done: h3-asset passes in debug and release; h3-asset/src/runtime_resources.rs:459-462) BUILT branch s1, merged eng-rel4 6e38950c (per-line commit, test or "untested until a real day": checks/stream-s1.md)
- [x] T1-S1 [tests] 83 "4.12.6 REPLACE pending" tags (h2-option-source 15, vyreon-cli occ.rs 14 + option files 10, h3-asset option/M0 8, h3-iv-surface 7, h3-o02 5, h3-l01 4, others 1-2). Each is rebuilt on its frozen real case, folded into the existing witness, or deleted with its path stated untested (2026-11-29; done: 0 tags in these files) BUILT branch s1, merged eng-rel4 6e38950c (per-line commit, test or "untested until a real day": checks/stream-s1.md)
- [x] T5-S1 [tests] Constructed inputs: NaN shares (change_zero_share.rs:102), NaN spot (d576_volatility.rs:86, d588_range_bid.rs:58), hand-set markers (d581_ex_date_oi.rs:53, h4_m0_gamma.rs:536), NaN strike (exq01_cohort_source.rs:1110), -0.0/subnormal (closed_option_contract.rs:232, q01_reduction.rs:45). Each is replaced by a real case or deleted (2026-11-29; done: T4a finds none) BUILT branch s1, merged eng-rel4 6e38950c (per-line commit, test or "untested until a real day": checks/stream-s1.md)
- [x] T3-S1 [tests] occ.rs's first-listing-at-zero-OI tests skip without the workspace `etha-first-chain` slice. They fetch it from Spaces (S6 N4) or are deleted (2026-11-30; done: they run in every environment; vyreon-cli/src/occ.rs) BUILT branch s1, merged eng-rel4 6e38950c (per-line commit, test or "untested until a real day": checks/stream-s1.md)
- [x] (b) [dead code] M0-GAMMA-CHANGE's OI-mask agreement check cannot be reached (both masks are true on every common cell). It is deleted with E54.15a (2026-12-01; done: h3-m0-gamma tests pass; h3-m0-gamma/src/change.rs:137-140) BUILT branch s1 (deleted with E54.15a; checks/stream-s1.md)
- [x] E54.13 [dead code] M0-ANALYTICS's actual-payoff group is always WITHHELD. It is deleted (2026-11-30; done: h3-m0-analytics tests pass; h3-m0-analytics/src/groups.rs:33-37) BUILT branch s1, merged eng-rel4 6e38950c (per-line commit, test or "untested until a real day": checks/stream-s1.md)
- [x] X1 [defect] VS-L01, O02 and O04's reference roles state NO_PRIOR_HISTORY on adjustment days (AVGO 2024-07-15; XLB..XLY 2025-12-05), so the reason does not name the cause. The reason names the adjustment (found by S5, 2026-12-01; done: AVGO 2024-07-15 real bodies) BUILT branch s1, merged eng-rel4 6e38950c (per-line commit, test or "untested until a real day": checks/stream-s1.md)
- [x] X8 [dead code] The European parity pre-solver (MODEL_INPUT_OUTSIDE_DOMAIN, PARITY_SUPPORT) looks unreachable. Deleted if no production caller (found by S6's census agent, 2026-12-01; done: grep proof) BUILT branch s1, merged eng-rel4 6e38950c (per-line commit, test or "untested until a real day": checks/stream-s1.md)

### S2 Tape and intraday (h3-replay, h3-interval-source, h3-temporal, h3-act01; h3-asset h4_d111.rs, h4_act01_source.rs, act01_*, h4_evc_history.rs; UPATH/UACT/UQTR; vyreon-cli option_feed.rs)
(RS) marks a file in READER_SOURCES (`h3-replay/build.rs:5-25`): h3-replay archive/conditions/session/capture/read/frame/reader.rs, h3-interval-source consolidated.rs and lib.rs, h3-calendar lib.rs, h1-contract canonical.rs and instant.rs, test modules inside them included. Any edit there renews the reader identity, and every tape is captured again (~1,800 replay files). The @16 identity is unpublished, and the build recaptures every tape anyway (amendment 2026-11-30). So every (RS) change lands in the one fix-pass release, before the second canary and the census. After that, an (RS) change is a deliberate re-capture under B1's budget, or it stays out of those files. E65b goes first.
- [x] E60 [machinery] (RS) The D-461 reader bundle: items 1 (O(day) structures, session.rs/read.rs), 2 (declared block size allocated on read, archive.rs), 8 and 14 (capture.rs edge paths), and 19 (a listing close equal to the prior price read as a carry; upath.rs:132-154) (2026-11-24; done: replay_slice_real on the Spaces slice; 8/14/19 untested until a real day) BUILT branch s2, merged eng-rel4 105ebd62 (per-line commit, test or "untested until a real day": checks/stream-s2.md)
- [x] E65b [machinery] (RS) The reader digest hashes test code inside READER_SOURCES files, so a test edit renews the identity. The digest covers non-test code only (2026-11-21; done: editing a `#[cfg(test)]` module leaves the identity unchanged; h3-replay/build.rs:5-25,57-63) BUILT branch s2, merged eng-rel4 105ebd62 (per-line commit, test or "untested until a real day": checks/stream-s2.md)
- [x] E13 [guard] (RS) MULTI_TAPE: a security on two tapes withholds the whole capture, without a ground (ETHA 2025-09-23, 33 roles). Both tapes are read (2026-11-21; done: test on ETHA 2025-09-23's real tapes, the slice kept once in Spaces; h3-replay/src/capture.rs:557-564) BUILT branch s2, merged eng-rel4 105ebd62 (per-line commit, test or "untested until a real day": checks/stream-s2.md)
- [x] E1 [guard] D111 keeps the official bar only when no session is withheld whole, so UPATH/UACT/UQTR publish OFFICIAL_BAR_UNAVAILABLE on such a session (this undoes D-586 T5). The bar is kept (2026-12-01; done: the ETHA 2025-09-23 real retained copy, refetched under B1 and kept in Spaces; h3-asset/src/h4_d111.rs:215) BUILT branch s2, merged eng-rel4 105ebd62 (per-line commit, test or "untested until a real day": checks/stream-s2.md)
- [x] E17 [guard] A non-statement bin whose close lies outside its range is DEGENERATE_INPUT, and UPATH inherits it. It publishes with the ordering as an observation (2026-11-26; done: INDA 2024-07-17 if it is still the witness, else untested; h3-temporal/src/lib.rs:226-232) BUILT branch s2, merged eng-rel4 105ebd62 (per-line commit, test or "untested until a real day": checks/stream-s2.md)
- [x] E54.17 [guard] A UACT 30-minute cell is withheld when half of it is absent. It publishes as LOWER_BOUND (2026-11-30; done: a real day with absent bins, taken from the tally; h3-temporal/src/uact_result.rs:337-342) BUILT branch s2, merged eng-rel4 105ebd62 (per-line commit, test or "untested until a real day": checks/stream-s2.md)
- [x] E2 [defect] A restated cache (ListingRestated) whose prior session another reader read: the plan key has `reader_break`, execution writes none, and readback stops the day ("H4 task absent"). Key and execution are made to agree (2026-12-01; done: ARKK's real restated cache; h3-replay/src/official.rs:641-666) BUILT branch s2, merged eng-rel4 105ebd62 (per-line commit, test or "untested until a real day": checks/stream-s2.md)
- [x] E4 [defect] EVC01's `HistoryPage` (deny_unknown_fields) lacks `listing_key`, so a window that holds a restated page faults EVC01. The field is added (2026-12-01; done: ARKK's real restated EVC page; h3-asset/src/h4_evc_history.rs:27-56, vyreon-cli/src/day.rs:536) BUILT branch s2, merged eng-rel4 105ebd62 (per-line commit, test or "untested until a real day": checks/stream-s2.md)
- [x] E53a [defect] (RS if fixed) Late quotes beyond the reorder window are common (201 of 383 sampled asset-sessions). Whether one moves an emitted boundary is measured on one raw QQQ tape under B1's budget, and fixed if so (2026-11-30; done: the measurement recorded, plus a test on that tape's slice if fixed; h3-replay/src/session.rs:974,1014) BUILT branch s2, merged eng-rel4 105ebd62 (per-line commit, test or "untested until a real day": checks/stream-s2.md)
- [x] (a) [dead code] (RS) The 2% day-volume reconciliation (`trade_gate`) and the 0.9 quote-book share (`quote_gate`) are read nowhere, but still sit in the reader source and the capture summary. Both are deleted in the fix-pass identity change, never alone later; their stored effects on 760a8760 leave with the build's republish (2026-12-01; done: tests pass; consolidated.rs:111,114,451-546, capture.rs:1002-1006) BUILT branch s2 880e6bfa (trade_gate, quote_gate and READ@3 bin gates deleted)
- [x] E54.19 [dead code] ACT01's outage-mask parameter cannot be reached. It is deleted (2026-11-30; done: h3-asset tests pass; h3-asset/src/h4_act01_source.rs:400) BUILT branch s2, merged eng-rel4 105ebd62 (per-line commit, test or "untested until a real day": checks/stream-s2.md)
- [x] E65a [tests] The close-selection tests have no frozen raw tape slice. The slice is kept once in Spaces and the tests read it (2026-11-21; done: the tests run on the Spaces slice; h3-replay/tests/slice/mod.rs) BUILT branch s2, merged eng-rel4 105ebd62 (per-line commit, test or "untested until a real day": checks/stream-s2.md)
- [x] T1-S2 [tests] 18 REPLACE tags (h3-replay 9, of which 7 are in (RS) files: they land after E65b or inside the fix-pass identity; h3-temporal 4, h3-asset act01 3, h3-interval-source option_event.rs 1, vyreon-cli option_feed.rs 1) (2026-11-29; done: 0 tags) BUILT branch s2, merged eng-rel4 105ebd62 (per-line commit, test or "untested until a real day": checks/stream-s2.md)
- [x] T3-S2 [tests] Three h3-replay tests skip silently without the 238 MB `replay-slice-2026-11-12`. It goes to Spaces once and they fetch it (2026-11-30; done: replay_slice_real and replay_memory_real run; h3-replay/tests/) BUILT branch s2, merged eng-rel4 105ebd62 (per-line commit, test or "untested until a real day": checks/stream-s2.md)
- [x] X10 [machinery] DLM-VWAP from the trades API on live days, as PCR-UACT-I01 now does (P-04 only partly met without it) (found by S6, 2026-12-01; done: a real live day) BUILT branch s2, merged eng-rel4 105ebd62 (per-line commit, test or "untested until a real day": checks/stream-s2.md)

### S3 History and derived (h5-derived incl. ta.rs, technical.rs, chain.rs; h3-p01/p03/p07/pd01, h3-path, h3-daily-source, h5-field; h3-asset h5_intraday_panel.rs, h5_field_panel.rs; vyreon-cli derive/*, views.rs)
- [x] E37 [machinery] Intraday FIELD midpoint owners show no BREAK_IN_SERIES at the reader change @14 to @16 (SPY 2026-11-12 is unmarked). The break is marked (D-574) (2026-11-29; done: marked on a real panel at the transition; h5-field, h3-asset/src/h5_intraday_panel.rs:69-75) BUILT branch s3, merged eng-rel4 105ebd62 (per-line commit, test or "untested until a real day": checks/stream-s3.md)
- [x] E31b [machinery] ADJUSTMENT_IN_WINDOW on the derived change roles (DLM-OI-CHANGE and kin), as E31a (2026-11-28; done: EWJ/AVGO real window days; h5-derived) BUILT branch s3, merged eng-rel4 105ebd62 (per-line commit, test or "untested until a real day": checks/stream-s3.md)
- [x] E54.1+E50b [guard] The FB/META named-date withholding (VS-P01, PATH-L01) is retired (owner call 4). It is why PATH reads a prior bar and blanks intraday after any missing bar. A rename is the asset key and its dated ticker spans (2026-11-22; done: a test on the real FB to META bars of 2022-06-08/09 publishing the return; h3-p01/src/lib.rs:12-16,449, h3-path/src/lib.rs:136-141) BUILT branch s3, merged eng-rel4 105ebd62 (per-line commit, test or "untested until a real day": checks/stream-s3.md)
- [x] E30 [guard] DLM-OI-CHANGE withholds CORPORATE_ACTION_EX_DATE across a T-1 strike reduction (factor 1 is never given to the derive). The unit is unchanged, so it publishes (2026-11-30; done: EWJ 2025-12-17 real chain; h5-derived/src/lib.rs:573) BUILT branch s3, merged eng-rel4 105ebd62 (per-line commit, test or "untested until a real day": checks/stream-s3.md)
- [x] E38 [guard] One tape's read error faults every session of a FIELD member. Only that session is removed (2026-11-28; done: the frozen quote-era intraday panel F1, in Spaces, with one session absent; h3-asset/src/h5_intraday_panel.rs:63-64,79-88) BUILT branch s3, merged eng-rel4 105ebd62 (per-line commit, test or "untested until a real day": checks/stream-s3.md)
- [x] E39 [guard] FDRMT01 states minimum 48 with no BELOW_75_COMPLETE. Owner call 1: it publishes with a below-minimum flag as RMT01 does, and DIM01/FDDIM01/SUB01 gain BELOW_75 (2026-11-29; done: a real panel; h5-field/src/intraday.rs:527, rmt.rs:123) BUILT branch s3, merged eng-rel4 105ebd62 (per-line commit, test or "untested until a real day": checks/stream-s3.md)
- [x] E50a,c,d [guard] The first sessions after a listing: P03 needs w+1 bars, P07 needs all 63 priors, PRICE-LEVELS has 252/63-bar minimums. Each publishes from its arithmetic minimum with its count (D-572) (2026-11-30; done: ETHA's real first sessions from 2024-07-23; h3-p03/src/production.rs:171, h3-p07/src/production.rs:161-167, h5-derived/src/technical.rs:763) BUILT branch s3 b84252aa, 2276a81f (ETHA first sessions; checks/stream-s3.md)
- [x] E54.4 [guard] An unordered OHLC bar withholds the delivered close. The close publishes with the ordering flagged and counted (2026-11-30; done: untested until a real day; h3-p01/src/lib.rs:358-367, h3-path/src/lib.rs:113) BUILT branch s3, merged eng-rel4 105ebd62 (per-line commit, test or "untested until a real day": checks/stream-s3.md)
- [x] E54.26 [guard] CHARM_NOT_RESOLVED withholds. Owner call 7: the partial sum publishes with its count (2026-11-30; done: untested until a real day; h5-derived/src/lib.rs:1873-1882) BUILT branch s3, merged eng-rel4 105ebd62 (per-line commit, test or "untested until a real day": checks/stream-s3.md)
- [x] E54.29 [guard] GAMMA-EXPOSURE's share-sum readback self-check withholds every record of the object. It records and never withholds (2026-11-30; done: untested until a real day; h5-derived/src/lib.rs:771) BUILT branch s3, merged eng-rel4 105ebd62 (per-line commit, test or "untested until a real day": checks/stream-s3.md)
- [x] E54.32 [guard] IV-CRUSH withholds the whole record, including roles that read no input from T. Only the roles missing their input are withheld (2026-11-30; done: untested until a real day; vyreon-cli/src/derive/ordered.rs:303-307) BUILT branch s3, merged eng-rel4 105ebd62 (per-line commit, test or "untested until a real day": checks/stream-s3.md)
- [x] E54.34 [guard] One ordered-pass object fault withholds all 12 history records. Only the faulted object's records are withheld (2026-11-30; done: untested until a real day; vyreon-cli/src/derive/ordered.rs:208-232, h5-derived/src/science.rs:380) BUILT branch s3, merged eng-rel4 105ebd62 (per-line commit, test or "untested until a real day": checks/stream-s3.md)
- [x] E51b [guard] The event window lumps a surface cause in with spot's and withholds roles that read only quotes. The causes are split (2026-11-30; done: untested (rare: D-499, 17 assets); vyreon-cli/src/derive/local.rs:459) BUILT branch s3, merged eng-rel4 105ebd62 (per-line commit, test or "untested until a real day": checks/stream-s3.md)
- [x] E55.8 [guard] A true 0 (no positive OI) is withheld as NO_SUPPORTED_OPEN_INTEREST_ROWS. It publishes 0 (2026-11-30; done: untested until a real day; h5-derived/src/lib.rs:1859,1878) BUILT branch s3, merged eng-rel4 105ebd62 (per-line commit, test or "untested until a real day": checks/stream-s3.md)
- [x] E35b [guard] PATH-L01's 1e-12 residual, where it decides a withholding, becomes D-580's domain test with k (part of E35, narrowed) (2026-11-29; done: untested until a real day; h3-path) BUILT branch s3, merged eng-rel4 105ebd62 (per-line commit, test or "untested until a real day": checks/stream-s3.md)
- [x] E32b [defect] DLM-GREEK-EXPOSURE prices ex-date old-code OI at the old strike (as E32a). It is priced on the image basis (`chain::on_image_basis`, used today only by max pain, unusual and centroids) (2026-11-30; done: EWJ 2025-12-16 frozen slice; h5-derived/src/lib.rs:934) BUILT branch s3, merged eng-rel4 105ebd62 (per-line commit, test or "untested until a real day": checks/stream-s3.md)
- [x] E66 [defect] "A year" has three lengths (253/252/250 bars) across the 1-year and 52-week windows. One definition, anchored on `return_1y`, is recorded with a census table and before/after values (2026-11-20; done: the table and the before/after on a real day; h5-derived/src/technical.rs:185,507,514,763) BUILT branch s3, merged eng-rel4 105ebd62 (per-line commit, test or "untested until a real day": checks/stream-s3.md)
- [x] E54.2 [defect] SAI-PD01's MAD below price resolution gives an unqualified 1e13 robust z. The resolution is tested and the scale stated beside z (2026-11-30; done: the real 1e13 case (AGENTS names TIP 2024-07-11; confirm it is PD01's); h3-pd01/src/production.rs:140-160) BUILT branch s3, merged eng-rel4 105ebd62 (per-line commit, test or "untested until a real day": checks/stream-s3.md)
- [x] E58a [defect] A SPLIT/ROOT_UNTRANSLATABLE refusal publishes as NO_GOVERNED_COHORT_CERTIFICATE. The reason names its cause (Rule 3; narrowed by D-581 to adjustments with no image) (2026-11-26; done: a real case if one exists, else untested; vyreon-cli/src/views.rs:1756-1762) BUILT branch s3, merged eng-rel4 105ebd62 (per-line commit, test or "untested until a real day": checks/stream-s3.md)
- [x] E36 [defect] The technical family labels 0/0 (flat range, zero volume) as INSUFFICIENT_PRICE_HISTORY. It states UNDEFINED, and the value stays absent (2026-11-30; done: untested (no real flat window); h5-derived/src/ta.rs:265-312,472-527,638,713, technical.rs:565) BUILT branch s3, merged eng-rel4 105ebd62 (per-line commit, test or "untested until a real day": checks/stream-s3.md)
- [x] E50e [defect] CANDLESTICK requires 9 bars where its arithmetic needs 8 (2026-11-30; done: ETHA's real first sessions; h5-derived/src/ta.rs:377) BUILT branch s3, merged eng-rel4 105ebd62 (per-line commit, test or "untested until a real day": checks/stream-s3.md)
- [x] E54.27 [defect] An implied probability outside [0,1] carries the wrong cause label. The label is corrected (2026-11-30; done: untested until a real day; h5-derived/src/lib.rs:1995) BUILT branch s3, merged eng-rel4 105ebd62 (per-line commit, test or "untested until a real day": checks/stream-s3.md)
- [x] E54.30 [defect] The ZERO-DTE share on unknown volumes carries a label that overstates the cause. It is corrected (2026-11-30; done: untested until a real day; h5-derived/src/lib.rs:965) BUILT branch s3, merged eng-rel4 105ebd62 (per-line commit, test or "untested until a real day": checks/stream-s3.md)
- [x] E54.31 [defect] EVENT-WINDOW treats "no event" as a missing input. It publishes as a result (2026-11-30; done: a real day with no event; h5-derived/src/lib.rs:1267,1335) BUILT branch s3, merged eng-rel4 105ebd62 (per-line commit, test or "untested until a real day": checks/stream-s3.md)
- [x] E63a [defect] A faulted reading with no value in its 63-session window is not stated in unusualness (only on its own record). It is stated (2026-11-15; done: untested until a real day; vyreon-cli/src/derive/mod.rs:1759) BUILT branch s3, merged eng-rel4 105ebd62 (per-line commit, test or "untested until a real day": checks/stream-s3.md)
- [x] E40 [defect] SUP01 before a listing states WITHHELD/MISSING_REQUIRED_INPUT, not NOT_LISTED. It reads core's listing date as an input (2026-11-30; done: a real ETHA day before 2024-07-23; h5-field/src/option_field.rs:447,486) BUILT branch s3, merged eng-rel4 105ebd62 (per-line commit, test or "untested until a real day": checks/stream-s3.md)
- [x] E41 [defect] FIELD value arrays carry no qualifiers. They do (schema Array, validators, projection, suite) (2026-11-30; done: a real window with a roster below 64; h5-field/src/output.rs:291-302) BUILT branch s3, merged eng-rel4 105ebd62 (per-line commit, test or "untested until a real day": checks/stream-s3.md)
- [x] E9 [defect] FIELD qualifier order is not D-570's vocabulary order. It is sorted by vocabulary position (2026-12-01; done: a real body's qualifiers; h5-field/src/output.rs:175) BUILT branch s3, merged eng-rel4 105ebd62 (per-line commit, test or "untested until a real day": checks/stream-s3.md)
- [x] E49d [defect] The rare faults (`split_gap`, ivsc-history, `surface_start`) carry imprecise labels. They name their causes (2026-11-30; done: untested until a real day; vyreon-cli/src/views.rs:570,1219, day.rs:939) BUILT branch s3, merged eng-rel4 105ebd62 (per-line commit, test or "untested until a real day": checks/stream-s3.md)
- [x] E21 [records] Plan line 1.2: whether the provider's `/securities/{id}/prices/adjustments` covers bar-gap dates. A read-only API check on real gaps, result recorded (P-22 already shows EEM/XLV incomplete) (2026-11-28; done: the result in PROVIDER_FAULTS with its query) BUILT branch s3, merged eng-rel4 105ebd62 (per-line commit, test or "untested until a real day": checks/stream-s3.md)
- [x] E51a [dead code] The max-pain and greek-exposure definition text names an `adjusted_book` that is always empty. The text is fixed and `adjusted_book` deleted (2026-11-30; done: h5-derived tests pass; h5-derived/src/lib.rs:1931-1937,1980) BUILT branch s3, merged eng-rel4 105ebd62 (per-line commit, test or "untested until a real day": checks/stream-s3.md)
- [x] T1-S3 [tests] 64 REPLACE tags (h5-derived 22, h3-path 9, vyreon-cli derive/tests 9, h5-field 7, h3-p01 5, h3-p03 3, h3-pd01 3, h3-asset h5_field_panel 3, h3-p07 2, h3-daily-source 1) (2026-11-29; done: 0 tags) BUILT branch s3, merged eng-rel4 105ebd62 (per-line commit, test or "untested until a real day": checks/stream-s3.md)
- [x] T5-S3 [tests] Constructed inputs: LCG random midpoints 64x63x26 (h5-field/src/intraday.rs:613-616), NaN dividend and split ratio (ta.rs:816; h5_field_panel.rs:335), and a NaN close into `event_window_record` (derive/local.rs:688 untagged, :758). Each is replaced by a real case or deleted (2026-11-29; done: S6's real-data check finds none) BUILT branch s3, merged eng-rel4 105ebd62 (per-line commit, test or "untested until a real day": checks/stream-s3.md)
- [x] T2-S3 [tests] Trims still open: chain.rs's volume-versus-OI test reads its fixture instead of transcribing it; versions.rs's receipts are frozen with provenance (2026-11-30; done: no transcribed rows remain; `4.12.6/prune/keep-trim-not-done.tsv`) BUILT branch s3, merged eng-rel4 105ebd62 (per-line commit, test or "untested until a real day": checks/stream-s3.md)
- [x] T3-S3 [tests] h5-field option_field.rs's `real()` tests fail without the 219 MB `retained-2025-12-10/exports`. They read it from Spaces or are deleted (2026-11-30; done: they run in every environment) BUILT branch s3, merged eng-rel4 105ebd62 (per-line commit, test or "untested until a real day": checks/stream-s3.md)
- [x] X2 [defect] The FIELD owners state NO_PRIOR_HISTORY from 2024-07-10 although their panel is a calendar axis; core counts them ABSENT until settled. Settle the reason by the panel's real first dates (found by S5, 2026-12-01; done: real FIELD bodies of 2024-07-10..) BUILT branch s3, merged eng-rel4 105ebd62 (per-line commit, test or "untested until a real day": checks/stream-s3.md)
- [x] E54.33 [dead code] NO_ELIGIBLE_REPORTED_OI cannot be reached. It is deleted (2026-11-30; done: h3-o02 tests pass; h3-o02/src/lib.rs:247) (moved from S1 2026-12-01: its only site is h5-derived/src/lib.rs:584) BUILT branch s3, merged eng-rel4 105ebd62 (per-line commit, test or "untested until a real day": checks/stream-s3.md)

### S4 Company, macro, day plan and output (h3-macro, h5-company incl. capture, fnd, capval, events; h3-asset catalogue.rs, macro01_production.rs; vyreon-cli plan.rs, day.rs, rerun.rs, exports.rs, acq.rs; vyreon-coordinates; vyreon-api)
- [x] E18+E20 [guard] plan.rs parks or refuses a whole day for a missing macro or company capture, a stale input, a missing day-wide input (curve, manifest, carry), an absence naming no asset, or a refusing check. Each becomes the narrowest absence (only its readers) (2026-11-29; done: untested until a real day; vyreon-cli/src/plan.rs:452-492, 843-853) BUILT branch s4, merged eng-rel4 54329fe7 (per-line commit and test: checks/stream-s4.md)
- [x] E15+E55.5 [guard] MACRO01: a CPI/FEDFUNDS unit-label change or an unparseable start withholds (WITHHELD_INVALID_START), and one bad row fails all three series. A label change becomes a break, and each series stands alone (the 16/18-day lag re-checked) (2026-11-29; done: untested until a real day; h3-macro/src/lib.rs:445-461,493-504, source_capture.rs:545-549) BUILT branch s4, merged eng-rel4 54329fe7 (per-line commit and test: checks/stream-s4.md)
- [x] E42 [guard] Company capture stops at the first transport failure and gates all five records, withholding pages already delivered (this happened: D-520). Gating is per request (2026-11-30; done: untested until a real day; h5-company/src/bin/capture.rs:409-412) BUILT branch s4, merged eng-rel4 54329fe7 (per-line commit and test: checks/stream-s4.md)
- [x] E43 [guard] FND01's NCI < -1 and preferred-mismatch > 1 tolerances withhold. The findings are recorded beside the value (2026-11-30; done: untested until a real day; h5-company/src/science/fnd.rs:1524-1526) BUILT branch s4, merged eng-rel4 54329fe7 (per-line commit and test: checks/stream-s4.md)
- [x] E3 [defect] An ivsc-history inventory or closure error aborts `TaskCatalogue::new`, the whole day. It is contained, like :881-906 (2026-12-01; done: untested until a real day; h3-asset/src/catalogue.rs:1228-1232) BUILT branch s4, merged eng-rel4 54329fe7 (per-line commit and test: checks/stream-s4.md)
- [x] E5 [defect] A republish with no bound kept version falls back to the newest pre-cutoff version, a latent wrong number. It refuses; the assertion of the fallback at tests/rerun.rs:223 is removed (2026-12-01; done: untested until a real day; vyreon-cli/src/rerun.rs:195-197) BUILT branch s4, merged eng-rel4 54329fe7 (per-line commit and test: checks/stream-s4.md)
- [x] E25 [defect] On a short FEDFUNDS delivery, `not_delivered` deletes pages the capture already wrote. The pages are kept (2026-11-28; done: untested until a real day; h3-macro/src/bin/capture_source.rs:343-347,402-405) BUILT branch s4, merged eng-rel4 54329fe7 (per-line commit and test: checks/stream-s4.md)
- [x] E44+E55.7 [defect] An EVENTS01 partial SCHEMA terminal gives FAILED/CONTROL_FAILED, and CONTROL_FAILED also covers provider failures. Each becomes the narrowest absence with its own cause (2026-11-30; done: untested until a real day; h5-company/src/science/events.rs:936-939,950,983-984, capval.rs:782) BUILT branch s4, merged eng-rel4 54329fe7 (per-line commit and test: checks/stream-s4.md)
- [x] E6 [defect] The coordinates view of a faulted M0-PRINT-SIZE (H5-DIRECT NoneBody) is an empty list with no reason. It states the fault (2026-12-01; done: XLB 2025-12-10 real body; vyreon-cli/src/exports.rs:326, vyreon-coordinates/src/lib.rs:110-120,405-412) BUILT branch s4, merged eng-rel4 54329fe7 (per-line commit and test: checks/stream-s4.md)
- [x] E7 [defect] The coordinates view infers element kind from the value, so a null DATE/INTEGER role becomes NUMBER. The kind comes from the body (2026-12-01; done: a real withheld DATE role; vyreon-coordinates/src/lib.rs:215) BUILT branch s4, merged eng-rel4 54329fe7 (per-line commit and test: checks/stream-s4.md)
- [x] E55.12 [defect] M0-FIELD-ANALYTICS has no label of its own; it shares another's. It gets one (2026-11-30; done: a real body; vyreon-cli/src/exports.rs:66,684) BUILT branch s4, merged eng-rel4 54329fe7 (per-line commit and test: checks/stream-s4.md)
- [x] T1-S4 [tests] 37 REPLACE tags (vyreon-cli plan/day/rerun/acq/exports and tests 14, h5-company 13, vyreon-coordinates 5, h3-macro 4, h3-asset macro01 1) (2026-11-29; done: 0 tags) BUILT branch s4, merged eng-rel4 54329fe7 (per-line commit and test: checks/stream-s4.md)
- [x] T2-S4 [tests] Trims still open: vyreon-coordinates lib.rs:668 pops an axis label from a real body (the one trim that breaks the rule), and h3-macro's shutdown rows, capval's three and fnd's MSTR population need freezing with provenance (2026-11-30; done: no edited or transcribed rows) BUILT branch s4, merged eng-rel4 54329fe7 (per-line commit and test: checks/stream-s4.md)
- [x] T3-S4 [tests] bundle.rs, refcheck.rs and republish.rs (5 tests) skip without the 219 MB `retained-2025-12-10/exports`. They read it from Spaces or are deleted (2026-11-30; done: they run in every environment; vyreon-cli/tests/) BUILT branch s4, merged eng-rel4 54329fe7 (per-line commit and test: checks/stream-s4.md)
- [x] X17 [defect] Every nightly read idles 29-30 minutes waiting for the captures' source cutoffs (C-151). The wait is the shortest the cutoffs require (found by S5b, 2026-12-01; done: a real nightly's timing) BUILT branch s4, merged eng-rel4 54329fe7 (per-line commit and test: checks/stream-s4.md)
- [x] X24 [records] vyreon-coordinates maps ADJUSTMENT_IN_WINDOW and GAMMA_THIN_INPUT to qualifiers (found by S1, 2026-12-01) BUILT branch s4, merged eng-rel4 54329fe7 (per-line commit and test: checks/stream-s4.md)
- [x] X47 [machinery] E40's wiring: day.rs `field_options` passes `--not-listed` for profile members where universe.known_ticker(sym, T) == Some(None); FIELD_OPTIONS_METHOD to H5-FIELD-OPTIONS@5 (from S3) BUILT branch s4, merged eng-rel4 54329fe7 (per-line commit and test: checks/stream-s4.md)

### S5 Core (core-db, core-api, vyreon-core, deploy manifests; release.sh is S6's)
- [x] C3 [defect] A post Discord refused with a 4xx blocked every later post on its channel forever. It is now set aside with a stand-in notice, and the channel goes on (C-125, migration 0085; 74 passed). BUILT 8f55f6b (7ddcc08); NOT VERIFIED: untested until a real refusal (2026-11-23)
- [x] N1 [machinery] The census gets a class, "withheld without a ground", for the reason codes of the [guard] lines still open on this list. Its column must reach zero (2026-12-01; done: a test on a real published day's tally shows the column; zero once S1-S4's guards land; core-db/src/census.rs, coverage.rs) BUILT 38486a7 (C-126..; test 70e93a4: 760a8760's real 2025-09-23 and 2024-07-17)
- [x] C1 [machinery] First-dates table: the first date of option-interval trade counts, 2024-11-26 (ACT01's trade shares), is not declared, so 2024-07-09..11-25 counts as ABSENT, not BEFORE DATA BEGINS. Also role-level first dates, Table B lookbacks, and the engine's `private_roles` (2026-11-29; done: a real 2024-07-09 scorecard; core-db/src/coverage.rs:420-428) BUILT 38486a7, 4af4b54 (tests on AAPL 2024-09-25/12-03, ETHA 2024-07-23, IBIT 2024-11-27, AVGO 2024-07-15; private roles untested until a real day)
- [x] B6 [machinery] The census counts known NOT APPLICABLE cases as losses until dated tables back them (SAI-G01 unlisted cells, M0-IV-CHANGE NO_PRIOR_HISTORY/EXPIRED_BEFORE_T, M0-FIELD-ANALYTICS other branch, OPTBR01, EXPECTED-MOVE/EVENT-WINDOW distance, filer regime). Each gets its table (2026-11-30; done: a real day; core-db/src/coverage.rs:50-56) BUILT 38486a7 (test: AAPL and BABA 2024-07-09 real bodies, staged outside git)
- [x] C11 [machinery] Before the build, the in-block reference check goes off in `50-keda.yaml` in the same rollout as `20-core.yaml`'s REFCHECK_RERUN_HOURS (about 1,000 node-h if left on), with the sample plan set and the stride check (C-122). This is scripted, not done by hand (2026-12-01; done: a dry run on the manifests; applied before section 8) BUILT e588616 (`refcheck-mode.sh build|canary`; dry-run against the live cluster only; wired into release.sh by S6)
- [x] C8b [machinery] The adjustment ledger's digest is not recorded with each published day, a provenance gap. It is recorded (2026-11-18; done: the digest on a real published day; core-api/src/adjustments.rs) BUILT 4af4b54, 2b7df3a (untested until a real day)
- [x] C3b [defect] The background tasks' join handles are dropped (sender, progress, spend, deaths, backups, sweeper), so a task that ends is seen only for the watch. Each task's end is alerted (2026-11-23; done: untested until a real task end; vyreon-core/src/main.rs:1313-1337) BUILT 2237c62 (untested until a real task end)
- [x] C10 [defect] The claim does not send `max_attempts`; the engine defaults to 3, and core sets none. The field is sent (2026-11-17; done: untested until a real day; core-api/src/worker.rs:229-232) BUILT 4af4b54 (untested until a real day)
- [x] B7 [records] Census applicability for foreign private issuers: the 2026 SEC insider-reporting rule's effective and exempt dates are read and cited, and the applicability table is updated; until then BABA/TSM insider roles count as ABSENT (2026-11-28; done: the rule cited, the table in core) BUILT 38486a7 (FPIs' insider filings NOT APPLICABLE before 2026-03-18: HFIA Act, SEC Release 34-104903; test on BABA's real body)
- [x] C14 [records] Owner call 9: throughput is measured and recorded now (slow nightly 5.3 h against about 2 h, about 13 GB a day, per-worker concurrency at 800-1,270/min of 1,900, tape scaling oscillation, P-30 throttling, ordered passes about 1 GB). It is fixed only where it risks the budget or the nightly deadline (2026-11-24; done: the measurements recorded) RECORDED C-136 (nightly 5.5-10.1 h; peaks 1,900/min all workers; 429s at a median 734/min; ordered passes < 2 min; disk per day not measured)
- [x] C7 [records] Stale "pauses the queue" comments: C-101 removed pauses. The comments are fixed (2026-11-27; done: comments match code; core-db/src/work.rs:6,698, core-api/src/worker.rs:103) BUILT 4af4b54
- [x] C2a [dead code] Core's non-finite reader-scalar check cannot be reached (serde values cannot hold NaN). It is deleted (2026-11-29; done: core tests pass; core-db/src/publish.rs:1208-1213) BUILT 13d80b8
- [x] X3 [machinery] M0 sensors' per-axis states live only in their product streams, so the census never sees them and counts every M0 reading complete. The census reads them (found by S5, 2026-12-01; done: a real M0 body with a withheld axis) BUILT core b73aedc, cb04048, 3de4e2a (C-150; `core.stream_tally`, grains axis/axis_cell/axis_private/axis_expiry; tests on AAPL 2025-12-10 and 2025-09-23 real streams; migration 0089 recounts the 198 stream revisions' derived tallies)
- [x] X4 [defect] The nightly risks its 20:00 MT deadline (2026-11-23 ended 20:53, 11-25 19:05; C-136). Measure where a nightly's hours go and fix what decides the deadline (found by S5, 2026-12-01; done: three nightlies inside the deadline) BUILT core c7b944f, a559c9b, 0f48c98 (C-151: measured: a clean nightly 4.6-5.7 h, late days were lost attempts; fixed: a day waits only for its own 252-session tape window and a nightly's tapes are claimed first; test on the 2026-11-25 nightly); not yet seen on a real nightly
- [x] X11 [machinery] A core watch check: a live session whose captures lack a trades-API record is said (an observability gap) (found by S6, 2026-12-01) BUILT core c624c15, 30e98e3, 54846d1 (C-152, problem TRADES_API_NOT_RECORDED; test on TIP 2026-11-30's real cache; the recorded path untested until a real day)
- [x] X45 [machinery] Core's census classes: SMILE_SLOPE_NOT_A_PROBABILITY, X2's INSUFFICIENT_ELIGIBLE on references, FIELD value-array qualifiers counted where the census reads arrays, NO_QUALIFYING_COHORT and the two untranslatable codes (found by S3, S2) BUILT core 92519b5 (C-171); untested until a real day
- [x] X46 [machinery] Check that the API's detail=coordinates serves the new per-cell qualifiers (UACT cells, FIELD arrays) (found by S2) CHECKED, no change needed (reader_api test on a real AAPL bundle; the new qualifiers untested until a real day)
- [x] X54 [machinery] A health alert on a droplet capture `Capacity` failure or a root disk above 80% (C-182: the 2026-12-02 01:12 UTC disk event failed the continuity capture); the stream brief keeps builds under 80% BUILT core 7e6e22d (C-194: deploy/droplet/health-alert.sh + timer), NOT INSTALLED: the owner's step at the checkstop (a persistent droplet change)
- [x] X64 [defect] Core census: CDD-FND01's annual-only NOT_APPLICABLE gated by FILING_REGIMES, as CAPVAL01's public float is (X5) BUILT core ad891b3, 7202a36 (C-190; test on BABA's real FND01 body, revision 466)
- [x] X65 [records] listings.json records PLTR's (2024-11-26) and WMT's (2025-12-09) NYSE-to-Nasdaq transfers as dated facts (C-180) BUILT core 4884893 (C-191)
- [x] X66 [records] Settle occ.py: OCC is outside the single-provider pipeline; as a by-hand check beside the product it is recorded as by-hand (C8a) RECORDED core 3bca6a5 (C-192: OCC a by-hand check beside the product)
- [x] X67 [machinery] A tool comparing two images' values: float noise reported, larger differences tied to a decision (D-740); the census's 'every value that moved explained' runs on it BUILT branch s13, merged eng-rel4 6d6c9461 / core dc4f3ea (engine 550, core 95, suite 172 passed; checks/stream-s13.md)
- [x] X75 [dead code] C-075's hold of a day the engine's input plan refused (deaths.rs, stoprule.rs, watch.rs, work.rs "refused by the input plan") is no longer reached: the engine's plan never refuses a day (D-670). Retired with the release that carries D-670 (found by S4) BUILT core eb4a28e (C-193, migration 0097; MUST ship with the engine release carrying D-670)

### S6 Across both (replay budget, trades API, pin check, fixtures to Spaces, release.sh's checks: `deploy/k8s/ops/release.sh`)
- [x] B1 [machinery] Replay-file budget: the worker asks core before opening each replay file, and core grants it against a trailing hour (12, a core setting) or answers wait. A file resumed after its link expired is not a new file; the nightly goes first; every path is covered (tape jobs, day blocks' captures, verify, republish), with a daily files line (2026-12-01; done: a test (owner); shown at the second canary) BUILT core 0b1ffc5, 7def0df, 0dde746 (migration 0087), engine fd2cb422, 01e4bb4e; tests budget_tape::replay_files_are_granted_twelve_a_trailing_hour_the_nightly_first, core_client::a_replay_file_waits_at_the_gate_for_cores_grant; not verified on a real day (the second canary's verify job shows it)
- [x] B2 [machinery] Plan line 5.15, the trades-API reconciliation (D-089; P-04/P-23): on live days in the 7-day window, each asset's equity trades per 15-minute bin are reconciled against the tape, and the corrected volume is published with the reconciliation recorded (2026-11-04; done: a test on a real trades response frozen in Spaces; proven on a nightly day) BUILT engine 735d32c3..19654ed1 (D-682, read rule @14; PCR-UACT-I01 @11 with 4 observation roles), core 69a6b2f; test trades_api_real (TIP 2026-11-30, real API pages against the stored tape: tape short in all 26 bins, 4,144,133 vs 4,270,928 shares); not verified on a real day
- [x] B3 [machinery] Pin check: one function over every stored hash (kernel-contract and M0 method pins, Q02/Q03/Q05 ties) replaces the separate pin tests. `release.sh` step 1 runs it from the image as a worker command and refuses a stale pin (2026-12-01; done: the test, and a refusal on a scratch stale pin; h3-asset h4_quality.rs:1318, h4_run.rs:3717,3767) BUILT engine d663607a (`every_stored_pin_holds`, `h3-asset pin-check`; Q02/Q03/Q05 contract digests computed at build time)
- [x] N4+T4b [machinery] No Intrinio data in git: each fixture becomes a manifest (name, provider request, SHA-256), its bytes in the private Spaces bucket under one prefix, fetched by name and hash, re-fetched from the API when missing; replay slices are kept in Spaces once. About 1,223 engine and 234 core files move (2026-12-01; done: a hash-checked fetch, and a deleted fixture re-fetched to the same hash) BUILT core 4605964, 59ba48d, engine e8b9613e (`tools/fixtures.py`; 233 core and 1,119 engine files out of the tree, bytes in Spaces `fixtures/sha256/`; history untouched)
- [x] T4a [machinery] The real-data check, run by `release.sh`, which refuses: IEEE literals outside h1-numerics, RNG constants, a test without an origin line, a new digest assert, and a REPLACE count above zero (2026-11-29; done: passes on the release branch and fails on a scratch copy with one violation; the recurrence at d588_range_bid.rs:58 is the reason) BUILT core f8a8eb9 (release.sh's real-data check; refuses eng-rel4 today on its open T5 lines; REPLACE count reported until S1-S4/S7 finish, then refused)
- [x] E56 [machinery] The 4.12.7 guard sweep runs on the release line from `release.sh` at every release. It last ran on the 2026-11-29 branch union, never on eng-rel1..3; every reason gets a ground or a fix commit (2026-11-29; done: release.sh runs it on the fix-pass head with the table complete; `evidence/phase1-rebuild/4.12.7/`) BUILT core f8a8eb9, 2873a1a (the guard sweep on the release line, 679 rows; refuses today on 16 rows, each naming its open line)
- [x] C5 [machinery] The canary is not wired in. Admission (C-014 (b)) checks only for a non-empty JSON, and `release.sh` has no canary step; both are to read C-111's report (2026-11-10; done: release.sh refuses without a canary report on a scratch run; core-db/src/build.rs:160-162) BUILT core 4b2c589, dfbbb3f, 916b642 (migration 0088; release.sh step 13; `canary --verdict`; core.build_proven needs a recorded pass); test on the real 2024-07-09 reads; not verified on a real day
- [x] N5a [machinery] `release.sh` refuses a build that adds a compiler warning (engine and core); the cleanup itself is S7's N5b (2026-12-01; done: release.sh refuses a scratch warning) BUILT engine 7f14ebe4, core 59ba48d (release.sh refuses new compiler warnings: engine baseline 3, core 0; to 0 when N5b lands)
- [x] X15 [machinery] FIRST: every nightly (and every backfill block) downloads Intrinio's bulk option-EOD file for each of its window's 224 sessions from an empty disk (31-86 min a night; roughly 29 GB, mostly the same files as the night before): the repeated downloads Intrinio asked us to stop. The window's option-EOD captures are kept between runs in the private Spaces bucket under the provider prefix, and a run fetches only the sessions it lacks (engine bulk_eod.rs / h2-engine bulk-option-capture, core's capture store) (found by S5b, C-151, 2026-12-01; done: a real nightly downloading one option bulk file) BUILT engine a0ebd539, 15ab81eb, aab598ff, 24cec6c8, core 29a26b7, e9cb912, 69f7735, ba92c29 (C-160, D-690..: kept under Spaces `provider/intrinio/`, `core.provider_capture`, signed URLs, hash-checked; close-quote snapshot files kept too). VERIFIED on a real run 2026-12-02: TIP's 224-session window, 223 chains restored in 20 s, one bulk file downloaded
- [x] X16 [machinery] The replay-file budget (B1) covers every bulk file the workers open (option-EOD zips too), one grant per file (found 2026-12-01; done: a real bulk option fetch granted) BUILT engine a0ebd539, core c6ce237 (bulk option-EOD and snapshot part files ask core for a grant; shown on the real run: 2 grants); not yet on a production day
- [x] E28b-1 [machinery] Discoveries carry the quote-confirmed terms of each adjustment; a discovery pass seeds every ex-date before the build; h5_surface reads its specials (BABA 2024-06-13 0.66, 2025-06-12 0.95) from them; then adjusted-roots.json is deleted (split from E28b by S6b, 2026-12-02: core.adjustment_discovered is empty on production, and without the seeding pass specials would depend on which days were computed first) BUILT branch s13, merged eng-rel4 6d6c9461 / core dc4f3ea (engine 550, core 95, suite 172 passed; checks/stream-s13.md)
- [x] E28b-2 [records] WITHDRAWN by the owner 2026-12-02 (plan amendments 07:21): core's OCC-memo ledger stays (free public sources are fine; Intrinio is the primary paid provider); E28's OCC figure beside the provider-derived one is restored (S13)
- [x] X22 [guard] OIJ01's residual TV `max(0)` clamp turns a negative value into 0: removed, the value published as measured or undefined (found by S1, 2026-12-01) BUILT engine d2522c59 (residual TV published as computed; beyond rounding an engine fault); untested until a real day
- [x] X23 [defect] X1's rule for OIJ01, whose empty reference still says NO_ELIGIBLE_REFERENCE (found by S1, 2026-12-01) BUILT engine d2522c59 (empty reference: WITHHELD_BY_CHALLENGE or NO_PRIOR_HISTORY; OIJ01 @7-D-692); untested until a real day
- [x] X29 [machinery] Seed core's kept captures (X15) from the droplet's retained home before the build (chains and quote files from 2025-01-22 for every asset); `vyreon-inputs keep` needs a DAY_BLOCK/REFCHECK/REPUBLISH lease today, so an operator route or a seeding job kind. Without it the phase-1 range needs about 2,280 bulk files (~190 h at 12 an hour) on top of the tapes (found by S6b, 2026-12-02) BUILT core 9940499 (C-173: job kind SEED, `vyreon-core captures seed|seed-end`; tested end to end on XLB/SPY against the real bucket; production NOT seeded: whole retained home ~48k objects, ~5.8 GB, ~1.7 h, run after the release; command in C-173)
- [x] X30 [machinery] Measure on the cluster whether re-admitting a restored option chain costs about a capture's own admission; if so, restore the requoted source whole under a staleness rule that covers preparation changes (found by S6b, unconfirmed) MOVED to the census (a measurement on the cluster: re-admission cost of a restored chain, read from the census days' timings)
### S10 Engine follow-ups from S1-S3 (after S2/S3 merge; files of S1-S3's areas)
- [x] X33 [defect] FIRST: the tape reader takes a security's listing market from the provider's CURRENT record; Intrinio moved ARKK from ARCX to BATS on 2026-11-24, so a re-captured 2024 ARKK session would be derived under BZX (the wrong closing auction). The listing market is read point-in-time (dated listing history) before any re-capture; with it, judge TAPE_LISTING_RESTATED (D-468, whole sessions withheld when derived under an earlier listing statement) by the lens (found by S2, 2026-12-02; done: ARKK 2024-09-12 read under ARCX) BUILT branch s10, merged eng-rel4 268f2420 (per-line commit and test: checks/stream-s10.md)
- [x] X9 [guard] One untranslatable code refuses the whole ACT01 cohort. DESIGN ACCEPTED by the coordinator 2026-12-02 (S10's, same published effect, smaller): keep the cohort's 20 fixed slots and add an `unlisted` list to the Split/RootTranslation records instead of refusing; the readers give the ACT01 kernel Missing-count rows for those contracts at T (already an unsupported contract, totals as lower bounds); h3-act01's result carries LOWER_BOUND/PARTIAL_SAMPLE qualifiers. Untested until a real day (never fired). Details: checks/stream-s10.md BUILT branch s13, merged eng-rel4 6d6c9461 / core dc4f3ea (engine 550, core 95, suite 172 passed; checks/stream-s13.md)
- [x] X34 [guard] VS-Q03's FB/META option-chain challenge registry (h3-q03/src/lib.rs:143-158) retired under owner call 4 (found by S3, 2026-12-02) BUILT branch s10, merged eng-rel4 268f2420 (per-line commit and test: checks/stream-s10.md)
- [x] X35 [guard] h3-asset/src/path_candidate.rs:11 checks P01/PATH return agreement against a fixed 1e-12 and faults: moved to D-580's bound (found by S3) BUILT branch s10, merged eng-rel4 268f2420 (per-line commit and test: checks/stream-s10.md)
- [x] X36 [guard] PATH-L03-L07's 21-session window still waits for 22 bars (w21.rs `i<21`): published from its arithmetic minimum with the count (D-572) (found by S3) BUILT branch s10, merged eng-rel4 268f2420 (per-line commit and test: checks/stream-s10.md)
- [x] X37 [guard] A missing session inside a window still withholds P03's estimate and W21's: read the returns present (D-577) (found by S3) BUILT branch s10, merged eng-rel4 268f2420 (per-line commit and test: checks/stream-s10.md)
- [x] X38 [defect] E49d part 3: h3-iv-surface `ordinary_parts_of` turns an unusable dividend next to a known special into ENGINE_FAULT; it is a provider absence (moved from S3) BUILT branch s10, merged eng-rel4 268f2420 (per-line commit and test: checks/stream-s10.md)
- [x] X39 [defect] E32b's S1 half: on an image ex-date the surface stage's gamma flip still uses the old strikes (found by S3) BUILT branch s10, merged eng-rel4 268f2420 (per-line commit and test: checks/stream-s10.md)
- [x] X40 [guard] The archive derive path (`derive_day`, vyreon-cli derive/mod.rs) still faults the whole object on one record error (E54.34's other path) (found by S3) BUILT branch s10, merged eng-rel4 268f2420 (per-line commit and test: checks/stream-s10.md)
- [x] X41 [dead code] chain::Contract::standard is always true and oi_contracts always equals oi: deleted (found by S3) BUILT branch s10, merged eng-rel4 268f2420 (per-line commit and test: checks/stream-s10.md)
- [x] X42 [records] DLM-VWAP's `source` text (technical.rs:83) names the consolidated tape on live days although the values come from the trades API (found by S2) BUILT branch s10, merged eng-rel4 268f2420 (per-line commit and test: checks/stream-s10.md)
- [x] X43 [tests] DLM-VWAP's D-569 record path gets a real-case test through derive/archive.rs on SPY 2025-04-11's frozen tape cache (found by S3) BUILT branch s10, merged eng-rel4 268f2420 (per-line commit and test: checks/stream-s10.md)
- [x] X44 [tests] h3-asset's h5_field_panel tests still need VYREON_FIXTURES/retained-2025-12-10/results (SPY's and QQQ's P01 views) and skip: those move to Spaces (found by S3) BUILT branch s10, merged eng-rel4 268f2420 (per-line commit and test: checks/stream-s10.md)
- [x] X50 [tests] S3's E37/E38 tests (h5_intraday_panel: the_new_readers_first_session_states_the_earlier_reader, one_unread_session_removes_that_session_alone) read core's real caches of 2026-11-25/27/30 written by readers @14/@16; under the integrated reader identity (S2's E65b and RS lines) they are another reader's and every member faults. Re-capture those three sessions under the integrated reader (9 replay files, ask the coordinator), freeze them as Spaces fixtures, re-state the tests (found on the combined run 2026-12-02: 550 passed, these 2 failed) BUILT s10 268f2420 (only 2026-11-30 re-captured: 3 replay files; frozen as Spaces fixture `intraday-transition` under reader identity 4b6c53c8; re-capture again if the reader identity moves)
- [x] X52 [machinery] A core watch check alerts when Intrinio's current listing_exchange_mic for a member disagrees with the open span in core's listings.json (C-170) (found by S10, 2026-12-02) BUILT branch s13, merged eng-rel4 6d6c9461 / core dc4f3ea (engine 550, core 95, suite 172 passed; checks/stream-s13.md)
- [x] X53 [records] Census each Network-B member's Corrected Consolidated Close (`9`) senders on the re-captured caches, to confirm ARKK is the only listing transfer since 2023-05 (a hypothesis today) (found by S10) SETTLED C-180 (PROVEN on 55,998 caches: ARKK the only Network-B transfer; PLTR 2024-11-26 and WMT 2025-12-09 changed tape, recorded by X65)
### S11 Engine settlement follow-ups (from S8, 2026-12-02; per-line context: checks/stream-s8.md)
- [x] K20 [guard] FIRST: h3-iv-surface/src/stage.rs:450-465 gives a contract with no sigma of its own the surface's sigma or the opposite right's, and M0-GAMMA weights by it (h3-m0-gamma/src/lib.rs:186-191): a substitution the owner ruled against on 2026-11-28 (plan 2.14: such a contract "stays withheld"). The fill is removed (PROVEN by S8) BUILT branch s11, merged eng-rel4 511667cd (full engine workspace 547 passed; checks/stream-s11.md)
- [x] K22 [guard] vyreon-cli/src/close_quotes.rs:980-1010: one unreadable snapshot row refuses its security's whole quote file. D-253's rule instead: a bad row is no row (PROVEN by S8) BUILT branch s11, merged eng-rel4 511667cd (full engine workspace 547 passed; checks/stream-s11.md)
- [x] X55 [guard] h5-derived `surface_straddle`: SLICE_AT_FIT_BOUND and CALENDAR_INVALID_AT_STRIKE withhold a computed price; they become qualifiers on the published price (D-730 item 3) BUILT branch s11, merged eng-rel4 511667cd (full engine workspace 547 passed; checks/stream-s11.md)
- [x] X56 [guard] h3-iv-surface `fit_day_window`/`fit_day_reason`: drop the both-sides-of-the-money condition (no ground); on a no-fit day publish point_quotes, bound_quotes, fitted_expiries (D-730 item 4) BUILT branch s11, merged eng-rel4 511667cd (full engine workspace 547 passed; checks/stream-s11.md)
- [x] X57 [defect] h3-asset h4_m0_gamma_change.rs: when T-5 is the ex-date, translate T-5 through the image as VS-O03's record_oi_crossing does (D-732) BUILT branch s11, merged eng-rel4 511667cd (full engine workspace 547 passed; checks/stream-s11.md)
- [x] X58 [guard] h3-iv-surface fit: a static-arbitrage residue above CALENDAR_TOL publishes the fit with the residue recorded instead of returning None (E54.9) BUILT branch s11, merged eng-rel4 511667cd (full engine workspace 547 passed; checks/stream-s11.md)
- [x] X59 [defect] State NO_TIME_VALUE apart from the solver bracket edges (engine); core puts NO_TIME_VALUE in UNDEFINED_ON_THE_DAY_REASONS and the bracket edges plus NUMERICAL_NONCONVERGENCE in ENGINE FAULT (D-731) BUILT branch s11, merged eng-rel4 511667cd (full engine workspace 547 passed; checks/stream-s11.md)
- [x] X60 [dead code] The overlay's session volume fault (`volume: false`) and its readers (quote_overlay.rs, occ.rs, source_identity_admission.rs); FND01's counterfactual evaluations and AcceptanceClock::Missing (D-730); VYREON_PREFETCH_NICE and its branch (D-736 c) BUILT s11 48f7295d for the overlay volume fault and VYREON_PREFETCH_NICE; the FND01 counterfactuals and AcceptanceClock::Missing are X60b (S7b)
- [x] X61 [defect] Run the one-year-window census; DLM-BETA `*_1y` computed on 252 returns or renamed (D-738) BUILT branch s11, merged eng-rel4 511667cd (full engine workspace 547 passed; checks/stream-s11.md)
- [x] X62 [tests] Freeze one real two-tape session from core's stored cache (e.g. SPY 2025-11-10) as the reference suite's per-day condition-table case; no download (D-738) (S11 2026-12-02: core's stored caches hold bins only, no raw prints; APPROVED by the coordinator: one real two-tape session's three replay files (DIA 2025-11-10), streamed, the slice frozen in Spaces; moved to S7b) BUILT branch s7b, merged eng-rel4 4fbfbf34 / core 0c3d33f (engine 542, suite 173, core 94; checks/stream-s7b.md)
- [x] X63 [records] Comments: h5-derived/src/unusual.rs:246-248 ("until 48 sessions"; MIN_ELIGIBLE is 1), core-contract MAX_ENTRY_BYTES ("two orders of magnitude": about 5x the largest real entry), h3-iv-surface/src/lib.rs:858-863 cites D-186 BUILT branch s11, merged eng-rel4 511667cd (full engine workspace 547 passed; checks/stream-s11.md)
### S12 Company and macro follow-ups (from S4, 2026-12-02; context: checks/stream-s4.md)
- [x] X68 [guard] The security and insider supplements still fail whole when one request is not delivered (E42's other side): each request is gated alone, the rest published BUILT engine be85e75a (D-770); untested until a real day
- [x] X69 [defect] The macro capture's cutoff wait (15 minutes after the capture starts) settles at the capture's end as EXQ01's now does (D-676); ACT01's 15-minute margin judged the same way; measured on the first real nightly BUILT engine 0cbbb3ee (D-771); untested until a real fill
- [x] X70 [machinery] Core carries the previous reading's CPI and FEDFUNDS labels in the macro context (C-107), so a relabel marks BREAK_IN_SERIES on its first session only (engine + core) BUILT core a4aa352, engine 3cdaaf0c (C-196, D-772); untested until a real relabel
- [x] X71 [records] The CPI/G.17 release table extends past November 2027 MOVED (D-773): BLS and Fed schedules end at November 2027 data and the table holds every published date; extend when the 2028 schedules publish (before mid-January 2028), outside phase 1
- [x] X73 [tests] The D-358 refusal text written into core_client.rs's and fill.rs's tests (`a_refusal_is_the_absence_on_the_last_attempt_only`) is tied to the real 2025-01-10 refusal record or stated untested BUILT engine cc7f3247 (D-774: origins cite core.lease 230/240/250 of tape job 259)
- [x] X74 [machinery] tools/dev/remote-cargo seeds a new worktree's tree on the build host from an existing one (the first sync of a fresh worktree ran at ~1 MB a minute and over an hour), and stops creating an empty target-<name> for every worktree (found by S3, S4) BUILT core 083a5e9 (C-195; a fresh worktree's first sync 20 s)
### S13 Last engine follow-ups (after S11 and S12 merge; from S7a, 2026-12-02; context: checks/stream-s7a.md)
- [x] X76 [defect] Where one code means both "undefined" and "input missing", split it (C-206): VS-O03/O06 `oi_marginal` (ZERO_ELIGIBLE_OI_MASS), VS-O01 `strike_gap`, CDD-FND01 yoy percentile (NO_PRIOR_HISTORY), SAI-PD01 z (INSUFFICIENT_ELIGIBLE under 2), FIELD SYNC01/FDSYNC01/RMT01/SUB01 KernelError::Degenerate, FIELD-GRP01's one-member groups BUILT branch s13, merged eng-rel4 6d6c9461 / core dc4f3ea (engine 550, core 95, suite 172 passed; checks/stream-s13.md)
- [x] X77 [guard] DLM-BETA `beta_1y` is withheld on a constant asset, where cov/var = 0 is a value: published BUILT branch s13, merged eng-rel4 6d6c9461 / core dc4f3ea (engine 550, core 95, suite 172 passed; checks/stream-s13.md)
- [x] X78 [guard] vyreon-cli/src/derive/archive.rs:459-461 still restarts the DLM bar history at an unordered bar, where D-641 reads such a bar as delivered: aligned (effect a hypothesis; no unordered bar in the store) BUILT branch s13, merged eng-rel4 6d6c9461 / core dc4f3ea (engine 550, core 95, suite 172 passed; checks/stream-s13.md)
- [x] X79 [defect] h5-derived `on_image_rows` leaves the second of two old strikes that merge onto one image strike unresolved (the suite adds both): resolved (hypothesis whether real days hit it) BUILT branch s13, merged eng-rel4 6d6c9461 / core dc4f3ea (engine 550, core 95, suite 172 passed; checks/stream-s13.md)
- [x] X80 [defect] M0-IV-CHANGE and M0-GAMMA-CHANGE put ADJUSTMENT_IN_WINDOW on every coordinate incl. withheld and NOT_APPLICABLE ones, while IVSC, V03, O03 put it on supported values only: aligned to supported values only (the suite then mirrors it) BUILT branch s13, merged eng-rel4 6d6c9461 / core dc4f3ea (engine 550, core 95, suite 172 passed; checks/stream-s13.md)
- [x] X81 [records] `ta::fibonacci`'s tie rule (high at its last occurrence, low at its first) comes from Rust's max_by/min_by, not a decision: stated in a decision BUILT branch s13, merged eng-rel4 6d6c9461 / core dc4f3ea (engine 550, core 95, suite 172 passed; checks/stream-s13.md)
### S14 Definition rework from K20 (priority 1: a definition that cannot publish is reworked, not guarded)
- [x] X87 [defect] K20 removed the sigma fill, so contracts with no sigma of their own (deep in-the-money rows, no-time-value rows) leave M0-GAMMA, M0-GAMMA-CHANGE, DLM-GREEK-EXPOSURE and the gamma profile: on 2025-12-10 the fill had carried 47% of UUP's open interest with Greeks, 50% of DBA's, 21% of VGK's, 4% of XRT's. Give those rows a sigma of their own by an established method (e.g. an American model inverted on the row's own quotes or intrinsic-bound handling per the literature; cite it), so the exposures cover them measured, not borrowed (found by S11, 2026-12-02) BUILT branch s14 2583080a (D-800: an offer with no bid is marked mid of [exercise value, ask] and inverted from its own quote; a mark at or below exercise value is in the exercise region: delta +/-1, gamma 0, no sigma; Merton 1973, Hull ch.11, Shreve II 8.3-8.4, market-research 38_m0_science.md 17.2-17.3; one-year OI with Greeks on 2025-12-10: UUP 42.9% -> 99.5%, DBA 55.3% -> 99.5%, VGK 54.8% -> 100%, XRT 96.4% -> 100%; witness test on the four real files; full workspace 548 passed; merged eng-rel4 2583080a)
- [x] X90 [defect] (S14) Rows between exercise value and the model's lowest value (state 3, BELOW_DOMAIN: UUP 15 contracts, DBA 3, 0.5% of the book) stay unmeasured; their zero-volatility Greeks are determinate (gamma 0) once the deterministic optimal exercise time is computed: built (found by S14) BUILT branch s14b, merged eng-rel4 3eb9eac2 (D-801: a mark at or below the model's lowest value is read at its zero-volatility limit, the exact optimal exercise time on the forward path (h1_numerics::american_zero_vol); UUP and DBA 100% of open interest measured; workspace 550, suite 172 passed)
- [x] X91 [guard] (S14) M0-ANALYTICS states NonpositiveMidpoint for a zero-bid contract; the M0 design (market-research 38_m0_science.md 17.2: "Zero bid is allowed only in the own contract") admits ask/2 as the contract's own mark: its own IV publishes, labelled one-sided. DECIDED by the coordinator 2026-12-02 by the project's documented design (found by S14) BUILT branch s14b, merged eng-rel4 3eb9eac2 (D-802: M0-ANALYTICS publishes a one-sided offer's own IV (ONE_SIDED_OFFER) from D-800's mark, mid of [exercise value, ask] = ask/2 out of the money; found a real zero-bid case DBA 2026-09-24; D-604's thin-slope refit now untested until a real day; workspace 550, suite 172 passed)

### S7 Tests, the reference suite, and real-data cleanup not owned by S1-S6 (tools/reference; cross-crate sweeps after S1-S4 merge)
- [x] E29 [machinery] Plan line 4.10.5's remainder: the suite's merge check reloads sessions (a 200-session window against about 140 prefetched). It is merged through F1, with 2024-09-19's timing before and after (2026-11-28; done: the timing recorded; tools/reference/refcheck/chain_ctx.py:40, chain.py:754) BUILT branch s7a, merged eng-rel4 c66ae0c4 / core cffebe8 (per-line: checks/stream-s7a.md)
- [x] E67 [defect] FND02's PROVIDER_BASIS is not mirrored in the suite, which gives a false disagreement on TSM/BABA every day. The suite mirrors it (2026-11-30; done: TSM/BABA real body; tools/reference/refcheck/owners/cdd_fnd02.py:70-78 against fnd.rs:2126) BUILT branch s7a, merged eng-rel4 c66ae0c4 / core cffebe8 (per-line: checks/stream-s7a.md)
- [x] E58b [records] `causes.py` is still marked DRAFT. Its cause classes are made final (2026-10-22; done: no DRAFT, classes cited; tools/reference/refcheck/causes.py:2) BUILT branch s7a, merged eng-rel4 c66ae0c4 / core cffebe8 (per-line: checks/stream-s7a.md)
- [x] E57.7 [records] About 45 stale code comments, labels and old-map rows (SENSORS section 7 code-against-document lists, for example macro01_production.rs:389) are fixed across crates (2026-11-30; done: each listed site matches its code) BUILT branch s7b, merged eng-rel4 4fbfbf34 / core 0c3d33f (engine 542, suite 173, core 94; checks/stream-s7b.md)
- [x] T1-S7 [tests] 40 REPLACE tags in `tools/reference/tests` (2026-11-29; done: 0 tags) BUILT branch s7a, merged eng-rel4 c66ae0c4 / core cffebe8 (per-line: checks/stream-s7a.md)
- [x] T3-S7 [tests] 50 Python tests in 8 files skip without a golden dump. They run on real dumps fetched from Spaces, or are deleted with their paths stated untested (2026-11-21; done: 0 unresolved skips; `4.12.6/prune/skip-unresolved.tsv`) BUILT branch s7a, merged eng-rel4 c66ae0c4 / core cffebe8 (per-line: checks/stream-s7a.md)
- [x] T5-S7 [tests] An untagged `float("inf")` bound is constructed input. It is replaced by a real case or deleted (2026-11-29; done: the real-data check finds none; tools/reference/tests/test_report_write.py:32) BUILT branch s7a, merged eng-rel4 c66ae0c4 / core cffebe8 (per-line: checks/stream-s7a.md)
- [x] N5b [dead code] The engine and core workspaces become warning-free (2026-12-01; done: `cargo build` and the tests with zero warnings, which S6's N5a then keeps) BUILT branch s7b, merged eng-rel4 4fbfbf34 / core 0c3d33f (engine 542, suite 173, core 94; checks/stream-s7b.md)
- [x] N6 [dead code] A script lists pub items and binaries with no production caller, and those are deleted (2026-12-01; done: the script's list empty on the release head) BUILT branch s7b, merged eng-rel4 4fbfbf34 / core 0c3d33f (engine 542, suite 173, core 94; checks/stream-s7b.md)
- [x] E11 [dead code] The detached readers `read-h4-assets-indexed` and `read-h4-measurement` have no production caller. They are deleted, not given aliases (2026-12-01; done: h3-asset builds without them; h3-asset/src/main.rs:300,332) BUILT branch s7b, merged eng-rel4 4fbfbf34 / core 0c3d33f (engine 542, suite 173, core 94; checks/stream-s7b.md)
- [x] B5 [defect] INSUFFICIENT_ELIGIBLE and DEGENERATE_INPUT each mean both "undefined" and "input missing", so the census counts undefined statistics as ABSENT. The engine codes are split, or core's grain is set per role (C-121) (2026-11-30; done: the census classes a real day of each kind; core-db/src/coverage.rs:103) (moved from S6 2026-12-01: it needs the census naming roles (core) or the engine's reason codes split across S1-S4's crates; after S1-S4 merge) BUILT branch s7a, merged eng-rel4 c66ae0c4 / core cffebe8 (per-line: checks/stream-s7a.md)
- [x] X12 [machinery] The release's guard sweep cannot see reasons emitted through an enum's Debug name (e.g. NOT_REPORTED_BY_FILER); it reads them (found by S6, 2026-12-01) BUILT branch s7a, merged eng-rel4 c66ae0c4 / core cffebe8 (per-line: checks/stream-s7a.md)
- [x] X18 [machinery] A release that withdraws the build of a running nightly cancels it (7.7 h lost on 2026-11-23, before C-077's drains): verify C-077's drain covers a nightly lease and, if not, release.sh lets the live nightly publish (found by S5b, 2026-12-01) BUILT core 21c8b17, e82ac21 (C-172: release.sh step 5 waits, queue paused, until no nightly tape/history-pass/unread-day lease is live; drain coverage verified on the 2026-11-24 real case)
- [x] X19 [machinery] M0-IV-CHANGE's NO_PRIOR_HISTORY for an expiry listed after T-5 counts ABSENT; a dated expiry-listing table makes it NOT APPLICABLE (found by S5b, 2026-12-01) BUILT core e0bc143, 9f334f7, engine b510213d, 1fc64f2a (C-174, D-720; test on production SPY 2026-11-30: 96 pieces NOT APPLICABLE)
- [x] X21 [defect] `tools/fixtures.py add` pulls git-tracked files into a FIXTURES manifest (it did with the two scorecard projections); it skips tracked files (found by S5b, 2026-12-01) BUILT branch s7a, merged eng-rel4 c66ae0c4 / core cffebe8 (per-line: checks/stream-s7a.md)
- [x] X25 [tests] The reference suite mirrors S1's changes: D-610's challenge mirrors (surface/context.py, surf_m0.py, surf_v03_change.py, opt_oi.py), m0_scenarios.py for the refit, the actual-payoff check removed from surf_m0.py, M0-GAMMA's one-cell rule, chain.py for E26/E70-ov3/E53d, the E27/E59a/X1 roles; the suite stops reading adjusted-roots.json (found by S1, 2026-12-01) BUILT branch s7a, merged eng-rel4 c66ae0c4 / core cffebe8 (per-line: checks/stream-s7a.md)
- [x] X26 [dead code] h3_o01::converted_code; h3-m0-analytics' European/forward kernels (calculate_spot, sensitivity, forward.rs); occ::feed_snapshot (tests only); the unused LABELS import in h4_m0_analytics.rs; h3-o06's candidate path that errors on O02's None entropy (found by S1, 2026-12-01) BUILT branch s7b, merged eng-rel4 4fbfbf34 / core 0c3d33f (engine 542, suite 173, core 94; checks/stream-s7b.md)
- [x] X27 [tests] Tests still falling back to workspace/fixtures: option_feed.rs:410 and h4_act01_source.rs:543 (S2's files), the read_slots helpers in Q01 and unusual_contract_units, the QQQ history-row REPLACE tag in h4_run.rs (found by S1, 2026-12-01) BUILT branch s7b, merged eng-rel4 4fbfbf34 / core 0c3d33f (engine 542, suite 173, core 94; checks/stream-s7b.md)
- [x] X31 [tests] The reference suite's OIJ01 mirror follows X1/X23 (opt_oij.py:132, causes.py:22, tests/test_chain.py:108 still say NO_ELIGIBLE_REFERENCE) (found by S6b, 2026-12-02) BUILT branch s7a, merged eng-rel4 c66ae0c4 / core cffebe8 (per-line: checks/stream-s7a.md)
- [x] X32 [tests] The two spill tests (h2-engine prepare_capture, h2-q01 UNG) fail when the host has under 20% free disk: they run under a declared spill budget independent of the host's fill (found by S6/S3/S6b, 2026-12-02) BUILT branch s7a, merged eng-rel4 c66ae0c4 / core cffebe8 (per-line: checks/stream-s7a.md)
- [x] X48 [tests] The reference suite mirrors S2/S3: D-640..D-645 (P01/PATH with no challenge, P03 truncated windows, P07's median of delivered priors, PRICE-LEVELS counts and the 253-bar year in dlm_price_levels.py, PD01's 20 roles), DLM-OI-CHANGE no longer withheld at an ex-date (dlm_chain.py:361, chain.py:1870, :2154), the new roles, FDRMT01's minimum 2, the reader break, X2's reason, FIELD's array qualifiers, stale label notes in surf_dlm.py; causes.py classifies NO_QUALIFYING_COHORT and the untranslatable codes (found by S2, S3); and D-708 (W21/P03 returns present, counts and labels), D-709, D-704 (found by S10) BUILT branch s7a, merged eng-rel4 c66ae0c4 / core cffebe8 (per-line: checks/stream-s7a.md)
- [x] X82 [tests] (S7b) The suite mirrors DLM-EVENT-WINDOW's RELEASED and released_accepted_at (D-652, E54.31): its select_expected and the engine's confirmed() use different cutoffs BUILT, untested until a real day branch s7b, merged eng-rel4 4fbfbf34 / core 0c3d33f (engine 542, suite 173, core 94; checks/stream-s7b.md)
- [x] X83 [dead code] (S7b) The suite's "converted row" handling, dead since D-581 (chain.py's convert-and-merge block and merge_lost; the x.converted checks in chain_ctx, surface/controls, surf_m0, surf_dlm, opt_quality, dlm_chain, opt_oi) BUILT branch s7b, merged eng-rel4 4fbfbf34 / core 0c3d33f (engine 542, suite 173, core 94; checks/stream-s7b.md)
- [x] X84 [defect] (S7b) The suite's D-125 volume loop counts adjusted-root snapshot volume, which the engine (D-586) does not (ambiguity counters only) BUILT, untested until a real day branch s7b, merged eng-rel4 4fbfbf34 / core 0c3d33f (engine 542, suite 173, core 94; checks/stream-s7b.md)
- [x] X86 [defect] (S7b) `tools/fixtures.py add` rewrites the whole manifest from the files present: run on an unfetched directory it drops every absent fixture; it keeps entries whose files are absent (found by S12) BUILT branch s7b, merged eng-rel4 4fbfbf34 / core 0c3d33f (engine 542, suite 173, core 94; checks/stream-s7b.md)
- [x] X60b [dead code] (S7b) FND01's counterfactual evaluations and AcceptanceClock::Missing in h5-company (D-730) BUILT branch s7b, merged eng-rel4 4fbfbf34 / core 0c3d33f (engine 542, suite 173, core 94; checks/stream-s7b.md)
- [x] X88 [machinery] (S7b) Core census rows: NO_TIME_VALUE (UNDEFINED ON THE DAY), M0-IV-CHANGE's LOG_OF_NON_POSITIVE/ZERO_DENOMINATOR, the bracket edges and NUMERICAL_NONCONVERGENCE (ENGINE FAULT), the new observations (X59's core half, D-731) BUILT, untested until a real day branch s7b, merged eng-rel4 4fbfbf34 / core 0c3d33f (engine 542, suite 173, core 94; checks/stream-s7b.md)
- [x] X89 [dead code] (S7b) The overlay's faults.oi and faults.analytics are hard-coded false like the volume fault was: their FAULT_OI/FAULT_ANALYTICS branches deleted once no other path emits them; h3-m0-analytics' European calculate_spot and sensitivity::calculate (no production caller, a D-079 in-the-money withholding inside): checked and deleted BUILT branch s7b, merged eng-rel4 4fbfbf34 / core 0c3d33f (engine 542, suite 173, core 94; checks/stream-s7b.md)
- [x] X92 [defect] (S7b) DLM readings on a day with an unordered bar do not carry AS_CAPTURED, though P01 does (D-641) BUILT, untested until a real day branch s7b, merged eng-rel4 4fbfbf34 / core 0c3d33f (engine 542, suite 173, core 94; checks/stream-s7b.md)
- [x] X93 [tests] (S7b) The suite's DLM-BETA mirror still names the `_1y` roles D-757 renamed to `_250`; its ACT01 mirror still refuses a partly unlisted cohort (follow D-795) BUILT branch s7b, merged eng-rel4 4fbfbf34 / core 0c3d33f (engine 542, suite 173, core 94; checks/stream-s7b.md)
- [x] X94 [guard] (S7b) D-795's remaining whole-cohort refusals judged by the lens or made per contract BUILT, untested until a real day branch s7b, merged eng-rel4 4fbfbf34 / core 0c3d33f (engine 542, suite 173, core 94; checks/stream-s7b.md)
- [x] X95 [records] (S7b) Label bumps that name no decision are tied to one, and the census gets an explanations file for values that moved under an unchanged label (X67's image-diff ties each difference to a decision) BUILT branch s7b, merged eng-rel4 4fbfbf34 / core 0c3d33f (engine 542, suite 173, core 94; checks/stream-s7b.md)

### S8 Records (DECISIONS, SENSORS section 7 and the 4.12.7 table, PROVIDER_FAULTS, MILESTONES; settles what waited on the owner; a settlement that changes code goes to its stream's line)
- [x] E57.1 [records] AUDIT section B's 61 contradicting decisions get status lines (for example D-008, D-049, D-051, D-080) (2026-11-28; done: each carries its state) SETTLED and recorded, branch s8 / s8-core (engine D-730..D-740, core C-180..C-182; per-line: checks/stream-s8.md)
- [x] E57.2 [records] There are two `## D-405` headings (engine DECISIONS:15613,16072). One is renamed (2026-11-28; done: headings unique) SETTLED and recorded, branch s8 / s8-core (engine D-730..D-740, core C-180..C-182; per-line: checks/stream-s8.md)
- [x] E57.3 [records] Rules in force 17 still says the reference-check change is not built; C-119 built it (2026-11-28; done: the rule's text current; engine DECISIONS:121-123) SETTLED and recorded, branch s8 / s8-core (engine D-730..D-740, core C-180..C-182; per-line: checks/stream-s8.md)
- [x] E57.4 [records] Rule 6 states "no day is held..." twice. One is deleted (2026-12-01; done: engine DECISIONS:72,75) SETTLED and recorded, branch s8 / s8-core (engine D-730..D-740, core C-180..C-182; per-line: checks/stream-s8.md)
- [x] E57.5 [records] D-571 has no status line for the SYNC01/RMT01 minimums that D-572 H14 superseded (2026-12-01; done: engine DECISIONS:22540) SETTLED and recorded, branch s8 / s8-core (engine D-730..D-740, core C-180..C-182; per-line: checks/stream-s8.md)
- [x] E57.6 [records] The engine's `docs/MILESTONES.md` and its AGENTS "Current work" are stale. They are deleted, pointing to core's MILESTONES (2026-11-30; done: engine AGENTS.md:41-47) SETTLED and recorded, branch s8 / s8-core (engine D-730..D-740, core C-180..C-182; per-line: checks/stream-s8.md)
- [x] C12 [records] MILESTONES: plan lines for 4.12.9 and 5.15; the standing ruling's "Fix list" reference (satisfied once this section is pasted); 5.14's CONTRADICTION in `evidence-status`; the stale Listed lines (evc_history, quote_file, 10% hold, MIN63) (2026-11-29; done: `tools/plan/evidence-status` clean) APPLIED 2026-12-02 by the coordinator: settled waiting items removed; plan lines 4.12.9 and 5.15 recorded here (4.12.9: the pre-canary fix list, plan-amendments ~585, core C-121; 5.15: the trades-API reconciliation, BUILT D-682/D-624, fix list B2); the standing-rulings cut to its KEEP rows (#2, #5, #28, #43, #53, #63 + pointers to C-181, D-740, PRODUCT_INTENT) and the stale Listed lines (MIN63, Occ::quote_file None, the tenth-of-slots hold, D-404 evc_history) go in the handoff prune (S9, tag first)
- [x] W3 [records] The rulings census: retire the pure duplicates; turn the engineering items into C-numbers; put the 9 intent items into PRODUCT_INTENT (both copies); verify the 8 standard items, including the 4 citations named from memory; settle the 7 unsure (2026-11-26; done: `rulings-census-2026-11-26.md` fully applied) SETTLED and recorded, branch s8 / s8-core (engine D-730..D-740, core C-180..C-182; per-line: checks/stream-s8.md)
- [x] C8a [records] PROVIDER_FAULTS P-05/P-12 say the OCC comparison "runs beside the product", but `occ.py` is run by hand. Schedule it or reword it. P-22's "every strike-offset special" is reconciled with the specials not entered (2026-11-18; done: the text matches the practice) SETTLED and recorded, branch s8 / s8-core (engine D-730..D-740, core C-180..C-182; per-line: checks/stream-s8.md)
- [x] C4 [records] Recompute selects days by method label. The record states that labels implement the owner's "recompute only where published values change" (#58), with recompute off for phase 1 (2026-11-26; done: the C-079 status line; core-db/src/recompute.rs:1-8) SETTLED and recorded, branch s8 / s8-core (engine D-730..D-740, core C-180..C-182; per-line: checks/stream-s8.md)
- [x] C2b [records] Core's 256 MiB `MAX_ENTRY_BYTES` is a memory bound, about 100 times the measured entry. Its basis is recorded (2026-11-29; done: C-113's status line; core-contract/src/lib.rs:45,282) SETTLED and recorded, branch s8 / s8-core (engine D-730..D-740, core C-180..C-182; per-line: checks/stream-s8.md)
- [x] E54.6 [records] The overlay's 1%-of-high and D-112's 1%-of-S constants are grounded (Hull, Merton). They are stated as convention, with the citation, in the 4.12.7 table (2026-11-30; done: the table row; quote_overlay.rs:568,1798,2329) SETTLED and recorded, branch s8 / s8-core (engine D-730..D-740, core C-180..C-182; per-line: checks/stream-s8.md)
- [x] E54.9 [records] VS-IVS01's static-arbitrage residue gets its cause stated (2026-11-30; done: the table row; h3-iv-surface/src/lib.rs:852) SETTLED and recorded, branch s8 / s8-core (engine D-730..D-740, core C-180..C-182; per-line: checks/stream-s8.md)
- [x] E55.1 [records] VS-Q04's frozen cutoff instant is traced and answered in SENSORS with a code citation (2026-11-30; done: the SENSORS row; h3-q04/src/lib.rs:118) SETTLED and recorded, branch s8 / s8-core (engine D-730..D-740, core C-180..C-182; per-line: checks/stream-s8.md)
- [x] E62b [records] D-274's view lengths are recorded as covered by D-572's graceful degradation (2026-11-16; done: D-274's status line; vyreon-cli/src/views.rs:1601) SETTLED and recorded, branch s8 / s8-core (engine D-730..D-740, core C-180..C-182; per-line: checks/stream-s8.md)
- [x] W5 [records] An RSS watchdog in place of the 2 GiB per-worker address-space cap (D-007): settled by the coordinator and recorded, then built in S1 if adopted (2026-11-21; done: the decision with its status; h3-asset/src/runtime_resources.rs:287,439) SETTLED and recorded, branch s8 / s8-core (engine D-730..D-740, core C-180..C-182; per-line: checks/stream-s8.md)
- [x] W6 [records] D-404's consecutive-gap limit (WMO uses 5 days), never ruled: settled by the lens and the standard, and recorded (2026-11-20; done: the decision) SETTLED and recorded, branch s8 / s8-core (engine D-730..D-740, core C-180..C-182; per-line: checks/stream-s8.md)
- [x] W7 [records] An absent dividend currency on a US listing: today the amount is withheld as Missing (events.rs:143-160); reading it as USD would be a substitution. Settled by the lens and recorded (2026-11-16; done: the decision) SETTLED and recorded, branch s8 / s8-core (engine D-730..D-740, core C-180..C-182; per-line: checks/stream-s8.md)
- [x] W8 [records] Optimizations that change an integrity rule or a diagnostic (Q01 source identity in history endpoints, the fill's A/B diagnostic, the prefetch nice switch): each settled and recorded, or built (2026-11-21; done: each decided) SETTLED and recorded, branch s8 / s8-core (engine D-730..D-740, core C-180..C-182; per-line: checks/stream-s8.md)
- [x] W14 [records] "The 7 forward offsets inside the parity band: verify before rule (1)": find its origin, then strike it as superseded (D-576/D-585) or settle it, and remove the MILESTONES line (2026-11-26; done: the line gone, with its reason) SETTLED and recorded, branch s8 / s8-core (engine D-730..D-740, core C-180..C-182; per-line: checks/stream-s8.md)
- [x] X5 [records] SENSORS.md:1182 says core decides FND01's annual-only pieces by FILING_REGIMES; it does not (NOT_APPLICABLE_FACTS covers CDD-FND01 sensor-wide). Corrected (found by S5, 2026-12-01) SETTLED and recorded, branch s8 / s8-core (engine D-730..D-740, core C-180..C-182; per-line: checks/stream-s8.md)
- [x] X13 [records] Settle by the lens and record: UNKNOWN_CLOCK in CDD-FND01 (fnd.rs:2200, 2282, 2696); the 2026-11-04 amendment's fill of day totals from the file's end to 20:00 ET (never built); a second reader for SURFACE_STRADDLE_NOT_PRICED, INSUFFICIENT_SURFACE_QUOTES and PROVIDER_VOLUME_INCOMPLETE (D-586 reads a null volume as zero: a substitution unless grounded) and for D-682's no-break argument; a settlement that changes code goes to its stream (found by S6, 2026-12-01) SETTLED and recorded, branch s8 / s8-core (engine D-730..D-740, core C-180..C-182; per-line: checks/stream-s8.md)
- [x] X7 [defect] The droplet's own continuity capture has failed 2026-11-30's daily bars since 2026-12-01 12:00 UTC (`daily transport:Capacity`, /mnt/vyreon_engine_v1/logs/capture); investigate read-only and fix or retire with the droplet (found by the coordinator, 2026-12-01; not caused by the disk event) SETTLED C-182 (cause PROVEN: the transport keeps a fifth of the disk free; the droplet root filled at 01:12 UTC 2026-12-02 from stream builds); its fix is X54
- [x] X20 [records] Settle by the coverage definition (owner, 2026-11-28: a reading is complete when nothing in it is withheld) and record: whether M0 vector cells count per cell (as FIELD's) or per reading; whether OUTSIDE_SOLVER_DOMAIN and NUMERICAL_NONCONVERGENCE are UNDEFINED ON THE DAY or engine faults (found by S5b, 2026-12-01) SETTLED and recorded, branch s8 / s8-core (engine D-730..D-740, core C-180..C-182; per-line: checks/stream-s8.md)
- [x] X28 [records] Settle: does M0-GAMMA-CHANGE have VS-O03's basis question when T is the ex-date (D-586 noted, not checked) (found by S1, 2026-12-01) SETTLED and recorded, branch s8 / s8-core (engine D-730..D-740, core C-180..C-182; per-line: checks/stream-s8.md)
- [x] X49 [records] Record as untested now that their constructed tests are deleted (D-648): D-404 part 2 and D-413 (evidence_floor), D-273's method-version boundary; DLM-BETA's *_1y reads FIELD-DEP01's 250-session pair, not the 253-session year (settle in FIELD); a day with prints on both CTA and UTP tapes has no real case yet for the reference suite's per-day condition table; check the stored FDRMT01 2025-09-18..10-01 (withheld, no roster) on the current build (hypothesis) (found by S2, S3) SETTLED and recorded, branch s8 / s8-core (engine D-730..D-740, core C-180..C-182; per-line: checks/stream-s8.md)

### S9 Release and handoff (last; the checkstop's conditions, MILESTONES NEXT (2b))
- [ ] R1 [handoff] One release of the fix pass (T10's release half): one engine image and core, through `release.sh` with its new steps (B3, T4a, E56, C5, N5a) (2026-11-24; done: `6.3/passed-<build>.json`, every step passed)
- [ ] R2 [handoff] T8+T7: one audit of that release by Codex and Gemini, engine and core apart, every scope including Gemini's six missed in the 2026-11-30 quota failure (m0, optsensors, daily, company, field, orchestration). It is triaged, and every real finding is fixed or put on this list (2026-11-24; done: the triage file, each real finding with a commit)
- [ ] R3 [handoff] T9: the decided-not-built sweep at that release. Its list is empty or on this list (2026-11-27; done: the sweep file)
- [ ] H1 [handoff] Each repository is one line, `main`. The engine's `main` is fast-forwarded to the final release line, and `worker`, `eng-rel*`, `eng-s*`, `eng-r*`, `eng-int*` and `eng-prune` are merged or retired after a 0-unmerged check. Core's `core-s19`, `core-s20` and `worktree-agent-*` likewise (2026-12-01; done: `git branch` shows only main)
- [ ] H2 [handoff] Remove the worktrees (core: ~/wt/core-audit, core-s1, core-s20, `.claude/worktrees/agent-ac42…`; engine: ~/vyreon-engine-worker, ~/wt/eng-audit, eng-r1, eng-s1, eng-s1b, eng-s23) and ~/wt/target-*. ~/vyreon-engine becomes engine main; ~/wt/reporter-d397 (reporter repo) is raised at the checkstop (2026-12-01; done: `git worktree list` shows one entry per repository)
- [ ] H3 [handoff] The droplet's `/root/build/<name>` folders of removed worktrees are cleaned (preview, then delete) (2026-12-01; done: the listing before and after)
- [ ] H4 [handoff] Core AGENTS.md "Authority" still names the worker branch at ~/vyreon-engine-worker as the current line and says not to read rules from ~/vyreon-engine. Both are corrected to engine `main` at ~/vyreon-engine (2026-12-01; done: AGENTS.md matches `git worktree list`)
- [x] H5 [handoff] C13: `docs/SENSORS.md` describes eng-rel2 (D-586 in part; D-588..D-591 absent). It is brought to the final release, including every fix-pass decision (2026-11-30; done: the header names the release head; each D-number present) BUILT branch h5-sensors, merged core 268fa7b (header eng-rel4 50584094; 108 entries from code; 381 full-path citations checked; section 7 = 28 live points; checks/stream-h5.md). Labels S16/S17 move are synced at H5b
- [ ] H6 [handoff] MILESTONES is enough for a fresh session alone: "Resume here" and NEXT current, every line here closed with its commit and test, and the removed table kept (2026-12-01; done: a fresh session resumes from it without a summary)

After the list (not lines): the checkstop discussion with the owner. Then the second canary: one day on one node, with one tape verify job under a low replay-file cap (shows B1). Then the census on full-input days: 14 gate days in 2026-10-23..11-20, plus 6 era days reported apart. Then section 7, then the build.
- [ ] X6 [handoff] Reclaim the laptop's freed disk on D:\ (owner, 2026-12-01: "D:\ was gettin a bit tight"; ~350 GB of build caches deleted inside WSL; the VHDX does not shrink by itself). Compaction only, at the handoff, only after the outstanding machinery lines are done (owner: "sparse causes data corruption so not an option"); the owner runs it with nothing running; done: D:\ free space up
- [ ] X14 [handoff] The engine's `qualification/`, `final-results/` and `docs/h1-evidence/` hold data files that are not fixtures: checked for provider data, which leaves git by the same manifests (found by S6, 2026-12-01)
- [ ] X51 [handoff] Release order and the build's provider inputs (CORRECTED 2026-12-02 by the build-acceleration study, `~/claude-artifacts/checks/build-acceleration.md`; the earlier text here was wrong): eng-rel4 serves the stored @14 tape caches as they are (SERVED_EARLIER, D-574 D3; the canary and the 11-30 nightly published with no tape re-capture), so the nightly needs no re-capture after the release. What the build re-captures: the sessions whose quote book D-574 4.2.8 reads differently, 2025-08-27 and 2025-09-04..2026-11-20 (308 sessions, 924 replay files; 312/936 to 11-27); before that @14 caches hold no two-sided book and nothing changes. The census's 14 gate days and its era days inside that span (~48 files, ~4 h at 12/h) are re-captured BEFORE the census, so it measures what the build produces. One session before 2025-09-04 rides the canary's verify job, to prove the new reader builds no book there (if it does, the re-capture grows). Option EOD history before 2025-01-22 (358 sessions, ~22,600 asset-sessions) comes through the request-budget API (`VYREON_OPTION_EOD_SOURCE=api` on the build's day blocks; 1 request an asset-session measured, ~15-20 min of budget, 0 bulk files); 2025-01-22..2026-11-30 is seeded from the droplet (X29); the 358 closing snapshots (bulk only) download under the grant, oldest window first. Total ~1,282 bulk files, ~107 h at 12/h, overlapping ~115 h of compute (estimates). Core's C-193 (migration 0097) ships in the same release as the engine's D-670, never before it X113 (D-860): ETHA 2025-09-23, IBIT/XBI 2025-10-29, PLTR/QQQ/XBI 2025-11-05, DIA/SLV/SPY/XLK 2025-11-10 hold MULTI_TAPE @14 caches that are now refused; the book-era re-capture must run before the day blocks, or each block re-downloads those sessions' replay files itself.
- [ ] X72 [handoff] Before the canary, the new macro capture path (D-660..) runs once against the live provider (found by S4)
- [ ] X85 [handoff] At the prune: 4.12.6/prune/skip-unresolved.tsv annotated as resolved by T3-S7's deletions
- [ ] X96 [handoff] Before the build: run the discovery pass (`vyreon-inputs discover`, C-210) over 2022-05-27..today under a seeding lease; sessions before 2025-01-22 (BABA1 2024-06-13, UNG1 2024-01-24) need their option chains first, through the API path (no bulk). Until it runs, BABA's surface specials are absent (PROVIDER_INPUT_MISSING on the summed delivery)
- [ ] X97 [handoff] For the owner at the release: C-215 mounts the workers' existing Intrinio key into core's pod (no new key; an access change). Migrations 0098 and 0099 ship together

### S15 (the last engine and core lines: S7b's findings and the guard census)
- [x] X98 [guard] The release's guard sweep refuses 16 rows of checks/guard-census.tsv (a reason with no ground): each row is re-judged against eng-rel4 as built (most name fixes since merged: E13, E14, E15, E43, E45/E46, E58a, D-730, D-821) and either gets its ground (with the decision) or its code is fixed; release.sh's sweep passes BUILT branch s15, merged eng-rel4 50584094 / core 0e36c92 (D-840..D-858, C-230; engine 543, suite 173, core 94; guard sweep 0 refused; checks/stream-s15.md)
- [x] X99 [guard] vyreon-api's cross-section ranking marks a DLM-PCR-VOLUME split on under 100 contracts WITHHELD (D-073/D-077 fixed threshold): the split publishes as measured, its count beside it BUILT, untested until a real day branch s15, merged eng-rel4 50584094 / core 0e36c92 (D-840..D-858, C-230; engine 543, suite 173, core 94; guard sweep 0 refused; checks/stream-s15.md)
- [x] X100 [guard] (S7b P1) No base owner marks BREAK_IN_SERIES where its history restarts BUILT, untested until a real day branch s15, merged eng-rel4 50584094 / core 0e36c92 (D-840..D-858, C-230; engine 543, suite 173, core 94; guard sweep 0 refused; checks/stream-s15.md)
- [x] X101 [defect] (S7b P2) VS-O03's `spot_log_moneyness` PERSIST prefix names no role; `OverlayStats::adjusted_merged` never set BUILT branch s15, merged eng-rel4 50584094 / core 0e36c92 (D-840..D-858, C-230; engine 543, suite 173, core 94; guard sweep 0 refused; checks/stream-s15.md)
- [x] X102 [guard] (S7b P3) D-023's solver bounds reclassify a delivered provider IV. DECIDED by the coordinator 2026-12-02 by the lens: a delivered provider value is published as delivered; a value outside the solver's bounds is recorded beside it as an observation, unless D-023's own record grounds it as arithmetically undefined (read D-023 first and state which) BUILT branch s15, merged eng-rel4 50584094 / core 0e36c92 (D-840..D-858, C-230; engine 543, suite 173, core 94; guard sweep 0 refused; checks/stream-s15.md)
- [x] X103 [defect] (S7b P4) M0-IV-CHANGE states PROVIDER_ANALYTIC_UNRESOLVED for a method or unit change: that is a break in the series (BREAK_IN_SERIES), not a provider fault BUILT, untested until a real day branch s15, merged eng-rel4 50584094 / core 0e36c92 (D-840..D-858, C-230; engine 543, suite 173, core 94; guard sweep 0 refused; checks/stream-s15.md)
- [x] X104 [dead code] (S7b P5) IP01's attested successor rows describe the outage mask D-635 deleted BUILT branch s15, merged eng-rel4 50584094 / core 0e36c92 (D-840..D-858, C-230; engine 543, suite 173, core 94; guard sweep 0 refused; checks/stream-s15.md)
- [x] X105 [guard] (S7b P6) Company numbers bypass D-580's gate (FND01 history cells, CAPVAL01 observations): one path for all BUILT, untested until a real day branch s15, merged eng-rel4 50584094 / core 0e36c92 (D-840..D-858, C-230; engine 543, suite 173, core 94; guard sweep 0 refused; checks/stream-s15.md)
- [x] X106 [defect] (S7b P7-P10, P15) Mislabelled reasons: FIELD-RMT01's zero row scale states ENGINE_FAULT (it is undefined); technical.rs `n` hides NUMERICAL_DOMAIN; DLM-VWAP venue share over 0 states INSUFFICIENT_PRICE_HISTORY (it is ZERO_DENOMINATOR); DLM-RELATIVE-PERFORMANCE states a missing SPY as INSUFFICIENT_PRICE_HISTORY (BENCHMARK_UNAVAILABLE, as DLM-BETA); DLM-IV-CRUSH's relative change over IV30 <= 0 states no undefined reason BUILT, untested until a real day branch s15, merged eng-rel4 50584094 / core 0e36c92 (D-840..D-858, C-230; engine 543, suite 173, core 94; guard sweep 0 refused; checks/stream-s15.md)
- [x] X107 [defect] (S7b P11) DLM-UNUSUALNESS's flagged/calibrated counts and the API's review differ on THIN_INPUT BUILT, untested until a real day branch s15, merged eng-rel4 50584094 / core 0e36c92 (D-840..D-858, C-230; engine 543, suite 173, core 94; guard sweep 0 refused; checks/stream-s15.md)
- [x] X108 [defect] (S7b P12, P13) Computed readings drop their operand's qualifiers (IV-RV spread/ratio, IV-TERM change_5, OPTIONS-VOLUME turnover); `series_members` ignores contract-basis restarts BUILT, untested until a real day branch s15, merged eng-rel4 50584094 / core 0e36c92 (D-840..D-858, C-230; engine 543, suite 173, core 94; guard sweep 0 refused; checks/stream-s15.md)
- [x] X109 [dead code] (S7b P14, 7, 8) `TODAY_WITHHELD` unreachable (h5-derived unusual.rs:415); h3-v03 `Minimum` has one variant (pins move); M0NumericTrace's four always-empty forward fields (a stored-format change, before the build); h3-q02/h3-q04 `candidate_run`'s `read_unpublished_unit` branch (HYPOTHESIS: unreachable, prove it) BUILT branch s15, merged eng-rel4 50584094 / core 0e36c92 (D-840..D-858, C-230; engine 543, suite 173, core 94; guard sweep 0 refused; checks/stream-s15.md)
- [x] X110 [guard] (S7b 1, 2) D-820's remainder: a DLM reading on a later session whose window still holds the unordered bar carries AS_CAPTURED; D-821's remainder: a root change plus a split in one ACT01 cohort window is per contract, not a whole-cohort refusal BUILT, untested until a real day branch s15, merged eng-rel4 50584094 / core 0e36c92 (D-840..D-858, C-230; engine 543, suite 173, core 94; guard sweep 0 refused; checks/stream-s15.md)
- [x] X111 [tests] (S7b 5, 9) D-356's real page (AAPL 2022-06-13 request 8, in core.input_capture) frozen and tested on the production profile; the suite's ACT01 mirror renames a cohort across a root change without a split (HYPOTHESIS, check against D-167); RELEASED and DLM-IV-CRUSH in the suite read earlier days' releases as the engine's ledger does; chain.py's unread locals BUILT branch s15, merged eng-rel4 50584094 / core 0e36c92 (D-840..D-858, C-230; engine 543, suite 173, core 94; guard sweep 0 refused; checks/stream-s15.md)
- [x] X112 [records] (S7b 6) REF01's `private_evidence.spec_prospective_effective_from`, the last trace of the deleted prospective registry, is dropped (own decision) BUILT branch s15, merged eng-rel4 50584094 / core 0e36c92 (D-840..D-858, C-230; engine 543, suite 173, core 94; guard sweep 0 refused; checks/stream-s15.md)

### S16 (S15's findings)
- [x] X113 [defect] (S15) ETHA 2025-09-23 is production's only MULTI_TAPE (revisions 347, 348): trace whether the build re-captures it (D-625) or serves the @14 cache withheld; fix if withheld BUILT (D-860: `unpack` refuses a cache withheld MULTI_TAPE, so the fill captures the session again; real test on ETHA 2025-09-23's @14 cache; 10 such caches in core; depends on X51's re-capture running first); branch s16, merged eng-rel4 46cc6af0 / core main (engine 544, suite 174, sweep 0 refused; checks/stream-s16.md)
- [x] X114 [records] (S15) Changes that moved a published output under an unchanged label (S7b's D-820 on DLM-DRAWDOWN, covered by 2.3.0; others from S7b or S11 possible): find each by image-diff against eng-rel3's labels and bump or explain in docs/image-diff-explanations.json RECORDED (D-864, C-231: 72 of 94 labels moved, 22 unchanged; 29 entries in docs/image-diff-explanations.json; the census image-diff is the real check); branch s16, merged eng-rel4 46cc6af0 / core main (engine 544, suite 174, sweep 0 refused; checks/stream-s16.md)
- [x] X115 [defect] (S15) IV-TERM `change_5.*` cannot carry the prior session's qualifiers (the stored history keeps values only): the change carries both sessions' qualifiers (D-853's rule) BUILT, untested until a real day (D-861; first case DBA 2026-11-30's THIN_INPUT tenors); branch s16, merged eng-rel4 46cc6af0 / core main (engine 544, suite 174, sweep 0 refused; checks/stream-s16.md)
- [x] X116 [tests] (S15) The reference suite mirrors D-070's flag rule for `flagged_count` BUILT (D-862; suite test on production EWZ 2026-11-27 revision 465); branch s16, merged eng-rel4 46cc6af0 / core main (engine 544, suite 174, sweep 0 refused; checks/stream-s16.md)
- [x] X117 [defect] (S15, HYPOTHESIS) The ex-date cohort refusals (AVGO 2024-07-15, XLE 2025-12-05) read T's EOD chain, which lists none of the new codes; the interval capture may hold them: verify, and if so the cohort reads the codes from the capture that has them VERIFIED-NOT-A-DEFECT (D-863: the provider's interval API keys the new contracts under the same wrong labels as EOD; AVGO 2024-07-15, XLE 2025-12-05; the refusal stands; evidence in P-11); branch s16, merged eng-rel4 46cc6af0 / core main (engine 544, suite 174, sweep 0 refused; checks/stream-s16.md)

### S17 (H5's findings: code against decisions; each verified in the code before it is built)
- [x] X118 [defect] (H5 1) D-707 (a failed computation withholds only its own record) is built in `derive_day` only; the worker's day-local path (vyreon-cli/src/derive/local.rs:570-578) withholds every record of the object as ENGINE_FAULT on any error BUILT, untested until a real day (D-875); branch s17, merged eng-rel4 5c11eaef / core e08952a (engine 547, core 94, suite 174, sweep 0 refused; checks/stream-s17.md)
- [x] X119 [guard] (H5 2) M0-GAMMA-CHANGE floors its residual at 0 (h3-m0-gamma/src/change.rs:139); D-692 retired the same floor in VS-OIJ01 BUILT, untested until a real day (D-870: residual within resolution publishes); branch s17, merged eng-rel4 5c11eaef / core e08952a (engine 547, core 94, suite 174, sweep 0 refused; checks/stream-s17.md)
- [x] X120 [records] (H5 3-5) Core's census and reason classes against the code: LOW_VEGA (D-606, h3-m0-analytics trace.rs:112) is a withheld reason classed NOT-A-REASON and absent from UNDEFINED_ON_THE_DAY_REASONS; SMILE_SLOPE_NOT_A_PROBABILITY counted undefined though D-739 says engine-limited; CHARM_NOT_RESOLVED reads FIX though nothing emits it since D-651 (RETIRED) BUILT (C-236); branch s17, merged eng-rel4 5c11eaef / core e08952a (engine 547, core 94, suite 174, sweep 0 refused; checks/stream-s17.md)
- [x] X121 [defect] (H5 6, 9) DLM-BETA's published definition text (technical.rs:1124) gives the formula from before D-791; D-796's text says DLM-IMPLIED-PROBABILITY moves on ex-dates though its record reads no positions (fix the decision text) BUILT (D-880, text); branch s17, merged eng-rel4 5c11eaef / core e08952a (engine 547, core 94, suite 174, sweep 0 refused; checks/stream-s17.md)
- [x] X122 [defect] (H5 7) PATH-L03-L07 and SAI-PD01 carry no AS_CAPTURED over an out-of-order bar, unlike the other daily bar readers (D-641, D-854) BUILT, untested until a real day (D-876); branch s17, merged eng-rel4 5c11eaef / core e08952a (engine 547, core 94, suite 174, sweep 0 refused; checks/stream-s17.md)
- [x] X123 [defect] (H5 8, 10) D-619's `adjusted_root_rows` OBSERVATION role is marked on SAI-G01's body only (five sensors decided); VS-O02's shares over a lower-bound total carry no qualifier (D-575, decided not built) BUILT, untested until a real day (D-873); branch s17, merged eng-rel4 5c11eaef / core e08952a (engine 547, core 94, suite 174, sweep 0 refused; checks/stream-s17.md)
- [x] X124 [defect] (H5 11, HYPOTHESIS on scope) The five-session changes of VS-O02, O04, OIJ01 and L01 across a split carry no ADJUSTMENT_IN_WINDOW (E31a's rule) BUILT, untested until a real day (D-877; L01 part verified not a defect: L01 restarts at every OCC adjustment); branch s17, merged eng-rel4 5c11eaef / core e08952a (engine 547, core 94, suite 174, sweep 0 refused; checks/stream-s17.md)
- [x] X125 [guard] (H5 12) On a day a file carries another instrument's labels (P-11), VS-O01 withholds its strike roles for every expiry: withhold only the rows stamped for the other instrument BUILT (D-878; test avgo_lattice on real AVGO 2024-07-15); branch s17, merged eng-rel4 5c11eaef / core e08952a (engine 547, core 94, suite 174, sweep 0 refused; checks/stream-s17.md)
- [x] X126 [defect] (H5 13, HYPOTHESIS) DLM-EVENT-WINDOW's release ledger may differ between the worker path and the database path (D-852): verify, and make them one BUILT, untested until a real day (D-879: both paths read T's own CDD-EVENTS01); branch s17, merged eng-rel4 5c11eaef / core e08952a (engine 547, core 94, suite 174, sweep 0 refused; checks/stream-s17.md)
- [x] X127 [guard] (H5 lens) DECIDED by the coordinator 2026-12-02 by D-584, D-608 and plan 4.2.8 (crossed and locked quotes are measured): VS-L01 stops counting a crossed quote invalid; SAI-EXQ01 includes crossed and locked quotes in its sample, counted beside it BUILT (D-874, D-881; SAI-EXQ01-CROSS-SECTIONAL-ARITHMETIC@6); branch s17, merged eng-rel4 5c11eaef / core e08952a (engine 547, core 94, suite 174, sweep 0 refused; checks/stream-s17.md)
- [x] X128 [defect] (H5 lens) DECIDED by the coordinator 2026-12-02: M0-GAMMA-CHANGE names a change of method between its endpoints as D-842 does for M0-IV-CHANGE (HISTORY_OF_ANOTHER_METHOD_VERSION / REPRESENTATION_INCOMPATIBLE); VS-IVS01's "no fit identifies the financing spread" is not ENGINE_FAULT: it states the undefined or absent case it is (census terms) BUILT, untested until a real day (D-871, D-872); branch s17, merged eng-rel4 5c11eaef / core e08952a (engine 547, core 94, suite 174, sweep 0 refused; checks/stream-s17.md)
- [x] X129 [guard] (H5 lens) CDD-EVENTS01's withholdings under D-288, D-302, D-382, CDD-FND01's fixed constants (the 350-380-day span, D-361's derived quarter, the 0.5% currency binding) and "a company record with no template is CONTROL_FAILED": each judged by the lens; a constant stays only where a cited standard defines it (e.g. a 52-53-week fiscal year), else the value publishes with the observation beside it; a missing template is the provider's input absent, not an engine fault BUILT (D-885..D-889: FY = twelve months (17 CFR 240.12b-2) or 52-53 weeks (26 U.S.C. 441(f)); identical-figure currency binding; a missing template is MISSING_REQUIRED_INPUT); branch s17, merged eng-rel4 5c11eaef / core e08952a (engine 547, core 94, suite 174, sweep 0 refused; checks/stream-s17.md)
- [ ] H5b [handoff] SENSORS.md's labels synced to the final engine tip after S16 and S17 (H5's list in checks/stream-h5.md)

### Removed from the list (every original id and group member not above)

| id | why |
|---|---|
| E16 (non-convergence half) | DONE: already named (h3-m0-analytics/src/american.rs:236-238, trace.rs:107) |
| E19 | MOOT: fired once on stateful archives (leases 22/24/25, 2026-11-16), 0 of 3,155 since; a retry rebuilds |
| E22, E23 | MOOT: no bar gap reaches any built date (withheld_tally); untested until a real gap |
| E33 | owner's call 18:40 ("rest recommendations make sense"): struck, speed only |
| E34 | owner's call 18:40: struck as unsafe (D-583: a missed dirty entry leaves a stale marker) |
| E35 remainder | owner's call 18:40 (audit: narrow it): the grep proof and the sites that withhold nothing (MHDEP01 sums, continuation tests) are hygiene |
| E48b (D-155), E48c (D-119) | owner's call 3: family review after phase 1 (W16) |
| E53c | MOOT: EMB 2024-12-30's zero OI is D-255's PROVIDER_OI_INCOMPLETE, the absent input |
| E54.8 | MOOT: the provider's sentinel means undefined |
| E54.10 | MOOT: the identification minimum (the row's "3 per side" was wrong) |
| E54.11 | MOOT: the day-wide basis is absent; its scope is E20 |
| E54.14 | MOOT: another method is another instrument |
| E54.15b | MOOT: identity grounded; its OI-mask part is (b) above |
| E54.16 | MOOT: standard practice, counted |
| E54.18 | MOOT: no tape ends in (close, close+30] (880 sessions) |
| E54.20 | owner's call 6: point-in-time kept as is (W2) |
| E54.21, E54.22, E54.23, E54.24 | MOOT: 52/53-week ground; another representation; recorded beside; reporting resolution |
| E54.25 | MOOT: BABA/TSM bind with 0 contradictions; labels a unit, withholds nothing |
| E54.28 | MOOT: iv30 absent means no 30-day bracket; no extra withholding |
| E55.2, E55.3 | MOOT, untested: META's id change lies outside built windows; an adjusted-only delivery is a true absence |
| E55.4 | DONE: D-575 (h3-o04/src/history_production.rs:475) |
| E55.6, E55.9, E55.10 | MOOT: never reaches the census; same condition; typed instants |
| E55.11 | DONE: vyreon-api/src/main.rs:751-753 |
| E59b | owner's call 8: struck; daily bars stay on the API |
| E60b2 (D-461 item 9) | MOOT: one capture per pod |
| E61 | MOOT: the canary serves its purpose |
| E63b, E63c | MOOT: 0 of 3,163 leases logged a rebind refusal; no real T-5 collision (untested) |
| E64a, E64b, E64c-S2, E64c-S3 | MOOT: input absent; never occurs; cannot be built; before the range |
| E64c-S1 | DONE, verified: ARKK BZX `9` on 303 of 419 caches |
| E64d (c) | MOOT: the ETP fallback is the standard's last tier (NYSE 1.1(u)(1)(C)), labelled, nothing substituted |
| E64e | DONE: D-472 (179 ARKK sessions read Arca's `9`) |
| E68 | MOOT: both 20-F filers bind with 0 contradictions |
| E69a, E69c | MOOT: the 2 real reductions are detected (untested residual shapes); the bulk fallback is by design |
| E70 style 3, 6, 7 | MOOT: European only (3, 6); test populations (7) |
| E70 style 4, 5 | DONE: D-496 (american_day.rs:699-705); american.rs:230 |
| E70 round e adjusted, capval, fill.rs, checkers | MOOT: D-581 removed the fault; no fallback seen; path gone; outside range |
| E70 overlay 5 | DONE: occ.rs:252-289 |
| E70 overlay 7, corrected volume, r2 vs p1 | MOOT: real expiry; the 2% check withholds nothing on read; builds superseded |
| C6 | owner's word (AGENTS.md 9eee48b): core does not track decided-not-built work |
| C8 ("a new entry needs a new image") | MOOT: C-055's design |
| C9 | MOOT: no OBSERVATION sits in a FIELD group or company array (code read; a real body would prove it) |
| C10 (tape supersede) | owner: replacing a tape means deleting rows (W13) |
| C13 | moved to S9 as H5 |
| C15 | MOOT, out of scope: the Reporter read side (C-009, C-018, C-026, Parquet); C-018's accept-and-switch is core's before any reader exists |
| B4 (core half) | DONE by design: core stores the body and serves it (`detail=full`) |
| T2 (3 of 16, plus 3 notes) | DONE: h1-numerics NaN line 2fbb39cb, p01 2/126 copy, field_qualifiers.rs (D-588); d114, daily_range, day_memory need no action |
| T6 | MOOT: superseded by 4.12.6 and the test rule (no coverage tests) |
| T10 (canary half) | after the checkstop (owner 2026-12-01) |
| W1 | became E39 (owner's call 1) |
| W2 | owner's call 6: kept |
| W4 | provider: Intrinio's answer sets B1's numbers (12/h until then); provider report, order form and questions are the owner's to send |
| W9, W10, W13 | owner: rebind/republish of the droplet store and its retirement; deleting old builds; a tape DIFFER's replace (all deletion) |
| W11 | owner: money (the build's ceiling) |
| W12, D-495 | after phase 1: outside 2024-07-09..2026-11-20 |
| W15 | answered by the owner's scope 2026-12-01 (engine and core; Reporter and web out) |
| W16 | after phase 1: family review (owner's call 3) |
| 5b go-live items | deferred by record to go-live (scans, DO token, read routes, API end-to-end); not "prepared for phase 1" |
| 5b EARLY_CLOSES | DONE: derived from XNYS (refcheck/company_inputs.py:37-44) |
| 5b after phase 1 and dated | after phase 1 by record (9.1, 9.1b, 9.1c, FIELD campaign, deeper history); CPI/INDPRO table ends Nov 2027 |
| E62a, E62c | reader-facing vyreon-api (not deployed): with Reporter, outside "engine and core done" (owner, 2026-12-01; coordinator) |

### Counts
Open lines by stream: S1 39, S2 14, S3 35, S4 14, S5 11, S6 9, S7 10, S8 20, S9 9 = **161 open**.
Open by kind: machinery 23, guard 34, defect 42, tests 17, dead code 10, records 26, handoff 9 (161).
Built: **1** (C3, C-125, not verified). Removed: **60 table rows** (E62a/E62c added by the coordinator): 61 whole original ids or group members (MOOT 47, DONE 7, owner's call 6, C6 by the owner's word), 7 partial rows (their open halves are above), C13 moved to H5, and 16 section-4/5b items.

## Decisions waiting on the owner
- (Waiting on Intrinio, not the owner) their answer to the owner's 2026-12-01 reply on replay limits (budget and window,
  concurrency, transfer, link expiry, API-limit counting): sets the replay-file budget's numbers (12/h until then).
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
- D-495: surfaces before 2023-01-03 withheld until the calendar holds 2019 (outside phase 1).
- Finer D-192 tenor containment (keep a one-year surface without its long expiries): an option, not done.
- The production droplet's 2025-12-10 store (177 withheld activity slots): rebind and republish on the owner's word;
  the droplet's retirement once the cluster's daily runs keep the perishable prints and its database is carried in.
- Deeper history: the 2023-01-18..03-07 snapshot gap. EEM 2023-12-20 (P-22): accepted and stated; the
  coverage-start rule (total-return windows before an asset's dividend coverage start are unknown basis) goes to the
  census.
- The day hold (10% of slots lacking a provider input): ANSWERED (retired by D-577, 4.0.1: no day is held; core alerts
  and retries a departing share, C-115).
- A tape-verify DIFFER (C-059), if one appears: recheck vs replace.
- After phase 1: every superseded old-build revision deleted in one cleanup (owner, 2026-11-22: "i would literally
  overwrite them or delete them"; preview first).

## Standing owner rulings that still govern the work
- **Nothing is validated with work outstanding (owner, 2026-12-01: "I do mean literally all. Stuff is getting left behind
  and then we are doing huge validation passes without finishing. that needs to stop"; "for now the priority is getting
  all this technical baggage we are carrying around dealt with").** One fix list (section "Fix list"). No census,
  comparison or build starts while a line on it is open; a line leaves only built (commit and test) or by the owner's
  explicit word; what a pass finds goes on the list, and the next pass waits for it to be empty. Phase 1 ruling
  (AGENTS.md not changed). No owner sign-off of the list (owner, 2026-12-01: "a lot of this is stuff i barely remember at
  this point. having me sign off on it is meaningless. This is why we should not have decided to do things then just
  never did them"): the coordinator settles each line by the lens and the standards and reports at the checkstop; only
  money, deleting data and the never-without-the-owner items go to the owner. A decision is built when it is made, or
  goes onto the fix list at once and is closed before the next validation; no decided-and-waiting state.
  Priority (owner, 2026-12-01: "the priority for now is just get the outstanding bits of machinery built. If something
  introduces a random guard rail back, remove it instead"): the unbuilt machinery first; a withholding without a ground
  (absent input, another day or instrument, arithmetically undefined) is removed wherever it appears, never debated.
- **Spend:** ceiling **$1,000** (owner, 2026-11-28 night, line 2.10; was $500 on 2026-11-21, $750 on 2026-11-26), live in
  core (`VYREON_CORE_SPEND_CEILING_USD` 1000, applied by kubectl and on main's manifest); the owner is warned before a step
  passes it; raised in steps, never unbounded. Worker slots scale only through core (AGENTS "Running the build").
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
  only where published values change. A day whose values do not change keeps its older method label (truthful). (Census #58's
  'applied' was docs only: core's recompute rule is unchanged in code; VYREON_CORE_RECOMPUTE stays off.)
  When it cannot be told whether values change, recompute. After phase 1: scoped recompute (D-104/D-462).
- **Reference checks:** SUPERSEDED for the full build by C-119 (2026-11-30, plan 5.4: a sample of about 100 days plus every
  nightly and canary day; the in-block check off on main's manifest, not deployed); the canary keeps the in-block check
  ON (6.1 draft). Was: on every computed day in the worker before raws are deleted (2026-11-18);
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
  2026-11-21 06:09 UTC, before phase 1. Ceiling **$1,000** (owner, 2026-11-28; live in core).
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
