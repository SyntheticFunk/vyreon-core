# Plan amendments (moved from docs/MILESTONES.md on 2026-11-30, line 5.14; append-only record)

The only way a line of the plan of record changes: an entry here, newest last, and the line edited in place in
`docs/MILESTONES.md`. Read by id or date; not read whole at resume. Before the move: tag `milestones-2026-11-30`.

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
- 2026-11-30 small hours: 5.14 done by the coordinator: tag `milestones-2026-11-30`; this log moved here and the
  first-build record to `docs/history/first-build-2026-11.md` (f83ee55, moves only; every plan line id and text line
  preserved, checked by script); pointers and the AGENTS.md rule in bc9a44e. The 400-line budget was the coordinator's
  estimate and wrong (the plan lines alone are about 860): the file is now 1,292 lines, about 121 KB (from 2,341 and
  233 KB); it shrinks further as VERIFIED lines close to one sentence pointing at their evidence.
- 2026-11-30 small hours: 4.12.7 fix units on `eng-s13` (from eng-s12, 18 commits to b0cbf9e3, D-578): BUILT U14 (date-only
  acceptances publish at date resolution with bounds; 804 first-build rows), U2 (the quoted straddle publishes at any
  width with its half-spread and band; the 25% cut and the surface substitute retired), U3 (IV-CRUSH's event is the
  latest release in the CDD-EVENTS01 ledger; forecast confirmation an observation), U4 (FIELD-MHDEP01 pairs from two
  common returns, BELOW_75_COMPLETE; quote-less days ABSENT), U5/U7 (THIN_INPUT, no cut), U8 (0DTE sums LOWER_BOUND,
  share PARTIAL_SAMPLE), U9 (unusualness line from any pool, THIN_INPUT under 500), U13 (reasons and labels), and the
  labels eng-s12 left. Not built: U6 (ETHA 2025-09-23 tapes deleted after the first build), U10-U12 (no real case),
  U15/U17/U18 (orchestration through plan.rs, views.rs, the company stage and core; no witness: core holds no recorded
  refusal for 2024-07-16). Second pass by the coordinator: push; U14's bounds are on the wrong clock (the provider's
  "<date>T00:00:00Z" is EDGAR's Eastern date; EDGAR accepts until 22:00 ET and dates a filing after 17:30 ET to the next
  business day, so [d 00:00 UTC, d+1 00:00 UTC) can be violated): sent back to bound by the previous business day
  17:30 ET and d+1 00:00 ET, folding on the ET date. U3 kept: the provider delivers no 8-K item list (Item 2.02 cannot
  be read), the forecast confirmation is recorded, P-37 covers the flag.
- 2026-11-30 night: `eng-int1` (8fbdb06a) = 88dd55e6 + eng-s9 + eng-s10 + eng-s11 + eng-s12, merge commits; conflicts
  resolved keeping both sides (CONFLICTS.md under `evidence/phase1-rebuild/6.2/integration/`; one not foreseen: eng-s12's
  refused-window branch now reads D-575's `.certain()` adjustments); `etha-first-chain` re-sealed under the merged overlay
  rules on the worktree's own copy; full workspace 1,917 passed / 0 failed, suite 372 passed (the droplet's environment
  failures pass on the laptop). Settled: `split::refused_window_crossable` treating a possible-but-unproven adjustment
  as not crossable is 4.9.5's rule (an unknown adjustment restarts with BREAK_IN_SERIES), kept.
  U1 and U16 BUILT on `eng-s14` from eng-int1 (8618b801..f3746d27, D-579). U1 traced on real inputs (Intrinio close
  snapshots and the engine's carry capture, the surface stage re-run): every failure is one deep in-the-money, high-σ
  contract whose lattice gamma comes out negative just past D-492's fixed 1e-4 noise limit, a discretisation error, not
  a sub-resolution value; the profile now sums the contracts that resolve and states the unresolved open-interest share;
  the flip publishes with PARTIAL_SAMPLE when the share is above 0 (7 of 8 witnesses on 2026-09-28 and all 4 on
  2026-11-27 publish; levels HYPOTHESIS until the canary). U16: D-184's se(r) <= 0.005 cut retired, every joint fit
  pooled at 1/se^2 (2026-09-28: 358 fits instead of 17; the spread 0.005219 to 0.004589). Second pass by the
  coordinator: pushes, the integration run, hashes; the U16 spreads re-derived independently (equal to the last digit);
  the agent's stored oracle read a key its data lacks and skipped the curve: replaced in the evidence (the old one kept
  as superseded). Owed on U16: its stated error 1/sqrt(sum w) is the weighted MEAN's; the pooled value is a weighted
  MEDIAN, whose asymptotic error under normal errors is sqrt(pi/2) times larger; state the median's (or pool by the mean)
  before the release. Guards met for 4.12.7's list: D-492's NEGATIVE_GAMMA_NOISE 1e-4, SE_R_MAX 0.005 and R_DEV_MAX 0.05
  in `american_day.rs`, JOINT_MIN_T 0.15, JOINT_MIN_PAIRS 5; CHARM_NOT_RESOLVED unchanged (never fired).
