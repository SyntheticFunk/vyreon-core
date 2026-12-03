//! C-103 (owner, 2026-11-28): coverage counted by complete readings, and a sensor that goes dark across assets.
//! C-110 (plan lines 5.3, 5.11 and 6.0, fixed before the canary): the scorecard reads every layer of a day (the base,
//! the day-local and the history revision) and classes every reading by the census definitions of plan line 6.0,
//! enforced here in code, not by labels chosen afterwards.
//!
//! A reading is one measurement of one object on one session. Each is exactly one of (6.0):
//! - PUBLISHED: nothing in it counts against coverage;
//! - ABSENT: applicable, an input missing (every stated reason no table below names; `NOT_REPORTED_BY_FILER`, 6.0 (f);
//!   an engine NOT_APPLICABLE no outside fact stands behind, 6.0 (d); a history statistic with a window member, C-106);
//! - UNDEFINED ON THE DAY: applicable, arithmetically undefined on the day's data (`UNDEFINED_ON_THE_DAY_REASONS`);
//! - ENGINE FAULT: the computation failed (`watch::ENGINE_REASONS`, PARENT_ENGINE_FAULT among them, 6.0 (a)), or met the
//!   engine's own limit (`ENGINE_LIMITED_REASONS`, C-220);
//! - NOT APPLICABLE: by a declared fact outside the day's computation (`NOT_APPLICABLE_FACTS`, and a filing regime's
//!   `REGIME_NOT_APPLICABLE`, `REGIME_ANCHORS` and `REGIME_QUARTERLY` on its dated span, `FILING_REGIMES`): outside the count;
//! - BEFORE DATA BEGINS: before the declared first date of the sensor for the asset (`before`), or of the role
//!   (`ROLE_STARTS`, C-126): outside the count;
//! - WITHHELD WITHOUT A GROUND (C-127): withheld by a rule the fix list removes (`UNGROUNDED_WITHHOLDINGS`): in the count,
//!   in its own column, which must reach zero.
//!
//! A reading with several causes counts once against coverage and appears in each cause's column (6.0 (c)). Two more
//! columns stand outside the count: the conditional roles whose condition did not hold (`CONDITIONAL_ROLES`, 6.0 (h),
//! the owner's decision) and the private roles a reader is never served (grain `private`, 6.0 (c)); the sensors served
//! to no reader at all are reported apart (`PRIVATE_SENSORS`, C-105). The gate is `GATE_PCT` of complete readings on
//! every object (plan line 6.4).
//!
//! Everything here reads the counts (`core.tally`: the bodies' and their product streams', C-150) and the rows' keys of `vyreon.measurement`; no body is
//! read. A revision not counted yet is left out and said, never read as complete. Nothing here schedules, leases or
//! publishes. The read is one statement whose answer is one JSON document (`PROJECTION`), so the same classes can be
//! computed from that document read any other way (`vyreon-core canary --projection`).
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use tokio_postgres::{Client, GenericClient};

fn db(e: tokio_postgres::Error) -> String {
    e.as_db_error().map_or_else(|| e.to_string(), |d| d.message().to_owned())
}

/// The classes that make a reading incomplete: it is in the count and not complete.
const COUNTING: [&str; 4] = [ABSENT, UNDEFINED_ON_THE_DAY_CLASS, ENGINE_FAULT, UNGROUNDED];

/// The census's classes (6.0's words) and the two columns outside the count.
pub const PUBLISHED: &str = "PUBLISHED";
pub const ABSENT: &str = "ABSENT";
pub const ENGINE_FAULT: &str = "ENGINE FAULT";
pub const NOT_APPLICABLE: &str = "NOT APPLICABLE";
pub const BEFORE_DATA_BEGINS: &str = "BEFORE DATA BEGINS";
pub const CONDITIONAL: &str = "CONDITIONAL";
pub const PRIVATE: &str = "PRIVATE";

/// The engine's stated reason that means "this does not apply here". C-110 (6.0 (d)): it leaves a piece out of the
/// count only where a declared outside fact stands behind it (`NOT_APPLICABLE_FACTS`); anywhere else it is ABSENT.
pub const NOT_APPLICABLE_REASONS: [&str; 1] = ["NOT_APPLICABLE"];
/// 6.0 (d): the sensors whose NOT_APPLICABLE is a dated outside fact, each with the fact (the census draft's Table A,
/// `evidence/phase1-rebuild/6.0/census-tables-6.0.md`, its PROVEN rows). The tally names no role, so the fact is held
/// per sensor: the rows below are the only roles of these sensors the engine states NOT_APPLICABLE for on the first
/// build (read 2026-11-29).
pub const NOT_APPLICABLE_FACTS: [(&str, &str); 5] = [
    ("FIELD-DEP01", "the diagonals (a,a) of its five pair matrices: a matrix of distinct-security pairs (Table A, fixed mask)"),
    ("FIELD-MHDEP01", "the diagonals (a,a) of its Pearson and beta matrices (Table A, fixed mask)"),
    ("FIELD-SUB01", "k3_state and k5_state: the measurement is the rank-one projector (plan line 4.8.3)"),
    ("CDD-FND01", "the banking template's ratios for the other filers, current ratio for JPM (Table A); its quarterly-only pieces go by the regime (REGIME_QUARTERLY)"),
    ("CDD-CAPVAL01", "JPM's enterprise value (a deposit-taking institution, D-260; Table A)"),
];
/// X3 (C-150, fix list S5; B6's M0 rows): the NOT_APPLICABLE an M0 axis states by its own expiry, a dated fact of the
/// option contract (its expiry date, the axis's label): each (the reason, the expiry's relation to the reading's day, the
/// fact). A piece stating one is NOT APPLICABLE when its group's expiry label shows the relation (`stream_census`, grain
/// `axis_expiry`); where the label does not show it, it stays at the grain `axis` and is ABSENT. Read in the engine
/// (eng-rel4): EXPIRED_BEFORE_T (`h3-m0-analytics/src/bin/probe_iv_change_full.rs` `unpaired_result`, an axis of T-5 whose
/// expiry is before T) and EXPIRES_AT_THE_CLOSE (`iv_profile_groups.rs` `same_day_not_applicable`, D-096, an axis expiring
/// on T). C-174 (fix list X19): M0-IV-CHANGE's NO_PRIOR_HISTORY (an expiry T-5's admitted chain did not list) is NOT
/// APPLICABLE where the provider's record shows the expiry first listed after T-5: the kept chains of the asset (C-160)
/// each state the expiries the provider delivered (engine D-720), and none on or before T-5 lists it while T-5's own chain
/// is kept (`stream_census`, grain `axis_expiry`); else (a chain that dropped a listed expiry, or no record) ABSENT.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Expiry {
    Before,
    On,
}
pub const EXPIRY_FACTS: [(&str, Expiry, &str); 2] = [
    ("EXPIRED_BEFORE_T", Expiry::Before, "the axis's expiry is before the day: its contracts have expired, so no change to T exists"),
    ("EXPIRES_AT_THE_CLOSE", Expiry::On, "the axis's expiry is the day: its options expire at the close, so no volatility is quoted after it"),
];
/// C-120 (plan line 6.0 (d), (f); engine D-582 row 14 as amended, eng-s17 `capval.rs:533-538`): the absences a filing
/// regime makes NOT APPLICABLE, each (the sensor, the reason its piece states, the form of the regime, the fact). The
/// engine states a 20-F filer's public float with the state NOT_APPLICABLE and the reason NOT_REPORTED_BY_FILER (the one
/// NOT_REPORTED_BY_FILER CDD-CAPVAL01 states), and reads the regime from the filer's annual-only flows (D-031), the day's
/// own data; core decides it by the dated table `FILING_REGIMES` (6.0 (d)): the piece is NOT APPLICABLE on a day of a
/// 20-F span and ABSENT anywhere else (C-107: a concept the filer did not report). The tally names no role: on the first
/// build CDD-CAPVAL01 states NOT_REPORTED_BY_FILER on BABA and TSM only, once a reading (read from the frozen projection,
/// 2026-11-30).
pub const REGIME_NOT_APPLICABLE: [(&str, &str, &str, &str); 1] = [(
    "CDD-CAPVAL01",
    "NOT_REPORTED_BY_FILER",
    "20-F",
    "the public float: Form 20-F's cover page does not call for the aggregate market value of the common equity held by \
     non-affiliates, which Form 10-K's cover page does (from memory, not re-read)",
)];
/// C-108 (engine D-574, plan lines 4.5.2 and 4.2.7 (b), settlement T7; plan 6.0 (d)): a day on which no qualifying
/// cohort exists for an asset that has options (the engine's NO_QUALIFYING_COHORT) is UNDEFINED ON THE DAY. C-110 (6.0:
/// "arithmetically undefined on that day's data, such as a zero denominator"): the engine's zero denominators
/// likewise. None is ever added to `NOT_APPLICABLE_REASONS` (a unit test fails if it is). A zero denominator of a
/// conditional role (`CONDITIONAL_ROLES`) is outside the count instead, by the owner's decision (6.0 (h)).
/// C-120 (engine D-580, plan line 4.12.8, the numerical-domain policy `h1-numerics/src/domain.rs`): FLAT_HISTORY (a robust
/// scale of zero, or at or below the floating-point resolution of its values, SUB_RESOLUTION_SCALE: the z divides by
/// it) and NUMERICAL_DOMAIN (a result that is NaN or infinite, or an operation outside its domain) are UNDEFINED ON THE
/// DAY; so are the policy's own cause codes (`domain::Cause::code`: "the reason where the caller has none of its own"),
/// which no engine branch states as a reason yet (eng-s17: details only). Both reasons predate D-580 (the first build's
/// engine states them in DLM-UNUSUALNESS and in the M0 and path owners); the first build states neither (frozen
/// projections, 2026-11-30).
/// C-121 (plan line 4.12.9 (4), its core half): the engine's named zero denominators and flat ranges, each read in the
/// engine's code (`eng-s19` 26cd8225; the same on `eng-int2`, `eng-rel1`) to state exactly an arithmetically undefined
/// result on the day's data: ZERO_ELIGIBLE_OI_MASS (shares and concentration of an open-interest total of 0,
/// `h3-o02/src/result.rs:184`, `h3-oij01/src/deformation.rs:143`), ZERO_CALL_DENOMINATOR (put share over a call share of
/// 0, or both shares of a zero total, `h5-derived/src/science.rs:50,61`), ZERO_RV_DENOMINATOR, ZERO_REFERENCE_MEAN,
/// ZERO_OPEN_INTEREST (`science::quotient` with a divisor of 0, `h5-derived/src/lib.rs:1148,705,735`), ZERO_STRADDLE_COST
/// (the half-spread over a published cost of 0, `lib.rs:1609`: the half-spread exists whenever the quoted straddle does,
/// both reading the same two-sided quotes), ZERO_PRIOR_OI_DENOMINATOR (`science.rs:424`), ZERO_BENCHMARK_VARIANCE (a
/// covariance over SPY's variance of 0, `technical.rs:215,851`) and FLAT_LEVEL_RANGE ((x - lo) / (hi - lo) with hi = lo,
/// `lib.rs:1115`). LOG_OF_NON_POSITIVE was already here (C-120). Not added: ZERO_SPOT (`lib.rs:780` passes it to
/// `science::quotient` but reads only the value, so a zero spot is stated NO_POSITIVE_GAMMA_CELLS: the engine never states
/// it). INSUFFICIENT_ELIGIBLE and DEGENERATE_INPUT are not here: each is stated both for an undefined statistic (nothing
/// eligible, a constant series) and for missing inputs, so they are classed per role (C-205, `UNDEFINED_ROLES`).
/// C-171 (fix list X45; engine D-652, E54.27, `h5-derived/src/lib.rs:2075`): SMILE_SLOPE_NOT_A_PROBABILITY, a 30-day
/// probability whose smile slope −∂C/∂K lies outside [0, 1]: the digital's price is the slope discounted
/// (Breeden-Litzenberger, 1978, from memory, not re-read), and static no-arbitrage bounds it in [0, 1]; a smile outside the
/// bounds admits no probability on the day's prices, so the reading is undefined on the day (its slope in the detail).
/// C-236 (fix list X120; engine D-739): moved to the engine's limitations (`ENGINE_LIMITATION_REASONS`): the slope is the
/// engine's fitted smile's, not the day's quotes', so the definition failing is the engine's to rework.
/// C-236 (fix list X120; engine D-606): LOW_VEGA, an American σ the price does not resolve at the lattice's resolution
/// (D-580's policy: dσ/dV a division by a sub-resolution difference), is undefined on the day; it is a withheld reason
/// of M0's readings and M0-GAMMA's cells, not only a qualifier.
/// Not here, and so ABSENT (C-171): SPLIT_UNTRANSLATABLE and ROOT_UNTRANSLATABLE (engine D-162a, D-581, E58a: the ACT01
/// family's cohort of T-5 cannot be followed through an adjustment in its window that has no image), a change of
/// instrument the engine reads from the day's chain against the claim's ledger, with no dated outside table of which
/// adjustments have no image (6.0 (d)); never stated on a real day yet. NO_QUALIFYING_COHORT stays here (C-108) whichever
/// role states it. FIELD's level contexts state INSUFFICIENT_ELIGIBLE on their reference dates where NO_PRIOR_HISTORY was
/// (X2, engine D-653: sessions before T on the panel, none eligible): the members' levels are withheld, an input
/// missing, as the context itself states (D-509): ABSENT, as before.
/// C-220 (fix list X88; engine D-731 (b), D-756, D-759): NO_TIME_VALUE (an option price at or below its exercise value:
/// no volatility maps to it) and ZERO_LOG_DENOMINATOR (M0-IV-CHANGE's log ratio over a zero prior) are undefined on the
/// day's data; M0-IV-CHANGE's LOG_OF_NON_POSITIVE and ZERO_DENOMINATOR were here already.
pub const UNDEFINED_ON_THE_DAY_REASONS: [&str; 23] = [
    "NO_QUALIFYING_COHORT",
    "ZERO_DENOMINATOR",
    "ZERO_TOTAL_VOLUME",
    "ZERO_POST_SESSION_EXPIRY_VOLUME",
    "FLAT_HISTORY",
    "NUMERICAL_DOMAIN",
    "SUB_RESOLUTION",
    "NON_FINITE_RESULT",
    "LOG_OF_NON_POSITIVE",
    "SQRT_OF_NEGATIVE",
    "ZERO_ELIGIBLE_OI_MASS",
    "ZERO_CALL_DENOMINATOR",
    "ZERO_RV_DENOMINATOR",
    "ZERO_REFERENCE_MEAN",
    "ZERO_OPEN_INTEREST",
    "ZERO_STRADDLE_COST",
    "ZERO_PRIOR_OI_DENOMINATOR",
    "ZERO_BENCHMARK_VARIANCE",
    "FLAT_LEVEL_RANGE",
    "LOW_VEGA",
    "ONE_LISTED_STRIKE",
    "NO_TIME_VALUE",
    "ZERO_LOG_DENOMINATOR",
];
/// C-220 (fix list X88; engine D-731 (b), D-756): the engine's own limits, classed ENGINE FAULT (6.0's column) though not
/// faults of a run (`watch::ENGINE_REASONS` stays the run's): OUTSIDE_SOLVER_DOMAIN, since D-756 only a volatility
/// outside the solver's bracket [0.001, 5] (BELOW_DOMAIN, ABOVE_DOMAIN, ENDPOINT_UNSOLVED: the bracket is the solver's,
/// not the market's), and NUMERICAL_NONCONVERGENCE (D-155 state 9: a volatility that exists, not settled).
/// C-230 (fix list X98; engine D-858, the coordinator's ruling 2026-12-02): and the engine's stated limitations
/// (`ENGINE_LIMITATION_REASONS`), each a case it does not yet compute; the watch posts every published day that carries one.
pub const ENGINE_LIMITED_REASONS: [&str; 4] =
    ["OUTSIDE_SOLVER_DOMAIN", "NUMERICAL_NONCONVERGENCE", ENGINE_LIMITATION_REASONS[0], ENGINE_LIMITATION_REASONS[1]];
