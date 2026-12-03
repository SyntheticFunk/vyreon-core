# Sensors: definitions of record

Each sensor's definition of record as the engine BUILDS it (plan line 4.12.2): its method label, what it measures, the
standard it follows, its inputs, its qualifiers and observation roles (D-570), its undefined cases in the numerical-domain
policy's terms (D-580; plan 4.12.8), what is NOT APPLICABLE by which outside fact (plan 6.0 (d)), and its state. A state
file: it says what the code does now; git holds its history.

**Code of record.** The engine's release line `eng-rel4` at 50584094 (read 2026-12-02): eng-rel2 (ce8bef3a) with the
fix pass merged (streams S1..S15, engine D-583..D-858, core C-126..C-230). Every entry describes that code, and every
`crate/src/file.rs:line` citation is eng-rel4's. Each engine decision from D-583 to D-858 that changed a sensor is named in
the entry it changed. Not released to production: production publishes an earlier build's labels, and a label the code
states that production has not published carries every change made under it in this release (H21: one bump per owner per
release; D-822). **Every entry is BUILT, NOT VERIFIED ON A REAL DAY** until the canary (plan 5.7, 6.1) runs on the release
line; a path a decision states "untested until a real day" says so; an entry whose definition the rebuild did not change
says so and names the first build's label, under which it published on the first build's days.

**How the entries were written.** Read-only agents read the code by family against a fixed brief (2026-11-30 on
eng-int2; brought to eng-rel2; brought to eng-rel4 by handoff line H5, 2026-12-02), each statement with its code location
or marked "(DECISIONS only)"; standards are cited, "from memory" where not re-read. Where the code and an engine decision
disagree, the code is written here and the difference is listed under "Disagreements" in the entry and in section 7. The
map of 2026-11-26 (a trace of engine fd319730) is a superseded record (`docs/history/sensors-trace-2026-11-26.md`); the
entries do not cite it.

## 0. Terms every entry uses

**States and census classes (plan 6.0, core C-104..C-230).** A reading is PUBLISHED; ABSENT (applicable, an input
missing; also a concept the filer did not report, NOT_REPORTED_BY_FILER, 6.0 (f)); UNDEFINED ON THE DAY (applicable,
arithmetically undefined on the day's data); ENGINE FAULT (the computation failed, or met one of the engine's own limits:
OUTSIDE_SOLVER_DOMAIN, NUMERICAL_NONCONVERGENCE and the stated limitation TWO_ADJUSTMENTS_NOT_TRANSLATED, engine D-858;
core `core-db/src/coverage.rs:168-171`, C-220, C-230); NOT APPLICABLE (only by a dated fact outside the day's
computation: core's `NOT_APPLICABLE_FACTS` and `FILING_REGIMES`; an engine NOT_APPLICABLE derived from the day's own data
is counted ABSENT, 6.0 (d)); or BEFORE DATA BEGINS (6.0 (b), (g)). Core counts these reasons as UNDEFINED ON THE DAY
(`coverage.rs:137`, C-120, C-121, C-171, C-220): NO_QUALIFYING_COHORT, ZERO_DENOMINATOR, ZERO_TOTAL_VOLUME,
ZERO_POST_SESSION_EXPIRY_VOLUME, FLAT_HISTORY, NUMERICAL_DOMAIN, SUB_RESOLUTION, NON_FINITE_RESULT, LOG_OF_NON_POSITIVE,
SQRT_OF_NEGATIVE, ZERO_ELIGIBLE_OI_MASS, ZERO_CALL_DENOMINATOR, ZERO_RV_DENOMINATOR, ZERO_REFERENCE_MEAN,
ZERO_OPEN_INTEREST, ZERO_STRADDLE_COST, ZERO_PRIOR_OI_DENOMINATOR, ZERO_BENCHMARK_VARIANCE, FLAT_LEVEL_RANGE,
SMILE_SLOPE_NOT_A_PROBABILITY, ONE_LISTED_STRIKE, NO_TIME_VALUE, ZERO_LOG_DENOMINATOR. DEGENERATE_INPUT is UNDEFINED ON
THE DAY on the roles core lists where it means exactly an undefined statistic (`UNDEFINED_ROLES`, `coverage.rs:243`, grain
`undefined`, C-205, C-211: engine D-794 split each shortage off as INSUFFICIENT_ELIGIBLE) and ABSENT elsewhere;
INSUFFICIENT_ELIGIBLE is ABSENT. A reason a rule removed by the fix list states on a stored piece is counted WITHHELD
WITHOUT A GROUND in its own column (`UNGROUNDED_WITHHOLDINGS`, `coverage.rs:480`, C-127), which must reach zero; the
guard census (`deploy/k8s/ops/checks/guard-census.tsv`, plan 4.12.7) classes every reason the release line can state, and
on eng-rel4 it refuses none (C-230, engine D-841).

**Conditional roles (6.0 (h), decided by the owner 2026-11-28).** A role that exists only when another role's condition
holds is outside the completeness count when its condition does not hold, and those days are reported in their own
column. Keyed by the role (`CONDITIONAL_ROLE_SUFFIXES`, `coverage.rs:215`, grain `conditional`, C-121, C-124): the
`.continuation_ratio` roles of VS-P01, PATH-L01, PATH-L02, PATH-L03-L07, VS-P03, VS-O02 and VS-L01 and VS-O04's
`native_expiry.path_efficiency` stated ZERO_DENOMINATOR (the prior change, or the curve's movement, is zero), and
DLM-GREEK-EXPOSURE's `gamma_flip_level` and `gamma_flip_distance` stated NO_SIGN_CHANGE_WITHIN_20_PERCENT (a flip exists
only when the gamma profile changes sign inside spot ±20%). Keyed by sensor and reason (`CONDITIONAL_ROLES`,
`coverage.rs:186`, kept for the counts made before the grain existed): DLM-UNUSUAL-CONTRACTS' shares
(NO_FLAGGED_CONTRACTS), SAI-ACT01's and SAI-ACT01-INTRADAY's shares of qualifying trades (ZERO_DENOMINATOR), PATH-L03-L07
(ZERO_DENOMINATOR: its continuation ratios, and net-to-gross and the QV ratios on a flat path), CDD-EVENTS01's event anchors
(NOT_APPLICABLE when no event fell in the window) and DLM-GREEK-EXPOSURE's flip. The condition role (the count, the event,
the prior change, the profile's sign `gamma.net_conventional`) is published.

**Observations and qualifiers (D-570).** What a check measured is a role of visibility OBSERVATION: published beside the
values, never scored, outside coverage, never carrying qualifiers (`vyreon-sensors/src/lib.rs:98-101`). A value role
carries `qualifiers`, a list from the fixed vocabulary LOWER_BOUND, UPPER_BOUND, PARTIAL_SAMPLE, DIFFERS_FROM_REFERENCE,
THIN_INPUT, BELOW_75_COMPLETE, BREAK_IN_SERIES, AS_CAPTURED, ADJUSTMENT_IN_WINDOW, SPECIAL_SETTLEMENT, PROVIDER_BASIS
(`vyreon-sensors/src/lib.rs:103-125`), in the form of the SDMX observation-status attribute (`CL_OBS_STATUS` 2.3; Vyreon's
codes are its own). Only BELOW_75_COMPLETE keeps a value out of coverage. A malformed qualifier list is that slot's engine
fault (`vyreon-coordinates/src/lib.rs:136`). The fix pass's rules on qualifiers, named in each entry they touch:
ADJUSTMENT_IN_WINDOW on a change across an OCC adjustment, which publishes (D-610, D-646, D-796); AS_CAPTURED on a value
read from a bar delivered out of order, which publishes (D-641, D-631, D-820, D-854: by each reading's own window,
`h5-derived/src/technical.rs:562`); BREAK_IN_SERIES where VS-P01's adjusted series restarts (D-849); a value computed from
two operands carries both operands' qualifiers, a bound of a subtracted or dividing operand turned (D-584 (2), D-853;
`h5-derived/src/lib.rs:487`).

**The numerical-domain policy (D-580, `h1-numerics/src/domain.rs`; IEEE 754 binary64).** A quantity computed in k
correctly rounded operations from operands of magnitude M is resolved only beyond γ_k·M, γ_k = k·u/(1 − k·u), u = 2^-53
(Higham, Accuracy and Stability of Numerical Algorithms, §2.2 and Lemma 3.1; from memory). At or below it a
denominator, spread or difference is zero and what needs it is UNDEFINED ON THE DAY; above it the value publishes however
small or large (`domain.rs:26-39`, `:89-154`). Causes: ZeroDenominator (ZERO_DENOMINATOR), SubResolution
(SUB_RESOLUTION), NonFinite (NON_FINITE_RESULT), LogOfNonPositive, SqrtOfNegative; compensated sums (Neumaier,
`domain.rs:162-189`); IEEE totalOrder; −0 published as +0. Where it is wired on eng-rel4 (callers of `h1_numerics::domain`):
h5-derived's one NUMBER writer (a NaN or ∞ is WITHHELD NUMERICAL_DOMAIN, D-851 for the technical values) and
DLM-UNUSUALNESS's robust scale; h5-field's writers; every h5-company figure (D-845: FND01's cells and CAPVAL01's
observations included); the surface pipeline (D-613: Black-76's time value); the American IV's LOW_VEGA (D-606); among the
h3 owners PATH-L01/L02 and their identity check (D-641, D-703), VS-P03 (D-584 (4)), SAI-PD01's MAD (D-643), VS-O02, VS-O03,
VS-L01 and VS-OIJ01 (D-584 (4), D-602). The other h3 owners write their numbers directly: their body serialises through
RFC 8785, which refuses NaN and ∞, so a non-finite value there fails the whole body (ENGINE FAULT, never a silent value)
instead of one role being UNDEFINED. Entries say which applies.

**Remaining withholdings without a ground.** Where a withholding is none of absent, stamped for another day or instrument,
arithmetically undefined, conditional or an engine limit, the entry names it. On eng-rel4 the guard census gives every
reason the code can state a class (C-230), so most entries say "none".

## 1. Option-population quality, prices and paths, open interest and quote width

Read on engine `eng-rel4` at 50584094 (read-only worktree), 2026-12-02. Paths are `crates/<crate>/src/<file>:line` on
eng-rel4; `sensors` = `vyreon-sensors/src/lib.rs`, `graph` = `vyreon-graph/src/lib.rs`. "Set C" = the slot containment
reasons every base slot can state (`h1-contract/src/lib.rs`: ENGINE_FAULT, PARENT_ENGINE_FAULT, PROVIDER_INPUT_MISSING,
PROVIDER_COVERAGE_START, CARRY_NOT_IDENTIFIED, and EMPTY_DELIVERED_POPULATION as a slot reason); since D-670 an input the
day lacks withholds only its readers (ENGINE_FAULT or PROVIDER_INPUT_MISSING), never the day. The option sensors here emit
no D-570 qualifier other than LOWER_BOUND, BELOW_75_COMPLETE and ADJUSTMENT_IN_WINDOW (VS-O03), and only SAI-G01 marks a
role OBSERVATION. Every h3 body here is a direct writer (D-580 "Not wired"): a non-finite value is refused by the owner's
own `finite`/`finite_bits` check or by RFC 8785 serialisation, failing the whole body (ENGINE FAULT); the five-session log
changes of VS-O02, VS-O03 and VS-L01 go through `h1_numerics::domain` (D-584 (4)). **Strict identity (D-601, fix list
E54.3):** a delivered row without a strict identity (an identity field absent, another root, an expiry before T, a
non-positive strike) or repeating a code or native cell delivered before it is absent, that row alone
(`h3-q03/src/lib.rs:60-93`, `Admitted`); every option owner (O01, O02, O03, O04, OIJ01, O06, L01, V02, G01) leaves out the
same rows and VS-Q03 states them. It was a whole-slot engine fault.

**The option input shared by VS-Q01..Q05, VS-O01..O06, VS-OIJ01, VS-L01 (and VS-V02, SAI-G01, the surface, M0).** The
provider's EOD option chain of T (Intrinio option EOD prices; fill category `options`) after the closing-snapshot overlay
(`h2-option-source/src/quote_overlay.rs`, rules label `D-575+D-581+D-582+D-586+D-612`, `h2-option-source/OVERLAY_RULES`,
read at `quote_overlay.rs:117`; every option source re-prepares once under it): closing quotes from the 15:55 ET (12:55 on
early closes) whole-market snapshot, a row absent from it has no closing quote and a side of 0.00 with size 0 is no quote
(D-071, D-072; `:1-11`); provider IV and Greeks as delivered, D-083 (B)'s band counted, never cleared (D-582; `:12-21`);
dead listings dropped (D-077, D-078; `:22-24`); rows under any root but the requested one leave the standard book as
delivered, recorded `OBSERVED_ADJUSTED_ROOT` (D-581 4.10.8; `:451`); which roots are adjusted and their terms come from
the provider's records and core's ledger, not the hand-kept table (D-616), and a quote file names the asset it was written
for (`asset=`, D-617, read as an input-identity check, D-612 E53b); a quote outside its own strike's no-arbitrage bounds
(Merton 1973, Hull ch. 11; from memory) less 1% of the session high makes that row's quote, analytics, open interest and
volume absent, counted `OBSERVED_OUT_OF_BOUNDS` (D-575 4.10.9; `bounds`, `:1792-1818`, tolerance `BOUND_TOLERANCE`
`:563`), judged on the standard book's rows only (D-612 E53d, `:1838-1843`); a file whose quotes fit only the session's
own adjustment mapping is absent whole (`OBSERVED_LABELS_OF_ANOTHER_INSTRUMENT`, core P-11; `:514-518`); on an image
ex-date the image codes' open interest is absent (OCC's start-of-day count stands on the old codes), counted
`OBSERVED_EX_DATE_START_OF_DAY image_rows= image=` (D-581 amended, D-586 O4; `:458`, `:1636`); a contract first listed in
the session keeps EOD's delivered 0 (D-612 E26; `:1260-1288`); a positive EOD volume whose own last trade is another day's
is no trade of T in the listing decision (D-612 E70-ov3, `listing`, `:1680`); a snapshot row the reader cannot parse is
no row, counted `unreadable_rows=` in the quote file's header (D-751; `:328-331`, `:911`); the snapshot's active contracts
the chain lacks are recorded `OBSERVED_SNAPSHOT_ACTIVE_ABSENT` (D-612; `:455`, `:1183`); undelivered established series
`OBSERVED_SERIES_UNDELIVERED` (`:433`, `:1608`); every other check is an `OBSERVED_*` code sealed in the source identity
(`:433-458`), never a role. The one book-level provider fault left is PROVIDER_OI_INCOMPLETE (`FAULT_OI`, `:553-557`): the
first session under a stated new root (D-167, `:1369-1374`) or a session with no open interest at all after one that had
some (D-255, `:1573-1577`). The overlay's own volume fault is deleted (D-758) and its analytics fault was never raised
(deleted, D-823; the constant `FAULT_ANALYTICS` `:558` is kept only for M0's reader of older sources), so
PROVIDER_VOLUME_INCOMPLETE and PROVIDER_ANALYTICS_COVERAGE arise only in the owners, when every row's field is absent.

### VS-Q01: Option-population support of the population the engine reads
- **Method:** `h2-q01-0.1.0` (`h3-asset/src/h4_quality.rs:298`; receipt check `h3-asset/src/q01_execution.rs:551,758`; science `VS-Q01@S64-3.0.0-reference-04-section-5.6`, `h4_quality.rs:297`). Layer: base. Reader: `Reader::Other` (`sensors:177`). No private roles.
- **Measures:** Counts over the option population after the overlay: delivered rows, pages and pagination state; rows identity-eligible; the delivered roots, rights and native expiries; for each of 11 fields (open interest, volume, close bid/ask and sizes, provider IV, delta, gamma, theta, vega) the rows in each state PRESENT / NULL / MISSING / INVALID (`h2-q01/src/lib.rs:23-36`); six joint masks (identity, two-sided quote, open interest, volume, provider IV, all four Greeks) (`:37-44`, `:347-367`). Unit: counts. One session.
- **Standard:** none established (Vyreon's own population accounting; the four field states are D-182's). D-582: the provider's analytics are counted as delivered; the open-interest state is the overlay's.
- **Inputs:** the option input above (categories `options`, `quotes`); no parent (`graph:74`).
- **Qualifiers and observations:** none.
- **Undefined on the day:** none (integer counts).
- **Absent:** EMPTY_DELIVERED_POPULATION when the standard book holds no row (`h2-q01/src/lib.rs:382-388`); set C. Incomplete pagination is an error, not a reading (`:376-377`).
- **Not applicable:** none.
- **Retired here:** the overlay gates that used to clear fields it counts (D-575; D-576 4.4.7; D-582; D-581 4.10.8); D-612: its counts are the standard book's (rows under another root counted apart, D-619's `adjusted_root_rows` on VS-O02, O04, O06, OIJ01, SAI-G01). D-780: a spill is admitted against its own declared budget (`admit_spill_disk`, `:160`), not the host's free disk (operational; no value moves).
- **Remaining withholdings without a ground:** none in the sensor (census: EMPTY_DELIVERED_POPULATION absent). In its input, the overlay's bound tolerance (1% of the session high, `quote_overlay.rs:563`) is a fixed constant whose ground (another instrument's quote) is cited, the tolerance not derived.
- **State:** BUILT, NOT VERIFIED ON A REAL DAY; its counts move with the overlay rules `D-575+D-581+D-582+D-586+D-612` (D-586 O6, D-612, D-751 since eng-rel2); label unchanged since the first build (`h2-q01-0.1.0`).
- **Disagreements:** none.

### VS-Q02: Returned quote classification
- **Method:** `VS-Q02-QUOTE-CLASSIFICATION@1` (`h3-asset/src/h4_quality.rs:329`). Layer: base. Reader: `EXPORT_SUPPORT` (`sensors:178`). No private roles.
- **Measures:** Each delivered row's closing quote classified once: MISSING (either side null or missing) before INVALID (either side invalid, non-finite or negative) before CROSSED (bid > ask), LOCKED (bid = ask), VALID_TWO_SIDED (`h3-q02/src/lib.rs:58-85`); counts of rows with a returned and a parseable quote time (two slots per row) and with a bid size / ask size (`:105-125`). Unit: counts. One session.
- **Standard:** locked (bid = ask) and crossed (bid > ask) as the market's terms (the locked/crossed vocabulary of Reg NMS Rule 610(d); from memory, not re-read); the precedence order is Vyreon's own.
- **Inputs:** the option input above (closing bid/ask, sizes, quote times); parent VS-Q01 (`graph:75`).
- **Qualifiers and observations:** none.
- **Undefined on the day:** none (counts).
- **Absent:** EMPTY_DELIVERED_POPULATION when no row was delivered (`h3-q02/src/lib.rs:134-138`); set C.
- **Not applicable:** none.
- **Retired here:** D-576 4.4.7 (an under-half snapshot laid over, its unmatched rows MISSING here). D-846 deleted the candidate run's unreachable branches (no value moves).
- **Remaining withholdings without a ground:** none.
- **State:** BUILT, NOT VERIFIED ON A REAL DAY; definition unchanged since the first build (label `VS-Q02-QUOTE-CLASSIFICATION@1`); its counts move with the overlay rules.
- **Disagreements:** none.

### VS-Q03: Strict identity and registered challenges
- **Method:** `VS-Q03-STRICT-IDENTITY@1` (`h3-asset/src/h4_quality.rs:208`). Layer: base. Reader: `EXPORT_SUPPORT` (`sensors:179`). No private roles.
- **Measures:** Whether every delivered row is one strict standard contract of the requested object, root and session (identity fields present, native root = requested root, expiry on or after T, strike finite and positive, no repeated code or (root, right, strike, expiry) cell; `h3-q03/src/lib.rs:60-93`). Publishes `identity_gate_state` STRICT_OPTION_IDENTITY_PASS, or STRICT_OPTION_IDENTITY_ROWS_ABSENT when some rows were absent for their identity (D-601; `:58`, `:135`), the unique code and cell counts (the delivered rows less those absent), and `challenge_state` NO_REGISTERED_CHALLENGE_MATCH with `challenge_matches` [false, false] on every day (`:136-141`).
- **Standard:** contract identity per OCC's Options Symbology Initiative (root, expiry, right, strike; from memory, not re-read); the uniqueness tests are Vyreon's own.
- **Inputs:** the option input above; parent VS-Q01 (`graph:76`).
- **Qualifiers and observations:** none.
- **Undefined on the day:** none.
- **Absent:** EMPTY_DELIVERED_POPULATION when no row was delivered (`h3-q03/src/lib.rs:129-133`); set C.
- **Not applicable:** none.
- **Retired here:** D-601 (E54.3): one row failing strict identity no longer faults the slot and every child; the row alone is absent. D-702 (X34): the FB/META registry row (2022-06-08/09) deleted, as D-439 deleted NVDA's; the axis keeps both ids so every body keeps its shape (`:31-35`).
- **Remaining withholdings without a ground:** none (census: STRICT_OPTION_IDENTITY_ROWS_ABSENT absent).
- **State:** BUILT, NOT VERIFIED ON A REAL DAY; changed since eng-rel2 by D-601 (rows absent alone) and D-702 (registry retired; no label move, D-439's precedent); label `VS-Q03-STRICT-IDENTITY@1`. D-601's path untested until a real day (never fired); D-702 untested until a real day (no frozen 2022-06-08/09 chain).
- **Disagreements:** none.

### VS-Q04: Represented dates and source clocks
- **Method:** `VS-Q04-CLOCK-REDUCTION@2-D-601` (`h3-asset/src/h4_quality.rs:362`). Layer: base. Reader: `EXPORT_SUPPORT` (`sensors:180`). No private roles.
- **Measures:** Seven roles: the option and underlying represented dates (must be the same session, else an error, `h3-q04/src/lib.rs:148`), `represented_date_compatibility` EXACT_OPTION_AND_UNDERLYING_SESSION, `option_field_time_presence` (PRESENT / PARTIAL / NOT_EXPOSED over the rows' two quote-time slots; an invalid time counts as not present, D-601 E54.5; `:94-100`, `:162-170`), `underlying_field_time_presence` NOT_EXPOSED, `aware_time_parseability` (false when any quote time is invalid, `:172`), and `cutoff_eligibility` (true when no source clock, retrieval, provider-available or correction, is after the run's frozen cutoff; `:119-122`, `:173-177`).
- **Standard:** Vyreon's own point-in-time convention (Rules in force 7; D-201 for the frozen cutoff); none published.
- **Inputs:** the option input above (quote times, capture clocks) and T's daily bar capture; parents VS-Q01, VS-Q03 (`graph:77`). The cutoff is the run's own start: `frozen_cutoff` one microsecond after the wall clock when the day's run begins (`vyreon-cli/src/views.rs:159`), passed as `job.cutoff` (`h3-asset/src/h4_quality.rs:598`).
- **Qualifiers and observations:** none.
- **Undefined on the day:** none.
- **Absent:** `option_field_time_presence` and `aware_time_parseability` EMPTY_DELIVERED_POPULATION on an empty delivery (`h3-q04/src/lib.rs:162-164`; `result.rs:211`); `cutoff_eligibility` CLOCK_INCOMPATIBLE when a clock is after the cutoff (`lib.rs:173-174`), stamped for another moment (census: OTHER-INSTRUMENT); unreachable in production, the reader refusing a source retrieved after the cutoff (`h3-asset/src/h4_run.rs:1565`; untested, no real case); set C.
- **Not applicable:** none.
- **Retired here:** D-601 (E54.5): one row's invalid quote time no longer withholds the population's time presence (was INVALID_REQUIRED_INPUT). D-846 deleted the candidate run's unreachable branches.
- **Remaining withholdings without a ground:** none.
- **State:** BUILT, NOT VERIFIED ON A REAL DAY; changed by D-601 (label `@2-D-601`; was `VS-Q04-CLOCK-REDUCTION@1`); the E54.5 path untested until a real day (no real invalid quote time).
- **Disagreements:** none.

### VS-Q05: Provider analytic support and provenance
- **Method:** `VS-Q05-ANALYTIC-PROVENANCE@2-D-582` (`h3-asset/src/h4_quality.rs:782`; its kernel contract's digest is the file's own, `include_bytes!`, D-681). Layer: base. Reader: `Reader::Internal` (computed and stored, no role reaches readers; `sensors:183`; D-397).
- **Measures:** For the provider's IV, delta, gamma, theta and vega: rows per field state (PRESENT / NULL / MISSING / INVALID), rows whose present value is exactly 0, rows with any and with all five present (`h3-q05/src/lib.rs:71-100`); the 12 provenance slots of the provider binding's descriptor, each PRESENT / NOT_EXPOSED / UNKNOWN (`:105-147`).
- **Standard:** none established (counts of the provider's own analytics as delivered, D-582; D-083 B's band counted in the overlay, not here).
- **Inputs:** the option input above; the binding's analytic provenance descriptor; parents VS-Q01, VS-Q03, VS-Q04 (`graph:78`).
- **Qualifiers and observations:** none.
- **Undefined on the day:** none. A present non-finite analytic is an error (`h3-q05/src/lib.rs:84-87`).
- **Absent:** EMPTY_DELIVERED_POPULATION on an empty delivery (`h3-q05/src/result.rs:106`); set C.
- **Not applicable:** none.
- **Retired here:** D-582: the overlay no longer clears the provider's IV and Greeks outside D-083 (B)'s band.
- **Remaining withholdings without a ground:** none.
- **State:** BUILT, NOT VERIFIED ON A REAL DAY on eng-rel4. D-591 (1) fixed its stale kernel-contract pin, which had refused it on every asset; VS-Q05 then executed on 63 assets of the canary day 2024-07-09 (job 30157, an eng-rel3 build; D-591 status, DECISIONS only); D-681 retired the hand-kept pin. Label `@2-D-582` (was `@1`).
- **Disagreements:** none.

### VS-P01: Current prices, returns and histories
- **Method:** `VS-P01-RAW-ADJUSTED-HIST63-CAP126@4-D-640` (`h3-asset/src/h4_p01.rs:15`). Layer: base. Reader: `EXPORT`; private roles `raw_close.history`, `adjusted_close.history` (`vyreon-sensors/src/lib.rs:184`).
- **Measures:** T's raw close and adjusted close (price), raw and adjusted one-session log returns and the adjusted five-session log return r5 = ln(C_T/C_{T−5}) (`h3-p01/src/lib.rs:433-449`); each as a 63-session history array ending at T (`:462-463`); the magnitude percentile of |r5| against the 126 sessions before T (ties half, D-101 ruling 1; `:466-481`) with its count, start, end and reference array; and the bounded continuation c·sgn(p)/(|c|+|p|) of r5 against r5 at T−5 (`:482-490`; `h1-numerics/src/lib.rs:36-38`). Adjusted prices are on the window's own basis, the product of the provider's later per-day factors anchored at T (D-024, D-072; `h3-p01/src/lib.rs:56-91`, `:403`).
- **Standard:** log returns, continuously compounded (market convention); the window basis is a cumulative per-day adjustment-factor back-adjustment (the CRSP-style cumulative factor convention, from memory, not re-read; Vyreon's D-024); the percentile is the mid-rank empirical distribution convention (D-572, from memory); the continuation is Vyreon's own convention (D-083); BELOW_75_COMPLETE's boundary is 40 CFR Part 50 App. K §2.3(a) (as cited by D-572, not re-read).
- **Inputs:** Intrinio daily stock prices (`get_security_stock_prices`, category `daily`), 132 sessions T included; no parent (`vyreon-graph/src/lib.rs:79`).
- **Qualifiers and observations:** BELOW_75_COMPLETE on a supported percentile under 75% of (126 − members before the listing advanced by 5) (`h3-p01/src/result.rs:202`; `h3-asset/src/h4_p01.rs:53-54`). AS_CAPTURED on a supported current value that reads an unordered bar (high below its open or close, low above them, or high below low; `h3-p01/src/lib.rs:34-37`), T's for the closes and both endpoints for the returns (D-641; `:451-460`). BREAK_IN_SERIES on `adjusted_close` when T's own bar has no usable adjustment factor, so the adjusted series restarts at T (D-849; `:401-402`, `:455-457`; the validator admits it on that role alone, `result.rs:410-414`). The history arrays carry no qualifier. No OBSERVATION.
- **Undefined on the day:** continuation ZERO_DENOMINATOR when T−5's r5 is exactly 0, own exact-zero test, not through `h1_numerics::domain` (`h3-p01/src/lib.rs:487-488`): a conditional role (6.0 (h)) on the prior r5; a non-finite log return or continuation DEGENERATE_INPUT (`:442`, `:487`), own test; the percentile INSUFFICIENT_ELIGIBLE with no eligible reference (minimum one, `:210`, `:480`). −0 publishes +0 (`bounded_continuation` adds +0.0; D-580 witness UUP 2026-08-18). Non-finite elsewhere: the body fails RFC 8785 (ENGINE FAULT).
- **Absent:** MISSING_REQUIRED_INPUT (no bar for a session, `:421`); INVALID_REQUIRED_INPUT (a price that is not a positive finite number, or a bar before one without a usable factor, marked 0 by `window_adjusted`, D-203; `:427-429`, `:48-55`); IDENTITY_CONFLICT (the bar's provider security id differs from T's: another instrument, `:422`); NO_PRIOR_HISTORY (no predecessor in the window, `:438`); INCOMPATIBLE_COMMON_SUPPORT (an endpoint withheld, `:443`, `:489`); set C.
- **Not applicable:** none.
- **Retired here:** D-572: the 95-of-126 floor. D-640: the FB 2022-06-08 / META 2022-06-09 named-date challenge (WITHHELD_BY_CHALLENGE) is deleted: Meta's bars are one provider record across the rename (`:439-440`). D-641: an unordered bar is read as delivered, AS_CAPTURED, no longer INVALID_REQUIRED_INPUT.
- **Remaining withholdings without a ground:** none (every reason above has its census ground, `guard-census.tsv`).
- **State:** BUILT, NOT VERIFIED ON A REAL DAY. Since eng-rel2: D-640 (label `@4-D-640`; was `@3-D-572`), D-641 (AS_CAPTURED; untested until a real day: no unordered bar in the store), D-849 (BREAK_IN_SERIES, rides `@4-D-640`; untested until a real day: no bar without a usable factor seen).
- **Disagreements:** none.

### PATH-L01: Gap and intraday decomposition
- **Method:** `PATH-L01-RAW-PATH-HCONTEXT5-CAP126@5-D-640` (`h3-asset/src/h4_path.rs:15`). Layer: base. Reader: `EXPORT` (`vyreon-sensors/src/lib.rs:185`). No private roles.
- **Measures:** T's gap ln(O_T/C_{T−1}) and intraday return ln(C_T/O_T) on the window's D-024 basis (`h3-path/src/lib.rs:131-144`); for each, the five-session change (difference, `:145-151`), its CAP126 magnitude percentile (ties half) with count, start, end and reference, and the bounded continuation against the change at T−5 (`:164-221`). Their sum equals the adjusted r1 to D-580's bound γ_8·(1 + |gap| + |intraday| + |r1|) (D-641; `:397-408`); P01's raw r1 agrees with PATH's to γ_4·(1 + |r1|) (D-703; `h3-asset/src/path_candidate.rs:4-16`); beyond either is an engine defect that faults the slot. Unit: log return.
- **Standard:** the decomposition r1 = gap + intraday is arithmetic; the resolution bound is Higham's γ_k (D-580, from memory); percentile and continuation as VS-P01 (D-572, D-083).
- **Inputs:** Intrinio daily stock prices; parent VS-P01 (`vyreon-graph/src/lib.rs:80`); span 132 endpoints for the gap, 131 for the intraday (`h3-path/src/lib.rs:161-163`).
- **Qualifiers and observations:** BELOW_75_COMPLETE on a supported percentile under 75% of (126 − members before the listing advanced by 6) (`h3-path/src/result.rs:146-147`; `h3-asset/src/h4_path.rs:64-67`). AS_CAPTURED on a supported current value that reads an unordered bar (T's, and T−1's for the gap; D-641; `h3-path/src/lib.rs:166-174`).
- **Undefined on the day:** continuation ZERO_DENOMINATOR on an exactly zero prior change, own exact-zero test (`:206`), conditional (6.0 (h)) on the prior change; DEGENERATE_INPUT for a non-finite level or change (`:120-122`); percentile INSUFFICIENT_ELIGIBLE with no eligible member (`:201`). Non-finite elsewhere: RFC 8785 (ENGINE FAULT).
- **Absent:** NO_PRIOR_HISTORY (no bar for the session or its predecessor, `:124`, `:129`); INVALID_REQUIRED_INPUT (a price that is not a positive number on the window basis, `:111-116`, `:125`); set C. The intraday return reads its own bar only, so a listing's first session publishes it (D-640, `:133-138`).
- **Not applicable:** none.
- **Retired here:** D-572: the 95-of-126 floor. D-640: the FB/META named-date challenge. D-641: an unordered bar no longer withholds its levels; the 1e-12 identity tolerance replaced by D-580's bound. D-703: P01/PATH return agreement on D-580's bound (was 1e-12).
- **Remaining withholdings without a ground:** none in the reasons. A window whose bars carry two provider security ids fails the whole slot (`h3-path/src/lib.rs:376-379`, ENGINE_FAULT) where VS-P01 states IDENTITY_CONFLICT per session (open point, section 7).
- **State:** BUILT, NOT VERIFIED ON A REAL DAY. Since eng-rel2: D-640 (label `@5-D-640`; was `@4-D-572`; tested on Intrinio's META June 2022 page and ETHA's first session, `h3-path/tests/rename_and_listing.rs` per D-640), D-641 (AS_CAPTURED and the identity bound; untested until a real day), D-703 (untested until a real day: no disagreement has occurred).
- **Disagreements:** none. The label says RAW-PATH; the levels read the window's adjusted basis (`h3-path/src/lib.rs:358-359`; D-024), a naming point only.

### PATH-L02: Current raw bar range
- **Method:** `PATH-L02-RAW-PATH-HCONTEXT5-CAP126@5-D-640` (`h3-asset/src/h4_path.rs:27`). Layer: base. Reader: `EXPORT_TEXT` (`vyreon-sensors/src/lib.rs:186`). No private roles.
- **Measures:** T's log high-low range ln(H_T/L_T) (`h3-path/src/lib.rs:136`); its five-session change as a log ratio ln(range_T/range_{T−5}) (`:152-155`); the CAP126 magnitude percentile, count, start, end, reference and bounded continuation of that change (`:164-221`). Unit: log return; change dimensionless.
- **Standard:** the log high-low range is Parkinson's (1980) range input (from memory, not re-read); the context as VS-P01 (D-572, D-083).
- **Inputs:** Intrinio daily stock prices; parent VS-P01 (`vyreon-graph/src/lib.rs:81`); span 132 endpoints (`h3-path/src/lib.rs:161-163`).
- **Qualifiers and observations:** BELOW_75_COMPLETE as PATH-L01, members before the listing advanced by 5 (`h3-asset/src/h4_path.rs:66-67`). AS_CAPTURED on a range read from an unordered bar (D-641; `h3-path/src/lib.rs:166-174`, `result.rs:272`); a negative range (high below low) publishes only with it (`result.rs:575-576`).
- **Undefined on the day:** the change, through `h1_numerics::domain::div` and `ln` (D-584 (4); `h3-path/src/lib.rs:152-155`): ZERO_DENOMINATOR for a zero range at T−5, LOG_OF_NON_POSITIVE for a zero range at T; continuation ZERO_DENOMINATOR on an exactly zero prior change (`:206`), conditional (6.0 (h)); DEGENERATE_INPUT on a non-finite value; percentile INSUFFICIENT_ELIGIBLE with none eligible (`:201`). Non-finite elsewhere: RFC 8785 (ENGINE FAULT).
- **Absent:** NO_PRIOR_HISTORY, INVALID_REQUIRED_INPUT (a price that is not a positive number); set C.
- **Not applicable:** none.
- **Retired here:** D-572: the 95-of-126 floor. D-641: an unordered bar no longer withholds its range.
- **Remaining withholdings without a ground:** none in the reasons; a mixed provider security id in the window faults the slot (`h3-path/src/lib.rs:376-379`), as PATH-L01.
- **State:** BUILT, NOT VERIFIED ON A REAL DAY. Since eng-rel2: D-640 (label `@5-D-640`, shared with PATH-L01; its definition otherwise unchanged by D-640), D-641 (AS_CAPTURED; untested until a real day). D-584 (4) (the log of a zero range) is in eng-rel2; no real zero-range day is known: untested.
- **Disagreements:** none.

### PATH-L03-L07: W21 close-path geometry
- **Method:** `PATH-L03-L07-W21-RAW-PATH-HCONTEXT5-CAP126@5-D-708` (`h3-asset/src/h4_daily_owner.rs:306`). Layer: base. Reader: `EXPORT`, `qv_hhi` PERSIST (`vyreon-sensors/src/lib.rs:187`).
- **Measures:** Over the 21-session window ending at T (22 closes, 21 log increments r_i) on the window's D-024 basis (`h3-path/src/w21.rs:497-499`), read on the bars present (D-708; `:67-114`, `:508-523`): current drawdown ln(C_T/running peak) and maximum drawdown (the most negative ln(C/running peak)) from the closes present (from one, T's); net-to-gross |Σr|/Σ|r|; positive quadratic-variation share Σ_{r>0} r²/Σr²; largest-increment share max r²/Σr²; QV time centroid Σ((i+0.5)/21)·r_i²/Σr², each increment at its own session's place; QV HHI Σr⁴/(Σr²)²; the five ratios from the one-session returns present (both closes present; from one). Each base role states its count (`expected_count` 22 closes or 21 returns, less the window's sessions before the series where the caller established its start; `eligible_count`; minimum 1; `w21.rs:515-523`, `w21_result.rs:226-230`). For the first six, the five-session change (difference), its CAP126 magnitude percentile (ties half) with count, start, end, reference, and the bounded continuation (`w21.rs:284-370`). Units: log return (drawdowns) and dimensionless.
- **Standard:** maximum drawdown as the peak-to-trough decline (market convention, here in log terms); net-to-gross is Kaufman's efficiency ratio on log increments (from memory, not re-read); the QV shares and HHI are Vyreon's own (D-106). A five-session change compares both endpoints on one window basis (`w21.rs:497-499`; D-582 D-106 2.10).
- **Inputs:** Intrinio daily stock prices; parent VS-P01 (`vyreon-graph/src/lib.rs:82`).
- **Qualifiers and observations:** on a base role, PARTIAL_SAMPLE where a member is missing and BELOW_75_COMPLETE under 75% of the members (D-708; `w21_result.rs:575-587`); BELOW_75_COMPLETE on a supported percentile under 75% of (126 − members before the listing advanced by 26) (`w21_result.rs:111-112`; `h3-asset/src/h4_daily_owner.rs:338`). No AS_CAPTURED (an unordered bar is read as delivered, unmarked; finding in section 7).
- **Undefined on the day:** net-to-gross when Σ|r| is not positive, the four QV ratios when Σr² is not positive (a flat path): ZERO_DENOMINATOR by own exact test (`w21.rs:96-110`); a change touching such a level states it too; continuation ZERO_DENOMINATOR on an exactly zero prior change (`:340-353`), conditional (6.0 (h)) on the prior change (core's role row; core's sensor-level row also counts the flat-path ZERO_DENOMINATOR of net-to-gross and the QV ratios as conditional, section 0); DEGENERATE_INPUT on a non-finite change (`:291`); percentile INSUFFICIENT_ELIGIBLE with none eligible (`:354-360`). −0 publishes +0 (`bounded_continuation`, D-580). Non-finite elsewhere: RFC 8785 (ENGINE FAULT).
- **Absent:** NO_PRIOR_HISTORY (no return present in the window, or a session before the calendar's 21st; `w21.rs:96`, `:519`); INVALID_REQUIRED_INPUT (T's own bar has a price that is not a positive number, `:519`); set C. A session without a bar, or with such a price, inside the window is a missing sample, never bridged (D-708; `:510-513`).
- **Not applicable:** none.
- **Retired here:** D-572: the 95-of-126 floor. D-708: the 22-consecutive-bar requirement; a missing or unpriced session inside the window no longer withholds the window whole. D-734: no consecutive-gap limit (none exists; DECISIONS only).
- **Remaining withholdings without a ground:** none in the reasons; a mixed provider security id in the window faults the slot (`w21.rs:397`), as PATH-L01.
- **State:** BUILT, NOT VERIFIED ON A REAL DAY. Since eng-rel2: D-708 (label `@5-D-708`; was `@4-D-572`): tested on ETHA's first 113 sessions (`h3-path/tests/rename_and_listing.rs` per D-708); a missing session inside a window is untested until a real day (no bar gap in the store, D-645). D-786 (3): the reference suite reads a window across a missing session on the bars present (DECISIONS only).
- **Disagreements:** none against a decision; the exact-zero tests are D-580's ZeroDenominator only where the zero is exact (the resolution test of a computed prior change is OWED, D-580's register; D-584 (5) judged the exact test equal to the policy's on every real day).

### VS-P03: Rolling realized-variation estimator family
- **Method:** `VS-P03-FIVE-ESTIMATOR-W5-W10-W21-W42-NUMPYVAR212@6-D-708` (`h3-asset/src/h4_daily_owner.rs:136`). Layer: base. Reader: `EXPORT` (`vyreon-sensors/src/lib.rs:188`). No private roles.
- **Measures:** Five annualised volatility estimators, each √(252·v) over windows of 5, 10, 21 and 42 sessions ending at T on the window's D-024 basis (`h3-p03/src/lib.rs:101-152`; `production.rs:307-345`): close-to-close v = mean(ln(C_t/C_{t−1})²) (zero mean); Parkinson mean(ln(H/L)²)/(4 ln 2); Garman-Klass mean(½ln(H/L)² − (2 ln 2 − 1)ln(C/O)²); Rogers-Satchell mean(ln(H/O)ln(H/C) + ln(L/O)ln(L/C)); Yang-Zhang var₁(overnight) + k·var₁(open-to-close) + (1−k)·RS, k = 0.34/(1.34 + (n+1)/(n−1)), var₁ NumPy's ddof = 1. Each window rests on the one-session returns present in it (a session's bar and its prior session's both present and priced; from one; D-642, D-708; `production.rs:180-193`), its count beside it (`returns`, `production.rs:331`). For CC.W21: the five-session change ln(σ_T/σ_{T−5}), its CAP126 magnitude percentile with count, start, end, reference, and the bounded continuation (`production.rs:79-160`), each session's CC.W21 on the returns its window holds (`:346-350`). Unit: annualised log-return volatility.
- **Standard:** Parkinson (1980), Garman and Klass (1980), Rogers and Satchell (1991), Yang and Zhang (2000) (from memory, not re-read); annualisation by 252 sessions (market convention); the context as VS-P01.
- **Inputs:** Intrinio daily stock prices; parent VS-P01 (`vyreon-graph/src/lib.rs:83`).
- **Qualifiers and observations:** on an estimate, PARTIAL_SAMPLE where returns of members are missing, BELOW_75_COMPLETE under 75% of them, AS_CAPTURED where the window holds an unordered bar (D-708, D-641; `production.rs:319-340`; validator `production_result.rs:521-528`); the sessions before the series are not members (D-572 H1, D-642). BELOW_75_COMPLETE on the supported CC.W21 percentile under 75% of (126 − members before the listing advanced by 26) (`production_result.rs:455`; `h3-asset/src/h4_daily_owner.rs:168`).
- **Undefined on the day:** an estimator whose variance estimate is negative (Garman-Klass and Yang-Zhang can be) or non-finite is withheld NUMERICAL_DOMAIN (`h3-p03/src/lib.rs:147-150`; `production.rs:330`): a square root of a negative number (D-580's SqrtOfNegative), stated NUMERICAL_DOMAIN by own test; Yang-Zhang on one return ZERO_DENOMINATOR (n − 1 = 0; D-642; `production.rs:329`); the CC.W21 change through `domain::div` and `ln` (D-584 (4); `production.rs:79-86`), ZERO_DENOMINATOR when σ_{T−5} is 0 and LOG_OF_NON_POSITIVE when σ_T is 0; continuation ZERO_DENOMINATOR on an exactly zero prior change (`:127`), conditional (6.0 (h)); percentile INSUFFICIENT_ELIGIBLE with none eligible (`:148`). Non-finite elsewhere: RFC 8785 (ENGINE FAULT).
- **Absent:** NO_PRIOR_HISTORY (no return present in the window, `production.rs:191`); INVALID_REQUIRED_INPUT (T's own bar has a price that is not a positive number, `:189`); set C.
- **Not applicable:** none.
- **Retired here:** D-572: the 95-of-126 floor. D-641: an unordered bar no longer withholds the windows holding it (AS_CAPTURED instead). D-642: the first sessions after a listing publish from one return. D-708: one missing session no longer withholds the window whole.
- **Remaining withholdings without a ground:** none in the reasons; a mixed provider security id in the window faults the slot (`production.rs:217`), as PATH-L01.
- **State:** BUILT, NOT VERIFIED ON A REAL DAY. Since eng-rel2: D-641, D-642 (`@5-D-642`, tested on ETHA's first sessions 2024-07-23..12-31), D-708 (label `@6-D-708`; a missing session inside a window untested until a real day: no bar gap in the store, D-645). D-786 (3): the reference suite reads a window across a missing session on the bars present (DECISIONS only).
- **Disagreements:** a negative variance estimate is labelled NUMERICAL_DOMAIN, not D-580's SQRT_OF_NEGATIVE (`h3-p03/src/production.rs:330`); both are UNDEFINED ON THE DAY in core, so no count moves.

### VS-P07: Underlying reported activity
- **Method:** `VS-P07-RAW-VOLUME-PRIOR63-HIST63@4-D-642` (`h3-asset/src/h4_daily_owner.rs:195`). Layer: base. Reader: `EXPORT` (`vyreon-sensors/src/lib.rs:189`). No private roles.
- **Measures:** T's reported share volume and its log ratio to the median of the prior 63 sessions' delivered volumes, ln(V_T/median), the median of the priors present (from one; the mean of the two middle values on an even count; D-642; `h3-p07/src/production.rs:92-126`); both as 63-session history arrays ending at T (`:155-170`). The ratio states its count (`eligible_count` the priors in the median, `expected_count` 63 less the priors before the listing, minimum 1; `production_result.rs:118-125`). Volumes on the window's split-consistent D-024 basis (`production.rs:133`). Units: shares; dimensionless.
- **Standard:** Vyreon's own convention (relative volume against a 63-session prior median; none published).
- **Inputs:** Intrinio daily stock prices (volume field); parent VS-P01 (`vyreon-graph/src/lib.rs:84`).
- **Qualifiers and observations:** BELOW_75_COMPLETE on a supported ratio under 75% of its members (D-642; `production_result.rs:118-125`, validator `:304-310`; `h3-asset/src/h4_daily_owner.rs:222`).
- **Undefined on the day:** ratio ZERO_DENOMINATOR when the median is 0 (`production.rs:114-116`); LOG_OF_NON_POSITIVE when T's volume is 0 over a positive median (D-584 (4); `:117-120`); NUMERICAL_DOMAIN on a non-finite log (`:121-124`); own exact tests. Non-finite elsewhere: RFC 8785 (ENGINE FAULT).
- **Absent:** volume MISSING_REQUIRED_INPUT (null or missing field, or no bar, `:55`, `:159-161`); INVALID_REQUIRED_INPUT (negative, or an invalid field, or marked by an unknown split ratio, `:50-56`; `h3-p01/src/lib.rs:48-55`); the ratio takes T's volume's reason, or with no usable prior volume the first prior's reason or NO_PRIOR_HISTORY (`production.rs:101-108`); set C.
- **Not applicable:** none.
- **Retired here:** D-642: the ratio needed all 63 priors present and withheld ZERO_DENOMINATOR on any zero prior; now a prior not delivered or not usable is outside the median and a zero prior is a member.
- **Remaining withholdings without a ground:** none in the reasons; a mixed provider security id in the window faults the slot (`production.rs:148-152`), as PATH-L01.
- **State:** BUILT, NOT VERIFIED ON A REAL DAY. Since eng-rel2: D-642 (label `@4-D-642`; was `@3-D-584`; tested on ETHA's first sessions). The zero-volume path (D-584 (4)) is untested: no real zero-volume day of the 64 is known.
- **Disagreements:** none.

### SAI-PD01: Multi-horizon price displacement
- **Method:** `SAI-PD01-ADJUSTED-ROBUST-CAP126@6-D-794` (`h3-asset/src/h4_daily_owner.rs:247`). Layer: base. Reader: `EXPORT`, `scale` prefix EXPORT_OBSERVATION (`vyreon-sensors/src/lib.rs:190`). No private roles.
- **Measures:** For horizons h = 1, 5, 21: u_h = ln(C_T/C_{T−h}) on adjusted closes on the window basis (`h3-pd01/src/production.rs:70-101`, `:301`), standardised against the h-displacements ending at the 126 sessions before T: z_h = (u_h − median)/(1.4826·MAD) (`:142-163`); `max_abs_z` the largest |z_h| and `argmax_horizon` its h (ties to the shorter, `:194-200`, `:310-332`); per horizon the count, start, end and reference array. 20 roles (D-643). Unit: standardised score.
- **Standard:** the robust z with the MAD scaled by 1.4826 = 1/Φ⁻¹(0.75) (Iglewicz and Hoaglin 1993, as D-572 cites it; from memory, not re-read); the MAD's resolution at D-580's γ_4 bound (Higham, from memory); the horizons and the reduction are Vyreon's own.
- **Inputs:** Intrinio daily stock prices; parent VS-P01 (`vyreon-graph/src/lib.rs:85`).
- **Qualifiers and observations:** BELOW_75_COMPLETE on a supported z_h under 75% of (126 − members before the listing advanced by h) (`production_result.rs:132`; `h3-asset/src/h4_daily_owner.rs:280`); `max_abs_z` and `argmax_horizon` carry it when any horizon does (`production_result.rs:137`). OBSERVATION: each horizon's scale 1.4826·MAD, `SAI-PD01.scale.z1/z5/z21`, present exactly where its z is, absent with the z's reason (D-643; `production_result.rs:220-226`, `:642-649`).
- **Undefined on the day:** z_h DEGENERATE_INPUT when the MAD is at or below γ_4 times the largest |u| (a zero scale to the instrument, D-643; `production.rs:147-152`, `:166-167`), over two or more references; NUMERICAL_DOMAIN when u or z is non-finite (`:96-100`, `:168-169`); the reduction states the first of its horizons' reasons in a fixed order (`:318-331`). Core counts PD01's DEGENERATE_INPUT UNDEFINED ON THE DAY (C-211). Non-finite elsewhere: RFC 8785 (ENGINE FAULT).
- **Absent:** z_h INSUFFICIENT_ELIGIBLE under two eligible references (D-794; `production.rs:10`, `:164-165`); NO_PRIOR_HISTORY (`:79`, `:124`), INVALID_REQUIRED_INPUT (an adjusted price that is not positive, `:89-91`), MISSING_REQUIRED_INPUT (reduction order); set C.
- **Not applicable:** none.
- **Retired here:** D-572: the 95-of-126 floor. D-641: an unordered bar no longer withholds its displacement (`production.rs:88`). D-643: a sub-resolution MAD no longer yields a z of rounding noise.
- **Remaining withholdings without a ground:** none in the reasons; a mixed provider security id faults the slot (`production.rs:264-266`), as PATH-L01.
- **State:** BUILT, NOT VERIFIED ON A REAL DAY. Since eng-rel2: D-643 (`@5-D-643`; the scale tested on real windows, the sub-resolution branch untested: no real case, the store's 20,646 supported z reach |z| 10.83 per D-643), D-794 (4) (label `@6-D-794`: under two eligible INSUFFICIENT_ELIGIBLE, was DEGENERATE_INPUT; untested until a real day).
- **Disagreements:** none against a decision. Two robust-z scales stand in the engine: PD01's 1.4826·MAD alone and DLM-UNUSUALNESS's max(1.4826·MAD, q90/1.6449) (D-572's "scale of record"); stated for the family review. No AS_CAPTURED on a displacement read from an unordered bar (section 7).

### VS-O01: Delivered lattice topology
- **Method:** `VS-O01-STRICT-LATTICE-TYPE7@4-D-794` (`h3-asset/src/h4_quality.rs:881`). Layer: base. Reader: `EXPORT` (`sensors:191`). No private roles.
- **Measures:** The standard contracts' lattice: delivered eligible rows, unique contracts, roots, rights, native expiries and raw strikes; per (root, expiry) cell the count of gaps between adjacent unique strikes and their minimum, type-7 p25, median, p75, p90 and maximum (`h3-o01/src/lib.rs:134-219`). Rows absent for their identity are delivered rows counted apart (D-601; `:110-114`). Unit: counts; strike.
- **Standard:** type-7 quantiles (Hyndman and Fan 1996; from memory, not re-read); the lattice description is Vyreon's own.
- **Inputs:** the option input above; parents VS-Q01, VS-Q03, VS-Q04 (`graph:86`).
- **Qualifiers and observations:** none.
- **Undefined on the day:** an expiry listing one strike on a day whose every row was admitted has no consecutive pair: its summary ONE_LISTED_STRIKE, its count 0 published (D-794; `h3-o01/src/lib.rs:28-36`, `:199-206`; `result.rs:18`, `:179`); core classes it UNDEFINED ON THE DAY (C-211). Non-finite: RFC 8785 (ENGINE FAULT).
- **Absent:** EMPTY_DELIVERED_POPULATION (`lib.rs:139-143`); the summary of a one-strike expiry INSUFFICIENT_ELIGIBLE when a row of the day was not admitted (it could have been the other strike, D-794; `lib.rs:203-204`); the strike roles (unique strikes and both gap roles) PROVIDER_STRIKE_LABELS when the sealed source states that fault or carries `OBSERVED_LABELS_OF_ANOTHER_INSTRUMENT` (P-11) (D-586 O1; `probe.rs:20-23`, `result.rs:293-311`, `h3-asset/src/h4_quality.rs:920`); set C.
- **Not applicable:** a (root, expiry) cell of the rectangular axes with no strike (`lib.rs:148-157`), and the gap roles of a delivery of adjusted-root rows only (D-478; `result.rs:264-271`): both unreachable since D-581 keeps one root in the book; both are decided from the day's own data, which census 6.0 (d) counts ABSENT.
- **Retired here:** D-575 4.10.9: D-391's book-level strike-label fault (5%); D-601 (E54.3): one row failing identity no longer faults the slot; D-823 (X89): `converted_code` and its branches deleted (no converted row since D-581).
- **Remaining withholdings without a ground:** none by the census (PROVIDER_STRIKE_LABELS: OTHER-INSTRUMENT). Its breadth: on a P-11 day every expiry's strike roles are withheld though the P-11 file's rows are already absent from the book; D-586 O1 says a per-(root, expiry) withholding is narrower and not built (section 7).
- **State:** BUILT, NOT VERIFIED ON A REAL DAY; changed since eng-rel2 by D-586 O1 (P-11; label `@3-D-586`), D-601, D-794 (ONE_LISTED_STRIKE; label `@4-D-794`), D-823. D-794 untested on a body until a real day; D-586 O1 tested on AVGO 2024-07-15 (D-586).
- **Disagreements:** none.

### VS-O02: Reported OI scale and concentration
- **Method:** `VS-O02-CURRENT-NATIVE-CELL-OI+H-CONTEXT5@8-D-601` (`h3-asset/src/h4_o02.rs:28`); the history-endpoint body keeps `VS-O02-CURRENT-NATIVE-CELL-OI@1` (`h4_history_endpoint.rs:507`). Layer: base. Reader: `EXPORT` (`sensors:192`). No private roles.
- **Measures:** Over the standard contracts' native cells (root, right, strike, expiry) weighted by reported open interest (`h3-o02/src/lib.rs:153-277`): counts delivered / eligible / missing / invalid / explicit zero (a row absent for its identity counts invalid, D-601, `:160-167`); the reported OI total; call and put shares; cell HHI Σs²; effective count 1/HHI; top share; normalised Shannon entropy −Σ s ln s / ln(n positive) (`:259-276`); `adjusted_root_rows` (the rows the source kept apart under adjusted roots) and `snapshot_active_absent` (the snapshot's active contracts the chain lacks), both measured counts beside any fault (D-619; `:146-152`; `result.rs:208-218`). Context for the total (five-session log ratio) and the HHI (five-session difference): the change, its CAP126 magnitude percentile (ties half) with count, start, end, reference, and the bounded continuation (`history.rs:200-330`). Across a clean n-for-1 split every total through the ex-date is multiplied by n (D-161; D-588 O2: the ex-date's total is OCC's start-of-day count, so it is put in today's units too; `h3-asset/src/h4_o02.rs:213-228`); `adjustment_note` beside the readings (D-575 4.10.10; `:193`). Units: open-interest contracts; dimensionless.
- **Standard:** the Herfindahl-Hirschman index and its inverse as an effective count (US Horizontal Merger Guidelines; from memory, not re-read); normalised entropy H/ln n (Shannon; from memory); OCC By-Laws Art. VI §11A for the split factor (D-575, not re-read here). Open interest dated T is OCC's start-of-day count, the previous close's (D-026, D-581; from memory).
- **Inputs:** the option input above; parents VS-Q01, VS-Q03, VS-Q04 (`graph:87`); history: the asset's own VS-O02 history-endpoint bodies of the 131 sessions before T, each verifying its own source (D-409; D-736 (a) keeps it).
- **Qualifiers and observations:** LOWER_BOUND on `reported_oi_total` where some rows state a count and some do not, beyond the ex-date's uncounted image rows, or where the source records an undelivered series (D-575 4.3.1, D-586 O4 and O7; `lib.rs:255`; `result.rs:176-178`); BELOW_75_COMPLETE on a supported percentile under ceil(0.75 × (126 − members before the option series start)) (D-572; `temporal_result.rs:126-127`; `h4_o02.rs:178-180`). `adjusted_root_rows` is not marked OBSERVATION in this body (section 7).
- **Undefined on the day:** the shares and concentrations ZERO_ELIGIBLE_OI_MASS when the total is 0 (0/0; `result.rs:196-197`); the normalised entropy ZERO_DENOMINATOR for one positive cell (ln 1 = 0; D-601 E54.7; `lib.rs:265-270`, `result.rs:198-200`); the total's change through `domain::div` and `ln` (D-584 (4); `history.rs:231-239`): ZERO_DENOMINATOR when T−5's total is 0, LOG_OF_NON_POSITIVE when T's is 0; continuation ZERO_DENOMINATOR on an exactly zero prior change (`history.rs:261-272`), conditional (6.0 (h), D-584 (5)); percentile INSUFFICIENT_ELIGIBLE with none eligible (`:306`). Non-finite: RFC 8785 (ENGINE FAULT).
- **Absent:** PROVIDER_OI_INCOMPLETE on the total and its six shares and concentrations when no row states a count (null, invalid or cleared, any mix); the four row counts publish (D-601 E52a; `lib.rs:252-254`, `result.rs:166-167`); EMPTY_DELIVERED_POPULATION; PROVIDER_INPUT_MISSING for a history session not delivered (`h4_o02.rs:139-141`); NO_PRIOR_HISTORY before the series; WITHHELD_BY_CHALLENGE on members before a CORPORATE_ACTION history terminal and on the HHI before an ex-date whose split merged two cells (another partition, `h4_o02.rs:213-228`); `reference_start`/`reference_end` with no eligible member WITHHELD_BY_CHALLENGE when a member was cut by an adjustment's terminal, else NO_PRIOR_HISTORY (D-601 X1; `temporal_result.rs:146-147`); set C.
- **Not applicable:** none.
- **Retired here:** D-572: the 95-of-126 floor; D-575: the 1% unknown-mass gate (now LOWER_BOUND), an ex-date endpoint compared as measured; D-601: the row counts on a fault day publish, the one-cell entropy is no longer a published 0, one row failing identity no longer faults the slot; D-588 O2: the ex-date total no longer off by ln n; D-586 O4: no false LOWER_BOUND from the ex-date's image rows.
- **Remaining withholdings without a ground:** none (census: PROVIDER_OI_INCOMPLETE MIXED, D-167 OTHER-INSTRUMENT and D-255 ABSENT; WITHHELD_BY_CHALLENGE OTHER-INSTRUMENT).
- **State:** BUILT, NOT VERIFIED ON A REAL DAY; changed since eng-rel2 by D-584 (4)/(5), D-586 O4/O7 (label `@7-D-586`), D-588 O2, D-601 (label `@8-D-601`), D-603 (kernel contract states MIN1), D-619 (two roles, riding @8). Untested until a real day: E52a (no frozen book with every count unreported), E54.7 (no real one-cell book), X1 (no frozen AVGO 2024-07-15 body), D-619's nonzero `snapshot_active_absent`.
- **Disagreements:** (1) D-575's "Not built": the shares over a partial (LOWER_BOUND) book carry no qualifier (`result.rs:182-201`). (2) D-619 states `adjusted_root_rows` as visibility OBSERVATION; this body has no visibility field (section 7).

### VS-O03: OI marginal strike and DTE geometry
- **Method:** `VS-O03-WEIGHTED-MARGINALS-CHANGE5@7-D-794` (`h3-asset/src/h4_o03.rs:15`). Layer: base. Reader: `EXPORT` (`sensors:193`; D-843 deleted its dead `spot_log_moneyness` prefix). No private roles.
- **Measures:** For combined, call and put contracts with positive open interest, on the raw-strike and calendar-DTE axes: OI-weighted q10, q25, median, q75, q90 (cumulative-weight selection, `h1_numerics::weighted_quantile`; `h3-o03/src/lib.rs:196-234`) and the OI shares at or below q10 and at or above q90 (`:210-222`); 42 roles. The call and put raw-strike medians' five-session change ln(median_T/median_{T−5}) (`production.rs:272-310`). Open interest is OCC's start-of-day count: with T the ex-date nothing is translated (both endpoints on the old codes); with T−5 the ex-date, or an image adjustment in between, T−5's strikes are translated through the image (`h3-asset/src/h4_o03.rs:14`, `:144-148`, `:162-170`; D-586 O2). Units: strike; calendar days; dimensionless.
- **Standard:** weighted inverse-CDF quantile (Hyndman and Fan type 1 in weighted form; from memory, not re-read); translation through OCC By-Laws Art. VI §11A(d)(i),(h) and Rule 2803 (D-581; not re-read).
- **Inputs:** the option input above at T and T−5; T's and the ex-date's daily bars for a split's factor; parents VS-O02, VS-P01, VS-Q01, VS-Q03, VS-Q04 (`graph:88`).
- **Qualifiers and observations:** ADJUSTMENT_IN_WINDOW on a supported change whose window [T−5, T] holds an adjustment, with or without an image (D-610; `production.rs:306-307`; `h3-asset/src/h4_o03.rs:424`); `adjustment_note` beside the body where T−5 was translated (D-619 (B4); `h4_o03.rs:448`).
- **Undefined on the day:** a population whose every admitted row states an open interest of 0: its seven roles ZERO_ELIGIBLE_OI_MASS (D-794; `production.rs:254-261`); the change through `domain::div` and `ln` (D-584 (4); `:285-290`): ZERO_DENOMINATOR when T−5's median is 0, LOG_OF_NON_POSITIVE for a non-positive ratio. Non-finite: RFC 8785 (ENGINE FAULT).
- **Absent:** EMPTY_DELIVERED_POPULATION (T or T−5 delivered empty); PROVIDER_OI_INCOMPLETE (a provider OI fault at an endpoint, `production.rs:257-258`, `:295`); INSUFFICIENT_ELIGIBLE (no positive weight with some rows not stating or not admitted, `:262`, `:296`); PROVIDER_INPUT_MISSING (T−5 not delivered, D-481; `:279`); set C.
- **Not applicable:** none.
- **Retired here:** D-581: the challenge of a change across an adjustment with an image (translated); D-610: the challenge of a change across an adjustment without an image (now published, named); D-601 (E54.3).
- **Remaining withholdings without a ground:** none.
- **State:** BUILT, NOT VERIFIED ON A REAL DAY; changed since eng-rel2 by D-584 (4), D-586 O2 (label `@5-D-586`), D-610 (label `@6-D-610`), D-794 (label `@7-D-794`), D-619 (B4) note and D-843 (label kept). D-610's qualifier on a published body untested until a real day; D-794 tested on ETHA 2025-04-11's first chain (D-794).
- **Disagreements:** none.

### VS-O04: Native-expiry OI allocation
- **Method:** `VS-O04-NATIVE-EXPIRY-TV-CAP126@7-D-601` (`h3-asset/src/h4_o04.rs:19`); the history-endpoint body keeps `VS-O04-NATIVE-EXPIRY-CURVE@2-D-517` (`h4_history_endpoint.rs:722`). Layer: base. Reader: `EXPORT`, `native_expiry.path_efficiency` PERSIST (`sensors:194`).
- **Measures:** Open interest per native expiry: expiry count, totals and shares, and the shares of five DTE bands 0-7, 8-30, 31-90, 91-180, 181+ (`h3-o04/src/lib.rs`); the five-session total-variation distance ½Σ|s_T − s_{T−5}| over the persistent set (expiries listed at T−5 still alive at T, D-028; `history_production.rs:117-143`); path efficiency TV(T, T−10)/(TV(T, T−5) + TV(T−5, T−10)) on its own support, expiries listed at T−10 and alive at T (D-042; `:235-266`); the TV's CAP126 magnitude percentile with count, start, end and reference (`production_result.rs`); `adjusted_root_rows` (D-619, role 12). Units: contracts; dimensionless.
- **Standard:** total-variation distance between discrete distributions (half the L1 distance; from memory); path efficiency is Vyreon's own (D-042).
- **Inputs:** the option input above; the asset's own VS-O04 curve endpoints of the 131 sessions before T; parents VS-O02, VS-Q01, VS-Q03, VS-Q04 (`graph:89`).
- **Qualifiers and observations:** BELOW_75_COMPLETE on a supported percentile under ceil(0.75 × (126 − members before the option series start)) (`production_result.rs:280`; `history_production.rs:47-50`). No qualifier on totals over rows of unknown count.
- **Undefined on the day:** shares ZERO_DENOMINATOR when the delivered totals are all 0 (`production_result.rs:149-153`); the TV NO_PERSISTENT_EXPIRY when the persistent set is empty (`history_production.rs:136`); efficiency ZERO_DENOMINATOR when both TVs are 0 (`:264`), conditional (6.0 (h), D-584 (5)); percentile INSUFFICIENT_ELIGIBLE with none eligible (`:314`). Non-finite: RFC 8785 (ENGINE FAULT).
- **Absent:** PROVIDER_OI_INCOMPLETE (no row states a count, `production_result.rs:268`; or an expiry of unknown open interest inside the support a TV or the efficiency reads, D-517, D-601 E52c; `history_production.rs:100-113`, `:129`, `:253-256`); expiry roles INSUFFICIENT_ELIGIBLE with no expiry holding open interest (`production_result.rs:147`); EMPTY_DELIVERED_POPULATION; PROVIDER_INPUT_MISSING (a history session not delivered); NO_PRIOR_HISTORY and WITHHELD_BY_CHALLENGE (members before a CAPTURED_HISTORY_START or CORPORATE_ACTION terminal; an empty reference names WITHHELD_BY_CHALLENGE where a member was cut by an adjustment's terminal, else NO_PRIOR_HISTORY, D-601 X1, `production_result.rs:654-658`); set C.
- **Not applicable:** none.
- **Retired here:** D-572: the 95-of-126 floor; D-575 4.10.3: an ex-date endpoint compared as measured; D-601 E52c: an unknown expiry outside the efficiency's own support no longer withholds it; D-601 E54.3.
- **Remaining withholdings without a ground:** none (census: NO_PERSISTENT_EXPIRY undefined).
- **State:** BUILT, NOT VERIFIED ON A REAL DAY; changed since eng-rel2 by D-584 (5), D-601 (label `@7-D-601`), D-603 (kernel contract MIN1), D-612 E26 (a first listing's delivered 0 kept: NVDA 2024-06-21 reads the expiry, D-612), D-619 (role, riding @7). E52c and X1 untested until a real day.
- **Disagreements:** D-619 states `adjusted_root_rows` as visibility OBSERVATION; this body has no visibility field (section 7).

### VS-OIJ01: Joint reported-OI field
- **Method:** `VS-OIJ01-JOINT-GRID-CMI-COMPAT-TV-CONTEXT5@7-D-692` (`h3-asset/src/h4_oij01.rs:17`); the history-endpoint body keeps `VS-OIJ01-JOINT-FIELD@1` (`h4_history_endpoint.rs:883`). Layer: base. Reader: `EXPORT` (`sensors:195`). No private roles.
- **Measures:** The open-interest distribution on a fixed 2 × 5 × 5 grid: right; log moneyness k = ln(K/S) against T's raw close, bands at −0.15, −0.05, 0.05, 0.15; DTE bands at 7, 30, 90, 180 days (`h3-oij01/src/lib.rs:15-31`): the 50 cell probabilities and the three marginals, cell HHI, effective count 1/HHI, and the conditional mutual information I(moneyness; DTE | right) in nats (`:195-228`); on an image ex-date each old code's start-of-day open interest is binned at its image strike (D-588 O1; `:172-174`, `:282-285`, `:335`); against T−5: the joint, right, moneyness and DTE total-variation distances and the residual joint − max of the three, published as computed (D-692; `deformation.rs:182-203`); the joint TV's CAP126 magnitude percentile with count, start, end and reference; `adjusted_root_rows` (D-619, role 20).
- **Standard:** conditional mutual information (Cover and Thomas, *Elements of Information Theory*; from memory, not re-read); total-variation distance (half L1); the grid and the compatibility rule are Vyreon's own (D-001).
- **Inputs:** the option input above; T's raw close (VS-P01); the asset's own current fields of the 131 sessions before T (132 sources, D-603); parents VS-O02, VS-P01, VS-Q01, VS-Q03, VS-Q04 (`graph:90`).
- **Qualifiers and observations:** BELOW_75_COMPLETE on a supported percentile under ceil(0.75 × (126 − members before the option series start)) (`production_result.rs:474`). No qualifier on a field built from some rows of unknown count (counted only).
- **Undefined on the day:** a book with contracts and no positive open interest: ZERO_ELIGIBLE_OI_MASS (D-256; `deformation.rs:141-143`, `production_result.rs:520`); NO_PERSISTENT_EXPIRY when no expiry is common to both endpoints (`deformation.rs:173`); percentile INSUFFICIENT_ELIGIBLE with none eligible (`history.rs:190`). A negative CMI within γ_k of its terms' absolute sum (k = 6 per term plus the additions) is 0 to the instrument and publishes 0; beyond it an engine fault (D-602; `lib.rs:235-248`). A residual below 0 within resolution (k = 199) publishes as computed; a TV above 1 beyond γ_99 is an engine fault (D-602, D-692; `deformation.rs:190-196`). Non-finite: RFC 8785 (ENGINE FAULT).
- **Absent:** PROVIDER_OI_INCOMPLETE (no row states a count, `deformation.rs:140`, `production_result.rs:515`); EMPTY_DELIVERED_POPULATION; ENDPOINT_INVALID (an endpoint without a positive close or total, `deformation.rs:144-145`); GRID_CHANGED (the endpoints' field schemas differ: another definition, `:131-135`; census OTHER-INSTRUMENT); PROVIDER_INPUT_MISSING (history session not delivered); NO_PRIOR_HISTORY and WITHHELD_BY_CHALLENGE (members before a terminal; an empty reference names WITHHELD_BY_CHALLENGE where a member was cut by an adjustment's terminal, else NO_PRIOR_HISTORY: D-692 X23, `production_result.rs:484-485`); set C.
- **Not applicable:** none.
- **Retired here:** D-572: the 95-of-126 floor; D-575 4.10.3; D-601 (E54.3); D-602: the clamp of a CMI in (−1e-12, 0) and the TV's 1 + 1e-12, both replaced by D-580's resolution test; D-692: the residual's clamp at 0, and NO_ELIGIBLE_REFERENCE.
- **Remaining withholdings without a ground:** none.
- **State:** BUILT, NOT VERIFIED ON A REAL DAY; changed since eng-rel2 by D-588 O1 (image basis, riding), D-601, D-602 (label kept), D-603 (kernel contract), D-619 (label `@6-D-619`), D-692 (label `@7-D-692`). D-602 and D-692 untested until a real day (no real CMI or residual has reached a bound; no frozen body with an empty reference).
- **Disagreements:** D-619 states `adjusted_root_rows` as visibility OBSERVATION; this body has no visibility field (section 7).

### VS-O06: Reported-subset option-volume support
- **Method:** `VS-O06-REPORTED-VOLUME-SUBSET@8-D-794` (`h3-asset/src/h4_option_measure.rs:311`). Layer: base. Reader: default `PERSIST`: no role reaches readers (`sensors:196`).
- **Measures:** Each delivered row's volume state REPORTED (finite, ≥ 0, zero included) / UNREPORTED (null or missing) / INVALID (`h3-o06/src/lib.rs:226-232`); counts and the reported fraction; over the REPORTED rows with volume as the weight, VS-O02's summaries (total, shares, HHI, effective count, top share, entropy) and VS-O03's 42 marginals (through their accumulators, so D-601's admission applies); the delivered rows' start-of-day open interest in whole contracts (D-390); `adjusted_root_rows` (D-619, role 61) (`production_result.rs:140-270`). Units: counts; contracts; strike; days.
- **Standard:** as VS-O02 and VS-O03 with traded volume as the weight; none further. A null EOD volume is the provider's statement that the contract did not trade (D-025; settled by D-730 item 5).
- **Inputs:** the option input above (volume, open interest in whole contracts); parents VS-Q01, VS-Q03, VS-Q04 (`graph:91`).
- **Qualifiers and observations:** LOWER_BOUND on the reported-subset volume total where some rows' volume is unknown beside rows that state one, or the source records an undelivered series (D-575 4.3.4, D-586 O7; `lib.rs:220`, `production_result.rs:186-188`).
- **Undefined on the day:** `reported_nonmissing_fraction` ZERO_DENOMINATOR on an empty delivery (`production_result.rs:150-156`); the subset's shares ZERO_DENOMINATOR when the reported volume total is 0 and its entropy ZERO_DENOMINATOR for one positive cell (D-601 E54.7; `:206`); its marginals ZERO_ELIGIBLE_OI_MASS when every reported row's weight is 0 (D-794; `:234-237`). Non-finite: RFC 8785 (ENGINE FAULT).
- **Absent:** EMPTY_DELIVERED_POPULATION; PROVIDER_VOLUME_INCOMPLETE on every volume-derived number when every row's volume is unknown (`lib.rs:214`, `production_result.rs:263-270`; census ABSENT); the marginals INSUFFICIENT_ELIGIBLE with no positive reported volume otherwise; the whole-contract open interest PROVIDER_OI_INCOMPLETE (no row reports a count) or OPEN_INTEREST_CONTRACTS_NOT_STATED (`production_result.rs:246-254`); set C.
- **Not applicable:** none.
- **Retired here:** D-575 4.3.4: D-125's 1% unknown-volume gate and the session-wide volume faults (now LOWER_BOUND); D-586 O4: a null ex-date volume no longer made unknown (its false LOWER_BOUND); D-601 E54.7: the one-cell entropy no longer a published 0; D-758: the overlay's own volume fault deleted (it was never raised since D-575).
- **Remaining withholdings without a ground:** none.
- **State:** BUILT, NOT VERIFIED ON A REAL DAY; changed since eng-rel2 by D-586 O4/O7 (label `@6-D-586`), D-601 (label `@7-D-601`), D-619 (role), D-794 (label `@8-D-794`), D-758 (dead code). D-586 O4/O7 tested on EWJ 2025-12-16 and UNG 2024-06-10 (D-586).
- **Disagreements:** D-619 states `adjusted_root_rows` as visibility OBSERVATION; this body has no visibility field (section 7).

### VS-L01: Returned EOD option quote width
- **Method:** `VS-L01-TYPE7-WIDTH-CONTEXT5@5-D-601` (`h3-asset/src/h4_l01.rs:16`); the history-endpoint body keeps `VS-L01-TYPE7-WIDTH@1` (`h4_history_endpoint.rs:805`). Layer: base. Reader: `EXPORT` (`sensors:197`). No private roles.
- **Measures:** Over rows with a two-sided, non-crossed closing quote and a positive midpoint (locked included; a crossed quote, ask < bid, is counted invalid; `h3-l01/src/lib.rs:88-115`): eligible count and fraction; type-7 median and p90 of the absolute width ask − bid and of the relative width (ask − bid)/midpoint; the relative median's five-session change ln(m_T/m_{T−5}), its CAP126 magnitude percentile with count, start, end, reference, and the bounded continuation (`history.rs:200-260`; `history_production.rs:140-225`). A row absent for its identity counts invalid (D-601; `lib.rs:83-86`). Across a clean split the history is carried, relative widths needing no factor (D-575 4.10.3; `vyreon-cli/src/day.rs:121-124`). Units: quote currency; dimensionless.
- **Standard:** quoted spread and relative quoted spread to the midpoint (market microstructure convention, e.g. SEC Rule 605's quoted-spread measures; from memory, not re-read); type-7 quantiles (Hyndman and Fan 1996; from memory).
- **Inputs:** the option input above (closing bid/ask); the asset's own current widths of the 131 sessions before T; parents VS-Q01, VS-Q02, VS-Q03, VS-Q04 (`graph:92`).
- **Qualifiers and observations:** BELOW_75_COMPLETE on a supported percentile under ceil(0.75 × (126 − members before the option series start)) (`production_result.rs:278-279`).
- **Undefined on the day:** `eligible_fraction` ZERO_DENOMINATOR with no delivered row (`production_result.rs:194-199`); the change through `domain::div` and `ln` (D-584 (4); `history.rs:211-216`): ZERO_DENOMINATOR when T−5's relative median is 0, LOG_OF_NON_POSITIVE when the ratio is not positive (every eligible quote locked at T); continuation ZERO_DENOMINATOR on an exactly zero prior change, conditional (6.0 (h), D-584 (5)); percentile INSUFFICIENT_ELIGIBLE with none eligible (`history_production.rs:211`). Non-finite: RFC 8785 (ENGINE FAULT).
- **Absent:** EMPTY_DELIVERED_POPULATION; the width quantiles INSUFFICIENT_ELIGIBLE with no eligible quote (`production_result.rs:149-154`); the change MISSING_REQUIRED_INPUT when an endpoint has no median (`history.rs:218`); PROVIDER_INPUT_MISSING (history session not delivered); NO_PRIOR_HISTORY and WITHHELD_BY_CHALLENGE (changes before a terminal; the empty reference's reason by D-601 X1); set C. A quote with bid = ask = 0 counts invalid (midpoint not positive, `lib.rs:96-97`).
- **Not applicable:** none.
- **Retired here:** D-572: the 95-of-126 floor; D-575 4.10.3: the restart at a clean split; D-601 (E54.3, X1).
- **Remaining withholdings without a ground:** none by the census. A crossed closing quote is counted invalid, not measured (section 7).
- **State:** BUILT, NOT VERIFIED ON A REAL DAY; changed since eng-rel2 by D-584 (4)/(5), D-601 (label `@5-D-601`), D-603 (kernel contract MIN1). X1 untested until a real day.
- **Disagreements:** none against a decision (the crossed-quote reading is an open point, section 7).

## 2. Volatility, provider analytics, the surface and the own-model (M0) family

Read on engine `eng-rel4` at 50584094, 2026-12-02. Paths are `crates/...` on eng-rel4; `sensors` =
`vyreon-sensors/src/lib.rs`, `graph` = `vyreon-graph/src/lib.rs`. "Set C" as in section 1. "C-surface" = the same reasons
arriving because the asset's surface file was replaced by an absence record (`h3-iv-surface/src/bin/h5_surface.rs`;
D-670: a carry lacking for every asset builds no surface and each asset's surface readers bind its absence). The M0
owners' method pins are checked by one test and by `h3-asset pin-check` from the image (D-681); D-583, D-589, D-693,
D-710, D-750, D-800 and D-846 renewed them with no label move where no published M0 value moved. Every entry: BUILT, NOT
VERIFIED ON A REAL DAY of the release line.

### VS-V02: Provider analytic distributions
- **Method:** `VS-V02-TYPE7-FIELD-DISTRIBUTIONS@3-D-840` (`h3-asset/src/h4_option_measure.rs:407`), body schema `VS-V02-RESULT@1`. Layer: base. Reader: default `PERSIST`, no private roles (`sensors:198`).
- **Measures:** For each of the provider's five per-contract analytics (provider_iv, delta, gamma, theta, vega) over the delivered population after the overlay: five counts (delivered, eligible, missing, invalid, explicit zero), the eligible fraction, and the type-7 q10, q25, median, q75, q90 of the eligible values; 55 roles (`h3-v02/src/production_result.rs:78-158`; `lib.rs:152-193`). Values in the provider's native units. A provider IV ≤ 0 is not eligible (a negative one invalid); a Greek of 0 is eligible and counted as zero (`lib.rs:130-150`). Since D-840 a delivered positive IV is a value unless the provider's own vega for it is exactly 0 (the price does not determine σ there: that row's IV and four Greeks are counted invalid, `solver_bound_count`; `lib.rs:244-256`; `h2-option-source/src/lib.rs:52-59`); an IV at or beyond the old floor (1e-4) or cap (4.9999) otherwise publishes as delivered and is counted beside the distribution (`outside_solver_bounds_count`, a field of the field projection, not a role; `h3-v02/src/lib.rs:45-48`, `:190`; `h2-option-source/src/lib.rs:36-45`). A row absent for its identity counts each field invalid (D-601; `lib.rs:233-242`).
- **Standard:** sample quantile type 7 (Hyndman and Fan 1996; from memory). The analytics are the provider's; Vyreon publishes them as delivered, internally, never as the engine's IV or Greeks (D-397, D-582). D-840's ground: σ = P⁻¹(price) is undefined where the price does not depend on σ (vega 0), the reading D-606 gives the engine's own σ by D-580's resolution.
- **Inputs:** Intrinio option EOD chain (provider IV and Greeks), overlaid by the closing snapshot; parents VS-Q01, Q03, Q04, Q05 (`graph:93`).
- **Qualifiers and observations:** none.
- **Undefined on the day:** an IV with the provider's vega exactly 0 (counted invalid, as above); `eligible_fraction` ZERO_DENOMINATOR with 0 delivered rows (`production_result.rs:112`). Non-finite: an error (ENGINE FAULT).
- **Absent:** quantiles INSUFFICIENT_ELIGIBLE with no eligible value, EMPTY_DELIVERED_POPULATION on an empty delivery (`production_result.rs:116-120`); PROVIDER_ANALYTICS_COVERAGE on the fraction and quantiles when no row is eligible and the overlay cleared at least one (`lib.rs:191`, `production_result.rs:110`, `:118`); set C.
- **Not applicable:** none.
- **Retired here:** D-582: D-083 B's band clear; D-575 4.3.6: the 25% analytics-coverage gate; D-840: D-023's (1e-4, 4.9999) band as a judgement (cap rows with their own Greeks and solved IVs above 5 enter the quantiles; in-band IVs with vega 0 leave them); D-601 (E54.3).
- **Remaining withholdings without a ground:** none.
- **State:** BUILT, NOT VERIFIED ON A REAL DAY on eng-rel4; changed since eng-rel2 by D-601, D-603 (kernel contract text), D-840 (label `@3-D-840`, tested on XLK 2025-12-05, `h2-option-source/tests/provider_analytics_as_delivered.rs`). It executed on 63 assets of the canary day 2024-07-09 on an eng-rel3 build after D-591 (1) (DECISIONS only).
- **Disagreements:** none.

### VS-V03-CURRENT: IV level, skew and slope at 30, 60 and 90 days
- **Method:** `VS-V03-CURRENT-POOLED-SURFACE@4` (`h3-asset/src/h4_v03.rs:42`), body `VS-V03-CURRENT-RESULT@4` (`h3-v03/src/result.rs:11`). Layer: base. Reader: Other (roles carry visibility); private roles `call.iv.plot`, `put.iv.plot`, `call.provider_iv.plot`, `put.provider_iv.plot` (retained older bodies only) (`sensors:201`).
- **Measures:** per fixed maturity 30, 60, 90 calendar days on the day's pooled surface (VS-IVS01's fit): `level_t` (at-the-money σ, annual decimal; VS-IVS01's iv_t), `level_t.standard_error` (30: calibrated; 60/90: the fit's Jacobian error), `skew_t` = dσ/dz at the money (30: VS-IVS01's skew30; 60/90: `h3_iv_surface::skew_at` on the bracketing slices), `slope_t` = skew_t/(σ_t√τ) = dσ/dk (`result.rs:173-219`). 14 roles.
- **Standard:** fixed-maturity points on a surface fitted to both rights' quotes: OptionMetrics' standardized volatility surface (from memory; D-576 4.4.1); SSVI per VS-IVS01; the skew construction is Vyreon's convention (D-106 2.8); slope = skew/√w is arithmetic.
- **Inputs:** the bound surface file's readout, its `fit_reason` included (`SurfaceReadout`, `result.rs:24-95`; `h3-asset/src/h4_v03.rs:97`); parents VS-P01, Q01..Q04, VS-IVS01 (`graph:95`).
- **Qualifiers and observations:** THIN_INPUT on every non-observation role of a tenor read from a slice priced over its quotes' forward range, the level's standard error included (D-611 E8; `result.rs:189`, `:195-199`); OBSERVATION `level_60/90.standard_error.calibration` = "NOT_ESTABLISHED" (`:212-214`).
- **Undefined on the day:** a level's band not finite: NO_FINITE_STANDARD_ERROR, the level publishes (`result.rs:183-184`). Non-finite elsewhere: the body fails validation/RFC 8785 (ENGINE FAULT).
- **Absent:** no surface fit: every role states the surface's own cause, INSUFFICIENT_SURFACE_QUOTES or NO_SURFACE_FIT (D-611 E52b; `result.rs:172-176`); a tenor with no bracketing slice (or a level not > 0): NO_30/60/90_DAY_BRACKET on its roles (`:178-181`), skew absent at a bracketed tenor too (`:187`); set C / C-surface.
- **Not applicable:** none (σ-not-applicable is never emitted, D-095).
- **Retired here:** D-576 4.4.1 (the per-right selected-slice fit and its minimums); D-611 E52b (NO_SURFACE_FIT where the surface said INSUFFICIENT_SURFACE_QUOTES); D-846 (V03's one-variant `Minimum` removed).
- **Remaining withholdings without a ground:** none in this crate; see VS-IVS01.
- **State:** BUILT, NOT VERIFIED ON A REAL DAY; label unchanged since D-576 (`@4`); changed since eng-rel2 by D-611 (E8 qualifier, label kept; tested on UUP 2026-09-24, `h3-v03/tests/d611_band_thin_input.rs`; E52b both halves built, `h5_surface.rs:440-441`, untested until a real day: no frozen no-fit day), D-846; its input moves with H5-SURFACE@30.
- **Disagreements:** none.

### INT-IVSC01: Five-session IV changes at fixed maturities (mirror of VS-V03-MATCHED-NATIVE)
- **Method:** `INT-IVSC01-FIVE-SESSION-CHANGE@5-D-610` (`h3-asset/src/h4_ivsc.rs:14`), schema `INT-IVSC01-RESULT@2` (`h3-ivsc/src/lib.rs:12`). Layer: base. Reader: `EXPORT_SUPPORT` (`sensors:202`); not scored, its readings scored once as MATCHED's (`h5-derived/src/unusual.rs:77`).
- **Measures:** VS-V03-CURRENT's change from T−5 to T at 30/60/90 days: `level_t_log_ratio` = ln(σ_T/σ_{T−5}) with `level_t_log_ratio.standard_error` = √((SE_T/σ_T)² + (SE_{T−5}/σ_{T−5})²), `skew_t_difference`, `slope_t_difference` (`h3-v03/src/result.rs:375-415`). 12 roles, identical to VS-V03-MATCHED-NATIVE's.
- **Standard:** log ratio; first-order delta method for the ratio's error with independent endpoints (no covariance term) (from memory): Vyreon's convention (D-576 4.4.2).
- **Inputs:** VS-V03-CURRENT at T and at T−5 (`graph:96`), the IVSC T−5 inventory and its adjustment record (`h3-asset/src/h4_ivsc.rs:35-45`, `:133-135`).
- **Qualifiers and observations:** THIN_INPUT where either endpoint's reading is THIN_INPUT, on the change's error too (D-611); ADJUSTMENT_IN_WINDOW on every supported role when [T−5, T] holds an adjustment, with or without an image, or two (D-610; `result.rs:378-384`; `h4_ivsc.rs:133-135`).
- **Undefined on the day:** a log ratio with an endpoint level ≤ 0: INVALID_REQUIRED_INPUT, own test (`result.rs:393-397`; unreachable, V03 publishes only levels > 0); a band where an endpoint band is absent: NO_FINITE_STANDARD_ERROR (`:399-402`). Non-finite arithmetic: an error (ENGINE FAULT).
- **Absent:** an endpoint reading absent: INSUFFICIENT_ELIGIBLE (`result.rs:396`, `:409`); T−5's surface withheld for a stated absence (its record, a lack in T−5's carry capture, or since D-652 E49d (1) a lack among the sessions T−5's surface reads, PROVIDER_INPUT_MISSING): the changes withheld for that reason (`vyreon-cli/src/views.rs:1692-1704`); set C.
- **Not applicable:** none.
- **Retired here:** D-576 4.4.2 (the 2x3 state table, the selected slice); D-581 (the challenge for an adjustment with an image); D-610 (WITHHELD_BY_CHALLENGE for an adjustment without an image or two: now published, named).
- **Remaining withholdings without a ground:** none.
- **State:** BUILT, NOT VERIFIED ON A REAL DAY; changed since eng-rel2 by D-610 (label `@5-D-610`), D-611 (qualifier on the error), D-652 E49d (1) (T−5's absence named). The qualifier on a published body untested until a real day.
- **Disagreements:** none.

### VS-V03-MATCHED-NATIVE: Five-session IV changes at fixed maturities
- **Method:** `VS-V03-MATCHED-NATIVE-FIVE-SESSION-CHANGE@6-D-610` (`h3-asset/src/h4_v03_matched.rs:14`), schema `VS-V03-MATCHED-NATIVE-RESULT@2`. Layer: base. Reader: `EXPORT_TEXT` (`sensors:203`).
- **Measures:** the same 12 change roles as INT-IVSC01 (`h3_v03::result::five_session_change`); the body is refused unless its own arithmetic equals its INT-IVSC01 parent's roles (`h3-v03-matched/src/lib.rs:56-60`).
- **Standard:** as INT-IVSC01.
- **Inputs:** VS-V03-CURRENT (T, T−5), INT-IVSC01 (`graph:97`); the adjustment is read from the IVSC parent's qualifiers (`lib.rs:56`).
- **Qualifiers and observations:** THIN_INPUT and ADJUSTMENT_IN_WINDOW as INT-IVSC01 (D-610, D-611).
- **Undefined on the day / Absent:** as INT-IVSC01.
- **Not applicable:** none.
- **Retired here:** as INT-IVSC01 (D-576 4.4.2, D-581, D-610).
- **Remaining withholdings without a ground:** none.
- **State:** BUILT, NOT VERIFIED ON A REAL DAY; changed since eng-rel2 by D-610 (label `@6-D-610`), D-611. The two sensors publish the same numbers (D-079 mirror; flagged for the family review, D-576).
- **Disagreements:** none.

### SAI-G01: Provider-gamma-weighted OI geometry
- **Method:** `SAI-G01-NATIVE-GAMMA-OI-FIELD@4-D-600` (`h3-asset/src/h4_g01.rs:14`), schema `SAI-G01-RESULT@1`. Layer: base. Reader: Internal (D-101 ruling 2; no role reaches readers); private roles `native_cell_share.call.plot`, `native_cell_share.put.plot` (`sensors:204`).
- **Measures:** over the 1–365-day contracts with positive reported OI, a measured provider IV (D-840: not where the provider's vega is 0), a positive bid and ask ≥ bid (`h3-g01/src/lib.rs:216-233`): each cell's weight OI·|provider gamma| normalised to a share; counts and OI masses of the base and gamma-eligible sets, the gamma-eligible fraction of all listed 1–365-day OI, cell HHI, effective count 1/HHI, top share, and the shares by cell (expiry × right × strike), right, expiry, five log-moneyness bands and five DTE bands; `adjusted_root_rows`, OBSERVATION (D-619; `result.rs:165-171`). Every supported role carries `support_qualification` PROVIDER_ANALYTIC_UNRESOLVED (`result.rs:126`, `:145`).
- **Standard:** Herfindahl–Hirschman concentration and its reciprocal (from memory); the gamma·OI weighting and bands are Vyreon's convention (D-075). The provider's gamma as delivered (D-582).
- **Inputs:** Intrinio EOD chain (OI, provider IV and gamma, quotes) after the overlay; daily close; parents VS-O02, Q01, Q03, Q04, Q05 (`graph:98`).
- **Qualifiers and observations:** THIN_INPUT on every supported non-count role when fewer than 20 positive cells (`THIN_CELLS`, `result.rs:80`, `:588-590`).
- **Undefined on the day:** `gamma_eligible_oi_fraction` with zero listed OI: ZERO_DENOMINATOR (own test, `result.rs:348`); no positive weight (no cell, or total 0): the geometry roles and every cell's share INSUFFICIENT_ELIGIBLE (w/0; `lib.rs:290`, `:318-331`; census UNDEFINED). Non-finite: an error (ENGINE FAULT).
- **Absent:** cell states GAMMA_MISSING → MISSING_REQUIRED_INPUT, GAMMA_INVALID → INVALID_REQUIRED_INPUT; no row with a reported count (any mix of states): PROVIDER_OI_INCOMPLETE on every role (D-588 O3; `lib.rs:419-420`); no gamma kept and some cleared: PROVIDER_ANALYTICS_COVERAGE on every role (`:421-422`); set C.
- **Not applicable:** grid positions with no listed contract (`lib.rs:317`, `result.rs:195-197`), decided by the day's own listing (census 6.0 (d): ABSENT, or no position at all).
- **Retired here:** D-575 4.3.6 (the 20-cell gate, now THIN_INPUT); D-582; D-600 (E14): a cell whose provider gamma is exactly 0 (GAMMA_ZERO) or whose weight rounds to 0 (GAMMA_UNDERFLOW) publishes share 0 on a day with a positive total (`lib.rs:325-330`); D-601 (E54.3); D-840 (D-023's band as a base filter).
- **Remaining withholdings without a ground:** none (census: GAMMA_ZERO, GAMMA_UNDERFLOW UNDEFINED as built).
- **State:** BUILT, NOT VERIFIED ON A REAL DAY; changed since eng-rel2 by D-588 O3, D-600 (label `@4-D-600`), D-601, D-619 (role), D-840 (riding @4). D-600 and D-588 O3 untested until a real day.
- **Disagreements:** none.

### VS-IVS01: Implied-volatility surface (American)
- **Method:** `H5-SURFACE@30` (`h3-iv-surface/src/stage.rs:659`); body method text `IV-SURFACE v0.2 am_full (D-084/D-086/D-095/D-576)` (`body.rs:197`). Layer: base (stage SURFACE, no graph parents, `graph:152`). Reader: Other, no private roles (`sensors:257`).
- **Measures:** the asset-day's SSVI surface fitted to the American σ of the quotes of both rights in 7–200 days (`lib.rs:13-16`, `:39-40`). Roles (`body.rs:56-114`): iv30, iv60, iv90 (ATM σ by total-variance interpolation between bracketing fitted slices; 30 days also from the 21–45-day slice; `lib.rs:146`, `:311`); their standard errors (30: the Jacobian error calibrated by tercile, `lib.rs:52`, `:135`; 60/90: Jacobian, with the OBSERVATION `iv60/iv90.standard_error.calibration` NOT_ESTABLISHED); skew30; term_90_30; smile30.plot; quote_identified (EXPORT_QUALIFICATION, absent with the 30-day reading, D-588 S3); point_quotes, bound_quotes, fitted_expiries (SUPPORT). OBSERVATIONs beside them: `fitted_expiries.parity_forward`, `.forward_range`; `dividend_records_left_out` (D-576); `static_arbitrage_residue` where the kept fit holds one (D-754; `body.rs:132-136`); `spot_source` and `spot_offset_seconds` (D-693; `:172-184`); `special_dividends_clearing_house` where core's OCC ledger states a special (D-790; `:186-195`). **Per-contract σ (the fit's input and the surface file's Greeks):** a contract's own American mid σ where the lattice certifies it (twice and four times the steps) or the D-155 backup settles it (file codes 0, 3; `h1-numerics/src/american.rs:884-915`); a one-sided offer's mark, the midpoint of [exercise value, ask], inverted the same way (code 4, D-800); a mark at or below exercise value read at the exercise bound (code 5: delta ±1, the rest 0, no σ; D-800) or at its zero-volatility limit when exercise later is optimal (code 6, D-801); no contract is given another's σ (the fill σ retired, D-750; `stage.rs:357-389`, `:436`). LOW_VEGA only where the price's change over vega's step is zero to the lattice's resolution (D-606; `american.rs:808-860`). An expiry whose quotes bound no forward is not inverted (rows state 10, `forward_unbounded`; D-585 (1); `h1-numerics/src/american_day.rs:790-832`); an expiry read over a forward range records each quote side's residual yield (`range_endpoint_yields`, D-589); the bid's lowest σ over a range is 0 where it lies below an end's floor (D-588 S1). The surface file's gamma profile reads start-of-day positions on an image ex-date at their image contracts (D-709; `stage.rs:56`).
- **Standard:** SSVI (Gatheral and Jacquier 2014), calendar and butterfly no-arbitrage conditions (Gatheral and Jacquier 2014; Hendriks and Martini Prop. 3.5; Durrleman) (`lib.rs:439-471`); bounded Levenberg–Marquardt; forwards per the Cboe VIX white paper's parity and Hull ch. 11 bounds; an American option is never worth less than its exercise value (Merton 1973) and its zero-volatility limit (Roll 1977, Geske 1979, Whaley 1981) (D-800, D-801); all from memory. The weights (h = 1.5), priors (0.03, 0.05), the 7–200-day window, the pinning half-width 0.10 and the SE calibration are Vyreon's convention (`lib.rs:36-40`, `:59`; D-084, D-086, D-095, D-146).
- **Inputs:** Intrinio chain and closing snapshot, carry captures (dividends, splits, specials, security codes), the H.15 curve and T's FEDFUNDS for commodity pools (`h5_surface.rs`); root specials from the discoveries of adjusted roots' quote-confirmed terms (`ROOT_SPECIALS`, D-790; the hand-kept table deleted); a dividend whose ordinary part cannot be established is the asset's PROVIDER_INPUT_MISSING (D-704; `h5_surface.rs:216-217`); last year's dividend pattern is the payments whose recurrence is still ahead (D-614); spot from the snapshot bar where the provider has one, else the session's labelled close (`DAILY_CLOSE`, every asset before late 2025, D-615), its source and offset stated (D-693); the day's pooled financing spread (D-579 U16, `h5_surface.rs:311-322`). A macro capture naming a gate it cannot write reads as damaged (D-841).
- **Qualifiers and observations:** THIN_INPUT on iv30/iv60/iv90, their standard errors (D-588 S3), skew30, term and smile where the reading rests on a range-read slice (`body.rs:26-31`, `:73-91`). Observations as listed under Measures.
- **Undefined on the day:** a band not finite: NO_FINITE_STANDARD_ERROR, the level publishes (`body.rs:46`, `:66`); a non-finite covariance withholds only the bands (D-613; `lib.rs:895-905`). Black-76's time value of an ask-only quote is zero to the instrument at or below γ_4 of its operands (D-613; `lib.rs:205`); the American NoTimeValue by D-580's test (`american.rs:943`).
- **Absent:** INSUFFICIENT_SURFACE_QUOTES on every role but the counts when fewer than three two-sided quotes lie in 7–200 days (`lib.rs:588`, `:606-622`; `body.rs:145-160`; census UNDEFINED); NO_SURFACE_FIT when the optimiser cannot produce a fit (`lib.rs:591`), its counts published (D-753; `body.rs:145-160`); NO_30/60/90_DAY_BRACKET per tenor (`body.rs:62-91`); EMPTY_DELIVERED_POPULATION (`body.rs:118-128`); PROVIDER_INPUT_MISSING (`h5_surface.rs:183`, `:206`, `:216-217`, `:232`, `:288`); CARRY_NOT_IDENTIFIED when no expiry identifies a forward (`h5_surface.rs:382`); ENGINE_FAULT (preparation fault; a day on which no asset's joint fit identifies the financing spread, every asset, never fired, `h5_surface.rs:311-322`). A quote of an expiry with no yield of its own is neither a point nor a bound of the fit (D-753; `lib.rs:636-679`).
- **Not applicable:** none emitted (NOT_TWO_SIDED_OPTION_MARKET kept only for stored bodies; D-095).
- **Retired here:** before eng-rel2: IV30_NOT_IDENTIFIED, NO_STANDARD_ERROR's withholding, D-560/D-185's per-expiry withholding and book borrowing, D-359's under-half refusal, D-192, D-184's se(r) cut, the borrowed carry (D-585 (1)). Since: the covariance withholding the levels (D-613); the both-sides-of-the-money condition and the day-wide refusal by one expiry without a yield (D-753); a fit keeping a static-arbitrage residue withheld (D-754: published, the residue recorded); the fill σ (D-750); LOW_VEGA's fixed floor 1e-4·S (D-606); the hand-kept adjusted-root table (D-616, D-790).
- **Remaining withholdings without a ground:** none by the census (INSUFFICIENT_SURFACE_QUOTES, NO_SURFACE_FIT UNDEFINED as built). The day without an identified financing spread is stated ENGINE_FAULT on every asset (section 7).
- **State:** BUILT, NOT VERIFIED ON A REAL DAY; label `H5-SURFACE@30` (eng-rel3 published `@29`): changed since eng-rel2 by D-585 (1), D-588 S1–S4, D-589, D-606, D-611 E52b (fit_reason), D-613, D-614, D-693, D-704, D-709, D-750, D-753, D-754, D-790, D-800, D-801 (each riding @30, H21). Untested until a real day: the unbounded forward (D-585 (1)), D-613, D-614, D-693, D-704, D-709's pricing, D-753, D-754, D-790's observation; D-800/D-801 tested on four frozen chains (`d800_own_quote`), D-606 on AAPL 2026-01-05.
- **Disagreements:** none.

### M0-ANALYTICS: Own IV and Greeks engine
- **Method:** `M0-ANALYTICS@1.4.0` (`h3-asset/src/m0_analytics_calculation.rs:15`), science `VYREON-INTRINIO-SENSOR-EXTENSION-M0S@1.0.4` (`h4_m0_analytics.rs:15`). Layer: base (M0 extension). Reader: Other, no private roles (`sensors:245`).
- **Measures:** per strict (Q03) contract, eleven traces (central, bid, ask, s1..s8: r ± 0.01, q ± 0.01, S × 0.99/1.01, T ∓ half a day) of iv, delta, gamma, vega, theta, total variance on the American spot reference; the central is the surface file's own σ and Greeks (`h3-m0-analytics/src/american.rs:213-288`). A one-sided offer the surface measured at its own mark (source 4) is a supported central, inversion state ONE_SIDED_OFFER (D-802; `:214-230`); a crossed quote has a mid (D-608 E16; `:125-130`); the bid and ask endpoints are read whatever the central's state (D-608 E47) and priced at the residual yield their σ was read at (D-589; `:386-431`). Groups: a 66-coordinate population distribution (per value: five counts, eligible fraction, type-7 q10..q90; `distribution.rs:48-140`) and a per-contract sensitivity group (per value: scenario count, min, max over central and s1..s8; `groups.rs:24-80`).
- **Standard:** American price by the BBS(R) binomial lattice and Greeks by finite differences (Hull ch. 21; from memory); the designed mark m = bid + (ask − bid)/2 with a zero bid allowed in the own contract (market-research 38_m0_science §17.2, re-read by D-802); type-7 quantiles; scenario set Vyreon's convention (M0S@1.0.4, D-083, D-155).
- **Inputs:** strict population (Q01..Q04), the day's surface file (σ, Greeks, carry, dividends, spot, endpoint yields) (`graph:139`).
- **Qualifiers and observations:** none in the D-570 vocabulary; a sensitivity coordinate over fewer than nine supported scenarios is SUPPORTED with reason MODEL_SENSITIVITY_INCOMPLETE (`groups.rs:67-71`; census UNDEFINED).
- **Undefined on the day:** per contract: NO_TIME_VALUE (a price at or below exercise value; D-756: stated apart, `trace.rs:99-106`; core UNDEFINED); LOW_VEGA (σ unresolved at the lattice's resolution, D-606; `trace.rs:112`); NUMERICAL_DOMAIN for invalid input (`trace.rs:56`). Non-finite values: an error, ENGINE FAULT.
- **Absent:** MISSING_REQUIRED_INPUT / INVALID_REQUIRED_INPUT (no or bad quote, a zero bid not measured as an offer; `trace.rs:51-59`); MODEL_INPUT_UNAVAILABLE (exercise style unidentified; an expiry without its own carry, row states 8, 10, 12, NOT_INVERTED; D-585 (1), D-588 M5; `american.rs:81`, `:245-249`); distribution statistics INSUFFICIENT_ELIGIBLE / EMPTY_DELIVERED_POPULATION (`distribution.rs:130-137`); set C / C-surface. Engine-limited (ENGINE FAULT column, C-220): OUTSIDE_SOLVER_DOMAIN (σ outside the bracket [0.001, 5]: BELOW_DOMAIN, ABOVE_DOMAIN, ENDPOINT_UNSOLVED) and NUMERICAL_NONCONVERGENCE (D-155 state 9) (`trace.rs:108-114`; D-731).
- **Not applicable:** none emitted (`h3-m0-contract/src/american.rs:84`).
- **Retired here:** D-607: the actual-payoff group (always withheld) deleted; D-608 E16: a crossed quote refused as NO_MID; D-588 M5: states 8 and 12 faulting the slot; D-606: LOW_VEGA's fixed floor; D-823 (X26): the European and forward kernels deleted; D-846: the always-empty forward trace fields.
- **Remaining withholdings without a ground:** none by the census. A mark at or below the model's lowest value that the surface reads at its exercise or zero-volatility bound (codes 5, 6) is still NO_TIME_VALUE / OUTSIDE_SOLVER_DOMAIN here (only the one-sided offer joins the central, D-802; D-800: "M0-ANALYTICS's per-contract IV is unchanged").
- **State:** BUILT, NOT VERIFIED ON A REAL DAY; label `M0-ANALYTICS@1.4.0` (eng-rel3 published `@1.3.0`, D-589's): changed since eng-rel2 by D-588 M5, D-589, D-606, D-607 (`@1.4.0`), D-608, D-756, D-802 (riding), pins renewed for D-583, D-693, D-710, D-750, D-800, D-846. Untested until a real day: D-608 E16, E47, E49a, D-756; D-802 tested on DBA 2026-09-24.
- **Disagreements:** none.

### M0-IV-PROFILE: All-native-expiry IV profiles
- **Method:** `M0-IV-PROFILE@1.4.0` (`m0_analytics_calculation.rs:16`). Layer: base (M0). Reader: Other (`sensors:246`).
- **Measures:** per (expiry, right) slice, two representations: American (own σ, central and s1..s8; one-sided offers' own σ included since D-802) and INTRINIO_NATIVE (provider IV, central; a measured IV per D-840, `iv_profile.rs:276`): term group (term_median_iv, nearest_observed_iv, term_median_total_variance) over |k| ≤ w_t and slope group (Theil–Sen slope and intercept in log-moneyness, IV IQR, residual MAD, 1.4826·MAD, RMS) over |k| ≤ w_s; windows w_t = min(0.20, max(0.025, 2h)), w_s = min(0.60, max(0.10, 5h)) (`h3-v03/src/lib.rs:64-70`, `:131`); own rows completed by the opposite right's out-of-the-money rows (D-093 E3); the native channel on D-029's one-sided wings (`h3-v03/src/lib.rs:287-288`). Counts `fit_rows`, `fit_rows_below_money`, `fit_rows_above_money` (`iv_profile_groups.rs:23-25`). A scenario refits the central's members at its inputs; a member without a scenario σ is left out and the refit read by the central's rule, its counts published (D-604; `iv_profile.rs:576-640`).
- **Standard:** Theil–Sen (Theil 1950; Sen 1968), median, IQR, MAD with the normal consistency 1.4826 (from memory); the windows and the counterpart completion are Vyreon's convention (D-093, D-029).
- **Inputs:** M0-ANALYTICS traces, the population, VS-V03-CURRENT's index as a parent (`graph:140`).
- **Qualifiers and observations:** THIN_INPUT as assumption `IV_PROFILE_THIN_INPUT` on a modeled reading read below the old counts (term 3 with one per side; slope 7 with two per side), scenarios included, never on the native channel (`iv_profile_groups.rs:29`; served as THIN_INPUT, `vyreon-coordinates/src/lib.rs:645`).
- **Undefined on the day:** DEGENERATE_COORDINATE: a slope whose rows share a log-moneyness (`iv_profile_groups.rs:416-424`). Non-finite: an error (ENGINE FAULT).
- **Absent:** INSUFFICIENT_ELIGIBLE: a group with fewer than three distinct log-moneyness rows in its window, the owner's minimum (D-576; `h3-v03/src/lib.rs:311-315`; CENTRAL_FIT_UNAVAILABLE mapped, `iv_profile_groups.rs:343`); a scenario group the refit cannot read: the first left-out member's own reason (D-604; `iv_profile.rs:596-598`); PROVIDER_ANALYTICS_COVERAGE on the native channel when every IV was cleared (`iv_profile.rs:303-306`); set C.
- **Not applicable:** EXPIRES_AT_THE_CLOSE: a slice whose expiry is T (`iv_profile_groups.rs:111-118`); native term_median_total_variance REPRESENTATION_INCOMPATIBLE (the provider IV is European) (`iv_profile.rs:322`).
- **Retired here:** D-576 4.4.5 (the 7/2 and 3/1 central minimums); D-582; D-604: the scenario gates (CHANGED_RECONSTRUCTION_SUPPORT) and the whole-group withholding for one member's missing σ; D-840: D-023's band on the native channel.
- **Remaining withholdings without a ground:** none by the census (CENTRAL_FIT_UNAVAILABLE UNDEFINED; the three-row minimum is the owner's, D-576).
- **State:** BUILT, NOT VERIFIED ON A REAL DAY; label `M0-IV-PROFILE@1.4.0` (D-604): changed since eng-rel2 by D-588 M1 (it stages again: every slot had faulted since D-576 4.4.5) and M2, D-604, D-802, D-840 (riding). D-604's scenario refit on a thin central slope untested until a real day (its DBA witness superseded by D-802).
- **Disagreements:** none.

### M0-IV-CHANGE: Reconstructed same-member IV changes
- **Method:** `M0-IV-CHANGE@1.4.0` (`m0_analytics_calculation.rs:17`). Layer: base (M0). Reader: Other (`sensors:247`).
- **Measures:** per (expiry, right) axis and representation, M0-IV-PROFILE's change from T−5 (the exact fifth session) to T: term log ratio, scaled-residual log ratio, slope difference, total-variance log ratio (American only) (`h3-m0-analytics/src/iv_change.rs:330-390`); T−5's modeled endpoints refitted on T's windows where they differ (D-093; `h3-asset/src/h4_m0_iv_change.rs:70-89`); a branch difference recorded with prefix `IV_CHANGE_PRIOR_` (`iv_change.rs:360`).
- **Standard:** log ratio and difference; Vyreon's convention (D-043, D-576 4.4.8).
- **Inputs:** M0-IV-PROFILE at T and T−5 (`graph:141`; the T−5 read contained to the asset, D-672), the IVSC/T−5 inventory's adjustment record.
- **Qualifiers and observations:** THIN_INPUT (assumption) where either endpoint is thin; ADJUSTMENT_IN_WINDOW (assumption, served as the qualifier, D-675) on a supported coordinate when [T−5, T] holds an adjustment (D-610, D-796 X80; `bin/probe_iv_change_full.rs:455-459`).
- **Undefined on the day:** a log ratio over a zero prior ZERO_DENOMINATOR, of a non-positive endpoint LOG_OF_NON_POSITIVE (D-759; `iv_change.rs:372-380`; `probe_iv_change_full.rs:178-182`). Non-finite: an error.
- **Absent:** INSUFFICIENT_ELIGIBLE (an endpoint without a value); PROVIDER_ANALYTICS_COVERAGE (an endpoint the analytics fault emptied); MISSING_REQUIRED_INPUT (an axis absent at T that has not expired) (`probe_iv_change_full.rs:192-210`); another method at the two endpoints HISTORY_OF_ANOTHER_METHOD_VERSION, another unit or representation REPRESENTATION_INCOMPATIBLE (the series restarts at a change of instrument; D-842; `:183-187`); set C.
- **Not applicable:** NO_PRIOR_HISTORY (axis absent at T−5) and EXPIRED_BEFORE_T (`probe_iv_change_full.rs:192-210`), decided from the endpoints' own data (census 6.0 (d): ABSENT; core reads an expiry no kept chain listed by T−5 as first listed after it, NOT APPLICABLE, through the expiries a kept chain's offer names, D-720, core C-174); EXPIRES_AT_THE_CLOSE; native total-variance REPRESENTATION_INCOMPATIBLE.
- **Retired here:** D-576 4.4.8; D-581; D-610: WITHHELD_BY_CHALLENGE for an adjustment without an image (now published, named); D-759: the non-positive log endpoint read INSUFFICIENT_ELIGIBLE; D-842: a change of method or unit read PROVIDER_ANALYTIC_UNRESOLVED.
- **Remaining withholdings without a ground:** none (census: HISTORY_OF_ANOTHER_METHOD_VERSION, REPRESENTATION_INCOMPATIBLE OTHER-INSTRUMENT).
- **State:** BUILT, NOT VERIFIED ON A REAL DAY; label `M0-IV-CHANGE@1.4.0` (D-610): changed since eng-rel2 by D-610, D-672, D-675, D-759, D-796, D-802, D-842 (riding). D-610's qualifier, D-759 and D-842 untested until a real day.
- **Disagreements:** none.

### M0-GAMMA: Own-model gamma-weighted OI field
- **Method:** `M0-GAMMA@1.4.0` (`m0_analytics_calculation.rs:18`). Layer: base (M0). Reader: Other (`sensors:248`).
- **Measures:** on the American spot reference, for the central and each fixed scenario s1..s8: per cell weight OI·|γ| with the contract's own gamma, or a held gamma of its own position (an old code on its own adjustment's session at its image contract's own σ, D-608 E32a) (`h3-m0-gamma/src/lib.rs:188-196`; `h3-asset/src/h4_m0_gamma.rs:424-441`); base_OI, eligible_OI, eligible_OI_fraction, positive_cells, total_weight, HHI, effective_count, top_share, oi_comparator_TV (½·Σ|gamma share − OI share|), per-cell shares and right/expiry/strike marginals (`store/projection.rs:12-33`). A contract without its own σ is given no other's (D-750); one-sided offers carry their own gamma (D-802); exercise-bound and zero-volatility rows (gamma 0) are no positive mass (D-800, D-801). A fixed scenario's members that lose their σ are left out and the geometry recomputed on the rest (D-605).
- **Standard:** HHI and total variation distance (from memory); the weighting is Vyreon's convention (D-076, D-083).
- **Inputs:** Q01 (reported OI), M0-ANALYTICS traces and the surface file's gammas (`graph:142`).
- **Qualifiers and observations:** THIN_INPUT as assumption `GAMMA_THIN_INPUT` on the five geometry coordinates under 20 positive cells (`THIN_POSITIVE_CELLS`, `lib.rs:331-333`; D-605; served as THIN_INPUT, D-675).
- **Undefined on the day:** ZERO_DENOMINATOR: base OI ≤ 0 or zero gamma mass (`lib.rs:241-253`, `:69`; `projection.rs:195-198`); NUMERICAL_DOMAIN: a non-finite sum (`projection.rs:199-201`). A cell's NO_TIME_VALUE and LOW_VEGA as its trace states them.
- **Absent:** INSUFFICIENT_ELIGIBLE with no positive cell (`lib.rs:247-248`, `:68`); MISSING/INVALID_REQUIRED_INPUT per cell (OI absent, `projection.rs:89-110`); a scenario member without σ CHANGED_RECONSTRUCTION_SUPPORT on its cell (`projection.rs:152-171`; census UNDEFINED); PROVIDER_OI_INCOMPLETE when every row's OI was cleared (`lib.rs:79-98`, `projection.rs:206`); set C / C-surface.
- **Not applicable:** none emitted.
- **Retired here:** D-605: the 20-cell gate (now THIN_INPUT) and the scenario's 1% exclusion limit (`SCENARIO_EXCLUSION_LIMIT` deleted), with the converted adjusted-root cell; D-750: the fill σ's gamma.
- **Remaining withholdings without a ground:** none.
- **State:** BUILT, NOT VERIFIED ON A REAL DAY; label `M0-GAMMA@1.4.0` (eng-rel3 published `@1.3.0`): changed since eng-rel2 by D-605 (`@1.4.0`), D-608 E32a, D-675, D-750, D-800, D-802 (riding), D-756 (reason). D-605 and E32a's pricing untested until a real day.
- **Disagreements:** none.

### M0-GAMMA-CHANGE: Reconstructed gamma-field deformation
- **Method:** `M0-GAMMA-CHANGE@1.4.0` (`m0_analytics_calculation.rs:19`); its method identity hashes `adjustment_record.rs` and the translation (`h3-asset/src/h4_m0_gamma_change.rs:237-239`). Layer: base (M0). Reader: Other (`sensors:249`).
- **Measures:** per branch (central, s1..s8): total variation distance between T's and T−5's gamma-share distributions on the cells positive at both (each renormalised on them; exact shares where the sets agree), joint_TV, right_TV, expiry_TV, strike_TV and residual = max(0, joint − max marginal) (`h3-m0-gamma/src/change.rs:93-156`). T the ex-date: compared untranslated (both endpoints' positions on the old codes, D-588 M3); T−5 the ex-date: T−5's old codes carried to T's keys through the image (D-755); an image adjustment in between: T−5's cells translated (D-581) (`h4_m0_gamma_change.rs:58-92`, `:199-235`).
- **Standard:** total variation distance (½·L1) (from memory); common-support comparison Vyreon's convention (D-042, D-028).
- **Inputs:** M0-GAMMA at T and T−5 (`graph:143`; the T−5 read contained to the asset, D-672), the IVSC/T−5 inventory's adjustment record (`oi_split_translation`, D-755).
- **Qualifiers and observations:** ADJUSTMENT_IN_WINDOW (assumption, served as the qualifier, D-675) on a supported coordinate when [T−5, T] holds an adjustment (D-610, D-796; `h4_m0_gamma_change.rs:314`).
- **Undefined on the day:** no cell positive at both endpoints, or endpoints of another root, representation, method, input branch or calibration set: INCOMPATIBLE_COMMON_SUPPORT (`change.rs:99-120`; `h4_m0_gamma_change.rs:290`); NUMERICAL_DOMAIN for a non-finite or non-positive share or result (`change.rs:109-147`).
- **Absent:** an endpoint the kernel withheld: that endpoint's reason (`h4_m0_gamma_change.rs:289`); WITHHELD_BY_CHALLENGE where OCC's image merges two T−5 cells, one with a share or OI and the other without (a sum with an absent term; D-610; `:210-226`, `:288`); set C.
- **Not applicable:** none.
- **Retired here:** D-581 (a clean split or strike reduction with an image); D-609: the share-sum self-check (an absolute 1e-9) and the unreachable OI-mask check; D-610: the challenge for an adjustment without an image (compared under its own strike keys, named); D-755: T−5 the ex-date's unmatched endpoints.
- **Remaining withholdings without a ground:** none by the census.
- **State:** BUILT, NOT VERIFIED ON A REAL DAY; label `M0-GAMMA-CHANGE@1.4.0` (eng-rel3 published `@1.3.0`): changed since eng-rel2 by D-588 M3, D-605 (endpoints), D-609, D-610, D-672, D-675, D-750, D-755, D-796, D-800 (D-732 settled the ex-date cases: T the ex-date by D-588, T−5 the ex-date by D-755). D-609, D-610, D-755 untested until a real day.
- **Disagreements:** (1) its residual is clamped at 0 (`change.rs:141`), where D-692 retired the same clamp in VS-OIJ01; (2) endpoints of another method read INCOMPATIBLE_COMMON_SUPPORT, where D-842 names that break HISTORY_OF_ANOTHER_METHOD_VERSION for M0-IV-CHANGE (section 7).

### M0-PRINT-SIZE: Returned selected-contract print sizes
- **Method:** `M0-PRINT-SIZE@1.4.0` (`h3-asset/src/h4_m0_print_size.rs:73`; `m0_analytics_calculation.rs:20`), schema `M0-PRINT-SIZE-RESULT@1`. Layer: base (M0). Reader: Other (`sensors:250`).
- **Measures:** over the SAI-EXQ01 cohort's retained prints of T: delivered, positive, zero, unreported, invalid counts; positive fraction; type-7 p10, p25, median, p75, p90, IQR, MAD (unscaled) of positive sizes in reported contracts per print; p90/median and IQR/median; every summary defined from one positive print (D-586 T14; `h3-m0-print-size/src/lib.rs:107-160`).
- **Standard:** type-7 quantiles, IQR, MAD (from memory); the cohort is Vyreon's (SAI-ACT01/EXQ01, D-103).
- **Inputs:** SAI-EXQ01 (`graph:144`) and its retained print capture; a cohort carried across a known adjustment records `split_translation`.
- **Qualifiers and observations:** no qualifier. OBSERVATION (D-587): coordinates 15 to 17 of 18, its SAI-EXQ01 parent's `print_check.print_volume`, `print_check.eod_volume` and `print_check.print_over_eod`, withheld for its own reason on NONE bodies.
- **Undefined on the day:** none beyond its parent's (NO_QUALIFYING_COHORT, stated from the parent, is UNDEFINED ON THE DAY in core's list).
- **Absent:** the summaries INSUFFICIENT_ELIGIBLE with no positive print, EMPTY_DELIVERED_POPULATION with none delivered (`h3-asset/src/m0_print_present_result.rs:99`); NONE bodies, every coordinate withheld: NO_EXECUTION_SCOPE under an EXQ01 NONE parent, or its NONE plan's own reason (EMPTY_DELIVERED_POPULATION, NO_QUALIFYING_COHORT, SPLIT_UNTRANSLATABLE, ROOT_UNTRANSLATABLE, TWO_ADJUSTMENTS_NOT_TRANSLATED; D-856, D-858; `h3-act01/src/result.rs:62-63`; `h3-asset/src/h4_print_product.rs:213-217`); EVENT_SOURCE_NOT_RETAINED (a cohort day with no retained print capture; before 2026-10-23 BEFORE DATA BEGINS) (`m0_print_none_candidate.rs:10-11`); set C. A faulted slot's coordinates view states PARENT_ENGINE_FAULT on each (D-674).
- **Not applicable:** none.
- **Retired here:** D-574's feed-short NO_EXECUTION_SCOPE (before eng-rel2); D-586 T14: the two-print minimum; D-795, D-821, D-855: a translated cohort with one unmeasurable contract no longer refused whole (EXQ01 and PRINT-SIZE pool T's prints, unchanged by them).
- **Remaining withholdings without a ground:** none by the census (NO_EXECUTION_SCOPE MIXED: its parent's grounds; TWO_ADJUSTMENTS_NOT_TRANSLATED an engine limitation, ENGINE FAULT, C-230).
- **State:** BUILT, NOT VERIFIED ON A REAL DAY; label `@1.4.0` (D-587): changed since eng-rel2 by D-586 T14 (riding), D-587 (print check; the SPY 2026-09-18 slice carries it), D-674 (served view), D-856 and D-858 (NONE reasons; untested until a real day). The single-print path untested until a real day.
- **Disagreements:** none.

### M0-FIELD-ANALYTICS: Homogeneous own-IV field
- **Method:** `H5-M0-FIELD-ANALYTICS@5` (its own label since D-669; it shared `H5-FIELD-OPTIONS` to @4; `vyreon-cli/src/exports.rs:77`), computed by `measure_m0_field_analytics` (`h5-field/src/option_field.rs:915`). Layer: base (FIELD-OPTIONS, one object FIELD.CORE64). Reader: Other (`sensors:251`).
- **Measures:** per observed r/q construction branch, over the 64 securities, for M0-ANALYTICS' `iv.eligible_fraction` and `iv.median`: expected, supported and missing counts, support prevalence, p10, median, p90, MAD, and the 64-position object_value arrays (`option_field.rs:839-840`, `:855-935`).
- **Standard:** cross-sectional type-7 quantiles and MAD (from memory); branch grouping Vyreon's convention (M0S 17.5, D-082).
- **Inputs:** each security's M0-ANALYTICS export (the FIELD-OPTIONS group reads P01, O02, L01, V02, O06, M0-ANALYTICS, M0-IV-PROFILE, M0-GAMMA: `graph:61`, `:145`); the day's list of members core's dated listing states not listed on T (D-669).
- **Qualifiers and observations:** PARTIAL_SAMPLE where supported < applicable members, THIN_INPUT under 48 supported (`option_field.rs:603-627`, `M0_SUBGROUP_MINIMUM` `:39`; D-571).
- **Undefined on the day:** h5-field's `Scalar::number` is D-580's gate (NUMERICAL_DOMAIN); the own-IV cells copy parent values directly (D-580 "Not wired").
- **Absent:** MISSING_REQUIRED_INPUT (no export, or a branch not readable), ENGINE_FAULT (a carrier export unreadable), a withheld export's own state (`option_field.rs:870-895`); no branch observed: the owner withheld whole with the first applicable reason of its positions (`:922-925`).
- **Not applicable:** a member not listed on T: NOT_LISTED, by core's dated listing (D-654, D-669; `option_field.rs:874-875`; census OUTSIDE-COUNT); a member on another branch: NOT_APPLICABLE (`:890`), decided by that day's export (census 6.0 (d)), not reachable while the branch is constant.
- **Retired here:** the 48-member minimum as a gate (D-571 4.8.5); D-654/D-669: an unlisted member read MISSING_REQUIRED_INPUT.
- **Remaining withholdings without a ground:** none.
- **State:** BUILT, NOT VERIFIED ON A REAL DAY; changed since eng-rel2 by D-654 and D-669 (label `H5-M0-FIELD-ANALYTICS@5`); NOT_LISTED untested until a real day (ETHA before 2024-07-23).
- **Disagreements:** none.

### M0-IDXPAIR-ANALYTICS: Index/ETF model-support comparison
- **Method:** none built: graph stage INACTIVE, no parents (`graph:146`); Members::None (`sensors:252`). No production code names it (repository grep).
- **Measures:** nothing. **Standard:** none. **Inputs:** none.
- **Qualifiers and observations / Undefined / Absent / Not applicable:** none (no slot is written).
- **Retired here:** none. **Remaining withholdings without a ground:** none.
- **State:** NOT BUILT (inactive registry row); unchanged since the first build.
- **Disagreements:** none.

## 3. Option activity, execution quality, the replay family, the index and VIX rows

Code locations are on engine `eng-rel4` (50584094), read 2026-12-02. "Registry" is `vyreon-sensors/src/lib.rs`, "graph"
`vyreon-graph/src/lib.rs`. Eleven active rows, base layer, members the 64 securities, origin Traceability (registry
`:205-215`); ten index and VIX rows inactive (`:222-231`). None of the group's kernels calls `h1_numerics::domain` (grep of
`h3-act01`, `h3-exq01`, `h3-temporal` on eng-rel4: no use): each writes its numbers directly, a non-finite result is an `Err`
in the kernel (or a body RFC 8785 refuses), which the executor turns into the slot's ENGINE_FAULT (R7.1,
`h3-asset/src/h4_run.rs:1148-1150`). Every zero test below is the crate's own exact test, not the domain policy's
resolution-aware zero.

**The replay family's input.** T's consolidated replay capture (Intrinio `get_security_replay_file`, the three SIP tapes),
read under the reader method `VYREON-REPLAY-CONSOLIDATED@16` (`h3-interval-source/src/consolidated.rs:77`) and the read rule
`VYREON-REPLAY-READ@14` (`h3-replay/src/official.rs:64`). The fix pass changed the reader's identity once, so the build
re-captures every tape (D-620: test code outside the digest; D-621: the reader's own gates deleted; D-622; D-625; D-700).
Each replay file waits for core's grant (D-680; machinery, no value). A security's messages on any tape are read (D-625;
MULTI_TAPE emitted by no path, `h3-replay/src/capture.rs:633-641`); its listing market is core's dated listing record before
the provider's current one (D-700, `capture::listing_exchange_mic`); a cache derived under an earlier listing statement
stands as derived, the statement now recorded beside it (`listing_market_stated_now`; D-701 retired TAPE_LISTING_RESTATED
and D-468's withholding). A capture is withheld whole only when it has no tape (TAPE_UNAVAILABLE, NO_TAPE_MESSAGES,
TAPE_CORRUPT_SEGMENT; `h3-temporal/src/lib.rs:179`, MULTI_TAPE kept there as the vocabulary of earlier bodies). On a live
session (from its 20:00 ET end plus 15 minutes to seven calendar days after it) the capture also records the trades API's
per-bin prints (`H3-TRADES-API-BINS@2`, `h3-replay/src/trades_api.rs:34`; D-682, D-624), and the read rule takes each present
bin's volume and trade count from it (`official::reconcile`, `official.rs:597`). A bin is present on a stream when any of
its minutes holds a message of that stream (D-586 T4; `official.rs:298-328`); TAPE_LATE_START, TAPE_TRUNCATED (the last
bin's end taken at the close + 30 minutes) and TAPE_GAP otherwise. A capture whose quote stream holds no two-sided book at
any bin's close (the replay files before 2025-09-04, provider fault P-23) states its quote bins QUOTE_BOOK_NOT_CAPTURED
(D-586 T7; `h3-temporal/src/lib.rs:140`, `official.rs:379`). The read rule's gates record and withhold nothing else
(`official.rs:357-364`).

### SAI-ACT01: Certified option-activity summary
- **Method:** `SAI-ACT01-CERTIFIED-COHORT-30M-SAME-COHORT-TV@6-D-587` (`h3-asset/src/h4_act01.rs:21`). Layer: base. Reader: Other (registry `:205`); EXPORT roles `cohort_id`, `qualified_count_lower_bound`, `reported_contracts_per_qualified_count`, `opening_count_share`, `closing_count_share`, `five_session_cell_tv`; the rest PERSIST_SUPPORT; the two feed-check roles OBSERVATION (`h3-act01/src/result.rs:240`). 21 scalars, 6 arrays, 2 observations (`result.rs:8-41`). No private roles.
- **Measures:** Option trading activity of a fixed 20-contract cohort on T in 30-minute bins of the XNYS session (13 on a full day). The cohort is chosen at L = T−5 from T−5's EOD chain: the first two expiries on or after the minimum expiry listing at least five calls and five puts, in each expiry and right the five strikes nearest the T−5 raw close by |ln(K/S)| (`h3-act01/src/certificate.rs:104-130`). On T: the cohort's total trade count (`qualified_count_lower_bound`), contracts per trade, the trade-count shares of the first hour, last hour, calls, per contract, right and expiry, the contract HHI and 1/HHI, the count-weighted median and IQR of ln(K/S_T) per right, row-support counts and fractions (`h3-act01/src/lib.rs:151-412`), and the total-variation distance ½Σ|p−q| between T's and T−5's per-contract and per-expiry share vectors (`h3-act01/src/lib.rs:413`; `h3-asset/src/h4_act01_source.rs:457-485`). A (contract, bin) with no row is zero trades where the provider delivers counts (D-037, `lib.rs:210-221`). Across a split, strike reduction or root change in (T−5, T] the cohort is measured at T under its translated codes (D-162, D-167, D-581); a root change and a split in one window compose (D-855). A translated contract T's chain does not list, or one a second T−5 predecessor also becomes, is measured as missing in every bin, never zero (D-795, D-821; `lib.rs:131-139`, `:144-150`), recorded in `not_measured_at_t` (`result.rs:173`).
- **Standard:** Vyreon's own convention (D-036 selection rule `ACT01.NEAREST_RAW_LOG_MONEYNESS.2E.2R.5K.V1`, `result.rs:46`). HHI and its numbers-equivalent 1/HHI (Herfindahl–Hirschman; from memory); total variation distance ½Σ|p−q| (standard definition; from memory). The translation follows OCC By-Laws Art. VI §11A and Rule 2803 for splits and strike reductions and OCC's no-term-change treatment of a ticker change (from memory, as D-581 and D-855 cite them).
- **Inputs:** T−5's published EOD chain and T−5's raw close (selection); Intrinio per-contract option intervals at 30 minutes for the 20 contracts at T and T−5 (`h3-act01/src/source.rs`; category `act01`); VS-P01 and INT-TEMP-IP01 (graph `:99`); T's chain for a translated cohort; the day's pooled option-feed check bound as source `option_feed` (`views::Day::option_feed_source`, `vyreon-cli/src/views.rs:2134`; `h3-act01/src/feed.rs`; D-587). The capture's recorded source cutoff settles one microsecond after its last retrieval (D-771; no value).
- **Qualifiers and observations:** PARTIAL_SAMPLE on the supported readings of `PARTIAL_WHEN_UNMEASURED` (every count, share and moneyness reading) when contracts are not measured at T (D-795; `result.rs:178-192`, `:347-356`); no other qualifier. OBSERVATION (D-587): `feed_check.c30.interval_over_eod`, `.interval_over_snapshot` (`result.rs:41`), SUPPORTED or WITHHELD REFERENCE_ABSENT when that reference's pooled volume is 0 or covers no contract (`feed.rs:22`, `:64`, `:76-79`); NONE and faulted bodies state their own reason on them. The ratios on a real day are untested until the canary (D-587).
- **Undefined on the day:** ZERO_DENOMINATOR (own exact integer test) on the shares, HHI, effective count and moneyness quantiles when the qualifying count is 0 (`lib.rs:100-115`, `:290-330`) and on contracts per trade when the jointly counted trades are 0 (`lib.rs:250-258`): conditional (6.0 (h)) on `qualified_count_lower_bound` > 0. The two TV roles ZERO_DENOMINATOR when either endpoint's count is 0 (`h4_act01_source.rs:480-484`), counted conditional by core's sensor-level row. NO_QUALIFYING_COHORT on every role when T−5's chain has fewer than two eligible expiries (`certificate.rs:118`; `result.rs:56`). Non-finite: `Number::supported` refuses it (`lib.rs:25`): ENGINE FAULT.
- **Absent:** MISSING_REQUIRED_INPUT when no trade count was delivered (D-237: null before 2024-11-26, `lib.rs:117-128`, `:246-253`) and on the TV when an endpoint lacks counts, or when a contract is not measured at T (the change needs all twenty, D-795; `h4_act01_source.rs:457-462`); MISSING array cells for a contract whose rows all carry a null count; INVALID_REQUIRED_INPUT on contracts per trade when a row states zero trades with positive volume (`lib.rs:254`); EMPTY_DELIVERED_POPULATION when T−5's chain was delivered empty; SPLIT_UNTRANSLATABLE / ROOT_UNTRANSLATABLE on every role when nothing in the cohort is measurable at T (every code unlisted or merged) or the cohort sits under two roots (D-636, D-856: the NONE body names the cause, `result.rs:62-83`); NO_GOVERNED_COHORT_CERTIFICATE for an adjustment in the window without an image (`Crossing::Unknown`, another instrument); PROVIDER_COVERAGE_START before the provider's first per-contract interval (`views.rs:1834-1859`); PROVIDER_INPUT_MISSING for a lacking cohort input; ENGINE_FAULT for the family's own 30-minute capture failing its seals (`vyreon-cli/src/option_feed.rs:253`).
- **Not applicable:** none.
- **Engine limit:** TWO_ADJUSTMENTS_NOT_TRANSLATED on every role when two adjustments fall in [T−5, T] (D-858; `result.rs:69`; `views.rs:1722-1723`): the engine does not carry a cohort through a list of images; core counts it ENGINE FAULT and alerts on a published day (core C-230). Untested until a real day.
- **Retired here:** the option-feed outage mask (D-635; no caller passed one since D-079's amendment); the whole-cohort refusals for one unlisted, merged or partly identified contract (D-795, D-821) and for a root change with a split (D-855); the governance NONE on a refused translation (D-856 states its cause); the feed check's NONE route (D-574).
- **Remaining withholdings without a ground:** none (guard census C-230: SPLIT_UNTRANSLATABLE MIXED, ROOT_UNTRANSLATABLE ABSENT, NO_GOVERNED_COHORT_CERTIFICATE OTHER-INSTRUMENT, TWO_ADJUSTMENTS_NOT_TRANSLATED engine-limited).
- **State:** BUILT, NOT VERIFIED ON A REAL DAY; changed since eng-rel2 by D-587 (the label `@6-D-587`: the feed-check observations), D-635, D-636, D-795, D-821, D-855, D-856 and D-858 (no label moved: the kernels' method is unchanged; D-856's reason change is tied in core's image-diff explanations). The translated-cohort paths (D-795, D-821, D-855, D-858) are untested until a real day; D-856's witness is AVGO 2024-07-15.
- **Disagreements:** none found.

### SAI-ACT01-INTRADAY: Certified activity over time
- **Method:** `ACT_CERTIFIED_COHORT_FIELD-30M-TEMPORAL-VIEW@5` (`h3-asset/src/h4_activity_view.rs:80`). Layer: base. Reader: Other (registry `:213`): the copied scalars keep the parent's visibility; the count-by-time arrays and the four lattice panels EXPORT, the other arrays PERSIST_SUPPORT. DLM-UNUSUALNESS scores none of the copied scalars (`h5-derived/src/unusual.rs:81-85`).
- **Measures:** SAI-ACT01's cohort on T over time: the parent's first 20 scalar roles copied value for value (the expiry TV is not copied), the trade count per 30-minute bin and its share of the session's count, the per-contract, per-right and per-expiry count shares, and four 5-strike × bins lattices (expiry 1/2 × call/put) of each cell's share of the session's count (`h3-act01/src/intraday.rs:33`, `:337`). The parent body is reproduced from this lattice before the view is built (`from_parent_lattice`, `intraday.rs:337-400`). A contract not measured at T is a missing count in every cell (D-795).
- **Standard:** Vyreon's own convention (D-036, D-037). ARRAY_REF coordinates carry state and reason, their support the array's (D-582 row 3, D-110 12).
- **Inputs:** the SAI-ACT01 parent and its retained cohort view, VS-P01 at T, INT-TEMP-IP01 (graph `:107`); the same 30-minute interval rows as SAI-ACT01 at T.
- **Qualifiers and observations:** PARTIAL_SAMPLE on the supported count-based readings when the parent records contracts not measured at T (D-795; `intraday.rs:216-219`, `:250`, `:601`, validator `:898-907`). OBSERVATION (D-587): the parent's two `feed_check.c30.*` roles, reproduced as the parent states them (`intraday.rs:203`, `:298`, `:569-579`).
- **Undefined on the day:** ZERO_DENOMINATOR on every lattice cell and panel when the session's qualifying count is 0 (`intraday.rs:107`, `:544`); the copied scalars' ZERO_DENOMINATOR as SAI-ACT01's (conditional 6.0 (h)); NO_QUALIFYING_COHORT on every role from a NONE parent. Non-finite: refused (ENGINE FAULT).
- **Absent:** MISSING_REQUIRED_INPUT for every count when no row carries a trade count (D-237, `intraday.rs:82`) and on a lattice cell whose row's count is null (`:129`, `:137`); INVALID_REQUIRED_INPUT for an invalid count (`:122`); the parent's NONE reasons (EMPTY_DELIVERED_POPULATION, SPLIT_UNTRANSLATABLE, ROOT_UNTRANSLATABLE, NO_GOVERNED_COHORT_CERTIFICATE) and containment as SAI-ACT01; TWO_ADJUSTMENTS_NOT_TRANSLATED (engine limit, D-858).
- **Not applicable:** none.
- **Retired here:** the option-feed outage mask (D-635: `evaluate_lattice_with_outages` deleted); the whole-cohort refusals (D-795, D-821, D-855).
- **Remaining withholdings without a ground:** none.
- **State:** BUILT, NOT VERIFIED ON A REAL DAY; changed since eng-rel2 by D-587 (`@5`: the feed-check observations), D-635, D-795, D-821, D-855, D-856, D-858 (label unchanged). Translated-cohort paths untested until a real day.
- **Disagreements:** none found.

### INT-ACT-TV15: Internal certified-cadence sensitivity
- **Method:** `INT-ACT-TV15-COMMON-SUPPORT-TWO-CADENCE@6` (`h3-asset/src/h4_activity_view.rs:164`). Layer: base. Reader: Dispositions, default PERSIST (registry `:214`); the body is an `EXECUTED_PRIVATE_CONTROL` (`h3-act01/src/tv15.rs:174`, `:268`): its pair and aggregate rows stay private. Four OBSERVATION roles (`tv15.rs:74`), visibility OBSERVATION since D-591 (2) (`result.rs:240`).
- **Measures:** For the ACT01 cohort on T at 15- and 5-minute cadence: for each pair of adjacent bins, the total-variation distance between the two bins' trade-count share vectors over the contracts whose counts are known in both (common support), with `common_support_fraction` (common contracts / 20); per cadence the sum and maximum of the supported pair TVs and their TV-weighted time centroid (`tv15.rs:642-830`). TV bounded at 1 against rounding (`tv15.rs:864-865`).
- **Standard:** Vyreon's own convention (D-237, D-037); TV distance ½Σ|p−q| (from memory).
- **Inputs:** Intrinio per-contract option intervals at 15 and 5 minutes for the 20 cohort contracts (`h3-act01/src/cadence_source.rs`); SAI-ACT01-INTRADAY and INT-TEMP-IP01 (graph `:108`); the day's feed-check view its SAI-ACT01 grandparent bound (D-587).
- **Qualifiers and observations:** no qualifier (private rows). OBSERVATION (D-587): `feed_check.c15.interval_over_eod`, `.c15.interval_over_snapshot`, `.c5.interval_over_eod`, `.c5.interval_over_snapshot`, SUPPORTED or WITHHELD REFERENCE_ABSENT as on SAI-ACT01.
- **Undefined on the day:** a pair with common contracts whose total at either bin is 0: ZERO_DENOMINATOR (D-586 T14; `tv15.rs:760-763`); the centroid ZERO_DENOMINATOR when the supported TVs sum to 0 (`:812-824`); NO_QUALIFYING_COHORT from a NONE parent. Non-finite: ENGINE FAULT.
- **Absent:** a pair with no common contract INSUFFICIENT_ELIGIBLE (`tv15.rs:764-765`); every pair and aggregate MISSING_REQUIRED_INPUT when no delivered row carries a trade count (D-237, `:692-707`); a contract not measured at T has no count in any bin and the pairs read the common rest (D-795, `:699-705`); the NONE parent's reasons in the `cohort_state` row.
- **Not applicable:** none.
- **Retired here:** the 16-of-20 common-contract floor and its validator's 0.8 (D-586 T14: a pair is measured on any common contract with positive totals, the support recorded); the option-feed outage vectors (D-635); the whole-cohort refusals (D-795).
- **Remaining withholdings without a ground:** none.
- **State:** BUILT, NOT VERIFIED ON A REAL DAY; changed since eng-rel2 by D-586 T14 (rides `@5`), D-587 (`@6`: the feed-check observations), D-591 (2) (the observations' visibility; blocker fix, no value), D-635, D-795. The mixed-support pair has no frozen real case (D-586: untested).
- **Disagreements:** none found. (The pair-TV sum and maximum are over the supported pairs only and state no PARTIAL_SAMPLE; the rows are private and carry no qualifier field: recorded, not a disagreement with a decision.)

### SAI-EXQ01: Execution relative to same-row returned quotes
- **Method:** `SAI-EXQ01-CROSS-SECTIONAL-ARITHMETIC@5` (`h3-asset/src/exq01_present_result.rs:61`). Layer: base. Reader: Other (registry `:206`); every descriptor, count and summary EXPORT, the eligible-event operand PERSIST, the print check OBSERVATION (`exq01_present_result.rs:144-149`).
- **Measures:** Over T's regular-session prints of the ACT01 cohort's 20 contracts, each with the bid and ask the provider returns on the same row: per eligible print e = 2|p − m|/m and ℓ = (p − m)/(a − b) (`h3-exq01/src/lib.rs:102-180`); published: counts (delivered, eligible, each exclusion class, the size classes), the eligible fraction, median and IQR of e and of ℓ (type 7), the size-weighted median of e, and the shares of prints within 0.05 of the bid, of the ask, and outside the quote by more than 0.05 (0.025 and 0.10 kept privately, `lib.rs:278`).
- **Standard:** relative effective spread 2|p−m|/m (SEC Rule 605's effective spread; from memory); trade location in the quote (the Lee–Ready quote rule's basis; from memory); Hyndman & Fan (1996) type 7 (from memory). The 0.05 band is Vyreon's own convention.
- **Inputs:** Intrinio per-contract option trades with same-row bid and ask for T's session (category `exq01`, perishable: the provider keeps about five sessions); the ACT01 certificate as scope (graph `:100`, no measurement parent); the day's feed-check view for the print check's EOD counts (D-587). The capture's recorded cutoff settles at its end (D-676; no value).
- **Qualifiers and observations:** no qualifier (role `qualifiers` always empty, `exq01_present_result.rs:116`). OBSERVATION (D-587): `print_check.print_volume`, `print_check.eod_volume` (REFERENCE_ABSENT unless the chain counts every cohort contract), `print_check.print_over_eod` (ZERO_DENOMINATOR over an EOD volume of 0, REFERENCE_ABSENT without one; `h3-act01/src/feed.rs:133-146`; `exq01_present_result.rs:153-200`). Witness: ETHA1 2026-11-20 (202 / 202 / 1.0); the zero-reference branches untested.
- **Undefined on the day:** the summaries INSUFFICIENT_ELIGIBLE when no print is eligible, the size-weighted median ZERO_DENOMINATOR when eligible prints carry no positive size (`exq01_present_result.rs:255-261`); EMPTY_DELIVERED_POPULATION on the summaries when no print was delivered (the counts publish 0; `:281`); NO_QUALIFYING_COHORT on every role (`h3-asset/src/exq01_none_candidate.rs:47-51`). Non-finite: `finite()` refuses it (`lib.rs:78-80`): ENGINE FAULT.
- **Absent:** EVENT_SOURCE_NOT_RETAINED on every count, summary and the operand when the cohort exists but no capture of T's prints does (`exq01_present_result.rs:55`; core classes it BEFORE DATA BEGINS before 2026-10-23); NO_GOVERNED_EXECUTION_SCOPE_CERTIFICATE (`exq01_none_candidate.rs:7`) or the ACT01 NONE plan's reason (`:51`: EMPTY_DELIVERED_POPULATION, SPLIT_UNTRANSLATABLE, ROOT_UNTRANSLATABLE, TWO_ADJUSTMENTS_NOT_TRANSLATED); ENGINE_FAULT when the print capture failed here (`vyreon-cli/src/views.rs:2119-2127`).
- **Not applicable:** none in the engine (core's first-dates table makes EVENT_SOURCE_NOT_RETAINED BEFORE DATA BEGINS).
- **Retired here:** the feed-check NONE route (D-574).
- **Remaining withholdings without a ground:** none withholds a role. A crossed returned quote (a < b) and a locked one (a = b) are excluded from the eligible prints and counted (`lib.rs:149-155`): e is defined on both and ℓ on a crossed one (section 7, open point).
- **State:** BUILT, NOT VERIFIED ON A REAL DAY; changed since eng-rel2 by D-587 (`@5`: the print check). D-795 leaves it unchanged (it pools the cohort's prints at T). D-603 changed its tests only.
- **Disagreements:** none against a decision.

### SAI-EXQ01-TEMPORAL: Private event-order preservation
- **Method:** `SAI-EXQ01-TEMPORAL-PRIVATE-PRESERVATION@4` (`h3-asset/src/exq01_temporal_present_result.rs:11`; `h4_exq01_temporal.rs:11`). Layer: base. Reader: Other (registry `:215`); every role PERSIST. Nothing reaches readers.
- **Measures:** The order of T's eligible cohort prints: each eligible event's reference in (event time, provider sequence, source id) order, cut into complete blocks of 20 and a remainder (`h3-exq01/src/temporal.rs`). No number is computed.
- **Standard:** Vyreon's own convention (spec 1.3.1 reference 05 §5.7, the IP01 row "retain event order privately", `h3-temporal/src/ip01.rs:44`).
- **Inputs:** SAI-EXQ01's private eligible-event directory; INT-TEMP-IP01 (graph `:109`).
- **Qualifiers and observations:** none.
- **Undefined on the day:** none in the code; a parent without eligible events gives a `parent_state` role naming the parent's reason.
- **Absent:** the parent's EVENT_SOURCE_NOT_RETAINED and NONE reasons; containment as any slot.
- **Not applicable:** none.
- **Retired here:** none.
- **Remaining withholdings without a ground:** none.
- **State:** BUILT, NOT VERIFIED ON A REAL DAY; unchanged since eng-rel2 (label `@4`, D-574).
- **Disagreements:** none found.

### PCR-UPATH-I01: Sampled 15-minute price path
- **Method:** `PCR-UPATH-I01-SAMPLED-PATH@18` (`h3-asset/src/h4_interval_measure.rs:115`). Layer: base. Reader: Other (registry `:207`): eleven summaries and two plots EXPORT, `intraday15.source` PERSIST, the bar record, `bins_present` and `bins_ohlc_unordered` OBSERVATION. `sampled_session_return` is not scored by DLM-UNUSUALNESS.
- **Measures:** The session's price path on the 15-minute XNYS grid (26 bins; 14 on an early close; `h3-temporal/src/upath.rs:87-327`). A present bin's level is its close; its increment ln(level / the last level before it), bin 0's from its open; a zero-trade bin carries the level of the bin immediately before (D-027), never across an absent bin; a present last bin without trades whose close is the listing market's closing statement holds that close as its level (D-630, `upath.rs:162-176`); a bin whose prices are out of order publishes them (D-631). Published: sampled QV Σr², net-to-gross |Σr|/Σ|r|, the positive-increment and largest-increment QV shares, the QV time centroid, current and maximum log drawdown from bin 0's open, the opening and closing hour QV shares, the session return Σr = ln(C_last/O_0), the raw log range ln(max high / min low) over present bins, and per-bin increment and QV-share plots. Observations: the official daily bar's OHLC, tape minus official for each, the close's source, `bins_present`, and `bins_ohlc_unordered` (the present bins whose prices are out of order, D-631; `upath.rs:63-64`, `h3-temporal/src/lib.rs:236`). On a live session the bins' trade counts are the trades API's (D-682).
- **Standard:** realized variance from intraday returns (Andersen–Bollerslev–Diebold–Labys; Barndorff-Nielsen–Shephard; from memory); 15-minute sampling is Vyreon's (D-089). Which prints set the open, close and range: the CTS and UTP sale-condition tables (from memory, as D-089 and D-412 cite them). Completeness 75% of scheduled bins, 40 CFR Part 50 App. K/T (from memory, D-574).
- **Inputs:** T's consolidated replay capture (section intro); the official daily bar (Intrinio `stock_prices`), retained beside D111's copy for every capture, a session withheld whole included (D-633); D111-TEMP01 and INT-TEMP-IP01 (graph `:101`).
- **Qualifiers and observations:** with a bin absent, PARTIAL_SAMPLE on QV, the shares, centroid and net-to-gross (counted by the bins holding a level, D-586 T10; `upath.rs:229-233`), UPPER_BOUND on both drawdowns, LOWER_BOUND on the raw range, none on the session return; BELOW_75_COMPLETE under ceil(0.75 n) (`h3-temporal/src/lib.rs:182-191`). The QV-share plot carries the session QV's labels (D-586 T10).
- **Undefined on the day:** ZERO_DENOMINATOR on net-to-gross, the four QV shares and the centroid when the sampled QV is exactly 0 (`upath.rs:304-307`), own test. DEGENERATE_INPUT on a bin holding a price at or below zero (D-631; `h3-temporal/src/lib.rs:212-226`); an anchor bin present without a level states its own cell's reason (D-586 T10, `upath.rs:202`). Non-finite: `UpathError::Arithmetic` (`upath.rs:69-85`), ENGINE FAULT.
- **Absent:** a summary needing bin 0's open or the last bin's close states that bin's reason; a bin's TAPE_LATE_START, TAPE_TRUNCATED, TAPE_GAP; a capture withheld whole: TAPE_UNAVAILABLE, NO_TAPE_MESSAGES, TAPE_CORRUPT_SEGMENT; MISSING_REQUIRED_INPUT when no term exists; OFFICIAL_BAR_UNAVAILABLE on the bar record only; PROVIDER_INPUT_MISSING for a tape the plan found lacking (D-670).
- **Not applicable:** none.
- **Retired here:** MULTI_TAPE (D-625: a security's messages on two tapes are read); TAPE_LISTING_RESTATED (D-701); a non-statement close outside its range as DEGENERATE_INPUT (D-631, census U15); the listing close of a last bin read as a D-027 carry or left without a level (D-630); the governed trade outage clause of IP01 (D-844).
- **Remaining withholdings without a ground:** none.
- **State:** BUILT, NOT VERIFIED ON A REAL DAY; changed since eng-rel2 by D-586 (T4, T5, T10, T11; rode @17), D-625, D-630 and D-631 (`@18`), D-633, D-682 and D-701. D-630's path and D-631's non-statement case are untested until a real day.
- **Disagreements:** none found.

### PCR-UACT-I01: Separate interval volume and trade-count activity
- **Method:** `PCR-UACT-I01-ACTIVITY@11` (`h3-asset/src/h4_interval_measure.rs:172`). Layer: base. Reader: Other (registry `:208`): ten summaries and the two 30-minute arrays EXPORT, the two 15-minute arrays PERSIST, the day-volume, tape-record and trades-API roles OBSERVATION.
- **Measures:** Regular-session consolidated volume (shares) and trade count on the 15-minute grid; per family over the bins present: the total, the opening-hour share, the closing-hour share, the largest bin's share and the time centroid Σv_k(k+0.5)/(total·n) (`h3-temporal/src/uact.rs:57-100`); 30-minute sums of adjacent bins (EXPORT; a cell holding one of its two bins is that bin's value, LOWER_BOUND, D-632; `uact.rs:129-131`, `uact_result.rs:340-360`) and the 15-minute values (PERSIST). On a live session each present bin's volume and trade count are the trades API's (D-682). Observations: `day_volume.*` (the tape's counted day volume, the provider's daily volume, their ratio; D-569), eight `tape.*` roles (`h3-temporal/src/tape_record.rs:26-34`: bins scheduled and present per stream, per-bin presence, the skipped share of identified messages (D-586 T6), the lowest regular-session minute's activity against its neighbours (D-586 T4), and `tape.other_tape_messages`, the security's messages on its other tapes (D-625)), and four `trades_api.*` arrays (the tape's own volume and trade count, the API's minus the tape's; `tape_record.rs:111`).
- **Standard:** consolidated volume by the CTS/UTP sale-condition tables (from memory, D-574); shares and centroid Vyreon's own; 75% boundary 40 CFR Part 50 App. K/T (from memory, D-574).
- **Inputs:** T's consolidated replay capture with its counted day volume and, on a live session, its trades-API record; the official daily volume; D111-TEMP01, INT-TEMP-IP01 (graph `:102`).
- **Qualifiers and observations:** with a bin absent, LOWER_BOUND on each total, PARTIAL_SAMPLE on the shares and centroid, BELOW_75_COMPLETE under 75% (`uact.rs:57-75`); LOWER_BOUND on a 30-minute cell holding one bin (D-632). Observations carry none.
- **Undefined on the day:** ZERO_DENOMINATOR on the four shares and the centroid when the family's total is exactly 0 (`uact.rs:75`); `day_volume.tape_to_official_ratio` ZERO_DENOMINATOR when the official volume is 0 (conditional 6.0 (h); `uact_result.rs:57-62`); `tape.skipped_message_share` ZERO_DENOMINATOR with no message; `tape.lowest_minute_share` NO_COMPARABLE_MINUTE when no minute qualifies. Non-finite: `UactError::Arithmetic`, ENGINE FAULT.
- **Absent:** a window share with no bin present states its first bin's reason; a 30-minute cell is absent only when both bins are (D-632); the bin and capture reasons as PCR-UPATH-I01; OFFICIAL_VOLUME_UNAVAILABLE on the official volume and ratio only (`h3-replay/src/official.rs:543`); TRADES_API_NOT_CAPTURED on the four `trades_api.*` arrays without a record (`tape_record.rs:90`, `:121-124`).
- **Not applicable:** none.
- **Retired here:** the 30-minute cell withheld for one absent half (D-632); MULTI_TAPE (D-625); TAPE_LISTING_RESTATED (D-701); the reader's own 2% day-volume gate (D-621, read by no published value since D-569); the trade outage clause of IP01 (D-844).
- **Remaining withholdings without a ground:** none.
- **State:** BUILT, NOT VERIFIED ON A REAL DAY; changed since eng-rel2 by D-586 (T4, T6; rode @10), D-682 (`@11`: the trades API's bins), D-625 and D-632 (ride @11), D-701. D-682 is proven when a nightly publishes `trades_api.*` supported; D-632 untested until a real day.
- **Disagreements:** none found. (D-682's "no break is marked" at a change between replay and trades API was re-read and kept by D-730 item 6.)

### PCR-UQTR-I01: Returned interval-close quote widths
- **Method:** `PCR-UQTR-I01-QUOTE-WIDTH@11` (`h3-asset/src/h4_interval_measure.rs:220`). Layer: base. Reader: Other (registry `:209`): six summaries and the width plot EXPORT, `quote_width.source15` PERSIST, `bins_present` OBSERVATION.
- **Measures:** At each 15-minute bin's close, the NBBO the SIP published with the replay, its relative width (ask − bid)/midpoint (zero when locked, negative when crossed; `h3-temporal/src/uqtr.rs:66-88`), and over the bins with a width: their count, median and 90th percentile (type 7), maximum, the width time centroid weighted by |width| (D-586 T9; `uqtr.rs:104-122`), and the largest change between adjacent bins.
- **Standard:** relative quoted spread on the NBBO; NBBO as defined by Reg NMS Rule 600(b), read from the SIP's NBBO appendage (CQS Pillar Output v2.11b, UTP Output v4.1, as D-574 cites them; not re-read); type 7 (from memory). The |width| weighting of the centroid is the engine's own (D-586 T9: no published standard). A change of reader is a break of instrument: SDMX CL_OBS_STATUS "B" (D-570, D-574 D4).
- **Inputs:** T's consolidated replay capture (quote stream); D111-TEMP01, INT-TEMP-IP01 (graph `:103`).
- **Qualifiers and observations:** the eligible count LOWER_BOUND with a quote bin absent (none on a capture withheld whole); the median, p90 and centroid PARTIAL_SAMPLE and the maximum and largest change LOWER_BOUND when a bin has no width (a bin present without a two-sided close counts as a width not observed, D-586 T8); each BELOW_75_COMPLETE under 75% (`uqtr.rs:135-163`); BREAK_IN_SERIES on every summary and the plot on the first session read by another reader than the security's last, in either direction (D-586 T1; `h3-replay/src/official.rs:644-667`); OBSERVATION `bins_present`.
- **Undefined on the day:** QUOTE_BOOK_ONE_SIDED on a present bin whose close has no positive bid and ask (`official.rs:344-355`); the centroid ZERO_DENOMINATOR when every width is 0 (all closes locked; `uqtr.rs:161`). Non-finite: `UqtrError::Arithmetic`, ENGINE FAULT.
- **Absent:** QUOTE_BOOK_NOT_CAPTURED on the quote bins of a capture that holds no two-sided book at any close (D-586 T7; every cache before 2025-09-04, P-23); the quote stream's bin and capture reasons as PCR-UPATH-I01; a summary with no term states the first bin without one. A cache of the earlier reader (`@14`, `consolidated.rs:84`) keeps its QUOTE_BOOK_LOCKED / QUOTE_BOOK_CROSSED reasons (`official.rs:348-351`).
- **Not applicable:** none.
- **Retired here:** a centroid weighted by signed widths (D-586 T9); TAPE_LISTING_RESTATED (D-701); MULTI_TAPE (D-625); the reader's 0.9 quote-book share (D-621, read by no published value).
- **Remaining withholdings without a ground:** none.
- **State:** BUILT, NOT VERIFIED ON A REAL DAY; changed since eng-rel2 by D-586 (T1, T7, T8, T9; rode @11), D-588 O5 (the task key states the reader break), D-625, D-701. The @14-after-@16 break direction has no frozen real case (D-586: untested).
- **Disagreements:** none found.

### D111-TEMP01: Intraday grid and family-local support
- **Method:** `D111-TEMP01-FOUR-FAMILY-GRID@16` (`h3-asset/src/h4_d111.rs:52`). Layer: base. Reader: Other (registry `:210`): `grid_state` and the eight support arrays EXPORT, `source_binding` PERSIST.
- **Measures:** For each 15-minute bin of T's session, whether each of four families read from the tape is supported (OHLC, volume, trade count, the closing quote) and, for each adjacent pair, whether both bins are (`h3-temporal/src/lib.rs:316`). Booleans with a state (SUPPORTED, MISSING, UNSUPPORTED) and reason per cell. On a live session the trade-count family reads the trades API's count (D-682).
- **Standard:** Vyreon's own convention (D-094, D-574); the missingness literal is the definition (D-582 row 9, D-110 14).
- **Inputs:** T's consolidated replay capture (section intro); the daily `stock_prices` page for the official figures, retained for every capture (D-633); no parent (graph `:104`).
- **Qualifiers and observations:** BREAK_IN_SERIES on `quote_state` and `quote_adjacency` on the first session read by another reader than the security's last, either direction (D-586 T1; `h3-temporal/src/result.rs:182-194`). No OBSERVATION role.
- **Undefined on the day:** DEGENERATE_INPUT for a price at or below zero (D-631; `h3-temporal/src/lib.rs:212-226`), a negative volume (`:284-285`), or a non-positive midpoint (`:309-310`); QUOTE_BOOK_ONE_SIDED on a quote cell without two sides. Prices out of order publish (D-631). Non-finite: the body fails RFC 8785 (ENGINE FAULT).
- **Absent:** MISSING_REQUIRED_INPUT for a field the bin lacks; the tape's bin and capture reasons and QUOTE_BOOK_NOT_CAPTURED as PCR-UQTR-I01.
- **Not applicable:** none.
- **Retired here:** a close outside its bin's range as DEGENERATE_INPUT (D-631); MULTI_TAPE (D-625); TAPE_LISTING_RESTATED (D-701); RESTATE_FAILED as a fault of D111 (D-586 T13).
- **Remaining withholdings without a ground:** none.
- **State:** BUILT, NOT VERIFIED ON A REAL DAY; changed since eng-rel2 by D-586 (T1, T4, T13; rode @15), D-631 (`@16`), D-633 (no label: body unchanged), D-682, D-625, D-701. D-631's non-statement case is untested until a real day (INDA 2024-07-17 is the statement case).
- **Disagreements:** none found.

### INT-TEMP-EVC01: Strictly-prior same-slot events
- **Method:** `INT-TEMP-EVC01-TYPE7-Q90@22` (`h3-asset/src/h4_evc01.rs:41`). Layer: base. Reader: Other (registry `:211`): `bin_state` and `episode` PERSIST, the three baseline roles EXPORT_SUPPORT.
- **Measures:** For each 15-minute slot and three measures (PCR-UPATH-I01's squared increment, PCR-UACT-I01's 15-minute volume, PCR-UQTR-I01's relative width): T's value, the type-7 90th percentile of the same slot over the prior sessions of the same session type among the 252 calendar sessions before T, a flag when T's value exceeds it, and episodes of consecutive flagged bins (`h3-temporal/src/evc01.rs:356-460`). The width is signed: a crossed close's negative width is a value, its q90 and flag read it (D-584 (1); `evc01.rs:17-23`). The width's series is the sessions read by T's instrument (reader method and read rule): a prior read by another is not pooled and not a member (D-586 T1; `h3-asset/src/h4_evc_history.rs:257-279`). Prior volumes are put on T's share basis through the daily bars' split ratios; an unknown ratio is recorded and translates nothing (D-586 T3; `evc01.rs:113-145`). On a live session T's volume and the priors' are the trades API's (D-682).
- **Standard:** Hyndman & Fan (1996) type 7 (from memory); the 75% boundary of 40 CFR Part 50 App. K §2.3(a) / App. T §3.1(b) (D-572, from memory); exceedance of the prior q90 is Vyreon's own (D-082, D-271).
- **Inputs:** T's D111, UPATH, UACT and UQTR bodies and INT-TEMP-IP01 (graph `:105`); up to 252 prior sessions' tape caches recomputed through the same kernels (`h4_evc_history.rs`); the daily bars' split ratios.
- **Qualifiers and observations:** BELOW_75_COMPLETE on a bin's q90 drawn from fewer than ceil(0.75 × the slot's members) priors, the members the window's sessions of T's session type on which the measure's series exists (D-586 T2; `evc01.rs:67-69`, `:301-305`, `:454`), inside the private `bin_state` rows.
- **Undefined on the day:** the flag INSUFFICIENT_ELIGIBLE when the slot has no prior value (q90 of an empty set; `evc01.rs:426-450`, `PRIOR_MINIMUM` 1 at `:107`); the baseline roles NO_PRIOR_HISTORY on the history's first session (`h3-temporal/src/evc01_result.rs:46`, `:93-101`). Non-finite: `EvcError::Arithmetic`, ENGINE FAULT.
- **Absent:** each current cell keeps its parent's state and reason; a tape session of the history the current reader cannot read is a missing sample (D-577 4.0.6, `h4_evc_history.rs:43-45`); a current tape bound absent gives PROVIDER_INPUT_MISSING.
- **Not applicable:** none.
- **Retired here:** TAPE_LISTING_RESTATED in the history and the index's `listing_restated`/`listing_key` (D-701, which also retired D-634's field); a negative width as `InvalidInput` (D-584 (1)); the fixed 189 boundary (D-586 T2); a prior pool of mixed instruments for the width (D-586 T1); an unknown split ratio stopping the pool (D-586 T3); T's failed materialize replacing a usable history (D-586 T13).
- **Remaining withholdings without a ground:** none.
- **State:** BUILT, NOT VERIFIED ON A REAL DAY; changed since eng-rel2 by D-584 (1), D-586 (T1, T2, T3, T13; rode @21), D-630 and D-631 (`@22`: the path cell), D-682, D-701. The prior path of a negative width and a negative q90 are untested on a real prior (D-584).
- **Disagreements:** none found.

### INT-TEMP-IP01: Temporal preservation registry control
- **Method:** `INT-TEMP-IP01-FROZEN-REGISTRY@3-D-844` (`h3-asset/src/h4_ip01.rs:13`). Layer: base. Reader: Other (registry `:212`); one role `state`, TEXT, EXPORT_QUALIFICATION.
- **Measures:** A control, not a market measurement: PASS when the identity of the compiled temporal-preservation registry (the spec 1.3.1 reference 05 §5.7 table, its output and reader registries, and the owner-adopted successor boundaries) equals the active registry view's, else CONTROL_FAILED (`h3-temporal/src/ip01.rs:166`, `:239-248`).
- **Standard:** Vyreon's own convention (the release's preservation table; D-480 successor rows).
- **Inputs:** the embedded specification documents and the registry view; no provider input; no parent (graph `:106`).
- **Qualifiers and observations:** none.
- **Undefined on the day:** none in the code.
- **Absent:** none; CONTROL_FAILED is an engine control state (core counts it ENGINE FAULT, `watch::ENGINE_REASONS`).
- **Not applicable:** none.
- **Retired here:** the successor rows' clauses for the deleted trade and option-feed outage masks (D-844; `ip01.rs:72-76`).
- **Remaining withholdings without a ground:** none.
- **State:** BUILT, NOT VERIFIED ON A REAL DAY; changed since eng-rel2 by D-844 (`@3-D-844`; `@2` is published).
- **Disagreements:** none found.

### IDX-SPX-LATTICE: SPX native reported-OI lattice
- **Method:** none: no kernel and no catalogue owner (grep of `h3-asset/src/catalogue.rs`: no IDX or VIX route). Layer: base (registry `:222`). Reader: Other; members `Members::None`, which yields no slot (`vyreon-sensors/src/lib.rs:80`).
- **Measures:** not computed. The release defines it as `measure.native_lattice` on the SPX index object (`specifications/science/OWNER_TRACEABILITY.json:3663`, target slots 0).
- **Standard:** none established (not built).
- **Inputs:** none read.
- **Qualifiers and observations:** none.
- **Undefined on the day:** none.
- **Absent:** none (no slot).
- **Not applicable:** no slot: the FREE_REPORT_64 profile has no index object. The engine writes no NOT_APPLICABLE body; graph family INACTIVE (`vyreon-graph/src/lib.rs:48`, `:116`), left out of the bundle's families (`vyreon-cli/src/bundle.rs:289`).
- **Retired here:** none.
- **Remaining withholdings without a ground:** none.
- **State:** NOT BUILT (registry and graph rows only); unchanged since eng-rel2.
- **Disagreements:** none found.

### IDX-NDX-LATTICE: NDX native reported-OI lattice
- **Method:** none (no kernel). Layer: base (registry `:223`). Reader: Other; members None.
- **Measures:** not computed; release `measure.native_lattice` on NDX (`OWNER_TRACEABILITY.json:3692`, target slots 0).
- **Standard:** none established.
- **Inputs:** none read.
- **Qualifiers and observations:** none.
- **Undefined on the day:** none.
- **Absent:** none (no slot).
- **Not applicable:** no slot: no index object in the profile; graph INACTIVE (`vyreon-graph/src/lib.rs:117`).
- **Retired here:** none.
- **Remaining withholdings without a ground:** none.
- **State:** NOT BUILT; unchanged since eng-rel2.
- **Disagreements:** none found.

### IDX-RUT-LATTICE: RUT native reported-OI lattice
- **Method:** none (no kernel). Layer: base (registry `:224`). Reader: Other; members None.
- **Measures:** not computed; release `measure.native_lattice` on RUT (`OWNER_TRACEABILITY.json:3721`, target slots 0).
- **Standard:** none established.
- **Inputs:** none read.
- **Qualifiers and observations:** none.
- **Undefined on the day:** none.
- **Absent:** none (no slot).
- **Not applicable:** no slot: no index object in the profile; graph INACTIVE (`vyreon-graph/src/lib.rs:118`).
- **Retired here:** none.
- **Remaining withholdings without a ground:** none.
- **State:** NOT BUILT; unchanged since eng-rel2.
- **Disagreements:** none found.

### VIX-DERIVATIVE-LATTICE: VIX native reported-OI lattice
- **Method:** none (no kernel). Layer: base (registry `:225`). Reader: Other; members None.
- **Measures:** not computed; release `measure.native_lattice` on VIX (`OWNER_TRACEABILITY.json:3750`, target slots 0).
- **Standard:** none established.
- **Inputs:** none read.
- **Qualifiers and observations:** none.
- **Undefined on the day:** none.
- **Absent:** none (no slot).
- **Not applicable:** no slot: no index object in the profile; graph INACTIVE (`vyreon-graph/src/lib.rs:119`).
- **Retired here:** none.
- **Remaining withholdings without a ground:** none.
- **State:** NOT BUILT; unchanged since eng-rel2.
- **Disagreements:** none found.

### VIX-REFERENCE-LEVEL: Separate VIX reference level
- **Method:** none (no kernel). Layer: base (registry `:226`). Reader: Other; members None.
- **Measures:** not computed; release `measure.vix_level` on VIX (`OWNER_TRACEABILITY.json:3779`, target slots 0). Not the Cboe VIX-method cross-check the surface tests use, which is no sensor.
- **Standard:** none established.
- **Inputs:** none read.
- **Qualifiers and observations:** none.
- **Undefined on the day:** none.
- **Absent:** none (no slot).
- **Not applicable:** no slot: no index object in the profile; graph INACTIVE (`vyreon-graph/src/lib.rs:120`).
- **Retired here:** none.
- **Remaining withholdings without a ground:** none.
- **State:** NOT BUILT; unchanged since eng-rel2.
- **Disagreements:** none found.

### IDX-L01: Native returned quote widths
- **Method:** none (no kernel). Layer: base (registry `:227`). Reader: Other; members None.
- **Measures:** not computed; release `measure.idx_l01` (`OWNER_TRACEABILITY.json:3808`, target slots 0).
- **Standard:** none established.
- **Inputs:** none read.
- **Qualifiers and observations:** none.
- **Undefined on the day:** none.
- **Absent:** none (no slot).
- **Not applicable:** no slot: no index object in the profile; graph INACTIVE (`vyreon-graph/src/lib.rs:121`).
- **Retired here:** none.
- **Remaining withholdings without a ground:** none.
- **State:** NOT BUILT; unchanged since eng-rel2.
- **Disagreements:** none found.

### INT-IDX-ANALYTICS: Native provider-analytic support
- **Method:** none (no kernel). Layer: base (registry `:228`). Reader: Other; members None.
- **Measures:** not computed; release `gate.idx_analytics` (`OWNER_TRACEABILITY.json:3843`, target slots 0).
- **Standard:** none established.
- **Inputs:** none read.
- **Qualifiers and observations:** none.
- **Undefined on the day:** none.
- **Absent:** none (no slot).
- **Not applicable:** no slot: no index object in the profile; graph INACTIVE (`vyreon-graph/src/lib.rs:122`).
- **Retired here:** none.
- **Remaining withholdings without a ground:** none.
- **State:** NOT BUILT; unchanged since eng-rel2.
- **Disagreements:** none found.

### IDX-G01: Native provider-gamma OI geometry
- **Method:** none (no kernel). Layer: base (registry `:229`). Reader: Other; members None.
- **Measures:** not computed; release `measure.idx_g01` (`OWNER_TRACEABILITY.json:3877`, target slots 0).
- **Standard:** none established.
- **Inputs:** none read.
- **Qualifiers and observations:** none.
- **Undefined on the day:** none.
- **Absent:** none (no slot).
- **Not applicable:** no slot: no index object in the profile; graph INACTIVE (`vyreon-graph/src/lib.rs:123`).
- **Retired here:** none.
- **Remaining withholdings without a ground:** none.
- **State:** NOT BUILT; unchanged since eng-rel2.
- **Disagreements:** none found.

### IDX-PAIR01: Index/ETF nonidentity ontology
- **Method:** none (no kernel). Layer: base (registry `:230`). Reader: Other; members None.
- **Measures:** not computed; release `gate.idx_pair` (`OWNER_TRACEABILITY.json:3905`, target slots 0).
- **Standard:** none established.
- **Inputs:** none read.
- **Qualifiers and observations:** none.
- **Undefined on the day:** none.
- **Absent:** none (no slot).
- **Not applicable:** no slot: no index object in the profile; graph INACTIVE (`vyreon-graph/src/lib.rs:124`).
- **Retired here:** none.
- **Remaining withholdings without a ground:** none.
- **State:** NOT BUILT; unchanged since eng-rel2.
- **Disagreements:** none found.

### IDX-PRODUCT01: Native derivative product ontology
- **Method:** none (no kernel). Layer: base (registry `:231`). Reader: Other; members None.
- **Measures:** not computed; release `gate.idx_product` (`OWNER_TRACEABILITY.json:3933`, target slots 0).
- **Standard:** none established.
- **Inputs:** none read.
- **Qualifiers and observations:** none.
- **Undefined on the day:** none.
- **Absent:** none (no slot).
- **Not applicable:** no slot: no index object in the profile; graph INACTIVE (`vyreon-graph/src/lib.rs:125`).
- **Retired here:** none.
- **Remaining withholdings without a ground:** none.
- **State:** NOT BUILT; unchanged since eng-rel2.
- **Disagreements:** none found.

## 4. Company, macro and FIELD

Paths are on `eng-rel4` (50584094). h5-company files are under `crates/h5-company/src/`; `fnd.rs`, `capval.rs`,
`events.rs`, `ref01.rs` and `mod.rs` mean `science/<file>`. Company bodies are projected by
`vyreon-coordinates/src/lib.rs:328-389` (`project_company`): a coordinate of visibility OBSERVATION is served
EXPORT_OBSERVATION; the provider-comparison and vintage-count roles EXPORT_SUPPORT; every other coordinate EXPORT; the
history arrays are private (`private_roles_omitted`); a body whose provenance was retrieved more than a day after T carries
the qualification RETROSPECTIVE_PROVIDER_VINTAGE (`:311`). Every company figure passes D-580's gate: a coordinate through
`Coordinate::number` (`mod.rs:195-200`), an observation through `Coordinate::observed_number` (`mod.rs:188-191`), a history
cell through `h1_numerics::domain::publish` (`fnd.rs:2337`); a NaN, an infinity or an overflow is WITHHELD NUMERICAL_DOMAIN
(D-845; finite figures byte-identical). The company capture gates per request (D-664, D-770): an undelivered request is that
request's terminal (`TRANSPORT:<why>`, its delivered pages kept), and only the records that read it are absent
(MISSING_REQUIRED_INPUT with the `CAPTURE:` gate, `mod.rs:362-365`, `:427-438`). If CDD-REF01-02 is not SUPPORTED the other
four owners are withheld whole with its reason (`mod.rs:356-367`, `gated` `:427-470`). Since D-670 a company capture with
no root manifest, or retrieved after the frozen cutoff, withholds the company family alone (never the day). The governed
evaluation is the only one: the counterfactual evaluations and `AcceptanceClock` are deleted (D-730 item 1, D-823; `mod.rs:345-348`).
DLM-UNUSUALNESS does not score CDD-MACRO01, CAPVAL01's price_to_book or provider roles, or FND02's `.as_reported`
(`h5-derived/src/unusual.rs:66`, `:80`, `:87`).

### CDD-REF01-02: Effective company binding
- **Method:** `H5-COMPANY@2` (`vyreon-cli/src/exports.rs:139`, `company_method`). Layer: base. Reader: Other (registry `:216`), projected by `project_company`; no private roles.
- **Measures:** Whether the company resolves to exactly one provider security for its ticker on T: `binding_state` (TEXT `EXACT_SINGLE_EFFECTIVE_BINDING`), `entity_id`, `template_id` (BANKING or NONFINANCIAL from the company record's own `template` field: "fin" banking, any other stated template nonfinancial, D-585 (2); `h5-company/src/lib.rs:37-43`), `effective_from` (DATE: T under the retrospective registry, H5-CDD-SUCC-8@1) and `effective_to` (an open interval: SUPPORTED null, qualification OPEN_INTERVAL_TYPED_NULL) (`ref01.rs:99-170`). It gates the other four company owners.
- **Standard:** none established; Vyreon's own convention (H5-CDD-SUCC-7@1: with several exact-ticker rows, keep the one active, not delisted, primary-listing security last traded on or after T, `ref01.rs:18`; H5-CDD-SUCC-8@1).
- **Inputs:** company capture of T: the Intrinio company record and its securities list; the securities supplement for SUCC-7's candidates (D-770).
- **Qualifiers and observations:** none (qualification OPEN_INTERVAL_TYPED_NULL on `effective_to`).
- **Undefined on the day:** none (no arithmetic).
- **Absent:** MISSING_REQUIRED_INPUT when the company or securities request was not delivered (D-664; `ref01.rs:105-107`) or a SUCC-7 candidate's security record was not delivered (D-770; `:110-112`); PROVIDER_BINDING_UNRESOLVED when no security row carries the ticker (`:122-126`); IDENTITY_CONFLICT when several rows remain (`:113-121`); CONTROL_FAILED when the binding's own evidence fails (a ticker, company id or row identity that does not echo; a record stating no template; `:108-109`).
- **Not applicable:** none stated by the engine; `effective_to` is served NOT_APPLICABLE OPEN_INTERVAL_TYPED_NULL by the projection (an open interval).
- **Retired here:** CONTROL_FAILED for an undelivered binding request (D-664); a binding decided on the other candidates when one candidate's record was not delivered (D-770); the prospective registry's last trace in private evidence (D-847, no published coordinate).
- **Remaining withholdings without a ground:** none.
- **State:** BUILT, NOT VERIFIED ON A REAL DAY; changed since eng-rel2 by D-664 and D-770 (label `H5-COMPANY@2`, its own since D-666; `@1` is published), D-847 (private evidence). The undelivered-request paths are untested until a real day; witness for the binding: GOOGL 2024-07-09 (D-770).
- **Disagreements:** none found.

### CDD-FND01: As-reported fiscal state
- **Method:** `H5-COMPANY@8` (`vyreon-cli/src/exports.rs:111`). Layer: base. Reader: Other (registry `:217`); the 13 `<base>.history` arrays are private.
- **Measures:** For 13 bases, from the as-reported XBRL facts of filings accepted by T's close: the latest supported fiscal quarter's level (`asset_scale`, `revenue_scale`: ln of the absolute amount; ratios `net_margin`, `operating_margin`, `operating_cash_margin`, `liabilities_to_assets`, `equity_to_assets`, `current_ratio`, `cash_to_assets`, `deposits_to_assets`, `loans_to_assets`; `capital_intensity` |capex|/|revenue|; `return_on_assets_state` net income over the mean of this and the prior period-end assets) (`fnd.rs:1151-1260`); its `fiscal_period_end` and `latest_filed_period_end`; `yoy_difference` and `sequential_difference`; and the year-over-year change's magnitude percentile among the eligible prior changes, ties counting half, from one eligible prior (`MIN_CONTEXT`, `fnd.rs:27`). `equity_to_assets` divides consolidated equity, noncontrolling interests included; where the winning equity fact is the parent's line and the same balance-sheet row states an undimensioned `MinorityInterest`, the equity is their sum (D-588 company 1; `consolidated_equity`, `fnd.rs:1585`). Revenue reads `Revenues` first. Plus `selected_facts_updated_after_t`.
- **Standard:** equity scope: IAS 1 ¶54(q)-(r), IFRS 10 ¶22, ASC 810-10-45-16 (D-582, D-588; from memory); quarter construction and tag aliases: Vyreon's own (spec section 5.8, D-032, D-079); provider unit codes: the engine's table (H5-CDD-SUCC-4@1); percentile: Vyreon's own (D-135); BELOW_75_COMPLETE: 40 CFR Part 50's 75% boundary as D-572 adopts it.
- **Stated (D-582):** a foreign filer's relabelled unit is joined only through the tag bridge (a restated comparative known by the close, leading with the concept's current tag, same normalized unit, fiscal year, period type, period end and fiscal start, value equal within a relative 1e-9); the reference suite's alternative bridges labels through a restated comparative at the same value. No retained case separates the two; the engine's bridge stands, stated (ruling "STATED: D-110 6").
- **Inputs:** company capture of T: Intrinio fundamentals index and as-reported and standardized fact details, filings accepted by T's close; no parent (graph `:111`). A short page without `next_page` is read whole and complete under D-356's rule (D-848; real case AAPL 2022-06-13).
- **Qualifiers and observations:** PROVIDER_BASIS on a translated scale level and its changes, on ROA and its changes and on their percentiles (`fnd.rs:2084`, `:2159`, `:2311`); BREAK_IN_SERIES on a change whose endpoints differ only in the filer's tagged concept, the percentile then reading priors on the current basis only (`fnd.rs:2118-2156`); BELOW_75_COMPLETE on a percentile with fewer than 75% of its considered priors eligible. Legacy qualifications (not D-570 codes) as before. No OBSERVATION roles.
- **Undefined on the day:** ZERO_DENOMINATOR by own exact-zero tests in `Ctx::point` on a ratio's denominator and ROA's mean assets (`fnd.rs:1241-1258`); LOG_OF_NON_POSITIVE for a scale amount of 0 (`:1235-1238`); NUMERICAL_DOMAIN through D-580's gate (coordinates and history cells, D-845).
- **Absent:** the percentile with nothing eligible: NO_PRIOR_HISTORY (no prior year-over-year pair on the current basis: none, or every one before a break) or INSUFFICIENT_ELIGIBLE (one on the basis, none available before the filing) (D-794; `fnd.rs:2260-2270`); MISSING_REQUIRED_INPUT (no position, a quarter not constructible, a later-filed statement, an undelivered request, D-664); INVALID_REQUIRED_INPUT; NOT_REPORTED_BY_FILER on every coordinate of a base whose line the filer reports in no admitted filing; IDENTITY_CONFLICT (two period ends at one position); REPRESENTATION_INCOMPATIBLE (a change or quarter derivation across a unit, duration or statement difference).
- **Not applicable:** the banking-template bases for non-banks and `current_ratio` for a banking filer (`fnd.rs:2009-2017`): core's `NOT_APPLICABLE_FACTS`; the template is the company record's own field (D-585 (2)). `sequential_difference` for an annual filer (`fnd.rs:2182-2188`): core decides it by `FILING_REGIMES` (C-190).
- **Retired here:** UNKNOWN_CLOCK on the changes and percentile (D-730 item 1, D-823: the counterfactual evaluations and `AcceptanceClock` deleted; no UNKNOWN_CLOCK in `fnd.rs`); D-260's net-claims tolerances as a withholding (D-665, recorded beside the value; see CDD-CAPVAL01); INSUFFICIENT_ELIGIBLE for a percentile with no prior on the basis (D-794).
- **Remaining withholdings without a ground:** (1) an annual filer's FY flow whose span is not 350-380 days is MISSING_REQUIRED_INPUT (`fnd.rs:797`), a fixed window; (2) D-361's derived quarter over translated flows stays REPRESENTATION_INCOMPATIBLE (`fnd.rs:881-885`), kept by D-573 though D-573's reasoning publishes other translated combinations with PROVIDER_BASIS. Census classes both codes with grounds (MISSING_REQUIRED_INPUT; REPRESENTATION_INCOMPATIBLE OTHER-INSTRUMENT); the sites are section 7 open points.
- **State:** BUILT, NOT VERIFIED ON A REAL DAY; changed since eng-rel2 by D-585 (2), D-588 (company 1, TSLA's equity; rode @7), D-664, D-665 and D-666 (`@8`), D-794 (rides), D-823, D-845 (rides @8), D-848 (test). D-794 tested on TSLA capture 471; D-845 untested until a real day.
- **Disagreements:** none found.

### CDD-FND02: Provider-standardized fiscal companion
- **Method:** `H5-COMPANY@6` (`vyreon-cli/src/exports.rs:117`). Layer: base. Reader: Other (registry `:218`); no private roles.
- **Measures:** For five of FND01's bases (`revenue_scale`, `net_margin`, `operating_cash_margin`, `liabilities_to_assets`, `cash_to_assets`): the provider-standardized level at its latest supported position (`.standardized`), FND01's as-reported formula at that same position (`.as_reported`), their difference standardized minus as-reported (`.difference`) and its `.fiscal_period_end` (`fnd.rs:2640-2700`); plus `selected_facts_updated_after_t`.
- **Standard:** none established; Vyreon's own (spec section 5.8; D-505).
- **Inputs:** the same fundamentals capture as FND01, both representations.
- **Qualifiers and observations:** PROVIDER_BASIS on a translated currency level (D-588 company 3; `fnd.rs:2673`), none on the difference. Legacy qualifications: REPRESENTATIONS_DISAGREE on all three when |standardized − as-reported| exceeds 25% of the larger magnitude (`REPRESENTATION_DISAGREE_MAX`, `fnd.rs:2425`, `:2678`; it names, never withholds); CURRENCY_TRANSLATED_BY_PROVIDER_AT_PERIOD_RATE.
- **Undefined on the day:** ZERO_DENOMINATOR on either side from `Ctx::point`'s exact tests; NUMERICAL_DOMAIN through D-580's gate.
- **Absent:** the standardized side's own reason; the as-reported side's, NOT_REPORTED_BY_FILER for a line the filer never reports; REPRESENTATION_INCOMPATIBLE on the difference where the two sides' position, period end, unit or methods differ; MISSING_REQUIRED_INPUT for an undelivered request (D-664).
- **Not applicable:** none.
- **Retired here:** UNKNOWN_CLOCK (D-823).
- **Remaining withholdings without a ground:** none (the 25% cut labels only).
- **State:** BUILT, NOT VERIFIED ON A REAL DAY; changed since eng-rel2 by D-588 (company 3; TSM and BABA every session, rode @5), D-664 (`@6`), D-823.
- **Disagreements:** none against a decision. (REPRESENTATIONS_DISAGREE is a fixed 25% cut outside D-570's vocabulary, where DIFFERS_FROM_REFERENCE exists; a label only.)

### CDD-CAPVAL01: Provider capital and valuation context
- **Method:** `H5-COMPANY@7` (`vyreon-cli/src/exports.rs:135`), science `CDD-CAPVAL01@S64-3.0.0-reference-06/D-259`. Layer: base. Reader: Other (registry `:219`); provider-comparison roles EXPORT_SUPPORT, observations EXPORT_OBSERVATION.
- **Measures:** `reported_shares_outstanding`, `adjusted_shares_outstanding` (on T's split basis, D-188), `public_float_value`, `public_float_shares`, each with `.effective_date`; `float_to_latest_reported_shares`; and four engine-computed valuations (`capval.rs:920-1075`): `daily_market_cap` = T's unadjusted close × the shares visible by filing (a depositary receipt: over the whole ordinary shares per receipt the provider's market cap implies); `enterprise_value` = market cap + debt + finance leases + preferred + minority + temporary equity − cash − short-term investments from the latest standardized balance sheet (`net_claims`, `fnd.rs:1444`); `earnings_yield` = trailing four quarters' (annual filer: latest year's) net income to common over market cap; `price_to_book` = market cap over the parent's common equity. Each valuation has the provider's figure, the relative difference and a difference class beside it (D-261); `iso_currency`; `selected_facts_updated_after_t`.
- **Standard:** market cap: CRSP's price times shares outstanding from the latest available report (from memory, as cited in `capval.rs`); preferred deduction FAS 128 ¶9 / ASC 260-10-45-11; a negative noncontrolling interest is real accounting (ASC 810-10-45-21, as D-665 cites it); enterprise value: Vyreon's own (D-260); the receipt ratio: Vyreon's own (D-259).
- **Inputs:** company capture of T: shares, public float, daily metrics, fundamentals, the bound security record, and the company's daily bars (`capval.rs:623`).
- **Qualifiers and observations:** PROVIDER_BASIS on enterprise value, earnings yield and price to book when their fundamentals were translated (`capval.rs:1069`). OBSERVATION roles: `reported_shares_outstanding.change_factor_without_split` (`:900`), `daily_market_cap.ordinary_shares_per_receipt_implied` (`:1018`), `enterprise_value.preferred_as_reported`, `.preferred_standardized` (`:1052-1054`), `earnings_yield.quarter_gaps_days` (`:1058`), `price_to_book.common_equity` (`:1063`), `float_to_latest_reported_shares.exceeds_shares_outstanding` (`:1220`); the number observations pass D-580's gate (D-845). What `net_claims` observed (a negative component, the statement's preferred line and its difference from the totals) is recorded in the valuation's basis, `statement_observations` (D-665; `fnd.rs:1486-1532`).
- **Undefined on the day:** ZERO_DENOMINATOR (COMMON_EQUITY_ZERO) on price to book over a common equity of exactly 0 (`capval.rs:44`, `:612`); ZERO_DENOMINATOR on a provider relative difference against an engine value of 0 (`:1136`); NUMERICAL_DOMAIN through D-580's gate. A negative book publishes signed.
- **Absent:** MISSING_REQUIRED_INPUT with its cause qualification (no share count on the session basis, session close not read, currency not proved, security type not stated, a receipt whose implied ordinary shares per receipt is not within 1e-4 of a whole number (UNIT_OF_THE_COUNT_NOT_IDENTIFIED, `capval.rs:31`, `:37`, `:573`), a split basis not established, a later-filed statement, a line not separable; `:926-961`); a component the provider did not deliver or left incomplete: MISSING_REQUIRED_INPUT for what it feeds (D-666; `:620`); UNKNOWN_CLOCK on the float readings while a float row of unknown filing clock dated after every visible one exists (`:809`); REPRESENTATION_INCOMPATIBLE where an input's currency is not the security's; IDENTITY_CONFLICT on a statement line delivered twice with two values; a balance-sheet line absent is read as zero only when its parent total equals the lines present within one currency unit, else MISSING (`fnd.rs:1468-1475`); CONTROL_FAILED for a component whose control of ours failed (D-666).
- **Not applicable:** JPM's enterprise value (`NOT_MEANINGFUL_FOR_A_DEPOSIT_TAKING_INSTITUTION`, `fnd.rs:1422`, `:1464-1466`): core holds it as a `NOT_APPLICABLE_FACTS` row. A foreign filer's public float roles: NOT_APPLICABLE NOT_REPORTED_BY_FILER (`capval.rs:536-541`, `:691`); core decides it by `FILING_REGIMES`.
- **Retired here:** D-260's net-claims tolerances (a derived preferred, minority or temporary equity below −1, a stated preferred line off by more than 1) as a withholding of enterprise value (D-665: COIN 2026-10-30..11-30 publishes); CONTROL_FAILED on every coordinate when all three capital components failed, and on an undelivered component (D-666).
- **Remaining withholdings without a ground:** none (census: UNIT_OF_THE_COUNT_NOT_IDENTIFIED ABSENT, ENTERPRISE_VALUE_COMPONENT_NOT_ESTABLISHED MIXED as built after D-665).
- **State:** BUILT, NOT VERIFIED ON A REAL DAY; changed since eng-rel2 by D-588 (company 4; rode @6), D-665 and D-666 (`@7`), D-845 (rides). D-665 verified on COIN's real 2026-09-30 statement, not yet on a real day's output; D-666 and D-845 untested until a real day.
- **Disagreements:** none found.

### CDD-EVENTS01: Typed corporate-event context
- **Method:** `H5-COMPANY@6` (`vyreon-cli/src/exports.rs:127`). Layer: base. Reader: Other (registry `:220`); the release history arrays (`sec_filing.earnings_release_8k_at.history`, `..._6k_at.history`) are private (read by DLM-EVENT-WINDOW and DLM-IV-CRUSH).
- **Measures:** Five typed event slots, each the selected row's members: expected earnings (the first forecast row not already confirmed by a flagged release within D-073's window, 7 days before to 3 after: `expected_date`, `expected_8k_at`, `earliest_date`, `latest_date`); the latest periodic report known by T's close; the latest dividend (same-ex-date records summed, D-440; an amount without its currency stays absent, D-735, `events.rs:103-121`) and split; the latest insider filing. Plus the release anchor of the issuer's regime, `sec_filing.earnings_release_8k_at` or `_6k_at`, and `expected_earnings.forecast_basis` / `.forecast_captured_at`.
- **Standard:** release form by filing regime: 17 CFR 240.13a-11(b) and 240.13a-16 (D-573; not re-read); multiple dividends on one day summed: S&P DJI Equity Indices Policies & Practices (D-440); date-only acceptance bounds: EDGAR's filing-date rule (acceptance to 22:00 ET, 17:30 ET cut; D-302, D-578); otherwise Vyreon's own (D-073 window, D-079, H5-CDD-SUCC-6@1).
- **Inputs:** company capture of T: expected earnings, SEC filings (366-day window), dividends, splits, insider filings; no parent (graph `:114`).
- **Qualifiers and observations:** LOWER_BOUND on a date-only provider instant, published as its earliest possible instant, with the OBSERVATION `<role>.upper_bound_exclusive` beside it (`events.rs:684-694`); AS_CAPTURED on `expected_earnings.expected_date` captured before the next open (`:703`). OBSERVATION roles: `sec_filing.earnings_release_8k_at.later_release_may_be_missing` (`:869`), `sec_filing.earnings_release_6k_at.flagged_count` (`:823`).
- **Undefined on the day:** none in the code (an exact decimal sum of dividend records). Conditional (6.0 (h)): `dividend` and `split` NOT_APPLICABLE when the complete 366-day population holds no row (D-033; `events.rs:638-645`); the release anchor NOT_APPLICABLE when no flagged release and no possibly-missing one is known (`:866`).
- **Absent:** MISSING_REQUIRED_INPUT for every `expected_earnings.*` when the forecast population's last page was retrieved after the next session's open (FORECAST_CAPTURED_AFTER_SESSION, `events.rs:65`); UNKNOWN_CLOCK when that capture instant cannot be read, on a type whose latest row is dated T with no readable acceptance, and on a flagged date-only 6-K dated T (D-588 company 11; `:812-818`); MISSING_REQUIRED_INPUT / INVALID_REQUIRED_INPUT / EMPTY_DELIVERED_POPULATION per member and type; a type whose request the provider did not deliver or left incomplete MISSING_REQUIRED_INPUT, a type that reads the filings their cause (D-666); CONTROL_FAILED only for a failed control of ours (D-666).
- **Not applicable:** the other regime's release anchor NOT_APPLICABLE (`events.rs:798-820`): the regime read from the issuer's own filings in T's capture; core's `FILING_REGIMES` dates it (C-129).
- **Retired here:** FAILED/CONTROL_FAILED for the whole result when every type was unusable, and CONTROL_FAILED on an undelivered type (D-666).
- **Remaining withholdings without a ground:** the expected-earnings slot is withheld whole when an 8-K of unknown release flag (D-288, `events.rs:601-614`), a release 8-K of unknown acceptance (D-302, `:616-624`) or a periodic report without release evidence (D-382, `:626-634`) falls in the forecast row's D-073 window: "a confirmation may exist", neither shown absent nor another day's (section 7, open point).
- **State:** BUILT, NOT VERIFIED ON A REAL DAY; changed since eng-rel2 by D-588 (company 8, 11, 12; rode @5), D-666 (`@6`), D-735 (settled, no change). D-666's paths are untested until a real day.
- **Disagreements:** none against a decision.

### CDD-MACRO01: Three-series current-vintage macro context
- **Method:** `CDD-MACRO01-REVISED-HISTORY-LATEST24@5`, science `CDD-MACRO01@S64-3.0.0-reference-06-section-5.8-D-305-D-381-D-573-D-660`, schema `CDD-MACRO01-RESULT@2` (`h3-asset/src/h4_macro.rs:20-21`; `macro01_production.rs:23`; the faulted slot's copy `catalogue.rs:1459`). Layer: base. Reader: Other (registry `:221`; Members::Securities, one slot per asset, the same content on all 64). Not scored by DLM-UNUSUALNESS.
- **Measures:** For CPIAUCNS, FEDFUNDS and INDPRO: the latest observation released by T (`value`, `observation_date`), the provider's `native_unit`, `frequency`, `seasonal_adjustment`, and a `history` of the latest 24 observations. An observation counts from its published release date (the BLS and G.17 release table through November 2027 data, D-773; outside it a fixed lag of 16 days for CPI, 18 for INDPRO after the next month starts, `h3-macro/src/lib.rs:61-76`, `:103`; FEDFUNDS the day after the first Federal Reserve business day of the next month). Capture-time roles; a revision record per revised series. A date delivered twice with different values within one capture publishes the later delivery, the pair recorded in `series_evidence[].revised_in_capture` (D-775; `macro01_production.rs:60-63`).
- **Standard:** series break: SDMX CL_OBS_STATUS "B" (D-573, D-660); reference period of an index: IMF Quarterly National Accounts Manual 2017 ¶8.48 (D-573); revision record: ALFRED's vintage convention (D-573); release clocks: the BLS and Fed G.17 release calendars (D-380, D-381; re-read for their end by D-773).
- **Inputs:** category `macro`: Intrinio economic indices CPIAUCNS, FEDFUNDS, INDPRO (metadata, history pages, a terminal probe); core's context beside the capture (the previous reading's INDPRO reference year and, since D-772, the previous CPIAUCNS and FEDFUNDS labels, core C-196). Each series of a capture is read alone (D-661); a short history is captured as delivered, a not-delivered series keeps its files (D-662). No parent (graph `:115`). The capture's recorded cutoff settles at its end (D-771; no value).
- **Qualifiers and observations:** BREAK_IN_SERIES on `INDPRO.value` and `INDPRO.history` when the observed reference year differs from the previous reading's (`macro01_production.rs:360-367`); on a CPIAUCNS or FEDFUNDS value and history whose label differs from the previous reading's (the governed one where core holds none), its first session only (D-660, D-772; `:368-377`; `h3-macro/src/lib.rs:451-456`); AS_CAPTURED on a series' value and history captured after the next session's open (`:378-388`). OBSERVATION roles: `INDPRO.reference_year`, `.unit_label_agrees`, `.previous_reference_year`, `.previous_reading_date` (`:355-358`), and `<S>.revised_from` (`:401`).
- **Undefined on the day:** none in the code (the provider's values). The reference-year observation is MISSING_REQUIRED_INPUT when no year averages 100, IDENTITY_CONFLICT when several do (`macro01_production.rs:224-229`); the value still publishes. A non-finite value would fail RFC 8785 (ENGINE FAULT).
- **Absent:** MISSING_REQUIRED_INPUT for a series with no observation released by T (`WITHHELD_NO_OBSERVATION`) or whose session-latest readable observation did not arrive (`WITHHELD_INCOMPLETE_HISTORY`, D-662); INVALID_REQUIRED_INPUT for every other non-supported state (`macro01_production.rs:132-142`): a series not delivered (`WITHHELD_NOT_DELIVERED`), unreadable (`WITHHELD_UNREADABLE`, D-661, a slot holding another series included: another instrument), or with a label the body cannot state (empty or over 256 bytes, `WITHHELD_WRONG_UNIT`, `h3-macro/src/lib.rs:437-442`); `previous_*` MISSING_REQUIRED_INPUT when core served no previous reading. A missing macro capture withholds CDD-MACRO01 alone (D-670).
- **Not applicable:** none.
- **Retired here:** the CPI and FEDFUNDS unit-label gate (D-660: no label decides support) and `WITHHELD_INVALID_START` (D-660, last literal D-841); one series' bad row failing all three (D-661); the premature-terminal and probe reconciliations as withholdings (D-662: recorded as `delivered_through`, `metadata_observation_end`, `terminal_probe_latest_date`); `WITHHELD_CONFLICTING_DATE` (D-775); a relabel marked on every later reading (D-772).
- **Remaining withholdings without a ground:** none (census: WITHHELD_WRONG_UNIT MIXED, only for a label the body cannot state).
- **State:** BUILT, NOT VERIFIED ON A REAL DAY; changed since eng-rel2 by D-588 (company 7; rode @4), D-591 (3) (the context beside the prepared capture; blocker fix, no value), D-660, D-661, D-662 (`@5`), D-670, D-772, D-775 (ride @5), D-841. D-661 verified on real captures (core rows 847, 907); D-660, D-662, D-772, D-775 untested until a real day. D-773: the release table must be extended before December 2027 data.
- **Disagreements:** none found. (A series not delivered is stated INVALID_REQUIRED_INPUT, an absent input under an invalid-input label; same census class, ABSENT.)

### FIELD family

Shared facts for the FIELD entries below ("shared"):
- **Labels.** Daily and intraday FIELD owners: method `H5-FIELD@6` (`vyreon-cli/src/exports.rs:60`; `@5` published on the
  canary's days; `@6` by D-653, with D-794 and D-851 riding it), science `<id>@S64-3.0.0-reference-08-overlay-12`, the intraday
  owners `<id>@D-085` (`exports.rs:36-38`). Option owners (SUP01, OPTBR01): `H5-FIELD-OPTIONS@5` (`exports.rs:76`, D-669);
  M0-FIELD-ANALYTICS has its own label `H5-M0-FIELD-ANALYTICS@5` (`:77`).
- **Daily panel.** VS-P01's `adjusted_r1` and `raw_r1` per member over 376 frozen-calendar sessions (`h3-asset/src/h5_field_panel.rs`);
  a session the day's universe states the member not listed is NOT_LISTED (BEFORE DATA BEGINS by core). Intraday panel:
  D111's 15-minute closing quote midpoints, 190 sessions, read under the read rule (`official::reopen_checked`, D-586 T12);
  a session of a member the engine cannot read is that session's row withheld ENGINE_FAULT, the member's other sessions
  standing (D-653 E38; `h5-field/src/intraday.rs:53`, `:98`).
- **Roster (D-571; `h5-field/src/roster.rs:199`).** A member is in a window's roster when it has a usable observation on every
  recorded session and is not constant there; a session no member has is unrecorded (named, removes no member); no
  threshold. Standard: complete-case analysis (Little and Rubin); random-matrix practice of continuously observed members
  (Laloux et al. 1999; Plerou et al. 2002); from memory, as D-571 cites them.
- **Numerical gate (D-580).** Every FIELD value built through `Scalar`, `Cell` or `Array` numbers passes
  `h1_numerics::domain::publish` (`output.rs:100-118`): NaN or ∞ is WITHHELD NUMERICAL_DOMAIN. Direct (not gated):
  OPTBR01's and M0-FIELD-ANALYTICS's copied member cells (`option_field.rs:897-903`), in observation arrays. FIELD's own zero
  tests (variance, scale, totals) are exact comparisons, except MHDEP01's variances, judged at D-580's resolution
  (D-588 field 16; `intraday.rs:332-333`).
- **Level context (`context.rs:50`).** `<level>.level_percentile_cap126`: PCT.MIDRANK (ties half) of T's level among the
  supported levels of the 126 panel sessions before T; minimum 1 (D-572), BELOW_75_COMPLETE under 95 (`context.rs:20-21`,
  `:82`); no session before T NO_PRIOR_HISTORY, sessions but none eligible INSUFFICIENT_ELIGIBLE, the reference's dates too
  (D-653 X2; `context.rs:70-87`).
- **Qualifiers.** A list is sorted in `vyreon_sensors::qualifiers::VOCABULARY` order (D-653 E9; `output.rs:107-109`); a value
  array carries the qualifiers of the statistic it states, never an observation or roster array (D-653 E41; `output.rs:471`).
  On T the first session the tape's new reader read, every supported statistic and value array of MHDEP01, FDSYNC01, FDRMT01
  and FDDIM01 carries BREAK_IN_SERIES (D-653 E37; `intraday.rs:633-637`, `output.rs:480`); the windows after it are not marked again.
- **Disposition (`vyreon-coordinates/src/lib.rs:222-283`).** Reader::Field owners are projected: matrices, `.common_mask`,
  `object_return_state` and `permutation_exceedance` private; `pair.*`, `.object_value_state`, `.reference`, `*_q95`/`*_q99`
  EXPORT_SUPPORT; the rest EXPORT with its `qualifiers`; observation arrays EXPORT_OBSERVATION; the counts
  `expected_count`, `eligible_count`, `minimum_eligible` served beside a role that states them, an array with no cell served
  SUPPORTED (D-588 field 9, 10; `:248`); a null keeps its role's kind (D-673; `field_null_kind`, `:207`). Reader::Other FIELD
  owners (SUP01, SUB01, DIM01) are not projected (core `PRIVATE_SENSORS`).
- **Undefined vs short (D-794).** A kernel's "too few" (under two rows, no column, an empty vector) states
  INSUFFICIENT_ELIGIBLE; DEGENERATE_INPUT is left to a constant column, a tied eigenvalue, a zero-norm vector or a non-finite
  result (`numerics.rs:21-24`); core classes the remaining DEGENERATE_INPUT of SYNC01, FDSYNC01, RMT01, SUB01, DEP01 and
  MHDEP01 UNDEFINED ON THE DAY (C-205, C-211).

### FIELD-SUP01: Coordinate-local field support tensor
- **Method:** `H5-FIELD-OPTIONS@5` (`vyreon-cli/src/exports.rs:76`), science `FIELD-SUP01@S64-3.0.0-overlay-12`. Layer: base. Reader: Other (not projected; registry `:232`).
- **Measures:** For each of the 64 members and ten source coordinates (640 keys; price return, option OI, option quote, provider IV, volume support), whether the source coordinate was SUPPORTED on T: BOOLEAN true, or null with the source's own state and reason (first in the reason precedence, `option_field.rs:54`). Keys are RFC 8785 JCS arrays in governed order (`option_field.rs:147`, `:465-551`).
- **Standard:** none established (the release specification's Section 5.10 tensor; Vyreon's own).
- **Inputs:** same-day exports of VS-P01, VS-O02, VS-L01, VS-V02, VS-O06 (`option_field.rs:147-210`; graph `:126`); core's dated listing for the members not listed on T (`DayRun::field_options`, D-669).
- **Qualifiers and observations:** its one role `support_tensor` is an OBSERVATION; no qualifiers.
- **Undefined on the day:** none (a support flag).
- **Absent:** a member's missing export MISSING_REQUIRED_INPUT; an unreadable one ENGINE_FAULT; a failed control CONTROL_FAILED; otherwise the upstream reason copied. A wrong population, a missing source coordinate or a key out of order fails the body (ENGINE FAULT).
- **Not applicable:** a member the day's universe states not listed on T: NOT_APPLICABLE NOT_LISTED (D-654, D-669; `option_field.rs:494-495`).
- **Retired here:** MISSING_REQUIRED_INPUT for a member not listed on T (D-654, D-669).
- **Remaining withholdings without a ground:** none.
- **State:** BUILT, NOT VERIFIED ON A REAL DAY; changed since eng-rel2 by D-654 and D-669 (`@5`). The NOT_LISTED path is untested until a real day (ETHA before 2024-07-23).
- **Disagreements:** none found.

### FIELD-BR01: Cross-security signed breadth
- **Method:** `H5-FIELD@6` (shared). Layer: base. Reader: Field (registry `:233`).
- **Measures:** On T's cross-section of supported member daily log returns (N_t of 64): counts and fractions of positive, negative and zero returns, signed prevalence p+ − p−, directional synchronization |p+ − p−| and fragmentation 1 − |p+ − p−| (`daily.rs:53-100`). Level context on `directional_synchronization` (`daily.rs:390`; shared).
- **Standard:** market breadth (advance/decline proportions), a market convention (from memory); the exact set is the release specification's Section 5.10.
- **Inputs:** VS-P01 `adjusted_r1` of the 64 on T (graph `:127`); its own levels over 126 prior sessions.
- **Qualifiers and observations:** PARTIAL_SAMPLE when N_t < 64; THIN_INPUT when N_t < 51 (`daily.rs:39-50`; `profile.rs:6`); BELOW_75_COMPLETE on the context.
- **Undefined on the day:** none beyond NUMERICAL_DOMAIN via the gate.
- **Absent:** N_t = 0: every role INSUFFICIENT_ELIGIBLE (no member's return; `daily.rs:72`); context as shared.
- **Not applicable:** none.
- **Retired here:** none since eng-rel2.
- **Remaining withholdings without a ground:** none.
- **State:** BUILT, NOT VERIFIED ON A REAL DAY; label `H5-FIELD@6` (D-653's shared changes: qualifier order, the context reference's dates). The all-zero and under-64 cross-sections are untested until a real day (D-655).
- **Disagreements:** none found.

### FIELD-DIST01: Cross-sectional return distribution
- **Method:** `H5-FIELD@6` (shared). Layer: base. Reader: Field (`object_return_state` private).
- **Measures:** Type-7 quantiles q10, q25, median, q75, q90, the unscaled MAD and the IQR of T's supported member daily log returns (`daily.rs:103-170`); level context on `cross_sectional_mad`.
- **Standard:** Hyndman and Fan (1996) type 7 (from memory); MAD unscaled (Vyreon's own: no 1.4826 factor).
- **Inputs:** VS-P01 `adjusted_r1` of the 64 on T (graph `:128`); own levels over 126 prior sessions.
- **Qualifiers and observations:** PARTIAL_SAMPLE (N_t < 64), THIN_INPUT (N_t < 51); BELOW_75_COMPLETE on the context. `object_return_state` (each member's return or its reason) is a private OBSERVATION array.
- **Undefined on the day:** NUMERICAL_DOMAIN via the gate.
- **Absent:** N_t = 0: INSUFFICIENT_ELIGIBLE (`daily.rs:121`).
- **Not applicable:** none (members' NOT_LISTED only in the observation array).
- **Retired here:** none since eng-rel2.
- **Remaining withholdings without a ground:** none.
- **State:** BUILT, NOT VERIFIED ON A REAL DAY; label `H5-FIELD@6` (D-653's shared changes).
- **Disagreements:** none found.

### FIELD-XCONC01: Absolute-return contribution concentration
- **Method:** `H5-FIELD@6` (shared). Layer: base. Reader: Field.
- **Measures:** On T's supported member returns: the sum of absolute log returns, its Herfindahl index of shares, the effective count 1/HHI, the top-one and top-five shares, and the top five contributors' ids and shares (`daily.rs:174-247`); level contexts on `absolute_move_hhi`, `top_five_share`.
- **Standard:** Herfindahl–Hirschman index and its numbers-equivalent (from memory).
- **Inputs:** VS-P01 `adjusted_r1` of the 64 on T (graph `:129`).
- **Qualifiers and observations:** PARTIAL_SAMPLE, THIN_INPUT as BR01; the contributor-share array carries the cross-section's qualifiers (D-653 E41); BELOW_75_COMPLETE on the contexts.
- **Undefined on the day:** an absolute-move sum of exactly 0 (every return zero): the HHI, effective count, shares and ranks ZERO_DENOMINATOR, the sum publishes 0 (own exact test; a sum of absolute values is 0 only when every term is).
- **Absent:** N_t = 0: INSUFFICIENT_ELIGIBLE (`daily.rs:202-205`).
- **Not applicable:** none.
- **Retired here:** none since eng-rel2.
- **Remaining withholdings without a ground:** none.
- **State:** BUILT, NOT VERIFIED ON A REAL DAY; label `H5-FIELD@6` (D-653 E41, shared). The all-zero cross-section is untested until a real day (D-655).
- **Disagreements:** none found.

### FIELD-SYNC01: Complete-window return synchronization
- **Method:** `H5-FIELD@6` (shared). Layer: base. Reader: Field (`W{w}.pearson_matrix` private).
- **Measures:** For W21 and W63, the Pearson correlation matrix of the roster's daily log returns over the recorded sessions, and its off-diagonal mean, median, q10, q90 (type 7), pair count, window start and end (`daily.rs:260-389`); roster roles per window; level contexts on `W21.off_diagonal_mean`, `W63.off_diagonal_mean`.
- **Standard:** Pearson correlation; the mean pairwise correlation as a synchronization measure is market practice (from memory); the definition is the release specification's.
- **Inputs:** VS-P01 `adjusted_r1` panel (graph `:130`).
- **Qualifiers and observations:** PARTIAL_SAMPLE on the summaries when the roster is under 64; BELOW_75_COMPLETE on every reading when the recorded rows are under 16 (W21) or 48 (W63); the matrix carries its window's qualifiers (D-653 E41); BELOW_75_COMPLETE on the contexts.
- **Undefined on the day:** a correlation kernel's DEGENERATE_INPUT (a constant column, a non-finite matrix; `daily.rs:302`); NaN/∞ NUMERICAL_DOMAIN.
- **Absent:** fewer than two rows or an empty vector INSUFFICIENT_ELIGIBLE (D-794; `daily.rs:303`); a one-member roster's off-diagonal summaries (no pair); no recorded session NO_SESSION_RECORDED; an empty roster INCOMPATIBLE_COMMON_SUPPORT; before the panel holds a window NO_PRIOR_HISTORY.
- **Not applicable:** none.
- **Retired here:** DEGENERATE_INPUT for too few rows (D-794).
- **Remaining withholdings without a ground:** none.
- **State:** BUILT, NOT VERIFIED ON A REAL DAY; label `H5-FIELD@6` (D-653 E41, D-794). D-673's null kinds tested on production's body of 2022-06-06.
- **Disagreements:** none found.

### FIELD-DEP01: Pairwise dependence and support
- **Method:** `H5-FIELD@6` (shared). Layer: base. Reader: Field (`pair.*` EXPORT_SUPPORT; five matrices and `.common_mask` private). DLM-BETA reads its SPY pair's correlation as `correlation_250` (graph `:183`; D-087, D-757); DLM-BETA's beta no longer derives from it (D-791: cov/var(SPY) computed in h5-derived).
- **Measures:** For each of the 2,016 member pairs over the last at most 250 panel sessions (`DEPENDENCE_WINDOW`, `dep.rs:19`), on the rows where both have a supported return: Pearson, Spearman, signed concordance, categorical sign agreement, common-scale Pearson, and the common count; five symmetric 64 × 64 matrices and a per-pair common-row mask (`dep.rs:92-257`).
- **Standard:** Pearson and Spearman correlation (from memory); the sign and common-scale metrics are the release specification's Sections 5.10-5.11.
- **Inputs:** VS-P01 `adjusted_r1` panel, 250 sessions (graph `:131`).
- **Qualifiers and observations:** BELOW_75_COMPLETE on a pair metric when its common rows are under 75% of the pair's listed rows (`dep.rs:57-66`).
- **Undefined on the day:** a constant side DEGENERATE_INPUT (`dep.rs:78`; core: UNDEFINED, C-205); NaN/∞ NUMERICAL_DOMAIN. A row whose median |r| is exactly 0 is left out of the common-scale rows.
- **Absent:** Pearson, Spearman, common-scale Pearson with fewer than two common rows INCOMPATIBLE_COMMON_SUPPORT (`DEPENDENCE_MINIMUM`, `dep.rs:22`); sign metrics with none (`SIGN_MINIMUM`, `:25`).
- **Not applicable:** the diagonals (a,a) of the five matrices: core's `NOT_APPLICABLE_FACTS` row.
- **Retired here:** none since eng-rel2. (Its 250-session window is kept as FIELD's and named by its length in DLM-BETA, D-644, D-757.)
- **Remaining withholdings without a ground:** none.
- **State:** BUILT, NOT VERIFIED ON A REAL DAY; label `H5-FIELD@6` (shared changes only).
- **Disagreements:** none found.

### FIELD-GRP01: Frozen-label dependence comparison
- **Method:** `H5-FIELD@6` (shared). Layer: base. Reader: Field (`permutation_exceedance` private; `permutation_q95` EXPORT_SUPPORT).
- **Measures:** Over every supported DEP01 Pearson pair: the median within-group and between-group correlation of the seven frozen groups (type 7), their difference, each group's within median and pair count, the group-equal-weighted difference, and a 10,000-replicate label-permutation null (q95 and exceedance (1 + #{d ≥ observed})/10,001) permuting only RMT01's W250 roster labels (`dep.rs:331-415`). With one set empty, the populated set's median publishes (D-588 field 14).
- **Standard:** permutation test with the +1 correction (Phipson and Smyth 2010; from memory); the groups and contrast are Vyreon's own (D-022, D-082).
- **Inputs:** same-day FIELD-DEP01 Pearson pairs; FIELD-RMT01's W250 roster.
- **Qualifiers and observations:** PARTIAL_SAMPLE on its statistics when fewer than 2,016 pairs are supported (`dep.rs:416`); the within-median array carries them (D-653 E41).
- **Undefined on the day:** none (every group has six members or more, so no set is empty by construction, D-794).
- **Absent:** an empty within or between set, a group without a within pair, and the permutation null without its members: INSUFFICIENT_ELIGIBLE (DEP01's pairs or the roster's members absent; D-794; `dep.rs:306`, `:318-320`, `:358-361`, `:405-408`).
- **Not applicable:** none.
- **Retired here:** DEGENERATE_INPUT on the empty sets and the null (D-794).
- **Remaining withholdings without a ground:** none.
- **State:** BUILT, NOT VERIFIED ON A REAL DAY; label `H5-FIELD@6` (D-588 field 14, D-653 E41, D-794).
- **Disagreements:** none found.

### FIELD-RMT01: Empirical correlation spectrum
- **Method:** `H5-FIELD@6` (shared). Layer: base. Reader: Field (`*_q99`, `*_rankwise_q95` EXPORT_SUPPORT).
- **Measures:** The ordered eigenvalues of the Pearson correlation matrix of the W250 roster's daily log returns over the recorded rows of the 250-session window, its leading eigenvalue, three 1,024-replicate null families (iid normal; circular shifts of standardized columns; common-scale circular shifts of scale-removed, column-winsorized returns at median ± 4 × 1.4826 MAD), each's leading q99 and rankwise q95, and the separated dimension (`rmt.rs:215-480`).
- **Standard:** random-matrix theory of return correlations (Laloux, Cizeau, Bouchaud and Potters 1999; Plerou et al. 2002; from memory); the shift nulls and the winsorization are Vyreon's own (release specification Section 5.11).
- **Inputs:** VS-P01 `adjusted_r1` panel, 250 sessions (graph `:133`).
- **Qualifiers and observations:** PARTIAL_SAMPLE on its coordinates when N < 64; BELOW_75_COMPLETE when the rows are under 188 (`RMT_MINIMUM`, `rmt.rs:24`); the spectrum and null arrays carry them (D-653 E41).
- **Undefined on the day:** the base eigensystem's DEGENERATE_INPUT (constant column, non-finite) or CONTROL_FAILED (trace check, solver error); a null family fails alone; a session whose median |r| is 0 makes the common-scale family ZERO_DENOMINATOR (D-851; `rmt.rs:319-323`), a non-finite scale ENGINE_FAULT (`:326`).
- **Absent:** fewer than two rows INSUFFICIENT_ELIGIBLE, for the base and the null families (D-794; `RMT_STATED_MINIMUM`, `rmt.rs:26`); no recorded session NO_SESSION_RECORDED; an empty roster INCOMPATIBLE_COMMON_SUPPORT.
- **Not applicable:** none.
- **Retired here:** ENGINE_FAULT on a zero row scale (D-851); DEGENERATE_INPUT for too few rows (D-794).
- **Remaining withholdings without a ground:** none.
- **State:** BUILT, NOT VERIFIED ON A REAL DAY; label `H5-FIELD@6` (D-653, D-794, D-851 ride it). D-851's case is untested until a real day.
- **Disagreements:** none found.

### FIELD-SUB01: Qualified leading-projector stability
- **Method:** `H5-FIELD@6` (shared). Layer: base. Reader: Other (not projected; core `PRIVATE_SENSORS`).
- **Measures:** The rank-one leading projector of RMT01's matrix compared with Spearman, common-scale-removed and raw-return matrices; circular moving-block bootstraps (blocks 5, 10, 21, 42); trailing lengths 63, 126, 189, 249, 250 rows; adjacent rolling 126-row windows (step 21); leave-one-group-out; each as overlap trace(PQ) and principal angle; minima per family; `admitted` (leading eigenvalue above both shift nulls' q99 and minimum overlap ≥ 0.70) (`sub.rs:27-31`, `:368-470`).
- **Standard:** principal angles (Björck and Golub 1973), circular block bootstrap (Politis and Romano 1992; from memory); admission rule and 0.70 Vyreon's own.
- **Inputs:** FIELD-RMT01's state; VS-P01 `raw_r1`.
- **Qualifiers and observations:** PARTIAL_SAMPLE when N < 64; RMT01's BELOW_75_COMPLETE (D-653 E39, `RmtResult::below_75`); its arrays carry them (E41).
- **Undefined on the day:** a tied leading eigenvalue, a zero-norm restricted vector, a scale not positive: DEGENERATE_INPUT for that comparison (`sub.rs:203-206`, `:256`, `:317`, `:378`).
- **Absent:** a complement under two members and a minimum over no comparison formed INSUFFICIENT_ELIGIBLE (D-794; `sub.rs:306-310`, `:325-329`); a group with no roster member INSUFFICIENT_ELIGIBLE; a trailing length over the rows held NO_PRIOR_HISTORY; RMT01 withheld: every role with its reason.
- **Not applicable:** `k3_state`, `k5_state` on every path: core's `NOT_APPLICABLE_FACTS` row.
- **Retired here:** DEGENERATE_INPUT for too few members or comparisons (D-794).
- **Remaining withholdings without a ground:** none.
- **State:** BUILT, NOT VERIFIED ON A REAL DAY; label `H5-FIELD@6` (D-653 E39, E41; D-794).
- **Disagreements:** none found.

### FIELD-DIM01: Spectrum-derived dimension summaries
- **Method:** `H5-FIELD@6` (shared). Layer: base. Reader: Other (not projected; core `PRIVATE_SENSORS`).
- **Measures:** From RMT01's spectrum clipped at zero: k95, participation ratio (Σλ)²/Σλ², entropy effective rank exp(−Σq ln q), RMT01's separated dimension, and the reconstruction loss per k (`rmt.rs:507-584`).
- **Standard:** participation ratio and effective rank (Roy and Vetterli 2007; from memory).
- **Inputs:** same-day FIELD-RMT01 state.
- **Qualifiers and observations:** PARTIAL_SAMPLE when N < 64; RMT01's BELOW_75_COMPLETE (D-653 E39); the reconstruction-loss array carries them (E41).
- **Undefined on the day:** a clipped total ≤ 0 or non-finite, or a zero sum of squares: DEGENERATE_INPUT; no k reaching 95% CONTROL_FAILED.
- **Absent:** RMT01 withheld: every role with its reason (`rmt.rs:489`).
- **Not applicable:** none.
- **Retired here:** none since eng-rel2.
- **Remaining withholdings without a ground:** none.
- **State:** BUILT, NOT VERIFIED ON A REAL DAY; label `H5-FIELD@6` (D-653 E39, E41).
- **Disagreements:** none found.

### FIELD-OPTBR01: Native option-field support distributions
- **Method:** `H5-FIELD-OPTIONS@5` (`exports.rs:76`), science `FIELD-OPTBR01@S64-3.0.0-overlay-12/D-397`. Layer: base. Reader: Field (`.object_value_state` EXPORT_OBSERVATION).
- **Measures:** For eight option mappings across the 64 (OI call share, native cell HHI, effective cell support; quote eligible fraction, median relative width; the engine's own IV eligible fraction and median from M0-ANALYTICS (D-397); reported-volume non-null fraction): expected, supported and missing counts, support prevalence, type-7 p10/median/p90 and unscaled MAD of the supported members' values (`option_field.rs:604-666`, `:769-833`); with two or more r/q branches, each own-IV mapping per branch.
- **Standard:** type 7 (from memory); the mappings are the release specification's Section 5.12 (D-397).
- **Inputs:** same-day exports of VS-O02, VS-L01, VS-O06 (through the SUP01 tensor), and M0-ANALYTICS, M0-IV-PROFILE and M0-GAMMA (the branch; D-588 field 3, its result id and receipt change daily, values do not; graph `:136`); core's dated listing for the members not listed on T (D-669).
- **Qualifiers and observations:** PARTIAL_SAMPLE when supported < applicable (the members listed on T; a branch: less members on other branches; `option_field.rs:794`); THIN_INPUT under 51 (pooled) or 48 (per branch) (`:39`, `:624-627`); `*.object_value_state` arrays OBSERVATION.
- **Undefined on the day:** none beyond NUMERICAL_DOMAIN.
- **Absent:** no supported member: the distribution statistics INSUFFICIENT_ELIGIBLE; member cells copy the tensor's or M0's nonsupport; with two or more branches the pooled own-IV cells of every member with a branch are REPRESENTATION_INCOMPATIBLE (`option_field.rs:751-762`).
- **Not applicable:** a member not listed on T: NOT_APPLICABLE NOT_LISTED, and no missing member of the distributions (D-654, D-669; `option_field.rs:873-874`); a member on another branch, in a branch's observation array only.
- **Retired here:** MISSING_REQUIRED_INPUT and PARTIAL_SAMPLE for a member not listed on T (D-654, D-669).
- **Remaining withholdings without a ground:** none.
- **State:** BUILT, NOT VERIFIED ON A REAL DAY; changed since eng-rel2 by D-588 (field 3), D-654 and D-669 (`@5`). The NOT_LISTED path and a two-branch carry day are untested until a real day (D-655, D-669).
- **Disagreements:** none found.

### FIELD-IDXPAIR01: Synchronized index/ETF nonidentity measurements
- **Method:** none (no code). Layer: base (registry `:243`), graph family INACTIVE (`vyreon-graph/src/lib.rs:137`). Reader: Other; `Members::None`: no slots in this profile.
- **Measures:** not established: defined in the release (`OWNER_TRACEABILITY.json:4300`), not built.
- **Standard:** not established.
- **Inputs:** none in this profile.
- **Qualifiers and observations:** none.
- **Undefined on the day:** none.
- **Absent:** none (no slot).
- **Not applicable:** no object in this profile (`Members::None`).
- **Retired here:** none.
- **Remaining withholdings without a ground:** none.
- **State:** NOT BUILT (INACTIVE in this profile); unchanged since eng-rel2.
- **Disagreements:** none found.

### FIELD-VIX01: VIX and security-field relationships
- **Method:** none (no code). Layer: base (registry `:244`), graph family INACTIVE (`vyreon-graph/src/lib.rs:138`). Reader: Other; `Members::None`.
- **Measures:** not established: defined in the release (`OWNER_TRACEABILITY.json:4328`), not built.
- **Standard:** not established.
- **Inputs:** none in this profile.
- **Qualifiers and observations:** none.
- **Undefined on the day:** none.
- **Absent:** none (no slot).
- **Not applicable:** no object in this profile.
- **Retired here:** none.
- **Remaining withholdings without a ground:** none.
- **State:** NOT BUILT (INACTIVE in this profile); unchanged since eng-rel2.
- **Disagreements:** none found.

### FIELD-MHDEP01: Market-hours dependence (15-minute quote-midpoint correlations and betas)
- **Method:** `H5-FIELD@6` (shared; science `FIELD-MHDEP01@D-085`). Layer: base. Reader: Field (`pair.*` EXPORT_SUPPORT; matrices private; registry `:253`).
- **Measures:** For each of the 2,016 pairs over the last 63 intraday sessions (`MH_WINDOW`, `intraday.rs:35`): the Pearson correlation and both OLS betas of 15-minute bin-to-bin midpoint log returns (overnight excluded), on the bins where both have a return, with the common count; window start and end, `window_sessions`, `expected_returns` (`intraday.rs:247-380`).
- **Standard:** Pearson correlation and the OLS beta cov/var (from memory); 15-minute sampling is Vyreon's (D-085).
- **Inputs:** the intraday panel (D111's 15-minute closing quote midpoints) and VS-P01 (graph `:148`).
- **Qualifiers and observations:** BELOW_75_COMPLETE on a pair value when its common returns are under 75% of the expected returns (`intraday.rs:297`, `:343`); BREAK_IN_SERIES on T the tape's new reader's first session (D-653 E37).
- **Undefined on the day:** a variance at or below its D-580 resolution (2n + 3 operations on n·Σx²) on the reading's own denominator: DEGENERATE_INPUT (D-588 field 16; `intraday.rs:327-337`); NaN/∞ NUMERICAL_DOMAIN.
- **Absent:** one common return INCOMPATIBLE_COMMON_SUPPORT; no common return MISSING_REQUIRED_INPUT, or ENGINE_FAULT when a member was unread on a session of the window (D-653 E38; `intraday.rs:314-320`); a session withheld whole restates its withheld roles with that reason (`:641-650`); fewer than 63 sessions in the panel NO_PRIOR_HISTORY.
- **Not applicable:** the diagonals of `pearson_matrix` and `beta_matrix`: core's `NOT_APPLICABLE_FACTS` row.
- **Retired here:** a whole-window ENGINE_FAULT for one unread session (D-653 E38).
- **Remaining withholdings without a ground:** none.
- **State:** BUILT, NOT VERIFIED ON A REAL DAY; changed since eng-rel2 by D-586 T12 (the panel under the read rule), D-588 field 16 (rode @5), D-653 (`@6`). The 2..47-return path and a near-constant pair have no frozen case (D-578 U4, D-588: untested).
- **Disagreements:** none found.

### FIELD-FDSYNC01: Full-day synchronisation
- **Method:** `H5-FIELD@6` (shared; science `FIELD-FDSYNC01@D-085`). Layer: base. Reader: Field (`W{w}.pearson_matrix` private).
- **Measures:** SYNC01's summaries for W21 and W63 on full-day rows: per recorded session the roster's returns between the 15-minute bins all roster members share plus one remainder row (P01's adjusted daily return less their sum), so each member's rows sum to its daily return (`intraday.rs:381-565`); roster roles; level contexts on the W21/W63 means over up to 126 prior intraday sessions.
- **Standard:** as SYNC01; the full-day decomposition is Vyreon's own (D-085).
- **Inputs:** intraday panel and VS-P01 `adjusted_r1` (graph `:149`).
- **Qualifiers and observations:** PARTIAL_SAMPLE on the summaries when N < 64; BELOW_75_COMPLETE when the recorded sessions are under 16 / 48 (`intraday.rs:487-529`); the matrices carry their window's qualifiers (E41); BREAK_IN_SERIES on the reader's first session (E37).
- **Undefined on the day:** a correlation kernel's DEGENERATE_INPUT (constant column, non-finite; `intraday.rs:493`) or CONTROL_FAILED.
- **Absent:** fewer than two rows INSUFFICIENT_ELIGIBLE (D-794); no recorded session NO_SESSION_RECORDED; an empty roster INCOMPATIBLE_COMMON_SUPPORT (`:463`); under a whole window NO_PRIOR_HISTORY; a member unread on a session leaves the roster on that session (ENGINE_FAULT status, D-653 E38).
- **Not applicable:** none.
- **Retired here:** DEGENERATE_INPUT for too few rows (D-794).
- **Remaining withholdings without a ground:** none.
- **State:** BUILT, NOT VERIFIED ON A REAL DAY; label `H5-FIELD@6` (D-653, D-794).
- **Disagreements:** none found.

### FIELD-FDRMT01: Full-day random-matrix spectrum
- **Method:** `H5-FIELD@6` (shared; science `FIELD-FDRMT01@D-085`). Layer: base. Reader: Field.
- **Measures:** RMT01's kernel (spectrum, leading eigenvalue, three null families, separated dimension) on the 63-session full-day rows of the window's roster (FDSYNC01's construction), with `full_day_rows` (`intraday.rs:566-591`).
- **Standard:** as RMT01.
- **Inputs:** intraday panel and VS-P01 `adjusted_r1` (graph `:150`).
- **Qualifiers and observations:** PARTIAL_SAMPLE when N < 64; BELOW_75_COMPLETE under 48 of its 63-session window, stated minimum two rows, as RMT01 (D-653 E39; `rmt::stated_as`, `rmt.rs:133`); its arrays carry them (E41); BREAK_IN_SERIES on the reader's first session (E37).
- **Undefined on the day:** as RMT01 (DEGENERATE_INPUT, CONTROL_FAILED; a zero row scale ZERO_DENOMINATOR, D-851).
- **Absent:** under two rows INSUFFICIENT_ELIGIBLE (D-794); no recorded session NO_SESSION_RECORDED; an empty roster INCOMPATIBLE_COMMON_SUPPORT; under 63 sessions NO_PRIOR_HISTORY; a session withheld whole restated.
- **Not applicable:** none.
- **Retired here:** the stated minimum of 48 rows (D-653 E39: two, 48 the label's boundary).
- **Remaining withholdings without a ground:** none.
- **State:** BUILT, NOT VERIFIED ON A REAL DAY; label `H5-FIELD@6` (D-653 E37, E39, E41; D-794; D-851). FDRMT01 2025-09-18..10-01 (stored withheld) is HYPOTHESIS to publish under this build (D-738); untested until the build computes them.
- **Disagreements:** none found.

### FIELD-FDDIM01: Full-day effective dimension
- **Method:** `H5-FIELD@6` (shared; science `FIELD-FDDIM01@D-085`). Layer: base. Reader: Field.
- **Measures:** DIM01's arithmetic on FDRMT01's spectrum, with `full_day_rows` (`rmt.rs:514`; `intraday.rs:566-591`).
- **Standard:** as DIM01.
- **Inputs:** same-day FIELD-FDRMT01 state (graph `:151`).
- **Qualifiers and observations:** PARTIAL_SAMPLE when N < 64; FDRMT01's BELOW_75_COMPLETE (D-653 E39); BREAK_IN_SERIES on the reader's first session (E37).
- **Undefined on the day:** as DIM01.
- **Absent:** FDRMT01 withheld: every role with its reason; a session withheld whole restated.
- **Not applicable:** none.
- **Retired here:** none since eng-rel2.
- **Remaining withholdings without a ground:** none.
- **State:** BUILT, NOT VERIFIED ON A REAL DAY; label `H5-FIELD@6` (D-653 E37, E39, E41).
- **Disagreements:** none found.

## 5. Derived, day-local (18)

Every `file.rs:line` is on eng-rel4 (50584094). Common to all 18 (PROVEN):
- Registry: every row has an empty title, `Origin::Derived`, `Layer::DemandLed`, `Reader::Other` (projected by role
  visibility: EXPORT roles reach readers, SUPPORT and OBSERVATION sit beside them) and no private roles
  (`vyreon-sensors/src/lib.rs:258-287`); all 18 are `DAY_LOCAL` (`vyreon-sensors/src/lib.rs:21-26`). Members: the 64
  securities, except DLM-EVENT-WINDOW (17 companies).
- Built on the worker's day path in `vyreon-cli/src/derive/local.rs:247-600` (called from `day.rs:1758`, `:1981` and
  `bin/vyreon-worker.rs:1134`) and on the archive and republish path in `derive_day` (`vyreon-cli/src/derive/mod.rs:1242`).
  Each record passes D-570's qualifier check (`h5_derived::checked_qualifiers`, `h5-derived/src/lib.rs:1920`, called at
  `local.rs:583`): a malformed list withholds that record ENGINE_FAULT. On an error inside one object's computation,
  `derive_day` rebuilds and withholds ENGINE_FAULT only the record or group being computed (D-707; `mod.rs:1224-1240`,
  `:1385-1490`); `local.rs` still rebuilds every record of the object over no input and withholds them all
  ENGINE_FAULT (`local.rs:567-580`; finding in section 7). An archive input that fails to read withholds ENGINE_FAULT only
  the records reading it (`local.rs:362-364`).
- Every NUMBER role goes through `number` (`h5-derived/src/lib.rs:275-288`): a non-finite value becomes WITHHELD
  NUMERICAL_DOMAIN, detail `NON_FINITE_RESULT:<role>`, and −0 is written as +0 (D-580, D-045). The technical records'
  `n` helper (`h5-derived/src/technical.rs:178-180`) passes its value to `number`, so a non-finite technical value is
  NUMERICAL_DOMAIN too (D-851; it was the window's reason).
- Containment (`local.rs:390-470`): a withheld chain population or spot withholds every record that reads the chain,
  DEPENDENCY_WITHHELD with the parent's reason. A chain that fails to load is ENGINE_FAULT; a chain delivered empty is
  EMPTY_DELIVERED_POPULATION. A withheld surface withholds the Greek records whole, only the surface-read roles of
  DLM-EXPECTED-MOVE (`h5_derived::withhold_surface_reads`, `lib.rs:1856`) and only the surface-read roles of
  DLM-EVENT-WINDOW (D-652 E51b; `local.rs:455-468`). The declaration roles stay.
- The chain is the admitted option population of T: Intrinio option EOD rows after the overlay, giving close bid and
  ask, open interest as of T−1's close, and session volume, all on the standard root (D-581 4.10.8 keeps other roots'
  rows out; D-705 deleted the always-true standard flag and whole-contract OI, `chain::Contract`). It is reopened from
  the archive and verified against VS-O02's population root, or VS-O06's (`vyreon-cli/src/derive/archive.rs:16-67`,
  `local.rs:118-128`, D-403). On an image ex-date the rows with positive open interest are marked with their image
  (`archive.rs:62-63`; `h5-derived/src/chain.rs:102-106`) and the strike-keyed readings (max pain, the unusual test, the
  centroid) read them at their image strikes, count × n (D-588 O1; `chain::on_image_basis`, `chain.rs:78-96`); counts
  and totals read the rows as delivered. If the overlay cleared a field on every row, PROVIDER_VOLUME_INCOMPLETE
  (ZERO-DTE, UNUSUAL) or PROVIDER_OI_INCOMPLETE (MAX-PAIN, UNUSUAL, CENTROID) withholds every numeric non-OBSERVATION
  role except `spot` (`h5-derived/src/lib.rs:1097-1117`). That is ABSENT (D-079).
- Graph parents are from `vyreon-graph/src/lib.rs:154-188`.

### DLM-MAX-PAIN: max-pain strike, front and monthly expiry
- **Method:** `DLM-MAX-PAIN@1.7.0` (`h5-derived/src/lib.rs:981`). Layer: day-local. Reader: Other, no private roles.
- **Measures:** For the first listed expiry after T (`front`) and the first OCC standard monthly expiry after T
  (`monthly`), the listed strike that minimises the total intrinsic value paid to holders at expiry, every position of
  the expiry weighted by its reported OI; ties go to the lower strike. On an image ex-date the start-of-day positions
  are read at their image strikes (D-588). Published as a strike, as its distance from the close (K/close − 1), and with
  the expiry's reported OI total, which reads the rows as delivered (`h5-derived/src/chain.rs:112-143`,
  `lib.rs:960-981`).
- **Standard:** market convention ("max pain"), with no published standard; Vyreon's own convention (D-052). The
  monthly expiry is OCC's (the third Friday, or the session before it; `h3_calendar::standard_monthly_expiration`,
  `chain.rs:53-61`).
- **Inputs:** the chain (reported OI) and the VS-P01 close. Graph parents VS-O02, VS-O06, VS-P01
  (`vyreon-graph/src/lib.rs:165`).
- **Qualifiers and observations:** none.
- **Undefined on the day:** a zero OI total on the expiry makes the strike and distance undefined:
  NO_EXPIRY_OPEN_INTEREST, by an exact test (`chain.rs:115-117`), not through `domain`. The total itself is published as
  0 (D-501; `chain.rs:140-143`).
- **Absent:** NO_EXPIRY_OPEN_INTEREST also covers an expiry with no row reporting OI and a missing expiry
  (`lib.rs:966-970`); NO_LISTED_EXPIRY on `*.expiry` (`lib.rs:974`); PROVIDER_OI_INCOMPLETE; containment.
- **Not applicable:** none.
- **Retired here:** D-651 E51a: the converted adjusted-root contracts the definition named (none is in the book since
  D-581 4.10.8).
- **Remaining withholdings without a ground:** none. NO_EXPIRY_OPEN_INTEREST covers an undefined case (zero total) and
  an absent one (nothing reported, or no expiry): one reason for two classes.
- **State:** BUILT, NOT VERIFIED ON A REAL DAY. Since eng-rel2: D-588 O1 (`@1.6.0`; witness EWJ 2025-12-16,
  `d588_ex_date_basis`: Dec-19 83.50 → 83.34, Jan-16 85.00 → 84.84), D-651 E51a (`@1.7.0`, definition text only), D-705
  (the deleted standard flag; no value moves).
- **Disagreements:** none.

### DLM-ZERO-DTE: share of the session's option volume in contracts expiring today
- **Method:** `DLM-ZERO-DTE@1.4.0` (`h5-derived/src/lib.rs:994`). Layer: day-local. Reader: Other, no private roles.
- **Measures:** `zero_dte_volume` is the contracts traded in contracts expiring on T; `total_volume` (SUPPORT) all
  contracts traded in the chain; `zero_dte_share` their ratio; `same_day_expiry_listed` YES or NO (`chain.rs:146-150`,
  `lib.rs:983-1001`).
- **Standard:** Vyreon's own convention (D-052). The 0DTE volume share is a market statistic; no formula standard is
  cited.
- **Inputs:** chain volume. Graph parents VS-O02, VS-O06, VS-P01 (`vyreon-graph/src/lib.rs:166`).
- **Qualifiers and observations:** LOWER_BOUND on `zero_dte_volume` when a same-day contract's volume is unknown, and on
  `total_volume` when any contract's volume is unknown; PARTIAL_SAMPLE on `zero_dte_share` when any volume is unknown
  (`lib.rs:990-999`). OBSERVATION: `unknown_volume_same_day_contracts`, `unknown_volume_contracts` (`lib.rs:1000-1001`).
- **Undefined on the day:** `zero_dte_share` with a delivered total of 0 and every volume known is ZERO_TOTAL_VOLUME, by
  an exact test (`lib.rs:996-997`), not through `domain`.
- **Absent:** `zero_dte_share` VOLUME_UNREPORTED when the delivered total is 0 beside unknown volumes (the session's
  total is unknown; D-652 E54.30; `lib.rs:997`); PROVIDER_VOLUME_INCOMPLETE when every row's volume was cleared
  (`lib.rs:1100`); containment.
- **Not applicable:** none.
- **Retired here:** D-578 U8 (one same-day contract of unknown volume no longer withholds the record). D-652 E54.30: a
  total of 0 beside unknown volumes is no longer ZERO_TOTAL_VOLUME.
- **Remaining withholdings without a ground:** none.
- **State:** BUILT, NOT VERIFIED ON A REAL DAY. Since eng-rel2: D-652 E54.30 (`@1.4.0`; untested until a real day).
- **Disagreements:** none.

### DLM-UNUSUAL-CONTRACTS: contracts traded beyond their open interest, bucketed
- **Method:** `DLM-UNUSUAL-CONTRACTS@2.3.0` (`h5-derived/src/lib.rs:913`). Layer: day-local. Reader: Other, no private
  roles.
- **Measures:** A contract is flagged when it expires after T and its session volume is at least 100 and greater than
  its start-of-day OI, both in whole contracts (D-390), the positions of an image ex-date read at their image contracts
  (D-588; the image row's own volume plus the old row's). The record gives the flagged count, the flagged volume, the
  flagged share of post-T volume, and the flagged call share, and the shares of flagged volume by DTE bucket (1-7, 8-30,
  31-90, 91+) and by moneyness bucket (ITM, ATM within 2%, OTM 2-10%, OTM 10%+). No contract identities are published
  (`chain.rs:152-222`, `lib.rs:917-944`).
- **Standard:** Vyreon's own convention (D-052; D-131 retired D-063's small-count suppression). Volume above open
  interest is a common unusual-activity screen (market convention, from memory; no published standard).
- **Inputs:** chain volume and OI, and the close for the moneyness buckets. Graph parents VS-O02, VS-O06, VS-P01
  (`vyreon-graph/src/lib.rs:167`).
- **Qualifiers and observations:** none.
- **Undefined on the day:** `flagged_volume_share` with zero post-T volume is ZERO_POST_SESSION_EXPIRY_VOLUME (exact
  test, `lib.rs:928`). Conditional roles (6.0 (h)): when nothing is flagged, the shares of flagged volume are 0/0 and
  carry NO_FLAGGED_CONTRACTS with state NOT_APPLICABLE (`lib.rs:924`, `:937-941`); the condition role `flagged_contracts`
  = 0 is published.
- **Absent:** PROVIDER_VOLUME_INCOMPLETE and PROVIDER_OI_INCOMPLETE (`lib.rs:1100-1101`); containment.
- **Not applicable:** NO_FLAGGED_CONTRACTS is NOT_APPLICABLE derived from the day's own data; core counts it a
  conditional role (6.0 (h)).
- **Retired here:** none since eng-rel2 (D-131 retired D-063's suppression earlier).
- **Remaining withholdings without a ground:** none withholds. The 100-contract minimum (`chain.rs:152`
  UNUSUAL_MIN_VOLUME) is inside the flag's definition: it decides membership, not publication.
- **State:** BUILT, NOT VERIFIED ON A REAL DAY. Since eng-rel2: D-588 O1 (`@2.3.0`; EWJ 2025-12-16, EWJ_260116C80.84's
  182 traded meet the 47 its old code counted), D-705 (the test reads `oi`; no value moves).
- **Disagreements:** none.

### DLM-QUOTE-FRICTION: near-the-money relative quoted spread
- **Method:** `DLM-QUOTE-FRICTION@1.2.0` (`h5-derived/src/lib.rs:1014`). Layer: day-local. Reader: Other, no private
  roles.
- **Measures:** The median and 90th percentile of (ask − bid)/mid over closing quotes of contracts expiring in 7-45
  calendar days within 5% of the close (|K/S − 1| ≤ 5%) with a valid two-sided quote (bid > 0, ask ≥ bid);
  `quoted_contracts` gives the count (`chain.rs:41-46`, `:235-246`; `lib.rs:1006-1019`).
- **Standard:** relative quoted spread, a standard microstructure measure (from memory). Quantiles are Hyndman–Fan
  type 7 (from memory; `chain.rs:224-229`). The window and moneyness band are Vyreon's own convention (D-052).
- **Inputs:** chain close quotes and the VS-P01 close. Graph parents VS-O02, VS-O06, VS-P01
  (`vyreon-graph/src/lib.rs:168`).
- **Qualifiers and observations:** THIN_INPUT on both statistics under 3 quoted contracts, only on supported values
  (`chain.rs:156`, `lib.rs:1011`; D-588 D2).
- **Undefined on the day:** none in the code.
- **Absent:** NO_QUOTED_CONTRACT_NEAR_THE_MONEY when no contract is quoted (`lib.rs:1015-1016`); containment. The
  overlay faults do not apply to this record.
- **Not applicable:** none.
- **Retired here:** D-578 U7 (the three-quote minimum).
- **Remaining withholdings without a ground:** none.
- **State:** BUILT, NOT VERIFIED ON A REAL DAY. Since eng-rel2: D-588 D2 (no THIN_INPUT on a withheld reading; rides
  `@1.2.0`).
- **Disagreements:** none.

### DLM-OI-CENTROID: open-interest-weighted strike centroids
- **Method:** `DLM-OI-CENTROID@1.3.0` (`h5-derived/src/lib.rs:1026`). Layer: day-local. Reader: Other, no private roles.
- **Measures:** The OI-weighted mean of ln(K/close) for calls, puts and all contracts with positive reported OI, across
  every expiry, an image ex-date's start-of-day positions at their image strikes (D-588). Each is also shown as a strike
  (close·e^x). The record gives the call-put separation, the OI-weighted standard deviation (`width`, log-moneyness) and
  the OI-weighted mean calendar DTE (`chain.rs:260-284`, `lib.rs:1021-1035`).
- **Standard:** Vyreon's own convention (D-052).
- **Inputs:** chain OI and the VS-P01 close. Graph parents VS-O02, VS-O06, VS-P01 (`vyreon-graph/src/lib.rs:169`).
- **Qualifiers and observations:** none.
- **Undefined on the day:** zero OI weight on a side, or overall, gives NO_OPEN_INTEREST, by an exact test
  (`chain.rs:266-272`), not through `domain`.
- **Absent:** PROVIDER_OI_INCOMPLETE (`lib.rs:1101`); containment. NO_OPEN_INTEREST also covers a chain whose OI is
  unreported on some rows and zero on the rest (unreported rows are left out, not counted as 0).
- **Not applicable:** none.
- **Retired here:** none.
- **Remaining withholdings without a ground:** none.
- **State:** BUILT, NOT VERIFIED ON A REAL DAY. Since eng-rel2: D-588 O1 (`@1.3.0`; EWJ 2025-12-16 centroid −0.039904 →
  −0.041982).
- **Disagreements:** none.

### DLM-PREMIUM-YIELD: cash-secured put and covered-call premium yields
- **Method:** `DLM-PREMIUM-YIELD@1.4.0` (`h5-derived/src/lib.rs:1089`). Layer: day-local. Reader: Other, no private
  roles.
- **Measures:** The expiry whose calendar DTE is nearest 30, among expiries at least 7 days out (`chain.rs:452-457`).
  The put yield is the closing-mid put premium over the strike, the call yield the call premium over the close, each at
  the money, at 0.95/1.05 S and at 0.90/1.10 S. The premium at a target strike is the quoted mid, or linear
  interpolation between the two quoted strikes around it, with no extrapolation; an offered, unbid strike beyond the
  last bid counts as 0 only out of the money (an option is worth at least its intrinsic value, Hull ch. 11, from
  memory); an unbid strike inside the bid surface, or in the money, is dropped (`chain.rs:417-450`). The record also
  gives the annualised yield (×365/DTE, simple) and the put breakeven distance (`lib.rs:2198-2230`).
- **Standard:** Vyreon's own convention (D-056); the intrinsic-value floor per Hull ch. 11 (from memory).
- **Inputs:** chain close quotes and the VS-P01 close. Graph parents VS-O02, VS-O06, VS-P01
  (`vyreon-graph/src/lib.rs:176`).
- **Qualifiers and observations:** none.
- **Undefined on the day:** none in the code. DTE ≥ 7 always, so the annualisation is defined.
- **Absent:** NO_QUOTED_STRIKES_BRACKETING_TARGET when no quoted strike lies on one side of the target (`lib.rs:2219`);
  NO_LISTED_EXPIRY on every role when no expiry is at least 7 days out (`lib.rs:2206-2213`, `:2219`); containment.
- **Not applicable:** none.
- **Retired here:** none.
- **Remaining withholdings without a ground:** none.
- **State:** BUILT, NOT VERIFIED ON A REAL DAY; definition unchanged since `@1.4.0` (first build's label).
- **Disagreements:** none.

### DLM-EXPECTED-MOVE: at-the-close straddle as a share of the close
- **Method:** `DLM-EXPECTED-MOVE@2.7.0` (`h5-derived/src/lib.rs:1095`). Layer: day-local. Reader: Other, no private
  roles.
- **Measures:** Two legs, `front` (the first expiry after T) and `near_30`. Each leg gives `straddle_cost` (call + put
  closing mids, USD per share) and `expected_move` (cost / close). The straddle is read at a quoted strike equal to the
  close (`interpolated` NO). Between the two quoted strikes around the close, it is repriced at the close with the
  American model at σ interpolated linearly in strike from the bracketing strikes' own two-sided American σ (state 0;
  `lib.rs:1630-1638`) (YES); where that reprice fails, the chord of the two straddles (CHORD); with no quoted strike on
  one side, the nearest quoted strike at any distance (NEAREST_STRIKE). Only strikes with both rights two-sided count
  (`chain.rs:302-334`; `lib.rs:1036-1088`, `:1771-1790`). The reprice uses the surface's implied spot, the expiry's own
  identified carry and the projected dividends (Drop model; `lib.rs:1650-1661`); no other expiry's carry is borrowed
  (D-585 (1)). A dividend paid inside the window is part of the move.
- **Standard:** the ATM straddle as the priced move is a market convention (from memory). The band and bound qualifiers
  rest on no-arbitrage bounds (Merton 1973; Hull ch. 11, from memory, as cited at `lib.rs:1763-1770`). The
  income-adjusted forward follows Hull ch. 5 (D-582, D-110 16). The nearest-strike fallback is Vyreon's convention
  (D-052, D-106 2.6 as amended by D-578 U2): the measured price of a real contract at that strike, its distance beside it.
- **Inputs:** chain close quotes, the VS-P01 close, and the surface file (σ_mid of American rows, carry, dividends,
  implied spot, fitted slices). Graph parents VS-O02, VS-O06, VS-IVS01, VS-P01 (`vyreon-graph/src/lib.rs:170`).
- **Qualifiers and observations:** the cost and move carry UPPER_BOUND for a chord, or for a reprice above the quote
  band published at the band's top, and LOWER_BOUND for a reprice below the band published at its bottom
  (`lib.rs:1775-1783`); none on a withheld role (D-588 D2). OBSERVATION: `surface_straddle_cost` (the surface's
  straddle at the close, D-122; `lib.rs:1798-1825`), `surface_straddle_fit_condition` (NONE, or SLICE_AT_FIT_BOUND and
  CALENDAR_INVALID_AT_STRIKE with their figures; D-752; `lib.rs:1747-1754`) and `nearest_strike_distance`
  (`lib.rs:1755-1761`); with no listed expiry all three are stated absent NO_LISTED_EXPIRY (D-588 D2; `lib.rs:1060-1066`).
  SUPPORT roles: `relative_half_spread`, `quote_band_lower`, `quote_band_upper`, `source` (QUOTED or NONE),
  `interpolated`.
- **Undefined on the day:** `relative_half_spread` with a published cost of 0 is ZERO_STRADDLE_COST, by an exact
  `cost > 0` test (`lib.rs:1728-1734`, `:1785-1786`), not through `domain`. `surface_straddle_cost`
  SURFACE_STRADDLE_NOT_PRICED with detail SURFACE_STRADDLE_UNPRICED (no σ, or a non-finite price; `lib.rs:1816`,
  `:1822`). Other non-finite values go through the `number` gate.
- **Absent:** NO_QUOTED_STRADDLE_NEAR_SPOT when no strike has both rights quoted (`lib.rs:1776`); NO_LISTED_EXPIRY
  (`lib.rs:1076-1083`); `surface_straddle_cost` SURFACE_STRADDLE_NOT_PRICED with detail NOT_A_FITTED_SLICE (no slice in
  7-200 days) or CARRY_NOT_IDENTIFIED (the expiry has no carry of its own) (`lib.rs:1804`, `:1817-1820`). Under a
  withheld surface, the legs not read directly from quotes (`interpolated` YES) and the surface observations are
  withheld DEPENDENCY_WITHHELD on both derive paths (`lib.rs:1856-1882`, `local.rs:476-480`; D-588 D3); containment.
- **Not applicable:** `nearest_strike_distance` NOT_APPLICABLE, detail NOT_READ_AT_THE_NEAREST_STRIKE, unless the leg is
  read at the nearest strike (`lib.rs:1758`); `surface_straddle_fit_condition` NOT_APPLICABLE where the surface prices no
  straddle (`lib.rs:1751`). Both are derived from the day's own data (conditional observations), not outside facts.
- **Retired here:** D-578 U2 (WIDE_STRADDLE_QUOTE, D-122's surface substitute, QUOTED_STRADDLE_OUTSIDE_QUOTE_BAND, D-077's
  refusal of a failed reprice, D-501's 2% cut). D-752 (D-730 item 3): SLICE_AT_FIT_BOUND and CALENDAR_INVALID_AT_STRIKE
  no longer withhold the surface straddle; `AT_BOUND_SHARE` only labels.
- **Remaining withholdings without a ground:** none (SURFACE_STRADDLE_NOT_PRICED is MIXED in the census: each remaining
  detail is absent or undefined, C-230).
- **State:** BUILT, NOT VERIFIED ON A REAL DAY. Since eng-rel2: D-588 D2, D-588 D3 (ride `@2.6.0`), D-752 (`@2.7.0`;
  witness XRT 2025-12-10, which withheld CALENDAR_INVALID_AT_STRIKE and now prices with the condition stated; a priced
  leg at a fit bound untested until a real day). Untested: the chord and band-edge paths (D-578).
- **Disagreements:** none.

### DLM-GREEK-EXPOSURE: open-interest-weighted American Greeks and the gamma flip
- **Method:** `DLM-GREEK-EXPOSURE@2.4.0` (`h5-derived/src/lib.rs:2145`). Layer: day-local. Reader: Other, no private
  roles. Its `gamma.*` totals are not scored by DLM-UNUSUALNESS (`unusual.rs:51`).
- **Measures:** Calls, puts and conventional net (dealers long calls, short puts) for delta (USD of underlying), gamma
  (USD per 1% move: OI·100·Γ·S²·0.01), vanna (USD delta per vol point) and charm (USD delta per calendar day), summed
  over the one-year book (1-365 DTE) contracts the American model measures, at the options' implied spot S*
  (`lib.rs:1964-2028`, `:2125-2145`). A contract is measured from its own quotes only: its two-sided mid's σ; a
  one-sided offer at the σ of the midpoint of [exercise value, ask] (D-800, source 4); a mark at or below exercise value
  at the exercise bound (delta ±1, the rest 0, D-800, source 5); a mark at or below the model's lowest value at its
  zero-volatility limit (delta ±e^(−qτ), gamma and vanna 0, D-801, source 6) (`lib.rs:1983-1988`); a contract without
  its own σ is given no other's (D-750: the fill σ retired). On an image ex-date the start-of-day positions on
  pre-adjustment codes move, times n, to their image rows and are priced there (D-651 E32b; two old strikes onto one
  image strike both move, D-796; `lib.rs:2052-2088`). The gamma flip is the spot nearest S* where net gamma changes
  sign on a ±20% grid in 0.5% steps (81 points), each contract with a σ repriced at it (sticky strike), linear between
  known points or at an observed zero, each point summing the contracts that resolve there; the profile reads
  start-of-day positions on the image basis (D-709) and leaves out contracts with no σ (sources 5, 6)
  (`h3-iv-surface/src/stage.rs:802-880`). Also given: the flip distance (flip/S* − 1), solved and unsolved row counts,
  `charm.unresolved_rows`, the solved OI shares (all, calls, puts, and of them `.one_sided_offer`, `.exercise_bound`,
  `.zero_volatility_bound`), and the OI shares expiring today and beyond one year (`lib.rs:2030-2050`, `:2095-2117`).
- **Standard:** the net figures rest on the stated dealer-positioning convention, a market convention, not a
  measurement. The American Greeks are Vyreon's (D-086, D-137); the exercise and zero-volatility bounds follow Merton
  (1973), Shreve §8.3-8.4 and Roll/Geske/Whaley (D-800, D-801; from memory). Root bracketing for the flip is standard
  (from memory, per D-579). No published standard defines the exposure.
- **Inputs:** the surface file's per-contract Greeks, σ source and OI, its gamma profile and flip, and the chain
  (image marks and the horizon shares). Graph parents VS-O02, VS-O06, VS-IVS01, VS-P01, DLM-IV30
  (`vyreon-graph/src/lib.rs:174`).
- **Qualifiers and observations:** PARTIAL_SAMPLE on the six charm totals when a solved row has no charm (D-651
  E54.26; `lib.rs:2003-2019`); PARTIAL_SAMPLE on `gamma_flip_level` and `gamma_flip_distance` when the flip's cover is
  above 0 (`lib.rs:2027-2029`). The cover is the largest share of the repriced contracts' open interest whose
  repricing did not resolve over the flip's bracket (D-590: the denominator is the open interest with Greeks).
  OBSERVATION: `gamma_flip_level.unresolved_open_interest_share` (`lib.rs:2030-2034`).
- **Undefined on the day:**
  - NO_POSITIVE_OPEN_INTEREST on the share roles (0/0, exact test, `lib.rs:2044-2048`, `:2101-2109`), and on the flip
    when the book holds no positive OI (D-651 E55.8; `lib.rs:2024-2025`).
  - NO_SIGN_CHANGE_WITHIN_20_PERCENT on `gamma_flip_level` and `gamma_flip_distance` (and the cover observation) when the
    profile does not change sign inside the ±20% grid (`lib.rs:2025`): a conditional role (6.0 (h); D-585 (7), core
    C-124), not a bound. The profile's sign is published as `gamma.net_conventional`.
  - GAMMA_REPRICING_FAILED only for a profile with no sign change on its known points that still holds an unknown point
    (`h3-iv-surface/src/stage.rs:667-673`). Never seen.
  - None of these go through `domain`; the `number` gate applies.
- **Absent:** PROVIDER_OI_INCOMPLETE on every role on an OI-fault day (`lib.rs:2002`, `:2020-2045`, `:2104-2105`);
  NO_SUPPORTED_OPEN_INTEREST_ROWS on the totals and the flip when the book holds positive OI none of which resolves
  (D-651 E55.8; `lib.rs:2002`); whole-record containment on a chain, spot or surface cause (`local.rs:474`).
- **Not applicable:** none.
- **Retired here:** D-579 U1 (one unresolved contract at a profile point no longer withholds the flip). D-651: CHARM_NOT_RESOLVED
  (charm publishes its partial sum, its count beside it); an empty book's totals are 0, published; `adjusted_book`
  (converted adjusted-root contracts) deleted. D-750: the fill σ (surface or opposite-right σ) retired.
- **Remaining withholdings without a ground:** none.
- **State:** BUILT, NOT VERIFIED ON A REAL DAY. Since eng-rel2: D-590 (definition text: the flip's cover over the open
  interest with Greeks; no value moves), D-651 (`@2.4.0`; E32b's mapping tested on EWJ 2025-12-16's chain, its pricing
  untested until a real day; E55.8's real case ETHA 2025-04-11 has no frozen surface file), D-709 (the profile on the
  image basis; untested until a real day), D-750, D-800, D-801 (ride `@2.4.0`; measured on the frozen UUP, DBA, VGK and
  XRT 2025-12-10 chains: UUP's one-year OI measured 42.9% → 100%), D-796 (untested until a real day). Values move on the
  thin ETFs (D-750, D-800).
- **Disagreements:** none.

### DLM-IMPLIED-PROBABILITY: 30-day risk-neutral move probabilities
- **Method:** `DLM-IMPLIED-PROBABILITY@2.3.0` (`h5-derived/src/lib.rs:2190`). Layer: day-local. Reader: Other, no private
  roles. Not scored by DLM-UNUSUALNESS (`unusual.rs:80`).
- **Measures:**
  - `prob_up_5pct`, `prob_up_10pct`, `prob_down_5pct` and `prob_down_10pct`: the risk-neutral probability of finishing
    30 calendar days out above (or below) the close ×(1 ± 5%, 10%), each the digital −∂C/∂K read from the 30-day smile
    of the American surface (the fitted slices bracketing 30 days, interpolated in time) at the 30-day forward from S*
    net of the projected dividends (`h3-iv-surface/src/lib.rs:326-356`; `h5-derived/src/lib.rs:2150-2170`).
  - `one_sd_low` and `one_sd_high`: close·e^(∓IV30·√(30/365)) (`lib.rs:2171-2182`).
- **Standard:** Breeden–Litzenberger (1978): the digital is the strike derivative of the call (from memory). Hull ch. 5
  gives the income-adjusted forward (D-582, D-110 16; from memory). A slope outside [0, e^{−rT}] violates the
  vertical-spread bounds (D-739, from memory).
- **Inputs:** the surface file (30-day slices, yields, dividends, S*), IV30 (VS-IVS01 `iv30`) and the VS-P01 close.
  Graph parents VS-O02, VS-O06, VS-IVS01, VS-P01, DLM-IV30 (`vyreon-graph/src/lib.rs:175`).
- **Qualifiers and observations:** none.
- **Undefined on the day:** SMILE_SLOPE_NOT_A_PROBABILITY when the computed slope lies outside [0, 1], its value in the
  detail (D-652 E54.27, D-739; `lib.rs:2160-2163`); NO_30_DAY_SMILE when no 30-day slice pair exists, when total
  variance w ≤ 0, when the dividend PV is at least spot, or when the result is non-finite
  (`h3-iv-surface/src/lib.rs:326-356`). None of these go through `domain`.
- **Absent:** `one_sd_low` and `one_sd_high` DEPENDENCY_WITHHELD (detail IV30) when IV30 is absent (`lib.rs:2177-2181`);
  the four probabilities do not read IV30 (D-652 E54.27). Whole-record containment.
- **Not applicable:** none.
- **Retired here:** D-652 E54.27: the probabilities no longer withhold with IV30; a slope outside [0, 1] is named by its
  arithmetic, not NO_30_DAY_SMILE.
- **Remaining withholdings without a ground:** none.
- **State:** BUILT, NOT VERIFIED ON A REAL DAY. Since eng-rel2: D-652 E54.27 (`@2.3.0`; untested until a real day), D-739
  (settled: the slope stays in the detail; no real case known).
- **Disagreements:** D-739 says SMILE_SLOPE_NOT_A_PROBABILITY's coverage column is the engine's (engine-limited); core
  counts it UNDEFINED ON THE DAY (`core-db/src/coverage.rs:157`, C-171; the census row says "engine-limited for
  coverage"). See section 7.

### DLM-GAMMA-EXPOSURE: dollar gamma and walls from M0-GAMMA
- **Method:** `DLM-GAMMA-EXPOSURE@2.5.0` (`vyreon-cli/src/derive/local.rs:555`; `derive_day` in `vyreon-cli/src/derive/mod.rs`).
  Layer: day-local. Reader: Other, no private roles.
- **Measures:** M0-GAMMA's central group gives W = Σ OI·|Γ| at S* and each native cell's share; the dollar scale is
  W·100·S*²·0.01, in USD per 1% move. The record gives the total, call and put exposure and the conventional net
  (call − put)·scale; the call and put walls (the strikes with the largest OI×gamma weight for that right, summed
  across every listed expiry, the lower strike winning a tie) and their distances from S*; `spot` (S*), `close` (P01's),
  `call_share` and `positive_gamma_cells` (`h5-derived/src/lib.rs:780-860`; `h5-derived/src/gamma.rs`). M0-GAMMA's
  membership now holds contracts measured on their own quotes only (D-750, D-800: a one-sided offer at its held σ,
  `held_gamma`); its value moves with them.
- **Standard:** dollar gamma per 1% move is a market convention (from memory). The dealer net convention is stated.
  Vyreon's own (D-050, D-086, D-096); wall distances from S* (D-582, D-106 2.11).
- **Inputs:** the M0-GAMMA export (central group), the surface file's S*, and the VS-P01 close. Graph parents M0-GAMMA,
  VS-IVS01, VS-P01 (`vyreon-graph/src/lib.rs:162`).
- **Qualifiers and observations:** OBSERVATION `cell_share_sum`, the cells' shares summed (D-652 E54.29;
  `lib.rs:824`, `:847`). No qualifier (M0-GAMMA's THIN_INPUT and ADJUSTMENT_IN_WINDOW, D-675, are not carried here).
- **Undefined on the day:** NO_POSITIVE_GAMMA_CELLS for a wall (and its distance) with no cell of that right
  (`lib.rs:802-812`); M0-GAMMA's ZERO_DENOMINATOR (a zero total weight) arrives as DEPENDENCY_WITHHELD with that detail,
  `positive_gamma_cells` 0 (`lib.rs:829-848`); ZERO_SPOT through `science::quotient`'s exact test, unreachable because
  S* > 0 is checked (`lib.rs:786`).
- **Absent:** DEPENDENCY_WITHHELD with M0-GAMMA's reason, or SPOT_WITHHELD (`lib.rs:784-786`, `:829-848`); withheld whole
  when the surface is withheld (`local.rs:547-548`); ENGINE_FAULT when the M0-GAMMA export fails to read
  (`local.rs:550-551`).
- **Not applicable:** none.
- **Retired here:** D-652 E54.29: the readback that the shares sum to 1 (1e-9), whose error withheld every record of the
  object, is now the `cell_share_sum` observation.
- **Remaining withholdings without a ground:** none.
- **State:** BUILT, NOT VERIFIED ON A REAL DAY. Since eng-rel2: D-652 E54.29 (`@2.5.0`; untested until a real day),
  D-800 (rides `@2.5.0`: reads M0-GAMMA's central group). No real supported day is frozen (D-582).
- **Disagreements:** none.

### DLM-TECHNICAL: standard daily-bar indicators
- **Method:** `DLM-TECHNICAL@1.17.0` (`h5-derived/src/technical.rs:339`). Layer: day-local. Reader: Other, no private
  roles. Only `gap` is excluded from DLM-UNUSUALNESS scoring by name (`unusual.rs:72`); level units are unscored.
- **Measures:** On split- and dividend-back-adjusted daily bars (CRSP-style, `ta.rs:44-106`) ending at T:
  - RSI(14), Wilder, with its 252-session percentile (ties half, from one prior value, its count
    `rsi_14.percentile_252.reference_count` beside it) and its condition;
  - SMA 20/50/100/200, EMA 12/26, distances, the SMA 50/200 state and last cross;
  - MACD(12,26,9), Bollinger(20,2, population σ), slow Stochastic(14,3,3), CCI(20), Wilder ADX/±DI(14), ATR(14) and
    ATR%, ROC(10);
  - OBV, CMF(20), MFI(14), VPT, VWMA(20) and volume oscillator(5,20), all over the bars after the last unreported
    volume (D-080);
  - inside, outside and NR7 bars and the gap (exact prices);
  - RSI-condition and 200-day-side streaks;
  - Parabolic SAR (TA-Lib's TA_SAR 0.02/0.2, D-582), Williams %R(14), Ichimoku(9,26,52, displaced 26), Stochastic
    RSI(14,14,3,3), Keltner (EMA20 ± 2·ATR10), Donchian(20), and a 50-close regression channel (±2 residual σ);
  - `recent_adjustments` (D-169).

  Sources: `technical.rs:686-858`, `ta.rs:184-760`.
- **Standard:** the indicators' published definitions: Wilder 1978 (RSI, ATR, ADX, SAR); Appel (MACD); Bollinger;
  Lane (Stochastic); Lambert (CCI); Chaikin; Hosoda (Ichimoku). All from memory, not re-read. Warm-up lookbacks follow
  the TA-Lib convention; checked against TA-Lib 0.8.2 and NumPy on UUP's real bars (D-645).
- **Inputs:** the archived daily bars of the asset (Intrinio EOD prices with dividend and split fields), ending at T
  on P01's published raw close within 1e-9 relative, otherwise ENGINE_FAULT (`local.rs:492-502`). A bar is unusable,
  and the history restarts after it, only when a price is not a positive number (D-792; `archive.rs:458-460`). Graph
  parent VS-P01 (`vyreon-graph/src/lib.rs:179`).
- **Qualifiers and observations:** BELOW_75_COMPLETE on `rsi_14.percentile_252` under 189 of 252 prior RSI values
  (`technical.rs:706-709`, `science.rs` `qualifiers`). BREAK_IN_SERIES on every supported numeric non-OBSERVATION role
  on the session where the bar history restarts (D-577 4.9.5; `technical.rs:504-509`, `local.rs:525-527`).
  AS_CAPTURED on every supported numeric reading whose own window (`bars_read`: an n-session change n + 1 bars, a
  recursive smoothing by its named period, a reading over every bar when unlisted) holds the youngest unordered bar
  (D-820, D-854; `technical.rs:513-529`, `:562-617`, `local.rs:528-529`).
- **Undefined on the day:** a reading whose window is there but whose quotient is 0/0 states ZERO_DENOMINATOR (D-645;
  `technical.rs:728`): RSI with no change, Bollinger's flat window, the Stochastic's and Williams' flat range, CCI's
  zero deviation, Stochastic RSI's flat window, MFI with no flow, CMF, VWMA and the volume oscillator with no volume.
  These are exact tests in `ta.rs`, not through `domain`. A computed value that is not finite reaches `number`:
  NUMERICAL_DOMAIN (D-851; `technical.rs:178-180`).
- **Absent:** INSUFFICIENT_PRICE_HISTORY for an indicator's lookback not filled (for example, SMA200 needs 200 bars):
  the definition's window (census GROUND-UNDEFINED). VOLUME_UNREPORTED where the volume window starts after an unreported
  volume (`technical.rs:779-781`). ENGINE_FAULT for an unreadable or inconsistent bar archive, and for a history cut by
  an unreadable capture (`technical.rs:479-500`, `:619-684`). Containment on a withheld spot.
- **Not applicable:** none.
- **Retired here:** D-572 (the RSI percentile's 75% floor). D-645 E36: 0/0 cases no longer labelled a short history.
  D-792: an unordered bar no longer restarts the history.
- **Remaining withholdings without a ground:** none beyond the definition lookbacks. The regression channel's
  undefined fit (`ta.rs:713`) and the SMA/EMA family state the window's reason only (no 0/0 there).
- **State:** BUILT, NOT VERIFIED ON A REAL DAY. Since eng-rel2: D-645 (`@1.16.0`; E36 untested: no real flat window),
  D-820 (`@1.17.0`), D-851 (NUMERICAL_DOMAIN, rides), D-854 (AS_CAPTURED by each reading's window, rides). The AS_CAPTURED
  and restart paths are untested until a real day (no unordered bar, no restart in the store).
- **Disagreements:** none.

### DLM-PRICE-LEVELS: pivots, Fibonacci retracements, 52-week range
- **Method:** `DLM-PRICE-LEVELS@1.4.0` (`h5-derived/src/technical.rs:356`). Layer: day-local. Reader: Other, no private
  roles.
- **Measures:**
  - Classic floor-trader pivots (P, R1-R3, S1-S3) for the next session, from T's adjusted bar (`ta.rs:354-360`).
  - Fibonacci retracements (23.6, 38.2, 50, 61.8, 78.6%) between the highest high and lowest low of the last 63 and 252
    bars, or of every bar the series has when it has fewer (from one), with the swing direction and the count
    `fibonacci_63.sessions`, `fibonacci_252.sessions` (D-642). A tied high is taken at its last occurrence and a tied
    low at its first, so a tie reads in the direction of a rally (D-793; `ta.rs:370-376`).
  - The 52-week high and low over a year, T's session and the 252 before it (253 bars, `YEAR_SESSIONS`, D-644), or every
    bar the series has; the distance from the high, the position in the range, and `week_52_sessions`.

  Sources: `technical.rs:860-911`.
- **Standard:** charting conventions, with no published standard (the definition says so). The tie rule is Vyreon's
  (D-793).
- **Inputs:** the archived daily bars (as for DLM-TECHNICAL). Graph parent VS-P01 (`vyreon-graph/src/lib.rs:180`).
- **Qualifiers and observations:** BELOW_75_COMPLETE on the Fibonacci and 52-week readings under 75% of their window
  (D-642; `technical.rs:870`, `:893`); BREAK_IN_SERIES on a restart session; AS_CAPTURED by each reading's window (pivots
  1 bar, Fibonacci its window, 52-week a year; D-820, D-854; `technical.rs:592-597`).
- **Undefined on the day:** `position_in_52_week_range` with high = low is ZERO_DENOMINATOR (D-645; `technical.rs:898-904`).
- **Absent:** INSUFFICIENT_PRICE_HISTORY on every reading when there is no bar (`technical.rs:881-888`, `:899`);
  ENGINE_FAULT as for DLM-TECHNICAL.
- **Not applicable:** none.
- **Retired here:** D-642: the 63- and 252-bar minimums. D-645: the flat year's position no longer a short history.
- **Remaining withholdings without a ground:** none.
- **State:** BUILT, NOT VERIFIED ON A REAL DAY. Since eng-rel2: D-642 and D-644 (`@1.3.0`; COIN 2026-11-03 52-week high
  342.80 → 361.40), D-645, D-820 (`@1.4.0`), D-854 (rides), D-793 (recorded; the tie rule kept, the owner's call if he
  wants the symmetric reading).
- **Disagreements:** none.

### DLM-CANDLESTICK: candlestick patterns on today's bar
- **Method:** `DLM-CANDLESTICK@1.6.0` (`h5-derived/src/technical.rs:352`). Layer: day-local. Reader: Other, no private
  roles.
- **Measures:** `patterns_today` lists the patterns (or NONE) and `pattern_count` counts them. Every limit compares
  exact prices (integer millionths times the bar's adjustment factor, `ta.rs:107-183`).
  - Doji: body ≤ 10% of range. Marubozu: body ≥ 95%.
  - Hammer and hanging man; shooting star and inverted hammer: a nonzero body ≤ 30% of range, a shadow ≥ 2× the body,
    and the opposite shadow ≤ 10% of range.
  - Engulfing and harami (harami's first bar long: body ≥ 50%).
  - Morning and evening star: a long first bar, a star with body ≤ 30%, and a close beyond the first bar's midpoint.
  - Three white soldiers and three black crows: three long bars, closes and opens each beyond the previous.
  - Trend context is the 5-session close change ending at the bar before today (for stars, at the first bar).
  - A zero-range bar evaluates to NONE.

  Sources: `ta.rs:388-456`, `technical.rs:913-925`.
- **Standard:** none established. The rules are Vyreon's (D-501). TA-Lib's CDL functions compare against averages of
  earlier candles, another family (D-582's settlement).
- **Inputs:** the archived daily bars. Graph parent VS-P01 (`vyreon-graph/src/lib.rs:181`).
- **Qualifiers and observations:** BREAK_IN_SERIES on `pattern_count` on a restart session; AS_CAPTURED on
  `pattern_count` when an unordered bar lies in its 8 bars (D-820, D-854; `technical.rs:599-600`).
- **Undefined on the day:** none in the code.
- **Absent:** INSUFFICIENT_PRICE_HISTORY on both roles under 8 bars (D-642; `ta.rs:381`, `technical.rs:916-919`);
  ENGINE_FAULT as for DLM-TECHNICAL.
- **Not applicable:** none.
- **Retired here:** D-642 E50e: the minimum moved from 9 bars to 8, the rules' arithmetic minimum (the stars' trend reads
  bar n−8).
- **Remaining withholdings without a ground:** none. Under 8 bars "no pattern" cannot be stated over the three-bar
  rules, so the whole list is absent (its single-bar rules included).
- **State:** BUILT, NOT VERIFIED ON A REAL DAY. Since eng-rel2: D-642 (`@1.5.0`), D-820 (`@1.6.0`), D-854 (rides).
- **Disagreements:** none.

### DLM-RELATIVE-PERFORMANCE: returns against SPY
- **Method:** `DLM-RELATIVE-PERFORMANCE@1.4.0` (`h5-derived/src/technical.rs:1041`). Layer: day-local. Reader: Other, no
  private roles.
- **Measures:** Simple price returns over 21, 63, 126 and 252 sessions on adjusted closes (not total return); SPY's
  return over the same two dated sessions; and the difference (`technical.rs:1010-1043`). The 252-session return is
  D-644's year.
- **Standard:** a simple price return on CRSP-style back-adjusted closes (D-063; from memory).
- **Inputs:** the asset's and SPY's archived daily bars; SPY is read only when its archive ends at T on SPY's
  published close (`local.rs:339-345`). Graph parent VS-P01 (`vyreon-graph/src/lib.rs:184`). The receipt states the
  benchmark bars (D-420).
- **Qualifiers and observations:** BREAK_IN_SERIES on a restart session; AS_CAPTURED by each reading's window (k + 1
  bars; D-820, D-854; `technical.rs:603`).
- **Undefined on the day:** an earlier close ≤ 0 is withheld INSUFFICIENT_PRICE_HISTORY (`technical.rs:1012`, `:1029`),
  unreachable on real prices (the bars are positive).
- **Absent:** INSUFFICIENT_PRICE_HISTORY under k + 1 bars; `spy_return_*` BENCHMARK_UNAVAILABLE with no SPY bars or no
  SPY close on either dated session, and `excess_vs_spy_*` takes the absent operand's reason (D-851;
  `technical.rs:1018-1038`); a SPY history fault gives DEPENDENCY_WITHHELD with the ENGINE_FAULT detail
  (`technical.rs:619-684`).
- **Not applicable:** none.
- **Retired here:** D-851: an absent benchmark no longer labelled a short history.
- **Remaining withholdings without a ground:** none.
- **State:** BUILT, NOT VERIFIED ON A REAL DAY. Since eng-rel2: D-820 (`@1.4.0`), D-851, D-854 (ride; untested until a
  real day: no SPY gap inside a window).
- **Disagreements:** none.

### DLM-DRAWDOWN: one-year drawdown and downside figures
- **Method:** `DLM-DRAWDOWN@2.3.0` (`h5-derived/src/technical.rs:1091`). Layer: day-local. Reader: Other, no private
  roles.
- **Measures:** Over the last 253 adjusted closes (252 simple daily returns, D-644's year, `DRAWDOWN_CLOSES`), or every
  close the series has when it has fewer, each reading from its arithmetic minimum: `current_drawdown` (close / window
  high − 1), `max_drawdown_1y`, `sessions_since_1y_high` and `at_1y_high` from one close; `downside_deviation_1y`,
  √(252·mean(min(r,0)²)) over every return of the window, from one return; the worst 1-, 5- and 21-session returns from k
  returns; `closes_1y` beside them (`technical.rs:1044-1093`).
- **Standard:** the downside deviation is the order-2 lower partial moment with a zero target (Sortino and Price, from
  memory, as D-582 states). Maximum drawdown is the standard peak-to-trough definition (from memory).
- **Inputs:** the archived daily bars. Graph parent VS-P01 (`vyreon-graph/src/lib.rs:154`).
- **Qualifiers and observations:** BELOW_75_COMPLETE on every published reading under 190 closes (`technical.rs:1051`);
  BREAK_IN_SERIES on a restart session; AS_CAPTURED on every reading whose year of closes holds an unordered bar (D-820,
  D-854; `technical.rs:612`).
- **Undefined on the day:** none in the code.
- **Absent:** INSUFFICIENT_PRICE_HISTORY on every role when there are no bars, and on `worst_k` with k or fewer returns
  (`technical.rs:1052`, `:1072-1085`); ENGINE_FAULT as for DLM-TECHNICAL.
- **Not applicable:** none.
- **Retired here:** D-582 (rows 4 and 15): the whole record's withholding under 252 sessions.
- **Remaining withholdings without a ground:** none.
- **State:** BUILT, NOT VERIFIED ON A REAL DAY. Since eng-rel2: D-820 marked T's own session under the published `@2.2.0`
  without a bump; D-854 (`@2.3.0`, naming both; untested until a real day: no unordered bar in the store).
- **Disagreements:** none.

### DLM-VWAP: session VWAPs from the consolidated tape
- **Method:** `DLM-VWAP@3.5.0` (`h5-derived/src/technical.rs:1114`). Layer: day-local. Reader: Other, no private roles.
- **Measures:** Two regular-hours session VWAPs, closing auction included, computed on the bins present:
  - `session_vwap_all_eligible`: every volume-eligible execution except Form T;
  - `session_vwap_price_setting`: only executions that set the consolidated last under the SIP sale-condition tables.

  Also given: close-vs-VWAP for each, their share counts, `venue_volume_share` (regular-hours consolidated volume over the
  official daily volume) and `source` (the consolidated tape, the trades API, or the trades API on n of the bins
  present; D-706). On a live session whose capture carries the `H3-TRADES-API-BINS@2` record, each present bin's VWAP
  sums and volume are the record's (the trades API's prints, the replay's own last-sale rule), else the tape's (D-624;
  `vyreon-cli/src/derive/archive.rs:335-368`). Prices are not adjusted (`technical.rs:55-135`).
- **Standard:** VWAP is Σp·q/Σq (standard). Price-setting eligibility follows the CTA/UTP SIP sale-condition tables
  (from memory).
- **Inputs:** T's Intrinio replay capture (consolidated), on a live session the trades API record kept with it, and T's
  official daily bar (volume, close). Graph parents VS-P01, D111-TEMP01 (`vyreon-graph/src/lib.rs:186`).
- **Qualifiers and observations:** with a bin absent, the VWAPs and close-vs-VWAP values carry PARTIAL_SAMPLE, and the
  share counts and volume share carry LOWER_BOUND; each also BELOW_75_COMPLETE under 75% of the scheduled bins
  (`technical.rs:62-75`). OBSERVATION: `day_volume_tape_counted`, `day_volume_official`,
  `day_volume_tape_to_official_ratio` and `bins_present` (`technical.rs:104-125`; D-569, D-570, D-574). No
  BREAK_IN_SERIES or AS_CAPTURED (it reads T's tape, `technical.rs:536-538`).
- **Undefined on the day:** `venue_volume_share` over a delivered daily volume of 0 is ZERO_DENOMINATOR (D-851;
  `technical.rs:88-97`); `day_volume_tape_to_official_ratio` with an official volume of 0 is ZERO_DENOMINATOR, a
  conditional role (`technical.rs:110-114`). Bins present but zero eligible shares are EMPTY_INTRADAY_CAPTURE
  (`technical.rs:77`). Exact tests, none through `domain`.
- **Absent:** NO_INTRADAY_CAPTURE (no capture; only the two VWAP roles are emitted, `technical.rs:129-132`). With no bin
  present, the first absent bin's reason (a late start, a truncation, a silent minute, a capture withheld whole;
  `archive.rs:320-324`). VOLUME_UNREPORTED. An official volume the machine failed to restate is ENGINE_FAULT on that
  observation only (`archive.rs:315-317`). A tape whose capture failed is ENGINE_FAULT (`local.rs:504-514`, `technical.rs:479-500`).
- **Not applicable:** none.
- **Retired here:** D-569 (the 2% day-volume gate), D-574 (gate 2, the per-bin skipped-share gate, the tape OHLC read).
  MULTI_TAPE: no path emits it since D-625 (a security on two tapes is read on both; census NOT-A-REASON).
- **Remaining withholdings without a ground:** none.
- **State:** BUILT, NOT VERIFIED ON A REAL DAY. Since eng-rel2: D-586 T1 (a bin holding messages is present; rides
  `@3.4.0`), D-624 (the trades API on a live session; proven when a nightly live day publishes from a capture carrying the
  record; `load_vwap` over such an archive untested), D-706 (the `source` text; untested until a real live day), D-851
  (`@3.5.0`; untested: no zero daily volume with a capture).
- **Disagreements:** none.

### DLM-BETA: beta and correlation against SPY
- **Method:** `DLM-BETA@2.4.0` (`h5-derived/src/technical.rs:342`). Layer: day-local. Reader: Other, no private roles.
- **Measures:** Daily log returns on adjusted closes against SPY.
  - `beta_63` (cov/var of SPY, population moments) and `correlation_63` on the joint returns present in the 63 return
    sessions ending at T (a joint return needs both closes on the session and the one before it); `returns_63` the count
    (`technical.rs:226-240`, `:938-953`).
  - `correlation_250`: FIELD-DEP01's SPY-pair Pearson correlation (D-087), named by its length (D-757; was
    `correlation_1y`).
  - `beta_250`: cov(asset, SPY)/var(SPY) over the pair's sessions, from two (D-791; was the correlation × σ ratio);
    `returns_250` the pair's session count (`technical.rs:955-1009`).
- **Standard:** beta = cov/var is the standard OLS beta (from memory). The 250-session correlation is Vyreon's choice of
  source (D-087); the window is not D-644's year and is named by its length (D-757).
- **Inputs:** the asset's and SPY's archived daily bars, and FIELD-DEP01's SPY pairs (coordinates and common masks,
  `vyreon-cli/src/derive/mod.rs:1081-1182`). Graph parents VS-P01, FIELD-DEP01 (`vyreon-graph/src/lib.rs:183`).
- **Qualifiers and observations:** BELOW_75_COMPLETE on the 63 pair under 48 of 63 returns, and on the 250 pair under 188
  of 250 sessions (`technical.rs:950-952`, `:993-997`); BREAK_IN_SERIES on a restart session; AS_CAPTURED by each
  reading's window (64 or 251 bars; D-820, D-854; `technical.rs:604-608`).
- **Undefined on the day:** ZERO_BENCHMARK_VARIANCE when SPY's returns do not vary (`technical.rs:237`, `:988`);
  DEGENERATE_INPUT on a correlation when the asset's returns do not vary (`:239`, `:990`), while `beta_250` is then 0
  (D-791); INSUFFICIENT_PRICE_HISTORY under 2 joint returns (`:229`); INSUFFICIENT_COMMON_SUPPORT for the pair under 2
  sessions (`:982`). Exact tests, none through `domain`.
- **Absent:** BENCHMARK_UNAVAILABLE (no SPY bars, `technical.rs:1001-1008`); FIELD_DEPENDENCE_ABSENT (no FIELD-DEP01
  pair); FIELD-DEP01's own reason on `correlation_250` (its pair withheld); RETURNS_DIFFER_FROM_FIELD_SUPPORT (the asset's
  return missing on a pair session, `:979-980`); ENGINE_FAULT or DEPENDENCY_WITHHELD for a cut or faulted history
  (`technical.rs:619-684`).
- **Not applicable:** none.
- **Retired here:** D-577 4.9.6 (the exactly-64-joint-closes rule); D-572 (FIELD-DEP01's 188-session floor). D-791: an
  asset without variance no longer withholds the 250 beta.
- **Remaining withholdings without a ground:** none.
- **State:** BUILT, NOT VERIFIED ON A REAL DAY. Since eng-rel2: D-757 (roles renamed `*_250`, `@2.2.0`; no value moves),
  D-791 (`@2.3.0`; the formula's equality tested on UUP 2025-12-10, the constant-asset case untested until a real day),
  D-820 (`@2.4.0`), D-854 (rides). The reference suite's role ids are still `_1y` (D-791, proposed line).
- **Disagreements:** the published `definition` text still says "beta is that correlation times the ratio of the two
  return volatilities" (`technical.rs:1124`), the pre-D-791 formula; the code computes cov/var(SPY)
  (`technical.rs:984-989`). Equal where both are defined (D-740 float noise); on an asset without variance the text
  implies no beta where the code publishes 0. PROVEN (section 7).

### DLM-EVENT-WINDOW: next expected earnings date and the straddle-priced move to it
- **Method:** `DLM-EVENT-WINDOW@2.7.0` (`h5-derived/src/lib.rs:1409`). Layer: day-local. Reader: Other, no private roles.
  It covers the 17 companies.
- **Measures:**
  - The provider's next expected earnings date on or after T, and `announcement_status`: RELEASED when an
    earnings-flagged 8-K or 6-K known by T's close confirms the forecast already happened (the earliest flagged filing
    accepted from 7 days before to 3 days after the expected date; D-073, `lib.rs:2498-2516`), with
    `released_accepted_at` (OBSERVATION) beside it and no move priced; else UPCOMING (D-652 E54.31; `lib.rs:1307-1318`).
  - For UPCOMING: its timing (BETWEEN_SESSIONS, DURING_SESSION or TIME_UNKNOWN; a date-only date that is no session is
    BETWEEN_SESSIONS, reacting in the next session, D-652 E54.31; `lib.rs:2540-2560`), the first reaction session,
    `calendar_days_until` and `sessions_until_reaction` (`lib.rs:1319-1347`).
  - The first listed expiry on or after the first reaction session, and the same straddle leg as DLM-EXPECTED-MOVE at
    that expiry: cost, move, half-spread, source, `event_expiry_interpolated` (how it was read, D-652 E51b), band, and
    the surface, fit-condition (D-752) and nearest-strike observations (`lib.rs:1349-1385`).
- **Standard:** Vyreon's own convention (D-073, D-305, D-577 4.0.8, D-652). Calendar days to the date and the reaction in
  sessions (D-110 3). The straddle standards are as for DLM-EXPECTED-MOVE.
- **Inputs:** T's CDD-EVENTS01 body: expected date, expected instant, forecast capture time, and the release instants of
  the issuer's regime (the 8-K for a domestic filer, the 6-K for a 20-F filer) with their history arrays; a date-only
  release cell is no instant and is not read (`local.rs:156-215`; D-852). The chain, the VS-P01 close and the surface
  file. Graph parents VS-O02, VS-O06, VS-IVS01, VS-P01, CDD-EVENTS01, DLM-IV30 (`vyreon-graph/src/lib.rs:187`).
- **Qualifiers and observations:** UPPER_BOUND or LOWER_BOUND on the event straddle cost and move, as in
  DLM-EXPECTED-MOVE. OBSERVATION: `released_accepted_at`, `event_expiry_surface_straddle_cost`,
  `event_expiry_surface_straddle_fit_condition`, `event_expiry_nearest_strike_distance`. A CDD-EVENTS01 instant published
  as a bound (LOWER_BOUND) is not read as an instant (D-578 U14; `local.rs:180-182`).
- **Undefined on the day:** ZERO_STRADDLE_COST, as in DLM-EXPECTED-MOVE. RELEASE_TIME_UNKNOWN on
  `first_reaction_session`, `sessions_until_reaction`, and on the event move when the two sides of the close give
  different first expiries (`lib.rs:1337-1353`): the side of the close is not established (an unknown input).
- **Absent:** `earnings_date` MISSING_REQUIRED_INPUT, detail NO_FORECAST_ROW_ON_OR_AFTER_T, when no forecast row is on or
  after T (D-578 U13; `lib.rs:1392`); DEPENDENCY_WITHHELD with CDD-EVENTS01's cause when the date could not be established
  (`lib.rs:1390`, `:2481-2495`); NO_EXPIRY_AFTER_EVENT (`lib.rs:1354`) and NO_QUOTED_STRADDLE_NEAR_SPOT; MISSING_REQUIRED_INPUT
  on `earnings_date_forecast_captured_at` (`lib.rs:1398-1400`). A chain cause withholds the `event_expiry*` roles; a spot
  cause the straddle's roles (`EVENT_PRICED`); a surface cause only the roles that read the surface (D-652 E51b;
  `lib.rs:1416-1458`, `local.rs:455-468`). An unreadable CDD-EVENTS01 body withholds that company's event records
  ENGINE_FAULT (D-588; `local.rs:470-473`).
- **Not applicable:** `event_expiry_nearest_strike_distance` (NOT_READ_AT_THE_NEAREST_STRIKE) and the fit-condition
  observation where the surface prices no straddle: conditional observations derived from the day's own data.
- **Retired here:** D-578 U2 (WIDE_STRADDLE_QUOTE, QUOTED_STRADDLE_OUTSIDE_QUOTE_BAND, the surface substitute, the 2% cut);
  D-578 U13 (NO_UPCOMING_EARNINGS_DATE); D-577 4.0.8 (TIME_UNKNOWN_ASSUMED_AFTER_CLOSE). D-652 E54.31: a confirmed
  forecast and a non-session date are no longer MISSING_REQUIRED_INPUT. D-752: the surface straddle's fit conditions no
  longer withhold.
- **Remaining withholdings without a ground:** none.
- **State:** BUILT, NOT VERIFIED ON A REAL DAY. Since eng-rel2: D-652 E54.31 and E51b (`@2.7.0`; untested until a real
  day), D-752 (rides). The reference suite expects UPCOMING where the engine states RELEASED (D-787 (1), proposed line).
- **Disagreements:** none against a decision. The worker path's release ledger is T's CDD-EVENTS01 body alone (its
  history arrays included, `local.rs:200-207`); D-852 describes the engine's database path adding earlier published
  days' instants (section 7, HYPOTHESIS that they can differ).

## 6. Derived, history layer (12)

Every location is on eng-rel4 (50584094); paths are relative to `crates/`. `vyreon-sensors/src/lib.rs:258-287` has 30
derived rows, `DAY_LOCAL` (`:21-26`) names 18, and the 12 left are these. DLM-IV30 and DLM-IV-TERM are history-layer
sensors: not in `DAY_LOCAL`, computed by the ordered pass with the IV group (`vyreon-cli/src/derive/ordered.rs:290-320`),
and DLM-IV-TERM reads its own 5-session history (`vyreon-graph/src/lib.rs:177`). DLM-IV30 reads no history of its own,
but DLM-IV-CONTEXT and DLM-IV-CRUSH read its published history, so it is computed in the same pass.

Shared facts (stated once here, each cited in the entries):
- All 12 rows have `Reader::Other` and no private roles (`vyreon-sensors/src/lib.rs:258-287`). They are projected by role
  visibility: EXPORT (reader), SUPPORT, PERSIST (record arrays, never served), OBSERVATION, and EXPORT_QUALIFICATION.
- All 12 are built by the ordered pass (`vyreon-cli/src/derive/ordered.rs:200-445`) from the database alone, in one
  read-only snapshot (`:45`), with `HISTORY_DERIVED_PROFILE`; `derive_day` (`vyreon-cli/src/derive/mod.rs:1242`) states the
  same labels.
- **An error in one record withholds that record only (D-649).** The pass knows which record (or the IV group) was being
  computed (`building`, `ordered.rs:200-216`, `:262-266`); that record alone is rebuilt over T's parents with no
  established basis and withheld `ENGINE_FAULT` naming the error; the object's other records publish. An error outside any
  one record, or a failed rebuild, falls back to the whole object (`ordered.rs:436-443`); the faults file names the
  records. Untested until a real day (no real fault of one record is frozen).
- **Every NUMBER role goes through `number` (`h5-derived/src/lib.rs:275-288`).** A non-finite value becomes WITHHELD
  `NUMERICAL_DOMAIN` with detail `NON_FINITE_RESULT:<role>` (via `h1_numerics::domain::publish`), and −0 is written as +0.
  Several science functions also run their own `is_finite` tests first and withhold `NUMERICAL_DOMAIN` with no detail
  (`h5-derived/src/science.rs:53-57`, `:300-304`, `:335`, `:428`, `:444-448`).
- **Malformed qualifier lists fault the slot.** `checked_qualifiers` (`h5-derived/src/lib.rs:1920`, called at
  `ordered.rs:243`) makes a record with a malformed list that slot's `ENGINE_FAULT`.
- **Computed readings carry their operands' qualifiers (D-853 X108).** A copy carries its parent's (`copy`, D-584 (2));
  a difference or quotient of two operands carries both (`combined`, `lib.rs:487-505`): a bound of the subtracted or
  dividing operand turns, and bounds of both directions together state none.
- **D-273 version split.** A history session whose lineage carries another science or method label is `OtherMethod`. A
  statistic undefined on today's version but defined with the other version's sessions is withheld
  `HISTORY_OF_ANOTHER_METHOD_VERSION` (`h5-derived/src/versions.rs`, `science.rs:173-176`, `:284-287`,
  `unusual.rs:487-501`). Census class: other instrument. Untested until a real day (D-738: no history in the phase-1
  build crosses a method version).
- **Level percentile (DLM-LEVEL-HISTORY@4.0.0, `science.rs:154-202`).**
  - The value is (below + ½·equal)/n over the eligible priors of the W = 126 or 252 sessions before T
    (`h5-derived/src/lib.rs:50`).
  - Ties are judged at a relative 1e-12 (`h1_numerics::tied`).
  - The minimum is 1 eligible prior (`science.rs:124`). With none the reason is `INSUFFICIENT_LEVEL_HISTORY` (`:160`).
  - Members are the window less its BEFORE_SERIES positions (`:172`). BELOW_75_COMPLETE goes on a supported value when
    n < ceil(0.75·members) (`:133-140`).
  - `coverage` is COMPLETE or PARTIAL. `flat_reference` is recorded as text (`:196-198`) and decides nothing.
- **The BEFORE_SERIES positions:**
  - a session before the store's first published day;
  - a published session before the object's first listed one (`unlisted`, `h5-derived/src/lib.rs:176`; a later
    unlisted session is `NOT_LISTED`);
  - for option readings, a session before the option series (`before_option_series`, `:194`);
  - for contract counts, a session before the last contract-basis restart not crossed by a whole split
    (`volume_position`, `:683`).
- **No gap limit:** a run of missing sessions withholds nothing; the count is published beside every history statistic
  (D-734, settled; DECISIONS only).
- **The 75% boundary's standard:** 40 CFR Part 50 Appendix K §2.3(a) and Appendix T §3.1(b), as D-572 cites them
  ("cited from D-404's reading, not re-read").

### DLM-PCR-OI: put/call ratio of reported open interest, with its own-history percentiles
- **Method:** `DLM-PCR-OI@1.0.0+DLM-LEVEL-HISTORY@4.0.0` (`vyreon-cli/src/derive/ordered.rs:270`). Layer: history. Reader:
  Reader::Other, no private roles.
- **Measures:**
  - `ratio` is VS-O02's put share ÷ call share: the put/call ratio of reported open interest, dimensionless
    (`h5-derived/src/lib.rs:159-175`, `science.rs:39-67`).
  - `level_percentile_126` and `level_percentile_252` place T's ratio among the ratios recomputed from the published VS-O02
    bodies of the prior 126 and 252 sessions (`lib.rs:373-412`). The history is the base parents', not DLM-PCR-OI's own
    publications.
  - The record also carries the put and call shares, VS-O02's eligible, missing, invalid and explicit-zero counts, and a
    `coverage_qualifiers` text (`:413-473`).
  - Open interest is a start-of-day count, so `economic_as_of` = T−1 (`:460-466`).
- **Standard:** the put/call ratio is a market convention (Cboe publishes put/call ratios; from memory, not re-read). The
  open-interest basis and the ties-half percentile (D-088) are Vyreon's own convention.
- **Inputs:** T's VS-O02. History: VS-O02 for 252 sessions (`vyreon-graph/src/lib.rs:155`).
- **Qualifiers and observations:**
  - BELOW_75_COMPLETE on each percentile (`lib.rs:378-380`). The put and call shares copy VS-O02's qualifiers (`copy`).
  - The `coverage_qualifiers` role (EXPORT_QUALIFICATION, text) says PARTIAL_REPORTED_SUBSET when missing_count or
    invalid_count > 0 (`:441-446`). This is a text code, not a D-570 qualifier.
  - No OBSERVATION role.
- **Undefined on the day:**
  - `ZERO_CALL_DENOMINATOR` from an exact-zero test of the call share; detail `ZERO_TOTAL_WEIGHT` when the parent states
    `ZERO_ELIGIBLE_OI_MASS` or `ZERO_DENOMINATOR` (`science.rs:35`, `:48-50`, `:59-62`). Not through `domain`.
  - `NUMERICAL_DOMAIN` from its own finite test (`:53-57`) and from `number`.
  - `INSUFFICIENT_LEVEL_HISTORY` when the window has no eligible prior (`science.rs:160`).
- **Absent:** `DEPENDENCY_WITHHELD`, with the parent's reason in `reason_detail` (`science.rs:59-66`, `:181-189`);
  `PARENT_COUNT_WITHHELD` for a withheld parent count; `coverage_qualifiers` withheld `DEPENDENCY_WITHHELD` when a parent
  count needed to decide it is unreadable (`lib.rs:469-472`); `ENGINE_FAULT` for the record (shared).
- **Not applicable:** none.
- **Retired here:** D-572 (the 75% floor as a withholding; sessions before the series are not members).
- **Remaining withholdings without a ground:** none.
- **State:** BUILT, NOT VERIFIED ON A REAL DAY; definition unchanged since eng-rel2 (label `@1.0.0`; the first build's).
  Its input VS-O02 moved with the overlay's fix-pass changes (D-612, D-619).
- **Disagreements:** none.

### DLM-PCR-VOLUME: put/call ratio of reported session volume, with its own-history percentiles
- **Method:** `DLM-PCR-VOLUME@1.2.0+DLM-LEVEL-HISTORY@4.0.0` (`ordered.rs:272`). Layer: history. Reader: Reader::Other, no
  private roles.
- **Measures:**
  - `ratio` is VS-O06's `reported_subset.put_share ÷ reported_subset.call_share`: the put/call ratio of the session's
    reported option volume (`h5-derived/src/lib.rs:159-175`).
  - `level_percentile_126` and `level_percentile_252` against the ratios recomputed from the prior sessions' VS-O06 bodies.
  - `volume_total` in contracts traded (EXPORT). VS-O06's delivered, reported, unreported, invalid and explicit-zero
    counts are SUPPORT roles (`:450-458`). `economic_as_of` = T.
- **Standard:** the volume put/call ratio is Cboe's published convention (from memory, not re-read). The percentiles are
  Vyreon's own convention (D-088, D-572).
- **Inputs:** T's VS-O06 (reported option volume). History: VS-O06 for 252 sessions (`vyreon-graph/src/lib.rs:156`).
- **Qualifiers and observations:**
  - THIN_INPUT on `ratio` and on each supported percentile when the session volume is below `PCR_MIN_CONTRACTS` = 100
    (`h5-derived/src/lib.rs:367-371`, `:380-382`, `:239-241`, `:2293`).
  - BELOW_75_COMPLETE on the percentiles.
  - `volume_total` carries VS-O06's LOWER_BOUND (a copy, D-584 (2); `lib.rs:452`); untested (no real LOWER_BOUND total
    frozen).
  - The `coverage_qualifiers` text may say LOW_VOLUME_UNDER_100_CONTRACTS, VOLUME_COVERAGE_CLASSIFICATION_UNRESOLVED
    (unreported_count > 0) or PARTIAL_REPORTED_SUBSET (invalid_count > 0) (`:453-456`).
  - A thin day stays in the history as an eligible position and is scored by DLM-UNUSUALNESS (D-578 U5, D-588 D1;
    `lib.rs:2253-2255`). vyreon-api ranks the split as measured and states `volume_total` beside every entry (D-850;
    DECISIONS only for the API, untested: vyreon-api is not deployed).
  - No OBSERVATION role.
- **Undefined on the day:** as DLM-PCR-OI (`ZERO_CALL_DENOMINATOR`, `NUMERICAL_DOMAIN`, `INSUFFICIENT_LEVEL_HISTORY`).
- **Absent:** `DEPENDENCY_WITHHELD`, `PARENT_COUNT_WITHHELD`, `ENGINE_FAULT`, as DLM-PCR-OI.
- **Not applicable:** none.
- **Retired here:** D-578 U5 (`LOW_VOLUME_UNDER_100_CONTRACTS` as a withholding, the exclusion of thin days from the
  history); D-588 D1 (D-073's exclusion of a thin day from the scored scope and the reader index); D-850 (the API's
  unranked thin split; census LOW_VOLUME_UNDER_100_CONTRACTS NOT-A-REASON); D-572 (the 75% floor).
- **Remaining withholdings without a ground:** none.
- **State:** BUILT, NOT VERIFIED ON A REAL DAY. Since eng-rel2: D-588 D1 (scoring; no label of its own moves), D-850 (the
  API; no engine label moves). Label `@1.2.0` (eng-rel3's).
- **Disagreements:** none.

### DLM-PCR-HISTORY: one-session change and 5/10/30-session means of the two put/call ratios
- **Method:** `DLM-PCR-HISTORY@1.5.0` (`ordered.rs:277`). Layer: history. Reader: Reader::Other, no private roles.
- **Measures:** for each basis (`volume`, then `oi`), from the ratios recomputed from VS-O06 and VS-O02 over the 30
  sessions ending at T (`h5-derived/src/lib.rs:512-557`):
  - `change_1` = r(T) − r(T−1);
  - `sma_5`, `sma_10`, `sma_30`: the simple means of the eligible ratios in the 5, 10 and 30 sessions ending at T, from
    one eligible position, needing T's own (`science.rs:231-257`, `:289-305`).

  Each mean states its eligible, expected and minimum counts, `temporal_support`, its window dates and a PERSIST list of
  the excluded sessions. Units: dimensionless.
- **Standard:** a simple moving average (a market convention; from memory). Its form here is Vyreon's own convention
  (D-572; D-110 4).
- **Inputs:** T's VS-O02 and VS-O06. History: the graph declares 252 sessions of each (`vyreon-graph/src/lib.rs:157`); the
  code reads 30 (`lib.rs:517`).
- **Qualifiers and observations:** BELOW_75_COMPLETE on each supported mean (`lib.rs:531`). Thin volume days are eligible.
  No OBSERVATION role.
- **Undefined on the day:** `NUMERICAL_DOMAIN` from own finite tests (`science.rs:444-448`, `:300-304`);
  `INSUFFICIENT_WINDOW_SUPPORT` when no position in the window is eligible (`:284-287`).
- **Absent:** `CURRENT_RATIO_WITHHELD` when T's ratio is not eligible (`science.rs:247`, `:456`; a ratio undefined on T
  surfaces here), its detail naming an engine-fault chain when there is one (`lib.rs:519-525`);
  `PREVIOUS_RATIO_UNAVAILABLE` when T−1 is not eligible (`science.rs:454-455`); `HISTORY_OF_ANOTHER_METHOD_VERSION`;
  `ENGINE_FAULT` (shared).
- **Not applicable:** none.
- **Retired here:** D-572 (the 4-of-5, 8-of-10, 23-of-30 floors became the label); D-578 U5 (thin days in the history).
- **Remaining withholdings without a ground:** none.
- **State:** BUILT, NOT VERIFIED ON A REAL DAY; definition unchanged since eng-rel2 (label `@1.5.0`).
- **Disagreements:** none.

### DLM-OI-CHANGE: one-session open-interest change, split into persistent, expired and newly listed expiries
- **Method:** `DLM-OI-CHANGE@2.5.0` (`ordered.rs:279`). Layer: history. Reader: Reader::Other, no private roles.
- **Measures:** in reported open interest, using VS-O04's native-expiry totals and VS-O02's reported total on T−1 and T
  (`h5-derived/src/lib.rs:575-655`, `science.rs:369-431`):
  - `raw_change_1` = total(T) − total(T−1);
  - `persistent_change_1` is the change over expiries on or after T that are listed on T−1;
  - `persistent_relative_change_1` = current/prior − 1 over those expiries;
  - `expired_oi_1` is T−1's open interest in expiries before T;
  - `new_listing_oi_1` is T's open interest in expiries absent on T−1.

  Supporting counts are SUPPORT roles. `economic_as_of` = T−1 and `prior_economic_as_of` = T−2 (start-of-day counts).
  After an adjustment whose ex-date is T−1, T−1's counts are compared as measured, times n after a whole n-for-1 split
  (D-646 E30; `lib.rs:612-615`).
- **Standard:** OCC open interest is a start-of-day count (market structure, from memory, as D-581 records). Only a whole
  split makes each contract n contracts; a strike reduction, a new root or a deliverable change leaves each contract one
  (OCC By-Laws Art. VI §11A, from memory, not re-read; D-646). The decomposition by expiry is Vyreon's own convention
  (D-077, D-170, D-575, D-581).
- **Inputs:** VS-O02 and VS-O04 on T and on T−1; each session's OCC-adjustment evidence from its published VS-O04/VS-OIJ01
  (`h5-derived/src/basis.rs`). Graph parents: O02, O04, OIJ01, each with 1 session of history
  (`vyreon-graph/src/lib.rs:160`).
- **Qualifiers and observations:**
  - ADJUSTMENT_IN_WINDOW on every supported change role when T−1 is an ex-date (D-646 E31b; supported values only,
    D-796 X80; `lib.rs:626-630`).
  - `raw_change_1` takes its bound from the totals' LOWER_BOUND by interval arithmetic: T's alone LOWER_BOUND, T−1's
    alone UPPER_BOUND, both PARTIAL_SAMPLE (`raw_bound`, `lib.rs:657-671`; D-584 (2)); untested (no real LOWER_BOUND
    total frozen).
  - OBSERVATION `contract_basis_evidence.t` and `.t_minus_1` (NONE, EX_DATE or UNKNOWN; `lib.rs:650-651`), and
    `expiry_total_residual.t` and `.t_minus_1`, each session's expiry totals less its reported total (0 on a coherent
    pair; D-649; `lib.rs:642-645`).
- **Undefined on the day:** `ZERO_PRIOR_OI_DENOMINATOR` on `persistent_relative_change_1`, exact-zero test
  (`science.rs:424-426`); `NUMERICAL_DOMAIN` from its own test (`:428`) and from `number`.
- **Absent:**
  - `PRIOR_SESSION_NOT_PUBLISHED`: T−1's O02 or O04 is not in the store (`lib.rs:648`).
  - `DEPENDENCY_WITHHELD`: a parent total or O04's expiry totals not SUPPORTED, naming its own reason (D-647;
    `:596-609`).
  - `ENGINE_FAULT` when no basis evidence was read (`:589`), or for the record (shared). A duplicated or pre-T expiry, a
    non-finite total, or the partition's own arithmetic identity failing is an engine error (`science.rs:369-421`); the
    parents' reconciliation is recorded, not judged (D-649).
- **Not applicable:** none by an outside fact. `PRIOR_SESSION_NOT_LISTED` (`lib.rs:587`) applies on the listing day.
- **Other instrument:** `HISTORY_OF_ANOTHER_METHOD_VERSION`: VS-O02 or VS-O04 carries another label on T−1 (`lib.rs:591`).
- **Retired here:** D-575 4.1.2 (`CORPORATE_ACTION_UNKNOWN`); D-581 amended (the ex-date on T, a whole split on T−1);
  D-646 (`CORPORATE_ACTION_EX_DATE` for every T−1 adjustment); D-647 (`NO_ELIGIBLE_REPORTED_OI`, unreachable); D-649 (the
  1e-9 parent reconciliation as an admission failure).
- **Remaining withholdings without a ground:** none.
- **State:** BUILT, NOT VERIFIED ON A REAL DAY. Since eng-rel2: D-646 (`@2.5.0`; witness EWJ 2025-12-17 after its 0.16
  strike reduction, `vyreon-cli` `contract_basis::the_oi_change_across_a_strike_reduction_publishes_named`; a new root's
  standard-book drop is a HYPOTHESIS, no real case frozen), D-647, D-649 (untested until a real day), D-796 X80. The
  reference suite reads the parents' residuals (D-786 (1)).
- **Disagreements:** none.

### DLM-OPTIONS-VOLUME: total option volume against its own history, and turnover
- **Method:** `DLM-OPTIONS-VOLUME@1.6.0+DLM-LEVEL-HISTORY@4.0.0` (`ordered.rs:281`). Layer: history. Reader: Reader::Other,
  no private roles.
- **Measures:** from VS-O06 (`h5-derived/src/lib.rs:709-777`):
  - `volume_total`: the session's reported option volume, in contracts traded;
  - `prior_21_mean`: the mean of the eligible volumes of the 21 prior sessions;
  - `relative_to_prior_21_mean` = volume_total ÷ prior_21_mean;
  - `level_percentile_126` and `level_percentile_252` against the prior volumes;
  - `turnover` = volume_total ÷ VS-O06's `start_of_day_open_interest_contracts` (whole contracts, D-390).

  Prior volumes before a whole split that T's history crosses are multiplied by n (`:717-721`); sessions before the last
  contract-basis restart are BEFORE_SERIES (`:683`).
- **Standard:** relative volume and volume/open-interest turnover are market conventions (from memory). Vyreon's own
  convention (D-049, D-390, D-572, D-575).
- **Inputs:** T's VS-O06. History: VS-O06 volumes and the contract-basis evidence. Graph parents: O02, O04, O06, OIJ01,
  252 sessions (`vyreon-graph/src/lib.rs:161`).
- **Qualifiers and observations:** `volume_total` carries VS-O06's LOWER_BOUND (a copy, D-584 (2)); `prior_21_mean`
  BELOW_75_COMPLETE, and ADJUSTMENT_IN_WINDOW when its window crossed a whole split by its factor (D-646 E31b;
  `lib.rs:723-733`); `relative_to_prior_21_mean` the volume's and the mean's qualifiers, `turnover` the volume's and the
  open interest's (D-853 X108, `combined`; `:735-737`, `:765-767`); the percentiles BELOW_75_COMPLETE and
  ADJUSTMENT_IN_WINDOW likewise (`:748-751`). No OBSERVATION role.
- **Undefined on the day:** `ZERO_REFERENCE_MEAN` (exact-zero denominator, `science.rs:328-336`); `ZERO_OPEN_INTEREST` on
  turnover (`lib.rs:767`); `INSUFFICIENT_WINDOW_SUPPORT` with no eligible prior; `INSUFFICIENT_LEVEL_HISTORY`;
  `NUMERICAL_DOMAIN`.
- **Absent:** `DEPENDENCY_WITHHELD` (volume or open interest withheld by the parent); `OPEN_INTEREST_CONTRACTS_NOT_STATED`
  when a VS-O06 body predates D-390's role (`:762-764`); `HISTORY_OF_ANOTHER_METHOD_VERSION`; `ENGINE_FAULT`.
- **Not applicable:** none.
- **Retired here:** D-572 (the 16-of-21 and 75% floors); D-575 4.10.3 (the restart at a whole split).
- **Remaining withholdings without a ground:** none.
- **State:** BUILT, NOT VERIFIED ON A REAL DAY. Since eng-rel2: D-646 E31b (`@1.6.0`; untested until a real day), D-853
  X108 (rides `@1.6.0`; untested: no frozen qualified operand).
- **Disagreements:** none.

### DLM-HV-CONTEXT: 21-session realized volatility and its own-history percentiles
- **Method:** `DLM-HV-CONTEXT@1.0.0+DLM-LEVEL-HISTORY@4.0.0` (`ordered.rs:283`). Layer: history. Reader: Reader::Other, no
  private roles.
- **Measures:**
  - `realized_volatility_21` is VS-P03's `CC.W21`, copied: close-to-close realized volatility over 21 sessions,
    annualized with 252 (unit `annualized_sqrt_log_return`; `h5-derived/src/lib.rs:882-907`).
  - `level_percentile_126` and `level_percentile_252` against the prior sessions' `CC.W21` (`hv_position`, `:862`).
- **Standard:** the close-to-close historical-volatility estimator (Hull, *Options, Futures, and Other Derivatives*, the
  chapter on estimating volatility from historical data; from memory, not re-read). The percentile is Vyreon's own
  convention (D-051, D-088, D-572).
- **Inputs:** T's VS-P03. History: VS-P03 for 252 sessions (`vyreon-graph/src/lib.rs:163`).
- **Qualifiers and observations:** `realized_volatility_21` carries VS-P03's `CC.W21` qualifiers (a copy: PARTIAL_SAMPLE,
  BELOW_75_COMPLETE, AS_CAPTURED since D-708 and D-641); BELOW_75_COMPLETE on the percentiles (`lib.rs:894`). No
  OBSERVATION role.
- **Undefined on the day:** `INSUFFICIENT_LEVEL_HISTORY`; `NUMERICAL_DOMAIN` (via `number`).
- **Absent:** `DEPENDENCY_WITHHELD` (P03 withheld); `HISTORY_OF_ANOTHER_METHOD_VERSION`; `ENGINE_FAULT`. A VS-P03 body
  without `CC.W21` is an Err (`lib.rs:885`).
- **Not applicable:** none.
- **Retired here:** D-572 (the 75% floor).
- **Remaining withholdings without a ground:** none.
- **State:** BUILT, NOT VERIFIED ON A REAL DAY; definition unchanged since eng-rel2 (label `@1.0.0`). Its input VS-P03
  changed (D-641, D-642, D-708): values and qualifiers move under the unchanged label.
- **Disagreements:** none.

### DLM-IV30: 30-day at-the-money implied volatility from Vyreon's American surface
- **Method:** `DLM-IV30@2.2.0` (`h5-derived/src/lib.rs:1124`, emitted at `ordered.rs:319`). Layer: history, computed in the
  ordered pass. It reads no history of its own; its history is read by IV-CONTEXT and IV-CRUSH. Reader: Reader::Other,
  no private roles.
- **Measures:** `iv30` is VS-IVS01's `iv30`, copied: the at-the-money volatility read at 30 calendar days in total
  variance from the day's American surface, in annual decimal volatility; `iv30.standard_error` is VS-IVS01's, a SUPPORT
  role (`lib.rs:1266-1276`).
- **Standard:** a constant-maturity at-the-money IV interpolated in total variance, after Cboe's VIX methodology's
  interpolation in variance (from memory, not re-read). The surface and the American pricing are Vyreon's own convention
  (D-084, D-086; "Not VIX and not the provider's IV").
- **Inputs:** T's VS-IVS01. The graph lists VS-P01 as a parent (`vyreon-graph/src/lib.rs:171`) and the body names P01
  among its parents (`ordered.rs:319`); the value does not read P01.
- **Qualifiers and observations:** `iv30` and its band copy VS-IVS01's qualifiers (THIN_INPUT where the 30-day read rests
  on a thin local fit; D-584 (2), `surface_reading`, `lib.rs:1258`). Witness UUP 2026-09-24
  (`h5-derived/tests/d584_copied_qualifiers.rs`).
- **Undefined on the day:** `NUMERICAL_DOMAIN` via `number` only.
- **Absent:** `DEPENDENCY_WITHHELD`, with VS-IVS01's reason, or "VS-IVS01 role absent" when the role is missing
  (`surface_reading`); `ENGINE_FAULT`. A missing VS-IVS01 is an error of the IV group (`lib.rs:1142`).
- **Not applicable:** none.
- **Retired here:** none in the derived code.
- **Remaining withholdings without a ground:** none.
- **State:** BUILT, NOT VERIFIED ON A REAL DAY; definition unchanged since eng-rel2 (label `@2.2.0`). Its parent VS-IVS01
  changed in the fix pass (the surface family's entries), so values move under the unchanged label.
- **Disagreements:** none.

### DLM-IV-CONTEXT: IV30's percentile and range rank in its own history
- **Method:** `DLM-IV-CONTEXT@2.0.0+DLM-LEVEL-HISTORY@4.0.0` (`h5-derived/src/lib.rs:1185`). Layer: history. Reader:
  Reader::Other, no private roles.
- **Measures:** for W = 126 and 252, against the DLM-IV30 values this profile published on the W prior sessions
  (`lib.rs:1150-1185`):
  - `level_percentile_W`: the share of the eligible prior IV30 below today's, ties counting half;
  - `rank_W` = (x − lo)/(hi − lo), lo and hi over the eligible priors and today.

  Dimensionless. The BEFORE_SERIES rules include the option series (`:1157-1162`).
- **Standard:** IV percentile and IV rank are retail-market conventions (a 52-week IV rank and percentile; from memory,
  not re-read). The windows and the ties-half rule are Vyreon's own convention (D-088, D-572).
- **Inputs:** T's VS-IVS01 `iv30` (through DLM-IV30). History: the history profile's DLM-IV30 for 252 sessions
  (`vyreon-graph/src/lib.rs:172`), version-filtered (`ordered.rs:288`).
- **Qualifiers and observations:** BELOW_75_COMPLETE on each percentile and on its rank (`lib.rs:1166`, `:1176-1177`). No
  OBSERVATION role.
- **Undefined on the day:** `INSUFFICIENT_LEVEL_HISTORY`; `FLAT_LEVEL_RANGE` when hi == lo, an exact-equality own test
  (`lib.rs:1171`), not `domain`'s; `NUMERICAL_DOMAIN`.
- **Absent:** `DEPENDENCY_WITHHELD` (today's IV30 withheld, `lib.rs:1173-1174`, `science.rs:177-186`);
  `HISTORY_OF_ANOTHER_METHOD_VERSION`; `ENGINE_FAULT`.
- **Not applicable:** none.
- **Retired here:** D-572 (the 75% floor).
- **Remaining withholdings without a ground:** none.
- **State:** BUILT, NOT VERIFIED ON A REAL DAY; definition unchanged since eng-rel2 (label `@2.0.0`).
- **Disagreements:** none.

### DLM-IV-RV: implied minus realized volatility, and their ratio
- **Method:** `DLM-IV-RV@2.2.0` (`h5-derived/src/lib.rs:1204`). Layer: history (computed in the ordered pass with the IV
  group; it reads no history). Reader: Reader::Other, no private roles.
- **Measures:** `spread` = IV30 − VS-P03 `CC.W21`, in volatility points; `ratio` = IV30 ÷ `CC.W21`, dimensionless; both
  operands as SUPPORT roles (`lib.rs:1187-1211`).
- **Standard:** implied minus realized volatility is a market convention (a volatility-premium proxy; from memory).
  Vyreon's own convention (D-053).
- **Inputs:** T's VS-IVS01 `iv30` and T's VS-P03 `CC.W21`. Graph parents: IVS01, P01, P03 (`vyreon-graph/src/lib.rs:173`).
- **Qualifiers and observations:** `spread` and `ratio` carry both operands' qualifiers (D-853 X108, `combined`;
  `lib.rs:1201-1206`); the SUPPORT `iv30` and `rv21` copy their parents'.
- **Undefined on the day:** `ZERO_RV_DENOMINATOR` on the ratio (exact-zero test, `science.rs:328-336`); `NUMERICAL_DOMAIN`.
- **Absent:** `DEPENDENCY_WITHHELD` naming an engine-fault chain when there is one (`lib.rs:1190-1199`); `ENGINE_FAULT`.
- **Not applicable:** none.
- **Retired here:** none.
- **Remaining withholdings without a ground:** none.
- **State:** BUILT, NOT VERIFIED ON A REAL DAY. Since eng-rel2: D-853 X108 (`@2.2.0`; `@2.1.0` published; untested until a
  real day).
- **Disagreements:** none.

### DLM-IV-TERM: at-the-money IV at 30, 60 and 90 days, the 90/30 ratio, and 5-session changes
- **Method:** `DLM-IV-TERM@2.2.0` (`h5-derived/src/lib.rs:1131`). Layer: history (it reads its own published tenors 5
  sessions back). Reader: Reader::Other, no private roles.
- **Measures:** `iv_30`, `iv_60` and `iv_90` are VS-IVS01's `iv30`, `iv60` and `iv90`, each on the expiries that bracket it
  (D-576 4.4.3); `term_90_30` is VS-IVS01's ratio; `change_5.iv_<τ>` = today's tenor value − the value DLM-IV-TERM
  published 5 sessions earlier, in volatility points; `change_5.reference_session` a date (`lib.rs:1213-1255`). Every
  role is EXPORT (`validated` is constant `true`, `:1220`, so the PERSIST branch is dead code).
- **Standard:** fixed-tenor at-the-money term structure, a market convention; a 90/30 ratio is akin to Cboe's VIX3M/VIX
  (from memory). Vyreon's own convention (D-066, D-086, D-576).
- **Inputs:** T's VS-IVS01. History: DLM-IV-TERM tenors for 5 sessions (`vyreon-graph/src/lib.rs:177`), version-filtered
  (`ordered.rs:289`).
- **Qualifiers and observations:** the three tenors and `term_90_30` copy VS-IVS01's qualifiers (D-584 (2));
  `change_5.*` carries today's tenor's qualifiers only (D-853 X108; `lib.rs:1239-1242`): the prior's are not kept with its
  value.
- **Undefined on the day:** `NUMERICAL_DOMAIN` (via `number`).
- **Absent:** `DEPENDENCY_WITHHELD` for a tenor VS-IVS01 withholds, and for that tenor's change (`lib.rs:1236`);
  `NO_PRIOR_SESSION_VALUE` when T−5 has no published value (`:1233`); `PRIOR_VALUE_WITHHELD`, detail an engine-fault
  chain (`:1230`); `NO_PRIOR_SESSION` when index < 5 (`:1246`); `ENGINE_FAULT`.
- **Not applicable:** none.
- **Other instrument:** `HISTORY_OF_ANOTHER_METHOD_VERSION` when T−5's tenor is of another label (`lib.rs:1231-1232`).
- **Retired here:** D-578 U13 (`OUTSIDE_VALIDATED_SURFACE_WINDOW` and the 7, 14 and 180-day roles).
- **Remaining withholdings without a ground:** none.
- **State:** BUILT, NOT VERIFIED ON A REAL DAY. Since eng-rel2: D-853 X108 (`@2.2.0`; `@2.1.0` published).
- **Disagreements:** D-853's rule is that a computed reading carries both operands' qualifiers; `change_5.*` carries
  today's tenor's only, because the stored history keeps values, not qualifiers (`lib.rs:1239-1242`). Fix list X115
  (S16) is open on it.

### DLM-IV-CRUSH: IV30 change across the latest earnings release (17 companies)
- **Method:** `DLM-IV-CRUSH@2.5.0` (`h5-derived/src/lib.rs:1594`, emitted at `ordered.rs:315`). Layer: history. Reader:
  Reader::Other, no private roles. Members: the 17 companies (`vyreon-sensors/src/lib.rs:287`).
- **Measures:**
  - The event is the latest release in CDD-EVENTS01's ledger known by T (an acceptance listed in a capture on or before
    T; the database path adds earlier published days' instants, D-852), which T has reached; a release during T is T's
    event, its post session not read ahead (D-588 D2; `lib.rs:1476-1496`).
  - The event's acceptance instant sets the sessions (`event_sessions`, `lib.rs:2539-2560`): before the open, pre = the
    previous session and post = that session; during a session, pre = the previous session and post = the next.
  - `iv30_pre` and `iv30_post` are the IV30 values this profile published on those sessions (today's from this pass);
    `iv30_change` = post − pre in volatility points; `iv30_relative_change` = post/pre − 1.
  - The record also carries the earnings date, the timing, `announcement_accepted_at`, the form, and `pre_session` and
    `post_session`.
- **Standard:** none established. "IV crush" is a market term with no published formula (from memory). Vyreon's own
  convention (D-054, D-578 U3). The release anchor is SEC Form 8-K, or 6-K for a foreign private issuer (D-573).
- **Inputs:** CDD-EVENTS01 (the release instants and forms, and the earnings forecasts); the history profile's DLM-IV30;
  T's IV30 when T is the post session. Graph: O02, O06, VS-IVS01, P01, CDD-EVENTS01, DLM-IV30; history 252
  (`vyreon-graph/src/lib.rs:188`).
- **Qualifiers and observations:** OBSERVATION `announcement_confirmed_by_forecast` (YES/NO) and `announcement_form`
  (withheld `MISSING_REQUIRED_INPUT` when unknown) (`lib.rs:1497`, `:1513-1531`). No qualifier.
- **Undefined on the day:** `iv30_relative_change` ZERO_DENOMINATOR over a pre-session IV30 of 0 (D-851;
  `lib.rs:1575-1582`); `NUMERICAL_DOMAIN` (via `number`).
- **Absent:**
  - `NO_RELEASE_IN_HISTORY`: no release in the ledger known by T; only `iv30_change` is written (`lib.rs:1585`).
  - `IV30_UNAVAILABLE_PRE` and `IV30_UNAVAILABLE_POST` on each endpoint, and `IV30_UNAVAILABLE` on the change roles, when
    an endpoint is not published or is withheld; the detail names an engine-fault chain where there is one
    (`:1535-1582`).
  - `RELEASE_TIME_UNKNOWN` on `pre_session`, `post_session` and the four IV roles when the acceptance is date-only
    (midnight UTC), with timing `TIME_UNKNOWN`; `UNKNOWN_CLOCK` on `announcement_accepted_at` (`:1503-1524`).
  - When T is the post session, T's withheld IV30 withholds only `iv30_post` and the two changes, naming the surface's
    cause; T's population, spot or empty chain, which it does not read, withhold nothing (D-652 E54.32;
    `ordered.rs:303-314`, `lib.rs:1601-1620`).
  - `ENGINE_FAULT`.
- **Not applicable:** none in the record. Membership (17 companies) is the registry's outside fact.
- **Other instrument:** `HISTORY_OF_ANOTHER_METHOD_VERSION` on an endpoint of another DLM-IV30 label (`lib.rs:1540-1548`).
- **Retired here:** D-578 U3 (`NO_CONFIRMED_EVENT_IN_HISTORY`); D-577 (the assumed after-close time); D-652 E54.32 (the
  whole record withheld for T inputs it does not read); D-851 (the relative change over a zero pre-session IV30 named by
  its arithmetic).
- **Remaining withholdings without a ground:** none.
- **State:** BUILT, NOT VERIFIED ON A REAL DAY. Since eng-rel2: D-588 D2 (rides `@2.4.0`), D-652 E54.32 (untested until a
  real day), D-851 (`@2.5.0`; untested: no zero pre-session IV30), D-852 (the reference suite now reads the ledger as the
  database path does).
- **Disagreements:** none.

### DLM-UNUSUALNESS: robust z of every scored reader-facing value of the security against its own prior 63 sessions
- **Method:** `DLM-UNUSUALNESS@1.12.0` (`vyreon-cli/src/derive/mod.rs:2032`, emitted at `ordered.rs:423`). Layer: history.
  Reader: Reader::Other, no private roles.
- **Measures:** for each scored key `<measurement>/<role>` of T: every EXPORT, supported, ungrouped, finite NUMBER or
  INTEGER of the base and derived bodies, within the scope `unusual::scored` (`h5-derived/src/unusual.rs:41-120`,
  `h5-derived/src/lib.rs:2240-2266`; a thin put/call volume day is scored, D-588 D1). The key gets:
  - `robust_z_63` = (x − median) ÷ scale over the prior 63 published sessions of today's version, scale
    max(1.4826·MAD, q90/1.6449), q90 the nearest-rank 90th-percentile absolute deviation (`unusual.rs:438-485`);
  - `median_63`, `percentile_63` (ties half) and `eligible_63` (`:507-532`);
  - `line_95`: the 95th percentile of the |z| this measure showed across all securities on the published sessions among
    the prior 252, with its pooled count, sessions, and first and last session (`unusual.rs:341-400`;
    `vyreon-cli/src/derive/mod.rs` `flag_lines`).

  The record-level roles are `scored_count`, `supported_count`, `calibrated_count`, `flagged_count`, `definition` and the
  families (`ordered.rs:415-421`). A flag requires |z| ≥ a line that is not THIN_INPUT and the percentile in the matching
  top or bottom 0.10 (D-853 X107: `unusual::flag_line`, `unusual.rs:366-370`, the weekly review's rule;
  `vyreon_coordinates::unusual_flag`). A reading an engine fault withholds today is stated withheld (DEPENDENCY_WITHHELD,
  naming the fault) and counted in `scored_count` (D-650; `ordered.rs:412-414`).

  Prior values are put on T's basis: contract units cross whole splits ×n and otherwise restart at the last ex-date;
  shares and USD values go through T's split and dividend factors; partition readings restart at a non-translated split
  (`unusual.rs:226-303`, `ordered.rs:372-380`).
- **Standard:** the modified z-score normalisation 1.4826 = 1/Φ⁻¹(0.75) (Iglewicz and Hoaglin 1993; from memory, as D-572
  cites it). The q90 floor (1.6449 = Φ⁻¹(0.95)) is Vyreon's own (D-073). The floating-point resolution is γ_4 (Higham,
  D-580). The flag line and the edge rule are Vyreon's own convention (D-069, D-070, D-258). BELOW_75_COMPLETE follows 40
  CFR Part 50 (as D-572).
- **Inputs:** T's base reader scalars, T's day-local derived bodies and this pass's records; history: `reader_scalar` rows
  of the base, day-local and history profiles over the 63 prior sessions (`ordered.rs:356-369`), and this profile's
  `unusual_score` over 252. Graph: `[EVERY_SCALAR]`, history 63 and its own (`vyreon-graph/src/lib.rs:178`).
- **Qualifiers and observations:**
  - BELOW_75_COMPLETE on z, median and percentile when `eligible_63` < ceil(0.75·members). Members are the 63 sessions on
    or after the store's first day, the object's listing and the reading's own basis restart (D-853 X108:
    `unusual::basis_start`, `unusual.rs:226-236`; `ordered.rs:390-394`; `series_members`, `h5-derived/src/lib.rs:206`).
  - THIN_INPUT on `line_95` when fewer than 500 values are pooled (`unusual.rs:316`, `:386`).
  - OBSERVATION `scale_63` (`as_measured`) beside every supported z (`unusual.rs:546`).
- **Undefined on the day:**
  - `INSUFFICIENT_HISTORY` when there is no eligible prior (`unusual.rs:441-443`).
  - `FLAT_HISTORY`: one distinct prior value, or q90 == 0, own exact tests (`:452-454`, `:469-471`); with `reason_detail`
    `SUB_RESOLUTION_SCALE` when q90 ≤ γ_4·max|value| (`h1_numerics::domain::resolved_spread`, k = 4; `:473-476`,
    `:552-557`); today − median through `domain::diff` (`:479`). Witness: TIP 2024-07-11 `DLM-TECHNICAL/stochastic_k`
    (D-580).
  - `LINE_UNCALIBRATED` on `line_95` for an empty pool (`unusual.rs:384`); its detail is
    `HISTORY_OF_ANOTHER_METHOD_VERSION` when the pool exists only in other-version sessions (`:570-590`).
  - `NUMERICAL_DOMAIN` with `NON_FINITE_RESULT:<key>/robust_z_63` via `number`.
- **Absent:** `DEPENDENCY_WITHHELD` naming the fault, for every reading an engine fault withholds today (D-650; D-244);
  `ENGINE_FAULT` for the record.
- **Not applicable:** none.
- **Other instrument:** `HISTORY_OF_ANOTHER_METHOD_VERSION` when the z is undefined on today's version and defined with the
  other's (`unusual.rs:487-501`).
- **Retired here:** D-572 (`INSUFFICIENT_HISTORY` at fewer than 48; `STEP_HISTORY`, `DEGENERATE_SCALE`); D-578 U9
  (`LINE_UNCALIBRATED` under 500); D-575 4.10.3; D-580 (a finite z on a sub-resolution scale); D-588 D1 (D-073's
  exclusion of a thin put/call volume day); D-854 X109 (`TODAY_WITHHELD`, unreachable, deleted).
- **Remaining withholdings without a ground:** none.
- **State:** BUILT, NOT VERIFIED ON A REAL DAY. Since eng-rel2: D-588 D1 (rides `@1.11.0`), D-650 and D-853 (X107, X108)
  (`@1.12.0`; `@1.11.0` published; untested until a real day), D-854 X109 (no value moves). The reference suite does not
  yet mirror D-070's flag rule for `flagged_count` (fix list X116, S16).
- **Disagreements:** none.

## 7. Open points from the 2026-11-30 reading

What each family's reading could not resolve, every code-vs-document disagreement it found, and the withholdings it found
without a ground (absent, stamped for another day or instrument, arithmetically undefined, conditional). Findings are
PROVEN by reading eng-int2's code unless marked HYPOTHESIS; none is traced on a real day. Items eng-rel2 closed (D-584,
D-585, D-587) say so in place. The code-vs-document lists were settled on eng-rel4 by E57.7 (2026-12-02): each item states
its outcome, and what still needs code is a proposed fix-list line. The guard census (plan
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

**Code vs documents (settled by E57.7 on eng-rel4 6d6c9461, 2026-12-02).** Closed, with where each went: the registry's
retitle comment (fixed, engine 69965118); the 4.12.5 "converted adjusted-root rows" text (no row is converted, an adjusted
root's rows leave the book, counted; the overlay's comments fixed, 69965118; the 4.12.5 text is a record); O04/OIJ01's empty
reference (X1, X23); PD01's MAD scale (E54.2); P07's prior-63 median (E50c, D-642); D-580's exact-zero tests (through
`h1_numerics::domain` in P03, O02, L01; the continuation denominators that remain state only an exact 0, the owner's call on
E35's remainder); the −0 witness (PATH-L03-L07's entry states its pairing; D-580 is a record); the undefined codes core
lacked (B5, C-205; X76, C-206; NO_ELIGIBLE_REFERENCE retired by X23); the stale kernel-contract strings (E10); the old map
(superseded by the entries, labels eng-rel4's); D-581's ex-date finding for VS-O03 and the 6.0 (h) keys (no disagreement).
Stand, each a proposed fix-list line:
1. No base owner marks BREAK_IN_SERIES where its history restarts at an unknown adjustment factor (VS-P01 and the daily
   owners: earlier bars INVALID_REQUIRED_INPUT, `h3-p01/src/lib.rs` `window_adjusted`) or at an adjustment without an image
   (option owners: member reasons only); D-577 4.9.5 marks it in the derived layer only.
2. Fixed (D-843, fix list X101): VS-O03's dead `spot_log_moneyness` PERSIST prefix deleted.

### Volatility, provider analytics, the surface and the own-model (M0) family

Unresolved:
- ANSWERED (D-669): M0-FIELD-ANALYTICS has its own label, `H5-M0-FIELD-ANALYTICS@5`.
- Whether WITHHELD_BY_CHALLENGE has a ground for dimensionless fixed-maturity σ changes (INT-IVSC01, MATCHED, M0-IV-CHANGE)
  is a lens question, not settled by the code.
- Whether D-023's solver-bound exclusion (V02, G01, the profile's native channel) is a provider sentinel (absent) or a judged
  value: not settled.

Code vs documents (settled by E57.7 on eng-rel4, 2026-12-02). Closed: the converted-row text (as in the first group); the
[T−5, T] challenge text (D-610: an adjustment withholds nothing, named ADJUSTMENT_IN_WINDOW; the crates' docs say so); V03's
NO_SURFACE_FIT (E52b); the non-finite covariance (E49b); the borrowed carry (D-585); the CARRY_NOT_IDENTIFIED doc (fixed,
engine 69965118); D-155's step counts (VS-IVS01's entry states both; the 4.12.5 text is a record); M0-ANALYTICS' NO_MID rows
(D-588: states 8, 10, 11, 12 read NOT_INVERTED); M0-IV-PROFILE's scenario gates (E45a+b); M0-IV-CHANGE's non-positive log
endpoint (D-759: LOG_OF_NON_POSITIVE); M0-GAMMA's 20-cell gate (E46a+b); the old map (superseded; labels eng-rel4's).
Stand, each a proposed fix-list line:
1. Decided and fixed (D-840, fix list X102): a provider IV is a value unless the provider's own vega for it is 0; the
   (1e-4, 4.9999) band only counts (VS-V02's `outside_solver_bounds_count`).
2. Fixed (D-842, fix list X103): was: M0-IV-CHANGE states a different method or unit at its two endpoints PROVIDER_ANALYTIC_UNRESOLVED
   (`h3-m0-analytics/src/bin/probe_iv_change_full.rs:184`; `iv_change.rs:348-357`): a change of method or unit is a break in
   the record, not a provider fault (M0 method code: its pin moves).

Withholdings without a ground found (site, constant):
- VS-V02 / SAI-G01 / native profile: D-023 solver bounds 1e-4, 4.9999: retired by D-840 (only an IV whose own vega is 0 is undefined).
- SAI-G01: GAMMA_ZERO, GAMMA_UNDERFLOW cells (`h3-g01/src/lib.rs:320-323`; FIXES U10, decided, not built).
- VS-IVS01: static-arbitrage residue withholds the fit (`h3-iv-surface/src/lib.rs:853-855`); covariance failure (`:875`);
  three point quotes on both sides (`:689`); no-joint-fit day faults every asset (`h5_surface.rs:305-311`, never fired).
- INT-IVSC01, VS-V03-MATCHED-NATIVE, M0-IV-CHANGE, M0-GAMMA-CHANGE: WITHHELD_BY_CHALLENGE for an adjustment without an image
  (ground disputable for σ readings).
- M0-ANALYTICS: actual-payoff group always WITHHELD MODEL_INPUT_UNAVAILABLE (`h3-m0-analytics/src/groups.rs:28-40`); crossed
  quote (`american.rs:205-207`, FIXES U12 not built); LOW_VEGA floor 1e-4·S and the D-155 2e-4 certification (stated).
- M0-IV-PROFILE: three-row minimum (owner's, D-576) (`h3-v03/src/lib.rs:341`); scenario gates 3/1, 7/2
  (`iv_profile.rs:581-585`); one missing member withholds a scenario group (`:542-546`).
- M0-IV-CHANGE: method/unit identity (`iv_change.rs:340-348`): grounded OTHER-INSTRUMENT, named as such by D-842.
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
7. Stale text: `uact.rs` and the "METHOD @15" label comments fixed (engine 69965118); IP01's successor rows: fixed by
   D-844 (fix list X104).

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

**Code vs documents (settled by E57.7 on eng-rel4, 2026-12-02).** Closed: the old map's labels, gates, certificate
reasons and TV15 conditions (superseded by the entries, labels eng-rel4's; TV15's 16-of-20 floor retired, `tv15.rs:725`);
census Table A's NO_QUALIFYING_COHORT (core classes it UNDEFINED ON THE DAY, C-108; the table is a record); census Table B's
EVC01 floor (one prior; a record); EVENT_SOURCE_NOT_RETAINED (the engine states the absence, core's first-dates table makes
it BEFORE DATA BEGINS before 2026-10-23, C1, `coverage.rs:360`). Stands: IP01's successor rows (item 7 above).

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

Code vs documents (settled by E57.7 on eng-rel4, 2026-12-02). Closed: FND01's acceptance-clock and NOT_REPORTED_BY_FILER
docs, MACRO01's faulted-role count and EVENTS01's date-only doc (fixed, engine 69965118); D-573's macro readback (E15+E55.5:
each series stands alone; D-775: a date delivered twice is the later delivery's, recorded); EVENTS01's bound wording and the
6-K anchor, D-110 6's STATED text (the entries state the code; the plan and decision texts are records); the old map
(superseded; labels eng-rel4's); the outside facts (core's dated tables: `FILING_REGIMES`, C-120, C-190, C-129; JPM's
enterprise value a `NOT_APPLICABLE_FACTS` row); EVENTS01's other-regime anchor (C-129, `REGIME_ANCHORS`); FND01's percentile
with no prior (X76, C-206). Stands, a proposed fix-list line:
1. Fixed (D-845, fix list X105): was: company numbers outside D-580's gate: FND01's history-array cells (`fnd.rs` history `cells`) and CAPVAL01's `json!`
   observations (`capval.rs:914, 1077`) bypass `Coordinate::number`, so a non-finite value would serialise as null with no
   reason (none seen).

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

Code vs documents (settled by E57.7 on eng-rel4, 2026-12-02). Closed: PRIVATE_SENSORS (no disagreement); D-571's
minimums (E57.5); FDRMT01's 48 and the missing BELOW_75_COMPLETE (E39); D-580's direct writers (the entry states them; the
cells are in observation arrays); qualifier order (E9); SUB01's k3/k5 (core's `NOT_APPLICABLE_FACTS` row, `coverage.rs:59`);
the module comments (fixed, engine 69965118); the old map (superseded; labels eng-rel4's); FIELD's undefined codes (B5,
C-205; X76, C-206); OPTBR01's per-branch NOT_APPLICABLE (C-126: observation arrays are outside the count). Stands, a proposed
fix-list line:
1. FIELD-RMT01's common-scale null family states ENGINE_FAULT on a zero row scale (`rmt.rs:337-339`, S28), which the day's
   data make undefined (a session whose median |r| is 0).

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

**Code vs documents (settled by E57.7 on eng-rel4, 2026-12-02).** Closed: the nearest-strike wording (D-584 (3));
CANDLESTICK's label (eng-rel4's `@1.5.0`; the 4.12.5 draft is a record); EVENT-WINDOW's confirmed and non-session dates
(D-652, E54.31: RELEASED; between sessions); the old map (superseded); the `premium_roles` doc (fixed, engine 69965118).
Stands, a proposed fix-list line:
1. `n` (`h5-derived/src/technical.rs:171-173`) states a non-finite value with its window's reason before `number` can state
   NUMERICAL_DOMAIN (D-580).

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

**Mislabelled undefined cases (settled by E57.7, 2026-12-02).** The technical family's 0/0 cases are ZERO_DENOMINATOR since
E36 (D-645). Stand, each a proposed fix-list line:
1. DLM-VWAP's `venue_volume_share` over an official volume of 0 states INSUFFICIENT_PRICE_HISTORY (`technical.rs:88-91`).
2. DLM-RELATIVE-PERFORMANCE states a missing SPY INSUFFICIENT_PRICE_HISTORY where DLM-BETA states BENCHMARK_UNAVAILABLE.

**NOT_APPLICABLE derived from the day's own data (census 6.0 (d)):**
1. DLM-UNUSUAL-CONTRACTS' NO_FLAGGED_CONTRACTS shares. This is an owner-decided conditional, 6.0 (h).
2. DLM-EXPECTED-MOVE `*.nearest_strike_distance` and DLM-EVENT-WINDOW `event_expiry_nearest_strike_distance`
   (NOT_APPLICABLE, NOT_READ_AT_THE_NEAREST_STRIKE; `lib.rs:1554`). These are conditional observations whose
   condition role is `interpolated`. They are not in core's 6.0 (h) list.

**Labels:** each entry's Method line states the eng-rel4 label (E57.7).

### Derived, history layer (12)

**Unresolved:**
- The vyreon-api side of D-578 U9 was not read: whether the weekly review skips THIN_INPUT lines. The engine's own
  `flagged_count` includes them.
- The base-input provenance (Intrinio endpoints) was not re-traced; it comes from the base map.
- No real day was traced for any finding below. Each is PROVEN from code only, except where marked HYPOTHESIS.

**Code vs documents (settled by E57.7 on eng-rel4, 2026-12-02).** Closed: `unusual::DEFINITION` (D-584 (8)); PCR-VOLUME's
under-100 exclusion (D-588, audit 2026-11-30 daily 3; `PCR_MIN_CONTRACTS`' doc fixed, engine 69965118); OI-CHANGE at an
ex-date (D-646, E30, E31b); D-575's contract-count line and PCR-HISTORY's ascription (records; the entries state the code);
the old map (superseded; labels eng-rel4's). Stand, each a proposed fix-list line:
1. DLM-UNUSUALNESS's `flagged_count` and `calibrated_count` count flags against a THIN_INPUT line (`ordered.rs:396-400`),
   which vyreon-api's weekly review skips (`vyreon-api/src/main.rs:751-753`, D-578 U9).
2. Computed readings of a qualified operand carry none of its qualifiers (D-584 (2)'s remainder): IV-RV's `spread` and
   `ratio` (`h5-derived/src/lib.rs:1179-1180`), IV-TERM's `change_5.*` (`:1213`), OPTIONS-VOLUME's `turnover` (`:741`).
3. `series_members` (`h5-derived/src/lib.rs:206`) counts from the store's first day and the listing only, ignoring
   contract-basis restarts (D-572 H1), so BELOW_75_COMPLETE is judged against too many sessions after a restart.
4. `TODAY_WITHHELD` (`unusual.rs:415`) is unreachable (the caller passes a supported value): dead code.
5. DLM-IV-CRUSH's `iv30_relative_change` over a pre-session IV30 ≤ 0 states IV30_UNAVAILABLE/OTHER_METHOD
   (`lib.rs:1546-1547`), not an undefined reason (no real case).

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