- 2026-11-30 night: U14 corrected on `eng-s13` (8932c3a1, suite 6bb72b60, D-578 amended 7982a4a5): a date-only SEC acceptance
  publishes LOWER_BOUND at 17:30 America/New_York on the EDGAR business day before the date, `upper_bound_exclusive` at
  00:00 New York the day after (holding whether the date is the acceptance's New York date, its UTC date or EDGAR's
  filing date); known by T from the upper bound; folding on the New York date; the derive never reads a LOWER_BOUND
  instant as an exact time. Coordinator re-derived the four witness intervals by hand (AAPL/AMD [2026-11-02T22:30Z,
  2026-11-04T05:00Z) after DST ended 11-01; NVDA, WMT on EDT): equal. Full run 1,910 passed / 10 failed (9 base
  environment; `local_progress` fails under the full run's load and passes alone: flaky, noted for 4.12.6).
- 2026-11-30 01:35 MT: 4.12.6 question (2) answered by the owner ("tests on secrets do they even need to exist"): no
  exception; the rule stands as written. Tests of operational behaviour with no real occurrence (secret redaction, the
  channel-only Discord notices, the progress channel's wording, C-091) are deleted at the release prune; the redaction
  code itself stays. Protection is structural (secrets read from files and Kubernetes secrets, never passed to logging),
  the AGENTS.md rule, and the release audits.
- 2026-11-30 night: 4.12.8 BUILT on `eng-s15` (from eng-s14, 2fbb39cb..7f97d1b9, D-580): `h1-numerics/src/domain.rs`, the
  resolution-aware zero at gamma_k * M (gamma_k = k*u/(1-k*u), u = 2^-53, Higham; k counted per computation: 4 for the
  robust scale and for the American IV's no-time-value test; 0 for differences of stored provider decimals); named
  ZeroDenominator / SubResolution / NonFinite results; compensated sums; total order; the publication gate `publish`
  (finite only, -0 to +0) wired into h5-derived's only NUMBER writer, h5-field and h5-company (h3 crates' own writers are
  owed crate by crate; their RFC 8785 serialiser already refuses non-finite values, making the body an engine fault).
  TIP 2024-07-11 `DLM-TECHNICAL/stochastic_k`: the z (5.14e13) is WITHHELD FLAT_HISTORY / SUB_RESOLUTION_SCALE; the
  median, percentile and count still publish; on the four store-start days nothing else moves. -0 witness UUP 2026-08-18
  (close 28.14 both ends) publishes +0. CORRECTION of the coordinator's 2026-11-29 entry: TIP's two priors are
  84.49612403100761 and 84.4961240310076, exactly one ulp (2^-46) apart, not "100". U16's error is now the weighted
  median's own, sqrt(pi/2)*sqrt(sum w^2)/sum w^(3/2) (the coordinator's sqrt(pi/2)/sqrt(sum w) holds only for equal
  weights): 8.397e-4 on 2026-09-28's 358 fits. Second pass by the coordinator: push, hashes, and re-derived: the one-ulp
  gap, gamma_4 * 84.5 = 3.75e-14, both U16 errors (6.083e-4 mean, 8.397e-4 median). Settled: the tie tolerances (D-134
  TIE_REL 1e-12, MFI's 1e-9) stay: they break ties, they do not withhold. Owed: (a) core's census counts the new
  FLAT_HISTORY and NUMERICAL_DOMAIN reasons as ABSENT (`coverage.rs:69` UNDEFINED_ON_THE_DAY_REASONS): add both, the
  oracle and the frozen lines in step, at the release; (b) PATH-L03-L07's resolution test, the b76 1e-9 and the CMI
  clamp have no witness; (c) core `docs/SENSORS.md` describes DLM-UNUSUALNESS@1.8.0 (4.12.2). Note: after the laptop's
  reboot kubectl is missing (Docker Desktop provides it and is not running), so agents cannot read the cluster store.
- 2026-11-30 night: 4.10.4 BUILT on `eng-s16` (from eng-int1, fb825b6c..8287f94f, D-581): `split::crossing` translates T-5
  through the adjustment's image (a whole split from the bar's ratio, or a strike reduction measured from the ex-date
  chain) in VS-O03, M0-GAMMA-CHANGE, M0-IV-CHANGE, INT-IVSC01, VS-V03-MATCHED and ACT01; audit 3b's WITHHELD_BY_CHALLENGE
  only where the adjustment has no image (new root, reverse or fractional split) or two adjustments share a window.
  Real crossings: EWJ 2025-12-16 (0.16 measured from its own chain; 830 of 830 live contracts imaged), AVGO 2024-07-15,
  XLE 2025-12-05; ETHA's 2026-10-06 reverse split stays challenged. 4.10.5 partly (the suite's windows and cohort through
  F1); 4.10.8, P-11 as a role reason, 4.10.11's remainder not built yet: sent back. Second pass by the coordinator:
  push, fixture hashes, the ex-date open-interest numbers. Finding, settled by market structure (OCC open interest is a
  start-of-day count, from memory): on EWJ's ex-date the provider's 125,747 sits on the 906 old codes (= 12-15's total)
  and 0 on the 906 image codes; the old codes' figure is a real start-of-day measurement on the pre-adjustment basis, the
  image codes' 0 is not a measurement (ABSENT); a change with an ex-date endpoint compares like with like (as measured),
  so DLM-OI-CHANGE's CORPORATE_ACTION_EX_DATE withholding goes. Not a provider fault. `local_progress` confirmed flaky
  (a race; 4.12.6).
- 2026-11-30 small hours: 4.12.5 BUILT on `eng-s17` (from eng-s15, 001b80ba..57298703, D-582): all 20 rulings resolved, 18
  CONVERGE and 2 STATED (row 12 nearest strike within 2%; row 10 the 20-F tag bridge, evidence owed). Values that move:
  the D-083 B band no longer clears provider IV and Greeks, it is counted (UNG 2026-01-16: 744 IVs publish against 531);
  a converted adjusted-root row keeps a provider null as NULL; DLM-DRAWDOWN publishes from its arithmetic minimum with
  `closes_1y` (ETHA 2024-09-18, 41 closes, every reading; equal to a numpy oracle); wall distances from S* (D-106 2.11,
  decided, never built until now); Parabolic SAR as TA-Lib's TA_SAR; FND01 equity_to_assets on consolidated equity
  incl. NCI (IAS 1, IFRS 10; ASC 810-10-45-16 for US GAAP, settled by the coordinator: one consolidation scope under
  both), CAPVAL keeps the parent's. `rulings.outcome` fixed (an ENGINE_FIX decides even beside a DEFINITION). Second pass
  by the coordinator: push; the drawdown oracle re-run on the frozen bars equals the test's values. Sent back: row 7
  converged to the wrong side (a line the filer never reports was made NOT_APPLICABLE; census 6.0 (f) and (d): ABSENT,
  NOT_REPORTED_BY_FILER); and the 13 DEFINITION rulings outside the twenty (the canary's proof would fail on any that
  fires). Merge action: requote `etha-first-chain` once under the merged overlay rules (D-575, D-581, D-582), keeping
  the pre-requote copy (six eng-s17 failures read the stale fixture; a scratch requote passes 682 of 682).
- 2026-11-30 early: 4.12.5 second pass on `eng-s17` (to 2a643aa1, D-582 amended): row 14 (the plan's row 7) now ABSENT with
  NOT_REPORTED_BY_FILER in engine and suite (CDD-FND01 coordinates and history; CDD-FND02 in step, H5-COMPANY@5); the 13
  DEFINITION rulings outside the twenty resolved (6 converged on the engine's reading, 4 moot because their rules are
  gone, 3 stated: D-119's ±0.01 lattice-chord vega, which gates LOW_VEGA and can be tens of percent off at low σ, for the
  family review; D-155, D-145); a suite test now asserts every remaining DEFINITION ruling is STATED (five: D-106 2.6,
  D-110 6, D-155, D-145, D-119). Checked: push, clean tree; full run 1,919 passed / 6 failed (the stale etha fixture).
  Settled: CAPVAL01's 20-F public float stays NOT APPLICABLE, a filing-regime fact (Form 20-F's cover does not call for
  the non-affiliate market value Form 10-K's does; from memory) under 6.0 (f); owed at the release: core's applicability
  table carries it with its effective span (6.0 (d)).
- 2026-11-30 early: `eng-s16` round 2 (955ed4cc..1a720f6a, D-581 amended): ex-date open interest BUILT (image codes'
  OI ABSENT on a session the record marks with its own adjustment, the old codes keep their start-of-day counts;
  DLM-OI-CHANGE@2.4.0 compares an ex-date T as measured and carries a whole split through T-1; EWJ 2025-12-16 real
  slice and its 12-15 chain); 4.10.8 BUILT IN PART (no conversion or merge: every row under another root leaves the
  standard book and is recorded per root; ETHA1 2026-10-07 114 rows kept apart; BABA 2025-07-18 the standard book 1,910
  with BABA2's 3,815 apart, against the old merged 5,725; ACT01 reads no hand-kept terms); 4.10.5 in part (the suite's
  split fact through F1). NOT BUILT: the per-owner count role for adjusted roots and P-11 as a role reason (both need
  owners to read the sealed source observations), the markers' and specials' remaining reads of `adjusted-roots.json`
  (4.10.11's remainder), DLM-OI-CHANGE across a T-1 strike reduction (the derive is not given the image), the merge
  check's window (200 sessions against 140 prefetched). Second pass by the coordinator: push, clean tree, the 9 failures
  equal the base's (one renamed by the integration), the BABA arithmetic. eng-s16 merges into `eng-int2`.
- 2026-11-30 early: core `core-s16` follow-ups (441b83b..6cb58f0, C-120): the census reads D-580's arithmetic-undefined
  reasons (FLAT_HISTORY, NUMERICAL_DOMAIN, and the policy's four cause codes, untested); no new engine-fault reason on
  eng-s16/eng-s17; a Form 20-F filer's public float is NOT APPLICABLE by its filing regime (the form of the latest periodic
  report on the day; BABA and TSM 20-F throughout phase 1, from the engine's capture fixtures and Intrinio's filings list
  read 2026-11-30), ABSENT outside that span. The CAPVAL float had been counted ABSENT because the table matched the
  wrong reason and `FILING_REGIMES` was read by nothing: on the first build's 94 days CDD-CAPVAL01 goes 71.8% to 82.4%
  complete (all of TSM's 94; BABA 76, its 18 REPRESENTATION_INCOMPATIBLE days stay ABSENT); the store 90.5% to 90.6%;
  sensors at the gate unchanged (20 of 92). DLM-OI-CHANGE@2.4.0 and the adjusted-root observations need no core change
  (the observations live in the source identity, not in bodies). Checked by the coordinator: push, clean tree, hashes.
  Test-census notes: `the_progress_channel_says_what_moved_every_half_hour` depends on the wall clock;
  `a_reruns_dump_is_streamed_and_leaves_nothing` flaky.
- 2026-11-30 early: `eng-int2` step 1 (992f5009) = eng-s17 (eng-int1 + U1/U16 + numerics + rulings) + eng-s13 (fix units),
  11 conflicting hunks resolved keeping both sides; M0 pins renewed; full workspace 1,917 passed / 0 failed, suite 377
  passed. Settled: (1) labels bumped on both lines to the same unpublished value stay one label (H21: one bump per owner
  per release), both notes kept; (2) CDD-FND01's withheld history array carries one key, `reason` (the body vocabulary),
  D-582's `reason_code` dropped; (3) the etha-first-chain fixture's proposals are the merged requote binary's own output
  (book-level clearing retired: 04-11 168 kept / 0 cleared), NOT the old proposals restored by hand with one field reset
  (an edited artifact carrying a retired rule's counts); tests that read the old counts are updated only where their
  witness stands, else deleted; (4) the overlay rules label `D-575+D-581+D-582`. Step 2 (merge eng-s16) under way.
- 2026-11-30 early: `eng-int2` DONE (0fbd7120): eng-s17 (eng-int1 + U1/U16 + numerics + rulings) + eng-s13 (fix units) +
  eng-s16 (split edge lines), the overlay rules `D-575+D-581+D-582`, `etha-first-chain` requoted once with the requote's
  own proposals (04-11 and 04-14: 168 kept / 0 cleared; no test read the retired cleared counts). Two merge-caused
  failures fixed: the suite's D-083 B band now counts an adjusted root's rows before they leave the book, as the engine
  does (UNG 2026-01-16 no_band 295 to the engine's 325); D-582's UNG assertions on converted UNG1 rows retired (D-581
  converts none), replaced in the suite by D-581's own reading on the same day (no row converted, 30 adjusted-root rows,
  as the engine). Full workspace 1,907 passed / 1 failed (that UNG test, fixed and its crate rerun 115/115), suite 376
  passed. Checked by the coordinator: push, clean tree, eng-s13/s16/s17 all ancestors of eng-int2, hashes, totals.
  eng-int2 is the release line's candidate; still to join it: eng-s18 (speed, D-583, in progress).
- 2026-11-30 06:05 MT: 4.11 BUILT on `eng-s18` (from eng-s17, 13 commits to 3f5764c2, D-583), values identical:
  4.11.1-4.11.3 in the suite (chain loads inside memo scopes; ACT01's feed ratios once per run; the chain diagnostic
  taken while the chain is resident; byte-equal output before and after on the suite's frozen real slices UNG, URA,
  ETHA); 4.11.6 (the IV-change calendar once per process; one encoding per trace line with the canonical check kept;
  IV-PROFILE reads its parent traces once, D-012's check kept; M0 pins renewed, labels kept); 4.11.5 items 2-4 and part
  of 1 (intent B's plan on 4 threads: memory and disk of 4 concurrent children to watch at the canary). Not built: 4.11.5
  item 1's rest (a missed dependency would leave a stale marker), 4.11.4; 4.11.7 a setting (no code); 4.11.8 verified,
  nothing changed. No whole real day could be run (dumps live only in the droplet's service data; no frozen M0 trace
  store; ~45 GB per fresh day): timings unmeasured, savings HYPOTHESIS until the canary. BUG FOUND by reading and fixed on
  eng-s18: `tools/reference/refcheck/report.py:198` read `kept_alt`, which D-582 removed, so every day with a chain
  would report its chain section as a NameError; the coordinator confirmed it present on eng-s17 and eng-int2.
  Checked: push, clean tree, the bug. Release order: eng-prune (on eng-int2) finishes, then eng-s18 merges into it
  (M0 pin lines conflict: recompute).
- 2026-11-30 06:35 MT: 4.12.2 and 4.12.3 DONE on core main (46b5a52, 72443b9, 20160f4; tag `sensors-2026-11-30`): docs/SENSORS.md
  rewritten as the definitions of record on eng-int2 (107 registry rows: 94 active, 13 not built; each with label,
  standard, inputs, qualifiers, undefined cases in D-580 terms, outside-fact NOT APPLICABLE, state BUILT NOT VERIFIED);
  the old 1,404-line trace moved to docs/history/sensors-trace-2026-11-26.md (state vs record, 5.14); PROVIDER_FAULTS
  handling in the present tense only where eng-int2 does it (P-04, P-07, P-08, P-10, P-11, P-14, P-16, P-20, P-21, P-23,
  P-26..P-30, P-35..P-37 changed state). Its reading found DISAGREEMENTS between code and records, a PRE-CANARY FIX LIST
  (new plan line 4.12.9, by 4.12.7's "anything else is a fix before the canary"):
  (1) BLOCKER, PROVEN by the coordinator's reading: INT-TEMP-EVC01 rejects any negative SUPPORTED value
  (`h3-temporal/src/evc01.rs` ~377, ~401) and reads UQTR's `midpoint_relative_width`, which D-574's NBBO now publishes
  negative on a crossed close (QQQ, TSM 2026-09-18): an engine fault for that asset, as a prior, for up to 253 sessions.
  By the lens a crossed width is measured: accept negative widths (volume and quadratic-variation measures stay
  non-negative by definition). (2) Derived copies drop their parents' qualifiers (`h5-derived` ParentRole): IV30,
  IV-TERM, IV-RV lose THIN_INPUT; volume totals and OI-CHANGE lose LOWER_BOUND: against D-570/D-572. (3) D-582's STATED
  row 12 and `rulings.py` still say "nearest strike within 2%" though D-578 U2 retired the cut. (4) Arithmetically
  undefined cases stated with codes core counts ABSENT (INSUFFICIENT_ELIGIBLE, DEGENERATE_INPUT, ZERO_ELIGIBLE_OI_MASS,
  VOLUME_UNREPORTED, INSUFFICIENT_PRICE_HISTORY on 0/0; a log of zero as ZERO_DENOMINATOR). (5) Continuation-ratio
  conditionals in ~7 more base sensors than 6.0 (h) names; exact-zero tests in ~7 more sensors than D-580's register.
  (6) NOT APPLICABLE read from the day's own data (6.0 (d)): filer regime for the 15 domestic filers, JPM's deposit-taker
  status, the banking template by ticker, SAI-G01's unlisted cells, M0-IV-CHANGE NO_PRIOR_HISTORY. (7) Core tables:
  PRIVATE_SENSORS omits FIELD-SUP01; Table A row 30 and Table B row 76 disagree with the code; CONTROL_FAILED covers
  provider failures in the company owners. (8) Small: D-576's "no residual yield assumed" vs the nearest expiry's carry
  borrowed (`american_day.rs:807-831`); D-573's macro row; D-581 changed ACT01-INTRADAY and TV15 without label bumps;
  stale definition text (`unusual.rs:288`). (9) Withholdings still without a ground (SENSORS.md section 7: VS-P07's 63
  priors, the FB/META named-date challenge, SAI-PD01's exact-zero scale, one bad row faulting a slot or object, the
  M0-GAMMA 20-cell and PRINT-SIZE minimums, TV15's 16 of 20, PRICE-LEVELS/CANDLESTICK bar minimums, CHARM, IMPLIED-
  PROBABILITY tied to IV30, the 100-contract exclusion in readers, IV-CRUSH whole, FND01's fiscal-year span, CAPVAL's
  receipt tolerance, VS-IVS01's whole-fit withholding, D-399). The coordinator re-checked (1) only; the rest is the
  documentation agents' reading with code citations: HYPOTHESIS until each fix's agent confirms it.
- 2026-11-30 07:00 MT: 4.12.6 PRUNE executed on `eng-prune` (from eng-int2, 55 commits to 6af3390f, each crate green when
  committed): engine tests 1,946 to 598 (398 kept, 200 REPLACE pending, 1,330 deleted, 18 merged), the reference suite 383
  to 201, the 2 legacy `specifications` tests deleted; every kept test carries a one-line origin; production code
  unchanged (the agent's prodcheck: 0 hunks outside test code; the coordinator re-read vyreon-store's src diff: test
  module only). Full workspace 589 passed / 0 failed, suite 177 passed. REPLACE: 259 rows became DELETE with the path
  stated untested (`untested-paths.tsv`); 240 rows whose real case is frozen are left TAGGED "4.12.6 REPLACE pending"
  and still hold constructed input until rewritten (owed: after the canary, on the canary's days as the oracle, with
  9.1b); 16 trims/freezes not done. Two silent-skip KEEPs frozen into the repo with provenance (ETHA 2025-04-11 API
  page; DBA 2025-12-10 M0-IV-PROFILE events), 42 deleted; the owner's redaction tests deleted; 36 new tests from tonight
  classified (31 kept, 4 deleted). Settled: the 50 suite tests that skip VISIBLY without a golden dump run against the
  canary's dumps; any the canary does not run is deleted at the post-canary prune (a test no environment runs tests
  nothing). The tests reading the build host's large data (the 238 MB replay slice, the 219 MB 2025-12-10 exports) stay:
  they run on the build host (VYREON_FIXTURES, VYREON_H5_EXPORTS).
- 2026-11-30 07:15 MT PACKED UP (owner mobilizing). Stopped work, both trees clean, nothing running on the droplet:
  `eng-s19` (4.12.9 pre-canary fixes, from eng-int2) last pushed 26cd8225; its agent was interrupted before reporting,
  so which fix items are done is NOT established: the next session reads eng-s19's log and D-584 first, second-passes
  it, and finishes the EVC01 negative-width blocker if it is not complete. `eng-rel1` = eng-prune 6af3390f + eng-s18,
  merge commit 03022481 pushed: build of tests exits 0, suite 177 passed / 0 failed, the full workspace run was killed
  after 53 targets (136 passed, 0 failed): rerun it first (VYREON_FIXTURES=/home/diggz/wt/eng-s1/workspace/fixtures),
  then write CONFLICTS.md and SHA256SUMS under evidence/phase1-rebuild/6.2/release-1/ (merge-log.txt has a duplicate
  block: regenerate). OPEN QUESTION found at the merge: the 4.12.6 prune deleted the M0 method-pin test
  (`each_m0_label_pins_its_method_code`, D-295's guard that a method's code cannot change without its label), as a byte
  pin; the test rules allow digests only for "determinism checks that need them", and this one protects label honesty
  (a changed method under an unchanged label). Coordinator's recommendation for the next alignment: restore it with
  origin "real failure: labels drifted from their code before D-295", because it is the only thing that forces a label
  bump; D-583 still cites it. Disk: /home/diggz/wt/target-eng-s1 is 220 GB (delete when eng-rel1 is released).
- 2026-11-30 07:20 MT: `eng-s19` state as its agent reported on stopping (not yet second-passed): D-584 BUILT, NOT
  VERIFIED: (1) the EVC01 BLOCKER fixed (e9a912a3: the reader and its validator accept a negative width; test 77a879d3:
  QQQ and TSM 2026-09-18 failed InvalidInput before, publish after); (2) derived copies carry their parents' qualifiers
  (bb369216; UUP 2026-09-24 IV30 keeps THIN_INPUT); (3) D-582 row 12 and rulings.py match the code (4e75f90f); (4) a log
  of zero stated LOG_OF_NON_POSITIVE in PATH-L02, P03, O02, L01, O03, P07, FND01 (e7dd00e8); (8) labels and definition
  text. Not built: the technical family's 0/0 (ta.rs returns None for both "too few bars" and 0/0), the continuation
  zero tests through the policy with k, D-576's nearest-carry borrowing. For core (6.0 (h)): the `.continuation_ratio`
  roles of VS-P01, PATH-L01/L02/L03-L07, VS-P03, VS-O02, VS-L01 and VS-O04 `native_expiry.path_efficiency`, keyed by role
  suffix; undefined codes to add: ZERO_ELIGIBLE_OI_MASS, ZERO_CALL_DENOMINATOR, ZERO_RV_DENOMINATOR, ZERO_REFERENCE_MEAN,
  ZERO_OPEN_INTEREST, ZERO_STRADDLE_COST, ZERO_PRIOR_OI_DENOMINATOR, ZERO_BENCHMARK_VARIANCE, ZERO_SPOT, FLAT_LEVEL_RANGE
  (INSUFFICIENT_ELIGIBLE and DEGENERATE_INPUT need a per-role decision). Its full workspace run was killed partway
  (failures so far only in crates D-584 does not touch): rerun first.
- 2026-11-30 07:40 MT: the M0 method-pin test RESTORED on `eng-rel1` (owner: "restore the m0 method test"), origin "real
  failure: labels drifted from their code before D-295"; pinned to eng-rel1's merged code (all six owners' digests
  differ from eng-s18's pins, as expected: the merged code holds every change D-576..D-583 recorded with its label
  decision); the test passes. When eng-s19 merges, its pins are recomputed the same way (D-584 bumped no M0 label).
- 2026-11-30 evening (Edson): CORE RELEASED TO MAIN (5.1, 5.12's remainder): `core-rel1` = origin/main + core-s16 (merge
  74c05eb), main fast-forwarded to 0d44721; C-100..C-120 and migrations 0072-0079 on main; NOT DEPLOYED (no cluster
  apply before the canary; note: main's `deploy/k8s/50-keda.yaml` now sets VYREON_REFCHECK=off for the full build's sample
  plan: whoever applies manifests before the canary must keep the in-block check ON for the canary, per 6.1's draft).
  4.12.9's core half (C-121, migration 0080): nine reasons added to UNDEFINED ON THE DAY (each read in eng-s19's code as a
  division by zero or 0/0; ZERO_SPOT dropped: the engine never states it); the continuation ratios conditional by ROLE
  through a new tally grain `conditional` (VS-P01, PATH-L01, PATH-L02, PATH-L03-L07, VS-P03, VS-O02, VS-L01, VS-O04
  path efficiency); FIELD-SUP01 private; census tables A30, B76 corrected (appended to the record). First build: only
  FIELD-SUP01 moves (to private); 90.6% complete; 20 of 91 sensors at the gate. Checked: main pushed, hashes.
  Settled (coordinator, zero cost): NO recount of the stored tallies before the canary: the old grain leaves 25 of the
  first build's continuation readings UNDEFINED ON THE DAY where a new build counts them conditional; no sensor crosses
  the gate either way; the canary report names it as a counting change; the stored first build's tallies go with the
  old builds at 7.2. Owed (test census): the C-104/C-105 tests in `core-db/tests/coverage.rs` edit fields of real bodies.
- 2026-11-30 evening: the release's DECIDED-NOT-BUILT SWEEP (`~/claude-artifacts/checks/decided-not-built-2026-11-30*.md`;
  engine read on eng-rel1 4fc27721, core on core-s16 and main): 20 stated-as-fact-not-true, 17 decided-not-built with
  the record silent or wrong, 43 built-but-text-says-open, 15 SENSORS lines behind eng-s19. The sweep's reader re-read
  the code behind every top row. Acted on by the coordinator: MILESTONES' stale spend ceilings ($500/$750 to $1,000),
  reference-check, 10% hold, quote-width and census #58 statements corrected (772440a); eng-rel1 lacked the owner's
  three worker docs commits (118afc6e, da8d436a, d94ccf69: the lens, the non-stationary stream, the 95% gate): the
  release agent merges origin/worker; core's 4.12.6 prune had never run (only the engine's): started on `core-prune`.
  Settled (by the decided rule): the borrowed carry (`american_day.rs` `carry_for`, ~12% of asset-sessions take the
  nearest expiry's carry) contradicts 4.4.6 and Rules in force 6 ("no residual yield is assumed"): built before the
  canary (moves sigma on those sessions; M0 pins renewed). Engine follow-ups queued for the release line: the suite's
  D079_FEED routing (`intraday_common.py:42-43`; else false reference failures at the canary for SAI-ACT01, ACT01-
  INTRADAY, TV15, EXQ01, M0-PRINT-SIZE); `Occ::discovery` never called and nothing posts to core (C-118's engine half);
  status lines on the eight retired entries; DLM-GREEK-EXPOSURE's NO_SIGN_CHANGE_WITHIN_20_PERCENT classification;
  SENSORS.md brought to eng-rel1 after D-584; the D-089 trades-API status line corrected to "decided, not built".
  Release hazard noted: main's 20-core.yaml REFCHECK_RERUN_HOURS must be set in the same rollout as 50-keda.yaml's
  in-block check off. WAITING ON THE OWNER: the trades API (build or retire), the thin reference check during the build
  (form and days), AGENTS.md's four lines that are wrong about the code, open science calls in the record (D-136 (2),
  4.5.1 TV15, D-569 (2), D-201, D-215, D-245, D-424, D-431).
- 2026-11-30 evening, the OWNER's answers: (1) the trades-API reconciliation "needs to be built": new line 5.15 (engine
  and core): for live days within the trades API's 7-day window, the equity trades request per asset, each 15-minute bin
  reconciled against the tape, the corrected volume published with the reconciliation recorded (D-089's decided rule;
  P-04/P-23); proven on a nightly day; scheduled after the canary's fixes, before daily publishing to readers. (2) the
  thin reference check during the full build: AGREED: about every 50th built day checked standalone as it lands (about
  12 days, about $12), added to C-119's sample plan (core). (3) AGENTS.md's four lines corrected to the code (owner:
  "yes go ahead and correct it, 8 worker nodes was a design but i mean its kubernetes now"). (4) the open science
  questions: elaboration given to the owner, answers pending.
- 2026-11-30 evening, the OWNER's answers to the open questions: (1) D-136 (2) RETIRED: the projected ex-date known at T
  stands (point-in-time, Rule 7); no recapture. (2) 4.5.1: the six feed ratios published as OBSERVATION roles on ACT01,
  TV15 and EXQ01 (TV15 redesigned to carry them) BUILT NOW, before the canary, "to save the recompute" (owner). (3) D-569
  (2) RETIRED: no 2% label on the tape-to-official ratio (a fitted threshold; the ratio is published). (4) D-201: run
  identities may differ across runs of identical inputs (values compared, ids masked): accepted. (5) D-215's amendment:
  superseded by D-573. (6) D-245: an agreeing as-reported copy stays scored once; revisit in the family review after
  phase 1. (7) D-424 (a)(b)(c): moot (D-575). (8) D-431: a young asset never shows SPY's return in its place (that would
  be filling); it publishes from its own history with the count and BELOW_75_COMPLETE. The owner notes many of these have
  established standards. Also: (a) JPM's banking template chosen by ticker (`h5-company/src/lib.rs:32-37`, against Rules
  in force 5): fixed by an outside fact, the issuer's SIC code (commercial banks 6021/6022) from Intrinio's company
  record: engine follow-up. (b) AGENTS.md's "no slots by hand" rewritten as the owner meant it: the system runs without
  an agent. (c) Parquet: decided, not built: built when Reporter, its first bulk reader, starts (owner asked where it is
  needed; answer recorded in AGENTS.md's API line).
- 2026-11-30 evening, correction to the entry above (coordinator): JPM's layout is chosen from the provider's own field,
  not the SIC code: Intrinio's company record states `"template": "fin"` for JPM (read 2026-11-30 via the Intrinio MCP;
  also `sic` 6021, "National Commercial Banks"); the fundamentals are Intrinio's standardized ones, so the template that
  shaped them decides the layout (SIC kept as the cited cross-check). Engine follow-up: `Template::for_ticker` replaced
  by the company record's `template` field (captured with the company inputs, point-in-time).
- 2026-11-30 evening: CORE TEST PRUNE (4.12.6) merged to main: core-prune (8 commits to 20e73d1): 305 tests to 78 (core-db
  257 to 63, core-api 31 to 11, vyreon-core 10 to 4, core-contract 4 to 0, tools' pytest 3 to 0); every kept test with
  its origin line; production code unchanged (the agent's prodcheck; the coordinator re-read vyreon-core main.rs's diff:
  test module only); six REPLACE rows built on a real case (AAPL's real tape cache of 2025-12-01, method @6, frozen
  unaltered from core.tape_cache: its sha equals checks 748 and 1768's recomputed digest), the rebinding helpers deleted;
  C-104/C-105's altered-body tests trimmed to their unaltered real bodies; full run 78 passed / 0 failed with the
  ignored database tests. Untested paths listed in evidence/phase1-rebuild/4.12.6/prune-core/untested-paths.tsv.
- 2026-11-30 evening: ENGINE RELEASE CANDIDATE `eng-rel1` at 976d2632 = eng-prune + eng-s18 + eng-s19 (D-584) + the restored
  M0 pin test + origin/worker (the owner's docs 118afc6e, da8d436a, d94ccf69: AGENTS.md and PRODUCT_INTENT.md now equal
  worker's): full workspace 592 passed / 0 failed, suite 177 passed; D-584 re-checked on the merged line (EVC01 publishes
  QQQ's and TSM's negative 2026-09-18 bin-25 widths; UUP 2026-09-24 IV30 keeps THIN_INPUT); one D-584-caused failure
  fixed (P07's history oracle expected ZERO_DENOMINATOR for a log of zero); M0 pins unchanged (no hashed file in
  D-584's diff). Checked by the coordinator: push, clean tree, hashes, totals. Settled: the pinned kernel contracts that
  state a stale method version (P07 @2 while it runs @3-D-584; P03, PD01, PATH-L03-L07 @2 while @4-D-572) are records
  that must say what runs: updated in the engine follow-ups (their task pins move). Next: the engine audit (Codex and
  Gemini, all engine scopes) on 976d2632 now; the engine follow-ups on `eng-s20` from it in parallel, then a scoped audit
  of the follow-ups.
- 2026-11-30 evening: 2.20 BUILT (C-122, migration 0081, merged to main a534e84): under the sample plan the watch samples every
  50th base day a running build publishes (non-nightly DAY_BLOCKs, publication order; `vyreon-core refcheck stride
  <profile> N|off`, recorded in core.refcheck_plan), one check per day, the post-build draw skips them; a stride day's
  re-run does not wait for its block's lease (accepted: the early warning would otherwise wait for the whole block).
  Proven read-only on the first build's real publication order (93 built days; stride 50 picks 2025-12-05). Release
  note: build 760a8760 is still admitted; withdraw it before setting the sample plan, or its 50th day is checked once
  more. Checked: merge, hashes.
- 2026-11-30 evening: CORE AUDIT (release 1, core 0d44721; Codex and Gemini, read-only) TRIAGED by an independent reader
  (`~/claude-artifacts/audits/2026-11-30-release/core/triage/`): of 49 findings and sub-items, 36 REAL (none a wrong
  number in a published measurement; several change coverage verdicts: pre-listing option days counted complete through
  role-grain BEFORE_DATA_BEGINS, DLM-IV-RV/IV-TERM missing from the option list, a sensor with no readings reported "at
  the gate"; canary report mislabels; departure retries judged once; nightly checks lost while the backfill is stopped;
  verification tools stale against D-572/D-578), 5 not real, 4 by decision (-0: the engine's D-580 owns it; C-099's
  budget mechanism, its "30 in an instant" sentence false), 4 uncertain. All real ones being fixed on `core-s18`
  (C-123). Owner's earlier ruling applied: constructed operational test records deleted.
- 2026-11-30 evening: CORE AUDIT FIXES merged to main (core-s18 to 11bdc8a, C-123, migrations 0082-0084): every real finding
  fixed except two the fixer showed the triage wrong on (INT-TEMP-IP01 reads no tape; `census::observed` for FIELD groups
  uncertain, no real case). The coverage classifier: a reading before its sensor's declared start is outside the count
  whole; a sensor with no reading in the count is "not judged", never "at the gate"; DLM-IV-RV/IV-TERM are option
  sensors; FIELD's full-day sensors are tape sensors; BELOW_75_COMPLETE read on FIELD and company coordinates. The canary:
  uncounted revisions reported, a missing timing stays missing (a day priced only when all its jobs are measured), the
  reference check bound to the (base, day-local) pair, ordered-pass and standalone refcheck time in node time.
  Scheduling: departure retries wait for no block spanning the day and keep the departing job's priority; nightly
  re-runs at priority 1 even while the backfill is stopped; the went-dark check on the sensor's own layer. Tools:
  flags.py to D-572's percentile; edgar.py judges a LOWER_BOUND by its interval and uses the early close. Full run 77
  passed / 0 failed. Gate numbers (the stepped oracle equals the built scorecard): first build 20 of 91 sensors at the
  gate, 90.5% complete; on the canary report's ten days, re-read read-only, 760a8760 23 of 88 judged (3 not judged)
  where it showed 26 of 91. Noted for the owner: SAI-EXQ01-TEMPORAL leaves the count before 2026-10-23 (~5,900
  readings that only said their parent was not retained), by the census's declared-start rule. Checked: push, hashes.
- 2026-11-30 night: ENGINE AUDIT, tape and overlay scopes TRIAGED (Codex and Gemini; `~/claude-artifacts/audits/2026-11-30-
  release/engine/triage/`): tape Codex 17 real (2 wrong-number), Gemini 20 real (1); overlay Codex 10 real (2), Gemini 6
  real (0). Wrong numbers: EVC01 pools quote widths across the reader change; VS-O01 measures strikes from a file the
  P-11 test cleared; VS-O03 translates an ex-date endpoint wrongly (EWJ); EMB 2024-12-30's $0.25 reduction gets no image;
  false LOWER/UPPER_BOUND on ex-dates. Settled by the coordinator (the lens): D-112's two-sided rule on ex-dates goes (an
  ask-only quote publishes; mid-based readings are UNDEFINED); the old caches before 2025-09-04 carry no closing quotes,
  so the quote family states ABSENT (not captured), not QUOTE_BOOK_ONE_SIDED. Fixes on `eng-s21` from eng-rel1 (droplet,
  D-586). The other seven scopes' audits are still running.
- 2026-11-30 night: engine follow-ups on `eng-s20` (from eng-rel1, to 05cd22ae, D-585): (1) no borrowed carry: after 4.4.6
  only an expiry whose own quotes bound no forward borrowed; its sigma is not identified, so it is not inverted
  (`forward_unbounded` per expiry in the surface file; H5-SURFACE@29; M0 pins renewed, labels kept); witness UUP 2026-01-13
  (38-day expiry, had taken the 156-day carry; now its own parity forward, 5 contracts SUPPORTED); no real unbounded case in
  ~260 frozen expiries (the canary counts it). (2) JPM's layout from the company record's `template` ("fin"); COIN and
  MSTR are SIC 6199 but "indu", so a SIC rule would have mislaid them: template wins, SIC a cross-check. (4) the suite's
  feed routing by a D574_FEED marker. (5) the worker posts its discoveries to core after a day publishes (EWJ's measured
  0.16 gives core's contract body exactly; the post itself untested). (6) SEVEN stale kernel contracts brought to their
  running methods; a consistency test restored with a real origin. (7) DLM-GREEK-EXPOSURE's no-sign-change: a CONDITIONAL
  role (a book need not change sign anywhere; a bound would state a flip that may not exist); core's 6.0 (h) table owed.
  (8) status lines for the sweep's eight entries, the owner's answers, D-089 (5.15). NOT BUILT: (3) 4.5.1, the feed
  ratios as observations (a cross-crate change: a day-level bound source, ACT01's 27-role body, TV15's roles, EXQ01's
  print-check binding): handed to a fresh agent now. Checked: push, 595 passed / 0 failed, fixture hashes. Owed: core's
  SENSORS.md still describes the borrowing (VS-IVS01); `the_m0_lockstep_leaves_a_bounded_worker_room` fails under
  --release on the laptop (debug passes): check on eng-rel1.
- 2026-11-30 night: the engine audit ran all nine scopes with Codex; Gemini ran tape, overlay and surface, then hit its
  quota (429, "Individual quota reached", resets ~00:30 MT): m0, optsensors, daily, company, field and orchestration are
  Codex alone (AGENTS.md: "Codex alone when Gemini's quota is out, recorded"). Triage of the remaining seven reports
  started. Gemini's six missing scopes may be run after its reset if the fix pass is still open.
- 2026-11-30 night: ENGINE AUDIT's other seven scopes TRIAGED (`~/claude-artifacts/audits/2026-11-30-release/engine/triage/`):
  surface 11 real (5 wrong-number), surface.agy 14 (5), m0 12 (2), optsensors 11 (4), daily 17 (4), company 14 (2),
  field 13 (1), orchestration 12 (1); the triage re-derived every wrong-number figure. BLOCKER, re-verified by the
  coordinator on eng-rel1: since D-576 (109dd405) M0-IV-PROFILE's groups carry 12 coordinates but the projection check
  (`h4_measurement_projection.rs:402`) requires 9 and readback (`h4_product_validation.rs:88`) expects (8, 0): every
  asset-session with a profile would publish ENGINE_FAULT; no test caught it (the canary would have). Wrong numbers, most
  likely first: TSLA equity_to_assets (58.94% where the filing supports 59.61%: parent equity used where no consolidated
  tag exists, against D-582 row 18); the bid-IV bound over a forward range (UUP, DBA, TIP); M0 endpoint Greeks at the
  midpoint carry; VS-OIJ01, max pain, the OI centroid and unusual contracts on ex-dates under D-581's start-of-day
  convention; M0-GAMMA-CHANGE across an image (EWJ 392 keys to 0). All queued as round 2 on `eng-s21` (droplet) after
  its tape/overlay list. OWNER-PENDING: the gamma-flip coverage share's denominator: the code follows D-228 (the
  contracts at the point); D-579's words "the book's open interest" could be read as the whole book.
- 2026-11-30 night: engine audit fixes ROUND 1 on `eng-s21` (to 7501e803, D-586; overlay half by a fork, merged 279e13e5):
  tape: EVC01 pools widths only over the same reader as T and the break is marked both ways; EVC01's BELOW_75_COMPLETE
  against 0.75 of the window's sessions of T's type; a bin with any messages is present (SPY 2026-08-06 bins 24-25, the
  session return publishes); a capture withheld whole records the official bar (ETHA 2025-09-23); new reason
  QUOTE_BOOK_NOT_CAPTURED for caches before 2025-09-04 (core: ABSENT by default); UQTR's centroid weighted by |width|;
  TV15 on any common contract; M0-PRINT-SIZE from one positive print; FIELD's intraday panel through the checked reopen;
  containment so one materialize failure no longer replaces the EVC history. Overlay: VS-O01 withholds strike roles on a
  P-11 file; VS-O03 on start-of-day OI (EWJ's change 0); chain_shift reads the previous chain (EMB 2024-12-30 shift
  0.25); no false ex-date bounds; one-sided ex-date quotes kept; the overlay rules label D-575+D-581+D-582+D-586 (every
  option source requotes). Settled by the coordinator: the three capture.rs items (MULTI_TAPE, a stated zero volume,
  agy 14.1) are not an owner cost: D-574's reader identity @16 is unpublished, so the full build recaptures every tape
  cache anyway; queued in round 2 after the M0-IV-PROFILE blocker.
- 2026-11-30 night: 4.5.1 BUILT on `eng-s22` (from eng-s20, D-587): the pooled option-feed check written once a day as a bound
  source (`option_feed`, the same bytes for every asset) and published as OBSERVATION roles: SAI-ACT01 and INTRADAY
  `feed_check.c30.*`, INT-ACT-TV15 `feed_check.c15.*` and `c5.*` (TV15 now exports observations), SAI-EXQ01
  `print_check.*` (print volume, EOD volume, their ratio), M0-PRINT-SIZE copying its parent's three; labels bumped once
  per owner (M0-PRINT-SIZE@1.4.0, pin renewed). Two departures from D-585's map, both by the lens and accepted: EXQ01
  takes its EOD counts from the feed view instead of binding T's chain (a binding would withhold measured prints when
  the chain is absent); TV15 reads the view through its parent. Untested on a real day (no frozen day holds the pooled
  check's inputs; the canary's V3). Settled: a NONE body states its own reason on the feed roles (witness note D1); the
  draft checker follows D1. Checked: push. Next on the laptop: `eng-rel2` = eng-rel1 + eng-s22 (contains eng-s20);
  eng-s21 joins after its round 2.
- 2026-11-30 night: core `core-s19` merged (C-124): DLM-GREEK-EXPOSURE's gamma_flip_level/distance with
  NO_SIGN_CHANGE_WITHIN_20_PERCENT are CONDITIONAL by role (and by a sensor-level row for the store's old role-grain
  counts: exact, the engine states that reason at one site only; accepted, it goes after a recount): the first build's
  DLM-GREEK-EXPOSURE 79.4% to 88.1% complete (521 readings to the conditional column), the store 90.5% to 90.7%, still 20
  of 91 at the gate; witness META 2026-09-25 (revision 420), frozen unaltered. QUOTE_BOOK_NOT_CAPTURED is ABSENT by
  default (no change). SENSORS.md describes eng-rel2 (D-584, D-585, D-587; the sweep's 21 lagging places fixed). Open,
  sent to eng-s21's round 2: M0-ANALYTICS returns an error (an engine fault) on a surface row of state 8 or 12 of an
  expiry with no carry of its own on eng-rel2 (only state 10 is read as NOT_INVERTED): check and fix.
- 2026-11-30 night: engine audit fixes ROUND 2 on `eng-s21` (to 2af25e31, D-588), and `eng-s21-m0` (6da9629f, from eng-rel2):
  the M0-IV-PROFILE BLOCKER fixed (12 coordinates accepted, readback 11; real staging test on DBA 2026-09-24); ex-date
  image basis for max pain, the unusual-contract test, the OI centroid and VS-OIJ01 (EWJ 2025-12-16: max pain 83.50 to
  83.34, the centroid -0.039904 to -0.041982); M0-GAMMA-CHANGE untranslated when T is the ex-date; the bid's lowest
  sigma over a forward range is 0 where the bid is below the floor (UUP); TSLA equity_to_assets 0.589402 to 0.596076
  ((64,378M + 729M NCI) / 109,226M: the coordinator re-derived it); thin PCR days scored again (no 100-contract cut); a
  release during T is T's event; a stated zero official volume kept as 0 (capture.rs: rides the unpublished METHOD @16);
  M0-ANALYTICS reads a no-carry row of state 8 or 12 as not inverted instead of faulting the slot (eng-s21-m0, untested:
  no real row). Full workspace 600 passed / 0 failed; checked by the coordinator (push, totals, the TSLA arithmetic).
  Settled: daily 15, the expected move's chord of two mid straddles is an UPPER bound by arithmetic (option prices are
  convex in strike, so the chord lies above the curve): kept as built. Left with reasons: MULTI_TAPE (ETHA 2025-09-23's
  raw tapes deleted; ~13 GB to fetch again; rare); the M0 endpoint carry in private traces (needs the surface file to carry
  each range end's carry: after the merge with eng-s20); optsensors 6, daily 4/16, and rare schema items. Next: `eng-rel3`
  = eng-rel2 + eng-s21 + eng-s21-m0 (laptop).
- 2026-12-01 early: ENGINE RELEASE CANDIDATE `eng-rel3` (dddc67b4) = eng-rel2 (eng-rel1 + D-585 follow-ups + D-587 4.5.1)
  + eng-s21 (D-586/D-588 audit fixes) + eng-s21-m0 + D-589 (M0's range endpoints priced at the yield their sigma was read
  at; UUP 2026-09-24: twelve Nov-20 call asks within 5e-8 of the ask instead of 0.13-0.27 off). 16 conflict hunks in 9
  files resolved keeping both sides (CONFLICTS.md under evidence/phase1-rebuild/6.2/release-3/); the borrowed carry
  stays removed; overlay rules D-575+D-581+D-582+D-586; etha-first-chain requoted once with the binary's own output.
  Full workspace 603 passed / 0 failed; the M0 pin and kernel-contract tests pass; suite 177 passed. Checked by the
  coordinator: push, clean tree, hashes. Settled (the coordinator's earlier ruling: a label names the method):
  M0-ANALYTICS bumped to @1.3.0 because D-589 changes how M0 itself prices its endpoints (not only an input), pin test
  passing; the crates it touches re-run.
- 2026-12-01 about 02:45 MT: THE STOP POINT EVALUATION (owner). (1) Gamma-flip cover wording: "agreed" with the coordinator's
  recommendation: the flip's cover is a share of the open interest of the contracts WITH Greeks (the code since D-579);
  the no-Greeks share stays stated once, by D-228's `solved_open_interest_share`. Built as engine D-590 on `eng-rel3`
  (7587ce8d: definition text and comments; rides DLM-GREEK-EXPOSURE@2.3.0, already this release's; no value moves).
  (2) "i believe we can proceed with the canary": the canary is approved, at the draft's cost (about $23, 135
  node-hours; spend at 02:35 MT $286 of the $1,000 ceiling). Settled by the coordinator under that approval, by the
  plan's own text: (a) no prior sessions: plan line 6.4 already reads the history layer at 8.4 (a 252-session statistic
  cannot be measured from scattered days), so the history readings of the canary days are reported apart and no day's
  prior session is run; (b) the nightly moves to the new build with the release: `release.sh` hands every kind over and
  sets VYREON_CORE_DAILY_BUILD to the new build (no split is built), and the nightly is one day on one node a day, which
  is the canary's own scale ("no change reaches many nodes untested" is kept); the first build's nightly days are not
  better than the new build's (760a8760 is the build being replaced); (c) the old build 760a8760 is handed over, not
  withdrawn: its published days stay readable as the comparison; withdrawn before the sample plan (C-122); (d) the
  in-block reference check stays ON for the canary (draft item 4), the refcheck plan `all`.
- 2026-12-01 03:16 MT: CANARY QUEUED (plan 6.3). Core 2857954 released (14 migrations, 0071..0084; release.sh stopped once at
  step 3 on the replaced pod left Failed by the rollout, the new pod verified running the pushed digest, resumed `--from 4`;
  the lookup fixed, 18b9e55). Worker 7587ce8d+1470d281bb71 released (evidence `6.3/passed-7587ce8d.json`; push resumed
  `--from 2` after a 10-minute client timeout). Correction to settlement (c) above: the release WITHDREW 760a8760 (it had
  nothing queued: step 5's rule); withdrawal ends only claims, its published days stay readable, and the canary report reads
  them. 40 one-day blocks queued (`6.3/canary-days.txt`, sha256 in `6.3/SHA256SUMS`).
- 2026-12-01 03:17 MT: the backfill flag RESUMED (`vyreon-core backfill resume`). It had stood STOPPED since 2026-11-28 12:09
  MT (owner: the first build "is not carried to the end"), and while stopped the scaler starts no backfill block, the
  canary's included (scaler 0 of 40 claimable). Resuming starts only the canary's 40 blocks: nothing else was queued, the
  first build is withdrawn, standalone reference re-runs are off (VYREON_CORE_REFCHECK_RERUN_HOURS off). Ramp: one block
  first ("no real day published clean yet: one block at a time"). (Times in these entries were first written an hour
  early, from the laptop's UTC−7 clock; corrected to the owner's UTC−6.)
- 2026-12-01 04:25 MT: OWNER, on the canary: "if the canary finishes ok, youre good to proceed. ill ask for status
  updates when i can". Read by the coordinator as: 6.7's "the owner decides to proceed" given in advance, on the
  condition that the canary is OK, meaning (1) the 6.4 gate met on the REPRESENTATIVE days (95% on every object), (2) 6.5
  every value that moved explained by a plan line, (3) no engine fault that stops publication or hits a whole
  measurement, (4) cost per day in line with the draft. Then 8 (the build) under the $1,000 ceiling as it stands (if
  the full build's estimate plus the spend would pass it, the ceiling is the owner's: stop and ask, 2.10). NOT covered:
  7.2's deletion (the owner's word on that preview, "delete data" is never without the owner): the build does not wait
  on it unless the preview shows it must. A canary that is not OK: reported with its reasons, fixed by the plan's rules,
  re-run; the build does not start.
- 2026-12-01 09:30 MT: CANARY STOPPED ON ITS FIRST DAY (not OK: condition (3)). 2024-07-09 (job 30112, pod
  day-block-fnhvz-ztbz4) downloaded in 181 min and computed, then intent B's executor exited 2 ("H4 task absent") after a
  day summary COMPLETE_WITH_FAULTS: VS-Q05 and INT-ACT-TV15 faulted on all 63 assets (VS-V02 and SAI-G01 with Q05). Three
  release blockers, each traced in the engine's code (engine D-591): Q05's kernel pin left on the pre-D-582 digest;
  TV15's 15-/5-minute feed-check roles not marked OBSERVATION (D-587); the macro-prepare key (D-588) rebuilt at readback
  without the context file, so every day with a macro context stops. Pre-authorized actions taken: `vyreon-core backfill
  stop` 09:30 MT (systematic breakage), which also CANCELLED the 40 queued canary blocks (requeued after the fix with the
  same `canary --run`); the retry already leased (pod day-block-bkr4t) stopped on its own when core ended the lease. The
  nightly of 2026-11-30 (job 30153) runs on the same build and will fail the same way; the fix release's hand-over takes
  it. Evidence: `6.3/canary-30112-pod.log`; core job evidence 125. Fix: engine branch eng-s23 into eng-rel3, released
  through the gate as a blocker fix, then the canary re-run.

- 2026-12-01 12:30 MT: D-591 RELEASED AS A BLOCKER FIX (coordinator, under the standing pre-authorization). eng-s23 tested on
  the droplet (h3-act01, h3-asset, h3-macro, vyreon-cli: 241 passed, 2 failed on 9dffcedc). One failure confirmed the D-591
  release audit's finding (Codex): the three M0 method pins (M0-ANALYTICS, M0-GAMMA, M0-GAMMA-CHANGE) stale since 7587ce8d,
  whose D-590 doc-comment edit was never run against h3-asset; renewed with labels kept (33eb278a, D-591 (4); D-590 moves no
  value). The other, the lockstep's uncapped negative control, is scheduling-dependent (its capped case passed): fix list,
  not a blocker. eng-rel3 fast-forwarded to 33eb278a; release 33eb278a+f3d75c96c2a2 with evidence
  `6.3/passed-33eb278a.json`. The canary requeues on it against 760a8760 once it is live.

- 2026-12-01 16:30 MT: INTRINIO'S BULK-DOWNLOAD WARNING (replay files; their email of 2026-12-01). Core's job table: 2,802
  tape attempts over 883 sessions since 2026-11-17, most sessions downloaded 3-4 times (method recaptures, cancelled
  backfills, verify samples); since 2026-11-28 only the nightly's one session a day. Reply drafted for the owner (the
  system under development, production one download a day; nothing sent by the coordinator). Owner: no stored extracts
  ("we r going to ideally settle after phase 1 and stop needing to rebuild"). Consequence for the plan: a fix that changes
  the tape capture method makes the section 8 build download every session again; each such fix is held past phase 1 or
  Intrinio is told first, as the reply promises.

- 2026-12-01 17:15 MT: REPLAY-FILE BUDGET INSTEAD OF RULES ON METHOD CHANGES (owner). The 16:30 entry's "a capture-method
  change before the build needs Intrinio told first" is withdrawn (owner: "Why would we need to tell intrinio we had a method
  change"; their ask is not to download the same files repeatedly, "that does not mean 'you only get this one'"). Decided:
  a per-file budget, 12 replay files a trailing hour, the worker asking core before each file (the request budget's shape;
  engine and core, in the fix pass). No stored raw extracts (stands). Also decided: a second canary on the fix-pass release
  before the build ("another canary before the build is necessary").

- 2026-12-01 17:45 MT: THE OWNER REPLIED TO INTRINIO (text and their email in
  `~/claude-artifacts/correspondence/2026-12-01-intrinio-replay-downloads.md`). It asks them for their limits: bulk request
  budgets and windows, concurrent downloads and ranged requests, transfer allowances, link expiry, and whether bulk
  downloads count against the API limit. Their answer sets the replay-file budget's numbers (12 files an hour until then)
  and, if links get short, the relist count (8 per file today, `h3-replay/src/fetch.rs`).

- 2026-12-01 16:39 MT: THE CANARY IS ONE DAY; THE CENSUS WAITS FOR EVERY FIX (owner). The owner: "canary was supposed to
  be 1 small single day block just to make sure everything is working so at some point it became another census"; "can i
  ask that we make all outstanding and planned fixes, THEN do this census?". The plan of record (6.1, 2026-11-28) had named
  the 40-day comparison the canary; the coordinator did not flag the difference when the owner approved "the canary" on
  2026-12-01. Done: backfill stopped, 43 census blocks cancelled (day 1, 2024-07-09, published clean at 16:32 and stays as
  the canary's proof; 2024-07-10's ordered pass also completed). Order now: fix pass, one audited release, its one-day
  canary, then the census on that release, then section 7 and the build. Terms: canary and census defined apart.

- 2026-12-01 17:30 MT: THE CENSUS IS 20 DAYS (owner: "Can we also shrink the census to like 10-20 days not 40?", "Lets
  do 20"). Chosen by fixed rules before any run: 12 representative, the earlier day of each date range's random pair; 8 edge
  days covering the most lines, two overlapping B0/B1 (2025-12-10, 2025-12-16) for comparison with October. All 20 count
  toward the gate (20 is the smallest n where one miss per sensor per asset still meets 95%). Dropped edge days, each a
  single-case check provable on its frozen slice or on the build: 2024-07-16 (NVDA reference count), 2024-12-30 (EMB thin
  chain), 2025-07-10 (EMB IV60/IV90), 2025-12-05 (2-for-1 split), 2026-09-23 (UUP parity forward), 2026-09-25 (AMD
  five-session change), 2026-09-29 (QQQ V10), 2026-11-27 (U3, U14). List: `evidence/phase1-rebuild/6.1/census-20.txt`.

- 2026-12-01 17:50 MT: CENSUS ON FULL-INPUT DAYS; NOTHING VALIDATED WITH WORK OUTSTANDING (owner). The 17:30 set is replaced:
  14 gate days in 2026-10-23..2026-11-20 (every input present; 2026-11-12 + 13 drawn, seed 20261201) and 6 era days
  reported apart (owner chose option 2 over all 20 in the window). Ruling: one fix list; no validation pass while a line is
  open; "literally all" (owner) includes the trades API and the REPLACE tests. Priority now: clearing the backlog.

- 2026-12-01 16:50 MT: A CHECKSTOP BEFORE THE CANARY (owner): "please put in a checkstop before the canary. i.e. somewhere
  we have a discussion. I realize that might be somewhat not possible with me at a rig (might leave u waiting around a
  while) but the priority is getting all the not built/fixed/implemented things done". After the fix list is empty and
  its release is built and audited, the coordinator stops and discusses with the owner before the canary; waiting is
  accepted. Priority until then: the fix list.

- 2026-12-01 18:10 MT: NO INTRINIO DATA IN GIT (owner): "we cant hard build intrinio data into our github lol"; "if we
  ever swap off intrinio as a provider we legally have to strip intrinio data out". Measured: engine ~1,223 fixture files
  (~32 MB in the current tree), core ~234 (~2.7 MB), more in history. Decided: git keeps a manifest per fixture (name, the
  provider request that produces it, SHA-256); the bytes live in the private Spaces bucket under one prefix; tests fetch by
  name and check the hash; a missing fixture is re-fetched from the provider API ("download what we need via api when we
  need it") and checked; replay slices (not servable in pieces) are kept in Spaces once. Git history still holds old
  fixtures: rewriting it is a force-push, the owner's call, separately. On the fix list.

- 2026-12-01 18:40 MT: THE FIX-LIST AUDIT AND THE OWNER'S TEN CALLS. Four read-only reviews checked the 102-row fix list
  (`~/claude-artifacts/checks/fix-list-2026-12-01.md`) against current code (`checks/fix-audit-{E1-E35,E36-E70,core-both,
  tests}.md`): 202 items with group members; needed 69 (3 standing release steps), small value 60, done 5, moot 34, unsure
  24, owner 10; ~80% first recorded 2026-11-28 or later. Coordinator-verified: the Discord head-of-line block
  (`core-db/src/notice.rs` next_on), the 2% bin reconciliation gate still live (`h3-interval-source/src/consolidated.rs:111,
  476`, not on any list), NaN inputs in tests (`d588_range_bid.rs:58`, `change_zero_share.rs:102`), the LCG fixture
  (`h5-field/src/intraday.rs:613`), 242 REPLACE tags, GAMMA_ZERO withheld (`h3-g01/src/lib.rs:324`). Owner's calls
  ("Rest recommendations make sense"; FB/META: "if we can handle renamed assets then yes retire named date rule"; bars:
  "Daily bars from api is fine then"):
  1. FDRMT01 (E39/W1): publishes with a below-minimum flag as RMT01.
  2. M0-IV-PROFILE refit on fewer scenario members (E45b): the same measurement, member count stated.
  3. D-155, D-119 (E48b/c): stay with the family review after the build (W16).
  4. FB/META named-date withholding (E54.1, `h3-p01/src/lib.rs:12-16`, `h3-path/src/lib.rs:139`): retired; a rename is the
     asset key and its dated ticker spans; done = a test on the real FB->META bars of 2022-06-08/09 publishing the return.
  5. sigma across an adjustment with no contract image (E54.12): not a break; published with the adjustment noted, unless a
     contract image shows another instrument.
  6. point-in-time (E54.20/W2): current handling kept pending W2.
  7. CHARM_NOT_RESOLVED (E54.26): partial sum published with its count.
  8. daily bars from bulk files (E59b): struck; bars stay on the API.
  9. throughput (C14): measured and recorded now; fixed only where it risks the budget or the nightly deadline.
  10. git history with old Intrinio fixtures: rewritten only at a provider switch, unless a repository is public.
  Earlier the same evening: the replay slice for tests is kept once in Spaces (no API re-download of whole tapes).

- 2026-12-01 18:36 MT (time from `date`): CORRECTION. The times of this day's entries from "17:15" on were written without
  reading the clock (AGENTS.md: "Write a time only after `date`"); at 18:35 MT the fix list had already been written, so
  the entry stamped 18:40 was earlier than its stamp, and the others' times are approximate. Order of the entries is right.

- 2026-12-02 07:21 MT: THE OWNER'S CALLS ON THE CHECKSTOP LIST (asked early). (1) OCC ledger KEPT: "occ ledger was built to
  handle weird shit. this is another case where we r losing decisions and the reason behind them. We use free providers
  everywhere such as SEC for external checks. Intrinio is the primary provider yes, but free ones like FRED are fine." E28b-2
  is withdrawn; core's occ-adjustments.json stays; E28's "OCC's figure kept beside as an observation" is restored (S13). The
  coordinator had misapplied a 2026-10-13 rule; the memory is corrected. (2) D-682: "we arent launched yet so nothing is
  'live' so no break, just make it visible": no break; the source and the tape-to-API difference are stated on every value
  (built). (3) The droplet disk and capture alert: "go ahead": installed 13:21 UTC (vyreon-health-alert.timer, every 15 min;
  C-194). (4) D:\ compaction at the handoff only (WSL must exit). (5) The bulk-file budget: "not live yet so its fine";
  "12 days is way too long there has to be a better way": investigation started (carry the old tape caches forward where the
  reader's changes do not alter them, proven byte-identical on 2026-11-30's re-capture; option history before 2025-01-22 from
  the request-budget API instead of bulk files; the droplet seeds 2025-01-22..2026-11-30).

- 2026-12-02 07:40 MT: THE BUILD'S DOWNLOADS: ~1,282 FILES, NOT ~3,400 (`~/claude-artifacts/checks/build-acceleration.md`, read-only
  study, 74 small API requests). The @14 tape caches are served as stored (D-574 D3); only the quote-book era (2025-08-27..2026-11-20,
  308 sessions, 924 files) is re-captured; option history before 2025-01-22 via the API (~23,000 requests, 0 bulk files); 358
  snapshots by bulk; the droplet seeds the rest. ~107 h at 12/h, overlapping the compute. X51 corrected (the earlier "every cache
  re-captured, nightly degraded ~63 h" was wrong). The census re-captures its days first (~48 files).