/// C-230: the engine's limitations by name: TWO_ADJUSTMENTS_NOT_TRANSLATED (h3-act01 `result::TWO_ADJUSTMENTS_NOT_TRANSLATED`:
/// two OCC adjustments in an ACT01 window, which the engine does not yet carry the cohort through). C-236 (fix list X120;
/// engine D-739): SMILE_SLOPE_NOT_A_PROBABILITY, a 30-day digital the engine's own fitted smile gives outside [0, 1]
/// (the definition failing, which D-739 reworks when a real day shows it: the watch posts that day).
pub const ENGINE_LIMITATION_REASONS: [&str; 2] = ["TWO_ADJUSTMENTS_NOT_TRANSLATED", "SMILE_SLOPE_NOT_A_PROBABILITY"];
/// The census class of a piece stating one of `UNDEFINED_ON_THE_DAY_REASONS` (6.0's words).
pub const UNDEFINED_ON_THE_DAY_CLASS: &str = "UNDEFINED ON THE DAY";
/// 6.0 (h), DECIDED by the owner (2026-11-28 night: "i would agree that it doesnt count"): a conditional role is
/// outside the completeness count when its condition does not hold, and those readings are reported in their own
/// column. Each row: the sensor, the reason its roles state when the condition does not hold, and the condition. The
/// tally names no role: on the first build these reasons are stated by exactly the roles 6.0 (h) names (read
/// 2026-11-29: DLM-UNUSUAL-CONTRACTS' seven volume shares; SAI-ACT01's 14 shares and dispersions and
/// SAI-ACT01-INTRADAY's shares, on the same days and assets; PATH-L03-L07's two continuation ratios; CDD-EVENTS01's event
/// anchors).
/// C-124 (engine D-585 (7)): DLM-GREEK-EXPOSURE's gamma flip, NO_SIGN_CHANGE_WITHIN_20_PERCENT. The row is for the
/// pieces counted before the role row of `CONDITIONAL_ROLE_SUFFIXES` (at the grain `role`): the engine states the reason
/// on the two flip roles only (`eng-rel2` `h5-derived/src/lib.rs:1859-1865`; its OBSERVATION cover role states nothing
/// here), and every one the store's counts hold is one of them (2,176 pieces, 1,088 bodies of each role: read-only
/// 2026-11-30). After a recount (C-121 2) the row can go.
pub const CONDITIONAL_ROLES: [(&str, &str, &str); 6] = [
    ("DLM-UNUSUAL-CONTRACTS", "NO_FLAGGED_CONTRACTS", "a share of the flagged contracts exists only when one is flagged"),
    ("DLM-GREEK-EXPOSURE", "NO_SIGN_CHANGE_WITHIN_20_PERCENT", "a gamma flip exists only when the profile changes sign inside spot +/-20%"),
    ("SAI-ACT01", "ZERO_DENOMINATOR", "a share of the qualifying trades exists only when one qualifies"),
    // the coordinator, 2026-11-29, by (h)'s own definition ("a share of a set that can be empty"): the engine states
    // ZERO_DENOMINATOR exactly when the qualifying-trade total is 0 (`h3-act01/src/intraday.rs:104-110`), and the
    // condition role (the qualified count, 0) is published
    ("SAI-ACT01-INTRADAY", "ZERO_DENOMINATOR", "a share of the qualifying trades exists only when one qualifies"),
    ("PATH-L03-L07", "ZERO_DENOMINATOR", "a continuation ratio exists only when the prior change is not zero"),
    ("CDD-EVENTS01", "NOT_APPLICABLE", "the date of the latest event exists only when one fell in the window"),
];
/// C-121 (plan line 4.12.9 (5), 6.0 (h)): the conditional roles keyed by the role, not the sensor. A continuation ratio
/// (the bounded change over the prior non-overlapping change) exists only when the prior change is not zero; VS-O04's
/// path efficiency (the ten-session total variation over the sum of its two five-session ones) only when the curve moved.
/// Each engine owner states ZERO_DENOMINATOR on exactly that role when its condition does not hold (`eng-s19`:
/// `h3-p01/src/lib.rs:558`, `h3-path/src/lib.rs:208` and `w21.rs:149`, `h3-p03/src/production.rs:120`,
/// `h3-o02/src/history.rs:272`, `h3-l01/src/history.rs:261`, `h3-o04/src/history.rs:129`); the same role withheld for any
/// other reason (NO_PRIOR_HISTORY, a missing input) is not conditional. The count states such a piece at the grain
/// `conditional` (`census::stated`, migration 0080), so the scorecard reads it outside the count without the role: each
/// row is (the sensor, the role-id suffix, the reason, the condition). Pieces counted before 0080 carry no grain of their
/// own; `CONDITIONAL_ROLES` still classes PATH-L03-L07's (on the first build every ZERO_DENOMINATOR it states, 4,636 pieces
/// in the store, is one of its two continuation ratios: read-only 2026-11-30).
/// C-124 (engine D-585 (7), census 6.0 (h)): DLM-GREEK-EXPOSURE's `gamma_flip_level` and `gamma_flip_distance` with
/// NO_SIGN_CHANGE_WITHIN_20_PERCENT. The profile is measured on spot +/-20% only and a book's gamma need not change sign
/// anywhere (a book of calls alone is positive at every spot), so a flip exists only when the profile changes sign inside
/// that grid; when it does not, the engine states this reason on both roles and publishes the profile's sign
/// (`gamma.net_conventional`). The same roles withheld for another reason (GAMMA_REPRICING_FAILED, PROVIDER_OI_INCOMPLETE,
/// an input missing) count. The cover `gamma_flip_level.unresolved_open_interest_share` is an OBSERVATION: it states
/// nothing (C-104), and the suffix does not match it.
pub const CONDITIONAL_ROLE_SUFFIXES: [(&str, &str, &str, &str); 10] = [
    ("VS-P01", ".continuation_ratio", "ZERO_DENOMINATOR", "a continuation ratio exists only when the prior change is not zero"),
    ("PATH-L01", ".continuation_ratio", "ZERO_DENOMINATOR", "a continuation ratio exists only when the prior change is not zero"),
    ("PATH-L02", ".continuation_ratio", "ZERO_DENOMINATOR", "a continuation ratio exists only when the prior change is not zero"),
    ("PATH-L03-L07", ".continuation_ratio", "ZERO_DENOMINATOR", "a continuation ratio exists only when the prior change is not zero"),
    ("VS-P03", ".continuation_ratio", "ZERO_DENOMINATOR", "a continuation ratio exists only when the prior change is not zero"),
    ("VS-O02", ".continuation_ratio", "ZERO_DENOMINATOR", "a continuation ratio exists only when the prior change is not zero"),
    ("VS-L01", ".continuation_ratio", "ZERO_DENOMINATOR", "a continuation ratio exists only when the prior change is not zero"),
    ("VS-O04", "native_expiry.path_efficiency", "ZERO_DENOMINATOR", "a path efficiency exists only when the curve moved in the ten sessions"),
    ("DLM-GREEK-EXPOSURE", "gamma_flip_level", "NO_SIGN_CHANGE_WITHIN_20_PERCENT", "a gamma flip exists only when the profile changes sign inside spot +/-20%"),
    ("DLM-GREEK-EXPOSURE", "gamma_flip_distance", "NO_SIGN_CHANGE_WITHIN_20_PERCENT", "a gamma flip exists only when the profile changes sign inside spot +/-20%"),
];
/// The grain at which the count states a piece of `CONDITIONAL_ROLE_SUFFIXES` (6.0 (h)).
pub const CONDITIONAL_GRAIN: &str = "conditional";
/// C-205 (fix list B5; 6.0: "arithmetically undefined on that day's data"): the pieces whose DEGENERATE_INPUT means exactly
/// that, each read in the engine (eng-rel4 54329fe7) where it states the reason: (the sensor, the piece id's suffix, "" for
/// every piece of the sensor, the reason, what is undefined and where). A piece of one is stated at the grain `undefined`
/// (`census::stated`, migration 0095) and is UNDEFINED ON THE DAY; the same reason anywhere else stays ABSENT. The sites
/// read and not here (C-206): every INSUFFICIENT_ELIGIBLE (a count below a minimum because members were withheld, an
/// endpoint absent, or a set empty for causes the piece does not tell apart, such as an expiry with one strike or one whose
/// other strike's row was not admitted), and the DEGENERATE_INPUT of SAI-PD01 (a zero MAD over two values or more, or over
/// the one value its 125 withheld references left), of FIELD's correlation kernels on RMT01, SUB01, SYNC01 and FDSYNC01
/// (a constant column, or fewer than two rows), of FIELD-GRP01 (a one-member group, or its pairs withheld), of
/// DLM-BETA's `beta_1y` (on a constant asset cov/var is 0, a value; withheld only by the formula through the correlation)
/// and of E17's replay owners (`UNGROUNDED_WITHHOLDINGS`). No body in the store states a piece of the table (read-only
/// 2026-12-02: DEGENERATE_INPUT only on E17's DLM-VWAP and PCR-UPATH-I01): untested until a real day. C-211 (engine D-794,
/// D-791): the engine split PD01's and the FIELD kernels' shortage off (INSUFFICIENT_ELIGIBLE), so their DEGENERATE_INPUT
/// joins the table below; GRP01 states its absences INSUFFICIENT_ELIGIBLE; `beta_250` publishes cov/var.
pub const UNDEFINED_ROLES: [(&str, &str, &str, &str); 13] = [
    ("PATH-L01", "", "DEGENERATE_INPUT", "a log return, change or continuation of validated positive bars that is not finite (`h3-path/src/lib.rs:122`, `result.rs:705`)"),
    ("PATH-L02", "", "DEGENERATE_INPUT", "a log range ratio of validated positive bars that is not finite (`h3-path/src/lib.rs:156`)"),
    ("PATH-L03-L07", "", "DEGENERATE_INPUT", "a five-session change of finite window metrics that is not finite (`h3-path/src/w21.rs:291`)"),
    ("VS-P01", "", "DEGENERATE_INPUT", "a log return or continuation of finite positive closes that is not finite (`h3-p01/src/lib.rs:439, 481`)"),
    ("DLM-BETA", "correlation_63", "DEGENERATE_INPUT", "a Pearson correlation of returns of which the asset's have no variance (`h5-derived/src/technical.rs:231`)"),
    ("DLM-BETA", "correlation_250", "DEGENERATE_INPUT", "a Pearson correlation of a series without variance over the pair's sessions (`h5-derived/src/technical.rs:872-891`; engine D-757 renamed it from `correlation_1y`; D-791: now on a constant asset, beta 0 beside it)"),
    ("FIELD-DEP01", "", "DEGENERATE_INPUT", "a pair's Pearson or Spearman on two common rows or more, one series constant (`h5-field/src/dep.rs:82`, `numerics.rs:156`)"),
    ("FIELD-MHDEP01", "", "DEGENERATE_INPUT", "a pair's Pearson or beta on two common returns or more over a variance zero to its resolution (`h5-field/src/intraday.rs:337`)"),
    // C-211 (fix list X76; engine D-794 split each from its shortage, which now states INSUFFICIENT_ELIGIBLE)
    ("SAI-PD01", "", "DEGENERATE_INPUT", "a robust z whose median absolute deviation over two eligible references or more is zero to its resolution, a flat history (`h3-pd01/src/production.rs:163-168`; under two eligible INSUFFICIENT_ELIGIBLE)"),
    ("FIELD-SYNC01", "", "DEGENERATE_INPUT", "a correlation matrix with a constant column, or a non-finite matrix or eigensystem (`h5-field/src/numerics.rs:282-375`; under two rows INSUFFICIENT_ELIGIBLE)"),
    ("FIELD-FDSYNC01", "", "DEGENERATE_INPUT", "the full-day correlation matrix with a constant column, or a non-finite matrix or eigensystem (`h5-field/src/intraday.rs:493`, `numerics.rs`; under two rows INSUFFICIENT_ELIGIBLE)"),
    ("FIELD-RMT01", "", "DEGENERATE_INPUT", "a constant column, or a non-finite spectrum (`h5-field/src/rmt.rs:268, 320`; under two rows INSUFFICIENT_ELIGIBLE)"),
    ("FIELD-SUB01", "", "DEGENERATE_INPUT", "a tied leading eigenvalue, a zero-norm restricted vector or a scale not positive (`h5-field/src/sub.rs:196-320`; a complement under two members, or no comparison formed, INSUFFICIENT_ELIGIBLE)"),
];
/// The grain at which the count states a piece of `UNDEFINED_ROLES`.
pub const UNDEFINED_GRAIN: &str = "undefined";
/// C-107 (plan line 6.0 (f), (d); engine D-573, plan line 4.6.6): the filing regimes of the company filers, outside
/// facts read from each issuer's own filings (the latest periodic report's form, 17 CFR 240.13a-11(b) and
/// 240.13a-16): a 20-F filer reports annually and furnishes its results on Form 6-K, so its quarterly-only pieces
/// (`*.sequential_difference` of CDD-FND01) and the 8-K release anchor are NOT APPLICABLE and the 6-K anchor applies;
/// every other company filer of the profile reports on Forms 10-K, 10-Q and 8-K, the converse. Each row: the asset,
/// the form, and the first day of the span the row holds for: the regime on a day is the form of the latest periodic
/// report accepted by then, and a span holds while no periodic report of another form is filed. Established (C-120) from
/// the filings lists of the engine's real company captures (`h5-company/tests/fixtures/captures`, eng-s17), each a year
/// back from its day: TSM's of 2025-07-09 (496), 2026-02-12 (601) and 2026-11-27 (921), unbroken from 2024-07-08, hold
/// its 20-Fs of 2025-04-17 and 2026-04-16 and no 10-K or 10-Q; BABA's of 2026-05-06 (896) and 921, from 2025-05-05,
/// its 20-Fs of 2025-06-26 and 2026-05-20 and none. Before those windows (BABA's 2024-07-09..2025-05-04, and each
/// issuer's latest report on 2024-07-09) Intrinio's filings list, read 2026-11-30 for 2023-01-01..2026-11-27, shows the
/// 20-Fs accepted 2024-05-23 (BABA) and 2024-04-18 (TSM) and no 10-K or 10-Q for either, as core's read of the
/// production capture 471 had. So each span starts on 2024-07-09, phase 1's first day, and holds to the newest
/// filing read (2026-11-27). Days before 2024-07-09 are not established here; a change of regime is a new row, dated by
/// the filing that shows it.
/// C-129 (fix list B6, 6.0 (f)): the fifteen domestic company filers' 10-K regime, each from its latest annual report before
/// 2024-07-09 on Intrinio's filings list (read 2026-12-01, `list_company_filings` report_type 10-K, 2023-07-01..2024-07-08:
/// AAPL 2023-11-03, AMD 2024-01-31, AMZN 2024-02-02, AVGO 2023-12-14, COIN 2024-02-15, GOOGL 2024-01-31, JPM 2024-02-16, LLY
/// 2024-02-21, META 2024-02-02, MSFT 2023-07-27, MSTR 2024-02-15, NVDA 2024-02-21, PLTR 2024-02-20, TSLA 2024-01-29, WMT
/// 2024-03-15; AAPL's to 2026-11-03), and the engine's own reading on 2024-07-09 (build 33eb278a: each states the 6-K anchor
/// NOT_APPLICABLE, its regime Form 8-K). No 20-F of theirs was looked for: a change of regime is a new row.
/// C-190 (fix list X64): BABA's and TSM's 20-F spans start on 2022-05-27, the store's first session (the option snapshots'
/// start): Intrinio's filings list, read 2026-12-02 for 2021-01-01..2024-07-08, shows 20-Fs only (BABA 2021-07-27,
/// 2022-07-26, 2023-07-21, 2024-05-23; TSM 2021-04-16, 2022-04-14, 2023-04-20, 2024-04-18) and no 10-K or 10-Q for either,
/// so each one's latest periodic report on 2022-05-27 was a 20-F. The domestic rows still start on 2024-07-09.
pub const FILING_REGIMES: [(&str, &str, &str); 17] = [
    ("BABA", "20-F", "2022-05-27"),
    ("TSM", "20-F", "2022-05-27"),
    ("AAPL", "10-K", "2024-07-09"),
    ("AMD", "10-K", "2024-07-09"),
    ("AMZN", "10-K", "2024-07-09"),
    ("AVGO", "10-K", "2024-07-09"),
    ("COIN", "10-K", "2024-07-09"),
    ("GOOGL", "10-K", "2024-07-09"),
    ("JPM", "10-K", "2024-07-09"),
    ("LLY", "10-K", "2024-07-09"),
    ("META", "10-K", "2024-07-09"),
    ("MSFT", "10-K", "2024-07-09"),
    ("MSTR", "10-K", "2024-07-09"),
    ("NVDA", "10-K", "2024-07-09"),
    ("PLTR", "10-K", "2024-07-09"),
    ("TSLA", "10-K", "2024-07-09"),
    ("WMT", "10-K", "2024-07-09"),
];

