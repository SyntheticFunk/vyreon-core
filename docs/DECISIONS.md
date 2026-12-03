# Decisions

Core engineering decisions: short, dated, with reasons. Order of authority (owner, 2026-11-10):
product intent and reasonableness first, then established standards (cited); at this stage a
science change that makes the system implementable is preferred over keeping science that cannot be
built, provided the results stay correct. Science decisions live in the engine's
`docs/DECISIONS.md`; open proposals in `docs/ARCHITECTURE.md` §9.

## C-001 Workers compute blocks of consecutive dates (2026-11-10)
Product intent: each day is computed from T alone and its transient data destroyed. Blocks keep that
property and only share the download: a cold day spends ~200 of its ~360 min downloading (parity run,
2026-11-09), and consecutive days share most of the 132-session quote window. Every day must be a pure
function of (T, the provider's data, the declared windows) whatever block or position computes it;
the block-start test proves it (a block's first day equals the same day computed mid-block).

## C-002 Orchestration: DOKS with an always-on data box (owner, 2026-11-10; ARCHITECTURE D3)
DigitalOcean Kubernetes in nyc1: one fixed core node (`s-4vcpu-8gb-amd`, $56/month) runs Postgres,
the vyreon-core service and KEDA; worker pools autoscale 0..N; one KEDA ScaledJob per job type reads
the claimable count from Postgres. The job table is the source of truth; Kubernetes only runs
containers. Rejected: self-hosted k3s (we would write the node autoscaler), a separate data-box
droplet beside a zero-node cluster (two systems to deploy), scripted droplets without Kubernetes.

## C-003 Postgres: CloudNativePG on the core node (owner, 2026-11-10; ARCHITECTURE D4)
The standard Postgres operator for Kubernetes: data on a DigitalOcean volume, continuous backup
(base backups + WAL) to Spaces, restore drilled. Accepted cost: minutes of downtime when the node is
replaced at an upgrade we schedule. DigitalOcean managed Postgres stays the fallback (more cost).

## C-004 Kept data: Intrinio is the store; Spaces holds the perishables (owner, 2026-11-10)
Data from Intrinio is treated as always obtainable from Intrinio. Only what it will not serve again,
or serves differently later (volatile: option prints, ACT01 pulls, company captures), is kept, plus
the outputs. No raw or intermediate copies of re-downloadable data (ARCHITECTURE D1 declined: we
cannot afford to store it). Bucket `vyreon-data` (nyc3) receives the droplet's nightly archive
(`deploy/droplet/archive-perishables.sh`; copy, never sync). Pre-launch losses are tolerated:
integrity is verifiable only from launch day.

## C-005 FIELD deferred until the backfill is complete (owner, 2026-11-10; ARCHITECTURE D8)
FIELD is a stated absence on days without the full 64 members; its membership rulings are made with
the whole history in hand, then a FIELD-scoped recompute.

## C-006 No separate measurement phase (owner, 2026-11-10)
The cold day on 8 vCPU is measured (parity, 2026-11-09: download 200 min, compute 160 min, peak disk
44.7 GB). The rest (a warm day inside a block, the block-start effect, tape cost per session, the size
of a day's derive inputs, a day on 4 vCPU) is measured on the cluster's first blocks, on the code
path that will actually run, leaving the droplet to its daily capture.

## C-007 vyreon-core is written in Rust (2026-11-10; ARCHITECTURE D9)
*Status (2026-11-29): superseded in part by C-012 (plan line 5.12, from `checks/decision-audit/remaining-2026-11-28.md` 3.3 (c) row 11, PROVEN texts).*
It reuses the engine's crates (sensor registry, coordinates, store logic) as pinned git dependencies
and the engine API's stack (axum, tokio-postgres), so the store's types and checks are shared, not
re-implemented. Rust is the default; Python only where necessary (owner, 2026-11-10).

## C-008 Daily bars as one ranged request per asset (owner, 2026-11-10; ARCHITECTURE D7)
Wherever the provider allows, a window is fetched as one ranged request per asset instead of one per
bar: daily bars alone go from ~48.6k requests per cold block to ~64. It changes the engine's frozen
binding `INTRINIO-CI-DAILY-BAR-1@1`; values must be identical, checked on the golden days.

## C-009 The reader API follows telemetry-backend's shape (owner, 2026-11-10)
*Status (2026-11-29): the "report context" route (a session with the previous one) is DECIDED, NOT BUILT: not among the routes (`core-api/src/reader.rs`) (plan line 5.12; the audit's row (d) 1, PROVEN).*
Core stores the final measurements with their provenance and serves them to vyreon-reporter (and
later vyreon-web) by API. The prototype `/home/diggz/telemetry-backend` (Financial Telemetry V1) is a
guide to the shape, not a 1:1 template: it stores far less (24 assets x 15 scalars a day; core keeps
every measurement, ~4,679 slots a day, with coordinates, state, reason, unit and quality). Taken from
it: sessions (latest, by date), an asset's latest and its history (cursor-paginated, bounded),
a report context (a session with the previous one), ingest/admin status, `/health` and `/ready`;
hashed API keys with scopes; an ETag from the canonical revision's digest; corrections kept, one
canonical revision per day; the roster and versions in tables, not constants; checksummed migrations
under an advisory lock. The engine's own v1 routes (`vyreon-api`) are not ported: nothing uses them.

## C-010 Tape caches are kept, in Postgres (owner, 2026-11-10)
EVC01's baseline reads a compact cache (~70 KB per asset-session) of every tape session since
2023-05-24: ~4 GB in all, ~1.1 GB a year. Re-streaming the raw tapes instead (~30 GB a session, every
earlier session, every day) is infeasible, so the caches are kept; the raw tapes stay with Intrinio.
They live in the database (one row per asset-session) because objects this small are better served
by a database than by file or object storage (Sears, van Ingen, Gray, "To BLOB or Not To BLOB",
Microsoft Research 2006: under ~256 KB the database wins), and it keeps one store, one backup and no
storage keys on workers. Spaces keeps the perishable archives (files of MBs) and the database backups.

## C-011 A worker computes every measurement that reads its day's inputs (owner, 2026-11-10)
The owner's model of a worker: download what it can, compute its measurements, write them to the
permanent database, exit. Measurements that read the day's own downloaded inputs (today's derived
families DLM-CHAIN, -GREEKS, -GAMMA and the expected move, which read T's option population, surface
and VWAP cache) move into the worker's layer (engine change E10). The ordered derived pass then reads
only the database. Rejected: staging those inputs in Spaces until the ordered pass reaches the day (a
second, unreliable hand-off). Recomputing one of these families later re-downloads the day.

## C-012 Core is generic; engine code runs only from the engine's image (owner, 2026-11-10)
*Status (2026-11-29): its ownership note superseded by C-019 (plan line 5.12, from `checks/decision-audit/remaining-2026-11-28.md` 3.3 (c) row 11, PROVEN texts).*
Workers, the publisher (stage, verify, publish, readback) and the ordered pass are the same engine
image at the same build. Core holds no engine code, so it is not rebuilt per engine version and
cannot drift from the workers; a rebuild attempt with a new engine is a new image. The publisher and
ordered pass run on the core node and are the only pods with database credentials.

## C-013 Database backups come after a database worth keeping (owner, 2026-11-10)
No base backups or WAL archiving during the first builds: a lost build is rebuilt. Backups to Spaces
and a restore drill are set up when a database is accepted. The perishable archive is unaffected.
Amended (owner, 2026-11-17 and 11-21): backups start as soon as the test block is stored, not at
acceptance; how, in C-067.

## C-014 Robustness built in from the start (owner, 2026-11-10)
*Status (2026-11-29): (b) is PARTLY BUILT: core checks only that the admission evidence is a non-empty JSON object (`core-db/src/build.rs`); the golden days and the block-start test are the operator's word until the canary job reads them (C-111 gives the report; admission does not read it) (plan line 5.12; the audit's row (d) 3, PROVEN).*
(a) Measurement tables partitioned by month (PostgreSQL declarative partitioning). (b) A build is
admitted to the queue only after its golden days and block-start test pass on the cluster. (c) A
missing input withholds the assets it touches, not the day (engine E11). (d) One declared list of
input windows for the plan and the readers (E12). (e) Per-stage timings and request counts with
every day (E13). (f) A health check on the frozen calendar's last session. Left out on purpose: a
high-availability database, a message queue, several regions, several core services, stored
intermediates.

## C-015 Derived sensors split between the worker and the ordered pass (owner, 2026-11-10)
*Status (2026-11-29): the split of the derived sensors superseded by C-031 (the day-local and history layers) (plan line 5.12, from `checks/decision-audit/remaining-2026-11-28.md` 3.3 (c) row 11, PROVEN texts).*
The 18 day-local derived sensors are computed by the worker and published with the base layer in one
all-or-nothing step; the 12 history sensors are published by the ordered pass, which reads only the
database (ARCHITECTURE §2.1; engine E10). Measurement ids do not change. No value may change; the
golden days check it.

## C-016 Workers publish over HTTP (owner, 2026-11-10)
A worker sends each finished day to core as one compressed bundle; the publisher job checks and writes
it. Workers hold no database or storage credentials and there is no shared storage between them.
*Amended 2026-11-15 (audit 2026-11-14, core.md 17):* each worker pod mounts only the keys of the
`vyreon-worker` Secret it reads; tape and day-block pods mounted the whole Secret, the ordered
pass's database login included (C-020's one exception). Manifest edited, not applied.

## C-017 Stable Vyreon asset keys (owner, 2026-11-10; ARCHITECTURE D2)
Each asset has a permanent key; core maps it to the Intrinio security id and the dated tickers.
Tickers are reused (FB, META), so history is never keyed by ticker. The 64's keys are today's tickers.

## C-018 A rebuild attempt is a new database (owner, 2026-11-10)
*Status (2026-11-29): DECIDED, NOT BUILT: no accept or switch exists; a PUBLISHED revision is served at once (`core-api/src/reader.rs`, the sessions and history routes). Rebuilds in place are C-062's retirements and C-074's republishes (a supersession, HYPOTHESIS) (plan line 5.12, from `checks/decision-audit/remaining-2026-11-28.md` 3.3 (c) row 11, PROVEN texts), row (d) 2.*
An attempt fills a fresh database beside the current one; readers switch when the owner accepts it.
Tape caches are copied. There is no database yet: the first attempt is simply the first one.

## C-019 Core is the authoritative database; the engine is a stateless worker (owner, 2026-11-10)
Revises C-012 and E15's ownership note. Core owns the whole database: every table, the migrations,
the partitioning, and the only write path. The engine owns the science and nothing that lasts. The
boundary is a versioned **publish contract**: a day's bundle (bodies, receipts, streams, digests, the
build and its slot inventory) that the engine produces and core checks and writes with its own code
(digests, exact inventory, all-or-nothing publish, readback). No engine process holds write
credentials. The ordered pass is an engine job that reads history and publishes its day through the
same contract; for the first build it reads with a read-only database role, later through core's
reader API. The engine's `db/schema.sql` and `vyreon-store` become the starting point of core's
schema and publish code and are retired from the engine once the worker path is proven.

## C-020 The ordered pass reads core's database directly; the reader API is built early (owner, 2026-11-10)
The ordered pass reads history with a read-only database role (accepted, not a stopgap to hurry away
from). Core's reader API is built in milestone 1's tail rather than after the first database: it is
small, vyreon-reporter needs it anyway, and engines can read through it too. Moving the ordered
pass's reads onto it is an engine change made when it pays for itself.

## C-021 The store schema: what changed from the engine's (2026-11-10)
Migration 0002 starts from the engine's `db/schema.sql` at engine-v1 and changes this:
(a) `measurement`, `measurement_stream`, `reader_scalar` and `unusual_score` carry the represented
date in their primary keys and are range-partitioned by month (C-014a; a PostgreSQL primary key on a
partitioned table must include the partition key). (b) A composite foreign key
`(revision_id, represented_date)` to `day_revision` ties each row's date to its revision's, and a
derived revision's base must be a revision of the same day, so the date added in (a) cannot disagree
with the revision. (c) No default partition: a row for a month without partitions is refused, not
parked. `vyreon.ensure_months(first, last)` creates partitions by create-then-attach, which leaves
the parent readable and writable (PostgreSQL documentation, "Table Partitioning", 5.12.2.2). It is
called when work is scheduled, never inside a publish: attaching briefly locks `day_revision`, and
two publishing transactions doing it would deadlock. (d) Identity columns instead of `bigserial`
(the SQL standard form). Core assigns revision ids; a derived body records its parents' revision
ids, so the ordered pass must read them from core. (e) Left out: the engine's `republish_job` (a
recompute is a job in core's queue), `revision_progress`, the D-080 backfill, and the `vyreon_api`
login (logins and passwords belong to the deployment; the migration creates only the `vyreon_reader`
group role where the deployment has not, and grants it the four reader views). (f) The slot
inventory is keyed by engine build as well as profile (migration 0003), and every revision names a
registered build. `publish_revision` is rewritten with the publish path (A6).
A body's digest is the SHA-256 of its canonical text plus the final newline the engine writes (the
engine hashes the body file and stores the text without the newline).

## C-022 A table lands with the step that first uses it (2026-11-10)
The plan's A4 listed every core table in one step. Instead each group gets its migration with the
code and real data that exercise it: the universe with A5 (shaped by Intrinio's real responses),
coverage with publish (A6; it may be a view over `measurement`), work, budget and tape caches with
the worker API (A7), API keys with the reader API (A8). Reason: tables designed ahead of their code
are guesses, and an applied migration is never edited. Engine builds and inventories are in now
because publish needs them next.

## C-023 The universe follows the provider's records (2026-11-10)
Read from the real responses for the 64 (fetched 2026-11-11 UTC, frozen in
`crates/test-support/fixtures/intrinio-universe`). Corrections to what we assumed:
- An Intrinio security id is **not** stable across a rename. A security record is one id with one
  ticker: Meta is `sec_gQ8B8y` (FB, to 2022-06-08, merged into `sec_XO82JO`) and `sec_XO82JO` (META),
  both dated from 2012. FIGI and composite FIGI are shared by the two. So a member is keyed by its
  Vyreon asset key and today's security id, and its ticker on a date comes from the chain of records.
- **IBIT was another security's ticker** (a Defiance ETF, 2022-09-08 to 2023-05-01), as META was the
  Roundhill ETF's to 2022-01-28. Both fall inside the option history: a request by ticker for those
  dates returns the other fund. It does not touch the first build (from 2025-03); the backfill must
  treat the member as not listed there (E7, E8).
- The history listings are incomplete: empty for DBA, SLV and UUP, undated for EEM's earlier CFEM
  records, and GOOGL's `previous_tickers` names GOOG with no chain record. The security record's own
  first price date is then the evidence.
Tables (migration 0004): `core.security` (every provider record: members, their earlier tickers, the
other users of their tickers; listing dates are columns, not a table), `core.member`,
`core.ticker_span` (derived, a date range per ticker, overlap excluded by constraint),
`core.source_coverage`, and `core.members_on(profile, date)`. Membership windows (`from`, `to`) are
left until members vary (E6). Core does not call Intrinio yet: `vyreon-core universe load` reads
saved responses; the fetch joins the budget work (A7).

## C-024 The publish contract and what core checks (2026-11-10)
`crates/core-contract` is the whole contract (VYREON-DAY-BUNDLE@1, now @2: C-030): one day of one profile as a gzip
tar holding a header (the day, the build, one entry per slot), the day's reader scalars and
unusualness scores, and each slot's body, receipt and event stream as the engine wrote them.
- **Core takes each slot's identity, state and versions from the header.** The engine's store dug
  them out of bodies and receipts, whose shapes differ by sensor family (four body shapes, three
  receipt shapes in one day) and are the engine's own; doing that in core would tie core to every
  engine version (C-012, C-019). The engine keeps its identity check before it bundles. Core checks
  what is generic: the exact slot list against the build's registered inventory, every digest, the
  stream commitments (root, events, length, line count), the scalars' slots, and the base binding.
- **Stage, verify and publish are one transaction.** A staged revision is never visible and a
  refused bundle leaves nothing. The readback is done inside that transaction, on what the
  database returns, before promotion.
  *Amended 2026-11-15 (audit 2026-11-14, core.md 3):* the transaction commits only after the
  bundle's reader says it reached the end. A reader that failed after the last slot (an entry the
  contract does not have, a damaged tail) closed its channel, which was taken for the end: the day
  was committed, then reported refused and the queue paused.
- **A day's reader scalars and unusualness scores travel in its bundle.** They are the engine's
  projection of the bodies; core cannot derive them. Today the engine's derive writes the base
  day's scalars afterwards, which a single writer rules out: the worker's bundle carries its own
  (Track B, with E10).
- **A revision computed from a base names the base's profile**, and core binds it to the day's
  published revision of that profile; it may also name the revision id it read, and is refused if
  the day's base has been replaced since.
- **The supersession rules are the engine's** (`publish_revision`): the day's previous revision of
  the profile, and, on a base publish, every later day's revision computed from a base.
- **An inventory is written once.** Registering a build again is accepted only with the same rows.
- *Added 2026-11-15 (audit 2026-11-14, core.md 12):* **a day is published only on a session of the
  calendar core holds** (C-025); any other date is refused, and with no calendar loaded the publish
  fails. A lease's day was always its job's session, but `vyreon-core publish` took a Saturday,
  which the history never lists and whose `/v1/sessions/{date}` is a 404. Loading the calendar
  therefore comes before publishing by hand as well.
- *Added 2026-11-15 (audit 2026-11-14, core.md 9):* **an entry of a bundle is at most 256 MiB
  uncompressed** (`core_contract::MAX_ENTRY_BYTES`), checked on its tar header before anything is
  allocated. The upload limit (2 GiB) bounds compressed bytes only, and the reader reserved
  whatever an entry's header claimed, so one damaged entry could exhaust the core node's memory
  and stop the service for every worker. The largest real entries are event streams, about 2.3 MB
  on average on 2025-12-10; the maximum is not measured. Left: the tar library reads GNU long-name
  and pax entries itself, unbounded; a worker's bundle is authenticated, so this is a fault guard,
  not a security boundary.
- Left for the recompute work (milestone 5): copy-forward revisions (`carried_from_revision`,
  `republish_scope`).

Exit test (2026-11-11 UTC): the droplet's published 2025-12-10 (2,853 base and 1,826 derived slots,
320 streams of 724 MB, 13,723 scalars) exported read-only as two bundles (96 MB and 1.7 MB), published
through core into an empty PostgreSQL 16 in 17.6 s, 151 MB on disk. A listing of every slot, stream,
scalar and revision taken with psql from the droplet's store and from core's is identical (18,724
lines; digests, text, JSONB, receipts, versions, states, scalar values).

## C-025 The queue, the budget and the worker API (2026-11-10)
- **The queue is a PostgreSQL table** claimed with `FOR UPDATE SKIP LOCKED` (the documented way to
  run a queue with several consumers); no message broker (C-014). One view, `core.claimable_job`,
  says what may be claimed, and both the claim and the autoscaler's count read it.
- **Order:** a day block waits for every tape job up to its last session; the ordered pass takes one
  day at a time, behind the published days. Blocks themselves run in any order.
- **A lease is a token.** The claim (made with the workers' shared token, of which core holds only
  the SHA-256) returns a random lease token; every other call carries it; core keeps its digest. A
  lease not renewed for `VYREON_CORE_LEASE_SECONDS` (300) expires and the job resumes at its first
  session not done. Three failed attempts leave a job FAILED and pause the queue (amended for day
  blocks by C-035); so does a refused bundle. Nothing is claimed while paused; a running worker learns of it at its heartbeat.
- **A worker's bundle must be its job's next day**, for its profile and build, and the day is
  published and the job moved on in one transaction. One bundle is published at a time.
- **The budget is a reservation, not a rate estimate.** A worker draws a lease of up to 600 requests
  valid 30 s; the lease counts against the ceiling (1,800 of Intrinio's 2,000 a minute) from its
  grant until 60 s after its end, at full size while open and at what was used once released. The
  requests of any rolling minute therefore cannot exceed the ceiling. Sustained throughput is about
  1,200 a minute if every lease is held to its end, more when workers release early.
  *Amended 2026-11-15 (audit 2026-11-14, core.md 13):* a release reporting more than the lease
  granted is counted at what it reports (migration 0015 lifts the column's cap at the grant), so
  the overrun holds back the next grants until it ages out; the release still answers with an
  error naming the overrun. It was counted at the grant: 900 reported on 600 granted left 300
  requests outside the ceiling.
  *Amended 2026-11-15 (audit 2026-11-14, core.md 14):* core counts a lease from the clock when it
  is granted (not the transaction's start, which precedes the wait for the budget's lock) to 5 s
  after the validity the worker is told (`budget::TRANSIT_SECONDS`, a plain allowance for the
  answer's way back, not measured): the worker starts its 30 s on receipt, so core's window must
  not end before the worker's. A lease now counts for at most 95 s, not 90 s; sustained
  throughput with every lease held to its end is about 1,140 a minute instead of 1,200.
- **Tape caches are opaque and written once**: stored as the worker packed them; the same bytes
  again are accepted, other bytes refused. A session without a tape is a stated absence. A tape job
  is done only when every member listed on the session has one or the other.
  *Amended 2026-11-15 (audit 2026-11-14, core.md 11):* under one method version. A session redone
  under a new method was complete as soon as the old method's rows covered it, so its days could
  start and read neither caches nor absences of the new method. `tape-caches/{session}/done` takes
  `method_version`; without it (today's worker sends none) the method of the session's most
  recently stored cache is the one checked.
- **Sessions come from the engine's calendar**, loaded as a list; core does not compute trading days.
- **The claim carries the member manifest**: for each session, each member's key, security id,
  ticker in use (none when not listed), group and company flag, and the provider sources' first
  dates. The engine ignores it until E6.
- **Amended 2026-11-22 (C-065): a claim leases a job whenever one is claimable and unlocked.** The
  locking scan itself requires `state = 'QUEUED'`, so a row leased by a concurrent claim fails
  PostgreSQL's re-check and the scan takes the next; a claim that still finds nothing while work is
  claimable looks again (3 times) and is kept as a miss for the watch.

- **Amended 2026-11-20 (audit 2026-11-20-pass1-round-cc, core.md, triage c.md, 12): requests outside the budget.** The budget covers the
  workers; a tool run by hand with the same key (`tools/external/datashop.py fetch`) is not drawn
  from it and takes the provider's margin above the ceiling (200 a minute at the default 1,800;
  the cluster runs 1,500). Such a tool runs one thread and at most one keyed call every 0.7 s
  (under 100 a minute, retries included) and is not run while a build holds the budget
  (`tools/external/README.md`). Ordinary day: no change (no worker path).

## C-026 The reader API, and what it cannot serve yet (2026-11-10)
`crates/core-api/src/reader.rs` (VYREON-CORE-API@1), the shape of AGENTS.md and C-009: sessions from
the calendar with NOT_PUBLISHED explicit; an asset's history session by session, `detail=full` (each
complete body, the default) or `detail=headline` (each measurement's reader scalars); the exact body
and event stream by revision, as the engine's API serves them; `/v1/status`; hashed keys with
`read` and `admin` scopes. One response is one database snapshot, so it never mixes revisions. Full
history pages at 20 sessions, headline at 260. No Parquet yet (no reader has asked for it).
- **Not served: per-coordinate state, reason, unit and quality.** The engine's API offers a
  `coordinates` view that decodes each body family into role objects with those fields. That decoder
  is engine code over body shapes the engine owns; core holds none (C-012). Until decided, a reader
  gets the supported numbers from `headline` and everything else from the body. Proposal for the
  owner: the engine writes each slot's coordinates projection into the day's bundle, as it already
  writes the scalars, and core stores and serves it (roughly +30% store size). The alternative is
  Reporter decoding bodies with the engine's crate.
- **Dates are `YYYY-MM-DD` at every boundary** (`core_contract::is_date`): PostgreSQL also reads
  words such as "yesterday" as dates, which a test caught on the session route.
- The service reads through its one database pool; a separate login in the `vyreon_reader` role
  comes with the deployment.
- *Amended 2026-11-15 (audit 2026-11-14, core.md 16):* a history's ETag is taken over every session
  it lists, not only the revisions it serves, so a session added to the calendar inside a range a
  reader holds changes it (RFC 9110 8.8.1: a strong validator changes with the representation).
  Every history ETag changes once with this release.

## C-027 Notices are an outbox; automated admission waits for track B (2026-11-10)
- A notice is a row written in the same transaction as the event it reports, and the service posts
  it to the Discord channel afterwards (the transactional outbox pattern): no notice for an event
  that was rolled back, none lost when Discord or the service is down, and they arrive in order.
  Every post carries Discord's silent flag and an empty mention list (channel only, never a phone
  ping). The webhook URL comes from the file named by `VYREON_CORE_WEBHOOK_FILE` and is kept out of
  logs and stored errors. Without that setting notices wait unsent.
- Reported: the queue paused (with the reason that stopped it) and resumed; each day block done;
  the last tape or ordered-pass job done; a build admitted or withdrawn; the trading calendar within
  45 days of its last session (C-014f).
- **Automated build admission is not built in track A.** What admits a build is the engine's golden
  comparison (values equal except the declared changes and provenance) and the block-start test,
  run through the worker path; both are track B's proof harness, and comparing values is the
  engine's knowledge, not core's. Core's part exists: a build claims nothing until
  `vyreon-core build admit <build> <evidence.json>` records what it passed. Track B's harness will
  write that evidence file; admission stays one command by hand for the first build, as planned.
- *Amended 2026-11-15 (audit 2026-11-14, core.md 18):* the queue's pause and resume are written in
  one transaction with their notice by every caller (the refused-bundle path and `queue pause` /
  `resume` used two autocommitted statements, so a restart between them left the queue paused with
  no notice, and a second pause changed nothing). The lease sweep's own transactions are C-038.
- *Superseded in part by C-050 (2026-11-17):* the events above are logged, not posted; the channel
  carries problems (opened once, resolved once), the 09:00 digest and the Saturday check.

## C-028 A day sent twice is answered, not refused (2026-11-10)
A worker whose publish succeeded but whose answer was lost will send the day again. Core answers
"already published" (and writes nothing) when the bundle is of an earlier session of the lease's own
job, for the same profile and build, with every slot's body digest equal to the published
revision's. Anything else that is not the job's next day is still refused and pauses the queue. This
makes the publish call safe to retry, so the worker retries it on a transport failure.
*Amended 2026-11-15 (audit 2026-11-14, core.md 15):* "the same bundle" also means each slot once
and the same listed members as the stored revision. The recognition compared counts from a join,
so one matching slot repeated as many times as the revision has slots was answered "already
published" without the inventory or listed-members checks (C-024, C-036); such a bundle now goes
through the full checks.

## C-029 Owner decisions on E11, coordinates and the security key (2026-11-11)
- E11: an absent provider input withholds its assets with a new provider-limited reason,
  `PROVIDER_INPUT_MISSING`, outside the 10% engine-fault hold; FIELD follows its existing
  missing-member rules; more than 6 of 64 withheld holds the day for a retry.
- C-026 is settled: the engine writes each slot's coordinates projection into the bundle; core
  stores and serves it. This is a contract change (a new bundle version) made with track B.
- The security key is Vyreon's own permanent asset key, the practice of reference databases (CRSP's
  PERMNO): every provider identifier can change or be reused, so each is stored against the key as
  dated evidence, none is the key. `AGENTS.md` corrected to say so.

## C-030 Bundle contract 2: coordinates views and the run report (2026-11-11)
Settles C-026 as the owner decided (C-029). `VYREON-DAY-BUNDLE@2` adds, per slot, an optional
`coordinates.json` with its digest in the header, and a `report` object in the header. Core checks
the digest and that both are JSON objects, stores them (`vyreon.measurement.coordinates`,
`vyreon.day_revision.report`, migration 0009) and serves the view with `detail=coordinates`. Core
reads only contract 2; nothing in production wrote contract 1.
- The view is the engine's own projection, built by the code its API uses; core cannot recompute
  it and takes it as stated, like a slot's state and versions.
- **Measured on 2025-12-10's retained real exports (448 slots):** the 320 slots projected from their
  bodies have 5.5 MB of views beside 8.3 MB of bodies. The 128 stream-backed M0 slots' views are
  their event streams over again (202 MB beside 201 MB of events), so the engine leaves them out
  and a reader takes those coordinates from the stream, which core already serves byte for byte.
  The earlier estimate of +30% store size was wrong in both directions: about +65% of body size for
  body slots, and it would have doubled stream storage. If Reporter needs M0 views pre-projected,
  that is the cost to weigh.
- `detail=full` stays the default until Reporter's needs are settled (AGENTS.md names coordinates as
  the default; a day published without views would then answer nulls).
- The report (E13) is the engine's to shape: today the day's stage seconds and the worker block's
  Intrinio requests by category so far (later days download during a day, so the count is the
  block's, not one day's).


## C-031 B3's shape: the day-local derived sensors are a second profile and a second bundle (2026-11-11)
ARCHITECTURE left "one profile or two" to when E10 starts. Two.
- **Why not join the base profile:** its slot set would change, so its revision string would, and
  every base body names that string: all 2,853 bodies of a day would differ from `engine-v1` byte
  for byte and the golden comparisons would lose their sharpest check for no gain in values.
- **So:** the engine's derived profile splits. The 18 day-local sensors get their own profile
  revision, computed in the day from the run's own exports and files and published by the day-block
  worker as a second bundle on the day's base (`base_profile_revision`). The 12 history sensors
  keep a profile of their own for the ordered pass.
- **Body identity changes, values must not.** A derived body today hashes the list of every
  published revision id into its `result_id` and names the base revision id in `parents[]`. A
  worker knows neither and a day-local sensor reads no history, so the 18 name their parents by
  result id and body digest only and carry no history digest. Proof is role equality with the
  droplet's published derived bodies.
- **Core must follow:** publishing a base supersedes every later day's revision that was built on
  a base, because the ordered pass reads history. A day-local revision of a later day reads none
  and must stay. The bundle header says so (`day_local`, an optional field of contract 2 that
  defaults to today's behaviour; migration 0010 keeps it with the revision), and core supersedes a
  later day's based revision only when it is not day-local. A republished base still supersedes
  its own day's day-local revision.
- The engine's direct-to-Postgres derive is not kept working for the 18 on the `worker` branch; it
  becomes the ordered pass.
- **A day block says when its day is done** (2026-11-11). Publishing the base used to move the
  block to its next day, so the day's second bundle would have been refused. A day-block publish
  no longer moves the job; the worker posts `days/{date}/done` after its bundles, and core checks
  the day's base from that build is the published one. A bundle of the current day sent again is
  answered, not written twice, as for earlier days. A day block may publish a base or a day-local
  revision, the ordered pass only a based revision that reads history. Consequence, accepted: the
  day's base is readable for the seconds before its day-local revision lands (C-015's "one
  all-or-nothing step" is two transactions); a worker that dies in between repeats the day.

## C-032 Owner rulings, 2026-11-11 (E4, E11's scope, two-step days, pushing)
- **E4 goes ahead as planned.** A day's values must not depend on what a disk holds, or stateless
  workers cannot work: 200 option sessions everywhere (the corporate-action lookback with it), a
  fixed bar origin for the technical sensors, `last_adjusted` bounded, one tape-history start, and
  the oldest tape sessions gaining their volume reconciliation. Each change is still measured on
  real days and declared with before-and-after values.
- **E11 narrows.** A missing input withholds the sensors that read it and whatever depends on
  them downstream, not the whole asset. The as-built whole-asset withholding (proven 2026-11-11)
  is the starting point; UNG's price and tape sensors should publish when only its chain is
  missing, and the cross-asset sensors should lose a member only where they read what is missing.
- **A day in two publishes is accepted** (C-031): nothing reads the database live; the product is
  a weekly publication.
- **Pushing:** both repositories may be pushed whenever there is something to push.

## C-033 E4: `last_adjusted` needs a short, fixed lookback; its length is not settled (2026-11-11)
The marker depended on how many daily sessions a disk held. Two findings, same day:
- **A long lookback buys nothing at the far end.** On the droplet's real chains the overlay's
  frozen rule had no row to drop for any adjustment 25 sessions old or older (MILESTONES, E4).
- **"Scan the 200-session quote window" is not deterministic either** (my first version of this
  entry said it was; it was wrong). A day rebuilds the quote file of every session d in
  [T-200, T], and d's marker looks back from d: for the oldest files that reaches before T-200,
  where a worker has no quote files, so new-root and strike-shift adjustments cannot be detected
  there and the same file gets a different marker depending on where T is. The stale rows are
  large when it matters (XLE: 1,137 rows, 2.1 million contracts of open interest).
- **So:** the marker of session d reads a fixed lookback [d-L, d), and the quote window a worker
  downloads grows by L+1 sessions so every file in the day's window has what its marker needs.
  L must outlast the stale rows: ETHA's were gone 5 sessions after its adjustment, the sector
  funds' were still there at 6 and are unmeasured until 200. L is chosen when that is measured
  (about 20 provider requests); until then nothing is built.

## C-034 An asset's option history starts at its first chain with open interest (2026-11-12)
The two-node run stopped twice on ETHA's open-interest history. Intrinio's EOD chain is empty for
ETHA until 2025-04-11, and that first chain has 168 contracts, every one with zero open interest
(open interest is the prior session's settled count, so a listing session has none). The engine's
open-interest node faults on a chain with no open interest, and a faulted history node stops the
day's export. The 223-session option window (E4) reaches back to 2025-01-22; engine-v1 never met
this because its disk held 131 chains, all after the listing.
- **Rule (engine 60692393, 2fccd1ba):** walking back from T, a chain that is empty or reports no
  open interest, with no chain with contracts before it in the window, ends the history, with the
  terminal the engine already uses for "no capture before this" (`CAPTURED_HISTORY_START`, reason
  NO_PRIOR_HISTORY). No new state. All four endpoint histories share the one start.
- **Correction:** the first version of this rule (empty chains only) was written on a wrong
  diagnosis; the failure log of the next attempt showed the zero-open-interest chain was the cause.
  The empty chains are still excluded, since a session before the listing is not history.
- **Not covered:** an empty or zero-open-interest chain with contracts before it (a gap inside
  the history) still stops the day; so does any other faulted history node. That belongs with
  E11's narrowing after the build. An asset whose options are not listed at T itself is the E11
  case (its option sensors withheld, input missing).
- Tested on ETHA's real captures of 2025-04-09 to 04-14 (fixture `etha-first-chain`).

## C-035 A day that fails for the last time is set aside; the build goes on (2026-11-12)
*Status (2026-11-29): its pause on failed days superseded by C-094 (nothing pauses the queue by itself; C-101) (plan line 5.12, from `checks/decision-audit/remaining-2026-11-28.md` 3.3 (c) row 11, PROVEN texts).*

A day block out of attempts used to stay FAILED whole and pause the queue, so one bad date stopped
every node. Now the job keeps only the day it stopped on (FAILED, with its leases and logs), the
days before it become a DONE job, the days after it a new QUEUED block, and a notice is posted.
The queue pauses when `FAILED_DAYS_PAUSE` (3) day jobs stand FAILED: several at once look like the
engine, not the day, and each failed day has already cost three attempts of node time. Three is a
plain declared default, not tuned. A tape job still pauses the queue on its last failure, because
the day blocks wait on it. An ordered pass out of attempts stays FAILED without a pause: later
passes wait for it by the claim rule, the day blocks do not read it, and a pass takes seconds to
run again once its cause is fixed. `queue retry-failed` puts the set-aside days back.
Reason: the owner's rule that a stopped day never holds up other dates (2026-11-12), with the
engine's sensor-level withholding as the first line (a fault withholds its sensors, not the day).
- **Amended 2026-11-22 (C-068; audit opsurface ops.md 13): a lost node is not an attempt, twice a
  day.** The basis above ("each failed day has already cost three attempts") did not hold: the
  attempts are the job's, so a block that lost two leases on Monday, finished Monday on its third and
  lost its node on Tuesday set Tuesday aside on its first try. A lease that ends by expiring (its node
  lost, its pod killed or out of memory, its Job's `activeDeadlineSeconds`) and left no evidence (no
  stop the worker could explain, C-049) is not charged while the session it stopped on (recorded,
  `core.lease.stopped_on`) has lost at most `work::LOST_LEASES_FREE` (2) leases; from the third such
  loss on that session it is charged. So a session that kills every node still ends FAILED, after
  at most 2 + `max_attempts` (5) lost leases, and a stop with evidence is charged at once as before.
  Two is a plain declared default (one lost node is ordinary on a 13-node autoscaled pool, a second
  on the same day is not yet a pattern), not tuned. Applies to every kind (a tape or a pass whose
  pod is killed is the same case). Test `a_lost_node_never_sets_a_day_aside_on_its_first_loss`.
- **Amended 2026-11-22 (C-068 round 2, `round2-core.md` 9): a block's attempts are its next day's.**
  The free losses fixed the lost-node case, but failures charged on an earlier day still spent a
  later day's attempts (two charged failures on Monday, the third lease finishing Monday and failing
  on Tuesday set Tuesday aside at once). The lease that moves a block to its next day is that day's
  first attempt (`session_done` sets `attempts = 1`), so the basis above now holds: each day set aside
  has had its own three attempts (and its two free losses). Bounded: each reset needs a day done.
  Test `a_days_attempts_are_its_own`.

## C-036 A member has slots only on the sessions it is listed (owner, 2026-11-14)
Nothing stored may depend on which assets are in the universe. An asset not listed on a session
(before its first listing, after a delisting) has no slots that session; the field object
`FIELD.CORE64` has them every session.
- **Core's universe decides who is listed**: `core.members_on(profile, day)` with a ticker. A day
  bundle states its listed set in the header (`listed_members`, asset keys in profile order; one
  constant, `core_contract::LISTED_MEMBERS`, names the field). A bundle without it, or whose set
  differs from core's, is refused: the worker and core disagree about membership, and neither
  copy is silently preferred. The expected slots are the build's inventory rows of the field and of
  the listed members; the inventory itself stays one template per build.
- **The set is recorded with the revision** (`vyreon.day_revision.listed_members`, migration 0013).
  What a stored day was expected to hold (the readback's count, the reader) comes from that record,
  never from today's universe, so loading the universe again never re-judges a stored day. Days
  published before it record every object of their inventory, which is what was expected of them.
- **The reader:** in an asset's history a published session on which the asset was not listed is
  `NOT_LISTED`, with no revisions: not a 404, not `NOT_PUBLISHED`. `/v1/sessions/{date}` gives each
  revision's `listed_members`. Other shapes are unchanged.
- **The claim** adds `tickers`: each member's every ticker span `{ticker, from, to}` (inclusive,
  `to` null while open), since a day's history windows cross ticker changes (Meta: FB to
  2022-06-08, META from 2022-06-09). `days` is unchanged.
- `vyreon-core engine-store export` states the inventory's objects as listed: the engine's store
  published a fixed member list on every day. Its own `expected_slot` joins read that store and are
  unaffected.
- Tests send the slice's real AAPL bodies of 2025-12-10 under 2024-07-01 (ETHA not listed, IBIT
  listed); core's checks never read a body's date. The field object's path has no database test:
  no frozen slice holds a field body.

## C-037 What a publish replaces takes down everything that read it, and the pass derives it again (2026-11-15)
Audit 2026-11-14 (core.md) 1, 2 and 10. Amends C-024's supersession rule and C-031.
- **Whatever kind of revision is published on day D**, every revision that read what it replaces
  or adds to is superseded in the same transaction: on later days every revision that reads
  history (its windows, or its own earlier values); on D itself, after a base every revision
  computed from the old base (as before), after a day-local revision the revisions of D that read
  history (DLM-UNUSUALNESS reads every reader value of the day). A history revision takes down
  only later days. Before, only a base cascaded, so a replaced day-local or history revision left
  dependants published on its old values.
- **What falls is derived again, not left to vanish.** In the same transaction the finished
  ordered-pass job of each day whose history revision fell is queued again with fresh attempts,
  and a pass running on an affected day is stopped: its lease ends (`CANCELLED`, the worker is
  told the lease is gone at its next call) and its job is queued again without counting that
  attempt. Before, the jobs stayed DONE while their measurements were gone. A revision no job will
  derive again (published by hand, or a day-local revision taken down by a base published outside
  its day block) is named in a notice. The notice is posted only when a pass is queued again or
  something is left with no job, so an ordinary day posts nothing new.
- **A pass is refused if a day it reads was published after its lease was granted** (any revision
  dated on or before its day): it may have read what was replaced. Publishes and ordered-pass
  claims take one advisory lock (`work::PUBLISH_LOCK`, taken before any row lock), and the grant
  and `published_at` are taken from the clock (`clock_timestamp()`), not the transaction's start,
  so the comparison follows the lock's order. With the stop above this refusal should never fire;
  it is the check that the stop happened. The lock replaces the per-day-and-profile one: C-025
  already published one bundle at a time; now that holds across processes too.
- **An ordinary day changes nothing:** a day block's base and day-local revision of D find no
  published revision that reads history on D or later (the pass waits for the block, C-039), so
  nothing is superseded beyond the day's own previous revision and no notice is posted.
- **Amended 2026-11-22 (C-062):** the pass of a fallen day is queued under a build that runs (the
  publishing build when it publishes that profile, else the fallen revision's own build), never under
  one no worker claims; with neither, the day is named. A retirement takes down what read the retired
  days the same way.

## C-038 A job is done when its sessions are; finish, day_done and session_done may arrive twice or late (2026-11-15)
Audit 2026-11-14 (core.md) 6 and 5. Amends C-025.
- **A job whose every session is done is DONE when its lease ends**, by expiry or by `fail`,
  whatever became of its worker's `finish`. Before, a lost `finish` left it QUEUED with no next
  session: the claim panicked on it, and, being the earliest job of its kind, it stopped every
  claim of that kind; a day block out of attempts in that state failed a NOT NULL check inside the
  claim's transaction, so every claim failed. `retry-failed` makes such a FAILED job DONE.
- **Calls a worker sends once are safe twice or late.** `finish` on a lease whose job is DONE
  answers with the job, as the first one did; `days/{date}/done` and a tape session's `done` for a
  session already done answer and change nothing; a publish sent twice was already answered
  (C-028). A late call on a lease that expired with work left is told the lease is gone (410), and
  the next claim redoes the day.
- **The sweep ends each expired lease and moves its job in one transaction of its own** (before:
  the service's sweeper ended every expired lease in one autocommitted statement and moved the jobs
  in others, so a restart between them left jobs LEASED under ended leases that nothing recovers).
  A lease that cannot be ended is reported and does not keep the others from ending. The claim
  sweeps first, outside its own transaction, and ignores what the sweep could not do (the sweeper
  reports it every half minute), so one bad job cannot block every claim; the claim also skips a
  job with no next session rather than read it as one.

## C-039 The ordered pass waits until its own day's block has moved past it (2026-11-15)
Audit 2026-11-14 (core.md) 7. Amends C-025's order and migration 0005's claim rule (migration 0014
replaces the view; 0005 is not edited). A day block publishes its day's base, then its day-local
revision, then says the day is done (C-031). The rule compared the blocks' next session with `<`,
so the pass of day T was claimable between T's base and T's day-local revision; the engine refuses
a day without the latter, and three quick refusals left the pass FAILED, holding up every later
pass. Now a pass waits while any unfinished block of its profile stands at or before its day
(`<=`). The view also leaves out a job with no session left (C-038), and a constraint keeps any job
from being queued without one; the migration first makes DONE the jobs a lost `finish` left that
way. An ordinary day: the pass of T starts after the block's `day_done` of T instead of possibly
after its base alone.

## C-040 One worker pod's failure never stops the others (2026-11-15)
Audit 2026-11-14 (core.md) 8. Each worker Job of `deploy/k8s/30-workers.yaml` ran several pods
under `backoffLimit: 0`: one pod exiting unsuccessfully failed the whole Job, and Kubernetes then
terminates its running pods ("Job termination and cleanup", kubernetes.io/docs/concepts/workloads/
controllers/job). It happened on 2026-11-12, and it defeats C-035 (a failed date is set aside, the
build goes on). Now every worker Job is `completionMode: Indexed` with `backoffLimitPerIndex: 1`
(Kubernetes "Backoff limit per index", GA in 1.33; the cluster runs 1.36): a failed pod is
replaced once and its index then given up, the other pods run on, and the Job is marked failed
only when all of them have finished. No Job-wide `backoffLimit` and no `maxFailedIndexes`, since
either, once exceeded, terminates the running pods. The job a failed pod held returns to core's
queue as before (its `fail`, or its lease expiring); the replacement pod claims whatever is
claimable. The KEDA ScaledJob for the build, not yet written, must keep this property (README).
Edited as files only; nothing was applied.

## C-041 The audit loop lives in the repository; the cut line for the build (2026-11-15)
The Codex audit loop (briefs, scopes, the runner, the fix rules) is in `tools/audit/`, with the
steps in its README. It had lived in a session's scratch directory and was nearly lost when WSL's
disk filled on 2026-11-15.
The engine is ready for the build when an audit of the candidate leaves no verified finding that
would put a wrong number in the database or that only a full rebuild could correct. Other verified
findings are listed and fixed after, by a scoped republish. This replaces "two consecutive clean
audits" (never an owner rule; every round so far has found something, partly in the code the
round before added). Each merged batch of fixes runs a real day before the next batch starts.
Order of authority: a published standard, then product intent, then the owner.
Reason: owner, 2026-11-15; rebuilds and republishes are a planned workload, and the build is the
correctness experiment.
Amended 2026-11-15 (owner): every verified finding is fixed, without asking, on either side of the
line; fixing and gating are separate. Only a finding above the line sends the candidate round
again before the build. The audits have done their job when their findings converge on low
meaning, which an auditor's report never being empty does not contradict. The owner and Claude
judge rounds g and h (fixes 8 and 9) converged: no defect in the audited changes, the rest
latent and unreached on real captures. Fix 10 (`pass-fx10`) is the last batch before the build;
its audit runs as usual and, with nothing above the line, its findings are fixed during or after
the build. The remaining gate is the candidate's real days.

## C-042 By hand, core takes a based revision only if it can check its base, or on the operator's word (2026-11-15)
Audit 2026-11-15 (fix round A, core.md) 1 and 9. Amends C-024 and C-037.
- **`vyreon-core publish` has no lease**, so C-037's check (a day the bundle read was published
  after the lease was granted) cannot run, and `bind_base` bound a bundle naming no `base_revision`
  to whatever base is published now. A history revision of T computed before an earlier day was
  replaced, or a revision computed on a replaced base, was published as it stood: a wrong number.
  Workers cannot reach this path. Now, by hand: a revision computed from a base that reads history
  is refused (the ordered pass publishes those), and one that reads its day only must name the
  base revision it read. A base needs neither.
- **`publish --vouch` is the operator's word** that the bundles were computed from what is
  published now; core then takes them as before and checks nothing more. One flag covers both
  refusals, not the history one alone as the audit proposed: `engine-store export` writes derived
  bundles that cannot name core's base revision (the store's ids are not core's), so a rule with
  no way round it would end publishing an exported day (C-024's exit test).
- **A bundle's gzip stream is read to its end**, where its CRC-32 and length are checked.
  `bundle.json` and `scalars.json` (the reader scalars `detail=headline` serves) carry no digest,
  and the reader stopped at the tar's end, before the trailer. A mismatch refuses the bundle
  before anything is committed (C-024: nothing is written until the reader reaches the end).

Note, 2026-11-15 (fix round C, corepublish.md). Two small corrections: the drain to the gzip
trailer is bounded at 1 MiB of uncompressed tail (`MAX_TRAILING_BYTES`; the engine's writer leaves
1,024 bytes) and a bundle with more is refused, since an unbounded tail was decompressed in full
while a publish waited; and `publish` reads its whole command line first, so `--vouch` counts
wherever it stands and a bad line publishes nothing. One thing is open and not changed here: a
worker's day-local bundle names no `base_revision`, so on the leased path it binds to whatever
base is published now, and a base of the same date published by hand between the worker's base and
its day-local bundle would leave values derived from the old base stored on the new one (the day
block's lease is not ended, as an ordered pass's is). Until that is decided, the operating rule:
during a build, `vyreon-core queue pause`, wait until no day block is leased (a pause stops new
claims, not a lease already held), then publish the base by hand, then resume. (Corrected the same
day after the audit of this note: pausing alone left a live lease free to publish.) The trailer
bound counts bytes after the tar's end-of-archive blocks.

## C-043 The inputs the provider restates are kept, in the database (owner, 2026-11-16)
Owner's ruling, 2026-11-16 ("do it before phase 1"): bulk raw inputs stay with Intrinio (option
chains, snapshots, tapes: tens of GB a day), but the small inputs the provider restates in place
are kept, because a past session's restated input cannot be fetched again as it was: the company
capture (filings, share reports, float, standardized and as-reported fundamentals, the
daily-metrics row), the macro capture and the carry capture (dividends, spot, rates). Uses: a
sensor computed again later on the inputs it was first computed from, consistent with the rest of
its day (the planned "compute just this sensor" route); restatements seen by comparing a later
fetch with the kept one; macro first prints. Engine D-306 is the worker's side.
- **Where: the database** (`core.input_capture`, migration 0016), by C-010's reasoning: one store,
  one backup (C-013, when backups start), and no storage key on any pod (C-016). Spaces would put
  a key in core's Secret and add a second store with its own retention and restore. The archives
  are larger than C-010's 256 KB line (the company capture about 4.2 MB gzipped), where file
  storage reads faster, but they are written once a day and read rarely. Size: measured on a
  cluster worker (2026-11-16) about 44 MB a day raw, 4.2 MB gzipped for the company capture, 0.8
  MB for the carry and 0.2 MB for the macro (27 KB packed on 2025-12-03); about 4.5 MB a day
  stored, about 5 GB for every session from 2022-05-27, beside about 150 MB a published day
  (C-024's exit test). Stored `STORAGE EXTERNAL`, as the tape caches: already compressed.
  Amends C-004 for the cluster: the company captures it names go to core, not to Spaces.
- **Key and versions.** A capture is (session, kind, identity), the identity being the SHA-256 of
  the capture's `manifest.json`, the digest the engine's receipts already bind. Written once: the
  same identity again is answered `new: false`; the same identity with other bytes is refused and
  the first kept; another identity for the same session and kind is kept beside the first, with
  `captured_at` (when the worker's capture wrote its manifest, as the worker states it; the
  provider's own retrieval clocks are in the manifest) and `stored_at`, never in its place. That is
  how a restatement becomes visible. A capture a worker could not keep is recorded with its reason
  (an absence), each time it is reported.
- **What core checks** (generic, `core_db::capture::check`): the archive is a gzip tar read to its
  end (CRC and length, as C-042), its first entry and only that is `manifest.json` and hashes to
  the identity, every entry is a file with a plain relative name, at most 64 MiB as sent (413
  above) and 512 MiB unpacked. Core never unpacks it to disk or reads its contents otherwise.
- **Who may write: a day block's lease**, for a session on or before the latest day its job has
  published (a base from its own build), so a day that was refused keeps nothing, and a day keeps
  what it read up to its own session (T−5's macro and carry with T's three).
- **Routes.** Worker API (lease token): `PUT /input-captures/{session}/{kind}/{identity}?captured_at=T`
  (the archive), `POST /input-captures/{session}/{kind}/absence {reason}`,
  `GET /input-captures/{session}` (every version and absence) and
  `GET /input-captures/{session}/{kind}/{identity}` (the archive as sent). Reader API with the
  `admin` scope, the same two reads under `/v1/input-captures/`: these are the provider's raw
  responses, not measurements, so a `read` key does not see them.
- **Deploying:** the core image (migration 0016 is applied by the Deployment's `migrate` init
  container) and the engine's worker image; no new secret, setting or service.

## C-046 A newest-first build runs each ordered pass once when its passes are scheduled whole (2026-11-16)
The question before the build (MILESTONES step 5, from a verifier): by C-037 each earlier day's
publication takes down every later day's history revisions and queues their passes again;
newest first over 402 sessions (2025-04-10 to 2026-11-13) that could be some 80,000 pass runs.
- **The mechanism as it is.** A publish of day D (its base or its day-local revision) supersedes
  every published history revision dated after D and queues again the pass of each such day that
  is DONE (`publish::rederive`); a pass running on such a day is stopped and queued again. A pass
  QUEUED or never run is left as it is: nothing of it is published. So a pass runs again only if
  it ran before an earlier day's publish. The claim (`core.claimable_job`, 0005 as replaced by
  0014) lets the pass of S run only when S's base is published, no earlier pass of the profile is
  unfinished and no unfinished day block stands at or before S. When every session's pass exists
  before the range's first publish, the earliest pass waits for the earliest day, which a
  newest-first build publishes last, and every later pass waits behind it: no pass runs before
  every earlier day of the range is published and its block past it, and each runs once, in date
  order, after the blocks. Scheduled after the blocks: the same.
- **Measured** with a pass worker that runs every claimable pass after every publish and every
  day done (a pass runs as early as the claim allows), the real calendar and the slice's bodies
  under each date; each wave of blocks is scheduled newest first, since the claim takes the
  earliest claimable block. Over the 402 sessions, blocks of 5, 8 nodes (run once): passes
  scheduled at the start **402 runs**, after the blocks **402**; with each wave's blocks (40
  sessions) **2,602**, every later pass running again after each earlier wave. With each block
  of 5 it would be 5·(1 + … + 80) + 402 = 16,602, day by day 402·403/2 = 81,003: quadratic only
  in that shape. The test (`tests/work.rs` `a_newest_first_build_runs_each_ordered_pass_once`,
  12 sessions to 2025-12-12 in blocks of 3): 12 at the start and 12 after the blocks on 2
  nodes, 3 + 6 + 9 + 12 = 30 with each block's passes.
- **Rule (operating):** a build schedules its ordered passes once, for its whole range, before
  its first day block publishes (or after its last), never with each tranche of blocks
  (`deploy/k8s/README.md`). The code then runs each pass once; nothing in it changes. Adding an
  earlier range later (phase 1b after the two-week sample, the deeper history after phase 1),
  its passes scheduled whole the same way, runs each later pass once more, which is right: their
  windows gain the earlier days. The mistake
  shows at once: each publish posts "the ordered pass derives N days again" (C-037).
- **Not enforced, and why:** core cannot tell a range scheduled whole from one scheduled in
  pieces; a refusal to schedule passes before passes that have run would also refuse the two
  legitimate cases above, so it would need an override, and the notice already names the error
  on the first publish.
- **Amended 2026-11-22 (C-062):** the property rests on a day whose block is not scheduled yet holding
  the later passes; C-062 keeps that (with only published and pending days holding, AtStart measured 18
  runs, not 12). A whole-range schedule after an earlier publish no longer meets "overlaps unfinished":
  it keeps the passes a publish queued under its build.

## C-049 A failed attempt leaves its evidence in core before the worker exits (owner-approved process addition, 2026-11-16)
Twice on 2026-11-16 a refused day's decisive error was lost when its pod exited: it was in the
day's fill log, which no report carried (`fail` sends the last 64 KiB of the day run's logs).
Engine D-351 is the worker's side.
- **Where: the database** (`core.job_evidence`, migration 0017), as C-043's captures: one store, no
  new secret or service; the document is stored as sent (`STORAGE EXTERNAL`, already gzipped).
  One record per lease, that is per attempt: job, attempt (the lease's place among the job's
  leases: it keeps counting after `retry-failed`, which sets `core.job.attempts` back to 0), kind,
  the session the attempt stopped on (NULL before its first), the job's sessions then, build,
  worker, stage, stop message, the input plan's refusing entries (jsonb) and the document. Written
  once: the same lease again is answered `new: false` and the first kept. The lease's own
  `failed_stage`, `failure` and `failure_log` stay as they are.
- **The document:** a gzip whose text is one JSON line (`VYREON-JOB-EVIDENCE@1`: stage, message,
  session, refusals) and the log excerpt after it (D-351: the last 4 MiB of the fill log and 1 MiB
  of each other log, and every earlier line naming an error, whole). At most 16 MiB as sent (413
  above), 64 MiB unpacked, read to its end (CRC and length, as C-042).
- **Secrets.** The worker redacts before sending (it alone can read the literal secrets: the
  Intrinio key, the workers' token, the lease token, a connection string). Core then refuses
  (422, nothing stored) a document in which a credential pattern survives
  (`core_db::evidence::unredacted`, the same list the engine redacts: `api_key=`, `apikey=`,
  `token=`, `password=`, `x-amz-signature=`, `x-amz-credential=`, `signature=`, `secret=` without
  regard to case, bearer tokens, a password in a URL, a Discord webhook's token), and the worker
  sends the account alone. A gap in the worker's redaction is then a refusal, never a stored
  secret; a key in a form no pattern names is caught only by the worker's literal match.
- **Who may write: any lease the token names, live or ended**, for a session of its job: a worker
  whose lease was lost or cancelled still says why it stopped. The token is the same secret as for
  every lease call (C-016). Route: `PUT /worker/v1/evidence` (body: the document).
- **Reading:** `vyreon-core evidence list [<job>]` (newest first, one line each) and
  `vyreon-core evidence show <job> [--attempt N]` (the latest attempt by default: the record,
  the message, the refusals and the excerpt, checked against its stored digest). No reader-API
  route: it is for the operator.
- **Ordinary day:** nothing changes; nothing is written unless an attempt fails, is refused or
  loses its lease.
- **Deploying:** the core image (migration 0017, applied by the `migrate` init container) and the
  engine's worker image; no new secret, setting or service.

- **Amended 2026-11-20 (audit 2026-11-20-pass1-round-cc, core.md, triage c.md, 11): no credential pattern is kept from a failure.** The
  evidence endpoint refused a document carrying an unredacted credential, but a lease's `fail`
  stored its stage, message and log as sent, logged the message in the requeue and pause notices,
  and `pause` kept any reason as given; `vyreon-core log` and `jobs` print them. Now each passes
  through `work::scrubbed` (`evidence::unredacted`'s patterns): withheld whole, "(not kept: it
  carried a credential pattern, an unredacted api_key=)", never cut around. The worker's own
  redaction stays the first line. Ordinary day: no change. Test:
  `core-db/tests/work.rs::a_failure_message_with_a_credential_is_never_kept`.

## C-050 The owner's channel carries problems, a daily verdict and a weekly check (owner-approved design, 2026-11-17)
The owner: "I want to open it and immediately know if i gotta go look at it or its running ok." The
droplet's alerts failed at that: normal states raised as alarms ("provider not published yet"), 64
tickers per alert, the same stop re-alerted every 12 hours for days, "all well" while nothing had
published for a week. Migration 0018; `crates/core-db/src/watch.rs`.
- **Problems, not events.** `core.problem` holds one row per problem: kind, a stable key, opened,
  a one-line summary in plain words, the command that shows more, resolved. A partial unique index
  keeps a (kind, key) from being open twice. The service's watch runs once a minute and finds
  every problem from core's own rows (state, not events), so a restart, a missed minute or a second
  service never alerts twice: an alert post when a problem opens, one "Resolved" post when it
  clears, nothing in between. The problem, its post and its resolution are one transaction (C-027's
  outbox). Every other notice is now only logged (`core.notice.post` false; `vyreon-core log`):
  blocks done, every scheduled job done, builds admitted or withdrawn, the queue paused or resumed,
  a day set aside, a republish's re-derivation. Notices written before 0018 stay as the log.
- **The kinds (v1), from what core holds:**
  (a) `SESSION_LATE`: each session from `VYREON_CORE_DEADLINES_FROM` must have its profile's base
  revision PUBLISHED by 10:00 America/Edmonton on the next calendar day (Friday's is due Saturday;
  a session the calendar lacks has no deadline). Unset, no deadline is checked and the digest says
  so: the backfill's historical sessions never alert. `REPORT_AT_RISK`: the week's last session
  (Friday, or Thursday before a Friday holiday) still missing at Saturday 12:00, raised only before
  that week's Sunday is over, open until it publishes.
  (b) `QUEUE_PAUSED`, with `core.queue_control`'s reason (keyed by when it paused).
  (c) `JOB_FAILED`: a job out of attempts, with its latest evidence's stop message (C-049; else its
  lease's failure) and `vyreon-core evidence show <job>`; it clears when retried or cancelled.
  (d) `PROVIDER_AUTH`: an evidence record of the last 7 days whose stop message or refusals carry
  the engine's provider transport error `HttpStatus(401)` or `HttpStatus(403)` (h2-engine
  `transport.rs`, the client every Intrinio request goes through) with nothing published or done
  since. `PROVIDER_ERRORS`: provider errors (`HttpStatus(429)` or 5xx) on **more than 2 attempts in
  30 minutes** (several at once look like the provider, not a day; the same reasoning as C-035's
  3); it clears after 2 hours without one. Only the decisive text is read, never the log excerpt,
  where a good attempt's retried requests also show. A 401 in a form other than the engine's
  transport error is not recognised.
  (e) `DATABASE_FULL`: `pg_database_size` above 80% of `VYREON_CORE_VOLUME_GIB` (clears below 78%).
  It is the database's size, not the volume's use (WAL and other files are on it too).
  Also: `CALENDAR_END` (the calendar within 45 days of its end, C-014f; was a weekly notice) and
  `NOT_DERIVED` (a republish left days no job derives again, C-037; opened by the publish, open
  until each day has its job).
  Not alerts: a session not yet published before its deadline, an attempt retried that later
  succeeds, a provider absence stated by the engine or a worker, a build admitted, a block done.
- **The digest, 09:00 America/Edmonton, always sent** (the heartbeat; once a day by its key). First
  line the verdict: `🟢 Running fine` (nothing open, nothing handled), `🟡 Running; handled: …`
  (provider gaps recorded or attempts retried in the last 24 hours, nothing open), `🔴 Needs you:
  <the oldest open problem>`. Then: the latest session stored, the share of its measurements with a
  value and the typical share (median of the 20 published sessions before it), its engine faults;
  sessions published in the last 24 hours; provider gaps recorded in the last 24 hours (tape and
  input-capture absences, and slots withheld whole for the provider, as sessions, never tickers);
  the work queue by kind; during a backfill, sessions done of total and an estimate from the last
  24 hours' rate; the database's size; "Open problems (n):" one line each with its age and command.
  Cut to 1,900 characters (Discord's limit is 2,000): the problems that do not fit are counted, with
  `vyreon-core problems`.
- **What "has a value" means, without science:** the engine's own whole-slot convention (R7.1,
  `exports::hold_final`): a slot withheld whole has the result id `<measurement>/<object>/<date>/
  engine-fault`; it is an engine fault when its body states `ENGINE_FAULT` or
  `PARENT_ENGINE_FAULT`, else a provider absence. Counted once per published revision
  (`core.revision_tally`). A derived record withheld for a dependency is not withheld whole by that
  convention, so it counts as a slot with a value; its fault is still counted.
- **The weekly check, Saturday 09:00:** the week's sessions, each published or not with its share
  and engine faults, and a verdict for Sunday's report (sessions before the first deadline are not
  judged). The week's unusual-reading flag count is left out: the flag line is calibrated by the
  engine's science (D-069), and core does not compute it. Reporter's dry run is a placeholder line.
- **v2 (seam in `watch.rs`):** spend against the budget (needs a DigitalOcean billing-read token)
  and idle worker nodes (needs Kubernetes read access): each is one more source of problems.
  *Amended 2026-11-22 (C-065):* neither is built; spend stays the operator's (no cloud token in
  core), idle nodes the autoscaler's. Two kinds added from core's rows: `STALLED` and `CLAIMS_EMPTY`.
  A second, optional channel carries progress (C-065); this channel is unchanged.
- **Deploying:** migration 0018; `deploy/k8s/20-core.yaml` mounts Secret `vyreon-core-webhook`
  (key `webhook`) read-only and sets `VYREON_CORE_WEBHOOK_FILE`; absent, the posts wait unsent. The
  watch runs either way. The channel starts clean by itself: every notice written before 0018 is
  log, never posted. Posts queued while the webhook was off (or any backlog) are cleared before it
  is switched on with `vyreon-core notices mark-sent`, or in SQL:
  `UPDATE core.notice SET sent_at = now(), last_error = 'marked sent without posting (C-050)' WHERE post AND sent_at IS NULL;`
  Times are the owner's (Mountain Time), computed by PostgreSQL's zone rules.
- **Amended 2026-11-17 (audit round v, coreops 2, 4, 6, 7, 8; migration 0021).**
  - *The watch and the sender are separate tasks* (`notices::spawn_watch`, once a minute;
    `notices::spawn_sender`, every 15 s, only with a webhook). They shared one loop, so a backlog
    of posts (20 a pass, up to 20 s each) delayed the watch, which also queues the daily runs
    (C-051), by tens of minutes.
  - *Delivery is claimed (0021, `core.notice.sending_since`).* The sender claims the oldest
    unsent post under a row lock before posting it (`notice::claim_next`); a post another sender
    holds stops this one, so two services never post the same notice and none overtakes another;
    `sent` is recorded under the claim. A claim lapses after `CLAIM_SECONDS` (120 s, longer than a
    post's 20 s timeout plus a rate limit's 30 s wait), and the post is sent again. **Residual
    (at least once):** a process stopped between Discord accepting a post and core recording it
    posts it once more after 120 s; the window is that one round trip. Discord's Execute Webhook
    (`POST /webhooks/{id}/{token}`, https://discord.com/developers/docs/resources/webhook#execute-webhook)
    lists no idempotency key; the `nonce` with `enforce_nonce` of Create Message
    (https://discord.com/developers/docs/resources/message#create-message) needs a bot token,
    which core does not hold (read from the documentation as known; not re-read online this round).
    The earlier claim "a second service never alerts twice" held for opening problems, not for
    delivery; it now holds for both, but for that window.
  - *`NOT_DERIVED` resolves only when each day's revision of its kind (history, or day-local) is
    published again, or a QUEUED or LEASED job will derive it.* A job created after the problem
    counted whatever its state, so a cancelled repair job resolved it.
  - *The weekly check reads the open problems and the history pass.* Any open problem makes it
    🔴 ("Sunday's report is not cleared while a problem is open"); a session past its deadline
    with its base but without its history pass (a published derived revision, not day-local) makes
    it 🟡; 🟢 only with every watched session's base and history pass published or due. Each
    published session's line says whether its history pass is published. During the backfill
    (C-051: T's history sensors follow the backfill) the check is therefore 🟡, which is true.
  - *The digest and the weekly check are composed and queued in one transaction holding the
    problems' advisory lock*, which every problem opening (`open_one`, including a publish's
    `NOT_DERIVED`) now takes too: a post saying what is open is never queued while a problem is
    opening, so a green digest never follows a red alert of a problem still open. A publish that
    opens a problem waits for a digest being composed (a second at most), and the reverse.
  - Ordinary day: nothing posted changes but the weekly check's lines (" · history pass
    published") and its first line when a history pass is missing or a problem is open.
- **Amended 2026-11-17 (audit round w, 4, 6, 8, 9, 11, 12, 13, 16; C-053).** Round w found most
  defects in round v's own machinery; the fixes simplify where one core (C-053) allows.
  - *One sender, no claim lease (11; C-053).* Two senders cannot exist, so the row lock and the
    claim token are gone (`notice::next`, `sent`, `not_sent`, `unconfirmed`). `sending_since`
    (0021) now marks a send whose outcome is not known yet: a restart between a send and its
    record, or an answer lost after the request went, waits `UNCONFIRMED_SECONDS` (120 s) before
    the post goes again, never at once (11); a refused connection or an error status goes again at
    the next send.
  - *Delivered means Discord returned the saved message (6).* Posts are sent with `?wait=true`:
    Discord's Execute Webhook then "waits for server confirmation of message send before
    response, and returns the created message body", while with the default `false` "a message
    that is not saved does not return an error"
    (https://docs.discord.com/developers/resources/webhook#execute-webhook, read 2026-11-17). A
    2xx without a message (`id`) is an unknown outcome (above). **Residual (at least once):** a
    message Discord saved whose answer is lost is posted once more after 120 s; Execute Webhook
    takes no idempotency key.
  - *The digest is composed outside the problems' lock (4).* It counts measurement bodies (the
    tallies), which could hold the lock while a publish opening `NOT_DERIVED` waited behind it with
    the publish lock held. Now the post is composed with no lock; the lock is taken only to read
    the open problems again and queue the post if they are the ones it was composed from (by id);
    if a problem opened or resolved meanwhile, nothing is queued and the next minute composes it
    again. Round v's guarantee holds (no green digest after the alert of a problem still open).
  - *No post after a failed check (13).* The minute's digest and weekly check are composed only
    after that minute's check succeeded, never from a list the check could not bring up to date.
  - *The weekly headline agrees with its lines (12).* A session is complete only with its base and
    history pass published; one not complete before its deadline is "due later" (its line: "history
    pass not published yet, due by …"); any open problem is 🔴 whatever the deadlines, before the
    "no deadline yet" and "no session" lines.
  - *`NOT_DERIVED` resolves only when each of its days has a revision of its kind published again
    after it opened (8, 9).* A queued or leased job no longer resolves it: a block may be past the
    day already (it resumes at its next session), and a repair job cancelled after the problem
    resolved left it hidden. The problem now reads "open until each day is derived again".
  - *16 (an older tick resolving `ARCHIVE_MISSING`) needs two services' ticks: answered by C-053;*
    one service runs one watch tick at a time.
  - Ordinary day: posts are the same; the weekly first line on Saturday with Friday's history pass
    still due reads "🟢 … on time; 4 of 5 sessions published with their history pass, 1 due later".

- **Amended 2026-11-17 (audit round x, 11): a failed queueing is a problem before the digest.**
  The tick queues the daily runs (C-051) before it checks, and a queueing error (the store's
  partitions or a job insert refused, the build admitted) was only returned after the minute's
  digest, which could say 🟢 while the due session had no jobs. Now the check finds it from
  core's rows: a session due (`daily::due`) and not recorded as queued is `DAILY_STOPPED` ("Daily
  runs stopped: a session due is not queued (the oldest …): queueing failed, the service's log says
  why"), the same kind and key as a build that cannot work (whose summary is kept when both hold),
  so the digest composed after it is 🔴; it resolves once the session is queued. A failure that
  clears the next minute is one alert and one "Resolved". No new machinery: the state was already
  in `core.daily_session`. Ordinary day: no change (queueing succeeds, nothing is due unqueued at
  the check). Test: `core-db/tests/daily.rs::a_failed_queueing_is_a_problem_before_the_digest`.
- **Amended (audit round x 2, 7, 12, 19, 2026-11-18).** Each the simplest fix; no new machinery.
  - *A cancelled repair pass opens `NOT_DERIVED` (2).* A republish queues the finished pass of a
    day whose history fell, so no problem opens; cancelling that pass left the history silently
    absent. `work::cancel` now opens `NOT_DERIVED` ("Cancelling their ordered pass left N days …")
    in its transaction for each ordered pass it cancels whose day has a published base, no history
    revision of the profile published and no other pass to come; it resolves as before. Not
    reopened: a problem round v resolved falsely before migration 0023 (none known on the cluster).
  - *The digest's tallies are one statement (7):* the published revisions, their kept counts and
    the ones counted for the first time come from one snapshot (the new counts are kept by the same
    statement), so a revision replaced between two reads can no longer make a "no measurements,
    0 engine faults" line.
  - *A 5xx is an unknown outcome (12).* A gateway's 502/503/504 can come after Discord saved the
    post (RFC 9110, 15.6), so it keeps `sending_since` and waits the 120 s window like a lost
    answer; only a 4xx (a definite refusal, 429 included) or a refused connection goes again at once.
  - *One `wait=true` (19).* Any `wait` parameter in the configured webhook URL is removed before
    `wait=true` is added (`notices::waiting_url`); the URL is never printed.
  - Ordinary day: unchanged. Tests: `core-db/tests/publish.rs::a_cancelled_repair_pass_leaves_its_day_a_problem`,
    `core-db/tests/watch.rs::the_digest_leads_with_its_verdict` (tallies), `core-api/tests/notices.rs::a_gateway_timeout_waits_the_unknown_outcome_window`,
    `core-api` unit `the_webhook_url_carries_one_wait_true`.

- **Amended 2026-11-20 (the live digest of 10:00 MT, 2026-11-20: a false 🔴 and stale lines).**
  - *An open problem says what holds now.* Its summary (and command) was written once, when it
    opened, so the digest showed "did not run on 1 published day (1 crashed), the oldest
    2026-11-03" 25 h after that day was published again and checked, and "1982 comparisons
    failed" after a later day became the disagreement. Each minute's check now rewrites an open
    problem's summary and command when what it finds differs (`Change::restated`), posting
    nothing (one alert, one "Resolved", nothing in between, as before); it still resolves when
    its condition clears, and the "Resolved" post carries the latest text. "Open N h" stays the
    age of the problem (kind and key) continuously open, which may be older than the day it now
    names.
  - *"(and 1 more problem)".* The verdict's "(and 1 more)" after a summary naming days read as a
    further day; it counts problems and now says so (the weekly check's first line too).
  - *The backfill's estimate is measured on the running blocks' own days.* It was the remaining
    sessions times 24 h over the sessions published in the last 24 hours, so one day published by
    a block that had run six hours (job 1420, 2026-10-28) gave 48 h: "Sun 09:26". Now
    (`watch::pace`): a day after a block's first takes from the previous publication under the
    block's live lease to its own (the whole cycle: compute, reference check, the next download
    overlapping); a block's first day, from the lease to its publication, includes the block's
    download and is used only when no later day has published (stated: "a block's first day, with
    its download"); the median of those. Each running block finishes its remaining sessions after
    its last publication, never before now plus the sessions after the one computing; with
    sessions waiting in blocks not yet claimed, the whole remainder at the running blocks'
    combined pace ("with N blocks running"). Nothing published yet under a running lease:
    "finish unknown until a running block publishes a day"; none running: "no block running, so
    no estimate". On the recorded times: job 1420's first day took 6.18 h, so 2026-10-30 about
    Fri 20:41 MT; job 1383's second day took 4.43 h, which put 2026-11-04 at 08:47Z, 28 minutes
    before it published (09:15Z).
  - *🟡 also names what is not fully judged* (C-054 amended 2026-11-20): "🟡 Running; handled: …;
    not fully judged: reference checks of N published days".
  - Ordinary day: the backfill line's wording ("about 4.4 h a day · expected to finish about …");
    "(and N more problems)"; an open problem's text follows its counts. Tests:
    `core-db/tests/refcheck.rs::an_open_problem_says_what_holds_now_and_resolves_when_it_no_longer_holds`
    (the cluster's two problems as the earlier core stored them),
    `core-db/tests/watch.rs::a_last_failure_and_a_provider_burst_are_problems_from_the_evidence`,
    `watch::tests::the_backfill_finish_is_measured_on_the_running_blocks_days`,
    `watch::tests::the_verdict_says_first_whether_to_look`.

## C-051 Daily runs: core queues each session the morning after; a CronJob starts the worker; the pool scales to zero (owner-approved goal, 2026-11-17)
Goal (owner): from the day the system is declared ready, each new session is computed and
published with nobody starting anything; nodes exist only while there is work. Migration 0019;
`crates/core-db/src/daily.rs`; `deploy/k8s/40-daily.yaml`; runbook in `deploy/k8s/README.md`.
- **When a session's inputs are ready: 07:30 New York on the calendar day after T.** Evidence:
  (1) the closing option snapshot (engine `close_quotes::admit`, D-072: taken 15 to 2 minutes
  before the close) was not listed at 21:00 ET on T: the droplet's 02:00 UTC captures of
  2026-11-10, 11-11 and 11-12 (sessions 11-09 to 11-11) each got T−1's snapshot ("snapshot at <T−1> 21:05Z, not 15 to 2
  minutes before the close"), which is why engine e8aad4e0 left the newest session to the morning
  run; (2) the next 12:00 UTC (07:00 EST) runs, 2026-11-10 to 11-12, captured every input of those
  sessions ("still missing: nothing"; from 11-13 the evening run no longer takes T, and the
  morning run's only remainder is the daily bar's re-capture, planned before its first capture in
  the same run); (3) Intrinio: "OPRA finalizes open interest after 12:00 AM, EST.
  Intrinio pushes that out starting at 4:00 AM EST" (FAQ, engine D-026); EOD stock prices around
  17:00 ET, adjusted around 19:00, "if all of the prices are not present at 7pm ... again around
  9pm" (FAQ); (4) the engine takes T's daily bars as settled only when captured on a UTC day after
  T (`acquire::daily_settled`, B5), so nothing before 00:00 UTC on T+1; (5) replay files close at
  23:31 UTC (2026-11-04 reading). Last observed-ready point 07:00 ET; 30 minutes' margin. Only
  winter mornings were observed: summer's 07:30 EDT is one hour earlier in UTC than any observed
  run (to watch on the first summer mornings; the setting to move is `daily::READY_AT`).
  The cohort prints (EXQ01) are kept by the provider for five sessions: the morning after is
  inside that.
- **What is queued:** for each session from `VYREON_CORE_DAILY_FROM`, for
  `VYREON_CORE_DAILY_BUILD` (both or neither), one TAPE, one DAY_BLOCK and one ORDERED_PASS, not
  only the day block: without its tape job T's tape cache never reaches core and every later day
  would download T's tapes again (a day fetches 252 sessions' caches, D-310); without the pass the
  history-reading sensors (the paid issue's unusual readings) are never computed. A kind already
  covered by a job not cancelled is skipped; a session already published gets nothing;
  `core.daily_session` records the session in the same transaction, so it is never queued twice
  (a cancelled daily job stays cancelled). The service does it once a minute in the watch's tick;
  `vyreon-core daily [queue]` shows (or does) it by hand. A build not registered, not admitted or
  withdrawn queues nothing and is the problem `DAILY_STOPPED` until it can.
- **Daily jobs first (`core.job.priority`, 1 for a daily run):** the claim took the earliest
  session, so during the backfill a daily session would wait behind every older block, past its
  perishable prints' five sessions. The claim now orders by priority, then session. Two waits
  remain by the existing rules and are not changed here: a day block waits for every unfinished
  tape job up to its session (C-025: so the backfill's current tranche of tapes), and the ordered
  pass of T waits for every earlier pass and block (C-039: history order), so during the backfill
  T's base publishes on time and its history-reading sensors follow the backfill.
- **Deadline (C-050) consistent with readiness:** `VYREON_CORE_DEADLINE_HOUR`, default **20:00 MT**
  the next calendar day (was a fixed 10:00, which falls before a day queued at 05:30 MT could
  finish: one day measured 5 h 50 min from an empty disk on the cluster). 13 h 30 min (New
  York's winter, Alberta on UTC−6) to 14 h 30 min after the session is queued: the tape job and
  two attempts fit before a late session is alerted (C-050: a retried attempt that succeeds is not
  an alert). Sunday's report at risk moves with it (Saturday, deadline + 2 h, 22:00 MT). The
  deadlines start at `VYREON_CORE_DAILY_FROM` unless `VYREON_CORE_DEADLINES_FROM` is set. The
  Saturday 09:00 check now counts a session whose deadline is still ahead (Friday's) as due, not
  missing: it read every Friday as missing.
- **The cluster:** CronJob `daily`, 07:45 New York, Tuesday to Saturday, `concurrencyPolicy:
  Forbid`, Indexed, `completions: 3`, `parallelism: 1`, `backoffLimitPerIndex: 1`, 23 h
  `activeDeadlineSeconds`. One pod runs tape, day block and ordered pass in order (two init
  containers and the main one, each its own empty home and only the keys it reads). Parallelism
  cannot follow the queue without KEDA (README, "After this run"); a run takes up to three queued
  sessions one after another, and a longer catch-up is the existing Jobs by hand. Every worker pod
  (the CronJob's and the three Jobs of `30-workers.yaml`) carries
  `cluster-autoscaler.kubernetes.io/safe-to-evict: "false"`.
- **The pool:** `day` autoscaled with min 0 (the owner applies it; README). DigitalOcean's
  autoscaler page supports zero; its doctl `node-pool create` reference says it does not; the
  API's answer settles it. If 0 is refused, the smallest alternative is min 1 (one idle node,
  about $120 a month) or the pool created and deleted around each run as today.
- **Ordinary day:** about one worker node for 6 to 7 hours a session (about $1.10; the owner's
  spend).
- **Amended 2026-11-17 (audit round v, coreops 9): a worker node only when there is work.** The
  CronJob ran its worker pods on schedule whatever core held, so every empty morning (the Saturday
  after Good Friday; a session done by hand) brought up a worker node. Now CronJob `daily` (07:45
  New York, Tuesday to Saturday) runs a gate on the core node (the core image, no worker
  toleration): `vyreon-core daily start-worker` counts the daily jobs waiting
  (`daily::waiting`: priority 1, QUEUED, build admitted and not withdrawn, queue not paused) and,
  only when there is one and no Job labelled `work=daily` is unfinished, creates the worker Job
  from the template of the suspended CronJob `daily-worker` (as `kubectl create job --from`
  does: the template's spec, labels and annotations, `cronjob.kubernetes.io/instantiate: manual`;
  `ttlSecondsAfterFinished` a week, since a suspended CronJob's history limits do not apply).
  RBAC (`40-daily.yaml`, README "Daily runs"): ServiceAccount, Role and RoleBinding `daily-gate`
  in `vyreon` only: `get` on CronJob `daily-worker`, `list` and `create` on Jobs. The gate reads
  core's database with core's login. Ordinary day: the same worker run, started by the gate's
  pod (seconds on the core node) instead of directly; an empty morning starts nothing. Not
  verified: the Kubernetes API itself (the tests run the gate against a local stand-in) and the
  Role on the cluster; the first morning is the check (`kubectl -n vyreon logs job/<daily-…>`).
- **Amended 2026-11-17 (the owner; audit round w, 2, 5, 10, 14, 15): the gate is retired.** Round
  w found five defects in it (a Role able to create any Job in the namespace and the database
  owner's password for a count; no pull secret on its account; yesterday's finishing Job taking
  today's only start; a count that disagreed with what a worker can claim; two gates able to start
  two Jobs). The owner's decision: CronJob `daily` starts the worker Job directly again, as before
  round v (`40-daily.yaml`: the worker image, the `default` service account and, named in the pod,
  the `regcred` pull secret as the other worker Jobs; `safe-to-evict: "false"`; `completions: 3`,
  `activeDeadlineSeconds` 23 h; `concurrencyPolicy: Forbid`). `vyreon-core daily start-worker`,
  `core_api::gate`, `daily::waiting`, the ServiceAccount, Role and RoleBinding `daily-gate` and
  the suspended CronJob `daily-worker` are removed. **Accepted cost:** on a weekday morning with
  nothing queued (the morning after an exchange holiday) a node starts, the three containers find
  nothing to claim and exit in about a minute, and the autoscaler removes the node: at most about
  $0.17 a time, about nine times a year. What remains of each finding: 2, 5, 14 have no subject; 10
  (a run still going at 07:45): `Forbid` skips that start and counts it missed, and "a new Job can
  be created once the previous Job completes" within `startingDeadlineSeconds` (6 h)
  (https://kubernetes.io/docs/concepts/workloads/controllers/cron-jobs/, read 2026-11-17), so the
  session is started when the earlier run ends, not the next morning; 15: `Forbid` keeps
  scheduled runs from overlapping; Kubernetes states a CronJob may on rare occasions create two
  Jobs ("Jobs that you define should be idempotent", same page), and the worker is (core's leases:
  the second pod finds nothing or the next job), at the cost of a second node for minutes; a Job
  made by hand (`kubectl create job --from=cronjob/daily`) is not held back by `Forbid` (README).

- **Amended 2026-11-17 (audit round x, 6, 13): the daily run takes only daily work, and waits a
  little for it.** (13) During the backfill a daily pod with no daily job left claimed the
  backfill's earliest work of its kind (a multi-day block), held a node for hours and could be
  killed at its 23 h deadline, using an attempt. Now each container of CronJob `daily` sets
  `VYREON_WORKER_DAILY` and the worker claims with `daily: true` (`POST /worker/v1/claims`,
  `work::claim_as`): only a job of priority 1. The backfill's workers claim as before (daily jobs
  first, then any). (6) A watch delayed past 07:45 (core restarting, a stalled tick) let all three
  pods find nothing and succeed; the session queued a minute later waited for the next scheduled
  start (Saturday's: Tuesday). Now the run's first pod's tape container (`JOB_COMPLETION_INDEX`
  0), finding nothing (or core unreachable), asks again every minute for up to 30 minutes
  (`VYREON_WORKER_DAILY: "30"`); the queue inserts a session's three kinds in one transaction, so
  the day block and the pass follow it at once. The other pods and containers ask once (`"0"`),
  so an ordinary morning costs nothing more. **Cost:** a morning with nothing queued (after an
  exchange holiday) now holds the node about 30 minutes, about $0.25 instead of $0.17, about nine
  times a year. A queue later than 08:15 New York still waits for the next start (C-050's
  deadline alerts it). Engine side: D-360 amended (round x). Ordinary day: the same run; its
  claims carry `daily: true`. Tests: `core-db/tests/daily.rs`,
  `work_queued_or_published_by_hand_is_not_queued_again` (a daily-only claim takes the daily tape and then nothing, while the backfill's
  tapes remain), engine `core_client::tests::a_daily_worker_waits_a_bounded_time_for_its_job`.

- **Amended 2026-11-20:** a daily session's day block is counted in the digest's backfill line
  with the others, and its estimate is now the measured pace of C-050 (amended 2026-11-20), not
  the last 24 hours' count, so a lone daily block reads "finish unknown until a running block
  publishes a day" until its first day publishes.
## C-052 The cluster archives the perishable inputs to Spaces through upload URLs core signs (owner-approved design, 2026-11-17)
The owner (2026-11-17): workers stay stateless and hold no storage credential; core alone holds the
Spaces key and hands a worker a pre-signed upload URL for one named object, valid minutes; the
worker uploads straight to the bucket and reports it; core records what is kept per session. So
the droplet's nightly archive (`deploy/droplet/archive-perishables.sh`) can retire. Engine D-360
is the worker's side. Migration 0020; `crates/core-db/src/archive.rs`.
- **What:** per published day and category, the directory the day read, packed by the worker as
  one tar.zst (`zstd -10`, the droplet's level; entries `<T>/<path>` as the droplet lays them out,
  byte order, mode 0644, mtime 0, so the same files pack to the same bytes). Categories (C-004):
  `exq01-events` (the cohort prints, kept by the provider about five sessions) and `act01-auto`
  (the ACT01 interval pulls). **Not the company capture**, the droplet's third: C-043 already keeps
  it in core's database, whole (D-306 packs the same directory); a second copy in Spaces is the
  second store C-043 declined. Adding it is one line in each side's category list.
- **Key and versions:** `perishables/<category>/<session>/<sha256>.tar.zst` in the bucket
  (`droplet-capture/` stays the droplet's). Content-addressed: the same archive again is answered
  `kept`, with no URL; another archive of the same session and category is another object beside
  the first, never in its place; a KEPT object is never issued a URL again, so nothing kept is
  ever overwritten. The droplet's freeze: once a version is KEPT and the session is more than 14
  calendar days old (`FREEZE_DAYS`), another version is answered `frozen` (nothing sent): a late
  re-run, after the provider has dropped the prints, never adds a shrunken copy. Nothing is ever
  deleted by core.
- **The URL:** AWS Signature Version 4 in the query string (path-style `<endpoint>/<bucket>/<key>`),
  which Spaces accepts (https://docs.digitalocean.com/reference/api/spaces/, "Authentication"; the
  signing is AWS's, https://docs.aws.amazon.com/AmazonS3/latest/API/sigv4-query-string-auth.html),
  valid **600 s** from the database's clock, signing `Content-Length`, `Content-MD5` and
  `x-amz-meta-sha256`: the store refuses a body of another length or MD5 (S3's `BadDigest`), any
  other header value breaks the signature, and the SHA-256 travels with the object. **Signer:**
  the maintained crate `rusty-s3` 0.11.0 (sans-IO, made for pre-signed URLs on S3-compatible
  stores; default features off, `rustcrypto` on: it adds only `jiff`, `url`, `percent-encoding`,
  `zeroize` and the RustCrypto `hmac`/`sha2` already in the lock), not a signer of our own (the
  coordinator's ruling, 2026-11-17: proven infrastructure first; a hand-written signer was replaced
  before merge). Its action headers are signed, so the three headers above are in
  `X-Amz-SignedHeaders`; `UrlStyle::Path`. Its output reproduces AWS's published pre-signed
  example exactly (the unit test pins its signature, aeeed9bb…); `aws-sigv4` was the fallback.
- **Kept means read back:** on `done` core signs a HEAD (60 s) and keeps the object only if its
  size, its ETag (the MD5 of a single-part upload) and its `x-amz-meta-sha256` are those
  requested; otherwise FAILED with what it found. A worker's own failure is recorded with its
  reason. Core cannot reach the bucket: 503, the worker sends `done` again.
- **Secrets:** the key is read from two files (Secret `vyreon-core-spaces`, mounted read-only),
  never printed (`Spaces`' `Debug` hides it). The URL is a credential: never stored (only when it
  expires), never in a log or an error (core's HEAD errors are taken without their URL); a reason
  the worker reports is kept only if no credential pattern of C-049's list is in it (else
  "(the reason is not kept: …)"); the worker redacts it first (D-360).
- **Who may ask:** a day block's live lease, for a session its job has published (base, own
  build); `done` only for an archive its own job requested.
- **Routes:** `POST /worker/v1/archives {category, session, bytes, sha256, md5}` → `{state: off |
  kept | frozen | upload, archive_id, key, url, headers, expires_seconds}`;
  `POST /worker/v1/archives/{id}/done {failed: null | why}` → `{kept, why}`. CLI:
  `vyreon-core archive list [<date>]` (each object: state, size, key, job, worker; then what is
  missing).
- **Missing (C-050's digest):** a (session, category) with nothing KEPT that was requested, or, from
  `VYREON_CORE_ARCHIVE_FROM` (default the daily runs' first session), of a published day, an hour
  or more after the request or the publication. The digest always carries `Perishable archive: N
  missing (the oldest …)` while the archive is on; `ARCHIVE_MISSING` is a problem only past
  `VYREON_CORE_ARCHIVE_ALERT_DAYS` (unset: never). Backfilled days before the archive's first
  session are not expected (their prints were gone before they were computed).
- **Settings, all five or none (off by default):** `VYREON_CORE_SPACES_ENDPOINT`
  (`https://nyc3.digitaloceanspaces.com`), `_REGION` (`nyc3`), `_BUCKET` (`vyreon-data`),
  `_KEY_ID_FILE`, `_SECRET_FILE`. Off, or the Secret absent: every request is answered `off` and
  the worker sends nothing.
- **Ordinary day:** no published value changes. After `day_done` the worker packs and uploads two
  archives (about 170 MB of prints raw a day, some tens of MB packed; the ACT01 pulls are small),
  within a 15-minute deadline that never touches the day's outcome; finish.log gains two lines;
  core gains two rows and two signed HEADs.
- **Deploying (the owner, `deploy/k8s/README.md` "Perishable archive"):** a Spaces key limited to
  `vyreon-data`, the Secret, the core image (migration 0020) with the settings commented out, the
  worker image (D-360, with `zstd`), then the settings.
- **Not verified:** Spaces itself (no network here): a path-style pre-signed PUT signing those
  three headers, its `BadDigest` on a wrong `Content-MD5`, and its ETag as a single-part upload's
  MD5. The tests run the whole exchange against a simulated S3 endpoint that recomputes the
  signature with the bucket's key, checks the signed headers, the expiry and `Content-MD5`
  (`core-api/tests/archive_api.rs`), with the engine's packing of the real ACT01 pulls of
  2025-12-19 (`perishable-act01-auto-2025-12-19.tar.zst`). The first real day is the check.
- **Amended 2026-11-17 (audit round v, coreops 3 and 5; migration 0022).**
  - *An archive is read back only where its URL was signed for.* A row not kept, asked for again
    after the settings moved to another bucket, kept its old bucket while the URL and the HEAD
    used the new one, so it could be marked KEPT against a place never checked. Now the row holds
    the endpoint beside the bucket (0022); a request sent again moves a row not kept to the place
    its new URL is signed for; a `done` for a row whose place is not what core signs for now is
    recorded FAILED ("signed for … and core now signs for …: not read back"), never verified
    elsewhere. `archive list` shows the endpoint. Rows from before 0022 have none and count as
    another place (none are expected: the archive was off on the cluster).
  - *A missing archive's age counts from the first request.* A request sent again set
    `requested_at` to now, so with `VYREON_CORE_ARCHIVE_FROM` unset each retry took the archive
    out of the missing list for the grace hour and reset its age: `ARCHIVE_MISSING` resolved, and
    repeated retries kept it under the alert age for ever. `requested_at` is now the first
    request's (the latest URL's time is `url_expires_at` less 600 s; `urls_issued` counts them).
  - Ordinary day: unchanged (one request per archive; core gains the endpoint on each row).
  - Engine side: D-360 amended the same day (packing is inside the archive's deadline: a stalled
    compressor is killed, the archive is not made, the day's outcome unchanged).
- **Amended 2026-11-17 (audit round w, 1, 7, 17, 18; C-053; migration 0023).**
  - *1 (a retry through a second core configured for another bucket moving a row between its
    HEAD and its record) needs two cores at once: answered by C-053.* One core's settings change
    only with a restart, which round v's place check covers.
  - *A category not packed is counted missing (7).* The worker reports it
    (`POST /worker/v1/archives/unpacked {category, session, why}` → `{recorded: true}`, or
    `{state: off}`; the same lease rule as a request: a day block's, for a day its job published);
    core keeps it in `core.perishable_unpacked` (0023), and `missing` counts the (session,
    category) from the report, whatever `VYREON_CORE_ARCHIVE_FROM` says. `archive list` prints
    them ("not packed at …"). Engine side: D-360 amended (round w).
  - *A row KEPT before 0022 has no endpoint and is not counted as kept (17).* Migration 0023 sets
    such rows FAILED ("kept before migration 0022, where it was read back is not recorded"), so they
    count missing and a request for them is given a URL again; a CHECK keeps any row from being
    KEPT without its endpoint. None are expected on the cluster (the archive was off).
  - *`archive list` prints the endpoint (18):* each object as `<endpoint>/<bucket>/<key>`.
  - Ordinary day: unchanged (nothing is reported unless a category is not packed).

- **Amended 2026-11-17 (audit round x, 4; engine D-360 amended).** A category with an entry the
  worker cannot read (a broken link, a closed directory) is archived with its readable files and
  the skipped entries said in its outcome, or, with none readable, reported not packed (so core
  counts it missing); each category is named to the worker's parent as soon as its own walk ends.
  Core is unchanged. Ordinary day: unchanged.
- **Amended (audit round x 8, 9, 17, 2026-11-18; migration 0024).**
  - *A day its job published is one the job has marked done (9).* Revisions do not record their
    job; `published_by` now takes a day before the job's next session (`day_done` needs the day's
    base of the job's build published, and the worker sends it before its archive phase), never
    the next itself, so a block just leased on a day published by hand or by another job neither
    archives it nor reports it not packed.
  - *One "not packed" record per occurrence (17).* 0024 keeps one row per (job, worker, session,
    category) (earlier duplicates deleted, the first kept) and the insert is `ON CONFLICT DO
    NOTHING`: a report sent again after its answer was lost is the same record. Engine unchanged.
  - *A "not packed" report beside a KEPT archive of the same job and worker is not listed (8),* in
    either order (the child stopped after its upload, before its outcome line); `missing` already
    counted the category as kept.
  - Ordinary day: unchanged. Tests: `core-db/tests/perishable_archive.rs::a_block_archives_only_days_it_has_published`,
    `::a_not_packed_report_is_one_record_and_none_beside_a_kept_archive`.

## C-053 One core at a time, enforced by the database (2026-11-17; audit round w)
Core runs as one replica (`deploy/k8s/20-core.yaml`, strategy `Recreate`), and its watch, notice
sender and archive checks were written for one; round w's findings 1, 11 (two senders), 15 (two
gates, since retired, C-051) and 16 needed two instances at once, and round v had added machinery
(a claim lease on each post) only to survive that. Now it is an invariant, not a deployment
setting: `vyreon-core serve` takes a session-level PostgreSQL advisory lock
(`pg_try_advisory_lock(hashtextextended('vyreon-core serve', 0))`, `core_db::instance`) on a
connection it keeps for its life, before it starts anything, and refuses to serve when another
session holds it ("another vyreon-core serve holds the database's single-instance lock"; Kubernetes
restarts it until the old pod is gone). PostgreSQL releases a session-level advisory lock when its
session ends (PostgreSQL 16 manual, "Advisory Locks"), so a core that dies frees it. The service
checks every 15 s that its connection still holds the lock (10 s to answer) and stops when it does
not, or when that connection ends, so a core that lost its database cannot serve beside a new one.
The command-line tools (`publish`, `queue`, `digest`, …) do not take it: they are the operator's,
and their writes are safe beside the service (row and transaction locks). Machinery removed: the
notice claim lease (C-050 amended). One more database connection is held. Ordinary day: no change.
Test: `core-db/tests/instance.rs` (a second session refused while the first holds it; free once
the first session ends).
- **Amended 2026-11-17 (audit round x, 5): a frozen core is restarted, a lost one is let go.** A
  process frozen with its connection open kept the lock, and every replacement refused to start;
  the readiness probe takes a Pod out of service but never restarts it. Now `/live` answers 503
  once the watch has not started a tick for `LIVE_WITHIN` (15 min; it ticks every minute) and
  reads no database; `20-core.yaml` has a liveness probe on it (every 60 s, 10 s to answer, 3
  failures), so a stalled watch or a runtime that no longer answers is restarted within about 18
  minutes, which closes its connection and frees the lock. A database that is down stays the
  readiness probe's (a restart would not help it). For a node lost behind a partition, the lock's
  session sets the server's `tcp_keepalives_idle` 30 s, `_interval` 10 s, `_count` 3 (PostgreSQL 16
  manual, "Connection Settings"; the system default waits about two hours), so the server ends it
  and frees the lock within about a minute. Ordinary day: no change. Tests:
  `core-api/tests/notices.rs::a_core_whose_watch_stalled_is_not_live`, `core-db/tests/instance.rs`
  (the keepalive set on the lock's session).
- **Amended (audit round x 1, 2026-11-18): an archive is marked only where it was read back.** A
  core whose lock session the server ended, unaware for up to 25 s, could read an archive back in
  its bucket while the new core moved the row to another, then mark that row KEPT.
  `archive::record` now updates the row only if its endpoint, bucket and key are still those it
  read back (`archive::target`); otherwise the outcome is refused ("asked again in another place
  since it was read") and the row stays as the newer request left it. No fencing token: the
  place is the evidence. Ordinary day: unchanged. Test:
  `core-db/tests/perishable_archive.rs::an_outcome_read_in_the_old_place_is_not_recorded_on_an_archive_moved_since`.

## C-054 Every published day's reference check is kept per lease and session; a disagreement or a check not run is a problem, never an unpublished day (owner decision, 2026-11-18; engine D-370)
The owner (2026-11-18): the reference suite (`refcheck`: QuantLib, TA-Lib) recomputes each day from
its raw inputs, which workers delete once the day publishes, so it runs on the worker between
publishing and pruning and the report goes to core; the added node-hours are accepted. Phase 1's
tranche gate (a) is "refcheck in the worker on every day" (MILESTONES, 19:31 UTC). Engine D-370 is the
worker's side. Migration 0025; `crates/core-db/src/refcheck.rs`.
- **The path:** the failure evidence's (C-049): one gzip document, its first line the account
  (`VYREON-REFCHECK@1`: outcome COMPLETED | TIMEOUT | CRASHED | NOT_RUN, the reason when it did not
  complete, wall, suite and CPU seconds, jobs, deadline, the counts summed over the report's
  measurements, the per-measurement summary, the suite's versions), the suite's report as JSON after
  it. The worker redacts; core refuses a document in which a credential pattern survives
  (`evidence::unredacted`), and the worker then sends the account alone. Not the evidence table
  itself: that is one per lease and for failures; a check is one per day and mostly a success.
- **Kept:** `core.refcheck_report`, one row per (lease, session) (`PUT /worker/v1/refcheck/<T>`,
  under the live lease of the day block whose job published T and marked it done:
  `archive::published_by`, the archive's rule), with the job, attempt, worker, build and the day's
  published base revision of that build at that moment (what was checked); the counts, times and
  summary as columns (queryable); the document as sent (compressed; a real day's report is about
  42 MB of JSON, 3.5 MB gzipped; at most 32 MiB sent, 256 MiB unpacked). The same lease and day again
  is answered `new: false` with the first's id. A report outlives its revision (`ON DELETE SET
  NULL`); it is "current" while that revision is still the day's published base.
- **Never the day's outcome:** a disagreement does not withhold or unpublish anything; the day stays
  as published, and the problem says go look (C-050).
- **Problems (C-050: one alert when it opens, one "Resolved", counts never lists):** judged on each
  published day's latest current report.
  - `REFCHECK_DISAGREES` (key `refcheck`): while any such report completed with a failed comparison.
    "Reference check disagrees with N published days: F comparisons failed, the oldest D." It
    resolves when every such day's latest report agrees, which takes a recomputation (a fix, then the
    affected days published again and checked); bands are not moved after the fact.
  - `REFCHECK_NOT_RUN` (key `refcheck`), distinct: a latest report that TIMEOUT, CRASHED, NOT_RUN or
    completed with reference errors (the suite's own failure on a measurement), and, from
    `VYREON_CORE_REFCHECK_FROM` (a session; unset: not judged), a published base revision with no
    report `GRACE_HOURS` (4) after it was published (the worker's 2 h deadline after the archive
    phase, with room). "Reference check did not run on N published days (1 timed out, 2 with no
    report), the oldest D."
  - Both point to `vyreon-core refcheck list`; `vyreon-core refcheck show <date>` gives the day's
    record, the measurements with a failure and each failure class with its example and the objects
    it names (the tickers stay behind the command); `--report` prints the report.
- **Digest:** "Reference checks in the last 24 hours: N (a agree, d disagree, n did not run) · typical
  W min, C CPU min per day" (medians), shown when any check came in or a report is expected; the
  owner's cost number per phase-1 day.
- **Not judged here:** the history-derived profile (the ordered pass's twelve measurements) is left
  out on the worker (D-370); its check needs the built store's histories (MILESTONES step 5).
- **Deploy:** migration 0025 with the next core image; set `VYREON_CORE_REFCHECK_FROM` to phase 1's
  first session when its tranche is scheduled (unset, only reports workers send are judged).
- Tests: `core-db/tests/refcheck.rs` (a real report, the B0 census's of 2025-12-16, as the document:
  checked, every malformed account refused, a credential in the report refused; on the real slice of
  2025-12-10 published by a block: refused before the day is done, kept once, bound to the base,
  listed and shown; the day with no report opens REFCHECK_NOT_RUN past the grace, the report resolves
  it and opens REFCHECK_DISAGREES once, alerted once, counted in the digest; the day published again
  resolves it); `core-api/tests/worker_api.rs` (the same over HTTP: before done 422, kept, again,
  a credential 422, another day's account 422); `refcheck::tests` (the summaries count, never list).

- **Amended 2026-11-20 (the live digest of 10:00 MT, 2026-11-20; C-056).** Each published day is
  judged on the latest check of its current base revision only (as before: the crash on
  2026-11-03's superseded revision 51 judges nothing once revision 55 is checked); what changed is
  what counts against it.
  - *Reference errors are not a check that did not run.* A completed check with reference errors
    (comparisons the reference suite itself could not make: 9 a day on 11-02 to 11-04 by build
    48d87154's suite, 0 on 10-28 by 4944a182's) ran; counting it as "did not run" kept
    REFCHECK_NOT_RUN open and the digest's "3 did not run". REFCHECK_NOT_RUN is now TIMEOUT,
    CRASHED, NOT_RUN or no report past the grace. Reference errors are counted in the digest,
    never an alert, as a tape cache not verified is (C-058).
  - *A suite without rulings is not triaged, never "unexplained".* C-056 counted an account
    without `failed_unexplained` as every failure unexplained, so 11-02's 1,982 failures (1,915 of
    which match rulings, C-056) opened REFCHECK_DISAGREES. REFCHECK_DISAGREES now needs
    `failed_unexplained > 0`; an account without it is "not yet triaged against rulings". **Not
    🔴 alone (decision, notification design):** there is nothing to go and look at that the
    rulings would not say, and the condition clears only when the day is computed and checked again
    (the build ahead does it); a standing red would stop meaning "go look" (C-056's reason). It
    is 🟡 instead, with the counts.
  - *The digest.* "Reference checks in the last 24 hours: N (a agree, d disagree[, u not triaged
    against rulings], n did not run[; e reference errors]) · typical …": each report counted once
    (did not run = not completed; disagree = unexplained failures; not triaged = failures and no
    `failed_unexplained`; else agree), every report stored in the window (a crash later
    superseded included: it happened). And, while any published day's current check is not fully
    judged: "Reference checks not fully judged: N published days (u with F failed comparisons from
    a suite without rulings, not yet triaged against them; r with E reference errors), the oldest
    D", and the verdict's 🟡 says "not fully judged: reference checks of N published days" when
    nothing is open. `refcheck list` prints "(not triaged against rulings)" for such an account.
  - On the cluster at 10:00 MT (computed read-only with this code's queries): REFCHECK_NOT_RUN
    resolves at the first check; REFCHECK_DISAGREES reads "1 published day: 254 comparisons failed
    unexplained, the oldest 2026-10-28"; "4 (0 agree, 1 disagree, 3 not triaged against rulings, 0
    did not run; 27 reference errors)"; "not fully judged: 3 published days (3 with 6617 …; 3 with
    27 reference errors), the oldest 2026-11-02".
  - Ordinary day (a suite with rulings, no reference errors): the 24-hour line reads as before; a
    completed check with reference errors and no unexplained failure now counts as agreeing
    (stated beside it) instead of "did not run". Tests: `core-db/tests/refcheck.rs::
    the_clusters_checks_are_judged_on_each_days_current_check` (the cluster's five reports and
    revisions at their recorded times), `a_published_days_check_is_kept_once_and_judged_until_the_day_is_published_again`
    (the B0 account, without rulings: 🟡, no problem), `refcheck::tests::a_check_without_rulings_or_with_reference_errors_is_not_fully_judged_never_not_run`.
- **Amended 2026-11-20 (audit 2026-11-20-pass1-round-cc, core.md, triage c.md, 5): a report is bound to what the worker checked.** `put` bound
  a report to whichever base of the build was published when it arrived, so a day published again
  by the same build during the check (a hand publish, a scoped republish under C-055) got a report
  of a revision it never read, and the new revision's missing check was hidden; currentness looked
  at the base only. The worker's account already states `revisions` (the base, then the day-local
  revision: `[53, 54]` on 2026-11-02, `[59, 60]` on 10-28): no wire change. Core now requires
  them to be a base revision of the session, profile and lease's build and a day-local revision on
  it (published or since superseded), refuses others, and stores both (migration 0030,
  `day_local_revision`). A report is current, judged and listed as current, while both are
  published; an account that states no revision is kept bound to nothing (it judges no day, and
  from `VYREON_CORE_REFCHECK_FROM` the day counts as with no report). A report sent again by the
  same lease is answered with the first before any check, as before. Ordinary day: no change (the
  engine states the ids it published). Deploy: migration 0030 with this core image; reports already
  stored keep their base and have no day-local id (judged on the base, as before). Test:
  `core-db/tests/refcheck.rs::a_published_days_check_is_kept_once_and_judged_until_the_day_is_published_again`.

## C-055 Every claim carries the OCC adjustment ledger, committed data with an OCC memo behind each entry (2026-11-18; engine audit 9 finding 1, D-170, D-290..D-294)
The engine reads an optional per-asset ledger of dated OCC contract adjustments
(`<home>/h5-universe/adjustments.json`, `VYREON-ADJUSTMENTS@1`, engine `adjustments::parse_ledger`)
from a claim's `adjustments`, as it reads the dated tickers; core never sent one. Without it an
adjustment older than the engine's detector lookback (21 sessions) is invisible, while the provider
keeps listing the stale pre-adjustment contracts with frozen open interest: EWJ's open interest was
withheld PROVIDER_OI_INCOMPLETE on 100 sessions (2026-01-20..06-11) after OCC cut every strike by
$0.16 on 2025-12-16; with that one entry no session faults (reproduced). Phase 1 (from 2025-04-10)
meets the December 2025 adjustments.
- **What:** `crates/core-api/data/occ-adjustments.json`, compiled into the binary
  (`core_api::adjustments`). A claim's `adjustments` is the ledger's `assets` narrowed to the
  claim's members (`{}` when none has an entry). Only the engine's vocabulary: `split` with the
  provider's ratio (1/n, a whole forward split), `other` with `strike_offset` (every strike lowered
  by a special distribution) or `root` (positions moved to an adjusted root: reverse splits and
  cash added to the deliverable).
- **Why committed data, not a table:** the boring option. It is reference data that changes a few
  times a year, each change a reviewed commit with its source. No migration and no load step that a
  new database could miss (a forgotten `universe load`-style step would send no ledger, and the
  engine would carry on without one, silently); every claim one core build answers carries the
  same ledger. Cost: a new entry ships with a core image. The engine's own detector covers the
  first 21 sessions after an adjustment, so a new one needs its entry within about a month.
- **Core's rules beyond the engine's parser** (checked by `adjustments::check`, at first use and in
  the tests): every entry's evidence opens with its OCC Information Memo, number and URL
  (`https://infomemo.theocc.com/infomemos?number=N`); no entry without a source (engine D-102); a
  reverse or fractional split is never a `split` (the engine cannot place it) but the adjusted root
  OCC names; the engine's `unknown` (a possible adjustment) is never sent; an asset's entries in
  ex-date order without repeats; no field the engine does not read. A strike offset is the
  distribution rounded to the nearest cent, the amount every strike actually moved (OCC rounds each
  reduced strike to the penny: EWJ $0.157024 makes 35.00 into 34.84).
- **Coverage:** every OCC adjustment of the 64 with an ex-date from 2022-05-27 (the database's first
  session) to 2026-11-18: 21 entries, 13 forward splits (AMZN, GOOGL, TSLA, SMH, WMT, NVDA, AVGO,
  MSTR, and XLB, XLE, XLK, XLU, XLY on 2025-12-05), 4 strike offsets (FXI 0.15 2023-06-08, QQQ 0.22
  2023-12-27, EMB 0.25 2024-12-30, EWJ 0.16 2025-12-16) and 4 adjusted roots (UNG1 2024-01-24,
  BABA1 2024-06-13, BABA2 2025-06-12, ETHA1 2026-10-06). The roots agree with the engine's
  `assets/adjusted-roots.json`.
- **How they were found:** infomemo.theocc.com answers automated reads with a Cloudflare challenge
  (HTTP 403), so the memos were read from MIAX's copies (the PDFs OCC issued, attached to MIAX's
  corporate-action alerts). Every MIAX corporate-action alert from 2022-05 to 2026-11 and a MIAX
  search per ticker were read for the 64; Intrinio's `prices/adjustments` records (splits and
  dividends since 2022-05-27) gave the candidates, and each split and off-schedule distribution was
  matched to a memo or to none. Each entry also states Intrinio's record of its date.
- **FXI's 2023 distribution** (memo #52545) is the older form: on the ex-date (2023-06-07) the
  strikes stayed and the deliverable carried $14.90 for one day; the strikes were reduced the next
  session. The ledger dates the reduction (2023-06-08), the session the old strikes stop being
  listed.
- **Not covered:** adjustments before 2022-05-27 that are still within 39 months of the database's
  early sessions (to 2019-02); seen in passing: ARKK's 2021-12-29 capital-gains reduction of $0.78
  (memo #49856). The FB to META symbol change (memo #50536) is a ticker change, carried by the
  dated tickers. Which ledger a published day was computed with is not recorded (the engine build
  is); a ledger change that touches published days is a scoped republish of those assets.
- Tests: `core-api` `adjustments::tests` (the committed ledger passes, names only the 64 and holds
  EWJ's, EMB's, XLE's and UNG's entries; each rule refuses a real entry altered to break it; a claim
  carries only its members' entries); `core-api/tests/worker_api.rs` (a day-block claim over HTTP
  carries the ledger). The engine's own parser reads the file (checked from the engine at
  `pass-s3i`, read only: `parse_ledger`, `universe::write_claim`, `Universe::load`).
- **Amended 2026-11-20 (engine D-120 as amended, `pass-fx59`; refcheck triage of 2026-11-02,
  EWJ's 2026-12-18 forward):** every strike offset states the special behind it, OCC's exact
  amount per share from its memo, as `special_dividend` (EWJ 0.157024 #57919, FXI 0.148983 #52545,
  QQQ 0.21584 #53847, EMB 0.254515 #55816; each already quoted in its evidence), and FXI's
  `special_ex_date` 2023-06-07 (the cash went ex the session before the strike reduction). The
  engine's surface no longer projects the special as a recurring dividend: it projects the payment
  less OCC's special (EWJ's December: 3.0614 − 0.157024 = 2.904376), not less the penny offset,
  which is a rounding of OCC's figure. New rules in `check`: a strike offset without its special is
  refused; the offset must be the special rounded to the nearest penny; `special_ex_date` is a date
  on or before the entry's ex-date; neither field on an entry that is no strike offset. **Deploy
  order:** this core image before an engine image that contains D-120's amendment; such an engine
  faults the surface of an asset whose strike offset in its dividend window states no special
  (that is, every EWJ, FXI, QQQ and EMB surface since the special, against the current core).
  Tests: `adjustments::tests` (the four specials; each new rule refuses an altered real entry);
  `worker_api.rs` (the claim carries EWJ's special).

- **Amended 2026-11-20 (audit 2026-11-20-pass1-round-cc, core.md, triage c.md, 1): coverage from
  2019-05-27.** Engine D-120 as amended takes a ledger special out of every ex-date in its 1,096-day
  dividend window, so the database's first session (2022-05-27) reads distributions from
  2019-05-27; without its entry, ARKK's 2021-12-29 capital gains (0.7826 in Intrinio) recurred as a
  projected dividend (engine `a_due_unpaid_recurrence_is_not_projected`: 0.7826 at 2023-12-27 for
  T 2023-03-01). Coverage is now every OCC strike-offset special of the 64 with an ex-date from
  2019-05-27. Five entries added, each memo read from MIAX's copy and its figures quoted: ARKK
  2020-12-29 2.04431 (offset 2.04, #48070) and 2021-12-29 0.78257 (0.78, #49856), both capital
  gains; EEM 0.266326 (0.27, #46168), the older form like FXI's: cash in the deliverable on the
  ex-date 2019-12-16, strikes reduced 2019-12-17 (the entry's date; `special_ex_date` 2019-12-16);
  XLE 2019-12-30 1.791209 (1.79, #46261); XLV 2019-12-30 0.66554 (0.67, #46260). Nine strike
  offsets in all. **How found:** every MIAX Options corporate-action alert dated 2019-05-20 to
  2022-06-05 (691, all loaded; 8 without a PDF, none of the 64) and each attachment's name; Intrinio
  `prices/adjustments/dividends` for each asset over the window gave the candidates (62 calls). The
  only other alerts for the 64 were non-cash (the AAPL, TSLA, NVDA and AMZN splits, USO's reverse
  split, FB to META). **Not established, so not in the ledger** (Intrinio candidates with no OCC
  alert found; an entry is never written without its memo): ARKK 2019-12-27 0.19063; DBA
  2019-12-23 0.25717; UUP 2019-12-23 0.52612; URA 2021-12-30 1.308965; EFA 2021-12-30 0.163147
  and EWZ 2021-12-30 0.160947 (iShares EWG's like payment was adjusted, memo #49872); the large
  iShares semiannual payments of 2021-12-13 (INDA 2.879402, EWZ 1.983642, EWY 1.678518, EFA
  1.352231, EWJ 0.888134; EWT's was adjusted, memo #49743); XRT 2021-12-20 0.932859; XBI
  2020-12-21 0.176; TSM 2019-06-24 1.2887; the iShares bond funds' recurring December extras (TIP
  2021-12-16 0.7862; EMB, HYG, LQD 0.2564 to 0.4411; TLT 0.1639 to 0.2176). The absence of an alert
  is not OCC's statement that it did not adjust; only MIAX's Options listing was crawled (an alert
  posted only on Pearl or Emerald could be missing). Intrinio's gaps met on the way:
  `docs/PROVIDER_FAULTS.md` P-22 (EEM has no dividend record in the window; XLV two on 2019-12-30).
  `adjustments::check` has no date floor; the engine's `parse_ledger` reads any date (checked read
  only). Ordinary day: a claim of ARKK, EEM, XLE or XLV carries the new entries; the engine's
  surfaces whose dividend window holds them change (the special is no longer projected). A day
  already published is republished by asset under the next build (C-055: a ledger change is a
  scoped republish). Tests: `adjustments::tests` (the five specials and memos; nine offsets).
## C-056 A reference-check disagreement is a failure the rulings table does not explain (2026-11-20; engine D-370 amended)
The first complete worker check (2026-11-02, build 48d87154) failed 1,982 comparisons; 1,915 of them
match conventions the owner has ruled as the definition (the suite's rulings table names each), so
REFCHECK_DISAGREES would stay open every day and stop meaning "go look" (notification design: one
alert per problem). The worker's account now carries `failed_unexplained` (unruled, or ruled for an
engine fix) beside `failed`; core stores it (migration 0026) and judges REFCHECK_DISAGREES and the
digest's agree/disagree on `COALESCE(failed_unexplained, failed)`, so an older account still counts
every failure. `refcheck list/show` print both. The report itself is kept whole: a ruled failure is
still evidence, read when a ruling is revisited.

- **Amended 2026-11-20 (C-054 amended):** `COALESCE(failed_unexplained, failed)` is retired: an
  account without `failed_unexplained` is counted as not triaged against rulings, not as every
  failure unexplained, and is 🟡, never REFCHECK_DISAGREES.
## C-057 Core records each asset's first option session, with the provider's evidence, and every claim carries it (owner decision, 2026-11-20; engine D-396 amended 2026-11-20)
The bulk A/B of 2025-04-11 sent 181 ETHA and 126 IBIT chains to the Intrinio API, one request each,
for sessions before their options were listed: the day files hold no row of them, which D-396's
missing-rows rule hands to the API, whose answer is the empty chain. The engine knew no per-asset
start of option listings (D-158's is the stock's first trading session; `source_coverage` is per
source).
- **What:** `core.option_listing` (migration 0027): per asset key, the first session on which the
  provider's option EOD chain holds a contract, its evidence and when it was observed. Rows only for
  members whose options were listed after the provider's option EOD start (2021-09-27; a CHECK):
  ETHA 2025-04-11 and IBIT 2024-11-19. The other 62 members' stocks all traded before 2021-04-15
  (their security records), and the A/B left no other member's chain to the API for want of rows
  (its other 35 were 2024-05-22's, a file without closing quotes); they have no row and are planned
  as before.
- **The evidence** is the provider's own answer, frozen like the universe's responses
  (`crates/test-support/fixtures/intrinio-universe/option-first-chain`, README there):
  `/options/prices/by_ticker/{root}/eod?include_related_symbols=true` on the session before (no
  contract) and on the first session (contracts of the root, open interest 0 on every one: open
  interest is the prior session's settled count, so a listing session has none). ETHA: the engine's
  captures of 2025-04-10 and 04-11 (fixture `etha-first-chain`, 168 contracts), copied byte for
  byte; IBIT: two calls of 2026-11-20 (page size 2). The A/B counts agree exactly: 181 sessions
  2024-07-23..2025-04-10 and 126 sessions 2024-05-21..2024-11-18. Rejected: the first session a
  published chain had rows (a newest-first build reaches it last, after the waste), Intrinio's
  expirations list (the first expiry is not the first listing session), a date from the exchanges'
  announcements (not the provider's data, which is what the engine reads).
- **Why a migration's rows, like `source_coverage`:** two facts that change only when a member's
  options list after it joins; no load step a new database could miss. A later member gets its row
  in a new migration with its evidence beside the universe responses.
- **The claim** carries `first_option_sessions`, `{asset key: date}` for the claim's members with a
  row (`{}` when none). Not inside `sources`: the engine's parser refuses a `sources` value that is
  not a date, so an older engine would refuse every claim. An engine without D-396's amendment
  ignores the new field; a core without it sends none and the engine plans as before: no deploy
  order is forced. Deploy core first to get the saving.
- **What the engine does with it** (D-396 amended 2026-11-20): with `VYREON_OPTION_EOD_SOURCE=bulk`,
  a chain before the asset's first option session whose day file holds no line of its roots is
  captured from the file as the empty chain (no API request); readers see the empty chain they see
  today. The API path is unchanged.
- Tests: `core-db/tests/universe.rs` `each_first_option_session_is_the_providers_first_chain`
  (each row against its frozen answers and the engine's calendar; a row at or before the provider's
  start refused); `core-api/tests/worker_api.rs` (a day-block claim over HTTP carries ETHA's and
  IBIT's dates and no other member's).

## C-058 Core keeps the tape worker's verdict beside each tape cache and serves it with the cache; a failed verdict is a disagreement, none is a cache not verified (owner decision, 2026-11-20; engine D-370 amended 2026-11-20)
The owner: the tape owners (PCR-UACT-I01, PCR-UPATH-I01, PCR-UQTR-I01, DLM-VWAP, and INT-TEMP-EVC01's
tape-dependent readings) must be verified independently. A day worker holds only the tape cache
(the manifest and the engine's derived bins, B5) and never the raw tape (engine D-159), so its
reference check stated them unverifiable (C-054's reports, D-370 amended 2026-11-19). The tape worker
still holds the raw tape when it packs each cache: it runs the reference suite's own tape reader on it
and compares the reader's bins with the cache (engine D-370 amended 2026-11-20); core keeps that
verdict, and the day check reads the cached bins for the tape owners only under a passing one.
Migration 0028; `crates/core-db/src/tape.rs`, `refcheck.rs`.
- **Kept:** `core.tape_verdict`, one row per cache (session, asset key, method version; a foreign
  key to `core.tape_cache`), `PUT /worker/v1/tape-caches/<S>/<asset>/verdict?method_version=V`
  under the session's tape job's lease, as the cache itself. The document (`VYREON-TAPE-VERDICT@1`,
  at most 1 MiB, JSON) is checked: the schema, the same asset, session and method version, an
  outcome PASS | FAIL | WITHHELD | NOT_RUN, the packed cache's sha256, the reader's bins digest
  exactly when it compared (PASS, FAIL), a reason whenever it did not pass, no differences on a
  PASS, no unredacted credential (`evidence::unredacted`). It must judge the bytes core holds
  (`cache_sha256` = the cache's `body_sha256`; a stated absence has nothing to judge). Written
  once like the cache: the same document again is `new: false`, another is refused (a cache's raw
  tape is gone once the tape job ends, so nothing could judge it again). The outcome, the number
  of differences, the reader's digest and the reason are columns; the document is kept as sent.
- **Served:** `GET /tape-caches/<S>` adds `verdicts.json` (asset to its verdict) beside
  `absences.json`. An engine before D-370's amendment of 2026-11-20 never unpacks an entry that
  is not one of its members (`verdicts.json` is not), so no deploy order is forced by the tar.
- **Judged (C-050, C-056's logic: one alert per problem, "go look"):** a FAIL on the newest cache
  of an asset-session (a cache redone under a newer method version, with its own verdict,
  supersedes it) is a disagreement: REFCHECK_DISAGREES opens on it as on a day whose check
  failed unexplained ("Reference check: the tape reader disagrees with the engine's tape cache on
  N asset-sessions, the oldest S", appended to the days' summary when both). It resolves when the
  cache is redone under a new method version whose verdict is not FAIL (an engine reader fix); a
  reference reader defect behind a FAIL needs the session's tapes downloaded again: the owner's
  call. No verdict, or NOT_RUN, is a cache **not verified**: never an alert (every cache stored
  before the verdicts has none, and its raw tape is gone), stated in the digest ("Tape caches
  stored in the last 24 hours: N (p verified by the tape reader, f disagree, w withheld whole, n not
  verified)", when any cache was stored) and in `refcheck show <date>` (each outcome's count for
  the session's newest caches, and every cache not passed with its reason; the session's verdicts
  are shown even with no day report).
- **Not judged here:** whether a day's tape owners were checked; the day's report says so (its
  `unverifiable` counts and the intraday section's `tape_verdicts`), and C-054 stores it.
- **Deploy:** migration 0028 with this core image, before an engine image that sends verdicts (an
  older core answers the verdict's PUT 404: the engine logs it, the session is done, and the cache
  stays not verified).
- Tests: `core-db/tests/tape_verdict.rs` (the real AAPL cache of 2025-12-10 and the reference
  suite's own NOT_RUN on it: every malformed verdict refused before anything is stored; no cache or a
  stated absence refused; kept once; another document, and one of other bytes, refused; no problem
  for a NOT_RUN; a FAIL on a cache redone under a newer method opens REFCHECK_DISAGREES once, is
  counted in the digest and `show`, and resolves when the cache is redone again and passes);
  `core-api/tests/worker_api.rs` (over HTTP: kept once, another asset's refused, a stranger's
  lease refused, served in the session's tar); `refcheck::tests` (the summaries).

- **Amended 2026-11-20 (audit 2026-11-20-pass1-round-cc, core.md, triage c.md, 4): a cache or verdict is stored under its lease, locked.** The
  cache and verdict PUTs checked the lease without a lock and then stored in a separate statement,
  so a lease cancelled or expired between the two could still store (and a replacement worker's
  PUT be refused). The lease check (`work::held`, `FOR UPDATE`) and the insert are now one
  transaction; a cancel in progress makes the PUT wait and then answers it 410. Ordinary day: no
  change. Test: `core-api/tests/worker_api.rs::a_cache_sent_while_its_lease_is_cancelled_is_not_stored`.

- **Amended 2026-11-21 (the digest after core 8a53f67): a cache is judged on its latest
  reader's verdict.** The verdict kept beside a cache is written once (the first), so the 51 FAIL
  verdicts of the reference reader in build 3b85b4f6 (two reference defects, a half-to-even tie
  rounding and an in-bin conditional-last count, fixed by engine D-370 of 2026-11-20) stayed
  "disagrees on 51 asset-sessions" after the corrected reader of cdf58be2 PASSED the same
  recomputed bytes in the sample (C-059: MATCH, its verdict not kept). Now a cache's verdicts are
  the kept one and every sample check's that recomputed it byte for byte; the current one is the
  latest reader's. **The reader is the build that ran it** (the verdict's `engine_build`: the
  reference suite ships in the worker image; the documents carry no reader version of their own,
  and `versions` names only the libraries), ordered by the build's admission in core
  (`core.engine_build.admitted_at`, its registration when never admitted, an unknown build
  earliest), never by when the verdict came; for one reader, the verdict stored last.
  REFCHECK_DISAGREES and `refcheck show <date>` read the current verdict
  (`refcheck::CURRENT_VERDICTS`); a later reader's FAIL reopens it, an earlier reader's FAIL sent
  late does not. The kept verdict is unchanged (evidence). **The day check reads the current
  verdict** (owner's decision, 2026-11-21): `GET /tape-caches` serves each cache's current verdict
  in `verdicts.json` (`tape::verdicts_of_session`, the same order), as its reader sent it, so the
  day checks of 2025-06-02, 08-01, 12-01 and the 2026 sampled sessions (inside phase 1) read the
  tape owners under the corrected reader's PASS instead of treating them as unverifiable under the
  old reader's FAIL. Test: `core-api/tests/worker_api.rs::a_day_worker_is_served_the_latest_readers_verdict`
  (real 748 then 1768: FAIL served, then PASS). This replaces C-059's round-cc 6 rule (a FAIL in a sample beside a kept
  non-FAIL): it is the same judgement, now with the reader's order. On the cluster (read-only,
  2026-11-21): all 1,276 judged caches have a current PASS, so the tape part of
  REFCHECK_DISAGREES clears and the problem is restated as the day's disagreement alone ("1
  published day: 254 comparisons failed unexplained, the oldest 2026-10-28"), no post. Ordinary
  day: no change (one verdict per cache). Tests: `core-db/tests/tape_check.rs::
  an_old_readers_fail_is_superseded_by_a_fixed_readers_pass_on_the_same_bytes` (the real FAIL 748
  and PASS 1768, the two builds at their recorded admission times), and the round-cc steps of
  `a_sample_check_keeps_the_verdict_only_beside_an_equal_cache_and_a_difference_is_a_problem`.
## C-059 The tape caches stored before the verdicts are verified by a sample of their sessions, downloaded again and recomputed; a verdict is kept beside a stored cache only when the recomputation equals it (owner decision, 2026-11-20; engine D-370 amended 2026-11-20)
*Status (2026-11-29): its round-cc 6 superseded by C-058's amendment (plan line 5.12, from `checks/decision-audit/remaining-2026-11-28.md` 3.3 (c) row 11, PROVEN texts).*
The caches stored before C-058 never get a verdict: their raw tapes are gone. The owner: verify a
sample instead, about twenty sessions spread over the tape history, each downloaded again and
recomputed with the current build. Tape jobs keep their default: they never recapture a cache core
holds. *No published standard covers sampling a derived cache; the rule is the owner's, the
mechanism the smallest the queue allows.* Migration 0029; `crates/core-db/src/tape.rs`, `work.rs`.
- **The job:** a verify job is a TAPE job whose scope is `{"verify": true}`, one per session,
  scheduled by `vyreon-core tape verify <profile> <build> <session>...` (`work::schedule_verify`:
  each a trading session where core holds a cache, with no unfinished tape job of the profile; all
  or none). It holds nothing back: no day block waits on it (`core.claimable_job`, 0029), the
  claim's `tape_history_from` and the daily runs' "is the session's tape job queued" ignore it, and
  one out of attempts is logged, never a queue pause (`work::requeue`). It stores nothing in place
  of a cache: a cache PUT or a verdict PUT under its lease is refused (422).
- **The check** (`PUT /worker/v1/tape-caches/<S>/<asset>/check?method_version=V`, under the job's
  lease, one per listed member; `VYREON-TAPE-CHECK@1`, at most 2 MiB, JSON, no unredacted
  credential): the worker's recomputed cache's packed digest (or none, with why: the provider
  refused the session, the member's capture failed), the fetch facts it took from the stored cache
  with both values (`stamped`), what still differs (`differences`), the tape reader's verdict on
  the recomputed cache (C-058's document, whose `cache_sha256` must be that digest), and the
  session's replay bytes downloaded. **Core compares the digest with the cache it holds:** MATCH
  when equal, and the verdict is then kept beside the stored cache (`tape::put_verdict`, C-058; a
  verdict already there stands); DIFFER when not, the verdict kept only in the check; NOT_COMPARED
  when either side has no cache (none stored under V, a stated absence, nothing recomputed). The
  stored cache is never touched. One check per job and member: another is answered `new: false`.
  The session is done when every member listed on it has its check (`tape::session_done`).
- **Equal, byte for byte, means this** (engine D-370 amended 2026-11-20, `tape_check::stamp`): a
  cache records when it was fetched and from which local daily-bar page (the manifest's request
  and retrieval times, each tape's retrieval time, the official bar's page digest and attempt name,
  D-268), which no recomputation repeats; the recomputed cache takes those from the stored one
  before it is packed, and every other byte is its own (bins, counts, tape identities and stream
  digests, the official volume, the round-lot basis). A recomputed digest equal to the stored one
  is therefore the stored cache recomputed from the tape by this build, and the reader's verdict
  names the stored cache's very files. A DIFFER's `differences` say which: a tape's ETag, size or
  stream digest means the provider's file changed since the cache was made (a provider change,
  `docs/PROVIDER_FAULTS.md`); the same tapes with other bins or counts mean the code changed.
- **Judged (C-050, C-056's logic):** the latest check of an asset-session that is DIFFER, while
  the cache it found is still the asset-session's newest, is a disagreement: REFCHECK_DISAGREES
  ("the tape sample recomputed a cache other than the stored one on N asset-sessions, the oldest
  S (vyreon-core tape checks)", beside the days' and the verdicts' parts). It resolves when a later
  check of the asset-session matches or a newer cache supersedes the one checked: the owner's call
  which. A FAIL verdict kept beside a matching cache opens it through C-058.
- **Presented:** the digest carries, once any check exists, "Tape cache code verified by sample
  (C-059): p of n sessions passed (a of b asset-sessions recomputed byte for byte with the tape
  reader agreeing; d differ from the stored cache, e recomputed equal, the tape reader not agreeing,
  x not compared)", the misses named only when there are any. A session passes when every listed
  member's latest check is MATCH with a PASS verdict (WITHHELD for a capture withheld whole).
  `vyreon-core tape checks` prints that line, a line per session (counts, replay GB, job, time) and
  every member not passed with why.
- **Cost per session (the engine's tape capture, D-089; not measured for a verify job):** the
  session's three replay files streamed whole and never stored, only the 64 securities' messages
  kept (AAPL's raw histories 5.2 MB): 30.1 GB on 2025-12-10 (CTA A 6.1, CTA B 13.2, UTP 10.8),
  33.6 GB 2026-09-18, 37.8 GB 2026-10-15, and about 2.4 times that from 2026-11-06 (CTA B 76 GB).
  Intrinio requests: the three replay listings (and one more each time a presigned URL expires
  mid-stream), up to 64 security records and each member's daily bars (the session and its
  round-lot evaluation month): about 130 to 200, read from the code; the job's log prints them by
  category. The file bytes are presigned object reads, not drawn from the request budget. Time: a
  tape pod took 6 to 9 minutes per late-2025 session; the reader about a minute more (C-058,
  estimated).
- **Deploy:** migration 0029 with this core image, before the engine image that sends checks; the
  verify jobs are scheduled for that engine build only (a job is claimed by its own build; an older
  build would fail its attempts harmlessly: its caches are refused and its session never done).
- Tests: `core-db/tests/tape_check.rs` (the real AAPL cache of 2025-12-10: malformed checks refused
  before anything is stored; nothing to verify without a cache, not over an unfinished tape job; no
  day block held back; a DIFFER keeps no verdict, leaves the cache untouched, opens the problem and
  states the sample in the digest; a MATCH keeps the verdict beside the cache and the problem
  resolves; a verdict already there stands; a verify job out of attempts pauses nothing);
  `core-api/tests/worker_api.rs` (over HTTP: the claim's scope and unmoved tape history, a cache and
  a verdict PUT refused, a check kept, the verdict served with the stored cache); `tape::tests`.
- **Amended 2026-11-20 (audit 2026-11-20-pass1-round-cc, core.md, triage c.md, 6, 7, 8, 10).**
  - *A recomputed-equal cache the reader FAILS is a disagreement (6; the decision's own rule
    changed).* A verdict already kept beside a cache stands (C-058's write-once), so a later MATCH
    whose reader verdict is FAIL left the kept PASS in place and raised nothing, against C-058's
    rule that a failed verdict is a disagreement. Now such a check, while the verdict kept beside
    that cache is not itself a FAIL (counted by C-058 already), opens REFCHECK_DISAGREES: "the tape
    reader disagrees with a cache the sample recomputed byte for byte on N asset-sessions, the
    oldest S". The kept verdict is not replaced (what the day workers read stays what they read);
    it resolves as below. Consistent with C-058 (FAIL on the newest cache is a disagreement) and
    with "go look": the reader and the stored bytes disagree.
  - *Only a comparison resolves a difference, and only the newest cache is judged (8).* The
    problem read each asset-session's latest check of any outcome, so a later NOT_COMPARED (the
    provider refused the session) resolved a DIFFER; and it judged supersession by the check's
    time, so a DIFFER of a superseded cache, checked after the newer cache existed, opened it. Now
    it reads the latest MATCH or DIFFER check of each cache (session, asset, method version), only
    while no cache of that asset-session was stored after it (C-058's supersession).
  - *A session passes only with every listed member checked (7).* The sample's pass counted the
    checks received, so a job stopped after one member passed its session "1 of 1". Now a session
    passes when every member listed on it (the checking job's profile, `members_on`) has a latest
    MATCH check with PASS (or WITHHELD); members without a check are "not checked", counted in the
    line and listed by `tape checks`, and the asset-sessions' denominator is the members listed.
  - *Verdict counts are of MATCH checks only (10).* A verdict on a recomputed cache that differs
    from the stored one names other bytes; counting it under PASS/FAIL made "MATCH − PASS −
    WITHHELD" (the equal caches the reader did not agree with) cancel out. `tape checks` prints
    "c of n listed members checked, m match (PASS, WITHHELD, FAIL, NOT_RUN, without a verdict)".
  - Ordinary day: none (no verify job runs); on the cluster's 20 sampled sessions the digest's line
    is unchanged if every listed member was checked and passed (20 of 20 sessions, 1,276 of 1,276
    asset-sessions on 2026-11-20). Tests: `core-db/tests/tape_check.rs` (three members of 64
    checked; a NOT_COMPARED after a DIFFER; a MATCH whose reader FAILS beside a kept PASS; a newer
    method version's cache superseding the checked one), `tape::tests`.

## C-060 Phase 1 starts where today's values are final: 2024-07-09..2026-11-20, a warm-up chain of 596 sessions (owner, 2026-11-21)
*Status (2026-11-29): the weekly flag baseline as "a fixed window of 252 sessions" is DECIDED, NOT BUILT: the engine still uses every earlier calibrated week (`vyreon-engine-worker/crates/vyreon-api/src/main.rs`) and no engine decision records it (plan line 5.12; the audit's row (d) 4, PROVEN).*
*Standard:* the warm-up period of history-dependent calculations: TA-Lib gives every function a
lookback (bars before its first valid output) and an unstable period for those that carry memory,
whose outputs depend on where the data starts and are discarded. Product intent: Reporter's window is
"at least 252 accepted trading sessions" (free pages plot each sensor over time); the paid issue
states each flag's robust z and own-history percentile beside the flag count of ordinary weeks
(D-067).
- **Criterion (owner):** at the live date every value of the current week, base and derived, is
  final: building further back later (to the provider's starts, 2022-05-27 for snapshots) changes no
  value from the live date on. The 252 sessions behind it are populated; their oldest points may move
  on a deeper build.
- **Measured** (code inventory 2026-11-21, engine `worker` 24713351, core dbe5d0e; checked at the
  cited lines): base sensors take their history from the provider (option captures 223 sessions,
  daily 379, `h3-o04` `history_production.rs`, `day_inputs.rs`), so store depth does not reach them;
  tape caches are fetched again when missing and start at the earliest TAPE job (each day reads 252
  tape sessions, D-310). The longest chain through the store is the flag line: pool 252 sessions of
  every security's z (`unusual.rs` LINE_WINDOW, `ordered.rs:188`) + z window 63 + DLM-PCR-HISTORY
  `sma_30` 29 (`h5-derived/src/lib.rs:367`) = **344**. The 126/252 level percentiles are not scored
  (`unusual::scored` excludes "percentile"), so they end at 252.
- **Weekly baseline (owner):** the D-067 baseline of ordinary weeks had no bound (engine
  `vyreon-api/src/main.rs:790-798`: every earlier week back to the first stored) and so could never
  be final. It becomes a **fixed window of 252 sessions**, the horizon of the flag line's pool and of
  Reporter's window (control-chart practice asks at least 20–25 subgroups, Montgomery, *Introduction
  to Statistical Quality Control*; 252 sessions is ~50 weeks). The engine records it with the code
  change (wherever the review is computed for Reporter, gap-scan item 7).
- **Range:** 344 + 252 = 596 sessions before the current week: start **2024-07-09**, end 2026-11-20,
  597 sessions; tapes from **2023-07-07** (252 before the start). Snapshot windows of the first day
  reach 2023-12-27 (the 20-column layout, D-252, read before on the cluster); the 2023 snapshot gap is
  not reached. D-359's partial snapshots (2023-10-30, 2023-11-17) are past sessions before the start,
  skipped and stated in windows since D-404 (not the 200-session withholding D-359's text describes).
- **Replaces** the 2025-04-10 start ("every sensor at full window on the newest week", a weaker
  test) and the per-tranche gate's history parts: the ordered passes run once for the range after the
  blocks (C-046), so the history reference check and the flag-agreement test judge the whole store
  after them. Per day as each publishes: the in-worker reference check, the Cboe bands, EDGAR.
- **Order:** a test block 2024-07-09..07-22 (with its tape history) first; then the rest; daily runs
  (C-051) switched on with the build, from 2026-11-23, deadlines from the live date.
- Graph declarations that disagree with the code (judged by the code here; to fix after the build):
  DLM-PCR-HISTORY declared 252 (reads 30), DLM-EVENT-WINDOW 252 (reads T), DLM-IV-CRUSH 252 (no bound:
  the latest confirmed event in the store; checked after the build that every company's event lies
  inside it). A later deepening re-runs every later ordered pass (C-037) and changes their provenance
  bytes (`history_sha256`), not their values.

## C-061 A failed day is a missing date: stated with its cause, never a block on later history (owner, 2026-11-21; built before the test block)
Owner: "failed should count as failed such as missing or whatever. same as a missing date. If the
problem is on the provider side it should be clear to us so we can just omit that date."
- **Already so in the engine:** history windows walk the calendar; a session with no published day is
  `NOT_PUBLISHED`, ineligible, one fewer against D-404's 75% floor (`h5-derived/src/lib.rs:141-156`;
  unusualness `prior_values`).
- **Not so in core:** a FAILED day block holds back every later ordered pass, and its own pass (never
  claimable, its base unpublished) holds back the rest (`core.claimable_job`, 0029). C-037 already
  re-derives every later pass when a day publishes later, so the wait buys nothing.
- **Change:** a FAILED or omitted day block, and its unpublished day's pass, no longer hold back later
  passes; a day queued again holds them as any pending day does. `GET /v1/sessions` states each
  NOT_PUBLISHED session's cause: PROVIDER_INPUT_MISSING (the provider-input hold, with its counts),
  ENGINE_FAULT (the fault hold), FAILED (the stop's first line), NOT_COMPUTED_YET (queued or running),
  OMITTED (with the operator's reason); omitting a date is one command with a reason; the digest lists
  each set-aside day with its cause. An engine fault is fixed and recomputed, never omitted.
- **Built (2026-11-21, migration 0031):** `core.claimable_job`: a FAILED day block no longer holds
  later passes, and an earlier pass whose day has no published base while its block is FAILED (or
  the day omitted), with no day job pending for it, no longer holds the passes after it; a day
  queued again holds them again; DAY_BLOCK and TAPE claims unchanged. `vyreon-core omit <profile>
  <session> <reason...>` (`work::omit`) is refused unless the session's day job stands FAILED with
  nothing of the day published, and refused for the engine-fault hold; it records
  `core.omitted_session` (session, profile, reason, job, time), cancels the day job and the
  session's queued pass, and logs a notice. The cause (`core.session_cause`, from the last
  attempt's evidence message, else its lease's failure; the engine's held text is found after
  `held: `, since the worker sends `stop: <date> not published: held: ...`) is on every
  NOT_PUBLISHED session of `GET /v1/sessions`, `/v1/sessions/{date}` and an asset's history (in its
  ETag too), `{code, detail}` in this order: NOT_COMPUTED_YET (a queued or running day job), OMITTED,
  PROVIDER_INPUT_MISSING / ENGINE_FAULT (the hold's counts, without its slot list), FAILED (the first
  line), NOT_SCHEDULED. The digest has a line per day set aside and per date omitted in the last 24
  hours, with its code (at most 10), and counts an omission as handled. Tests:
  `core-db/tests/work.rs` `a_failed_day_holds_no_later_pass_and_a_retried_one_holds_them_again`,
  `a_date_is_omitted_only_when_its_day_failed_for_the_provider` (the digest lines),
  `core-api/tests/reader_api.rs` `each_unpublished_session_states_its_cause`.
- **Engine side, read (worker branch, 2026-11-21; not changed):** the ordered pass computes a day
  whose window holds a session with no published day without error: the level and history windows
  read it as `Position::Absent` (NOT_PUBLISHED; `h5-derived/src/lib.rs:141-156`, `:659-671`,
  `:896`), DLM-OI-CHANGE on the next day withholds PRIOR_SESSION_NOT_PUBLISHED (`:422-499`),
  DLM-IV-TERM `change_5` NO_PRIOR_SESSION_VALUE (`:950-966`), DLM-IV-CRUSH IV30_UNAVAILABLE_PRE/POST
  (`:1123-1155`); `inputs_digest` lists only what is published (`vyreon-cli/src/derive/ordered.rs:77-95`);
  only T's own base and day-local revision are required (`ordered.rs:54`, `:63`, which the claim
  guarantees). **Not one fewer for readings in option contracts or over the strike partition:** a
  session with no published day has no VS-O04/VS-OIJ01 evidence, so its OCC adjustment status is
  Unknown (`ordered.rs:220`), and D-170 restarts the contract and partition basis at it for every
  object for the next 252 sessions (`h5-derived/src/basis.rs:64-100`): DLM-OPTIONS-VOLUME's windows
  count every earlier session BEFORE_SERIES (`lib.rs:507-521`; its 252-session percentile needs 189
  sessions after the gap, D-404), and DLM-UNUSUALNESS withholds contract-unit and partition readings
  INSUFFICIENT_HISTORY until 48 sessions after it (`unusual.rs:217-260`). D-404 part 2's walk
  evidence rescues a session whose own bodies are withheld for PROVIDER_INPUT_MISSING
  (`vyreon-cli/src/derive/mod.rs:242-308`) but not one with no published day, though T's own walk
  crossed it from the provider's bars. For the engine (owner's call): treat a session absent from
  the store like an undelivered one there. Also: a gap at the first published session moves
  `first_published` (`lib.rs:142`, `:511`, `:660`, `:896`), so it reads BEFORE_SERIES, not
  NOT_PUBLISHED (the same count against the floor).
- **Amended 2026-11-22 (C-062):** the claim rule is generalized: a day missing for any reason (its
  blocks FAILED, cancelled by `omit` or by hand, or DONE with nothing published) holds no later pass.
- **Amended 2026-11-22 (C-063):** a day is published for the ordered pass only with its base AND a
  day-local revision on that base (the engine refuses a pass without it), in the own-day and the
  holding test alike: a FAILED block that left only its base is a missing day, never a pass that fails
  three times and then holds every later one. The executor's and the day-local derive's holds are
  ENGINE_FAULT (never omitted); an omission states its session only while it is current; `omit` takes
  the publish lock.

## C-062 Nothing waits on a pass no worker runs; a missing day holds no pass; earlier builds' days can be retired (2026-11-22)
Audit 2026-11-22 prebuild (`surface.md`), finding 6 (above the cut line: it stalls the build) and the
gap the triage found in C-061 (finding 5). Migrations 0032–0034.
- **Fault (6):** a publish that superseded later history revisions queued each fallen day's DONE pass
  again under its *old* build (`publish::rederive`). Workers claim only their own build's jobs, and
  the claim's earlier-pass check and `schedule`'s overlap check ignored the build: the job was
  claimable by no one, held every later pass, and refused the new build's whole-range schedule.
  Withdrawing the old build did not help: the claim then excluded the job, but it still held.
- **A fallen day's pass goes to a build that runs** (admitted, not withdrawn: core's only notion of
  "runs"): the publishing build when it runs and its inventory holds the fallen revision's profile
  revision; else the fallen revision's own build when it runs (as before: its DONE job is queued
  again); else none, and the day is named (notice and NOT_DERIVED), never queued where no worker
  claims. A pass under another build than the finished one is a new job; the finished one stays DONE.
  Why the inventory test: a base-only build cannot publish the history profile (the slice's real
  builds are split so); the cluster's image is one build for every profile, so there it is the
  publishing build while the history profile's revision is unchanged. If a new build changes that
  revision and the old build is still admitted, the pass goes to the old build: **withdraw a build
  when its image is replaced.**
- **Never two unfinished passes for one session and profile:** a unique index (0032; any existing pair
  is settled first: the LEASED one, else one whose build runs, else the newest is kept, the others
  cancelled with a logged notice). `schedule ordered-pass` keeps a session's unfinished pass of its own
  build, cancels and replaces one of a build that does not run (carrying its priority), and refuses
  one of another build that runs or under a live lease. DONE and CANCELLED passes of any build never
  stood in its way, and still do not.
- **An earlier pass holds later ones only while** its build runs and its day is still to come: a base
  published on it, or a QUEUED or LEASED day block covering it, or no day block ever scheduled for it
  and not omitted (0033). So a day whose blocks all ended FAILED, CANCELLED (by `omit` or by hand) or
  DONE with nothing published (retired), none pending, is a missing date (the owner's "a failed day
  just means -1 day"); 0031's FAILED-or-omitted test is its special case. A pass still never runs
  before a day that will publish: any QUEUED or LEASED block at or before it holds it, unchanged.
  **Not as asked:** a never-scheduled day still holds. A build newest first schedules its blocks in
  tranches and its passes once, before the first (C-046); if never-scheduled days held nothing, each
  tranche's passes would run before the earlier tranches' days and again after each: measured in
  C-046's test, AtStart 18 pass runs instead of 12 (the quadratic shape, 2,602 for 402 sessions in
  C-046's measure). A day never scheduled is resolved by scheduling its block, or by cancelling its
  pass. Also unchanged: a QUEUED day block of a withdrawn build still holds the later passes (cancel it).
- **`vyreon-core days retire [--preview] <reason> <date>...`** (0034): every PUBLISHED revision of
  each date (base, day-local and history, every profile; a day-local revision without its base would
  be incoherent) becomes SUPERSEDED, every row kept; `core.retired_revision` names each with its
  `core.retirement` (reason, sessions, the jobs cancelled), and the log has a line. It cancels the
  unfinished day blocks and passes of those dates **whose build published a revision of that day**
  (a job of another build, which will compute the day afresh, stays), and refuses the whole
  retirement when such a block also covers a date not named. The reader states each date
  NOT_PUBLISHED with the cause RETIRED and the reason (after a pending or failed day job's cause).
  `--preview` does all of it in a transaction that is rolled back and prints the report.
  **It triggers C-037's rederive, and must:** every later day's history revision read the retired
  day (its windows, its own earlier values, and the store's first published session: `load_store` has
  no upper bound, so phase 1's windows label pre-start sessions by the 2022-06 days, triage "missed by
  the auditor"). Left published, those revisions would stand on a basis the store no longer holds,
  which is what C-037 forbids for a replaced day; a removed day is the same case. The later history
  revisions are superseded and their passes queued (no publishing build, so the fallen revision's
  build when it runs, else named). Retiring all 24 dates together before phase 1's passes costs
  nothing more: the only later history revisions are theirs. **Implemented, not run:** whether to run
  it on the 24 dates core holds from 8 earlier builds (2022-06-06..15 and the 16 in phase 1's range)
  is the owner's decision; run `--preview` first.
- **Phase 1's days from earlier builds** (2025-04-11, 2025-12-10, 2025-12-11, 2026-10-28..11-13),
  when the test block publishes 2024-07-09 (every PUBLISHED history revision dated later, of any
  build, falls with it, as before):
  - *Passes scheduled for the whole range before the test block* (C-046's first option, the triage's
    fix 1): each of those days has a QUEUED pass of the phase-1 build, so nothing is queued under an
    old build and the old DONE passes stay DONE. The old bases and day-local revisions stay PUBLISHED
    until the phase-1 blocks replace them (step 2); the phase-1 passes run after the blocks, once, in
    date order. Between the test block and step 2 none of them runs: the never-scheduled days from
    2024-07-23 hold them. If a phase-1 block fails on one of those days, its old base stays published,
    so the day counts as published: its pass holds the later ones and runs on the old build's base.
    Retiring the day makes it a missing date instead.
  - *Passes scheduled after the blocks* (MILESTONES step 3 as written): each of those days with a
    PUBLISHED history revision and a DONE pass job in core gets a pass queued under the phase-1 build
    (if its inventory holds that profile revision; else under the old build while admitted, so withdraw
    the old builds first; else named). Before step 2 schedules the blocks, such a pass (2025-04-11
    first) is claimable: its day has a published base, no block stands at or before it, no earlier
    pass exists. It runs on the old build's base and runs again after the phase-1 block replaces it:
    wasted runs and a revision built on an old base, published in the meantime. Step 3's schedule
    keeps those passes.
  - Either way a day whose history revision has no pass job in core (published by hand, from the
    droplet's store) is named in a notice and a NOT_DERIVED problem, resolved when its phase-1 pass
    publishes. The 2022-06 days lie before 2024-07-09 and are never superseded by phase 1; retired
    after phase 1's passes they would take down every phase-1 history revision and run every pass
    again, so retire them, if at all, before the passes.
  - **Recommended order:** withdraw the old builds, retire the 24 dates (preview first, owner's
    call), schedule the phase-1 passes for the whole range, then the test block.
- **Amended 2026-11-22 (C-063):** a block makes its day tried (missing, holding nothing) only when its
  build runs, and a DONE block only while something of its day is published; an earlier build's
  cancelled or retired block leaves the day still to come. `days retire` executes only with the token
  its preview printed (`--expect`). Withdrawing a build ends its live leases. A fallen day's pass under
  a build that does not run is cancelled and replaced. In the paragraph above on a phase-1 block that
  fails on a day of an earlier build: the old base counts as published only with a day-local revision
  on it (pre-C-031 builds published none), else the day is missing.
- **An ordinary day changes nothing:** no history revision falls (C-037), so `rederive` queues
  nothing; the claim differs only for a pass behind a missing day or a pass of a build that does not
  run; `schedule` differs only where an unfinished pass already stands; daily runs are unchanged.
- Tests (`core-db/tests/work.rs`): `a_superseded_pass_is_queued_under_the_publishing_build_and_its_schedule_keeps_it`,
  `a_pass_under_a_build_that_does_not_run_holds_nothing_and_is_replaced`,
  `a_day_cancelled_by_hand_holds_no_later_pass_and_one_still_to_come_does`,
  `published_days_of_an_earlier_build_are_retired_kept_and_stated`; C-046's
  `a_newest_first_build_runs_each_ordered_pass_once` unchanged (12, 12, 30). A test build named
  `slice-base-and-derived` carries both real inventories: core's checks never read which build
  computed a body.

## C-063 Queue fixes from the prebuild audit of C-061 and C-062 (2026-11-22)
*Status (2026-11-29): the take-down of a base without its day-local revision (C-063 amended, C-064 1) is SUPERSEDED by C-109 on `core-s16`.*
Audit 2026-11-22 prebuild (`changes-core.md`), its triage and the triage's own findings; migrations
0035–0038. Every verified finding is fixed (C-041); #3, #5, #14, #15, #17 and #19 (the flag gate) were
fixed on main, #4 and #16 are by decision, #20 is not real.
- **A day is published for the ordered pass only with its day-local revision (#2, above the cut
  line).** A block publishes a day in two bundles, the base then the day-local revision on it
  (C-031), and the engine's pass refuses a day without the second (`derive/ordered.rs`: "no published
  day-local derived revision on base revision N"). A block whose last attempt published the base and
  failed before the day-local upload (a 422, core restarting) stood FAILED with its pass claimable:
  refused three times, the FAILED pass on a published base then held every later pass. 0035:
  `core.day_published` (base, and a PUBLISHED day-local revision whose `base_revision` is that base)
  in both places `core.claimable_job` asked "a base is published"; such a day is a missing day (C-061)
  until `queue retry-failed` computes it. The set-aside notice, the pass's last-failure notice and the
  digest's set-aside line name the base left without its day-local revision. A base republished by
  hand is missing for the passes until its day-local revision follows (send both in one `publish`);
  a later pass run in between is derived again (C-037).
- **No queue conflict is a refused bundle (#1).** `schedule ordered-pass` took only the schedule lock,
  a publish's re-derive only the publish lock: both could insert a session's unfinished pass, and the
  unique index's violation was read as a refused bundle (422, the queue paused). `schedule` takes the
  publish lock first for ordered passes (the order `omit` and `retire` use), and a publish reads a
  class-23 violation of a core table as its own failure (the worker retries), never a refusal: the
  bundle writes only the store.
- **A block makes its day tried only when its build runs (#6).** 0033 read any block that ever covered
  a day as an ended attempt; under whole-range passes (C-046) an earlier build's cancelled or retired
  DONE block made a missing day of one whose new block was still to come. 0038: a block of a build that
  does not run, or a DONE block of a day with nothing published, does not make it tried; such a day
  holds the later passes as a day never scheduled does. A FAILED or CANCELLED block of a build that
  runs still makes it missing.
- **A fallen day's pass is under a build that runs (#7).** `rederive` took any unfinished pass as
  covering a fallen day; one under a withdrawn build kept the publishing build from the day and the day
  out of NOT_DERIVED. It is cancelled (named in the notice) and the day targeted as C-062 says; a pass
  the cascade stops is queued again only under a build that runs.
- **Withdrawing a build stops its running jobs (#8, and the triage's: a withdrawn build's live lease
  could still publish).** `build withdraw` ends every live lease of the build's jobs (CANCELLED) and
  queues each job again under it, the attempt not counted, in one transaction. Ending the leases, not
  refusing the publish, because it is safe mid-upload: a publish holds its lease's row from its start,
  so the withdrawal waits for it to commit (the day was published before the withdrawal) or the
  publish finds the lease ended and writes nothing; a worker is refused at its next call. A claim
  share-locks its build's row, so no lease is granted under a build being withdrawn.
- **Every engine-fault hold is ENGINE_FAULT (#9).** The executor's exit-1 hold ("the executor held the
  day (too many faulted slots; ...)", `day.rs`) and the day-local derive's ("N of M objects' day-local
  derived records faulted (more than X)", `derive/local.rs`, D-103) read FAILED and `omit` took them.
  0036 classifies both ENGINE_FAULT (detail without the log's path or the object list).
- **A stop on a day already done does not set the next aside (#10).** After `day_done(T)` a stop
  before T+1 began (the engine's `stop: prune after T`) on the last attempt set T+1 aside untried with
  T's cause. When the attempt's evidence (C-049) names a day before the block's next session, the
  block is queued again and the attempt not counted; each such attempt moved the block on, so it cannot
  repeat without end. Without evidence, as before.
- **An omission is the cause only while current (#11).** 0037: OMITTED only while its day job is the
  latest day job covering the session and no retirement of it came later; else the later causes.
- **`omit` takes the publish lock (#12)**, so a base published by hand cannot land between its
  empty-base check and its commit; `retire`'s comment now names the lock order truly.
- **A retirement takes down only what its preview showed (#13).** `retire` chose its revisions and
  jobs when it ran. The preview prints a token (SHA-256 of the revisions and the jobs it cancels,
  16 hex digits); `days retire --expect <token> <reason> <date>...` is refused whole when the dates
  hold anything else. Executing without a token is refused: preview first.
- **A post cuts its lines before its open problems (#18):** room is kept for the problems' heading and
  count; lines that do not fit are counted.
- **On an ordinary day nothing changes:** a block publishes the base, the day-local revision, then
  says the day is done; a pass waited for `day_done` already, so it is claimed exactly when it was.
  No measurement, body or byte changes (core computes nothing). Notices, the digest and the reader's
  causes change only in the cases above.
- **Not verified on real data:** none of this has run on the cluster. The tests use the real slice of
  2025-12-10 (its DLM-MAX-PAIN slot as the day-local profile, under a profile name made for the test)
  and the engine's messages as its source writes them; no held day's real message is kept where core
  can read it.
- **Amended 2026-11-22 (C-064):** a block that ends for good on a base without its day-local revision
  supersedes that base; a pass counts a day published only in its own build's profile revisions; a
  refund needs a day its own lease did; the retirement token covers the later history; `build
  withdraw` takes the publish lock.

## C-064 Prebuild audit round 2 of C-061 to C-063: a missing day is missing everywhere (2026-11-22)
*Status (2026-11-29): its first item (a base left without its day-local revision is superseded) is SUPERSEDED by C-109 (plan line 5.8, owner decision 2.10c) on `core-s16`: the base stays published and the day is marked incomplete; built, not released.*
Audit 2026-11-22 prebuild round 2 (`round2/core-r2.md`, bf808f3...4e784e1), 11 findings, each
re-verified against the code before it was fixed (no separate triage this round); all 11 are real and
fixed. Migrations 0039–0041.
- **A base left without its day-local revision is superseded when its block ends (1, above the cut
  line: a wrong number).** C-063 made such a day missing for the claim, but the engine's ordered pass
  reads every PUBLISHED base directly (`vyreon-cli/src/derive/mod.rs` `load_with`), so the day still fed
  later days' history (DLM-OI-CHANGE `raw_change_1` from its VS-O02 and VS-O04). Now when a day block is
  set aside FAILED (`work::requeue`) or cancelled (`work::cancel_in`) on a day whose base is PUBLISHED
  with no PUBLISHED day-local revision on it, core supersedes the base in the same transaction
  (`publish::drop_base_without_day_local`; the row is kept and named in `core.dropped_base`) and C-037's
  rederive takes down what read it (normally nothing: the block held every later pass while it ran).
  The notice says so ("its base revision N was published but no day-local derived revision on it: the
  base is superseded, so no later day's history reads D"), and so does the session's cause: a FAILED
  day's detail opens "base revision N superseded, no day-local revision was published on it; " (also on
  the digest's set-aside line), a cancelled one reads NOT_SCHEDULED "its day job J was cancelled; base
  revision N superseded, …". A later attempt (`queue retry-failed`) publishes a new base and its
  day-local revision as any day; the passes after it are derived again (C-037). Why here and not "a base
  counts only once its day-local revision is published": the day-local revision binds to a published
  base (`bind_base`, FOR SHARE) and the engine's day-local derive reads it, so the base must be
  published first, and what counts for the engine's pass is a revision's state, which only core sets;
  while the block runs it holds every later pass (`core.claimable_job`), so the only exposure is a block
  that stops for good, which is where core now acts. `fail`, a lease's expiry and `cancel` take the
  publish lock first (they may now supersede and re-derive).
- **A pass counts a day published only in its build's profile revisions (2, above the cut line: a
  stall).** `core.day_published(day, profile, build)` (0040) requires the base and the day-local
  revision to be of profile revisions in the pass's build's registered inventory (the profiles it
  publishes; the engine's pass reads exactly its own `BASE_PROFILE` and `DAY_DERIVED_PROFILE`), for the
  pass's own day and, for an earlier pass, with that pass's build. A mixed-revision day is missing for
  that pass, never a FAILED pass that holds the later ones. On the cluster (one build for every profile)
  nothing changes; the tests' derived build now registers the profiles its pass reads
  (`test_support::slice::reading`). Not changed: a base whose day-local revision is of another profile
  revision is still PUBLISHED and read by the engine's later passes (a coherent published day; only a
  change of the day-local profile revision makes one, and then the days are recomputed).
- **The claim reads an omission only while it is current (3),** the reader's rule (0037), through one
  function, `core.omission_current` (0040).
- **A refund needs a day the same lease did (4, 10).** C-063 #10 took the progress on trust: a worker
  naming a stale day on each new lease was refunded without end, and the supplied worker names its
  claim's first day for any stop without a date (`vyreon-worker` `stopped_on`), so a disk guard on the
  day after a done day refunded a real failure. Now a lease records the session its attempt began at
  (`core.lease.start_session`, set by the database when the lease is granted, 0041), the day is read from
  the evidence's message as the engine writes it (`stop: <date> ...`, or `stop: prune after <date>:`,
  `days.rs`), never from its session field alone, and an attempt is refunded only when that day lies from
  the lease's start to before the block's next session: each refund moved the block on by a day of its
  own lease, so refunds are bounded by the block's length. A message naming no day is counted. Leases
  granted before 0041 have no start: counted.
- **The retirement token covers the later history it takes down (5):** the later days' PUBLISHED
  history revisions that fall with the retirement are locked and part of the token.
- **A refused upload from an ended lease is the lease gone (6).** Some refusals come before the lease is
  checked (a bundle that ends before its scalars, or cannot be read to its end); `publish_for_lease`
  checks the lease again before answering a refusal: a withdrawn, cancelled or expired lease's upload is
  a 410 (no pause), a live one's still a 422 that pauses the queue.
- **One lock order (7, 8).** `build withdraw` takes the publish lock first. Every holder of the publish
  lock takes it before any row lock (publish, the claim of an ordered pass, `schedule ordered-pass`,
  `omit`, `retire`, `cancel`, `fail`, a lease's expiry, `withdraw`), then the schedule lock where it
  takes one, then rows, leases before their jobs (`cancel_in` and `withdraw` now end the leases first, in
  their own statement; `rederive` already did). So no two of them interleave (the race of 7: a
  withdrawal between two statements of a publish's re-derive), and a cycle needs a transaction without
  the publish lock: a worker's lease call (`held`: its lease, then its job, in one statement), a claim
  of a day block or tape (the build's row shared, then a job SKIP LOCKED), evidence (its job), `admit`
  (the build's row). None of these waits for a row a holder of the publish lock takes before a row it
  holds: holders lock a job only after its lease, and the worker locks the lease first; a claim skips
  locked jobs and only shares the build row, which only `withdraw` updates, after the publish lock and
  before any lease. The cycle of 8 (retire: job then lease; withdraw: lease then job) is gone both ways:
  they serialize on the publish lock, and both lock leases first. `admit` takes no lock: it only makes a
  build run, which no statement of a re-derive can be caught out by.
- **`retire` records only the jobs it cancelled (9):** `cancel_in` returns them; a job whose worker
  finished in between is neither cancelled nor named.
- **A withdrawal is stamped with the clock (11):** `withdrawn_at`, its leases' `ended_at` and its jobs'
  `finished_at` use `clock_timestamp()`, taken after the locks it waited for, as a publish and a claim
  stamp theirs.
- **An ordinary day changes nothing in the measurements:** core computes nothing; no base is left
  without its day-local revision, so nothing is superseded; on the cluster every pass's build registers
  the profiles it reads, so every pass is claimed when it was; a lease records where it began; a
  `fail`, an expiry, a `cancel` and a withdrawal may wait for a publish under way (seconds to a minute)
  before they run. Notices, the digest and the reader's causes change only in the cases above.
- **Not verified on real data:** none of this has run on the cluster. The tests use the real slice of
  2025-12-10 and the engine's messages as its source writes them (`stop: prune after <date>: …`,
  `diskguard: stop, … GB free (minimum … GB)`); the day-local profile revision of an earlier build in
  test 2 is a name made for the test. Tests (`core-db/tests/work.rs`):
  `a_day_whose_block_failed_after_its_base_is_missing_for_the_passes` (amended),
  `a_day_block_cancelled_after_its_base_leaves_no_base_to_read`,
  `a_day_local_revision_the_pass_does_not_read_makes_a_missing_day`,
  `an_omission_no_longer_current_leaves_a_day_still_to_come`, `a_stop_that_names_no_day_is_counted`,
  `a_refund_needs_a_day_done_under_the_same_lease`, `a_retirement_token_covers_the_later_history_it_takes_down`,
  `a_refused_upload_from_an_ended_lease_is_the_lease_gone`,
  `a_withdrawal_waits_for_the_publish_lock_and_a_retirement_beside_it_ends`,
  `a_retirement_names_only_the_jobs_it_cancelled`, `a_withdrawal_is_stamped_when_it_ends_its_leases`.
- **The engine side of 10** (the worker's fallback day) is being fixed separately; core no longer
  depends on it.
- **Amended 2026-11-22 (audit prebuild round 2 of core-watch, `round2/core-watch.md`, 1 and 3).**
  *A lease is granted and expires on one clock (1).* C-064's stamps put `granted_at` on
  `clock_timestamp()` but `expires_at` stayed `now() +` the lease (the transaction's start), so an
  ordered pass's claim that waited for the publish lock longer than the lease handed the worker a
  lease already expired (PostgreSQL 16 documentation, "Current Date/Time": `now()` is the transaction's start,
  `clock_timestamp()` the moment of the call); its attempt was spent for nothing and repeated waits
  could leave the pass FAILED, holding later passes. Both are now one `clock_timestamp()` read when
  the lease is written; a heartbeat renews from the clock too (it may wait for the lease's lock
  behind a publish). *A claim holds the queue's control row (3, C-025).* The claimable view reads
  `paused` from each statement's snapshot, so a pause committed after the claim's statement began
  still let it lease, stamped after the pause. The claim now takes `core.queue_control` FOR SHARE
  (after the publish lock for an ordered pass, before the build's row) and hands out nothing if
  paused; `pause` locks the row FOR UPDATE before it stamps `changed_at` on the clock (an UPDATE
  computes its new row before it waits for a locker), so every lease is granted before the pause or
  refused by it. **Lock order** (7, 8 above): holders of the publish lock take it first, as before;
  a claim then takes the control row shared, then the build's row shared, then a job SKIP LOCKED. A
  pause runs in its own transaction (the API's refusal, `queue pause`), holding nothing a claim
  waits for, so it only waits. Ordinary day: no change (a lease is granted and expires as it was,
  to the millisecond; the queue is not paused). Tests: `core-db/tests/work.rs`
  `a_claim_that_waited_for_the_publish_lock_gets_a_live_lease` (3 s behind the lock, a 2 s lease is
  live when it comes back), `a_pause_during_a_claim_hands_out_no_lease_after_it`.

## C-065 The watch takes over the operator's health checks; the claim no longer loses its race; a progress channel (owner, 2026-11-22; MILESTONES "Before the full build" items 1 and 3)
*Status (2026-11-29): "spend: not in core" superseded by C-078 (plan line 5.12, from `checks/decision-audit/remaining-2026-11-28.md` 3.3 (c) row 11, PROVEN texts).*
The test block's tapes needed an operator watching `deploy/k8s/ops/health.sh`. Three of its checks
move into core; the fourth (spend) cannot. Migration 0042.
- **The claim race (item 1).** With 24 tape pods claiming at once about half got "no job to claim"
  while 195 were claimable. The claim was `UPDATE … WHERE job_id = (SELECT … LIMIT 1 FOR UPDATE SKIP
  LOCKED) AND state = 'QUEUED'`. Under READ COMMITTED a row another claim leased and committed after
  this statement's snapshot is locked at its newest version and re-checked against the locking scan's
  own conditions (PostgreSQL's EvalPlanQual, "UPDATE, DELETE, SELECT FOR UPDATE … the second updater
  … re-evaluate its WHERE clause using the updated version of the row", docs §13.2.1, as known; not
  re-read online). The inner scan's only conditions were the job id's membership in the view (read
  from the snapshot) and the priority, so the leased row passed, and the outer `state = 'QUEUED'`
  dropped it: the claim returned nothing. **Fix:** `j.state = 'QUEUED'` in the inner scan, so the
  re-check fails and the scan goes on to the next claimable row. Then, if nothing was leased while the
  view still shows work, the claim looks again with a fresh statement (`work::CLAIM_TRIES`, 3: a row
  that became claimable after the snapshot, a claim rolled back); work still claimable after that is
  kept as a miss (`core.claim_miss`: kind, build, worker, daily, how many claimable). **Measured:**
  `claims_at_once_each_lease_a_job_while_any_is_claimable` (1,759 real calendar sessions, one tape job
  each; 8 rounds of 32 claims at once, then 32 claims over the last 10): before the fix 3 of 3 runs
  failed in round 0 or 1 (30 or 31 of 32 leased); after, 4 of 4 with the inner condition alone, every
  claim leasing a distinct job, exactly 10 of the last 10, no job twice. The test needed the long
  queue: over 147 jobs the statement was too quick for the race to show. Lock order unchanged (C-064).
- **Watch problems (item 3, C-050's kinds; one alert, one "Resolved", never a ping):**
  - `STALLED` (key `queue`): claimable work (`core.claimable_job`, so not while paused or with no
    admitted build) and no live lease for **15 minutes** (the owner's number: a node's start and a
    pod's claim take minutes, a Job out of completions or KEDA not starting pods never ends). The
    clock is the later of when the watch first saw it (`core.stall_seen`, one row) and the last lease
    granted or ended, so pods that claim and die keep restarting it (their failures are
    `JOB_FAILED`'s). **30 minutes when every claimable job is a daily run's:** CronJob `daily` starts
    at 07:45 New York, 15 minutes after the 07:30 queueing (C-051), and its node has to start; 15
    would alert every morning until KEDA replaces the CronJob. Resolves when a lease is live.
    **Amended 2026-11-22 (C-068; audit opsurface ops.md 8 and 5): per kind, and the chain.** One
    live lease of any kind cleared the clock, so a day block renewing its lease for a day hid tapes
    or passes with no pod (Pending for a node, or failing before they claim: a Secret key missing, a
    login refused), and work all waiting on something nothing would do was no stall. Now one problem
    per kind (key `TAPE`, `DAY_BLOCK`, `ORDERED_PASS`): claimable work of the kind and no live lease
    of the kind, the clock per kind (`core.stall_seen` keyed by kind, migration 0049). And the chain
    (key `chain`): nothing claimable, no live lease, the queue not paused and jobs of a running build
    queued, for 15 minutes; not while a pass of a running build stands FAILED (it holds the later
    passes and is `JOB_FAILED`, one alert for one cause). The claimability view is now read every
    minute unless every kind holds a lease (it was skipped whenever any did); KEDA reads it four
    times every 30 s already.
  - `CLAIMS_EMPTY` (key `claims`): **at least 3 misses in 10 minutes** while work of their kind and
    build (and priority, for a daily worker) is **still claimable at the check**, open while any
    recurs with the work still there. The race made about 12 a minute. A miss whose work others were
    leasing at that instant (counted claimable by the claim, leased a moment later) is not claimable
    at the check, so it opens nothing; after the fix a real one means pods leave while work waits.
    Misses are kept 7 days.
  - **Spend against the ceiling: not in core.** Core's own data (leases) cannot see a node that runs
    without a worker, the costliest failure (8 idle nodes on 2026-11-22), nor the core node, the
    volume or Spaces; DigitalOcean's month-to-date usage needs a token, which core does not hold
    (owner's rule). It stays the operator's (`health.sh`) and item 4's hard caps.
  - Not built here, as asked: idle worker nodes (the autoscaler's, item 2). Left in `health.sh`:
    pod errors' last lines and day-worker memory (worker logs, which core does not hold; a failure
    reaches core as `fail`/evidence, an OOM kill as an expired lease).
- **The progress channel (owner, 2026-11-22).** `VYREON_CORE_PROGRESS_WEBHOOK_FILE` (optional;
  Secret `vyreon-core-progress-webhook`, key `webhook`, mounted as the alerts webhook is); unset or
  absent, nothing is composed or posted for it. Every **30 minutes** (`progress::WINDOW_MINUTES`) core
  composes the window since the last from its own rows and queues the posts with the window
  (`core.progress_window`), in one transaction: each day published (its day-local revision, which
  completes a block's day): slots, with a value, withheld whole by reason (provider input, engine
  fault: C-050's convention, `revision_tally`), its reference check if one has come (else "not in
  yet"; checks arriving later get their own line), the minutes the day took in its block (from the
  previous day's publication under the lease, or the lease's grant), the block and its worker; each
  block started (lease granted) with its worker and attempt; **every line core logged** in the window
  (blocks done, now with the block's minutes from its first lease; days set aside with cause; dates
  omitted; builds admitted or withdrawn; retirements; pauses); the queue's counts by kind (done in the
  window, done of all, running, waiting, failed; builds that run; tape verify jobs left out). A window
  with nothing done posts nothing (recorded, so the cadence holds). **Cap:** each post at most 1,900
  characters, at most 3 a window, the rest counted with `vyreon-core log 100`. `vyreon-core progress`
  prints the last 30 minutes as the channel would. Not included: worker memory (worker logs), spend.
- **Delivery.** `core.notice.channel` (`alerts` | `progress`); each channel has its own sender task,
  webhook and order (`notice::next_on`, `send_unsent_on`): a progress post that fails stops only the
  progress sender and never holds back or repeats an alert; the same silent payload (`flags: 4096`,
  `allowed_mentions: {parse: []}`), `wait=true`, unknown-outcome window and retry as C-050's. Progress
  posts not delivered within **6 hours** are marked not posted (a backlog after an outage is history
  the log keeps). Composing runs in its own task, so counting a window's bodies never delays the watch.
- **An ordinary day:** the claim leases the same job it did (the earliest claimable); with one pod,
  nothing differs. Nothing new is posted to the alerts channel unless work stalls or pods leave while
  it waits; the block-done log line gains " in N min". With the progress webhook set, about one post
  each half hour while blocks run (a day block's two days, its start and finish, the counts), nothing
  while idle. Measurements, bodies and the reader API are unchanged (core computes nothing).
- **Not verified on the cluster:** the race fix on 24 real pods, KEDA's interaction with STALLED, the
  progress channel's real posts (its webhook's silent test post answered 204, MILESTONES).
- Tests: `core-db/tests/work.rs` `claims_at_once_each_lease_a_job_while_any_is_claimable`,
  `a_claim_that_finds_only_locked_work_is_kept_as_a_miss`,
  `the_progress_channel_says_what_moved_every_half_hour` (the real slice's 2025-12-10 published under a
  block's lease); `core-db/tests/watch.rs` `claimable_work_with_no_worker_for_a_quarter_hour_is_a_stall`,
  `workers_leaving_while_work_waits_are_a_problem`; `core-api/tests/notices.rs`
  `progress_posts_go_their_own_way_and_never_hold_an_alert`; unit `progress::tests` (the day line on the
  B0 census report's real counts, the split and cap). `a_last_failure_and_a_provider_burst_…` now has a
  worker claim the retried blocks (else they would be a stall, correctly).
- **Amended 2026-11-22: prebuild audit round 2 of this branch** (`round2/core-watch.md`, a486c53, 16
  findings, a retention note, a suspicion; each re-verified against the code before it was fixed,
  all real; 1 and 3 are C-064's amendment above). Migrations 0043–0045.
  - *A claim misses only work no other claim holds (6, 8).* The claim counted rows other claims held
    as claimable and kept a miss after its tries, relying on the watch's later count; that count
    could read an uncommitted winner's job as queued, or a different job queued since, and alert on
    healthy concurrency (6); and a row released by a rolled-back claim between the last try and the
    count made a miss and a 204 while the job waited (8). Now, after a try leases nothing, the claim
    looks for a claimable job FOR KEY SHARE SKIP LOCKED (which skips exactly the rows claims hold
    FOR UPDATE): none, and the answer is "nothing", true as of that look, with no miss; one, and it
    tries again holding it. Only when a try fails again while it holds such a job, after
    `CLAIM_TRIES`, is a miss kept, naming the job (`core.claim_miss.job_id`, 0043). The watch counts
    a miss only while that same job is claimable. A miss now means a pod left while work no claim
    was taking waited. (The residual: a claim in flight that rolls back after another claim's
    look; that worker answered truly and exits; the job is the next claim's, and STALLED if none
    comes.)
  - *The alert's text is the same for the same rows (16):* misses ordered by count, then kind,
    build and daily.
  - *The stall's clock starts no earlier than the work became claimable (7):* the later of the
    watch's first sight, the last lease granted or ended, the queue's last resume
    (`queue_control.changed_at`, now stamped on the clock), the oldest claimable job's queueing and
    the earliest admission of a build with claimable work, so a watch restart over an overnight
    pause does not alert on the resumed queue at once. *The suspicion:* a live lease is checked
    first, and the claimability view is read only when none is live (the check holds the problem
    lock a publish opening NOT_DERIVED waits for). Its duration at phase-1 size is not measured.
  - *Progress binds a reference check to both revisions it checked (2, C-054 amended 2026-11-20)*
    and states reference errors beside the verdict, never as agreement (10): "reference check agrees
    (91,066 comparisons; 9 reference errors not judged)". A report that comes in for revisions no
    longer published says so ("(revisions B and L, since replaced)").
  - *What published a day is recorded (11):* a revision published under a lease records it in the
    same transaction (`core.lease_revision`, 0044; none by hand). A day line names a block and its
    minutes only from that lease (from its previous day-local revision, or its grant); a day
    published by hand has neither. Revisions published before 0044 have no row.
  - *Done in the window (12):* a job DONE now and finished in the window, or one whose lease ended
    DONE in it (an ordered pass queued again by a later publish has no `finished_at`).
  - *An event committed after its window is in the next (9):* events are stamped inside their
    transactions (a pause notice with its transaction's start; a publish before its commit), so one
    could commit after the window covering its time was composed, and the next left it out by its
    time. A window now records what it stated (`core.progress_shown`, 0045) and takes every event not
    yet stated from `STALE_HOURS` (6) before its start, never before the first window's start.
  - *Retention:* windows, what they stated, and progress posts done with (delivered or given up)
    are kept 7 days (`progress::KEEP_DAYS`, as claim misses); the newest window stays whatever its
    age (the next starts at its end).
  - *Secrets (4, 5).* A setting that cannot be read is named, never printed: the webhook files, the
    connection string's file, any numeric or date setting (the webhook URL put in the setting itself
    by mistake was printed whole). A claim takes a worker name only as a host name: 1 to 63 letters,
    digits, '.', '_' or '-', beginning with a letter or digit (an RFC 1123 label's length; the
    engine's worker names itself `VYREON_WORKER_NAME` or its host name, the cluster's pods
    `v-block-1102-0-wqlv9`); else 422, the name not repeated. So no URL, `key=value`, header or
    spaced text reaches the lease, a notice, Discord or `vyreon-core progress`.
  - *Delivery (13, 14, 15).* The sender takes a pooled connection for each database step, never
    across a post or a rate limit's wait, so a slow webhook holds no connection the other sender or
    the watch needs. The six-hour cutoff is checked before each post, not once a batch (a post can
    still go out up to one post's time, 20 s plus a rate-limit wait, after it). A line longer than a
    post is cut to fit with the cut counted ("… (N characters cut)"), no post is the header alone,
    and the sender's own cut is counted the same way.
  - **An ordinary day:** measurements, bodies and the reader API unchanged (core computes nothing). A
    lease's expiry is the same to the millisecond. Claims lease the same jobs; a claim that finds only
    work other claims are taking answers at once instead of after three looks, and keeps no miss.
    The watch reads the claimability view only when no lease is live. Progress lines read as before,
    except a day line's check gains "; N reference errors not judged" when the suite had any, and a
    day published by hand names no block. Each window writes a few rows to `core.progress_shown`;
    rows older than a week go.
  - **Not verified on the cluster:** none of this has run there; the claim's look under 24 real
    pods; the watch's duration at phase-1 size. Tests: `core-db/tests/work.rs`
    `a_claim_misses_only_work_no_other_claim_holds` (was `…_kept_as_a_miss`),
    `progress_states_a_check_only_of_the_revisions_it_checked` (the B0 account, with 9 reference
    errors as build 48d87154's suite had on 11-02), `progress_credits_a_day_only_to_the_lease_that_published_it`,
    `a_pass_done_then_queued_again_counts_as_done_in_its_window`,
    `an_event_committed_after_its_window_is_in_the_next_and_windows_are_kept_a_week`;
    `core-db/tests/watch.rs` `workers_leaving_while_work_waits_are_a_problem` (amended),
    `a_stall_counts_from_when_the_queue_was_resumed`; `core-api/tests/notices.rs`
    `a_slow_progress_webhook_holds_no_connection_and_posts_nothing_past_its_deadline`;
    `core-api/tests/worker_api.rs` (a URL as a worker's name: 422); unit `work::tests`,
    `progress::tests::a_line_longer_than_a_post_is_cut_and_counted`, `vyreon-core` `tests::a_setting_that_cannot_be_read_is_named_never_printed`.

## C-066 KEDA starts the workers from the queue; pool `day` autoscales; caps instead of judgement (2026-11-22; MILESTONES "Before the full build" items 2 and 4)
*Status (2026-11-29): its pool names, memory and priority superseded by C-068 (plan line 5.12, from `checks/decision-audit/remaining-2026-11-28.md` 3.3 (c) row 11, PROVEN texts).*
The test block's tapes needed an operator to size Jobs, count completions and delete idle nodes
(8 idle nodes on 2026-11-22). Written, not applied: `deploy/k8s/50-keda.yaml`, migration 0046,
runbook `deploy/k8s/README.md` "Workers from the queue".
- **One ScaledJob per kind, and the daily block apart.** `tape`, `day-block`, `ordered-pass`, and
  `day-block-daily`: a backfill of 12 blocks of about 35 hours each can hold every slot for a day
  and more, and the CronJob gave the daily session a node of its own; its pod claims daily work
  only (`VYREON_WORKER_DAILY` "0"), and `day-block` counts only the other blocks, so the two never
  start a pod each for one job. Tapes and passes count every priority (the daily tape is minutes;
  the daily pass waits for the backfill's passes by the claim's rule, C-051).
- **The trigger counts what a worker of the build can claim:** `core.claimable_count(kind, build,
  daily)` over `core.claimable_job` with the claim's own filters (`work::claim_as`). Per build,
  because workers claim only their own build's jobs: another admitted build's claimable work (today
  914ffed7's ordered passes) would start pods that find nothing. A function, SECURITY DEFINER with a
  fixed search_path, executable only by the group `vyreon_scaler`: the view calls invoker-rights
  functions, which PostgreSQL checks as the caller (CREATE VIEW, Notes), so SELECT on the view would
  need SELECT on the store's tables. The existing `vyreon_ordered_pass` login reads the published
  store and not `core`; it is not reused. Its own login `vyreon_keda`; Secret `vyreon-scaler-pg` in
  `vyreon` (a namespaced TriggerAuthentication reads its own namespace: KEDA 2.21
  `resolver.getTriggerAuthSpec`). The owner of the migrations cannot create roles: the bootstrap
  does (`10-postgres.yaml`), and on this cluster a superuser once, before the image with 0046.
- **One pod per claimable job.** `targetQueryValue` 1, `scalingStrategy: accurate` (KEDA 2.21
  `scale_jobs.go`: min(count - pending Jobs, cap - unfinished Jobs)): a claimed job leaves the count,
  and a Job is pending until its pod runs, so a pod waiting minutes for a node holds back every
  later poll. The residual: a poll in the moment between a pod starting and its claim (0.9 s on
  2026-11-22's day pod) starts one extra pod, which finds nothing (no miss, C-065) and exits.
  `pollingInterval` 30 s.
- **Each Job one pod, `backoffLimit: 0`:** the job goes back to core's queue on failure and the next
  poll starts a pod for it; core's attempts are the retry (C-035), and a Kubernetes retry beside
  them would start a second pod for one job. C-040 holds: no Job-wide limit over several pods.
  `activeDeadlineSeconds` (tape 2 h, block 72 h, daily block 23 h, pass 6 h) so a stuck pod that still
  heartbeats cannot hold a node for ever; a stopped block resumes at its next session.
- **`rollout.strategy: gradual`:** KEDA's default deletes running Jobs when a ScaledJob changes.
  Jobs are owned by their ScaledJob: deleting one (or KEDA's CRDs) deletes its running Jobs (runbook).
- **Caps (item 4):** tapes 24 (3 a node, 8 nodes: the test block's tape run); blocks 12 (the owner's
  rule, nodes only while the request budget has headroom: one node averaged 101 requests a minute
  with bursts of 500-760, core grants at most 1,900, so 12 average about 64% and their bursts wait in
  core's budget); daily block 1; pass 1 (C-046). Pool `day`: autoscaled, min 0, max 13: the hard
  cost cap, $2.17 an hour. Pods name pool `day` (pool `day-intel` carries the same label and taint; amended 2026-11-22: `day-std` replaced, its size no longer offered in nyc1).
- **Scale to zero:** DigitalOcean's autoscaling page (updated 2026-10-29) supports a pool at 0; the
  doctl `node-pool create` reference still says "Scale-to-zero is not supported". The API's answer
  and the first run decide (runbook). The autoscaler's template for an empty `day` pool (read from
  the API) carries the pool's label, node-pool label and taint, so a pending worker pod brings up a
  node.
- **CronJob `daily` (C-051) is superseded** once KEDA runs the daily build: both would start pods for
  the same session (and the CronJob's first pod waits 30 minutes for nothing); KEDA starts nothing on
  an empty morning. Kept as the fallback. C-065's 30-minute STALLED allowance for daily-only work
  was the CronJob's gap; 15 would do under KEDA (not changed).
- **KEDA:** 2.21.1, the release manifest applied with `kubectl apply --server-side` (no Helm),
  pinned by its SHA-256; tested on Kubernetes 1.34-1.36 (KEDA's compatibility table; the cluster
  runs 1.36.5); three Deployments of 100m CPU and 100 MiB requested each on the core node.
- **Not verified:** everything on the cluster (the runbook's step 10 is the proof: the test block
  recomputed by KEDA alone); `sslmode=require` against CloudNativePG's server certificate (the
  workers connect without TLS today); KEDA's real memory on the core node; Postgres's cost of the
  four counts every 30 s (the view's per-pass functions over ~600 queued passes).
- **Amended 2026-11-22 (C-068; audit opsurface ops.md 5, 6, 15 and the pass suspicion):** pods
  prefer pool `day` and may run on `day-std` (the Intel fallback, node affinity); the daily block
  has PriorityClass `vyreon-daily` (preempts) above `vyreon-backfill-block` (preempts nothing) above
  tapes and passes; the ordered pass has a 6Gi memory limit and a 2 h deadline; KEDA 2.21 has no
  limit on a ScaledJob's failed Jobs, so a pod failing before it claims is seen as its kind's
  `STALLED`; CronJob `daily` is applied suspended. See C-068.
- Tests: `core-db/tests/work.rs` `the_scaler_counts_what_a_worker_of_the_build_can_claim_and_reads_nothing_else`
  (the count equals `work::status`'s claimable per kind at each step on the real slice, per build,
  daily apart, zero when paused; the login cannot read `core.claimable_job`, `core.job`,
  `vyreon.day_revision` or call `core.build_runs`). The manifest checked against KEDA 2.21.1's CRD
  schemas (no unknown fields).

## C-067 Backups by CloudNativePG's Barman Cloud plugin to a bucket of their own; the volume to 250 GiB (owner, 2026-11-17, 11-21 and 11-22)
Owner: "given that recomputation has a known time and money cost its actually WORTH backing shit
up" (11-17); as soon as the test block is stored (11-21); with the KEDA rollout, before the full
build, and the volume grown 120 -> 250 GB (11-22). Written, not applied: `10-postgres.yaml`,
`15-backup.yaml`, `ops/backup-now.yaml`, `ops/restore-drill.yaml`, `ops/drill-counts.sql`, runbook
`deploy/k8s/README.md` "Backups and the volume".
- **The plugin, not the in-tree `barmanObjectStore`.** The cluster runs CloudNativePG 1.30.1; its
  docs deprecate native Barman Cloud since 1.26 and remove it from 1.32 ("You must migrate to the
  plugin before upgrading to 1.32"; https://cloudnative-pg.io/docs/1.30/appendixes/backup_barmanobjectstore).
  Plugin v0.16.0 needs CloudNativePG >= 1.30 and cert-manager (v1.21.3, Kubernetes 1.33-1.36),
  both pinned by SHA-256. The cost: cert-manager on the core node, kept for the plugin's 90-day
  certificates. The in-tree path would work until 1.31 and then need a migration, a second
  Postgres restart.
- **What:** continuous WAL archiving (gzip) and a full base backup each Sunday 09:00 UTC (02:00 MT,
  no daily session queued), retention a 30-day recovery window (about six fulls held), to
  `s3://vyreon-pg-backup/` at `https://nyc3.digitaloceanspaces.com`, path-style as core's archive
  (C-052). A bucket used for nothing else, a limited Read/Write/Delete key for it alone (the
  retention deletes); Secret `vyreon-backup-spaces` made by hand from files. Not `vyreon-data`:
  core never deletes there (C-052), the backup key must delete, and a key that can delete backups
  should not reach the perishables (nor core's key the backups). The
  boto3 checksum variables (`when_required`) the plugin documents for S3-compatible stores are set.
- **The volume:** 250 GiB, `VYREON_CORE_VOLUME_GIB` with it. Online: StorageClass
  `do-block-storage` allows expansion, `resizeInUseVolumes` is on, and 60 -> 120 GiB on 2026-11-16
  ran without restarting Postgres. Applied with a patch of the size alone, before the plugin.
- **One restart:** adding the plugin recreates the Postgres pod (a rolling update; one instance,
  so a minute or two down). Done with the queue paused and no worker running, best inside the KEDA
  rollout. Core is not restarted by it (readiness, C-053).
- **The drill:** a temporary cluster `vyreon-pg-drill` in the same namespace, recovered from the
  latest base backup and all WAL (no archiving of its own, so it never writes to the bucket); per
  month day revisions by state and measurement rows with an XOR digest of their body hashes,
  diffed against the source frozen by `queue pause`; then deleted. About $0 and 30-45 minutes at
  today's ~8 GB; a `day` node and an hour or two at ~150 GB.
- **Cost:** volume +$13 a month. Spaces: the $5 subscription (250 GiB, 1 TiB out) is already paid
  for `vyreon-data` and shared; today's backups (~25-50 GB) fit; after phase 1 (~150 GB, ~0.5-1.2
  TB held) about $5-20 a month beyond it at $0.02 a GiB. Measured after the first week.
- **Not verified:** everything on the cluster (the drill is the proof); Spaces' answers to
  barman-cloud through boto3 (the checksum variables are the documented workaround, not tested
  here); the sidecar's CPU during the weekly gzip of ~150 GB on the 4-vCPU core node; the backup
  sizes above. **Open:** a failing archive keeps WAL in `pg_wal`, which `DATABASE_FULL`
  (`pg_database_size`) does not count; until the watch reads `pg_stat_archiver`, the runbook's
  check is manual.
- **Amended 2026-11-22 (C-068; audit opsurface ops.md 2): the watch reads the WAL and the backups.**
  The open item above is closed: `DATABASE_FULL` counts every database and `pg_wal`; `WAL_ARCHIVING`
  and `BACKUP_STALE` are new problems; core's login holds `pg_monitor` (granted once by a
  superuser, README B0). See C-068.

## C-068 The operational failure-surface audit (2026-11-22; audit `opsurface/ops.md`, core 550e76e, engine 090d7aea)
The owner's audit of the build's operation before the recompute (MILESTONES "Before the recompute"):
scale, KEDA and the autoscaler, external dependencies, ordering over the full range, recovery by the
owner from the runbooks. Every real finding fixed; finding 14 is the engine's. Migration 0047.
- **1 and 4: a build's unfinished work is handed to its successor, once (`build hand-over`).** The
  rollout withdraws 914ffed7, which holds the 597 ordered passes of the whole range and, after the
  test block, any queued tape or block. Withdrawn, its queued passes were claimed by no worker (KEDA
  counts the successor's jobs only, C-066), and its queued tapes and blocks held the successor for
  ever: a block claims only when no earlier tape is unfinished, a pass only when no day block before
  it is unfinished, and a schedule over them is refused as an overlap. `vyreon-core build hand-over
  (--preview | --expect <token>) <from> <to> <reason>`: with `from` withdrawn (or never admitted) and
  `to` admitted, every unfinished job of `from` (QUEUED or FAILED, not a tape verify job, which
  holds nothing back) is cancelled and the same work queued under `to` with fresh attempts and the
  old priority and scope: a tape and a pass for their session, a block from its next session (the
  days it did become a DONE job of `from`, as `requeue` keeps them when a day is set aside). A
  FAILED job is carried too: 0038 makes a withdrawn build's ended block a day still to come, so a
  set-aside day left under the old build would hold the successor's passes; the new image is its
  next attempt. One transaction under the publish and scheduler locks; `--preview` rolls it back and
  prints every job with a token over the old jobs, their states and sessions; the hand-over takes
  `--expect <token>` and is refused if anything moved since (C-063's rule for `days retire`). Once:
  afterwards `from` holds nothing unfinished and a second hand-over is refused. Recorded in
  `core.hand_over` and `core.hand_over_job` (old job, new job) and the log. C-062's replacement of a
  not-running build's pass on schedule is unchanged and agrees with it (an ordered pass is one per
  session, 0032). **The claim's gates are not relaxed for withdrawn builds:** a block must not run
  before every tape it reads (an old build's unfinished tape is a tape cache not yet stored), and a
  pass must not run before the block that computes an earlier day; ignoring the old jobs would
  publish history that skipped days still to come (C-037 would derive it again, at the cost of
  every later pass) or withhold for a missing tape. The hand-over makes the successor own the work
  explicitly instead. Test `a_withdrawn_builds_unfinished_work_is_handed_to_its_successor_once`;
  the command line `the_hand_over_command_line_is_read_whole_before_anything_moves`.
- **13:** C-035 amended (above): a lost lease is free twice per session.
- **8, and 5's third part:** C-065 amended (`STALLED` per kind, and the chain). A pod that fails
  before it claims never charges an attempt, so its kind's stall is how the channel sees it. Test
  `a_stall_is_per_kind_and_a_waiting_chain_is_one`.
- **9: the key alarm clears only on work that calls the provider.** `PROVIDER_AUTH` (a 401 or 403 in
  a stop's evidence) cleared on any revision published or any job finished after it, an ordered pass
  among them (no provider call) and a revision of a worker started before the refusal (which proves
  nothing of the key now). It now clears only when a tape or day-block lease granted after the
  refusal (its worker read the key file after it) finishes, or publishes a day's base under that
  lease (`core.lease_revision`, 0044). Test `a_refused_key_is_cleared_only_by_work_that_calls_the_provider`.
- **10: `JOB_FAILED` names the final lease's cause**, its evidence or the lease's own failure, as the
  reader does (`core.job_failure_cause`): the newest evidence of any attempt named an earlier
  attempt's provider error when the final worker stopped without evidence. Test
  `a_final_failure_is_named_by_its_final_lease`.
- **2: WAL archiving, the WAL's size and the base backups are watched** (C-067 amended; migration
  0050; `watch::storage`, `watch::storage_found`). With the volume set (production): `DATABASE_FULL`
  is every database plus `pg_wal` against the volume (a failing archive grows `pg_wal`, which
  `pg_database_size` never counted). `WAL_ARCHIVING` (key `archiver`) when `pg_stat_archiver`'s last
  failure is after its last success and nothing was archived for `ARCHIVE_STALE_MINUTES` (15), or a
  finished WAL file (`.ready` in `pg_ls_archive_statusdir`) has waited 30 minutes; "no success for N
  minutes" alone would alert on an idle database, which closes a segment only when it writes. The
  15: CloudNativePG's `archive_timeout` is 5 minutes, so three segments missed; a plain default.
  `BACKUP_STALE` when the newest base backup is older than `VYREON_CORE_BACKUP_MAX_DAYS` (8: the
  weekly schedule plus a day) or none is recorded. Read from the server itself, no cloud credential
  in core: `pg_backup_stop` writes a backup history file (`<segment>.<offset>.backup`) into `pg_wal`
  and removes the older ones once archived (PostgreSQL 16 `do_pg_backup_stop`, `CleanupBackupHistory`,
  as known; not re-read online), so the newest one's time is the newest base backup's end; that the
  plugin's backups (barman-cloud-backup over the backup API) leave one is to be seen on the first
  backup (README B8). The volume's free space as the filesystem says is not readable from SQL
  without a superuser program; the sum of every database and the WAL is what the volume holds, less
  the filesystem's own overhead, which the 20% margin covers. `pg_ls_waldir` and
  `pg_ls_archive_statusdir` need `pg_monitor`: granted to `vyreon` by the bootstrap
  (`10-postgres.yaml`) and once by hand on this cluster (README B0); without it the watch says so
  (`WAL_ARCHIVING` key `unreadable`) and judges the volume on the data alone, never silently. Tests
  `a_failing_archive_and_a_stale_backup_are_problems_before_the_volume_fills` (the logic on the 250 GiB
  volume) and `the_watch_reads_the_wal_the_archiver_and_the_base_backups` (the readings on a real
  server). Not verified: the plugin's backup history file and the archiver's statistics under the
  plugin (both at B7/B8).
- **12: the request ledger states its limits and the grants never released.** `vyreon-core budget
  [hours]` (`budget::ledger`, `budget::unreleased`): the busiest minutes with the requests reported
  (booked at release) and the requests of leases granted then and never released (a dead worker, a
  lost release), and the count of such leases. The runbook's scaling criterion (README "The caps")
  now reads the two together as an upper bound, beside Intrinio's own usage. The budget's rule is
  unchanged (an unreleased lease is held at its full size). Test `the_ledger_shows_the_grants_never_released`.
- **Suspicion (the core node under 12 publishers): an upload holds no connection while it spools.**
  `POST /worker/v1/days` took a pool connection before its body arrived and kept it through the
  upload (minutes for ~200 MB) and the wait for the bundle before it: twelve publishing nodes held
  twelve of the pool's sixteen. It now takes one to name its caller, returns it, and takes one again
  only to publish (one at a time, under the publish mutex) or to pause on a refused bundle. The pool
  is 32 (PostgreSQL's limit is CloudNativePG's default 100): 24 tape pods, 13 blocks and a pass
  heartbeat and draw from the budget, each a statement or two. Test
  `an_upload_holds_no_connection_while_its_body_arrives` (a pool of one; fails on the old handler).
  Not measured: the core node's memory with Postgres, KEDA and core under twelve publishers (the
  recompute on two nodes, then the full build, are the measurement).
- **3 and 11: the operator's scripts fail closed.** `ops/do.sh` treats any answer but 2xx as an error
  (exit 1, the status and the start of DigitalOcean's message on stderr; the token goes to curl as a
  header file, not its command line). `ops/delete-idle.sh` deletes nothing and exits 1 when the worker
  pods or DigitalOcean's node list cannot be read (an expired kubeconfig no longer reads as "no busy
  node"); it never deletes a node with an unfinished worker pod, drains a node with only finished
  ones, skips the drain only on a node with no worker pod, leaves a node under 15 minutes old or not
  running (it may be coming up for a pending pod), and reports every refused deletion (exit 1).
  `ops/health.sh` says "spend: unreadable" on an error answer or an answer without the figure, never
  $0.00, and says when the pods or core cannot be read. Checked with stand-in `curl`, `kubectl` and
  DigitalOcean answers (a 401, a pool list of four nodes, one refused deletion), not on the account.
- **5: startup failures.** The runbook's `vyreon-worker` Secret has `fred-key` (the tape and day
  pods mount it), with a check of the keys' names; `doctl registry docker-config` loses the
  `--read-only` flag doctl does not have (read-only is its default). KEDA 2.21.1's ScaledJob has no
  backoff and no limit on failed Jobs (its CRD's spec fields read from the release manifest:
  pollingInterval, min/maxReplicaCount, the two history limits, rollout, scalingStrategy, triggers,
  envSourceContainerName, jobTargetRef), and a Job already runs one pod with no retry, so a pod that
  fails before it claims is replaced every poll while its job is claimable, bounded by the cap and
  the nodes. It is seen as that kind's `STALLED` (8), on `ops/health.sh` (failed Jobs per ScaledJob
  in the last hour, pods stuck before running) and in `failedJobsHistoryLimit`'s 30 kept Jobs;
  stopped by pausing the ScaledJob (runbook). A missing Secret key leaves the pod in
  `CreateContainerConfigError`, pending, which KEDA counts, so that case makes no loop.
- **6: the AMD stockout and the daily node.** Pods prefer pool `day` and allow `day-std` (required
  affinity on the pool label, preferred `day`). The autoscaler backs a pool off after a failed
  scale-up and grows another that fits; which one it grows when both can is its expander's, which
  DigitalOcean does not document: checked on the first runs. `day-std` autoscaled 0..13 in the
  runbook; nodes follow KEDA's capped pods, so about 13 between the pools in a build, and 26 only if
  KEDA's caps failed (a lower `day-std` maximum is the owner's call). The daily block: a
  PriorityClass, not a cap of 11 backfill blocks, because the cap reserves a Job slot and not the
  6 CPUs (tapes of 2 and passes of 1 could still fill the room); `vyreon-daily` (1000) preempts the
  lowest pods on one node (a tape or a pass, whose lease then expires, free of charge), a backfill
  block (`vyreon-backfill-block`, 100, preempts nothing) only when nothing lower stands anywhere.
  The daily tape is claimed ahead of the backfill's (priority 1); the daily block still waits for
  every unfinished earlier tape, rightly (it reads the tape history before its day): at most the
  backfill's tape phase, under 2 hours at the test block's rate.
- **7: production recovery is in the runbook** (README "Backups and the volume" D,
  `ops/recover-production.yaml`): the workers and core stopped, a new Cluster `vyreon-pg2` recovered
  from `vyreon-pg`'s backups and archiving under its own server name from the start (the plugin will
  not archive into a path holding another server's WAL, and the old history stays recoverable),
  core, KEDA and the pass's login repointed to `vyreon-pg2-rw`, the schedule and a base backup on the
  new cluster, a check before the ScaledJobs resume, then the new names committed. The drill stays
  a drill. Not verified: CloudNativePG's handling of the recovered owner's password (the runbook sets
  it if core cannot log in), and the whole procedure (a second drill run as D, on a copy, is the way
  to prove it: the owner's call, about an hour and a 250 GiB volume for it).
- **15: CronJob `daily` is applied suspended** (`suspend: true` in `40-daily.yaml`): applied as it
  was, it started a second worker beside KEDA's every morning. MILESTONES' launch line and the
  runbook's daily step say so.
- **The ordered pass's memory and time (suspicion):** a 6Gi limit (a pass beside a day block is
  killed by its own limit, not the block by the node's OOM killer; six times the ~1 GB estimate) and
  a 2 h deadline (seconds on the test block's 10 days), with the measurement plan in README "The
  caps": `memory.peak` and duration on the recompute and at ~100, 300 and 597 sessions; raise before
  going on if the peak passes 4 GiB or a pass 30 minutes. Five lost leases on one session leave it
  FAILED (C-035 amended), and later passes wait.

**Amended 2026-11-22 (audit round 2 of C-068, `opsurface/round2-core.md`).**
- **1: the successor is admitted after the hand-over, never before.** Between a withdrawal and a
  hand-over, an admitted successor's pod could claim a later day's pass (its own, under the claim's
  rule a withdrawn build's earlier pass holds nothing) and publish that day's history one prior
  reading short (`eligible_63 = 62`), visible to readers until the earlier day's pass republished
  it. Structurally safe order: `build hand-over` refuses a successor that is admitted or holds a
  live lease, and withdraws the old build itself, in its own transaction, when it still runs; the
  successor is admitted after it. No worker of either build runs between the withdrawal and the
  moment every moved job is the successor's. Runbook "Workers from the queue" 4 states the order.
- **6: a pass is carried only where the successor can run it** (C-064). A day published (by any
  build) in profile revisions the successor does not read is a day its pass cannot claim and that
  holds every later pass; the hand-over refuses while such a day has no day block (the old build's
  carried, or the successor's) to compute it again, naming the days. Test
  `a_hand_over_carries_no_pass_its_successor_cannot_run`.
- **11: the old build's tape verify jobs are cancelled, not carried** (recorded with no new job): a
  sample of the old build's caches, which held a schedule of the successor's tapes refused as an
  overlap.
- **7: the daily runs read their build again under the scheduler's lock**, which a hand-over holds:
  a tick that read the build admitted before a hand-over no longer queues its sessions under the
  withdrawn build (and marks them handled). Test
  `a_tick_waiting_on_a_hand_over_queues_nothing_under_the_withdrawn_build`.
- **13: a daily session's blocks are a stall group of their own** (`DAILY_BLOCK`, 30 minutes as
  before): they have their own ScaledJob, and twelve healthy backfill blocks' leases hid a broken
  `day-block-daily` for hours. Migration 0049's clock admits the group.
- **14: the chain counts only work that waits on something.** An ordered pass whose day is neither
  published for its build nor covered by an unfinished day block (a missing day whose block was
  cancelled, which holds nothing under C-062, or a day not scheduled yet) is not counted; a failed
  pass of a running build drops the passes from the count (they are `JOB_FAILED`'s) but no longer
  hides a day block or tape stuck behind a withdrawn build's tape. Test
  `a_stall_is_per_kind_and_a_waiting_chain_is_one` (both cases, and the daily group).
- **15: a tape clears the key alarm only if it stored a cache.** A replacement tape worker whose
  session's caches were all held already finishes without a request; its `DONE` lease no longer
  counts. A tape lease must have stored a tape cache (a body or the provider's absence) between its
  grant and its end. Test `a_refused_key_is_cleared_only_by_work_that_calls_the_provider`.
- **2, 3 and 16: the backups are judged on the plugin's own record, and nothing resolves without
  evidence** (replaces the backup history file above; migration 0051, `core.backup_evidence`;
  `core_api::backups`). Two of PostgreSQL's signs were false evidence: CloudNativePG 1.30.1 answers
  every WAL file archived when no archiver is configured (so `archived_count` grows and `.ready`
  clears with WAL going nowhere), and `pg_backup_stop` writes its history file before Barman has
  uploaded the label and written `backup.info` (a failed backup looked fresh). Core now reads,
  every 5 minutes, the database's Cluster (`spec.plugins`: a Barman Cloud WAL archiver naming an
  ObjectStore) and that ObjectStore's `status.serverRecoveryWindow.<server>`
  (`firstRecoverabilityPoint`, `lastSuccessfulBackupTime`, `lastFailedBackupTime`: the plugin's
  record of what is recoverable from the bucket; field names from plugin-barman-cloud v0.16.0's CRD)
  through the Kubernetes API, as its own ServiceAccount whose Role may only `get` those two kinds
  (`20-core.yaml`). The watch alerts on the absence of evidence: no record, a failed read or one
  older than 15 minutes is `BACKUP_STALE` "Backups unverified" (with why); no archiver is
  `WAL_ARCHIVING` "archiving is off"; no recovery window or a last success older than
  `VYREON_CORE_BACKUP_MAX_DAYS` is `BACKUP_STALE`. While the record cannot be read, an open "archiving
  is off" stays open; while the WAL cannot be read (no `pg_monitor`), an open `DATABASE_FULL` stays
  open ("cannot be judged"). `pg_stat_archiver`'s failures and waiting files still raise
  `WAL_ARCHIVING` (they are real failures when the plugin archives). The runbook's B7 proof is the
  WAL file in the bucket, not PostgreSQL's count. Tests
  `the_backups_are_judged_on_the_plugins_record_alone`, `the_backup_evidence_is_the_plugins_record`,
  `a_failing_archive_is_a_problem_before_the_volume_fills`. Not verified: the plugin keys its
  window by the server name (the B8 check), and the API read on the cluster.
- **17: the ledger's bound is a real one.** Usage booked at release (`core.request_usage`) splits one
  minute's requests across two when releases straddle its end, so "reported plus unreleased per
  minute" was no upper bound. `vyreon-core budget` now books each lease by its grant minute (used if
  released, its full size if not) and states "at most" for a minute as its and the previous minute's
  leases: a lease's requests are made within 35 s of its grant. Test
  `the_ledger_shows_the_grants_never_released`.
- **4: `delete-idle.sh` never deletes a node with a worker pod still to finish, and when in doubt
  deletes nothing.** A node is a candidate only if this kubeconfig's cluster shows it with the droplet
  id DigitalOcean records for it (another cluster's kubeconfig matches none: nothing deleted, exit 1).
  A candidate is cordoned before its pods are listed again, so no worker can be scheduled onto it
  between the check and the deletion; a pod not finished, or a listing that fails, uncordons it and
  leaves it; drain is skipped only with no worker pod at all. Checked with stand-in `kubectl` and
  DigitalOcean answers (a running pod, a finished one, none, a young node, a pod arriving at the
  cordon, another cluster's node list), not on the account.
- **19: `health.sh` says when the node list cannot be read**, never "0 worker, 0 other".
- **8: the recompute's command names the build the ScaledJobs run** (README "Workers from the queue"
  10), and `vyreon-core queue` lists jobs by kind, state **and build** (`work::status`), so who owns
  what is checked before KEDA is expected to start anything.
- **5 and 12: recovery.** A schedule made after the last archived WAL is lost without trace in the
  store: D5 compares `vyreon-core queue` (by build) with the schedules MILESTONES records and makes
  again what is missing. `ops/recover-production.yaml` takes the new Cluster's name and the lost
  server's on the command line (placeholders), and D repoints from the current names, so a second
  loss recovers from the current server's history, not the first one's.
- **10: the daily block never evicts a backfill block.** `vyreon-backfill-block` now has the daily
  class's value (1000) and preempts nothing; preemption takes only lower priorities, so the daily
  pod evicts tapes or passes where that makes room and otherwise waits for the autoscaler's node.
  In a stockout it waits (the deadline alert says so); the 6-CPU argument for a class over a cap of
  11 stands.
- **18: the cost bound is the pools' maxima.** With every cap working, tapes of later dates beside
  12 earlier blocks can hold up to 21 nodes (a tape does not fit beside a block), so README states
  `day` 13 plus `day-std`'s maximum as the cap that binds (13: $4.34 an hour; 6: $3.17; 0: no
  fallback).
- **Suspicion 20: the pass's memory request equals its limit, 3Gi.** A block (10Gi request) and a
  pass then fit the node's 13.3 GiB allocatable as scheduled, and under memory pressure the kubelet
  evicts pods above their requests first, never the pass; the block's own 14Gi limit above its
  request is as before. The measurement plan raises it at a 2 GiB peak; above 3.2Gi a pass no longer
  fits beside a block and takes a node of its own (a cost).


## C-069 The watch's failing part is a problem on the channel, and stops only itself; `/live` needs a completed tick (2026-11-23; audit `2026-11-23-core-gemini-trial`, Codex 8, Gemini 7, BLOCKS)
A failing `watch::tick` still refreshed `/live` (stamped before the tick, whatever its outcome) and
returned before the digest, so one persistent error (a read on `core.daily_session`, say) stopped the
daily queueing, every alert and the digest together, with the error in the service's log alone.
Migration 0052. Commits d46602f (code), 86b8f06 (tests).
- **Each part of the check runs on its own.** The check's thirteen parts (deadlines, the queue's
  pause, failed jobs, the provider, stalls, empty claims, the daily runs, the archive, reference
  checks, the volume, backups, the calendar's end, days not derived) each run in a savepoint of the
  check's one transaction (PostgreSQL 16 manual, SAVEPOINT / ROLLBACK TO SAVEPOINT). A part that
  fails is rolled back alone and becomes a `WATCH_FAILING` problem keyed by the part, its summary
  the error (one alert, restated each minute without a post, resolved when the part runs again).
  The open problems of the part's own kinds stay as they were: a part that could not look resolves
  nothing. The other parts run as before.
- **The tick's own parts likewise:** the check as a whole (its transaction, the problem lock, the
  open list), the digest and the weekly check each run whatever another's outcome and are recorded
  the same way, the check's outcome before the digest is composed (so a digest says what holds
  after it). A check that could not run still posts no digest (round w, 13) and is itself on the
  channel. A failed daily queueing is said in `DAILY_STOPPED` with its error, no longer "the
  service's log says why"; if the daily runs' check fails too, its `WATCH_FAILING` carries both
  errors.
- **`/live` is stamped after a tick completes**, never before: its checks ran and every failure is
  recorded. A watch that hangs, cannot run its checks (the check's transaction or the recording
  fails), or has ended (a panic) leaves `/live` behind and Kubernetes restarts core after
  `LIVE_WITHIN` (15 min) plus the probe's three failures. A failing part does not fail `/live`: a
  restart cures no failing query and would stop serving the workers, and the part is on the channel.
  Amends C-053 (round x, 5): a database down for longer than 15 minutes now restarts core too (the
  watch cannot tick without it); the new pod waits in its migrate step until the database answers,
  and nothing could be served meanwhile. A Postgres restart (a minute or two) stays the readiness
  probe's.
- **Not done here (Gemini 7's other two parts, below the brief):** the six background tasks' join
  handles are still dropped (the watch's own end is now caught by `/live`; the sender's, the sweeper's
  and the backups reader's are not), and one post Discord refuses with a 4xx is retried every 15 s
  ahead of every later post. Both are open for the next batch.
- Ordinary day: no change (no part fails; the same posts). Tests:
  `watch.rs::a_failing_part_of_the_check_stops_only_itself`, `a_failed_check_posts_no_digest`
  (now: the failed check is posted); `daily.rs::a_daily_table_that_cannot_be_read_is_said_and_the_other_checks_still_run`,
  `a_failed_queueing_is_a_problem_before_the_digest`;
  `notices.rs::a_core_whose_watch_cannot_check_is_not_live`.

## C-070 One PUBLISHED revision per layer of a day; a day block's day is done with both its bundles (2026-11-23; audit `2026-11-23-core-gemini-trial`, Gemini 1, BLOCKS; Codex 1, Gemini 2 and 11, latent)
- **A revision replaces the day's revision of its layer whatever its profile revision (Gemini 1).**
  Supersession was keyed on (date, profile revision), and 0002's unique index too: a build that
  bumped the base, day-local or history profile revision left the old revision PUBLISHED beside the
  new, and readers, the external checks, the digest's tallies and `core.base_without_day_local`
  read both. Not hit in production yet (phase 1 runs one set of profile revisions), but a derived
  recompute under a new history profile (MILESTONES Terms, "One pass") would hit it on every day.
  `publish::promote` now supersedes, in the publish's transaction, the day's PUBLISHED revision of
  the same profile and layer (base: `base_revision IS NULL`; day-local; history), as well as the
  same profile revision as before; what read it falls as after any republish (C-037). Migration
  0053 checks the store (a day with two PUBLISHED revisions of one layer stops it, naming at most
  20, since core does not choose which to keep), then adds the partial unique index
  `day_revision_one_published_layer (represented_date, profile_id, (base_revision IS NULL),
  day_local) WHERE state = 'PUBLISHED'`. 0002's index stays. Readers filter `state = 'PUBLISHED'`,
  so they serve one revision per layer with no change of their own. Commits 3c016c3, cfadcf1.
- **A day block's day is done only with its day-local revision (Codex 1, Gemini 2 and 11).**
  `work::day_done` checked the block's base only, and retry recognition (`published_before`) checked
  the job's last session but not its first: a stale bundle of another job's day of the same build
  was answered `already_published`, and a day could be done on a bare base that later passes read
  (C-064's error). `day_done` now refuses until a PUBLISHED day-local revision stands on the block's
  base ("published its base but no day-local revision on it"), and a bundle dated before the lease's
  first session goes to the full checks and is refused. The deployed worker already sends base,
  day-local, then done (vyreon-cli `day.rs` `publish_day` refuses any other order), so it is never
  refused by this. Commits 69c4a39, 7fc6818 (the archive, archive API and reference-check tests'
  blocks now publish their day-local revision before `day_done`, as the worker does).
- Tests: `publish.rs::a_bumped_profile_revision_replaces_its_layer_and_readers_serve_one`,
  `the_migration_names_a_day_with_two_published_revisions_of_one_layer`;
  `work.rs::the_ordered_pass_follows_the_published_days_one_at_a_time` (done refused on a base alone),
  `a_day_before_the_job_is_not_answered_as_already_published`.

### Rollout of C-069 and C-070 on a live core (phase 1 running)
1. **Check first (reads only):** `kubectl -n vyreon exec -i vyreon-pg-1 -c postgres -- psql -d vyreon
   -v ON_ERROR_STOP=1 < deploy/k8s/ops/precheck-c070.sql`. Check 1 (two PUBLISHED revisions of one
   layer) must print no row: 0053 stops on any, and core's migrate step then keeps core from
   starting (Recreate: the old pod is already gone), which stops the build. A row: retire that day
   and compute it again before deploying. Check 2 (bases without a day-local revision) should list
   only days a leased block is on now (`block_on_it` true); a row with `false` is a day already done
   on its base alone: retire it and compute it again.
2. **Deploy** the image with both containers (`kubectl set image ... core= migrate=`) as for
   C-065. Migrations apply in order, each in its own transaction: 0052 (problem kind, instant), then
   0053 (the check, then the index over `vyreon.day_revision`, a few thousand rows: milliseconds).
   Nothing else changes in the store; no worker or engine change is needed.
3. **Mid-build safety:** running workers are unaffected by the new rules (they send both bundles
   before done, and never a day before their job). Core's restart is the risk, as for any core
   deploy: a publish in flight is rolled back and retried by the worker after 15 s and 30 s (45 s in
   all); `day_done` is retried for about 75 s. Keep the restart short (the image pushed and its
   pull checked first) and avoid a moment when a block's upload is due; a publish that outlasts the
   restart can fail that day's attempt, which the queue retries (hours of a block's compute).
4. **After:** `/live` answers 200 within a minute; `vyreon-core problems` shows no `WATCH_FAILING`.
   **No image rollback** past 0052/0053 without undoing them by hand (an older binary refuses a
   database that holds a migration it lacks).

## C-071 The digest counts revisions in committed batches, a minute's budget at a time (2026-11-23; triage `2026-11-23-triage-r2`, C4 = G1, BLOCKS the ordered passes)
The 09:00 digest counted every revision of the last 24 hours not counted yet in one statement
(`INSERT … SELECT` over their bodies). Progress counts only bases and day-local revisions, so the
ordered passes' history revisions (one per session, ~597 in phase 1, within hours) would all land
there. A statement outliving `/live`'s 15 minutes (C-069) restarts core; the statement rolls back,
and the next minute starts it again: a restart loop. Pre-existing (not a C-069 regression); its
duration at phase-1 size was not measured.
- **Batches.** `watch::tally_batches` counts `TALLY_BATCH` (25, the triage's figure) revisions per
  statement, each committed on its own (the watch's client is outside a transaction). A batch is
  whole or absent (`ON CONFLICT DO NOTHING` on `revision_tally`'s key), so a kill loses at most the
  batch running, nothing is counted twice, and the next call goes on from there. Every layer is
  counted alike (base, day-local, history).
- **A minute's budget.** The digest and the weekly check count (`watch::tally_untallied`) for at
  most `TALLY_BUDGET` (5 minutes) a minute, one budget shared by both, stopping after the batch
  that ends past it; what is left is counted the next minute, which composes and queues the post
  once nothing is left. Composing counts only what was published since, within the same budget
  (`session_tallies` and the digest's own pass take it; past it, nothing is composed). The count
  runs after the open problems are read, as before, so a problem opened meanwhile still drops that
  composition (round v, 7; round w, 4).
- **Elsewhere:** `session_tallies` (digest and weekly check) first counts its sessions' uncounted
  revisions in batches, then reads in one statement as before (round x, 7); progress counts its
  days in the same batches (still inside its window's transaction, its own task). The CLI
  `vyreon-core digest` counts all, with no budget.
- **Ordinary day:** the same digest at 09:00 (a day's few revisions are one batch). On the passes'
  mornings the digest can come some minutes late (worst case one minute per batch: 597 revisions,
  24 batches); it never posts a partial count.
- **Round 3 (Codex 2026-11-23, `audits/2026-11-23-r3-core`, 4 items): bounded and visible.**
  1, 2. Every counting statement (the batches, their selection, and `session_tallies`' read) runs
  in its own transaction under `TALLY_LIMITS` (`SET LOCAL statement_timeout = '60s'`,
  `lock_timeout = '10s'`), well under `/live`'s 15 minutes: a batch that runs long or waits on a
  lock rolls back and is the digest's (or weekly check's) WATCH_FAILING problem (C-069), retried
  the next minute, instead of holding the tick until core is restarted. The worst tick is the
  budget plus one batch per counting call (each at most 60 s). 3. What is counted is what has no
  count (`tally_untallied`: every revision of the profile published by then, oldest first,
  `TALLY_BATCH` per transaction), not "the last 24 hours", so a later minute's moving cutoff never
  leaves one uncounted. 4. A post left for the next minute (budget spent before or during
  composing) is a part not run that minute: it neither opens nor resolves its problem; only a
  composed post resolves it. Not changed: the digest's lines still read the 24 hours to its
  minute, so a digest composed at 09:06 states nothing published 09:00 to 09:06 the day before
  (rare: only a late digest; its counts are kept).
- **Deploy:** code only, no migration, no setting. Takes effect with the next core image. The first
  digest after it counts every published revision with no count (bases and history revisions of
  any age, a bare base cheap), a few minutes a minute; how many wait:
  `SELECT count(*) FROM vyreon.day_revision d WHERE published_at IS NOT NULL AND NOT EXISTS (SELECT FROM core.revision_tally t WHERE t.revision_id = d.revision_id)`.
- Test: `watch.rs::the_digests_count_fails_within_its_limits_counts_what_is_left_and_resolves_only_on_a_digest`
  (round 3: a held count fails the tick's digest part in 10 s and the minute completes; a history
  revision published yesterday 09:02, outside the 09:30 minute's 24 hours, is counted; a minute
  out of budget leaves the problem open, the composing minute resolves it).
- Test: `watch.rs::the_digest_counts_the_ordered_passes_in_committed_batches_and_survives_a_kill`
  (597 sessions 2024-07-09..2026-11-20: the slice's real base and derived revisions of 2025-12-10
  with the engine's real faulted XLB body, re-dated as history revisions on bare bases; the count's
  connection terminated while its third batch waits, two batches kept, the rest counted once by the
  09:30 tick, each history revision 3 slots, 1 withheld for an engine fault).

## C-072 The owner's clock is fixed UTC−6; progress is terse (2026-11-24; owner's Discord; part 2, planned steps, retired the same day: see its last item)
(Amended by C-073's last item, "Both Discord channels at a glance": the progress post's shape and the alerts' effect and action lines.)
What the owner reads in Discord must answer "go look or running ok" at a glance (C-050, C-065).
Three things broke that during the hand-overs of 2026-11-23/24.
- **One owner zone, fixed UTC−6.** The owner's clock is UTC−6 all year (corrected 2026-11-11).
  Core rendered owner times and computed deadlines in tz-database `America/Edmonton`, whose meaning
  depends on the tz release a PostgreSQL image carries: older releases fall back to UTC−7 in winter
  (the cluster's "MT" ran one hour behind the owner's Discord on 2026-11-24; the laptop's tzdata
  does too), newer ones keep UTC−6 from 2026-11 (the test server's). Now `watch::ZONE` =
  `'Etc/GMT+6'`, the tz database's fixed UTC−6 zone (POSIX sign: "GMT+6" is six hours behind),
  the only definition: the watch's SQL, the progress windows, the CLI's printouts and
  `deploy/k8s/ops/health.sh` (`TZ=Etc/GMT+6`) read it; the label stays "MT". It works both ways in
  `AT TIME ZONE` (timestamptz → local for display; local → timestamptz for a deadline), checked on
  PostgreSQL 16 for January and July; a bare `'-06:00'` string does not (PostgreSQL reads it as a
  POSIX zone, UTC+6). Market times stay `America/New_York` (07:30 queueing, sessions).
  **Effect:** on a server whose tzdata says UTC−7 in winter, every deadline instant moves one hour
  earlier in winter than before (a Friday session's deadline, Saturday 20:00 MT, is 02:00 UTC
  Sunday, not 03:00), and the 09:00 digest is posted at 15:00 UTC all year. The daily deadlines start 2026-11-30.
- **Planned operator steps are progress, not alerts.** A hand-over posted 🔴 "Work queue paused"
  and 🔴 "Daily runs stopped: build … was withdrawn" to the alerts channel and resolved them minutes
  later: two alerts and two resolutions for one deliberate act. Now a pause by the operator
  (`vyreon-core queue pause`, recorded in `core.queue_control.by_operator`) and the daily runs stopped
  by a hand-over (their build withdrawn by handing its work over, or a hand-over's successor not yet
  admitted; the summary names the hand-over) are planned steps: their problem opens quiet
  (`core.problem.quiet_until` = the step's start + `PLANNED_GRACE_MINUTES`, 30), logged
  ("Planned step: … (alerted if still so at 04:58 MT)"), so the progress channel carries it, and
  resolves quietly ("Planned step: over after 12 min: …"). Still open when its grace ends, it is
  alerted once ("🔴 … (a planned step, still open after 31 min)") and resolves as any problem: a
  forgotten pause is a problem. A pause core makes itself (a job failed for the last time, a bundle
  refused) and every other problem alert at once, as before. A quiet problem is no reason to look:
  the digest says "🟡 Running; planned step under way: …", the weekly check is not red for it, the
  digest's list and `vyreon-core problems` mark it.
- **Terse progress.** A hand-over is one line: "Hand-over 26: fc36eefb → 2dde1132, 42 blocks + 593
  passes moved, 8 running jobs restarted — <reason cut to 80>", with its window's withdrawal (the
  stopped job ids are its "restarted"), its successor's admission, the operator's pause and resume
  and the planned-step lines folded in ("· queue paused 04:28 · 2dde1132 admitted 04:39 · queue
  resumed 04:41"). The blocks started are one line ("Started 8 blocks (2024): 07-09–07-12, 07-15,
  07-16–07-19 (from 07-17, attempt 2), …"; a resumed or retried block says so). Counts lines are
  kept; failures, days set aside, core's own pauses and everything else logged stay as lines.
- **Deploy:** migration 0054 (`queue_control.by_operator`, `problem.quiet_until`, progress_shown
  source `hand_over`); additive, a pause open at the migration is core's (alerts as before). Takes
  effect with the next core image; health.sh with the next checkout.
- Test: `work.rs::a_hand_over_is_progress_unless_it_overstays` (a hand-over with two running blocks:
  no alert, the digest yellow, one progress line with its steps folded; a forgotten operator pause
  quiet at 29 min, alerted at 31, once, resolved at 33; core's own pause alerted at once);
  `watch.rs::the_weeks_last_session_carries_sundays_report_and_the_owners_clock_stays_on_utc_minus_6`
  (a winter Saturday 10:00 MT deadline is 16:00 UTC); `progress.rs` unit tests of both lines.
- **Round 2 (Codex audit `2026-11-24-core-c072`, held the rollout at d728b04; all fixed before any
  deploy, so 0054 is amended in place: it was applied to no database but tests').**
  1. A bundle refused (or any pause of core's) during the operator's pause was swallowed by
     `pause`'s `WHERE NOT paused`. Now core's pause takes the operator's over: its reason first, the
     operator's after it, `by_operator` cleared, same pause (same `changed_at`, same problem), so
     the watch alerts it at once. During a pause of core's, a later reason of core's is logged
     ("Queue already paused; also: …"), never dropped.
  2. A successor left unadmitted was silent: the hand-over line keeps the instruction ("· build X
     is not admitted: admit it now (`vyreon-core build admit X <evidence.json>`)") while it does
     not run, and queued work of a hand-over's successor that does not run is a STALLED problem
     (key `successor <build>`) once `PLANNED_GRACE_MINUTES` have passed since the hand-over (the
     other stall checks count running builds' work only).
  3. Planned-ness is the hand-over's own: the daily runs' stop is planned only while the build's
     current withdrawal is that hand-over's (its reason "handed over to build <to>: <reason>",
     stamped in its transaction) or the build is its never-admitted successor; a re-admitted build
     withdrawn later for its own reason alerts at once. Progress folds only the hand-over's own
     withdrawal, its successor's admission, and the operator's pause it was made in (paused before
     its notice, not resumed before it; the pause's reason kept when it is not the hand-over's),
     that pause's resume and planned-step lines; any other withdrawal or pause keeps its line.
  4. A planned problem still quiet when resolved after its grace (open at its deadline, cleared
     before a check saw it) posts its overdue alert then its resolution; one overdue and not yet
     reconciled is red in the digest and weekly check. A failed check (C-069) holds a planned
     problem as it was: its stored grace decides, the failure never alerts it early.
  5. A daily queueing error other than the stopped build's own refusal (a table that cannot be
     read) is said in DAILY_STOPPED ("; queueing failed: …") and makes it no planned step (C-069).
  6. "Restarted" counts only moved jobs (a leased tape verify job, cancelled, is not); a resumed or
     retried block start is always named in the started line, whatever its place (only plain starts
     are capped at `STARTED_MAX`).
  7. 0054 sets `SET LOCAL lock_timeout = '10s'` and `statement_timeout = '60s'`: a lock wait fails
     it fast instead of holding the core pod in `migrate` past the workers' leases. The runner
     applies a migration and its ledger row in one transaction, so a timeout rolls it back whole;
     `vyreon-core migrate` exits non-zero, the init container fails and Kubernetes retries it with
     its back-off until the lock holder is gone (core does not serve meanwhile, as before; the
     failure is now visible in the pod's status and log instead of a silent wait).
  Tests: `work.rs::a_planned_step_is_the_hand_overs_own_and_hides_no_problem` (1–5 and 3's progress
  line), `work.rs::a_hand_over_carries_no_pass_its_successor_cannot_run` (6: a leased verify job is
  not restarted), `progress.rs` unit tests (2's line, 6's retried start at place 27).
- **Round 3 (Codex audit `2026-11-24-core-c072-r2`; owner's stopping rule: findings in ordinary
  operation block, rare ones are recorded LATER).** Fixed:
  1. (blocking) A bundle refused is alerted in the refusal's own transaction
     (`watch::refused`, called by the worker API after its `work::pause`), whatever then happens to
     the pause: the pause's problem opens there with its alert when none is open (the watch's
     next minute finds it open and posts nothing again); an open quiet one (the operator's pause,
     now core's) is alerted there; one alerted long before is followed by an alert of the refusal
     itself ("… (the queue was paused already)"). An operator's resume before the watch's next
     minute, or a pause whose grace alert cleared `quiet_until`, no longer silences it.
  6. A pause folded into a hand-over's progress line drops its reason only when it is exactly the
     hand-over's reason; any other reason is printed (cut to `REASON_MAX`).
  7. A planned pause is judged against its grace at its resume (`queue_control.resumed_at`,
     migration 0055, set by `work::resume`), not at the check that sees it over: resumed at 10:29:50
     with the check at 10:30:10 is quiet; resumed past the deadline is alerted though no check saw
     it overdue. (The daily runs' planned stop has no recorded end: judged at the check, as before.)
  **LATER** (recorded, not fixed now; none occurs in ordinary operation):
  - r2-2: a second hand-over to the same unadmitted successor restarts the successor-stall grace
    (`max(handed_at)`): the first hand-over's jobs are alerted up to 30 minutes late, and a stall
    alerted before can resolve while they still wait. Needs two hand-overs to one unadmitted build.
  - r2-3: the runner takes its blocking advisory lock and reads the ledger before 0054/0055 set
    their timeouts: a second migrator stuck holding that lock keeps the pod in `migrate`. Needs a
    stuck concurrent `vyreon-core migrate` (one replica, `Recreate`).
  - r2-4: progress says "build B is not admitted: admit it now" for a successor admitted and then
    withdrawn (or one that handed its work on), where admitting it would clear a deliberate
    withdrawal. Needs a successor withdrawn within its hand-over's progress window.
  - r2-5: a standalone withdrawal whose reason is literally "handed over to build B: <r>", followed
    within the hour by a hand-over A→B with reason <r>, reads as the hand-over's own (planned).
    Needs an operator to type a hand-over's withdrawal text by hand.
  - Pre-existing publish defects (C-024/C-028/C-031/C-070), each **needs a malformed or
    nondeterministic worker bundle; the engine is deterministic**: a day-local bundle that omits
    its base fields and `day_local` is accepted by a day block as a base (supersedes the real base);
    a resend with the same listed members and body digests but one changed reader scalar is
    acknowledged `already_published` and `detail=headline` keeps serving the first value.
  Tests: `work.rs::a_planned_step_is_the_hand_overs_own_and_hides_no_problem` (refusals alerted
  before any check, during the operator's pause, with none open and during an alerted pause; a
  pause resumed within its grace and checked after it is quiet, one resumed past it is alerted),
  `work.rs::a_hand_over_is_progress_unless_it_overstays` (a pause reason other than the hand-over's
  is printed).
- **Part 2 retired (2026-11-24, before any deploy; owner's rule: prefer retiring a rule to adding
  one).** Three audit rounds (Codex `2026-11-24-core-c072`, `-r2`, `-r3`; Gemini on r2) each found
  new ways the quiet planned-step mechanism lost or duplicated a real alert: a bundle refused, or a
  job failed for the last time, during the operator's pause swallowed by the pause or by an alert
  already posted; an operator's resume before the watch's next minute; a failed check firing the
  grace alert early; a grace judged at check time or by a resume read in a race; a transport retry
  posting a refusal twice; an alert write that rolled back the pause itself. Every pause and every
  daily stop now alerts as before C-072 (removed: `queue_control.by_operator` and `resumed_at`,
  `problem.quiet_until`, `PLANNED_GRACE_MINUTES`, the overdue and planned-step texts,
  `daily::handed_over`, the refusal's alert in its transaction, the successor stall). The noise a
  hand-over makes in the alerts channel will go with the release-script automation (pause →
  hand-over → admit → resume as one operator command, MILESTONES' automation debt), not with quiet
  alerts. The Round 2 and Round 3 items above and their LATER list are moot where they concern part
  2; the two publish defects stay LATER.
  **Kept:** part 1 (the owner's zone `Etc/GMT+6`) and part 3, now without folding: a hand-over's own
  notice is its one line ("Hand-over 26: fc36eefb → 2dde1132, 42 blocks + 593 passes moved, 8
  running jobs restarted — <reason ≤80>", "· build X is not admitted: admit it now (`vyreon-core
  build admit X <evidence.json>`)" while its successor has never been admitted); restarted counts
  only moved jobs (a cancelled tape verify job is not one); the blocks started are one line, every
  resumed or retried start named. No pause, withdrawal or admission line is folded or matched
  away: each keeps its line and reason. Migration 0054 was rewritten (never deployed; the live
  database is at 0053) to hold only part 3's `progress_shown` source `hand_over`, under
  `lock_timeout` 10 s and `statement_timeout` 60 s; 0055 was deleted.
  Tests: `work.rs::a_hand_over_is_one_progress_line_and_hides_no_reason` (the line, the pause's
  reason, the withdrawal and admission lines, the started line; the pause and the daily stop alert
  as before), `work.rs::a_hand_over_carries_no_pass_its_successor_cannot_run` (a leased verify job
  is not restarted; the admit instruction), `progress.rs` unit tests.

## C-073 The automation debts ride the next release: one release command, re-runnable reference checks, a budget-aware scaler, JOB_THRASHING (owner, 2026-11-24: "if we have to restart phase 1 or otherwise produce a new image, build the automation debt bits into the new release"; budget-aware KEDA approved 2026-11-23)
*Status (2026-11-29): its scaler superseded by C-092; its re-runs every 6 hours stand "off" in the manifest (`deploy/k8s/20-core.yaml` VYREON_CORE_REFCHECK_RERUN_HOURS, owner 2026-11-25/26), the log's "6" is the value when the backfill resumes (plan line 5.12, from `checks/decision-audit/remaining-2026-11-28.md` 3.3 (c) row 11, PROVEN texts), row 12.*
Four steps done by hand or noticed only by an agent looking (AGENTS.md: a step done by hand a second
time is missing automation; an observability gap becomes a notification), from MILESTONES' "Listed,
not fixed".
- **One release command.** `deploy/k8s/ops/release.sh <engine-image-tag> "<reason>"` runs the
  README's worker release (C-068's order), done by hand 9 times on 2026-11-22/23: build identity and
  inventory from the image; push; `build register` (inventory on stdin, no `kubectl cp`); `queue
  pause`; `build hand-over --preview` then `--expect <token>` from the old build (the live
  ScaledJobs' build, which must equal `VYREON_CORE_DAILY_BUILD` where set; an old build with nothing
  to hand over is withdrawn instead); the evidence JSON (build, image digest, replaced build,
  hand-over id and token, reason, `--notes` merged) kept locally and sent to `build admit`; 50-keda.yaml
  with its placeholders; `VYREON_CORE_DAILY_BUILD` set in 20-core.yaml when the daily runs were on
  the old build and 20-core.yaml applied **with the running core image** read from the live
  Deployment (never the raw file: that took core down once), its `kubectl diff` printed first; the
  unfinished worker Jobs of other images deleted (hand-over 5's debt: a withdrawn build's pods compute
  on with no lease and hold KEDA's slots); `queue resume`; then it waits (20 min) for a lease of the
  new build. It stops at the first refusal and says which steps were done and that the queue is left
  paused (the watch alerts that); `--from N` resumes after the cause is fixed; `--dry-run` prints
  every step and runs only reads. `--core <tag>` deploys a core image the same way (push, diff,
  apply with the image, rollout, core answers). The registry credential is the DigitalOcean token
  from `VYREON_DO_TOKEN_FILE` in a temporary docker config (the registry takes the token as user
  and password, so `docker login -u` would put it on a command line any process can read); never
  printed, removed on exit. No machine path: `KUBECONFIG`, `VYREON_REGISTRY`, `VYREON_RELEASE_DIR`
  from the environment. Rehearsed against stubbed `kubectl`/`docker` (dry run, a full release, a
  refused hand-over, a core deploy); not yet run on the cluster.
- **Re-runnable reference checks (job kind REFCHECK).** A day's check (C-054) runs in its worker
  beside the next day and dies with it: hand-over 18 stopped three such workers on 2026-11-23 and
  only REFCHECK_NOT_RUN said so (the days were recomputed to get their checks). Now core's watch, in
  its reference-check part, queues one REFCHECK job (one session; `scope`: the day's base and
  day-local revision) for each published day from `VYREON_CORE_REFCHECK_FROM` whose current
  revisions have no COMPLETED report, `RERUN_AFTER_HOURS` (6; `VYREON_CORE_REFCHECK_RERUN_HOURS`,
  `off` restores the old alert) after the day was published **and** once the lease that published it
  has ended (a live worker's check may still come: it runs beside the next day and is joined after
  it, up to its 600-minute deadline). It covers a day with no report and one whose check timed out,
  crashed or did not run. For the day's own build if it runs, else the running build admitted last;
  none runs: none is queued, and the day is not run. Once per (base, day-local) pair: a unique index
  (0055) refuses a second, so a re-run that ran is never queued again and two watches never queue one
  twice; a hand-over cancels and carries it like any job. `max_attempts` 2 (after C-035's free lost
  leases); out of attempts it pauses nothing, is no JOB_FAILED (one cause, one alert: the day's
  check not run), and `queue retry-failed` retries it. REFCHECK_NOT_RUN now counts a day only when no
  re-run is pending (one QUEUED or LEASED under a running build, or none yet while the day is not
  due): a day alerts only when its re-run also failed to complete (its report TIMEOUT, CRASHED or
  NOT_RUN, or none), or no build could take it. A re-run's report is stored in `core.refcheck_report`
  as any other, under its own lease: of its job's one session, bound to its job's revisions (or to
  none, which judges nothing), of whichever build published them; storing it marks the session done,
  and the worker then finishes. A re-run that finds a disagreement is REFCHECK_DISAGREES as usual.
  - **Why it is not "from the stored body alone".** The suite (engine `tools/reference`) recomputes
    the day from its raw inputs (`h5-acq`, the captures, `h5-act01-auto`) and the surfaces the day
    computed, and compares the published values with that; the published body is what is judged,
    not an input. No worker keeps the raws (C-004: Intrinio is the store) and core keeps only the
    restatable captures (C-043). So the re-run's worker fetches the day's inputs again and computes
    the day to its surfaces without publishing it; what it judges is the body core holds, read from
    core, never its own recomputation.
  - **Core serves the dump** the suite reads, so the judged values are exactly the stored ones:
    `GET /worker/v1/refcheck/{session}/dump` (a REFCHECK lease only) answers a tar of `store.jsonl`
    (one line per slot: `profile`, `measurement_id`, `object_id`, `revision_id`, `slot_state`,
    `method_version`, `science_version`, `body_sha256`, `body_text` (the body file with its final
    newline, so its SHA-256 is `body_sha256`), `receipt`, `stream` {`root_sha256`, `events_sha256`,
    `event_count`, `byte_length`} or null), `revisions.jsonl` (the base, then the day-local revision
    with `base_revision` the base; `date`, `profile`, `state` PUBLISHED, `engine_build`,
    `snapshot_cutoff`, `slots`) and `streams/<measurement>.<object>.<events_sha256>.jsonl.gz` (the
    events as core keeps them, gzip): the engine's `refcheck::write_dump` layout, read in one
    repeatable-read snapshot, written to core's spool row by row and sent from there in 1 MiB chunks
    (never held whole in memory; the file unlinked once open); refused (422) when a revision the job
    names is no longer published.
  - **The worker (engine change, ships in the same release):** `vyreon-worker run refcheck --home
    DIR [--bin DIR] [--repo DIR]`, claiming kind `refcheck` (`POST /claims {kind: "refcheck"}`; the
    claim's `sessions` is `[T]`, its `scope` `{base_revision, day_local_revision}`, its manifest as a
    day block's), heartbeating as any job:
    1. **Inputs.** Run the day block's fill and compute for T in its own home exactly as `run
       day-block` does for a one-session block, with three differences: (a) nothing is published:
       the publish callback writes the bundles to the run directory and returns, `day_done`,
       `/archives` and `PUT /input-captures` are never called (a re-run keeps nothing; core refuses
       them under a REFCHECK lease anyway); (b) the restatable captures core keeps for T (`GET
       /worker/v1/input-captures/{T}`, then for each kind the version whose identity the dump's
       receipts bind (the capture the published day read, C-043), else the newest; `GET
       .../{T}/{kind}/{identity}`,
       a gzip tar as `pack-capture` writes it) are unpacked where the fill puts them
       (`h5-company-capture-<T>`, `h5-macro`, `h5-carry/<T>`) and the fill takes them as captured
       (company, macro and carry are fetched again only where core keeps none, and the account says
       which: `"captures": {"company": "core" | "fetched", ...}`), since a later fetch of a restatable
       source is not what the day read; (c) the other inputs (`h5-acq`, `h5-act01-auto`) are fetched
       again from the provider, through core's request budget as every fill. A perishable input the
       provider no longer serves (option prints after about five sessions) makes the check NOT_RUN
       with that reason, never a check against a partial input.
    2. **Dump.** `GET /worker/v1/refcheck/{T}/dump`, unpacked to `<run>/refcheck/dump`; the phase
       uses it in place of `write_dump` (a `refcheck::Day` with the dump given, e.g. `dump:
       Option<PathBuf>`; `bundles` empty), so the suite judges the stored body. A 422 (its revisions
       not held, or no longer published) is a NOT_RUN account with core's message as `why`.
    3. **Suite.** `refcheck::phase` as for a day block's day, not beside another day (no overlap: the
       join is immediate), `VYREON_REFCHECK_MINUTES` (600, the ScaledJob's) as its deadline,
       `REFCHECK_OWN_BUILD` = the base revision's `engine_build` from `revisions.jsonl` (so D-404's
       rulings are judged by the day's build, as `base_build` reads it).
    4. **Report.** The account as today (`VYREON-REFCHECK@1`), `revisions` = `[base_revision,
       day_local_revision]` from the claim's scope (core refuses any other pair), plus `"rerun":
       {"job_id": <job>, "inputs_fetched_at": <UTC time the fill started>}` (core keeps the document
       as sent; a disagreement found by a re-run is then read knowing its inputs were fetched later);
       `PUT /worker/v1/refcheck/{T}`; then `POST /lease/finish` (core marked the session done when it
       kept the report). Any failure before a report: `fail` with its evidence (D-351), as a day
       block; core retries once, then the day stands not run.
    5. **Clean up** the home (inputs, dump, report), as a day block does.
    The pod (ScaledJob `refcheck`, `50-keda.yaml`) is a day block's: 6 CPUs, 10Gi, the Intrinio and
    FRED keys, the backfill block's priority, 24-hour deadline, at most one. Until the engine image
    carrying `run refcheck` is on the cluster, a queued re-run has no pod: `STALLED` (kind REFCHECK)
    after 15 minutes says so.
- **A budget-aware scaler.** The caps were tuned by hand from the request ledger (tapes 24 → 12,
  blocks 12 → 8, ACT01 in flight 2 on 2026-11-23). Now every draw core answers "wait" (the ceiling,
  `VYREON_CORE_INTRINIO_PER_MINUTE`, reached) is recorded by minute (`core.budget_wait`), and KEDA's
  triggers ask `core.scaler_count(kind, build, daily)` (0055, `vyreon_scaler`'s only other
  function): `claimable_count`'s rows, except that the work that calls the provider (tapes, backfill
  day blocks, re-runs) counts nothing while a draw waited within `budget::PRESSURE_MINUTES` (5, ten
  polls). A wait means the running workers already ask for more than the ceiling: another pod would
  only wait in the budget at node cost. The daily session's work (priority 1) and the ordered passes
  (no provider call) always count; running pods are never touched (KEDA only starts fewer); the
  claim is not gated; the caps stay the hard limit. The stall check agrees: a provider kind held back
  while the budget is pressed is not STALLED (its clock starts again when it is quiet).
  `vyreon-core budget` says whether the budget is pressed. Standard: KEDA's `postgresql` scaler counts
  what its query returns (KEDA 2.21 `pkg/scalers/postgresql_scaler.go`); the gate is in the query, as
  C-066's claimability is. The waits table is small (one row a minute at most) and not pruned.
- **JOB_THRASHING.** On 2026-11-23 11 tapes were OOM-killed 12 times in an hour; each kill was a lost
  lease re-queued quietly (C-035 forgives two) and nothing alerted. Now a job still to do (QUEUED or
  LEASED) whose leases that began on the session it is still on (`lease.start_session`) ended lost
  (EXPIRED) or failed `THRASH_LEASES` (3) times within `THRASH_WINDOW_HOURS` (24: a job retried after
  its cause was fixed starts clean within a day) is a problem, one per kind of work (key: the kind, the
  daily session's blocks apart, as STALLED): one alert however many jobs, naming the job that lost
  most (then the oldest), its session and its last error (its evidence, or the stop core recorded; a
  lease that expired with none is said as "expired with no stop recorded (the pod killed: out of
  memory, its deadline, or its node lost)"), the others counted, restated without a post as they
  change. A lease stopped by the provider's errors (an `HttpStatus(429|5xx)` in its text) is
  PROVIDER_ERRORS's and not counted here (one cause, one alert); a job set aside is JOB_FAILED's; a
  job that moves on or finishes resolves it.
- **Deploy:** migration 0055 (job kind REFCHECK in `job`, `job_evidence`, `claim_miss`,
  `stall_seen`; the re-run's scope check and unique index; problem kind JOB_THRASHING;
  `core.budget_wait`; `core.scaler_count` granted to `vyreon_scaler`; `core.build_profile` (backfilled);
  `job.retried_at`; `lease.job_first`, `job_last`
  and the grant trigger setting them; `hand_over_job.restarted`; `core.lease_step`; problem kind
  NO_PROGRESS), under 0054's timeouts. Order:
  `release.sh --core <tag>` first (the triggers need 0055), then `release.sh <engine-tag>` with the
  engine image carrying `run refcheck`, within 15 minutes (a re-run queued between them for the old
  build is carried by the hand-over). 20-core.yaml sets `VYREON_CORE_REFCHECK_RERUN_HOURS` 6;
  50-keda.yaml adds ScaledJob `refcheck` (pool `day` max 13 still holds 8 blocks, the daily block and
  a re-run). The old ScaledJobs' queries (`claimable_count`) keep working until 50-keda.yaml is
  applied again.
- Tests: `tests/automation.rs`: `a_check_that_never_reported_is_run_again_by_core_and_alerts_only_if_that_fails`
  (no re-run while the publishing lease lives; queued once at 7 h, never twice; scheduling by hand
  refused; a re-run out of attempts pauses nothing and is no JOB_FAILED, the day not run; retried, pending
  again; the dump's slots, digests, streams and revisions against the store; a report bound to other
  revisions refused, kept once, the session done, finish; a timed-out re-run is the day not run),
  `the_scaler_starts_no_provider_work_while_the_budget_made_a_draw_wait` (as `vyreon_scaler`: the
  backfill's tape held back, the daily one not, claimable unchanged, the claim not gated, counted again
  after 5 quiet minutes; no STALLED while pressed, its clock restarted after),
  `a_job_that_keeps_losing_its_lease_is_one_alert_with_its_last_error` (3 losses alert once, a
  worker's stated failure becomes the last error, a provider-stopped attempt not counted, restated
  without a post, resolved when the job finishes).
- **Workers say what they are doing; NO_PROGRESS (live investigation, 2026-11-24).** The daily run sat
  idle about an hour in a deliberate EXQ01 cutoff wait, heartbeating, and nothing could tell it from a
  stall. **Contract** (the engine's `eng-rel` branch calls it): `POST /worker/v1/lease/step` under the
  lease token, JSON `{"step": "<1-200 chars>", "waiting_until": "<RFC 3339 instant>"?, "reason":
  "<1-300 chars>"?}` (a wait states both its end and its reason; its end ahead of now by at most 24 h);
  answer `{"recorded": true}`; 410 the lease is gone; 422 a malformed report, or one a credential
  pattern matches (nothing stored). Core keeps the latest per lease (`core.lease_step`); a report whose
  step or wait differs from the last starts its clock (`step_since`), the same again only says the
  worker is alive. **The worker reports** at the start of each phase (download, each compute stage, the
  publish, the archive, the reference check), and declares a wait (`waiting_until` = its expected end)
  for any phase that makes no provider request for longer than 20 minutes: a cutoff wait, a long
  computation, the reference suite; a declared wait is cleared by the next report without one. **The
  watch:** a live lease whose worker has reported a step (an image before the endpoint is not judged:
  it could not declare a long computation) with no progress for `NO_PROGRESS_MINUTES` (20): no request
  drawn or reported (`core.budget_lease`, `core.request_usage`, by the lease's worker), no new step or
  wait, nothing published under the lease, no tape cache or reference check stored, since the latest of
  those and the grant. A declared wait moves the deadline to its end plus `WAIT_GRACE_MINUTES` (15), so
  one that overstays alerts too, naming the wait. One problem per job (key `job <id>`), alerted once,
  resolved when progress resumes or the lease ends; the command is the pod's log.
- **The C-072 audits' remaining items (r2 and r4, Codex and Gemini; fixed now, before any deploy).**
  1. A block set aside on the day it resumed was named in progress by its narrowed job ("07-10
     (attempt 3)"): a lease now records its job's sessions when granted (`lease.job_first`,
     `job_last`, set with `start_session`), and the started line names the block as it started, from
     where it resumed.
  2. A hand-over already stated by a core before 0054 (which recorded only its notice) was posted
     again on the upgrade, and one whose notice and row fell either side of a window's end was posted
     twice (its raw "Admit build … now" notice, then its line): a hand-over is stated when its own
     notice has been, and the hand-overs a window's logged notices name are taken whatever their
     `handed_at`.
  3. "Restarted" counted any earlier withdrawal's stopped leases: the hand-over now records which of
     the jobs it moved its own withdrawal stopped (`hand_over_job.restarted`; older rows as before).
  4. A successor admitted and withdrawn before the hand-over lost the instruction to admit it: the
     instruction is kept unless the successor was admitted and not withdrawn by the hand-over's time
     (one withdrawn after it, deliberately, still gets none: r2-4).
  5. A build's name went into the progress line unchecked: `build register` takes only the engine's
     kind of name (`build::build_name`: 1 to 64 letters, digits, `+ . _ -`), and a hand-over's whole
     line is checked for a credential pattern like any logged line.
  6. Many retried or resumed starts made one line the post splitter cut, their dates lost: the started
     line is cut into lines of at most `STARTED_LINE_MAX` (600), and a window records as stated only the
     events of the lines its posts carried; the rest come with the next window ("… and N more lines
     (the next window states them …)").
  7. `vyreon-core log` and `evidence list` printed UTC (a 20:00 MT pause read as 02:00 the next day):
     they print the owner's clock, "MT" (C-072's fixed UTC−6). 15-backup.yaml's comment: Sunday 09:00
     UTC is 03:00 MT.
  8. (Gemini, pre-existing; owner: such an event must alert) A bundle refused, or a job failed for the
     last time, while the queue was already paused was dropped: no log, no alert, lost at the resume.
     `work::pause` now adds the cause to the pause's reason (`\nalso: `, the first cause kept, at most
     5 later ones, the same cause again adds nothing) and alerts it at once in the same transaction
     ("🔴 Work queue already paused; also: …"), and logs it; the open QUEUE_PAUSED restates "…; also:
     <latest>" without a second post.
  9. (r2, pre-existing publish defects) A re-sent bundle was answered `already_published` from its
     header's body digests alone, so one with a changed reader scalar was acknowledged while the reader
     kept serving the first: it is now acknowledged only after every slot's files check against its
     header, the bundle ends where it says, and its reader scalars and unusual scores are bit for bit
     the stored ones; anything else is refused naming what differs. A day-local bundle stripped of its
     base fields and `day_local` was taken as a base and superseded the real one: under a lease, a
     profile revision of a build has one layer (fixed by any revision of it stored before), and a day
     block's day has one base (a second base of another profile on the same lease and day is refused).
     By hand (`publish --vouch` of old exports, a profile older than the split) only the old checks hold.
  10. (r2-3, r4) The migrator waited for another migrator's advisory lock without bound before any
     timeout applied: `migrate::apply` now waits at most `LOCK_WAIT` (60 s) for the lock and the ledger
     (`lock_timeout`, the statement's bound twice that), then fails, so the init container exits and
     is retried visibly; each migration runs without that bound.
- **Profile layers registered (owner, after the release audit's C13).** The engine's inventory
  declares each profile revision's layer: `"profiles": {"VYREON-RESEARCH-PROFILE-S64-3.0.0": "base",
  "VYREON-DLM-DAY-PROFILE-1.0.0": "day-local", "VYREON-DLM-HISTORY-PROFILE-1.0.0": "history"}` (engine
  change for eng-rel: `bundle::inventory` adds it from `vyreon_sensors::BASE_PROFILE`,
  `DAY_DERIVED_PROFILE`, `HISTORY_DERIVED_PROFILE`). `build register` keeps it in `core.build_profile`
  (every slot's profile declared, no other, at most one base and one day-local; a re-registration that
  declares another layer is refused); release.sh refuses an inventory without it. Under a lease a
  bundle presented as another layer than its profile's is refused before anything is stored. A build
  registered before the declaration has its layers from what it published (0055 backfills them; an
  undeclared profile's first publish fixes its layer). Test:
  `release_audit.rs::a_bundles_layer_is_its_registered_profiles` (a declared build's first day: the
  stripped day-local bundle refused with nothing published, then the real base and day-local accepted).
  The C-072 LATER items r2-2 (second hand-over to one successor) and r2-5 (a hand-typed withdrawal
  text) were part 2's and are moot since its retirement.
- **The release audit (2026-11-24, `audits/2026-11-24-release/core`, Codex 19 + 1 suspicion, Gemini 14 +
  2 suspicions; the only audit of this release, owner's rule: every real finding fixed and tested).**
  | Finding | Verdict |
  |---|---|
  | C1 release.sh resumes a pause it did not make | fixed: refuses to start over another's pause; resumes only if the pause is exactly its own (a cause added while it ran leaves it paused and stops) |
  | C2 admission without validation evidence | fixed: `--evidence` required, with non-empty `tests` and `checks`, kept under `validation` |
  | C3, G5.1 a superseded revision occupies the re-run pod | fixed: stale re-runs (revisions superseded, or a build that does not run) cancelled and the current pair queued; the dump refuses a revision no longer published |
  | C4, G1.1 budget pressure hides a stalled daily tape | fixed: under pressure only the backfill's work is set aside; the daily session's still stalls (DAILY_STALL_MINUTES) |
  | G1.2 pressure restarts the backfill's stall clock | not a defect: the backfill's provider work is held back by design while pressed (KEDA starts none); its stall is judged once the budget is quiet |
  | C5, C7, G14.2 `--from` loses state, partial ScaledJob apply | fixed: a run file per build (old build, hand-over id and token, its own pause), written after each step |
  | C6, G14.1 one lease hides a disabled ScaledJob | fixed: every ScaledJob checked (build, image, no `autoscaling.keda.sh/paused*`, Ready); step 11 waits for a claim of every kind `core.scaler_count` says KEDA should start |
  | C8, G4, G9.1 re-runs said as ordered passes, left out of hand-over lines | fixed: finished lines name their kind; hand-over lines count re-runs |
  | C9, G8.3 a dry run writes release records | fixed: a dry run writes to a temporary directory, removed; it diffs the daily-build change on a copy |
  | C10 the CLI's wait count includes older waits | fixed: counts only whole minutes in the window ("at least") |
  | C11 a changed body from the same lease supersedes the first | fixed: a lease publishes a day's revision of one profile once; a different one is refused |
  | C12, G13.2 a resend with other receipt, coordinates, state, stream or cutoff acknowledged | fixed: every stored field compared before `already_published` |
  | C13, G13.1 a stripped day-local bundle on another lease replaces the base | fixed generally (owner): a bundle's layer is what its registered profile is (`core.build_profile`: the inventory's declared `profiles`, or for a build registered before the declaration what each profile was first published as, backfilled by 0055), checked under every lease before anything is stored, a build's first day included; a second base of another profile for the day is refused too |
  | C14, G2.1 a re-run queued under a build being handed over | fixed: queueing takes the scheduler's lock (tried, never waited for) and a re-run under a build that does not run is cancelled and queued again |
  | G2.2 a re-run queued between a hand-over's preview and expect | fixed: nothing is queued while the queue is paused |
  | C15 empty hand-over fallback strands work queued meanwhile | fixed: after withdrawing, the preview runs again and hands over what appeared |
  | C16 a reused core tag reports a deployment that never ran | fixed: a tag the Deployment runs is refused; the pod's image digest must be the pushed one |
  | C17 a base-only completion covers a later day-local revision | fixed: completion is pair-exact |
  | C18, G10 another job's tape cache resets NO_PROGRESS; verify jobs not credited | fixed: tape caches and verdicts count for tape jobs only; tape checks (by lease), archives (by job and worker) and captures (day blocks) count; all bounded at now |
  | C19 `kubectl diff` errors ignored | fixed: exit 2 and above stops before any apply |
  | C20 (suspicion) re-run takes the newest capture | real in the contract's wording: the engine reads the capture version the dump's receipts bind, else the newest; C-073's contract now says exactly that |
  | G3.1 a lease that reported a non-completed check blocks the re-run for its whole block | fixed: a live lease holds the day back only until it has reported the day's check |
  | G3.2 pending keyed on the base alone, not bounded by `REFCHECK_FROM` | fixed: pair-keyed and bounded |
  | G3.3 a base without its day-local revision gets a re-run | fixed: only a complete day (C-070) is due |
  | G5.2 another build's re-run refuses a hand-over | fixed: re-runs are left out of the overlap refusal (one per revision pair already) |
  | G6 JOB_THRASHING after `retry-failed`, or of a withdrawn build | fixed: leases after `job.retried_at` only, running builds only |
  | G7 the registry credential left on INT/TERM/HUP | fixed: traps exit through the cleanup |
  | G8.1 step 9's delete races KEDA's cleanup | fixed: `--ignore-not-found` |
  | G8.2 a failure at step 10 omits the pause warning | fixed: the warning follows the run's own pause, whatever the step |
  | G9.2 day lines use the narrowed block | fixed: the lease's block span |
  | G9.3 kinds ordered nondeterministically | fixed: the kind breaks ties |
  | G11 -0 refused on an identical resend | fixed: values compared with -0 as 0 |
  | G12 step reports: errors as 422, loose instants, skew drops the step | fixed: strict RFC 3339 (never echoed), a past wait kept, database errors as 500 |
  | G suspicion 1 the dump in memory | real by construction: streamed through the spool (above) |
  | G suspicion 2 `/dev/stdin` under the pod's user | plausible: `vyreon-core build register` and `build admit` read `-` from fd 0, the script uses it |
  Tests: `tests/release_audit.rs` (5), the API test `a_reruns_dump_is_streamed_and_leaves_nothing`, the
  updated automation and worker API tests, `progress.rs` unit tests; release.sh rehearsed against
  stubbed `kubectl`/`docker` for each of its findings (another's pause, a cause added mid-run, a failed
  hand-over resumed with `--from 5`, a paused ScaledJob then `--from 7`, a diff error, a reused core
  tag, a dry run that keeps nothing, an interrupt during the push). The suite: 211 (193 + 18).
- Tests (added): `tests/automation.rs::a_worker_making_no_progress_is_one_alert_unless_it_declared_its_wait`;
  `tests/c072_later.rs` (a set-aside block named as it started; a hand-over stated once across a window's
  end and an upgrade, no restart from an earlier stop, the admit instruction kept; a cause during an
  open pause alerted once and the log on the owner's clock; a re-sent bundle with a changed scalar
  refused and a stripped day-local bundle refused as a base; an odd build name refused);
  `tests/migrate.rs::a_runner_waits_for_anothers_lock_only_so_long`; `progress.rs` unit test
  `many_retries_read_in_lines_a_post_can_hold`; the worker API test calls `/lease/step`. The suite:
  204 (193 + 11).
- **Both Discord channels at a glance (owner, 2026-11-24; display only, amends C-065, C-072).** The
  progress post is a headline ("🟢 Phase 1: 4 of 597 days published (0.7%) · 9 building · no failures":
  🟢 fine, 🟡 an engine fault, a retry, a check that disagrees or a failure to watch, 🔴 an alert open;
  days are the backfill's sessions with their base and day-local revision published; the label is
  `VYREON_CORE_PROGRESS_LABEL`), then "+N this half hour:" and one line per day published (date, share of
  readings with a value, engine faults ⚠, a disagreeing or incomplete reference check ⚠, hours; provider
  absences not in the line), then the other news as short lines (a retried or resumed block named; a
  pause, a resume, an admission, a withdrawal as what and why; a hand-over as C-072's one line, "· X not
  admitted yet" while its successor is not; a failure, a day set aside or a lost lease as logged), then
  the state in plain words ("History passes: 3 of 597 done · waiting for Jul 9 (they run in date order)",
  "Tapes: …", "Daily 2026-11-23: computing since 08:03"). One post a window: no "(continued)"; lines it
  cannot hold are counted and come next window. Dropped from the post, kept behind commands: pod names,
  job ids, plain block starts, a block's routine end, a check that agrees, the per-kind "0 done"
  counters. A half hour with nothing new is one line ("🟢 Phase 1: 4/597 · 9 building · nothing new");
  with no work left, no post. **Alerts** read what happened, then what it means for published numbers
  or absences, then "To do: … `command`" only when there is something to do (`watch::consequence`, one
  entry per problem kind; PROVIDER_ERRORS clears by itself and has none); a resolution keeps its
  duration. Never hidden: a failure, a stall, an engine fault. Tests: `tests/digest_format.rs` (a busy
  half hour then a quiet one, a failure with its alert, a hand-over), the progress tests of `work.rs`,
  `c072_later.rs` and the `progress.rs` unit tests rewritten to the new shape; the suite 214.
- **Hotfix: a download is its own wait; any new report is progress (live, 2026-11-24, core a6bb572,
  worker 1ae946f7).** NO_PROGRESS alerted seven day blocks and a re-run in their downloads ("no progress
  since 15:06, at step download …"): Intrinio's bulk option files (`h2-engine bulk-option-capture`) are
  no request in core's ledger, and a block's first download runs about three hours (later days about
  37 minutes). A step whose name begins with "download" or "fill" (the worker's `download <date>`, its
  mirrored `download <date>: fill <date>: …`, a fill's `fill <date>: …`) is now an implicit wait of
  `watch::DOWNLOAD_STEP_MAX_MINUTES` (240: the worst case and an hour's margin) from when it began;
  NO_PROGRESS alerts it only past that and the 15-minute grace, naming the bound. A lease lost is the
  queue's (its lease expires; STALLED, JOB_THRASHING), as before. **Contract amended:** `POST
  /worker/v1/lease/step` also takes `progress` (1-200 characters, e.g. "chains 41 of 64"); a step report
  may repeat, and any report whose step, wait, reason or progress differs from the last is progress
  (`step_since`); the same report again only says the worker is alive. Migration 0056
  (`lease_step.progress`). Test: `automation.rs::a_download_step_is_its_own_wait_and_any_new_report_is_progress`.

## C-074 Scoped recompute: a REPUBLISH job, copy-forward revisions core copies, a planner that chooses by measured cost (owner, 2026-11-24: "build scoped recompute now, while the cluster runs; we're gonna need it"; engine D-104, D-462)
A correction or a method change (MILESTONES' recompute rule: values or a method version change) used
to mean recomputing whole days. Engine D-104 recomputes only what a change touches: the seed
families or measurements and their transitive same-day dependants, every other slot of the day
copied forward byte for byte. This is that mechanism on the cluster.
- **Job kind REPUBLISH** (0057): one session, its scope the families, measurements and reason it was
  scheduled with and the recompute set (`recompute.base`, `.day_local`, `.history`, with the feeds,
  stages and input categories). One unfinished republish per day and profile (index), none over an
  unfinished day block of the day (`republish::schedule`). Claimed like any job (`vyreon-worker run
  republish`, engine D-462), heartbeating and reporting its steps and waits (C-073's NO_PROGRESS reads
  it like any lease), budget-aware: the scaler holds it back while the request budget is pressed, as
  the backfill (`core.scaler_count`, unchanged); STALLED, JOB_THRASHING and JOB_FAILED read it as any
  kind; a hand-over carries it with its recompute set composed again from the successor's plans
  (refused, naming the job, when the successor has none). ScaledJob `republish` (50-keda.yaml): a day
  block's pod, at most 4 at once in the same pools, whose maxima stay the cost cap (owner's to change);
  release.sh checks it as the others.
- **The plans** come from the build's inventory (`republish`, engine D-462: every family's and every
  measurement's recompute set, feeds, stages and categories from the engine's sensor graph, and its
  reference timings), kept in `core.build_republish` at `build register`. Core unites a scope's seeds
  exactly as the engine does (`republish::compose`; the engine pins the union to the united plan); the
  worker computes its own and refuses a difference. A build registered without plans cannot republish.
- **Copy-forward, core's side** (`publish`): only a REPUBLISH lease publishes a bundle with `republish`,
  and it publishes nothing else. The bundle carries the recomputed measurements' slots; core checks it
  against its job (the same families, measurements and reason; `recomputed` the job's set for the
  layer), against the day's published revision of the layer it `replaces` (the same profile revision,
  the same listed members, and holding exactly the build's inventory for every measurement it does not
  recompute: a measurement a new build added is recomputed, never copied from nothing) and against the
  versions (a recomputed slot whose science or method version differs from the replaced one must be
  stated in `value_changed`, engine D-273). It then writes the recomputed slots as any bundle's and
  copies every other row of the replaced revision in SQL, byte for byte: body text and JSONB, receipt,
  coordinates, state, versions, event stream, reader scalars and unusual scores, each with
  `carried_from_revision` (where it was first computed) and the revision's `republish_scope` (job,
  replaces, scope, recomputed, value_changed, reason, and the carried slots' cutoff and build). The read
  back then checks the whole revision as any day's.
- **A day is replaced whole or not at all.** A republish's base revision is written, read back and kept
  STAGED; its day-local revision (always sent after a new base: the old one read the old base) binds to
  it, and the two are published in the day-local's transaction. An attempt that ends before that (a
  failure, a lost lease) rejects its staged base (`work::requeue`; a later attempt also rejects what an
  ended lease left), so the day keeps the revisions it had. The day is done (`day_done`) only once the
  lease published the day-local revision; out of attempts, the day keeps its revisions, JOB_FAILED says
  so and nothing pauses.
- **Narrowed supersede, cascade by value** (D-104 items 3 and 4). When neither layer changed a value
  (the engine's `value_changed` empty, its versions checked by core), only the day's day-local revision
  falls with its base and is replaced in the same transaction: the day's and later days' history
  revisions stand (they read the same values). When a value changed, what read the day falls and the
  ordered pass derives it again, as after any republish (C-037). Narrower windows were considered and
  not built: DLM-UNUSUALNESS reads every reader scalar of 63 sessions and its own scores of 252, so a
  changed scalar reaches every later day within 63 sessions, and the pass's own publish supersedes
  every later history revision anyway; the passes read the store and fetch nothing. **The ordered pass
  waits for the republishes of its day and every earlier day** (0057's view, as it waits for day blocks),
  so after a range of republishes the passes run once.
- **The planner** (`vyreon-core republish <profile> <build> <scope> <first> <last> "<reason>" --plan`):
  the recompute set by layer and its share of the day's base and day-local slots, the feeds, the input
  categories and stages, the estimated node-time of the range scoped (one job a day: core's dump, the
  download less the categories not fetched where that was measured, the plan, the stages its work runs,
  intent B by the computed owners' share of its measured task-minutes, its bundles) and full (day blocks
  of `--block` days: a block's first day and its later days, whose download shares the window), and the
  choice. Measured figures: the medians of the latest 20 ordinary base revisions' run reports core
  keeps (stages, and from D-462 the task-minutes and the download by category), else the inventory's
  reference (cluster job 1423, 2026-11-21). **The rule is the measurement:** SCOPED when its estimate for
  the range is below FULL's; ORDERED PASSES when the set holds history sensors only; and two
  standing cases from priority 1 (no wrong numbers outranks cost): on a day whose EXQ01 prints the
  provider no longer serves (engine D-103), a scope that does not read them is SCOPED (a full recompute
  would publish EXQ01, M0-PRINT-SIZE and EXQ01-TEMPORAL withheld where the day holds readings; the scoped
  one carries them), and a scope that reads them has no faithful recompute: nothing is scheduled without
  `--full`. Without `--plan` the choice is scheduled (REPUBLISH jobs, day blocks, or ordered passes);
  `--scoped`/`--full` override it. Unpublished sessions in the range are named and left alone.
- **What the reference measurements give** (one day, 8 vCPU): a full day 3.8 node-hours as a block's
  first day, 2.8 as a later day. Scoped: a company sensor (CDD-FND01) 1.3 (its download counted whole
  but ACT01's until per-category download times are measured); a day-local family (DLM-CHAIN) 2.4 (its
  surfaces counted at intent A's time, their measured upper bound); M0-GAMMA-CHANGE 3.4; the price
  family P 3.7. So a day-local or company correction is SCOPED over any range; P (whose closure is
  nearly the whole day) is SCOPED alone and FULL over two days or more, where the blocks share their
  download.
- **Progress** (C-072): a republished day's line reads "Republished …" with its job, scope, reason, how
  many sensors it recomputed and which values changed; finished jobs say "republishes".
- **Owner decisions this raised** (coordinator's rulings below): (1) a republished day's current revisions have no
  completed reference check, so C-073's watch queues a REFCHECK re-run for each (a whole day's download
  and suite, about 4 to 6 hours a day); accept, or have the republish worker run the suite itself
  (it would then need the whole day's inputs); (2) the ScaledJob's 4 at once; (3) a copy-forward
  revision's `snapshot_cutoff` is its recompute's; the carried slots' own is in `republish_scope`
  (release-2 audit C7: none; each carried slot's are its `carried_from_revision`'s): the reader API states the revision's.
- **Deploy:** migration 0057 (the kind in `job`, `job_evidence`, `claim_miss`, `stall_seen`; the scope
  check and unique index; `core.build_republish`; the pass's claim waiting for republishes) before the
  engine image carrying `run republish` and the inventory's plans; `build register` of that image
  keeps its plans; 50-keda.yaml adds ScaledJob `republish`. Builds registered before keep working; they
  cannot republish.
- Tests (real slice of 2025-12-10, the engine's real plans `test_support::REPUBLISH_PLANS`):
  `republish.rs::a_scoped_recompute_is_the_full_days_slots_and_carries_every_other_byte_for_byte` (the
  plan from the engine's graph; the dump names the day's revisions; refusals: a measurement not
  recomputed, a set not the job's, another revision replaced, a version changed unsaid; the staged base
  holds every slot byte for byte with three carried; the day is not done before its day-local revision;
  both published at once; no value changed: the history revision stands and no pass is queued; a full
  recompute of the day sending the same bodies is answered `already_published` by the copy-forward
  revisions), `a_changed_value_cascades_and_a_failed_attempt_leaves_the_day_whole` (a failed attempt's
  staged base rejected, the day as it was; a value change supersedes the day's history revision; the
  pass waits for the republish; a history-only scope is ordered passes),
  `the_planner_chooses_by_the_measured_cost_of_the_range` (five scopes: SCOPED exactly when cheaper; a
  day-local family runs no intent; a company sensor fetches its capture and the daily bars; P alone and
  over three days; the prints' retention both ways; core's reports overlaying the reference), and
  `a_hand_over_carries_a_republish_on_the_successors_plans` (recomposed on the successor's plans; refused
  with nothing moved when it has none), and `progress.rs`'s republished line. 
- **Coordinator's additions (2026-11-24, same release).** (1) *The re-run of a republished day is scoped*
  (`refcheck::queue_reruns`, `SCOPED_MEASUREMENTS`): its REFCHECK job's scope names the measurements the
  republish recomputed (both layers' `recomputed`) when the revisions it replaced had a COMPLETED check
  (every carried slot was judged there); otherwise none, and the whole day is checked. The engine's suite
  then checks those measurements alone (D-462). (2) *Migration renumbered 0057* (main's 0056 is the
  NO_PROGRESS hotfix); the branch is rebased on it, and the republished day's line is written in the
  readable progress format ("… · republished (job …, [scope]: reason): N sensors recomputed, …").
  (3) *A download that reports progress is judged by it*: the hotfix's implicit 240-minute wait applies only
  to a download step with no `progress`; one that reports progress (engine D-462: at least every minute
  while it advances) alerts after 20 minutes without a new report. (4) *The first cluster run's plan*:
  `deploy/k8s/README.md` "11. The first scoped recompute" and `ops/scoped-check.sql` (validated on a
  migrated database). Tests: `republish.rs::a_republished_days_reference_rerun_checks_what_was_recomputed`,
  `a_download_reporting_its_progress_is_judged_by_it`. The suite: 223 (main's 215 + 8).
- **The release-2 audit, core half (2026-11-24, `audits/2026-11-24-release2/core`, Codex 17 + 3 rare, Gemini 16 +
  2 suspicions; the only audit of this release, owner's rule: every real finding fixed and tested).**
  | Finding | Verdict |
  |---|---|
  | C1 a requested history correction skipped | fixed: the scope's own history sensors (`seed_history`, named or a named family's) make the day's and later days' history derived again, whatever the worker's values |
  | C2, G6 prints retention only at planning; every pre-capture day "perished" | fixed: `core.prints_perished` (0057: from the prints' capture start, 2026-10-23, only); the claim FAILS a queued republish reading them once they are gone (retry and hand-over included), scheduling refuses it |
  | C3, G1 a scoped re-run clears a carried disagreement | fixed: scoped only when the replaced pair's check found nothing unexplained and no reference error; meanwhile a republished day carries its predecessors' latest check (walked back through successive republishes) into the problems |
  | C4, G2 an identical retry refused (422, pause); a worker ending after its day-local revision leased again | fixed: a republish's resent bundle (or a compare-only block's) is answered published/staged when it is that revision's recomputed part, every file and number; a job whose day-local revision is published is done on any requeue |
  | C5, G4 overlap depends on command order | fixed: a day block refuses an unfinished republish of its days (and the reverse, as before); a hand-over checks both kinds |
  | C6, G5 FULL and the passes schedule outside the plan | fixed: they schedule the plan's published sessions in runs of consecutive sessions (`Plan::runs`); FULL's cost counts those |
  | C7 carried slots' build and cutoff misstated after successive republishes | fixed: `republish_scope` states none; a carried slot's are those of `carried_from_revision`'s revision |
  | C8 request traffic hides a stopped progress counter | fixed: a download step that reports progress is judged by it alone |
  | C9 a tape-reading republish starts before its tapes | fixed: 0057's claim view holds a republish reading `consolidated` behind unfinished tape work, as a day block |
  | C10 consecutive corrections re-checked whole | fixed: the predecessor's base is the kept base when another job republished it |
  | C11, G7 a local-only correction inherits the base's age | fixed: a day is published at the later of its base and day-local revision; a day-local republish's open lease is checking |
  | C12, G11 parity SQL misses losses, rejects a correct copy | fixed: `ops/scoped-check.sql` compares both ways (full joins) per slot, stream and scalar; tested on the real slice (a correct copy and a changed recomputed stream pass, a lost scalar or slot is a row) |
  | C13 the runbook replaces the day before judging | fixed: `vyreon-core compare-day` queues a compare-only day block: its revisions staged, never published, nothing kept; the runbook compares against it |
  | C14 `--plan` omits the override | fixed: the plan prints the overridden choice; `--full` is honoured for history-only scopes, `--scoped` refused where impossible |
  | C15, G14 cancellation and withdrawal leave a staged base | fixed: `work::reject_staged` on cancel, withdrawal, retirement, as on requeue |
  | C16, G9 a failed republish said as an ordered pass | fixed: "Republish of D (its revisions stay as they were)", and JOB_FAILED's consequence says what each kind leaves |
  | C17 receipt counts mix sets | fixed: a copy-forward's slots and scalars are the whole revision's, as its streams |
  | C18 a malformed bundle binds a history revision as base | fixed: only a base-layer revision binds as a base (`bind_base`), for every bundle |
  | C19 scheduling under a withdrawn build | fixed: refused unless the build runs |
  | C20 a credential in a reason | fixed: refused before anything is stored or logged (scoped, FULL and passes) |
  | G3 profile revision changes not checked | fixed: the planner names days published in other profile revisions (FULL, a copy-forward cannot cross them); scheduling and hand-over refuse such republishes |
  | G8 retire leaves a republish | fixed: retirement cancels a republish of a retired day |
  | G10 release.sh checks 0055 only | fixed: it needs `core.build_republish` (0057) and an inventory with republish plans |
  | G12 hand-over lines omit republishes | fixed |
  | G13 measured costs: stale publish, mixed download days, replaced task-minutes | fixed: publish from the reports' stages; a category's download as its share of its reports' download times a first day's; task-minutes merged by measurement |
  | G15 a staged base of another profile or base | fixed: the staged base must be of the bundle's base profile and must have replaced the base the replaced day-local revision stood on |
  | G16 dump without a day-local revision; re-registration with other plans | fixed: the dump refuses a day without one; registration refuses other plans |
  | G S1 concurrent dumps fill the spool | partly real: dumps now build one at a time (`App::dumping`); their size is not measured (the first cluster run measures it) |
  | G S2 step names, staged `published_at` | not real: the engine's download steps begin with "download"; a staged base counts once published with its day-local revision |
  Tests: `tests/republish.rs` (`retries_overlaps_cancellation_and_counts`, `a_requested_history_correction_is_never_skipped`,
  `claims_bindings_and_scheduling_refusals`, `reference_reruns_of_republished_days`, `request_traffic_never_hides_a_stopped_progress_counter`,
  `the_scoped_check_catches_a_lost_carried_slot_and_passes_a_correct_copy`, `a_compare_only_day_block_publishes_nothing`,
  `planning_retirement_failures_and_measurement`, the planner test's prints coverage), `progress.rs`'s hand-over line,
  `digest_format.rs`'s JOB_FAILED consequence. release.sh: syntax checked, the two checks read. The suite: 231.
- **The engine half's plans (engine D-462 release-2 audit, 2026-11-24).** The engine's inventory changed, and
  core's plans with it (`test-support/fixtures/engine-republish-plans.json` regenerated from the engine
  binary): a scope reaching a day-local record that reads the option population or surface files (DLM-CHAIN,
  DLM-IV, DLM-GREEKS, DLM-EVENTS, DLM-GAMMA, and base families reaching them) now recomputes and republishes
  VS-O02, VS-O06 and VS-IVS01 with their dependants (a stateless worker holds none of the published files
  those bodies name), so such a scope costs about a day; a company-only scope fetches the quotes too;
  DLM-VWAP reads D111-TEMP01. The cheap day-local scopes are the daily-bar ones (DLM-TECHNICAL, its
  measurements). The tests use DLM-TECHNICAL as their day-local scope and check DLM-CHAIN's new base. The
  cluster test plan (deploy/k8s/README.md §11) should take DLM-TECHNICAL as its first scoped day. Suite: 231.

## C-075 A day the input plan refused is held and alerted at once (coordinator, 2026-11-24; AGENTS.md: an observability gap becomes a notification)
*Status (2026-11-30): a held day is now queued again by itself once (C-116, `core-s16`); refused again it stays held.*
*Status (2026-11-29): "FAILED_DAYS_PAUSE as ever" superseded by C-094 (no pause at any count); the parked day is plan line 5.10's, not built (plan line 5.12, from `checks/decision-audit/remaining-2026-11-28.md` 3.3 (c) row 11, PROVEN texts).*
Live, 2024-07-23 was refused by the engine's input plan (ETHA's ACT01 gap; engine side on eng-scope's sibling
eng-etha) and core said nothing: the worker's `POST /lease/fail` (`stop: D not published: D refused by the
input plan (plan.json)`, its evidence with the plan's refusing entries stored just before) queued the job
again, and only its last attempt would have alerted, some 3 × 2-3 hours of node time later, each attempt
refused the same way.
- **Held at once.** `work::fail` records such a stop in `core.day_refusal` (migration 0058: day, job, lease,
  build, the refused inputs on one line from the evidence's `refusals`, transient, held). The job's attempts
  are spent, so it goes the way of a day out of attempts: FAILED, the day set aside, the rest of its block
  queued again, the build going on (and `FAILED_DAYS_PAUSE` as ever). A new build's hand-over (it carries
  FAILED jobs with fresh attempts) or `vyreon-core queue retry-failed` tries it again.
- **One quick retry for failed captures.** When every refused input is a capture that failed here
  retryably or was not attempted (the engine's `ENGINE_FAULT: capture failed here (<category>
  retryable|not_attempted)`, a fill that may succeed next time), the job is queued once more; the same
  day refused again by the same job is held. A provider's absence, a stale input, an engine rule or a
  fatal capture is held at once (`work::refusal_inputs`).
- **DAY_REFUSED** (watch part "refused days", alerts channel): one problem per held day, "Day D refused by
  the engine's input plan (job J, build B): <input (role session, status) assets or reason | …>", with
  what it means and what to do; resolved when a day-local revision of the day is published after the
  refusal. JOB_FAILED leaves a held refusal to it (one alert for one cause).
Tests: `tests/day_refusal.rs` (the real refused day's `close_quotes` refusal held and alerted, resolved
once the real slice of 2025-12-10 is published after `retry-failed`; a failed-capture refusal retried once
then held; the one-line inputs). `watch.rs`'s and `job_evidence.rs`'s failures that were refusals only by
their wording now use another failure (a refusal is DAY_REFUSED's). Suite: 234.

## C-076 The request ceiling holds over every rolling 60 s window, a release counted with its requests' way; a throttled carry refusal is transient (coordinator, 2026-11-24)
*Status (2026-11-29): the deployed ceiling is 1,800 a minute, not 1,900 (owner, 2026-11-26: the droplet's capture uses the same key outside this count; `deploy/k8s/20-core.yaml` VYREON_CORE_INTRINIO_PER_MINUTE); its "fixed minute window" stands beside C-099's shorter window, both live (plan line 5.12, from `checks/decision-audit/remaining-2026-11-28.md` 3.3 (c) row 11, PROVEN texts), rows 9 and 12.*
**Finding.** Phase 1's 2024-07-23 was refused after Intrinio answered HTTP 429 (2026-11-24 ~22:55 UTC: the
carry capture's `dividends/SPY`, company captures in the same minute; evidence 105) while the usage
ledger's calendar minutes held 1,589-1,845 of the 1,900 ceiling (Intrinio's limit 2,000 a minute); the
same on 2026-11-23 19:32 UTC. **Reading of the rule.** The budget is not a calendar-minute cap: it is a
sliding-window reservation (the sliding-log limiter, held per lease; `budget.rs`): a lease counts at its
full size from its grant, at what was used once released, until 60 s after its end, and a grant is made
only with that sum within the ceiling. That bounds every rolling 60 s window [a, a + 60 s]: the last
lease granted among those with requests in it was granted at t <= a + 60 s, and every other one ended at
or after a >= t - 60 s, so that grant counted it. The ledger's calendar minutes (`core.request_usage`,
booked at release) are no measure of it. **The gap closed.** A released lease ended at its release as
core received it, though a request its worker was permitted just before still travels to the provider:
it now ends `TRANSIT_SECONDS` (5 s) after its release, as an open lease's validity already allows. Cap
setting unchanged (`VYREON_CORE_INTRINIO_PER_MINUTE`, 1,900 deployed).
**Not established: why Intrinio answered 429 under it.** The guarantee is over the requests the workers
draw permits for. A request on the same key outside core's budget (another machine's captures, the
droplet's timers, an agent's provider calls) or one a capture sends without a permit would not be
counted. To find out: Intrinio's account usage for those minutes against the ledger's bound
(`vyreon-core budget ledger`), and an engine audit that every provider request draws a permit.
**Refusals (C-075 amended; engine D-464).** A refused day's day-wide carry entry now says how the fill left
the capture (`capture: "carry retryable"` after a throttled or failing provider); C-075 counts it transient
(one quick retry), as an asset's retryably failed capture. Tests: `budget_tape.rs`
`the_ceiling_holds_over_every_rolling_minute` (a full ceiling used in the previous calendar minute's last
seconds holds the next minute's draws until 65 s after its releases) and the in-flight end in
`the_budget_never_commits_more_than_its_ceiling`; `day_refusal.rs` (job 21818's carry refusal as the
engine now states it: transient; fatal, unfinished, or without the class: held).
**The bypass hunt (2026-11-24, engine D-464's table).** Every cluster path that sends to Intrinio's API
draws a permit; the file downloads (snapshot, bulk day, replay objects) are presigned links with no key;
the reference suite sends nothing. The worker image now refuses to send without the gate
(`VYREON_BUDGET_REQUIRED`). **Evidence of Intrinio's own count** (its account-usage report, read
2026-11-24 ~23:5x UTC through the Intrinio MCP server): a `one_min_call_limit` of 2,000 per access code
(`api` and `opra_historical_intervals` both counted), with `seconds_until_reset`, a fixed minute
window, which any rolling 60 s bound covers. That report came back for the same account as the
cluster's: **the agents' Intrinio MCP server shares the account and draws no permit** (core cannot see
it). It is the one sender left outside the budget; whether agents queried Intrinio near 22:55 UTC on
11-24 (or 19:32 UTC on 11-23) is for the session logs to say. Options, the owner's: lower the ceiling by
the agents' share, or give the MCP server its own key.

## C-077 A worker release drains the old build's running day blocks (owner, 2026-11-24: automation debt 1, "1-5 can all get built up")
**Before.** `build hand-over` withdrew the old build, which ended every live lease of it, and release.sh
step 9 deleted the old image's Jobs: a block on its first day (about 5 hours, 3 of them its download) lost
it all, 8 blocks at once on 2026-11-23/24.
**Standard followed.** Kubernetes' graceful termination and node drain (a terminating pod is sent no new
work and is given `terminationGracePeriodSeconds` to finish what it holds, then killed; `kubectl drain`
evicts within a timeout): in-flight work finishes within a bound, nothing new starts, past the bound it is
stopped as before. **Where it lives: core's leases, not release.sh.** The hand-over is the one place that
knows which job a pod holds, its day, and what the successor reads; release.sh only removes pods.
- **The drain (core).** In the hand-over (`build::hand_over`), a live lease of a DAY_BLOCK job of the old
  build (not compare-only) is kept, not ended, when the successor reads every base and day-local profile
  revision the old build publishes (or every profile revision, for a build that declares none): C-064's
  rule, so the successor's pass can read the day it publishes. Its job is cut to the day it is on (its
  next session); the days after it are carried to the successor at once (a `Carried` of state DRAINING,
  in the hand-over's token and notice); `core.drain` (migration 0059) records the lease, its day, the
  hand-over and its bound. The old build is withdrawn as before: it claims nothing; a draining lease may
  only publish the day it holds (C-070 unchanged: one published revision per layer; the successor does
  not hold that day). The successor's passes wait for it by the claim's own rule (an unfinished day block
  with `next_session` at or before their day).
- **Its end.** The day's `day_done` answers `last: true` (no session left); the lease stays live for the
  day's archive and reference check and ends with the check's report (`work::end_drained`: lease and job
  DONE), or with the worker's `finish`. A worker of an engine before D-465 goes on to its next day and is
  told at its next call that the lease is gone (D-465's worker stops by itself). **Its bound:**
  `work::DRAIN_MINUTES` = 360, the measured worst first day of a block on the cluster (4 h 55 min,
  2024-07-16 on 5f637983) plus its archive (15 min) and a typical check. Past it the sweep (every half
  minute and at each claim) stops the lease as a withdrawal does (`stop_drain`; its attempt not counted).
  **Settling:** a drain whose lease ended with its day not done (stopped, failed, expired) has its job
  carried to the build the hand-overs from the old build lead to (`settle_drain`: its done days a DONE job
  of their own, the rest a new job with fresh attempts, as a hand-over carries a job); a day done is
  logged ("finished D and stopped"). A later hand-over leaves a live drain to the sweep.
- **release.sh.** Preflight needs 0059. Step 9 deletes the unfinished Jobs of other images but those whose
  pods hold a live drain (`vyreon-core build drains`: lease, job, worker pod, day, bound); new step 12
  polls the drains each minute and deletes each one's Job once its lease has ended, until none is left;
  a drain standing 15 minutes past its bound stops the script (core should have stopped it). An interrupt
  leaves the drains to core; `--from 12` resumes the clean-up. The progress channel's hand-over line says
  "N running blocks finishing their day first".
- **Cost accepted.** A draining pod holds its node and its ScaledJob slot until its day ends (up to the
  bound), so the successor's carried days start on the free slots meanwhile; with `day-block` at its cap
  (8, phase 1's 8 blocks) they start as the drains end. Never slower than the old way: a slot finishes
  the day's remaining part instead of computing the whole day again. Step 11 therefore does not wait for
  a claim of a kind whose ScaledJob has draining Jobs (checked against live Job and pod labels, read-only). Other kinds (tapes, passes,
  re-runs, republishes) are stopped as before: passes are minutes; a republish or tape drain is a later
  extension if a release ever cuts one.
Tests: `tests/drain.rs` (two running blocks: one finishes its day, its check ends the lease, a further
publish is refused as gone, the pass of its day waits for it; the other is stopped at its bound and its day
carried; the successor runs the rest and every pass in date order; no drain where the successor cannot read
the day), the hand-over lines in `work.rs` and `digest_format.rs`, `progress.rs`'s line.

## C-078 The spend is watched against the owner's ceiling (owner, 2026-11-24: automation debt 3)
*Status (2026-11-29): the ceiling is $1,000 (owner, 2026-11-28 night, plan 2.10; `main`'s manifest), after $500 and $750; the core-s7..s16 chain's manifest still says 750 until it merges (plan line 5.12, from `checks/decision-audit/remaining-2026-11-28.md` 3.3 (c) row 11, PROVEN texts), row 12.*
- **Figures.** DigitalOcean's own: `GET /v2/customers/my/balance` (`month_to_date_usage`, `generated_at`)
  and `GET /v2/customers/my/invoices` (finished months), read every hour by core (`core_api::spend`) and kept
  (`core.spend_reading`, 0060; a read that failed kept with why). The spend since the owner's start
  (`VYREON_CORE_SPEND_SINCE`) is each month from the start's: a finished month's invoice, or before it is
  issued the highest month-to-date figure read in it; the current month's month to date; less the start
  month's usage before the start (`VYREON_CORE_SPEND_BASELINE_USD`). It is the whole account's, as the
  owner's running total has counted it since 2026-11-21 06:09 UTC ($180.41 then; MILESTONES).
- **Said.** Each morning (09:00 MT, with the digest) one line on the progress channel: spent of the
  ceiling, the rate per day over the last 24 h (else since the start) and where that rate reaches the
  ceiling. `SPEND` alerts (alerts channel) at 80% and at 100% of `VYREON_CORE_SPEND_CEILING_USD` (no
  default: the owner's number, 500 in 20-core.yaml); a reading older than 3 h or failed opens and resolves
  nothing (the line says "not known" and why). `vyreon-core spend` says it at any time.
- **The token (decision).** Core in-cluster had no DigitalOcean token; it gets a read-only one: the owner
  makes a custom-scoped token with `billing:read` only (DigitalOcean's custom scopes) and puts it in the
  optional secret `vyreon-core-do-billing` (key `token`, from a file); it is read at each request, never
  printed or logged, and a refusal keeps only the status. No key was made by the builder. Without it the
  line states the absence; nothing fails (README "Spend").
Tests: `tests/spend.rs` (the real figures: the spend, its rate and projection, a stale reading, the
morning line once, 80% then 100% opened and kept while unread, a month boundary before and after its
invoice), `core-api/tests/spend.rs` (a simulated DigitalOcean: no setting, no secret, a 401 said without the
token, a reading with the bearer sent), the line's unit tests.

## C-079 Recompute after a method change is planned and scheduled by core (owner, 2026-11-24: automation debt 5)
*Status (2026-11-29): the watch's recompute is "off" for phase 1 (C-094 1; `deploy/k8s/20-core.yaml` VYREON_CORE_RECOMPUTE), not "each minute" (plan line 5.12, from `checks/decision-audit/remaining-2026-11-28.md` 3.3 (c) row 11, PROVEN texts), rows 11 and 12.*
*Status (2026-12-02, fix list C4): selecting days by method label is how core implements the owner's "recompute only where published values change" (2026-11-26, rulings census #58, replacing 2026-11-24's "OR a method version changes"). The engine's labels carry it (D-273 and #58): a change that moves a published value bumps its measurement's label, a change that moves none keeps the label ("a day whose values do not change keeps its older method label"), and where it cannot be told whether values move the label is bumped, so the day is recomputed. Core cannot see values before computing them; a label is the engine's statement that they move. The rule therefore holds only as far as label discipline does (each release's canary compares the outputs). The watch's recompute stays off for phase 1 (`VYREON_CORE_RECOMPUTE`, C-094 1), since phase 1 is one build from scratch; `core-db/src/recompute.rs:1-11`.*
- **A build's methods** are what it publishes: every row carries its measurement's science and method
  version (engine D-273); the engine keeps no list of them, and the inventory has none. So core reads a
  build's own labels per layer from its newest ordinary revision of each (a day block's base and
  day-local, a pass's history; never a republish's, whose carried rows keep older versions). A published
  day differs where a measurement of a layer it has published carries other labels, or none (a
  measurement the build added). Read-only check on the live database (2026-11-24, against the running
  build 1ae946f7's 2026-11-23): 11 of the published days differ, in two sets (the DLM day-local
  families; and those plus the ACT, EXQ, EVC, PCR-UPATH and M0-PRINT-SIZE versions on 2a8f8c4f's days); the
  comparison took about 1.5 s.
- **When.** Each minute the watch looks at the newest running build: once it has published both day layers
  (a whole day), its base and day-local layers are compared, once (`core.recompute_plan`, 0061); its
  history layer once its first pass has run. Not while a block of another build drains (C-077: it
  publishes under the old methods). Days with unfinished day blocks or republishes are left alone (being
  computed); so are days before `VYREON_CORE_RECOMPUTE_FROM` (phase 1's first session in 20-core.yaml).
- **What.** Days grouped by the measurements that differ; each group planned by the C-074 planner over
  exactly those days (`republish::plan_days`; runs never span a day not asked for): SCOPED (one job a day)
  when cheaper or on days past the prints' retention, FULL day blocks otherwise or across profile
  revisions, ordered passes for history-only differences. A group the planner says has no faithful
  recompute (its scope reads prints no longer served) or cannot plan is not scheduled: the owner's.
- **Within the ceiling.** The plan's measured node-hours at `VYREON_CORE_NODE_HOUR_USD` (0.167, the day
  pools' list price) added to the spend now (C-078) must stay within the ceiling; otherwise, or when the
  spend is not watched or not known, it is held: the progress line says what it would do and the alerts
  channel says why and what to do (`vyreon-core recompute <profile> <build> --plan`; the owner schedules
  by hand or raises the ceiling). Scheduled work runs through the existing machinery (REPUBLISH jobs, at
  most 4 at once, held back by the scaler while the request budget is pressed; day blocks; passes).
- **Said.** One progress post per decision: the measurements, days and span per group, scoped or full and
  its node-hours, the total and its dollars, days left alone. `vyreon-core recompute <profile> <build>
  --plan` prints it without scheduling; `--schedule` decides it as the watch does.
Tests: `tests/recompute.rs` (the real slice with M0-GAMMA-CHANGE's method moved on: nothing before the build
publishes a whole day; a busy day and a day before the start left alone; held without a watched spend and
past the ceiling, each said on both channels; scheduled within it, once).
**Questions for the coordinator (product behaviour, not decided here):** (1) a plan is held whenever the
spend is not known (no billing token yet), so until the owner makes the token every recompute waits for
his word: is that the intended default, or should a plan within a fixed allowance go ahead? (2) The
automatic plan republishes every published day whose versions differ, including days whose difference is
a version bump that changed no value (the republish then narrows itself: D-104's value-unchanged rule);
the owner may prefer to exclude named measurements (a list) rather than pay for them.

**Release-3 audit (2026-11-25, `audits/2026-11-25-release3/core`: Codex 14 ordinary + 5 rare; Gemini 14 ordinary + 4 rare
+ 2 suspicions; the only audit of this release: every real finding fixed and tested). Coordinator's rulings on C-079's two
questions: (1) a plan is held while the spend is not known (spending is the owner's call); (2) method bumps that change no
value are not excluded (D-273: old days are another method in DLM-UNUSUALNESS's histories).**

| Finding | Verdict and fix |
|---|---|
| Codex 1, Gemini 1, Codex 15 (C-079) a FULL recompute outlives the prints, or a stale profile bypasses the check: valid EXQ01 readings → WITHHELD | real. `work::guard_perished_blocks` at every day-block claim: a published day past the prints' retention is cut out of the block (its other days queued again), and becomes a scoped republish of the measurements the block names (C-079's blocks name them), unless that scope reads the prints, or the block names none: then it stays as published and the alerts channel says so. The planner: a day stale and perished has no faithful recompute (checked before the stale branch). Test `recompute.rs::a_full_recompute_never_runs_over_a_day_whose_prints_are_gone` |
| Gemini 10 (C-079) perished and other days planned as one | real: days past the retention are grouped apart (the group says "prints no longer served") |
| Codex 2, Gemini 2 (C-077) a draining publish drops later history no build derives | real: `rederive` targets, after the publisher and the fallen revision's build, the newest running build publishing the fallen profile revision. Test `drain.rs::a_draining_days_publish_has_its_later_history_derived_again_by_the_successor`; `work.rs`'s no-running-build case kept |
| Codex 3 (C-077) step 12 of an earlier release deletes the newest build's Jobs | real: steps 9 and 12 delete only Jobs whose image is neither this release's nor the live ScaledJobs'. Checked with a stubbed kubectl (B's clean-up after C's release keeps C's Jobs) |
| Codex 4, Gemini 5 (C-077) the drained day named by a cursor that moves at `day_done`: the last day's archive and check killed, or an extra day | real: a lease with every day done drains (its check ends it); one whose reported step is a done day's publish, archive or check finishes that day and none after. Test `drain.rs::a_hand_over_lets_a_done_days_archive_and_check_finish` |
| Gemini 3 (C-077) a drain stopped after its base, before its day-local: half a day published | real: settling supersedes the base without its day-local revision (C-063's `drop_base_without_day_local`) |
| Codex 16, Gemini 16 (C-077) a timed-out drain carried to a withdrawn intermediate build | real: the hand-over chain is followed (no cycle), and where its end no longer runs the newest running build that reads the day takes it (none: tried again next sweep). Test `drain.rs::a_drain_that_ends_without_its_day_leaves_no_half_day_and_finds_a_running_build` |
| Gemini 15 (C-077) A drains while B→C changes profiles: C's pass of the day can never run | real: the hand-over stops earlier builds' drains whose days the successor cannot read; their days are carried |
| Gemini 13 (C-077) a draining day's last failure pauses the queue | real: a drained job is not counted among the failed days (the sweep carries it). Same test |
| Gemini 14 (C-077) a draining lease hides the new build's stalled kind | real: per-kind STALLED counts leases of running builds; the chain still sees every lease. Test in `a_hand_over_lets_a_done_days_archive_and_check_finish` |
| Codex 17, Gemini 4 (C-077) a failed pod lookup removes a drain's protection | real: a lookup failing for any reason but "not found" deletes nothing that round (step 9 leaves it to step 12; step 11 stops) |
| Codex 12 (C-077) the drain-held kinds never verified | real: after the drains end, step 12 verifies those kinds claim work of the new build |
| Gemini 9 (C-077) `--from 12` reruns step 11 and fails | real: step 11 runs only from a run that resumed the queue |
| Codex 5, Gemini 11 (C-079) busy days counted as covered for good | real: decisions record the busy days; once one is free it is decided again, alone. Test in `recompute.rs`'s main test |
| Codex 6 (C-079) a measurement read as its family (DLM-TECHNICAL: 7) | real: `plan_days` takes measurements only. Test `a_measurement_is_never_read_as_its_family` |
| Codex 7 (C-078) an unchanged figure read again counts as fresh | real: freshness by DigitalOcean's `generated_at` (24 h), and the spend now adds the rate over the figure's age (alerts and the gate use it; the line says both) |
| Codex 14 (C-078) a 20 h window | real: the figure nearest 24 h before (20-48 h), by DigitalOcean's times |
| Codex 8, Gemini 6 FULL priced as one span | real: `full_total` by the scheduled runs. Test `a_full_recompute_across_gaps_is_priced_by_its_runs` |
| Codex 9 (C-079) re-runs and passes unpriced | real: a scoped day adds its reference-check re-run, passes their time: measured (median of the latest 20 leases) else the bound (600 min re-run, 30 min pass) |
| Codex 10 (C-079) two plans spend one allowance | real: jobs name their plan; a plan's cost is reserved while any of its jobs is unfinished or finished after DigitalOcean's figure; the gate adds it |
| Codex 11, Gemini 8 (C-079) a raised ceiling or a new token never releases a held plan | real: a held decision is decided again when the ceiling changes, or an hour on with a newer reading (said again only when its outcome changes) |
| Codex 13 (C-078) health.sh compares the calendar month with the ceiling | real: health.sh prints core's spend line (`!!` from 80%) and the calendar month for reference only |
| Codex 18 (C-079) partial scheduling reported as none | real: each run's jobs count; FAILED says how many were queued |
| Codex 19, Gemini 7 (C-079) the command schedules unpriced; ignores the block size | real: `--schedule` refuses without `VYREON_CORE_NODE_HOUR_USD`; the block from `VYREON_CORE_RECOMPUTE_BLOCK` |
| Gemini 12 (C-079) groups left to the owner beside scheduled ones are not alerted | real: the alerts channel names them |
| Gemini 17 (C-079) a profile change or a removed measurement differs on nothing | real: a layer in a profile revision the build does not publish differs on all its measurements (FULL, or the owner's); a measurement the build dropped differs |
| Gemini 18 (C-078) a bare-date start mislabelled in MT | real: the start's label is its UTC date (the months are UTC) |
| Gemini 19 suspicion: per-slot version variance | not real: the live database holds one (science, method) label per measurement per revision on every published day checked (2024-07-15..17, read-only) |
| Gemini 20 suspicion: several invoices a month, more than 24, an unreadable amount | real enough to close: a month's invoices summed, 200 a page, an unreadable invoice makes no reading |

**C-077 amended (live, 2026-11-25, the first draining release).** (1) Core raised "Day blocks stalled since 22:17 MT: 45
claimable and none leased" while day-block's 8 slots (its `maxReplicaCount`) were the old build's draining blocks: the
release-3 audit's fix to Gemini 14 (per-kind STALLED counts only running builds' leases) made the drains invisible to it. A
kind with a draining lease within its bound is now waiting for those slots, not stalled; the progress channel's state says
"Draining: N blocks of build X finishing their day …; the new build's blocks start as they end". A drain past its bound
explains nothing (STALLED after the usual minutes), and once the drains end the stall clock starts from the last lease's
end. Trade-off accepted: a broken new image beside a partial drain is seen once the drains end (at most `DRAIN_MINUTES`),
and by release.sh's final claim check of the drain-held kinds. Test `drain.rs::a_hand_over_lets_a_done_days_archive_and_check_finish`.
(2) Release-3's 6cb40c2 dropped release.sh's step 10 (the queue's resume) in rewriting steps 9-12; restored by the
coordinator (64f68f8, reviewed: the original code, in place) with a guard that every documented step is defined.
(3) Other checks read against a drain: JOB_THRASHING (a drain is one lease), CLAIMS_EMPTY (no pod starts while the slots
are held), the chain (every lease counts) and the digest are unaffected. One engine-side gap, not fixed here: D-465's
drained worker waits for the next day's download before its check under a plain step ("reference check D: the next day's
download ends first"), which NO_PROGRESS would flag after 20 minutes if that download is long; it should be a declared
wait (`status_waiting`, the download's bound) in the engine's next release.

**Release-4 audit of the amendment (2026-11-25, `audits/2026-11-25-release4/core`, Codex 5 ordinary + 3 rare; Gemini out of
quota). Every finding real; each fixed and tested.**

| Finding | Fix |
|---|---|
| 1 the resume clears causes added after step 10's read | `vyreon-core queue resume --expect <reason>` (`work::resume_if`): one statement resumes only a pause that reads exactly so; release.sh uses it. Test `drain.rs::a_release_resumes_only_its_own_pause` |
| 2 `--from 12` after the drains verifies nothing | the run file keeps the resume time and the kinds left to the end; `--from 12` verifies those and any draining now (an older run file: every kind) |
| 3 verification reads a paused queue as "nothing to claim" | `verify_claims` stops when the queue is paused, naming the pause |
| 4 `--from 11` ignores claims made before the retry | claims count from the recorded resume, and a live lease of the new build counts whenever granted |
| 5 a quiet half hour drops the Draining line | drains make each window a post with the line. Test in `a_hand_over_lets_a_done_days_archive_and_check_finish` |
| 6 an overdue drain hidden beside one within bound | a kind is excused only while every drain of it is within bound; the line names the first bound to come and any drain past its own. Same test |
| 7 the slot inferred from the job's priority | the slot is the drain's pod's ScaledJob (its name, `day-block-daily-…` / `day-block-…`), else the job's group. Same test (day-block pods on daily blocks) |
| 8 the guard checks labels, not operations | each worker step's body must hold its operation (step 10: `queue resume --expect`); checked by removing it from a copy (refused, exit 2) |
release.sh's verification and recovery were also run against stubbed core and kubectl (a paused queue stops it; live claims count).

**C-077 amended (live, 2026-11-25 03:35 MT, the first real drain).** Job 21823 (build 1ae946f7, an engine before D-465,
which ignores core's "last day") finished its drained day 2024-09-05, then computed and sent 2024-09-06; core refused it
("job 21823 expects no further day …") and, as for any refused bundle, paused the whole queue (resumed by hand). A bundle
refused from a draining lease whose job has no day left is the drain's overrun, the expected behaviour of such a worker,
not a bundle to look at: `work::drain_overrun` ends the lease (the job DONE; its later days are the successor's since the
hand-over), logs one line ("Draining job J of build B sent D after its drained day … refused, its lease ended, nothing
paused"), and the worker is answered 410 (its lease gone), so it stops without reporting a failure. Every other refusal
pauses as before. Test `core-api/tests/worker_api.rs::a_drained_blocks_overrun_ends_its_lease_and_pauses_nothing` (the
existing refusal test still pauses).

## C-080 A re-run's dump is written in the engine's key order; a check that could not read its dump is not run (live, 2026-11-25)

**Cause.** Report 33, core's re-run of 2024-07-10 (job 23174, revisions 144 and 145), completed with 3,332 slots "not
published" of 3,380 failures. Core's dump (`refcheck::dump_to`, C-073) built each `store.jsonl` line with serde_json,
which in core sorts an object's keys (no `preserve_order`), so `measurement_id` came after the body. The frozen
reference suite finds a slot's measurement id only in a line's first 400 characters (`published.load_store`), so no
slot with a body over ~330 characters was found. The engine's own dump keeps its writer's order (`preserve_order`) and
starts each line with `profile`, `measurement_id`. Every core re-run so far judged core's dump, not the day.

**Fix, core only (the engine is frozen).** Each dump line is written in exactly the engine's order (`refcheck::dump_line`,
`ordered`): `profile, measurement_id, object_id, revision_id, slot_state, method_version, science_version, body_sha256,
body_text, receipt, stream`, and `revisions.jsonl` in the engine's order too. A receipt's own keys stay as Postgres's
jsonb keeps them (the original order is not stored; the suite reads receipts by key). Not done: `preserve_order`
workspace-wide (it would change every other output of core).

**Guard.** The engine publishes every slot of a day, its absences stated. A completed check whose failure classes say
a tenth or more of its dump's slots were "slot not published" (role `*`) could not read its dump: `refcheck::put`
keeps it as NOT_RUN with why ("the suite found N of the dump's M slots not published: it could not read its dump …"),
the document kept as sent, so REFCHECK_NOT_RUN says it and no REFCHECK_DISAGREES is raised. A check that found its
slots is kept as completed. Re-runs already stored are not reclassified: the coordinator re-runs the affected days.
`VYREON_CORE_REFCHECK_RERUN_HOURS` goes back to "6" with this release (it was "off" while the dump was wrong).

**release.sh --core (two live defects of the same day).** (1) An image rebuilt at a commit that changed only
`20-core.yaml` had the same content; the push reported a new index digest (a9fd0b5…), the node reported the digest it
first pulled that content as (7f10da8…, 9bf80be's), and step 3 stopped although the right pod ran. Step 3 now compares
the digest `docker push` reported (the local image's repo digest only as a fallback) and, when the pod's differs, the
two indexes' platform manifests in the registry (`docker buildx imagetools inspect --raw`, attestations left out): the
same manifests are the same image; anything else still stops. (2) `--from N` works for `--core` (1 to 4): the steps
before N are skipped, the run file `run-core-<tag>.json` (written after every step) gives the pushed digest and the
image replaced; a second start of a release that began is refused, as for workers.

Tests: `automation.rs` (the bytes core serves: every line's keys in the engine's order and the measurement id within 400
characters; read by the suite's own `load_store`, `VYREON_REFERENCE_SUITE`, every slot it asks for found; fails on the
old writer); `refcheck.rs::a_check_that_could_not_read_its_dump_is_kept_as_not_run` (report 33's real document,
`refcheck-rerun-2024-07-10-unread-slim.json.gz`); `deploy/k8s/ops/tests/release-core.sh` (stubbed docker and kubectl,
run by `cargo test -p vyreon-core --test ops_scripts`; reproduces the live stop on the old script). Also: the progress
test `an_event_committed_after_its_window_is_in_the_next_and_windows_are_kept_a_week` failed after 09:00 MT (the
morning heartbeat, C-073's last item, posts in the first window); it now counts what the posts state.

## C-081 The frozen engine's contracts (engine 93a04676, D-469..D-514; coordinator, 2026-11-25)
- **(a) The prints' retention counts a session once it has opened** (engine D-512 contract a, `fill::prints_retained`):
  `core.prints_perished_at(session, instant)` (0063) counts the last five sessions whose 09:30 New York open is at or
  before the instant (every XNYS session opens then; the engine's calendar `open_at`). Every claim-time and
  scheduling check uses it: a republish reading EXQ01's prints at its claim, a day block's published days at its
  claim (`guard_perished_blocks`), a scoped republish's schedule. The planners keep the date form (the sessions
  before the UTC date): their plan is checked again at the claim. Before, core counted the sessions before the UTC
  date, so for the hours after Monday's open it still claimed a republish of the session the provider had dropped.
  Test `freeze.rs::a_session_counts_toward_the_prints_retention_once_it_has_opened` (the engine's Sunday-evening
  example; EST and EDT opens).
- **(b) A copy-forward revision is refused when the revision it replaces is no longer the published one**
  (D-512 contract b): already so since C-074 (`publish::republish_checks` locks the day's published revision of the
  layer and refuses unless it is the bundle's `replaces`; none published refuses too). Tested by
  `republish.rs` ("but 2025-12-10's published base revision is now"). No change.
- **(c) A coordinates view may carry top-level `terminal_state` and `terminal_reason`** (D-512 item 1): core stores a
  view whole (any JSON object) and serves it whole (`detail=coordinates`); it reads none of its fields. Tested with
  the frozen engine's own projection of IBIT's M0-GAMMA of 2024-08-15 (withheld whole,
  `coordinates-2024-08-15-IBIT-M0-GAMMA-withheld-whole.json`) in `reader_api.rs`. No code change.
- **(e) IP01's registry view re-materialised in each home** (D-478/D-480, INT-TEMP-IP01-FROZEN-REGISTRY@2): every worker
  home on the cluster is an `emptyDir` (`VYREON_HOME=/work`), so each pod writes the view its build carries and none
  holds an older copy (a worker refuses a home whose copy differs). Now a test: `ops_scripts.rs::every_worker_home_on_
  the_cluster_is_empty_when_its_pod_starts`. A persistent home outside the cluster (the droplet's, a laptop's) sets
  its `h4-ip01-registry-dev1/registry-view.json` aside once before the frozen engine runs there.
- `VYREON_CORE_REFCHECK_RERUN_HOURS` is "6" in this release's 20-core.yaml: the backfill resumes with it (C-080 fixed
  the dump the re-runs read).

## C-082 FXI's cash deliverable in the OCC ledger (engine D-483; OCC By-Laws Art. VI §11A, memo #52545)
A strike offset whose special went ex before its strike reduction states `special_cash_per_contract`: OCC's cash
deliverable per standard contract on the special's ex-date, as the memo states it. FXI 2023-06-08 (cash ex 06-07, memo
#52545: 100 shares + $14.90): `14.90`; EEM 2019-12-17 (cash ex 12-16, memo #46168: 100 shares + $26.63): `26.63`. The
engine reads that session's standard contracts in those terms (`standard_cash=`), and without the figure as `unknown`
(no standard contract sound that session). Core's checks (`adjustments::check`): required exactly where the special
went ex before its strike reduction, refused elsewhere, positive, and the special per share times the 100-share
deliverable to the penny (both memos' figures are). Served in every claim's ledger as before; an engine before D-483
ignores the field. Test `adjustments::tests` (the two figures; each rule refuses a real entry altered to break it).

## C-083 Every tape is captured again for the frozen engine's reader (engine D-472, D-480; coordinator, 2026-11-25)
The frozen build's tape-reader identity is new (`CARRIED_OVER` empty): no stored cache is its. Core keys caches by
`METHOD+reader identity`, so the old ones stay and the new are captured beside them. One operator command after the
release (`release.sh` registers and admits the build): `vyreon-core tape recapture FREE_REPORT_64 <build>` queues one
TAPE job a session (scope `{"recapture": true}`) from the replay files' first session (2023-05-24, `core.source_coverage`)
to the last session before today in New York (the nightly captures today's); run again, it queues only what no tape job
of the build holds (and leaves a session an unfinished tape job of another build holds: the hand-over carries it).
Claimed oldest first; day blocks wait for every tape up to their last session (`core.claimable_job`, unchanged), so the
backfill resumes behind the re-capture; a republish that reads the tapes waits too. The progress post says "Tapes for
the new reader: N of M sessions captured; backfill days from D wait for them". The recompute of the tape families'
already-published days (labels bumped: D111@12, EVC01@17, UPATH@15, UACT@8, UQTR@9, DLM-VWAP@3.2.9, IP01@2) is C-079's,
planned by the watch once the build publishes a whole day and scheduled within the spend ceiling (`vyreon-core
recompute FREE_REPORT_64 <build> --plan` shows it). Note: the nightly day block waits behind the re-capture as any day
block does (its tapes window reads every earlier session's tape). Test `freeze.rs::every_tape_is_captured_again_for_a_
new_reader_and_the_backfill_waits_for_it`.

## C-084 The owner's phase-1 stop rule, the part core counts (owner, 2026-11-25: MILESTONES "PHASE-1 RUN RULE")
*Status (2026-11-29): superseded by C-090 (the stop rule stops only for systematic breakage) (plan line 5.12, from `checks/decision-audit/remaining-2026-11-28.md` 3.3 (c) row 11, PROVEN texts).*
For the newest running build, over its first 20 published days and then continuously (`stoprule.rs`), a day looks bad
when an attempt of the build failed on it and the build has not published it (a failed day-block lease naming the day,
after the build's admission; an input-plan refusal is the provider's inputs, C-075's DAY_REFUSED, not counted), or its
current reference check completed with unexplained failures (`failed_unexplained`; `failed` from a suite without
rulings). Judged days: those and the published days whose current check completed. The progress post carries the
running share once a day is judged ("Stop rule: 14 of 21 judged days look bad (67%): …"); from the 20th published day,
past half of the judged days, the watch raises STOP_RULE ("Published numbers affected"), which says that core's count is
an upper bound and that whether each day is an engine fault that changes a published value, not the suite's or the
provider's, is the coordinator's classification, verified before stopping. `vyreon-core stoprule <profile> [<build>]`
lists the bad days with why. Days published by a republish (copy-forward) are not the build's own computation and are
not counted. Test `freeze.rs::the_stop_rule_counts_bad_days_and_alerts_past_half_from_the_twentieth`.

**C-073 amended (coordinator, 2026-11-26): no re-run of a revision about to be replaced.** Phase 1 recomputes every
day on the frozen engine (93a04676), but the re-run watch kept queueing checks of days published by older builds
(2024-07-10..09-05, 1ae946f7/1134003a) that the frozen build's queued day blocks will publish again: ~3.5 h of
download and check per day, beside the tape re-capture's provider budget, judging a revision about to be replaced.
Now a published day covered by an unfinished (QUEUED or LEASED) day block or republish of a running build (the day
between its `next_session` and `last_session`; a compare-only block publishes nothing and covers nothing) gets no
re-run, a queued or failed one is cancelled ("their revisions superseded or about to be"), and it is not counted as a
check not run (REFCHECK_NOT_RUN); a re-run already running is left to finish. Once the block publishes the day, its new
revision is checked as any published day is (its worker's check, else a re-run); if the block ends without publishing
it (cancelled, failed), the old revision's re-run is queued again. Test
`automation.rs::a_day_about_to_be_published_again_is_not_checked_until_then` (fails on the old watch).

## C-085 A day block's memory limit is what the node can give (coordinator, 2026-11-26)
*Status (2026-11-30, `core-s18`): C-123 (release audit 2026-11-30, core.agy 7): the refcheck and republish ScaledJobs now carry the same two overlap settings (`deploy/k8s/50-keda.yaml`); edited, not applied.*
Pass 1 at eight blocks on 714e47a3: four of eight blocks died on their first compute day, between 12:40 and 12:52 UTC−6.
Three were evicted by the node, at 12.4–13.0 GiB of pod working set. The node is s-8vcpu-16gb, with 15.6 GiB capacity,
13.33 GiB allocatable, and about 3 GiB taken by the system and daemons. The fourth was OOM-killed at its 14 GiB limit.
The engine sizes its task pool to the pod's cgroup limit (`runtime_resources::available_memory`, D-007). A 14 GiB limit
told it about 1.5 GiB more than the node could give. The overlap that makes the peak is the day's compute, with the
`vyreon-worker` process up to 5.6 GiB resident, running beside the next day's download, with the `vyreon-inputs` quote
window up to 5.6 GiB (D-410). The engine has no switch for that download overlap. The gate days fitted; the larger 2025
days do not.
**Decided:** the full-day jobs get a 12 GiB limit, equal to their request, so the engine plans against memory the node
has. The day blocks set `VYREON_OVERLAP_SURFACES=off` and `VYREON_OVERLAP_FIELD=off`, the engine's documented speed-only
switches (D-405: each `off` restores the old order, the outputs are unchanged), which lower the compute peak. The cost is
compute time per day. This applies to new block pods; running ones keep their spec.
**Open, the owner's:** a memory-aware next-day download (an engine change, a freeze exception), or 32 GB nodes (cost).
The pass-1 data decides it: whether blocks still die at 12 GiB, and the extra time per day.

## C-086 The backfill's day blocks ramp up, one at a time until a build has proven itself (owner, 2026-11-26: approved)
*Status (2026-11-29): amended by C-094 (plan line 5.12, from `checks/decision-audit/remaining-2026-11-28.md` 3.3 (c) row 11, PROVEN texts).*
On 2026-11-26 seven backfill blocks started at once and shared the 1,900-a-minute request budget from their first minute:
their first days downloaded in about 3.5 h instead of about 1.75 h. And the one-real-day gate (a build runs one block until
it has published a real day clean) was kept by hand. **Decided** (migration 0064): KEDA's count for the backfill's day blocks
(`core.scaler_count('DAY_BLOCK', build, false)`) is at most `core.backfill_block_room(build)`: 0 while a backfill block of the
build was leased in the last 20 minutes (`work::RAMP_MINUTES`); else, until `core.build_proven(build)` (a base revision of the
build's own computation, published, with slots, and a day-local revision on it, neither holding an engine-fault slot by the
watch's count, `core.revision_tally`), 1 minus its live backfill-block leases; else 1. KEDA's `accurate` strategy deducts a
pending Job, so a 1 starts one pod; its lease makes the count 0 for 20 minutes. The claim itself is not gated (as C-073's
budget): a pod that started in the one window KEDA leaves (Running, not yet claimed, about a second of each 30 s poll) still
claims, so a second block can start rarely; gating the claim would change every test that claims blocks and was not asked.
The daily session's block is never held. The watch does not call a held block stalled (`core.backfill_held`). `day-block`'s
cap is 12 again (owner, 2026-11-26), a ceiling only. `vyreon-core backfill status` shows each running build's state. Tests
`backfill.rs::backfill_blocks_start_one_at_a_time_until_the_build_published_a_real_day_clean`,
`a_block_the_ramp_holds_back_is_no_stall`.

## C-087 The backfill's stop is one flag in the database (owner, 2026-11-26: approved)
"Stop the backfill" was done by hand twice (2026-11-25, 11-26): every queued or leased backfill block and pass cancelled with
`queue cancel`, the queued re-runs cancelled, and `VYREON_CORE_REFCHECK_RERUN_HOURS=off` set in 20-core.yaml, which needs a
core restart (and the raw apply of that file took core down, C-088). **Decided:** `vyreon-core backfill stop <reason>` does it
in one transaction (`backfill::stop`): `core.queue_control.backfill_stopped` set with the reason, every QUEUED or LEASED day
block and ordered pass that is not a daily session's (priority 0) and every QUEUED reference-check re-run cancelled
(`work::cancel_in`). While it is set the scaler counts no backfill block, pass or re-run, the watch queues no re-run (as the
setting's `off`) and held work is no stall. `backfill resume` clears it (the cancelled blocks are scheduled again by hand,
the owner's call); `backfill status` prints it. Both are logged and said on the progress channel with the reason. Test
`backfill.rs::the_backfill_stops_and_resumes_by_one_flag`. Also (owner, 2026-11-26): `deploy/k8s/ops/apply-core.sh` applies
20-core.yaml with the running core image in place of its placeholder and refuses while one would remain; release.sh step 11
no longer stops on a kind whose work was cancelled before a pod claimed it (2026-11-25's false stop on `refcheck`), and still
stops on one claimable with no claim (tests `ops_scripts.rs::apply_core`, `release_verify`).

## C-088 Core's own downtime costs no lease (owner, 2026-11-26: approved)
Core was down 13:28 to 13:48 MT on 2026-11-26 (InvalidImageName). The nightly block's worker (job 30062) went on downloading,
its heartbeats failing; the restarted core's sweeper ended its lease for the missed heartbeats and the worker stopped, about
3 h lost. **Decided:** at `serve` start, after the single-instance lock and before the sweeper or the API runs, every live
lease gets at least the lease period from now (`work::grace_on_start`): the time a heartbeat has while core is up. The
simplest correct rule: expiry then counts only time core was up, to within one lease period; a worker that died meanwhile is
found one lease period (5 min) later. A lease with longer to run is not shortened; each lease past its expiry is logged.
Test `backfill.rs::core_downtime_costs_no_lease`.

## C-089 A nightly run that restarts is said at once (owner, 2026-11-26: the nightly is pilot-critical)
What already alerts on the nightly: SESSION_LATE (a session's base not published by 20:00 MT the next day), REPORT_AT_RISK,
DAILY_STOPPED (not queued, or its build stopped), JOB_FAILED (out of attempts), STALLED (no daily pod for 30 min),
JOB_THRASHING, NO_PROGRESS. The gaps: (1) a lost lease or a failed attempt that is retried was housekeeping, so the
2026-11-26 lease loss (13:45 MT, about 3 h redone) was seen only by an agent; (2) the deadline is the next evening, and only
from `VYREON_CORE_DEADLINES_FROM`, live 2026-11-30, so the nightlies of 11-23 to 11-27 have no deadline alert (a setting,
left to the owner). **Decided** (AGENTS.md: an observability gap becomes a notification): a daily session's job (priority 1)
whose attempt ends unfinished and is queued again is posted on the alert channel at once ("Nightly run of Nov 25 stopped
before it finished (its lease expired); it starts again by itself …"); out of attempts it is JOB_FAILED as before; the
backfill's retries stay in the log. Test `backfill.rs::a_nightly_run_that_restarts_is_said_at_once`. **Amended the same day
by C-091:** the post is now the general worker-stop alert (every worker's stop, the nightly's named as the nightly, with
the pod's cause), said within a minute by the service rather than in the lease's transaction.

## C-090 The stop rule stops only for systematic breakage (owner, 2026-11-26; amends C-084)
*Status (2026-11-29): amended by C-094 (plan line 5.12, from `checks/decision-audit/remaining-2026-11-28.md` 3.3 (c) row 11, PROVEN texts).*
C-084 counted unexplained reference failures toward the stop. **Decided:** STOP_RULE is raised for systematic breakage only:
(1) days not published after a failure of the newest running build (an input-plan refusal not counted, as before), past half
of the days the build attempted (published, or not published after a failure) from its 20th published day; the denominator
is the attempted days, not C-084's checked days, since the reference checks no longer count; or (2) any published day on
which one measurement was withheld for an engine-stated reason on every object it has, two or more (as M0-ANALYTICS and
INT-IVSC01 on all ~62 assets): one such day raises it. The watch's count of each published revision now names those
measurements (`core.revision_tally.whole_faults`, migration 0064, which drops the kept counts to count them again, as 0062).
Local value errors, unexplained reference failures and engine-fault slots that are not a whole measurement, are counted and
listed apart for the fix pass by `vyreon-core stoprule` and raise nothing. Test
`freeze.rs::the_stop_rule_stops_for_systematic_breakage_only`.

## C-091 Two plain channels: progress says what moved, alerts say what broke and what needs the owner (owner, 2026-11-26)
The progress post misled the owner for a day ("20 of 597 days done … nothing broken" while 5 of 8 blocks had been killed for
memory or evicted, the 20 days from five builds, 🔴 beside "nothing broken", a stop-rule line, history-layer jargon, a
recompute post contradicted within the hour), and the alerts channel "looks like a disaster" (a 15-line digest, reference
disagreements as "Needs you" for four days, alerts caused by the deliberate backfill stop, a secret's name and a README path
in a post, a NO_PROGRESS that healed in 8 minutes, a command in every post) while the worker deaths raised nothing.
**Decided:**
- **Progress** (`progress::compose`): only a block started ("Started: Oct 1 – Nov 20, 2024 (35 days)", "Started again: … (N
  left)", "Nightly started: …"), a block finished ("Finished: … · 35 days kept", from the days its build published), and,
  on the morning heartbeat, the database's progress: "Database: K of 597 days kept (current build) · finish ~Dec 14 at the
  measured rate" (`progress::database_line`: the phase's sessions published whole by the newest running build; the finish
  from that build's days kept in the last 24 h, said once it has kept 3 and run 2 h). Removed from progress: each day's
  line, "Needs a look", the logged events, hand-over and drain lines, the history-layer, tape and re-capture lines, the
  stop-rule line, the nightly status line, "nothing broken", the morning spend line and the recompute posts.
- **Alerts**, three kinds (`watch::alert_for`): 🔴 "Needs you: what: what to do" only for the owner's own actions
  (`watch::needs_you`: the spend near the ceiling, the provider's key or account, a larger volume; a recompute or a
  scoped recompute waiting for a decision); ⚠️ "Problem: what", whether published numbers are affected, "The
  coordinator is on it" (reference disagreements included); ✅ "Resolved" once. No command, file, setting, secret, id or
  code (`plain::for_alert` on every alert). Worker deaths are ⚠️ with their cause (`deaths.rs`): each lease that
  expired or failed, said once (`core.lease_death`, migration 0065), those of one minute in one post; the cause from the
  worker's pod, read by core from the Kubernetes API (`core_api::deaths`; the core Role may now `get` pods): killed for
  memory, evicted by its node, pod gone, still running (core unreachable), time limit, exit code; else the lease's own.
  NO_PROGRESS opens quietly and is alerted only once it has held 30 minutes (`core.problem.quiet`); one that heals
  before is never said. While the backfill is stopped by the owner (C-087) the stop posts once ("Backfill stopped by the
  owner's decision; the nightly continues"), and what it causes (NOT_DERIVED from its cancelled passes, REFCHECK_NOT_RUN)
  is neither opened nor resolved, and no recompute is decided.
- **The 09:00 digest** is three lines (`watch::digest_post`): the verdict (🔴 needs you / ⚠️ problems open, the
  coordinator is on them / 🟢 running fine), the database line, and what needs the owner (a spend not known included) or
  "Nothing needs you". The full digest stays behind `vyreon-core digest`, the problems behind `vyreon-core problems`.
Tests: `deaths.rs` (pod causes, the post), `plain.rs::an_alert_names_no_command_file_or_secret`,
`backfill.rs` (the stop's own consequences not alerted, a nightly's stop said), the progress and digest renderers.

## C-092 Provider work starts slowly after the budget pressed (owner, 2026-11-26)
C-073's scaler counted nothing for the backfill's provider work for 5 minutes after any budget wait, then everything
claimable: tapes, bursty by nature, all stopped starting, then all started at once, saturated the 1,900-a-minute budget
again and stopped again. **Decided** (migration 0066, the simplest rule that does not oscillate: a slow start with
hysteresis, the way TCP recovers from congestion): within 5 minutes of a wait (`budget::PRESSURE_MINUTES`) nothing new
starts, as before; then, until 30 minutes from the wait (`budget::SLOW_START_MINUTES`), at most one new pod of a kind a
minute (the count is 1 unless a backfill job of that kind and build was leased in the last minute, under KEDA's `accurate`
deduction of pending Jobs); with no wait in 30 minutes, every claimable job counts. A wait during the slow start stops new
starts again. Running pods are never touched. A headroom-proportional count was not taken: the scaler would need the
budget's per-minute ceiling, a core setting not in the database. The day blocks keep their own ramp (C-086: one in 20
minutes), slower still, so pressure only delays the next block; the daily session's work and the ordered passes always
count. Test `backfill.rs::provider_work_starts_slowly_after_the_budget_pressed`.

## C-093 Every progress post ends with what is running now (owner, 2026-11-26)
On 2026-11-26 C-079's held recompute was released when the spend became known (14:43 MT) and started 8 full day blocks at
14:44 MT, after the backfill had been stopped by hand; nothing in the progress channel said what was running, and only an
agent reading core's log noticed (cancelled ~15:58 MT). Owner: "seeing live jobs in the progress discord channel would be
useful". **Decided:** every progress post (each started/finished post and the morning heartbeat) closes with one line,
"Running now: 8 blocks (Jul 16 – 18, 2024; …) · the nightly (Nov 25, 2026)", or "Running now: nothing"
(`progress::running_line`): the day blocks holding a live lease at the window's end, each by its whole span, the nightly
named apart. No timed post: the line rides the posts that already go out, so a quiet half hour stays quiet. The line is
no event, so it never counts as carried (C-073). Test `progress::tests::running_now_names_each_block_and_the_nightly`.
Amended the same day (owner: "worth keeping the % of readings number"; C-091 had dropped it with the per-day line): the
database line carries the share of the kept days' slots with a value, "Database: 212 of 597 days kept (current build) ·
99.4% of readings measured · finish ~Dec 14", over the day's two layers as the watch has counted them
(`core.revision_tally`; a day not counted yet is not in the share). Test `digest_format.rs`.

## C-094 Stage-1 audit (Codex and Gemini, 2026-11-26): eight blockers fixed at five sites, the rest catalogued
Reports and triage: `~/claude-artifacts/audits/2026-11-26-stage1/` (`core-stage1.md`, `core-stage1.agy.md`,
`triage/core-stage1.triage.md`). 30 distinct findings: 23 real (no wrong published number), 2 not real, 5 by decision.
Fixed before the release, by the owner's run model (what can run backfill work while stopped, break the gate or the
ramp, stop the nightly, or mislead the owner about the run's health):
1. **Recompute is off for the run** (`20-core.yaml` `VYREON_CORE_RECOMPUTE` "off"). With "on", core starting on this
   release (migration 0064 creates the stop flag false; the ceiling moves 500 → 750) could decide a held plan before
   `backfill stop` was set, and C-079 would plan recomputes from the canary's first day without the build being proven.
   The owner's rule is recompute after the run, by method version: turned on again then.
2. **The engine-fault count** (`watch::FAULT`, `COUNTED`): never NULL (a healthy body with no terminal reason gave NULL,
   which `bool_and` ignores, so ONE faulted asset read as "on every asset" and raised the stop rule); a direct owner's
   body is read too (`failure_reason`, `coordinates[].reason`: M0-PRINT-SIZE's PARENT_ENGINE_FAULT on 15 of 15 counted as
   no fault, so the gate could certify the day). **C-090 amended:** a whole fault is two or more objects faulted and
   every other object withheld whole (IBIT's empty chain beside 62 faulted assets was "local" before and raised nothing).
3. **The published revisions are counted every minute**, not only with the 09:00 digest: the one-real-day gate, the stop
   rule and the readings share read these counts and lagged up to 24 h.
4. **`apply-core.sh` refuses a manifest whose `VYREON_CORE_DAILY_BUILD` is not the live one** (a lagging checkout
   would revert it and core would queue no nightly), as release.sh's preflight does.
5. **"Running now" counts the other kinds** ("· also 3 tape captures, 1 history pass"): "nothing" only when no lease of
   any kind is live.
Tests: `freeze.rs` (the three body shapes), `progress` unit, `ops/tests/apply-core.sh` case 5; suite 273 ok.
**For the owner (not changed):** `build_proven` has no override (a canary day with one accepted engine fault keeps the
ramp at one block); three FAILED day blocks pause the whole queue, the nightly included (`FAILED_DAYS_PAUSE`), which
sits badly with "record every fault and keep going". Catalogued: `docs/PHASE1_CATALOG.md`.
Amended the same evening (owner, on the gate: the test is "can the engine execute a small block", "to avoid scaling to
N nodes and having all N fail"): `core.build_proven` (0064, not yet deployed, edited in place) holds the ramp only for
a day with a measurement faulted on every asset (`whole_faults`), no longer for any engine-fault slot. A local fault is
a catalog line. Test `backfill.rs::backfill_blocks_start_one_at_a_time_until_the_build_published_a_real_day_clean`.
And (owner, the same evening: "the nightly should never get paused. that is a essential thing to keep going"): **no
count of failed days pauses the queue** (C-035's `FAILED_DAYS_PAUSE` at 3 paused everything, the nightly included).
Each failed day is set aside, logged (with the count from the third) and alerted (JOB_FAILED); systematic breakage is
the stop rule's to say (C-090); stopping the backfill is `backfill stop`, which never touches the nightly. Still
pausing the whole queue: a TAPE job out of attempts (catalogued). Test
`work.rs::a_lost_workers_block_resumes_and_a_failed_day_is_set_aside`.

## C-095 The provider's refusals are recorded, slow the budget and are said; the nightly keeps a reserve (owner, 2026-11-26)
The nightly of 2026-11-25 (job 30062) lost 28 assets' ACT01 capture to HTTP 429 (140 engine faults; 0 on 11-23 and
11-24) while eight recompute blocks drew beside it and core had counted 1,540 to 1,770 requests in those minutes,
under its 1,900 ceiling. Intrinio's own usage report gives one limit: 2,000 calls in a fixed one-minute window for
the whole account. Which limit refused is **not known**; C-076 met the same symptom on 11-23/24. The owner: do
these first, lower the ceiling (1,750 or 1,800) only if they give no conclusive answer.
1. **Recorded** (`core.provider_refusal`, 0067; worker API `POST /budget/refusals`): each refusal a worker meets,
   with the provider's words and rate-limit headers, a stated Retry-After, the endpoint's path (never its query) and
   what core held against the ceiling at that moment. `vyreon-core budget` lists them by endpoint.
2. **The budget backs off:** after a 429 the ceiling is halved and comes back linearly over 5 minutes
   (`budget::ceiling`; multiplicative decrease, additive increase, the shape of RFC 5681 section 3.1). The numbers
   are ours, not measured.
3. **The nightly keeps a reserve:** while a worker of the daily session (priority 1) drew in the last 2 minutes, a
   backfill worker's draw sees the ceiling less `VYREON_CORE_INTRINIO_DAILY_RESERVE` (600 in the manifest: the
   nightly's pod drew up to about 800 a minute alone on 11-26; our choice). The nightly holds the only inputs that
   cannot be fetched later (the trades endpoints keep 7 days).
4. **Said:** PROVIDER_THROTTLED on the alerts channel while a 429 came in the last 30 minutes (count, workers,
   core's count, the provider's words); it resolves by itself.
Not done here: the droplet's capture timers (12:00 and 02:00 UTC) and laptop tools use the same key outside core's
count; the refusals' record will show whether that matters. The engine's side (the report, ACT01's longer patience)
is engine D-565. Tests: `budget_tape.rs::a_refusal_halves_the_ceiling_and_the_daily_session_keeps_a_reserve`,
`watch.rs::the_providers_rate_refusals_are_said`, `worker_api.rs`, `budget::tests`. Not yet seen on a real refusal.

## C-096 What the phase-1 run leaves behind for the catalog: logs, step history, the census (owner, 2026-11-26)
*Status (C-105, engine D-571; built, not verified on a real day): a FIELD body's reading here is amended: an array of visibility OBSERVATION states nothing, and each FIELD group's coordinates and arrays' cells are read.*
The owner, on instrumentation for the run ("recording ALL faults"): keep every pod's logs, record what the per-day
report lacks, keep the step history, a fault census, a provider-anomaly ledger. Core's side:
1. **A day's logs are kept** (`archive::RUN_LOGS`, category `run-logs`, the perishables' own path through a signed
   Spaces URL; 0068): for any session of a day block's job, published or not; never counted missing, never frozen.
   Until now only a failed attempt left evidence (121 records, none of a day that published). The engine packs and
   sends them (engine D-565/D-566).
2. **Step history** (`core.lease_step_log`, a trigger on `core.lease_step`): one row each time a lease's step or
   wait changes; `vyreon-core steps <job>` prints them with how long each lasted.
3. **The census** (`census::withheld`, `vyreon-core faults <profile> <first> <last> [<build>]`): what the published
   days withhold, by measurement, grain (slot, role, coordinate) and stated reason, with counts, assets, days and
   examples; ENGINE for the engine's own reasons, STATED for the rest. It judges nothing. Read on production's
   2026-11-25 (0.6 s for the day): 30+ lines, the largest DLM-UNUSUALNESS / role / INSUFFICIENT_HISTORY 13,657 on
   64 assets; the slot share the progress post states ("% of readings") does not count role and coordinate
   withholdings.
4. **The provider-anomaly ledger** is the census's STATED lines plus `core.provider_refusal` (C-095) and
   `PROVIDER_FAULTS.md`: no new table; a stated reason does not always name the provider endpoint behind it.
The per-day report's new fields (download parts, idle waits, memory, refusals) are the engine's; core stores the
report as sent. Tests: `perishable_archive.rs` (logs before publication, a session outside the block refused, the
step history, the census on the real slice).

## C-097 The run says itself: its timings and withholdings, without anyone looking (owner, 2026-11-26)
*Status (2026-11-29): the digest's "Most withheld" filter (reasons with INSUFFICIENT or HISTORY, DEPENDENCY_WITHHELD) is SUPERSEDED by C-110 on `core-s16`: the scorecard's count over the revisions of the last 24 hours (plan line 5.11).*
The owner, after an evening in which the nightly's idle hour and its ACT01 refusals were found only by reading a
pod's logs: "In general, you shouldn't have to go looking." Built before the canary, from stored data only (it
schedules, leases and publishes nothing; a failure of any part is logged and never stops a post):
1. **What each published revision withholds is counted once** (`core.withheld_tally`, `core.withheld_counted`,
   0069; `runview::count_uncounted`): by measurement, grain and stated reason, with the assets. The watch counts the
   newest first, six revisions a statement, after the minute's posts and only in what is left of its budget.
   `vyreon-core faults` sums the counts when every revision in its range is counted, and reads the bodies as before
   when not; the lines are the same.
2. **A published day with something to watch is said once on the progress channel** ("To watch: Nov 25, 2026 ·
   …"; a day with nothing adds no line): compute over 2 times the median of its build's previous days (up to 20, at
   least 5); its download asleep over 15 minutes for the captures' cutoffs; the provider's rate refusals on the day
   (its block's so far, when the worker has no earlier day); a withholding, not the engine's own fault, on at least
   16 more assets than the median of the previous counted days (two at most). This brings back a line per day only
   for a day that has a flag (C-091 removed every day's line). A day waits 30 minutes for its counts.
3. **The digest ends with the run's own lines** (posted and `vyreon-core digest`): days published in 24 hours, a
   usual day's download and compute and its longest step (the last 20 days), the provider's refusals in 24 hours,
   and the three largest withholdings that are neither the engine's faults nor for history. With nothing published,
   one line. C-091's three lines stand first, unchanged.
4. **`vyreon-core timings <profile> [<build>]`**: median and 90th percentile of the download, the compute, each
   stage, and a worker's first published day against its later ones.
The thresholds (2 times, 15 minutes, 16 assets, 20 and 5 days) are ours, to be tuned on the run's first days. **Not
built:** a progress line when a new build's methods queue recompute blocks: C-091 removed the recompute posts the
same day, and a recompute waiting for a decision is already "Needs you". Validated read-only on production
(2026-11-26: 23 base days with reports; the counts emulated from the bodies): a usual day 1.3 h download, 2.1 h
compute, longest step intent B (T); on 2026-11-25 PCR-UQTR-I01's QUOTE_COMPLETENESS_UNVERIFIED on 64 assets
against a usual 0. Not seen on a real report: `fill.cutoff_wait_seconds` and `block_refusals_so_far` (no published
day carries them yet). Tests: `runview::tests`, `perishable_archive.rs`, `digest_format.rs` (the counts' table gone,
the digest's three lines stand), `watch.rs`, `daily.rs`.

## C-098 Audit of the evening batch (Codex and Gemini, 2026-11-26): every real finding fixed (owner's standing rule)
*Status (C-105, engine D-571; built, not verified on a real day): a FIELD body's reading here is amended: an array of visibility OBSERVATION states nothing, and each FIELD group's coordinates and arrays' cells are read.*
Reports and triage: `~/claude-artifacts/audits/2026-11-26-evening/` (`core-evening.md`, `agy/core-evening.agy.md`,
`triage/core-evening.triage.md`; its row numbers below). 17 findings: 14 real, 2 by decision, 1 uncertain; none a
blocker, none a wrong number in `vyreon.*`. The owner, the same evening: "as a standing rule, fix anything you find
in audits ... I'd rather fix things asap than let them exist quietly." Migration 0070 (additive; it locks only
`core.withheld_tally`, `core.withheld_counted` and `core.perishable_unpacked`).
1. **A line end in a refusal's message restarted core** (G1): fixed. `budget::refusal_text` stores every word of a
   refusal as one line with no control character; the alert says the message through `one_line`.
2. **The backfill starved under repeated 429s** (G2): by decision (C-095 2 and 3, C-073); nothing changed.
3. **Scans of the never-pruned `core.budget_lease` inside the budget's lock** (C4, G3, S1): fixed without a new
   index. `COMMITTED` and `CEILING` read it through its `valid_until` index, bounded to leases whose validity ended
   in the last ten minutes (an older one made its last request over ten minutes ago; the latest release on record
   came 2.5 s BEFORE its lease's end). On production, 98,051 rows: 13.8 ms to 0.06 ms and 15.5 ms to 0.06 ms
   (EXPLAIN ANALYZE, read-only). The table is still not pruned: its rows are the request ledger, and deleting data
   is the owner's.
4. **The nightly's reserve came on only after a grant** (C3, G4): fixed. A draw by the daily session's worker is
   recorded (`core.budget_daily_ask`) and switches the reserve on for two minutes, granted or not. BUDGET
   BEHAVIOUR: the backfill is held to the ceiling less the reserve a lease-length sooner than before.
5. **The alert's "core counted X to Y requests a minute"** (C1): fixed wording: "core held X to Y requests against
   its ceiling (leases granted, spent or not)".
6. **A refusal's message and headers were stored and said unchecked for a credential** (C2, G8): fixed
   (`refusal_text` keeps nothing `evidence::unredacted` matches; the endpoint's query is dropped first).
7. **A NUL failed the insert and lost the record** (C2, G9): fixed with 1.
8. **A killed pod's day in flight leaves no run-logs** (C5, G5): by decision (engine D-566); not a core fix.
9. **The census read `measurement.value` alone** (C6): fixed. `census::stated` reads each body schema where it
   states a withholding (the module's head lists them), with two more grains, `cell` (of a FIELD array) and
   `array` (a company array). Production, 2026-11-25's three revisions: 61 lines and 21,224 statements before,
   83 and 22,210 after, no earlier line changed; the day's base alone takes 1.6 s, the three 5.9 s (0.6 s
   before), so the watch counts 3 revisions a statement, not 6. The counts (C-097) are truncated by 0070 and
   counted again by the watch.
10. **A failed packing of the logs could not be reported** (C7): fixed (`archive::unpacked` takes `run-logs`,
    for a session of the block; never counted missing).
11. **The census's header and lines were separate snapshots** (C8, G11): fixed (one REPEATABLE READ read).
12. **`committed` was read before the row was stored** (C9): fixed (one statement).
13. **A carried row counted for the build that carried it** (G6): fixed. With a build asked, a row is its
    computing build's (`carried_from_revision`'s), and the bodies are read, not the counts.
14. **A date inside a block's range that is no session answered as core's failure** (G7): fixed (refused).
15. **0068 seeded no step for leases running at its rollout** (G10): past; nothing to change.
16. **An older image cannot run after a newer migration** (both): recorded (`PHASE1_CATALOG.md`); 0070 adds one.
17. **The refusal count is of the reports that reached core** (Codex, uncertain): settled by reading the worker:
    real (`core_client.rs` `REFUSAL_POSTS`: at most 8 at once, the rest dropped). The alert, the digest and
    `vyreon-core budget` say "at least"; a day's own count is its report's.
Read for the same classes in the unaudited C-097 (`runview.rs`, `progress.rs`): a word of a body or a report (a
measurement, a reason, a stage's name) is said through `runview::said` (one line, cut, no credential); the list of
days to flag is read under a savepoint, as each day's flags were (on a transaction a failed statement would have
failed the window's own). Its work in the tick was already bounded and its failures logged.
Not changed, noticed by the triage: `watch::FAULT` reads `measurement.value` only, so an engine fault stated
inside a company or FIELD body would not count for the stop rule or the gate (hypothesis, not traced; it touches the
gate, so it is the owner's to order).
Tests: `budget_tape.rs` (the reserve at the ask, the bounded count, the endpoint's query),
`watch.rs::the_providers_rate_refusals_are_said`, `perishable_archive.rs` (the logs' not-packed report, a Saturday
refused, `the_census_reads_every_schemas_withholdings` on seven real bodies of the nightlies), `budget::tests`,
`runview::tests`. Not verified on real data: a real refusal's words; the reserve at an ask on the cluster; the
recount's time over the built days.

## C-099 The grants of any rolling second are bounded (2026-11-27; off unless set)
*Status (2026-11-29): `main`'s manifest sets VYREON_CORE_INTRINIO_PER_SECOND to 30 (`deploy/k8s/20-core.yaml`), so the bound is on wherever that manifest is applied; the heading's "off unless set" is the code's default (plan line 5.12, from `checks/decision-audit/remaining-2026-11-28.md` 3.3 (c) row 11, PROVEN texts), row 12.*
*Status (2026-11-30, `core-s18`): C-123 (release audit 2026-11-30, core R7): its "30 in an instant at most" corrected below (the bound is on grants per rolling second, not on sends); no code change.*
2026-11-27 10:01 and 10:07 MT, eight phase-1 blocks running: Intrinio refused 228 requests (HTTP 429, "You have
exceeded the limits for how frequently you can make API calls", no headers) on 3 workers, while core had counted
1,340 to 1,599 requests in the minutes before and 753 in the minute of the first burst; Intrinio's own usage
counter agreed with core's and states 2,000 a minute; the droplet was idle. So the minute does not explain the
refusals (nor did it on 11-25). The leases of the minute before show bursts: 67 requests used within 0.5 s by one
worker, 21 within 0.8 s, three workers at once. 2,000 a minute is 33 a second (the owner, 2026-11-27: "it could
literally be 60 min / 2000 requests converted to seconds"). Hypothesis, not proven: the provider refuses over a
window shorter than a minute.
`Budget::per_second` (`VYREON_CORE_INTRINIO_PER_SECOND`, 0 = off, the default): in `budget::draw`, the grants of the
last rolling second sum to no more than it; a draw gets what the second has left, or waits (0.05 to 1 s) without
recording budget pressure (that is the minute's, and stops the scaler). A worker's gate already takes a smaller
lease than it asked and waits when told to (at least 100 ms), so nothing changes in the engine. Bounding grants
bounds the sends a little late, never early; one grant may still be sent at once. *Corrected 2026-11-30 (C-123, release audit
core R7): "30 in an instant at most" was false. A grant may be spent for as long as it lives (30 s, `budget.rs`), so grants of
different seconds, each within the bound, can be spent by several workers in the same second: the bound is on grants per
rolling second, not on sends. No send trace after the cap shows an overrun (the 228 refusals predate it).*
Cost: more draws (a worker comes back about once a second while downloading). Test
`budget_tape.rs::the_grants_of_a_second_are_bounded`. Not run on the cluster.

## C-100 What the channels said wrongly or left out on 2026-11-26/27 (owner, 2026-11-27; words and reads only)
*Status (2026-11-29): item 5 ("% of readings measured" and the whole readings withheld a day) is SUPERSEDED by C-110 on `core-s16`: the database line says the scorecard's share of complete readings (plan line 5.11).*
*Status (2026-11-30): on `main` by the release core-rel1 (plan line 5.1; merge 74c05eb of core-s16 into main); not deployed; not verified on a real day.*
The owner pasted the two channels of the first night of the run. Five things read wrongly or were missing; each is
fixed in the words, with the real text as its test. Nothing in scheduling, leases, publishing or the budget.
1. **Sentences with holes** (`plain.rs`). "release: (owner): the date gate…", "release:: the evening audit's…",
   "Daily runs stopped: was withdrawn". The plain-words net took a code or a build's name and left its punctuation
   and the sentence without its subject. Now a removed code takes its own punctuation; "build <name>" reads "the
   build" (in a parenthesis of its own it still goes whole); a bare name after a preposition or beside an arrow reads
   "another build", "the old build → the new build"; "<name>'s" reads "that build's"; code ranges ("D-515..D-522",
   "C-069/C-070") go as one; "hand-over 25" keeps its word; a number after "jobs:" is a quantity and stays. Run over
   every problem and log text of the last seven days in production: none left reading broken by the patterns
   searched.
2. **A worker's stop** (`deaths.rs`). "about 52 min of work to redo; nothing left to redo" (a worker killed in its
   reference check after its only day had published). The time to redo is said only when the job is redone; a day
   block whose job was done says "its day had published; only what ran after it (its reference check) is lost".
3. **Days published** (`progress.rs`). The progress channel said blocks starting and finishing, not days landing.
   Each window's post gains one line before "Running now" when days published in it: "Published: 3 days (Sep 18,
   2026; …) · 5 of 597 kept", six by name, then counted; on the morning's post without the count (its first line
   states it). It is news: a window with nothing but published days posts. Not one line a day (C-091 stands).
4. **The spend line** (`spend.rs`). "-$1.62 a day over the last 23 h": DigitalOcean's month-to-date had fallen
   between two readings of one figure 13 hours old. A rate below nothing reads "rate not known (DigitalOcean's
   figure fell between its readings)", and a figure over 3 hours old has its age beside it. Words only: the spend
   the alerts watch is computed as before (a negative rate already added nothing). Core holds no price, so no
   estimate of its own is said.
5. **"% of readings measured"** (`progress::database_line`, the digest's second line). The share counts a reading
   as withheld only when it carries the engine's fault marker, so a day read 100% with whole sensors absent. The
   owner's number stays as it is; beside it, from C-097's counts (`core.withheld_tally`, slot grain, the engine's own
   reasons left out), over the kept days whose withholdings are counted: "· 131 whole readings withheld a day for
   stated reasons". Read apart and only where its tables are, so it can never fail the line. On production: the
   canary day's revisions 259/260 hold 128 (SAI-EXQ01 and M0-PRINT-SIZE on 64 each); the new build's first two
   days 129 and 132.

## C-101 Nothing pauses the queue by itself (owner, 2026-11-26 and 2026-11-27; on a branch, not released)
*Status (2026-11-30): on `main` by the release core-rel1 (plan line 5.1; merge 74c05eb of core-s16 into main); not deployed; not verified on a real day; the heading's "on a branch, not released" no longer holds.*
The owner, 2026-11-26: "the nightly should never get paused. that is a essential thing to keep going"; 2026-11-27:
"the system needs to eventually function without you". C-094's amendment took the pause off failed day blocks; the
decided-not-built sweep (2026-11-27) found two paths left that paused the whole queue, the nightly included, until
someone ran `queue resume`. Both are now contained to their job and day, by rules already in force (no new rule):
1. **A tape job out of attempts** (`work::requeue`): no pause. It stands FAILED, is logged ("Tape job for D failed
   for the last time (job J): why. Nothing is paused: the day blocks capture that session's tapes themselves.") and
   alerted (JOB_FAILED, as before). The day blocks no longer wait on a FAILED tape job (`core.claimable_job`,
   0071: they wait while it is queued or running): the worker fetches the caches core holds and its fill captures
   the rest from the provider (engine D-358, `vyreon-worker` `tape_caches_of`: "what core lacks, the fill captures
   from the provider as it always has"). A day whose tape cannot be had then stops with its own cause and is set
   aside and alerted like any day (C-094). Before, the day blocks of that session and every later one waited
   without end behind the FAILED job, even after a resume.
2. **A bundle core refused** (`publish::Error::Refused`, HTTP 422 on `POST /days`): no pause. Recorded in
   `core.bundle_refusal` (0071) and handled as C-075 handles a day its input plan refused: the first refusal of a
   job's day leaves the job one more attempt (a body changed on the way is refused too: the worker API test's
   truncated upload); a second refusal spends its attempts, so the attempt's end sets the day aside (FAILED,
   JOB_FAILED with the worker's stop message, the rest of its block queued again, the build going on; `queue
   retry-failed` or a new build tries it again). The worker is answered 422 as before and stops its day
   (`stop: D not published: refused by vyreon-core: …`), then reports the failure: no engine change.
Systematic breakage is said by the problems that exist (JOB_FAILED per job, DAY_REFUSED, the stop rule C-090's
count of days not published), not by a pause. **After this no automatic path pauses the queue:** `work::pause` is
called only by `vyreon-core queue pause` (an operator, or `release.sh`, which resumes its own pause).
QUEUE_PAUSED stays for those. Decided by: the owner's rulings above and C-094; C-075's precedent; PRODUCT_INTENT
("continuous measurements"; a miss is diagnosed, not a stop). Tests: `work.rs::nothing_pauses_the_queue_by_itself`
(two tape jobs failing in a row alert and pause nothing, the nightly's tape is still handed out, the failed tapes
hold no day block, a bundle refused twice sets its day aside), `work.rs::a_failure_message_with_a_credential_is_
never_kept`, `worker_api.rs` (a truncated bundle: refused, recorded, nothing paused, the other day handed out).
Not run on the cluster; a day block capturing a whole session's tapes itself after a failed tape job has not been
watched on a real day.

## C-102 — The reference suite runs 6 processes on a worker, not the node's 8 (2026-11-28; owner: "set to 6")
*Status (2026-11-30): on `main` by the release core-rel1 (plan line 5.1; merge 74c05eb of core-s16 into main); not deployed; not verified on a real day; the manifest setting reaches the cluster only when the manifests are applied.*
*State: built (deploy commit on `core-s9`, `50-keda.yaml`: `VYREON_REFCHECK_JOBS=6` on `day-block`, `day-block-daily`
and `refcheck`). Not released; not verified on a real day.*
Evidence (PHASE1_CATALOG, 2026-11-27/28): four day-block workers were OOMKilled 11 to 21 min into a reference
check that had started after its day ended. Read on a live pod (check of 2025-02-14): suite processes of about
1.53 GiB resident each, the worker process about 1.7 GiB, the pod's `memory.peak` at its 12 GiB limit. 8 × 1.53 +
1.7 = 13.9 GiB; 7 gives 12.4; 6 gives 10.9. On quicker dates the processes were 0.6 GiB. The basis is one sample
of five processes. A worker reads the setting at start, so it reaches new workers only. Better, not built: the
worker sizes the count from the memory it has (engine side).

## C-103 — Coverage is counted by complete readings, per sensor for every asset; a sensor that goes dark is said (owner, 2026-11-28)
*Status (2026-11-29): the counting rule stands; its base-only read, the 80/90% floor and the alert's base-only comparison are SUPERSEDED by C-110 on `core-s16` (every layer, the census's classes, the 95% gate, quiet during a backfill); built, not released.*
*Status (2026-11-30): on `main` by the release core-rel1 (plan line 5.1; merge 74c05eb of core-s16 into main); not deployed; not verified on a real day.*
*State: built (code `b57b65c`, tests `1d3c270`, on `core-s10`; migration 0072). Not released; not verified on a
real day: no production row has been read by either part.*

**1. The counting rule (the owner's).** A reading is one measurement of one object on one session. It is complete
when nothing in it is withheld: `core.withheld_tally` (C-097) has no entry for it at any grain. Coverage is counted
per sensor for every asset, never as an average; the floor is 80% of the sessions a sensor published for an asset
("one day per week"), 90% preferred (`coverage::FLOOR_PCT`, `PREFERRED_PCT`). What does not apply is left out:
`coverage::NOT_APPLICABLE_REASONS` (today `NOT_APPLICABLE` alone) names the reasons; a piece stating one does not
make its reading incomplete, and a reading withheld whole for one is not counted at all. A share is cut, never
rounded up (79.96% reads 79.9). This replaces how the 80% coverage goal was read until now (MILESTONES' Terms say
"per sensor over its asset-days"); the goal stays measured, not enforced.
- `vyreon-core scorecard <profile> [<first> <last>] [<build>]`: one line a measurement over the published base
  revisions: sessions, objects, readings, complete readings and their share, the objects under 80% and under 90%,
  the three worst objects, the commonest reason; the worst first (the largest share of objects under the floor,
  then the lowest share of complete readings). Tab-separated, like `faults`; no command here has a JSON form.
- It reads the counts and the key columns of `vyreon.measurement`; no body is read. A published revision not
  counted yet is left out and said in the first line, never read as complete. With a build, a carried row is the
  build's that computed it (as C-098 13).
- The digest (`runview::run_block`, both the posted and the full one) ends with one line over every counted
  session: "Coverage, complete readings: N of M sensors at 80% or more on every asset; worst: X (a%, n of m assets
  under), …" (a% is X's share of complete readings; up to three; "(k published days not counted yet)" when so).
  Read in a savepoint of its own under the counting limits; a failure is logged and the digest goes on without it.
- Cost, measured on the laptop's test database only, on rows copied out to 597 sessions (1.66 million readings,
  1.35 million counted withholdings; not production): the whole range 10 s, 23 sessions 0.35 s (`faults` took
  121 s over 23 days on production, reading bodies). Production's cost is not measured.

**2. SENSOR_WENT_DARK.** The gap: on 2026-11-24 the macro sensor's industrial-production input changed base at
the source and part of CDD-MACRO01 was withheld on all 64 assets, every day for four days, and nothing said so.
The rule (`coverage::dark`):
- Sessions are compared by the date they represent, never by publish time: a session with the trading session
  before it in the calendar, only when both have a published base revision whose withholdings are counted. A
  block's first session waits until the session before it is published; the store's first session is compared
  with nothing. Base revisions only, so no history window is in play. The build is not compared (see the open
  questions in the hand-back: the owner's wording was "the same build line").
- A sensor went dark on T when it was complete on at least 16 objects the session before
  (`DARK_MIN_OBJECTS`) and at least 90% of those objects state one same reason on T (`DARK_SHARE_PCT`). Sixteen
  is `runview::UNUSUAL_ASSETS`' figure, a quarter of the 64: a sensor that is routinely partial, or that lives on
  one object, is not judged. Nine in ten leaves room for a few assets with a state of their own and still needs a
  common cause. Both are ours, to be tuned on real days.
- It stays open while, on the last published session of the unbroken run of published sessions from T, 90% of
  those objects are still not complete (for any reason); it resolves when the sensor publishes again on more than
  the rest. One alert, one "Resolved"; the summary is restated silently as sessions are added (C-050). Key: the
  measurement and T. The alert: "Sensor went dark: X is withheld (reason) on n of the m assets it was complete on
  the session before, since <date> (k sessions so far, the latest <date>)", on the alerts channel like any
  problem; published numbers: affected.
- The counts do not name a role or a coordinate, so "the same piece" is read as "the same reason".
- Where it runs: the read uses `vyreon.measurement`'s keys, and no measurement is read under the problems' lock
  (round w, 4), so the watch reads it each minute after its counting (`refresh_dark`, a part of the tick: a
  failing read is WATCH_FAILING) and keeps the result in `core.sensor_dark`; the check reads only that, so a dark
  sensor is said the minute after its day is counted. The read is skipped while the published base revisions,
  the counted revisions and the calendar stand as at the last read (`core.sensor_dark_read`). Measured on the same
  copied rows: 0.65 s when something changed, 6 ms when nothing did.

Decided by: the owner's rulings of 2026-11-28 (the counting rule; the alert) and AGENTS "an observability gap
becomes a notification". Tests: `coverage.rs` (two, on the real slice of 2025-12-10 and three real bodies of the
2026-11-24/25 nightlies stored under the members and sessions each test names) and three unit tests in
`coverage`. Not tested with real data, for no frozen body shows it: a reading whose only stated pieces are
NOT_APPLICABLE, and a reading withheld whole for NOT_APPLICABLE. CDD-MACRO01's own days of 2026-11-24..27 have
not been read by this check.

## C-104 — An observation is not counted; BELOW_75_COMPLETE is (engine D-570, plan line 4.12.4; owner, 2026-11-28)
*Status (2026-11-29): §3's DLM-VWAP under the layers waits no longer: the scorecard reads the day-local and history layers (C-110); the observations are tallied apart (C-112). Both on `core-s16`, built, not released.*
*Status (2026-11-30): on `main` by the release core-rel1 (plan line 5.1; merge 74c05eb of core-s16 into main); not deployed; not verified on a real day.*
*Status (2026-11-30, `core-s18`): C-123 (release audit 2026-11-30, core R5, core.agy 2.1-2.3): the qualifier is also read on FIELD's top-level and group coordinates and on a company coordinate (`support.state`), and a qualified piece of a private visibility is counted at the grain `private`; BUILT, NOT VERIFIED ON A REAL DAY (no real FIELD or company body with BELOW_75_COMPLETE exists yet).*
*State: built (code `892f609`, tests `6bcb7f6`, on `core-s11` from `core-s10`; migration 0073). Not released; not verified on a real day.*

Plan line 4.12.4, verbatim: "(a) The figures a check measured are roles marked as observations (as D-569 did: tape
count, official, ratio): outside coverage and the unusualness score. (b) Each value role carries `qualifiers`, a
list of codes, empty for most. ... No code besides BELOW_75_COMPLETE keeps a value out of coverage." Core's part is
the assertion's D5 and A5 (`~/claude-artifacts/evidence/phase1-rebuild/4.12.4/assertion.md`, v3).

**1. The counts (D5).** `census::stated`, which the census and the watch's counts (C-097, and through them C-103's
scorecard) share:
- a role, array reference or coordinate of visibility `OBSERVATION` states nothing: an absent observation never
  makes a reading incomplete;
- a SUPPORTED value role (or coordinate) carrying a code of `census::INCOMPLETE_QUALIFIERS` (BELOW_75_COMPLETE alone)
  is stated at the new grain `qualifier`, the code as its reason. The scorecard counts the reading incomplete, as it
  does any stated piece; the census lists it on a line of its own (a published value, not a withholding). No other
  code changes a count.
- Migration 0073 admits the grain (`withheld_tally_grain_check`). Additive: no revision counted before carries an
  observation role or a qualifier, so nothing is counted again.
- The watch's "unusual withholdings" and day lines read the same counts, so a BELOW_75_COMPLETE value appears there
  under its code (a line said, not a problem raised). Stated, not changed.

**2. The routes (A5).** No code change: core serves what the engine published. `detail=full` is the stored body (no
`qualifiers` where empty); `detail=coordinates` is the view the engine projected at publication (from engine D-570,
`"qualifiers": []` on every value role, observations `EXPORT_OBSERVATION`, an absent one with its reason);
`detail=headline` is `vyreon.reader_scalar`, which from D-570 carries an owner's supported numeric observations beside
its values (the engine's bundle index, `h5_derived::headline_scalars`). The reader module's contract text says so.

**3. Not done here.** DLM-VWAP's coverage under this rule is read when plan line 5.3 (the scorecard on the
day-local and history layers) lands (assertion A7): the scorecard reads base revisions only. PCR-UACT-I01's is read
on the canary day (V2).

Tests: `core-db/tests/coverage.rs` `an_absent_observation_leaves_a_reading_complete_and_below_75_complete_does_not`
on the engine's real stored PCR-UACT-I01 body of SPY 2025-04-11 (`test_support::UACT_OBSERVATION_BODIES_2025_04_11`;
five members, each one field of the real body altered: as published, the official volume absent, BELOW_75_COMPLETE
and THIN_INPUT on `volume.total`, and the positive control with the two absent figures set back to EXPORT): three of
five complete; the counts and the census, from the counts and from the bodies, agree.

## C-105 — FIELD's member state arrays are observations; FIELD groups are counted; DIM01 and SUB01 in a private column (engine D-571, plan line 4.8.3; S6, S15; owner, 2026-11-28)
*Status (2026-11-29): the private column on the day-local and history layers is built (C-110, `core-s16`).*
*Status (2026-11-30): on `main` by the release core-rel1 (plan line 5.1; merge 74c05eb of core-s16 into main); not deployed; not verified on a real day. `PRIVATE_SENSORS` gains FIELD-SUP01 (C-121).*
*State: built (code `61221fa`, tests `bf4b883`, on `core-s12` from `core-s11`). Not released; not verified on a real day.*

Plan line 4.8.3, verbatim: "What makes a FIELD reading complete: matrix diagonals and SUB01's k3/k5 are NOT APPLICABLE,
not withheld ... Mostly a counting fix; pairs with 5.3." Core's part is the assertion's D5 and D6
(`~/claude-artifacts/evidence/phase1-rebuild/4.8.3/assertion.md`, v3) and settlements S6 and S15 (`4.8/SETTLEMENTS.md`).

**1. The counts (D5, S15).** `census::stated` (the census and the watch's counts, and through them C-103's scorecard):
- a FIELD body's (no schema) array cells are read except in an array of visibility `OBSERVATION`: the member state
  arrays (DIST01 `object_return_state`, OPTBR01's `*.object_value_state`, SUP01 `support_tensor`) describe the input
  population (engine D-571; S7 as narrowed by S21) and state nothing; a top-level coordinate of that visibility likewise;
- each FIELD group's coordinates (grain `coordinate`) and its arrays' cells (grain `cell`) are read: M0-FIELD-ANALYTICS
  states its statistics per carry branch, which the first version never read. Its `iv.*.object_value` arrays are values
  (S21) and are counted.
On revision 268 (2024-07-09) this moves the first build's DIST01 (1 cell), OPTBR01 (16) and SUP01 (18) out of the counts
once the engine writes the visibility, and counts M0's 4 group cells.

**2. The scorecard (D6, S6).** `coverage::PRIVATE_SENSORS` (FIELD-DIM01, FIELD-SUB01: the engine's sensor table serves
them to no reader, `vyreon-sensors/src/lib.rs:248-249`, `Reader::Other`) are outside the coverage count: `Scorecard::private`
holds them, the header names them, the command prints them under a heading of their own after the counted sensors; the
digest's line and the floor do not read them. NOT_APPLICABLE pieces (k3/k5, the diagonals) leave a reading complete, as
`NOT_APPLICABLE_REASONS` already says; an observation states nothing (C-104).

Line 5.3 carries the private column to the day-local and history layers (the assertion's note). Tests:
`core-db/tests/coverage.rs` `field_observations_state_nothing_and_groups_are_read` on the first build's real FIELD bodies of
2024-07-09 (`test_support::FIELD_BODIES_2024_07_09`, each with one stated field altered).

## C-106 — A history reading with nothing eligible is BEFORE_DATA_BEGINS or ABSENT (engine D-572, plan line 4.7.2; settlements H1, H12, H22; owner, 2026-11-28)
*Status (2026-11-29): §3's folding of the classes into the scorecard is built (C-110, `core-s16`: the window-member rule on the counted pieces); `history_census::starts` now keys listings by asset (it never matched).*
*Status (2026-11-30): on `main` by the release core-rel1 (plan line 5.1; merge 74c05eb of core-s16 into main); not deployed; not verified on a real day.*
*State: built (code `676c376`, tests `2e6196e`, on `core-s13` from `core-s12`). Not released; not verified on a real day.*

Plan line 4.7.2, as widened by the coordinator's settlement H1: "ONE rule for every window: its members are the sessions
on which the series exists on its current basis. Sessions before the store's first published day, before the asset's
listing (D-422), and before a break in the series ... are not yet observed, not ineligible." H12: "a statistic with
nothing eligible because the series has no earlier observed session on its basis (H1) is BEFORE DATA BEGINS for that
statistic; with earlier sessions that exist but are missing or withheld, it is ABSENT." H22: "A reading before an asset's
own series begins (IBIT's options before 2024-11-19) is BEFORE DATA BEGINS by H12, not ABSENT." Core's part is the
assertion's B5 (`~/claude-artifacts/evidence/phase1-rebuild/4.7.2/assertion.md`, v3).

**1. The classes (`core_db::history_census`).** A derived history statistic (a level percentile against its own 126 or
252 sessions, DLM-OPTIONS-VOLUME's prior 21-session mean, a robust z over 63 sessions) withheld for its history (its
stated reason INSUFFICIENT_LEVEL_HISTORY, INSUFFICIENT_WINDOW_SUPPORT, INSUFFICIENT_HISTORY or D-273's
HISTORY_OF_ANOTHER_METHOD_VERSION) with a count of 0 beside it is classed by its window's members M: the calendar sessions
of the window on or after the latest of the store's first published session, the asset's first listed session (the
earliest of its ticker spans) and, for the readings of options (DLM-PCR-OI, -PCR-VOLUME, -OPTIONS-VOLUME, -PCR-HISTORY,
-IV-CONTEXT), its first option session (`core.option_listing`, C-057). M = 0: BEFORE_DATA_BEGINS; M >= 1: ABSENT. A reading
withheld for today's own value (DEPENDENCY_WITHHELD) is not a history reading and is not classed. A D-170 contract-basis
restart is not a break (H1 leaves it to plan lines 4.1 and 4.10): AVGO's prior mean on its 2024-07-15 ex-date is ABSENT.

**2. The command.** `vyreon-core history-census <bodies> <store-first>`: one JSON line per classed reading (`owner`,
`object`, `role`, `class`, `members`), the form `hist_assert.py census` reads, from a day's derived bodies (a replay's
output directory, `vyreon-worker ordered-day`, or a JSONL of bodies). It reads `core.session`, `core.ticker_span` and
`core.option_listing`; it writes nothing. The store's first session is given (the replay names its store).

**3. Not done here.** The census report and the scorecard (C-096, C-103) still count the published days' withholdings by
reason; folding these classes into them waits for plan line 6.4 (the per-reading export's format) and 5.3 (the
history layer in the scorecard).

Tests: `core-db/tests/history_census.rs` on the first build's real derived bodies of 2024-07-09..07-15
(`test_support/fixtures/history-census`, frozen from `4.7/first-build/derived-<rev>.jsonl.gz`): every class of
2024-07-09 BEFORE_DATA_BEGINS; IBIT's prior mean BEFORE_DATA_BEGINS on each later day; AVGO's ABSENT on 2024-07-15; ABSENT
exactly where M >= 1. Its output passes `hist_assert.py census` against `4.7.2/expect-derived-<T>.json` on all five days
(`built-census-<T>.out` beside the assertion).

## C-107 — Core serves the previous macro reading's reference year; the earliest kept capture is the revision's reference; NOT_REPORTED_BY_FILER is ABSENT; the 6-K anchor checked against EDGAR (engine D-573, plan lines 4.6.1, 4.6.2, 4.6.6 and census rule 6.0 (f); settlements C1, C4; owner, 2026-11-28)
*Status (2026-11-29): §3's classes are applied by the scorecard (C-110, `core-s16`).*
*Status (2026-11-30): a 20-F filer's public float, stated NOT_REPORTED_BY_FILER, is NOT APPLICABLE on its dated filing-regime span (C-120); NOT_REPORTED_BY_FILER stays ABSENT everywhere else.*
*Status (2026-11-30): on `main` by the release core-rel1 (plan line 5.1; merge 74c05eb of core-s16 into main); not deployed; not verified on a real day.*
*State: built (code `4ec3119`, tests `b90d87d`, `d449f86`, on `core-s14` from `core-s13`). Not released; not verified on a
real day.*

Settlement C1: "The base worker marks INDPRO's break by comparing the capture's reference year (derived from the
observations) with the reference year of the last published reading, which core serves to the worker; the earlier
reading is recorded as an observation. Core alters no measurement." C4: "The revision record is computed in the base
worker against the earliest capture core kept for the session." Census rule 6.0 (f): "A concept the filer did not
report (CDD-FND01 NOT_REPORTED_BY_FILER) is ABSENT, not NOT APPLICABLE: the input did not arrive. Filing regimes are
outside facts ... an FPI's earnings release is a 6-K, not an 8-K (line 4.6.6)."

**1. The previous reading (C1).** `GET /worker/v1/macro/{session}/previous` (a lease's token; the lease's profile) answers
`{session, previous: {represented_date, indpro_reference_year} | null}`: the latest published CDD-MACRO01 reading before the
session, by represented date (the served order), whose `INDPRO.reference_year` observation is published
(`core_db::macro_context::previous`; one body per day is read, newest first, the day's 64 bodies being one capture's).
Bodies that state no year (every body before D-573, the first build's) are passed over; a superseded revision is never
served. Read-only. The engine's worker writes the answer beside the session's macro capture and records it in the
readings (D-573: `INDPRO.previous_reference_year`, `INDPRO.previous_reading_date`, and BREAK_IN_SERIES where the years
differ). In a parallel rebuild the answer depends on which days were already published: the observation states what was
compared, so a scheduling effect is visible (the draft's O-1.1 (a)).

**2. The revision's reference (C4).** Served by C-043's routes as they stand: `GET /worker/v1/input-captures/{session}`
lists every kept version with its `captured_at`, `GET .../{kind}/{identity}` returns one archive; the worker reads the
earliest kept macro capture (by `captured_at`) where it is not the one the day reads and records the revision (D-573:
`<S>.revised_from`). No new route.

**3. 6.0 (f) (`core_db::coverage`).** `FILER_ABSENCE_REASONS` = [NOT_REPORTED_BY_FILER], class `FILER_ABSENCE_CLASS` =
ABSENT (6.0's word, `history_census::ABSENT`); a unit test fails if it is ever added to `NOT_APPLICABLE_REASONS`, so a piece
stating it always makes its reading incomplete (as it already did: 6.0 (f) was met in effect, now it is stated and kept).
`FILING_REGIMES`: BABA and TSM report on Form 20-F (their latest periodic reports in the kept company captures of
2024-07-09 and 2026-11-27; one span over the first build's days, as the census draft `4.6/census-6.0f.md` found), so their
quarterly-only pieces and the 8-K anchor are NOT APPLICABLE by that outside fact and the 6-K anchor applies; every other
company filer the converse. Applying the classes to the scorecard's per-piece output is plan line 6.4's (with 5.3,
settlement C12).

**4. The EDGAR check (`tools/external/edgar.py events`, README item 4).** `sec_filing.earnings_release_6k_at` and its
history are judged against EDGAR's original 6-Ks, to the second (no item numbers: no completeness). Beside the product.
On the engine's eng-s8 bodies of TSM (2026-11-27, 2026-02-12) and BABA (2026-11-27) against the cached submissions of
2026-11-18: TSM's two anchors and 60 history cells MATCH; BABA's 6-Ks of 2026-11-19 and 11-23 are later than the cache
(FAIL by the cache's date, not judged).

Tests: `core-db/tests/macro_context.rs` (real bodies: the engine's eng-s8 CDD-MACRO01 from the kept captures 317 and 322
and the first build's of 2024-09-04, stored as published sessions), `core-db` `macro_context::tests`,
`coverage::tests::a_concept_the_filer_did_not_report_is_absent`, `tests/coverage.rs`
`a_concept_the_filer_did_not_report_counts_against_coverage` (TSM's eng-s8 CDD-CAPVAL01 of 2026-11-27: incomplete for
NOT_REPORTED_BY_FILER alone; its absent observation is no piece), `core-api/tests/worker_api.rs` (the route, for the
lease's profile; refused without a lease).

## C-108 — The tape's and the option certificates' new readings in core's census and map (engine D-574, plan lines 4.2.2-4.2.8, 4.5.1, 4.5.2; settlements T1-T11; owner, 2026-11-28)
*Status (2026-11-29): §1's own scorecard column is built (C-110, `core-s16`: UNDEFINED ON THE DAY, with the zero denominators).*
*Status (2026-11-30): on `main` by the release core-rel1 (plan line 5.1; merge 74c05eb of core-s16 into main); not deployed; not verified on a real day. `UNDEFINED_ON_THE_DAY_REASONS` gains the engine's nine named zero denominators and flat range (C-121).*
**State (decided is not built): BUILT, NOT VERIFIED ON A REAL DAY.** On `core-s15` from `core-s14`. Engine side: D-574
on `eng-s9`.

**1. NO_QUALIFYING_COHORT is UNDEFINED ON THE DAY (plan line 4.5.2 B3, settlement T7; plan 6.0 (d)).**
`core_db::coverage::UNDEFINED_ON_THE_DAY_REASONS` = [NO_QUALIFYING_COHORT], class `UNDEFINED_ON_THE_DAY_CLASS`: the asset
has options and there was nothing to compute that day; a piece stating it makes its reading incomplete (it counts against
coverage) and it is never added to `NOT_APPLICABLE_REASONS` (unit test
`coverage::tests::no_qualifying_cohort_is_undefined_on_the_day`). NOT APPLICABLE would need a dated outside fact (a listing
table stating fewer than two expiries listed at all); `core.option_listing` holds first listing sessions only, so every
case is UNDEFINED ON THE DAY. Giving the class its own scorecard column is plan line 6.4's (with 5.3), as C-107's classes.

**2. The tape's observations are skipped by the census as every OBSERVATION role (plan line 4.2.4b B4).** No change:
`census.rs` reads a role, array reference or coordinate of visibility OBSERVATION as stating nothing (C-104,
`census.rs:128-129`), so PCR-UACT-I01's seven tape-record roles, PCR-UPATH-I01's nine gate-2 roles and the `bins_present`
roles never make a reading incomplete. PROVEN by the code read; no test of the new bodies (they reach core at the canary).

**3. `docs/SENSORS.md`** states the readings of section 2.7 (D111, UPATH, UACT, UQTR, EVC01) and DLM-VWAP as D-574 makes
them: their labels, the presence rule, the labels on summaries, the observations, a failed restatement, the book read as
quoted and the earlier reader's caches served as they are (the definition of record 4.2.8 D3 names), BREAK_IN_SERIES on the
first session under the new reader.

**Not core's, recorded:** the engine fetches an earlier reader's caches under that reader's method version where core holds
none of the new one's (`tape_cache::fetch_missing`; the route takes the method version already). Whether core's tape-job
planning would schedule new captures of historical sessions under the new method version is not established here
(HYPOTHESIS: it keys on the method version; T5's "no recapture" stands until the owner's pre-canary evaluation).

## C-109 — A base left without its day-local revision stays published; the day is marked incomplete and computed again (plan line 5.8; owner decision 2.10c, 2026-11-28)
*Status (2026-11-30): on `main` by the release core-rel1 (plan line 5.1; merge 74c05eb of core-s16 into main); not deployed; not verified on a real day.*
*Status (2026-11-30, `core-s18`): C-123 (release audit 2026-11-30, core.agy 6.2, 9.1, 9.2, 14): only the non-compare block that published the base answers for it (`keep_base_incomplete`); `/v1/sessions` omits `incomplete` on a complete day (it served null); the job named is one still to compute the day (`next_session`, migration 0083); a compare-only block no longer covers a nightly session (`daily.rs`). BUILT, NOT VERIFIED ON A REAL DAY.*
**State (decided is not built): BUILT, NOT VERIFIED ON A REAL DAY.** On `core-s16` from `core-s15` (code `239f2d6`, `21f9dfd`;
test `e2a1453`; migration 0074). Supersedes C-063 amended / C-064 1 (the take-down) and the `core.dropped_base` path of 0039.

Plan line 5.8, verbatim: "The automatic take-down of a published base without a day-local revision ... is removed: the base
stays published, marked incomplete, the second part queued again. DECIDED (2.10c)." Wrong against what: the base is the day's
own data; superseding it withheld a published, measured day for a failure of a later stage.
- `publish::keep_base_incomplete` (replaces `drop_base_without_day_local`): when a day block ends on a day whose base is
  PUBLISHED with no PUBLISHED day-local revision on it, the base stays published and `core.incomplete_base` records the end
  (`FAILED`, `CANCELLED`, `DRAINED`), one row each time. FAILED: the set-aside block is queued again once (as `queue
  retry-failed` would, attempts afresh); a block already queued again once stays FAILED and the day stands incomplete for the
  operator (JOB_FAILED). DRAINED: the successor's carried block computes the day (named). CANCELLED: an operator's
  cancellation is not undone; nothing is queued. Nothing that read the base is superseded any more (no rederive).
- "The second part" is the day's block: the engine's republish refuses a day with no day-local revision to carry forward
  (`vyreon-worker` `run republish`: "the day has no day-local revision to carry forward"), so a day-local-only job would need
  an engine change. Recorded, not built.
- Readers: `/v1/sessions`, `/v1/sessions/{date}` and an asset's history carry `incomplete: {code: DAY_LOCAL_NOT_PUBLISHED,
  detail}` on a published session whose base has no published day-local revision on it (`core.session_incomplete`), naming
  the job that computes the day again when one is queued or running. A failed day's cause opens "base revision N published,
  its day-local revision not: the day stands incomplete".
- The passes: unchanged rules (0035, 0040): the day's own pass waits for a day-local revision; a queued block of the day
  holds the later passes; once it ends for good the later passes run, reading the published base.
Witness: none on real data (`core.dropped_base` 0 rows on the cluster; no base of any build was ever published without its
day-local revision, read-only 2026-11-29). Test: the audit's scenario (changes-core 2) on the real slice, rewritten
(`work.rs` a_day_whose_block_failed_after_its_base_stays_published_incomplete_and_is_queued_again_once); the take-down's own
test deleted. The CANCELLED and DRAINED paths are untested (no real case). Evidence `evidence/phase1-rebuild/5.8/`.

## C-110 — The scorecard reads every layer and classes every reading by the census of plan 6.0; the owner-facing numbers are its count (plan lines 5.3, 5.11; census 6.0 (a)-(h); gate 6.4)
*Status (2026-11-30): on `main` by the release core-rel1 (plan line 5.1; merge 74c05eb of core-s16 into main); not deployed; not verified on a real day. §1 amended by C-121: the conditional roles of 6.0 (h) are also keyed by role (the count's grain `conditional`: every continuation ratio over a zero prior change, VS-O04's path efficiency); UNDEFINED ON THE DAY gains nine reasons; FIELD-SUP01 joins the private column.*
*Status (2026-11-30, `core-s18`): C-123 (release audit 2026-11-30, core.agy 1, 3.1-3.3, core 5, 10): a reading before its sensor's declared start is BEFORE DATA BEGINS whole whatever its pieces' grain (an engine fault still said), the projection counting the readings before each declared date (`early`, `day_early`); DLM-IV-RV and DLM-IV-TERM are option sensors; the four full-day FIELD sensors start at the tapes (S32); a sensor with no counted reading is not judged at the gate; SENSOR_WENT_DARK reads the sensor's own layer and a NOT_APPLICABLE without a fact is a loss. BUILT, NOT VERIFIED ON A REAL DAY.*
**State (decided is not built): BUILT, NOT VERIFIED ON A REAL DAY.** On `core-s16` (code `525412f`, `d0099ee` for `scorecard
--from`; tests `a9094fb`; migration 0075). Supersedes C-103's base-only read and its 80/90% floor, C-100 5's "% of readings
measured" and the digest's INSUFFICIENT/HISTORY filter (C-097).

**1. The classes, in code (`coverage::piece_class`, `before`, `classify`).** Every reading of the base, day-local and history
revisions (one statement, `coverage::PROJECTION`: the readings' keys counted per layer, sensor and object, and every counted
piece of `core.withheld_tally`) is: ENGINE FAULT (`watch::ENGINE_REASONS`, PARENT_ENGINE_FAULT among them: 6.0 (a)); BEFORE DATA
BEGINS (outside the count) by declared first dates: the asset's first listed session (core's ticker spans, by asset key), the
option sensors' first option session (`core.option_listing`) and option EOD, the prints' first capture 2026-10-23 (6.0 (g)), the
replay files' start for the tape sensors (`core.source_coverage`), and a history statistic with nothing eligible whose window has
no member (C-106: no calendar session from the latest of the store's first published session, the listing and the option
listing to before the day); CONDITIONAL (6.0 (h), the owner's decision; outside the count, own column): DLM-UNUSUAL-CONTRACTS
NO_FLAGGED_CONTRACTS, SAI-ACT01 ZERO_DENOMINATOR (its 14 shares), SAI-ACT01-INTRADAY ZERO_DENOMINATOR (its shares; added by the
coordinator 2026-11-29 by (h)'s own definition, "a share of a set that can be empty": the engine states it exactly when the
qualifying-trade total is 0, `h3-act01/src/intraday.rs:104-110`, and the qualified count, 0, is published; the same 72 readings
as SAI-ACT01's on the first build), PATH-L03-L07 ZERO_DENOMINATOR (its continuation ratios),
CDD-EVENTS01 NOT_APPLICABLE (its event anchors) — the tally names no role; on the first build these reasons are stated by
exactly those roles (read 2026-11-29); PRIVATE (6.0 (c); own column): a withheld piece of visibility PRIVATE, PERSIST or
PERSIST_SUPPORT, stated by the count at the new grain `private` (migration 0075; revisions counted before keep their counts);
UNDEFINED ON THE DAY: NO_QUALIFYING_COHORT and the zero denominators (ZERO_DENOMINATOR, ZERO_TOTAL_VOLUME,
ZERO_POST_SESSION_EXPIRY_VOLUME); NOT APPLICABLE (outside the count) only where a declared outside fact stands behind the engine's
NOT_APPLICABLE (`NOT_APPLICABLE_FACTS`: FIELD-DEP01 and FIELD-MHDEP01 diagonals, FIELD-SUB01 k3/k5, CDD-FND01 and CDD-CAPVAL01 by
template and filing regime, census Table A): anywhere else it is ABSENT (6.0 (d)); ABSENT: every other reason
(NOT_REPORTED_BY_FILER, 6.0 (f)). A reading withheld whole for NOT APPLICABLE or BEFORE DATA BEGINS is not counted; a reading
with several causes counts once and appears in each column (6.0 (c)). The gate is `GATE_PCT` = 95 (plan 6.4, owner
2026-11-29), replacing 80/90.
**2. What reads it.** `vyreon-core scorecard` (columns by class and layer; `--from` a projection read elsewhere); the digest's
line ("Coverage (census, plan 6.0): N of M sensors at the 95% gate on every asset (plan 6.4); worst: …"); the database line
("complete readings P% (census, plan 6.0), N of M sensors at the 95% gate", read under the counting limits, left out on a failure),
replacing "x% of readings measured" (whole-slot engine faults only) and C-100's "whole readings withheld a day"; the digest's
"Most withheld" from the scorecard over the revisions of the last 24 hours, replacing the filter that dropped every reason with
INSUFFICIENT or HISTORY in it. The progress module's `day_line` ("New: … — x% of readings"), posted nowhere, is retired.
**3. SENSOR_WENT_DARK** reads every layer and leaves out pieces outside the count (NOT_APPLICABLE, conditional, private), and is
said only for a run that reaches the store's newest counted session: an episode inside history a backfill publishes is the
scorecard's to show, not an alert (5.3: "the went-dark alert quiet during a backfill of history"). Its 16 objects and 90% stay
ours, untuned (an alert's threshold, not a withholding).
**4. Found and fixed:** `history_census::starts` keyed the listings by the provider's security id, which is not the asset key a
body names, so `vyreon-core history-census` never applied a listing start; now keyed by asset (`core.member`).
Witness: the first build's three layers of 2024-07-09, 2024-07-10, 2026-11-27 (frozen projection); the whole store read-only
before (core-s15's SQL: base only, 64 sensors, 84.7% complete, 15 at 80%) and after (92 sensors by layer, 89.9% of 414,361
readings complete, 18 at the 95% gate; SAI-EXQ01's 6,582 readings before 2026-10-23 BEFORE DATA BEGINS; PATH-L03-L07 99.7%). An
independent oracle (`evidence/phase1-rebuild/5.3/oracle.py`) gives identical lines on all three projections. Not built: 6.0 (b)'s
role-level first dates (Table B's lookbacks MISSING; the trade counts' 2024-11-26 is role-level and the tally names no role); the
engine's `private_roles` table (core does not hold it).
**5. Its cost (measured read-only on production, 2026-11-29).** The planner's cost estimate sent the statement to JIT
compilation: with a build (the computing-build filter) 14 sessions took 9.3 s, of which JIT 7.9 s (optimization 4.9 s, emission
2.9 s), the whole store 11.8 s. `coverage::project` (and the canary's read) now set `jit = off` for their transaction: 1 day 0.7 s,
14 sessions 1.2 s, the whole store 3.6 s with the build and 2.6 s without. No index was needed (the remaining time is the
measurement partitions' sequential scan for the keys, 0.7 s).

## C-111 — The canary as one command (plan line 5.7; 5.6's canary cost per day)
*Status (2026-11-30): on `main` by the release core-rel1 (plan line 5.1; merge 74c05eb of core-s16 into main); not deployed; not verified on a real day.*
*Status (2026-11-30, `core-s18`): C-123 (release audit 2026-11-30, core 6, 9, R1, the triage's node-hours): uncounted revisions said; a missing timing stays missing and only days measured whole are priced; the reference check bound to the (base, day-local) pair; the ordered pass's and the standalone reference check's leases in the node time. BUILT, NOT VERIFIED ON A REAL DAY (report proven on the first build's ten days, read-only).*
**State (decided is not built): BUILT, NOT VERIFIED ON A REAL DAY** (its report proven on stored data read-only; `--run` never
run). On `core-s16` (code `f2c7721`). `vyreon-core canary <profile> <build> <good-build> [--run | --sql | --from <b.json>
<g.json>] <day>...`: for the named days, each build's latest revision of each layer (PUBLISHED or SUPERSEDED: a canary's days
supersede the last good build's, read then as they stood), one read-only statement per build (`canary::statement`): the
census's scorecard of each build and by day (`coverage::by_day`), the engine-fault readings, the reference check of the day's
base revision (outcome, comparisons, failures, unexplained), the memory peaks of the run report, the download and compute time and
the day's node-hours at VYREON_CORE_NODE_HOUR_USD; then every sensor (by layer) whose census differs between the two builds.
`--run` first queues the days as one-day blocks of the build (`work::schedule`, as `vyreon-core schedule` does; scaling stays
core's). `--sql` prints the two statements for psql; `--from` reports from their answers (how it was proven: 760a8760 against
914ffed7 on 2024-07-09..07-22, `evidence/phase1-rebuild/5.7/canary-report.tsv`). The cost is a list-price estimate of the node
time a day's report states, not the spend line's billing figure. Its statement, read-only on production for 760a8760: 1 day 64 to
92 ms, 14 days 410 to 435 ms (with or without JIT; it sets `jit = off` as C-110 5 does).
**Plan line 5.6 is complete with this entry** (the coordinator, 2026-11-29): its rate defect was C-100 4's (the spend line's age
said, and no negative rate, on `core-s7`); its other half, the canary's cost per day, is this report's cost column.

## C-112 — The recorded observations are tallied beside the withholdings (plan line 5.2, reads 4.12.4)
*Status (2026-11-30): on `main` by the release core-rel1 (plan line 5.1; merge 74c05eb of core-s16 into main); not deployed; not verified on a real day.*
**State (decided is not built): BUILT, NOT VERIFIED ON A REAL DAY.** On `core-s16` (code `d0099ee`, test `08331d6`; migration
0076). The watch's count (`runview::count_uncounted`) writes `core.observation_tally` (revision, measurement, grain, state,
reason; n and objects) in the same batch as `core.withheld_tally`, from `census::observed` (every role, array reference,
coordinate and FIELD array of visibility OBSERVATION, where each schema keeps it; reason '' for a recorded one).
`vyreon-core faults` prints the tally under "# recorded observations". Observations stay outside coverage (C-104). Witness: the
engine's eng-s8 CDD-MACRO01 of SPY (captures 317, 322) and CDD-CAPVAL01 of TSM (2026-11-27) on their own sessions. Revisions
counted before 0076 have no rows (none carries an observation role).

## C-113 — Core's log reconciled with its code and manifest (plan line 5.12)
*Status (2026-11-30): on `main` by the release core-rel1 (plan line 5.1; merge 74c05eb of core-s16 into main); not deployed; not verified on a real day. Its "Not done here" is done: C-100 to C-103 reach `main` with this release.*
*Status (2026-12-02, fix list C2b): the basis of `MAX_ENTRY_BYTES` (256 MiB, `core-contract/src/lib.rs:45`, read at `:282-286`). It is a memory bound for the reader, not a rule about data: the publish reads each bundle entry into memory, and the bound caps what one entry can make it allocate (the upload limit caps only the compressed bytes). Measured (production, read-only, 2026-12-02): the largest of the 62,204 product streams stored is NVDA 2024-07-12's M0-GAMMA, 49,805,311 bytes uncompressed (M0-GAMMA median 5.8 MB; M0-IV-PROFILE at most 7.9 MB); so the bound is about 5 times the largest real entry, not the "two orders of magnitude" the comment gives (that compares with the 2.3 MB typical entry of 2025-12-10). An entry above it refuses the bundle, so the day fails to publish loudly (the publish alert), which is the right failure for a reader's memory bound; no published value is judged by it. The comment's figure is to be corrected with the next edit of that file.*
**State: records only (no code).** On `core-s16`. Status lines added, each citing its source: the supersessions the audit
found without a line (`checks/decision-audit/remaining-2026-11-28.md` 3.3 (c) row 11: C-007, C-012, C-015, C-018, C-035, C-059,
C-065, C-066, C-073, C-075, C-084, C-086, C-090; and the line 5.8/5.3 ones on C-063, C-064, C-097, C-100, C-103..C-108); the
manifest's values against the log (row 12: C-076's ceiling 1,800, not 1,900; C-099's per-second bound 30 on `main`'s manifest;
C-079's recompute and C-073's re-runs "off"; C-078's ceiling now $1,000); decided, not built (row (d)): C-009's report-context
route, C-018's accept-and-switch, C-014 (b)'s admission gate (partly built), C-060's 252-session baseline. "Seven entries'
progress lines superseded by C-091" are not lined one by one (the audit names no ids).
**Open, unchanged (recorded, as the line asks):** core's two whole-day refusals. (1) A reader scalar that is not a finite number
refuses the whole bundle (`core-db/src/publish.rs:1203-1208`: "reader scalar ... is not a finite number", and an unusual score likewise), so one non-finite scalar
withholds a whole day; wrong against what: a non-finite headline is arithmetically undefined, which would withhold that scalar,
not the day. (2) The 256 MiB entry limit of a bundle (`core-contract/src/lib.rs:45`, `MAX_ENTRY_BYTES`) refuses a day whose one entry is larger. Neither has
a stated basis for withholding the whole day; both stay as they are until decided.
**Not done here:** C-100 to C-103 reach `main` with line 5.1's release (merging is not this branch's to do).

## C-114 — CONTROL_FAILED is an engine fault (engine D-577, plan line 4.0.5; census 6.0 (a))
*Status (2026-11-30): on `main` by the release core-rel1 (plan line 5.1; merge 74c05eb of core-s16 into main); not deployed; not verified on a real day.*
**State (decided is not built): BUILT, NOT VERIFIED ON A REAL DAY.** On `core-s16` (code `ce63b55`, test `ce94519`).
`watch::ENGINE_REASONS` gains CONTROL_FAILED (a FAILED control of ours, which engine D-577 now stages and counts with the
engine's faults), so the census classes it ENGINE FAULT, never ABSENT; `watch::FAULT` lists it and reads a company body's
top-level `terminal_reason` (no `measurement.value`; C-098 10's open point for that schema). Witness: the engine's real
FAILED body, AAPL's CDD-FND01 of 2022-06-13 (a real capture of 2026-11-17, the engine's `h5-company` fixture at eb3fafbd):
one reading, ENGINE FAULT, no absence. The store holds no CONTROL_FAILED piece (read-only 2026-11-29).

## C-115 — A day whose final-slot shares depart from the record is said and queued again once (plan line 5.9; engine D-577; owner 2.10b)
*Status (2026-11-30): on `main` by the release core-rel1 (plan line 5.1; merge 74c05eb of core-s16 into main); not deployed; not verified on a real day.*
*Status (2026-11-30, `core-s18`): C-123 (release audit 2026-11-30, core R4, core.agy 4.1, 4.2, 4.4): judged only once no unfinished block or republish spans the day; no retry over a FAILED block or a republish; the retry read back in any state at the departing job's priority. BUILT, NOT VERIFIED ON A REAL DAY (untested: no stored report carries final_slots).*
**State (decided is not built): BUILT, NOT VERIFIED ON A REAL DAY; untested** (no stored report carries `final_slots`; the
canary's days will). On `core-s16` (code `ce63b55`, migration 0077). Each published base revision whose report carries
`final_slots` (VYREON-FINAL-SLOTS@1) is judged once (`departure::judge_shares`, a part of the watch's tick,
`core.share_judged`): its engine-fault share and its provider-input-missing share (never merged) against the latest
`RECORD_SESSIONS` (20) published base revisions before it that carry the record; a share above every share of that record
departs. Then SHARE_DEPARTED (alerts channel, `departure::shares_found`) while that revision is the day's published base,
and the day is queued again once (a one-day block of the revision's build), unless a block of the day is pending, the build
does not run or the backfill is stopped. A retry's new base is judged again; a second departure is said, not queued.
Wrong against what: nothing is withheld; the day is published with its absences stated (2.10b). The record's length is an
operations setting (how far "its own record" reaches), not science: no share is fixed.

## C-116 — A held refused day is queued again by itself once (plan line 5.10; C-075)
*Status (2026-11-30): on `main` by the release core-rel1 (plan line 5.1; merge 74c05eb of core-s16 into main); not deployed; not verified on a real day.*
*Status (2026-11-30, `core-s18`): C-123 (the owner's ruling 2026-11-30: an operational test with no real occurrence is deleted): `day_refusal.rs` (constructed refusal records) is deleted; C-075's and C-116's paths are untested until a real refusal record is kept.*
**State (decided is not built): BUILT, NOT VERIFIED ON A REAL DAY.** On `core-s16` (code `ce63b55`, test `ce94519`,
migration 0077). `departure::retry_refused` (a part of the watch's tick): a day C-075 held whose block stands FAILED is
queued again (attempts afresh, as `queue retry-failed` does for it) `REFUSAL_RETRY_HOURS` (24, an operations setting: a
provider's late delivery is the cause a later attempt can find changed, and it shows by the next day's capture) after its
last refusal, once per day and profile (`core.refusal_retry`), on a build that runs, never while the backfill is stopped;
refused again, it stays held (DAY_REFUSED). Witness: the real refused day of 2024-07-16 (close_quotes; `day_refusal.rs`).
**The asset half is the engine's, and partly stands:** after eng-s12 (D-577) the input plan still refuses a whole day
(`vyreon-cli/src/plan.rs::withholdable` returns None) for a stale input or binding, a day-wide input (the curve, the
manifest, a carry or consolidated capture that is not one asset's), an absence that names no asset, or a refusing check not
explained by an asset's own missing capture; 4.0.7 (a) (a missing bar in the surface's split reach) is not built. A
persistent one-asset gap of those kinds still parks the day; core cannot fault one asset of a day it was not sent.

## C-117 — Missing tape bins said per day and asset, alerted against each asset's own record (plan line 5.13; engine D-574, line 4.2.4b)
*Status (2026-11-30): on `main` by the release core-rel1 (plan line 5.1; merge 74c05eb of core-s16 into main); not deployed; not verified on a real day.*
**State (decided is not built): BUILT, NOT VERIFIED ON A REAL DAY.** On `core-s16` (code `ce63b55`, test `ce94519`,
migration 0077). The watch's count writes `core.tape_bins` from PCR-UACT-I01's observations (`tape.bins_scheduled`,
`tape.trades.bins_present`, `tape.quotes.bins_present`, D-569's `day_volume.tape_to_official_ratio`). The digest says the
newest tape session: "Tape bins, <day>: every scheduled bin on N of M assets; fewest p of s (k assets); capture ratio median
r, lowest A a; n assets missing more bins than on any session of their own record". TAPE_BINS_DEPARTED (alerts channel) for
that session when an asset misses more bins (the fewer of its trade and quote bins) than on any of its latest
`RECORD_SESSIONS` (20) sessions before it; only the newest session is judged, so a backfill of history alerts nothing. The
capture ratio is judged by statistical process control (amended by the coordinator, 2026-11-30, as an established
standard): TAPE_CAPTURE_LOW when the newest session's ratio is below the Shewhart chart's lower 3-sigma limit on a robust
centre and scale of the asset's own last 20 sessions, median - 3 x 1.4826 x MAD (`departure::{SPC_SIGMAS, MAD_TO_SIGMA}`;
Montgomery, Introduction to Statistical Quality Control, cited from memory, not re-read); a zero MAD (a record of one
session, or all equal) gives no limit, the bins rule covering a hard drop. Under normality about 0.13% per asset-session,
about 0.08 alerts a day over 64 assets (a "below the least of its record" rule would have fired about 3 a day). Not a
fitted number: the convention. On the witness day 45 of the 63 assets with a record fall below their limit (AAPL 0.312
against 0.555). Witness: the engine's eng-s9 UACT bodies of
2024-07-09, 07-17 and 09-18 (frozen first-build caches, `evidence/phase1-rebuild/4.2/built-bodies`): on 2024-09-18 (the
replay files start 13:53 ET) 8 of 26 bins on every asset, capture ratio median 0.303, lowest UNG 0.156; 63 of 64 assets
depart (ETHA has no record).

## C-118 — Core keeps the discovered option adjustments and serves them in every claim (plan line 5.5; engine D-575 4.10.6)
*Status (2026-11-30): on `main` by the release core-rel1 (plan line 5.1; merge 74c05eb of core-s16 into main); not deployed; not verified on a real day.*
*Status (2026-11-30, `core-s18`): C-123 (release audit 2026-11-30, core R6, core.agy 8.1, 8.2): a report with another figure for a kept (asset, ex-date, kind) leaves the kept row untouched, is kept in `core.adjustment_conflict` and said (ADJUSTMENT_CONFLICT, the owner's to rule; migration 0084); a malformed figure is refused. BUILT, NOT VERIFIED ON A REAL DAY (no conflicting report has occurred).*
**State (decided is not built): BUILT, NOT VERIFIED ON A REAL DAY.** On `core-s16` (code `37cd91e`, test `b8c1f11`, migration
0078). `POST /worker/v1/adjustments/discovered` (a lease's token) takes the engine's contract `{SYM: [{ex_date, kind:
split|shift|root, n | strike_offset | root, first_seen, source: "provider split ratio"|"chain"}]}`, checks its form (each
kind exactly its own figure, a member of the lease's profile, first seen on or after the ex-date) and keeps it in
`core.adjustment_discovered` (the earliest sighting stands, so block order changes no body: engine
`Universe::adjustments_on`); every claim carries the kept ones as `adjustments_discovered` (`{}` when none). Witness: EWJ's
real discovery from its ex-date chain (2025-12-16, strikes lowered 0.16). **Not built, the engine's:** the worker's report
(`Occ::discovery` is not sent to core yet, D-575). The bodies' `adjustment_note` (4.10.10) is served as stored by
`detail=full`; it is not projected into `detail=coordinates`, which carries the engine's own view.

## C-119 — The reference check as its own queued job on a sample, every nightly day and every canary day (plan line 5.4)
*Status (2026-11-30): on `main` by the release core-rel1 (plan line 5.1; merge 74c05eb of core-s16 into main); not deployed; not verified on a real day. The sample gains `build_stride` (C-122, `core-s17`): every 50th built day sampled as it lands during the build; the post-build draw does not draw those again.*
*Status (2026-11-30, `core-s18`): C-123 (release audit 2026-11-30, core 2, 7, core.agy 4.4, 5.1, 5.2): a nightly day is one the daily scheduler handled (`core.refcheck_nightly`, migration 0082), its re-runs queued at priority 1 and also while the backfill is stopped, its not-run alert (key `refcheck nightly`) never suppressed; a not-run report of a day no longer expected leaves the count; a second sample draw with another seed is refused unless `--replace`. BUILT, NOT VERIFIED ON A REAL DAY.*
**State (decided is not built): BUILT, NOT VERIFIED ON A REAL DAY.** On `core-s16` (code `4b1b1d2`, deploy `832d816`, tests to `b120e24`; migration 0079).
**First, what the standalone check does (PROVEN by the code; plan 5.4's question):** core's REFCHECK job (C-073) is worked by
`vyreon-worker run refcheck` (engine `vyreon-worker.rs:342`, `rerun.rs:1-16`), which recomputes the day without publishing it
(the day block's fill and compute of T, publishing replaced) so the suite has the raw inputs, and judges core's stored bodies
(the dump); restatable captures core keeps are reused, the rest fetched again. Its cost on the cluster (read-only): 2
completed re-runs, leases 7.19 h and 3.87 h (suites 3.39 h and 0.52 h): about four to seven node-hours a day.
**Built.** `core.refcheck_plan` and `core.refcheck_sample`; `core.refcheck_expected(profile, day, base)`: every published day
while the profile's plan is not `sample` (C-073 as before); under `sample`, a sampled day (`random`, `unusual`, `canary`) or a
nightly day (its base published by a daily block). The watch's re-runs and REFCHECK_NOT_RUN read it (`refcheck::current_days`,
`state_with`), so a day outside it is neither queued nor counted not run. `vyreon-core refcheck plan <profile> all|sample`;
`vyreon-core refcheck sample <profile> <first> <last> [--seed N] [--preview]` after the base build: `refcheck::SAMPLE_RANDOM`
(60, the plan's number, an operations setting) drawn across months reproducibly (`refcheck::choose`: each month its share in
rounds, the order SHA-256 of "<seed>:<month or session>", the seed printed and recorded), plus every day on which the engine's
DLM-UNUSUALNESS states `flagged_count` above 0 (the engine's flag; no threshold of core's). `vyreon-core canary --run` records its
days as sampled (`canary`, plan 6.6). The results are the REFCHECK reports in `core.refcheck_report`, which the canary's report
reads. **The in-block check off** is the workers' setting `VYREON_REFCHECK=off` on the day-block and day-block-daily ScaledJobs
(`deploy/k8s/50-keda.yaml`, an operations setting); `20-core.yaml` notes the release steps (`refcheck plan FREE_REPORT_64
sample`, VYREON_CORE_REFCHECK_RERUN_HOURS "1"). Nothing applied here.
Witness: the first build's 94 base sessions drawn with seed 20261130: 60 over all 18 months (`refcheck_sample.rs`); the real
slice's day 2025-12-10 neither queued nor counted under the sample plan until sampled, then queued (`automation.rs`). The first
build has no flagged day (the unusual set is empty there). Untested: the nightly branch of `refcheck_expected` (a daily block's
day), and `canary --run`'s recording (no cluster writes).

## C-120 — The census reads tonight's engine reasons, and a 20-F filer's public float is NOT APPLICABLE by its dated regime (engine D-580, D-581, D-582; census 6.0 (a), (d), (f))
*Status (2026-11-30): on `main` by the release core-rel1 (plan line 5.1; merge 74c05eb of core-s16 into main); not deployed; not verified on a real day. §1's list extended by C-121 (nine reasons).*
**State (decided is not built): BUILT, NOT VERIFIED ON A REAL DAY.** On `core-s16` (code `441b83b`, tests `051862d`). Evidence
`evidence/phase1-rebuild/6.0/followups/` (witness.md, BUILT, SHA256SUMS).
**1. UNDEFINED ON THE DAY gains the numerical-domain reasons (engine D-580, `h1-numerics/src/domain.rs`).**
`coverage::UNDEFINED_ON_THE_DAY_REASONS` adds FLAT_HISTORY (the robust z's scale is zero, or at or below the floating-point
resolution of its values, detail SUB_RESOLUTION_SCALE: the z divides by it) and NUMERICAL_DOMAIN (a NaN or infinite result,
or an operation outside its domain), and the policy's cause codes SUB_RESOLUTION, NON_FINITE_RESULT, LOG_OF_NON_POSITIVE and
SQRT_OF_NEGATIVE (`domain::Cause::code`, "the reason where the caller has none of its own"; no engine branch states them as a
reason yet, eng-s17: details only; untested). Before this both reasons were ABSENT, the default. Both predate D-580: the first
build's engine (760a8760) states FLAT_HISTORY in DLM-UNUSUALNESS and NUMERICAL_DOMAIN in the M0, path and derived owners;
there NUMERICAL_DOMAIN also names a row whose quote does not identify σ (D-079's deep in-the-money American quote) and a
solve whose residual cannot be certified (D-047): the tally names no role, so all of it is one class, and every one of
those counts against coverage in either class. ENGINE_REASONS is unchanged: no new engine-fault reason on eng-s16 or
eng-s17 (every new reason-like literal against 760a8760 read; NO_FINITE_STANDARD_ERROR, D-576, stays ABSENT: it is also
stated when a prior band is missing). **What moves on the first build: nothing.** No piece of the frozen projections
(the witness, the build's 94 days, the published store; `evidence/phase1-rebuild/5.3/first-build/`) states either
reason. Expected on the next build (hypothesis, from D-580): TIP 2024-07-11's DLM-UNUSUALNESS `stochastic_k` z, published
by the first build at 5.14e13, becomes one FLAT_HISTORY piece, UNDEFINED ON THE DAY.
**2. A filing regime's NOT APPLICABLE on its dated span (6.0 (d), (f); D-582 row 14 as amended).** The engine states a 20-F
filer's public float with the state NOT_APPLICABLE and the reason NOT_REPORTED_BY_FILER (`capval.rs:533-538`), deciding the
regime from the filer's annual-only flows. Core counted it ABSENT (C-107's reason): `NOT_APPLICABLE_FACTS`' CDD-CAPVAL01
row named the float but only matched the reason NOT_APPLICABLE, so it never applied. Now `REGIME_NOT_APPLICABLE`
(CDD-CAPVAL01, NOT_REPORTED_BY_FILER, 20-F: Form 20-F's cover page does not call for the aggregate market value of the
common equity held by non-affiliates, which Form 10-K's cover page does; from memory, not re-read) makes the piece NOT
APPLICABLE on a day of the issuer's 20-F span in `FILING_REGIMES` (`coverage::filing_regime`: the latest row on or before
the day), and ABSENT anywhere else; NOT_REPORTED_BY_FILER on every other sensor, or outside a span, stays ABSENT (C-107).
**The spans (BABA and TSM, 20-F from 2024-07-09):** the regime on a day is the form of the latest periodic report accepted
by then. The engine's real company captures (`h5-company/tests/fixtures/captures`, each filings list a year back): TSM's
of 2025-07-09 (496), 2026-02-12 (601) and 2026-11-27 (921), unbroken from 2024-07-08, list its 20-Fs accepted 2025-04-17 and
2026-04-16 and no 10-K or 10-Q; BABA's of 2026-05-06 (896) and 921, from 2025-05-05, its 20-Fs of 2025-06-26 and 2026-05-20
and none. The rest (BABA before 2025-05-05; each issuer's latest report on 2024-07-09) from Intrinio's filings list, read
2026-11-30 for 2023-01-01..2026-11-27: 20-Fs only (BABA 2023-07-21, 2024-05-23, 2025-06-26, 2026-05-20; TSM 2023-04-20,
2024-04-18, 2025-04-17, 2026-04-16), no 10-K, no 10-Q; the same as core's earlier read of production capture 471. So each
span covers phase 1 from its first day, 2024-07-09, to the newest filing read. **6.0 (f)'s other regime fact** (quarterly-only
roles of an annual 20-F filer) was already in the table: FND01 states them NOT_APPLICABLE and its `NOT_APPLICABLE_FACTS` row
leaves them out; it is held per sensor, not by span, because FND01's banking-template NOT_APPLICABLE applies to every filer
and the tally names no role. **What moves on the first build (frozen projections, built scorecard equal to the stepped
oracle):** CDD-CAPVAL01 only. The build's 94 days: 1,148 → 1,318 of 1,598 complete (71.8% → 82.4%; NOT APPLICABLE
column 94 → 282; TSM 94 and BABA 76 readings complete, BABA's 18 days with a slot REPRESENTATION_INCOMPATIBLE stay
ABSENT); the whole build 90.5% → 90.6% of 363,560, still 20 of 92 at the gate. The published store: 1,296 → 1,489 of 1,819
(71.2% → 81.8%), 89.9% → 90.0% of 414,361, 18 of 92. The witness (three days): 36 → 41 of 51. SENSOR_WENT_DARK unchanged
(it reads NOT_APPLICABLE by reason; two of 17 objects can never make CAPVAL dark).
**3. Read, no change:** DLM-OI-CHANGE@2.4.0 (D-581 round 2) adds no reason, role or visibility to its bodies
(CORPORATE_ACTION_EX_DATE is narrower, still ABSENT); the ex-date and adjusted-root observations
(`OBSERVED_EX_DATE_START_OF_DAY`, `OBSERVED_ADJUSTED_ROOT`) are overlay statistics in the option source's identity, not body
roles, so the census never sees them; the discovered-adjustments contract (C-118) is unchanged on eng-s16 and eng-s17.
**Tests:** `scorecard.rs` asserts CAPVAL01's witness line (the first build's real BABA and TSM pieces); the database test
`a_20f_filers_float_is_not_applicable_by_its_regime` (TSM's real eng-s8 body, `CAPVAL_TSM_2026_11_27`) replaces C-107's
`a_concept_the_filer_did_not_report_counts_against_coverage`, whose witness was this float (superseded; C-107's rule keeps
its first-build witnesses: FND01's and FND02's NOT_REPORTED_BY_FILER on AMD, AMZN, LLY, WMT, JPM, ABSENT). Item 1 has no
test: no real piece states either reason yet (TIP 2024-07-11 is the case to freeze once a build publishes it).

## C-121 — Plan 4.12.9's core half: the engine's named zero denominators are UNDEFINED ON THE DAY, conditional roles are keyed by their role, FIELD-SUP01 is private, two census rows brought to the code (census 6.0 (c), (h); engine D-584)
**State (decided is not built): BUILT, NOT VERIFIED ON A REAL DAY.** On `core-rel1` (the release of plan 5.1), code `e565644`,
tests `e62f2af`, migration 0080. Evidence `evidence/phase1-rebuild/5.1/` (oracle stepped, built-versus-oracle lines, the
witness bodies' read). The engine's reasons were read in its code on `eng-s19` (26cd8225; the same lines on `eng-int2` and
`eng-rel1`), read only.
**1. UNDEFINED ON THE DAY (4.12.9 (4)).** `coverage::UNDEFINED_ON_THE_DAY_REASONS` gains nine reasons, each stated by the
engine exactly for a division by zero or 0/0 on the day's data: ZERO_ELIGIBLE_OI_MASS (shares and concentration of an
open-interest total of 0, `h3-o02/src/result.rs:184`, `h3-oij01/src/deformation.rs:143`), ZERO_CALL_DENOMINATOR (`h5-derived/
src/science.rs:50,61`), ZERO_RV_DENOMINATOR, ZERO_REFERENCE_MEAN, ZERO_OPEN_INTEREST (`science::quotient`, divisor 0, `lib.rs:
1148, 705, 735`), ZERO_STRADDLE_COST (half-spread over a published cost of 0, `lib.rs:1609`; the other branch of that match
cannot occur, both reading the same two-sided quotes), ZERO_PRIOR_OI_DENOMINATOR (`science.rs:424`), ZERO_BENCHMARK_VARIANCE
(`technical.rs:215, 851`), FLAT_LEVEL_RANGE ((x - lo)/(hi - lo), hi = lo, `lib.rs:1115`). LOG_OF_NON_POSITIVE was already
there (C-120). **Dropped:** ZERO_SPOT: `lib.rs:780` passes it to `science::quotient` but keeps only the value, so a zero spot
is stated NO_POSITIVE_GAMMA_CELLS and the engine never states ZERO_SPOT (an engine wording point, unreachable on a real
spot). **Not added, a per-role decision owed:** INSUFFICIENT_ELIGIBLE and DEGENERATE_INPUT stay ABSENT. Each is stated both
for an undefined statistic (nothing eligible in a window, a constant series, a zero MAD) and for an input that is missing or
not usable; the tally names no role, so core cannot tell them apart by reason; either the engine splits the codes or the
grain below carries a per-role list.
**2. Conditional roles by role (4.12.9 (5), 6.0 (h)).** The tally names no role, so the role is carried by a grain:
`census::stated` states a role or array reference of `coverage::CONDITIONAL_ROLE_SUFFIXES` (the sensor, the role id's suffix,
the reason) at the grain `conditional` (migration 0080 admits it), and the scorecard classes that grain CONDITIONAL (outside
the count, own column); SENSOR_WENT_DARK leaves it out. The rows: `.continuation_ratio` of VS-P01, PATH-L01, PATH-L02,
PATH-L03-L07, VS-P03, VS-O02, VS-L01 and VS-O04's `native_expiry.path_efficiency`, each with ZERO_DENOMINATOR, which every
one of those owners states on exactly that role when the prior change (the curve's movement) is zero (`h3-p01/src/lib.rs:558`,
`h3-path/src/lib.rs:208`, `w21.rs:149`, `h3-p03/src/production.rs:120`, `h3-o02/src/history.rs:272`, `h3-l01/src/history.rs:
261`, `h3-o04/src/history.rs:129`). The same role withheld for another reason (NO_PRIOR_HISTORY, an input missing) counts.
**What cannot be done by role, stated:** a revision counted before 0080 keeps its counts (additive, as 0073 and 0075): its
continuation ratios stay at the grain `role`. PATH-L03-L07's sensor-level row in `CONDITIONAL_ROLES` stays for them (on the
store every ZERO_DENOMINATOR it states, 4,636 pieces on 195 revisions, is one of its two continuation ratios; read-only
2026-11-30), but on new counts it also takes any other PATH-L03-L07 ZERO_DENOMINATOR as conditional (eng-s19's `w21.rs:270-272,
518` can state ZERO_DENOMINATOR as a fallback reason on a current or change role whose value is missing). The first build's 25
continuation pieces of VS-P01 (10), VS-L01 (9), PATH-L01 (5) and VS-O02 (1) stay UNDEFINED ON THE DAY as stored. Bringing the
stored counts under this grain is a recount (as 0070 did: truncate `core.withheld_counted`, `core.withheld_tally` and now
`core.observation_tally`; the watch recounts newest first); not done here: it changes the production counts the canary
compares against, so it is the coordinator's call before the canary. After a recount the PATH-L03-L07 row can go.
**3. Private (4.12.9 (7), 6.0 (c)).** `PRIVATE_SENSORS` gains FIELD-SUP01: `Reader::Other` (`vyreon-sensors/src/lib.rs:246`), a
FIELD body has no schema so `vyreon-coordinates::project` does not project it, and the reader scalars and headline read only
that projection (`h5-derived/src/lib.rs:2028-2050, 2071-2084`): no role of it reaches a reader.
**4. Census tables (4.12.9 (7)).** Table A line 30 (cohort roles NOT APPLICABLE without a second eligible expiry) and Table B
line 76 (EVC01 "at least 20 and the 189 floor") were against the code: NO_QUALIFYING_COHORT is UNDEFINED ON THE DAY (C-108),
and EVC01's q90 needs one prior (`PRIOR_MINIMUM` 1, `evc01.rs:104`), 189 only the BELOW_75_COMPLETE edge. The corrected rows are
appended to `evidence/phase1-rebuild/6.0/census-tables-6.0.md` (a record: not edited in place).
**What moves on the first build (frozen projections of `evidence/phase1-rebuild/5.3/first-build/`; the built `scorecard
--from` equal, line for line once sorted, to the stepped oracle `evidence/phase1-rebuild/5.1/oracle.py` on all six inputs):**
as stored, FIELD-SUP01 only, out of the count into the private column (the build's 94 days: 363,560 to 363,466 readings,
90.6%, 20 of 91 sensors at the gate, was 20 of 92; the published store 414,361 to 414,254, 90.0%, 18 of 91; the witness 13,631
to 13,628, 80.8%, 42 of 91). No first-build piece states any of the nine new reasons. With a recount (simulated:
`recount.py` moves the build's ZERO_DENOMINATOR pieces of the seven continuation sensors to the grain, valid because each is a
continuation ratio): VS-P01 99.6% to 99.8%, PATH-L01 99.7% to 99.8%, VS-L01 95.9% to 96.0%, VS-O02 95.7% (one reading); the
build 90.6% (329,342 to 329,367 complete); no sensor crosses the gate.
**Tests:** `coverage.rs` `a_continuation_ratio_over_a_zero_prior_change_is_conditional_by_its_role` on seven real bodies frozen
with their stored digests (`conditional-bodies-4129.json.gz`, read-only from the cluster 2026-11-30): the first build's PATH-L03-L07
VTV 2026-02-13, VS-P01 UUP 2024-09-20, VS-L01 KRE 2026-02-19, PATH-L01 WMT 2024-11-27, VS-O02 VGK 2024-09-18 (conditional), and
ETHA's first option session 2025-04-11 (build 1a532d8b): VS-O02's continuation ratios and VS-O04's path efficiency NO_PRIOR_HISTORY
(counted), VS-O02's shares ZERO_ELIGIBLE_OI_MASS and VS-O04's shares ZERO_DENOMINATOR (UNDEFINED ON THE DAY). `scorecard.rs` and
`field_observations_state_nothing_and_groups_are_read`: FIELD-SUP01 private. Untested: the other eight new reasons (no
published real piece states them: ZERO_CALL_DENOMINATOR and ZERO_OPEN_INTEREST appear only in superseded revisions), PATH-L02's
and VS-P03's continuation and VS-O04's path efficiency over a zero movement (no real case in the store).

## C-122 — The thin reference check during the build: every 50th built day sampled as it lands (plan line 2.20; owner, 2026-11-30)
**State (decided is not built): BUILT, NOT VERIFIED ON A REAL DAY.** On `core-s17` (code `18cb74c`, tests `9cb7710`, deploy
note `37a9988`; migration 0081); not merged, nothing applied. Evidence `evidence/phase1-rebuild/2.20/`.
**Decided** (owner, 2026-11-30 evening, `plan-amendments.md`): "the thin reference check during the full build: AGREED: about
every 50th built day checked standalone as it lands (about 12 days, about $12), added to C-119's sample plan". It reports
and never stops the build (plan 2.20, priority 1).
**Built.** Under the profile's `sample` plan, the watch (each minute, before the re-runs) samples every running build's
(`core.build_runs`) every `stride`-th built day as `build_stride` (`refcheck::record_stride`): the build's base revisions
published under a day block that is not a nightly one (priority 1: each nightly day is checked already, C-119), in
publication order (`published_at`, then revision; `refcheck::BUILT_ORDER`), each day counted once at its first publication
(`refcheck::stride`), the row keeping the build, the position and the stride. The stride is the plan's (`core.refcheck_plan.
stride`, 50 by default, NULL off; `vyreon-core refcheck stride <profile> <N>|off`), an operations setting. A day already
sampled for any reason is not sampled again, and the post-build draw (`refcheck sample`) does not draw a `build_stride` day
(one check per day; the 60 random days are other days). A sampled day is expected (`core.refcheck_expected`), so its re-run
(C-073) is queued `VYREON_CORE_REFCHECK_RERUN_HOURS` after it publishes and a failed or disagreeing check is REFCHECK_NOT_RUN or
REFCHECK_DISAGREES as today. **One change to the re-runs:** a `build_stride` day's re-run does not wait for the lease of the
block that published it to end (`refcheck::STRIDE_DAY`): under the sample plan the in-block check is off (`VYREON_REFCHECK=off`,
the engine's worker then sends nothing: `vyreon-cli/src/refcheck.rs:120`), so a live lease is no check under way, and a
15-session block runs on for days; waiting would make the early warning late. If the in-block check were on under the
sample plan, such a day could be checked twice (cost only).
**Witness** (PROVEN on stored records, read-only 2026-11-30): `BUILT_ORDER` on the cluster for the first build
`760a8760+93486ee1fd46` gives its 93 built days (94 base revisions, the nightly 2026-11-27 aside); the stride of 50 samples its
50th, 2025-12-05 (revision 367, published 2026-11-28 05:32:08 UTC, job 30099), agreeing with an independent numbering of all
94 base revisions with their jobs (`crosscheck-760a8760-publication-order.tsv`). Test `refcheck_sample.rs`. Migration 0081,
`refcheck stride` and `refcheck plan` run on a throwaway database; `record_stride`'s statements prepared there.
**Notes.** (1) The first build still runs (admitted, not withdrawn): with the plan set to `sample` its 50th built day,
2025-12-05, is sampled at once, before the full build publishes it again (its re-run then waits for the republish, C-073
amended); withdraw that build first if that day is not wanted. (2) A day before `VYREON_CORE_REFCHECK_FROM` is never queued.
(3) `published_at` is stamped inside the publishing transaction, so two publishes committing in the same moment can be seen
in one order and stamped in the other; a picked day stays picked, so the effect is at most one more day checked.
**Untested:** `record_stride`'s insert and the watch's call on a real running build (no real build has published under a
sample plan; proven when the full build's 50th day lands), the re-run's lease bypass, the draw's exclusion of a stride day.

## C-123 — The release audit of core (2026-11-30): every real finding fixed, the census's classifier first
**State (decided is not built): BUILT, NOT VERIFIED ON A REAL DAY.** On `core-s18` (from `main` 3f514c7; migrations 0082-0084;
nothing deployed or applied). The audit: Codex `audits/2026-11-30-release/core/core.md` (15 real) and Gemini `core.agy.md`
(21 real), triaged in `core/triage/`; one fix where both name one defect. Evidence: `audits/2026-11-30-release/core/fixes/`.
**1. The census's classifier (decides the canary's 95% verdicts).**
- (agy 1, Codex 5) A reading before its sensor's declared first date for the asset (the listing, the option listing and option
  EOD, the first print capture, the replay tapes: 6.0 (b), (g)) is BEFORE DATA BEGINS whole, outside the count, whatever grain
  its pieces state and whether it states any (`coverage::starts_before`, `source_before`); only a reading withheld at the
  slot's grain was left out, so IBIT's pre-option readings withheld role by role counted complete (36 option sensors). An
  engine fault is still said (6.0 (a)): a reading with one stays in the count. The projection now counts the readings before
  each declared date (`early`, `day_early`: per layer, sensor and object, and per session), so a reading stating nothing is
  placed in time too (real witness: SAI-EXQ01-TEMPORAL's SPY 2024-07-10 body states only a PERSIST `parent_state` role, its
  parent EVENT_SOURCE_NOT_RETAINED, terminal SUPPORTED, and counted complete). A projection read before (the frozen ones)
  places only readings with a stated piece.
- (Codex 5) A sensor with no reading in the count is not judged (`Scorecard::judged`, "N not judged"); it was counted at the
  gate (the print sensors on any canary day before 2026-10-23). Found on the way: the sensors' sort compared 0 of 0 equal to
  every share, no total order (with the whole-reading rule the canary's report on the first build's ten days panicked in it); a sensor not judged sorts last.
- (agy 3.1, 3.2) DLM-IV-RV and DLM-IV-TERM in `OPTION_SENSORS` (they read VS-IVS01; IBIT's pre-option DEPENDENCY_WITHHELD
  was ABSENT); `history_census::OPTION_OWNERS` holds every option history owner (DLM-IV30, DLM-OI-CHANGE, DLM-IV-RV, -TERM).
- (Codex 10, agy 3.3; S32 decided 2026-11-29, built here) FIELD-MHDEP01, -FDSYNC01, -FDRMT01, -FDDIM01 in `TAPE_SENSORS`.
  Not INT-TEMP-IP01 (the triage's suggestion): it reads no provider feed (Table B row 26), its start is the listing.
- (Codex R5, agy 2.1-2.3) `census::stated` reads the qualifier on FIELD's top-level and group coordinates and on company
  coordinates (state in `support.state`), and states a qualified or withheld piece of a private visibility (FIELD groups
  included) at the grain `private`. Revisions counted before keep their counts. `census::observed` still reads no FIELD group
  and no company named array (agy 2.3, uncertain, no witness): not changed.
**Before and after** (the stepped independent oracle `fixes/oracle.py`, equal line for line to the built `scorecard --from` on
the three frozen first-build projections and their simulated recounts): the witness (3 sessions) 42 -> 43 of 91 at the gate
(DLM-IV-RV joins it), 80.8% of 13,628 -> 80.7% of 13,552 readings complete; the first build's 94 days 20 -> 20 of 91, 90.6% of
363,466 -> 90.5% of 362,551; the whole store 18 -> 18 of 91, 90.0% of 414,254 -> 412,759; no sensor crosses the gate there
(DLM-IV-RV's objects under it 2 -> 1). The frozen projections cannot place a reading with no stated piece; the canary's ten days
read again read-only with the new statement do: 760a8760 26 of 91 -> 23 of 88 judged (3 not judged: SAI-EXQ01, M0-PRINT-SIZE,
SAI-EXQ01-TEMPORAL), 81.8% of 41,210 -> 81.4% of 40,205; 914ffed7 28 of 91 -> 25 of 88.
**2. The canary's report** (Codex 6, 9, R1; the triage's missed node-hours). Revisions published but not counted are said (in
the header, and "published, not counted yet" for a day or a layer); a missing timing stays missing: a day's node time is priced
only when every part is measured (the day block's download and compute, the ordered pass's leases once its pass is DONE, the
standalone reference checks' leases, 0 when none was queued, unmeasured while one runs), and the header gives the hours over the
days measured whole and how many were not; the reference check is the (base, day-local) pair's. On the ten days read again:
760a8760 11.0 node-hours over 5 days measured whole (5 lack a DONE ordered pass of that build); 914ffed7 none priced (its reports
carry no download time: it was priced $2.25 on compute alone).
**3. Scheduling.** (Codex R4, agy 4.1, 4.2, 4.4) `departure::judge_shares` judges a revision once no QUEUED or LEASED day block
or republish spans its day (the multi-day block that published it was still LEASED: judged once, no retry); tries no retry over
a FAILED block or a republish (`schedule` refused: the tick part failed each minute) and says a refusal; reads the retry back
in any state; gives it the departing job's priority. (Codex 2, agy 5.1, 5.2) A nightly day is one the daily scheduler handled
(`core.refcheck_nightly`, migration 0082; `refcheck_expected` reads it beside the lease), so a retried or republished nightly
day stays checked; a nightly day's re-run is queued at priority 1 (the scaler counts it whatever the stop) and also while the
backfill is stopped, and its not-run alert (key `refcheck nightly`) is never suppressed by the stop; a not-run report of a day no
longer expected leaves the count (a disagreement found stays said). (agy 14) A compare-only block does not cover a nightly
session. (agy 7) The refcheck and republish pods run with the day block's overlaps off (manifest, not applied). (agy 10.1, 10.2)
SENSOR_WENT_DARK is read on the newest session of the run on which the sensor's own layer is counted; an engine NOT_APPLICABLE
is outside it only for `NOT_APPLICABLE_FACTS`. (agy 11) The digest's most-withheld figure is a day of the sensor's own sessions.
(agy 9.1) `/v1/sessions` omits `incomplete` on a complete day (it served null); (agy 9.2) the job an incomplete day names is one
still to compute it (`next_session`, not compare-only; migration 0083). (agy 6.2) `keep_base_incomplete` acts only for the
non-compare block that published the base.
**4. Verification beside the product.** (Codex 3, agy 12) `flags.py` ranks the percentile as engine D-572 publishes it
(`unusual::companions`: one eligible prior; the step rule and the fixed scale floor retired); README amended. (Codex 4)
`edgar.py` matches a LOWER_BOUND acceptance (D-578 U14) when EDGAR's lies in [the value, `upper_bound_exclusive`); (Codex 8) T's
close is the XNYS calendar's (13:00 on an early close).
**5. The rest.** (Codex 7) `refcheck sample` refuses a second draw with another seed unless `--replace` (real witness: seeds
20261129 and 20261130 on the 94 real sessions overlap on 44; recorded one after the other they unioned to 76). (Codex R2) A
resend is acknowledged as published only with the same listed members. (Codex R6, agy 8.1, 8.2) A discovered adjustment
reported again with another figure leaves the kept row untouched, is kept in `core.adjustment_conflict` and said
(ADJUSTMENT_CONFLICT, the owner's to rule; migration 0084); a malformed figure is refused. (Codex R7) C-099's sentence corrected.
(The owner's ruling, 2026-11-30) `day_refusal.rs` (constructed refusal records; none is stored, `core.day_refusal` is empty on
the cluster) and test-support's invented hold messages are deleted.
**Not real or by decision (no code):** Codex 1 (engine D-580's policy; the engine's), R3, 11 (pruned); agy 4.3, 4.5, 6.1, 6.3,
9.3, S1.1; uncertain agy 2.2 (built anyway: the private qualifier grain), 3.2 (built: OPTION_OWNERS), S1.2 (no witness).
**Tests** (`cargo test --workspace -- --include-ignored` on the droplet: all pass): `scorecard.rs` re-derived from the stepped
oracle (IBIT's pre-option readings out, 190 -> 188; DLM-IV-RV at the gate); `refcheck_sample.rs` (the second draw). **Untested
(no real case yet):** the census qualifier on FIELD/company bodies, S32's tape starts, the departure retry, the nightly re-run
while stopped, an adjustment conflict, a LOWER_BOUND acceptance in `edgar.py`, `flags.py`, a dark sensor's layer, the reader's
omitted `incomplete` (the real slice has no day-local revision), the PROVIDER_INPUT_MISSING and ENGINE_FAULT causes and C-075/
C-116's refusal paths (their constructed inputs deleted).

## C-124 — DLM-GREEK-EXPOSURE's flip without a sign change is a conditional role; QUOTE_BOOK_NOT_CAPTURED stays ABSENT; SENSORS.md brought to eng-rel2 (census 6.0 (h); engine D-585 (7), D-586, D-584, D-585, D-587)
**State (decided is not built): BUILT, NOT VERIFIED ON A REAL DAY.** On `core-s19` (from `main` 7428cf6); no migration;
nothing deployed or applied. Code `2da9a8b`, test `f97255b`, SENSORS.md `0a22d2c`. Evidence
`~/claude-artifacts/evidence/phase1-rebuild/6.0/followups-2/`. The engine read only, through `/home/diggz/wt/eng-r1`'s git
objects: `origin/eng-rel2` (ce8bef3a) and, for item 2 only, `origin/eng-s21` (7501e803).
**1. The gamma flip (6.0 (h); engine D-585 (7), the coordinator's brief).** The profile is measured on spot ±20% only, and
a book's gamma need not change sign anywhere (a book of calls alone is positive at every spot), so the flip exists only
when the profile changes sign inside that grid; when it does not, the engine states NO_SIGN_CHANGE_WITHIN_20_PERCENT on
`gamma_flip_level` and `gamma_flip_distance` and publishes the profile's sign (`gamma.net_conventional`)
(`h5-derived/src/lib.rs:1859-1865` on eng-rel2). Built by role as C-121 keys the continuation ratios:
`coverage::CONDITIONAL_ROLE_SUFFIXES` gains the two roles with that reason, so the count states them at the grain
`conditional`. The cover `gamma_flip_level.unresolved_open_interest_share` is an OBSERVATION and states nothing (C-104);
the suffix does not match it. The same roles withheld for another reason (GAMMA_REPRICING_FAILED, PROVIDER_OI_INCOMPLETE,
DEPENDENCY_WITHHELD) count. **Also a sensor-level row** in `CONDITIONAL_ROLES` (DLM-GREEK-EXPOSURE,
NO_SIGN_CHANGE_WITHIN_20_PERCENT), beyond the brief, for the counts already in the store: they were made at the grain
`role` (C-121's "a revision counted before keeps its counts"), so without it the first build's flips would stay ABSENT
until a recount. The row is exact, unlike PATH-L03-L07's: the engine states the reason nowhere else (eng-rel2: only
`lib.rs:1859`), and every stored piece is one of the two roles (read-only 2026-11-30: 2,176 pieces in
`core.withheld_tally`, all at `role`; 1,088 bodies stating it on each role, 2022-06-06..2026-11-27). After a recount the
row can go.
**What moves on the first build** (the built `scorecard --from` on the three frozen projections of
`evidence/phase1-rebuild/5.3/first-build/`, before and after; the stepped oracle `followups-2/oracle.py` equal to the
built lines on all three): DLM-GREEK-EXPOSURE only. The build's 94 days: 4,748 to 5,269 complete of 5,976 (79.4% to
88.1%), 521 readings to the conditional column, objects under 95% 40 to 27; all sensors 90.5% to 90.7%, 20 of 91 at
the gate (unchanged). Published store: 81.0% to 89.5% (573 conditional), 90.0% to 90.1%. Witness days: 85.6% to 91.4%.
**Test:** `coverage.rs` `a_gamma_flip_without_a_sign_change_is_conditional_by_its_role` on two real bodies of the first
build frozen unaltered with their stored digests (`greek-exposure-flip-META-2026-09.json`, read-only 2026-11-30): META
2026-09-25 (revision 420) states the reason on both roles (conditional); META 2026-09-28 (revision 451, D-579's witness
day) states GAMMA_REPRICING_FAILED on both (counted). The brief's witness, META 2026-09-28 stating
NO_SIGN_CHANGE_WITHIN_20_PERCENT, is D-579's on the new method: the stored body of that day (method 760a8760) states
GAMMA_REPRICING_FAILED, so the nearest stored META day with the reason stands in. The test fails without the code (the
pieces at `role`). Untested: the observation's piece on a real body (no stored body has the cover role: the first build
predates D-579).
**2. QUOTE_BOOK_NOT_CAPTURED (engine D-586 T7, on eng-s21, not on eng-rel2).** A capture whose quote stream carries
messages but no two-sided book at any bin's close (every cache before 2025-09-04, P-23) states its present quote bins
QUOTE_BOOK_NOT_CAPTURED (`h3-temporal/src/lib.rs:141`, `h3-replay/src/official.rs:420` on eng-s21): read by D111-TEMP01
and PCR-UQTR-I01 (and through them INT-TEMP-EVC01), all `TAPE_SENSORS`. Confirmed with no change: `piece_class` classes
it ABSENT, the default (it is in none of `watch::ENGINE_REASONS`, `history_census::HISTORY_REASONS`, the conditional
tables, `UNDEFINED_ON_THE_DAY_REASONS` or `NOT_APPLICABLE_REASONS`). The tape-start rule does not misclass it: BEFORE
DATA BEGINS for a tape sensor applies only before `core.source_coverage` 'replay_tapes' (2023-05-24, read-only
2026-11-30), and the caches it names (SPY 2024-09-18, NVDA 2024-06-13, SPY 2025-04-11) are after it, so their readings
stay in the count, ABSENT. No stored piece states it yet (`core.withheld_tally`, read-only 2026-11-30): no test.
**3. SENSORS.md (plan 4.12.2) brought to eng-rel2.** The header names eng-rel2 as the code of record, eng-int2's line
citations kept unless marked `(rel2)`; eng-s21 (D-586) not described. Brought in: D-584 (the logs of zero
LOG_OF_NON_POSITIVE in PATH-L02, VS-P03, VS-P07 `@3-D-584`, VS-O02, VS-O03, VS-L01 and CDD-FND01; EVC01's signed width;
copies keep their parents' qualifiers in DLM-IV30 `@2.2.0`, DLM-IV-RV `@2.1.0`, IV-TERM, PCR-VOLUME, OPTIONS-VOLUME, PCR-OI
and OI-CHANGE's interval bound; the EXPECTED-MOVE documents and the unusualness definition corrected); D-585 (no borrowed
carry, H5-SURFACE@29, and its effect on M0-ANALYTICS, M0-GAMMA, M0-GAMMA-CHANGE, EXPECTED-MOVE and GREEK-EXPOSURE; the
company template from the record; the daily owners' kernel contracts; the flip's class, item 1); D-587 (the feed-check
observations on SAI-ACT01 `@6-D-587`, SAI-ACT01-INTRADAY `@5`, INT-ACT-TV15 `@6`; the print check on SAI-EXQ01 `@5` and
M0-PRINT-SIZE `@1.4.0`); the 2026-11-30 sweep's 21 lagging places, and its STATED AS FACT rows (section 0 now says core's
sensor-level rows count every ZERO_DENOMINATOR of SAI-ACT01, SAI-ACT01-INTRADAY and PATH-L03-L07 as conditional). Section 7
items eng-rel2 closed are marked closed in place. Not traced, said in the entries: whether INT-ACT-TV15's new
observations reach readers (the registry's PERSIST default is unchanged); how M0-ANALYTICS reads a state 8 or 12 row of an
expiry without its own carry.

## C-125 — A post Discord refuses for its own content is set aside; its channel goes on (fix list C3; C-069's finding)
*Status: BUILT (core-s20), NOT VERIFIED (no refusal has happened; untested until one does, AGENTS.md "Tests").*
Found 2026-11-23 (C-069), confirmed in code 2026-12-01 (the fix-list audit): `notice::next_on` always took the oldest
unsent post of a channel, and a post Discord refused with a 4xx was marked not sent and kept first, sent again every
15 s with no limit; every later post of the channel, the 09:00 digest included, waited behind it forever, and the
failure showed only in the service log. Now (`core-api/src/notices.rs` `post`, `core-db/src/notice.rs` `refused`,
migration 0085):
- A 4xx that names the request (400, 413, 422 and the rest, 429 aside) is a refusal of that post: it is set aside
  (`refused_at`), its text kept in `core.notice`, and a short post saying so is queued on the same channel in one
  statement; a refused stand-in gets no stand-in of its own, so it never chains. The channel's order moves on.
- 401, 403 and 404 refuse the webhook itself (revoked, wrong URL): every post would be refused alike, so the order is
  kept and the post is sent again, as before; the service log says so. 429 waits as Discord says, as before.
- A set-aside post is no longer listed as unsent (`unsent_on`).
No test: no real refusal has occurred; the path is stated untested until one does.

## C-126 — First dates by role and by the option trade counts; the engine's private roles and internal sensors held by core (fix list C1, B6; census 6.0 (b), (c), (d))
**State: BUILT (s5-core 38486a7, tests 70e93a4), NOT VERIFIED ON A REAL DAY's count (the tests read real bodies and real
frozen counts; the first count under it is the canary's).**
- `core.source_coverage` gains `option_intervals` 2022-12-08 and `option_interval_trade_counts` 2024-11-26, under the
  engine's own names and dates (`vyreon-cli/src/universe.rs:150-163`, D-236, D-237; the claim's `sources` carries them,
  the dates the worker compiles). INT-ACT-TV15 (count distributions only) is BEFORE DATA BEGINS whole before the counts
  (`coverage::COUNT_SENSORS`); SAI-ACT01's 13 and SAI-ACT01-INTRADAY's 16 count roles before 2024-11-26, and their
  five-session changes before the counts' fifth session (2024-12-04, Table B's "both count endpoints"), are stated at a
  new grain `before` (`coverage::ROLE_STARTS`, `census::stated`, `core.source_start`, migration 0086). Read on the store:
  those roles MISSING_REQUIRED_INPUT on 61 of 64 assets on 2024-09-25, supported from 2024-11-27, the changes through
  2024-12-03. Before: 125 of 188 SAI-ACT01 readings of the frozen witness ABSENT.
- The engine's `private_roles` (VS-P01's two histories, VS-V03-CURRENT's four plots) and any role in a provider-IV unit
  are stated at the grain `private` whatever their body's visibility (`vyreon-coordinates/src/lib.rs:66-79`); no
  withheld one is in the store: untested until a real day states one. SAI-G01 and VS-Q05 are `Reader::Internal` (no role
  reaches readers) and join `PRIVATE_SENSORS`: SAI-G01's unlisted grid cells (B6) leave the count with it.
- B6's other cases need no table: M0-IV-CHANGE's NO_PRIOR_HISTORY and EXPIRED_BEFORE_T live in its product stream only
  (the stored H4-M0-MEASUREMENT@1 body holds counts, no per-axis state: `h3-asset/src/h4_m0_product.rs:216-293`; no M0
  tally row in the store), and M0-FIELD-ANALYTICS's other-branch members, FIELD-OPTBR01's per-branch states and
  EXPECTED-MOVE/EVENT-WINDOW's `nearest_strike_distance` are OBSERVATIONs, which state nothing (C-104; none in the
  tally). The filer regime is C-129.

## C-127 — "Withheld without a ground": the census's column for the rules the fix list removes (fix list N1; owner, 2026-12-01)
**State: BUILT (38486a7, test 70e93a4 on the first build's real 2025-09-23 and 2024-07-17).** A piece whose reason only an
open [guard] line states is its own class, in the count and in its own column (`withheld_without_a_ground`, the scorecard's
and the canary's day lines), never ABSENT: MULTI_TAPE (E13), OFFICIAL_BAR_UNAVAILABLE on the three replay owners (E1),
DEGENERATE_INPUT on PCR-UPATH-I01 and DLM-VWAP (E17), CORPORATE_ACTION_EX_DATE on DLM-OI-CHANGE (E30)
(`coverage::UNGROUNDED_WITHHOLDINGS`). On the witness: ETHA's two-tape day on four owners, INDA's degenerate bin on two.
Not keyable (their reason is shared with grounded paths): E14, E24 (a substitution, nothing withheld), E35, E38, E39,
E42, E43. The column reaches zero when S1-S4's guards land; a row goes with its line.

## C-128 — Table B's lookbacks: NO_PRIOR_HISTORY inside a declared window of the series' start is BEFORE DATA BEGINS (fix list C1)
**State: BUILT (38486a7, test 70e93a4 on ETHA's first bar 2024-07-23, IBIT 2024-11-27, AVGO 2024-07-15).** Each owner that
states NO_PRIOR_HISTORY while its window reaches before the series' start, with the start and its largest window, read in
the engine (eng-rel4 1ec95a6e; `coverage::LOOKBACKS`): from the first bar VS-P01 6, PATH-L01 11, PATH-L02 10,
PATH-L03-L07 31, VS-P03 42, VS-P07 63, SAI-PD01 22; from the option history VS-L01, VS-O02, VS-O04 10, VS-OIJ01 5; from the
tape history INT-TEMP-EVC01 1. After the window it stays ABSENT: the reference roles state it whenever no member is eligible,
an adjustment day included (AVGO's split; XLB..XLY 2025-12-05). Not dated: the FIELD owners (their panel is a calendar
axis, so the observed NO_PRIOR_HISTORY from 2024-07-10 has no established start; reported to the coordinator) and
CDD-FND01 (fiscal periods).

## C-129 — The other filing regime's release anchor is NOT APPLICABLE by the dated regime; the fifteen domestic filers dated (fix list B6; 6.0 (d), (f))
**State: BUILT (38486a7, test 70e93a4 on AAPL's and BABA's real CDD-EVENTS01 of 2024-07-09, build 33eb278a).** CDD-EVENTS01's
8-K anchor of a 20-F filer and 6-K anchor of a 10-K filer (NOT_APPLICABLE from the day's filings, engine D-573) are
counted at grains `regime_8k`, `regime_6k` and classed by `FILING_REGIMES`: NOT APPLICABLE when the object's dated regime is
that form, ABSENT otherwise. Before, both counted CONDITIONAL with the event anchors. `FILING_REGIMES` gains the fifteen
domestic filers' 10-K from 2024-07-09, each from its latest 10-K before then on Intrinio's filings list (read 2026-12-01).

## C-130 — A foreign private issuer's insider filings apply from 2026-03-18 (fix list B7, plan line 4.6.7)
**State: BUILT (38486a7, test 70e93a4 on BABA's real 2024-07-09 body).** Read: the SEC's fact sheet of Release 34-104903
(final amendments, 91 FR 10333, 2026-03-03): the Holding Foreign Insiders Accountable Act (enacted 2025-12-18) amended
Section 16(a); Rule 3a12-3(b) now exempts FPI securities from Sections 16(b) and 16(c) only; "Section 16(a) filing
requirements will apply to directors and officers of FPIs beginning on March 18"; "The final amendments will be effective
on March 18, 2026"; ten-percent holders of FPIs stay outside (Rule 16a-2). The SEC's exemptive order of 2026-03-05 (Release
34-104931) relieves only qualifying jurisdictions (Canada, Chile, the EEA, Korea, Switzerland, the UK: law-firm summaries;
the order's PDF did not extract beyond its Chilean item, so this list is HYPOTHESIS until read), which BABA (Cayman) and
TSM (Taiwan) are not. So CDD-EVENTS01's `insider_filing.*` of a 20-F filer is NOT APPLICABLE before 2026-03-18 (grain
`insider`) and counted from it; a domestic filer's as before. Before: ABSENT.

## C-131 — The reference check's two switches change together, by a script (fix list C11; C-119, C-122)
**State: BUILT (e588616), dry run on the live cluster 2026-12-01 (`checks/s5/c11-refcheck-mode-build-dry-run-2026-12-01.txt`:
only the two day-block ScaledJobs' VYREON_REFCHECK and core's VYREON_CORE_REFCHECK_RERUN_HOURS change); NOT APPLIED (before
section 8).** `deploy/k8s/ops/refcheck-mode.sh build|canary [--dry-run] [--stride N]`: `build` sets the in-block check off
in 50-keda.yaml and the re-runs to 1 hour in 20-core.yaml, applies both in one rollout (50-keda with the live worker image
and build, 20-core through apply-core.sh), sets the plan `sample` and the stride (50), and reads plan, stride and the live
switches back; `canary` the converse. The manifests say they are set only by it. release.sh's call of it is S6's.

## C-132 — Each published day names the adjustments it was computed with (fix list C8b)
**State: BUILT (4af4b54, test 2b7df3a), NOT VERIFIED ON A REAL DAY.** The claim's served adjustments (the OCC ledger's entries
of its members and the discovered ones, as sent) are digested (SHA-256 of their JSON) into `core.lease.adjustments_sha256`
(migration 0086); `GET /v1/sessions/{date}` gives each revision published under a lease its `adjustments_sha256`.

## C-133 — The claim states the job's attempts (fix list C10)
**State: BUILT (4af4b54, test 2b7df3a), NOT VERIFIED ON A REAL DAY.** `max_attempts` is sent with every claim; the engine took 3
when it was absent (`vyreon-cli/src/core_client.rs:133-141`), so a REFCHECK re-run (2 attempts) never knew its last.

## C-134 — Two dead or stale pieces (fix list C2a, C7)
**State: BUILT (13d80b8, 4af4b54).** The non-finite reader-scalar check is deleted: scalars.json is read with serde_json,
which reads no NaN or infinity. The queue's comments say what C-094 and C-101 made true: nothing pauses it by itself.

## C-135 — A background task that ends is alerted and core restarts (fix list C3b)
**State: BUILT (2237c62), untested until a real task ends.** `serve` keeps each task's handle (the lease sweeper, the watch,
both senders, the progress report, the backups' check, the spend watch, the workers' stops); the first to end (a panic or a
return) queues an alert ("Core stopped: the watch panicked; Kubernetes starts core again with every task.", the outbox: the
next core's sender posts it) and core exits, so Kubernetes starts it with every task. Before, the handles were dropped.

## C-136 — Throughput measured (fix list C14; owner call 9)
**State: recorded (read-only on the cluster, 2026-12-01).** Nightly day blocks (priority 1): 2026-11-23 7.7 h cancelled then
6.8 h (ended 20:53 MT, past the 20:00 deadline), 11-24 10.1 h (ended 16:58; download 5.3 h), 11-25 9.4 h over two attempts
(ended 19:05), 11-27 5.5 h (download 1.6 h, compute 1.9 h, container peak 12.0 GiB, largest child 7.8 GiB); 11-30's first
attempt cancelled after 6.3 h. A nightly day's requests: ~17,400-18,300 captures, ~2,740 company, ~290 API, 256 carry.
Requests used per minute, all workers, 2026-11-24..12-01: p50 699, p90 1,625, max 1,900 (the cap); per worker-minute p50
200, p90 770, max 1,530. Provider 429s (P-30): 644 on 11-27, 473 on 11-28, 21 on 12-01; in the refused minutes core's
recorded use was median 734, max 1,450 a minute (below the published 2,000). Tape leases: 100-120 an hour while the tape
pool ran (11-25 16-20 MT), then ~30 an hour (the caps' scale-down). Ordered passes: 68 since 11-20, each under 2 minutes.
Not measured here: a day's disk (~13 GB; the report carries no disk figure). Of these only the nightly's end risks its
deadline (twice within an hour or past it); reported to the coordinator as a fix line, not fixed here (not a core change).

## C-140 — Replay files are granted by core, 12 a trailing hour, the nightly first (fix list B1; engine D-680)
*Status: BUILT (s6-core 0b1ffc5, 0dde746, migration 0087; engine s6 fd2cb422), NOT VERIFIED ON A REAL DAY (shown at the
second canary by one tape verify job under a low cap).*
Owner, 2026-12-01 17:15 MT, after Intrinio's bulk-download warning of the same day (2,802 tape attempts over 883 sessions
since 2026-11-17): "a per-file request budget set to like 12/hr", not rules on method changes. The request budget's
shape (C-025, C-076): `POST /worker/v1/budget/replay {object}` (`budget::replay_draw`) grants one replay file when fewer
than `VYREON_CORE_REPLAY_FILES_PER_HOUR` (12 until Intrinio's answer on their limits sets it) were granted in the
trailing hour over all workers, else answers wait (at most 60 s, so a waiting ask stays live); while a worker of the
daily session (priority 1) waits for one, every other asker waits too, and the nightly takes the next grant. Each grant
is one file downloaded: the engine asks once per file before its first byte (`fetch::stream`), and a relisting after the
presigned link expired is the same download and asks nothing; every path that opens a replay file goes through it (tape
jobs, day blocks' own captures, verify and republish: the one opener, `fetch::stream`, refuses without a gate in the
worker image). `core.replay_grant` is the record; the progress channel gets yesterday's line ("Replay files downloaded
<day>: N files (k for the daily session); the most in one hour h of the 12"), once a day, from it. Test: the twelve, the
wait, the nightly first and the day's line (`budget_tape::replay_files_are_granted_twelve_a_trailing_hour_the_nightly_first`,
origin Intrinio's warning).

## C-141 — The canary's verdict is recorded, and a build ramps only after it (fix list C5; C-014 (b), C-111)
*Status: BUILT (s6-core 4b2c589, migration 0088; release.sh step 13 f8a8eb9), NOT VERIFIED ON A REAL DAY (the
verdict read on production's real 2024-07-09 reads, read-only; never recorded).*
C-014 (b)'s admission read only a non-empty evidence object, and release.sh had no canary step (AGENTS.md: "every merge
into the engine's release line computes one real day on one node before it can ship"). Now `vyreon-core canary ...
--verdict [--record]` judges C-111's report: PENDING until each canary day is published by the build (base and
day-local), counted, and its reference check completed; REFUSED when a day's reference check has failures its rulings do
not explain, or a sensor has more engine-fault readings than the last good build on the same days (each named); PASSED
otherwise (memory and time are reported, not judged). A pass is recorded (`core.build_canary`), and `core.build_proven`
(C-086) requires it: until the canary passed, the build's backfill runs one day block at a time, however many of its days
publish. release.sh's step 13 runs it (C-142). Test: `canary::the_canary_waits_for_its_reference_check_and_refuses_
unexplained_failures` on the real reads of 33eb278a and 760a8760 on 2024-07-09 (fixture `canary-2024-07-09`).

## C-142 — release.sh's checks: pins, real data, guards, warnings, and the canary (fix list B3, T4a, E56, N5a, C5)
*Status: BUILT (s6-core f8a8eb9), dry-run to step 1 on the released image vyreon-worker:33eb278a (refused: the image has no
pin check, as it should); a full dry run waits for an image of the fix pass.*
Step 1 of a worker release refuses the image on: (1) the pin check run from the image (`h3-asset pin-check`, engine
D-681); (2) more compiler warnings than `WARNINGS_ENGINE` (3, eng-rel4's count) in the image's
`/opt/vyreon/build-warnings.txt` (the engine's Dockerfile writes it; core's likewise, `WARNINGS_CORE` 0; S7's N5b brings
both to 0); (3) on `git archive <commit>` of `VYREON_ENGINE_REPO`, the real-data check (`checks/real_data.py`: IEEE 754
special values in tests outside h1-numerics, random-number generators and their constants, a test without an origin line,
a digest assert not on `checks/digest-allow.txt` (the 27 of 2026-12-01); the REPLACE count is reported, and refused once
`REFUSE_REPLACE=1`, when S1-S4 and S7 have finished); (4) the 4.12.7 guard sweep (`checks/guards.py` against
`checks/guard-census.tsv`: every SCREAMING_SNAKE literal of production code has a row, and a reason in the code classed
FIX refuses until its fix lands). The census was reconciled with eng-rel4 on 2026-12-01 (678 rows; 16 FIX rows refuse
today, each naming its fix-list line or "NO FIX-LIST LINE"). A core release checks its image's warnings and runs the
real-data check on its commit. Step 13: the canary (`--canary <days>` required): S5's `refcheck-mode.sh canary`, the days
queued, the verdict polled every 5 minutes up to `VYREON_CANARY_HOURS` and recorded (C-141), then `refcheck-mode.sh build`.
Proven: the real-data check passes on core's tree and refuses a scratch copy with one `f64::NAN` in a test; today it
refuses eng-rel4 (13 IEEE values, 1 LCG: lines T5-S1 and others), as it should until those land.

## C-143 — Fixtures leave git: manifests in git, bytes in the private Spaces bucket (fix list N4+T4b)
*Status: BUILT (s6-core 4605964, 59ba48d; engine s6), verified: a deleted fixture fetched back from Spaces to its
hash, and one re-fetched from the provider's API to the same hash.*
Owner, 2026-12-01: "we cant hard build intrinio data into our github". Each fixture directory keeps `FIXTURES` (each
fixture's provider request or origin, each file's SHA-256 and size); the bytes are `fixtures/sha256/<sha256>` in the bucket
`vyreon-data` (the archive's key). `tools/fixtures.py fetch` puts them in place: a local cache (`VYREON_FIXTURE_CACHE`),
else Spaces, else the provider request a file's line names, each checked against its SHA-256 (a provider re-fetch whose
bytes differ, as a live security's history does as its last price date moves, is refused: Spaces is the copy). `add`
uploads and writes the manifest. Core's 233 files (test-support) left the tree; git history keeps the old bytes (owner:
rewritten only at a provider switch, or if a repository goes public). The core image's seeds are fixtures: fetch before
`docker build`. `tools/dev/remote-cargo` fetches on the build host. Verified 2026-12-01: `tape-check-AAPL-2025-12-01-
pass.json` deleted and fetched from Spaces (same hash); `intrinio-universe/history-by-identifier/sec_4zrwRy.json` deleted
and re-fetched from `GET /securities/history-by-identifier/sec_4zrwRy` with Spaces off (same hash; 11 live securities'
histories differed, as expected).

## C-150 — The census reads the M0 owners' product streams (fix list X3; B6's M0 rows)
**State: BUILT (s5b-core, migration 0089; tests `perishable_archive.rs` on AAPL 2025-12-10 and `stream_census.rs` on AAPL
2025-09-23), NOT VERIFIED ON A REAL DAY's count (the first count of production's 198 stream-holding revisions, after the
deploy, is the first).** The five M0 owners keep their reading in a product stream (`vyreon.measurement_stream`: per-axis
groups, their coordinates and vectors, each with its state and reason); the body holds counts only (C-126). The count read
the bodies, so every M0 reading counted complete. Now the watch's count (`runview::count_uncounted`) also reads each
revision's streams, one row at a time (`stream_census`: ~1.5 s for a day's 480 MB of M0-GAMMA events in release, measured
on AAPL's 8 MB at 26 ms), by `census::stated`'s rule: a piece stating a reason is a withholding; SUPPORTED, and a
NOT_APPLICABLE without a reason (a fixed mask of the group's kind, D-082), state nothing. Kept per object in
`core.stream_tally` at grains of their own, read with the bodies' counts through the view `core.tally` (scorecard, census,
run view, dark sensors): `axis` (a coordinate), `axis_cell` (a vector element, as a FIELD array's cell), `axis_private` (a
provider-IV unit, private as `census::stated` holds it) and `axis_expiry`, NOT APPLICABLE where the axis's own expiry label
shows the engine's reason (`coverage::EXPIRY_FACTS`: EXPIRED_BEFORE_T an expiry before T, EXPIRES_AT_THE_CLOSE an expiry on
T; a dated fact of the contract). M0-IV-CHANGE's NO_PRIOR_HISTORY (an expiry listed after T-5) stays ABSENT: no dated table
of expiry listings exists, and the engine states it from T-5's admitted chain (reported as a proposed line). The census of
one build reads the streams' counts per object (a revision the watch has not counted contributes its bodies only).
Migration 0089 drops core's own counts of the revisions holding a stream (198 on production) so the watch counts them
again, newest first. **What changes:** no published value. The scorecard and the census: AAPL 2025-12-10's M0-ANALYTICS
(one group's six model coordinates MODEL_INPUT_UNAVAILABLE) and M0-GAMMA-CHANGE (two of nine groups
INCOMPATIBLE_COMMON_SUPPORT) are ABSENT, counted complete before; on production's 2025-09-23 AAPL alone states 8,226
withheld M0-GAMMA cells, so expect the M0 sensors' complete share to fall far below the 95% gate (a measured state of
those sensors, not a new withholding).

## C-151 — Where a nightly's hours go; a day waits only for the tapes it reads, and they go first (fix list X4)
**State: measured (read-only on production and the run logs in the bucket, 2026-12-01); the wait BUILT (s5b-core, migration
0090; test `work.rs::the_nightly_waits_only_for_the_tapes_it_reads_and_they_go_first`), NOT VERIFIED ON A REAL NIGHTLY (done
when three nightlies publish inside the deadline).** The deadline (C-050) is the base published by 20:00 MT the next day; a
session is queued at 05:30 MT (07:30 New York).
- **Measured, per nightly** (`core.job`, `core.lease`, `core.lease_step_log` from 11-27, the reports' `fill_seconds` and
  `stages`, `core.budget_lease`/`request_usage`, and the run logs `perishables/run-logs/2026-11-27` and `2026-11-30` (both
  attempts)): 11-23 published 11-24 18:45 (two attempts cancelled by build withdrawals, 06:16-07:00 and 07:03-14:02, 7.7 h
  lost; the third 14:03-18:45); 11-24 published 11-25 16:17 (one attempt from 06:49: quotes fill 2.7 h, options 1.9 h, the
  week before C-095's reserve); 11-25 published 11-26 18:28 (the block claimable only at 09:39, 2 h 50 min after its tape job,
  waiting for 97 backfill tape jobs of 2026-07-08..11-24 under the new build's method (C-025's wait, inside the tape window);
  its lease expired at 12:45 in core's downtime, 3 h lost, C-088; the second attempt 12:45-18:28); 11-27 published 11-28 10:37
  (the clean case: tape job 05:33-05:59; block 05:59: tape caches 1 min, options 40 min, quotes 35, act01/company/macro/carry
  6, exq01 15, the wait for the captures' source cutoffs 30, compute 151 (plan and surfaces 37, intents 30, intent B 85),
  publish 10:37; reference check 51 min after it); 11-30 published 12-01 18:29 (tape 05:34-06:32; first attempt 06:32-12:49
  failed in intent B, the executor's exit 2, then a fix release; second 12:51: options 88, quotes 54, cutoff wait 29, compute
  151, publish 18:29). A clean attempt is 4.6 to 5.7 h from its claim; two fit before 20:00, three do not. What decides
  the deadline is the attempts lost (withdrawals, an engine fault, core's downtime) and the waits before the claim.
- **Where the download goes:** the options step is 224 bulk option-EOD captures of the window (2026-01-08 to T, three at a
  time, every night from an empty disk): 31 min on 11-28, 86 and 77 min on 12-01; no budget request is drawn meanwhile (12-01:
  65 requests from 12:52 to 14:09), so it is the provider's bulk files, not core's budget. The captures' cutoff wait is 29-30
  min on every nightly read. Both are the engine's (proposed lines in S5b's report).
- **Fixed here (core's):** C-025's wait held a day block (and a republish that reads the tapes) for every unfinished tape job up
  to its last session. The day reads only its tape history, the 252 calendar sessions before its first day (engine D-310,
  `day_inputs.rs` TAPE_HISTORY_SESSIONS; INT-TEMP-EVC01's baseline holds the FIELD panel's 189), so it now waits for those
  (`core.tape_history_start`) through its last; and a tape claim takes the tapes inside a queued or running nightly's window
  before the other tapes of its priority (`work::NIGHTLY_WINDOW`). On 11-25 the 97 held tapes were inside the window, so this
  would have shortened that wait only by their order; it removes the wait on a tape backfill outside it, which in the
  phase-1 build (tapes back to 2023-05-24, about 1,800 replay files at C-140's 12 an hour) would hold every nightly for days.
  A claim over 881 tape jobs: 15 ms on the laptop.

## C-152 — A live session's tape without the trades API's record is said (fix list X11; engine D-682)
**State: BUILT (s5b-core, migration 0091; test `trades_api_watch.rs` on production's TIP 2026-11-30 cache), the recorded path
untested until a real day (no cache with a record exists before the engine's D-682 runs on the cluster).** AGENTS.md: an
observability gap becomes a notification. D-682 records the trades API's bins beside a live session's capture
(`trades-api.json`, carried by the tape cache) and leaves an asset without one when its pages fail or hold no print; the
asset's volume then publishes the tape's own, short since 2026-11-06 (P-04), and only the worker's log said so. Now each
cache core stores keeps the engine build of the tape job that stored it (`stored_by`) and what it holds of the trades API
(`trades_api`: `recorded`, `absent` for a capture's body without the record, `withheld_whole`; read from the packed
archive's entry names, `tape::trades_api_of`; NULL for a cache that does not read as the engine's gzip tar and for every
cache stored before). The watch's part `trades api` judges the newest session whose caches were stored while the API held
it (from its 20:00 ET end plus the delayed feed's 15 minutes to 7 calendar days after, the engine's `trades_api::live`) by
a build registered after migration 0091 (an earlier build asks the API nothing); any cache of it with a body and no record
opens TRADES_API_NOT_RECORDED on the alerts channel ("Trades API not recorded for 1 of 1 assets' tape on Nov 30, 2026
(TIP); the API keeps that session until Dec 7, 2026"), which resolves when a later session's caches all carry it (as
TAPE_BINS_DEPARTED does). A release of the engine registered before core's deploy of 0091 is not judged (its caches say
nothing until the next build). **What changes:** no published value; one problem kind.

## C-153 — The scorecard tests' digest asserts removed (release.sh's real-data check refused core main)
**State: BUILT (s5b-core).** `deploy/k8s/ops/checks/real_data.py` refused core main e7604a9 on three digest asserts
(`crates/core-db/tests/scorecard.rs:76,90,97`: the SHA-256 of S5's frozen projections, C-127/C-128), none on the allowlist
(AGENTS.md: no digest tests except determinism checks that need them). The projections are git-tracked files of core's own
counts; git holds their identity. The asserts are deleted; the check passes on s5b-core.

## C-160 — A run's provider captures are kept between runs; a run fetches only the sessions core lacks (fix list X15; engine D-690)
**State: BUILT (s6b-core, migration 0092; test `archive_api.rs::a_run_keeps_what_it_captured_and_the_next_reads_it_back_through_urls_core_signs`);
verified on a real nightly-shaped run (below).** Every nightly and every day block downloaded the bulk option-EOD file and
the closing options snapshot of each of its window's 224 sessions from an empty disk (C-151: the options step 31-86 min,
~29 GB of option-EOD files a night, the snapshots ~11 GB and 35-54 min more, mostly the files of the night before), the
repeated downloads Intrinio asked us to stop (their email of 2026-12-01). Decided by the coordinator (fix list X15) as an
amendment of C-004/C-043 (bulk raw inputs stayed with the provider): what a run captured of the provider for its window is
kept in the private bucket under one deletable prefix, `provider/intrinio/` (provider data: never in git; a provider switch
deletes the prefix), and a later run restores it and asks the provider only for what core lacks.
- **What:** per (kind, session, asset, root, method) one object, the engine's packing (a gzip tar, entries in byte order,
  mode 0644, mtime 0): `option-eod`, a chain's acquisition context and its published capture pages, as the run that
  captured them from the provider left them (bulk file or API); `close-quotes`, the chain's closing-quote file. `method`
  is the engine's (the context's binding, with the bulk pages' rendering; the quote file's schema): a run restores only
  the methods it reads. Key `provider/intrinio/<kind>/<session>/<asset>/<sha256>.tar.gz`, content-addressed.
- **Store of record:** `core.provider_capture` (0092), one row per object with its SHA-256, MD5, size, the place its URL
  was signed for, its state and the job, build and worker that offered it. The upload is C-052's: core signs a PUT for the
  object's length, Content-MD5 and SHA-256 (600 s) and marks it KEPT only when its HEAD reads back those (`archive::verify`).
  The first version KEPT for (kind, session, asset, root, method) is the one served: another is answered `kept` with the
  first's SHA-256 (nothing sent), and one read back after another was kept is FAILED ("another version was kept first").
  Core deletes nothing.
- **Who:** a live lease of a run that fills inputs (DAY_BLOCK, REFCHECK, REPUBLISH), for an asset of its profile and any
  session of the calendar (a window reaches 223 sessions before its day), before the day publishes: a run's captures go as
  they are made, so a retried attempt downloads nothing again.
- **Reading back:** `GET /worker/v1/provider-captures?kind&first&last` lists the KEPT objects of those sessions (at most 400)
  for the lease's members, kept where core signs now, each with a GET URL signed for 1800 s (`Spaces::presign_get`); the
  worker checks each object's size and SHA-256. URLs are credentials: never stored or logged.
- **Routes:** `POST /worker/v1/provider-captures {kind, session, asset, root, method, bytes, sha256, md5}` → `{state: off |
  kept (id, sha256) | upload (id, key, url, headers, expires_seconds)}`; `POST /worker/v1/provider-captures/{id}/done
  {failed}` → `{id, kept, why}`. Off (no bucket settings): answered `off`, the worker fetches as before.
- **Size:** measured on 2026-11-30 (droplet's retained captures): the 64 chains' pages ~122 MB a session raw, ~14 MB packed;
  the quote files ~18 MB raw, ~5 MB packed. A window (224 sessions) ~4.3 GB in the bucket, read by each run that starts
  empty instead of ~40 GB from the provider; the whole phase-1 range (2022-05-27 on, ~1,140 sessions) ~22 GB.
- **Ordinary day:** no published value changes (a restored chain is admitted exactly as an empty-disk run admits the same
  provider bytes). A nightly asks the provider for T's option-EOD file and T's snapshot only.
- **Verified (2026-12-02, engine D-690):** a scratch core on this migration, the real bucket, TIP's window 2026-01-09..11-30:
  tonight's run on an empty home restored 223 chains and 150 quote files and downloaded one option-EOD file (2026-11-30's)
  and one snapshot, each granted by core (C-161, `core.replay_grant` 1 and 2); 225 chains and 151 quote files KEPT
  (5.0 MB and 0.9 MB). The scratch objects stay in the bucket under `provider/intrinio/` (real provider data of TIP).

## C-161 — The replay-file budget grants every bulk file a worker opens (fix list X16; engine D-691)
**State: BUILT (engine D-691; core: the daily line's words), not verified on a real day (the second canary's day shows its
option-EOD and snapshot grants in `core.replay_grant`).** C-140 granted replay files only. The same grant (`POST
/worker/v1/budget/replay {object}`, one per file, against the trailing hour, the nightly first) now covers each bulk
option-EOD day file (`object` its file name, `options_prices_eod_<date>.zip`) and each file of a closing options snapshot
(`options snapshot <date> part <n>`): a relisting after an expired link is the same download and asks nothing; a retried
fetch is a new download and asks again. Core needs no other change (the object is the worker's text); the progress
channel's line reads "Bulk files downloaded <day> (replay, option EOD and snapshot): N files (k for the daily
session) ...". **Consequence (stated, the setting is the owner's):** at C-140's 12 files a trailing hour a run that
starts without kept captures (C-160) asks 224 option-EOD files and up to 224 snapshot files for its window (37 hours at
12/h); a nightly with the window kept asks 2 (T's) beside its 3 tapes. `VYREON_CORE_REPLAY_FILES_PER_HOUR` sets it until
Intrinio's answer.

## C-170 — Each member's listing exchange by date, sent in every claim (fix list X33; engine D-700; 2026-12-02)
*State: BUILT (its commit), tested on the real case (ARKK); NOT VERIFIED ON A REAL DAY (proven when the phase-1 re-capture
reads an ARKK Arca-era session under NYSE Arca).*
The provider's security record states one listing exchange, its current one, and its daily pages repeat it for every past
session: Intrinio moved ARKK from ARCX to BATS on 2026-11-24 for all of ARKK's history (P-25), though ARKK was NYSE
Arca-listed to 2025-03-28 and Cboe BZX-listed from 2025-03-31. The engine's tape reader takes a Network-B session's listing
market from that statement where the tape names none (D-412, D-472), so a re-captured Arca-era session could be read under
BZX's auctions. A listing transfer is a dated fact of the security, as a ticker change is: `data/listings.json`
(`VYREON-LISTINGS@1`, compiled into the binary as the OCC ledger is, C-055) states each member's transfers as dated spans with
their evidence, and the claim carries the claim's members' spans as `listings` (`core_api::listings`). An asset it does not
name is read under the provider's statement. ARKK's evidence: the ARK ETF Trust 497 supplement and MIAX circular RC-2025-20
(cited from the 2026-11-21 tape-sample check, not re-read), Intrinio's `last_corporate_action` 2025-03-31, and the tape's own
`9` senders in each era (engine D-472, E64c-S1). Test: `listings::tests::the_committed_record_states_arkks_transfer`.
Other members' listing histories are not checked (proposed: a census of each Network-B member's `9` senders on the
re-captured caches).

## C-171 — The census classes the fix pass's new reasons and FIELD's array qualifiers; the API serves the new qualifiers as published (fix list X45, X46; 2026-12-02)
*State: BUILT (core 92519b5); untested until a real day (no published body of eng-rel4 states SMILE_SLOPE_NOT_A_PROBABILITY
or carries a FIELD array qualifier yet).*
- **SMILE_SLOPE_NOT_A_PROBABILITY** (engine D-652, E54.27: a 30-day probability whose smile slope −∂C/∂K is outside [0, 1])
  is UNDEFINED ON THE DAY (`coverage::UNDEFINED_ON_THE_DAY_REASONS`): the digital's price is the slope discounted
  (Breeden-Litzenberger 1978, from memory, not re-read) and static no-arbitrage bounds it in [0, 1]; a smile outside the
  bounds admits no probability on the day's prices. (Hypothesis for the owner's lens: the slope is a measured number, so
  publishing it flagged instead of withholding is a science question for the engine; proposed as a line.)
- **FIELD value arrays' qualifiers** (engine E41: `Array::qualify`, at the array, not per cell): one of
  `INCOMPLETE_QUALIFIERS` (BELOW_75_COMPLETE) on a top-level or group array is stated at the grain `qualifier` (`private`
  for a private visibility), as a coordinate's is (`census::stated`). Counted revisions keep their counts (none holds one).
- **Unchanged, now named:** NO_QUALIFYING_COHORT stays UNDEFINED ON THE DAY (C-108) whichever role states it.
  SPLIT_UNTRANSLATABLE and ROOT_UNTRANSLATABLE (E58a's NONE-plan reasons; D-162a, D-581) stay ABSENT: a change of
  instrument the engine reads from the day's chain against the claim's ledger, with no dated outside table of which
  adjustments have no image (6.0 (d)); never stated on a real day. X2's INSUFFICIENT_ELIGIBLE on a FIELD context's
  reference dates (engine D-653) is ABSENT, as the NO_PRIOR_HISTORY it replaces was: the members' levels are withheld, an
  input missing, as the context itself states (D-509; production's FIELD-SYNC01/FDSYNC01 contexts state it on 54 sparse
  days 2024-09-04..2026-02-19, read-only 2026-12-02).
- **X46, checked, no change needed:** `detail=coordinates` serves the coordinates view the engine's bundle carries,
  stored verbatim (`publish::check_slot`, jsonb) and served as stored (`reader.rs`;
  `reader_api::the_engines_coordinates_view_is_stored_and_served_as_published` on the real AAPL bundle). The engine's view
  carries both new qualifiers: a UACT role is copied whole, its 30-minute cells' `qualifiers: [LOWER_BOUND]` with it
  (`vyreon-coordinates` `project`, D-632); a FIELD array's `qualifiers` are copied onto its served role and its cells
  verbatim (`project_field`, eng-rel4 `vyreon-coordinates/src/lib.rs:262`). M0-FIELD-ANALYTICS's groups are not served
  (Reader::Other). Untested until a real day: no stored body of eng-rel4 has either.

## C-172 — A release lets the running nightly publish (fix list X18; 2026-12-02)
*State: BUILT (core 21c8b17 release.sh, e82ac21 test `drain::a_release_lets_the_running_nightly_publish` on the real case);
the wait itself untested until a release meets a running nightly.*
Verified first: C-077's drain covers a nightly's day block. The nightly is core's own priority-1 DAY_BLOCK (C-051) run by
the `day-block-daily` ScaledJob (rollout gradual: an apply deletes no running Job); the hand-over's drain takes any live
DAY_BLOCK of the old build that is not compare-only where the successor reads its days (`core.reads_days_of`), with no
priority filter; release.sh's steps 9/12 keep a draining pod's Job by its worker name. The 2026-11-23 nightly (job 20563,
7 h lost on 2026-11-24 21:02 UTC, before C-077) would have drained: `reads_days_of(1ae946f7, 5f637983)` is true, as for
every one of the 20 hand-overs on record (read-only 2026-12-02). What C-077 does not cover: the nightly's tape capture
(13 GB a tape, a re-download Intrinio asked us to stop), its history pass, and a day block whose days the successor does
not read; a hand-over stops them. **Now:** release.sh step 5, with the queue paused (nothing of the nightly starts
meanwhile; what has not started is handed over whole), first waits each minute while a live lease of the old build's
priority-1 jobs is one the hand-over would stop (`nightly_stopped`, the drain's rule in SQL), up to
VYREON_NIGHTLY_WAIT_MINUTES (360, the drain's bound); past it the release stops with the queue paused (resume `--from 5`).
The test runs release.sh's own query against the real schema: the nightly queued by `daily::queue_due` for 2026-11-23,
its tape lease named (waited for), its day block not (drained), published under the withdrawn build, its pass run by
the successor.

## C-173 — An operator's seeding lease keeps a home's provider captures (fix list X29; 2026-12-02)
*State: BUILT (core 9940499; migration 0093); tested on a scratch core with the real bucket and the droplet's retained
captures (below); production seeded by nobody yet (the command below is the owner's or the coordinator's to run).*
`vyreon-inputs keep FIRST LAST` (engine D-690) offers a home's held chains and quote files to core under a lease; C-160
allowed only a lease of a run that fills inputs (DAY_BLOCK, REFCHECK, REPUBLISH), which an operator seeding core does not
hold. A job kind of its own, SEED: `vyreon-core captures seed <profile> <build> <who> [hours]` opens one LEASED (6 h, at
most 24; the token alone on stdout, a credential), `captures seed-end <job>` closes it and says what it kept. It has no
next session, so it is never queued, claimed, scaled, counted by KEDA, or handed over; an expired lease leaves it DONE
(`work::requeue`). `provider_capture::may` admits it for the members of its profile. No engine change was needed for the
route (the keep reads the lease from VYREON_KEPT_LEASE).
- **Tested (2026-12-02):** a scratch core on the laptop (migrations to 0094) with the real bucket `vyreon-data`; on the
  droplet the s5c build's `vyreon-inputs keep` over a scratch home of symlinks to the retained home's XLB and SPY option
  directories, reaching core through `ssh -R`. XLB 2025-01-22..01-28: 5 chains and 5 quote files kept in 2.7 s, each chain
  with its 6 delivered expiries (C-174); then 2026-11-20..11-30 for XLB and SPY: 12 and 12 in 2.9 s (SPY's chain 1.0 MB
  packed from 9.4 MB, its quotes 0.40 MB from 1.4 MB). `seed-end`: 17 chains (6.5 MB) and 17 quote files (2.5 MB) kept
  under the job; a keep after it is refused ("the lease is gone"). The 34 objects stay in the bucket under
  `provider/intrinio/` (real provider data, content-addressed: a production seed of the same chains writes the same keys).
- **The whole retained home** (`/srv/vyreon-home/h5-acq`, read-only 2026-12-02): 64 assets x 378 sessions
  (2025-01-22..2026-11-30), 24,192 chains and 24,192 quote files. Raw per session 87-126 MB of chain pages and 12-18 MB of
  quotes (2025-01-22, 2025-09-23, 2026-11-30); packed about 9-10x and 3.5x: about 15 MB a session, **about 5.8 GB in the
  bucket** (45 GB read from the droplet's disk). At the measured 8 objects a second, **about 1.7 hours** for the 48,384
  objects (an estimate: the sample was 34 objects; core's answers through a port-forward and tunnel, not measured whole).
- **The command (the operator's, after the release that carries 0093/0094 and an engine with D-720):** on the laptop,
  `kubectl -n vyreon port-forward svc/vyreon-core 18080:8080`; the token `kubectl -n vyreon exec -c core deploy/vyreon-core
  -- vyreon-core captures seed FREE_REPORT_64 <released build> droplet-seed 6 > <file, mode 600>` (the job's number on
  stderr), copied to the droplet; a home of symlinks (`/root/seed-home/h5-acq/<asset>/options ->
  /srv/vyreon-home/h5-acq/<asset>/options` for the 64, so the keep's log goes there, not into the retained home); then
  `ssh -R 18080:127.0.0.1:18080 vyreon-engine 'VYREON_CORE_URL=http://127.0.0.1:18080
  VYREON_KEPT_LEASE=$(tr -d "\n" < <file>) <the release's vyreon-inputs> keep --home /root/seed-home 2025-01-22
  2026-11-30'`; then `vyreon-core captures seed-end <job>` and the token file deleted. Run again, it offers what is kept
  already for nothing ("kept already").

## C-174 — M0-IV-CHANGE's newly listed expiries are NOT APPLICABLE by the provider's record of listed expiries (fix list X19; engine D-720; 2026-12-02)
*State: BUILT (core e0bc143, migration 0094; engine s5c b510213d); tested on the real case (core 9f334f7,
`stream_census::an_expiry_first_listed_after_the_reference_is_not_applicable`); not verified on a real day.*
M0-IV-CHANGE states NO_PRIOR_HISTORY on an axis whose expiry T-5's admitted chain did not list; core counted every such
axis ABSENT (C-150) for want of a dated record of listings, and on every day with a newly listed weekly that is most of
the options assets (SPY 2026-11-30: 112 pieces on 8 expiries; AAPL 56 on 4). The dated record is the provider's own,
kept by core: each kept option chain (C-160) now states the native expiries the provider delivered in it (engine D-720:
the admission's `delivered_native_expiries`; `core.provider_capture.expiries`, set from an offer of the same bytes for a
chain kept before). At count time (`stream_census::listed_by_reference`) an M0-IV-CHANGE reading's NO_PRIOR_HISTORY on an
expiry no kept chain of the asset lists on or before T-5 (five calendar sessions back), with T-5's own chain kept with its
expiries, is stated at the grain `axis_expiry` (NOT APPLICABLE: first listed after T-5, no change from T-5 exists). A
listed expiry T-5's chain dropped (an earlier chain lists it) and a reading without T-5's record stay ABSENT. The record
is the provider's chains across sessions, not the day's computation (as `core.option_listing`, C-057). The test reads
production's SPY 2026-11-30 stream with the droplet's retained SPY chains (2025-01-22..2026-11-30): 2026-12-07 first
listed 11-23, 2027-01-08 11-25, 2027-05-28 and 2028-03-17 11-30, all after T-5 (11-20): 96 pieces NOT APPLICABLE (16 more
private), ABSENT again with T-5's chain removed. Revisions counted before keep their counts.

## C-180 — The listing-transfer census: ARKK is Network B's only transfer since 2023-05; PLTR and WMT moved from NYSE to Nasdaq (fix list X53; C-170; stream S8; 2026-12-02)
*State: SETTLED, PROVEN on production's tape caches (read-only). Nothing to build for the reader; recording PLTR's and WMT's
transfers in `listings.json` as dated facts is proposed as a new line.*
Read: every `VYREON-REPLAY-CONSOLIDATED@14` cache in `core.tape_cache` (55,998 rows, 2023-05-24..2026-11-27; 128 absent: all 64
members on 2025-01-10 and 2025-01-13, Network A's HTTP 500; 10 two-tape sessions with no listing counts), each body's
`listing_market_center`, `listing_market_stated`, `listing_market_basis` and `listing_corrected_close_senders` (engine
`h3-replay/src/session.rs` `resolve_listing`). Network B has 40 members. On none did two markets send a `9` on one session,
and none had a `9` from a market that does not list it. The 38 NYSE Arca members' basis-1 sender is Arca (P) on every
session that names one (803 to 865 sessions each; the gaps are days without a `9` market-wide, 2023-10-26, 2024-09-12,
2025-08-12, 2026-01-02, and scattered single days). INDA (Cboe BZX) has only BZX's `9` (from 2025-09-08) and BZX's opening
auctions. ARKK: Arca's `9` to 2025-03-28 (last), BZX by its own opening auction from 2025-03-31 and BZX's `9` from 2025-09-04:
the transfer C-170 records, and the only one on Network B. Off Network B the tape itself changed twice: PLTR from Network A
(NYSE `9`, last 2024-11-25) to the UTP tape from 2024-11-26, WMT likewise (last NYSE 2025-12-08, UTP from 2025-12-09). On
Network A and the UTP tape the plan names the listing market by the tape the session is on (D-412), so the reader needs no
record for them (HYPOTHESIS: read from `resolve_listing`, not tested on those sessions). The public dates of both moves to
Nasdaq match from memory (not re-read). No BZX `9` reached the caches before September 2025 and no Arca `9` before 2023-09:
a transfer then would show only as one market's `9` stopping and another's opening auctions starting, and no Arca member's
`9` stopped.

## C-181 — The rulings census applied: the engineering rulings recorded, the standards checked, the unsure settled (fix list W3; `~/claude-artifacts/rulings-census-2026-11-26.md`; stream S8; 2026-12-02)
*State: RECORDED. The intent items are in PRODUCT_INTENT (both copies, engine `s8`); the change-control items are engine D-740;
the MILESTONES section "Standing owner rulings" is cut to the KEEP rows and pointers by the coordinator (it is his file).*
The census split the 71 standing rulings of core MILESTONES (2026-11-26). The owner's five decisions were applied then
(8d0b685: #35, #6 "without asking", #41, #40 retired; #43 one audit per release; #58 recompute only where values change).
**Already recorded elsewhere (the MILESTONES copy goes):** #3 C-078, #10 C-060, #45 and #46 D-396/D-397, #47 D-397, #50 D-305,
#51 D-105, #59 C-054/C-058/C-059 (then C-119), #60 C-052, #69 C-073, #61 C-043. **Recorded here (each the owner's, dated in
MILESTONES; state as given):**
1. #16 (2026-11-16) No per-rule counters: the census reads outputs (the tallies), not rule-by-rule tracking. Built (the census).
2. #18 (2026-11-21) Reporter is a job core runs on its node, started when the week is published and checked, reading core's
   API inside the cluster. Decided, not built (Reporter is phase 2).
3. #19 (2026-11-17/21) Core pushes pages to the web and the paid issue to beehiiv; the web only receives and serves, holds no
   credential into core and never calls in ("the public web is the attack surface"). Reason: least privilege (Saltzer and
   Schroeder, "The Protection of Information in Computer Systems", design principle (f), read 2026-12-02 on the authors' MIT
   copy; the journal, Proc. IEEE 63(9), 1975, from memory). Decided, not built.
4. #21 (2026-11-21) End state, amending C-002: two permanent machines, core (always-on node: database, core service,
   scheduling, archive, Reporter) and web (serves what core pushes); workers on demand; the `vyreon-engine` droplet retires once
   daily runs are live on the cluster, its perishable captures archived through core and its database carried in. Decided.
5. #25 A publish-time number check in Reporter (every number in an issue equals the served value it cites): Reporter's
   control implementing priority 1 for the issue. Decided, not built (Reporter).
6. #30 CI as the home for agentic loops once there is revenue (agent loops cost API billing). Decided, deferred by its own
   condition.
7. #36 Optimization passes repeat while the measured gain pays for the effort ("reality judges"). Settled (was UNSURE on
   timing): a speed-only change moves no value but is code, so during production it ships only as an operations fix through
   the canary gate (AGENTS "Running the build"); otherwise it waits for the next fix pass.
8. #42 "At most three agents at once on the laptop" was a working practice (ms1121 L222), not the owner's number: its basis
   is the laptop's memory (11 GB shared with the owner's sessions; parallel work sized by resident memory, about 5-6 GB in all,
   after the B0 OOM of 2026-10-24). Settled: a memory budget, not an agent count.
9. #44 A finding claiming a wrong number gets its occurrence count in the published database before it can justify a
   hand-over: now in `tools/audit/README.md` step 2 (this commit); the README's 2026-11-15 cut line marked superseded.
10. #56 EVC01's "20-sample minimum" (MIN_PRIORS 20) is retired by D-572 (q90 from one prior, its count beside it); 189 of 252
   is only BELOW_75_COMPLETE's boundary. Settled (was UNSURE).
11. #57 "The 80% coverage target is a goal, not a rule" (2026-11-14) is superseded for phase 1 by the owner's 95% gate
   (2026-11-29, PRODUCT_INTENT "Continuous by construction"): no PRODUCT_INTENT change.
12. #58 settled by the owner (2026-11-26); core's implementation recorded on C-079 (fix list C4).
13. #67 (2026-11-25) Amends C-050: Discord posts in plain language, no job, lease, build or decision codes; the red circle only
   when the owner is needed. Built (d202eca, 2148bd0, f75d829).
**Standards (#34, #39, #48, #49, #52, #55, #62, #68), checked 2026-12-02:** #39 and #62: Google, *Site Reliability
Engineering* (2016), ch. 15 "Postmortem Culture: Learning from Failure" and ch. 6 "Monitoring Distributed Systems" ("Every
page should be actionable."), read on sre.google. #49: BLS, CPI Questions and Answers: CPI-U and CPI-W "are final when
issued" (read on bls.gov). #34: Fowler (with Kent Beck), *Refactoring*, 2nd ed., 2018: the book read on martinfowler.com; the
"Two Hats" section's place in chapter 2 NOT re-read (cite the book, not the chapter). IEEE 1028-2008 is "IEEE Standard for
Software Reviews and Audits" (inactive-reserved since 2019-11-07; read on standards.ieee.org): it defines review types, not a
cadence, so #43 stays the owner's. #48 (D-390), #52 (D-412), #55 (D-404) and #68 (D-461) keep their homes and citations.
**Unsure, settled:** #6 and #35 by the owner (8d0b685); #36, #42, #56 above; #58 by the owner; #23's legal part (whether price
and refund terms must be shown before a subscription: ROSCA, 15 U.S.C. §8403, or Alberta law; from memory) is not settled
by any rule here: a question for the owner (a lawyer's check before the explainer takes payment).

## C-182 — The droplet's continuity capture of 2026-11-30's daily bars: the disk event's reserve, not a capture fault (fix list X7; stream S8; 2026-12-02)
*State: CAUSE PROVEN (read-only on the droplet); nothing to build in code. Verified when the droplet's next capture run (12:00 UTC,
2026-12-02, disk at 64%) re-captures 2026-11-30's daily bars; not seen yet when this was written (09:50 UTC).*
The droplet's `vyreon-capture` run of 2026-12-01 12:00 UTC captured 2026-11-30's daily bars for all 64 (each batch exit 0, e.g.
SPY's `h5-acq/SPY/daily/2026-11-30`, two pages, `terminal_complete`); the planner then schedules each date's daily re-capture
(`vyreon-inputs` "daily re-capture"), so "still missing" lists them until the re-capture lands. The re-captures of the
2026-12-02 02:00 UTC run (attempts r1-r3, all 64) failed `daily transport:Capacity`. In the droplet's engine (3dcb790a)
`Capacity` on a first page of 782 bytes can only be `transport.rs` `disk_admit`, which refuses a write unless the volume keeps
max(5 GiB, a fifth of its capacity) free (about 62 GB of the 309 GB root disk). The disk was full: `journalctl` shows
rsyslogd's "No space left on device" at 2026-12-02 01:12:39 UTC (the fix-pass streams' builds on the shared droplet, the
event the stream brief names). The logs of 2026-11-30 and 2026-12-01 hold no `Capacity`. So the failures are that event's,
not a provider or capture fault (the line's "not caused by the disk event" does not hold). Now 113 GB free. Two consequences,
proposed as lines: builds on the shared droplet keep its root disk under 80% (the capture's own reserve), and the droplet's
health check alerts on a capture `Capacity` failure or a root disk above 80% (an observability gap: only the coordinator saw it).

## C-190 — CDD-FND01's quarterly-only pieces go by the filer's dated regime, not by the sensor (fix list X64; X5; census 6.0 (d), (f); stream S12; 2026-12-02)
*State: BUILT (code and test on `s12-core`; migration 0096); not verified on a real day's count (the next count of a published day).*
FND01 states each base's `sequential_difference` NOT_APPLICABLE when it reads the filer as annual-only from the day's own
filings (engine `h5-company/src/science/fnd.rs`, `ctx.sel.annual_filer`), and `NOT_APPLICABLE_FACTS`' CDD-FND01 row made every
FND01 NOT_APPLICABLE outside the count, on any filer and day, so the dated regime never decided it (X5). Now the count states
that piece at the grain `regime_10q` (`coverage::REGIME_QUARTERLY`; told apart from the banking template's NOT_APPLICABLE bases,
whose sequential difference carries no comparison, by its comparison's reason NOT_APPLICABLE), and the scorecard classes it NOT
APPLICABLE on a day of a 20-F span in `FILING_REGIMES` and ABSENT elsewhere, as the release anchors (C-129). The FND01 row of
`NOT_APPLICABLE_FACTS` keeps the template's bases. **The 20-F spans are extended back** to 2022-05-27 (the store's first
session): Intrinio's filings list, read 2026-12-02 for 2021-01-01..2024-07-08, has only 20-Fs for BABA (2021-07-27, 2022-07-26,
2023-07-21, 2024-05-23) and TSM (2021-04-16, 2022-04-14, 2023-04-20, 2024-04-18), no 10-K or 10-Q; without it, production's
pieces before 2024-07-09 (130 sessions each from 2022-06-06) would have turned ABSENT. This also makes CAPVAL01's float, the
8-K anchor and the insider pieces of BABA and TSM NOT APPLICABLE before 2024-07-09, by the same fact. **What moves:** nothing
on the stored counts (migration 0096 is additive; every such piece on production is BABA's or TSM's, 20-F on every stored
session); for pre-2024-07-09 days, BABA's and TSM's CAPVAL01 float, 8-K anchor and insider pieces go ABSENT to NOT APPLICABLE
on the next count. **Test:** `coverage::a_20f_filers_quarterly_pieces_are_not_applicable_by_its_regime` (BABA's published FND01
of 2026-11-30, revision 466, frozen read-only; Spaces fixture `company-fnd01-BABA-2026-11-30-published.json`). A 10-K filer
stating the piece (ABSENT) has no real case.

## C-191 — PLTR's and WMT's NYSE-to-Nasdaq transfers recorded in the listing record (fix list X65; C-180, C-170; stream S12; 2026-12-02)
*State: BUILT (`crates/core-api/data/listings.json`; test `listings::the_committed_record_states_each_transfer`). No published value moves.*
`listings.json` names PLTR (XNYS 2020-09-30..2024-11-25, XNAS from 2024-11-26) and WMT (XNYS 1972-08-25..2025-12-08, XNAS from
2025-12-09), each from its first session on Intrinio's security record (read 2026-12-02, which states XNAS for both today) and
dated by production's tape caches (C-180: NYSE's `9` on Network A to the last date, the UTP tape from the next). The engine reads
a recorded span before the provider's page (D-700, `h3-replay` `listing_exchange_mic`), but every reader of it passes the MIC
through `conditions::listing_market`, which names Network A's and the UTP tape's listing market by the tape and reads the MIC
only on Network B (read on eng-rel4 54329fe7): so a cache's `listing_market_stated` and every derived value are unchanged, and
no cache is re-derived. The record states the facts where the provider's page now restates XNAS for every past session.

## C-192 — The OCC comparison is a by-hand check beside the product, outside the single-provider pipeline (fix list X66; C8a, P-05, P-12; stream S12; 2026-12-02)
*State: RECORDED (`tools/external/README.md` "OCC cleared volume", `occ.py`'s docstring). Nothing to build.*
Every product input comes from Intrinio (the owner's single-provider rule), so OCC's Volume Query is never a pipeline source.
`occ.py` is a verification against an independent record (PRODUCT_INTENT priority 1: "verification against independent
references happens beside the product and is reported"): run by hand on chosen days, never scheduled by core, never run by a
job or a release step, its verdict never feeding, gating or withholding a value. Its README called `pass` "the gate"; that word
goes: `pass` and `pass_all_roots` are reported verdicts. Rule 3's "our volume omits adjusted roots; a fix in progress" is brought
to the engine's D-362/D-390 (adjusted roots counted, FLEX never reaching the engine); the bands are unchanged. Running it by hand
is by design, not a missing automation (AGENTS "a step done by hand a second time"): a scheduled check would bring a second
provider into core's machinery. PROVIDER_FAULTS P-05 and P-12 already say "run by hand today" (C8a, core c82b676).

## C-193 — C-075's hold of a day the engine's input plan refused, and C-116's retry of it, retired (fix list X75; engine D-670; stream S12; 2026-12-02)
*State: BUILT (`s12-core`; migration 0097). Ships with the engine release that carries D-670 (eng-rel4 from S4); not before it.*
Engine D-670: no input refuses a day; the day publishes with the readers of what it lacks withheld (ENGINE_FAULT or
PROVIDER_INPUT_MISSING), and the worker's stop message "refused by the input plan" is gone (eng-rel4 54329fe7: no emitter).
So core's machinery for it is never reached and is deleted: `work::fail`'s call of `refused` and the function,
`refusal_inputs`, `PLAN_REFUSED`; the watch's DAY_REFUSED part (`refused_days`) and failed_jobs' exclusion of a held refused
day; `departure::retry_refused` with `REFUSAL_RETRY_HOURS` and its tick part; the exclusions of a refusal's lease from the
deaths post (`deaths::pending`) and from the stop rule's failed days (`stoprule`); the progress post's wording of the notice;
and the two `plain` assertions on that notice's text (the tests die with their reason). Migration 0097 drops `core.day_refusal`
and `core.refusal_retry`, both empty on production (read-only 2026-12-02: no day ever held or retried; it refuses to drop a
table holding rows). The DAY_REFUSED kind stays allowed in `core.problem`'s check (no row has it; restating the list is not
worth a lock). **Between core's deploy and the engine's release** (if core went first) an old engine's refused day would be
retried to its last attempt and said as JOB_FAILED, as any failed day: the release order keeps them together. Untested: no
path is left to test; the evidence test `job_evidence::each_attempt_leaves_its_evidence_once_and_it_is_read_back_whole`
keeps its real 2024-07-16 refusal account as the evidence it stores.

## C-194 — The droplet's disk and capture alert (fix list X54; C-182; stream S12; 2026-12-02)
*State: BUILT (`deploy/droplet/health-alert.sh`, its systemd service and timer, `install-health-alert.sh`); NOT INSTALLED: adding a
timer to the droplet is the owner's step (AGENTS: ask before persistent system changes on the droplet). Its Capacity branch
checked on the real 2026-12-02 capture log; its disk branch untested until a real disk passes 80%.*
C-182 found the 2026-12-02 02:00 UTC continuity capture failing every daily re-capture `transport:Capacity` because the
fix-pass builds filled the droplet's root disk, and nothing said so (the droplet's notices are muted since 2026-11-17 and its
`vyreon-health` timer is disabled; core cannot see the droplet). Core's watch cannot reach it, so the alert lives on the
droplet as a script in core's repo, run every 15 minutes by its own timer: a filesystem of the capture (root, VYREON_HOME's,
the volume) above 80% used is said once on the alert channel and its recovery once on the info channel (80%: the engine's
transport refuses a write unless max(5 GiB, a fifth of the disk) is free, `transport.rs` `disk_admit`, so 80% is where the
next capture fails); every capture log line `transport:Capacity` not said before is said, counted, with the first. It
reads only; it frees nothing. **Checked** on the droplet from a scratch copy with `VYREON_NOTIFY_DRY` (nothing under /opt or
systemd touched): on the real log of 2026-12-02 it says "193 capture(s) failed for lack of disk space ... First: daily
2026-11-30 SPY" once, and nothing on the second run; the root disk at 65% says nothing. **To install (the owner):** from a
checkout, `scp -r deploy/droplet vyreon-engine:/root/droplet-install && ssh vyreon-engine 'bash
/root/droplet-install/install-health-alert.sh'`; its first run says the Capacity failures still in yesterday's and
today's logs. Its notices are not muted (no drop-in): it is the alert C-182 asked for. It retires with the droplet (C-181 #21).

## C-195 — remote-cargo seeds a new worktree's tree on the build host and makes no empty target dir (fix list X74; stream S12; 2026-12-02)
*State: BUILT (`tools/dev/remote-cargo`); checked on a real first sync.* A worktree new to the build host was sent whole
over ssh (S3 and S4: over an hour at about 1 MB a minute). Now, when `/root/build/<name>` does not exist, the host copies its
newest tree of the same repository first (each tree's marker `.remote-cargo-root` holds the repository's root commit; a tree
from before the marker is matched by an identical workspace `Cargo.toml`), and the rsync then sends only what differs; the
removal pass leaves the marker. `mkdir` of `/root/build/target-<name>` is gone (cargo makes its target dir when it
builds); `/root/build/env-<name>`
may set `CARGO_TARGET_DIR` for one target per stream (the brief). **Checked:** the engine worktree `s12` (1.2 GB tree on the
host), first sync seeded from `/root/build/s7a`: 20 s to cargo's answer, and no `target-s12` made.

## C-196 — Core serves the previous reading's CPI and FEDFUNDS labels in the macro context (fix list X70; C-107; engine D-772; stream S12; 2026-12-02)
*State: BUILT (`core_db::macro_context::previous`; test `macro_context::the_previous_reading_is_the_latest_published_one_that_states_its_year`
on the real eng-s8 and first-build bodies); the engine's half is D-772. Not verified on a real day (no real relabel).*
Engine D-660 marks a CPIAUCNS or FEDFUNDS label other than the governed one BREAK_IN_SERIES, but without the previous
reading's label it marked every reading under the other label, not the first only (a break is where the record changes).
`GET /worker/v1/macro/{session}/previous` now also answers `previous_units`: for each of CPIAUCNS and FEDFUNDS, the published
`<S>.native_unit` of the latest published CDD-MACRO01 reading before the session that states one (one body per day, newest
first, as for INDPRO's year; a body from before D-573 counts, since its labels are published). A series no published reading
states is left out, and the engine then judges against the governed label as before. Read-only; core alters nothing.

## C-205 — The census classes INSUFFICIENT_ELIGIBLE and DEGENERATE_INPUT per piece: only an arithmetically undefined result is UNDEFINED ON THE DAY (fix list B5; stream S7a; 2026-12-02)
*State: BUILT (`coverage::UNDEFINED_ROLES`, `census::stated` grain `undefined`, migration 0095; test
`too_few_eligible_references_stay_absent_beside_the_undefined_roles` on a real body of the kind kept ABSENT). The UNDEFINED
kind is untested until a real day: no body in the store states a piece of the table (read-only 2026-12-02).*
Each engine site stating either reason was read on eng-rel4 54329fe7 (lens: "undefined" only where the arithmetic has no value
on the day's data; a count below a minimum because members were withheld is ABSENT). The engine codes are not split here
(other streams edit those crates); core classes them per piece, the mechanism of C-121's conditional roles: the tally names no
role, so the count states a piece of `UNDEFINED_ROLES` (the sensor, the piece id's suffix, the reason) at the grain `undefined`,
and the scorecard reads that grain UNDEFINED ON THE DAY; the same reason anywhere else stays ABSENT. The table (every row
DEGENERATE_INPUT):
1. PATH-L01, every piece: a log return, change or continuation of validated positive bars that is not finite
   (`h3-path/src/lib.rs:122`, `result.rs:705`).
2. PATH-L02, every piece: the log range ratio not finite (`h3-path/src/lib.rs:156`, `Cause::NonFinite`).
3. PATH-L03-L07, every piece: a five-session change of finite window metrics not finite (`h3-path/src/w21.rs:291`).
4. VS-P01, every piece: a log return or continuation of finite positive closes not finite (`h3-p01/src/lib.rs:439, 481`).
5. DLM-BETA `correlation_63`: a Pearson correlation whose asset returns have no variance (`h5-derived/src/technical.rs:231`).
6. DLM-BETA `correlation_1y`: a correlation of a series without variance over the pair's sessions (`technical.rs:884-888`, or
   FIELD-DEP01's own, row 7).
7. FIELD-DEP01, every piece: a pair's Pearson or Spearman on two or more common rows, one series constant (`h5-field/src/dep.rs:82`,
   `numerics.rs:156`).
8. FIELD-MHDEP01, every piece: a pair's Pearson or beta on two or more common returns over a variance zero to its resolution
   (`h5-field/src/intraday.rs:337`).
Rows 1-4 are the non-finite results C-120 already classes UNDEFINED under NUMERICAL_DOMAIN and NON_FINITE_RESULT; rows 5-8 a zero
variance, as FLAT_HISTORY and ZERO_BENCHMARK_VARIANCE. No INSUFFICIENT_ELIGIBLE is in the table: every site read states it for
too few eligible members, an absent endpoint, or an empty set whose cause the piece does not tell (C-206). Census numbers on the
store: none move (every counted piece stating either reason is ABSENT before and after; DEGENERATE_INPUT is stated only by E17's
DLM-VWAP and PCR-UPATH-I01, WITHHELD WITHOUT A GROUND, C-127). Migration 0095 may collide with another stream's at merge.

## C-206 — The sites whose INSUFFICIENT_ELIGIBLE or DEGENERATE_INPUT mixes "undefined" and "input missing" stay ABSENT; engine splits proposed (fix list B5; stream S7a; 2026-12-02)
*State: DECIDED (core keeps them ABSENT, built in C-205 by their absence from the table); the engine splits are proposed as new
fix-list lines, not built.*
Where one piece states one reason for both meanings, core cannot tell them apart from the piece, so it stays ABSENT. Read on
eng-rel4 54329fe7:
1. VS-O03 and VS-O06 `oi_marginal.*` (`h3-o03/src/lib.rs:177`, `production.rs:250`; `h3-o06/src/production_result.rs:105`): a
   population with no row of positive open interest: every row reporting 0 (a zero mass, undefined) or rows without a stated
   open interest or not admitted (absent). Split: ZERO_ELIGIBLE_OI_MASS where every admitted row of the population states 0.
2. VS-O01 `strike_gap.summary` (`h3-o01/src/lib.rs:236`): an expiry listing one strike (no consecutive pair) or one whose other
   strike's row was not admitted (D-601). Split: a code of its own for the one listed strike.
3. CDD-FND01 `yoy_difference.magnitude_percentile_all_prior_min12` (`h5-company/src/science/fnd.rs:2339`): no prior YoY pair in
   the series (absent or before data) or priors present on another basis or not available before the filing. Split:
   NO_PRIOR_HISTORY where nothing is considered; the rest named by its cause.
4. SAI-PD01 `z1`/`z5`/`z21` and `max_abs_z` DEGENERATE_INPUT (`h3-pd01/src/production.rs:163-165`): a MAD zero to resolution over
   two values or more (a flat history, undefined) or over the one value 125 withheld references left (below its own
   PD01_MINIMUM of 2). Split: INSUFFICIENT_ELIGIBLE under two eligible.
5. FIELD-SYNC01, FIELD-FDSYNC01, FIELD-RMT01 and FIELD-SUB01 DEGENERATE_INPUT (`h5-field/src/numerics.rs:285, 297, 349, 367, 409,
   419`, `sub.rs:206-327`, `rmt.rs:292, 320`): one kernel error covers a constant column, a tied eigenvalue or a zero-norm vector
   (undefined) and fewer than two rows or a complement under two members (too few). Split: the shortage under its own code.
6. FIELD-GRP01 `within_median`, `group.within_median` (`h5-field/src/dep.rs:310, 322-323, 361, 405-406`): a one-member group (no
   pair) or a group whose pairs were withheld.
7. DLM-BETA `beta_1y` DEGENERATE_INPUT (`h5-derived/src/technical.rs:884-888`): on a constant asset over the pair's sessions beta
   is cov/var(SPY) = 0, a value, as `beta_63` publishes it (`technical.rs:231`) and FIELD-MHDEP01's betas do; the engine
   withholds it only because it forms beta from the correlation. Not a split: an engine defect (publish cov/var).
8. SAI-G01's shares (E14, `h3-g01/src/result.rs:198-202, 340-424`), M0-PRINT-SIZE's summaries (`m0_print_present_result.rs:99`),
   SAI-EXQ01, M0 distribution, VS-L01, VS-O04, VS-V02 and VS-V03-CURRENT's fits (rows or quotes too few), every CAP126 or
   all-prior percentile (references withheld), VS-V03 five-session changes and FIELD level contexts (an endpoint or the
   members withheld), INT-ACT-TV15 (counts null in a bin; its undefined case is already ZERO_DENOMINATOR, D-586): ABSENT by the
   lens, no split needed.

## C-200 — The guard sweep reads the codes enums emit by name; fixtures.py skips tracked files (fix list X12, X21; stream S7a; 2026-12-02)
*State: BUILT (s7a-core 73fcee4, 21f65b8; engine s7a 0c254964 for the shared tool).* (1) X12: `checks/guards.py` sweeps,
beside the string literals, every SCREAMING_SNAKE variant of a production enum (Debug and serde write it as it stands)
and every variant of an enum serde renames SCREAMING_SNAKE_CASE: h5-company's `Reason::NOT_REPORTED_BY_FILER`, emitted as
`format!("{reason:?}")`, had been marked RETIRED. On eng-rel4 54329fe7 it adds 16 codes: the table classes
NOT_REPORTED_BY_FILER GROUND-ABSENT again; M0-IV-CHANGE's `WithholdReason` names (iv_change.rs; marked RETIRED, still
there) by the published reason `probe_iv_change_full.rs` maps them to (INCOMPATIBLE_METHOD/UNIT/REPRESENTATION
GROUND-OTHER-INSTRUMENT, INSUFFICIENT_SUPPORT GROUND-ABSENT, NONPOSITIVE_LOG_ENDPOINT GROUND-UNDEFINED, the two CHANGED_*
never constructed NOT-A-REASON); eight label enums NOT-A-REASON. Test: `checks/test_guards.py` (VYREON_ENGINE_TREE).
(2) X21: `tools/fixtures.py add` lists only the files git does not track (`git ls-files`); a top-level entry all of whose
files are tracked is no fixture. Test: `tools/test_fixtures.py` on core's two tracked scorecard projections.

## C-210 — A discovered root's terms kept and served; the discovery pass that seeds core before the build (fix list E28b-1; engine D-790; 2026-12-02)
*State: BUILT (s13-core, migration 0098); the round trip tested on the engine's real BABA2 report (`worker_api` test); the engine's
side tested on BABA 2025-06-12's real slices; the pass NOT RUN (the operator's, after the release that carries 0098 and
engine D-790).*
- **Kept and served.** A `root` discovery may state `shares` (above 0) and `cash` (0 or more), both or neither; no other kind
  states them (`discovered::parse` refuses the rest). `core.adjustment_discovered` and `core.adjustment_conflict` gain the
  two columns (0098: added, nothing rewritten; both tables empty on production, read-only 2026-12-02). A report of a root
  already kept without terms gives it the reported ones; with other terms it is a conflict, said by the watch
  (ADJUSTMENT_CONFLICT, C-123), the figure naming the terms. Every claim serves them in `adjustments_discovered`.
- **The pass (the operator's command, as C-173's seed):** a SEED lease (`vyreon-core captures seed <profile> <build> <who>
  [hours]`, the token in a mode-600 file), then on the droplet over a home of symlinks to the retained captures
  (`/root/seed-home/h5-acq/<asset>/{options,daily}` → `/srv/vyreon-home/h5-acq/<asset>/...`, and `security.json`), with core
  reached through `ssh -R` as in C-173: `VYREON_CORE_URL=... VYREON_KEPT_LEASE=$(tr -d "\n" < <file>) INTRINIO_API_KEY=...
  <the release's vyreon-inputs> discover --home /root/seed-home 2022-05-27 <today>` (`--dry-run` first: the report on
  stdout, nothing sent), then `captures seed-end <job>`. It lists every asset-session it could not read (no quote file held
  where the bar states a distribution or split, or core's ledger dates one): the retained home starts 2025-01-22, so the
  candidates before it (BABA1 2024-06-13 among them) need their captures first (bulk files: the coordinator's go).
- **The OCC ledger stays (owner, 2026-12-02):** `occ-adjustments.json` is neither deleted nor bypassed; its deliverables
  (EWJ, FXI, ARKK) are read as before, and its special figures are now recorded beside the surface's reading (engine D-790).

## C-211 — The census classes the engine's split codes (fix list X76; engine D-794; C-205, C-206; 2026-12-02)
*State: BUILT (s13-core); untested until a real day (no body in the store states a piece of it, read-only 2026-12-02).*
Engine D-794 states the shortage apart from the undefined result where C-206 found one code meaning both. ONE_LISTED_STRIKE
(VS-O01's gap summary of an expiry listing one strike) joins `UNDEFINED_ON_THE_DAY_REASONS`; ZERO_ELIGIBLE_OI_MASS was there.
`UNDEFINED_ROLES` gains DEGENERATE_INPUT at SAI-PD01 (a zero MAD over two references or more), FIELD-SYNC01, FIELD-FDSYNC01,
FIELD-RMT01 and FIELD-SUB01 (a constant column, a tied eigenvalue, a zero-norm vector, a non-finite result): their shortage
now states INSUFFICIENT_ELIGIBLE, ABSENT. CDD-FND01's and FIELD-GRP01's are absences under every code they state now (no row).
The guard census classes ONE_LISTED_STRIKE GROUND-UNDEFINED. A body published before engine D-794 stating DEGENERATE_INPUT
at those five sensors would now count UNDEFINED; none exists.
## C-215 — Core reads each member's listing exchange from the provider daily and says a disagreement with its listing record (fix list X52; C-170, C-180; stream S13; 2026-12-02)
*State: BUILT (core 35b3675, 857030e, ec60baf; migration 0099); tested on the real case (Intrinio's ARKK record of 2026-11-11,
ARCX, against the record's open span BATS); the daily read itself NOT VERIFIED ON A REAL DAY (it runs once core is released
with the key mounted).*
Intrinio restated ARKK's listing exchange for its whole history on 2026-11-24 (P-25) and only an agent looking noticed (AGENTS
"an observability gap becomes a notification"). Once a day (the first at start, so a release's record is compared at once)
core reads each member's security record (`GET /securities/{security id}`, the provider's id of today's record, so a reused
ticker is never read; `listing_exchange_mic`) and keeps the statement in `core.listing_reading` beside the open span of the
build's `listings.json` (`core_api::listings::Provider`, `core_db::listing`). The watch's part `listings` opens
LISTING_DISAGREES (alerts channel, the coordinator's, not "Needs you": the fix is a reviewed commit of evidence) for a member
whose newest statement differs from its open span, or, for a member the record does not name, from the first statement kept
(a transfer the record does not hold: the tape reader would read its re-captured sessions under the new exchange). It
resolves when they agree. A read that failed is kept with why; when every member's newest read failed the part fails
(WATCH_FAILING), so a missing or refused key is said. **The key:** core reads the workers' Intrinio key (`vyreon-worker`'s
`intrinio-key` item, mounted optional in `20-core.yaml`, read at each request, sent as a bearer header, never logged); unset
(`VYREON_CORE_INTRINIO_KEY_FILE`), nothing is read. This gives core's pod the provider key it did not hold (an access
change, no new key): the owner's to confirm at the release. **Budget:** 64 requests a day, one a second, outside the leases'
1,800 a minute (the provider's 2,000 leave 200 outside them, C-025). Verified by hand 2026-12-02 (3 requests): ARKK BATS,
PLTR XNAS, WMT XNAS by bearer header on today's records, agreeing with the record. Test
`listing_watch::a_statement_against_the_records_open_span_is_said`. Migration 0099 (numbered 0100 on its branch; renumbered at the merge into s13-core, after 0098).

## C-216 — Two images' published values compared: noise reported, every move tied to a decision (fix list X67; engine D-740; stream S13; 2026-12-02)
*State: BUILT (core 64f0f5e, cac84d1), tested on production's real TIP 2024-07-09 under two builds; the census's run on it is
the census's (plan 6.1, 6.5).*
**An image is an engine build** (`core.engine_build`, the worker image's binary identity; D-740's "an image's differences"),
and its published values on a day are its latest revision of each layer, PUBLISHED or SUPERSEDED, as the canary reads them
(C-110). `vyreon-core image-diff <profile> <a> <b> --decisions <engine docs/DECISIONS.md>... [--explain <file>] <day>...`
flattens each reading's body (and its product stream, event by event under its group's labels, read only when the events'
digests differ) into leaves by path and compares them: a number (JSON, or the engine's 16-hex-digit IEEE 754 bit pattern)
the same, float noise when |a − b| ≤ 1e-12·max(1, |a|, |b|) (D-740's "about 1e-12", absolute below 1; the largest reported),
else MOVED; a state, reason, flag, unit or date the same or CHANGED; ADDED or REMOVED. Provenance is not compared: digests
and ids, times of capture, and the method labels, which the line states once. A measurement with differences is tied to the
decisions its label change names (ids new in the method or science version; entries of the records naming the new method
version, or the part of a composite one that changed, exactly), else to the explanations file's entries (a value moved
because its inputs did, its method unchanged: `[{"measurement", "decision", "why"}]`, each decision checked to exist), else
UNEXPLAINED; the command fails while any is. On the test's real case (TIP 2024-07-09, 760a8760 -> 33eb278a, eng-s23's
records): 71 readings, 34 float-noise leaves (largest 3.7e-13, M0-GAMMA's stream), 9 measurements unexplained, among them
VS-Q01 (counts moved, label h2-q01-0.1.0 unchanged: tied by hand to D-575 in the test), M0-GAMMA (label unchanged),
DLM-BETA@2.2.0 and INT-ACT-TV15@6 (bumps no entry of that record names). Labels bumped without a decision naming them are
what the census will meet: a label bump should name its decision (proposed line).

## C-220 — The census's classes for the M0 solver's states and M0-IV-CHANGE's undefined logs (fix list X88; engine D-731 (b), D-756, D-759; stream S7b; 2026-12-02)
*State: BUILT (s7b-core 90f6d60), untested until a real day (production's tallies hold none of these reasons yet).*
NO_TIME_VALUE (an option price at or below its exercise value: no volatility maps to it) and ZERO_LOG_DENOMINATOR
(M0-IV-CHANGE's log ratio over a zero prior) are UNDEFINED ON THE DAY; M0-IV-CHANGE's LOG_OF_NON_POSITIVE and
ZERO_DENOMINATOR were already. OUTSIDE_SOLVER_DOMAIN (since D-756 only a volatility outside the solver's bracket [0.001, 5])
and NUMERICAL_NONCONVERGENCE (a volatility that exists, not settled) are the engine's own limits: the scorecard classes them
ENGINE FAULT (`coverage::ENGINE_LIMITED_REASONS`), while `watch::ENGINE_REASONS`, the run's faults the alerts count, is
unchanged. Both count against coverage either way; only the column changes.

## C-221 — The dead-code check and the release's last two settings (fix list N5b, N6, T4a; stream S7b; 2026-12-02)
*State: BUILT (s7b-core b565a66..512a9dd, 0638ebb); the engine and core lists empty on S7b's tips.*
`deploy/k8s/ops/checks/dead_code.py` lists every pub item no production code uses (by whole word, comments, strings and
test code aside: a crate's tests, a `#[cfg(test)]` item or module, a test-only feature, a crate other crates take only as a
dev-dependency) and every binary no production file names (production Rust, deploy/, tools/, and for the engine core's
tree, which runs its binaries; the build record's list of binaries is no caller). Its list is a lower bound (a name another
item shares is not listed). Kept items are named with their reason in `checks/dead-code-allow.txt`: the replay reader's
four (an edit re-captures every tape) and two numbers production's SQL states. release.sh runs it at step 1 beside the
real-data check and refuses a non-empty list; REFUSE_REPLACE=1 (no REPLACE tag left) and WARNINGS_ENGINE=0 (both
workspaces warning-free, all targets).

## C-222 — fixtures.py add keeps what is not on disk (fix list X86; stream S7b; 2026-12-02)
*State: BUILT (s7b-core b97ca8b, engine 3e50e8fe), test `test_add_on_an_unfetched_directory_keeps_every_entry` (core's own
manifest, unfetched).* `add` rewrote a directory's manifest from the files present, so run on an unfetched directory it
dropped every fixture not fetched (S12). A file the manifest names that is absent keeps its entry and its order; a fixture
is removed from a manifest by hand.

## C-223 — The census's explanations file (fix list X95; C-216, engine D-740, D-822; stream S7b; 2026-12-02)
*State: BUILT (`docs/image-diff-explanations.json`), used by `vyreon-core image-diff --explain` at the census.* The values
production's TIP 2024-07-09 showed moving under an unchanged label (VS-Q01, M0-GAMMA, DLM-IMPLIED-PROBABILITY: inputs
requoted under D-575's overlay rules) are tied there; the labels that moved without an entry naming them are tied by engine
D-822. A state file: the census adds what its own run meets.

## C-230 — The guard census's 16 refused rows re-judged on the merged S15 tip; an engine limitation on a published day is an alert (fix list X98, X99; engine D-841, D-850, D-855, D-856, D-858; stream S15; 2026-12-02)
*State: BUILT (s15-core; the sweep passes on engine s15: 0 refused); the watch part untested until a real day (no published
day carries an engine limitation).* Each row the sweep refused, re-read against the code as built and given its ground
(`checks/guard-census.tsv`, each note citing its sites): GAMMA_ZERO, GAMMA_UNDERFLOW (D-600: a share of 0 publishes; w/0
without a positive total) UNDEFINED; MULTI_TAPE (D-625: no path emits it) NOT-A-REASON; WITHHELD_WRONG_UNIT (D-660) MIXED;
WITHHELD_INVALID_START RETIRED (engine D-841 deleted its last literal); ENTERPRISE_VALUE_COMPONENT_NOT_ESTABLISHED (D-665)
MIXED; INSUFFICIENT_SURFACE_QUOTES, NO_SURFACE_FIT (D-613, D-753, D-754) UNDEFINED; SURFACE_STRADDLE_NOT_PRICED (D-752)
MIXED; CHANGED_RECONSTRUCTION_SUPPORT (D-604, D-605) UNDEFINED; LOW_VOLUME_UNDER_100_CONTRACTS (D-850: vyreon-api ranks the
split as measured) NOT-A-REASON; SPLIT_UNTRANSLATABLE MIXED and ROOT_UNTRANSLATABLE ABSENT (D-795, D-821, D-855, D-856);
NO_GOVERNED_COHORT_CERTIFICATE OTHER-INSTRUMENT (an adjustment without an image); NO_GOVERNED_EXECUTION_SCOPE_CERTIFICATE,
NO_EXECUTION_SCOPE MIXED (their parent's); TODAY_WITHHELD RETIRED (D-854). New row: TWO_ADJUSTMENTS_NOT_TRANSLATED,
ENGINE-FAULT (engine D-858, the coordinator's ruling: two adjustments in one ACT01 window do not compose into the view's
one translation, and the engine does not yet carry a cohort through a list of images). Core classes it with the engine's
limits (`coverage::ENGINE_LIMITATION_REASONS`, inside `ENGINE_LIMITED_REASONS`), and the watch's `engine limits` part
posts each published day whose counted withholdings carry one (`ENGINE_LIMIT_PUBLISHED`, alert channel; migration 0100),
so the engine is changed when a real case appears (AGENTS.md: an observability gap becomes a notification). Also: the
census rows INCOMPATIBLE_METHOD, INCOMPATIBLE_UNIT, HISTORY_OF_ANOTHER_METHOD_VERSION restated for engine D-842; SENSORS'
labels and closed open points (D-840, D-842..D-845, D-851, D-853, D-854); the image-diff explanations name D-856 for the
ACT01 family's NONE reasons on AVGO 2024-07-15 and XLB, XLE, XLK, XLU, XLY 2025-12-05.

## C-231 — Outputs moved under an unchanged label since eng-rel3 tied; the census's MULTI_TAPE row re-traced; P-11's interval evidence (fix list X113, X114, X117; engine D-860, D-863, D-864; stream S16; 2026-12-02)
*State: RECORDED (`docs/image-diff-explanations.json`, `checks/guard-census.tsv`, `PROVIDER_FAULTS.md` P-11); the explanations
are checked by `vyreon-core image-diff --explain` at the census (no eng-rel4 build has published a day yet).* X114: of
production's 94 measurements (eng-rel3, engine 33eb278a, 2026-12-01), 22 keep their label on eng-rel4; the 29 entries added
tie each one whose published output can move to the decision that moves it (engine D-864 lists them: the surface's
H5-SURFACE@30 decisions for DLM-IV30, DLM-IV-CONTEXT, VS-V03-CURRENT; D-708 for DLM-HV-CONTEXT; D-612's overlay rules for the
chain-reading DLM records and VS-Q01, Q02, Q03, Q05; D-625 and D-701 for PCR-UQTR-I01; D-649 and D-707 for a day one record
fails; D-611 and D-702, own-method changes their records kept the label for). X113: the census row MULTI_TAPE states the
traced path (the build served the first build's 10 @14 MULTI_TAPE caches withheld; engine D-860 refuses them at unpack so
the session is captured again). X117: P-11 now names the option interval API (AVGO 2024-07-15, XLE 2025-12-05: the
ex-date's contracts under the same labels as EOD, none under their OCC codes; engine D-863).


## C-236 — The census's and coverage's classes of LOW_VEGA, SMILE_SLOPE_NOT_A_PROBABILITY and CHARM_NOT_RESOLVED against the engine (fix list X120; engine D-606, D-739, D-651; stream S17; 2026-12-02)
*State: BUILT (branch s17-core); untested until a real day (no published body of eng-rel4 states LOW_VEGA as a role's reason
or SMILE_SLOPE_NOT_A_PROBABILITY; CHARM_NOT_RESOLVED is stated by nothing).* Each verified in the engine's code first.
(1) LOW_VEGA: since engine D-606 a σ the price does not resolve at the lattice's resolution is withheld LOW_VEGA, undefined on
the day by D-580's policy (`h3-m0-analytics/src/trace.rs`, `h3-m0-gamma/src/store/projection.rs`); the census read it as a
qualifier (NOT-A-REASON). Now GROUND-UNDEFINED and in `UNDEFINED_ON_THE_DAY_REASONS`. (2) SMILE_SLOPE_NOT_A_PROBABILITY:
engine D-739 settles it as the engine's fitted smile failing the definition (engine-limited), not undefined on the day's
quotes; core had it UNDEFINED ON THE DAY (C-171). Now in `ENGINE_LIMITATION_REASONS` (so `ENGINE_LIMITED_REASONS`, the
ENGINE FAULT column) and the watch's `ENGINE_LIMIT_PUBLISHED` alert posts any published day carrying it, which is when
D-739's rework is due; census ENGINE-FAULT. (3) CHARM_NOT_RESOLVED: engine D-651 (E54.26) replaced it with charm's partial sum
and its count; no path states it (one comment): census RETIRED.
Also (fix list X125, X128; engine D-871, D-872, D-878): the census notes of PROVIDER_STRIKE_LABELS (per file's gap cell),
INCOMPATIBLE_COMMON_SUPPORT (M0-GAMMA-CHANGE's method break named apart) and CARRY_NOT_IDENTIFIED (the day without an
identified financing spread) restated; classes unchanged.
