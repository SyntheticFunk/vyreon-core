# The first build and the decisions of 2026-11-26 to 11-28 (moved from docs/MILESTONES.md on 2026-11-30, line 5.14)

History: the record the plan of record rests on. Where it and the plan differ, the plan governs. Before the move: tag
`milestones-2026-11-30`.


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