/// C-130 (fix list B7, plan line 4.6.7; 6.0 (f)): the latest insider filing (CDD-EVENTS01's `insider_filing.*`) of a foreign
/// private issuer does not apply before 2026-03-18. Until then 17 CFR 240.3a12-3(b) exempted an FPI's registered securities
/// from all of Section 16, so its directors and officers filed no Forms 3, 4 or 5. The Holding Foreign Insiders Accountable
/// Act (enacted 2025-12-18) amended Section 16(a), and the SEC's final amendments (Release 34-104903, 91 FR 10333, published
/// 2026-03-03) narrow 3a12-3(b) to Sections 16(b) and 16(c): "Section 16(a) filing requirements will apply to directors and
/// officers of FPIs beginning on March 18" (the SEC's fact sheet, read 2026-12-01); ten-percent holders of an FPI stay
/// outside 16(a) (Rule 16a-2 as amended). The SEC's exemptive order of 2026-03-05 (Release 34-104931) relieves insiders of FPIs
/// of qualifying jurisdictions only (Canada, Chile, the EEA, Korea, Switzerland, the United Kingdom: law-firm summaries; the
/// order's own PDF did not extract, its Chilean item read), which BABA (Cayman Islands) and TSM (Taiwan) are not. So for a
/// 20-F filer (`FILING_REGIMES`) every `insider_filing.*` piece is NOT APPLICABLE before `FPI_INSIDER_REPORTING_FROM` and
/// counted as any other from it; a domestic filer's are counted as before. The count states such a piece at the grain
/// `insider` (`census::stated`, migration 0086).
pub const INSIDER_ROLES: (&str, &str) = ("CDD-EVENTS01", "insider_filing.");
pub const INSIDER_GRAIN: &str = "insider";
pub const FPI_INSIDER_REPORTING_FROM: &str = "2026-03-18";

/// C-129 (fix list B6; 6.0 (d), (f); engine D-573, `h5-company/src/science/events.rs:811-821, 998-1006`): CDD-EVENTS01 states
/// the release anchor of the regime the issuer does not use NOT_APPLICABLE, the regime read from the day's own filings.
/// The count states each such anchor at a grain of its own (`census::stated`, migration 0086): (the sensor, the
/// coordinate, the grain, the regime under which it does not apply). The scorecard reads it NOT APPLICABLE when the
/// object's dated regime (`FILING_REGIMES`) is that form, and ABSENT when it is not or is not established. Until this, the
/// anchor counted CONDITIONAL with the event anchors (`CONDITIONAL_ROLES`' CDD-EVENTS01 row, keyed by sensor).
pub const REGIME_ANCHORS: [(&str, &str, &str, &str); 2] = [
    ("CDD-EVENTS01", "sec_filing.earnings_release_8k_at", "regime_8k", "20-F"),
    ("CDD-EVENTS01", "sec_filing.earnings_release_6k_at", "regime_6k", "10-K"),
];

/// C-190 (fix list X64; 6.0 (d), (f); engine D-573, `h5-company/src/science/fnd.rs` `ctx.sel.annual_filer`): CDD-FND01 states the
/// quarterly-only piece of each base (`<base>.sequential_difference`) NOT_APPLICABLE when it reads the filer as annual-only
/// from the day's own filings, and marks it so: its comparison is `CHANGE`, not legal, with the reason NOT_APPLICABLE (the
/// banking template's NOT_APPLICABLE bases state their sequential difference with no comparison). The count states such a
/// piece at a grain of its own (`census::stated`, migration 0096): (the sensor, the coordinate suffix, the grain, the regime
/// under which it does not apply). The scorecard reads it NOT APPLICABLE when the object's dated regime (`FILING_REGIMES`) is
/// that form, and ABSENT when it is not or is not established, as the release anchors (`REGIME_ANCHORS`). Until this,
/// `NOT_APPLICABLE_FACTS`' CDD-FND01 row made it NOT APPLICABLE on any filer on any day.
pub const REGIME_QUARTERLY: (&str, &str, &str, &str) = ("CDD-FND01", ".sequential_difference", "regime_10q", "20-F");

/// The form of `object`'s filing regime on `day` (`FILING_REGIMES`: the latest row on or before it), or none where the
/// table does not establish one.
pub fn filing_regime(object: &str, day: &str) -> Option<&'static str> {
    FILING_REGIMES.iter().filter(|(a, _, from)| *a == object && *from <= day).max_by_key(|(_, _, from)| *from).map(|(_, form, _)| *form)
}
/// C-105 (engine D-571, plan line 4.8.3, S6): the sensors that serve no role to readers (the engine's sensor
/// table, `vyreon-sensors/src/lib.rs:248-249`: FIELD-SUB01 and FIELD-DIM01 are `Reader::Other`). They stay outside
/// the coverage count and are reported in a private column (`Scorecard::private`), as the census reports them.
/// C-121 (plan line 4.12.9 (7)): FIELD-SUP01 likewise (`eng-s19` `vyreon-sensors/src/lib.rs:246`, `Reader::Other`): a FIELD
/// body has no schema, so `vyreon-coordinates::project` returns NotProjected for it (`lib.rs:365`, `roles` of no schema),
/// and the reader scalars and headline read only that projection (`h5-derived/src/lib.rs:2028-2050, 2071-2084`): no role of
/// it reaches a reader. Its tensor is FIELD-OPTBR01's input.
/// C-126 (fix list C1, B6; 6.0 (c), (d)): SAI-G01 and VS-Q05 are `Reader::Internal` (`vyreon-sensors/src/lib.rs:197, 218`;
/// D-101 ruling 2: computed, stored and verified, no role reaches readers whatever visibility its body carries,
/// `vyreon-coordinates/src/lib.rs:71`), so they join the private column. SAI-G01's unlisted grid cells (NOT_APPLICABLE from
/// the day's own chain, `h3-g01/src/lib.rs:319`) are no longer a question for the count.
pub const PRIVATE_SENSORS: [&str; 5] = ["FIELD-DIM01", "FIELD-SUB01", "FIELD-SUP01", "SAI-G01", "VS-Q05"];
/// The coverage gate (plan line 6.4; owner, 2026-11-29: "I think we go for 95%"): complete readings on every object.
/// It replaces C-103's floor of 80% and preferred 90%.
pub const GATE_PCT: i64 = 95;

