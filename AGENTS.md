# Vyreon Core

The data platform around the Vyreon engine: the PostgreSQL database of sensor measurements, the API
that Reporter and plain Python read, the job queue that hands date blocks to engine workers, the
Intrinio request budget, the point-in-time security universe, and the cluster that runs the workers.
The engine computes; core schedules, stores and serves. The measurements are the product.

## The lens: an instrument engineer's, not an accountant's (owner, 2026-11-28)
Read everything here through this lens first. Market data is the output of a physical sensor: a continuous
stream, imperfectly captured, whose mean and variance keep moving. The engine is the instrument, and core is
its recorder. An instrument captures what it can, states what it knows about the quality of each sample, and
never invents one. A missing sample is a gap in a continuous series, not a zero and not a carried value. A
reading that looks wrong is published and flagged with what was observed; no fixed threshold decides what is
published, because a number fitted on some dates assumes a distribution that will not stay put. A robust sensor
degrades gracefully as its input thins. A change of instrument or unit is a break in the record; the market
changing is not. Published to the database is not published to readers. The opposite lens (if in doubt, leave it
out) is what filled the engine with guards between September and November 2026: when an agent, an audit or a
fix proposes to withhold, clear, discard or substitute a value, ask "wrong against what?" before anything else.
The same paragraph, at length, opens the engine's `AGENTS.md`; the authority is `docs/PRODUCT_INTENT.md`.

## Priorities (owner, 2026-11-22; full authority: docs/PRODUCT_INTENT.md)
1. **The engine does not judge the market (owner, 2026-11-28; replaces "No wrong numbers", which had grown into
   arbitrary guards against a "wrong" the engine could not itself identify).** It never fills, defaults, smooths
   or guesses, and it withholds only what it can show is not the day's data: absent, stamped for another day or
   instrument, or arithmetically undefined. A value that is merely unexpected is published as measured. Checks
   that compare, count or reconcile record what they observed and never withhold. Verification against
   independent references happens beside the product and is reported. A change in a source's own definition (a
   rebased index) is a break in the series: the value publishes, the break is marked, the sensor's history
   restarts there. **The definitions must carry this:** each sensor's mathematics is robust by construction (thin
   or sparse inputs, a wider spread or a stressed day give a value with a wider stated uncertainty, not a blank);
   where a definition cannot do that it is reworked, by an established standard where one exists; a guard is not
   added in its place. The test for any withholding: wrong against what?
2. **Decision order: established standards > product intent > the owner's judgement.** Match the
   published standard or market convention and cite it; intent decides what the standards leave open;
   the owner decides the rest, brought with a recommendation and its reason. Market-structure knowledge
   counts as an established standard (owner, 2026-11-28), most of all where literature stands behind it, as
   in `/home/diggz/market-research`: how the consolidated tape, sale conditions, auctions, option adjustments
   and the like actually work. Cite the reference; say when it is from memory and not re-read.
3. **The product:** correct, explained, continuous measurements across the 64 for a weekly Sunday
   report; the paid layer rests on rare, real flags. Measurements, not forecasts.
4. **Generalizable sensors,** not one-off handling; prefer retiring a rule to adding one.
5. **Deterministic software:** no agent in the production path; agents build, audit and diagnose.
6. **The owner is told of every decision made autonomously** (in the next status update: what was
   decided, by which standard or rule, and what it changed).

