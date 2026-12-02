# Sensors: definitions of record

Each sensor's definition of record as the engine BUILDS it (plan line 4.12.2): its method label, what it measures, the
standard it follows, its inputs, its qualifiers and observation roles (D-570), its undefined cases in the numerical-domain
policy's terms (D-580; plan 4.12.8), what is NOT APPLICABLE by which outside fact (plan 6.0 (d)), and its state. A state
file: it says what the code does now; git holds its history.

**Code of record.** The engine's release line `eng-rel2` (ce8bef3a, read 2026-11-30): `eng-int2` (0fbd7120: eng-s9..s17
merged, D-569..D-582) with `eng-s18` (D-583: speed only, values identical, labels kept), `eng-s19` (D-584), `eng-s20`
(D-585) and `eng-s22` (D-587) merged. The entries were written from eng-int2's code and brought to eng-rel2 for what
D-584, D-585 and D-587 changed and for the 2026-11-30 sweep's list of places this file lagged
(`~/claude-artifacts/checks/decided-not-built-2026-11-30-sensors.md`). A `file.rs:line` citation is eng-int2's unless
marked `(rel2)`: on eng-rel2 many have drifted (the 4.12.6 test prune removed in-file test modules), and a State line
that says "BUILT on eng-int2" holds on eng-rel2 unless it names D-584, D-585 or D-587. Not described yet: `eng-s21`
(D-586, the release audit's fixes, in progress). Not released to production. **Every entry is BUILT, NOT VERIFIED ON A REAL
DAY** until the canary (plan 5.7, 6.1) runs on the release line; an entry whose definition the rebuild did not change
says so and names the first build's label, under which it published on the first build's days.

**How the entries were written.** Six read-only agents read the code by family against a fixed brief, each statement
with its code location (`crate/src/file.rs:line` on eng-int2) or marked "(DECISIONS only)"; the coordinator's second pass
checks them. Standards are cited, "from memory" where not re-read. Where the code and an engine decision or the earlier
map disagreed, the code is written here and the difference is listed under "Disagreements" in the entry and in the
section at the end. The earlier map of 2026-11-26 (a trace of engine fd319730: every reason site, the dependency graph,
the 2026-11-25 census read against it, the rules that could withhold on clean input) is kept as a record in
`docs/history/sensors-trace-2026-11-26.md`; most of the withholding rules it lists are retired (each entry here names
the decision that retired it).

## 0. Terms every entry uses

**States and census classes (plan 6.0, core C-104..C-121).** A reading is PUBLISHED; ABSENT (applicable, an input
missing; also a concept the filer did not report, NOT_REPORTED_BY_FILER, 6.0 (f)); UNDEFINED ON THE DAY (applicable,
arithmetically undefined on the day's data); ENGINE FAULT; NOT APPLICABLE (only by a dated fact outside the day's
computation: core's `NOT_APPLICABLE_FACTS` and `FILING_REGIMES`; an engine NOT_APPLICABLE derived from the day's own data
is counted ABSENT, 6.0 (d)); or BEFORE DATA BEGINS (6.0 (b), (g)). Core counts these reasons as UNDEFINED ON THE DAY:
NO_QUALIFYING_COHORT, ZERO_DENOMINATOR, ZERO_TOTAL_VOLUME, ZERO_POST_SESSION_EXPIRY_VOLUME, FLAT_HISTORY,
NUMERICAL_DOMAIN, SUB_RESOLUTION, NON_FINITE_RESULT, LOG_OF_NON_POSITIVE, SQRT_OF_NEGATIVE, ZERO_ELIGIBLE_OI_MASS,
ZERO_CALL_DENOMINATOR, ZERO_RV_DENOMINATOR, ZERO_REFERENCE_MEAN, ZERO_OPEN_INTEREST, ZERO_STRADDLE_COST,
ZERO_PRIOR_OI_DENOMINATOR, ZERO_BENCHMARK_VARIANCE, FLAT_LEVEL_RANGE (core `core-db/src/coverage.rs`
`UNDEFINED_ON_THE_DAY_REASONS`, C-120, C-121). INSUFFICIENT_ELIGIBLE and DEGENERATE_INPUT are counted ABSENT: each is
stated both for an undefined statistic and for a missing input, and a per-role decision is owed.

**Conditional roles (6.0 (h), decided by the owner 2026-11-28).** A role that exists only when another role's condition
holds is outside the completeness count when its condition does not hold, and those days are reported in their own
column. Core's list: DLM-UNUSUAL-CONTRACTS' shares (NO_FLAGGED_CONTRACTS); SAI-ACT01's and SAI-ACT01-INTRADAY's shares of
qualifying trades (ZERO_DENOMINATOR); CDD-EVENTS01's event anchors (NOT_APPLICABLE when no event fell in the window); and,
keyed by the role (`CONDITIONAL_ROLE_SUFFIXES`, counted at the grain `conditional`, C-121), the `.continuation_ratio`
roles of VS-P01, PATH-L01, PATH-L02, PATH-L03-L07, VS-P03, VS-O02 and VS-L01 and VS-O04's `native_expiry.path_efficiency`
stated ZERO_DENOMINATOR (the prior change, or the curve's movement, is zero), and DLM-GREEK-EXPOSURE's `gamma_flip_level`
and `gamma_flip_distance` stated NO_SIGN_CHANGE_WITHIN_20_PERCENT (engine D-585 (7), core C-124: a flip exists only when
the gamma profile changes sign inside spot ±20%). The condition role (the count, the event, the prior change, the
profile's sign `gamma.net_conventional`) is published. The rows keyed by sensor and reason (`CONDITIONAL_ROLES`, kept for
the counts made before the grain existed) class every piece of that sensor stating that reason: so every
ZERO_DENOMINATOR of SAI-ACT01 (its two TV roles included), SAI-ACT01-INTRADAY and PATH-L03-L07 (net-to-gross and the QV
ratios on a flat path included) is counted conditional, not UNDEFINED ON THE DAY; DLM-GREEK-EXPOSURE's row is exact (the
engine states the reason on the two flip roles only). Core C-121 and C-124 record it.

**Observations and qualifiers (D-570).** What a check measured is a role of visibility OBSERVATION: published beside the
values, never scored, outside coverage, never carrying qualifiers. A value role carries `qualifiers`, a list from the
fixed vocabulary LOWER_BOUND, UPPER_BOUND, PARTIAL_SAMPLE, DIFFERS_FROM_REFERENCE, THIN_INPUT, BELOW_75_COMPLETE,
BREAK_IN_SERIES, AS_CAPTURED, ADJUSTMENT_IN_WINDOW, SPECIAL_SETTLEMENT, PROVIDER_BASIS (`vyreon-sensors/src/lib.rs:121`),
in the form of the SDMX observation-status attribute (`CL_OBS_STATUS` 2.3; Vyreon's codes are its own). Only
BELOW_75_COMPLETE keeps a value out of coverage. A malformed qualifier list is that slot's engine fault.

**The numerical-domain policy (D-580, `h1-numerics/src/domain.rs`; IEEE 754 binary64).** A quantity computed in k
correctly rounded operations from operands of magnitude M is resolved only beyond γ_k·M, γ_k = k·u/(1 − k·u), u = 2^-53
(Higham, Accuracy and Stability of Numerical Algorithms, §2.2 and Lemma 3.1; from memory). At or below it a
denominator, spread or difference is zero and what needs it is UNDEFINED ON THE DAY; above it the value publishes however
small or large. Causes: ZeroDenominator (ZERO_DENOMINATOR), SubResolution (SUB_RESOLUTION), NonFinite
(NON_FINITE_RESULT), LogOfNonPositive, SqrtOfNegative; compensated sums (Neumaier); IEEE totalOrder; −0 published as +0.
Where it is wired: h5-derived's one NUMBER writer (a NaN or ∞ is WITHHELD NUMERICAL_DOMAIN, detail
`NON_FINITE_RESULT:<role>`), h5-field's and h5-company's writers (NUMERICAL_DOMAIN), DLM-UNUSUALNESS's robust scale, the
American IV's no-time-value test, the surface pipeline. **Not wired (owed per crate, D-580):** every h3 crate writes its
numbers directly (since D-584 (4) the five-session log changes of PATH-L02, VS-P03, VS-O02, VS-O03 and VS-L01 go through
`domain::div` and `ln`, but their bodies are still written directly); its body serialises through RFC 8785, which refuses NaN and ∞, so a non-finite value there fails the
whole body (ENGINE FAULT, never a silent value) instead of one role being UNDEFINED. Entries say which applies.

**Remaining withholdings without a ground.** Where an agent found a withholding that is none of absent, stamped for
another day or instrument, arithmetically undefined or conditional (a fixed threshold, a minimum count), the entry names
it; the guard census (plan 4.12.7) on the merged release line decides each.

## 1. Option-population quality, prices and paths, open interest and quote width

Read-only, through git objects of `/home/diggz/wt/eng-r1`, 2026-11-30. Paths are `crates/<crate>/src/<file>:line` on
eng-int2 unless stated. "Set C" = the slot containment reasons every base slot can state
(`h1-contract/src/lib.rs:32-72`: ENGINE_FAULT, PARENT_ENGINE_FAULT, PROVIDER_INPUT_MISSING, PROVIDER_COVERAGE_START,
CARRY_NOT_IDENTIFIED, and EMPTY_DELIVERED_POPULATION as a slot reason). None of the group's crates emits an
OBSERVATION role or any D-570 qualifier other than BELOW_75_COMPLETE and LOWER_BOUND (grep of the group's crates and
owners, PROVEN). Every h3 body in the group is a direct writer (D-580 "Not wired"): a non-finite value is refused by
the owner's own `finite`/`finite_bits` check or by RFC 8785 serialisation, failing the whole body (ENGINE FAULT).

**The option input shared by VS-Q01..Q05, VS-O01..O06, VS-OIJ01, VS-L01.** The provider's EOD option chain of T
(Intrinio option EOD prices; fill category `options`) after the closing-snapshot overlay
(`h2-option-source/src/quote_overlay.rs`, rules label `D-575+D-581+D-582`, `h2-option-source/OVERLAY_RULES`): closing
quotes from the 15:55 ET (12:55 on early closes) whole-market snapshot, a row absent from it has no closing quote
(D-071, D-072; `quote_overlay.rs:1-11`, `:95-112`); open interest from the snapshot where both list it (D-079;
`:430-432`); dead listings dropped (D-077, D-078; `:21-23`, `:1594-1640`); provider IV and Greeks as delivered, D-083
(B)'s band counted, never cleared (D-582; `:12-21`, `:1495-1497`, counts in `h2-engine/src/prepare.rs:65-67` and the
requote record `h2-engine/src/requote.rs:186-187`); rows under any root but the requested one removed from the book and
recorded `OBSERVED_ADJUSTED_ROOT` (D-581 4.10.8; `quote_overlay.rs:1910-1933`); a quote outside its own strike's
no-arbitrage bounds (Merton 1973, Hull ch. 11, less 1% of the session high) makes that row's quote, analytics, open
interest and volume Missing (D-575 4.10.9; `:1735-1819`, tolerance `BOUND_TOLERANCE` `:519`); a file whose quotes fit only
the session's own adjustment mapping is absent whole (`OBSERVED_LABELS_OF_ANOTHER_INSTRUMENT`, core P-11); on an
ex-date the image codes' open interest is absent (D-581 amended); every other check is recorded as an `OBSERVED_*`
code in the source identity (`:420-463`), never a role. The only book-level clearances left: PROVIDER_OI_INCOMPLETE
when the session is the first under a stated new root (D-167, `:1323-1325`) or holds no open interest at all after a
session that had some (D-255, `:1517-1520`). `faults.volume` and `faults.analytics` are never set on eng-int2 (PROVEN:
only `faults.oi = true` exists, `:1324`, `:1519`), so PROVIDER_VOLUME_INCOMPLETE / PROVIDER_ANALYTICS_COVERAGE come
only from older sealed sources or the owners' own all-rows-Missing tests.

---

### VS-Q01: Option-population support of the population the engine reads
- **Method:** `h2-q01-0.1.0` (`h3-asset/src/h4_quality.rs:300`; receipt check `h3-asset/src/q01_execution.rs:551,758`; science `VS-Q01@S64-3.0.0-reference-04-section-5.6`). Layer: base. Reader: `Reader::Other` (projected by its body schema; `vyreon-sensors/src/lib.rs:191`); release title retitled "Delivered option-population support" (`vyreon-sensors/src/lib.rs:181`). No private roles.
- **Measures:** Counts over the option population after the overlay: delivered rows, pages and pagination state; rows identity-eligible; the delivered roots, rights and native expiries; for each of 11 fields (open interest, volume, close bid/ask and sizes, provider IV, delta, gamma, theta, vega) the rows in each state PRESENT / NULL / MISSING / INVALID; and six joint masks (identity, two-sided quote, open interest, volume, provider IV, all four Greeks) (`h2-q01/src/lib.rs:23-43`, `:339-366`). Unit: counts. One session.
- **Standard:** none established (Vyreon's own population accounting; the four field states are D-182's / the canonical schema's). D-582 (converged, not STATED): the provider's analytics are counted as delivered and the open-interest state is the overlay's (a provider null stays NULL where nothing replaced it; D-118 4's converse).
- **Inputs:** the option input above (categories `options`, `quotes`); no parent (`vyreon-graph/src/lib.rs:76`).
- **Qualifiers and observations:** none.
- **Undefined on the day:** none in the code (integer counts). Non-finite: not reachable (counts).
- **Absent:** EMPTY_DELIVERED_POPULATION when zero rows were delivered (`h2-q01/src/lib.rs:383-389`); set C. Incomplete pagination is an error, not a reading (`:374-376`).
- **Not applicable:** none.
- **Retired here:** the overlay gates that used to clear fields this sensor counts: D-575 (1% unknown-OI gate, presence rule, 0.5% EOD agreement, D-125 1% volume gate, 25% analytics gate, `ex_date_unknown=` clear), D-576 4.4.7 (under-half snapshot no longer refused), D-582 (D-083 B band no longer clears IV/Greeks), D-581 4.10.8 (adjusted-root pending faults).
- **Remaining withholdings without a ground:** none found in the sensor. In its input: the overlay's per-row bound test carries a fixed tolerance (1% of the session high, `quote_overlay.rs:519`; D-112's ex-date soundness 1% of S, `:2243`, `:2273`).
- **State:** BUILT on eng-int2, NOT VERIFIED ON A REAL DAY (the canary); its counts changed by D-575, D-576, D-581, D-582 through the overlay (overlay rules `D-575+D-581+D-582`); the crate label is unchanged (`h2-q01-0.1.0`).
- **Disagreements:** (1) The registry's doc comment on the retitle (`vyreon-sensors/src/lib.rs:174-176`) still says Q01 counts the population with "provider analytics outside D-083 (B)'s band cleared"; the code no longer clears them (D-582; `quote_overlay.rs:12-21`). (2) The 4.12.5 CHANGED text (eng-s17) says "a row converted from an adjusted root to standard equivalents has its analytics cleared"; on eng-int2 no row is converted: other-root rows leave the book (`quote_overlay.rs:1910-1933`; D-581 integration note). (3) Old map (fd319730) gave no method label; the label of record is the crate version `h2-q01-0.1.0`.

### VS-Q02: Returned quote classification
- **Method:** `VS-Q02-QUOTE-CLASSIFICATION@1` (`h3-asset/src/h4_quality.rs:331`; `h3-q02/src/candidate_run.rs:371`). Layer: base. Reader: `EXPORT_SUPPORT` (`vyreon-sensors/src/lib.rs:192`). No private roles.
- **Measures:** Each delivered row's closing quote classified once: MISSING (either side null or missing) before INVALID (either side invalid, non-finite or negative) before CROSSED (bid > ask), LOCKED (bid = ask), VALID_TWO_SIDED (`h3-q02/src/lib.rs:58-85`); plus counts of rows with a returned / parseable quote time (two slots per row) and with a bid size / ask size (`:105-125`). Unit: counts. One session.
- **Standard:** locked (bid = ask) and crossed (bid > ask) as the market's terms (the locked/crossed quotation vocabulary of Reg NMS Rule 610(d); from memory, not re-read); the precedence order is Vyreon's own (kernel rule ids, `h3-asset/q02-spy-2026-09-18-kernel-contract.json`).
- **Inputs:** the option input above (closing bid/ask, sizes, quote times); parent VS-Q01 (`vyreon-graph/src/lib.rs:77`).
- **Qualifiers and observations:** none.
- **Undefined on the day:** none in the code (counts).
- **Absent:** EMPTY_DELIVERED_POPULATION when no row was delivered (`h3-q02/src/lib.rs:134-138`); set C.
- **Not applicable:** none.
- **Retired here:** D-576 4.4.7: a closing snapshot quoting under half the population is laid over, its unmatched rows counted MISSING here (`quote_overlay.rs:42-53`), where it used to refuse the source.
- **Remaining withholdings without a ground:** none found.
- **State:** BUILT on eng-int2, NOT VERIFIED ON A REAL DAY; definition unchanged by D-569..D-582 since the first build (label `VS-Q02-QUOTE-CLASSIFICATION@1`); its counts move with the overlay (D-575, D-576, D-581).
- **Disagreements:** none found.

### VS-Q03: Strict identity and registered challenges
- **Method:** `VS-Q03-STRICT-IDENTITY@1` (`h3-asset/src/h4_quality.rs:210`). Layer: base. Reader: `EXPORT_SUPPORT` (`vyreon-sensors/src/lib.rs:193`). No private roles.
- **Measures:** Whether every delivered row is one strict standard contract of the requested object, root and session: identity fields present, native root = requested root, expiry on or after T, strike finite and positive, no duplicate contract code, no duplicate (root, right, strike, expiry) cell (`h3-q03/src/lib.rs:70-115`, missing identity `:91`). Publishes `identity_gate_state` STRICT_OPTION_IDENTITY_PASS, the unique code and cell counts, and `challenge_state` with `challenge_matches` over a two-row registry (`:117-163`).
- **Standard:** contract identity per OCC's Options Symbology Initiative (root, expiry, right, strike; from memory, not re-read); the uniqueness tests and the challenge registry are Vyreon's own (D-439).
- **Inputs:** the option input above; parent VS-Q01 (`vyreon-graph/src/lib.rs:78`).
- **Qualifiers and observations:** none.
- **Undefined on the day:** none in the code.
- **Absent:** EMPTY_DELIVERED_POPULATION when no row was delivered (`h3-q03/src/lib.rs:117-121`); set C.
- **Not applicable:** none.
- **Retired here:** D-439 (before the rebuild): the NVDA 2024 split row matches nothing (`h3-q03/src/lib.rs:150-153`).
- **Remaining withholdings without a ground:** (1) One row failing strict identity (a duplicate code or cell, a wrong root, an expiry before T, a non-positive strike, a missing identity field) is a `Q03Error` that fails the whole slot (`h3-q03/src/lib.rs:94-108`; executed as an error, `h3-asset/src/h4_quality.rs:448-452`), so VS-Q03 is ENGINE_FAULT and every child (Q04, Q05, O01..O06, OIJ01, L01) PARENT_ENGINE_FAULT for that asset-day. The lens (Rules in force 6, "an absence touches only what is absent") would withhold only the offending rows; a duplicate code is ambiguous between instruments (a ground for those rows), the whole book is not. Whether real data reaches it after the overlay is not established. (2) The FB/META row of the registry (`OPT_FB_20220608`, `OPT_META_20220609`, `:154-158`) is a named-asset, named-date rule (Rules in force 5); here it only sets the published `challenge_state`, it withholds nothing in this sensor.
- **State:** BUILT on eng-int2, NOT VERIFIED ON A REAL DAY; definition unchanged by D-569..D-582 since the first build (label `VS-Q03-STRICT-IDENTITY@1`); D-581 4.10.8 means other-root rows no longer reach it.
- **Disagreements:** old map: "Registered challenges are the FB/META 2022 transition and the NVDA 2024 split" (`SENSORS.md` 2.1 item 3): the NVDA row is retired (D-439; `h3-q03/src/lib.rs:150-153`), only FB/META can match.

### VS-Q04: Represented dates and source clocks
- **Method:** `VS-Q04-CLOCK-REDUCTION@1` (`h3-asset/src/h4_quality.rs:364`). Layer: base. Reader: `EXPORT_SUPPORT` (`vyreon-sensors/src/lib.rs:194`). No private roles.
- **Measures:** Seven roles: the option and underlying represented dates (must be the same session, else an error), `represented_date_compatibility` EXACT_OPTION_AND_UNDERLYING_SESSION, `option_field_time_presence` (PRESENT / PARTIAL / NOT_EXPOSED over the rows' two quote-time slots), `underlying_field_time_presence` NOT_EXPOSED, `aware_time_parseability`, and `cutoff_eligibility` (true when no source clock, retrieval, provider-available or correction, is after the job's frozen cutoff) (`h3-q04/src/lib.rs:85-180`).
- **Standard:** Vyreon's own point-in-time convention (Rules in force 7; D-201 for the frozen cutoff); none published.
- **Inputs:** the option input above (quote times, capture clocks) and T's daily bar capture; parents VS-Q01, VS-Q03 (`vyreon-graph/src/lib.rs:79`).
- **Qualifiers and observations:** none.
- **Undefined on the day:** none in the code.
- **Absent:** `option_field_time_presence` and `aware_time_parseability` EMPTY_DELIVERED_POPULATION on an empty delivery (`h3-q04/src/lib.rs:160-161`; validator `result.rs:360-375`); `cutoff_eligibility` CLOCK_INCOMPATIBLE when a clock is after the cutoff (`lib.rs:118-122`, `:173-174`): stamped for another moment (census row 82: other instrument/moment); set C.
- **Not applicable:** none.
- **Retired here:** none.
- **Remaining withholdings without a ground:** one row with an INVALID quote-time field withholds the whole population's `option_field_time_presence` INVALID_REQUIRED_INPUT (`h3-q04/src/lib.rs:96-99`, `:162-163`) where the label could state the mix; a fixed rule (any one row), not established as a ground.
- **State:** BUILT on eng-int2, NOT VERIFIED ON A REAL DAY; definition unchanged by D-569..D-582 since the first build (label `VS-Q04-CLOCK-REDUCTION@1`).
- **Disagreements:** none found. **The frozen cutoff (answered 2026-12-02, fix list E55.1, read on eng-rel4 268f2420):** it is the run's own start, not T's close: `Clocks::now` stamps `frozen_cutoff` one microsecond after the wall clock when a day's run begins (`vyreon-cli/src/views.rs:157-160`, written to the run's `cutoff.json` and read back, `day.rs:734-737`); a republish reuses the day's published cutoff (`days.rs` `republish_options`); VS-Q04 receives it as `job.cutoff` (`h3-asset/src/h4_quality.rs:583-598`) and compares every source clock with it (`h3-q04/src/lib.rs:118-122`). So `cutoff_eligibility` states that every retrieval, provider-available and correction clock precedes the run's freeze: a consistency of the run, not the point-in-time rule of T's close (Rules in force 7 is applied at capture, e.g. `guards::company_cutoff`, `macro_cutoff`). It is false only for a clock later than the run's start, which an admitted source cannot carry (the reader refuses `retrieval_max > snapshot_cutoff`, `h4_run.rs:1563-1566`), so CLOCK_INCOMPATIBLE is unreachable in production (untested: no real case). One child reads it: VS-O06's production path returns an error, not a withholding, when it is not true (`h3-o06/src/probe.rs:129-131`); the O02, O03, O04, OIJ01 and L01 `probe` modules check it the same way.

### VS-Q05: Provider analytic support and provenance
- **Method:** `VS-Q05-ANALYTIC-PROVENANCE@2-D-582` (`h3-asset/src/h4_quality.rs:789`; kernel contract `h3-asset/q05-spy-2026-09-18-kernel-contract.json`). Layer: base. Reader: `Reader::Internal` (computed and stored, no role reaches readers; `vyreon-sensors/src/lib.rs:197`; D-397, D-101 ruling 2).
- **Measures:** For the provider's IV, delta, gamma, theta and vega: rows per field state (PRESENT / NULL / MISSING / INVALID), rows whose present value is exactly 0, rows with any and with all five analytics present; and the 12 provenance slots of the provider binding's descriptor, each PRESENT / NOT_EXPOSED / UNKNOWN (`h3-q05/src/lib.rs:71-145`).
- **Standard:** none established (counts of the provider's own analytics; D-582: as delivered, D-083 B's band counted beside them in the overlay statistics, not here).
- **Inputs:** the option input above (provider analytics as delivered); the binding's analytic provenance descriptor; parents VS-Q01, VS-Q03, VS-Q04 (`vyreon-graph/src/lib.rs:80`).
- **Qualifiers and observations:** none.
- **Undefined on the day:** none in the code. A present non-finite analytic is an error (`h3-q05/src/lib.rs:85-88`).
- **Absent:** EMPTY_DELIVERED_POPULATION on an empty delivery (`h3-q05/src/result.rs:106`); set C.
- **Not applicable:** none.
- **Retired here:** D-582 rows 1-2: the overlay no longer clears the provider's IV and Greeks outside D-083 (B)'s band (it counted them as engine-cleared MISSING before).
- **Remaining withholdings without a ground:** none found.
- **State:** BUILT on eng-int2, NOT VERIFIED ON A REAL DAY; changed by D-582 (label `@2-D-582`; was `VS-Q05-ANALYTIC-PROVENANCE@1`).
- **Disagreements:** 4.12.5's CHANGED entry (shared with VS-Q01) states converted adjusted-root rows clear their analytics: none is converted on eng-int2 (see VS-Q01). Old map label `@1` (`SENSORS.md` 2.1 item 5) is superseded.

### VS-P01: Current prices, returns and histories
- **Method:** `VS-P01-RAW-ADJUSTED-HIST63-CAP126@3-D-572` (`h3-asset/src/h4_p01.rs:15`). Layer: base. Reader: `EXPORT`; private roles `raw_close.history`, `adjusted_close.history` (`vyreon-sensors/src/lib.rs:198`).
- **Measures:** T's raw close and adjusted close (price), raw and adjusted one-session log returns and the adjusted five-session log return r5 = ln(C_T/C_{T−5}) (`h3-p01/src/lib.rs:496-530`); each as a 63-session history array ending at T (`:533-535`); the magnitude percentile of |r5| against the 126 sessions before T (ties half, D-101 ruling 1; `:537-551`) with its count, start, end and reference array; and the bounded continuation c·sgn(p)/(|c|+|p|) of r5 against r5 at T−5 (`:552-560`; `h1-numerics/src/lib.rs:53-55`). Adjusted prices are on the window's own basis, the product of the provider's later per-day factors anchored at T (D-024, D-072; `h3-p01/src/lib.rs:56-103`, `:142-161`).
- **Standard:** log returns, continuously compounded (market convention); the window basis is a cumulative per-day adjustment-factor back-adjustment (the CRSP-style cumulative factor convention, from memory, not re-read; Vyreon's D-024); the percentile is the mid-rank empirical distribution convention (D-572, from memory); the continuation is Vyreon's own convention (D-083); BELOW_75_COMPLETE's boundary is 40 CFR Part 50 App. K §2.3(a) (as cited by D-572, not re-read).
- **Inputs:** Intrinio daily stock prices (`get_security_stock_prices`, category `daily`), 132 sessions T included (`h3-p01/src/lib.rs:128-130`); no parent (`vyreon-graph/src/lib.rs:81`).
- **Qualifiers and observations:** BELOW_75_COMPLETE on a supported percentile when its eligible count is under ceil(0.75 × (126 − members before the listing advanced by 5)) (`h3-p01/src/result.rs:200`; `h3-p01/src/lib.rs:325-333`; `h3-asset/src/h4_p01.rs:54`). No other qualifier; no OBSERVATION.
- **Undefined on the day:** continuation ZERO_DENOMINATOR when T−5's r5 is exactly 0, own exact-zero test, not through `h1_numerics::domain` (`h3-p01/src/lib.rs:556-558`): a conditional role (6.0 (h)) on the prior r5; a non-finite log return or continuation DEGENERATE_INPUT (`:522`, `:557`), own test; the percentile INSUFFICIENT_ELIGIBLE with no eligible reference (`:550`; D-572: undefined on the day). −0 publishes +0 (`bounded_continuation` adds +0.0; D-580 witness UUP 2026-08-18, whose arithmetic is exactly this role's: ln of equal closes over a negative prior change). Non-finite elsewhere: the body fails RFC 8785 (ENGINE FAULT); per-role UNDEFINED owed (D-580).
- **Absent:** MISSING_REQUIRED_INPUT (no bar for a session, `:500`); INVALID_REQUIRED_INPUT (non-finite, non-positive or unordered OHLC, or a bar before one without a usable factor, marked 0 by `window_adjusted`, `:502-506`, `:56-103`); IDENTITY_CONFLICT (the bar's provider security id differs from T's: another instrument, `:501`); NO_PRIOR_HISTORY (no predecessor in the window, `:515`); INCOMPATIBLE_COMMON_SUPPORT (an endpoint withheld, `:524`, `:559`); WITHHELD_BY_CHALLENGE (below); set C.
- **Not applicable:** none.
- **Retired here:** D-572: the 95-of-126 floor (INSUFFICIENT_ELIGIBLE now only with no eligible reference); D-439 (before the rebuild): NVDA's 2024 split challenge.
- **Remaining withholdings without a ground:** (1) WITHHELD_BY_CHALLENGE on any return whose endpoint is FB 2022-06-08 or META 2022-06-09 (`h3-p01/src/lib.rs:12-16`, `:517-519`): a named-asset, named-date registry row (Rules in force 5: never on named assets), kept "until it is ruled on" (D-439). Inside the build's span (from 2022-05-27). (2) An unordered OHLC (high below open or close, low above them) withholds the close itself and every return using it (`:504-506`): the close was delivered; whether bar inconsistency is a ground is not established (census row 63 classed the tape analogue FIX).
- **State:** BUILT on eng-int2, NOT VERIFIED ON A REAL DAY; changed by D-572 (label `@3-D-572`; was `@2-D-404`).
- **Disagreements:** (1) Old map: INSUFFICIENT_ELIGIBLE "fewer than 95 eligible in CAP126" (`SENSORS.md` 2.2 item 1): now one (`h3-p01/src/lib.rs:296-299`, `:550`). (2) Closed on eng-rel2: the pinned kernel contract states `@3-D-572` and the method the owner runs (D-585 (6)); on eng-int2 it still stated `@1` and `cap126_minimum_eligible` 63. (3) D-577 4.9.5's BREAK_IN_SERIES on a restarted bar history is built only in the derived layer (`technical::break_in_series`; D-577); a VS-P01 history across a bar without a usable factor states INVALID_REQUIRED_INPUT on the earlier bars and carries no BREAK_IN_SERIES (grep, PROVEN: no such code in `h3-p01`).

### PATH-L01: Gap and intraday decomposition
- **Method:** `PATH-L01-RAW-PATH-HCONTEXT5-CAP126@4-D-572` (`h3-asset/src/h4_path.rs:15`). Layer: base. Reader: `EXPORT` (`vyreon-sensors/src/lib.rs:199`). No private roles.
- **Measures:** T's gap ln(O_T/C_{T−1}) and intraday return ln(C_T/O_T) on the window's D-024 basis (`h3-path/src/lib.rs:131-148`, `:357`; their sum equals the adjusted r1, checked to 1e-12, `:391-397`); for each, the five-session change (difference), its CAP126 magnitude percentile (ties half) with count, start, end and reference, and the bounded continuation against the change at T−5 (`:150-218`; roles `h3-path/src/result.rs:213-248`). Unit: log return.
- **Standard:** the decomposition r1 = gap + intraday is arithmetic; percentile and continuation as VS-P01 (D-572, D-083); none published for the context.
- **Inputs:** Intrinio daily stock prices; parent VS-P01 (`vyreon-graph/src/lib.rs:82`); span 133 sessions T included (`h3-path/src/lib.rs:165-167`).
- **Qualifiers and observations:** BELOW_75_COMPLETE on a supported percentile under ceil(0.75 × (126 − members before the listing advanced by 6)) (`h3-path/src/result.rs:146`; `h3-asset/src/h4_path.rs:63-66`).
- **Undefined on the day:** continuation ZERO_DENOMINATOR on an exactly zero prior change, own exact-zero test (`h3-path/src/lib.rs:204`), conditional (6.0 (h)) on the prior change; DEGENERATE_INPUT for a non-finite level or change (`:125-127`); percentile INSUFFICIENT_ELIGIBLE with no eligible member (`:199`). Non-finite elsewhere: body fails RFC 8785 (ENGINE FAULT); per-role UNDEFINED owed (D-580).
- **Absent:** NO_PRIOR_HISTORY, INVALID_REQUIRED_INPUT (non-positive or unordered raw OHLC on the window basis, `:117-124`, `:128-130`), WITHHELD_BY_CHALLENGE; set C.
- **Not applicable:** none.
- **Retired here:** D-572: the 95-of-126 floor.
- **Remaining withholdings without a ground:** (1) WITHHELD_BY_CHALLENGE for FB 2022-06-08 / META 2022-06-09 (`h3-path/src/lib.rs:139-141`), as VS-P01. (2) An unordered bar withholds its levels (`:117-124`), as VS-P01. (3) A window whose bars carry two provider security ids fails the whole slot (`:376-377`, ENGINE_FAULT), where VS-P01 states IDENTITY_CONFLICT per session; whether a rename's id change reaches it on real data (C-023: an Intrinio id changes on a rename) is not established. (4) The identity residual check (> 1e-12 absolute) faults the whole slot (`:397`).
- **State:** BUILT on eng-int2, NOT VERIFIED ON A REAL DAY; changed by D-572 (label `@4-D-572`; was `@3-D-404`).
- **Disagreements:** old map: "Conditions INFERRED to mirror P01" and label `@3-D-404` (`SENSORS.md` 2.2 item 2): the gap and intraday read the window's adjusted basis, not raw closes, despite "RAW-PATH" in the label (`h3-path/src/lib.rs:354-358`); reasons as above.

### PATH-L02: Current raw bar range
- **Method:** `PATH-L02-RAW-PATH-HCONTEXT5-CAP126@4-D-572` (`h3-asset/src/h4_path.rs:27`). Layer: base. Reader: `EXPORT_TEXT` (`vyreon-sensors/src/lib.rs:200`). No private roles.
- **Measures:** T's log high-low range ln(H_T/L_T) (`h3-path/src/lib.rs:136`); its five-session change as a log ratio ln(range_T/range_{T−5}) (`:150-157`); the CAP126 magnitude percentile, count, start, end, reference and bounded continuation of that change (roles `h3-path/src/result.rs:290-307`). Unit: log return; change dimensionless.
- **Standard:** the log high-low range is Parkinson's (1980) range input (from memory, not re-read); the context as VS-P01 (D-572, D-083).
- **Inputs:** Intrinio daily stock prices; parent VS-P01 (`vyreon-graph/src/lib.rs:83`); span 132 sessions.
- **Qualifiers and observations:** BELOW_75_COMPLETE as PATH-L01, members before the listing advanced by 5 (`h3-asset/src/h4_path.rs:63-66`).
- **Undefined on the day:** the change, through `h1_numerics::domain::div` and `ln` (D-584 (4); `h3-path/src/lib.rs:158-160` (rel2)): ZERO_DENOMINATOR for a zero range at T−5, LOG_OF_NON_POSITIVE for a zero range at T; continuation ZERO_DENOMINATOR on an exactly zero prior change (`:204`), conditional (6.0 (h)); DEGENERATE_INPUT on a non-finite value; percentile INSUFFICIENT_ELIGIBLE with none eligible. Non-finite elsewhere: RFC 8785 (ENGINE FAULT); per-role UNDEFINED owed (D-580).
- **Absent:** NO_PRIOR_HISTORY, INVALID_REQUIRED_INPUT; set C. (No challenge: the range reads one bar, `:136`.)
- **Not applicable:** none.
- **Retired here:** D-572: the 95-of-126 floor.
- **Remaining withholdings without a ground:** an unordered bar (`:117-124`); a mixed provider security id in the window faults the slot (`:376-377`); as PATH-L01.
- **State:** BUILT on eng-rel2, NOT VERIFIED ON A REAL DAY; changed by D-572 (label `@4-D-572`; was `@3-D-404`) and D-584 (4) (the log of a zero range, label rides); its pinned kernel contract states the method it runs (D-585 (6)).
- **Disagreements:** none on eng-rel2 (eng-int2 stated the log of a zero range ZERO_DENOMINATOR; D-584 (4) closed it).

### PATH-L03-L07: W21 close-path geometry
- **Method:** `PATH-L03-L07-W21-RAW-PATH-HCONTEXT5-CAP126@4-D-572` (`h3-asset/src/h4_daily_owner.rs:300`). Layer: base. Reader: `EXPORT`, `qv_hhi` PERSIST (`vyreon-sensors/src/lib.rs:201`).
- **Measures:** Over the last 22 closes (21 log increments r_i) on the window's D-024 basis (`h3-path/src/w21.rs:65-102`, `:487-490`): current drawdown ln(C_T/running peak); maximum drawdown (the most negative ln(C/running peak)); net-to-gross |Σr|/Σ|r|; positive quadratic-variation share Σ_{r>0} r²/Σr²; largest-increment share max r²/Σr²; QV time centroid Σ((i+0.5)/21)·r_i²/Σr²; QV HHI Σr⁴/(Σr²)². For the first six, the five-session change (difference), its CAP126 magnitude percentile (ties half) with count, start, end, reference, and the bounded continuation (`:265-369`). Units: log return (drawdowns) and dimensionless.
- **Standard:** maximum drawdown as the peak-to-trough decline (market convention, here in log terms); net-to-gross is Kaufman's efficiency ratio on log increments (from memory, not re-read); the QV shares and HHI are Vyreon's own (D-106). D-582 (converged, second pass, D-106 2.10): a five-session change compares both endpoints on the change's common adjustment basis, which the code does by one window basis for the whole span (`w21.rs:487-490`).
- **Inputs:** Intrinio daily stock prices; parent VS-P01 (`vyreon-graph/src/lib.rs:84`); span 153 sessions T included (`w21.rs:418`).
- **Qualifiers and observations:** BELOW_75_COMPLETE on a supported percentile under ceil(0.75 × (126 − members before the listing advanced by 26)) (`h3-path/src/w21_result.rs:112`; `h3-asset/src/h4_daily_owner.rs:332`).
- **Undefined on the day:** net-to-gross when Σ|r| is not positive, the four QV ratios when Σr² is not positive (a flat 22-close path): ZERO_DENOMINATOR by own exact test `gross > 0`, `q > 0` (`w21.rs:87-96`, the reason filled by `unwrap_or("ZERO_DENOMINATOR")` at `:270`, `:272`, `:518`); a change touching such a level states it too; continuation ZERO_DENOMINATOR on an exactly zero prior change (`:337`, `:356`), conditional (6.0 (h)) on the prior change (core's role row; core's sensor-level row also counts the flat-path ZERO_DENOMINATOR of net-to-gross and the QV ratios as conditional, section 0); DEGENERATE_INPUT on a non-finite change (`:274`); percentile INSUFFICIENT_ELIGIBLE with none eligible (`:351-357`). −0 publishes +0 (`bounded_continuation`, D-580). The resolution test of a computed prior change is OWED (D-580; `EPSILONS.md`). Non-finite elsewhere: RFC 8785 (ENGINE FAULT); per-role UNDEFINED owed (D-580).
- **Absent:** NO_PRIOR_HISTORY (fewer than 21 prior sessions or a calendar gap in the 22, `w21.rs:503-505`); INVALID_REQUIRED_INPUT (an unordered or non-positive bar in the 22, `:505-506`); set C.
- **Not applicable:** none.
- **Retired here:** D-572: the 95-of-126 floor.
- **Remaining withholdings without a ground:** (1) One unordered bar in the 22 withholds all seven levels of every window holding it (`w21.rs:505-506`), as VS-P01's bar test. (2) A mixed provider security id in the window faults the slot (`w21.rs:389-393`). (3) The exact-zero tests are D-580's ZeroDenominator only where the zero is exact; the resolution test is owed (D-580).
- **State:** BUILT on eng-int2, NOT VERIFIED ON A REAL DAY; changed by D-572 (label `@4-D-572`; was `@3-D-404`); D-580's −0 policy applies through `bounded_continuation`.
- **Disagreements:** (1) The brief and D-580 place the −0 witness (UUP 2026-08-18) with this sensor; the witness's arithmetic (`h1-numerics/tests/d580_negative_zero.rs`: ln(C_T/C_{T−5}) = 0 over a negative prior) is VS-P01's r5 continuation; it applies here only through the shared `bounded_continuation`. (2) The label says RAW-PATH; the closes are on the window's adjusted basis (`w21.rs:487-490`).

### VS-P03: Rolling realized-variation estimator family
- **Method:** `VS-P03-FIVE-ESTIMATOR-W5-W10-W21-W42-NUMPYVAR212@4-D-572` (`h3-asset/src/h4_daily_owner.rs:136`). Layer: base. Reader: `EXPORT` (`vyreon-sensors/src/lib.rs:202`). No private roles.
- **Measures:** Five annualised volatility estimators, each √(252·v) over windows of 5, 10, 21 and 42 sessions ending at T on the window's D-024 basis (`h3-p03/src/lib.rs:101-150`; `production.rs:281-317`): close-to-close v = mean(ln(C_t/C_{t−1})²) (zero mean); Parkinson mean(ln(H/L)²)/(4 ln 2); Garman-Klass mean(½ln(H/L)² − (2 ln 2 − 1)ln(C/O)²); Rogers-Satchell mean(ln(H/O)ln(H/C) + ln(L/O)ln(L/C)); Yang-Zhang var₁(overnight) + k·var₁(open-to-close) + (1−k)·RS, k = 0.34/(1.34 + (n+1)/(n−1)), var₁ NumPy's ddof = 1. For CC.W21: the five-session change ln(σ_T/σ_{T−5}), its CAP126 magnitude percentile with count, start, end, reference, and the bounded continuation (`production.rs:72-153`). Unit: annualised log-return volatility.
- **Standard:** Parkinson (1980), Garman and Klass (1980), Rogers and Satchell (1991), Yang and Zhang (2000) (from memory, not re-read); annualisation by 252 sessions (market convention); the context as VS-P01.
- **Inputs:** Intrinio daily stock prices; parent VS-P01 (`vyreon-graph/src/lib.rs:85`).
- **Qualifiers and observations:** BELOW_75_COMPLETE on the supported CC.W21 percentile under ceil(0.75 × (126 − members before the listing advanced by 26)) (`h3-p03/src/production_result.rs:154`; `h3-asset/src/h4_daily_owner.rs:168`).
- **Undefined on the day:** an estimator whose variance estimate is negative (Garman-Klass and Yang-Zhang can be) or non-finite is withheld NUMERICAL_DOMAIN (`h3-p03/src/lib.rs:144-147`; `production.rs:307`): a square root of a negative number (D-580's SqrtOfNegative), stated NUMERICAL_DOMAIN by own test; the CC.W21 change, through `domain::div` and `ln` (D-584 (4); `production.rs:76-78` (rel2)), ZERO_DENOMINATOR when σ_{T−5} is 0 and LOG_OF_NON_POSITIVE when σ_T is 0; continuation ZERO_DENOMINATOR on an exactly zero prior change (`:118`), conditional (6.0 (h)); percentile INSUFFICIENT_ELIGIBLE with none eligible (`:138-139`). Non-finite elsewhere: RFC 8785 (ENGINE FAULT); per-role UNDEFINED owed (D-580).
- **Absent:** NO_PRIOR_HISTORY (window short or with a calendar gap, `production.rs:168-169`); INVALID_REQUIRED_INPUT (a non-positive or unordered bar in the window, `:170-175`); set C.
- **Not applicable:** none.
- **Retired here:** D-572: the 95-of-126 floor.
- **Remaining withholdings without a ground:** one unordered bar withholds every window holding it (`production.rs:172-173`), as VS-P01; a mixed provider security id in the window faults the slot (`production.rs:200`).
- **State:** BUILT on eng-rel2, NOT VERIFIED ON A REAL DAY; changed by D-572 (label `@4-D-572`; was `@3-D-404`) and D-584 (4) (the log of a zero σ, label rides); its pinned kernel contract states the method it runs (D-585 (6)).
- **Disagreements:** (1) Old map: "close-to-close, Garman-Klass, Rogers-Satchell, Yang-Zhang" (`SENSORS.md` 2.2 item 5): five estimators, Parkinson included (`h3-p03/src/lib.rs:7-13`). (2) A negative variance estimate is labelled NUMERICAL_DOMAIN, not D-580's SqrtOfNegative (`lib.rs:144`).

### VS-P07: Underlying reported activity
- **Method:** `VS-P07-RAW-VOLUME-PRIOR63-HIST63@3-D-584` (`h3-asset/src/h4_daily_owner.rs:195` (rel2)). Layer: base. Reader: `EXPORT` (`vyreon-sensors/src/lib.rs:203`). No private roles.
- **Measures:** T's reported share volume and its log ratio to the median of the 63 sessions before it, ln(V_T/median(V_{T−63..T−1})), the median the 32nd of 63 sorted (`h3-p07/src/production.rs:84-115`); both as 63-session history arrays ending at T (`:146-171`; roles `production_result.rs:7-12`). Volumes on the window's split-consistent D-024 basis (`production.rs:124-125`). Units: shares; dimensionless.
- **Standard:** Vyreon's own convention (relative volume against a 63-session prior median; none published).
- **Inputs:** Intrinio daily stock prices (volume field); parent VS-P01 (`vyreon-graph/src/lib.rs:86`).
- **Qualifiers and observations:** none (no BELOW_75_COMPLETE: no count beside the median).
- **Undefined on the day:** ratio LOG_OF_NON_POSITIVE when T's volume is 0 (the log of zero; D-584 (4), `production.rs:111-113` (rel2)) and ZERO_DENOMINATOR when any prior volume is 0 (`:105-108` (rel2)), own exact tests; NUMERICAL_DOMAIN on a non-finite log (`:112-113`). Non-finite elsewhere: RFC 8785 (ENGINE FAULT); per-role UNDEFINED owed (D-580).
- **Absent:** volume MISSING_REQUIRED_INPUT (null or missing field, or no bar, `:46`, `:148-151`); INVALID_REQUIRED_INPUT (invalid or negative, or marked by an unknown split ratio, `:42-48`; `h3-p01/src/lib.rs:85-92`); ratio NO_PRIOR_HISTORY when any of the 63 prior sessions has no bar (`production.rs:153-161`); set C.
- **Not applicable:** none.
- **Retired here:** none.
- **Remaining withholdings without a ground:** (1) The ratio needs all 63 prior volumes present and valid (`production.rs:90-103`, `:153-161`): one missing or invalid prior session withholds it, where the median of the priors present is defined (D-572: "every history statistic publishes from its arithmetic minimum with its count beside it"). (2) Any prior volume of exactly 0 withholds the ratio ZERO_DENOMINATOR (`:105`) though the denominator is the median, which a zero among the priors does not make zero: no arithmetic ground.
- **State:** BUILT on eng-rel2, NOT VERIFIED ON A REAL DAY; changed by D-584 (4) only (label `@3-D-584`; the first build's `VS-P07-RAW-VOLUME-PRIOR63-HIST63@2`): T's zero volume is LOG_OF_NON_POSITIVE; its pinned kernel contract states that method (D-585 (6)). No real zero-volume day of the 64 is known: untested.
- **Disagreements:** D-572 (Rules in force 6) states every history statistic publishes from its arithmetic minimum with its count beside it; VS-P07's prior-63 median was not converted (D-572's list names P01, P03, PATH, PD01 and the option owners; `h3-p07/src/production.rs:84-115`).

### SAI-PD01: Multi-horizon price displacement
- **Method:** `SAI-PD01-ADJUSTED-ROBUST-CAP126@4-D-572` (`h3-asset/src/h4_daily_owner.rs:241`). Layer: base. Reader: `EXPORT` (`vyreon-sensors/src/lib.rs:204`). No private roles.
- **Measures:** For horizons h = 1, 5, 21: u_h = ln(C_T/C_{T−h}) on adjusted closes (window basis, `h3-pd01/src/production.rs:68-98`, `:294`), standardised against the h-displacements ending at the 126 sessions before T: z_h = (u_h − median)/(1.4826·MAD) (`:140-152`); `max_abs_z` the largest |z_h| and `argmax_horizon` its h (ties to the shorter, `:185-191`, `:303-322`); per horizon the count, start, end and reference array (`production_result.rs:112-210`). Unit: standardised score.
- **Standard:** the robust z with the MAD scaled by 1.4826 = 1/Φ⁻¹(0.75) (Iglewicz and Hoaglin 1993, as D-572 cites it; from memory, not re-read); the horizons and the reduction are Vyreon's own.
- **Inputs:** Intrinio daily stock prices; parent VS-P01 (`vyreon-graph/src/lib.rs:87`); span 148 sessions (`production.rs:200`).
- **Qualifiers and observations:** BELOW_75_COMPLETE on a supported z_h under ceil(0.75 × (126 − members before the listing advanced by h)) (`production_result.rs:133`; `h3-asset/src/h4_daily_owner.rs:274`); `max_abs_z` and `argmax_horizon` carry it when any horizon does (`production_result.rs:137-158`).
- **Undefined on the day:** z_h DEGENERATE_INPUT when the scale is exactly 0 (one reference, or all at the median; `production.rs:157-158`), own exact test, no resolution test; INSUFFICIENT_ELIGIBLE with no reference (`:155-156`); NUMERICAL_DOMAIN when z or u is non-finite (`:95-97`, `:159-160`); the reduction states the first of its horizons' reasons in a fixed order (`:310-321`). Non-finite elsewhere: RFC 8785 (ENGINE FAULT); per-role UNDEFINED owed (D-580).
- **Absent:** NO_PRIOR_HISTORY, INVALID_REQUIRED_INPUT (non-positive or unordered adjusted OHLC, `:84-90`), MISSING_REQUIRED_INPUT (reduction order); set C.
- **Not applicable:** none.
- **Retired here:** D-572: the 95-of-126 floor; the z from two references with a positive MAD.
- **Remaining withholdings without a ground:** (1) An unordered bar withholds its displacement (`:84-90`), as VS-P01. (2) A mixed provider security id faults the slot (`:254-261`).
- **State:** BUILT on eng-int2, NOT VERIFIED ON A REAL DAY; changed by D-572 (label `@4-D-572`; was `@3-D-404`).
- **Disagreements:** (1) Rules in force 6 (D-572 with D-580): "no threshold ... withholds a z whose scale is resolvable, the scale recorded beside it ... a scale at or below its values' floating-point resolution being zero". PD01 publishes no scale, MAD or median beside z (roles `production_result.rs:10`; they stay in the probe, `production.rs:29-31`) and tests the scale for exact zero only (`:148`, `:157`): a sub-resolution MAD gives a published z of any size (the TIP case of DLM-UNUSUALNESS). D-580 built the resolution test for DLM-UNUSUALNESS only. (2) The engine holds two robust-z scales: PD01's 1.4826·MAD alone, DLM-UNUSUALNESS's max(1.4826·MAD, q90/1.6449) (D-572's "scale of record"); not a code defect, stated for the family review. (3) A zero scale is DEGENERATE_INPUT, which core's UNDEFINED list does not hold (census counts it ABSENT).

### VS-O01: Delivered lattice topology
- **Method:** `VS-O01-STRICT-LATTICE-TYPE7@2` (`h3-asset/src/h4_quality.rs:887`). Layer: base. Reader: `EXPORT` (`vyreon-sensors/src/lib.rs:205`). No private roles.
- **Measures:** The standard contracts' lattice: delivered eligible rows, unique contracts, roots, rights, native expiries and raw strikes; per (root, expiry) cell the count of gaps between adjacent unique strikes and their minimum, type-7 p25, median, p75, p90 and maximum (`h3-o01/src/lib.rs:182-268`; roles `result.rs:17-26`). Unit: counts; strike.
- **Standard:** type-7 quantiles (Hyndman and Fan 1996; from memory, not re-read); the lattice description is Vyreon's own.
- **Inputs:** the option input above; parents VS-Q01, VS-Q03, VS-Q04 (`vyreon-graph/src/lib.rs:88`).
- **Qualifiers and observations:** none.
- **Undefined on the day:** a cell with one strike has no gap: its summary WITHHELD INSUFFICIENT_ELIGIBLE, its count 0 published (`h3-o01/src/lib.rs:244-256`; `result.rs:153`, `:172`); arithmetically undefined, stated with a code core's UNDEFINED list does not hold. Non-finite: RFC 8785 (ENGINE FAULT); per-role UNDEFINED owed (D-580).
- **Absent:** EMPTY_DELIVERED_POPULATION (`lib.rs:180-183`); PROVIDER_STRIKE_LABELS on the strike roles (5-7) when the source's sealed faults name it (`result.rs:291-301`; `probe.rs:35`), which no source requoted under `D-575+D-581+D-582` seals (`quote_overlay.rs:1818`); set C.
- **Not applicable:** (1) a (root, expiry) cell of the rectangular axes with no strike (`lib.rs:205-212`): with one root after D-581 every listed expiry has strikes, so not reachable on requoted sources; (2) a delivery of adjusted-root rows only: strike-gap roles NOT_APPLICABLE (D-478; `lib.rs:184-197`, `result.rs:258-263`), unreachable after D-581 removes those rows. Both are decided from the day's own data, which census 6.0 (d) reclassifies as ABSENT.
- **Retired here:** D-575 4.10.9 (third pass): the book-level strike-label fault (D-391's 5%); the code path that withholds on it remains, dormant.
- **Remaining withholdings without a ground:** one row failing strict identity fails the slot (`lib.rs:117-147`), as VS-Q03.
- **State:** BUILT on eng-int2, NOT VERIFIED ON A REAL DAY; definition unchanged by D-569..D-582 (label `@2`); its population moves with D-575, D-581 (no converted rows; `converted_code`, `lib.rs:35-44`, now dormant).
- **Disagreements:** old map: "INSUFFICIENT_ELIGIBLE for a strike-gap statistic without enough strikes (threshold not read)" (`SENSORS.md` 2.3 item 1): the threshold is one gap (two strikes) (`lib.rs:233-256`).

### VS-O02: Reported OI scale and concentration
- **Method:** `VS-O02-CURRENT-NATIVE-CELL-OI+H-CONTEXT5@6-D-575` (`h3-asset/src/h4_o02.rs:25`). Layer: base. Reader: `EXPORT` (`vyreon-sensors/src/lib.rs:206`). No private roles.
- **Measures:** Over the standard contracts' native cells (root, right, strike, expiry) weighted by reported open interest (`h3-o02/src/lib.rs:113-243`): counts eligible / missing / invalid / explicit zero; the reported OI total; call and put shares; cell HHI Σs²; effective count 1/HHI; top share; normalised Shannon entropy −Σ s ln s / ln(n positive). Context for the total (five-session log ratio) and the HHI (five-session difference): the change, its CAP126 magnitude percentile (ties half) with count, start, end, reference, and the bounded continuation (`history.rs:209-321`). Across a clean n-for-1 split totals before the ex-date are multiplied by n; an ex-date endpoint is compared as measured (D-161, D-575 4.10.3; `h3-asset/src/h4_o02.rs:196-221`); `adjustment_note` beside the readings (D-575 4.10.10; `:190`). Units: open-interest contracts; dimensionless.
- **Standard:** the Herfindahl-Hirschman index and its inverse as an effective count (concentration convention, e.g. the US Horizontal Merger Guidelines; from memory, not re-read); normalised entropy H/ln n (Shannon; from memory); OCC By-Laws Art. VI §11A for the split factor (D-575, not re-read here). Open interest dated T is the previous close's (OCC start-of-day count, D-026, D-581; from memory).
- **Inputs:** the option input above; parents VS-Q01, VS-Q03, VS-Q04 (`vyreon-graph/src/lib.rs:89`); history: the asset's own VS-O02 history-endpoint bodies of the 131 sessions before T recomputed in the day (`h4_o02.rs:31-89`, `history.rs:323`).
- **Qualifiers and observations:** LOWER_BOUND on `reported_oi_total` where some rows state a count and some do not (null or overlay-unknown) (`lib.rs:226`; `result.rs:163-165`; D-575 4.3.1); BELOW_75_COMPLETE on a supported percentile under ceil(0.75 × (126 − members before the option series start advanced by 5)) (`temporal_result.rs:127`; `history.rs:15-20`; `h4_o02.rs:176-179`).
- **Undefined on the day:** the six shares and concentrations ZERO_ELIGIBLE_OI_MASS when the total is 0 (0/0; `lib.rs:230-232`, `result.rs:181-185`), own exact test; the total's change, through `domain::div` and `ln` (D-584 (4); `history.rs:233-238` (rel2)), ZERO_DENOMINATOR when T−5's total is 0 and LOG_OF_NON_POSITIVE when T's is 0; continuation ZERO_DENOMINATOR on an exactly zero prior change (`history.rs:254-267`), conditional (6.0 (h)); percentile INSUFFICIENT_ELIGIBLE with none eligible (`:300`). Non-finite: RFC 8785 (ENGINE FAULT); per-role UNDEFINED owed (D-580).
- **Absent:** PROVIDER_OI_INCOMPLETE on all eleven current roles when no row states a count (null, invalid or cleared; D-478; `lib.rs:225`, `result.rs:142-143`); EMPTY_DELIVERED_POPULATION; PROVIDER_INPUT_MISSING for a history session not delivered (`h4_o02.rs:128-141`); NO_PRIOR_HISTORY before the series; WITHHELD_BY_CHALLENGE (members before a CORPORATE_ACTION history terminal, `h3-calendar/src/lib.rs:276-280`; HHI before an ex-date whose split merged cells, `h4_o02.rs:213-219`: another partition); set C.
- **Not applicable:** none.
- **Retired here:** D-572: the 95-of-126 floor; D-575 4.1.4/4.3.1: the 1% unknown-mass gate (now LOWER_BOUND), 4.10.3: an ex-date endpoint with supported open interest no longer refused.
- **Remaining withholdings without a ground:** (1) One row failing strict identity faults the slot (`lib.rs:126-150`), as VS-Q03. (2) Opposite direction: normalised entropy is published 0 when one cell holds all the mass (`lib.rs:234-239`), where H/ln n is 0/0: a value set by convention where the arithmetic is undefined.
- **State:** BUILT on eng-rel2, NOT VERIFIED ON A REAL DAY; changed by D-572 (members, minimum 1), D-575 (LOWER_BOUND, ex-date compared, adjustment note; label `@6-D-575`), D-584 (4) (the log of a zero total, label rides).
- **Disagreements:** (1) Old map: method `VS-O02-CURRENT-NATIVE-CELL-OI@1` at `h4_history_endpoint.rs:517` (`SENSORS.md` 2.3 item 2): that is the history-endpoint body's label (still `@1`, `h3-asset/src/h4_history_endpoint.rs:517`); the sensor's is `h4_o02.rs:25`. Old map lists SOURCE_CLOCK_AFTER_CUTOFF (`temporal_result.rs:404`): on eng-int2 the code appears only in test modules (`history.rs:680`, `temporal_result.rs:420`, both after `mod tests`). (2) The pinned kernel contract still states the context as `MAGNITUDE_CAP126_FIXED_SPAN_MIN95` beside `minimum_eligible` 1 (`h3-asset/o02-spy-2026-09-18-kernel-contract.json`). (3) The change and shares over a LOWER_BOUND total carry no qualifier (D-575 "Not built" for shares; the change is not named there).

### VS-O03: OI marginal strike and DTE geometry
- **Method:** `VS-O03-WEIGHTED-MARGINALS-CHANGE5@4-D-581` (`h3-asset/src/h4_o03.rs:13`). Layer: base. Reader: `EXPORT`, prefix `spot_log_moneyness` PERSIST (`vyreon-sensors/src/lib.rs:207`).
- **Measures:** For combined, call and put contracts with positive open interest, on the raw-strike and calendar-DTE axes: OI-weighted q10, q25, median, q75, q90 (cumulative-weight selection: the first coordinate whose cumulative weight reaches p·total, ties by stable source id; `h1-numerics/src/order.rs:58-104`) and the OI shares at or below q10 and at or above q90 (`h3-o03/src/lib.rs:174-240`); 42 roles. The call and put raw-strike medians' five-session change ln(median_T/median_{T−5}), T−5's quantiles translated through an adjustment's image (a whole split's strike rule or a strike reduction d) when one lies in (T−5, T], compared as measured when it is T−5 itself (D-581; `h3-asset/src/h4_o03.rs:150-167`; `production.rs:253-281`). Units: strike; calendar days; dimensionless.
- **Standard:** weighted inverse-CDF quantile (no interpolation; the inverted empirical distribution, Hyndman and Fan type 1 in weighted form; from memory, not re-read); translation through OCC By-Laws Art. VI §11A(d)(i),(h) and Rule 2803 (D-581; not re-read).
- **Inputs:** the option input above at T and T−5; T's and the ex-date's daily bars for a split's factor; parents VS-O02, VS-P01, VS-Q01, VS-Q03, VS-Q04 (`vyreon-graph/src/lib.rs:90`).
- **Qualifiers and observations:** none (D-581: ADJUSTMENT_IN_WINDOW not built).
- **Undefined on the day:** a population with no positive open interest: its seven roles INSUFFICIENT_ELIGIBLE (zero total weight; `production.rs:240-247`), a code core's UNDEFINED list does not hold; the change, through `domain::div` and `ln` (D-584 (4); `production.rs:270-272` (rel2)), ZERO_DENOMINATOR when T−5's median is 0 and LOG_OF_NON_POSITIVE when the ratio is not positive (strikes are positive, so reachable only through a translated non-positive strike). Non-finite: RFC 8785 (ENGINE FAULT); per-role UNDEFINED owed (D-580).
- **Absent:** EMPTY_DELIVERED_POPULATION (T or T−5 delivered empty); PROVIDER_OI_INCOMPLETE (every row's open interest Missing at an endpoint, `lib.rs:228-229`, `production.rs:243-244`, `:274`); PROVIDER_INPUT_MISSING (T−5 not delivered, D-481; `:262-264`); WITHHELD_BY_CHALLENGE on the two changes when an adjustment without an image (or two) lies in [T−5, T] (D-581; `production.rs:262`, `:268`; `h3-asset/src/catalogue.rs:67-79`); set C.
- **Not applicable:** none.
- **Retired here:** D-581: the challenge of every change across a known adjustment strictly inside (T−5, T) (D-162, D-163; audit 3b), now translated; the ex-date on T included.
- **Remaining withholdings without a ground:** one row failing strict identity faults the slot (`lib.rs:128-152`), as VS-Q03.
- **State:** BUILT on eng-rel2, NOT VERIFIED ON A REAL DAY; changed by D-581 (label `@4-D-581`; was `@3`) and D-584 (4) (the log of a non-positive ratio, label rides).
- **Disagreements:** (1) Old map: "WITHHELD_BY_CHALLENGE: a registered challenge covers T−5..T" (`SENSORS.md` 2.3 item 3): now only an adjustment without an image (D-581). (2) The registry's `spot_log_moneyness` PERSIST prefix names no role of this body (roles `oi_marginal.*` and the two changes; `production.rs:248-281`): vestigial. (3) D-581's finding stands unbuilt: on an ex-date T the provider's open interest is the previous close's on the old codes; D-581 amended makes the image codes' open interest absent in the overlay, so a change with T = ex-date compares the translated T−5 book with the old codes' previous-day counts (D-581 "Finding").

### VS-O04: Native-expiry OI allocation
- **Method:** `VS-O04-NATIVE-EXPIRY-TV-CAP126@6-D-575` (`h3-asset/src/h4_o04.rs:19`). Layer: base. Reader: `EXPORT`, `native_expiry.path_efficiency` PERSIST (`vyreon-sensors/src/lib.rs:208`).
- **Measures:** Open interest per native expiry: expiry count, totals and shares, and the shares of five DTE bands 0-7, 8-30, 31-90, 91-180, 181+ (`h3-o04/src/lib.rs:198-224`); the five-session total-variation distance ½Σ|s_T − s_{T−5}| over the persistent set (expiries listed at T−5 still alive at T, D-028; `history_production.rs:99-133`); path efficiency TV(T, T−10)/(TV(T, T−5) + TV(T−5, T−10)) on one support (D-042; `:236-251`); the TV's CAP126 magnitude percentile with count, start, end and reference (roles `production_result.rs:14-26`). Units: contracts; dimensionless.
- **Standard:** total-variation distance between discrete distributions (half the L1 distance; from memory); path efficiency is Vyreon's own (D-042).
- **Inputs:** the option input above; the asset's own VS-O04 curve endpoints of the 131 sessions before T recomputed in the day; parents VS-O02, VS-Q01, VS-Q03, VS-Q04 (`vyreon-graph/src/lib.rs:91`).
- **Qualifiers and observations:** BELOW_75_COMPLETE on a supported percentile under ceil(0.75 × (126 − members before the option series start advanced by 5)) (`production_result.rs:282`; `history_production.rs:157-162`).
- **Undefined on the day:** shares ZERO_DENOMINATOR when delivered totals are all 0 (`production_result.rs:146-151`); expiry roles INSUFFICIENT_ELIGIBLE with no positive open interest (`:141-145`); the TV INSUFFICIENT_ELIGIBLE when an endpoint has no expiry with open interest (`history_production.rs:126-128`) and NO_PERSISTENT_EXPIRY when the persistent set is empty (`:131`); efficiency ZERO_DENOMINATOR when both TVs are 0 (`:246-247`), conditional (6.0 (h)) on the two TVs; percentile INSUFFICIENT_ELIGIBLE with none eligible. INSUFFICIENT_ELIGIBLE and NO_PERSISTENT_EXPIRY are not in core's UNDEFINED list. Non-finite: RFC 8785 (ENGINE FAULT); per-role UNDEFINED owed (D-580).
- **Absent:** PROVIDER_OI_INCOMPLETE (every row's open interest Missing, `production_result.rs:263-271`; or an expiry of the persistent set with no stated count at either endpoint, D-517, `history_production.rs:120-125`, `lib.rs:301-306`); EMPTY_DELIVERED_POPULATION; PROVIDER_INPUT_MISSING (a history session not delivered); NO_PRIOR_HISTORY and WITHHELD_BY_CHALLENGE (members before a CAPTURED_HISTORY_START or CORPORATE_ACTION terminal, `history_production.rs:157-168`); set C.
- **Not applicable:** none.
- **Retired here:** D-572: the 95-of-126 floor; D-575 4.10.3: an ex-date endpoint with supported open interest no longer refused (DECISIONS only: not traced in `h3-o04`).
- **Remaining withholdings without a ground:** one row failing strict identity faults the slot (`lib.rs:137-158`), as VS-Q03.
- **State:** BUILT on eng-int2, NOT VERIFIED ON A REAL DAY; changed by D-572, D-575 (label `@6-D-575`; was `@4-D-517`).
- **Disagreements:** (1) 4.12.5 second pass (D-118 6's converse): "an empty reference or an endpoint before the history names the series terminal's own reason": the members do (`history_production.rs:157-168`), but `reference_start`/`reference_end` with no eligible member always state NO_PRIOR_HISTORY, also after a CORPORATE_ACTION terminal (`production_result.rs:243-258`). (2) The pinned kernel contract still says `CAP126_FIXED_SPAN_MIN95_MAGNITUDE_MIDRANK` beside `minimum_eligible_count` 1 (`h3-asset/o04-spy-2026-09-18-kernel-contract.json`). (3) Old map label `@4-D-517` (`SENSORS.md` 2.3 item 4); the history-endpoint body is still `VS-O04-NATIVE-EXPIRY-CURVE@2-D-517` (`h4_history_endpoint.rs:766`). (4) Totals over rows of unknown count carry no LOWER_BOUND (D-575 built it for VS-O02 and VS-O06 only).

### VS-OIJ01: Joint reported-OI field
- **Method:** `VS-OIJ01-JOINT-GRID-CMI-COMPAT-TV-CONTEXT5@5-D-575` (`h3-asset/src/h4_oij01.rs:15`). Layer: base. Reader: `EXPORT` (`vyreon-sensors/src/lib.rs:209`). No private roles.
- **Measures:** The open-interest distribution on a fixed 2 × 5 × 5 grid: right; log moneyness k = ln(K/S) against T's raw close, bands at −0.15, −0.05, 0.05, 0.15; DTE bands at 7, 30, 90, 180 days (`h3-oij01/src/lib.rs:15-31`, `:300-330`): the 50 cell probabilities and the three marginals, cell HHI, effective count 1/HHI, and the conditional mutual information I(moneyness; DTE | right) in nats (`:180-213`); against T−5: the joint, right, moneyness and DTE total-variation distances and the residual max(0, joint − max of the three) over the persistent expiries (D-001; `deformation.rs:131-195`); the joint TV's CAP126 magnitude percentile with count, start, end and reference (roles `production_result.rs:12-32`).
- **Standard:** conditional mutual information (Cover and Thomas, *Elements of Information Theory*; from memory, not re-read); total-variation distance (half L1); the grid and the compatibility rule are Vyreon's own (D-001).
- **Inputs:** the option input above; T's raw close (VS-P01); the asset's own current fields of the 131 sessions before T recomputed in the day; parents VS-O02, VS-P01, VS-Q01, VS-Q03, VS-Q04 (`vyreon-graph/src/lib.rs:92`).
- **Qualifiers and observations:** BELOW_75_COMPLETE on a supported percentile under ceil(0.75 × (126 − members before the option series start advanced by 5)) (`production_result.rs:555`; `history_production.rs:116-124`).
- **Undefined on the day:** a book with contracts and no positive open interest: ZERO_ELIGIBLE_OI_MASS (D-256; `deformation.rs:141-143`, `lib.rs:67-68`); NO_PERSISTENT_EXPIRY when no expiry is common to both endpoints (`deformation.rs:170-174`); `reference_start`/`reference_end` NO_ELIGIBLE_REFERENCE with no eligible member (`production_result.rs:569`), conditional on the count (census row 50); percentile INSUFFICIENT_ELIGIBLE with none eligible (`history.rs:189`). A CMI in (−1e-12, 0) is clamped to 0, below it an error (`lib.rs:208-213`; OWED in D-580's register). Non-finite: RFC 8785 (ENGINE FAULT); per-role UNDEFINED owed (D-580).
- **Absent:** PROVIDER_OI_INCOMPLETE (every row's count Missing or unknown, `lib.rs:331`); EMPTY_DELIVERED_POPULATION; ENDPOINT_INVALID (an endpoint without a positive close or total, `deformation.rs:28-38`, `:144-145`); GRID_CHANGED (the endpoints' field schemas differ: another definition, `:131-135`); PROVIDER_INPUT_MISSING (history session not delivered); NO_PRIOR_HISTORY and WITHHELD_BY_CHALLENGE (members before a terminal); set C.
- **Not applicable:** none.
- **Retired here:** D-572: the 95-of-126 floor; D-575 4.10.3: an ex-date endpoint no longer refused (DECISIONS only: not traced in `h3-oij01`).
- **Remaining withholdings without a ground:** one row failing strict identity faults the slot (`lib.rs:264-280`), as VS-Q03.
- **State:** BUILT on eng-int2, NOT VERIFIED ON A REAL DAY; changed by D-572, D-575 (label `@5-D-575`).
- **Disagreements:** (1) Old map: method `VS-OIJ01-JOINT-FIELD@1` at `h4_history_endpoint.rs:959` and "INSUFFICIENT_ELIGIBLE on the percentile, five-session TV and path efficiency" (`SENSORS.md` 2.3 item 5): `@1` is the history-endpoint body's label; the sensor's is `h4_oij01.rs:15`; OIJ01 has no path efficiency (that is VS-O04's). (2) 4.12.5 (D-118 6's converse) says an empty reference names the terminal's own reason; here it states NO_ELIGIBLE_REFERENCE (`production_result.rs:569`). (3) No LOWER_BOUND or PARTIAL_SAMPLE on a field built from some rows of unknown count (`lib.rs:282`, counted, not stated).

### VS-O06: Reported-subset option-volume support
- **Method:** `VS-O06-REPORTED-VOLUME-SUBSET@5-D-575` (`h3-asset/src/h4_option_measure.rs:309`). Layer: base. Reader: default `PERSIST`: no role reaches readers (`vyreon-sensors/src/lib.rs:210`).
- **Measures:** Each delivered row's volume state REPORTED (finite, ≥ 0, zero included) / UNREPORTED (null or missing) / INVALID (`h3-o06/src/lib.rs:208-216`); counts and the reported fraction; over the REPORTED rows with volume as the weight, VS-O02's eleven summaries (total, shares, HHI, effective count, top share, entropy) and VS-O03's 42 marginals; the delivered rows' start-of-day open interest in whole contracts (D-390) (`lib.rs:96-205`; 60 roles, `production_result.rs:115-200`). Units: counts; contracts; strike; days.
- **Standard:** as VS-O02 and VS-O03 with traded volume as the weight; none further.
- **Inputs:** the option input above (volume, open interest in whole contracts); parents VS-Q01, VS-Q03, VS-Q04 (`vyreon-graph/src/lib.rs:93`).
- **Qualifiers and observations:** LOWER_BOUND on the reported-subset volume total where some rows' volume is Missing beside rows that state one (D-575 4.3.4; `lib.rs:204`, `production_result.rs:179-184`).
- **Undefined on the day:** `reported_nonmissing_fraction` ZERO_DENOMINATOR on an empty delivery (`production_result.rs:144-151`); the subset's shares ZERO_DENOMINATOR when the reported volume total is 0 (0/0; `:186-202`) and its marginals INSUFFICIENT_ELIGIBLE when no reported volume is positive (`:203-231`); the subset's normalised entropy is published 0 for one positive cell (VS-O02's accumulator, `h3-o02/src/lib.rs:234-239`). Non-finite: RFC 8785 (ENGINE FAULT); per-role UNDEFINED owed (D-580).
- **Absent:** EMPTY_DELIVERED_POPULATION; PROVIDER_VOLUME_INCOMPLETE when every row's volume is Missing (`lib.rs:198`); PROVIDER_OI_INCOMPLETE and OPEN_INTEREST_CONTRACTS_NOT_STATED on the whole-contract open interest (`lib.rs:201-203`, `production_result.rs:86-94`); set C.
- **Not applicable:** none.
- **Retired here:** D-575 4.3.4: D-125's 1% unknown-volume gate and D-455/D-456's session-wide volume faults (now LOWER_BOUND); D-581 4.10.8: an adjusted root's pending volume fault.
- **Remaining withholdings without a ground:** one row failing strict identity faults the slot (through VS-O02's accumulator, `lib.rs:115-123`), as VS-Q03.
- **State:** BUILT on eng-int2, NOT VERIFIED ON A REAL DAY; changed by D-575 (label `@5-D-575`; was `@4`).
- **Disagreements:** old map: PROVIDER_VOLUME_INCOMPLETE "overlay cleared every row's volume, D-079" (`SENSORS.md` 2.3 item 6): the overlay no longer raises a volume fault (`quote_overlay.rs:1569-1572` with `faults.volume` never set); the code states it when every row's volume is Missing for any cause (per-row bound failures, unsound ex-date labels, `quote_overlay.rs:1580-1583`, `:1806-1811`).

### VS-L01: Returned EOD option quote width
- **Method:** `VS-L01-TYPE7-WIDTH-CONTEXT5@4-D-575` (`h3-asset/src/h4_l01.rs:16`). Layer: base. Reader: `EXPORT` (`vyreon-sensors/src/lib.rs:211`). No private roles.
- **Measures:** Over rows with a two-sided, non-crossed closing quote and a positive midpoint (locked included): eligible count and fraction; type-7 median and p90 of the absolute width ask − bid and of the relative width (ask − bid)/midpoint (`h3-l01/src/lib.rs:112-148`, `:160-200`); the relative median's five-session change ln(m_T/m_{T−5}), its CAP126 magnitude percentile with count, start, end, reference, and the bounded continuation (`history_production.rs:145-228`; roles `production_result.rs:9-22`). Across a clean split the history is not restarted (relative widths need no factor; D-575 4.10.3, `vyreon-cli/src/day.rs:130-140`). Units: quote currency; dimensionless.
- **Standard:** quoted spread and relative quoted spread to the midpoint (market microstructure convention; e.g. the quoted-spread measures of SEC Rule 605; from memory, not re-read); type-7 quantiles (Hyndman and Fan 1996; from memory).
- **Inputs:** the option input above (closing bid/ask); the asset's own current widths of the 131 sessions before T recomputed in the day; parents VS-Q01, VS-Q02, VS-Q03, VS-Q04 (`vyreon-graph/src/lib.rs:94`).
- **Qualifiers and observations:** BELOW_75_COMPLETE on a supported percentile under ceil(0.75 × (126 − members before the option series start advanced by 5)) (`production_result.rs:285`).
- **Undefined on the day:** `eligible_fraction` ZERO_DENOMINATOR with no delivered row (`production_result.rs:194-200`); the width quantiles INSUFFICIENT_ELIGIBLE with no eligible quote (`:149-155`); the change, through `domain::div` and `ln` (D-584 (4); `history.rs:211-214` (rel2)), ZERO_DENOMINATOR when T−5's relative median is 0 and LOG_OF_NON_POSITIVE when the ratio is not positive (every eligible quote locked at T); continuation ZERO_DENOMINATOR on an exactly zero prior change (`history_production.rs:170`), conditional (6.0 (h)); percentile INSUFFICIENT_ELIGIBLE with none eligible (`:211`). Non-finite: RFC 8785 (ENGINE FAULT); per-role UNDEFINED owed (D-580).
- **Absent:** EMPTY_DELIVERED_POPULATION; the change MISSING_REQUIRED_INPUT when an endpoint has no median (no eligible quote, `history.rs:214`); PROVIDER_INPUT_MISSING (history session not delivered); NO_PRIOR_HISTORY and WITHHELD_BY_CHALLENGE (changes before a terminal, `history_production.rs:147-153`); set C. A quote with bid = ask = 0 counts invalid (`lib.rs:120-123`).
- **Not applicable:** none.
- **Retired here:** D-572: the 95-of-126 floor; D-575 4.10.3: the restart at a clean split (census row 43: VS-L01 108 WITHHELD_BY_CHALLENGE on the first build).
- **Remaining withholdings without a ground:** one row failing strict identity faults the slot (`lib.rs:96-108`), as VS-Q03.
- **State:** BUILT on eng-rel2, NOT VERIFIED ON A REAL DAY; changed by D-572, D-575 (label `@4-D-575`; was `@2-D-404`), D-584 (4) (the log of zero, label rides).
- **Disagreements:** (1) The legacy `h3-l01/src/history.rs:224-295` (`evaluate`, SPY 2026-09-18 only, no production caller found) states INSUFFICIENT_HISTORY where production states INSUFFICIENT_ELIGIBLE (`history.rs:274`; census row 4 cites it). (2) The pinned kernel contract still says `CAP126_FIXED_SPAN_MIN95_MAGNITUDE_PERCENTILE` beside `minimum_eligible_count` 1 (`h3-asset/l01-spy-2026-09-18-kernel-contract.json`). (3) The history-endpoint body keeps `VS-L01-TYPE7-WIDTH@1` (`h4_history_endpoint.rs:865`). (4) The p90 change is computed (`history_production.rs:155`) and published by no role.

## 2. Volatility, provider analytics, the surface and the own-model (M0) family

Read only through git objects of `origin/eng-int2`. Paths are `crates/...` on eng-int2; `sensors` = `vyreon-sensors/src/lib.rs`,
`graph` = `vyreon-graph/src/lib.rs`. "Set C" = the slot reasons every family's containment body can state
(`h1-contract/src/lib.rs:33-72`: ENGINE_FAULT, PARENT_ENGINE_FAULT, PROVIDER_INPUT_MISSING, PROVIDER_COVERAGE_START,
CARRY_NOT_IDENTIFIED, EMPTY_DELIVERED_POPULATION). "C-surface" = the same reasons arriving because the asset's surface file
was replaced by an absence record (`h3-iv-surface/src/bin/h5_surface.rs:235-364`). Every entry: BUILT on eng-int2, NOT
VERIFIED ON A REAL DAY.

### VS-V02: Provider analytic distributions
- **Method:** `VS-V02-TYPE7-FIELD-DISTRIBUTIONS@2-D-582` (`h3-asset/src/h4_option_measure.rs:405`), body schema `VS-V02-RESULT@1`
  (`h3-v02/src/production_result.rs:142`). Layer: base. Reader: Dispositions, default PERSIST, no private roles (`sensors:212`).
- **Measures:** for each of the provider's five per-contract analytics (provider_iv, delta, gamma, theta, vega) over the
  day's delivered population after the closing-snapshot overlay: five counts (delivered, eligible, missing, invalid,
  explicit zero), the eligible fraction, and the type-7 q10, q25, median, q75, q90 of the eligible values; 55 roles
  (`h3-v02/src/result.rs:6-18`, `production_result.rs:79-139`). Values in the provider's native units. A provider IV ≤ 0
  is not eligible (a negative one invalid); a Greek of 0 is eligible and counted as zero (`h3-v02/src/lib.rs:117-141`).
- **Standard:** sample quantile type 7 (Hyndman and Fan 1996; from memory) (`h3-v02/src/lib.rs:162`). The analytics
  themselves are the provider's (Intrinio's model): Vyreon's convention (D-397, D-582) is to publish them as delivered,
  internally, never as the engine's IV or Greeks.
- **Stated (D-582):** the provider's IV and Greeks are read as delivered; D-083 B's snapshot band (σ(bid)·0.95 − 0.005 ≤
  IV ≤ σ(ask at e^(−0.10 t))·1.05 + 0.005, Black-76 on the expiry's parity forward) is a comparison of two observations,
  counted per population (`provider_iv_in_band`, `provider_iv_outside_band`, `provider_iv_no_band`,
  `h2-option-source/src/quote_overlay.rs:364-366, 1495-1497`), never a reason to clear (Rules in force 6); the overlay's
  day-level analytics fault no longer fires (`quote_overlay.rs:2081` `analytics: … false`). Corrections against the code:
  (a) the 4.12.5 sentence "a row converted from an adjusted root to standard equivalents has its analytics cleared" is
  moot on eng-int2: since D-581 4.10.8 rows under any other root leave the standard book unconverted
  (`quote_overlay.rs:1903-1934`); (b) D-023's solver-bound rule still reclassifies a provider IV at or outside
  (1e-4, 4.9999) as invalid together with its four Greeks (`h3-v02/src/lib.rs:255-266`; `h2-option-source/src/lib.rs:37-47`),
  so "as delivered" holds except at the provider's solver bounds. Analytics are still cleared row by row where the row's
  quote is outside its own strike's no-arbitrage bounds (another instrument's row, `quote_overlay.rs:1795-1810`).
- **Inputs:** Intrinio option EOD chain (provider IV and Greeks), overlaid by the closing snapshot; parents VS-Q01, Q03,
  Q04, Q05 (`graph:95`).
- **Qualifiers and observations:** none (no qualifier or OBSERVATION role in `h3-v02`).
- **Undefined on the day:** eligible_fraction with 0 delivered rows: ZERO_DENOMINATOR, own exact test (`production_result.rs:112`).
  Non-finite: the body fails RFC 8785 (ENGINE FAULT); per-role UNDEFINED owed (D-580).
- **Absent:** quantiles with no eligible value: INSUFFICIENT_ELIGIBLE; with an empty delivery EMPTY_DELIVERED_POPULATION
  (`production_result.rs:115-121`); every row's analytics cleared by the overlay (`provider_cleared`, `lib.rs:186`):
  PROVIDER_ANALYTICS_COVERAGE on the fraction and quantiles (`production_result.rs:103-121`); slot: set C.
- **Not applicable:** none.
- **Retired here:** D-083 B's band clear (D-582 rows 1, 2); the 25% analytics-coverage gate (D-575 4.3.6; recorded as
  `OBSERVED_ANALYTICS_COVERAGE`, `quote_overlay.rs:1563-1567`).
- **Remaining withholdings without a ground:** D-023's solver-bound exclusion (fixed constants 1e-4 and 4.9999,
  `h2-option-source/src/lib.rs:42-43`): the provider's value is excluded from the distribution as "a solver output, not a
  measurement"; whether that is a provider sentinel (absent) or a value the engine judges is for the coordinator.
- **State:** BUILT on eng-int2, NOT VERIFIED ON A REAL DAY; changed by D-575, D-582 (label @1 → @2-D-582).
- **Disagreements:** D-582 / 4.12.5 "as delivered" vs D-023 reclassification (`h3-v02/src/lib.rs:255-266`); 4.12.5's
  converted-row sentence vs D-581 4.10.8 (`quote_overlay.rs:1903-1934`); old map lists method @1 (`h4_option_measure.rs:405`
  is @2-D-582).

### VS-V03-CURRENT: IV level, skew and slope at 30, 60 and 90 days
- **Method:** `VS-V03-CURRENT-POOLED-SURFACE@4` (`h3-asset/src/h4_v03.rs:42`), body `VS-V03-CURRENT-RESULT@4`
  (`h3-v03/src/result.rs:11`). Layer: base. Reader: Other (roles carry visibility); private roles `call.iv.plot`,
  `put.iv.plot`, `call.provider_iv.plot`, `put.provider_iv.plot` (retained older bodies only) (`sensors:215`).
- **Measures:** per fixed maturity 30, 60, 90 calendar days on the day's pooled surface (VS-IVS01's fit): `level_t`
  (at-the-money σ, annual decimal; VS-IVS01's iv_t exactly), `level_t.standard_error` (30: calibrated; 60/90: the fit's
  Jacobian error), `skew_t` = dσ/dz at the money (30: VS-IVS01's skew30; 60/90: `h3_iv_surface::skew_at` on the bracketing
  slices), `slope_t` = skew_t/(σ_t√τ) = dσ/dk (`result.rs:141-177`). 14 roles.
- **Standard:** fixed-maturity points on a surface fitted to both rights' quotes: OptionMetrics' standardized volatility
  surface (from memory; the coordinator's settlement in D-576 4.4.1); SSVI per VS-IVS01; the skew construction is
  Vyreon's convention (D-106 2.8); slope = skew/√w is arithmetic.
- **Inputs:** the bound surface file's readout only (`SurfaceReadout`, `result.rs:24-80`); parents VS-P01, Q01..Q04,
  VS-IVS01 (`graph:97`).
- **Qualifiers and observations:** THIN_INPUT on EXPORT roles where the reading rests on a slice priced over its quotes'
  forward range (`result.rs:176, 183`); OBSERVATION `level_60/90.standard_error.calibration` = "NOT_ESTABLISHED"
  (`result.rs:147, 197`). Levels, skew_30 and slopes are mirrors not scored (`h5-derived/src/unusual.rs:75`).
- **Undefined on the day:** a level's band not finite: NO_FINITE_STANDARD_ERROR (own test, `result.rs:168-169`); the level
  publishes. Non-finite elsewhere: the body fails validation/RFC 8785 (ENGINE FAULT); per-role UNDEFINED owed (D-580).
- **Absent:** no surface fit: NO_SURFACE_FIT on every role (`result.rs:159-162`); a tenor with no bracketing slice (or a
  level not > 0): NO_30/60/90_DAY_BRACKET on its four roles (`result.rs:163-166`); skew absent at a bracketed tenor also
  states the bracket reason (`result.rs:172`); slot: set C / C-surface.
- **Not applicable:** none (σ-not-applicable is never emitted, D-095: `h1-contract/src/lib.rs:20-24`).
- **Retired here:** the per-right selected-slice fit (Theil–Sen, term median, D-093 windows' 7/2 and 3/1 minimums,
  NO_GLOBAL_MEASURABLE_SLICE, INSUFFICIENT_ELIGIBLE) (D-576 4.4.1); D-560's per-expiry withholding upstream (D-576 4.4.6).
- **Remaining withholdings without a ground:** none in this crate; see VS-IVS01 for the fit's own.
- **State:** BUILT on eng-int2, NOT VERIFIED ON A REAL DAY; changed by D-576 (4.4.1; first build
  `VS-V03-CURRENT-AMERICAN-IV-FIT@3`), its input by D-576 4.4.6, D-577 4.0.3, D-579 U16, D-580 (H5-SURFACE@28) and D-585 (1) (H5-SURFACE@29: no expiry borrows
  another's carry).
- **Disagreements:** (1) the readout carries no fit reason, so an asset VS-IVS01 states INSUFFICIENT_SURFACE_QUOTES
  (provider-limited, `h3-iv-surface/src/body.rs:136-141`) reads NO_SURFACE_FIT (engine-limited) here
  (`result.rs:159-162`). (2) Old map: title "Selected own-IV geometry", per-right roles, fit minimums, NOT_APPLICABLE: all
  gone; the registry keeps the old title only in `RETITLED` (`sensors:179-184`).

### INT-IVSC01: Five-session IV changes at fixed maturities (mirror of VS-V03-MATCHED-NATIVE)
- **Method:** `INT-IVSC01-FIVE-SESSION-CHANGE@4-D-581` (`h3-asset/src/h4_ivsc.rs:14`), schema `INT-IVSC01-RESULT@2`
  (`h3-ivsc/src/lib.rs:12`). Layer: base. Reader: Dispositions, default EXPORT_SUPPORT (`sensors:216`); not scored
  (`h5-derived/src/unusual.rs:77`).
- **Measures:** VS-V03-CURRENT's change from T−5 to T at 30/60/90 days: `level_t_log_ratio` = ln(σ_T/σ_{T−5}) with
  `level_t_log_ratio.standard_error` = √((SE_T/σ_T)² + (SE_{T−5}/σ_{T−5})²), `skew_t_difference`, `slope_t_difference`
  (`h3-v03/src/result.rs:340-398`). 12 roles, identical to VS-V03-MATCHED-NATIVE's.
- **Standard:** log ratio; first-order delta method for the ratio's error with the endpoints treated as independent (no
  covariance term) (from memory): Vyreon's convention (D-576 4.4.2).
- **Inputs:** VS-V03-CURRENT at T and at T−5 (`graph:98`), the IVSC T−5 inventory (`vyreon-cli/src/views.rs:1606-1628`).
- **Qualifiers and observations:** THIN_INPUT on an EXPORT change where either endpoint's reading is THIN_INPUT
  (`result.rs:359-366`). No OBSERVATION role.
- **Undefined on the day:** a log ratio with an endpoint level ≤ 0: INVALID_REQUIRED_INPUT, own test (`result.rs:375-378`;
  unreachable in practice, V03 publishes only levels > 0); band where an endpoint band is absent: NO_FINITE_STANDARD_ERROR
  (`result.rs:381-384`). Non-finite arithmetic: an error (ENGINE FAULT); per-role UNDEFINED owed (D-580).
- **Absent:** an endpoint reading absent: INSUFFICIENT_ELIGIBLE (`result.rs:378, 391`); T−5's surface withheld for a stated
  absence: the changes withheld for that reason (`views.rs:1618-1627`); slot: set C.
- **Not applicable:** none.
- **Retired here:** the 2x3 state table, CHANGED_SELECTED_SLICE, INSUFFICIENT_SUPPORT, the prior refit (D-576 4.4.2); the
  challenge for an adjustment the record gives an image (D-581).
- **Remaining withholdings without a ground:** WITHHELD_BY_CHALLENGE on all 12 roles when [T−5, T] holds an adjustment
  without an image or two adjustments (`views.rs:903-909`, `vyreon-cli/src/split.rs:145-166`, `h3-asset/src/catalogue.rs:67-79`,
  `h3-v03/src/result.rs:362`). D-576 itself calls it "a guard, listed". Ground claimed: another instrument (an unknown
  adjustment is a break, 4.9.5); the readings are dimensionless fixed-maturity σ on a pooled surface, so whether an
  unknown contract adjustment changes what they measure is not established (for the coordinator).
- **State:** BUILT on eng-int2, NOT VERIFIED ON A REAL DAY; changed by D-576 (4.4.2), D-581 (first build
  `INT-IVSC01-S058-EXACT-FIT-MEMBER@2-D-086`).
- **Disagreements:** D-576's text "audit 3b's challenge (an ex-date in [T−5, T]) still withholds all" and the crate's own
  doc (`h3-ivsc/src/lib.rs:5`, `h3-v03/src/result.rs:336`) vs the code since D-581 (only an adjustment without an image, or
  two: `views.rs:903-909`). Old map: state table, title, method all superseded.

### VS-V03-MATCHED-NATIVE: Five-session IV changes at fixed maturities
- **Method:** `VS-V03-MATCHED-NATIVE-FIVE-SESSION-CHANGE@5-D-581` (`h3-asset/src/h4_v03_matched.rs:14`), schema
  `VS-V03-MATCHED-NATIVE-RESULT@2` (`h3-v03-matched/src/lib.rs:13`). Layer: base. Reader: Dispositions, default EXPORT_TEXT
  (`sensors:217`).
- **Measures:** the same 12 change roles as INT-IVSC01 (`h3_v03::result::five_session_change`); the body is refused unless
  its own arithmetic equals its INT-IVSC01 parent's roles (`h3-v03-matched/src/lib.rs:55-59`).
- **Standard:** as INT-IVSC01 (Vyreon's convention, D-576 4.4.2).
- **Inputs:** VS-V03-CURRENT (T, T−5), INT-IVSC01 (`graph:99`); the challenge is read from the IVSC parent's roles (`lib.rs:55`).
- **Qualifiers and observations:** THIN_INPUT as INT-IVSC01. None else.
- **Undefined on the day:** as INT-IVSC01 (INVALID_REQUIRED_INPUT, NO_FINITE_STANDARD_ERROR; non-finite: ENGINE FAULT,
  per-role UNDEFINED owed, D-580).
- **Absent:** as INT-IVSC01 (INSUFFICIENT_ELIGIBLE; T−5 absence reasons; set C).
- **Not applicable:** none.
- **Retired here:** CHANGED_SELECTED_SLICE, CHANGED_FIT_MEMBERSHIP, INSUFFICIENT_ELIGIBLE from IVSC's INSUFFICIENT_SUPPORT
  (D-576 4.4.2; first build withheld 98 roles on 25 assets, old map 4.5); the known-adjustment challenge (D-581).
- **Remaining withholdings without a ground:** WITHHELD_BY_CHALLENGE (as INT-IVSC01).
- **State:** BUILT on eng-int2, NOT VERIFIED ON A REAL DAY; changed by D-576, D-581 (first build
  `VS-V03-MATCHED-NATIVE-S058-TWO-ENDPOINT@3-D-400`).
- **Disagreements:** as INT-IVSC01 (challenge text). The two sensors publish the same numbers (D-079 mirror; redundancy
  flagged for 9.1 in D-576).

### SAI-G01: Provider-gamma-weighted OI geometry
- **Method:** `SAI-G01-NATIVE-GAMMA-OI-FIELD@3-D-582` (`h3-asset/src/h4_g01.rs:13`), schema `SAI-G01-RESULT@1`
  (`h3-g01/src/result.rs:618`). Layer: base. Reader: Internal (D-101 ruling 2; no role reaches readers); private roles
  `native_cell_share.call.plot`, `native_cell_share.put.plot` (`sensors:218`).
- **Measures:** over the 1–365-day contracts with positive reported OI, a measured provider IV, a positive bid and
  ask ≥ bid (`h3-g01/src/lib.rs:204-228`): each cell's weight OI·|provider gamma| normalised to a share; counts and OI masses
  of the base and gamma-eligible sets, the gamma-eligible fraction of all listed 1–365-day OI, cell HHI, effective count
  1/HHI, top share, and the shares by cell (expiry × right × strike), right, expiry, five log-moneyness bands and five DTE
  bands (`result.rs:6-24`, `lib.rs:13-20`). Every supported role carries `support_qualification`
  PROVIDER_ANALYTIC_UNRESOLVED (`result.rs:126, 145`).
- **Standard:** Herfindahl–Hirschman concentration and its reciprocal (from memory); the gamma·OI weighting and bands are
  Vyreon's convention (D-075).
- **Stated (D-582):** the provider's gamma as delivered (as VS-V02); the D-023 bound excludes a row whose provider IV sits
  at the solver bound from the base (`lib.rs:217`), and the 4.12.5 converted-row sentence is moot (D-581 4.10.8).
- **Inputs:** Intrinio EOD chain (OI, provider IV and gamma, quotes) after the overlay; daily close; parents VS-O02, Q01,
  Q03, Q04, Q05 (`graph:100`).
- **Qualifiers and observations:** THIN_INPUT on every supported non-count role when fewer than 20 positive cells
  (`result.rs:80, 566-571`). No OBSERVATION role (provider-gamma coverage is an overlay observation, not a role).
- **Undefined on the day:** gamma_eligible_oi_fraction with zero listed OI: ZERO_DENOMINATOR, own test (`result.rs:316-331`);
  no positive weight (no cell, or total 0): the geometry roles INSUFFICIENT_ELIGIBLE (`lib.rs:288`, `result.rs:332-401`), a
  zero denominator not stated as one. Non-finite: an error (ENGINE FAULT); per-role UNDEFINED owed (D-580).
- **Absent:** cell states GAMMA_MISSING → MISSING_REQUIRED_INPUT, GAMMA_INVALID → INVALID_REQUIRED_INPUT
  (`result.rs:187-196`); every row's OI cleared: PROVIDER_OI_INCOMPLETE on every role, counts included; no gamma kept and some
  cleared: PROVIDER_ANALYTICS_COVERAGE on every role (`lib.rs:410-416`, `result.rs:413-417`); slot: set C.
- **Not applicable:** grid positions (expiry × right × strike) with no listed contract: NOT_APPLICABLE (`lib.rs:315`,
  `result.rs:177-181`). Decided by the day's own listing, not a dated outside fact (census 6.0 (d) would read these as
  ABSENT, or as no position at all).
- **Retired here:** the 20-cell gate (D-575 4.3.6: publishes from one positive cell, `lib.rs:287-288`); the 25% analytics gate
  (D-575); D-083 B's analytics clear (D-582).
- **Remaining withholdings without a ground:** GAMMA_ZERO (a delivered gamma of exactly 0) and GAMMA_UNDERFLOW (an eligible
  gamma whose weight is 0, including OI·γ underflow) cells are UNSUPPORTED INSUFFICIENT_ELIGIBLE (`lib.rs:320-323`,
  `result.rs:182-186`) though their share 0 is computed: FIXES U10, decided, not built (D-578 "Not built: U10").
- **State:** BUILT on eng-int2, NOT VERIFIED ON A REAL DAY; changed by D-575 (4.3.6), D-582 (label @1 → @3-D-582).
- **Disagreements:** D-582 "as delivered" vs D-023 base filter (`lib.rs:217`); old map's reason list (GAMMA_ZERO "underflow,
  global support failed") still current, the 20-cell gate gone.

### VS-IVS01: Implied-volatility surface (American)
- **Method:** `H5-SURFACE@29` (`h3-iv-surface/src/stage.rs`, `METHOD` (rel2)); body method text
  `IV-SURFACE v0.2 am_full (D-084/D-086/D-095/D-576)` (`body.rs:157`). Layer: base (stage SURFACE, no graph parents,
  `graph:154`). Reader: Other, no private roles (`sensors:271`).
- **Measures:** the asset-day's SSVI surface fitted to the American σ of every quote of both rights, 7–200 days
  (`lib.rs:1-21, 45-46`). Roles (`body.rs:58-97`): iv30, iv60, iv90 (ATM σ by total-variance interpolation between
  bracketing fitted slices, no extrapolation; 30 days also from the nearest slice in 21–45 days, pinned slices first,
  `lib.rs:384-419, 890`); their standard errors (30: the Jacobian error scaled by max(1, χ²_red), calibrated by tercile,
  amendment v0_2_7, `lib.rs:57-60, 181-190`; 60/90: Jacobian, not calibrated); skew30 (dσ/dz at the money); term_90_30
  (σ90/σ30); smile30.plot (σ on k = −0.20..0.20); quote_identified (EXPORT_QUALIFICATION text); point_quotes, bound_quotes,
  fitted_expiries (SUPPORT counts).
- **Standard:** SSVI (Gatheral and Jacquier 2014), calendar and butterfly no-arbitrage conditions (Gatheral and Jacquier
  2014; Hendriks and Martini Prop. 3.5; Durrleman) (`lib.rs:447-466`); bounded Levenberg–Marquardt; forwards per Cboe VIX
  white paper §3(a)(ii) parity and Hull ch. 11 bounds (`h1-numerics/src/american_day.rs:160-224`); all from memory. The
  weights (h = 1.5), priors (0.03, 0.05), the 7–200-day window, the pinning half-width 0.10 and the SE calibration are
  Vyreon's convention (D-084, D-086, D-095, D-146).
- **Stated (D-582):** (1) an unbid ask-only quote without an American ask σ enters the fit as an ask bound at the Black-76
  σ of its ask on the fit's forward S·e^((ln 1.037 − q_e)t), discounted at ln 1.037 (`lib.rs:38-40, 654-659`; bisection on
  [1e-4, 5], `lib.rs:213-229`). (2) A contract's own American σ (the fit's input) is its own only where the lattice
  certifies it, moving at most 2e-4 (0.02 vol points) at twice and at four times the steps (`h1-numerics/src/american.rs:821`;
  `american_fd.rs:20`; the 4.12.5 text names twice only), else the finite-difference backup's (D-155, state 9 otherwise),
  and where the lattice resolves its Greeks at that σ (D-145, `stage.rs:441-450`); a contract without its own σ reads the
  surface's within 7–200 days, else the same strike's opposite right (`stage.rs:463-480`; Greeks only, not a body role).
  (3) The inversion's vega is the central difference over σ ± 0.01, the lower leg at least 1e-3 (`american.rs:639-647`,
  475, 738); it gates LOW_VEGA at 1e-4·S (`american.rs:740-756`).
- **Inputs:** Intrinio chain and closing snapshot, carry captures (dividends, splits, specials, security codes), the H.15
  curve and T's FEDFUNDS for commodity pools (`h5_surface.rs:160-230`); forward per expiry from its own fit, else its
  quotes' parity forward, else its quotes' forward range (`american_day.rs:763-806`); an expiry whose quotes bound no
  forward (quoted on one right only, or quotes that contradict each other) is not inverted: its rows state 10, the
  limits its quotes put on the forward are kept in the surface file (`forward_unbounded`), its contracts have no Greeks,
  and no other expiry's carry is borrowed (D-585 (1); `american_day.rs` `solve_day`, `carry_for` (rel2)); the day's
  pooled financing spread (D-579 U16, `h5_surface.rs:296-311`).
- **Qualifiers and observations:** THIN_INPUT on iv30/iv60/iv90/skew30/term/smile where the reading rests on a range-priced
  slice (`body.rs:24-30, 77-89`). OBSERVATION: `iv60/iv90.standard_error.calibration` "NOT_ESTABLISHED",
  `fitted_expiries.parity_forward`, `fitted_expiries.forward_range`, and `dividend_records_left_out` when a dividend record
  was unusable (`body.rs:83-96, 146-151`).
- **Undefined on the day:** a band not finite: NO_FINITE_STANDARD_ERROR, the level publishes (`body.rs:43-45, 64-67`). A
  non-finite level is filtered by `num` to its tenor's bracket reason (`body.rs:33-35`), not NUMERICAL_DOMAIN; the surface
  file is written with `serde_json` (D-580 "Not wired"). NoTimeValue (row state 2) uses `domain::is_zero_to_resolution`
  at k = 4 (`american.rs:853`, D-580).
- **Absent:** no fit, quotes short of three two-sided quotes on both sides of the money in 7–200 days:
  INSUFFICIENT_SURFACE_QUOTES on every role (`lib.rs:612-634`, `body.rs:136-141`); no fit otherwise: NO_SURFACE_FIT
  (`lib.rs:614-616`); NO_30/60/90_DAY_BRACKET per tenor (`body.rs:62-89`); EMPTY_DELIVERED_POPULATION (`body.rs:102-111`);
  PROVIDER_INPUT_MISSING: no stated exercise style on any contract, an adjusted-root special without its record, a pool
  without its rate year, no contract with a curve rate (`h5_surface.rs:181-182, 197-198, 220, 273-277`); CARRY_NOT_IDENTIFIED:
  no expiry identifies a forward (`stage.rs:326`, `h5_surface.rs:346-364`); PROVIDER_COVERAGE_START; ENGINE_FAULT (preparation
  fault, European-only chain, no financing spread on the day, `h5_surface.rs:183, 305-311`).
- **Not applicable:** none emitted (NOT_TWO_SIDED_OPTION_MARKET kept only for stored bodies, `body.rs:11, 20`; D-095).
- **Retired here:** IV30_NOT_IDENTIFIED and the 60/90 dependence on IV30 (D-576 4.4.3); NO_STANDARD_ERROR's withholding of
  the level (4.4.4); D-560's per-expiry withholding (row state 11 no longer set) and D-185's book borrowing (4.4.6); D-359's
  under-half snapshot refusal (4.4.7); D-192's whole-asset curve withholding (D-577 4.0.3); D-184's se(r) cut (D-579 U16);
  the borrowing of the nearest identified expiry's carry by an expiry without its own (D-185 rule 1, D-096's book
  fallback, D-490's tie; D-585 (1)).
- **Remaining withholdings without a ground:** (1) a fit still violating static no-arbitrage after the penalty continuation
  is withheld whole, NO_SURFACE_FIT (`lib.rs:853-855`, audit 2026-11-14 surface 13); (2) a non-finite covariance
  pseudo-inverse withholds the whole fit (`lib.rs:875`), levels included; (3) the fit's minimum of three point quotes with
  both sides of the money (`lib.rs:689`); (4) the day without any identified joint (r, q) fit faults every asset (never
  fired; `h5_surface.rs:305-311`).
- **State:** BUILT on eng-rel2, NOT VERIFIED ON A REAL DAY; changed by D-576 (4.4.3, 4.4.4, 4.4.6, 4.4.7), D-577 (4.0.3),
  D-579 (U16; U1 changes the gamma profile in the file, not a role), D-580 (NoTimeValue), D-585 (1) (no borrowed carry,
  `@29`) (first build `H5-SURFACE@26`). No frozen real expiry is unbounded (D-585 (1): about 260 expiries read); the
  unbounded path is untested until a real day produces one (the canary counts `forward_unbounded`).
- **Disagreements:** (1) the D-576 4.4.4 rule "a level without a finite band publishes" vs `lib.rs:875` (a non-finite
  covariance withholds the fit). (2) Closed on eng-rel2 (D-585 (1)): on eng-int2 an expiry with neither an own fit nor a
  forward its quotes bound was inverted at the nearest identified expiry's carry. (3) `h1-contract/src/lib.rs:58-61` still defines
  CARRY_NOT_IDENTIFIED as "fewer than three call/put pairs"; since D-576 it also needs no bounded forward
  (`h5_surface.rs:359`). (4) Old map: `H5-SURFACE@26`, 11 roles, IV30_NOT_IDENTIFIED, the per-expiry D-560 withholding.

### M0-ANALYTICS: Own IV and Greeks engine
- **Method:** `M0-ANALYTICS@1.2.0` (`h3-asset/src/m0_analytics_calculation.rs:15`; `h4_run.rs:4069`), science
  `VYREON-INTRINIO-SENSOR-EXTENSION-M0S@1.0.4` (`h4_m0_analytics.rs:15`). Layer: base (M0 extension). Reader: Other, no
  private roles (`sensors:259`).
- **Measures:** per strict (Q03) contract, eleven traces (central, bid, ask, s1..s8: r ± 0.01, q ± 0.01, S × 0.99/1.01,
  T ∓ half a day) of iv, delta, gamma, vega, theta, total variance on the American spot reference
  (`h3-m0-analytics/src/american_kernel.rs:1-4, 154-213`; `american.rs:373-395`); the central is the surface file's own σ
  and Greeks (`american.rs:198-245`). Groups: a 66-coordinate population distribution (per value: five counts, eligible
  fraction, type-7 q10..q90; `distribution.rs:48-140`), a per-contract sensitivity group (per value: scenario count, min,
  max over central and s1..s8; `groups.rs:64-140`), and an actual-payoff group (`groups.rs:14-53`).
- **Standard:** American price by the BBS(R) binomial lattice and Greeks by finite differences (Hull ch. 21; from memory);
  type-7 quantiles; scenario set Vyreon's convention (M0S@1.0.4, D-083, D-155).
- **Inputs:** strict population (Q01..Q04), the day's surface file (σ, Greeks, carry, dividends, spot) (`graph:141`;
  no macro parent, `h4_m0_analytics.rs:18-20`).
- **Qualifiers and observations:** none in the D-570 vocabulary; a sensitivity coordinate over fewer than nine supported
  scenarios is SUPPORTED with reason MODEL_SENSITIVITY_INCOMPLETE (`groups.rs:107-111`; `schema.rs:83-93`), a partial-sample
  mark outside the qualifier list.
- **Undefined on the day:** per contract: NO_TIME_VALUE, BELOW_DOMAIN, ABOVE_DOMAIN (OUTSIDE_SOLVER_DOMAIN), LOW_VEGA
  (`american.rs:276-284`, `trace.rs:102-109`), INVALID_INPUT → NUMERICAL_DOMAIN (`trace.rs:55`); NUMERICAL_NONCONVERGENCE for
  row state 9 IMPRECISE (`american.rs:229`), an engine limit, not a ground (FIXES U12, decided, not built: D-578). Non-finite
  values: an error (F64Hex), ENGINE FAULT; per-role UNDEFINED owed (D-580).
- **Absent:** MISSING_REQUIRED_INPUT / INVALID_REQUIRED_INPUT (no or bad quote; a crossed quote, `american.rs:202-207`,
  `trace.rs:51-60`); MODEL_INPUT_UNAVAILABLE (exercise style unidentified, `trace.rs:58`; and, D-585 (1), a contract of an
  expiry without its own carry, surface row state 10, `Ineligible::CarryNotIdentified`, `american.rs:212-217` (rel2)); distribution statistics:
  INSUFFICIENT_ELIGIBLE / EMPTY_DELIVERED_POPULATION (`distribution.rs:130-137`); slot: set C / C-surface.
- **Not applicable:** none emitted (`h3-m0-contract/src/american.rs:85-87` always false).
- **Retired here:** none since the first build (pins renewed for the surface's changes: D-576, D-579, D-580, D-578
  integration; label kept).
- **Remaining withholdings without a ground:** (1) the actual-payoff group's six coordinates are always WITHHELD
  MODEL_INPUT_UNAVAILABLE (`groups.rs:28-40`): a group that can never publish. (2) A crossed option quote has no reading
  (`american.rs:205-207`; FIXES U12, not built). (3) LOW_VEGA's 1e-4·S floor (`h1-numerics/src/american.rs:740`) and the
  2e-4 certification (D-155) withhold a σ the solver found (stated, D-582).
- **State:** BUILT on eng-rel2, NOT VERIFIED ON A REAL DAY; label `M0-ANALYTICS@1.2.0` kept since the first build; D-585
  (1) changed what it reads (a row is priced at its own expiry's carry only, `Surface::carry_for` (rel2); state 10 is
  NOT_INVERTED) and renewed its pins; its input moves with H5-SURFACE@29.
- **Disagreements:** (1) `inversion_state` still maps surface row states 8 (no forward) and 12 (no curve rate, D-577) to
  "NO_MID" (`american.rs:58-74`): a missing curve tenor (provider absence, D-577) is stated as an undefined reason. On
  eng-rel2 state 10 maps to NOT_INVERTED and `central` reads it MODEL_INPUT_UNAVAILABLE; how a state 8 or 12 row of an
  expiry without its own carry is read on eng-rel2 was not traced (`central` returns an error for a row of a carry-less
  expiry unless its state is 10). (2) Closed on eng-rel2: the state 10/11 comment names D-585 (1) and D-560. (3) Old map
  cited `h4_run.rs:4066`; now `:4069` (eng-int2).

### M0-IV-PROFILE: All-native-expiry IV profiles
- **Method:** `M0-IV-PROFILE@1.3.0` (`m0_analytics_calculation.rs:16`; `h4_run.rs:4071`). Layer: base (M0). Reader: Other (`sensors:260`).
- **Measures:** per (expiry, right) slice, two representations: American (own σ, central and s1..s8) and INTRINIO_NATIVE
  (provider IV, central): term group (term_median_iv, nearest_observed_iv, term_median_total_variance) over |k| ≤ w_t and
  slope group (Theil–Sen slope and intercept in log-moneyness, IV IQR, residual MAD, 1.4826·MAD, RMS) over |k| ≤ w_s
  (`iv_profile_groups.rs:12-26`; `h3-v03/src/lib.rs:320-437`); windows w_t = min(0.20, max(0.025, 2h)),
  w_s = min(0.60, max(0.10, 5h)) from the ladder (`h3-v03/src/lib.rs:74-152`); own rows completed by the opposite right's
  out-of-the-money rows (D-093 E3); the native channel on D-029's one-sided wings (`iv_profile.rs:308-313`). Counts
  `fit_rows`, `fit_rows_below_money`, `fit_rows_above_money`.
- **Standard:** Theil–Sen (Theil 1950; Sen 1968), median, IQR, MAD with the normal consistency 1.4826 (from memory); the
  windows and the counterpart completion are Vyreon's convention (D-093, D-029).
- **Stated (D-582):** the native representation reads the provider IV as delivered (D-023 bound aside, as VS-V02).
- **Inputs:** M0-ANALYTICS traces, the population, VS-V03-CURRENT's index bound as a parent (`graph:142`;
  `h4_m0_iv_profile.rs:27`).
- **Qualifiers and observations:** THIN_INPUT as assumption id `IV_PROFILE_THIN_INPUT` on a modeled reading read below the
  old counts (term 3 with one per side; slope 7 with two per side) (`iv_profile_groups.rs:28-31, 271, 298`; `h3-v03/src/lib.rs:55-63`),
  never on the native channel; the counts are recorded beside the readings.
- **Undefined on the day:** DEGENERATE_COORDINATE: a slope whose rows share a log-moneyness (`h3-v03/src/lib.rs:396, 432-434`,
  `iv_profile_groups.rs:424-433`). Non-finite: an error (ENGINE FAULT); per-role UNDEFINED owed (D-580).
- **Absent:** INSUFFICIENT_ELIGIBLE: a group with fewer than three distinct log-moneyness rows in its window
  (`h3-v03/src/lib.rs:339-342`; CENTRAL_FIT_UNAVAILABLE mapped, `iv_profile_groups.rs:343-348`); a scenario member's missing
  σ: that member's reason (`iv_profile.rs:542-546`); PROVIDER_ANALYTICS_COVERAGE on the native channel when the overlay
  cleared every IV (`iv_profile.rs:303-304`); slot: set C.
- **Not applicable:** EXPIRES_AT_THE_CLOSE: a slice whose expiry is T (the contract's terms) (`iv_profile_groups.rs:110-123`);
  native term_median_total_variance REPRESENTATION_INCOMPATIBLE (structural: the provider IV is European) (`iv_profile.rs:320-321`).
- **Retired here:** the 7/2 and 3/1 minimums on the central modeled fit (D-576 4.4.5); D-083 B's band clear on the native
  channel (D-582).
- **Remaining withholdings without a ground:** (1) the three-row minimum (`h3-v03/src/lib.rs:341`): a term median of two
  rows is defined (the owner's minimum, 2026-11-28, D-576); (2) fixed scenarios keep the old gates: a scenario group whose
  carried members fall under 3 term rows / 1 per side or 7 slope rows / 2 per side, or leave the window, is
  CHANGED_RECONSTRUCTION_SUPPORT (`iv_profile.rs:577-586`), so a THIN central slope (3–6 rows) has every scenario withheld;
  (3) one member's missing scenario σ withholds that scenario group (`iv_profile.rs:542-546`) (Rules in force 6).
- **State:** BUILT on eng-int2, NOT VERIFIED ON A REAL DAY; changed by D-576 (4.4.5, @1.2.0), D-582 (@1.3.0) (first build
  `M0-IV-PROFILE@1.1.0`).
- **Disagreements:** census 4.12.7 row 80 lists CHANGED_RECONSTRUCTION_SUPPORT as "BEING RETIRED by 4.4"; the scenario
  path still assigns it (`iv_profile.rs:585`). Old map: label @1.1.0.

### M0-IV-CHANGE: Reconstructed same-member IV changes
- **Method:** `M0-IV-CHANGE@1.3.0` (`m0_analytics_calculation.rs:17`; `h4_run.rs:4072`). Layer: base (M0). Reader: Other (`sensors:261`).
- **Measures:** per (expiry, right) axis and representation, M0-IV-PROFILE's change from T−5 (the exact fifth session) to
  T: term log ratio, scaled-residual log ratio, slope difference, total-variance log ratio (American only)
  (`iv_change.rs:9-16, 296-395`); T−5's modeled endpoints refitted on T's windows where they differ (D-093;
  `h4_m0_iv_change.rs:70-88`). The changed admitted members are compared as the same slice (D-043, `iv_change.rs:355-358`);
  a spot-reference branch difference is recorded in the coordinate's `assumption_ids` with prefix `IV_CHANGE_PRIOR_`
  (`iv_change.rs:350-372`).
- **Standard:** log ratio and difference; Vyreon's convention (D-043, D-576 4.4.8).
- **Stated (D-582):** the native representation's endpoints are the provider IV as delivered (as M0-IV-PROFILE).
- **Inputs:** M0-IV-PROFILE at T and T−5 (`graph:143`), the IVSC T−5 inventory's crossing record.
- **Qualifiers and observations:** THIN_INPUT (assumption id) where either endpoint is
  (`bin/probe_iv_change_full.rs:459-464`). None else.
- **Undefined on the day:** an endpoint ≤ 0 under a log: published INSUFFICIENT_ELIGIBLE (`iv_change.rs:381-384`,
  `probe_iv_change_full.rs:178`), own test, not LOG_OF_NON_POSITIVE. Non-finite: an error; per-role UNDEFINED owed (D-580).
- **Absent:** INSUFFICIENT_ELIGIBLE (an endpoint without a value); PROVIDER_ANALYTICS_COVERAGE (an endpoint the overlay's
  analytics fault emptied); MISSING_REQUIRED_INPUT (an axis absent at T that has not expired) (`probe_iv_change_full.rs:175-200`);
  slot: set C.
- **Not applicable:** NO_PRIOR_HISTORY (axis absent at T−5) and EXPIRED_BEFORE_T (`probe_iv_change_full.rs:186-200`), both
  decided from the endpoints' own data (census 6.0 (d): ABSENT); EXPIRES_AT_THE_CLOSE (contract terms); native
  total-variance REPRESENTATION_INCOMPATIBLE (`iv_change.rs:317-320`).
- **Retired here:** INCOMPATIBLE_INPUT_BRANCH (D-576 4.4.8); the challenge for an adjustment with an image (D-581).
- **Remaining withholdings without a ground:** WITHHELD_BY_CHALLENGE for an adjustment without an image
  (`probe_iv_change_full.rs:263-275, 429-431`; `h4_m0_iv_change.rs:86`), as INT-IVSC01; INCOMPATIBLE method/unit (code
  version or unit differs between endpoints) withholds the change (`iv_change.rs:340-348`).
- **State:** BUILT on eng-int2, NOT VERIFIED ON A REAL DAY; changed by D-576 (4.4.8), D-581, D-582 (first build
  `M0-IV-CHANGE@1.1.0`).
- **Disagreements:** (1) published reasons mislabel two causes: a different method or unit reads
  PROVIDER_ANALYTIC_UNRESOLVED and a non-positive log endpoint INSUFFICIENT_ELIGIBLE (`probe_iv_change_full.rs:178, 181`).
  (2) Old map: reasons DIFFERENT_RATE_BRANCH and `iv_change.rs:469`/`:654` cited; label @1.1.0.

### M0-GAMMA: Own-model gamma-weighted OI field
- **Method:** `M0-GAMMA@1.3.0` (`m0_analytics_calculation.rs:18`; `h4_run.rs:4073`). Layer: base (M0). Reader: Other (`sensors:262`).
- **Measures:** on the American spot reference, for the central and each fixed scenario s1..s8: per cell weight OI·|γ| with
  the engine's own gamma, or for a contract without its own σ its own right's gamma at the surface's fill σ (D-086,
  `h3-m0-gamma/src/lib.rs:189-216`); base_OI, eligible_OI, eligible_OI_fraction, positive_cells, total_weight, HHI,
  effective_count, top_share, oi_comparator_TV (½·Σ|gamma share − OI share|), per-cell shares and right/expiry/strike
  marginals (`store/projection.rs:12-33`; `lib.rs:219-348`).
- **Standard:** HHI and total variation distance (from memory); the weighting, the fill and the scenario exclusion are
  Vyreon's convention (D-076, D-083, D-086).
- **Inputs:** Q01 (reported OI), M0-ANALYTICS traces and the surface file's fill gammas (`graph:144`).
- **Qualifiers and observations:** none.
- **Undefined on the day:** ZERO_DENOMINATOR: base OI ≤ 0 or zero gamma mass (own tests, `lib.rs:268-273`, `projection.rs:199-201`);
  NUMERICAL_DOMAIN: a non-finite sum or HHI ≤ 0 (`lib.rs:265-266, 334-341`; `projection.rs:74-77, 202-204`).
- **Absent:** MISSING/INVALID_REQUIRED_INPUT per cell (OI absent) (`projection.rs:89-110`); PROVIDER_OI_INCOMPLETE when the
  overlay cleared every row's OI (`lib.rs:80-98`, `projection.rs:205-209`); slot: set C / C-surface.
- **Not applicable:** none emitted (σ-not-applicable always false).
- **Retired here:** none since the first build (pins renewed, label kept).
- **Remaining withholdings without a ground:** (1) the geometry needs 20 positive cells, else INSUFFICIENT_ELIGIBLE
  (`lib.rs:261-271`; `projection.rs:196-197`): the minimum D-575 retired for SAI-G01's identical construction; (2) a fixed
  scenario is withheld CHANGED_RECONSTRUCTION_SUPPORT when the members it loses carry more than 1% of central weight
  (`SCENARIO_EXCLUSION_LIMIT`, `lib.rs:349-355, 423-426`).
- **State:** BUILT on eng-rel2, NOT VERIFIED ON A REAL DAY; definition unchanged since the first build (label
  `M0-GAMMA@1.3.0`); its input moves with H5-SURFACE@29 (D-585 (1): a contract of an expiry without its own carry has no
  Greeks), pins renewed, label kept.
- **Disagreements:** the 20-cell gate vs D-575's ruling for the same geometry (SAI-G01, `h3-g01/src/lib.rs:287`).

### M0-GAMMA-CHANGE: Reconstructed gamma-field deformation
- **Method:** `M0-GAMMA-CHANGE@1.3.0` (`m0_analytics_calculation.rs:19`; `h4_run.rs:4074`); its method identity hashes
  `adjustment_record.rs` (`h4_m0_gamma_change.rs:230-233`). Layer: base (M0). Reader: Other (`sensors:263`).
- **Measures:** per branch (central, s1..s8): total variation distance between T's and T−5's gamma-share distributions on
  the cells positive at both (each renormalised on them; exact shares where the sets agree), joint_TV, right_TV,
  expiry_TV, strike_TV and residual = max(0, joint − max marginal) (`h3-m0-gamma/src/change.rs:103-171`;
  `h4_m0_gamma_change.rs:244-312`). Across a known adjustment T−5's cells take the image's strikes (D-581,
  `h4_m0_gamma_change.rs:176-213`).
- **Standard:** total variation distance (½·L1) (from memory); common-support comparison Vyreon's convention (D-042, D-028).
- **Inputs:** M0-GAMMA at T and T−5 (`graph:145`), the IVSC/T−5 inventory's crossing record.
- **Qualifiers and observations:** none (D-581's ADJUSTMENT_IN_WINDOW decided, not built).
- **Undefined on the day:** INCOMPATIBLE_COMMON_SUPPORT where no cell is positive at both (`change.rs:134-136`; conditional
  on both endpoints supported); NUMERICAL_DOMAIN for non-finite results (`change.rs:160-165`).
- **Absent:** an endpoint the kernel withheld: that endpoint's reason (`h4_m0_gamma_change.rs:105-110, 269`); slot: set C.
- **Not applicable:** none.
- **Retired here:** the challenge for a clean split or strike reduction with an image (D-581; D-163 narrowed).
- **Remaining withholdings without a ground:** (1) WITHHELD_BY_CHALLENGE for an adjustment without an image, and for
  translated T−5 cells that cannot be summed (`h4_m0_gamma_change.rs:80-82, 196-205`); (2) a share sum more than 1e-9 from 1
  withholds NUMERICAL_DOMAIN (`change.rs:126-128`), a fixed tolerance; (3) a different code identity between endpoints
  (`method_sha256`) or OI masks that differ on the common cells withhold INCOMPATIBLE_COMMON_SUPPORT (`change.rs:115-121, 137-140`).
- **State:** BUILT on eng-rel2, NOT VERIFIED ON A REAL DAY; changed by D-581 (first build `M0-GAMMA-CHANGE@1.2.0`); its
  input moves with H5-SURFACE@29, pins renewed for D-585 (1), label kept.
- **Disagreements:** old map: label @1.2.0 and "Rule: D-003, D-042"; the census row 43 (WITHHELD_BY_CHALLENGE) predates D-581.

### M0-PRINT-SIZE: Returned selected-contract print sizes
- **Method:** `M0-PRINT-SIZE@1.4.0` (`h3-asset/src/h4_m0_print_size.rs:71` (rel2)), schema `M0-PRINT-SIZE-RESULT@1`. Layer: base
  (M0). Reader: Other (`sensors:264`).
- **Measures:** over the SAI-EXQ01 cohort's retained prints of T: delivered, positive, zero, unreported, invalid counts;
  positive fraction; type-7 p10, p25, median, p75, p90, IQR, MAD (unscaled) of positive sizes in reported contracts per
  print; p90/median and IQR/median (`h3-m0-print-size/src/lib.rs:7-23, 105-158`).
- **Standard:** type-7 quantiles, IQR, MAD (from memory); the cohort is Vyreon's (SAI-ACT01/EXQ01, D-103).
- **Inputs:** SAI-EXQ01 (`graph:146`) and its retained print capture; a cohort carried across a known adjustment records
  `split_translation` (`m0_print_present_result.rs:58-62`).
- **Qualifiers and observations:** no qualifier. OBSERVATION (D-587, plan 4.5.1): coordinates 15 to 17 of 18, its
  SAI-EXQ01 parent's `print_check.print_volume`, `print_check.eod_volume` and `print_check.print_over_eod` carried as the
  parent states them (SAI-EXQ01 below); withheld for its own reason on its NONE bodies.
- **Undefined on the day:** positive_fraction with 0 delivered prints: EMPTY_DELIVERED_POPULATION (`m0_print_present_result.rs:96`).
  Non-finite: an error; per-role UNDEFINED owed (D-580).
- **Absent:** NONE bodies (every coordinate withheld): NO_EXECUTION_SCOPE (EXQ01 NONE parent: no cohort, e.g.
  NO_GOVERNED_COHORT_CERTIFICATE), EMPTY_DELIVERED_POPULATION or NO_QUALIFYING_COHORT (stated from the parent, D-574;
  NO_QUALIFYING_COHORT is UNDEFINED ON THE DAY in core's list), EVENT_SOURCE_NOT_RETAINED (a cohort day with no retained print
  capture; before 2026-10-23 this is BEFORE DATA BEGINS) (`m0_print_none_candidate.rs:1-12, 84-131`;
  `h4_m0_print_size.rs:113-131`); slot: set C.
- **Not applicable:** none.
- **Retired here:** the pooled feed check's NO_EXECUTION_SCOPE on feed-short days (D-574 4.2.7/4.5.2).
- **Remaining withholdings without a ground:** the summaries need two positive prints (`lib.rs:121`); with one, every
  quantile, IQR (0) and MAD (0) is defined, yet withheld INSUFFICIENT_ELIGIBLE (`m0_print_present_result.rs:96`).
- **State:** BUILT on eng-rel2, NOT VERIFIED ON A REAL DAY; changed by D-574 (label @1.2.0 → @1.3.0), D-581 (cohort crossing),
  D-587 (@1.4.0: the print check; its kernel changed, method pin renewed). Witness: the SPY 2026-09-18 slice carries its
  parent's print check (D-587).
- **Disagreements:** old map: label @1.2.0, "own value-level reasons not read".

### M0-FIELD-ANALYTICS: Homogeneous own-IV field
- **Method:** `H5-FIELD-OPTIONS@4` (the FIELD-OPTIONS owners' shared method, `vyreon-cli/src/exports.rs:64`); computed by
  `measure_m0_field_analytics` (`h5-field/src/option_field.rs:899`),
  group ids `m0_group_id("M0-FIELD-ANALYTICS", FIELD.CORE64, …)`. Layer: base (FIELD-OPTIONS, one object FIELD.CORE64).
  Reader: Other (`sensors:265`).
- **Measures:** per observed r/q construction branch (one under the American construction, whose rate and dividend
  assumption ids are constants: `h3-m0-contract/src/american.rs:22-53`, inferred), over the 64 securities, for M0-ANALYTICS'
  `iv.eligible_fraction` and `iv.median`: expected, supported and missing counts, support prevalence, p10, median, p90,
  MAD, and the 64-position object_value arrays (`option_field.rs:830-839, 899-958`).
- **Standard:** cross-sectional type-7 quantiles and MAD (from memory); branch grouping Vyreon's convention (M0S 17.5, D-082).
- **Inputs:** each security's M0-ANALYTICS export (also reads P01, O02, L01, V02, O06, M0-IV-PROFILE, M0-GAMMA as the
  FIELD-OPTIONS group: `graph:63, 147`; `vyreon-cli/src/exports.rs:674`).
- **Qualifiers and observations:** PARTIAL_SAMPLE where supported < applicable members, THIN_INPUT under 48 supported
  (`option_field.rs:612-618`, `M0_SUBGROUP_MINIMUM` `:36`); distributions from one member (D-571, `:38`).
- **Undefined on the day:** h5-field `Scalar::number` is D-580's gate (NUMERICAL_DOMAIN); the own-IV cells copy parent
  values directly (D-580 "Not wired").
- **Absent:** MISSING_REQUIRED_INPUT (no export, or a branch not readable), ENGINE_FAULT (a carrier export unreadable),
  a withheld export's own state (`option_field.rs:858-882`); no branch observed: the owner withheld whole with the first
  applicable reason of its positions (`option_field.rs:907-918`).
- **Not applicable:** a member on another branch: NOT_APPLICABLE (`option_field.rs:874`), decided by that day's export
  (census 6.0 (d)); not reachable while the branch is constant.
- **Retired here:** the 48-member minimum as a gate (D-571 4.8.5: THIN_INPUT edge).
- **Remaining withholdings without a ground:** none found.
- **State:** BUILT on eng-int2, NOT VERIFIED ON A REAL DAY; changed by D-571 (minimum to THIN_INPUT; H5-FIELD-OPTIONS@4).
- **Disagreements:** none found beyond the old map's "Conditions not read".

### M0-IDXPAIR-ANALYTICS: Index/ETF model-support comparison
- **Method:** none built: graph stage INACTIVE, no parents (`graph:148`; "index owners defined in the release, without
  slots in this profile", `graph:50`); Members::None (`sensors:266`). No production code names it (repository grep).
- **Measures:** nothing on eng-int2. **Standard:** none established. **Inputs:** none.
- **Qualifiers and observations / Undefined / Absent / Not applicable:** none (no slot is written).
- **Retired here:** none. **Remaining withholdings without a ground:** none.
- **State:** NOT BUILT (inactive registry row); unchanged by D-569..D-582.
- **Disagreements:** none found.

## 3. Option activity, execution quality, the replay family, the index and VIX rows

All code locations are on `origin/eng-int2` (0fbd7120), read through git objects only. "Registry" is
`vyreon-sensors/src/lib.rs`, "graph" is `vyreon-graph/src/lib.rs`. All eleven active rows are base layer, members the 64
securities, origin Traceability. None of the group's crates calls `h1-numerics::domain` (D-580 "Not wired"): each
writes its numbers directly, and a non-finite result is an `Err` in the kernel (or a refused RFC 8785 body), which the
executor turns into the slot's ENGINE_FAULT (R7.1, `h3-asset/src/h4_run.rs:1336`). Every zero test below is the
crate's own exact-zero test, not the domain policy's resolution-aware zero.

### SAI-ACT01: Certified option-activity summary
- **Method:** `SAI-ACT01-CERTIFIED-COHORT-30M-SAME-COHORT-TV@6-D-587` (`h3-asset/src/h4_act01.rs` (rel2)). Layer: base. Reader: Other (projected by role visibility, registry `:219`); EXPORT roles `cohort_id`, `qualified_count_lower_bound`, `reported_contracts_per_qualified_count`, `opening_count_share`, `closing_count_share`, `five_session_cell_tv`; every other role and the six arrays PERSIST_SUPPORT (`h3-act01/src/result.rs:161-189`). No private roles.
- **Measures:** Option trading activity of a fixed 20-contract cohort on T, in 30-minute bins of the XNYS session (13 on a full day). The cohort is chosen at L = T−5 from T−5's EOD chain: the first two expiries on or after T that list at least five calls and five puts, and in each expiry and right the five strikes nearest the T−5 close by |ln(K/S)| (`h3-act01/src/certificate.rs:105-143`; `h3-asset/src/act01_automatic.rs:309-357`). On T it publishes the cohort's total trade count (`qualified_count_lower_bound`, reported trades), contracts traded per trade, the trade-count shares of the first hour, last hour, calls, per contract, per right, per expiry, the contract HHI and its effective count 1/HHI, count-weighted median and IQR of ln(K/S_T) per right, row-support counts and fractions, and the total-variation distance ½Σ|p−q| between T's and T−5's per-contract and per-expiry count-share vectors (`h3-act01/src/lib.rs:154-416`, `:421-469`; `h3-asset/src/h4_act01_source.rs:413-475`). A (contract, bin) with no row is zero trades where the provider delivers counts (D-037, `lib.rs:215-226`).
- **Standard:** Vyreon's own convention (D-036 selection rule `ACT01.NEAREST_RAW_LOG_MONEYNESS.2E.2R.5K.V1`, `result.rs:39`). HHI and its numbers-equivalent 1/HHI (Herfindahl–Hirschman; from memory); total variation distance ½Σ|p−q| (standard definition; from memory). The cohort crosses a whole split or a strike reduction through its image: OCC By-Laws Art. VI §11A(d)(i) and Rule 2803 (from memory, as D-581 cites).
- **Inputs:** T−5's published EOD option chain (strict population) and T−5's daily bar raw close (selection); Intrinio per-contract option intervals `/options/interval/{code}?interval_size=30m` for the 20 contracts at T and T−5 (`h3-act01/src/source.rs:169`; category `act01`); VS-P01's raw close at T and T−5 (`h4_act01_source.rs:328-338`, `certificate.rs:250`); INT-TEMP-IP01 (graph `:101`). For a translated cohort, T's chain (D-581, `vyreon-cli/src/views.rs:2043-2046`). Since D-587, the day's pooled option-feed check: the worker's `option_feed::check` over every cohort asset of the day, written once a day as `h3_act01::feed::FeedView` (`VYREON-OPTION-FEED-CHECK@1`: per cadence 30, 15, 5 the four sums in whole contracts, the assets left out, each pooled asset's EOD chain count of its cohort's contracts) and bound as the `option_feed` source of every Cohort-route asset (`views::Day::option_feed_source`; the same bytes for every asset of the day), retained beside the body as `option-feed.json`.
- **Qualifiers and observations:** no qualifier: the ACT01 `Role` has no `qualifiers` field (`result.rs:96-106`, `deny_unknown_fields`), so no code of the vocabulary can be attached. OBSERVATION (D-587, plan 4.5.1, settlement T6: calibration readings, no boundary, no qualifier): `feed_check.c30.interval_over_eod` and `feed_check.c30.interval_over_snapshot`, the pooled check's two ratios at 30 minutes (`h3-act01/src/result.rs:41` (rel2); one quotient, `h3_act01::feed::ratio`, for the body and the day log), after the arrays (29 roles); SUPPORTED, or WITHHELD REFERENCE_ABSENT when that reference's pooled volume is 0 or covers no contract; NONE and faulted bodies state their own reason on them. No frozen day holds the pooled check's inputs: the ratios on a real day are untested until the canary (D-587).
- **Undefined on the day:** ZERO_DENOMINATOR, own exact integer test, on the shares, HHI, effective count and log-moneyness quantiles when the qualifying count is 0 (`lib.rs:105-108`, `:295-298`, `:311-316`, `:326-331`) and on `reported_contracts_per_qualified_count` when the jointly counted trades are 0 (`lib.rs:257-258`): conditional roles 6.0 (h), condition role `qualified_count_lower_bound` > 0. The two TV roles ZERO_DENOMINATOR when either endpoint's count is 0 (`h4_act01_source.rs:464-469`): shares of a zero total, arithmetically undefined, but core's sensor-level row (SAI-ACT01, ZERO_DENOMINATOR) counts them conditional too (section 0). NO_QUALIFYING_COHORT on every role when T−5's chain has fewer than two eligible expiries (`certificate.rs:118-120`, `result.rs:48`, `views.rs:1673-1678`; D-574 T7). Non-finite: `Number::supported` refuses it (`lib.rs:24-27`), the slot faults (ENGINE FAULT); per-role UNDEFINED owed (D-580).
- **Absent:** MISSING_REQUIRED_INPUT when no trade count was delivered (D-237: Intrinio's intervals carry `trade_count: null` before 2024-11-26, `lib.rs:116-131`, `:383-414`) and on the TV when an endpoint lacks counts; MISSING (array cells) for a contract whose rows all carry a null count (`lib.rs:109-110`, `result.rs:220`); INVALID_REQUIRED_INPUT on the contracts-per-trade ratio when a row states zero trades with positive volume (`lib.rs:203-205`, `:255-256`); EMPTY_DELIVERED_POPULATION when T−5's chain was delivered empty (D-117, `result.rs:294-296`); PROVIDER_COVERAGE_START while T−5 is before the provider's first per-contract interval (D-236, `vyreon-cli/src/plan.rs:73-87`); PROVIDER_INPUT_MISSING for a lacking cohort input (`views.rs:2084-2092`); ENGINE_FAULT for a capture that failed here or a damaged view (`views.rs:2096-2109`).
- **Not applicable:** none. (Census 6.0 Table A lists the cohort-dependent roles under NOT APPLICABLE "only asset-days independently shown to lack a second eligible listed expiry"; the engine states NO_QUALIFYING_COHORT from T−5's own chain, which 6.0 (d) and D-574 T7 class UNDEFINED ON THE DAY.)
- **Retired here:** the pooled option-feed check's NONE route (NO_GOVERNED_COHORT_CERTIFICATE on whole days, D-574 4.2.7 (a), `views.rs:2004-2007`); the challenge of a cohort across a split or strike reduction with an image in (T−5, T] (D-581: `views.rs:1992-1998`, `result.rs:132-144`). Kept: NO_GOVERNED_COHORT_CERTIFICATE only for an adjustment in [T−5, T] without an image, or two (`views.rs:1996`, `split::Crossing::Unknown`).
- **Remaining withholdings without a ground:** none reachable in production. Dormant: a governed option-feed outage mask withholds the session total and every share for the whole session (`lib.rs:383-414`); production passes no outage (`h4_act01_source.rs:400`, "D-079 amended: no listed outages").
- **State:** BUILT on eng-rel2, NOT VERIFIED ON A REAL DAY (the canary); changed by D-574 (4.2.7 (a), 4.5.2: @4), D-575 4.1.3 (the window reads a certain adjustment only), D-577 4.0.7 (b) (a refused window session with no adjustment is a missing sample), D-581 (@5-D-581), D-587 (@6-D-587: the feed-check observations).
- **Disagreements:** old map 2.8 (`docs/SENSORS.md:542-549`) states method @3 and NO_GOVERNED_COHORT_CERTIFICATE "STRUCTURAL / PROVIDER, not established which"; code @5-D-581, the certificate reason now only an adjustment without an image (`views.rs:1996`), and NO_QUALIFYING_COHORT added (`result.rs:48`). Census 6.0 Table A row 30 vs D-574 T7 on NO_QUALIFYING_COHORT's class (above). The IP01 registry's successor text for ACT01-INTRADAY still attests "the session-total quantities are withheld" for an outage (`h3-temporal/src/ip01.rs:92`), a path production no longer takes.

### SAI-ACT01-INTRADAY: Certified activity over time
- **Method:** `ACT_CERTIFIED_COHORT_FIELD-30M-TEMPORAL-VIEW@5` (`h3-asset/src/h4_activity_view.rs:80` (rel2)). Layer: base. Reader: Other (registry `:227`): the 20 copied scalars keep the parent's visibility; `qualified_count_lower_bound_by_time`, `qualified_count_time_share` and the four lattice panels EXPORT, the other three arrays PERSIST_SUPPORT (`h3-act01/src/intraday.rs:465-470`, `:500-501`). Unusualness scores none of the copied scalars (`h5-derived/src/unusual.rs:85`).
- **Measures:** SAI-ACT01's cohort on T over time: the parent's first 20 scalar roles copied value for value (`intraday.rs:373-393`; the expiry TV is not copied), the trade count per 30-minute bin and its share of the session's count, the per-contract, per-right and per-expiry count shares, and four 5-strike × bins lattices (expiry 1/2 × call/put) of each cell's share of the session's count (`intraday.rs:41-160`, `:421-518`). The parent body is reproduced from this lattice before the view is built (`intraday.rs:324-355`).
- **Standard:** Vyreon's own convention (D-036, D-037). ARRAY_REF coordinates carry state and reason, their support the array's (D-582 row 3, D-110 12: the suite converged on the engine's reading; `intraday.rs:508-517`).
- **Inputs:** the SAI-ACT01 parent and its retained cohort view, VS-P01 at T, INT-TEMP-IP01 (graph `:109`; `h4_activity_view.rs:94-135`); the same 30-minute interval rows as SAI-ACT01 at T (`h4_act01_source.rs:476-499`).
- **Qualifiers and observations:** no qualifier (the intraday `Role` has no `qualifiers` field, `intraday.rs:202-213`). OBSERVATION (D-587): its parent's two `feed_check.c30.*` roles, reproduced value for value as the parent states them (31 roles; the lattice holds no feed).
- **Undefined on the day:** ZERO_DENOMINATOR on every lattice cell and panel when the session's qualifying count is 0 (`intraday.rs:104-111`, `:493-498`); the copied scalars' and summary arrays' ZERO_DENOMINATOR as SAI-ACT01's (conditional 6.0 (h), condition `qualified_count_lower_bound` > 0); NO_QUALIFYING_COHORT on every role from a NONE parent stating it (`h4_activity_view.rs:110-116`). Non-finite: refused in `Number::supported`; ENGINE FAULT; per-role UNDEFINED owed (D-580).
- **Absent:** MISSING_REQUIRED_INPUT for every count when no row carries a trade count (D-237, `intraday.rs:84-85`) and on a lattice cell whose row's count is null (`intraday.rs:127-133`); MISSING for a bin whose every row's count is null (`intraday.rs:88-89`); INVALID_REQUIRED_INPUT for an invalid count (`intraday.rs:120-126`); the parent's NONE reasons (EMPTY_DELIVERED_POPULATION, NO_GOVERNED_COHORT_CERTIFICATE) and containment as SAI-ACT01.
- **Not applicable:** none.
- **Retired here:** the feed-check NONE route (D-574 4.2.7 (a), view @4).
- **Remaining withholdings without a ground:** none reachable; the same dormant outage path as SAI-ACT01 (`intraday.rs:84-90` via `lib.rs:383-414`; production passes none, `h4_act01_source.rs:400`).
- **State:** BUILT on eng-rel2, NOT VERIFIED ON A REAL DAY; changed by D-574 (view @4; its label comment names D-581's change to the parent's cohort translation, D-584 (8)) and D-587 (@5: the feed-check observations).
- **Disagreements:** old map 2.8 item 2 cites `intraday.rs:85-138` etc. on fd319730 with no method label; none on content. IP01 successor text (`ip01.rs:92`) as under SAI-ACT01.

### INT-ACT-TV15: Internal certified-cadence sensitivity
- **Method:** `INT-ACT-TV15-COMMON-SUPPORT-TWO-CADENCE@6` (`h3-asset/src/h4_activity_view.rs` (rel2)). Layer: base. Reader: Dispositions, default PERSIST, no prefix (registry `:228`); the body is an `EXECUTED_PRIVATE_CONTROL` with no coordinate (`h3-act01/src/tv15.rs:208-210`). The control's own readings stay private. D-587 adds four OBSERVATION roles after the private roles and calls them exported (`tv15.rs:71-79` (rel2)); with the registry's PERSIST default unchanged, whether the projection serves them to readers was not traced.
- **Measures:** For the ACT01 cohort on T, at 15-minute and at 5-minute cadence: for each pair of adjacent bins, the total-variation distance between the two bins' trade-count share vectors over the contracts whose counts are known in both (common support), and per cadence the sum and maximum of the supported pair TVs and their TV-weighted time centroid (fraction of the session) (`tv15.rs:781-895`). Dimensionless.
- **Standard:** Vyreon's own convention (D-237, D-037); TV distance ½Σ|p−q| bounded at 1 against rounding (`tv15.rs:922-925`).
- **Inputs:** Intrinio per-contract option intervals at 15m and 5m for the 20 cohort contracts (`h3-act01/src/cadence_source.rs:136`, view `tv15_certified`, `views.rs:2118`); SAI-ACT01-INTRADAY and INT-TEMP-IP01 parents (graph `:110`); since D-587 the day's feed-check view its SAI-ACT01 grandparent bound and retained (no binding of its own).
- **Qualifiers and observations:** no qualifier (private rows, `tv15.rs:64-69`). OBSERVATION (D-587): `feed_check.c15.interval_over_eod`, `.c15.interval_over_snapshot`, `.c5.interval_over_eod`, `.c5.interval_over_snapshot`, the pooled feed check at 15 and 5 minutes, SUPPORTED or WITHHELD REFERENCE_ABSENT as on SAI-ACT01.
- **Undefined on the day:** the time centroid ZERO_DENOMINATOR when the supported TVs sum to 0 (`tv15.rs:887-890`, own exact test). A pair one of whose bins has a zero count over the common contracts has no shares (arithmetically undefined) but states INSUFFICIENT_ELIGIBLE (`tv15.rs:797`, `:831`). NO_QUALIFYING_COHORT from a NONE parent (`tv15.rs:148-157`). Non-finite: ENGINE FAULT; per-role UNDEFINED owed (D-580).
- **Absent:** MISSING_REQUIRED_INPUT on every pair and aggregate when no row carries a trade count (D-237, `tv15.rs:776-780`, `:827-829`); the NONE parent's EMPTY_DELIVERED_POPULATION / NO_GOVERNED_COHORT_CERTIFICATE in the `cohort_state` row (`tv15.rs:128-131`, `:141-157`).
- **Not applicable:** none.
- **Retired here:** the feed-check NONE route (D-574, @5).
- **Remaining withholdings without a ground:** a pair is withheld INSUFFICIENT_ELIGIBLE unless at least 16 of the 20 contracts have known counts in both bins (`tv15.rs:797`, `common.len() >= 16`; the validator's 0.8 at `tv15.rs:432`): a fixed minimum count. On real days after 2024-11-26 the zero fill makes the common support 20 unless rows carry null counts (HYPOTHESIS on frequency). The sum over the supported pairs is a sum over a subset with no bound stated.
- **State:** BUILT on eng-rel2, NOT VERIFIED ON A REAL DAY; changed by D-574 (@5; its label comment names D-581's cohort translation, D-584 (8)) and D-587 (@6: the feed-check observations).
- **Disagreements:** old map 2.8 item 3 (`docs/SENSORS.md:558-561`) says method @4 and "Conditions not read"; code @5 with the conditions above (16 of 20 common contracts, both bins' totals positive).

### SAI-EXQ01: Execution relative to same-row returned quotes
- **Method:** `SAI-EXQ01-CROSS-SECTIONAL-ARITHMETIC@5` (`h3-asset/src/exq01_present_result.rs` (rel2)). Layer: base. Reader: Other (registry `:220`); every descriptor, count and summary EXPORT, the eligible-event operand `eligible_event_e_ell` PERSIST (`exq01_present_result.rs:134-151`, `:189-217`).
- **Measures:** Over T's regular-session prints of the ACT01 cohort's 20 contracts, each with the bid and ask the provider returns on the same row: per eligible print e = 2|p − m|/m (relative effective spread) and ℓ = (p − m)/(a − b) (position in the quoted spread, −0.5 at the bid, +0.5 at the ask); published: 17 counts (delivered, eligible, each exclusion class, the size classes), the eligible fraction, median and IQR of e and of ℓ (type 7), the size-weighted median of e, and the shares of prints within 0.05 of the bid (|ℓ+0.5| ≤ 0.05), of the ask, and outside the quote by more than 0.05 (`h3-exq01/src/lib.rs:102-294`).
- **Standard:** relative effective spread 2|p−m|/m (SEC Rule 605's effective spread, from memory); trade location in the quote (the Lee–Ready quote rule's basis, from memory); Hyndman & Fan (1996) type 7 quantile (from memory). The 0.05 band (with 0.025 and 0.10 kept privately) is Vyreon's own convention.
- **Inputs:** Intrinio per-contract option trades with same-row bid and ask for T's session (`get_option_trades_by_contract`, `h3-asset/src/exq01_cohort_source.rs:32`; category `exq01`, perishable: the provider keeps about five sessions, `vyreon-graph/src/lib.rs:372-375`); the ACT01 certificate as scope (no measurement parent, graph `:102`); on the retained-capture route, since D-587, the day's feed-check view (as SAI-ACT01) for the EOD counts of the print check.
- **Qualifiers and observations:** no qualifier (role `qualifiers` always empty, `exq01_present_result.rs:111`, `:251`). OBSERVATION (D-587, plan 4.5.1, roles 33 to 35 of 36): `print_check.print_volume` (the session's positive print sizes of the M0 identity/time selection, summed by the M0 kernel), `print_check.eod_volume` (the EOD chain's count of the cohort's 20 contracts as the feed-check view records it; REFERENCE_ABSENT unless the chain counts every one) and `print_check.print_over_eod` (ZERO_DENOMINATOR over 0, REFERENCE_ABSENT without an EOD volume); units contracts and dimensionless. Unretained and NONE bodies state EVENT_SOURCE_NOT_RETAINED or their NONE reason on them. The EOD counts come from the feed-check view, not a bound EOD chain, so a missing reference is an absent observation, never a withheld value (D-587's recorded deviation from D-585 (3)'s map). Witness: the ETHA1 2026-11-20 call at 15 (print volume 202, EOD 202, ratio 1.0); the zero-reference branches have no real case.
- **Undefined on the day:** the nine summaries INSUFFICIENT_ELIGIBLE when no print is eligible (an empty sample), the size-weighted median ZERO_DENOMINATOR when eligible prints carry no positive size (`exq01_present_result.rs:195-206`); EMPTY_DELIVERED_POPULATION on the summaries when no print was delivered (the counts publish 0; `:198-199`, `:218-224`); NO_QUALIFYING_COHORT on every role (`exq01_none_candidate.rs:47-60`). ℓ is undefined at a locked quote (a − b = 0): such prints are excluded and counted (`lib.rs:151-152`). Non-finite: `finite()` refuses it (`lib.rs:78-80`); ENGINE FAULT; per-role UNDEFINED owed (D-580).
- **Absent:** EVENT_SOURCE_NOT_RETAINED on every count, summary and the operand when the cohort exists but no capture of T's prints does (`exq01_present_result.rs:236-266`; `h3-asset/src/h4_exq01.rs:357`); NO_GOVERNED_EXECUTION_SCOPE_CERTIFICATE / EMPTY_DELIVERED_POPULATION on a NONE route (`exq01_none_candidate.rs:7`, `:47-60`); ENGINE_FAULT when the print capture failed here (D-263, `views.rs:2066-2076`).
- **Not applicable:** none in the engine. Core's census classes EVENT_SOURCE_NOT_RETAINED before its declared print-capture start (2026-10-23) as BEFORE DATA BEGINS; the engine decides it from "no capture exists" (`views.rs:2047`, `:2066-2071`), not from a dated table.
- **Retired here:** the feed-check NONE route (D-574 4.2.7 (a), @4).
- **Remaining withholdings without a ground:** none withholds a role. Two eligibility exclusions narrow the population on a measured quote condition: a crossed returned quote (a < b; e and ℓ both defined) and a locked one (e defined) are excluded, counted in `crossed_returned_quote_count` / `locked_returned_quote_count` (`lib.rs:151-155`). By D-574 4.2.8's reading of a crossed book (published as measured) these are candidates for review.
- **State:** BUILT on eng-rel2, NOT VERIFIED ON A REAL DAY; changed by D-574 (@4) and D-587 (@5: the print check).
- **Disagreements:** old map 2.9 item 1 (`docs/SENSORS.md:570-578`) says @3 and ZERO_DENOMINATOR "coordinate 3 with eligible events" (matches); code adds NO_QUALIFYING_COHORT. Census 4.12.7 row 2 (EVENT_SOURCE_NOT_RETAINED as NOT APPLICABLE/BEFORE DATA BEGINS) vs the engine's WITHHELD absence (above).

### SAI-EXQ01-TEMPORAL: Private event-order preservation
- **Method:** `SAI-EXQ01-TEMPORAL-PRIVATE-PRESERVATION@4` (`h3-asset/src/exq01_temporal_present_result.rs:16`; `h4_exq01_temporal.rs:11`). Layer: base. Reader: Other (registry `:229`); every role PERSIST (`exq01_temporal_present_result.rs:39-50`). Nothing reaches readers.
- **Measures:** The order of T's eligible cohort prints: each eligible event's reference in (event time, provider sequence, source id) order, cut into complete blocks of 20 and a remainder (`h3-exq01/src/temporal.rs:38-95`). No number is computed.
- **Standard:** Vyreon's own convention (spec 1.3.1 reference 05 §5.7, the IP01 row "retain event order privately", `h3-temporal/src/ip01.rs:43-48`).
- **Inputs:** SAI-EXQ01's private eligible-event directory; INT-TEMP-IP01 (graph `:111`).
- **Qualifiers and observations:** none.
- **Undefined on the day:** none in the code; a parent without eligible events gives a `parent_state` role naming the parent's reason (INSUFFICIENT_ELIGIBLE, EMPTY_DELIVERED_POPULATION, NO_QUALIFYING_COHORT, …) (`h4_exq01_temporal.rs:203-227`).
- **Absent:** the parent's EVENT_SOURCE_NOT_RETAINED, NO_GOVERNED_EXECUTION_SCOPE_CERTIFICATE (`h4_exq01_temporal.rs:204-214`); containment as any slot.
- **Not applicable:** none.
- **Retired here:** none here (its parent's feed route, D-574).
- **Remaining withholdings without a ground:** none found.
- **State:** BUILT on eng-int2, NOT VERIFIED ON A REAL DAY; changed by D-574 (@4).
- **Disagreements:** old map 2.9 item 2 says @3; code @4. None on content.

### PCR-UPATH-I01: Sampled 15-minute price path
- **Method:** `PCR-UPATH-I01-SAMPLED-PATH@17` (`h3-asset/src/h4_interval_measure.rs:109`). Layer: base. Reader: Other (registry `:221`): eleven summaries and two plots EXPORT, `intraday15.source` PERSIST, the gate-2 record and `bins_present` OBSERVATION (`h3-temporal/src/upath_result.rs:98-103`). `sampled_session_return` is not scored (`h5-derived/src/unusual.rs:61`).
- **Measures:** The session's price path from the consolidated tape on the 15-minute XNYS grid (26 bins; 14 on an early close). Each present bin's level is its close; its increment is ln(level / the last level before it), bin 0's from its open; a zero-trade bin carries the level of the bin immediately before (D-027), never across an absent bin (`h3-temporal/src/upath.rs:146-183`). Published: sampled QV Σr² (squared log return), net-to-gross |Σr|/Σ|r|, the positive-increment and largest-increment QV shares, the QV time centroid (fraction of session), current and maximum log drawdown from bin 0's open, opening and closing hour QV shares (first and last four bins), the session return Σr = ln(C_last/O_0), the raw log range ln(max high / min low) over present bins (`upath.rs:184-304`), and per-bin increment and QV-share plots. Observations: the official daily bar's OHLC, tape minus official for each (whole $0.0001), the session close's source, and the bins present (`h3-temporal/src/tape_record.rs:35-45`; `h3-replay/src/official.rs:507-530`).
- **Standard:** realized variance from intraday returns (Andersen–Bollerslev–Diebold–Labys; Barndorff-Nielsen–Shephard; from memory); 15-minute sampling is Vyreon's (D-089). Tape session prices and the provider's bar are two definitions recorded side by side, CTS v2.11b and UTP v4.1 sale-condition tables deciding which prints set each (from memory, as D-412/D-574 cite). Completeness boundary 75% of scheduled bins, 40 CFR Part 50 App. K/T (from memory, D-574). Missingness literal SUPPORTED/MISSING/UNSUPPORTED (D-582 row 9, D-110 14).
- **Inputs:** T's consolidated replay capture (Intrinio `get_security_replay_file`, the three SIP tapes; `h3-interval-source/src/consolidated.rs:105`), read under `VYREON-REPLAY-CONSOLIDATED@16` (`consolidated.rs:75`) and `VYREON-REPLAY-READ@13` (`h3-replay/src/official.rs:57`); the official daily bar (Intrinio `stock_prices`, as traded); D111-TEMP01 and INT-TEMP-IP01 (graph `:103`).
- **Qualifiers and observations:** with a bin absent, PARTIAL_SAMPLE on QV, the shares, centroid and net-to-gross, UPPER_BOUND on both drawdowns, LOWER_BOUND on the raw range, none on the session return (it telescopes); BELOW_75_COMPLETE under ceil(0.75 n) present bins (20 of 26, 11 of 14) (`upath.rs:212-282`; `h3-temporal/src/lib.rs:174-190`). OBSERVATION: the nine bar-record roles and `bins_present`, no qualifiers.
- **Undefined on the day:** ZERO_DENOMINATOR on net-to-gross, the four QV shares and the centroid when the sampled QV is exactly 0 (`upath.rs:258`, `:283-286`; plot cells `upath_result.rs:327`), own exact-zero test. Non-finite (a log of a non-positive ratio cannot arise: D111 refuses non-positive prices): `UpathError::Arithmetic` (`upath.rs:66-82`), ENGINE FAULT; per-role UNDEFINED owed (D-580).
- **Absent:** a summary needing bin 0's open or the last bin's close states that bin's tape reason (`upath.rs:219-245`); a bin's reasons: TAPE_LATE_START, TAPE_TRUNCATED (the last bin needs the tape to run to the close + 30 minutes), TAPE_GAP (a minute of the bin without a message of the stream) (`official.rs:343-369`); a capture withheld whole: TAPE_UNAVAILABLE, NO_TAPE_MESSAGES, MULTI_TAPE, TAPE_CORRUPT_SEGMENT (no frame decoded), TAPE_LISTING_RESTATED (`h3-replay/src/capture.rs:556-565`; `h3-temporal/src/lib.rs:172`); MISSING_REQUIRED_INPUT when no term exists; OFFICIAL_BAR_UNAVAILABLE on the bar record only; PROVIDER_INPUT_MISSING for a tape the plan found lacking (`views.rs:2134-2141`); ENGINE_FAULT on the official figures only when a restatement failed here (D-574 4.2.3, `official.rs:572`, `:650`).
- **Not applicable:** none.
- **Retired here:** gate 2 as a withholding, its "more than 2% short" branch (TAPE_INCOMPLETE_AGAINST_OFFICIAL_BAR, TAPE_DIFFERS_FROM_OFFICIAL_BAR) (D-574 4.2.2); the 0.1% skipped-message gate and the D-157 dropout minute (D-574 4.2.4, recorded on UACT); the full-session requirement for summaries (D-574 4.2.5); the day-volume verdict on a no-trade bin's carry (D-569); the whole-session withholding on a failed restatement (D-574 4.2.3).
- **Remaining withholdings without a ground:** MULTI_TAPE withholds the whole capture (`capture.rs:564`; fix unit U6, not built, its ground HYPOTHESIS); a bin whose close lies outside its range and is not a listing statement is DEGENERATE_INPUT in D111 and gives no level here (U15, not built; `h3-temporal/src/lib.rs:217-223`). The close + 30-minute tail (`consolidated.rs:116`) that makes a last bin TAPE_TRUNCATED is Vyreon's constant (file evidence; no standard cited).
- **State:** BUILT on eng-int2, NOT VERIFIED ON A REAL DAY; changed by D-569 (@16), D-574 (@17; reader METHOD @16, the NBBO amendment, binds through the source's `binding_version`).
- **Disagreements:** old map 2.7 item 3 (`docs/SENSORS.md:500-509`) lists every gate-2 reason and D-411's "gate 2 withholds UPATH (every bin and summary)", method @15: code @17, gate 2 recorded only (`official.rs:403-418`). D-574 says "D111's quote family and UQTR's summaries" carry BREAK_IN_SERIES: UPATH carries none (consistent: it reads no quote). Old map section 5 rows 2, 4, 5, 7 describe withholdings that are retired (above).

### PCR-UACT-I01: Separate interval volume and trade-count activity
- **Method:** `PCR-UACT-I01-ACTIVITY@10` (`h3-asset/src/h4_interval_measure.rs:157`). Layer: base. Reader: Other (registry `:222`): ten summaries and the two 30-minute arrays EXPORT, the two 15-minute arrays PERSIST, three day-volume and seven tape-record roles OBSERVATION (`h3-temporal/src/uact_result.rs:171-186`).
- **Measures:** Regular-session consolidated volume (shares) and trade count on the 15-minute grid. For each family, over the bins present: the total, the opening-hour share (bins 0–3), the closing-hour share (last four bins), the largest bin's share and the time centroid Σv_k(k+0.5)/(total·n) (`h3-temporal/src/uact.rs:57-99`); 30-minute sums of adjacent supported bin pairs (EXPORT) and the 15-minute values (PERSIST) (`uact.rs:167-191`). Observations: the tape's counted whole-day volume (Form T included), the provider's daily volume and their ratio (D-569, `uact_result.rs:31-82`); bins scheduled, bins present on each stream with per-bin presence, the share of the security's messages found in skipped regions, and the lowest regular-session minute's activity against its five neighbours each side (`tape_record.rs:23-31`; `official.rs:458-504`).
- **Standard:** consolidated volume by the CTS/UTP sale-condition tables (from memory, D-574); shares and centroid Vyreon's own convention; 75% boundary 40 CFR Part 50 App. K/T (from memory, D-574). Missingness literal D-582 row 9.
- **Inputs:** T's consolidated replay capture (as UPATH) with its counted day volume; the official daily volume (Intrinio `stock_prices`); D111-TEMP01, INT-TEMP-IP01 (graph `:104`).
- **Qualifiers and observations:** with a bin absent, LOWER_BOUND on each total, PARTIAL_SAMPLE on the shares and centroid, BELOW_75_COMPLETE under 75% (`uact.rs:71-93`; `uact_result.rs:312-314`). OBSERVATION: `day_volume.*` (3) and `tape.*` (7), no qualifiers.
- **Undefined on the day:** ZERO_DENOMINATOR on the four shares and the centroid when the family's total is exactly 0 (`uact.rs:74-77`, own exact test); `day_volume.tape_to_official_ratio` ZERO_DENOMINATOR when the official volume is 0 (conditional 6.0 (h), condition `day_volume.official` > 0; `uact_result.rs:56-61`); `tape.skipped_message_share` ZERO_DENOMINATOR with no message on the tape (`official.rs:467`); `tape.lowest_minute_share` NO_COMPARABLE_MINUTE when no minute qualifies (`official.rs:503`). Non-finite: `UactError::Arithmetic`, ENGINE FAULT; per-role UNDEFINED owed (D-580).
- **Absent:** a window share with no bin of its window present states the window's first bin's reason; with no bin present every summary states the first bin's (`uact.rs:60-66`, `:78-81`); a 30-minute cell is absent when either half is (`uact_result.rs:336-342`); the bin and capture reasons as UPATH; OFFICIAL_VOLUME_UNAVAILABLE on the official volume and ratio only (`official.rs:557`); ENGINE_FAULT on those two after a failed restatement (`official.rs:650`).
- **Not applicable:** none.
- **Retired here:** the 2% day-volume check (SOURCE_VOLUME_RECONCILIATION_FAILED, OFFICIAL_VOLUME_UNAVAILABLE as a volume withholding; D-569); the full-session requirement for the five summaries (D-574 4.2.5); the skipped-message and dropout gates (D-574 4.2.4).
- **Remaining withholdings without a ground:** MULTI_TAPE (as UPATH). A 30-minute cell with one half absent is withheld rather than published as a LOWER_BOUND as the session total is (`uact_result.rs:336-342`): absent by D-574's bin rule, but inconsistent with 4.2.5's treatment of totals (for review).
- **State:** BUILT on eng-int2, NOT VERIFIED ON A REAL DAY; changed by D-569 (@9), D-570 (observations, no label), D-574 (@10).
- **Trades API on live sessions (engine D-682, @11, read rule `VYREON-REPLAY-READ@14`; fix list B2):** on a session within the
  trades API's 7-day window the capture records the API's per-bin volume and trade count (`trades-api.json`,
  `H3-TRADES-API-BINS@1`); each present bin's volume and trade count are then the API's, and four OBSERVATION arrays record
  the tape's own and the differences (`trades_api.tape_volume.source15`, `trades_api.tape_trade_count.source15`,
  `trades_api.volume_minus_tape.source15`, `trades_api.trade_count_minus_tape.source15`); with no record they state
  TRADES_API_NOT_CAPTURED (absent). Nothing is withheld for the reconciliation. BUILT on `s6`, NOT VERIFIED ON A REAL DAY.
- **Disagreements:** old map 2.7 item 4 (`docs/SENSORS.md:510-520`) says @8, ten summaries "need every bin of the session supported", and SOURCE_VOLUME_RECONCILIATION_FAILED [RULE 2%]: code @10, 24 roles, summaries on bins present (`uact.rs:57-99`). Old map section 5 rows 1, 4, 5, 7: retired. The kernel's doc line "A gap withholds only that family's complete session summary" (`uact.rs:128`) is stale against its own code.

### PCR-UQTR-I01: Returned interval-close quote widths
- **Method:** `PCR-UQTR-I01-QUOTE-WIDTH@11` (`h3-asset/src/h4_interval_measure.rs:201`). Layer: base. Reader: Other (registry `:223`): six summaries and the width plot EXPORT, `quote_width.source15` PERSIST, `bins_present` OBSERVATION (`h3-temporal/src/uqtr_result.rs:200-274`).
- **Measures:** At each 15-minute bin's close, the national best bid and offer the SIP published with the replay (NBBO-coded messages, `h3-replay/src/session.rs` `nbbo_coded`), its relative width (ask − bid)/midpoint (zero when locked, negative when crossed), and over the eligible bins: their count, median and 90th percentile (type 7), maximum, width time centroid Σw_k(k+0.5)/(Σw·n), and the largest change between adjacent bins (`h3-temporal/src/uqtr.rs:53-164`).
- **Standard:** relative quoted spread on the NBBO; NBBO as defined by Reg NMS Rule 600(b), read from the SIP's NBBO appendage (CQS Pillar Output v2.11b §6.4.4.1, UTP Output v4.1 §2.2.3: read by D-574, not re-read here); Hyndman & Fan (1996) type 7 (from memory). 75% boundary as UPATH. A break of instrument at the reader change: SDMX CL_OBS_STATUS "B" (D-570, D-574 D4).
- **Inputs:** T's consolidated replay capture (quote stream); D111-TEMP01, INT-TEMP-IP01 (graph `:105`).
- **Qualifiers and observations:** with a quote bin absent, LOWER_BOUND on the count, maximum and largest change, PARTIAL_SAMPLE on the quantiles and centroid, BELOW_75_COMPLETE under 75% (none on the count of a capture withheld whole) (`uqtr.rs:132-152`); BREAK_IN_SERIES on every published summary and the width plot on the first session read by the new reader (`uqtr_result.rs:147-169`; `official.rs:605`). OBSERVATION: `bins_present`.
- **Undefined on the day:** QUOTE_BOOK_ONE_SIDED for a present bin whose close has no positive bid and ask (a width needs both sides; `official.rs:376-391`); the centroid ZERO_DENOMINATOR when the eligible widths do not sum above 0 (`uqtr.rs:111-119`, `:149`), own test. Non-finite: `UqtrError::Arithmetic`, ENGINE FAULT; per-role UNDEFINED owed (D-580).
- **Absent:** a quote bin's TAPE_LATE_START / TAPE_TRUNCATED / TAPE_GAP (quote stream) and the whole-capture reasons, as UPATH; a summary with no term states the first bin without one (`uqtr.rs:137`, `:150`). A cache of the earlier reader (METHOD @14, `consolidated.rs:82`) keeps its QUOTE_BOOK_LOCKED / QUOTE_BOOK_CROSSED reasons (`official.rs:381-391`).
- **Not applicable:** none.
- **Retired here:** gate 3's date (QUOTE_COMPLETENESS_UNVERIFIED from 2026-11-06; D-567); the last-valid-book replacement (D-133) and the conflict stage for this reader, now the SIP's NBBO (D-574 4.2.8 and its amendment); the skipped-message gate (D-574 4.2.4).
- **Remaining withholdings without a ground:** MULTI_TAPE (as UPATH). The centroid's test `total > 0.0` also withholds, as ZERO_DENOMINATOR, a session whose widths sum below zero (crossed closes): a non-zero denominator labelled zero (`uqtr.rs:111`).
- **State:** BUILT on eng-int2, NOT VERIFIED ON A REAL DAY; changed by D-567 (@10), D-574 (@11; reader METHOD @16 for the NBBO amendment, no label bump; @15 never shipped).
- **Disagreements:** old map 2.7 item 5 (`docs/SENSORS.md:521-526`) lists QUOTE_BOOK_CROSSED/LOCKED and QUOTE_COMPLETENESS_UNVERIFIED and gate 3 withholding UQTR, @9: code @11, none of these for the current reader. The label comment says "read rule @13 and METHOD @15" (`h4_interval_measure.rs:199-200`) while the reader is @16 (`consolidated.rs:75`).

### D111-TEMP01: Intraday grid and family-local support
- **Method:** `D111-TEMP01-FOUR-FAMILY-GRID@15` (`h3-asset/src/h4_d111.rs:36`). Layer: base. Reader: Other (registry `:224`): `grid_state` and the eight support arrays EXPORT, `source_binding` PERSIST (`h3-temporal/src/result.rs:118-123`).
- **Measures:** For each 15-minute bin of T's session, whether each of four families read from the tape is supported (OHLC, volume, trade count, the closing quote) and, for each adjacent pair, whether both bins are (`h3-temporal/src/lib.rs:294-398`). Booleans with a state (SUPPORTED, MISSING, UNSUPPORTED) and reason per cell.
- **Standard:** Vyreon's own convention (D-094, D-574); the missingness literal is the definition (D-582 row 9, D-110 14).
- **Inputs:** T's consolidated replay capture under METHOD @16 and READ@13 (`h4_d111.rs:59-87`); the daily `stock_prices` attempt for the cache's official figures; XNYS calendar. Parents: none (graph `:106`).
- **Qualifiers and observations:** BREAK_IN_SERIES on `quote_state` and `quote_adjacency` on the first session read by the new reader (`result.rs:182-196`; `official.rs:605`). No OBSERVATION role.
- **Undefined on the day:** DEGENERATE_INPUT for a non-positive price or midpoint, or a negative volume (`lib.rs:205-227`, `:254-292`); QUOTE_BOOK_ONE_SIDED on the quote cell of a bin with no two-sided close (`official.rs:390`). Non-finite: the body fails RFC 8785 (ENGINE FAULT); per-role UNDEFINED owed (D-580).
- **Absent:** MISSING_REQUIRED_INPUT for a field the bin lacks (`lib.rs:110-116`); the tape's bin and capture reasons, as UPATH (`official.rs:403-418`).
- **Not applicable:** none.
- **Retired here:** gate 2 on OHLC cells (D-574 4.2.2), gate 3 on quote cells (D-567), the day-volume verdict on volume and trade-count cells (D-569), the skipped-message and dropout gates (D-574 4.2.4); a listing-statement close is no longer held against its bin's range (D-574 T3/T09, `lib.rs:214-221`).
- **Remaining withholdings without a ground:** a non-statement bin whose close lies outside its prints' range is DEGENERATE_INPUT (`lib.rs:217-223`; FIXES U15, not built); MULTI_TAPE withholds the capture (U6, not built).
- **State:** BUILT on eng-int2, NOT VERIFIED ON A REAL DAY; changed by D-567 (@13), D-569 (@14), D-574 (@15).
- **Disagreements:** old map 2.7 item 1 (`docs/SENSORS.md:487-493`) says @12, read rule @10, tape method @14: code @15, READ@13, METHOD @16. The label comment says "METHOD @15" (`h4_d111.rs:33-35`); the reader is @16.

### INT-TEMP-EVC01: Strictly-prior same-slot events
- **Method:** `INT-TEMP-EVC01-TYPE7-Q90@21` (`h3-asset/src/h4_evc01.rs:35`). Layer: base. Reader: Other (registry `:225`): `bin_state` and `episode` PERSIST, the three baseline roles SUPPORT (EXPORT_SUPPORT) (`h3-temporal/src/evc01_result.rs:42-43`, `:189-210`).
- **Measures:** For each 15-minute slot and three measures (UPATH's squared increment, UACT's 15-minute volume, UQTR's relative width): T's value, the type-7 90th percentile of the same slot over the prior sessions of the same session type among the 252 calendar sessions before T, a flag when T's value exceeds it, and episodes (runs of consecutive flagged bins) (`h3-temporal/src/evc01.rs:80-96`, `:345-480`). Prior volumes are put on T's share basis through the daily bars' split ratios; a session with an unknown ratio stops the pool there (`evc01.rs:98-142`; `h3-asset/src/h4_evc_history.rs:270-290`). The baseline's session count and first/last session are stated.
- **Standard:** Hyndman & Fan (1996) type 7 (from memory); the 75% completeness boundary of 40 CFR Part 50 App. K §2.3(a) and App. T §3.1(b) (D-572, from memory); exceedance of the prior q90 is Vyreon's own convention (D-082, D-271).
- **Inputs:** T's D111, UPATH, UACT and UQTR bodies and INT-TEMP-IP01 (graph `:107`); up to 252 prior sessions' tape caches, recomputed through the same kernels (`h4_evc_history.rs:258-318`); the daily bars' split ratios.
- **Qualifiers and observations:** BELOW_75_COMPLETE on a bin's q90 drawn from fewer than 189 priors, inside the private `bin_state` rows (`evc01.rs:440`). No OBSERVATION role.
- **Undefined on the day:** the flag INSUFFICIENT_ELIGIBLE when the slot has no prior value (q90 of an empty set; `evc01.rs:412-438`, PRIOR_MINIMUM 1 at `:96`); the baseline roles NO_PRIOR_HISTORY on the history's first session (`evc01_result.rs:46`, `:94-107`). Non-finite: `EvcError::Arithmetic`, ENGINE FAULT; per-role UNDEFINED owed (D-580).
- **Absent:** each current cell keeps its parent's state and reason (MISSING / UNSUPPORTED with the tape reason) (`evc01.rs:248-282`); a problem tape session of the history is skipped as a missing sample (D-577 4.0.6, `h4_evc_history.rs:210-217`); a current tape bound absent gives PROVIDER_INPUT_MISSING as UPATH.
- **Not applicable:** none.
- **Retired here:** D-082's 20-prior minimum and D-404's 189 floor as withholdings (D-572: one prior, BELOW_75_COMPLETE), gate 2/3 and the day-volume check on its inputs, T's and the priors' (D-567, D-569, D-574).
- **Remaining withholdings without a ground:** none found. A crossed NBBO close's negative width (UQTR publishes it, D-574) is read as measured: the width measure is signed (`evc01::signed`, `evc01.rs:21` (rel2)), so T's and the priors' negative widths and a negative q90 are values, and the body validator accepts them; the path's squared increment and the share volume stay non-negative by definition (D-584 (1); on eng-int2 a negative width was `InvalidInput` and faulted the slot for 252 sessions). Witness: QQQ and TSM 2026-09-18 16:00 on the current cells only; the prior path and a negative q90 are untested on a real prior.
- **State:** BUILT on eng-rel2, NOT VERIFIED ON A REAL DAY; changed by D-567 (@18), D-569 (@19), D-572 (@20), D-574 and D-577 4.0.6 (@21, one bump), D-584 (1) (a crossed width read as measured; @21 is unpublished, the change rides it).
- **Disagreements:** old map 2.7 item 6 (`docs/SENSORS.md:527-534`) says @17, INSUFFICIENT_ELIGIBLE under 189 eligible priors: code @21, one prior, 189 the BELOW_75_COMPLETE boundary (`evc01.rs:87-96`). Core's census 6.0 Table B row 76 says the code "requires at least 20 and the current 189 floor": not so on eng-int2. Old map section 5 row 8 (EVC01 baseline 189): retired as a withholding.

### INT-TEMP-IP01: Temporal preservation registry control
- **Method:** `INT-TEMP-IP01-FROZEN-REGISTRY@2` (`h3-asset/src/h4_ip01.rs:13`). Layer: base. Reader: Other (registry `:226`); one role `state`, TEXT, EXPORT_QUALIFICATION (`h3-temporal/src/ip01.rs:262-270`).
- **Measures:** A control, not a market measurement: PASS when the identity of the compiled temporal-preservation registry (the spec 1.3.1 reference 05 §5.7 table, its output and reader registries, and the owner-adopted successor boundaries) equals the active registry view's, else CONTROL_FAILED (`ip01.rs:165-248`).
- **Standard:** Vyreon's own convention (the release's preservation table; D-480 successor rows).
- **Inputs:** the embedded specification documents and the registry view `H4-IP01-REGISTRY-VIEW@1` (`h4_ip01.rs:19-39`); no provider input. Parents: none (graph `:108`).
- **Qualifiers and observations:** none.
- **Undefined on the day:** none in the code.
- **Absent:** none; CONTROL_FAILED is an engine control state (census class ENGINE FAULT).
- **Not applicable:** none.
- **Retired here:** none.
- **Remaining withholdings without a ground:** none found.
- **State:** BUILT on eng-int2, NOT VERIFIED ON A REAL DAY; definition unchanged by the rebuild (D-569..D-582) since its label @2 (D-480).
- **Disagreements:** its successor rows still attest boundaries production no longer applies: for SAI-ACT01-INTRADAY "a cell overlapping a governed option-feed outage is missing and the session-total quantities are withheld" (`ip01.rs:92`; no outage is passed, `h4_act01_source.rs:400`).

### IDX-SPX-LATTICE: SPX native reported-OI lattice
- **Method:** none: no kernel, no catalogue entry (`h3-asset/src/catalogue.rs` has no IDX/VIX owner). Layer: base (registry `:236`, `Layer::Baseline`). Reader: Other; members `Members::None` ("defined in the release, not active in this profile", registry `:66-82`).
- **Measures:** not computed. The release defines it as `measure.native_lattice` on the SPX index object (`specifications/science/OWNER_TRACEABILITY.json:3663`, applicability SPX, `target_slots` 0, PRESERVED_OUTSIDE_TARGET_PROFILE).
- **Standard:** none established (not built).
- **Inputs:** none read.
- **Qualifiers and observations:** none.
- **Undefined on the day:** none in the code.
- **Absent:** none: it has no slot (`base_slots_for` yields none for `Members::None`, registry `:80`, `:327-333`).
- **Not applicable:** no slot by an outside fact: the FREE_REPORT_64 profile has no index object (OWNER_TRACEABILITY target_slots 0). The engine writes no NOT_APPLICABLE body; graph family INACTIVE (`vyreon-graph/src/lib.rs:118`, `:50`), excluded from route owners (`:380`), the bundle's families (`vyreon-cli/src/bundle.rs:289`) and republish plans (`vyreon-graph/src/lib.rs:623`).
- **Retired here:** none.
- **Remaining withholdings without a ground:** none.
- **State:** NOT BUILT (registry and graph rows only); unchanged by D-569..D-582.
- **Disagreements:** none found (the old map does not mention the row).

### IDX-NDX-LATTICE: NDX native reported-OI lattice
- **Method:** none (no kernel). Layer: base (registry `:237`). Reader: Other; members None.
- **Measures:** not computed; release `measure.native_lattice` on NDX (`OWNER_TRACEABILITY.json:3692`, target_slots 0).
- **Standard:** none established.
- **Inputs:** none read.
- **Qualifiers and observations:** none.
- **Undefined on the day:** none in the code.
- **Absent:** none (no slot).
- **Not applicable:** no slot: profile without index objects; graph INACTIVE (`vyreon-graph/src/lib.rs:119`).
- **Retired here:** none.
- **Remaining withholdings without a ground:** none.
- **State:** NOT BUILT; unchanged by D-569..D-582.
- **Disagreements:** none found.

### IDX-RUT-LATTICE: RUT native reported-OI lattice
- **Method:** none (no kernel). Layer: base (registry `:238`). Reader: Other; members None.
- **Measures:** not computed; release `measure.native_lattice` on RUT (`OWNER_TRACEABILITY.json:3721`, target_slots 0).
- **Standard:** none established.
- **Inputs:** none read.
- **Qualifiers and observations:** none.
- **Undefined on the day:** none in the code.
- **Absent:** none (no slot).
- **Not applicable:** no slot: profile without index objects; graph INACTIVE (`vyreon-graph/src/lib.rs:120`).
- **Retired here:** none.
- **Remaining withholdings without a ground:** none.
- **State:** NOT BUILT; unchanged by D-569..D-582.
- **Disagreements:** none found.

### VIX-DERIVATIVE-LATTICE: VIX native reported-OI lattice
- **Method:** none (no kernel). Layer: base (registry `:239`). Reader: Other; members None.
- **Measures:** not computed; release `measure.native_lattice` on VIX (`OWNER_TRACEABILITY.json:3750`, target_slots 0).
- **Standard:** none established.
- **Inputs:** none read.
- **Qualifiers and observations:** none.
- **Undefined on the day:** none in the code.
- **Absent:** none (no slot).
- **Not applicable:** no slot: profile without index objects; graph INACTIVE (`vyreon-graph/src/lib.rs:121`).
- **Retired here:** none.
- **Remaining withholdings without a ground:** none.
- **State:** NOT BUILT; unchanged by D-569..D-582.
- **Disagreements:** none found.

### VIX-REFERENCE-LEVEL: Separate VIX reference level
- **Method:** none (no kernel). Layer: base (registry `:240`). Reader: Other; members None.
- **Measures:** not computed; release `measure.vix_level` on VIX (`OWNER_TRACEABILITY.json:3779`, target_slots 0). Not the Cboe VIX-method cross-check the surface tests use (`h3-iv-surface/tests/unit.rs:805`), which is no sensor.
- **Standard:** none established.
- **Inputs:** none read.
- **Qualifiers and observations:** none.
- **Undefined on the day:** none in the code.
- **Absent:** none (no slot).
- **Not applicable:** no slot: profile without index objects; graph INACTIVE (`vyreon-graph/src/lib.rs:122`).
- **Retired here:** none.
- **Remaining withholdings without a ground:** none.
- **State:** NOT BUILT; unchanged by D-569..D-582.
- **Disagreements:** none found.

### IDX-L01: Native returned quote widths
- **Method:** none (no kernel). Layer: base (registry `:241`). Reader: Other; members None.
- **Measures:** not computed; release `measure.idx_l01`, applicability I3,V1 (`OWNER_TRACEABILITY.json:3808`, target_slots 0).
- **Standard:** none established.
- **Inputs:** none read.
- **Qualifiers and observations:** none.
- **Undefined on the day:** none in the code.
- **Absent:** none (no slot).
- **Not applicable:** no slot: profile without index objects; graph INACTIVE (`vyreon-graph/src/lib.rs:123`).
- **Retired here:** none.
- **Remaining withholdings without a ground:** none.
- **State:** NOT BUILT; unchanged by D-569..D-582.
- **Disagreements:** none found.

### INT-IDX-ANALYTICS: Native provider-analytic support
- **Method:** none (no kernel). Layer: base (registry `:242`). Reader: Other; members None.
- **Measures:** not computed; release `gate.idx_analytics`, applicability I3,V1 (`OWNER_TRACEABILITY.json:3843`, target_slots 0).
- **Standard:** none established.
- **Inputs:** none read.
- **Qualifiers and observations:** none.
- **Undefined on the day:** none in the code.
- **Absent:** none (no slot).
- **Not applicable:** no slot: profile without index objects; graph INACTIVE (`vyreon-graph/src/lib.rs:124`).
- **Retired here:** none.
- **Remaining withholdings without a ground:** none.
- **State:** NOT BUILT; unchanged by D-569..D-582.
- **Disagreements:** none found.

### IDX-G01: Native provider-gamma OI geometry
- **Method:** none (no kernel). Layer: base (registry `:243`). Reader: Other; members None.
- **Measures:** not computed; release `measure.idx_g01`, applicability I3,V1 (`OWNER_TRACEABILITY.json:3877`, target_slots 0).
- **Standard:** none established.
- **Inputs:** none read.
- **Qualifiers and observations:** none.
- **Undefined on the day:** none in the code.
- **Absent:** none (no slot).
- **Not applicable:** no slot: profile without index objects; graph INACTIVE (`vyreon-graph/src/lib.rs:125`).
- **Retired here:** none.
- **Remaining withholdings without a ground:** none.
- **State:** NOT BUILT; unchanged by D-569..D-582.
- **Disagreements:** none found.

### IDX-PAIR01: Index/ETF nonidentity ontology
- **Method:** none (no kernel). Layer: base (registry `:244`). Reader: Other; members None.
- **Measures:** not computed; release `gate.idx_pair`, applicability I3 (`OWNER_TRACEABILITY.json:3905`, target_slots 0).
- **Standard:** none established.
- **Inputs:** none read.
- **Qualifiers and observations:** none.
- **Undefined on the day:** none in the code.
- **Absent:** none (no slot).
- **Not applicable:** no slot: profile without index objects; graph INACTIVE (`vyreon-graph/src/lib.rs:126`).
- **Retired here:** none.
- **Remaining withholdings without a ground:** none.
- **State:** NOT BUILT; unchanged by D-569..D-582.
- **Disagreements:** none found.

### IDX-PRODUCT01: Native derivative product ontology
- **Method:** none (no kernel). Layer: base (registry `:245`). Reader: Other; members None.
- **Measures:** not computed; release `gate.idx_product`, applicability I3,V1 (`OWNER_TRACEABILITY.json:3933`, target_slots 0). FIELD-OPTBR01's reader refuses a native index key (`h5-field/tests/option_field.rs:302-306`).
- **Standard:** none established.
- **Inputs:** none read.
- **Qualifiers and observations:** none.
- **Undefined on the day:** none in the code.
- **Absent:** none (no slot).
- **Not applicable:** no slot: profile without index objects; graph INACTIVE (`vyreon-graph/src/lib.rs:127`).
- **Retired here:** none.
- **Remaining withholdings without a ground:** none.
- **State:** NOT BUILT; unchanged by D-569..D-582.
- **Disagreements:** none found.

## 4. Company, macro and FIELD

Paths are on `origin/eng-int2`. h5-company files are under `crates/h5-company/src/`; `fnd.rs`, `capval.rs`, `events.rs`,
`ref01.rs` and `mod.rs` mean `science/<file>`. Company bodies are `H5-COMPANY-OWNER-RESULT@1` (`mod.rs:16`) and are
projected by `vyreon-coordinates/src/lib.rs:300-372` (`project_company`): a coordinate of visibility OBSERVATION is served
EXPORT_OBSERVATION; the provider-comparison and vintage-count roles EXPORT_SUPPORT; every other coordinate EXPORT; the
`arrays` (the history arrays) are private (`private_roles_omitted`); a body whose provenance was retrieved more than a
day after T gets the qualification RETROSPECTIVE_PROVIDER_VINTAGE (`lib.rs:285-292`). Every number coordinate built
through `Coordinate::number` passes `h1_numerics::domain::publish` (`mod.rs:179-184`: NaN, an infinity or an overflow is
WITHHELD NUMERICAL_DOMAIN). Written directly, outside that gate: the history-array cells (`json!`, `fnd.rs:2348`), and the
observations built with `json!` (`capval.rs:903, 1023, 1066, 1228`). If CDD-REF01-02 is not SUPPORTED, the other four
owners are withheld whole with its reason (`mod.rs:369-375`, `gated` `mod.rs:452-490`). An undelivered capture
(`FAILED:TRANSPORT:`) or a fundamentals delivery the provider left incomplete (D-356) withholds all five
MISSING_REQUIRED_INPUT (`mod.rs:350-366`, `fnd.rs:2549-2554`). DLM-UNUSUALNESS does not score CDD-MACRO01,
CAPVAL01's price_to_book or provider roles, or FND02's `.as_reported` (`h5-derived/src/unusual.rs:66, 78-85`).

### CDD-REF01-02: Effective company binding
- **Method:** `H5-COMPANY@1` (`vyreon-cli/src/exports.rs:78`, the default of `company_method`, `:111-113`). Layer: base. Reader: Other (`vyreon-sensors/src/lib.rs:230`), projected by `project_company`; no private roles.
- **Measures:** Whether the company resolves to exactly one provider security for its ticker on T: `binding_state` (TEXT `EXACT_SINGLE_EFFECTIVE_BINDING`), `entity_id`, `template_id` (BANKING or NONFINANCIAL: since D-585 (2) from the company record's own `template` field, Intrinio's "fin" banking and any other stated template nonfinancial, `Template::of_company_record`, `h5-company/src/lib.rs:37` (rel2); of the 17 only JPM states "fin"; a record stating none fails the binding's control; on eng-int2 chosen by ticker), `effective_from` (DATE: T itself under the retrospective registry, H5-CDD-SUCC-8@1) and `effective_to` (an open interval: SUPPORTED null, qualification OPEN_INTERVAL_TYPED_NULL) (`ref01.rs:132-215`). It gates the other four company owners.
- **Standard:** none established; Vyreon's own convention (H5-CDD-SUCC-7@1: with several exact-ticker rows, keep the one active, not delisted, primary-listing security last traded on or after T, `ref01.rs:58-130`; H5-CDD-SUCC-8@1 retrospective registry).
- **Inputs:** company capture of T: the Intrinio company record and its securities list (`source.rs:616-690`).
- **Qualifiers and observations:** none (qualification OPEN_INTERVAL_TYPED_NULL on `effective_to`; the projection serves it NOT_APPLICABLE OPEN_INTERVAL_TYPED_NULL, `vyreon-coordinates/src/lib.rs:318-324`).
- **Undefined on the day:** none in the code (no arithmetic).
- **Absent:** PROVIDER_BINDING_UNRESOLVED (no security row carries the ticker, `ref01.rs:154-158`); IDENTITY_CONFLICT (several rows and SUCC-7 leaves not exactly one, `:146-153`); CONTROL_FAILED when the binding evidence fails (company or securities component absent or incomplete, a ticker, company id or row identity that does not echo; `source.rs:626-670`, `ref01.rs:144-145`); MISSING_REQUIRED_INPUT on an undelivered capture (`mod.rs:350-358`).
- **Not applicable:** none stated by the engine; `effective_to` is NOT_APPLICABLE OPEN_INTERVAL_TYPED_NULL in the projection (structural: the interval is open), not in core's `NOT_APPLICABLE_FACTS`.
- **Retired here:** none.
- **Remaining withholdings without a ground:** none found. (Classification: CONTROL_FAILED here includes provider inputs that are absent or describe another instrument; see Notes.)
- **State:** BUILT on eng-rel2, NOT VERIFIED ON A REAL DAY; label `H5-COMPANY@1` since the first build. D-585 (2) changes where the template comes from (the record, not the ticker); no value of the 17 moves, so no label moved. Witness: JPM's and COIN's real company records (COIN states "indu" under SIC 6199, which a SIC rule would have mislaid).
- **Disagreements:** old map 2.10 gives every company owner `H5-COMPANY@5` (`exports.rs:91` on fd319730); on eng-int2 REF01-02 is `@1` and the others have their own labels (`exports.rs:94-111`). The old map's NO_RETAINED_RECORD is a SUCC-7 candidate decision in private evidence (`ref01.rs:85-87`), not a reason.

### CDD-FND01: As-reported fiscal state
- **Method:** `H5-COMPANY@7` (`vyreon-cli/src/exports.rs:94`). Layer: base. Reader: Other (`vyreon-sensors/src/lib.rs:231`); the 13 `<base>.history` arrays are private (company projection).
- **Measures:** For 13 bases (`fnd.rs:276-367`), from the as-reported XBRL facts of filings accepted by T's close: the latest supported fiscal quarter's level (`asset_scale`, `revenue_scale`: ln of the absolute amount, unit `log_currency`; ratios `net_margin`, `operating_margin`, `operating_cash_margin`, `liabilities_to_assets`, `equity_to_assets`, `current_ratio`, `cash_to_assets`, `deposits_to_assets`, `loans_to_assets`; `capital_intensity` |capex|/|revenue|; `return_on_assets_state` net income over the mean of this and the prior period-end assets) (`fnd.rs:1263-1292`); its `fiscal_period_end` and `latest_filed_period_end`; `yoy_difference` and `sequential_difference` (level minus the prior year's or prior quarter's same-basis level, `fnd.rs:2145-2203`); and `yoy_difference.magnitude_percentile_all_prior_min12`, the share of eligible prior year-over-year changes smaller in magnitude than today's, ties (relative 1e-12) counting half (`fnd.rs:2410-2412`), from one eligible prior (`MIN_CONTEXT = 1`, `fnd.rs:27`). Quarters are direct, or FY less Q1-Q3 (income) and year-to-date differences (cash flow) (`fnd.rs:805-886`). `equity_to_assets` divides consolidated equity, noncontrolling interests included (`StockholdersEquityIncludingPortionAttributableToNoncontrollingInterest` first; IFRS `Equity` before `EquityAttributableToOwnersOfParent`), by consolidated total assets (`fnd.rs:100-111`). Revenue reads the total concept `Revenues` first (`fnd.rs:128-143`). Plus `selected_facts_updated_after_t`, the count of the facts read that the provider updated after T's close (`mod.rs:413-436`).
- **Standard:** equity scope: IAS 1 paragraph 54(q)-(r), IFRS 10 paragraph 22, ASC 810-10-45-16 (D-582; from memory, not re-read here); quarter construction and tag aliases: Vyreon's own convention (the release spec section 5.8, D-032, D-079); provider unit codes: the engine's explicit table (H5-CDD-SUCC-4@1, `fnd.rs:235-250`; D-110 18 converged); percentile: Vyreon's own convention (D-135, ties half); BELOW_75_COMPLETE: 40 CFR Part 50's 75% completeness boundary as D-572 adopts it (cited in `fnd.rs:21-26`).
- **Stated (D-582):** Where a foreign filer's unit label changes between filings, the engine joins a period's values only through its tag bridge: a restated comparative known by the close, leading with the concept's current tag, whose winning rows carry the cell's normalized unit, the same fiscal year, period type, period end and fiscal start, and a value equal to the cell's within a relative 1e-9 (`fnd.rs:1006-1076`, `bridge_renamed_tags` `:950-1000`; unit labels themselves are joined by the unit-code table, `fnd.rs:235-250`, and the per-entity currency binding, `fnd.rs:1081-1123`). The reference suite's alternative bridges different labels through a restated comparative at the same value. No retained case yet separates the two readings (October 2026: BABA's history from FY2022 against the suite's FY2023 could be either this bridge or the unit-code table, D-110 18, which converges): the engine's stricter bridge stands, stated, until one is found (evidence owed, read-only: a period where the label bridge and the unit table disagree, with the original fact, the comparative, both units and the acceptance times). Reference: ruling "STATED: D-110 6".
- **Inputs:** company capture of T: Intrinio fundamentals index and as-reported and standardized fact details (`source::facts`), filings accepted by T's close; no same-day parents (`vyreon-graph/src/lib.rs` `n("CDD-FND01","COMPANY",&[])`).
- **Qualifiers and observations:** PROVIDER_BASIS on a translated scale level and its changes, and on ROA and its changes, and on their percentiles (`fnd.rs:2080-2089, 2170-2172, 2333-2335`); BREAK_IN_SERIES on a change whose two endpoints differ only in the filer's tagged concept, the percentile then reading priors on the current basis only (`fnd.rs:2131-2168, 2220-2224`); BELOW_75_COMPLETE on a percentile with fewer than 75% (rounded up) of its considered prior changes eligible (`fnd.rs:2326-2329`). Legacy qualifications (not D-570 codes): CURRENCY_TRANSLATED_BY_PROVIDER_AT_PERIOD_RATE, SUPERSEDED_BY_LATER_FILED_PERIOD, ANNUAL_FILER_FISCAL_YEAR_ENDPOINT, AVAILABILITY_CLOCK_PROVIDER_FILING_DATE. No OBSERVATION roles.
- **Undefined on the day:** ZERO_DENOMINATOR by own exact-zero tests in `Ctx::point` (`fnd.rs:1263-1292`), not through `domain::div`: a ratio's or abs-ratio's denominator 0 and ROA's mean assets 0; a scale amount of 0 is LOG_OF_NON_POSITIVE (ln|0|; D-584 (4), `Reason::LOG_OF_NON_POSITIVE`, `fnd.rs:1272` (rel2)); a non-zero sub-resolution denominator publishes. NUMERICAL_DOMAIN through `Coordinate::number` (`mod.rs:179-184`). The percentile with no eligible prior: INSUFFICIENT_ELIGIBLE (`fnd.rs:2278-2297`), arithmetically undefined but a reason core's census classes ABSENT (not in `UNDEFINED_ON_THE_DAY_REASONS`).
- **Absent:** MISSING_REQUIRED_INPUT (no position, a quarter not constructible, a later-filed statement, ROA's prior assets not a direct period-end, `fnd.rs:805-886, 1236-1246, 1408-1426`); INVALID_REQUIRED_INPUT (the period's winning fact unreadable or duplicates disagreeing beyond relative 1e-9, `fnd.rs:640-658, 787-794, 1228-1230`); NOT_REPORTED_BY_FILER, WITHHELD (a line the filer reports in no admitted filing while reporting the base's other input), on every coordinate of the base, its empty history array WITHHELD with `reason` (`fnd.rs:1959-1965, 2016-2044`; `mod.rs:94-97`); IDENTITY_CONFLICT (two period ends at one fiscal position, gating the base rather than falling back, `fnd.rs:1188-1260, 1408-1414`); REPRESENTATION_INCOMPATIBLE (a change or a quarter derivation across a unit, duration or statement difference, `fnd.rs:902-921, 2161`); NO_PRIOR_HISTORY (no prior position). A changed prior position states its own reason and period end (D-286, `fnd.rs:2164`).
- **Not applicable:** the banking-template bases for non-banks and `current_ratio` for a banking filer, JPM (`fnd.rs:1996-2009`): an outside fact by core (`NOT_APPLICABLE_FACTS`); since D-585 (2) the template is the company record's own `template` field (`Template::of_company_record`, `h5-company/src/lib.rs:37` (rel2)), no longer chosen by ticker. `sequential_difference` for an annual filer (`fnd.rs:2188-2201`): the engine reads "annual filer" from the day's own flows (`fnd.rs:738-745`, D-031), so 6.0 (d) applies. Core does not decide it by `FILING_REGIMES` (corrected 2026-12-02, fix list X5): `NOT_APPLICABLE_FACTS` lists CDD-FND01 for the sensor as a whole (`core-db/src/coverage.rs:60`), so every CDD-FND01 piece the engine states NOT_APPLICABLE is outside the count, whatever the filer's dated regime (`piece_class`, `coverage.rs:705-735`); only CDD-CAPVAL01's public float is judged by the regime (`REGIME_NOT_APPLICABLE`). Gating FND01's annual-only pieces by `FILING_REGIMES` is a proposed line.
- **Retired here:** D-361's withholdings of ROA across two translated period ends, a translated scale's change and percentile (D-573 4.6.3, PROVIDER_BASIS instead); a tag-only concept change as REPRESENTATION_INCOMPATIBLE (D-573 amendment 1, BREAK_IN_SERIES); TSLA's zero contract revenue (D-573 4.6.5, the `Revenues` total first); the percentile's 12-prior minimum (D-572; `MIN_CONTEXT` 12 -> 1); the NOT_APPLICABLE state of a line the filer never reports (D-582 row 14 as amended: ABSENT); the reason-less WITHHELD history array (D-578 U13).
- **Remaining withholdings without a ground:** (1) an annual filer's FY flow whose span is not 350-380 days is MISSING_REQUIRED_INPUT (`fnd.rs:833`), a fixed window; (2) D-361's derived quarter over translated flows stays REPRESENTATION_INCOMPATIBLE (`fnd.rs:917-921`), kept by D-573 ("no filer of the 64 reaches it"), though D-573's own reasoning would publish it with PROVIDER_BASIS. UNKNOWN_CLOCK on the changes and percentile (`fnd.rs:2162, 2233-2250`, the FIXES "owner call") fires only under `AcceptanceClock::Missing`; the published evaluation is `Options::governed()` with `ProviderFilingInstant` (`mod.rs:326-334`, `bin/science.rs:122, 175`), so it is not reached on a published body.
- **State:** BUILT on eng-rel2, NOT VERIFIED ON A REAL DAY (the canary); changed by D-572, D-573 (4.6.3, 4.6.5 and amendment 1), D-578 (U13), D-580 (the gate), D-582 (equity scope, row 14), D-584 (4) (ln|0| named LOG_OF_NON_POSITIVE) and D-585 (2) (the template from the record); label `H5-COMPANY@7` rides both.
- **Disagreements:** (a) `fnd.rs:39-46` documents `AcceptanceClock::Missing` as the governed binding and `ProviderFilingInstant` as "counterfactual only (never published)"; `Options::governed()` uses `ProviderFilingInstant` (`mod.rs:326-334`). (b) `mod.rs:33-37`'s doc on NOT_REPORTED_BY_FILER still says "not applicable to this company as reported"; the code states it WITHHELD/MISSING (`mod.rs:94-97`), as D-582 rules. (c) Old map 2.10: label `@5` (now `@7`); REPRESENTATIONS_DISAGREE listed among FND01's reasons: it is an FND02 qualification (`fnd.rs:2753`). (d) The 4.12.5 STATED text said the comparative carries "the same normalized unit, period and value": the code allows a relative 1e-9 on the value and also requires the same fiscal start and dimensionless RESTATED rows (`fnd.rs:1023-1066`); corrected above.

### CDD-FND02: Provider-standardized fiscal companion
- **Method:** `H5-COMPANY@5` (`vyreon-cli/src/exports.rs:98`). Layer: base. Reader: Other (`vyreon-sensors/src/lib.rs:232`); no private roles.
- **Measures:** For five of FND01's bases (`revenue_scale`, `net_margin`, `operating_cash_margin`, `liabilities_to_assets`, `cash_to_assets`; `fnd.rs:369-375`): the provider-standardized level at its latest supported position (`.standardized`), FND01's as-reported formula at that same position (`.as_reported`), their difference standardized minus as-reported (`.difference`) and its `.fiscal_period_end` (`fnd.rs:2640-2760`); plus `selected_facts_updated_after_t`.
- **Standard:** none established; Vyreon's own convention (the release spec section 5.8; D-505: the as-reported side states what FND01 states).
- **Inputs:** the same fundamentals capture as FND01, both representations.
- **Qualifiers and observations:** none of D-570's codes are attached. Legacy qualifications: REPRESENTATIONS_DISAGREE on all three when |standardized - as-reported| exceeds 25% of the larger magnitude (`REPRESENTATION_DISAGREE_MAX`, `fnd.rs:2448, 2750-2755`; it names, never withholds); CURRENCY_TRANSLATED_BY_PROVIDER_AT_PERIOD_RATE on scale values when a currency label was rebound (`fnd.rs:2741-2748`).
- **Undefined on the day:** ZERO_DENOMINATOR on either side from `Ctx::point`'s exact-zero tests (`fnd.rs:1263-1292`); NUMERICAL_DOMAIN through `Coordinate::number` (`fnd.rs:2690`, `mod.rs:179-184`).
- **Absent:** the standardized side's own reason (as FND01's list); the as-reported side's reason with NOT_REPORTED_BY_FILER for a line the filer never reports (`fnd.rs:2664-2671`); REPRESENTATION_INCOMPATIBLE on the difference where the two sides' position, period end, unit or component methods differ (`fnd.rs:2685-2712`); UNKNOWN_CLOCK only under `AcceptanceClock::Missing` (`fnd.rs:2664-2669`; not in the published evaluation).
- **Not applicable:** none (FND02's ids are applicable for every template, `fnd.rs:2450-2461`).
- **Retired here:** the NOT_APPLICABLE state of a line the filer never reports (D-582 as amended); the contract-revenue element ahead of `Revenues` on the as-reported side (D-573 4.6.5).
- **Remaining withholdings without a ground:** none found (the 25% cut labels only; it is a fixed threshold, outside D-570's vocabulary, where DIFFERS_FROM_REFERENCE exists).
- **State:** BUILT on eng-int2, NOT VERIFIED ON A REAL DAY; changed by D-573 (4.6.5), D-580, D-582 (row 14).
- **Disagreements:** old map 2.10 gave FND02 FND01's reason list "not separated" and the label `@5` on fd319730 (the same digit now, a different label history: `@4` D-573, `@5` D-582). The fixed 25% REPRESENTATIONS_DISAGREE threshold sits against the lens's "no fixed threshold decides what is published" only as a label; flagged, not a withholding.

### CDD-CAPVAL01: Provider capital and valuation context
- **Method:** `H5-COMPANY@6` (`vyreon-cli/src/exports.rs:111`). Layer: base. Reader: Other (`vyreon-sensors/src/lib.rs:233`); provider-comparison roles EXPORT_SUPPORT, observations EXPORT_OBSERVATION.
- **Measures:** Provider share and float context: `reported_shares_outstanding`, `adjusted_shares_outstanding` (the reported count on T's split basis from the daily bars, D-188), `public_float_value`, `public_float_shares`, each with `.effective_date` (`capval.rs:114-126, 758-899`); `float_to_latest_reported_shares` (float shares over the latest positive reported count at or before the float date, both on T's split basis, `capval.rs:1160-1290`); and four engine-computed valuations on T (`capval.rs:920-1075`): `daily_market_cap` = T's unadjusted close x the shares visible by filing on T's basis (a depositary receipt: over the whole ordinary shares per receipt the provider's own market cap implies); `enterprise_value` = market cap + debt + finance leases + preferred + minority + temporary equity - cash - short-term investments from the latest standardized balance sheet (`fnd.rs:1478-1556`); `earnings_yield` = trailing four quarters' (annual filer: latest year's) net income to common over market cap (`fnd.rs:1663-1770`); `price_to_book` = market cap over the parent's common equity (parent equity, D-032 order, less preferred; `fnd.rs:113-120, 1879-1915`). Each valuation has the provider's own figure, the relative difference and a difference class beside it (D-261, `capval.rs:1110-1158`); `iso_currency`; `selected_facts_updated_after_t`.
- **Standard:** market cap: CRSP's price times shares outstanding from the latest report available (cited in `capval.rs:905-909`, from memory); preferred deduction FAS 128 paragraph 9 / ASC 260-10-45-11 (`fnd.rs:68-75`); enterprise value: Vyreon's own convention (D-260); price to book on the parent's equity: D-032 order (D-582 keeps it); the receipt ratio: Vyreon's own convention (D-259, the provider as reference).
- **Inputs:** company capture of T: shares, public float, daily metrics (comparison and receipt ratio only), fundamentals (for visibility by filing and the valuation inputs), the bound security record (currency, type), and the company's daily bars (T's unadjusted close and splits) (`capval.rs:620-700`; `bin/science.rs:110-171`).
- **Qualifiers and observations:** PROVIDER_BASIS on enterprise value, earnings yield and price to book when the valuation's fundamentals were translated by the provider (`capval.rs:1068-1074`). OBSERVATION roles (D-573): `reported_shares_outstanding.change_factor_without_split` (`:903`), `daily_market_cap.ordinary_shares_per_receipt_implied` (`:1016-1024`), `enterprise_value.preferred_as_reported`, `.preferred_standardized` (`:1050-1058`), `earnings_yield.quarter_gaps_days` (`:1060-1062`), `price_to_book.common_equity` (`:1064-1067`), `float_to_latest_reported_shares.exceeds_shares_outstanding` (`:1228`). Legacy qualifications name the formulas and CURRENCY_TRANSLATED_BY_PROVIDER_AT_PERIOD_RATE.
- **Undefined on the day:** ZERO_DENOMINATOR (COMMON_EQUITY_ZERO) on price to book over a common equity of exactly 0, an own exact-zero test (`capval.rs:607-612`); ZERO_DENOMINATOR on a provider relative difference against an engine value of 0 (`capval.rs:1135-1140`); NUMERICAL_DOMAIN through `Coordinate::number`. A negative book publishes signed (D-573 (g)).
- **Absent:** MISSING_REQUIRED_INPUT with its cause qualification: no share count on the session basis, session close not read, security currency not proved, security type not stated, a receipt whose implied ordinary-shares-per-receipt is not within 1e-4 of a whole number (UNIT_OF_THE_COUNT_NOT_IDENTIFIED), a split basis not established, a later-filed statement, a noncontrolling or preferred line not separable (`capval.rs:925-967, 829-841`; `fnd.rs:1663-1915`); EMPTY_DELIVERED_POPULATION / INVALID_REQUIRED_INPUT per component (`capval.rs:541-559`); UNKNOWN_CLOCK on the float readings while a float row of unknown filing clock dated after every visible one exists (`capval.rs:796-815, 1167-1175`; D-578: an absent input); REPRESENTATION_INCOMPATIBLE where a fundamental input's currency is not the security's (`capval.rs:581-587`); IDENTITY_CONFLICT on a statement whose duplicate lines disagree; INVALID_REQUIRED_INPUT for a negative float (`capval.rs:1250-1262`); CONTROL_FAILED (FAILED) for a component whose own request failed (`capval.rs:782-786, 1162-1166`).
- **Not applicable:** JPM's enterprise value (Q `NOT_MEANINGFUL_FOR_A_DEPOSIT_TAKING_INSTITUTION`): the engine detects it from deposit lines in the day's standardized balance sheet (`fnd.rs:1498-1500`), core holds it as a Table A fact (D-260). A foreign filer's public float, `public_float_*` and the float ratio: state NOT_APPLICABLE with reason NOT_REPORTED_BY_FILER (`capval.rs:533-539, 682-694`), the filer read as foreign from the day's annual-only flows (6.0 (d)); core decides it by `FILING_REGIMES` / `REGIME_NOT_APPLICABLE`.
- **Retired here:** the float ratio's 1.02 cap (D-573 4.6.4 (a)); D-260's withholding of enterprise value on disagreeing preferred lines (4.6.4 (b)); the 75-105 day consecutive-quarter test (4.6.4 (c)); D-030's share-count-jump withholding (4.6.4 (e)); a non-positive book's withholding, now signed or ZERO_DENOMINATOR (4.6.4 (g)); D-361's trailing sum of translated quarters (4.6.3).
- **Remaining withholdings without a ground:** (1) the receipt ratio's whole-number test at a relative 1e-4 (`RECEIPT_RATIO_TOLERANCE`, `capval.rs:37, 567-571`) decides that a receipt's market values are absent (settled as an absence by D-573 C6, but the cut is a fixed constant); (2) the standardized statement's reconciliation in `net_claims` withholds enterprise value IDENTITY_CONFLICT when the derived preferred, minority or temporary equity is below -1, or a stated total preferred differs from the derived one by more than 1 currency unit, and MISSING where a line's parent total misses the lines present by more than 1 (`fnd.rs:1503-1522`): a check that reconciles and withholds, a fixed tolerance; (3) the per-entity currency binding that decides whether a home-currency label is the provider's dollar translation (within 0.5%, contradiction outside 0.5-2x, `fnd.rs:1088-1100`) feeds the REPRESENTATION_INCOMPATIBLE currency test (indirect).
- **State:** BUILT on eng-int2, NOT VERIFIED ON A REAL DAY; changed by D-573 (4.6.3, 4.6.4), D-580; D-582 split the parent's equity into its own concept with no value change and no label bump.
- **Disagreements:** old map 2.10 strings COMMON_EQUITY_NOT_POSITIVE (now COMMON_EQUITY_ZERO, `capval.rs:44`), RECEIPT_RATIO_NOT_WHOLE and PROVIDER_VALUE_ABSENT (difference classes, `capval.rs:70-74`, not reasons), DEPOSITARY_RECEIPT_RATIO_NOT_ESTABLISHED (still defined, `:26`; the receipt path now states UNIT_OF_THE_COUNT_NOT_IDENTIFIED); label `@5` (now `@6`). Core's census lists "a 20-F filer's public float (filing regime)" and "JPM's enterprise value" as outside facts; the engine derives both from the day's data (`capval.rs:682-687`, `fnd.rs:1498`).

### CDD-EVENTS01: Typed corporate-event context
- **Method:** `H5-COMPANY@5` (`vyreon-cli/src/exports.rs:105`). Layer: base. Reader: Other (`vyreon-sensors/src/lib.rs:234`); the release history arrays (`sec_filing.earnings_release_8k_at.history`, `..._6k_at.history`) are private (read by DLM-EVENT-WINDOW and DLM-IV-CRUSH).
- **Measures:** Five typed event slots, each the selected row's members (`events.rs:26-57`): expected earnings (the first forecast row not already confirmed by a flagged release within D-073's window of 7 days before to 3 days after, `events.rs:257-283, 587-597`: `expected_date`, `expected_8k_at`, `earliest_date`, `latest_date`); the latest periodic report known by T's close (10-Q, 10-K, 20-F, 40-F originals first; `period_end`, `report_type`, `filing_date`, `accepted_at`, `accepted_utc_date`); the latest dividend (same-ex-date records summed, D-440) and split; the latest insider filing. Plus the release anchor of the issuer's regime, `sec_filing.earnings_release_8k_at` or `sec_filing.earnings_release_6k_at` (the latest provider-flagged original 8-K or 6-K accepted by the close), and `expected_earnings.forecast_basis` / `.forecast_captured_at` (`events.rs:894-1060`).
- **Standard:** release form by filing regime: 17 CFR 240.13a-11(b) and 240.13a-16 (D-573, verified there; not re-read here); multiple dividends on one day summed: S&P DJI Equity Indices Policies & Practices (D-440, cited in `events.rs:658`); the date-only acceptance bounds: EDGAR's filing-date rule (acceptance to 22:00 ET, 17:30 ET cut; D-302, D-578); otherwise Vyreon's own convention (D-073 window, D-079, H5-CDD-SUCC-6@1).
- **Inputs:** company capture of T: expected earnings, SEC filings (366-day window), dividends, splits, insider filings (`plan.rs:256-311`); no parents.
- **Qualifiers and observations:** LOWER_BOUND on a date-only provider instant (an acceptance, `expected_8k_at`, a release anchor), published as its earliest possible instant, with the OBSERVATION `<role>.upper_bound_exclusive` beside it (`events.rs:696-711, 885-892`; SEC bounds 17:30 New York on the EDGAR business day before the date to 00:00 New York the day after, `:232-235`; forecast bounds the date's UTC start to 00:00 New York the day after, `:238-240`); AS_CAPTURED on `expected_earnings.expected_date` (`events.rs:715-719`). OBSERVATION roles: `sec_filing.earnings_release_8k_at.later_release_may_be_missing` (`:877`), `sec_filing.earnings_release_6k_at.flagged_count` (`:831`). No UPPER_BOUND is attached anywhere.
- **Undefined on the day:** none in the code (only an exact decimal sum of dividend records, `events.rs:141-167`). Conditional (6.0 (h), core `CONDITIONAL_ROLES`): `dividend.withholding_anchor` and `split.withholding_anchor` NOT_APPLICABLE when the complete 366-day population holds no row (`events.rs:653-661`); the release anchor NOT_APPLICABLE when no flagged release and no possibly-missing one is known (`events.rs:872-875`; the 6-K anchor `:826-829`).
- **Absent:** MISSING_REQUIRED_INPUT for every `expected_earnings.*` when the forecast population's last page was retrieved after the next session's open, the anchor qualified FORECAST_CAPTURED_AFTER_SESSION (`events.rs:493-502`); UNKNOWN_CLOCK when that capture instant or the boundary cannot be read (`:484-491`), and on a type whose latest row is dated T with no readable acceptance (insider filing, periodic report; `:599-610`); MISSING_REQUIRED_INPUT / INVALID_REQUIRED_INPUT / EMPTY_DELIVERED_POPULATION per member and type (`events.rs:169-200, 653-671`); both release anchors MISSING_REQUIRED_INPUT, FILING_REGIME_NOT_ESTABLISHED, when no periodic report or current report establishes the regime (`:1007-1016`); CONTROL_FAILED (FAILED) for a type whose own request failed, and for expected earnings and insider filings when the filings request failed (`events.rs:950-979, 993-998`).
- **Not applicable:** the other regime's release anchor NOT_APPLICABLE with FILING_REGIME_FORM_6K or _8K (`events.rs:812-821, 1000-1006`); the regime is read from the issuer's own filings in T's capture (the latest periodic report known by the close, `events.rs:771-797`), i.e. the day's data (6.0 (d)); core's `FILING_REGIMES` dates it for every company filer (C-129) and classes the other regime's anchor by it.
- **Retired here:** D-383's and D-503's withholding of a date-only instant (D-578 U14, LOWER_BOUND); D-288's, D-302's and D-382's withholding of a known latest release anchor (D-573 4.6.4 (d), observation plus POSSIBLY_INCOMPLETE history, `events.rs:1018-1035`); the forecast published regardless of capture time (D-573 4.6.2: absent after the next open).
- **Remaining withholdings without a ground:** the expected-earnings slot is still withheld whole when an 8-K of unknown release flag (D-288, `events.rs:615-628`), a release 8-K of unknown acceptance (D-302, `:630-638`) or a periodic report without release evidence (D-382, `:640-651`) falls in the forecast row's D-073 window: "a confirmation may exist", not shown to be absent or another day's data (census row 8 marks these FIX, HYPOTHESIS, no first-build witness; D-573 4.6.4 (d) converted only the release anchor). The D-073 window (-7/+3 days) and `may_confirm`'s (-4/+2) are fixed constants.
- **State:** BUILT on eng-int2, NOT VERIFIED ON A REAL DAY; changed by D-573 (4.6.2, 4.6.4 (d), 4.6.6, and the UNKNOWN_CLOCK fix `9a3fecc6`), D-578 (U14). Date-only release 8-K path: no real case frozen, untested (D-578).
- **Disagreements:** (a) the brief and plan wording "LOWER_BOUND/UPPER_BOUND": the code attaches LOWER_BOUND only and states the upper end as an observation (`events.rs:707-709, 890-891`), as D-578's text says. (b) D-573 (C10) defines the 6-K anchor as one "with an exact acceptance"; after D-578 a date-only flagged 6-K is kept and the anchor publishes its LOWER_BOUND (`events.rs:799-810, 832`). (c) `events.rs:204-210`'s doc still says a date-only acceptance "counts only from the next session"; the code counts it once the bounds' upper end is at or before T's New York start (`:211-220`). (d) Old map 2.10: "the expected date is the provider's forecast as captured, not as of T" (now absent when captured after the next open); label `@5` (now `@5` again, after `@4` in D-573). (e) Core's `CONDITIONAL_ROLES` describes EVENTS01's NOT_APPLICABLE as "the latest event exists only when one fell in the window"; the engine also states NOT_APPLICABLE for the other regime's anchor, which is a regime fact, not an empty window.

### CDD-MACRO01: Three-series current-vintage macro context
- **Method:** `CDD-MACRO01-REVISED-HISTORY-LATEST24@4`, schema `CDD-MACRO01-RESULT@2`, science `CDD-MACRO01@S64-3.0.0-reference-06-section-5.8-D-305-D-381-D-573` (`h3-asset/src/h4_macro.rs:15-16`, `macro01_production.rs:23`). Layer: base. Reader: Other (`vyreon-sensors/src/lib.rs:235`; Members::Securities, one slot per asset, all 64 with the same content). Not scored by DLM-UNUSUALNESS (`h5-derived/src/unusual.rs:78`).
- **Measures:** For CPIAUCNS (CPI-U, not seasonally adjusted), FEDFUNDS and INDPRO (seasonally adjusted): the latest observation released by T (`value`, `observation_date`), the provider's `native_unit`, `frequency`, `seasonal_adjustment`, and a `history` of the latest 24 observations (`macro01_production.rs:12-18, 268-300`; `h3-macro/src/lib.rs:479-527`). An observation counts from its published release date (BLS and Fed G.17 release table from April 2022 data; outside it a fixed lag of 16 days for CPI, 18 for INDPRO after the next month starts; FEDFUNDS the day after the first Federal Reserve business day of the next month) (`h3-macro/src/lib.rs:66-147, 165-177`). Capture-time roles (`*.vintage_captured_at`, INDPRO's `vintage_basis`; visibility SUPPORT). 26 fixed roles plus a revision record per revised series (`macro01_production.rs:164`).
- **Standard:** series break: SDMX CL_OBS_STATUS "B" (D-573; `macro01_production.rs:326`); reference period of an index: IMF Quarterly National Accounts Manual 2017 para 8.48 (D-573, verified there; `h3-macro/src/lib.rs:366-375`); revision record: ALFRED's vintage convention (D-573); release clocks: the BLS and Fed G.17 release calendars and Fed holidays (K.8) (`h3-macro/src/lib.rs:89-104, 156-163`; D-079, D-081, D-380, D-381).
- **Inputs:** category `macro`: Intrinio economic indices CPIAUCNS, FEDFUNDS, INDPRO (metadata, complete history pages, a terminal probe); and core's context beside the capture (the previous reading's INDPRO reference year, the session's earliest kept capture; `h3-macro/src/lib.rs:179-262`). No parents.
- **Qualifiers and observations:** BREAK_IN_SERIES on `INDPRO.value` and `INDPRO.history` exactly when the observed reference year differs from the previous reading's (`macro01_production.rs:323-333`); AS_CAPTURED on a series' `value` and `history` whose history was captured after the next session's open (`:334-345`). OBSERVATION roles: `INDPRO.reference_year`, `INDPRO.unit_label_agrees`, `INDPRO.previous_reference_year`, `INDPRO.previous_reading_date` (`:155-160, 310-321`), and `<S>.revised_from` (value, date and capture time of the session's earliest kept capture where it selected another value or date, `:346-359`).
- **Undefined on the day:** none in the code (values are the provider's; no arithmetic on a published value). The reference-year observation is MISSING_REQUIRED_INPUT when no year of twelve monthly observations averages 100 within half a unit of its last decimal place, IDENTITY_CONFLICT when several do (`macro01_production.rs:188-200`, `h3-macro/src/lib.rs:376-406`); the value still publishes. h3 direct writer: a non-finite value would fail the body's RFC 8785 serialisation (ENGINE FAULT); in practice a non-finite provider value is refused earlier (below); per-role UNDEFINED owed (D-580).
- **Absent:** MISSING_REQUIRED_INPUT for a series whose metadata matched but which has no observation released by T (`WITHHELD_NO_OBSERVATION`); INVALID_REQUIRED_INPUT for every other non-supported state, including a series not delivered (`WITHHELD_NOT_DELIVERED`) and the metadata gates (`macro01_production.rs:87-118`; `h3-macro/src/lib.rs:438-456`). Wrong identity, frequency or seasonal adjustment is another series (other-instrument ground). `previous_reference_year` / `previous_reading_date` MISSING_REQUIRED_INPUT when core served no previous reading. A faulted slot: all 26 roles withheld with the containment reason (`macro01_production.rs:388-430`).
- **Not applicable:** none.
- **Retired here:** INDPRO's unit-label gate and D-044's 2017 override (`observed_base_verified`): the label decides nothing, the reference year is read from the observations (D-573 4.6.1; the first build's 49,968 INVALID_REQUIRED_INPUT, census row 6).
- **Remaining withholdings without a ground:** (1) CPI's and FEDFUNDS's unit-label gate (WITHHELD_WRONG_UNIT) and an unparseable `observation_start` (WITHHELD_INVALID_START) still withhold the series (`h3-macro/src/lib.rs:438-456`; census U11 FIX, not built); (2) a non-finite value or two values for one date anywhere in a delivered history (`h3-macro/src/lib.rs:493-504`) is not a per-series withholding: the error propagates out of the readback (`h3-macro/src/source_capture.rs:549`, `?`), so one series' bad row fails the shared macro preparation for all three series (INFERRED: every asset's slot is then faulted); (3) the fixed release lags outside the release table (16/18 days, `h3-macro/src/lib.rs:73-83`) assume a release date.
- **State:** BUILT on eng-int2, NOT VERIFIED ON A REAL DAY; changed by D-573 (4.6.1, 4.6.2 and amendment 3, the faulted slot's labels).
- **Disagreements:** (a) D-573 says a non-finite value and two values for one date "still withhold"; the code fails the whole readback (above). (b) Old map 2.11: 20 roles, method `@3`, the INDPRO override; now 26 fixed roles plus revision records, `@4`, schema `@2`, no override. (c) `macro01_production.rs:388-390`'s doc says a faulted slot has "all 20 roles"; `faulted_roles` builds 26 (`:416-430`). (d) A series not delivered is stated INVALID_REQUIRED_INPUT (`macro01_production.rs:107-115`), an absent input under an invalid-input label (same census class, ABSENT).


### FIELD family

Shared facts for the FIELD entries below (cited once here, referred to as "shared"):
- **Labels.** Daily and intraday FIELD owners: method `H5-FIELD@5` (`vyreon-cli/src/exports.rs:50`; @4 D-571 S30, @5 D-578
  U4), science `<id>@S64-3.0.0-reference-08-overlay-12`, intraday owners `<id>@D-085` (`exports.rs:36-38`). Option owners
  (SUP01, OPTBR01): `H5-FIELD-OPTIONS@4` (`exports.rs:64`), science `FIELD-SUP01@S64-3.0.0-overlay-12`,
  `FIELD-OPTBR01@S64-3.0.0-overlay-12/D-397` (`exports.rs:51-57`).
- **Daily panel.** VS-P01's `adjusted_r1` (factor-basis log return) and `raw_r1` (split-free raw) per member, read by
  re-running P01's own `calculate_for_asset` (`h3-asset/src/h5_field_panel.rs:84-123`) over 376 frozen-calendar sessions
  (`vyreon-cli/src/day.rs:168`); a session the day's universe states the member not listed is a row NOT_APPLICABLE
  NOT_LISTED (`h5_field_panel.rs:41-52`; D-571 D3, BEFORE DATA BEGINS by S18); an unreadable member view is ENGINE_FAULT
  (`:25-37`). Intraday panel: D111's 15-minute closing quote midpoints, 190 sessions (`day.rs:169`, 189 prior + T).
- **Roster (D-571 4.8.1; `h5-field/src/roster.rs:78-117`, `:199-208`).** A member is in a window's roster when it has a
  usable observation on every recorded session and is not constant there; a session no member has is unrecorded (named,
  removes no member); no threshold. States `{W}.member_count`, `{W}.sessions`, `{W}.roster.status` (INCLUDED, NOT_LISTED,
  ENGINE_FAULT, MISSING_SESSIONS, CONSTANT, NO_SESSION_RECORDED), `{W}.roster.missing_sessions`,
  `{W}.unrecorded_sessions` (`roster.rs:138-168`). Standard: complete-case analysis (Little and Rubin, *Statistical
  Analysis with Missing Data*); random-matrix practice of continuously observed members (Laloux et al. 1999, PRL 83;
  Plerou et al. 2002, PRE 65); all from memory, as D-571 cites them.
- **Numerical gate (D-580).** Every FIELD value built through `Scalar::supported/number`, `Cell::value/number`,
  `Array::numbers` passes `h1_numerics::domain::publish`: NaN/inf is WITHHELD NUMERICAL_DOMAIN (no detail field)
  (`output.rs:92-106`, `:110-112`, `:196-199`). Direct (not gated): OPTBR01's copied member cells
  (`option_field.rs:769-773`, `:883-887`). FIELD's own zero tests (variance, scale, totals) are exact comparisons in
  `h5-field`, not `domain` (D-580's resolution test is not applied in h5-field).
- **Level context (`context.rs:50-126`).** `<level>.level_percentile_cap126`: PCT.MIDRANK (ties half, relative 1e-12,
  `h1_numerics::rank_ties_half`) of T's level among the supported levels of the fixed 126 panel sessions before T;
  minimum 1 (D-572), BELOW_75_COMPLETE under 95 supported (`:81-83`); no session before T NO_PRIOR_HISTORY, sessions but
  none supported INSUFFICIENT_ELIGIBLE (`:73-76`); companions `.reference_count/_start/_end`, `.reference` array.
- **Disposition (`vyreon-coordinates/src/lib.rs:184-200`, `:364-366`).** Reader::Field owners are projected: matrices,
  `.common_mask`, `object_return_state` and `permutation_exceedance` private; `pair.*`, `.object_value_state`,
  `.reference`, `*_q95`/`*_q99` EXPORT_SUPPORT; the rest EXPORT, each with its `qualifiers` list (`[]` when none);
  OBSERVATION arrays served EXPORT_OBSERVATION. Reader::Other FIELD owners (SUP01, SUB01, DIM01) are not projected.
- **Qualifier order.** `Scalar::qualify` sorts by a key that knows only PARTIAL_SAMPLE and THIN_INPUT (`output.rs:175`),
  so BELOW_75_COMPLETE sorts first, not in D-570's vocabulary order as its comment says; `check_role_qualifiers` does
  not check order (`vyreon-coordinates/src/lib.rs:151-167`). Cosmetic.

### FIELD-SUP01: Coordinate-local field support tensor
- **Method:** `H5-FIELD-OPTIONS@4` (`vyreon-cli/src/exports.rs:64`), science `FIELD-SUP01@S64-3.0.0-overlay-12`. Layer: base. Reader: Other (not projected to readers; `vyreon-sensors/src/lib.rs:246`); no private roles listed.
- **Measures:** For each of the 64 members and ten source coordinates (640 keys; five families: price return, option OI, option quote, provider IV, volume support), whether the source coordinate was SUPPORTED on T: BOOLEAN true, or null with the source's own state and reason (first applicable in Section 5.3's order). Keys are RFC 8785 JCS eight-member arrays in governed order (`option_field.rs:139-210`, `:457-558`).
- **Standard:** none established (the release specification's Section 5.10 tensor; Vyreon's own convention).
- **Inputs:** same-day exports of VS-P01 (`adjusted_r1`, `raw_r1`), VS-O02 (`call_share`, `cell_hhi`, `effective_count`), VS-L01 (`eligible_fraction`, `relative_width.median`), VS-V02 (`provider_iv.eligible_fraction`, `provider_iv.median`), VS-O06 (`reported_nonmissing_fraction`) (`option_field.rs:139-210`; graph `FIELD_OPTIONS_READS`).
- **Qualifiers and observations:** its one role `support_tensor` has visibility OBSERVATION (`option_field.rs:546-556`; D-571 4.8.3 S7); no qualifiers.
- **Undefined on the day:** none in the code (a support flag, no arithmetic).
- **Absent:** a member's missing export MISSING_REQUIRED_INPUT; an unreadable one ENGINE_FAULT (`:484-486`); a failed required control CONTROL_FAILED; otherwise the upstream reason copied (e.g. PROVIDER_VOLUME_INCOMPLETE, PROVIDER_ANALYTICS_COVERAGE in the first build's tally, census rows 23, 44). A wrong population, a missing source coordinate or a key out of order fails the whole body (`:458-466`, `:492-497`, `:527-535`): ENGINE FAULT.
- **Not applicable:** none of its own; copies an upstream NOT_APPLICABLE.
- **Retired here:** none (the tensor never withheld; D-571 made it an observation).
- **Remaining withholdings without a ground:** none found.
- **State:** BUILT on eng-int2, NOT VERIFIED ON A REAL DAY (the canary); changed by D-571 (observation; label @3 to @4).
- **Disagreements:** none with core: it is `Reader::Other` and not projected (`vyreon-sensors/src/lib.rs:246`; `vyreon-coordinates/src/lib.rs:364-366`), its only role an OBSERVATION, and core counts it in the private column (`PRIVATE_SENSORS`, C-121). Old map (`docs/SENSORS.md` 2.12) gives `H5-FIELD-OPTIONS@3`; code @4.

### FIELD-BR01: Cross-security signed breadth
- **Method:** `H5-FIELD@5` (shared). Layer: base. Reader: Field.
- **Measures:** On T's cross-section of supported member daily log returns (N_t of 64): counts and fractions of positive, negative and zero returns, signed prevalence p+ - p-, directional synchronization |p+ - p-| and fragmentation 1 - |p+ - p-| (`daily.rs:52-100`). Level context on `directional_synchronization` (`daily.rs:409`; shared).
- **Standard:** market breadth (advance/decline proportions), a market convention (from memory); the exact set is the release specification's Section 5.10 (Vyreon's own convention).
- **Inputs:** VS-P01 `adjusted_r1` of the 64 on T (shared panel); history: its own levels over 126 prior panel sessions.
- **Qualifiers and observations:** PARTIAL_SAMPLE when N_t < 64; THIN_INPUT when N_t < 51 (`daily.rs:38-47`; D-571 4.8.5); BELOW_75_COMPLETE on the context under 95 (`context.rs:81-83`). No observation roles.
- **Undefined on the day:** none in the code beyond the empty cross-section (N_t = 0: every role INSUFFICIENT_ELIGIBLE, `daily.rs:67-74`); NaN/inf NUMERICAL_DOMAIN via the gate (shared).
- **Absent:** N_t = 0 states INSUFFICIENT_ELIGIBLE (the input is absent, not a minimum); context NO_PRIOR_HISTORY / INSUFFICIENT_ELIGIBLE (shared).
- **Not applicable:** none.
- **Retired here:** the 51-member cross-section minimum (D-571 4.8.5, AUDIT F01; now THIN_INPUT's edge, `profile.rs:6`); the CAP126 95 floor (D-572; now BELOW_75_COMPLETE's edge).
- **Remaining withholdings without a ground:** none found.
- **State:** BUILT on eng-int2, NOT VERIFIED ON A REAL DAY (the canary); changed by D-571, D-572, D-580.
- **Disagreements:** old map 2.12: "INSUFFICIENT_ELIGIBLE (a population statistic without enough eligible members)" and "CAP126 with floor 95" (fd319730); code: minimum 1, 51 and 95 only label edges (`daily.rs:50`, `context.rs:17-21`). Old map label `H5-FIELD@3`; code @5. The empty cross-section's reason is INSUFFICIENT_ELIGIBLE, a name core does not class as UNDEFINED or as an input absence specifically (it falls to ABSENT).

### FIELD-DIST01: Cross-sectional return distribution
- **Method:** `H5-FIELD@5` (shared). Layer: base. Reader: Field (`object_return_state` private).
- **Measures:** Type-7 quantiles q10, q25, median, q75, q90, the unscaled MAD and the IQR of T's supported member daily log returns, unit log_return (`daily.rs:102-146`); level context on `cross_sectional_mad`.
- **Standard:** Hyndman and Fan (1996) type 7 sample quantile (R's default, NumPy's `linear`), from memory; MAD unscaled (Vyreon's own convention: no 1.4826 factor).
- **Inputs:** VS-P01 `adjusted_r1` of the 64 on T; own levels over 126 prior sessions.
- **Qualifiers and observations:** PARTIAL_SAMPLE (N_t < 64), THIN_INPUT (N_t < 51) (`daily.rs:38-47`); BELOW_75_COMPLETE on the context. `object_return_state` (each member's return or its reason, NOT_LISTED included) is OBSERVATION and private (`daily.rs:147-163`).
- **Undefined on the day:** N_t = 0: INSUFFICIENT_ELIGIBLE (`daily.rs:115-124`); NaN/inf NUMERICAL_DOMAIN (gate).
- **Absent:** as BR01.
- **Not applicable:** none (members' NOT_LISTED cells only in the observation array).
- **Retired here:** the 51-member minimum (D-571 4.8.5); the CAP126 95 floor (D-572).
- **Remaining withholdings without a ground:** none found.
- **State:** BUILT on eng-int2, NOT VERIFIED ON A REAL DAY; changed by D-571 (4.8.3 observation, 4.8.5), D-572, D-580.
- **Disagreements:** old map 2.12 (floor 95, minimum 51, label @3) as for BR01.

### FIELD-XCONC01: Absolute-return contribution concentration
- **Method:** `H5-FIELD@5` (shared). Layer: base. Reader: Field.
- **Measures:** On T's supported member returns: the sum of absolute log returns, its Herfindahl index of shares, the effective count 1/HHI, the top-one and top-five shares, and the top five contributors' ids and shares (min(5, N_t) ranks, zeros included, ties by roster order) (`daily.rs:167-238`); level contexts on `absolute_move_hhi`, `top_five_share`.
- **Standard:** Herfindahl-Hirschman index and its numbers-equivalent 1/HHI (Adelman 1969; the US merger guidelines' HHI), from memory.
- **Inputs:** VS-P01 `adjusted_r1` of the 64 on T; own levels over 126 prior sessions.
- **Qualifiers and observations:** PARTIAL_SAMPLE, THIN_INPUT as BR01 (`daily.rs:231-236`); BELOW_75_COMPLETE on the contexts. None OBSERVATION.
- **Undefined on the day:** absolute-move sum exactly 0 (every member's return zero): hhi, effective count and shares ZERO_DENOMINATOR, contributors' ranks ZERO_DENOMINATOR; the sum publishes 0 (`daily.rs:209-211`; own exact-zero test, not `domain`). N_t = 0: INSUFFICIENT_ELIGIBLE (`:197-205`).
- **Absent:** as BR01.
- **Not applicable:** none.
- **Retired here:** the 51-member minimum (D-571 4.8.5: ranks all N_t members); the CAP126 95 floor (D-572).
- **Remaining withholdings without a ground:** none found.
- **State:** BUILT on eng-int2, NOT VERIFIED ON A REAL DAY; changed by D-571, D-572, D-580.
- **Disagreements:** old map 2.12 as for BR01. The zero total is tested exactly, not at the operands' resolution (D-580's policy); a sum of absolute values is exactly 0 only when every term is, so no difference results.

### FIELD-SYNC01: Complete-window return synchronization
- **Method:** `H5-FIELD@5` (shared). Layer: base. Reader: Field (`W{w}.pearson_matrix` private).
- **Measures:** For W21 and W63 (terminal-inclusive), the Pearson correlation matrix of the roster's daily log returns over the recorded sessions, and its off-diagonal mean, median, q10, q90 (type 7), pair count, window start and end, `warmup_use` (`daily.rs:283-397`); roster roles per window (shared); level contexts on `W21.off_diagonal_mean`, `W63.off_diagonal_mean`.
- **Standard:** Pearson correlation; the mean pairwise correlation as a synchronization/diversification measure is market practice (e.g. Cboe's implied-correlation family compares with it), from memory; the definition is the release specification's (Vyreon's own convention).
- **Inputs:** VS-P01 `adjusted_r1` panel (21/63 sessions; contexts over 126 prior sessions).
- **Qualifiers and observations:** PARTIAL_SAMPLE on the four summaries when the roster is under 64 (`daily.rs:374-376`); BELOW_75_COMPLETE on every reading when the recorded rows are under 16 (W21) or 48 (W63) (`:300-305`, `h1_numerics::completeness_floor`); BELOW_75_COMPLETE on the contexts. None OBSERVATION.
- **Undefined on the day:** a one-member roster: the four off-diagonal summaries DEGENERATE_INPUT (no pair, S25; `daily.rs:355-365`); a correlation kernel failure DEGENERATE_INPUT (fewer than two rows, a non-finite or constant column; `numerics.rs:282-297`) or CONTROL_FAILED; NaN/inf NUMERICAL_DOMAIN. Exact zero-variance test, not `domain`.
- **Absent:** no recorded session in the window NO_SESSION_RECORDED; roster empty (N = 0) INCOMPATIBLE_COMMON_SUPPORT (`daily.rs:316-319`); before the panel holds a whole window (calendar start only) NO_PRIOR_HISTORY (`:311-315`).
- **Not applicable:** none.
- **Retired here:** the all-64 complete-window rule (D-571 4.8.1: was INCOMPATIBLE_COMMON_SUPPORT whenever a member missed a session, 111,457 rows in the first build, census row 1); the stated minimum W (D-572 S15: now 2, `daily.rs:299`); the CAP126 95 floor (D-572).
- **Remaining withholdings without a ground:** none found.
- **State:** BUILT on eng-int2, NOT VERIFIED ON A REAL DAY; changed by D-571, D-572, D-580.
- **Disagreements:** D-571 "Left as it is" says SYNC01's `minimum_eligible` stays W; code states 2 (`daily.rs:299`), per D-572 S15 (D-571's S31 amendment defers to line 4.7.1; no Status line on D-571 names the change). An empty roster (N = 0 with rows) is INCOMPATIBLE_COMMON_SUPPORT, which core counts ABSENT; it means every member had a gap or was constant. Old map: label @3.

### FIELD-DEP01: Pairwise dependence and support
- **Method:** `H5-FIELD@5` (shared). Layer: base. Reader: Field (`pair.*` EXPORT_SUPPORT; five matrices and `.common_mask` private). Read by DLM-BETA (graph).
- **Measures:** For each of the 2,016 member pairs over the last at most 250 panel sessions, on the rows where both have a supported return: Pearson, Spearman, signed concordance (mean of sign products), categorical sign agreement (share of equal signs), common-scale Pearson (each row divided by the median |r| over that row's supported members), and the common count; five symmetric 64 x 64 matrices and a per-pair common-row mask (`dep.rs:96-258`).
- **Standard:** Pearson and Spearman (rank) correlation, from memory; the sign and common-scale metrics are the release specification's Section 5.10-5.11 (Vyreon's own convention).
- **Inputs:** VS-P01 `adjusted_r1` panel, 250 sessions.
- **Qualifiers and observations:** BELOW_75_COMPLETE on a pair metric when its common rows are under 75% of the pair's members (the window's rows on which both are listed; `dep.rs:61-69`). No PARTIAL_SAMPLE. None OBSERVATION.
- **Undefined on the day:** Pearson, Spearman, common-scale Pearson with fewer than two common rows INCOMPATIBLE_COMMON_SUPPORT (`dep.rs:78-81`); a zero-variance side DEGENERATE_INPUT (`numerics.rs:145-159`, exact test); sign metrics with no common row INCOMPATIBLE_COMMON_SUPPORT (`dep.rs:158-162`). A row whose median |r| is exactly 0 is left out of the common-scale rows (`dep.rs:125-134`).
- **Absent:** the cells' own reasons only through the counts; NaN/inf NUMERICAL_DOMAIN.
- **Not applicable:** the diagonals (a,a) of the five matrices, a fixed mask (`dep.rs:200-207`): matches core's `NOT_APPLICABLE_FACTS` row.
- **Retired here:** the 188-common-row floor (D-404; D-572 S13/H20: minimum 2, sign metrics 1, 188 the BELOW_75_COMPLETE edge); the 51-member row rule of the common scale (D-571 4.8.5 D5).
- **Remaining withholdings without a ground:** none found.
- **State:** BUILT on eng-int2, NOT VERIFIED ON A REAL DAY; changed by D-571, D-572 (4.7.1, 4.7.2 listing rows), D-580.
- **Disagreements:** old map 2.12: "FIELD-DEP01's 250-session window with floor 188 (`h5-derived/src/technical.rs:101`)"; code: minimum 2 / 1, 188 only a label edge, judged against the pair's listed rows (`dep.rs:22-29`, `:65`). A pair with fewer than two common rows and a constant side are arithmetically undefined but stated INCOMPATIBLE_COMMON_SUPPORT / DEGENERATE_INPUT, which core's census classes ABSENT, not UNDEFINED ON THE DAY.

### FIELD-GRP01: Frozen-label dependence comparison
- **Method:** `H5-FIELD@5` (shared). Layer: base. Reader: Field (`permutation_exceedance` private; `permutation_q95` EXPORT_SUPPORT).
- **Measures:** Over every supported DEP01 Pearson pair: the median within-group and between-group correlation of the seven frozen groups (type 7), their difference, each group's own within median and pair count, the group-equal-weighted difference, and a 10,000-replicate label-permutation null (q95 and exceedance (1 + #{d >= observed})/10,001) permuting only RMT01's W250 roster members' labels; `permutation_member_count` (`dep.rs:262-416`).
- **Standard:** permutation test, exceedance with the +1 correction (Phipson and Smyth 2010), from memory; the groups and contrast are Vyreon's own (release specification; D-022, D-082).
- **Inputs:** same-day FIELD-DEP01 Pearson pairs; FIELD-RMT01's W250 roster.
- **Qualifiers and observations:** PARTIAL_SAMPLE on its six statistics when fewer than 2,016 pairs are supported (`dep.rs:405-416`). None OBSERVATION.
- **Undefined on the day:** no within or no between pair: the five statistics DEGENERATE_INPUT (`dep.rs:351-357`); a group without a within pair: its median INSUFFICIENT_ELIGIBLE and the equal-weighted difference INSUFFICIENT_ELIGIBLE (`:304`, `:316`); fewer than two roster members to permute, or a replicate without a within or between pair: q95 and exceedance DEGENERATE_INPUT (`:361`, `:386-399`), the observed figures still published.
- **Absent:** through DEP01's pairs only.
- **Not applicable:** none.
- **Retired here:** the all-64 permutation population (D-571 S10).
- **Remaining withholdings without a ground:** none found (every withholding is an empty set the statistic is defined over).
- **State:** BUILT on eng-int2, NOT VERIFIED ON A REAL DAY; changed by D-571 (S10, D7), D-572 (H20 edge counts), D-580.
- **Disagreements:** none found against DECISIONS. The empty-set cases are stated DEGENERATE_INPUT / INSUFFICIENT_ELIGIBLE, which core classes ABSENT.

### FIELD-RMT01: Empirical correlation spectrum
- **Method:** `H5-FIELD@5` (shared). Layer: base. Reader: Field (`*_q99`, `*_rankwise_q95` EXPORT_SUPPORT).
- **Measures:** The ordered eigenvalues of the Pearson correlation matrix of the W250 roster's daily log returns over the recorded rows of the fixed 250-session window (N ranks), its leading eigenvalue, three 1,024-replicate null families (iid normal; independent circular shifts of standardized columns; common-scale circular shifts of scale-removed, column-winsorized returns at median +/- 4 x 1.4826 MAD, rescaled), each's leading q99 and rankwise q95, and the separated dimension (leading ranks above both shift nulls' q95) (`rmt.rs:212-480`).
- **Standard:** random-matrix theory of return correlations (Laloux, Cizeau, Bouchaud and Potters 1999; Plerou et al. 2002), from memory; the shift nulls and the winsorization are Vyreon's own (release specification Section 5.11; D-022, D-083).
- **Inputs:** VS-P01 `adjusted_r1` panel, 250 sessions.
- **Qualifiers and observations:** PARTIAL_SAMPLE on its five coordinates when N < 64 (`rmt.rs:84-90`); BELOW_75_COMPLETE when the rows are under 188 (`:121-131`). None OBSERVATION. Roster roles (shared).
- **Undefined on the day:** the base eigensystem fails: every role DEGENERATE_INPUT (non-finite, fewer than two rows, constant column) or CONTROL_FAILED (trace check at 1e-10, solver error) (`rmt.rs:420-423`, `numerics.rs:335-370`); a null family fails alone: its two roles (and `separated_dimension` for the shift families) with its reason (S11; `:425-437`): fewer than two rows or a zero/non-finite column standard deviation DEGENERATE_INPUT (`:274-276`, `:302-304`); a zero or non-finite row scale in the common-scale family ENGINE_FAULT (S28, `:316-321`). Exact tests, not `domain`.
- **Absent:** no recorded session NO_SESSION_RECORDED; empty roster INCOMPATIBLE_COMMON_SUPPORT (`rmt.rs:380-386`); under 188 sessions in the panel (calendar start only) NO_PRIOR_HISTORY (`:371-379`).
- **Not applicable:** none.
- **Retired here:** the all-64 rows rule (D-571 4.8.1; first build 6,264 NO_PRIOR_HISTORY, census row 3); the 188 floor as a minimum (D-572 S14: stated 2, `rmt.rs:26`); the whole-owner failure on a null family (S11).
- **Remaining withholdings without a ground:** none found. (`positive_row_scales`, `rmt.rs:161-177`, still substitutes the median positive scale for a zero one; no caller on the RMT01/SUB01 paths was found on eng-int2, which use `row_scales` without substitution.)
- **State:** BUILT on eng-int2, NOT VERIFIED ON A REAL DAY; changed by D-571, D-572, D-580.
- **Disagreements:** D-571 "Left as it is" keeps RMT01's stated minimum 188; code states 2 (`rmt.rs:121-131`) per D-572 S14. A zero common scale is labelled ENGINE_FAULT (S28) though it is a property of the day's data (a row whose median |r| over the roster is zero); core classes it ENGINE FAULT. Old map: label @3.

### FIELD-SUB01: Qualified leading-projector stability
- **Method:** `H5-FIELD@5` (shared). Layer: base. Reader: Other (not projected; core `PRIVATE_SENSORS`).
- **Measures:** The rank-one leading projector of RMT01's matrix (same roster and rows) compared with: Spearman, common-scale-removed and raw-return matrices; circular moving-block bootstraps (blocks 5, 10, 21, 42; overlap q05, angle q95); trailing lengths 63, 126, 189, 249, 250 rows; adjacent rolling 126-row windows (step 21); leave-one-group-out; each as overlap trace(PQ) and the principal angle in degrees; minima per family and `minimum_k1_overlap`; `admitted` (BOOLEAN: leading eigenvalue above both shift nulls' q99 and minimum overlap >= 0.70) (`sub.rs:27-70`, `:234-435`).
- **Standard:** principal angles between subspaces (Björck and Golub 1973), circular block bootstrap (Politis and Romano 1992), from memory; the admission rule and the 0.70 overlap are Vyreon's own (release specification Section 5.11).
- **Inputs:** FIELD-RMT01's state (rows, roster, eigensystem, null q99s); VS-P01 `raw_r1` for the adjusted/raw comparison.
- **Qualifiers and observations:** PARTIAL_SAMPLE on every coordinate except k3/k5/`admitted` when N < 64 (`sub.rs:339-345`). No BELOW_75_COMPLETE. None OBSERVATION.
- **Undefined on the day:** each comparison fails alone (S5, S11): a tied leading eigenvalue (base or candidate) DEGENERATE_INPUT (`sub.rs:203-209`, `:366-367`); a row with zero median |r| leaves `primary_common_scale_removed` DEGENERATE_INPUT, no scale substituted (`:253-256`); a complement under two members or a zero-norm restricted vector DEGENERATE_INPUT (`:309-318`); no comparison formed for a minimum DEGENERATE_INPUT (`:326-328`). Conditional (the code calls it 6.0 (h), `sub.rs:398`): a trailing length over the rows held, and no rolling pair (rows <= 126), NO_PRIOR_HISTORY with counts (`:399-412`).
- **Absent:** a missing raw cell makes only the adjusted/raw comparison absent with that cell's reason (MISSING_REQUIRED_INPUT, ENGINE_FAULT, NOT_LISTED, else INCOMPATIBLE_COMMON_SUPPORT; `sub.rs:247-252`); a group with no roster member INSUFFICIENT_ELIGIBLE (`:305-307`); RMT01 withheld: every role with RMT01's reason, `admitted` too (`:96-110`, `:359-361`); `admitted` absent with the first absent operand's reason (`:421-429`).
- **Not applicable:** `k3_state`, `k5_state` on every path (`sub.rs:101-102`, `:417-418`): matches core's `NOT_APPLICABLE_FACTS` row (plan 4.8.3).
- **Retired here:** the 250-row exit (161,946 NO_PRIOR_HISTORY in the first build, census row 3) and the withholding of a nonadmitted projector MIXED_STABILITY_AND_REPRESENTATION_SENSITIVITY (census row 45) (D-571 4.8.4); k3/k5 WITHHELD (4.8.3).
- **Remaining withholdings without a ground:** none found.
- **State:** BUILT on eng-int2, NOT VERIFIED ON A REAL DAY; changed by D-571 (4.8.1, 4.8.3, 4.8.4), D-580.
- **Disagreements:** census tables 6.0 Table A row (`census-tables-6.0.md:27`) says "the current writer emits WITHHELD for both" k3/k5; on eng-int2 they are NOT_APPLICABLE (the table read the older code). The code comment calls the trailing NO_PRIOR_HISTORY a 6.0 (h) conditional role; core's `CONDITIONAL_ROLES` does not list FIELD-SUB01 (moot while SUB01 is private). Old map: label @3.

### FIELD-DIM01: Spectrum-derived dimension summaries
- **Method:** `H5-FIELD@5` (shared). Layer: base. Reader: Other (not projected; core `PRIVATE_SENSORS`).
- **Measures:** From RMT01's spectrum clipped at zero: k95 (ranks to 95% of the total), participation ratio (sum)^2/sum of squares, entropy effective rank exp(-sum q ln q), RMT01's separated dimension, and the reconstruction loss per k (`rmt.rs:482-584`).
- **Standard:** participation ratio (inverse participation, RMT literature) and effective rank (Roy and Vetterli 2007), from memory.
- **Inputs:** same-day FIELD-RMT01 state.
- **Qualifiers and observations:** PARTIAL_SAMPLE on its four coordinates when N < 64 (`rmt.rs:517-521`). No BELOW_75_COMPLETE (RMT01 carries it under 188 rows; DIM01 does not). None OBSERVATION.
- **Undefined on the day:** clipped total <= 0 or non-finite, or a zero sum of squares: every role DEGENERATE_INPUT (`rmt.rs:537-551`, exact tests); no k reaching 95% CONTROL_FAILED (`:541-547`); a failed shift null leaves `separated_dimension` with its reason (S11).
- **Absent:** RMT01 withheld: every role with RMT01's reason (`rmt.rs:528-534`).
- **Not applicable:** none.
- **Retired here:** as RMT01 (roster; S11).
- **Remaining withholdings without a ground:** none found.
- **State:** BUILT on eng-int2, NOT VERIFIED ON A REAL DAY; changed by D-571, D-580.
- **Disagreements:** none found against DECISIONS; DIM01 states no BELOW_75_COMPLETE where its parent RMT01 does (D-572 names RMT01 only). Old map: label @3.

### FIELD-OPTBR01: Native option-field support distributions
- **Method:** `H5-FIELD-OPTIONS@4` (`exports.rs:64`), science `FIELD-OPTBR01@S64-3.0.0-overlay-12/D-397`. Layer: base. Reader: Field (`.object_value_state` EXPORT_OBSERVATION; provider-IV prefixed roles private).
- **Measures:** For eight option mappings across the 64 (OI call share, native cell HHI, effective cell support; quote eligible fraction, median relative width; the engine's own IV eligible fraction and median from M0-ANALYTICS (D-397); reported-volume non-null fraction): expected, supported and missing counts, support prevalence, and type-7 p10/median/p90 and unscaled MAD of the supported members' values (`option_field.rs:594-818`). With two or more r/q branches observed, each own-IV mapping per branch (`.branch.<b>.*`, raw-ASCII order), equal to M0-FIELD-ANALYTICS's group (`:798-816`).
- **Standard:** type-7 quantiles (Hyndman and Fan 1996), from memory; the mappings are the release specification's Section 5.12 (Vyreon's own convention; D-397).
- **Inputs:** same-day exports of VS-O02, VS-L01, VS-O06 (through the SUP01 tensor) and M0-ANALYTICS (branch and `iv.*`).
- **Qualifiers and observations:** PARTIAL_SAMPLE when supported < applicable (64; a branch: 64 less members on other branches); THIN_INPUT under 51 (pooled) or 48 (per branch) (`option_field.rs:612-619`); `*.object_value_state` arrays OBSERVATION (`:793-797`, `:810-813`).
- **Undefined on the day:** no supported member: the distribution statistics INSUFFICIENT_ELIGIBLE (`option_field.rs:605-611`; the empty set).
- **Absent:** member cells copy the tensor's or M0's nonsupport (MISSING_REQUIRED_INPUT, ENGINE_FAULT, CONTROL_FAILED, upstream reasons; `:765-781`, `:858-891`). With two or more branches the pooled own-IV cells of every member with a branch are REPRESENTATION_INCOMPATIBLE (never pooled; `:741-753`), so the pooled own-IV statistics are then INSUFFICIENT_ELIGIBLE unless some member has no branch.
- **Not applicable:** in a branch's `object_value_state` (observation), a member on another branch NOT_APPLICABLE (`:874`): read from the day's own data (census 6.0 (d) would class it ABSENT; it sits only in an observation array and lowers the applicable count).
- **Retired here:** the 51-member (pooled) and 48-member (branch) distribution minimums (D-571 4.8.5, AUDIT F01/F02).
- **Remaining withholdings without a ground:** none found.
- **State:** BUILT on eng-int2, NOT VERIFIED ON A REAL DAY; changed by D-571 (4.8.3, 4.8.5; @2 to @4), D-580 (statistics gated).
- **Disagreements:** D-580 names only "option_field.rs own-IV cells (copied parent values)" as direct writers; the tensor-copied cells of the six other mappings are direct too (`option_field.rs:769-773`), both in observation arrays; a supported copied cell carries the upstream qualifier text in `reason` (`:772`, `:886`), against `output.rs`'s "reason is null exactly when supported". The member-on-another-branch NOT_APPLICABLE is derived from the day's data (census 6.0 (d); census tables item 6 flags it for M0-FIELD-ANALYTICS). Module comment still says "distributions need 51 supported objects" (`option_field.rs:7-8`); code: 1. Old map: `H5-FIELD-OPTIONS@3`.

### FIELD-IDXPAIR01: Synchronized index/ETF nonidentity measurements
- **Method:** none (no code on eng-int2). Layer: base (registry), graph family INACTIVE (`vyreon-graph/src/lib.rs:139`). Reader: Other; members `Members::None` (`vyreon-sensors/src/lib.rs:257`): no slots in this profile.
- **Measures:** not established: defined in the release, not built; no h5-field owner computes it (grep of eng-int2 crates finds only the registry and graph rows).
- **Standard:** not established.
- **Inputs:** none in this profile.
- **Qualifiers and observations:** none.
- **Undefined on the day:** none in the code.
- **Absent:** none (no slot).
- **Not applicable:** the whole sensor has no object in this profile (`Members::None`), a dated outside fact of the profile (census tables 6.0 line 105: an inactive catalog id).
- **Retired here:** none.
- **Remaining withholdings without a ground:** none found.
- **State:** NOT BUILT (INACTIVE in this profile); unchanged by D-569..D-582.
- **Disagreements:** the old map's 2.12 table omits it; none otherwise.

### FIELD-VIX01: VIX and security-field relationships
- **Method:** none (no code on eng-int2). Layer: base (registry), graph family INACTIVE (`vyreon-graph/src/lib.rs:140`). Reader: Other; `Members::None` (`vyreon-sensors/src/lib.rs:258`).
- **Measures:** not established: defined in the release, not built.
- **Standard:** not established.
- **Inputs:** none in this profile.
- **Qualifiers and observations:** none.
- **Undefined on the day:** none in the code.
- **Absent:** none (no slot).
- **Not applicable:** no object in this profile (census tables 6.0 line 105).
- **Retired here:** none.
- **Remaining withholdings without a ground:** none found.
- **State:** NOT BUILT (INACTIVE in this profile); unchanged by D-569..D-582.
- **Disagreements:** the old map's 2.12 table omits it; none otherwise.

### FIELD-MHDEP01: Market-hours dependence (15-minute quote-midpoint correlations and betas)
- **Method:** `H5-FIELD@5` (shared; science `FIELD-MHDEP01@D-085`). Layer: base. Reader: Field (`pair.*` EXPORT_SUPPORT; matrices private).
- **Measures:** For each of the 2,016 pairs over the last 63 intraday sessions: the Pearson correlation and both OLS betas of 15-minute bin-to-bin midpoint log returns (overnight excluded), on the bins where both have a return, with the common count; window start/end, `window_sessions` 63, `expected_returns` (the scheduled returns: 25 a regular session, 13 an early close) (`intraday.rs:217-328`).
- **Standard:** Pearson correlation and the OLS beta cov/var, from memory; intraday sampling at 15 minutes (Epps-effect practice) is Vyreon's own choice (D-085).
- **Inputs:** the intraday panel (D111's 15-minute closing quote midpoints) and VS-P01 (graph parents).
- **Qualifiers and observations:** BELOW_75_COMPLETE on a pair value when its common returns are under 75% of the expected returns (`intraday.rs:269-306`). No PARTIAL_SAMPLE. None OBSERVATION.
- **Undefined on the day:** one common return INCOMPATIBLE_COMMON_SUPPORT (`:288-289`); a zero variance on the reading's own denominator (Pearson both, each beta its regressor's) DEGENERATE_INPUT (`:293-301`; exact `> 0.0` test on a sum-of-squares formula, not `domain`); NaN/inf NUMERICAL_DOMAIN.
- **Absent:** no common return MISSING_REQUIRED_INPUT (the quote-less sessions; `:286-287`); a member the engine could not read ENGINE_FAULT (`:284-285`); a session whose every capture was withheld whole restates its withheld roles with that reason (TAPE_UNAVAILABLE before 2023-05-24; `:577-581`); fewer than 63 sessions in the panel (calendar start only) NO_PRIOR_HISTORY (`:221-242`).
- **Not applicable:** the diagonals of `pearson_matrix` and `beta_matrix`, a fixed mask (`intraday.rs:236`, `:271-272`): matches core's `NOT_APPLICABLE_FACTS` row.
- **Retired here:** the pair gate at 75% of expected returns (INCOMPATIBLE_COMMON_SUPPORT, 705,600 rows in the first build; D-578 U4; census row 1).
- **Remaining withholdings without a ground:** none found.
- **State:** BUILT on eng-int2, NOT VERIFIED ON A REAL DAY; changed by D-578 (U4; label @5), D-580. D-571 4.8.2 (intraday per-session faults, `common_sessions`) decided, not built (D-571 "Built ... 4.8.2 is not built here").
- **Disagreements:** old map 2.12 cites `intraday.rs:222-230` for NO_PRIOR_HISTORY and "intraday windows 63"; code agrees on 63 but the reasons differ (old: INCOMPATIBLE_COMMON_SUPPORT for pairs under the 75% floor). The module doc still says "A window is admitted when at least 75% of its sessions qualify" (`intraday.rs:14-15`); code: no admission gate. A one-return pair and a constant side are arithmetically undefined but stated INCOMPATIBLE_COMMON_SUPPORT / DEGENERATE_INPUT, which core classes ABSENT. The 2..47-return path has no frozen panel (D-578 U4: untested).

### FIELD-FDSYNC01: Full-day synchronisation
- **Method:** `H5-FIELD@5` (shared; science `FIELD-FDSYNC01@D-085`). Layer: base. Reader: Field (`W{w}.pearson_matrix` private).
- **Measures:** SYNC01's summaries (off-diagonal mean, median, q10, q90, pair count, window start/end, `eligible_sessions`, `rows`) for W21 and W63 on full-day rows: per recorded session the roster's returns between the 15-minute bins all roster members share plus one remainder row (P01's adjusted daily return less their sum; one remainder row when fewer than two bins are shared, S17), so each member's rows sum to its daily return (`intraday.rs:330-513`); roster roles; level contexts on the W21/W63 means over its own readings at up to 126 prior intraday sessions (`:543-565`).
- **Standard:** as SYNC01; the full-day decomposition is Vyreon's own (D-085).
- **Inputs:** intraday panel (D111 midpoints) and VS-P01 `adjusted_r1`.
- **Qualifiers and observations:** PARTIAL_SAMPLE on the four summaries when N < 64; BELOW_75_COMPLETE when recorded sessions are under 16 / 48 (`intraday.rs:484-492`); BELOW_75_COMPLETE on the contexts. None OBSERVATION.
- **Undefined on the day:** a one-member roster: the summaries DEGENERATE_INPUT (`:474-485`); a correlation kernel failure DEGENERATE_INPUT or CONTROL_FAILED (`:452-457`).
- **Absent:** no recorded session NO_SESSION_RECORDED; empty roster INCOMPATIBLE_COMMON_SUPPORT; under a whole window (calendar start) NO_PRIOR_HISTORY (`intraday.rs:418-427`); each session's whole-capture withholding restated per session (`:550-554`). A member's usable observation is a supported daily return and at least two supported midpoints (`:343-354`).
- **Not applicable:** none.
- **Retired here:** the all-64 rows rule (D-571 4.8.1; 405,319 INCOMPATIBLE_COMMON_SUPPORT in the first build, census row 1); the stated minimum at 75% (D-578 U4: now 2, `intraday.rs:42`).
- **Remaining withholdings without a ground:** none found.
- **State:** BUILT on eng-int2, NOT VERIFIED ON A REAL DAY; changed by D-571, D-578 (U4), D-580. The full-day roster is checked only on empty and pre-quote panels (D-571, waits for F1/S12).
- **Disagreements:** old map: label @3, floors. Empty roster stated INCOMPATIBLE_COMMON_SUPPORT (core: ABSENT).

### FIELD-FDRMT01: Full-day random-matrix spectrum
- **Method:** `H5-FIELD@5` (shared; science `FIELD-FDRMT01@D-085`). Layer: base. Reader: Field.
- **Measures:** RMT01's kernel (spectrum, leading eigenvalue, three null families, separated dimension) on the 63-session full-day rows of the window's roster (FDSYNC01's construction), with `full_day_rows` (T) (`intraday.rs:515-539`).
- **Standard:** as RMT01.
- **Inputs:** intraday panel (D111 midpoints) and VS-P01 `adjusted_r1`.
- **Qualifiers and observations:** PARTIAL_SAMPLE on its five coordinates when N < 64 (via `with_roster`, `rmt.rs:76-95`). No BELOW_75_COMPLETE. None OBSERVATION.
- **Undefined on the day:** as RMT01 (base eigensystem DEGENERATE_INPUT / CONTROL_FAILED; null families alone; zero common scale ENGINE_FAULT).
- **Absent:** no recorded session NO_SESSION_RECORDED; empty roster INCOMPATIBLE_COMMON_SUPPORT; under 63 sessions NO_PRIOR_HISTORY (`intraday.rs:418-427`, `:527-530`); whole-capture withholding restated (`:577-581`).
- **Not applicable:** none.
- **Retired here:** the all-64 rows rule (D-571 4.8.1).
- **Remaining withholdings without a ground:** none found (its `minimum_eligible` 48 is stated, not tested: `rmt_from_rows` never compares rows with it).
- **State:** BUILT on eng-int2, NOT VERIFIED ON A REAL DAY; changed by D-571, D-580. D-572 4.7.1 S16 for FDRMT01 (stated minimum 2, BELOW_75_COMPLETE) decided, not built (D-572 "waits for F1"; D-578 U4 converted MHDEP01 and FDSYNC01 only).
- **Disagreements:** coordinates state `minimum_eligible` 48 (`intraday.rs:519`, `:525`) where D-572's rule states the arithmetic minimum (RMT01: 2) and 48 would be BELOW_75_COMPLETE's edge; no label is attached. Old map: label @3.

### FIELD-FDDIM01: Full-day effective dimension
- **Method:** `H5-FIELD@5` (shared; science `FIELD-FDDIM01@D-085`). Layer: base. Reader: Field.
- **Measures:** DIM01's arithmetic (k95, participation ratio, entropy effective rank, separated dimension, reconstruction loss) on FDRMT01's spectrum, with `full_day_rows` (`rmt.rs:514-524`; `intraday.rs:533-537`).
- **Standard:** as DIM01.
- **Inputs:** same-day FIELD-FDRMT01 state.
- **Qualifiers and observations:** PARTIAL_SAMPLE on its coordinates when N < 64 (`rmt.rs:517-521`). None OBSERVATION.
- **Undefined on the day:** as DIM01.
- **Absent:** FDRMT01 withheld: every role with its reason; whole-capture withholding restated.
- **Not applicable:** none.
- **Retired here:** as FDRMT01.
- **Remaining withholdings without a ground:** none found.
- **State:** BUILT on eng-int2, NOT VERIFIED ON A REAL DAY; changed by D-571, D-580.
- **Disagreements:** none found beyond FDRMT01's. Old map: label @3.

## 5. Derived, day-local (18)

Read only through git objects. Every `file.rs:line` is on eng-int2. Common to all 18 (PROVEN):
- Registry: every row has an empty title, `Origin::Derived`, `Layer::DemandLed`, `Reader::Other` (projected by role
  visibility: EXPORT roles reach readers, SUPPORT and OBSERVATION sit beside them) and no private roles
  (`vyreon-sensors/src/lib.rs:272-300`); all 18 are `DAY_LOCAL` (`vyreon-sensors/src/lib.rs:21-26`). Members: the 64
  securities, except DLM-EVENT-WINDOW (17 companies).
- Built in `vyreon-cli/src/derive/local.rs:229-570` (republish path `vyreon-cli/src/derive/mod.rs`). Each record passes
  D-570's qualifier check (`h5-derived/src/lib.rs:1703-1717`, called at `local.rs:552`): a malformed list withholds that
  record ENGINE_FAULT. An object whose computation returns an error has all its records rebuilt and withheld
  ENGINE_FAULT (`local.rs:527-545`).
- Every NUMBER role goes through `number` (`h5-derived/src/lib.rs:243-254`): non-finite becomes WITHHELD
  NUMERICAL_DOMAIN, detail `NON_FINITE_RESULT:<role>`, and -0 is written as +0 (D-580). For the technical records the
  `n` helper (`h5-derived/src/technical.rs:163-164`) filters out non-finite values before `number` and states the
  window's reason instead (see the Notes).
- Whole-record containment (`local.rs:376-452`, `h5-derived/src/lib.rs:1642-1701`): a withheld chain population or
  spot withholds every record that reads the chain, DEPENDENCY_WITHHELD with the parent's reason. A chain that fails to
  load is ENGINE_FAULT; a chain delivered empty is EMPTY_DELIVERED_POPULATION. A withheld surface withholds the Greek
  records whole, and only the surface-read legs of DLM-EXPECTED-MOVE. The declaration roles stay.
- The chain is the admitted option population of T: Intrinio option EOD rows after the overlay, giving close bid and
  ask, open interest as of T-1's close, and session volume. It is reopened from the archive and verified against
  VS-O02's population root, or VS-O06's (`vyreon-cli/src/derive/archive.rs:16-62`, `local.rs:118-127`, D-403). If the
  overlay cleared a field on every row, PROVIDER_VOLUME_INCOMPLETE (ZERO-DTE, UNUSUAL) or PROVIDER_OI_INCOMPLETE
  (MAX-PAIN, UNUSUAL, CENTROID) withholds every numeric non-OBSERVATION role except `spot`
  (`h5-derived/src/lib.rs:989-1012`). That is ABSENT (D-079).
- Graph parents are from `vyreon-graph/src/lib.rs:156-189`.

### DLM-MAX-PAIN: max-pain strike, front and monthly expiry
- **Method:** `DLM-MAX-PAIN@1.5.0` (`h5-derived/src/lib.rs:893`). Layer: day-local. Reader: Other, no private roles.
- **Measures:** For the first listed expiry after T (`front`) and the first OCC standard monthly expiry after T
  (`monthly`), this is the listed standard-root strike that minimises the total intrinsic value paid to holders at
  expiry. Every position of the expiry is weighted by its reported OI, and converted adjusted-root contracts count at
  their equivalent strikes. Ties go to the lower strike. It is published as a strike, as its distance from the close
  (K/close − 1), and with the expiry's reported OI total (`h5-derived/src/chain.rs:64-118`, `lib.rs:876-893`).
- **Standard:** market convention ("max pain"), with no published standard. Vyreon's own convention (D-052). The
  monthly expiry is OCC's (the third Friday, or the session before it; `h3_calendar::standard_monthly_expiration`,
  `chain.rs:58-71`).
- **Inputs:** the chain (reported OI) and the VS-P01 close. Graph parents VS-O02, VS-O06, VS-P01 (`vyreon-graph :167`).
- **Qualifiers and observations:** none.
- **Undefined on the day:** a zero OI total on the expiry makes the strike and distance undefined: NO_EXPIRY_OPEN_INTEREST,
  by an exact test (`chain.rs:90`), not through `domain`. The total itself is published as 0 (D-501).
- **Absent:** NO_EXPIRY_OPEN_INTEREST also covers an expiry with no row reporting OI (`chain.rs:115-118`, `lib.rs:886`)
  and a missing expiry. NO_LISTED_EXPIRY on `*.expiry` (`lib.rs:889`). PROVIDER_OI_INCOMPLETE. Containment.
- **Not applicable:** none.
- **Retired here:** none.
- **Remaining withholdings without a ground:** none found. One reason, NO_EXPIRY_OPEN_INTEREST, covers both an
  undefined case (zero total) and an absent one (nothing reported, or no expiry). An expiry with OI on adjusted roots
  only has no candidate strike and gets the same reason (`chain.rs:93-106`).
- **State:** definition unchanged by the rebuild (D-569..D-582) since `@1.5.0`. The old map shows the same label.
  D-580's `number` gate applies. BUILT on eng-int2, NOT VERIFIED ON A REAL DAY.
- **Disagreements:** none found.

### DLM-ZERO-DTE: share of the session's option volume in contracts expiring today
- **Method:** `DLM-ZERO-DTE@1.3.0` (`h5-derived/src/lib.rs:905`). Layer: day-local. Reader: Other, no private roles.
- **Measures:** `zero_dte_volume` is the contracts traded in contracts expiring on T. `total_volume` is all contracts
  traded in the chain. `zero_dte_share` is their ratio. `same_day_expiry_listed` says YES or NO
  (`chain.rs:121-125`, `lib.rs:896-913`).
- **Standard:** Vyreon's own convention (D-052). The 0DTE volume share is a market statistic; no formula standard is
  cited.
- **Inputs:** chain volume. Graph parents VS-O02, VS-O06, VS-P01 (`vyreon-graph :168`).
- **Qualifiers and observations:** LOWER_BOUND on `zero_dte_volume` when a same-day contract's volume is unknown, and
  on `total_volume` when any contract's volume is unknown. PARTIAL_SAMPLE on `zero_dte_share` when any volume is
  unknown (`lib.rs:900-909`). OBSERVATION: `unknown_volume_same_day_contracts` and `unknown_volume_contracts`
  (`lib.rs:911-912`).
- **Undefined on the day:** `zero_dte_share` with a delivered total of 0 is ZERO_TOTAL_VOLUME, by an exact test
  (`lib.rs:907`), not through `domain`.
- **Absent:** PROVIDER_VOLUME_INCOMPLETE when every row's volume was cleared (`lib.rs:993`). Containment.
- **Not applicable:** none.
- **Retired here:** audit 2026-11-14 finding 5's withholding, where one same-day contract with unknown volume withheld
  the record, retired by D-578 U8.
- **Remaining withholdings without a ground:** when some volumes are unknown and the delivered total is 0, the share
  is withheld ZERO_TOTAL_VOLUME, yet the total is only a lower bound, not a known 0 (`lib.rs:906-908`). The withheld
  role then also carries PARTIAL_SAMPLE.
- **State:** BUILT on eng-int2, NOT VERIFIED ON A REAL DAY. Changed by D-578 (U8). The old map has `@1.2.0`.
- **Disagreements:** the old map (2.13 item 2) lists "a contract expiring on T has unknown volume" as a
  PROVIDER_VOLUME_INCOMPLETE cause. On eng-int2 only the all-rows-cleared case remains (`lib.rs:989-994`). The old map
  was right for its older engine.

### DLM-UNUSUAL-CONTRACTS: contracts traded beyond their open interest, bucketed
- **Method:** `DLM-UNUSUAL-CONTRACTS@2.2.0` (`h5-derived/src/lib.rs:829`). Layer: day-local. Reader: Other, no private
  roles.
- **Measures:** A contract is flagged when it expires after T and its session volume is at least 100 and greater than
  its start-of-day OI, both counted in whole contracts (D-390). The record gives the flagged count, the flagged volume,
  the flagged share of post-T volume, and the flagged call share. It also gives the shares of flagged volume by DTE
  bucket (1-7, 8-30, 31-90, 91+) and by moneyness bucket (ITM, ATM within 2%, OTM 2-10%, OTM 10%+). No contract
  identities are published (`chain.rs:127-197`, `lib.rs:833-859`).
- **Standard:** Vyreon's own convention (D-052; D-131 retired D-063's small-count suppression). Volume above open
  interest is a common unusual-activity screen. That is a market convention, from memory, with no published standard.
- **Inputs:** chain volume and whole-contract OI, and the close for the moneyness buckets. Graph parents VS-O02, VS-O06,
  VS-P01 (`vyreon-graph :169`).
- **Qualifiers and observations:** none.
- **Undefined on the day:** `flagged_volume_share` with zero post-T volume is ZERO_POST_SESSION_EXPIRY_VOLUME (exact
  test, `lib.rs:844`). Conditional roles (6.0 (h)): when nothing is flagged, the shares of flagged volume are 0/0 and
  carry NO_FLAGGED_CONTRACTS with state NOT_APPLICABLE (`lib.rs:840`, `lib.rs:853-857`). The condition role is
  `flagged_contracts` = 0, which is published.
- **Absent:** PROVIDER_VOLUME_INCOMPLETE and PROVIDER_OI_INCOMPLETE (`lib.rs:993-994`). Containment.
- **Not applicable:** NO_FLAGGED_CONTRACTS is NOT_APPLICABLE derived from the day's own data. Census 6.0 (h) names it
  as an owner-decided conditional role, so it is listed here rather than reclassified.
- **Retired here:** none in D-569..D-582. D-131 had retired D-063's suppression earlier.
- **Remaining withholdings without a ground:** none withholds. The 100-contract minimum (`chain.rs:127`
  UNUSUAL_MIN_VOLUME) is a fixed threshold inside the flag's definition. It decides membership, not publication.
- **State:** definition unchanged by the rebuild since `@2.2.0`. The old map shows the same label. BUILT on eng-int2,
  NOT VERIFIED ON A REAL DAY.
- **Disagreements:** none found.

### DLM-QUOTE-FRICTION: near-the-money relative quoted spread
- **Method:** `DLM-QUOTE-FRICTION@1.2.0` (`h5-derived/src/lib.rs:922`). Layer: day-local. Reader: Other, no private
  roles.
- **Measures:** The median and 90th percentile of (ask − bid)/mid over closing quotes. Contracts qualify when they are
  standard-root, expire in 7-45 calendar days, are within 5% of the close (|K/S − 1| ≤ 5%) and have a valid two-sided
  quote (bid > 0, ask ≥ bid). `quoted_contracts` gives the count (`chain.rs:199-221`, `lib.rs:917-927`).
- **Standard:** relative quoted spread, a standard microstructure measure (from memory). Quantiles are Hyndman–Fan
  type 7, linear between order statistics (from memory; `chain.rs:199-204`). The window and moneyness band are Vyreon's
  own convention (D-052).
- **Inputs:** chain close quotes and the VS-P01 close. Graph parents VS-O02, VS-O06, VS-P01 (`vyreon-graph :170`).
- **Qualifiers and observations:** THIN_INPUT on both statistics under 3 quoted contracts (`chain.rs:131`,
  `lib.rs:921`).
- **Undefined on the day:** none in the code.
- **Absent:** NO_QUOTED_CONTRACT_NEAR_THE_MONEY when no contract is quoted (`lib.rs:923-924`). Containment. The
  overlay faults do not apply to this record.
- **Not applicable:** none.
- **Retired here:** FEWER_THAN_3_QUOTED_CONTRACTS (the three-quote minimum), retired by D-578 U7.
- **Remaining withholdings without a ground:** none found.
- **State:** BUILT on eng-int2, NOT VERIFIED ON A REAL DAY. Changed by D-578 (U7). The old map has `@1.1.0`.
- **Disagreements:** none found. The old map's FEWER_THAN_3_QUOTED_CONTRACTS is gone, as D-578 says.

### DLM-OI-CENTROID: open-interest-weighted strike centroids
- **Method:** `DLM-OI-CENTROID@1.2.0` (`h5-derived/src/lib.rs:933`). Layer: day-local. Reader: Other, no private roles.
- **Measures:** The OI-weighted mean of ln(K/close) for calls, puts and all contracts with positive reported OI, across
  every expiry, adjusted roots at equivalent strikes. Each is also shown as a strike (close·e^x). The record gives the
  call-put separation, the OI-weighted standard deviation (`width`, log-moneyness) and the OI-weighted mean calendar
  DTE (`chain.rs:223-261`, `lib.rs:928-944`).
- **Standard:** Vyreon's own convention (D-052).
- **Inputs:** chain OI and the VS-P01 close. Graph parents VS-O02, VS-O06, VS-P01 (`vyreon-graph :171`).
- **Qualifiers and observations:** none.
- **Undefined on the day:** zero OI weight on a side, or overall, gives NO_OPEN_INTEREST, by an exact test
  (`chain.rs:241`, `chain.rs:244-246`), not through `domain`.
- **Absent:** PROVIDER_OI_INCOMPLETE (`lib.rs:994`). Containment. NO_OPEN_INTEREST also covers a chain whose OI is
  unreported on some rows and zero on the rest. Such rows are left out, not counted as 0.
- **Not applicable:** none.
- **Retired here:** none.
- **Remaining withholdings without a ground:** none found.
- **State:** definition unchanged by the rebuild since `@1.2.0`. The old map shows the same label. BUILT on eng-int2,
  NOT VERIFIED ON A REAL DAY.
- **Disagreements:** none found.

### DLM-PREMIUM-YIELD: cash-secured put and covered-call premium yields
- **Method:** `DLM-PREMIUM-YIELD@1.4.0` (`h5-derived/src/lib.rs:985`). Layer: day-local. Reader: Other, no private
  roles.
- **Measures:** Uses the expiry whose calendar DTE is nearest 30, among expiries at least 7 days out (`chain.rs:472-477`).
  The put yield is the closing-mid put premium over the strike, and the call yield is the call premium over the close.
  Each is given at the money, at 0.95/1.05 S and at 0.90/1.10 S. The premium at a target strike is the quoted mid, or
  linear interpolation between the two quoted strikes around it, with no extrapolation. The record also gives the
  annualised yield (×365/DTE, simple) and the put breakeven distance (`chain.rs:431-469`, `lib.rs:1922-1956`).
- **Standard:** Vyreon's own convention (D-056). The intrinsic-value floor follows Hull ch. 11 (from memory, as D-582
  states).
- **Stated (D-582):** D-107 18 converged. An offered, unbid strike beyond the last bid counts as 0 only out of the money
  (an option is worth at least its intrinsic value, Hull ch. 11), and the curve interpolates across it. An unbid strike
  inside the bid surface, or in the money, is dropped. Confirmed in the code (`chain.rs:441-461`).
- **Inputs:** chain close quotes (standard root) and the VS-P01 close. Graph parents VS-O02, VS-O06, VS-P01
  (`vyreon-graph :178`).
- **Qualifiers and observations:** none.
- **Undefined on the day:** none in the code. DTE ≥ 7 always, so the annualisation is defined.
- **Absent:** NO_QUOTED_STRIKES_BRACKETING_TARGET when no quoted strike lies on one side of the target (`lib.rs:1943`).
  NO_LISTED_EXPIRY on every role when no expiry is at least 7 days out (`lib.rs:1930-1943`). Containment.
- **Not applicable:** none.
- **Retired here:** none.
- **Remaining withholdings without a ground:** none found.
- **State:** definition unchanged by the rebuild since `@1.4.0`. D-582's D-107 18 is a suite-only convergence. BUILT
  on eng-int2, NOT VERIFIED ON A REAL DAY.
- **Disagreements:** the doc comment `premium_roles` still names `@1.1.0` (`lib.rs:1918`), while the label is `@1.4.0`.
  This is a comment only.

### DLM-EXPECTED-MOVE: at-the-close straddle as a share of the close
- **Method:** `DLM-EXPECTED-MOVE@2.6.0` (`h5-derived/src/lib.rs:988`). Layer: day-local. Reader: Other, no private
  roles.
- **Measures:** Two legs, `front` (the first expiry after T) and `near_30`. Each leg gives `straddle_cost` (call + put
  closing mids, USD per share) and `expected_move` (cost / close). The straddle is read at a quoted strike equal to the
  close (`interpolated` NO). Between the two quoted strikes around the close, it is repriced at the close with the
  American model, at σ interpolated linearly in strike from the bracketing strikes' own American σ (YES). Where that
  reprice fails, it is the chord of the two straddles (CHORD). With no quoted strike on one side, it is the nearest
  quoted strike at any distance (NEAREST_STRIKE). Only standard contracts with both rights two-sided count
  (`chain.rs:295-331`, `lib.rs:1431-1468`, `lib.rs:1567-1585`, `lib.rs:946-988`). The reprice uses the surface's
  implied spot, the expiry's own identified residual yield and the projected dividends (Drop model). Since D-585 (1) no
  other expiry's carry is borrowed: an expiry whose quotes bound no forward is not repriced (the reprice fails, so the
  chord applies). A dividend paid inside the window is part of the move.
- **Standard:** the ATM straddle as the priced move is a market convention (from memory). The band and bound
  qualifiers rest on no-arbitrage bounds (Merton 1973; Hull ch. 11, from memory, as cited in the code at
  `lib.rs:1560-1566`). The income-adjusted forward follows Hull ch. 5 (D-582, D-110 16 converged).
- **Stated (D-582), corrected to the code:** Without two quoted strikes bracketing the close, the straddle is read at
  the nearest quoted strike, at any distance since D-578 U2 retired D-501's 2% cut. It is labelled `NEAREST_STRIKE`,
  and its distance |K/close − 1| is published as the observation `nearest_strike_distance`. The quote band is widened
  by that distance (`chain.rs:329-345`, `chain.rs:401-404`, `lib.rs:1582-1583`). It is the measured price of a real
  contract at that strike, not the at-the-close straddle. Equality to the at-the-close straddle is not established.
  No published standard sets the fallback; it is Vyreon's convention (D-052, D-106 2.6 as amended by D-578 U2).
- **Inputs:** chain close quotes (standard root), the VS-P01 close, and the surface file (σ_mid of American rows,
  carry, dividends, implied spot). Graph parents VS-O02, VS-O06, VS-IVS01, VS-P01 (`vyreon-graph :172`).
- **Qualifiers and observations:** the cost and move carry UPPER_BOUND for a chord, or for a reprice above the quote
  band published at the band's top. They carry LOWER_BOUND for a reprice below the band published at its bottom
  (`lib.rs:1570-1578`). OBSERVATION: `surface_straddle_cost` (the surface's straddle at the close, D-122;
  SURFACE_STRADDLE_NOT_PRICED with its condition; CARRY_NOT_IDENTIFIED for an expiry without its own carry, D-585 (1)) and `nearest_strike_distance` (`lib.rs:1544-1556`). SUPPORT roles:
  `relative_half_spread`, `quote_band_lower`, `quote_band_upper`, `source` (QUOTED or NONE), `interpolated`.
- **Undefined on the day:** `relative_half_spread` with a published cost of 0 is ZERO_STRADDLE_COST, by an exact
  `cost > 0` test (`lib.rs:1539`, `lib.rs:1581`), not through `domain`. Other non-finite values go through the
  `number` gate.
- **Absent:** NO_QUOTED_STRADDLE_NEAR_SPOT when no strike has both rights quoted (`lib.rs:1572`). NO_LISTED_EXPIRY
  (`lib.rs:977-982`). Under a withheld surface, the legs not read directly from quotes (`interpolated` YES) and every
  `surface_straddle_cost` are withheld DEPENDENCY_WITHHELD (`lib.rs:1642-1667`). Containment.
- **Not applicable:** `nearest_strike_distance` is NOT_APPLICABLE, detail NOT_READ_AT_THE_NEAREST_STRIKE, unless the
  leg is read at the nearest strike (`lib.rs:1554`). That is derived from the day's own data: a conditional
  observation whose condition role is `interpolated`, not an outside fact (see Notes).
- **Retired here:** D-578 U2 retired WIDE_STRADDLE_QUOTE (D-111's 0.25 half-spread cut), D-122's surface substitute,
  QUOTED_STRADDLE_OUTSIDE_QUOTE_BAND (D-448), D-077's refusal of a failed reprice, and D-501's 2% nearest-strike cut.
- **Remaining withholdings without a ground:** none found.
- **State:** BUILT on eng-rel2, NOT VERIFIED ON A REAL DAY. Changed by D-578 (U2); D-582 has it STATED (row 12) and
  converged in the suite (D-110 16); D-585 (1) (the expiry's own carry only; label rides). The old map has `@2.5.0`.
  Untested: the chord and band-edge paths (D-578). Witness of D-585 (1): UUP 2026-01-13's leg (an @5 surface file priced
  at the borrowed carry) now states CARRY_NOT_IDENTIFIED.
- **Disagreements:** (1) Closed on eng-rel2 (D-584 (3)): D-582's row 12 and the suite's ruling said "within 2% of the
  close"; both now say any distance. (2) Closed on eng-rel2: the test-only `straddle` doc says "at any distance (D-578
  U2)". (3) The old map (2.13 item 7) lists WIDE_STRADDLE_QUOTE and QUOTED_STRADDLE_OUTSIDE_QUOTE_BAND. Both are retired.

### DLM-GREEK-EXPOSURE: open-interest-weighted American Greeks and the gamma flip
- **Method:** `DLM-GREEK-EXPOSURE@2.3.0` (`h5-derived/src/lib.rs:1877`). Layer: day-local. Reader: Other, no private
  roles. Its `gamma.*` totals are not scored by DLM-UNUSUALNESS (`unusual.rs:51`).
- **Measures:** Calls, puts and conventional net (dealers long calls, short puts) for:
  - delta (USD of underlying);
  - gamma (USD per 1% move: OI·100·Γ·S²·0.01);
  - vanna (USD delta per vol point);
  - charm (USD delta per calendar day).

  These are summed over the one-year book (1-365 DTE) contracts the American model resolves, at the options' implied
  spot S*. The gamma flip is the spot nearest S* where net gamma changes sign on a ±20% grid in 0.5% steps (81
  points), each contract repriced at its Greeks σ held fixed (sticky strike). The flip is linear between known points,
  or at an observed zero. Each point sums the contracts that resolve there. Also given: the flip distance (flip/S* − 1),
  solved and unsolved row counts, the solved OI shares (all, calls, puts), and the OI shares expiring today and beyond
  one year (`lib.rs:1741-1877`; `h3-iv-surface/src/stage.rs:736-796`).
- **Standard:** the net figures rest on the stated dealer-positioning convention, a market convention, not a
  measurement (`lib.rs:47`). The American Greeks are Vyreon's (D-086, D-137). Root bracketing for the flip is standard
  (from memory, per D-579). No published standard defines the exposure.
- **Inputs:** the surface file's per-contract Greeks and OI, the gamma profile and flip, and the chain (adjusted-root
  OI and the horizon shares). Graph parents VS-O02, VS-O06, VS-IVS01, VS-P01, DLM-IV30 (`vyreon-graph :176`).
- **Qualifiers and observations:** PARTIAL_SAMPLE on `gamma_flip_level` and `gamma_flip_distance` when the flip's
  cover is above 0 (`lib.rs:1793-1795`). The cover is the largest unresolved OI share over the flip's bracket, with an
  unknown point counting as 1. OBSERVATION: `gamma_flip_level.unresolved_open_interest_share` (`lib.rs:1796-1800`).
- **Undefined on the day:**
  - NO_POSITIVE_OPEN_INTEREST on the share roles: 0/0, by an exact test (`lib.rs:1810-1814`, `lib.rs:1840-1848`).
  - NO_SIGN_CHANGE_WITHIN_20_PERCENT on `gamma_flip_level` and `gamma_flip_distance` (and the cover observation) when
    the profile does not change sign inside the ±20% grid (`lib.rs:1859` (rel2)): a conditional role (6.0 (h); engine
    D-585 (7)), not a bound: a book's gamma need not change sign anywhere (a book of calls alone is positive at every
    spot), so "the flip lies beyond ±20%" presumes a flip not established. Core counts the two roles CONDITIONAL, outside
    the count (C-124, keyed by role; witness META 2026-09-25 of the first build). The profile's sign is published as
    `gamma.net_conventional` (the profile's value at today's spot, one sign over the grid).
  - GAMMA_REPRICING_FAILED applies only to a profile with no sign change on its known points that still holds an
    unknown point, where no contract resolves (`stage.rs:621-623`). That has never been seen.
  - None of these go through `domain`; the `number` gate applies.
- **Absent:** PROVIDER_OI_INCOMPLETE on every role on an OI-fault day (`lib.rs:1772`, `lib.rs:1802-1811`).
  NO_SUPPORTED_OPEN_INTEREST_ROWS when no row is resolved (`lib.rs:1772`). CHARM_NOT_RESOLVED (see below). Whole-record
  containment on a chain, spot or surface cause (`local.rs:445`).
- **Not applicable:** none.
- **Retired here:** "one unresolved contract at a profile point withholds the flip" (D-186 item 10, audit 2026-11-14
  surface 10), retired by D-579 U1.
- **Remaining withholdings without a ground:**
  - CHARM_NOT_RESOLVED (`lib.rs:1776`): one solved row without charm withholds all six charm totals. D-579 left it
    unchanged; the census calls it a FIX under the lens (totals over the rows that resolve, the count beside them, as
    D-228 does for the other Greeks).
  - NO_SUPPORTED_OPEN_INTEREST_ROWS also fires when the book holds no positive-OI row at all (`lib.rs:1772`). An empty
    sum is a true 0 (D-045), not undefined. Whether that case occurs is not established.
- **State:** BUILT on eng-rel2, NOT VERIFIED ON A REAL DAY. Changed by D-579 (U1); the flip is read from
  H5-SURFACE@29 (D-585 (1): a contract of an expiry without its own carry has no Greeks and counts as unsolved). The
  old map has `@2.2.0`. Its conditional class: D-585 (7), core C-124.
- **Disagreements:** the old map (2.13 item 8) describes GAMMA_REPRICING_FAILED as "a point of the gamma profile is
  unknown". Since D-579, a point is unknown only where no contract resolves (`stage.rs:613-623`).

### DLM-IMPLIED-PROBABILITY: 30-day risk-neutral move probabilities
- **Method:** `DLM-IMPLIED-PROBABILITY@2.2.0` (`h5-derived/src/lib.rs:1914`). Layer: day-local. Reader: Other, no private
  roles. It is not scored by DLM-UNUSUALNESS (`unusual.rs:80`).
- **Measures:**
  - `prob_up_5pct`, `prob_up_10pct`, `prob_down_5pct` and `prob_down_10pct`: the risk-neutral probability of finishing
    30 calendar days out above (or below) the close ×(1 ± 5%, 10%). Each is the digital −∂C/∂K read from the 30-day
    smile of the American surface: N(d2) − φ(d2)·∂w/∂k/(2√w), with ∂w/∂k by central difference h = 1e-4, at the 30-day
    forward from S*. The forward is net of the PV of dividends going ex inside the window (`h3-iv-surface/src/lib.rs:331-356`,
    `h5-derived/src/lib.rs:1880-1912`).
  - `one_sd_low` and `one_sd_high`: close·e^(∓IV30·√(30/365)).
- **Standard:** Breeden–Litzenberger (1978): the digital is the strike derivative of the call (from memory). Hull ch. 5
  gives the income-adjusted forward F = (S − I)e^{rT} (D-582, D-110 16 converged; from memory).
- **Inputs:** the surface file (30-day slices, yields, dividends, S*), IV30 (VS-IVS01 `iv30`) and the VS-P01 close.
  Graph parents VS-O02, VS-O06, VS-IVS01, VS-P01, DLM-IV30 (`vyreon-graph :177`).
- **Qualifiers and observations:** none.
- **Undefined on the day:** NO_30_DAY_SMILE when no 30-day slice pair exists, when total variance w ≤ 0, when the
  dividend PV is at least spot, or when the result is non-finite (`h3-iv-surface/src/lib.rs:331-356`). None of these
  go through `domain`.
- **Absent:** DEPENDENCY_WITHHELD (detail IV30) on every role when IV30 is absent (`lib.rs:1898-1906`). Whole-record
  containment.
- **Not applicable:** none.
- **Retired here:** none.
- **Remaining withholdings without a ground:**
  - A computed probability outside [0, 1] is withheld under NO_30_DAY_SMILE (`lib.rs:1889-1890`). That value is
    computed, and it shows a smile that violates no-arbitrage. The reason names an absence, and the withholding is not
    one of the three grounds.
  - The four probabilities read the smile, not IV30, yet they are withheld with IV30 (`lib.rs:1898-1904`). Whether
    IV30 can be absent while the 30-day slices exist is not established.
- **State:** definition unchanged by the rebuild since `@2.2.0`. D-582's D-110 16 is a suite-only convergence. BUILT
  on eng-int2, NOT VERIFIED ON A REAL DAY.
- **Disagreements:** none found.

### DLM-GAMMA-EXPOSURE: dollar gamma and walls from M0-GAMMA
- **Method:** `DLM-GAMMA-EXPOSURE@2.4.0` (`vyreon-cli/src/derive/local.rs:524`; `vyreon-cli/src/derive/mod.rs:1740`).
  Layer: day-local. Reader: Other, no private roles.
- **Measures:** M0-GAMMA's central group gives W = Σ OI·|Γ| at S* and each native cell's share. The dollar scale is
  W·100·S*²·0.01, in USD per 1% move.
  - The record gives the total, call and put exposure, and the conventional net (call − put)·scale.
  - Call and put walls are the strikes with the largest OI×gamma weight for that right, summed across every listed
    expiry. The lower strike wins a tie.
  - Wall distances are measured from S*. `spot` is S*, and `close` is P01's.
  - Also given: `call_share` and `positive_gamma_cells` (`h5-derived/src/lib.rs:699-777`; `h5-derived/src/gamma.rs`).
- **Standard:** dollar gamma per 1% move is a market convention (from memory). The dealer net convention is stated
  (`lib.rs:49`). Vyreon's own (D-050, D-086, D-096).
- **Stated (D-582), CHANGED:** the call and put wall distances are measured from the options' implied spot S*, the
  surface's spot and the one the dollar scale uses, as DLM-GREEK-EXPOSURE's flip distance is (D-106 2.11). `spot` is
  S*, with the P01 close beside it as `close` (`lib.rs:704-743`).
- **Inputs:** the M0-GAMMA export (central group), the surface file's S*, and the VS-P01 close. Graph parents M0-GAMMA,
  VS-IVS01, VS-P01 (`vyreon-graph :164`).
- **Qualifiers and observations:** none.
- **Undefined on the day:**
  - NO_POSITIVE_GAMMA_CELLS for a wall (and its distance) with no cell of that right (`lib.rs:721-730`).
  - M0-GAMMA's ZERO_DENOMINATOR (a zero total weight) arrives as DEPENDENCY_WITHHELD with that detail, and
    `positive_gamma_cells` is 0 (`lib.rs:748-766`).
  - ZERO_SPOT goes through `science::quotient`'s exact test (`lib.rs:729`, `science.rs:328-336`); it is unreachable
    because S* > 0 is checked at `lib.rs:704`.
- **Absent:** DEPENDENCY_WITHHELD with M0-GAMMA's reason, or SPOT_WITHHELD (`lib.rs:703-704`, `lib.rs:746-768`). The
  record is withheld whole when the surface is withheld (`local.rs:516-518`). ENGINE_FAULT when the M0-GAMMA export
  fails to read (`local.rs:519-521`).
- **Not applicable:** none.
- **Retired here:** none.
- **Remaining withholdings without a ground:** a readback check requires the cell shares to sum to 1 within 1e-9
  (`lib.rs:718-720`, kept as a CHECK by D-580's register). When it fails, it returns an error from the object's
  computation (`local.rs:515`). That withholds every record of the object ENGINE_FAULT (`local.rs:527-545`), not this
  record alone, which is broader than D-406's containment. It has never been seen to fire.
- **State:** BUILT on eng-int2, NOT VERIFIED ON A REAL DAY. Changed by D-582 (row 6, D-106 2.11). The old map has
  `@2.3.0`. No real supported day is frozen (D-582).
- **Disagreements:** none found.

### DLM-TECHNICAL: standard daily-bar indicators
- **Method:** `DLM-TECHNICAL@1.15.0` (`h5-derived/src/technical.rs:314`). Layer: day-local. Reader: Other, no private
  roles. Only `gap` is excluded from DLM-UNUSUALNESS scoring by name (`unusual.rs:72`); level units are unscored.
- **Measures:** On split- and dividend-back-adjusted daily bars (CRSP-style, `ta.rs:44-88`) ending at T:
  - RSI(14), Wilder, with its 252-session percentile (ties half) and its condition;
  - SMA 20/50/100/200, EMA 12/26, distances, the SMA 50/200 state and last cross;
  - MACD(12,26,9), Bollinger(20,2, population σ), slow Stochastic(14,3,3), CCI(20), Wilder ADX/±DI(14), ATR(14) and
    ATR%, ROC(10);
  - OBV, CMF(20), MFI(14), VPT, VWMA(20) and volume oscillator(5,20), all over the bars after the last unreported
    volume;
  - inside, outside and NR7 bars and the gap (exact prices);
  - RSI-condition and 200-day-side streaks;
  - Parabolic SAR, Williams %R(14), Ichimoku(9,26,52, displaced 26), Stochastic RSI(14,14,3,3), Keltner (EMA20 ±
    2·ATR10), Donchian(20), and a 50-close regression channel (±2 residual σ);
  - `recent_adjustments` (D-169).

  Sources: `technical.rs:564-702`, `ta.rs`.
- **Standard:** the indicators' published definitions: Wilder 1978 (RSI, ATR, ADX, SAR); Appel (MACD); Bollinger;
  Lane (Stochastic); Lambert (CCI); Chaikin; Hosoda (Ichimoku). All from memory, not re-read. Warm-up lookbacks follow
  the TA-Lib convention (from memory).
- **Stated (D-582), CHANGED:** Parabolic SAR is TA-Lib's TA_SAR (0.02, 0.2) step for step. A bar whose low reaches a
  long stop, or whose high reaches a short one, reverses it (a touch reverses). The start comes from the first two
  bars' directional movement. It is defined from two bars (`ta.rs:576-636`). Witness EEM 2025-11-05.
- **Inputs:** the archived daily bars of the asset (Intrinio EOD prices with dividend and split fields). They must end
  at T on P01's published raw close within 1e-9 relative, otherwise ENGINE_FAULT (`local.rs:464-473`). Graph parent
  VS-P01 (`vyreon-graph :181`).
- **Qualifiers and observations:** BELOW_75_COMPLETE on `rsi_14.percentile_252` under 189 of 252 prior RSI values
  (`technical.rs:586-587`, `science.rs:138-140`). BREAK_IN_SERIES on every supported numeric non-OBSERVATION role on
  the session where the bar history restarts (`technical.rs:472-495`, `local.rs:497-498`; D-577 4.9.5).
- **Undefined on the day:** several 0/0 cases are detected by exact tests and withheld with the window's reason
  INSUFFICIENT_PRICE_HISTORY (or VOLUME_UNREPORTED for the volume indicators), not with an undefined reason and not
  through `domain`:
  - RSI with no gains and no losses (`ta.rs:234`);
  - zero-range Stochastic and Williams %R (`ta.rs:296`, `ta.rs:642`);
  - CCI with zero mean deviation (`ta.rs:311`);
  - zero-width Bollinger (`ta.rs:270`, `ta.rs:278`);
  - flat Stochastic RSI (`ta.rs:688`);
  - MFI with no flow (`ta.rs:501`);
  - CMF and VWMA with zero volume (`ta.rs:482`, `ta.rs:521`);
  - volume oscillator with slow EMA ≤ 0 (`ta.rs:528`);
  - regression fit ≤ 0 (`ta.rs:724`).
- **Absent:** INSUFFICIENT_PRICE_HISTORY for an indicator's lookback not filled (for example, SMA200 needs 200 bars).
  This is the definition's window, which the census classes GROUND-UNDEFINED. VOLUME_UNREPORTED (`technical.rs:645-647`).
  ENGINE_FAULT for an unreadable or inconsistent bar archive, and for a history cut by an unreadable capture
  (`technical.rs:447-455`, `technical.rs:497-561`). Containment on a withheld spot.
- **Not applicable:** none.
- **Retired here:** the RSI percentile's 75% floor (189 of 252), retired by D-572 (`@1.14.0`). D-107 5's crossing
  rule for SAR was replaced by TA-Lib's (D-582); it was a definition change, not a withholding.
- **Remaining withholdings without a ground:** none beyond the definition lookbacks. See the mislabelled undefined
  cases above.
- **State:** BUILT on eng-int2, NOT VERIFIED ON A REAL DAY. Changed by D-572 (`@1.14.0`), D-582 (row 20, SAR) and
  D-577 4.9.5 (BREAK_IN_SERIES, labelled `@1.15.0` by D-578). The old map has `@1.13.0`. The restart path is untested
  (D-577).
- **Disagreements:** D-580 says h5-derived's `number` now withholds a NaN or ∞ as NUMERICAL_DOMAIN. In the technical
  records, `n` (`technical.rs:163-164`) filters non-finite values first and states the window's reason, so
  NUMERICAL_DOMAIN never appears there.

### DLM-PRICE-LEVELS: pivots, Fibonacci retracements, 52-week range
- **Method:** `DLM-PRICE-LEVELS@1.2.0` (`h5-derived/src/technical.rs:772`). Layer: day-local. Reader: Other, no private
  roles.
- **Measures:**
  - Classic floor-trader pivots (P, R1-R3, S1-S3) for the next session, from T's adjusted bar.
  - Fibonacci retracements (23.6, 38.2, 50, 61.8, 78.6%) between the highest high and lowest low of the last 63 and
    252 bars, with the swing direction.
  - The 52-week (252-bar) high and low, the distance from the high, and the position in the range.

  Sources: `ta.rs:354-375`, `technical.rs:733-773`.
- **Standard:** charting conventions, with no published standard (the definition says so, `technical.rs:161`).
- **Inputs:** the archived daily bars (as for DLM-TECHNICAL). Graph parent VS-P01 (`vyreon-graph :182`).
- **Qualifiers and observations:** BREAK_IN_SERIES on a restart session (`technical.rs:472-495`).
- **Undefined on the day:** `position_in_52_week_range` with high = low is withheld INSUFFICIENT_PRICE_HISTORY by an
  exact test (`technical.rs:769`). The reason is mislabelled: this is a zero denominator.
- **Absent:** INSUFFICIENT_PRICE_HISTORY on the Fibonacci 63 and 252 sets and on the 52-week roles under 63 or 252 bars
  (`technical.rs:742`, `technical.rs:763`). ENGINE_FAULT as for DLM-TECHNICAL.
- **Not applicable:** none.
- **Retired here:** none.
- **Remaining withholdings without a ground:** a fixed window minimum. The 52-week high, low, distance and position
  need 252 bars, and the Fibonacci levels need 63 or 252 (`technical.rs:742`, `technical.rs:763`). A high and a low
  are defined from one bar. D-582 moved DLM-DRAWDOWN's analogous one-year window to "every close the series has, with
  BELOW_75_COMPLETE". D-572 left "fixed-length estimators" as they are on purpose (DEC-int2 D-572, "Left as it is").
  CONFIRMED still on eng-int2.
- **State:** BUILT on eng-int2, NOT VERIFIED ON A REAL DAY. Changed by D-577 4.9.5 (BREAK_IN_SERIES, labelled `@1.2.0`
  by D-578). The old map has `@1.1.0`.
- **Disagreements:** none found.

### DLM-CANDLESTICK: candlestick patterns on today's bar
- **Method:** `DLM-CANDLESTICK@1.4.0` (`h5-derived/src/technical.rs:324`). Layer: day-local. Reader: Other, no private
  roles.
- **Measures:** `patterns_today` lists the patterns (or NONE) and `pattern_count` counts them. Every limit compares
  exact prices (integer millionths times the bar's adjustment factor, `ta.rs:87-176`).
  - Doji: body ≤ 10% of range. Marubozu: body ≥ 95%.
  - Hammer and hanging man; shooting star and inverted hammer: a nonzero body ≤ 30% of range, a shadow ≥ 2× the body,
    and the opposite shadow ≤ 10% of range.
  - Engulfing and harami (harami's first bar long: body ≥ 50%).
  - Morning and evening star: a long first bar, a star with body ≤ 30%, and a close beyond the first bar's midpoint.
  - Three white soldiers and three black crows: three long bars, closes and opens each beyond the previous.
  - Trend context is the 5-session close change ending at the bar before today (for stars, at the first bar).
  - A zero-range bar evaluates to NONE.

  Sources: `ta.rs:377-455`, `technical.rs:775-782`.
- **Standard:** none established. The rules are Vyreon's (D-501). TA-Lib's CDL functions compare against averages of
  earlier candles, which is another family (D-582's settlement).
- **Stated (D-582):** no engine change; the suite converged (D-107 1, D-118 3). The record's rules are as above. Code
  confirmed (`ta.rs:410-455`).
- **Inputs:** the archived daily bars. Graph parent VS-P01 (`vyreon-graph :183`).
- **Qualifiers and observations:** BREAK_IN_SERIES on `pattern_count` on a restart session.
- **Undefined on the day:** none in the code.
- **Absent:** INSUFFICIENT_PRICE_HISTORY on both roles under 9 bars (`ta.rs:377`, `technical.rs:779-781`). ENGINE_FAULT
  as for DLM-TECHNICAL.
- **Not applicable:** none.
- **Retired here:** none.
- **Remaining withholdings without a ground:** the 9-bar minimum (`ta.rs:377` CANDLESTICK_MIN_BARS) withholds the
  whole list. That includes single-bar patterns (doji, marubozu) that are defined from one bar. The ground is that "no
  pattern" cannot be stated over the three-bar rules. It is a candidate for a partial evaluation (PARTIAL_SAMPLE);
  this is for the coordinator.
- **State:** BUILT on eng-int2, NOT VERIFIED ON A REAL DAY. Rules are unchanged since `@1.3.0`. `@1.4.0` adds
  BREAK_IN_SERIES (D-577 4.9.5, labelled by D-578).
- **Disagreements:** the 4.12.5 drafted entry names `DLM-CANDLESTICK@1.3.0`; the code on eng-int2 is `@1.4.0`
  (`technical.rs:324`). The rules agree.

### DLM-RELATIVE-PERFORMANCE: returns against SPY
- **Method:** `DLM-RELATIVE-PERFORMANCE@1.3.0` (`h5-derived/src/technical.rs:897`). Layer: day-local. Reader: Other, no
  private roles.
- **Measures:** Simple price returns over 21, 63, 126 and 252 sessions on adjusted closes (not total return). Also
  given: SPY's return over the same two dated sessions, and the difference (`technical.rs:872-898`).
- **Standard:** a simple price return on CRSP-style back-adjusted closes (D-063; from memory).
- **Inputs:** the asset's and SPY's archived daily bars. SPY is read only when its archive ends at T on SPY's published
  close (`local.rs:313-322`). Graph parent VS-P01 (`vyreon-graph :186`). The receipt states the benchmark bars
  (D-420).
- **Qualifiers and observations:** BREAK_IN_SERIES on a restart session.
- **Undefined on the day:** an earlier close ≤ 0 is withheld INSUFFICIENT_PRICE_HISTORY (`technical.rs:875`,
  `technical.rs:885`). That is unreachable on real prices.
- **Absent:** INSUFFICIENT_PRICE_HISTORY under k+1 bars. A SPY history fault gives DEPENDENCY_WITHHELD with the
  ENGINE_FAULT detail (`technical.rs:525-545`).
- **Not applicable:** none.
- **Retired here:** none.
- **Remaining withholdings without a ground:** none found. A SPY with no published close, which is not a fault, makes
  `spy_return_*` and `excess_*` read INSUFFICIENT_PRICE_HISTORY (`technical.rs:880-888`). DLM-BETA states the same
  absence as BENCHMARK_UNAVAILABLE, so the reason is mislabelled here.
- **State:** BUILT on eng-int2, NOT VERIFIED ON A REAL DAY. Changed by D-577 4.9.5 (BREAK_IN_SERIES, labelled `@1.3.0`
  by D-578). The old map has `@1.2.0`.
- **Disagreements:** the old map lists BENCHMARK_UNAVAILABLE as a reason "(INFERRED)". The code never writes it for
  this record.

### DLM-DRAWDOWN: one-year drawdown and downside figures
- **Method:** `DLM-DRAWDOWN@2.2.0` (`h5-derived/src/technical.rs:945`). Layer: day-local. Reader: Other, no private
  roles.
- **Measures:** Uses the last 253 adjusted closes (252 simple daily returns), or every close the series has when it has
  fewer. The record gives:
  - `current_drawdown` (close / window high − 1), `max_drawdown_1y`, `sessions_since_1y_high` and `at_1y_high`;
  - `downside_deviation_1y`: √(252·mean(min(r,0)²)) over every return of the window;
  - the worst 1-, 5- and 21-session returns;
  - `closes_1y`.

  Sources: `technical.rs:899-946`.
- **Standard:** the downside deviation is the order-2 lower partial moment with a zero target (Sortino and Price, from
  memory, as D-582 states). Maximum drawdown is the standard peak-to-trough definition (from memory).
- **Stated (D-582), CHANGED:** The window is the last 253 adjusted closes (252 daily returns), or every close the
  series has when it has fewer. Each reading is published from its arithmetic minimum:
  - decline from the window's high, maximum drawdown, sessions since the high and at-high, from one close;
  - downside deviation from one return;
  - the worst k-session return from k returns.

  `closes_1y` sits beside them, with BELOW_75_COMPLETE under 190 of 253. Code confirmed (`technical.rs:906-929`,
  `technical.rs:187`). Witness ETHA 2024-09-18.
- **Inputs:** the archived daily bars. Graph parent VS-P01 (`vyreon-graph :156`).
- **Qualifiers and observations:** BELOW_75_COMPLETE on every published reading under 190 closes (`technical.rs:907`).
  BREAK_IN_SERIES on a restart session.
- **Undefined on the day:** none in the code.
- **Absent:** INSUFFICIENT_PRICE_HISTORY on every role when there are no bars, and on `worst_k` with k or fewer
  returns (`technical.rs:908`, `technical.rs:928-940`). ENGINE_FAULT as for DLM-TECHNICAL.
- **Not applicable:** none.
- **Retired here:** the short-history withholding of the whole record under 252 sessions, retired by D-582 (rows 4
  and 15; D-118 1 and 2).
- **Remaining withholdings without a ground:** none found.
- **State:** BUILT on eng-int2, NOT VERIFIED ON A REAL DAY. Changed by D-582 (rows 4 and 15) and D-577 4.9.5
  (BREAK_IN_SERIES), one label `@2.2.0` (D-578 integration). The old map has `@2.1.0`.
- **Disagreements:** none found.

### DLM-VWAP: session VWAPs from the consolidated tape
- **Method:** `DLM-VWAP@3.4.0` (`h5-derived/src/technical.rs:966`). Layer: day-local. Reader: Other, no private roles.
- **Measures:** Two regular-hours session VWAPs from T's consolidated 15-minute capture, closing auction included:
  - `session_vwap_all_eligible`: every volume-eligible execution except Form T;
  - `session_vwap_price_setting`: only executions that set the consolidated last under the SIP sale-condition tables.

  Also given: close-vs-VWAP for each, their share counts, and `venue_volume_share` (regular-hours consolidated volume
  over the official daily volume). The VWAPs are computed on the bins present (`technical.rs:52-120`,
  `vyreon-cli/src/derive/archive.rs:265-355`). Prices are not adjusted.
- **Standard:** VWAP is Σp·q/Σq (standard). Price-setting eligibility follows the CTA/UTP SIP sale-condition tables
  (from memory).
- **Inputs:** T's Intrinio replay capture (`get_security_replay_file`, consolidated) and T's official daily bar
  (volume, close). Graph parents VS-P01, D111-TEMP01 (`vyreon-graph :188`). The body names P01 (`local.rs:502-504`).
- **Qualifiers and observations:** with a bin absent, the VWAPs and close-vs-VWAP values carry PARTIAL_SAMPLE, and the
  share counts and volume share carry LOWER_BOUND. Each also carries BELOW_75_COMPLETE under 75% of the scheduled bins
  (`technical.rs:58-70`). OBSERVATION: `day_volume_tape_counted`, `day_volume_official`,
  `day_volume_tape_to_official_ratio` and `bins_present` (`technical.rs:91-112`; D-569, D-570, D-574). No
  BREAK_IN_SERIES (`technical.rs:479-481`).
- **Undefined on the day:** `day_volume_tape_to_official_ratio` with an official volume of 0 is ZERO_DENOMINATOR, a
  conditional role (`technical.rs:100-104`).
  - Bins present but zero eligible shares are stated EMPTY_INTRADAY_CAPTURE (`technical.rs:75`), not a
    zero-volume undefined.
  - `venue_volume_share` with an official volume of 0 reads INSUFFICIENT_PRICE_HISTORY (`technical.rs:85-88`), which
    is mislabelled.
  - Exact tests throughout, none through `domain`.
- **Absent:** NO_INTRADAY_CAPTURE (no capture; only the two VWAP roles are emitted, `technical.rs:114-118`). With no
  bin present, the first absent bin's reason (TAPE_LATE_START, TAPE_TRUNCATED, TAPE_GAP, or a capture withheld whole:
  MULTI_TAPE, NO_TAPE_MESSAGES, TAPE_CORRUPT_SEGMENT) (`archive.rs:322-326`). VOLUME_UNREPORTED. An official volume
  the machine failed to restate is ENGINE_FAULT on that observation only (`archive.rs:317-318`). A tape whose capture
  failed is ENGINE_FAULT (`local.rs:476-486`, `technical.rs:447-455`).
- **Not applicable:** none.
- **Retired here:**
  - SOURCE_VOLUME_RECONCILIATION_FAILED (the 2% day-volume gate), retired by D-569.
  - TAPE_INCOMPLETE_AGAINST_OFFICIAL_BAR and TAPE_DIFFERS_FROM_OFFICIAL_BAR (gate 2), retired by D-574 (4.2.2).
  - The per-bin skipped-share gate, retired by D-574 (4.2.4).
  - The DEGENERATE_INPUT tape OHLC read, retired by D-574 (T09).
- **Remaining withholdings without a ground:** MULTI_TAPE withholds the capture whole when the security's messages
  are on more than one tape (`h3-replay/src/capture.rs:564`). D-578 lists U6 as not built. The census rates it
  HYPOTHESIS (FIX after investigation).
- **State:** BUILT on eng-int2, NOT VERIFIED ON A REAL DAY. Changed by D-569 (`@3.3.0`), D-570 and D-574 (`@3.4.0`).
  The old map has `@3.2.9`.
- **Disagreements:** the old map (2.13 item 17) describes gate 1 withholding both VWAPs on a volume reason, and the
  first bin's price reason as the VWAPs' reason. Both are retired. On eng-int2 a VWAP is withheld only when no bin is
  present.

### DLM-BETA: beta and correlation against SPY
- **Method:** `DLM-BETA@2.2.0` (`h5-derived/src/technical.rs:316`). Layer: day-local. Reader: Other, no private roles.
- **Measures:** Daily log returns on adjusted closes against SPY.
  - `beta_63` (cov/var of SPY, population moments) and `correlation_63` are computed on the joint returns present in
    the 63 return sessions ending at T. A joint return needs both closes on the session and the one before it.
    `returns_63` gives the count (`technical.rs:249-266`, `technical.rs:806-818`).
  - `correlation_1y` is FIELD-DEP01's SPY-pair Pearson correlation (D-087).
  - `beta_1y` is that correlation × σ_asset/σ_SPY over the pair's sessions, with `one_year_sessions` as the count
    (`technical.rs:819-860`).
- **Standard:** beta = cov/var is the standard OLS beta (from memory). The one-year correlation is Vyreon's choice of
  source (D-087).
- **Inputs:** the asset's and SPY's archived daily bars, and FIELD-DEP01's SPY pairs (coordinates and common masks,
  `local.rs:288-300`, `vyreon-cli/src/derive/mod.rs:1140-1174`). Graph parents VS-P01, FIELD-DEP01
  (`vyreon-graph :185`).
- **Qualifiers and observations:** BELOW_75_COMPLETE on `beta_63` and `correlation_63` under 48 of 63 returns, and on
  `beta_1y` and `correlation_1y` under 188 of 250 sessions (`technical.rs:815-817`, `technical.rs:856-858`).
  BREAK_IN_SERIES on a restart session.
- **Undefined on the day:**
  - ZERO_BENCHMARK_VARIANCE when SPY's returns do not vary.
  - DEGENERATE_INPUT when the asset's returns do not vary (correlation; one-year beta too).
  - INSUFFICIENT_PRICE_HISTORY under 2 joint returns.
  - INSUFFICIENT_COMMON_SUPPORT for SPY's own pair under 2 sessions, or a DEP01 pair INCOMPATIBLE_COMMON_SUPPORT
    (`mod.rs:1165`, `mod.rs:1172`).

  Sources: `technical.rs:257-266`, `technical.rs:838-853`. These are exact tests (`!(v > 0.0)`), none through
  `domain`.
- **Absent:** BENCHMARK_UNAVAILABLE (no SPY bars). FIELD_DEPENDENCE_ABSENT (no FIELD-DEP01 pair).
  FIELD_PAIR_NOT_SUPPORTED (DEP01's pair withheld for another reason). RETURNS_DIFFER_FROM_FIELD_SUPPORT (the asset's
  return is missing on a pair session). ENGINE_FAULT or DEPENDENCY_WITHHELD for a cut or faulted history
  (`technical.rs:497-561`).
- **Not applicable:** none.
- **Retired here:** the exactly-64-joint-closes rule and its 20-return floor, retired by D-577 (4.9.6). FIELD-DEP01's
  188-session floor on the one-year pair, retired by D-572.
- **Remaining withholdings without a ground:** none found. The one-year figures inherit FIELD-DEP01's own withholdings
  through FIELD_PAIR_NOT_SUPPORTED (`mod.rs:1166`). Their grounds are FIELD-DEP01's.
- **State:** BUILT on eng-int2, NOT VERIFIED ON A REAL DAY. Changed by D-572 (`@2.1.0`) and D-577 (4.9.6, `@2.2.0`).
  The old map has `@2.0.0`.
- **Disagreements:** none found.

### DLM-EVENT-WINDOW: next expected earnings date and the straddle-priced move to it
- **Method:** `DLM-EVENT-WINDOW@2.6.0` (`h5-derived/src/lib.rs:1259`). Layer: day-local. Reader: Other, no private roles.
  It covers the 17 companies.
- **Measures:**
  - The provider's next expected earnings date on or after T, unless an earnings-flagged 8-K or 6-K known by T's close
    confirms it already happened. Confirmation means the earliest flagged filing accepted from 7 days before to 3 days
    after the expected date (D-073, `lib.rs:2220-2237`).
  - Its timing (BETWEEN_SESSIONS, DURING_SESSION or TIME_UNKNOWN), the first reaction session,
    `calendar_days_until` (calendar days to the expected date) and `sessions_until_reaction`.
  - The first listed expiry on or after the first reaction session.
  - The same straddle leg as DLM-EXPECTED-MOVE at that expiry: cost, move, half-spread, source, band, and the surface
    and nearest-strike observations (`lib.rs:1166-1260`).
- **Standard:** Vyreon's own convention (D-073, D-305, D-577 4.0.8). Calendar days to the date and the reaction in
  sessions (D-110 3, converged in the suite by D-582). The straddle standards are as for DLM-EXPECTED-MOVE.
- **Stated (D-582):** `calendar_days_until` counts calendar days to the expected announcement date, and the reaction
  session is counted in sessions. Code confirmed (`lib.rs:1195-1196`, `lib.rs:1205`).
- **Inputs:** T's CDD-EVENTS01 body (expected date, expected instant, forecast capture time, the release ledger of the
  issuer's regime: the 8-K for a domestic filer, the 6-K for a 20-F filer; `local.rs:148-200`), the chain, the
  VS-P01 close and the surface file. Graph parents VS-O02, VS-O06, VS-IVS01, VS-P01, CDD-EVENTS01, DLM-IV30
  (`vyreon-graph :189`).
- **Qualifiers and observations:** UPPER_BOUND or LOWER_BOUND on the event straddle cost and move, as in
  DLM-EXPECTED-MOVE. OBSERVATION: `event_expiry_surface_straddle_cost` and `event_expiry_nearest_strike_distance`
  (`lib.rs:1230-1232`). D-578 U14: a CDD-EVENTS01 instant published as a bound (LOWER_BOUND) is not read as an
  instant (`local.rs:164-166`), so a date-only expected instant reads as TIME_UNKNOWN.
- **Undefined on the day:** ZERO_STRADDLE_COST, as in DLM-EXPECTED-MOVE. RELEASE_TIME_UNKNOWN on
  `first_reaction_session`, `sessions_until_reaction`, and on the event move when the two sides of the close give
  different first expiries (`lib.rs:1199-1215`). The side of the close is not established, so that is not
  arithmetic; it is an unknown input.
- **Absent:**
  - MISSING_REQUIRED_INPUT, detail NO_FORECAST_ROW_ON_OR_AFTER_T, on `earnings_date` (D-578 U13, `lib.rs:1245`).
  - DEPENDENCY_WITHHELD with CDD-EVENTS01's cause when the date could not be established (`lib.rs:1243`,
    `lib.rs:2202-2217`).
  - NO_EXPIRY_AFTER_EVENT (`lib.rs:1216`) and NO_QUOTED_STRADDLE_NEAR_SPOT.
  - MISSING_REQUIRED_INPUT on `earnings_date_forecast_captured_at` (`lib.rs:1253`).
  - A chain cause withholds the `event_expiry*` roles; a spot or surface cause withholds the eight priced roles
    (`lib.rs:1266-1293`, `local.rs:432-443`).
- **Not applicable:** `event_expiry_nearest_strike_distance` is NOT_APPLICABLE (NOT_READ_AT_THE_NEAREST_STRIKE), a
  conditional observation derived from the day's own data, as in DLM-EXPECTED-MOVE.
- **Retired here:**
  - WIDE_STRADDLE_QUOTE, QUOTED_STRADDLE_OUTSIDE_QUOTE_BAND, the surface substitute and the 2% cut, retired by D-578 U2.
  - The NO_UPCOMING_EARNINGS_DATE label, replaced by D-578 U13.
  - TIME_UNKNOWN_ASSUMED_AFTER_CLOSE, retired by D-577 4.0.8.
- **Remaining withholdings without a ground:** `earnings_date` is stated MISSING_REQUIRED_INPUT
  NO_FORECAST_ROW_ON_OR_AFTER_T whenever no window forms (`lib.rs:1176-1178`, `lib.rs:1245`). That also covers two
  cases where a forecast row on or after T exists:
  - a release filing already confirms the announcement (`lib.rs:1177`);
  - the expected date with no time of day is not a session of the calendar, for example a weekend date
    (`lib.rs:1178`, `lib.rs:2273`).

  Both are mislabelled as an absent input. The first is a known state (the event has passed), not an absence. In that
  case the record also emits no other event role.
- **State:** BUILT on eng-int2, NOT VERIFIED ON A REAL DAY. Changed by D-577 4.0.8 (`@2.5.0`) and D-578 U2
  (`@2.6.0`), U13 (reason) and U14 (bounds not read). The old map has `@2.4.0`.
- **Disagreements:**
  - The old map (2.13 item 18) gives NO_UPCOMING_EARNINGS_DATE for "no expected date at or after T, or an 8-K by T's
    close already confirms it". The code uses MISSING_REQUIRED_INPUT/NO_FORECAST_ROW_ON_OR_AFTER_T for both, and D-578
    U13's text says only "without a forecast row on or after T". The confirmed case is not covered by U13's own words.
  - The release history array is read through `parse_rfc3339` (`local.rs:191-197`). Whether a date-only release cell,
    which D-578 U14 says is "kept in the history array in the provider's date-only form", is read at all is not
    established.

## 6. Derived, history layer (12)

Every location is on `origin/eng-int2`, read through git objects only; paths are relative to `crates/`. The group is
confirmed: `vyreon-sensors/src/lib.rs:272-301` has 30 derived rows, `DAY_LOCAL` (`:21-26`) names 18, and the 12 left are
these. DLM-IV30 and DLM-IV-TERM are history-layer sensors in fact. They are not in `DAY_LOCAL`, the ordered pass computes
them with the IV group (`vyreon-cli/src/derive/ordered.rs:268-275`, `:319-321`), and DLM-IV-TERM reads its own 5-session
history (`vyreon-graph/src/lib.rs:179`). DLM-IV30 reads no history of its own (`graph :173`, history `[]`), but
DLM-IV-CONTEXT and DLM-IV-CRUSH read its published history, so it is computed in the same pass.

Shared facts (stated once here, each cited in the entries):
- All 12 rows have `Reader::Other` and no private roles (`vyreon-sensors/src/lib.rs:273-301`). They are projected by role
  visibility: EXPORT (reader), SUPPORT, PERSIST (record arrays, never served), OBSERVATION, and EXPORT_QUALIFICATION.
- All 12 are built by the ordered pass (`vyreon-cli/src/derive/ordered.rs:206-446`) from the database alone, in one
  read-only snapshot (`:45`), with `HISTORY_DERIVED_PROFILE`. `derive_day` (`vyreon-cli/src/derive/mod.rs:1498-1530`)
  states the same labels.
- **An error in any one record faults all 12 records of the object.** `compute(None)` failing triggers
  `compute(Some(error))`, which withholds every record of the object `ENGINE_FAULT`, with the error in `reason_detail`
  (`ordered.rs:423-440`, `:226-233`).
- **Every NUMBER role goes through `h5-derived/src/lib.rs:243-254` (`number`).** A non-finite value becomes WITHHELD
  `NUMERICAL_DOMAIN` with detail `NON_FINITE_RESULT:<role>` (via `h1_numerics::domain::publish`), and -0 is written as +0.
  Several science functions also run their own `is_finite` tests first and withhold `NUMERICAL_DOMAIN` with no detail
  (`h5-derived/src/science.rs:53-57`, `:335`, `:444-448`, `:300-304`, `:427`).
- **Malformed qualifier lists fault the slot.** `checked_qualifiers` (`h5-derived/src/lib.rs:1703-1714`, called at
  `ordered.rs:236`) makes a record with a malformed list that slot's `ENGINE_FAULT`.
- **D-273 version split.** A history session whose lineage carries another science or method label is `OtherMethod`. A
  statistic undefined on today's version but defined with the other version's sessions is withheld
  `HISTORY_OF_ANOTHER_METHOD_VERSION` (`h5-derived/src/versions.rs:19`, `science.rs:176-178`, `:284-287`,
  `unusual.rs:462-476`). Census class: other instrument.
- **Level percentile (DLM-LEVEL-HISTORY@4.0.0, `science.rs:154-203`).**
  - The value is (below + ½·equal)/n over the eligible priors of the W = 126 or 252 sessions before T (`h5-derived/src/lib.rs:50`).
  - Ties are judged at a relative 1e-12 (`h1_numerics::tied`).
  - The minimum is 1 eligible prior (`science.rs:124`). With none the reason is `INSUFFICIENT_LEVEL_HISTORY` (`:160`).
  - Members are the window less its BEFORE_SERIES positions (`:174`). BELOW_75_COMPLETE goes on a supported value when
    n < ceil(0.75·members) (`:133-140`).
  - `coverage` is COMPLETE or PARTIAL. `flat_reference` is recorded as text (`:196-198`) and decides nothing.
- **The BEFORE_SERIES positions:**
  - a session before the store's first published day;
  - a published session before the object's first listed one (`unlisted`, `h5-derived/src/lib.rs:146-153`; a later
    unlisted session is `NOT_LISTED`);
  - for option readings, a session before the option series (`before_option_series`, `:164-171`);
  - for contract counts, a session before the last unbridged OCC ex-date (`:611`).
- **The 75% boundary's standard:** 40 CFR Part 50 Appendix K §2.3(a) and Appendix T §3.1(b), as D-572 cites them
  ("cited from D-404's reading, not re-read").

### DLM-PCR-OI: put/call ratio of reported open interest, with its own-history percentiles
- **Method:** `DLM-PCR-OI@1.0.0+DLM-LEVEL-HISTORY@4.0.0` (`vyreon-cli/src/derive/ordered.rs:256`). Layer: history. Reader:
  Reader::Other, no private roles.
- **Measures:**
  - `ratio` is VS-O02's put share ÷ call share: the put/call ratio of reported open interest, dimensionless
    (`h5-derived/src/lib.rs:129-137`, `science.rs:39-67`).
  - `level_percentile_126` and `level_percentile_252` place T's ratio among the ratios recomputed from the published VS-O02
    bodies of the prior 126 and 252 sessions (`lib.rs:342-384`). The history is the base parents', not DLM-PCR-OI's own
    publications.
  - The record also carries the put and call shares, VS-O02's eligible, missing, invalid and explicit-zero counts, and a
    `coverage_qualifiers` text (`:385-440`).
  - Open interest is a start-of-day count, so `economic_as_of` = T−1 (`:430-436`).
- **Standard:** the put/call ratio is a market convention (Cboe publishes put/call ratios; from memory, not re-read). The
  open-interest basis and the ties-half percentile (D-088) are Vyreon's own convention.
- **Inputs:** T's VS-O02 (Intrinio option EOD open interest under the closing-snapshot overlay, base map, not re-traced
  here). History: VS-O02 for 252 sessions (`vyreon-graph/src/lib.rs:157`).
- **Qualifiers and observations:**
  - BELOW_75_COMPLETE on each percentile (`lib.rs:347`, `:351`).
  - The `coverage_qualifiers` role (EXPORT_QUALIFICATION, text) says PARTIAL_REPORTED_SUBSET when missing_count or
    invalid_count > 0 (`:408-413`). This is a text code, not a D-570 qualifier.
  - No OBSERVATION role.
- **Undefined on the day:**
  - `ZERO_CALL_DENOMINATOR` from an exact-zero test of the call share. Detail `ZERO_TOTAL_WEIGHT` when the parent states
    `ZERO_ELIGIBLE_OI_MASS` or `ZERO_DENOMINATOR` (`science.rs:49-51`, `:59-62`). Not through `domain`.
  - `NUMERICAL_DOMAIN` from its own finite test (`:53-57`) and from `number`.
  - `INSUFFICIENT_LEVEL_HISTORY` when the window has no eligible prior (`science.rs:160`).
- **Absent:**
  - `DEPENDENCY_WITHHELD`, with the parent's reason in `reason_detail` (`science.rs:63`, `:183-189`; `lib.rs:445-450`).
  - `PARENT_COUNT_WITHHELD` for a withheld parent count (`lib.rs:259`).
  - `coverage_qualifiers` withheld `DEPENDENCY_WITHHELD` when a parent count needed to decide it is unreadable (`:437-440`).
  - `ENGINE_FAULT` for the object (shared).
- **Not applicable:** none.
- **Retired here:** D-404's 75% floor as a withholding (D-572 4.7.1). Sessions before the series no longer count as
  members (D-572 4.7.2).
- **Remaining withholdings without a ground:** none found.
- **State:** BUILT on eng-int2, NOT VERIFIED ON A REAL DAY (the canary). Changed by D-572 (`+DLM-LEVEL-HISTORY@4.0.0`; was
  @3.0.0).
- **Disagreements:**
  - The old map (`docs/SENSORS.md` §2.14 item 1) gives `+DLM-LEVEL-HISTORY@3.0.0` and `ordered.rs:243`. The code has @4.0.0
    at `ordered.rs:256`.
  - Closed on eng-rel2: `ParentRole` reads the parent's qualifiers (D-584 (2); `h5-derived/src/lib.rs:61-95` (rel2)).
    The put/call shares are copies with no parent qualifier today, and the ratio does not use VS-O02's total, so no
    value here changes.

### DLM-PCR-VOLUME: put/call ratio of reported session volume, with its own-history percentiles
- **Method:** `DLM-PCR-VOLUME@1.2.0+DLM-LEVEL-HISTORY@4.0.0` (`ordered.rs:258`). Layer: history. Reader: Reader::Other, no
  private roles.
- **Measures:**
  - `ratio` is VS-O06's `reported_subset.put_share ÷ reported_subset.call_share`: the put/call ratio of the session's
    reported option volume (`h5-derived/src/lib.rs:117-125`, `:129-137`).
  - `level_percentile_126` and `level_percentile_252` are computed against the ratios recomputed from the prior sessions'
    VS-O06 bodies.
  - `volume_total` is in contracts traded (EXPORT). VS-O06's delivered, reported, unreported, invalid and explicit-zero
    counts are SUPPORT roles (`:418-428`). `economic_as_of` = T (`:430-433`).
- **Standard:** the volume put/call ratio is Cboe's published convention (equity and index put/call ratios; from memory,
  not re-read). The percentiles are Vyreon's own convention (D-088, D-572).
- **Inputs:** T's VS-O06 (reported option volume). History: VS-O06 for 252 sessions (`vyreon-graph/src/lib.rs:158`).
- **Qualifiers and observations:**
  - THIN_INPUT on `ratio` and on each supported percentile when the session volume is below `PCR_MIN_CONTRACTS` = 100
    (`h5-derived/src/lib.rs:338-350`, `:209-211`, `:2017`).
  - BELOW_75_COMPLETE on the percentiles.
  - The `coverage_qualifiers` text may say LOW_VOLUME_UNDER_100_CONTRACTS, VOLUME_COVERAGE_CLASSIFICATION_UNRESOLVED
    (unreported_count > 0) or PARTIAL_REPORTED_SUBSET (invalid_count > 0) (`:418-424`).
  - A thin day stays in the history as an eligible position (`:202-204`).
  - `volume_total` carries VS-O06's LOWER_BOUND (a copy keeps its parent's qualifiers, D-584 (2)); no real LOWER_BOUND
    total is frozen: untested.
  - No OBSERVATION role.
- **Undefined on the day:** as DLM-PCR-OI (`ZERO_CALL_DENOMINATOR`, `NUMERICAL_DOMAIN`, `INSUFFICIENT_LEVEL_HISTORY`).
- **Absent:** `DEPENDENCY_WITHHELD`, `PARENT_COUNT_WITHHELD`, `ENGINE_FAULT`, as DLM-PCR-OI.
- **Not applicable:** none.
- **Retired here:**
  - `LOW_VOLUME_UNDER_100_CONTRACTS` as a withholding of the percentiles, and the exclusion of thin days from the history
    (D-578 U5; audit 3 and D-077's exclusion). It is now a THIN_INPUT label.
  - The 75% floor (D-572).
- **Remaining withholdings without a ground:** none in the record itself. However, `reader_scalars_with_units`
  (`h5-derived/src/lib.rs:1980-1983`, "D-073: a put/call volume split on fewer than 100 contracts is not scored") still
  drops every DLM-PCR-VOLUME scalar of a day with `volume_total` < 100. As a result:
  - the reader index (`headline_scalars`, `:2001`, used by `vyreon-cli/src/bundle.rs:114`) carries no ratio that day;
  - DLM-UNUSUALNESS states no z for it;
  - that session is absent from later unusualness histories.

  This is a fixed threshold the U5 fix did not reach (FIXES U5's site list omits it). See DLM-UNUSUALNESS.
- **State:** BUILT on eng-rel2, NOT VERIFIED ON A REAL DAY. Changed by D-572 (LEVEL-HISTORY@4.0.0), D-578 U5 (@1.2.0) and D-584 (2) (`volume_total`'s qualifier; label rides).
- **Disagreements:**
  - The old map (§2.14 item 2) says the percentiles are withheld under 100 contracts and gives the label `@1.1.0`; the code
    publishes them with THIN_INPUT at `@1.2.0`.
  - The U5 retirement (D-578) is incomplete for the scoring and index path (`lib.rs:1982`), as above.
  - Closed on eng-rel2: `volume_total` carries VS-O06's LOWER_BOUND (D-584 (2)).

### DLM-PCR-HISTORY: one-session change and 5/10/30-session means of the two put/call ratios
- **Method:** `DLM-PCR-HISTORY@1.5.0` (`ordered.rs:261`). Layer: history. Reader: Reader::Other, no private roles.
- **Measures:** for each basis (`volume`, then `oi`), from the ratios recomputed from VS-O06 and VS-O02 over the 30
  sessions ending at T (`h5-derived/src/lib.rs:453-496`):
  - `change_1` = r(T) − r(T−1);
  - `sma_5`, `sma_10`, `sma_30` are the simple means of the eligible ratios in the 5, 10 and 30 sessions ending at T,
    using a scaled binary64 reduction (`science.rs:231-255`, `:289-305`).

  Each mean states its eligible, expected and minimum counts, `temporal_support`, its window dates and a PERSIST list of the
  excluded sessions. Units: dimensionless.
- **Standard:** a simple moving average (a market convention; from memory). Its form here is Vyreon's own convention
  (D-572; reference spec `02_PCR_HISTORY.md` v1.1.0, cited in `science.rs:3-4`).
- **Stated (D-582, a converged reference reading, not a STATED one):** "the trailing mean ending at T needs T's own ratio
  (CURRENT_RATIO_WITHHELD); its earlier positions may be absent, counted and labelled (D-110 4, D-572's settlement)." The
  code agrees: `science.rs:245-249` withholds the mean without an eligible position at T. Earlier positions only need one
  eligible value (`:250`), and BELOW_75_COMPLETE goes by members (`:222-224`).
- **Inputs:** T's VS-O02 and VS-O06. History: 252 sessions of each per the graph (`vyreon-graph/src/lib.rs:159`). The code
  reads 30 (`lib.rs:458`).
- **Qualifiers and observations:** BELOW_75_COMPLETE on each supported mean (`lib.rs:474`). Thin volume days are eligible
  (`:202-204`). No OBSERVATION role.
- **Undefined on the day:**
  - `NUMERICAL_DOMAIN` from own finite tests (`science.rs:444-448`, `:300-304`).
  - `INSUFFICIENT_WINDOW_SUPPORT` when no position in the window is eligible (`:284-287`).
  - A ratio undefined on T (`ZERO_CALL_DENOMINATOR`) surfaces as `CURRENT_RATIO_WITHHELD`.
- **Absent:**
  - `CURRENT_RATIO_WITHHELD` when T's ratio is not eligible (`science.rs:247`, `:455`); the detail names an engine-fault
    chain when there is one (`lib.rs:460-466`).
  - `PREVIOUS_RATIO_UNAVAILABLE` when T−1 is not eligible (`science.rs:453-454`).
  - `HISTORY_OF_ANOTHER_METHOD_VERSION` (`:451`, `:284-287`).
  - `ENGINE_FAULT` (shared).
- **Not applicable:** none.
- **Retired here:**
  - The 75% floors for the means (4 of 5, 8 of 10, 23 of 30) became the BELOW_75_COMPLETE label (D-572 4.7.1).
  - Thin volume days are no longer excluded from the history (D-578 U5).
- **Remaining withholdings without a ground:** none found.
- **State:** BUILT on eng-int2, NOT VERIFIED ON A REAL DAY. Changed by D-572 (@1.4.0) and D-578 U5 (@1.5.0). D-582 changed
  no engine value (a reference-suite convergence).
- **Disagreements:**
  - The old map (§2.14 item 3) states `@1.3.0`, floors of 4/8/23, and that a thin-volume session never enters history.
    All three are retired in code.
  - The brief ascribes @1.5.0 to D-582. The code comment (`lib.rs:452`) and D-578 ascribe it to D-572 and D-578 U5, and
    D-582 lists only a suite convergence.
  - The graph's declared history depth (252) is wider than what the code reads (30). This is harmless for recomputation and
    noted only for traceability.

### DLM-OI-CHANGE: one-session open-interest change, split into persistent, expired and newly listed expiries
- **Method:** `DLM-OI-CHANGE@2.4.0` (`ordered.rs:263`). Layer: history. Reader: Reader::Other, no private roles.
- **Measures:** in reported open interest (standard-equivalent contracts), using VS-O04's native-expiry totals and VS-O02's
  reported total on T−1 and T (`h5-derived/src/lib.rs:516-600`, `science.rs:364-430`):
  - `raw_change_1` = total(T) − total(T−1);
  - `persistent_change_1` is the change over expiries on or after T that are listed on T−1;
  - `persistent_relative_change_1` = current/prior − 1 over those expiries;
  - `expired_oi_1` is T−1's open interest in expiries before T;
  - `new_listing_oi_1` is T's open interest in expiries absent on T−1.

  Supporting counts are SUPPORT roles. `economic_as_of` = T−1 and `prior_economic_as_of` = T−2 (start-of-day counts). After
  a whole n-for-1 split on T−1 that T's VS-O02 history crosses, T−1's totals are multiplied by n (`lib.rs:564-570`).
- **Standard:** OCC open interest is a start-of-day count (market structure, from memory, as D-581 records). A whole split
  makes each contract n contracts (OCC By-Laws Art. VI §11A(d)(i), cited at `h5-derived/src/basis.rs:73`). The
  decomposition by expiry is Vyreon's own convention (D-077, D-170, D-575, D-581).
- **Inputs:** VS-O02 and VS-O04 on T and on T−1. Each session's OCC-adjustment evidence comes from its published
  VS-O04/VS-OIJ01 (`ordered.rs:166-167`, `h5-derived/src/basis.rs:100-146`). Graph parents: O02, O04, OIJ01, each with
  1 session of history (`vyreon-graph/src/lib.rs:162`).
- **Qualifiers and observations:**
  - OBSERVATION `contract_basis_evidence.t` and `contract_basis_evidence.t_minus_1`, each NONE, EX_DATE or UNKNOWN
    (`lib.rs:596-597`, `basis.rs:37-43`).
  - `raw_change_1` (T's VS-O02 total less T−1's) takes its bound from the totals' LOWER_BOUND by interval arithmetic: T's
    alone LOWER_BOUND, T−1's alone UPPER_BOUND, both PARTIAL_SAMPLE (`raw_bound`, `h5-derived/src/lib.rs:642` (rel2);
    D-584 (2)). No real LOWER_BOUND total is frozen: untested. No other qualifier.
- **Undefined on the day:**
  - `ZERO_PRIOR_OI_DENOMINATOR` on `persistent_relative_change_1`, from an exact-zero test (`science.rs:423-424`).
  - `NUMERICAL_DOMAIN` from its own test (`:427`) and from `number`.
- **Absent:**
  - `PRIOR_SESSION_NOT_PUBLISHED`: T−1's O02 or O04 is not in the store (`lib.rs:588`).
  - `DEPENDENCY_WITHHELD`: a parent total is not SUPPORTED, `eligible_count` is 0 (detail `NO_ELIGIBLE_REPORTED_OI`), or
    O04's expiry totals are withheld (`:542-559`).
  - `ENGINE_FAULT` when no basis evidence was read (`:537`), or for the object (shared). A reconciliation failure in
    `science::oi_change` (`science.rs:381-389`: expiry totals vs reported totals beyond 1e-9 relative, a duplicated or
    pre-T expiry) is an Err, so all 12 of the object's records go `ENGINE_FAULT` (`ordered.rs:423-440`).
- **Not applicable:** none by an outside fact. `PRIOR_SESSION_NOT_LISTED` (`lib.rs:529`) applies on the listing day, when
  T−1's base revision has no slot for the object (D-164/D-422 membership; census row 160 classes it OUTSIDE-COUNT by the
  listing table). The engine reads it from the store's slot set, not from a dated listing table.
- **Other instrument:**
  - `CORPORATE_ACTION_EX_DATE`: T−1 is an ex-date its own record states, and T's history does not cross it as a whole split
    (`lib.rs:535`).
  - `HISTORY_OF_ANOTHER_METHOD_VERSION`: VS-O02 or VS-O04 carries another label on T−1 (`:539`).
- **Retired here:**
  - `CORPORATE_ACTION_UNKNOWN` (D-575 4.1.2: computed, the evidence recorded as an observation).
  - `CORPORATE_ACTION_EX_DATE` for an ex-date on T (compared as measured, both counts on T−1's basis) and for a whole split
    on T−1 (carried ×n). Both by D-581 amended (2026-11-30).
- **Remaining withholdings without a ground:**
  - (1) `CORPORATE_ACTION_EX_DATE` on a T−1 **strike reduction** (`lib.rs:535`). D-581 states that each contract stays one
    contract (factor 1, OCC Rule 2803, from memory), so the counts are on one unit. The derive is not given that factor:
    "decided, not built" (D-581 amended).
  - (2) HYPOTHESIS, no real case established: `DEPENDENCY_WITHHELD`/`NO_ELIGIBLE_REPORTED_OI` when a total is SUPPORTED but
    `eligible_count` is 0 (`lib.rs:544-546`). An empty book's total of 0 would make the change defined.
- **State:** BUILT on eng-rel2, NOT VERIFIED ON A REAL DAY. Changed by D-575 (4.1.2, @2.3.0), D-581 amended (@2.4.0) and D-584 (2) (`raw_change_1`'s bound; label rides).
- **Disagreements:**
  - The old map (§2.14 item 4) states `@2.2.0` and both CORPORATE_ACTION reasons on T−1 or T. The code has @2.4.0, no
    UNKNOWN, and EX_DATE on T−1 only.
  - The brief summarises D-581 as "CORPORATE_ACTION_EX_DATE withholding retired". In code it is retired for T and for a
    whole split on T−1, and kept for any other T−1 ex-date (`lib.rs:535`; the comment at `:530-534` agrees).
  - D-575's second-pass amendment says the OI change "across an ex-date endpoint keeps CORPORATE_ACTION_EX_DATE". D-581
    amended later narrowed that, and the code follows D-581.

### DLM-OPTIONS-VOLUME: total option volume against its own history, and turnover
- **Method:** `DLM-OPTIONS-VOLUME@1.5.0+DLM-LEVEL-HISTORY@4.0.0` (`ordered.rs:265`). Layer: history. Reader: Reader::Other,
  no private roles.
- **Measures:** from VS-O06 (`h5-derived/src/lib.rs:637-691`):
  - `volume_total` is the session's reported option volume, in contracts traded;
  - `prior_21_mean` is the mean of the eligible volumes of the 21 prior sessions;
  - `relative_to_prior_21_mean` = volume_total ÷ prior_21_mean;
  - `level_percentile_126` and `level_percentile_252` are computed against the prior volumes;
  - `turnover` = volume_total ÷ VS-O06's `start_of_day_open_interest_contracts` (whole contracts, D-390).

  Prior volumes before a whole split that T's history crosses are multiplied by n (`:644-649`, `basis.rs:150-152`).
  Sessions before the last other ex-date are BEFORE_SERIES (`lib.rs:611-613`).
- **Standard:** relative volume and volume/open-interest turnover are market conventions (from memory). Vyreon's own
  convention (D-049, D-390, D-572, D-575).
- **Inputs:** T's VS-O06. History: VS-O06 volumes and the contract-basis evidence. Graph parents: O02, O04, O06, OIJ01, with
  252 sessions (`vyreon-graph/src/lib.rs:163`).
- **Qualifiers and observations:** BELOW_75_COMPLETE on `prior_21_mean`, on the ratio (the operand's label, `lib.rs:652-656`)
  and on the percentiles (`:670`). `volume_total` carries VS-O06's LOWER_BOUND (a copy, D-584 (2); untested: no real
  LOWER_BOUND total frozen). `relative_to_prior_21_mean` and `turnover` carry no operand qualifier: D-584 (2) leaves
  computed readings of a qualified operand to the coordinator. No OBSERVATION role.
- **Undefined on the day:**
  - `ZERO_REFERENCE_MEAN` (exact-zero denominator, `lib.rs:654`, `science.rs:331-332`).
  - `ZERO_OPEN_INTEREST` on turnover (`lib.rs:684`).
  - `INSUFFICIENT_WINDOW_SUPPORT` when no eligible prior (`science.rs:267-268`).
  - `INSUFFICIENT_LEVEL_HISTORY`.
  - `NUMERICAL_DOMAIN`.
- **Absent:**
  - `DEPENDENCY_WITHHELD` (volume or open interest withheld by the parent, `lib.rs:445-450`).
  - `OPEN_INTEREST_CONTRACTS_NOT_STATED` when a VS-O06 body predates D-390's role (`:680-683`).
  - `HISTORY_OF_ANOTHER_METHOD_VERSION`.
  - `ENGINE_FAULT`.
- **Not applicable:** none.
- **Retired here:**
  - The 16-of-21 and 75% floors (D-572).
  - The restart at a whole split, which the counts now cross by the factor (D-575 4.10.3, second pass).
- **Remaining withholdings without a ground:** none found. A contract-basis restart at an ex-date that is not a crossed
  whole split stays BEFORE_SERIES (D-572 "left as it is"; census reads it as ABSENT).
- **State:** BUILT on eng-rel2, NOT VERIFIED ON A REAL DAY. Changed by D-572 (LEVEL-HISTORY@4.0.0), D-575 (@1.5.0) and D-584 (2) (`volume_total`'s qualifier; label rides).
- **Disagreements:**
  - The old map (§2.14 item 5) states `@1.4.0+...@3.0.0` and "prior mean needs 16 of 21". Both are retired.
  - D-575's "Not built (decided)" line ("DLM-OPTIONS-VOLUME ... still restart at a whole split") is superseded by its own
    second-pass amendment. The code crosses (`lib.rs:644-649`).
  - Closed on eng-rel2 for `volume_total` (D-584 (2)); the relative and the turnover carry no operand qualifier (open, D-584 (2)).

### DLM-HV-CONTEXT: 21-session realized volatility and its own-history percentiles
- **Method:** `DLM-HV-CONTEXT@1.0.0+DLM-LEVEL-HISTORY@4.0.0` (`ordered.rs:267`). Layer: history. Reader: Reader::Other, no
  private roles.
- **Measures:**
  - `realized_volatility_21` is VS-P03's `CC.W21`: close-to-close realized volatility over 21 sessions, annualized with 252
    (unit `annualized_sqrt_log_return`; the estimator text is at `h5-derived/src/lib.rs:821`).
  - `level_percentile_126` and `level_percentile_252` are computed against the prior sessions' `CC.W21`
    (`:800-826`, positions `:780-796`).
  - Price series, so no option-series rule applies.
- **Standard:** the close-to-close historical-volatility estimator (Hull, *Options, Futures, and Other Derivatives*, the
  chapter on estimating volatility from historical data; from memory, not re-read). The percentile is Vyreon's own
  convention (D-051, D-088, D-572).
- **Inputs:** T's VS-P03 (Intrinio daily prices, base). History: VS-P03 for 252 sessions (`vyreon-graph/src/lib.rs:165`).
- **Qualifiers and observations:** BELOW_75_COMPLETE on the percentiles (`lib.rs:812`). VS-P03's `CC.W21` carries no
  qualifier on eng-int2 (no qualifier code found in `h3-p03/src`). No OBSERVATION role.
- **Undefined on the day:** `INSUFFICIENT_LEVEL_HISTORY`; `NUMERICAL_DOMAIN` (via `number`).
- **Absent:** `DEPENDENCY_WITHHELD` (P03 withheld); `HISTORY_OF_ANOTHER_METHOD_VERSION`; `ENGINE_FAULT`. A VS-P03 body
  without `CC.W21` is an Err, so the object faults (`lib.rs:794`).
- **Not applicable:** none.
- **Retired here:** the 75% floor (D-572).
- **Remaining withholdings without a ground:** none found.
- **State:** BUILT on eng-int2, NOT VERIFIED ON A REAL DAY. Changed by D-572 (LEVEL-HISTORY@4.0.0; own label @1.0.0
  unchanged since D-051, SD-09).
- **Disagreements:** the old map (§2.14 item 6) gives `+DLM-LEVEL-HISTORY@3.0.0`; the code has @4.0.0.

### DLM-IV30: 30-day at-the-money implied volatility from Vyreon's American surface
- **Method:** `DLM-IV30@2.2.0` (`h5-derived/src/lib.rs:1068` (rel2), emitted at `ordered.rs:319-321`). Layer: history, computed in
  the ordered pass. It reads no history of its own; its history is read by IV-CONTEXT and IV-CRUSH. Reader: Reader::Other,
  no private roles.
- **Measures:** `iv30` is VS-IVS01's `iv30`, copied: the at-the-money volatility read at 30 calendar days in total
  variance from the day's American surface, in annual decimal volatility. `iv30.standard_error` is VS-IVS01's, a SUPPORT
  role. The definition text is at `lib.rs:1045`.
- **Standard:** a constant-maturity at-the-money IV interpolated in total variance. The interpolation in variance follows
  the convention of Cboe's VIX methodology (from memory, not re-read). The surface and the American pricing are Vyreon's
  own convention (D-084, D-086; "Not VIX and not the provider's IV", `lib.rs:1045`).
- **Inputs:** T's VS-IVS01 (Intrinio option quotes in the closing snapshot, H.15 Treasury curve, dividends; base map, not
  re-traced). The graph lists VS-P01 as a parent (`vyreon-graph/src/lib.rs:173`) and the body names P01 among its parents
  (`ordered.rs:320`). The value does not read P01.
- **Qualifiers and observations:** `iv30` and its band copy VS-IVS01's qualifiers: THIN_INPUT where the 30-day read rests
  on a thin local fit (`h3-iv-surface/src/body.rs:76-79`, D-576; D-584 (2), `iv30_roles`, `surface_reading` (rel2)).
  Witness: UUP 2026-09-24, VS-IVS01 iv30 THIN_INPUT carried (`h5-derived/tests/d584_copied_qualifiers.rs`).
- **Undefined on the day:** `NUMERICAL_DOMAIN` via `number` only. The h3 parent writes directly: a non-finite value there
  fails the parent body under RFC 8785 (ENGINE FAULT), and a per-role UNDEFINED is owed (D-580).
- **Absent:** `DEPENDENCY_WITHHELD`, with VS-IVS01's reason (`lib.rs:1032-1040`), or with "VS-IVS01 role absent" when the
  role is missing. `ENGINE_FAULT`. If VS-IVS01 is missing the object faults (`:1031`).
- **Not applicable:** none.
- **Retired here:** none in the derived code. Upstream, D-576 4.4.4 publishes iv30 without a finite band (it was
  `NO_STANDARD_ERROR`), so DLM-IV30 publishes more days.
- **Remaining withholdings without a ground:** none found.
- **State:** BUILT on eng-rel2, NOT VERIFIED ON A REAL DAY. Changed by D-584 (2) (label `DLM-IV30@2.2.0`; the first build's
  `@2.1.0`): the parent's THIN_INPUT is carried; the value is unchanged. Its parent VS-IVS01 changed by D-576 and D-585 (1).
- **Disagreements:** none on eng-rel2 (eng-int2 dropped the parent's THIN_INPUT; D-584 (2) closed it).

### DLM-IV-CONTEXT: IV30's percentile and range rank in its own history
- **Method:** `DLM-IV-CONTEXT@2.0.0+DLM-LEVEL-HISTORY@4.0.0` (`h5-derived/src/lib.rs:1084`). Layer: history. Reader:
  Reader::Other, no private roles.
- **Measures:** for W = 126 and 252, against the DLM-IV30 values this profile published on the W prior sessions
  (`lib.rs:1050-1084`; history `vyreon-cli/src/derive/mod.rs:780-787`):
  - `level_percentile_W` is the share of the eligible prior IV30 below today's, ties counting half;
  - `rank_W` = (x − lo)/(hi − lo), where lo and hi are taken over the eligible priors and today.

  Dimensionless. The BEFORE_SERIES rules include the option series (`:1056-1060`).
- **Standard:** IV percentile and IV rank are retail-market conventions (a 52-week IV rank and percentile; from memory, not
  re-read). The 126 and 252-session windows and the ties-half rule are Vyreon's own convention (D-088, D-572).
- **Inputs:** T's VS-IVS01 `iv30` (through DLM-IV30). History: the history profile's DLM-IV30 for 252 sessions
  (`vyreon-graph/src/lib.rs:174`), version-filtered (`ordered.rs:271`).
- **Qualifiers and observations:** BELOW_75_COMPLETE on each percentile and on its rank (the operand's,
  `lib.rs:1065`, `:1076-1077`). No OBSERVATION role.
- **Undefined on the day:**
  - `INSUFFICIENT_LEVEL_HISTORY`.
  - `FLAT_LEVEL_RANGE` when hi == lo, an exact-equality own test (`lib.rs:1070`). It is not `domain`'s, so a range that
    differs only below resolution is not caught: no real case known.
  - `NUMERICAL_DOMAIN`.
- **Absent:** `DEPENDENCY_WITHHELD` (today's IV30 withheld, `lib.rs:1072-1073`, `science.rs:182-189`);
  `HISTORY_OF_ANOTHER_METHOD_VERSION`; `ENGINE_FAULT`.
- **Not applicable:** none.
- **Retired here:** the 75% floor (D-572).
- **Remaining withholdings without a ground:** none found.
- **State:** BUILT on eng-int2, NOT VERIFIED ON A REAL DAY. Changed by D-572 (LEVEL-HISTORY@4.0.0).
- **Disagreements:** the old map (§2.14 item 8) gives `@3.0.0`; the code has @4.0.0.

### DLM-IV-RV: implied minus realized volatility, and their ratio
- **Method:** `DLM-IV-RV@2.1.0` (`h5-derived/src/lib.rs:1146` (rel2)). Layer: history (computed in the ordered pass with the IV
  group; it reads no history). Reader: Reader::Other, no private roles.
- **Measures:**
  - `spread` = IV30 − VS-P03 `CC.W21`, in volatility points;
  - `ratio` = IV30 ÷ `CC.W21`, dimensionless;
  - both operands as SUPPORT roles (`lib.rs:1086-1106`).

  The definition text says "Priced versus recently observed; not a forecast".
- **Standard:** implied minus realized volatility is a market convention (a volatility-premium proxy; from memory). Vyreon's
  own convention (D-053).
- **Inputs:** T's VS-IVS01 `iv30` and T's VS-P03 `CC.W21`. Graph parents: IVS01, P01, P03 (`vyreon-graph/src/lib.rs:175`).
- **Qualifiers and observations:** the SUPPORT `iv30` and `rv21` roles copy their parents' qualifiers (VS-IVS01's
  THIN_INPUT; D-584 (2)). `spread` and `ratio` carry none: D-584 (2) leaves computed readings of a qualified operand to
  the coordinator.
- **Undefined on the day:**
  - `ZERO_RV_DENOMINATOR` on the ratio (exact-zero test, `lib.rs:1101`, `science.rs:331-332`).
  - `NUMERICAL_DOMAIN` (`science.rs:335`, `number`).
- **Absent:** `DEPENDENCY_WITHHELD` naming an engine-fault chain when there is one (`lib.rs:1089-1098`). `ENGINE_FAULT`. A
  missing P03 makes the object fault (`:1087`).
- **Not applicable:** none.
- **Retired here:** none.
- **Remaining withholdings without a ground:** none found.
- **State:** BUILT on eng-rel2, NOT VERIFIED ON A REAL DAY. Changed by D-584 (2) (label `DLM-IV-RV@2.1.0`; the first build's
  `@2.0.0`): the SUPPORT copies keep their parents' qualifiers; no value changes. The IV30 input changed upstream (D-576,
  D-585 (1)).
- **Disagreements:** `spread` and `ratio` do not carry the operand's THIN_INPUT (D-572 "a derived value carries its
  operand's"; D-584 (2) leaves it open).

### DLM-IV-TERM: at-the-money IV at 30, 60 and 90 days, the 90/30 ratio, and 5-session changes
- **Method:** `DLM-IV-TERM@2.1.0` (`h5-derived/src/lib.rs:1021`). Layer: history (it reads its own published tenors 5
  sessions back). Reader: Reader::Other, no private roles.
- **Measures:**
  - `iv_30`, `iv_60` and `iv_90` are VS-IVS01's `iv30`, `iv60` and `iv90`, each on the expiries that bracket it (D-576
    4.4.3).
  - `term_90_30` is VS-IVS01's ratio.
  - `change_5.iv_<τ>` = today's tenor value − the value DLM-IV-TERM published 5 sessions earlier, in volatility points.
  - `change_5.reference_session` is a date (`lib.rs:1108-1145`).
  - Every role is EXPORT. The 7, 14 and 180-day roles are gone.
- **Standard:** fixed-tenor at-the-money term structure, a market convention. A 90/30 ratio is akin to Cboe's VIX3M/VIX
  (from memory). Vyreon's own convention (D-066, D-086, D-576).
- **Inputs:** T's VS-IVS01. History: DLM-IV-TERM tenors for 5 sessions (`vyreon-graph/src/lib.rs:179`), version-filtered
  (`ordered.rs:272`; `vyreon-cli/src/derive/mod.rs:789-794`).
- **Qualifiers and observations:** the three tenors and `term_90_30` copy VS-IVS01's qualifiers (THIN_INPUT,
  `h3-iv-surface/src/body.rs:79-88`; D-584 (2)); the `change_5.*` roles carry none (D-584 (2) leaves computed readings
  open).
- **Undefined on the day:** `NUMERICAL_DOMAIN` (via `number`). The upstream h3 writer has the same RFC 8785 note as
  DLM-IV30.
- **Absent:**
  - `DEPENDENCY_WITHHELD` for a tenor VS-IVS01 withholds, and for that tenor's change (`lib.rs:1032-1040`, `:1130`).
  - `NO_PRIOR_SESSION_VALUE` when T−5 has no published value (`:1128`).
  - `PRIOR_VALUE_WITHHELD`, detail an engine-fault chain (`:1125`).
  - `NO_PRIOR_SESSION` when index < 5 (`:1139`).
  - `ENGINE_FAULT`.
- **Not applicable:** none.
- **Other instrument:** `HISTORY_OF_ANOTHER_METHOD_VERSION` when T−5's tenor is of another label (`lib.rs:1127`).
- **Retired here:**
  - `OUTSIDE_VALIDATED_SURFACE_WINDOW` on the private 7, 14 and 180-day roles; the roles were removed (D-578 U13).
  - Upstream, the 60 and 90-day readings no longer depend on the 30-day state (D-576 4.4.3).
- **Remaining withholdings without a ground:** none found. `validated` is constant `true` (`lib.rs:1115`, `:1132`), so the
  PERSIST branch is dead code.
- **State:** BUILT on eng-rel2, NOT VERIFIED ON A REAL DAY. Changed by D-576 and D-578 U13 (one bump to @2.1.0, per the
  D-578 integration note) and D-584 (2) (copies keep their parent's qualifiers; label rides).
- **Disagreements:** the old map (§2.14 item 10) states `@2.0.0` and the always-withheld 7/14/180 tenors. Both are gone in
  code.

### DLM-IV-CRUSH: IV30 change across the latest earnings release (17 companies)
- **Method:** `DLM-IV-CRUSH@2.4.0` (`h5-derived/src/lib.rs:1407`). Layer: history. Reader: Reader::Other, no private roles.
  Members: the 17 companies (`vyreon-sensors/src/lib.rs:301`).
- **Measures:**
  - The event is the latest release in CDD-EVENTS01's ledger known by T (an acceptance listed in a capture on or before T,
    `lib.rs:1158-1162`), which T has reached (`:1313-1324`).
  - The event's acceptance instant sets the sessions (`event_sessions`, `:2261-2276`):
    - before the open: pre = the previous session, post = that session;
    - during a session: pre = the previous session, post = the next session.
  - `iv30_pre` and `iv30_post` are the IV30 values this profile published on those sessions (today's from this pass).
  - `iv30_change` = post − pre, in volatility points.
  - `iv30_relative_change` = post/pre − 1.
  - The record also carries the earnings date, the timing, `announcement_accepted_at`, the form, and `pre_session` and
    `post_session`.
- **Standard:** none established. "IV crush" is a market term with no published formula (from memory). Vyreon's own
  convention (D-054, D-578 U3). The release anchor is SEC Form 8-K, or 6-K for a foreign private issuer (D-573).
- **Inputs:** CDD-EVENTS01 (the provider's SEC filings with acceptance instants and forms, and its earnings forecasts). The
  history profile's DLM-IV30. T's IV30 when T is the post session. Graph: O02, O06, VS-IVS01, P01, CDD-EVENTS01, DLM-IV30;
  history 252 (`vyreon-graph/src/lib.rs:190`).
- **Qualifiers and observations:**
  - OBSERVATION `announcement_confirmed_by_forecast` (YES/NO, `lib.rs:1325`).
  - OBSERVATION `announcement_form` (`:1348`, `:1386`; withheld `MISSING_REQUIRED_INPUT` when unknown).
  - No qualifier.
- **Undefined on the day:** `NUMERICAL_DOMAIN` (via `number`). `iv30_relative_change` is guarded by `a > 0.0`
  (`lib.rs:1396`). A pre-session IV30 ≤ 0 would be withheld under the IV30_UNAVAILABLE or OTHER_METHOD reason, not a
  zero-denominator reason. No real case.
- **Absent:**
  - `NO_RELEASE_IN_HISTORY`: no release in the ledger known by T (`lib.rs:1400`). Only `iv30_change` is written.
  - `IV30_UNAVAILABLE_PRE` and `IV30_UNAVAILABLE_POST` on each endpoint, and `IV30_UNAVAILABLE` on the change roles, when an
    endpoint is not published or is withheld (`:1367-1396`); the detail names an engine-fault chain where there is one.
  - `RELEASE_TIME_UNKNOWN` on `pre_session`, `post_session` and the four IV roles when the acceptance is date-only
    (midnight UTC), with timing `TIME_UNKNOWN` (`:1337-1358`).
  - `UNKNOWN_CLOCK` on `announcement_accepted_at` for a date-only acceptance.
  - When T is the post session (`ordered.rs:303-316`, `lib.rs:1414-1416`):
    - `DEPENDENCY_WITHHELD`, with T's population, spot or surface cause;
    - `EMPTY_DELIVERED_POPULATION` when T's chain was delivered empty.
  - `ENGINE_FAULT`.
- **Not applicable:** none in the record. Membership (17 companies) is the registry's outside fact.
- **Other instrument:** `HISTORY_OF_ANOTHER_METHOD_VERSION` on an endpoint of another DLM-IV30 label (`lib.rs:1367-1372`).
- **Retired here:**
  - `NO_CONFIRMED_EVENT_IN_HISTORY` (D-073's forecast confirmation), retired by D-578 U3; the confirmation is now an
    observation.
  - The assumed after-close time of a date-only release, retired by D-577 (REM row 21).
- **Remaining withholdings without a ground:** when T is the post session, a withheld T population (VS-O02/O06 root) or
  P01 spot withholds the whole record (`ordered.rs:281-307`, `withhold_record` `h5-derived/src/lib.rs:1669-1700`). That
  includes `earnings_date`, `pre_session`, `iv30_pre` and the form, which read no T input. Neither the population nor the
  spot is read by the IV30 that DLM-IV30 publishes that day. The surface cause is redundant with
  `IV30_UNAVAILABLE_POST`. This is against Rules in force 6 ("an absence touches only what is absent"). Proven from code;
  no real day traced.
- **State:** BUILT on eng-int2, NOT VERIFIED ON A REAL DAY. Changed by D-573 amended (@2.2.0), D-577 (@2.3.0) and D-578 U3
  (@2.4.0), per `lib.rs:1404-1406`.
- **Disagreements:**
  - The old map (§2.14 item 11) states `@2.1.0`, "8-K-confirmed", and NO_CONFIRMED_EVENT_IN_HISTORY. All are superseded.
  - FIXES U3 names the change roles' absent reason `IV30_UNAVAILABLE`. The code also uses `_PRE`/`_POST` on the endpoint
    roles, which agrees with D-578.
  - The graph's history depth of 252 for DLM-IV30 does not bound the code. The code reads every published IV30 before T
    (`ordered.rs:271`).

### DLM-UNUSUALNESS: robust z of every scored reader-facing value of the security against its own prior 63 sessions
- **Method:** `DLM-UNUSUALNESS@1.11.0` (`vyreon-cli/src/derive/mod.rs:2023`, emitted at `ordered.rs:420`). Layer: history.
  Reader: Reader::Other, no private roles.
- **Measures:** for each scored key `<measurement>/<role>` of T: every EXPORT, supported, ungrouped, finite NUMBER or
  INTEGER of the base and derived bodies, within the scope `unusual::scored` (`h5-derived/src/unusual.rs:41-119`,
  `h5-derived/src/lib.rs:1964-1999`). The key gets:
  - `robust_z_63` = (x − median) ÷ scale over the prior 63 published sessions of today's version. The scale is
    max(1.4826·MAD, q90/1.6449), where q90 is the nearest-rank 90th-percentile absolute deviation (`unusual.rs:413-455`);
  - `median_63`, `percentile_63` (ties half) and `eligible_63` (`:509-539`);
  - `line_95`: the 95th percentile (linear interpolation) of the |z| this measure showed across all securities on the
    published sessions among the prior 252 (`:325-347`, `vyreon-cli/src/derive/mod.rs:2030-2066`), with its pooled count,
    sessions, and first and last session.

  The record-level roles are `scored_count`, `supported_count`, `calibrated_count`, `flagged_count`, `definition` and the
  families (`ordered.rs:404-419`). A flag requires both |z| ≥ line and percentile in the matching top or bottom 0.10
  (`vyreon-coordinates/src/lib.rs:1055`, `:1065-1067`).

  Prior values are put on T's basis:
  - contract units cross whole splits ×n and otherwise restart at the last ex-date;
  - shares and USD values go through T's split and dividend factors;
  - partition readings restart at a non-translated split (`unusual.rs:225-284`, `ordered.rs:375-384`).
- **Standard:** the modified z-score normalisation 1.4826 = 1/Φ⁻¹(0.75) (Iglewicz and Hoaglin 1993; cited from memory, as
  D-572 does). The q90 floor (1.6449 = Φ⁻¹(0.95)) is Vyreon's own (D-073). The floating-point resolution is γ_4 = 4u/(1−4u)
  (Higham, *Accuracy and Stability of Numerical Algorithms*, D-580). The flag line and the edge rule are Vyreon's own
  convention (D-069, D-070, D-258). BELOW_75_COMPLETE follows 40 CFR Part 50 (as D-572).
- **Inputs:** T's base reader scalars (`accepted_measurement`, `ordered.rs:175-194`), T's day-local derived bodies, and
  this pass's records (`:330-349`). History: `reader_scalar` rows of the base, day-local and history profiles over the 63
  prior sessions (`:356-369`), and this profile's `unusual_score` over 252 (`vyreon-cli/src/derive/mod.rs:2030-2047`).
  Graph: `[EVERY_SCALAR]`, history 63 and its own 252 (`vyreon-graph/src/lib.rs:180`).
- **Qualifiers and observations:**
  - BELOW_75_COMPLETE on z, median and percentile when `eligible_63` < ceil(0.75·members). Members are the 63 sessions on
    or after the store's first day and the object's listing (`series_members`, `h5-derived/src/lib.rs:176-179`;
    `unusual.rs:513`).
  - THIN_INPUT on `line_95` when fewer than 500 values are pooled (`unusual.rs:300`, `:363`).
  - OBSERVATION `scale_63` (`as_measured`) beside every supported z (`:521`).
- **Undefined on the day:**
  - `INSUFFICIENT_HISTORY` when there is no eligible prior (`unusual.rs:416-417`).
  - `FLAT_HISTORY`: one distinct prior value, or q90 == 0, both own exact tests (`:427-428`, `:444-445`).
  - `FLAT_HISTORY` with `reason_detail` `SUB_RESOLUTION_SCALE` when q90 ≤ γ_4·max|value|. This goes through
    `h1_numerics::domain::resolved_spread` with k = 4 (`:447-450`, `:396`), and today − median goes through `domain::diff`
    (`:453`). Witness: TIP 2024-07-11 `DLM-TECHNICAL/stochastic_k` (D-580).
  - `LINE_UNCALIBRATED` on `line_95` for an empty pool (`:359-362`). Its detail is `HISTORY_OF_ANOTHER_METHOD_VERSION` when
    the pool exists only in other-version sessions (`:554-563`).
  - `NUMERICAL_DOMAIN` with `NON_FINITE_RESULT:<key>/robust_z_63` via `number`.
- **Absent:** `DEPENDENCY_WITHHELD` naming the fault, for a reading scored in the window that an engine fault withholds
  today (`h5-derived/src/lib.rs:2077-2088`, D-244). It counts in `scored_count` only. `ENGINE_FAULT` for the object.
  `TODAY_WITHHELD` (`unusual.rs:414`) is unreachable on this path, because `key_roles` receives only finite supported
  values (`ordered.rs:393`, `lib.rs:1999`).
- **Not applicable:** none.
- **Other instrument:** `HISTORY_OF_ANOTHER_METHOD_VERSION` when the z is undefined on today's version and defined with the
  other's (`unusual.rs:462-476`).
- **Retired here:**
  - `INSUFFICIENT_HISTORY` at fewer than 48 (D-572 4.7.1; now 1).
  - `STEP_HISTORY` and `DEGENERATE_SCALE` (D-572 4.7.3, H6).
  - `LINE_UNCALIBRATED` under 500 pooled values (D-578 U9; now THIN_INPUT).
  - The restart of contract-unit priors at a whole split (D-575 4.10.3).
  - The finite z on a sub-resolution scale was corrected by D-580.
- **Remaining withholdings without a ground:** DLM-PCR-VOLUME's scalars are dropped from scoring, from the reader index
  and from later histories on any day with `volume_total` < 100 (`h5-derived/src/lib.rs:1980-1983`, constant
  `PCR_MIN_CONTRACTS` = 100 at `:2017`). No `robust_z_63` role, not even a withheld one, states it: a fixed threshold, not
  retired by D-578 U5.
- **State:** BUILT on eng-int2, NOT VERIFIED ON A REAL DAY. Changed by D-572 (@1.9.0), D-575 and D-578 U9 (@1.10.0 each,
  merged) and D-580 (@1.11.0), per `vyreon-cli/src/derive/mod.rs:2015-2023`.
- **Disagreements:**
  - (1) Closed on eng-rel2 (D-584 (8)): `unusual::DEFINITION` (`unusual.rs:288`, published in every body as
    `definition`) and the `line_of_version` doc state the line from one pooled score, THIN_INPUT under 500; label @1.11.0
    rides.
  - (2) **The engine counts flags the API does not.** `calibrated_count` and `flagged_count` count flags against a
    THIN_INPUT line (`ordered.rs:396-400`). D-578 U9 says "vyreon-api's weekly review flags nothing against a THIN_INPUT
    line". The vyreon-api side was not read.
  - (3) **Members differ from other windows.** D-572 H1 ("ONE rule for every window: its members are the sessions on which
    the series exists on its current basis") does not hold for unusualness members. `series_members` counts from the
    store's first day and the listing only, so for option and contract-unit keys the sessions before the option series or
    before a contract-basis restart are members, not eligible, and depress BELOW_75_COMPLETE. The derived level windows
    make them BEFORE_SERIES instead. D-572's "what is built" describes `series_members` as built, so this is a code-vs-H1
    wording point.
  - (4) **The old map is stale.** §2.14 item 12 states `@1.8.0`, minimum 48, STEP_HISTORY, DEGENERATE_SCALE, and
    LINE_UNCALIBRATED under 500. All are superseded.
  - (5) The PCR-VOLUME scoring exclusion, as above.

## 7. Open points from the 2026-11-30 reading

What each family's reading could not resolve, every code-vs-document disagreement it found, and the withholdings it found
without a ground (absent, stamped for another day or instrument, arithmetically undefined, conditional). Findings are
PROVEN by reading eng-int2's code unless marked HYPOTHESIS; none is traced on a real day. Items eng-rel2 closed (D-584,
D-585, D-587) say so in place. The guard census (plan
4.12.7) on the merged release line and the coordinator decide each; this list is replaced as they are.

### Option-population quality, prices and paths, open interest and quote width

**Counts.** 19 entries (the brief says 18 base sensors and lists 19 ids; there is no VS-O05 crate on eng-int2). No
STATED (D-582) definition falls in this group: 4.12.5's group items are CHANGED / converged (VS-Q01, VS-Q05,
PATH-L03-L07, VS-O04, VS-OIJ01) and are folded into Standard or Disagreements.

**Not resolved (not established).**
1. ANSWERED 2026-12-02 (fix list E55.1; VS-Q04's entry above): the frozen cutoff is the run's own start (`views.rs:157-160`),
   CLOCK_INCOMPATIBLE is unreachable for an admitted source, and VS-O06's production path errs (does not withhold) on it.
2. Whether a provider security-id change inside a daily window (a rename, C-023) reaches PATH-L01/L02, PATH-L03-L07,
   VS-P03, VS-P07 and SAI-PD01, which fault the whole slot on a mixed id, while VS-P01 states IDENTITY_CONFLICT per
   session.
3. What VS-Q01 states for a delivery made only of adjusted-root rows now that the overlay removes them from the book
   (D-581 4.10.8): likely EMPTY_DELIVERED_POPULATION although rows were delivered; not traced.
4. D-575 4.10.3 for VS-O04/VS-OIJ01 (ex-date endpoint compared as measured): DECISIONS only; traced for VS-O02.

**Withholdings without a ground found (sites).**
1. VS-P07: the prior-63 median needs all 63 priors present and valid (`h3-p07/src/production.rs:90-103,153-161`) and any
   prior volume of 0 withholds ZERO_DENOMINATOR though the median is the denominator (`:105`). Both stand on eng-rel2,
   whose label `@3-D-584` changed only T's zero volume (LOG_OF_NON_POSITIVE, D-584 (4)); D-572 did not reach them.
2. VS-P01 and PATH-L01: the FB 2022-06-08 / META 2022-06-09 registered challenge (`h3-p01/src/lib.rs:12-16,517-519`;
   `h3-path/src/lib.rs:139-141`): named asset and date, inside the build's span (Rules in force 5).
3. VS-SAI-PD01: no resolution test on the MAD scale, no scale published beside z (`h3-pd01/src/production.rs:140-160`;
   `production_result.rs:10`): against Rules in force 6 as D-572/D-580 word it.
4. Strict identity: one bad row (duplicate code or cell, wrong root, expiry before T, strike ≤ 0) fails the whole slot
   in VS-Q03 and in each option owner (`h3-q03/src/lib.rs:94-108`; `h3-o01/src/lib.rs:117-147`; `h3-o02/src/lib.rs:126-150`;
   O03, O04, OIJ01, L01 observe paths), making every child PARENT_ENGINE_FAULT (Rules in force 6).
5. Daily owners: an unordered OHLC bar withholds the delivered close and everything reading the bar (VS-P01
   `h3-p01/src/lib.rs:504-506`; PATH `h3-path/src/lib.rs:117-124`; W21 `w21.rs:505-506`; P03 `production.rs:172-173`;
   PD01 `production.rs:84-90`). The census classed the tape analogue FIX; whether the daily bar's case is a ground is
   the coordinator's.
6. VS-Q04: one row's INVALID quote time withholds the population's time-presence label (`h3-q04/src/lib.rs:96-99,162-163`).
7. Input (overlay, shared by all option sensors): the per-row no-arbitrage bound test's 1%-of-high tolerance
   (`quote_overlay.rs:519`) and D-112's ex-date 1%-of-S soundness (`:2243`, `:2273`) are fixed constants deciding row
   absence (their ground, another instrument's quote, is cited; the tolerance is not derived).
8. Opposite direction (a value where the arithmetic is undefined): VS-O02's normalised entropy is published 0 for one
   positive cell, 0/0 (`h3-o02/src/lib.rs:234-239`); also in VS-O06's subset.
9. Whole-slot engine faults from internal checks with fixed epsilons: PATH-L01 identity residual > 1e-12
   (`h3-path/src/lib.rs:397`); OIJ01 CMI below −1e-12 (`h3-oij01/src/lib.rs:208-213`, OWED per D-580's register);
   OIJ01 TV above 1 + 1e-12 (`deformation.rs:183-188`).

**Code vs documents (one list).**
1. `vyreon-sensors/src/lib.rs:174-176`: the retitle comment says Q01's population has provider analytics outside
   D-083 (B)'s band cleared; D-582 retired that clearing.
2. 4.12.5 CHANGED text (VS-Q01/Q05): converted adjusted-root rows clear their analytics; eng-int2 converts none
   (`quote_overlay.rs:1910-1933`).
3. 4.12.5 second pass (D-118 6's converse) for VS-O04/VS-OIJ01: the empty reference does not name the terminal's reason
   (`h3-o04/src/production_result.rs:243-258` NO_PRIOR_HISTORY; `h3-oij01/src/production_result.rs:569`
   NO_ELIGIBLE_REFERENCE); the members do.
4. D-572/D-580 (Rules in force 6) vs SAI-PD01 (item 3 above).
5. D-572 vs VS-P07 (item 1 above).
6. D-577 4.9.5 (BREAK_IN_SERIES on a restarted bar history) is derived-layer only; no base sensor of the group marks a
   break: the daily owners mark bars before an unknown factor INVALID_REQUIRED_INPUT (`h3-p01/src/lib.rs:56-103`), the
   option owners label members before a CORPORATE_ACTION terminal WITHHELD_BY_CHALLENGE (`h3-calendar/src/lib.rs:280`).
   The lens says a break is marked and the history restarts; here the restart is stated by member reasons only.
7. D-580 names only PATH-L03-L07's exact-zero continuation as owing a resolution test; the same exact `!= 0.0` / `> 0.0`
   tests on computed quantities sit in VS-P01 (`h3-p01/src/lib.rs:556`), PATH-L01/L02 (`h3-path/src/lib.rs:153,204`),
   VS-P03 (`production.rs:74,118`), VS-O02 (`history.rs:231,254`), VS-O04 (`history_production.rs:246`), VS-L01
   (`history.rs:208`, `history_production.rs:160`), SAI-PD01 (`production.rs:148,157`).
8. D-580's −0 witness (UUP 2026-08-18) is VS-P01's r5 continuation arithmetic, not PATH-L03-L07's (the brief's
   pairing); every continuation in the group publishes +0 through `bounded_continuation` (`h1-numerics/src/lib.rs:54`).
9. Undefined cases stated with codes core's UNDEFINED list lacks (core would count them ABSENT): INSUFFICIENT_ELIGIBLE
   (CAP126 percentiles with no member, D-572 calls this undefined; O01 one-strike gaps; O03/O06 zero-weight marginals;
   O04 empty book), DEGENERATE_INPUT (PD01 zero MAD; P01/PATH non-finite logs), NO_PERSISTENT_EXPIRY (O04, OIJ01), NO_ELIGIBLE_REFERENCE (OIJ01), NUMERICAL_DOMAIN for a negative variance
   (P03; D-580's SqrtOfNegative). Closed on eng-rel2: the logs of zero are LOG_OF_NON_POSITIVE (D-584 (4): PATH-L02,
   P03, P07, O02, O03, L01).
10. None with core's 6.0 (h) list: it keys every continuation ratio of the group and VS-O04's path efficiency by role
    (C-121). Core's sensor-level row for PATH-L03-L07 (kept for counts made before the grain) also counts its flat-path
    ZERO_DENOMINATOR (net-to-gross, the QV ratios) as conditional (section 0).
11. Old map (fd319730): stale labels for P01, PATH-L01/L02/L03-L07, P03, PD01, Q05, O02, O03, O04, OIJ01, O06, L01;
    P03 lists four estimators (five, Parkinson included); OIJ01 credited with path efficiency; O02 and OIJ01 method
    labels taken from `h4_history_endpoint.rs` (the history-endpoint bodies, still `@1` / `@2-D-517`); SOURCE_CLOCK_AFTER_CUTOFF
    listed for O02 (tests only on eng-int2); O03's challenge described as a registered challenge (D-581: an adjustment
    without an image); "fewer than 95" floors throughout (now one, D-572).
12. Pinned kernel contracts: on eng-rel2 the daily owners' (VS-P01, VS-P03, VS-P07, SAI-PD01, PATH-L01, PATH-L02,
    PATH-L03-L07) state the methods their owners run (D-585 (6), with a check that each does); `o02-...json`,
    `o04-...json` and `l01-...json` still carry stale strings (`...MIN95...` beside minimum 1). They are pinned bytes
    (`catalogue.rs:1131-1165`), not read as rules.
13. Registry: VS-O03's `spot_log_moneyness` PERSIST prefix names no role (`vyreon-sensors/src/lib.rs:207`).
14. D-581 "Finding" (ex-date open interest is the previous close's on the old codes) stands for VS-O03's change with T
    on the ex-date; not changed here.

### Volatility, provider analytics, the surface and the own-model (M0) family

Unresolved:
- M0-FIELD-ANALYTICS has no label of its own: it shares `H5-FIELD-OPTIONS@4` with FIELD-SUP01 and FIELD-OPTBR01 (`vyreon-cli/src/exports.rs:64`).
- Whether WITHHELD_BY_CHALLENGE has a ground for dimensionless fixed-maturity σ changes (INT-IVSC01, MATCHED, M0-IV-CHANGE)
  is a lens question, not settled by the code.
- Whether D-023's solver-bound exclusion (V02, G01, the profile's native channel) is a provider sentinel (absent) or a judged
  value: not settled.

Code vs document disagreements:
1. D-582 / 4.12.5 "provider analytics as delivered" vs D-023's reclassification (`h3-v02/src/lib.rs:255-266`; `h3-g01/src/lib.rs:217`).
2. 4.12.5's "converted adjusted-root row has its analytics cleared": moot since D-581 4.10.8 (`quote_overlay.rs:1903-1934`).
3. D-576 4.4.2 text and doc comments (`h3-ivsc/src/lib.rs:5`, `h3-v03/src/result.rs:336`) "an ex-date in [T−5, T]" vs
   D-581's narrower challenge in code (`vyreon-cli/src/views.rs:903-909`).
4. VS-V03-CURRENT states NO_SURFACE_FIT where VS-IVS01 states INSUFFICIENT_SURFACE_QUOTES (`h3-v03/src/result.rs:159-162`).
5. D-576 4.4.4 vs `h3-iv-surface/src/lib.rs:875` (non-finite covariance withholds the whole fit, levels included).
6. Closed on eng-rel2 (D-585 (1)): on eng-int2 an expiry without its own forward was inverted at the nearest identified
   expiry's carry, against D-576 4.4.6's "no residual yield is assumed".
7. `h1-contract/src/lib.rs:58-61` CARRY_NOT_IDENTIFIED definition stale vs D-576 (`h5_surface.rs:359`).
8. 4.12.5 D-155 text: "within 0.02 vol points" at twice the steps; code also requires four times (`h1-numerics/src/american.rs:821`).
9. M0-ANALYTICS: row states 8 and 12 labelled NO_MID (`h3-m0-analytics/src/american.rs:58-74`); on eng-rel2 state 10 is
   NOT_INVERTED / MODEL_INPUT_UNAVAILABLE and the state 10/11 comment is current (D-585 (1)).
10. M0-IV-PROFILE: census row 80 "being retired by 4.4" vs `iv_profile.rs:577-586` (scenario gates still at 3/1 and 7/2).
11. M0-IV-CHANGE: reason mapping (`bin/probe_iv_change_full.rs:178, 181`): non-positive log endpoint → INSUFFICIENT_ELIGIBLE;
    method/unit difference → PROVIDER_ANALYTIC_UNRESOLVED.
12. M0-GAMMA's 20-cell gate vs D-575's one-cell ruling for SAI-G01 (`h3-m0-gamma/src/lib.rs:261-262`; `store/projection.rs:196`).
13. Old map (traced on fd319730): labels and titles superseded for every sensor here except M0-ANALYTICS and M0-GAMMA
    (V02 @1 → @2-D-582; V03 @3 → POOLED-SURFACE@4; IVSC @2-D-086 → FIVE-SESSION-CHANGE@4-D-581; MATCHED @3-D-400 →
    @5-D-581; G01 @1 → @3-D-582; H5-SURFACE@26 → @28 → @29 (D-585 (1)); M0-IV-PROFILE/IV-CHANGE 1.1.0 → 1.3.0;
    M0-GAMMA-CHANGE 1.2.0 → 1.3.0; M0-PRINT-SIZE 1.2.0 → 1.3.0 → 1.4.0 (D-587)).

Withholdings without a ground found (site, constant):
- VS-V02 / SAI-G01 / native profile: D-023 solver bounds 1e-4, 4.9999 (`h2-option-source/src/lib.rs:42-47`).
- SAI-G01: GAMMA_ZERO, GAMMA_UNDERFLOW cells (`h3-g01/src/lib.rs:320-323`; FIXES U10, decided, not built).
- VS-IVS01: static-arbitrage residue withholds the fit (`h3-iv-surface/src/lib.rs:853-855`); covariance failure (`:875`);
  three point quotes on both sides (`:689`); no-joint-fit day faults every asset (`h5_surface.rs:305-311`, never fired).
- INT-IVSC01, VS-V03-MATCHED-NATIVE, M0-IV-CHANGE, M0-GAMMA-CHANGE: WITHHELD_BY_CHALLENGE for an adjustment without an image
  (ground disputable for σ readings).
- M0-ANALYTICS: actual-payoff group always WITHHELD MODEL_INPUT_UNAVAILABLE (`h3-m0-analytics/src/groups.rs:28-40`); crossed
  quote (`american.rs:205-207`, FIXES U12 not built); LOW_VEGA floor 1e-4·S and the D-155 2e-4 certification (stated).
- M0-IV-PROFILE: three-row minimum (owner's, D-576) (`h3-v03/src/lib.rs:341`); scenario gates 3/1, 7/2
  (`iv_profile.rs:581-585`); one missing member withholds a scenario group (`:542-546`).
- M0-IV-CHANGE: method/unit identity (`iv_change.rs:340-348`).
- M0-GAMMA: 20 positive cells (`h3-m0-gamma/src/lib.rs:261-262`); scenario exclusion limit 1% (`:355, 423`).
- M0-GAMMA-CHANGE: share-sum tolerance 1e-9 (`h3-m0-gamma/src/change.rs:126`); method_sha256 / OI-mask identity (`:115-121, 137-140`).
- M0-PRINT-SIZE: two positive prints (`h3-m0-print-size/src/lib.rs:121`).
- NOT_APPLICABLE decided from the day's own data (6.0 (d)): SAI-G01 unlisted grid cells (`h3-g01/src/lib.rs:315`); M0-IV-CHANGE
  NO_PRIOR_HISTORY, EXPIRED_BEFORE_T (`probe_iv_change_full.rs:192-200`); M0-FIELD-ANALYTICS other-branch members
  (`h5-field/src/option_field.rs:874`).

### Option activity, execution quality, the replay family, the index and VIX rows

**Counts.** 21 entries: 11 active base sensors BUILT on eng-int2, NOT VERIFIED ON A REAL DAY; 10 index/VIX rows NOT
BUILT (registry and graph rows only, `Members::None`, family INACTIVE, no kernel, no slot, no body of any state; the
reference suite checks only that 0 slots publish, `tools/reference/refcheck/owners/idx_scope.py:1-60`). The 4.12.5
entries name no STATED definition for this group; its two suite convergences (D-582 row 3, D-110 12, ARRAY_REF on
SAI-ACT01-INTRADAY; row 9, D-110 14, the temporal missingness literal) are folded into the Standard lines.

**Found (PROVEN by code reading; real-day effect HYPOTHESIS until the canary).**
1. Closed on eng-rel2 (D-584 (1): the width measure is signed, a negative width read as measured). On eng-int2
   INT-TEMP-EVC01 faulted on a negative width: `h3-temporal/src/evc01.rs:377` (prior) and `:401` (T) refuse a SUPPORTED
   value below zero (`InvalidInput`); since D-574's NBBO amendment UQTR publishes a crossed close's negative width
   (witnesses QQQ, TSM 2026-09-18 16:00 in `h3-replay/tests/nbbo_real.rs:57-82`). A crossed close read by the @16
   reader faults EVC01 that day and for the next 252 sessions of that asset. Not a withholding by a rule: an engine
   fault on real input. Earlier-reader caches (@14) carry no negative width.
2. PCR-UQTR-I01's width centroid uses `total > 0.0` (`uqtr.rs:111`) and states ZERO_DENOMINATOR (`:149`) also when the
   widths sum below zero; a centroid weighted by negative widths is not defined by the code either way.
3. INT-ACT-TV15 states INSUFFICIENT_ELIGIBLE for a pair whose left or right bin has zero trades over the common
   contracts (shares of a zero total: arithmetically undefined, `tv15.rs:797`, `:831`); in thin 5-minute bins this is
   likely the common case (HYPOTHESIS). Census classes INSUFFICIENT_ELIGIBLE as MIXED.
4. ACT01-family bodies (SAI-ACT01, SAI-ACT01-INTRADAY, INT-ACT-TV15) have no `qualifiers` field, so neither D-570's
   vocabulary nor D-581's not-built ADJUSTMENT_IN_WINDOW can be attached without a schema change; the name
   `qualified_count_lower_bound` is the only statement that a mixed-null session's total is a lower bound.
5. Closed on eng-rel2: the @4 and @5 labels' comments name D-581's change to the cohort translation (D-584 (8)); D-587
   then moved all three (SAI-ACT01 @6-D-587, SAI-ACT01-INTRADAY @5, INT-ACT-TV15 @6).
6. A D111 DEGENERATE bin (U15) counts as present for UPATH's labels (`upath.rs:146-147` reads tape presence, the level
   reads D111's cell), so a summary missing that bin's increment carries no PARTIAL_SAMPLE.
7. Stale text, no value effect: `uact.rs:128` (summary needs a complete session); label comments "METHOD @15" in
   `h4_d111.rs:33-35` and `h4_interval_measure.rs:199-200` (reader is @16); IP01 successor row `ip01.rs:92` (outage
   withholds session totals; production passes none).

**Withholdings without an established ground (sites and constants).**
- INT-ACT-TV15: 16 of 20 common-support contracts per pair (`h3-act01/src/tv15.rs:797`; validator 0.8 at `:432`).
- Replay family: MULTI_TAPE withholds a capture whole (`h3-replay/src/capture.rs:564`; U6 not built, ground HYPOTHESIS);
  D111 DEGENERATE_INPUT for a non-statement close outside its range (`h3-temporal/src/lib.rs:217-223`; U15 not built),
  inherited by UPATH.
- Candidates for review (decided or definitional, flagged by the lens): SAI-EXQ01's exclusion of crossed and locked
  returned quotes from the eligible prints, counted (`h3-exq01/src/lib.rs:151-155`); PCR-UACT-I01's 30-minute cell
  withheld when one half is absent instead of a LOWER_BOUND (`uact_result.rs:336-342`); the TAPE_TRUNCATED tail of
  close + 30 minutes (`h3-interval-source/src/consolidated.rs:116`, Vyreon's constant); a whole 15-minute bin absent for
  one silent minute (D-574 T1, decided).
- Dormant (unreachable in production): the ACT01/ACT01-INTRADAY outage mask that withholds every session total and
  share (`h3-act01/src/lib.rs:383-414`; production passes none, `h3-asset/src/h4_act01_source.rs:400`).

**Code vs document disagreements (one list).**
1. Old map 2.7-2.9 labels: D111 @12/READ@10/METHOD@14 → @15/READ@13/METHOD@16; UPATH @15 → @17; UACT @8 → @10; UQTR @9 →
   @11; EVC01 @17 → @21; ACT01 @3 → @5-D-581 → @6-D-587; ACT01-INTRADAY → @5 (D-587); TV15 @4 → @5 → @6 (D-587);
   EXQ01 @3 → @4 → @5 (D-587); EXQ01-TEMPORAL @3 → @4.
2. Old map 2.7 items 3-6 and section 5 rows 1-5, 7, 8 (EVC01 189): gate 1, 2, 3, the 0.1% corruption gate, the dropout
   minute, the full-session summaries and EVC01's 189-prior minimum are retired as withholdings (D-569, D-574, D-567,
   D-572); row 6 (a silent minute) survives as the bin's TAPE_GAP absence (`official.rs:364-366`); rows 19-20 (print
   retention, D-237 null counts) stand as absences.
3. Old map 2.8: NO_GOVERNED_COHORT_CERTIFICATE now only an adjustment without an image (D-581); NO_QUALIFYING_COHORT new
   (D-574); TV15 conditions "not read" → 16 of 20 and positive bin totals.
4. Census 6.0 Table A row 30 lists NO_QUALIFYING_COHORT asset-days as NOT APPLICABLE; D-574 T7, the brief's 6.0 list and
   the code's derivation from T−5's own chain make it UNDEFINED ON THE DAY.
5. Census 6.0 Table B row 76: EVC01 "requires at least 20 and the current 189 floor"; eng-int2 needs one prior
   (`evc01.rs:96`), 189 only labels.
6. Census 4.12.7 row 2: EVENT_SOURCE_NOT_RETAINED as NOT APPLICABLE / BEFORE DATA BEGINS by core's declared 2026-10-23;
   the engine states a WITHHELD absence decided by whether a capture exists (`views.rs:2047`, `:2066-2071`).
7. IP01's attested successor boundary for SAI-ACT01-INTRADAY (`ip01.rs:92`) vs production (no outage, D-574).

**Not resolved here.** The reason the replay family states for a session before the provider's first replay
(2023-05-24, `vyreon-cli/src/day_inputs.rs:10`) was not traced (outside phase 1's dates). How core classes
CONTROL_FAILED (IP01) is core's (D-577 4.0.5 notes `watch::ENGINE_REASONS` does not list it).

### Company, macro and FIELD

Group D: 23 base sensors. 21 are BUILT on eng-int2 and NOT VERIFIED ON A REAL DAY. CDD-REF01-02 is unchanged by the
rebuild (`H5-COMPANY@1`). FIELD-IDXPAIR01 and FIELD-VIX01 are INACTIVE (`Members::None`) with no code: their
definitions are not established.

#### Company and macro part

Unresolved:
1. Whether `select_history`'s error, raised for a non-finite value or two values for one date (`h3-macro/src/source_capture.rs:549`), ends as a faulted slot on all 64 assets. This is INFERRED from the `?` that propagates it; the h3-asset path to R7.1 was not traced.
2. Which tally core reads REF01-02's `effective_to` from. The body states it SUPPORTED with a null value; the projection serves it NOT_APPLICABLE OPEN_INTERVAL_TYPED_NULL. If core sees the projection's state, 6.0 (d) would count it ABSENT, because no outside fact in `NOT_APPLICABLE_FACTS` covers it.
3. Classification of CONTROL_FAILED. In the company owners it covers provider failures that are not the engine's: a component absent from the capture, an echo mismatch (another instrument) and a failed provider request (`ref01.rs:144`, `source.rs:626-670`, `capval.rs:782-786`, `events.rs:950-979`). Core counts CONTROL_FAILED in the ENGINE FAULT class (census row 84 HYPOTHESIS; D-577 4.0.5 already notes `watch::ENGINE_REASONS` does not list it).

Code-vs-document disagreements:
1. `fnd.rs:39-46` labels `AcceptanceClock::Missing` "governed" and `ProviderFilingInstant` "counterfactual only (never published)". `Options::governed()` uses `ProviderFilingInstant` (`mod.rs:326-334`). So FND01's UNKNOWN_CLOCK on its changes and percentile, and FND02's on the as-reported side, are never reached in a published body. The FIXES "owner call" on `fnd.rs:2141` (eng-s8) is moot for production.
2. `mod.rs:33-37`'s doc on NOT_REPORTED_BY_FILER still reads "not applicable"; the code states it WITHHELD/MISSING, as D-582 rules.
3. D-573 says a non-finite value and two values for one date "still withhold" the macro series. In the code they fail the whole macro readback.
4. `macro01_production.rs:388-390` says a faulted slot has "all 20 roles"; the code builds 26. Old map 2.11 says 20 roles, `@3` and the INDPRO override.
5. EVENTS01:
   - The plan wording "LOWER_BOUND/UPPER_BOUND" does not match the code: there is no UPPER_BOUND. The upper end is the observation `<role>.upper_bound_exclusive`.
   - D-573 C10's 6-K anchor "with an exact acceptance" is widened by D-578: a date-only acceptance is kept with LOWER_BOUND.
   - The doc at `events.rs:204-210` ("counts only from the next session") is stale against `:211-220`.
6. The 4.12.5 STATED text for D-110 6 ("same normalized unit, period and value") is narrower than the code. The code allows a relative 1e-9 on the value and also requires the same fiscal start and dimensionless RESTATED rows. The entry corrects the text.
7. Old map 2.10:
   - It gives one label `H5-COMPANY@5` for all five. eng-int2 has REF01 `@1`, FND01 `@7`, FND02 `@5`, CAPVAL01 `@6`, EVENTS01 `@5`.
   - It lists COMMON_EQUITY_NOT_POSITIVE, which is now COMMON_EQUITY_ZERO.
   - RECEIPT_RATIO_NOT_WHOLE and PROVIDER_VALUE_ABSENT are difference classes, not reasons.
   - It lists REPRESENTATIONS_DISAGREE as an FND01 reason; it is a qualification of FND02.
   - It says the forecast is "as captured, not as of T"; now a forecast captured after the next open is absent.
8. Outside facts the engine reads from the day's own data, which 6.0 (d) reclassifies unless core's tables stand behind them:
   - FND01's annual filer (`fnd.rs:743-745`) and CAPVAL01's foreign filer (`capval.rs:682-687`), both from the annual-only flows.
   - EVENTS01's filing regime (`events.rs:771-797`). Core's `FILING_REGIMES` dates every company filer (the other 15's 10-K rows added, C-129) and classes the other regime's release anchor by it.
   - JPM's deposit-taker status, from the statement's deposit lines (`fnd.rs:1498`).
   - Closed on eng-rel2 (D-585 (2)): FND01's banking template was chosen by ticker (a named-asset rule against Rules in force 5); it is now the company record's own `template` field. Core accepts it as a Table A fact.
9. Core's `CONDITIONAL_ROLES` describes EVENTS01's NOT_APPLICABLE as an empty event window. The engine also states NOT_APPLICABLE for the other regime's release anchor, which is a regime fact.
10. FND01's percentile with no eligible prior is arithmetically undefined but stated INSUFFICIENT_ELIGIBLE, which core counts as ABSENT. FND01's ln(0) is LOG_OF_NON_POSITIVE on eng-rel2 (D-584 (4); it was ZERO_DENOMINATOR, the same census class).
11. Company numbers outside the D-580 gate: the history-array cells (`fnd.rs:2348`) and the `json!` observations (`capval.rs:903, 1023, 1066, 1228`).

Withholdings without a ground (company and macro):
1. EVENTS01: the expected-earnings slot is still withheld whole by D-288, D-302 and D-382's "a confirmation may exist" branches (`events.rs:615-651`). Census row 8 marks these FIX (HYPOTHESIS); D-573 converted only the release anchor.
2. MACRO01 metadata gates:
   - CPI's and FEDFUNDS's unit-label gate and WITHHELD_INVALID_START (`h3-macro/src/lib.rs:438-456`; census U11 FIX, not built).
   - A bad row in one series fails all three (above).
   - The fixed 16/18-day release lag outside the release table.
3. FND01:
   - An annual filer's FY span must be 350-380 days (`fnd.rs:833`).
   - D-361's derived quarter over translated flows stays REPRESENTATION_INCOMPATIBLE (`fnd.rs:917-921`), left on purpose by D-573.
4. CAPVAL01:
   - The receipt-ratio whole-number tolerance is 1e-4 (`capval.rs:37`).
   - The standardized statement's 1-currency-unit reconciliation withholds enterprise value (`fnd.rs:1503-1522`).
   - The 0.5% and 0.5-2x currency binding (`fnd.rs:1088-1100`) reaches it indirectly.
5. Labels only, not withholdings: FND02's REPRESENTATIONS_DISAGREE at 25% (`fnd.rs:2448`); the D-073 confirmation window (-7/+3 days).

#### FIELD part

Unresolved:
1. FIELD-IDXPAIR01 and FIELD-VIX01: no code on eng-int2 (INACTIVE, `Members::None`); their definitions are not established.
2. D-571 4.8.2 (intraday per-session faults, MHDEP01 `common_sessions`) and D-572 4.7.1 S16 for FDRMT01 remain decided, not built.
3. The full-day roster paths and MHDEP01's 2..47-return path have no frozen intraday panel (D-571, D-578 U4): untested.
4. Aside, out of this pass's scope: `h5-field/src/intraday.rs:605-637` tests build a synthetic `fixture()` (generated midpoints), against the real-data rule in AGENTS.md.

Code-vs-document disagreements:
1. None with core's `PRIVATE_SENSORS` (FIELD-SUP01 listed since C-121).
2. D-571 "Left as it is" (SYNC01 minimum W, RMT01 188) is superseded in code by D-572 S14/S15 (both state 2: `daily.rs:299`, `rmt.rs:26`); D-571 has no Status line saying so.
3. FDRMT01 states `minimum_eligible` 48 (`intraday.rs:519`) and no BELOW_75_COMPLETE, against D-572's rule; DIM01/FDDIM01 and SUB01 carry no BELOW_75_COMPLETE where RMT01 does.
4. D-580's list of direct writers names only OPTBR01's own-IV cells; the other six mappings' copied cells (`option_field.rs:769-773`) are direct too (all in observation arrays).
5. `Scalar::qualify` puts BELOW_75_COMPLETE before PARTIAL_SAMPLE, not in D-570's vocabulary order (`output.rs:175`); not checked anywhere.
6. Census tables 6.0 Table A says SUB01's k3/k5 are written WITHHELD; on eng-int2 they are NOT_APPLICABLE (`sub.rs:101-102`, `:417-418`).
7. Stale comments: `option_field.rs:7-8` ("distributions need 51"), `intraday.rs:14-15` ("admitted when at least 75%"), `daily.rs:1-3` ("N_t>=51", "all-64 windows").
8. Old map 2.12 (fd319730): labels `H5-FIELD@3` / `H5-FIELD-OPTIONS@3` (now @5 / @4); "CAP126 with floor 95" (now minimum 1, 95 the BELOW_75_COMPLETE edge, `context.rs:17-21`); "DEP01 ... floor 188" (now 2 / 1, 188 the edge of the pair's listed rows, `dep.rs:22-29`); the table omits IDXPAIR01 and VIX01.
9. Census class: FIELD states arithmetically undefined cases as DEGENERATE_INPUT (zero variance, empty set, tied eigenvalue), INCOMPATIBLE_COMMON_SUPPORT (fewer than two common rows, empty roster) and INSUFFICIENT_ELIGIBLE (empty cross-section); none of these is in core's `UNDEFINED_ON_THE_DAY_REASONS`, so core counts them ABSENT. RMT01's zero common scale is ENGINE_FAULT by S28 though it comes from the day's data.
10. OPTBR01's per-branch NOT_APPLICABLE (a member on another r/q branch) is read from the day's data (census 6.0 (d)); it sits only in an observation array.

Withholdings without a ground: none found in the FIELD owners on eng-int2. The thresholds that remain (51, 48, 95, 188, 75% of a window) only attach THIN_INPUT or BELOW_75_COMPLETE, and FDRMT01's 48 is stated, not tested.

### Derived, day-local (18)

**Unresolved:**
1. Whether NO_SUPPORTED_OPEN_INTEREST_ROWS (DLM-GREEK-EXPOSURE) fires on a book with no positive-OI row, where the
   totals would be a true 0, or only on a book whose rows all failed to resolve. The code does not tell the two apart
   (`h5-derived/src/lib.rs:1772`).
2. Whether VS-IVS01's `iv30` can be withheld while the 30-day smile slices exist. If it can, DLM-IMPLIED-PROBABILITY's
   probabilities are withheld for an input they do not read (`lib.rs:1898-1904`).
3. Whether a date-only release in CDD-EVENTS01's history array reaches DLM-EVENT-WINDOW's ledger
   (`vyreon-cli/src/derive/local.rs:191-197`).

**Code-vs-document disagreements (one list):**
1. DLM-EXPECTED-MOVE (and DLM-EVENT-WINDOW's leg): the nearest-strike fallback.
   - Documents: D-582 STATED row 12, the 4.12.5 drafted entry and `tools/reference/refcheck/rulings.py:35-38` say
     "within 2% of the close".
   - Code: any distance (`h5-derived/src/chain.rs:327-331`, D-578 U2).
   - Closed on eng-rel2 (D-584 (3)): D-582's row 12 and the suite ruling now say any distance.
2. DLM-CANDLESTICK's label: the 4.12.5 drafted entry says `@1.3.0`; the code says `@1.4.0` (`technical.rs:324`). The
   rules agree.
3. D-580's claim that h5-derived's `number` states a NaN or ∞ as NUMERICAL_DOMAIN does not hold for the six technical
   records. `technical.rs:163-164` (`n`) turns any non-finite into the window's reason (INSUFFICIENT_PRICE_HISTORY,
   VOLUME_UNREPORTED, EMPTY_INTRADAY_CAPTURE, ...) before `number` sees it.
4. DLM-EVENT-WINDOW: D-578 U13 relabels "no forecast row on or after T". The code applies the same
   MISSING_REQUIRED_INPUT/NO_FORECAST_ROW_ON_OR_AFTER_T to an expected date already confirmed by a release filing, and
   to a date-only expected date that is not a calendar session (`lib.rs:1176-1178`, `lib.rs:1245`).
5. The old map (traced at fd319730) describes rules since retired: ZERO-DTE's one-unknown-contract withholding,
   QUOTE-FRICTION's 3-quote minimum, EXPECTED-MOVE's WIDE_STRADDLE_QUOTE and QUOTED_STRADDLE_OUTSIDE_QUOTE_BAND, the
   GREEK-EXPOSURE flip on any unknown point, VWAP's gates 1 and 2, and EVENT-WINDOW's NO_UPCOMING_EARNINGS_DATE.
   Its labels are all older (see each State line). It also lists BENCHMARK_UNAVAILABLE for DLM-RELATIVE-PERFORMANCE,
   which the code never writes there.
6. Comments only: `h5-derived/src/lib.rs:1918` (`premium_roles` says `@1.1.0`, the label is `@1.4.0`); the test-only
   `straddle` doc (`chain.rs:258-269`, "within 2% of spot") is corrected on eng-rel2 (D-584 (3)).

**Withholdings without a ground found on eng-int2:**
1. DLM-GREEK-EXPOSURE: CHARM_NOT_RESOLVED. One solved row without charm withholds all charm totals
   (`lib.rs:1776`). D-579 left it unchanged.
2. DLM-IMPLIED-PROBABILITY: a computed probability outside [0, 1] is withheld as NO_30_DAY_SMILE (`lib.rs:1889`). The
   probabilities are also withheld with IV30, which they do not read (`lib.rs:1898-1904`; unresolved item 2).
3. DLM-PRICE-LEVELS: the fixed 252-bar and 63-bar minimums (52-week range, Fibonacci 63 and 252;
   `technical.rs:742`, `technical.rs:763`), INSUFFICIENT_PRICE_HISTORY. CONFIRMED still present. DLM-DRAWDOWN's
   analogous window was moved to every close the series has (D-582).
4. DLM-CANDLESTICK: the 9-bar minimum (`ta.rs:377`) withholds the single-bar patterns as well.
5. DLM-VWAP: MULTI_TAPE withholds the capture whole (`h3-replay/src/capture.rs:564`; U6 not built).
6. DLM-GAMMA-EXPOSURE: the shares-sum readback (`lib.rs:718`, 1e-9) returns an error that withholds every record of
   the object ENGINE_FAULT (`local.rs:515`, `local.rs:527-545`), not that record alone. It has never been seen to fire.
7. DLM-ZERO-DTE: the share is withheld ZERO_TOTAL_VOLUME when the delivered total is 0 but some volumes are unknown, so
   the total is only a lower bound (`lib.rs:906-908`).
8. DLM-EVENT-WINDOW: the confirmed-event and non-session-date branches are stated as an absent input (disagreement 4).

**Mislabelled undefined cases.** No withholding is added by these; the stated reason is wrong.
1. In the technical family, exact-zero 0/0 cases are stated INSUFFICIENT_PRICE_HISTORY or VOLUME_UNREPORTED, not an
   undefined reason, and never through `h1-numerics::domain`:
   - RSI with no movement (`ta.rs:234`);
   - zero-range Stochastic and Williams %R (`ta.rs:296`, `ta.rs:642`);
   - CCI (`ta.rs:311`);
   - Bollinger (`ta.rs:270`, `ta.rs:278`);
   - MFI (`ta.rs:501`);
   - CMF and VWMA (`ta.rs:482`, `ta.rs:521`);
   - volume oscillator (`ta.rs:528`);
   - regression channel (`ta.rs:724`);
   - PRICE-LEVELS' 52-week position with high = low (`technical.rs:769`);
   - VWAP's `venue_volume_share` with an official volume of 0 (`technical.rs:85-88`).
2. The census class still holds, since it counts INSUFFICIENT_PRICE_HISTORY as GROUND-UNDEFINED. But core's
   `UNDEFINED_ON_THE_DAY_REASONS` will count VOLUME_UNREPORTED cases as ABSENT.
3. DLM-RELATIVE-PERFORMANCE writes INSUFFICIENT_PRICE_HISTORY where DLM-BETA writes BENCHMARK_UNAVAILABLE for the
   same missing SPY.

**NOT_APPLICABLE derived from the day's own data (census 6.0 (d)):**
1. DLM-UNUSUAL-CONTRACTS' NO_FLAGGED_CONTRACTS shares. This is an owner-decided conditional, 6.0 (h).
2. DLM-EXPECTED-MOVE `*.nearest_strike_distance` and DLM-EVENT-WINDOW `event_expiry_nearest_strike_distance`
   (NOT_APPLICABLE, NOT_READ_AT_THE_NEAREST_STRIKE; `lib.rs:1554`). These are conditional observations whose
   condition role is `interpolated`. They are not in core's 6.0 (h) list.

**Labels confirmed on eng-int2:**

| Sensor | Label |
|---|---|
| MAX-PAIN | @1.5.0 |
| ZERO-DTE | @1.3.0 |
| UNUSUAL-CONTRACTS | @2.2.0 |
| QUOTE-FRICTION | @1.2.0 |
| OI-CENTROID | @1.2.0 |
| PREMIUM-YIELD | @1.4.0 |
| EXPECTED-MOVE | @2.6.0 |
| GREEK-EXPOSURE | @2.3.0 |
| IMPLIED-PROBABILITY | @2.2.0 |
| GAMMA-EXPOSURE | @2.4.0 |
| TECHNICAL | @1.15.0 |
| PRICE-LEVELS | @1.2.0 |
| CANDLESTICK | @1.4.0 |
| RELATIVE-PERFORMANCE | @1.3.0 |
| DRAWDOWN | @2.2.0 |
| VWAP | @3.4.0 |
| BETA | @2.2.0 |
| EVENT-WINDOW | @2.6.0 |

Older strings in `technical.rs` (1.1.0, 1.13.0, 2.0.0, 2.1.0, 3.2.8, 3.3.0) exist only in tests.

### Derived, history layer (12)

**Unresolved:**
- The vyreon-api side of D-578 U9 was not read: whether the weekly review skips THIN_INPUT lines. The engine's own
  `flagged_count` includes them.
- The base-input provenance (Intrinio endpoints) was not re-traced; it comes from the base map.
- No real day was traced for any finding below. Each is PROVEN from code only, except where marked HYPOTHESIS.

**Every code-vs-document disagreement:**
1. Closed on eng-rel2 (D-584 (8)): `unusual::DEFINITION` and the `line_of_version` doc state the line from one pooled
   value with THIN_INPUT under 500, as the code and D-578 U9 do.
2. DLM-UNUSUALNESS's `flagged_count` and `calibrated_count` include flags against THIN_INPUT lines (`ordered.rs:396-400`),
   while D-578 U9 says the weekly review flags none.
3. DLM-PCR-VOLUME's scoring and index exclusion under 100 contracts (`h5-derived/src/lib.rs:1980-1983`) survives D-578 U5,
   whose FIXES site list does not name it.
4. **Parent qualifiers and derived copies: closed on eng-rel2 for copies (D-584 (2)).** `ParentRole` reads the parent's
   qualifiers and every copy carries them; DLM-OI-CHANGE's `raw_change_1` takes an interval-arithmetic bound. Computed
   readings of a qualified operand (IV-RV's spread and ratio, IV-TERM's changes, IV-CONTEXT's percentiles,
   OPTIONS-VOLUME's relative and turnover) carry none: D-584 (2) leaves them to the coordinator. On eng-int2 the copies
   carried nothing:
   - DLM-IV30, DLM-IV-TERM and DLM-IV-RV drop VS-IVS01's THIN_INPUT (`h3-iv-surface/src/body.rs:79-88`);
   - DLM-PCR-VOLUME's and DLM-OPTIONS-VOLUME's `volume_total` drop VS-O06's LOWER_BOUND
     (`h3-o06/src/production_result.rs:183`);
   - DLM-OI-CHANGE's raw change drops VS-O02's LOWER_BOUND (`h3-o02/src/result.rs:164`).
5. **DLM-OI-CHANGE and D-581.** The brief's "D-581 retired CORPORATE_ACTION_EX_DATE" is partial: the code keeps it for any
   T−1 ex-date that is not a crossed whole split (`lib.rs:535`), as D-581 amended says. D-575's second pass ("keeps it
   across an ex-date endpoint") is superseded by D-581.
6. D-575's "Not built (decided)" line on the derived contract counts is superseded by its own amendment. The code crosses
   whole splits (`lib.rs:644-649`, `unusual.rs:269-271`).
7. DLM-PCR-HISTORY@1.5.0 is ascribed to D-582 in the brief. The code (`lib.rs:452`) and D-578 ascribe it to D-578 U5, with
   D-582 a suite-only convergence.
8. Unusualness members (`series_members`) ignore the option-series start and contract-basis restarts, unlike the derived
   level windows (D-572 H1's "one rule for every window").
9. **Old map §2.14 is stale throughout.**
   - Labels: PCR-OI and PCR-VOLUME on LEVEL-HISTORY@3.0.0; PCR-VOLUME @1.1.0; PCR-HISTORY @1.3.0; OI-CHANGE @2.2.0;
     OPTIONS-VOLUME @1.4.0; IV-TERM @2.0.0; IV-CRUSH @2.1.0; UNUSUALNESS @1.8.0.
   - Retired rules: the 75% floors; PCR-VOLUME's under-100 withholding; CORPORATE_ACTION_UNKNOWN; the 7/14/180 tenors;
     NO_CONFIRMED_EVENT_IN_HISTORY; STEP_HISTORY and DEGENERATE_SCALE; the minimum of 48; the 500-value gate.
10. `TODAY_WITHHELD` (census row 187) is unreachable on eng-int2's ordered path (`ordered.rs:393`, `lib.rs:1999`).
11. DLM-IV-CRUSH's `iv30_relative_change` for a pre-session IV30 ≤ 0 is labelled `IV30_UNAVAILABLE`/`OTHER_METHOD`, not a
    zero-denominator reason (`lib.rs:1396`). No real case.

**Withholdings without a ground found:**
1. **DLM-IV-CRUSH:** a withheld T population or P01 spot on the post session withholds the whole record, including roles
   that read no T input (`ordered.rs:281-316`; `lib.rs:1669-1700`).
2. **DLM-UNUSUALNESS and DLM-PCR-VOLUME:** a day under 100 contracts is left unscored, out of the index and out of the
   histories (`h5-derived/src/lib.rs:1980-1983`, `:2017`).
3. **DLM-OI-CHANGE:** `CORPORATE_ACTION_EX_DATE` on a T−1 strike reduction (factor 1 by OCC's rule; "not built" in D-581,
   `lib.rs:535`).
4. HYPOTHESIS, **DLM-OI-CHANGE:** `NO_ELIGIBLE_REPORTED_OI` on a SUPPORTED total with `eligible_count` 0
   (`lib.rs:544-546`).
5. **The object fault's blast radius.** Any record's Err (for example the OI-change reconciliation, `science.rs:381-389`, a
   check) withholds all 12 of the object's history records `ENGINE_FAULT` (`ordered.rs:423-440`). This conflicts with
   Rules in force 6, "an absence touches only what is absent; checks record". It is ENGINE FAULT by class; the breadth is
   the point to rule on.
6. Minor: `FLAT_LEVEL_RANGE` (`lib.rs:1070`) and the PCR, IV-RV, OI-change and options-volume zero denominators are exact
   own tests, not `h1_numerics::domain` (D-580 wired the domain only into `number` and unusualness's scale). They are
   arithmetically grounded. A sub-resolution denominator would pass as a finite, extreme value.

## Learned in the run
(Empty until phase 1 runs. Each line: date, sensor, what was seen, evidence.)