/// 6.0 (b), (g): the declared first dates by source, beside each asset's first listed session (core's ticker spans).
/// The sensors whose readings are of options start at the asset's first option session (`core.option_listing`, C-057:
/// IBIT 2024-11-19, ETHA 2025-04-11) and never before the provider's option EOD (`core.source_coverage`); the readings
/// of the captured option prints at the declared first capture (`option_prints`, 2026-10-23, 6.0 (g)); the tape's at the
/// replay files' start (`replay_tapes`). From the census draft's Table B (its source column; the lookbacks it marks
/// MISSING are not declared here: a history statistic's start is its window's members, `before`).
/// C-123 (release audit 2026-11-30, Gemini 3.1): DLM-IV-RV and DLM-IV-TERM read the option surface (VS-IVS01; Table B
/// row 40: "IV level bounded by Option"); IBIT's pre-option readings of both state DEPENDENCY_WITHHELD (frozen projection,
/// 2024-07-09/10) and were ABSENT.
pub const OPTION_SENSORS: [&str; 48] = [
    "VS-Q01", "VS-Q02", "VS-Q03", "VS-Q04", "VS-Q05", "VS-O01", "VS-O02", "VS-O03", "VS-O04", "VS-O06", "VS-OIJ01", "VS-L01", "VS-V02",
    "VS-IVS01", "VS-V03-CURRENT", "VS-V03-MATCHED-NATIVE", "SAI-G01", "M0-ANALYTICS", "M0-IV-PROFILE", "M0-GAMMA", "M0-IV-CHANGE",
    "M0-GAMMA-CHANGE", "INT-IVSC01", "SAI-ACT01", "SAI-ACT01-INTRADAY", "INT-ACT-TV15", "SAI-EXQ01", "SAI-EXQ01-TEMPORAL", "M0-PRINT-SIZE",
    "DLM-MAX-PAIN", "DLM-ZERO-DTE", "DLM-UNUSUAL-CONTRACTS", "DLM-QUOTE-FRICTION", "DLM-OI-CENTROID", "DLM-PREMIUM-YIELD",
    "DLM-EXPECTED-MOVE", "DLM-GREEK-EXPOSURE", "DLM-IMPLIED-PROBABILITY", "DLM-GAMMA-EXPOSURE", "DLM-IV30", "DLM-PCR-OI", "DLM-PCR-VOLUME",
    "DLM-OPTIONS-VOLUME", "DLM-PCR-HISTORY", "DLM-OI-CHANGE", "DLM-IV-CONTEXT", "DLM-IV-RV", "DLM-IV-TERM",
];
pub const PRINT_SENSORS: [&str; 3] = ["SAI-EXQ01", "SAI-EXQ01-TEMPORAL", "M0-PRINT-SIZE"];
/// C-123 (release audit 2026-11-30, Codex 10 and Gemini 3.3; settlement S32, decided 2026-11-29 and built here): full-day
/// FIELD before the provider's tape start is BEFORE DATA BEGINS whatever reason the body carries: the four FIELD sensors
/// of member intraday midpoints (Table B row 36). INT-TEMP-IP01 is not one: it reads no provider feed (Table B row 26,
/// LOCAL_GOVERNANCE; its start is the asset's listing).
pub const TAPE_SENSORS: [&str; 10] = [
    "D111-TEMP01", "PCR-UPATH-I01", "PCR-UACT-I01", "PCR-UQTR-I01", "DLM-VWAP", "INT-TEMP-EVC01", "FIELD-MHDEP01", "FIELD-FDSYNC01",
    "FIELD-FDRMT01", "FIELD-FDDIM01",
];

/// C-126 (fix list C1; census Table B row "SAI-ACT01, SAI-ACT01-INTRADAY, INT-ACT-TV15", PROVEN; 6.0 (b)): Intrinio's option
/// intervals carry `trade_count: null` on every row before 2024-11-26 (`core.source_coverage` 'option_interval_trade_counts'; engine
/// D-237, `h3-act01/src/lib.rs:116-132`, observed 2026-11-15 on SPY241220C00550000). INT-ACT-TV15 is a distance between
/// count distributions only (`h3-act01/src/tv15.rs:694-712`): a reading of it before that date is BEFORE DATA BEGINS whole.
/// SAI-ACT01's and SAI-ACT01-INTRADAY's count roles are dated by role (`ROLE_STARTS`); their volume and support roles stand.
pub const COUNT_SENSORS: [&str; 1] = ["INT-ACT-TV15"];

/// C-126 (fix list C1; 6.0 (b): "first dates are declared per sensor, per role where dependencies differ"): the roles whose
/// source starts after their sensor's, each (the sensor, the roles, the source in `core.source_coverage`, the sessions of
/// it the role reads: 0 for a reading of the session itself, 5 for a five-session change, which needs both endpoints).
/// The count states such a role's piece on a day before the source's first session plus those sessions at the grain
/// `before` (`census::stated`, migration 0086), so the scorecard reads it BEFORE DATA BEGINS without the role. The roles
/// are the ones the engine withholds MISSING_REQUIRED_INPUT when the counts are undelivered (D-237, `h3-act01/src/lib.rs:
/// 148-152`, `intraday.rs:64-70`), read on the store's published bodies (read-only 2026-12-01: 61 of 64 assets on
/// 2024-09-25, supported from 2024-11-27; the five-session changes withheld through 2024-12-03 and supported by
/// 2025-02-12; Table B's "both count endpoints 2024-12-04").
pub const ROLE_STARTS: [(&str, &[&str], &str, i32); 4] = [
    ("SAI-ACT01", &ACT01_COUNT_ROLES, "option_interval_trade_counts", 0),
    ("SAI-ACT01", &["five_session_cell_tv", "five_session_expiry_tv"], "option_interval_trade_counts", 5),
    ("SAI-ACT01-INTRADAY", &ACT01_INTRADAY_COUNT_ROLES, "option_interval_trade_counts", 0),
    ("SAI-ACT01-INTRADAY", &["five_session_cell_tv"], "option_interval_trade_counts", 5),
];
const ACT01_COUNT_ROLES: [&str; 13] = [
    "call.log_moneyness.weighted_median_iqr",
    "put.log_moneyness.weighted_median_iqr",
    "call_count_share",
    "cell_hhi",
    "closing_count_share",
    "contract_cell_count_share",
    "effective_count",
    "native_expiry_count_share",
    "opening_count_share",
    "qualified_count_lower_bound",
    "reported_contracts_per_qualified_count",
    "right_count_share",
    "time_bin_count_share",
];
const ACT01_INTRADAY_COUNT_ROLES: [&str; 16] = [
    "call_count_share",
    "cell_hhi",
    "closing_count_share",
    "contract_cell_count_share",
    "effective_count",
    "native_expiry_count_share",
    "opening_count_share",
    "qualified_count_lower_bound",
    "qualified_count_lower_bound_by_time",
    "qualified_count_time_share",
    "reported_contracts_per_qualified_count",
    "right_count_share",
    "selected_lattice_time_count_share.expiry1.call",
    "selected_lattice_time_count_share.expiry1.put",
    "selected_lattice_time_count_share.expiry2.call",
    "selected_lattice_time_count_share.expiry2.put",
];
/// The grain at which the count states a piece of `ROLE_STARTS` before its role's start.
pub const BEFORE_GRAIN: &str = "before";

/// C-126 (fix list C1; 6.0 (c)): the roles the engine's sensor table keeps private whatever visibility their body carries
/// (`vyreon-sensors/src/lib.rs:198, 215`, `private_roles`; applied by `vyreon-coordinates/src/lib.rs:66-73`): provider values
/// verbatim or per-quote values that would rebuild the provider's quotes. A withheld one is stated at the grain `private`
/// (`census::stated`), as a piece of a private visibility is. So is a role in a provider-IV unit (`provider_iv*`,
/// `vyreon-coordinates/src/lib.rs:40-42, 74-79`: private whatever its body says). The sensors whose every role is private
/// (`Reader::Internal`) are `PRIVATE_SENSORS`. No withheld one is in the store (read-only 2026-12-01): untested until a
/// real day states one.
pub const ENGINE_PRIVATE_ROLES: [(&str, &str); 6] = [
    ("VS-P01", "raw_close.history"),
    ("VS-P01", "adjusted_close.history"),
    ("VS-V03-CURRENT", "call.iv.plot"),
    ("VS-V03-CURRENT", "put.iv.plot"),
    ("VS-V03-CURRENT", "call.provider_iv.plot"),
    ("VS-V03-CURRENT", "put.provider_iv.plot"),
];

/// C-127 (fix list N1; the owner's ruling of 2026-12-01: an ungrounded withholding is removed wherever it appears): the census
/// class of a piece withheld by a rule the fix list removes ([guard] lines still open), so the scorecard shows what those
/// rules still cost. A piece of it counts against coverage (it is a loss) and appears in its own column, never in ABSENT.
/// The column reaches zero once S1-S4's guard lines land. Each row: the fix-list line, the sensor ("*": any) and the reason
/// the rule alone states (the tally names no role, so only a reason no grounded path states is keyed): MULTI_TAPE (E13:
/// a security on two tapes withholds the whole capture), OFFICIAL_BAR_UNAVAILABLE on the three replay owners (E1: D111
/// retains the bar only when no session is withheld whole, `h4_d111.rs:215`), DEGENERATE_INPUT on PCR-UPATH-I01 and DLM-VWAP
/// (E17: a bin's close outside its range, `h3-temporal/src/lib.rs:226-232`, `upath.rs:186`; VWAP states the tape's reason,
/// `h5-derived/src/technical.rs:75`: on the store both state it on INDA 2024-07-17 only) and CORPORATE_ACTION_EX_DATE on
/// DLM-OI-CHANGE (E30). The other open guards state a reason grounded paths share and are not keyed: E14 (SAI-G01's
/// GAMMA_ZERO and GAMMA_UNDERFLOW cells state INSUFFICIENT_ELIGIBLE, as GLOBAL_SUPPORT_FAILED does, `h3-g01/src/result.rs:
/// 182-186`; the sensor is private), E24 (a substitution: it publishes, nothing is withheld), E35 (the epsilons end in an
/// engine fault or the surface's no-solution), E38 (ENGINE_FAULT), E39 (INSUFFICIENT_ELIGIBLE), E42 (the capture's gate
/// states the missing input) and E43 (IDENTITY_CONFLICT, stated by other identity checks too).
pub const UNGROUNDED_WITHHOLDINGS: [(&str, &str, &str); 7] = [
    ("E13", "*", "MULTI_TAPE"),
    ("E1", "PCR-UPATH-I01", "OFFICIAL_BAR_UNAVAILABLE"),
    ("E1", "PCR-UACT-I01", "OFFICIAL_BAR_UNAVAILABLE"),
    ("E1", "PCR-UQTR-I01", "OFFICIAL_BAR_UNAVAILABLE"),
    ("E17", "PCR-UPATH-I01", "DEGENERATE_INPUT"),
    ("E17", "DLM-VWAP", "DEGENERATE_INPUT"),
    ("E30", "DLM-OI-CHANGE", "CORPORATE_ACTION_EX_DATE"),
];
/// The census class of a piece of `UNGROUNDED_WITHHOLDINGS`.
pub const UNGROUNDED: &str = "WITHHELD WITHOUT A GROUND";

/// Whether a piece of `measurement` stating `reason` is withheld by a rule the fix list removes (`UNGROUNDED_WITHHOLDINGS`).
pub fn ungrounded(measurement: &str, reason: &str) -> bool {
    UNGROUNDED_WITHHOLDINGS.iter().any(|(_, m, r)| *r == reason && (*m == "*" || *m == measurement))
}

/// The objects named on a sensor's line, and the sensors named on the digest's line.
pub const WORST_OBJECTS: usize = 3;
pub const WORST_SENSORS: usize = 3;

/// A sensor counts as dark only when it was complete on at least this many objects the session before: a sensor
/// that is routinely partial, or that lives on one object (a FIELD), is not judged by this check.
pub const DARK_MIN_OBJECTS: i64 = 16;
/// "Nearly every object": this share of the objects it was complete on the session before state the same reason.
/// Nine in ten leaves room for a few assets with a state of their own that day and still needs a common cause.
pub const DARK_SHARE_PCT: i64 = 90;

/// One sensor's line of the scorecard, on one layer.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Sensor {
    pub measurement_id: String,
    /// "base", "day-local" or "history".
    pub layer: String,
    pub sessions: i64,
    /// Objects with a reading in the count.
    pub objects: i64,
    /// Readings in the count (PUBLISHED, ABSENT, UNDEFINED ON THE DAY, ENGINE FAULT) and the complete ones.
    pub readings: i64,
    pub complete: i64,
    /// Readings with a cause of each class (a reading with several appears in each).
    pub absent: i64,
    pub undefined: i64,
    pub engine_fault: i64,
    /// C-127 (fix list N1): readings with a piece WITHHELD WITHOUT A GROUND (`UNGROUNDED_WITHHOLDINGS`), in the count.
    pub ungrounded: i64,
    /// Readings with a piece NOT APPLICABLE, BEFORE DATA BEGINS (outside the count when withheld whole for it).
    pub not_applicable: i64,
    pub before: i64,
    /// Readings with a conditional role whose condition did not hold, and with a withheld private role (6.0 (h), (c)).
    pub conditional: i64,
    pub private_roles: i64,
    /// Objects whose complete readings are under the gate.
    pub under_gate: i64,
    /// Up to `WORST_OBJECTS` objects with a reading that is not complete, the lowest share first: (object,
    /// complete readings, readings).
    pub worst: Vec<(String, i64, i64)>,
    /// The reason stated on the most incomplete readings.
    pub reason: Option<String>,
}

/// The scorecard: the sessions read, the revisions left out because their withholdings are not counted yet, and each
/// sensor on each layer, the worst first.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Scorecard {
    pub sessions: i64,
    pub uncounted: i64,
    pub sensors: Vec<Sensor>,
    /// C-105: the `PRIVATE_SENSORS` read, outside the count (no gate, no digest line), by name.
    pub private: Vec<Sensor>,
}

impl Scorecard {
    /// The sensors (on a layer) with a reading in the count and every object at the gate or more. C-123 (release audit
    /// 2026-11-30, core 5): a sensor with no reading in the count (every reading outside it, BEFORE DATA BEGINS or NOT
    /// APPLICABLE) is not judged: it was counted at the gate (the print sensors on any day before 2026-10-23).
    pub fn at_gate(&self) -> usize {
        self.sensors.iter().filter(|s| s.objects > 0 && s.under_gate == 0).count()
    }
    /// The sensors (on a layer) with a reading in the count: those the gate judges.
    pub fn judged(&self) -> usize {
        self.sensors.iter().filter(|s| s.objects > 0).count()
    }
    /// " (N not judged: no reading in the count)" when a sensor has none, else nothing.
    pub fn not_judged(&self) -> String {
        match self.sensors.len() - self.judged() {
            0 => String::new(),
            n => format!(" ({n} not judged: no reading in the count)"),
        }
    }
    /// Readings in the count and complete readings, over every counted sensor.
    pub fn totals(&self) -> (i64, i64) {
        self.sensors.iter().fold((0, 0), |(n, c), s| (n + s.readings, c + s.complete))
    }
}