## Working memory (owner, 2026-11-22)
Context is lost over time; the files are the memory. Sessions run for days on this method:
- **State files are overwritten in place; records are appended (owner, 2026-11-29, plan line 5.14).** A state file
  (`docs/MILESTONES.md`, "Rules in force", status lines, a fault's handling) says only what is true now; git holds its
  history. A record (DECISIONS entries, `docs/plan-amendments.md`, the evidence folders, `docs/history/`) is
  append-only, looked up by id, never read whole at resume. No file is both. A prune commit only moves or deletes
  (tag first); edits go in their own commit.
- **State lives in `docs/MILESTONES.md`**, not in a session's context or a handoff summary: its Terms,
  the step list, "Resume here" and the current section. Record each item there as it lands (with its
  commit), so a summarised session or a new one reads the truth. Trust the files and the code over any
  summary, including your own earlier messages.
- **A `/loop` pointed at MILESTONES and these rules** drives long work; each wake re-reads the files.
  The prompt stays short (`/loop follow docs/MILESTONES.md under the rules in AGENTS.md`): rules belong
  in the files or in code, not in the prompt.
- **A fresh session starts with an alignment discussion** with the owner (play back your understanding,
  propose a numbered plan), before acting. A term the files do not define gets defined there.
- **A step done by hand a second time** is flagged as missing automation, not repeated silently: the
  system must be runnable by the owner from these files, without an agent.

## Authority
- `docs/PRODUCT_INTENT.md` is the ultimate guide (a copy of the engine's; the engine's is canonical).
- Science belongs to the engine. Its current line is the `worker` branch, checked out at
  `/home/diggz/vyreon-engine-worker`: read ITS `docs/PRODUCT_INTENT.md`, `docs/DECISIONS.md` ("Rules in force" at
  the top) and `AGENTS.md`. The older checkout `/home/diggz/vyreon-engine` (branch `engine-v1-remediation`, tag
  `engine-v1`) is the same repository at an earlier state and still carries rules the owner removed on
  2026-11-28; do not read rules from it. Core never computes,
  fills, smooths or alters a measurement; it stores and serves exactly what the engine publishes,
  including every absence with its state and reason.
- Core engineering decisions go in `docs/DECISIONS.md` here (short, dated, with reasons). When
  implementation shows a better way than the plan, record it and proceed; conflicts with product
  intent go to the owner.
- Intent decides what and why; established standards decide how (cite them). Prefer boring, proven
  infrastructure; flag over-building.

## Design (agreed with the owner, 2026-11-08 to 11-10)
- **Workers are stateless engine runs.** Each node takes a block of consecutive dates, downloads from
  Intrinio, computes, publishes to core, deletes its raw data and exits. Consecutive days share
  most of a 132-session quote window, so a block downloads it once; `vyreon-days --fill` already
  computes day T while the next date downloads.
- **Measured per day** (2025-12-10, laptop–droplet parity, 2026-11-09): download ~200 min
  (provider-bound), compute 110–160 min on 8 vCPU, peak disk 44.7 GB, ~39k Intrinio requests.
- **Budget:** workers run on DigitalOcean Kubernetes (KEDA ScaledJobs): the slot caps are the manifest's
  (`deploy/k8s/50-keda.yaml`: day blocks 12, tape 12, republish 4) and the spend ceiling bounds the cost (core's
  spend watch, C-078). The original design of 8 worker droplets is superseded (owner, 2026-11-30: "8 worker nodes was a
  design but i mean its kubernetes now"). Node: 8 vCPU shared, about $0.17/h. Anything that costs money is the
  owner's call.
- **Intrinio rate limit: 2,000 requests a minute, owned by core.** Workers draw from a shared
  budget (with margin) and report what they use; core tracks usage over time.
- **Point-in-time universe, built into the database.** Key securities by a permanent Vyreon asset
  key, never by ticker or by a provider id alone (C-023: an Intrinio security id changes on a rename,
  Meta is two records); provider ids and FIGIs are stored against the key as evidence. Tickers are
  reused (FB is now a ProShares ETF; META was a Roundhill ETF to
  2022-01-28). Store dated ticker spans (`get_security_history_by_ticker`), listing and delisting
  dates, merges, and per-source provider start dates. Option EOD is keyed by the ticker in use on that
  date. Delisted securities keep prices and options history (TWTR, SIVB checked). Provider starts:
  option EOD 2021-09-27, option snapshots 2022-05-27, replay tapes 2023-05-24.
- **Field completeness is discovered by the backfill**, reported per day by the workers, not
  pre-measured.
- **API** (shape agreed; Reporter's exact needs decided later):
  `GET /v1/assets/{symbol}/history?from=A&to=B[&detail=full|coordinates|headline]` and `GET /v1/sessions/{date}`.
  The default today is `detail=full`, the stored bodies (C-030, until Reporter's needs are settled); `coordinates`
  gives every measurement with its coordinates, state, reason, unit and quality; every session is listed,
  NOT_PUBLISHED explicit; `headline` returns the reader scalars. Parquet output: decided, not built.
  The engine's own API contract is `vyreon-engine/docs/API.md` (VYREON-ENGINE-API@1, chatty: one body
  per request); its store schema is `vyreon-engine/db/schema.sql`.
- **Storage:** Intrinio is the default store; keep only perishable inputs (option prints) and outputs.
  Full and per-sensor rebuilds are a recurring workload, not a one-off.
- Orchestration (DigitalOcean Kubernetes + KEDA, or a job table plus scripted droplets) is chosen
  after core exists and with measured numbers.

## Rules
- Real data only (engine D-102): tests and validation use real Intrinio data or frozen slices of it;
  no synthetic data. NO exceptions, including "a real body with one field changed" (owner, 2026-11-29: "please try
  to keep it as 'only real data' because as you have experienced agents will bend at the boundaries and if we let
  it slip over time it will"). Find the real case: in the built database, in frozen slices, or fetched from
  Intrinio (the requests budget is there to be used). A case that never occurs in real data has no fixture: say so,
  and it is proven when a real day produces it. Large outputs (A/B runs, raw downloads) are deleted once the slice
  a test reads is frozen. This holds for the numerics module too (owner, 2026-11-29: "we should use cases such as
  wherever the robust z was 10^13 to test"): each IEEE 754 edge is tested on the real case where it occurred (TIP
  2024-07-11's sub-resolution spread; PATH-L03-L07's zero-over-zero continuation ratios; the engine's recorded real
  -0.0). The ONE boundary, for IEEE 754 conformance only (owner, 2026-11-29: "for ensuring we match iee like we r going
  to have to use fake data for tests that dont show up in real data"): (1) only in `h1-numerics`' own tests; (2) only
  IEEE 754's special values (NaN, +/-infinity, -0, subnormals) and the plain constants needed to produce them (e.g.
  1.0/0.0); (3) only for an edge no real case shows (where one exists, the real case is the test); (4) never as a
  sensor's input, never shaped like market data, never in any other crate or the reference suite.
- **Tests exist for real cases, and only a few (owner, 2026-11-29: "how do we ensure that tests only get written for
  real errors"; "2200 tests is absurd").** Every test states its origin in one line: a real witness (day, asset,
  reading), a real failure (a run, a lease, an audit finding seen on real data), or IEEE 754 conformance in
  `h1-numerics` only. (1) The witness is the test: about one test per real case, checking what is published on that
  day, not one per helper on the way there. (2) No byte pins or digest tests except determinism checks that need
  them; whole-output comparison happens once, at the canary. (3) A test dies with its reason: when its witness,
  failure or decision is superseded, the test is deleted, not adapted to keep passing. A test that cannot be traced
  to a real reason is removed (owner, 2026-11-29: "a test that cannot be traced to a real reason should be
  removed"). A code path real data never exercised has no test and is stated untested. Test counts are a cost,
  never reported as progress.
- Secrets are never printed: the Intrinio key (`api.txt`), `VYREON_API_PG`, the Discord webhook. Read
  them with `$(tr -d '\n' < file)`; keep them out of logs, commits and command lines that echo.
- Preview and ask before deleting anything significant; never edit or replace a script, checkout or
  binary that a running job uses; ask before persistent system changes on the droplet.
- Stopping remote jobs: bracket patterns (`pgrep -f "[v]yreon-day"`), kill whole process trees,
  verify zero survivors before restarting.
- Discord notices go to the channel only, never phone pings.
- **An observability gap becomes a notification** (owner, 2026-11-23): whenever something went wrong or stalled and only an
  agent looking noticed it, add a core watch check that posts it to the relevant Discord channel (problems to the alert
  channel, progress to the progress channel), so the next occurrence reaches the owner without anyone looking.
- Production code hard-codes no machine paths.
- Audits run without being asked: when a step or a merged batch lands (engine or core), start a
  read-only Codex audit **and a read-only Gemini 4 Neon audit** (`tools/audit/run-agy`, same scope) of what it touched,
  in the background, and bring the owner the triage. Wherever Codex is invoked, Gemini is invoked too when its
  quota allows (owner, 2026-11-23; 2026-11-26: Codex alone when Gemini's quota is out, recorded); both are treated
  alike. One audit per release. The loop is `tools/audit/` (README: audit, triage, fix, real day; no second audit
  round). Findings are
  claims to verify, from either reviewer; neither does code work.
- **Decided is not built (owner, 2026-11-27, after the trades-API reconciliation was found decided on 2026-11-04
  and never built).** Three states, never blurred, in the records and in every status report: decided; built (its
  commit and its test); verified on a real day (the date and where it shows in real output).
  - A decision entry carries its state and keeps it current.
  - A record that describes behaviour (`PROVIDER_FAULTS.md`'s handling, these rules, "Rules in force") is in the
    present tense only when the code does it; otherwise it says "decided, not built".
  - The decided-not-built sweep runs at every release, beside the audits (first run:
    `~/claude-artifacts/checks/decided-not-built-2026-11-27*.md`); its list goes to the owner.
  - The agents keep the work list (MILESTONES' fix list); core does not track it (owner, 2026-12-01: "i dont think core
    itself needs its own wip lmao thats what the agents are supposed to be doing").
- One status document, `docs/MILESTONES.md`, kept short: mutable current state. Git is the
  history, so merge by default. Where a rebase or other clean-up of pushed history is really needed, first
  preserve the record (the old commits' hashes and subjects in a file under `docs/`, and a tag on the
  old tip), then do it. The commit before a prune of the status document is tagged
  (`milestones-<date>`). Commit each landed step
  with a short summary; separate commits for code, tests, docs and deploy.
- Provider faults go in `docs/PROVIDER_FAULTS.md` as they are found (evidence, dates, handling,
  reported or not); a rule that only compensates for one is judged against it in the rule census.
- Disk housekeeping on the laptop (owner, 2026-11-16): the WSL disk crash of 2026-11-15 was cargo
  build directories not deleted after their branches merged; WSL's virtual disk never shrinks on
  its own. Delete a worktree's `/home/diggz/wt/target-<name>` when its branch merges, and the
  worktree when it is no longer needed; check `du -sh /home/diggz/wt/target-*` at every merge.
- Decisions: a published standard first, then product intent, then the owner. Every verified audit
  finding is fixed (C-041). A status request gets the step list with where we are, what changed,
  decisions made and decisions waiting on the owner.
- Report delivered capability, not documents or test counts. Times for the owner in Mountain Time.

## Running the build (owner, 2026-11-26, after three days of restarts)
- **Canary:** every merge into the engine's release line computes one real day on one node before it can ship, and
  is compared with the last good build (engine faults, reference result, memory peak, time). The comparison is
  `vyreon-core canary` (C-111); nothing yet stops a release automatically (the release script has no canary step:
  decided, not built), so the canary is run and read before a release by hand. No change reaches many nodes untested.
- **Science is frozen during production:** only blocker and operations fixes ship mid-run. Science changes wait on a
  branch for the fix pass, small ones included.
- **The system runs without an agent (owner, 2026-11-30: "i just want the system to not need an agent to run it"):**
  scaling goes through core (the one-real-day gate, then the ramp the request budget allows), and the build, the
  nightly and their recovery need no person or agent at the keyboard. The by-hand manifests under `deploy/k8s/ops/` are
  for recovery only (a Job applied by hand claims outside the ramp, C-086); a step done by hand twice is missing
  automation (Working memory).
- **Proven or hypothesis:** every finding brought to the owner is labelled. An agent's finding is verified, by me or
  a second reader, before it is stated as fact.
- **Fresh session at stage boundaries** (for example, once production runs). MILESTONES and the loop carry the state;
  the alignment talk comes first.
- **Prune:** MILESTONES holds current state only (tag before pruning). Memories and these rules are pruned after
  phase 1. The census covers the machinery (job kinds, automations that interact) as well as the science rules.
- **While the owner is away, pre-authorized** (each reported in the next status):
  - stop or pause the backfill on systematic breakage or runaway cost;
  - cancel, retry or reschedule blocks;
  - scale down;
  - release a fix for a blocker (an engine fault that stops publication, or that hits a whole measurement on every
    asset) through the gate, with evidence;
  - apply core settings through the scripts;
  - start read-only investigations.
- **Never without the owner:**
  - spend above the ceiling, or raise it;
  - change a science rule or method beyond such a blocker fix;
  - send anything to a provider or a customer;
  - delete data;
  - force-push;
  - create or change access keys.

## Machines
- Droplet `ssh vyreon-engine` (authoritative today): DigitalOcean Premium AMD, 8 shared vCPU / 16 GB,
  Postgres 16 on the volume `/mnt/vyreon_engine_v1`, settings in `/etc/vyreon.env`, daily capture and
  health timers running. Engine checkout `/root/vyreon-engine`.
- The laptop is a development machine. Vyreon compute there is allowed (owner, 2026-11-16) but
  keep its disk footprint small: WSL's virtual disk never shrinks, so prefer the cluster for
  anything that writes tens of gigabytes.