/// A share in percent, cut (never rounded up) to one decimal: 94.96% reads "94.9", not "95.0".
pub fn pct(complete: i64, readings: i64) -> String {
    if readings <= 0 {
        return "-".to_owned();
    }
    let tenths = complete * 1000 / readings;
    format!("{}.{}", tenths / 10, tenths % 10)
}

/// A share in whole percent, cut the same way.
fn whole_pct(complete: i64, readings: i64) -> i64 {
    if readings <= 0 { 0 } else { complete * 100 / readings }
}

/// What the scorecard is computed from, read in one statement (`PROJECTION`): the revisions' readings counted per
/// layer, sensor and object; the stated pieces of the counted revisions, one per object; and the declared starts.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct Projection {
    pub sessions: i64,
    pub uncounted: i64,
    /// C-123 (release audit 2026-11-30, core 6): the revisions left out because not counted yet, by (session, layer).
    #[serde(default)]
    pub uncounted_layers: Vec<(String, String)>,
    /// The store's first published base session (C-106's store start), if any.
    pub store_first: Option<String>,
    /// (layer, measurement, object, readings)
    pub readings: Vec<(String, String, String, i64)>,
    /// (layer, measurement, sessions)
    pub sensor_sessions: Vec<(String, String, i64)>,
    /// (session, layer, measurement, readings): the readings of each session (the canary's lines by day)
    #[serde(default)]
    pub day_readings: Vec<(String, String, String, i64)>,
    /// (revision, session, layer, measurement, object, grain, reason)
    pub pieces: Vec<(i64, String, String, String, String, String, String)>,
    /// Each asset's first listed session, its first option session, and the sources' first dates.
    pub listed: BTreeMap<String, String>,
    pub options: BTreeMap<String, String>,
    pub sources: BTreeMap<String, String>,
    /// The trading calendar, ascending.
    pub calendar: Vec<String>,
    /// C-123 (release audit 2026-11-30, core.agy 1): the readings on a day before a declared first date, by layer,
    /// measurement and object (`Early`); `source_before` decides which dates bind a sensor. None in a projection read
    /// before this field (its readings with no stated piece cannot be placed in time).
    #[serde(default)]
    pub early: Option<Vec<Early>>,
    /// The same by session (`DayEarly`).
    #[serde(default)]
    pub day_early: Option<Vec<DayEarly>>,
}

/// One line of `Projection::early`, read from the statement's array: (layer, measurement, object, before the asset's
/// listing, before its option listing, before the provider's option EOD, before the first print capture, before the
/// replay tapes, readings, before the option trade counts). C-126 (fix list C1): the trade counts' flag is last, so a
/// projection read before it (nine elements) is read with it false.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct Early {
    pub layer: String,
    pub measurement: String,
    pub object: String,
    pub listed: bool,
    pub options: bool,
    pub option_eod: bool,
    pub prints: bool,
    pub tapes: bool,
    pub readings: i64,
    #[serde(default)]
    pub counts: bool,
}

/// One line of `Projection::day_early`: (session, layer, measurement, the dates as `Early`, readings, the counts' flag).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct DayEarly {
    pub day: String,
    pub layer: String,
    pub measurement: String,
    pub listed: bool,
    pub options: bool,
    pub option_eod: bool,
    pub prints: bool,
    pub tapes: bool,
    pub readings: i64,
    #[serde(default)]
    pub counts: bool,
}

impl Early {
    fn before(&self) -> [bool; 6] {
        [self.listed, self.options, self.option_eod, self.prints, self.tapes, self.counts]
    }
}

impl DayEarly {
    fn before(&self) -> [bool; 6] {
        [self.listed, self.options, self.option_eod, self.prints, self.tapes, self.counts]
    }
}

/// Which revisions a scorecard reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Revisions<'a> {
    /// The profile's PUBLISHED revisions of every layer: of the sessions `range` (every session when None), of the
    /// rows `build` computed (every row when None; a row a later build carried forward is the build's that computed
    /// it, C-098 13), published by `now` and after `since` (None: whenever).
    Published { range: Option<(&'a str, &'a str)>, build: Option<&'a str>, now: Option<&'a str>, since: Option<&'a str> },
    /// C-110 (plan line 5.7, the canary): build `build`'s latest revision of each layer of each of `days`, PUBLISHED
    /// or SUPERSEDED (a canary's days supersede the last good build's, whose revisions are then read as they stood).
    OfBuild { build: &'a str, days: &'a [String] },
}

/// The one statement a scorecard is read with. $1 the profile; $2, $3 the range; $4 the computing build; $5 now; $6
/// since; $7 the build of `Revisions::OfBuild` (NULL for `Published`); $8 its days. Its answer is one JSON document,
/// a `Projection`.
pub const PROJECTION: &str = "
WITH kept AS MATERIALIZED (
        SELECT d.revision_id, d.represented_date, d.engine_build,
               CASE WHEN d.base_revision IS NULL THEN 'base' WHEN d.day_local THEN 'day-local' ELSE 'history' END AS layer,
               EXISTS (SELECT FROM core.withheld_counted k WHERE k.revision_id = d.revision_id) AS counted
        FROM vyreon.day_revision d
        WHERE d.profile_id = $1
          AND CASE WHEN $7::text IS NULL
                   THEN d.state = 'PUBLISHED'
                        AND ($2::text IS NULL OR d.represented_date >= $2::text::date)
                        AND ($3::text IS NULL OR d.represented_date <= $3::text::date)
                        AND ($5::text IS NULL OR d.published_at <= $5::text::timestamptz)
                        AND ($6::text IS NULL OR d.published_at > $6::text::timestamptz)
                   ELSE d.engine_build = $7 AND d.represented_date::text = ANY($8::text[]) AND d.state IN ('PUBLISHED', 'SUPERSEDED')
                        AND d.revision_id = (SELECT max(x.revision_id) FROM vyreon.day_revision x
                                             WHERE x.engine_build = d.engine_build AND x.represented_date = d.represented_date AND x.profile_id = d.profile_id
                                               AND x.state IN ('PUBLISHED', 'SUPERSEDED') AND (x.base_revision IS NULL) = (d.base_revision IS NULL)
                                               AND x.day_local = d.day_local)
              END),
     r AS MATERIALIZED (
        SELECT k.layer, m.measurement_id, m.object_id, k.represented_date
        FROM kept k JOIN vyreon.measurement m ON m.revision_id = k.revision_id AND m.represented_date = k.represented_date
        WHERE k.counted
          AND ($4::text IS NULL
               OR COALESCE((SELECT o.engine_build FROM vyreon.day_revision o WHERE o.revision_id = m.carried_from_revision), k.engine_build) = $4)),
     p AS (
        SELECT w.revision_id, k.represented_date::text AS day, k.layer, w.measurement_id, o AS object_id, w.grain, w.reason
        FROM kept k JOIN core.tally w USING (revision_id), unnest(w.objects) o
        WHERE k.counted
          AND ($4::text IS NULL OR EXISTS (
                SELECT FROM vyreon.measurement m
                WHERE m.revision_id = w.revision_id AND m.represented_date = k.represented_date AND m.measurement_id = w.measurement_id AND m.object_id = o
                  AND COALESCE((SELECT x.engine_build FROM vyreon.day_revision x WHERE x.revision_id = m.carried_from_revision), k.engine_build) = $4))),
     lst AS (SELECT m.asset_key AS object_id, min(lower(t.during)) AS first
             FROM core.member m JOIN core.ticker_span t USING (security_id) WHERE m.profile_id = $1 GROUP BY 1),
     e AS MATERIALIZED (
        SELECT r.represented_date::text AS day, r.layer, r.measurement_id, r.object_id,
               COALESCE(r.represented_date < l.first, false) AS bl, COALESCE(r.represented_date < o.first_session, false) AS bo,
               COALESCE(r.represented_date < (SELECT first_date FROM core.source_coverage WHERE source = 'option_eod'), false) AS be,
               COALESCE(r.represented_date < (SELECT first_date FROM core.source_coverage WHERE source = 'option_prints'), false) AS bp,
               COALESCE(r.represented_date < (SELECT first_date FROM core.source_coverage WHERE source = 'replay_tapes'), false) AS bt,
               COALESCE(r.represented_date < (SELECT first_date FROM core.source_coverage WHERE source = 'option_interval_trade_counts'), false) AS bc
        FROM r LEFT JOIN lst l ON l.object_id = r.object_id LEFT JOIN core.option_listing o ON o.asset_key = r.object_id)
SELECT json_build_object(
    'sessions', (SELECT count(DISTINCT represented_date) FROM kept WHERE counted),
    'uncounted', (SELECT count(*) FROM kept WHERE NOT counted),
    'uncounted_layers', COALESCE((SELECT json_agg(json_build_array(represented_date::text, layer) ORDER BY represented_date, layer) FROM kept WHERE NOT counted), '[]'),
    'store_first', (SELECT min(represented_date)::text FROM vyreon.day_revision WHERE profile_id = $1 AND state = 'PUBLISHED' AND base_revision IS NULL),
    'readings', COALESCE((SELECT json_agg(json_build_array(layer, measurement_id, object_id, n) ORDER BY layer, measurement_id, object_id)
                          FROM (SELECT layer, measurement_id, object_id, count(*) AS n FROM r GROUP BY 1, 2, 3) x), '[]'),
    'sensor_sessions', COALESCE((SELECT json_agg(json_build_array(layer, measurement_id, n) ORDER BY layer, measurement_id)
                                 FROM (SELECT layer, measurement_id, count(DISTINCT represented_date) AS n FROM r GROUP BY 1, 2) x), '[]'),
    'day_readings', COALESCE((SELECT json_agg(json_build_array(day, layer, measurement_id, n) ORDER BY day, layer, measurement_id)
                              FROM (SELECT represented_date::text AS day, layer, measurement_id, count(*) AS n FROM r GROUP BY 1, 2, 3) x), '[]'),
    'pieces', COALESCE((SELECT json_agg(json_build_array(revision_id, day, layer, measurement_id, object_id, grain, reason)
                                        ORDER BY revision_id, measurement_id, object_id, grain, reason) FROM p), '[]'),
    'listed', COALESCE((SELECT json_object_agg(asset_key, first) FROM (SELECT m.asset_key, min(lower(t.during))::text AS first
                                                                        FROM core.member m JOIN core.ticker_span t USING (security_id)
                                                                        WHERE m.profile_id = $1 GROUP BY 1) x), '{}'),
    'options', COALESCE((SELECT json_object_agg(asset_key, first_session::text) FROM core.option_listing), '{}'),
    'sources', COALESCE((SELECT json_object_agg(source, first_date::text) FROM core.source_coverage), '{}'),
    'calendar', COALESCE((SELECT json_agg(session::text ORDER BY session) FROM core.session), '[]'),
    'early', COALESCE((SELECT json_agg(json_build_array(layer, measurement_id, object_id, bl, bo, be, bp, bt, n, bc) ORDER BY layer, measurement_id, object_id, bl, bo, be, bp, bt, bc)
                       FROM (SELECT layer, measurement_id, object_id, bl, bo, be, bp, bt, bc, count(*) AS n FROM e WHERE bl OR bo OR be OR bp OR bt OR bc GROUP BY 1, 2, 3, 4, 5, 6, 7, 8, 9) x), '[]'),
    'day_early', COALESCE((SELECT json_agg(json_build_array(day, layer, measurement_id, bl, bo, be, bp, bt, n, bc) ORDER BY day, layer, measurement_id, bl, bo, be, bp, bt, bc)
                           FROM (SELECT day, layer, measurement_id, bl, bo, be, bp, bt, bc, count(*) AS n FROM e WHERE bl OR bo OR be OR bp OR bt OR bc GROUP BY 1, 2, 3, 4, 5, 6, 7, 8, 9) x), '[]'))::text";

/// Reads the projection of `which` for `profile` (one statement).
pub async fn project(c: &impl GenericClient, profile: &str, which: Revisions<'_>) -> Result<Projection, String> {
    let (range, build, now, since, of, days): (Option<(&str, &str)>, Option<&str>, Option<&str>, Option<&str>, Option<&str>, Vec<String>) = match which {
        Revisions::Published { range, build, now, since } => (range, build, now, since, None, Vec::new()),
        Revisions::OfBuild { build, days } => (None, None, None, None, Some(build), days.to_vec()),
    };
    let (first, last) = (range.map(|r| r.0), range.map(|r| r.1));
    // C-110 (measured read-only on production, 2026-11-29): the planner's cost estimate sends this statement to JIT
    // compilation, which took 7.9 s of 9.3 s for 14 sessions with a build; without it 1.2 s (the whole store 3.6 s). It
    // holds for the caller's transaction (every caller reads in one); outside one it is a warning and nothing else.
    c.batch_execute("SET LOCAL jit = off").await.map_err(db)?;
    let text: String = c.query_one(PROJECTION, &[&profile, &first, &last, &build, &now, &since, &of, &days]).await.map_err(db)?.get(0);
    serde_json::from_str(&text).map_err(|e| format!("the scorecard's projection is not what it should be: {e}"))
}

/// The census class of one stated piece of a reading of `measurement` of `object` on `day` (6.0, in this order: an
/// engine fault is always said; then a piece before the data begins (by its sensor's dates, or its role's: the grain
/// `before`); a withholding without a ground (C-127); an M0 axis's expiry (C-150, `EXPIRY_FACTS`); a conditional role; a private role; undefined (by its reason, or at the grain `undefined`, C-205); not applicable by an
/// outside fact; else absent).
pub fn piece_class(p: &Projection, day: &str, measurement: &str, object: &str, grain: &str, reason: &str) -> &'static str {
    if crate::watch::ENGINE_REASONS.contains(&reason) || ENGINE_LIMITED_REASONS.contains(&reason) {
        return ENGINE_FAULT;
    }
    if grain == BEFORE_GRAIN || before(p, day, measurement, object, reason) {
        return BEFORE_DATA_BEGINS;
    }
    if ungrounded(measurement, reason) {
        return UNGROUNDED;
    }
    if grain == INSIDER_GRAIN && filing_regime(object, day) == Some("20-F") && day < FPI_INSIDER_REPORTING_FROM {
        return NOT_APPLICABLE;
    }
    if let Some((_, _, _, form)) = REGIME_ANCHORS.iter().chain([REGIME_QUARTERLY].iter()).find(|(_, _, g, _)| *g == grain) {
        return if filing_regime(object, day) == Some(*form) { NOT_APPLICABLE } else { ABSENT };
    }
    if grain == crate::stream_census::AXIS_EXPIRY {
        return NOT_APPLICABLE;
    }
    if grain == CONDITIONAL_GRAIN || CONDITIONAL_ROLES.iter().any(|(m, r, _)| *m == measurement && *r == reason) {
        return CONDITIONAL;
    }
    if grain == "private" || grain == crate::stream_census::AXIS_PRIVATE {
        return PRIVATE;
    }
    if grain == UNDEFINED_GRAIN || UNDEFINED_ON_THE_DAY_REASONS.contains(&reason) {
        return UNDEFINED_ON_THE_DAY_CLASS;
    }
    if NOT_APPLICABLE_REASONS.contains(&reason) && NOT_APPLICABLE_FACTS.iter().any(|(m, _)| *m == measurement) {
        return NOT_APPLICABLE;
    }
    if REGIME_NOT_APPLICABLE.iter().any(|(m, r, form, _)| *m == measurement && *r == reason && filing_regime(object, day) == Some(*form)) {
        return NOT_APPLICABLE;
    }
    ABSENT
}

/// 6.0 BEFORE DATA BEGINS, by the declared first dates: `day` is before the asset's first listed session; or before its
/// sensor's source starts (`OPTION_SENSORS` at the asset's first option session and the provider's option EOD,
/// `PRINT_SENSORS` at the first print capture, `TAPE_SENSORS` at the replay files); or the piece is a history
/// statistic with nothing eligible (`history_census::HISTORY_REASONS`) whose window has no member (C-106, H12: no
/// session of the calendar from the latest of the store's first session, the asset's listing and, for a reading of
/// options, its first option session, to before `day`; whatever the window's length, it has a member exactly when
/// such a session exists).
pub fn before(p: &Projection, day: &str, measurement: &str, object: &str, reason: &str) -> bool {
    if starts_before(p, day, measurement, object) {
        return true;
    }
    if reason == NO_PRIOR_HISTORY {
        if let Some((_, basis, n)) = LOOKBACKS.iter().find(|(m, _, _)| *m == measurement) {
            return lookback_before(p, day, object, *basis, *n);
        }
    }
    if crate::history_census::HISTORY_REASONS.contains(&reason) {
        let Some(store) = &p.store_first else { return false };
        let mut start = store.as_str();
        if let Some(l) = p.listed.get(object) {
            start = start.max(l.as_str());
        }
        if crate::history_census::OPTION_OWNERS.contains(&measurement) {
            if let Some(o) = p.options.get(object) {
                start = start.max(o.as_str());
            }
        }
        // the first calendar session on or after the start; no member when `day` is on or before it
        let at = p.calendar.partition_point(|s| s.as_str() < start);
        return p.calendar.get(at).is_none_or(|first| day <= first.as_str());
    }
    false
}

/// The engine's reason for a role whose window reaches before its series' start (C-128).
pub const NO_PRIOR_HISTORY: &str = "NO_PRIOR_HISTORY";

/// The start a lookback of `LOOKBACKS` counts from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Basis {
    /// The asset's first daily bar (its first listed session, core's ticker spans).
    Bar,
    /// The option history's start: the latest of the provider's option snapshots and the asset's option listing.
    Option,
    /// The tape history's start: the latest of the replay files and the asset's listing.
    Tape,
}

/// C-128 (fix list C1, census Table B's lookbacks; 6.0 (b): "each keeps the raw source date, the lookback and the first
/// eligible session apart"): the sensors whose roles state NO_PRIOR_HISTORY while their window reaches before the series'
/// start, each (the sensor, the start, n): on a session k sessions after the start (k = 0 on it) a role states it when k
/// is under n, the largest window of the sensor's roles that states it. Read in the engine (eng-rel4 1ec95a6e): VS-P01 6
/// (the reference bounds, `h3-p01/src/lib.rs:444-491`), PATH-L01 11 and PATH-L02 10 (the continuation, `h3-path/src/
/// lib.rs:126-210`), PATH-L03-L07 31 (`w21.rs:266-283`), VS-P03 42 (W42, `h3-p03/src/production.rs:69-70`), VS-P07 63
/// (`h3-p07/src/production.rs:155-168`), SAI-PD01 22 (H21's reference bounds, `h3-pd01/src/production.rs:298-318`);
/// VS-L01, VS-O02, VS-O04 10 (`h3-l01/src/history_production.rs:142-186`, `h3-o02/src/history.rs:259-271`,
/// `h3-o04/src/history_production.rs:163-229`) and VS-OIJ01 5 (`h3-oij01/src/history_production.rs:129-135`) from the
/// option history's start (`vyreon-cli/src/split.rs:296-361`); INT-TEMP-EVC01 1 (`h3-temporal/src/evc01_result.rs:93-101`).
/// Such a piece on a session under n of its start is BEFORE DATA BEGINS; after it, NO_PRIOR_HISTORY is ABSENT (the
/// reference roles state it whenever no member is eligible, an adjustment day's included). Not here: the FIELD owners
/// (their panel is a calendar axis, `h3-asset/src/h5_field_panel.rs:10-17`, so a start is not established) and CDD-FND01
/// (fiscal periods, not sessions).
pub const LOOKBACKS: [(&str, Basis, usize); 12] = [
    ("VS-P01", Basis::Bar, 6),
    ("PATH-L01", Basis::Bar, 11),
    ("PATH-L02", Basis::Bar, 10),
    ("PATH-L03-L07", Basis::Bar, 31),
    ("VS-P03", Basis::Bar, 42),
    ("VS-P07", Basis::Bar, 63),
    ("SAI-PD01", Basis::Bar, 22),
    ("VS-L01", Basis::Option, 10),
    ("VS-O02", Basis::Option, 10),
    ("VS-O04", Basis::Option, 10),
    ("VS-OIJ01", Basis::Option, 5),
    ("INT-TEMP-EVC01", Basis::Tape, 1),
];

/// Whether `day` is under `n` sessions of `object`'s start on `basis` (none known: not before).
fn lookback_before(p: &Projection, day: &str, object: &str, basis: Basis, n: usize) -> bool {
    let listed = p.listed.get(object).map(String::as_str);
    let start = match basis {
        Basis::Bar => listed,
        Basis::Option => [p.sources.get("option_snapshots").map(String::as_str), p.options.get(object).map(String::as_str)].into_iter().flatten().max(),
        Basis::Tape => [p.sources.get("replay_tapes").map(String::as_str), listed].into_iter().flatten().max(),
    };
    let Some(start) = start else { return false };
    let at = p.calendar.partition_point(|s| s.as_str() < start);
    p.calendar.get(at + n).is_none_or(|first| day < first.as_str())
}

/// Whether a reading of `measurement` is before its declared first date, given which of the six dates its day is before
/// (the asset's listing, its option listing, the provider's option EOD, the first print capture, the replay tapes, the
/// option trade counts; the order of `Early::before`).
pub fn source_before(measurement: &str, [listed, options, option_eod, prints, tapes, counts]: [bool; 6]) -> bool {
    listed
        || (OPTION_SENSORS.contains(&measurement) && (options || option_eod))
        || (PRINT_SENSORS.contains(&measurement) && prints)
        || (TAPE_SENSORS.contains(&measurement) && tapes)
        || (COUNT_SENSORS.contains(&measurement) && counts)
}

/// 6.0 (b), (g): a reading of `measurement` of `object` on `day` is before the declared first date of the sensor for the
/// asset (`source_before`, by the projection's dates). C-123 (release audit 2026-11-30, core.agy 1, core 5): such a
/// reading is BEFORE DATA BEGINS whole, outside the count, whatever grain its pieces state and whether it states any:
/// the start is judged before the pieces, but for an engine fault, which is always said (6.0 (a)): a reading with one
/// stays in the count. Until then only a reading withheld at the slot's grain was left out, so
/// IBIT's pre-option readings withheld role by role (36 option sensors) counted as complete.
pub fn starts_before(p: &Projection, day: &str, measurement: &str, object: &str) -> bool {
    let earlier = |start: Option<&String>| start.is_some_and(|s| day < s.as_str());
    source_before(
        measurement,
        [
            earlier(p.listed.get(object)),
            earlier(p.options.get(object)),
            earlier(p.sources.get("option_eod")),
            earlier(p.sources.get("option_prints")),
            earlier(p.sources.get("replay_tapes")),
            earlier(p.sources.get("option_interval_trade_counts")),
        ],
    )
}

/// The scorecard of a projection: every reading classed by 6.0, counted per sensor and layer for every object.
pub fn classify(p: &Projection) -> Scorecard {
    // the pieces of each reading: (layer, measurement, object, revision) -> (its day, [(class, reason, slot)])
    let mut by_reading: BTreeMap<(&str, &str, &str, i64), (&str, Vec<(&'static str, &str, bool)>)> = BTreeMap::new();
    for (rev, day, layer, m, o, grain, reason) in &p.pieces {
        let class = piece_class(p, day, m, o, grain, reason);
        by_reading.entry((layer.as_str(), m.as_str(), o.as_str(), *rev)).or_insert_with(|| (day.as_str(), Vec::new())).1.push((class, reason, grain == "slot"));
    }
    #[derive(Default)]
    struct Per {
        readings: i64,
        out: i64,
        incomplete: i64,
        reasons: BTreeMap<String, i64>,
    }
    let mut per: BTreeMap<(&str, &str, &str), Per> = BTreeMap::new();
    let mut sensors: BTreeMap<(&str, &str), Sensor> = BTreeMap::new();
    for (layer, m, o, n) in &p.readings {
        per.entry((layer.as_str(), m.as_str(), o.as_str())).or_default().readings += n;
        sensors.entry((layer.as_str(), m.as_str())).or_insert_with(|| Sensor { measurement_id: m.clone(), layer: layer.clone(), ..Sensor::default() });
    }
    for ((layer, m, o, _), (day, pieces)) in &by_reading {
        let Some(s) = sensors.get_mut(&(*layer, *m)) else { continue };
        let has = |c: &str| pieces.iter().any(|x| x.0 == c);
        let whole = |c: &str| pieces.iter().any(|x| x.0 == c && x.2);
        let e = per.entry((layer, m, o)).or_default();
        // C-123: before the sensor's declared start the reading is BEFORE DATA BEGINS whole (`starts_before`); the
        // projection's `early` counts every such reading, with a stated piece or not (a projection without it: this one).
        // An engine fault is always said (6.0 (a), `piece_class`'s order): such a reading stays in the count
        if starts_before(p, day, m, o) {
            if has(ENGINE_FAULT) {
                if p.early.is_some() {
                    e.out -= 1;
                    s.before -= 1;
                }
            } else {
                if p.early.is_none() {
                    e.out += 1;
                    s.before += 1;
                }
                continue;
            }
        }
        s.not_applicable += i64::from(has(NOT_APPLICABLE));
        s.before += i64::from(has(BEFORE_DATA_BEGINS));
        s.conditional += i64::from(has(CONDITIONAL));
        s.private_roles += i64::from(has(PRIVATE));
        // withheld whole for a reason outside the count: the reading is not counted (C-103's rule, kept)
        if whole(NOT_APPLICABLE) || whole(BEFORE_DATA_BEGINS) {
            e.out += 1;
            continue;
        }
        let counting: Vec<&(&str, &str, bool)> = pieces.iter().filter(|x| COUNTING.contains(&x.0)).collect();
        if counting.is_empty() {
            continue;
        }
        e.incomplete += 1;
        s.absent += i64::from(has(ABSENT));
        s.undefined += i64::from(has(UNDEFINED_ON_THE_DAY_CLASS));
        s.engine_fault += i64::from(has(ENGINE_FAULT));
        s.ungrounded += i64::from(has(UNGROUNDED));
        for reason in counting.iter().map(|x| x.1).collect::<BTreeSet<&str>>() {
            *e.reasons.entry(reason.to_owned()).or_default() += 1;
        }
    }
    for x in p.early.iter().flatten() {
        if source_before(&x.measurement, x.before()) {
            let Some(s) = sensors.get_mut(&(x.layer.as_str(), x.measurement.as_str())) else { continue };
            s.before += x.readings;
            per.entry((x.layer.as_str(), x.measurement.as_str(), x.object.as_str())).or_default().out += x.readings;
        }
    }
    let sessions: BTreeMap<(&str, &str), i64> = p.sensor_sessions.iter().map(|(l, m, n)| ((l.as_str(), m.as_str()), *n)).collect();
    let mut reasons: BTreeMap<(&str, &str), BTreeMap<String, i64>> = BTreeMap::new();
    let mut low: BTreeMap<(&str, &str), Vec<(String, i64, i64)>> = BTreeMap::new();
    for ((layer, m, o), e) in &per {
        let Some(s) = sensors.get_mut(&(*layer, *m)) else { continue };
        let counted = e.readings - e.out;
        if counted <= 0 {
            continue;
        }
        let complete = counted - e.incomplete;
        s.objects += 1;
        s.readings += counted;
        s.complete += complete;
        if complete * 100 < counted * GATE_PCT {
            s.under_gate += 1;
        }
        if complete < counted {
            low.entry((layer, m)).or_default().push((o.to_string(), complete, counted));
        }
        for (r, n) in &e.reasons {
            *reasons.entry((layer, m)).or_default().entry(r.clone()).or_default() += n;
        }
    }
    let mut card = Scorecard { sessions: p.sessions, uncounted: p.uncounted, ..Scorecard::default() };
    for ((layer, m), mut s) in sensors {
        s.sessions = sessions.get(&(layer, m)).copied().unwrap_or(0);
        if let Some(mut l) = low.remove(&(layer, m)) {
            // the lowest share first (compared exactly, as cross products), then by name
            l.sort_by(|a, b| (a.1 as i128 * b.2 as i128).cmp(&(b.1 as i128 * a.2 as i128)).then_with(|| a.0.cmp(&b.0)));
            l.truncate(WORST_OBJECTS);
            s.worst = l;
        }
        s.reason = reasons.get(&(layer, m)).and_then(|r| r.iter().max_by(|a, b| a.1.cmp(b.1).then_with(|| b.0.cmp(a.0))).map(|(k, _)| k.clone()));
        if s.readings == 0 && s.not_applicable == 0 && s.before == 0 {
            continue;
        }
        if PRIVATE_SENSORS.contains(&m) {
            card.private.push(s);
        } else {
            card.sensors.push(s);
        }
    }
    // the worst first: the largest share of its objects under the gate, then the lowest share of complete readings
    // (both compared exactly, as cross products), then by name and layer. C-123: a sensor not judged (no reading in the
    // count: 0 of 0) goes after every judged one; compared as a cross product it equalled every share, which is no
    // total order (with the whole-reading rule the canary's report on the first build's ten days panicked in the sort)
    card.sensors.sort_by(|a, b| {
        (a.objects == 0)
            .cmp(&(b.objects == 0))
            .then_with(|| (b.under_gate as i128 * a.objects as i128).cmp(&(a.under_gate as i128 * b.objects as i128)))
            .then_with(|| (a.complete as i128 * b.readings as i128).cmp(&(b.complete as i128 * a.readings as i128)))
            .then_with(|| a.measurement_id.cmp(&b.measurement_id))
            .then_with(|| a.layer.cmp(&b.layer))
    });
    card.private.sort_by(|a, b| a.measurement_id.cmp(&b.measurement_id).then_with(|| a.layer.cmp(&b.layer)));
    card
}

/// One session's readings by the census, over the counted sensors (the private sensors left out, C-105).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Day {
    pub day: String,
    /// The layers read that session ("base", "day-local", "history").
    pub layers: Vec<String>,
    pub readings: i64,
    pub complete: i64,
    pub absent: i64,
    pub undefined: i64,
    pub engine_fault: i64,
    pub ungrounded: i64,
    pub not_applicable: i64,
    pub before: i64,
    pub conditional: i64,
    pub private_roles: i64,
}

/// C-111 (plan line 5.7): the census by session, from the same pieces and classes as `classify`.
pub fn by_day(p: &Projection) -> Vec<Day> {
    let mut days: BTreeMap<&str, Day> = BTreeMap::new();
    for (day, layer, m, n) in &p.day_readings {
        if PRIVATE_SENSORS.contains(&m.as_str()) {
            continue;
        }
        let d = days.entry(day).or_insert_with(|| Day { day: day.clone(), ..Day::default() });
        if !d.layers.contains(layer) {
            d.layers.push(layer.clone());
        }
        d.readings += n;
    }
    let mut by_reading: BTreeMap<(&str, &str, &str, i64), (&str, Vec<(&'static str, bool)>)> = BTreeMap::new();
    for (rev, day, layer, m, o, grain, reason) in &p.pieces {
        if PRIVATE_SENSORS.contains(&m.as_str()) {
            continue;
        }
        let class = piece_class(p, day, m, o, grain, reason);
        by_reading.entry((layer.as_str(), m.as_str(), o.as_str(), *rev)).or_insert_with(|| (day.as_str(), Vec::new())).1.push((class, grain == "slot"));
    }
    for x in p.day_early.iter().flatten() {
        if PRIVATE_SENSORS.contains(&x.measurement.as_str()) || !source_before(&x.measurement, x.before()) {
            continue;
        }
        if let Some(d) = days.get_mut(x.day.as_str()) {
            d.readings -= x.readings;
            d.before += x.readings;
        }
    }
    for ((_, m, o, _), (day, pieces)) in &by_reading {
        let Some(d) = days.get_mut(day) else { continue };
        // C-123: a reading before its sensor's declared start is BEFORE DATA BEGINS whole, but an engine fault (`classify`)
        if starts_before(p, day, m, o) {
            if pieces.iter().any(|x| x.0 == ENGINE_FAULT) {
                if p.day_early.is_some() {
                    d.readings += 1;
                    d.before -= 1;
                }
            } else {
                if p.day_early.is_none() {
                    d.readings -= 1;
                    d.before += 1;
                }
                continue;
            }
        }
        let has = |c: &str| pieces.iter().any(|x| x.0 == c);
        d.not_applicable += i64::from(has(NOT_APPLICABLE));
        d.before += i64::from(has(BEFORE_DATA_BEGINS));
        d.conditional += i64::from(has(CONDITIONAL));
        d.private_roles += i64::from(has(PRIVATE));
        if pieces.iter().any(|x| x.1 && (x.0 == NOT_APPLICABLE || x.0 == BEFORE_DATA_BEGINS)) {
            d.readings -= 1;
            continue;
        }
        if COUNTING.iter().any(|c| has(c)) {
            d.complete -= 1;
            d.absent += i64::from(has(ABSENT));
            d.undefined += i64::from(has(UNDEFINED_ON_THE_DAY_CLASS));
            d.engine_fault += i64::from(has(ENGINE_FAULT));
            d.ungrounded += i64::from(has(UNGROUNDED));
        }
    }
    days.into_values()
        .map(|mut d| {
            d.complete += d.readings;
            d.layers.sort();
            d
        })
        .collect()
}

/// The scorecard of `profile`'s published revisions (`Revisions::Published`). One statement.
pub async fn read(c: &impl GenericClient, profile: &str, range: Option<(&str, &str)>, build: Option<&str>, now: Option<&str>) -> Result<Scorecard, String> {
    Ok(classify(&project(c, profile, Revisions::Published { range, build, now, since: None }).await?))
}

/// `read` for the command, in one snapshot under the watch's limits for a counting statement.
pub async fn scorecard(client: &Client, profile: &str, range: Option<(&str, &str)>, build: Option<&str>) -> Result<Scorecard, String> {
    client.batch_execute("BEGIN ISOLATION LEVEL REPEATABLE READ READ ONLY").await.map_err(db)?;
    let read = read(client, profile, range, build, None).await;
    let ended = client.batch_execute("ROLLBACK").await.map_err(db);
    let read = read?;
    ended?;
    Ok(read)
}

/// The command's first line: what was read, what was left out, and the sensors at the gate.
pub fn header(card: &Scorecard, range: Option<(&str, &str)>, build: Option<&str>) -> String {
    let sessions = |n: i64| if n == 1 { "1 published session".to_owned() } else { format!("{} published sessions", crate::progress::thousands(n)) };
    let mut text = format!("{}: {} read", range.map_or_else(|| "every session".to_owned(), |(a, b)| format!("{a}..{b}")), sessions(card.sessions));
    if let Some(b) = build {
        text.push_str(&format!(" (build {b})"));
    }
    if card.uncounted > 0 {
        text.push_str(&format!(", {} left out (not counted yet)", if card.uncounted == 1 { "1 revision".to_owned() } else { format!("{} revisions", crate::progress::thousands(card.uncounted)) }));
    }
    let (n, c) = card.totals();
    text.push_str(&format!(
        "; {} of {} sensors (by layer) at {GATE_PCT}% or more complete readings on every object, the gate (plan 6.4){}; {}% of {} readings complete (census, plan 6.0)",
        card.at_gate(),
        card.judged(),
        card.not_judged(),
        pct(c, n),
        crate::progress::thousands(n)
    ));
    if !card.private.is_empty() {
        let names: BTreeSet<&str> = card.private.iter().map(|s| s.measurement_id.as_str()).collect();
        text.push_str(&format!("; outside the count (private column): {}", names.into_iter().collect::<Vec<_>>().join(", ")));
    }
    text
}

/// C-105: the private column's heading, printed before its lines.
pub const PRIVATE_HEADING: &str = "# private column (served to no reader; outside the coverage count)";

/// The command's column names, tab-separated like its lines.
pub const COLUMNS: &str = "measurement\tlayer\tsessions\tobjects\treadings\tcomplete\tcomplete_pct\tabsent\tundefined_on_the_day\tengine_fault\twithheld_without_a_ground\tnot_applicable\tbefore_data_begins\tconditional\tprivate_roles\tobjects_under_95\tworst_objects\tcommonest_reason";

/// One sensor as the command prints it (tab-separated; "-" for nothing).
pub fn sensor_line(s: &Sensor) -> String {
    let worst: Vec<String> = s.worst.iter().map(|(o, c, n)| format!("{o} {}%", pct(*c, *n))).collect();
    format!(
        "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
        s.measurement_id,
        s.layer,
        s.sessions,
        s.objects,
        s.readings,
        s.complete,
        pct(s.complete, s.readings),
        s.absent,
        s.undefined,
        s.engine_fault,
        s.ungrounded,
        s.not_applicable,
        s.before,
        s.conditional,
        s.private_roles,
        s.under_gate,
        if worst.is_empty() { "-".to_owned() } else { worst.join(", ") },
        s.reason.as_deref().unwrap_or("-")
    )
}

/// The digest's line: "Coverage (census, plan 6.0): 71 of 86 sensors at the 95% gate on every asset (plan 6.4); worst:
/// CDD-MACRO01 (0%, 64 of 64 assets under), ...". None when no counted session holds a reading.
pub fn digest_line(card: &Scorecard) -> Option<String> {
    if card.sensors.is_empty() {
        return None;
    }
    let mut line = format!("Coverage (census, plan 6.0): {} of {} sensors at the {GATE_PCT}% gate on every asset (plan 6.4){}", card.at_gate(), card.judged(), card.not_judged());
    let worst: Vec<String> = card
        .sensors
        .iter()
        .filter(|s| s.under_gate > 0)
        .take(WORST_SENSORS)
        .map(|s| {
            let layer = if s.layer == "base" { String::new() } else { format!(", {}", s.layer) };
            format!("{} ({}%, {} of {} assets under{layer})", crate::runview::said(&s.measurement_id), whole_pct(s.complete, s.readings), s.under_gate, s.objects)
        })
        .collect();
    if !worst.is_empty() {
        line.push_str(&format!("; worst: {}", worst.join(", ")));
    }
    if card.uncounted > 0 {
        line.push_str(&format!(" ({} not counted yet)", if card.uncounted == 1 { "1 published revision".to_owned() } else { format!("{} published revisions", crate::progress::thousands(card.uncounted)) }));
    }
    Some(line)
}

/// `read` at `now` (and after `since`) in a savepoint of its own under the watch's limits for a counting statement
/// (`watch::TALLY_LIMITS`): a failure is logged and gives None (the post goes on without it).
pub async fn read_limited(c: &mut impl GenericClient, profile: &str, range: Option<(&str, &str)>, now: &str, since: Option<&str>, what: &str) -> Option<Scorecard> {
    let read = match c.transaction().await {
        Ok(tx) => {
            let r = match tx.batch_execute(crate::watch::TALLY_LIMITS).await {
                Ok(()) => project(&tx, profile, Revisions::Published { range, build: None, now: Some(now), since }).await.map(|p| classify(&p)),
                Err(e) => Err(db(e)),
            };
            let _ = tx.rollback().await;
            r
        }
        Err(e) => Err(db(e)),
    };
    match read {
        Ok(card) => Some(card),
        Err(e) => {
            eprintln!("vyreon-core: {what} was not read (it goes on without it): {e}");
            None
        }
    }
}

/// The digest's coverage line at `now` (`read_limited`): a failure is logged and says nothing (the digest goes on).
pub async fn digest_block(c: &mut impl GenericClient, profile: &str, now: &str) -> Option<String> {
    read_limited(c, profile, None, now, None, "the digest's coverage line").await.and_then(|card| digest_line(&card))
}

/// A sensor that went dark across assets and has not published again.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dark {
    pub measurement_id: String,
    /// The reason stated on the objects it was lost on, the session it went dark.
    pub reason: String,
    /// The session it went dark, and the last published session of the same unbroken run of sessions.
    pub since: String,
    pub latest: String,
    /// Published sessions from `since` to `latest`.
    pub sessions: i64,
    /// The objects it was complete on the session before, and how many of them stated the reason on `since`.
    pub was_complete: i64,
    pub lost: i64,
}

/// The sensors of `profile` dark at `now`, by measurement and the session it began.
///
/// Sessions are compared by the date they represent, never by when they were published (the backfill publishes
/// many eras at once): a session is compared with the trading session before it in the calendar, and only when
/// both have published revisions whose withholdings are counted. C-110 (plan line 5.3): every layer is read (the base,
/// the day-local and the history revision), and a piece outside the census's count is not a loss (a reason of
/// `NOT_APPLICABLE_REASONS`, a conditional role whose condition did not hold, a private role). A sensor went dark on
/// session T when it was complete on at least `DARK_MIN_OBJECTS` objects on the session before and at least
/// `DARK_SHARE_PCT` of those objects state one same reason on T. It stays dark while, on the last published session of
/// the unbroken run of published sessions from T, that share of those objects is still not complete; when the run's
/// last session is complete again on more than the rest, nothing is returned for it (the problem resolves). Of
/// several onsets of a sensor in one run, the latest is the one said.
///
/// C-110 (plan line 5.3: "the went-dark alert quiet during a backfill of history"): only a run that reaches the
/// store's newest counted session is said: a sensor dark now. An episode inside history a backfill publishes (its run
/// ends before the newest session) is the scorecard's to show, not an alert.
///
/// What a block's first session lacks is never compared with a session not published yet, and a session at the
/// start of the store has none before it. Read from the counts and the rows' keys only; the pieces are told
/// apart by their reason (the counts do not name a role or a coordinate).
///
/// C-123 (release audit 2026-11-30, core.agy 10.1, 10.2): a sensor still dark is read on the newest session of the run
/// on which its own layer is counted: a session's base and day-local revisions are counted hours or days before its
/// ordered pass publishes the history revision, and a history sensor read there found nothing withheld and resolved.
/// An engine NOT_APPLICABLE is outside the count only for the sensors a declared fact stands behind
/// (`NOT_APPLICABLE_FACTS`, 6.0 (d), as `piece_class`); anywhere else it is a loss.
pub async fn dark(c: &impl GenericClient, profile: &str, now: &str) -> Result<Vec<Dark>, String> {
    let not_applicable: Vec<&str> = NOT_APPLICABLE_FACTS.iter().map(|(m, _)| *m).collect();
    let conditional: Vec<String> = CONDITIONAL_ROLES.iter().map(|(m, r, _)| format!("{m}|{r}")).collect();
    let rows = c
        .query(
            "WITH rev AS (SELECT d.revision_id, d.represented_date AS day,
                                 CASE WHEN d.base_revision IS NULL THEN 'base' WHEN d.day_local THEN 'day-local' ELSE 'history' END AS layer,
                                 EXISTS (SELECT FROM core.withheld_counted k WHERE k.revision_id = d.revision_id) AS counted
                          FROM vyreon.day_revision d
                          WHERE d.state = 'PUBLISHED' AND d.profile_id = $1 AND d.published_at <= $2::text::timestamptz),
                  -- the counted pieces that are losses: outside the census's count are not (C-110)
                  tally AS MATERIALIZED (SELECT w.* FROM core.tally w JOIN rev USING (revision_id)
                                         WHERE w.grain NOT IN ('private', 'conditional', 'before') AND w.measurement_id || '|' || w.reason <> ALL($6::text[])),
                  pub AS (SELECT day FROM rev GROUP BY day HAVING bool_and(counted)),
                  cal AS (SELECT s.session AS day, p.day IS NOT NULL AS has,
                                 count(*) FILTER (WHERE p.day IS NULL) OVER (ORDER BY s.session) AS island
                          FROM core.session s LEFT JOIN pub p ON p.day = s.session
                          WHERE s.session BETWEEN (SELECT min(day) FROM pub) AND (SELECT max(day) FROM pub)),
                  run AS MATERIALIZED (SELECT day, lag(day) OVER (PARTITION BY island ORDER BY day) AS prev, max(day) OVER (PARTITION BY island) AS last
                                       FROM cal WHERE has),
                  -- a reason stated on enough objects of a session to matter, less what the session before stated
                  -- the same way on the same objects (the routine withholdings, which lose nothing)
                  fresh AS (SELECT u.day, u.prev, u.last, r.layer, w.measurement_id, w.reason, cardinality(w.objects) AS n
                            FROM run u JOIN rev r ON r.day = u.day JOIN tally w ON w.revision_id = r.revision_id
                                 LEFT JOIN rev rp ON rp.day = u.prev
                                 LEFT JOIN tally wp ON wp.revision_id = rp.revision_id AND wp.measurement_id = w.measurement_id
                                                                 AND wp.grain = w.grain AND wp.reason = w.reason AND wp.objects @> w.objects
                            WHERE u.prev IS NOT NULL AND NOT (w.reason = 'NOT_APPLICABLE' AND w.measurement_id = ANY($3::text[]))
                            GROUP BY u.day, u.prev, u.last, r.layer, w.revision_id, w.measurement_id, w.grain, w.reason, w.objects
                            HAVING bool_and(wp.revision_id IS NULL)),
                  cand AS (SELECT day, prev, last, layer, measurement_id, reason FROM fresh
                           GROUP BY 1, 2, 3, 4, 5, 6 HAVING sum(n) * 100 >= $4::bigint * $5::bigint),
                  -- the objects complete on the session before
                  base AS (SELECT c.*,
                                  (SELECT array_agg(DISTINCT m.object_id)
                                   FROM rev rp JOIN vyreon.measurement m ON m.revision_id = rp.revision_id AND m.represented_date = rp.day
                                   WHERE rp.day = c.prev AND m.measurement_id = c.measurement_id
                                     AND NOT EXISTS (SELECT FROM rev rq JOIN tally wq ON wq.revision_id = rq.revision_id
                                                     WHERE rq.day = c.prev AND wq.measurement_id = c.measurement_id
                                                       AND (NOT (wq.reason = 'NOT_APPLICABLE' AND wq.measurement_id = ANY($3::text[])) OR wq.grain = 'slot')
                                                       AND m.object_id = ANY(wq.objects))) AS was
                           FROM cand c),
                  lost AS (SELECT b.*,
                                  (SELECT count(DISTINCT o) FROM rev r JOIN tally w ON w.revision_id = r.revision_id, unnest(w.objects) o
                                   WHERE r.day = b.day AND w.measurement_id = b.measurement_id AND w.reason = b.reason AND o = ANY(b.was)) AS lost
                           FROM base b WHERE cardinality(b.was) >= $4::bigint),
                  onset AS (SELECT DISTINCT ON (measurement_id, last) * FROM lost
                            WHERE lost * 100 >= cardinality(was) * $5::bigint
                            ORDER BY measurement_id, last, day DESC, lost DESC, reason),
                  seen AS (SELECT o.*, (SELECT max(r.day) FROM rev r WHERE r.layer = o.layer AND r.counted AND r.day BETWEEN o.day AND o.last) AS seen
                           FROM onset o),
                  still AS (SELECT o.*,
                                   (SELECT count(DISTINCT x) FROM rev r JOIN tally w ON w.revision_id = r.revision_id, unnest(w.objects) x
                                    WHERE r.day = o.seen AND r.layer = o.layer AND w.measurement_id = o.measurement_id
                                      AND NOT (w.reason = 'NOT_APPLICABLE' AND w.measurement_id = ANY($3::text[])) AND x = ANY(o.was)) AS dark_now,
                                   (SELECT count(*) FROM run u WHERE u.day BETWEEN o.day AND o.last) AS sessions
                            FROM seen o)
             SELECT measurement_id, reason, day::text, last::text, sessions, cardinality(was)::bigint, lost
             FROM still WHERE dark_now * 100 >= cardinality(was) * $5::bigint AND last = (SELECT max(day) FROM pub) ORDER BY 1, 3",
            &[&profile, &now, &not_applicable, &DARK_MIN_OBJECTS, &DARK_SHARE_PCT, &conditional],
        )
        .await
        .map_err(db)?;
    Ok(rows
        .iter()
        .map(|r| Dark { measurement_id: r.get(0), reason: r.get(1), since: r.get(2), latest: r.get(3), sessions: r.get(4), was_complete: r.get(5), lost: r.get(6) })
        .collect())
}

/// The dark sensors as last read and kept (`core.sensor_dark`), for the watch's check: it holds the problems'
/// lock, under which no measurement is read (`watch::post_once`; audit round w, 4).
pub async fn dark_kept(c: &impl GenericClient, profile: &str) -> Result<Vec<Dark>, String> {
    let rows = c
        .query(
            "SELECT measurement_id, reason, since::text, latest::text, sessions, was_complete, lost FROM core.sensor_dark WHERE profile_id = $1 ORDER BY 1, 3",
            &[&profile],
        )
        .await
        .map_err(db)?;
    Ok(rows
        .iter()
        .map(|r| Dark { measurement_id: r.get(0), reason: r.get(1), since: r.get(2), latest: r.get(3), sessions: r.get(4), was_complete: r.get(5), lost: r.get(6) })
        .collect())
}

/// Reads the dark sensors at `now` (`dark`) and keeps them for the check, in one transaction of its own under the
/// watch's limits for a counting statement. The watch runs it each minute after its counting
/// (`watch::tick_within`), outside the problems' lock. The read is skipped while what it reads from stands as it
/// did at the last one (`core.sensor_dark_read`: the published base revisions, the revisions counted and the
/// calendar's sessions), so a minute in which nothing was published or counted costs one small statement.
pub async fn refresh_dark(c: &mut impl GenericClient, profile: &str, now: &str) -> Result<(), String> {
    let tx = c.transaction().await.map_err(db)?;
    tx.batch_execute(crate::watch::TALLY_LIMITS).await.map_err(db)?;
    let stands: String = tx
        .query_one(
            "SELECT concat_ws(' ', (SELECT count(*) FROM core.session),
                              (SELECT concat_ws(' ', count(*), max(d.revision_id), count(k.revision_id), max(k.counted_at))
                               FROM vyreon.day_revision d LEFT JOIN core.withheld_counted k USING (revision_id)
                               WHERE d.state = 'PUBLISHED' AND d.profile_id = $1 AND d.published_at <= $2::text::timestamptz))",
            &[&profile, &now],
        )
        .await
        .map_err(db)?
        .get(0);
    let stood: Option<String> = tx.query_opt("SELECT stands FROM core.sensor_dark_read WHERE profile_id = $1", &[&profile]).await.map_err(db)?.map(|r| r.get(0));
    if stood.as_deref() != Some(stands.as_str()) {
        let read = dark(&tx, profile, now).await?;
        if read != dark_kept(&tx, profile).await? {
            tx.execute("DELETE FROM core.sensor_dark WHERE profile_id = $1", &[&profile]).await.map_err(db)?;
            for d in &read {
                tx.execute(
                    "INSERT INTO core.sensor_dark (profile_id, measurement_id, reason, since, latest, sessions, was_complete, lost)
                     VALUES ($1, $2, $3, $4::text::date, $5::text::date, $6, $7, $8)",
                    &[&profile, &d.measurement_id, &d.reason, &d.since, &d.latest, &d.sessions, &d.was_complete, &d.lost],
                )
                .await
                .map_err(db)?;
            }
        }
        tx.execute(
            "INSERT INTO core.sensor_dark_read (profile_id, stands, read_at) VALUES ($1, $2, $3::text::timestamptz)
             ON CONFLICT (profile_id) DO UPDATE SET stands = EXCLUDED.stands, read_at = EXCLUDED.read_at",
            &[&profile, &stands, &now],
        )
        .await
        .map_err(db)?;
    }
    tx.commit().await.map_err(db)
}

/// A dark sensor in plain words, one line: "Sensor went dark: CDD-MACRO01 is withheld (invalid required input)
/// on 64 of the 64 assets it was complete on the session before, since Nov 24, 2026 (4 sessions so far, the
/// latest Nov 27, 2026)".
pub fn dark_summary(d: &Dark) -> String {
    let so_far = if d.sessions <= 1 {
        "1 session so far".to_owned()
    } else {
        format!("{} sessions so far, the latest {}", crate::progress::thousands(d.sessions), crate::progress::span(&d.latest, &d.latest))
    };
    format!(
        "Sensor went dark: {} is withheld ({}) on {} of the {} assets it was complete on the session before, since {} ({so_far})",
        crate::runview::said(&d.measurement_id),
        crate::runview::reason_words(&d.reason),
        d.lost,
        d.was_complete,
        crate::progress::span(&d.since, &d.since)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The real episode of 2026-11-24..27 (CDD-MACRO01 withheld for INVALID_REQUIRED_INPUT on all 64 assets, four
    /// sessions, C-103 2): its line, and the alert as the channel carries it.
    // Origin (real failure): real episode 2026-11-24..27: CDD-MACRO01 withheld INVALID_REQUIRED_INPUT on all 64 assets four sessions, said by nothing (C-103 2)
    #[test]
    fn a_dark_sensor_reads_in_plain_words() {
        let mut d = Dark { measurement_id: "CDD-MACRO01".into(), reason: "INVALID_REQUIRED_INPUT".into(), since: "2026-11-24".into(), latest: "2026-11-24".into(), sessions: 1, was_complete: 64, lost: 64 };
        assert_eq!(
            dark_summary(&d),
            "Sensor went dark: CDD-MACRO01 is withheld (invalid required input) on 64 of the 64 assets it was complete on the session before, since Nov 24, 2026 (1 session so far)"
        );
        (d.latest, d.sessions) = ("2026-11-27".into(), 4);
        let summary = dark_summary(&d);
        assert!(summary.ends_with("since Nov 24, 2026 (4 sessions so far, the latest Nov 27, 2026)"), "{summary}");
    }
}
