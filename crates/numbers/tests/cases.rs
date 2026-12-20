//! The one test program for Numbers (X3). Cargo builds it from this file and the case files
//! below. It calls only the public interface fixed in `docs/plans/NUMBERS_PLAN.md`, section 2,
//! and uses nothing but Numbers and the standard library (guide H14).
//!
//! **How a test reports.** Every case names the rule and the statement it proves (X4). Most
//! tests walk a named list of cases and fail once at the end, naming every failing case
//! (X1, X2). Some name fewer than every failure. For example, the three tests in
//! `decimal_scan.rs` each walk many pairs of decimals against a rule and fail on the number of
//! pairs that differ, naming the first few. Random input comes from fixed seeds (X12).
//!
//! **What the files hold.**
//!
//! - **The named cases** are written from the ruled brief (`docs/briefs/NUMBERS_BRIEF.md`),
//!   not from the build. Most expected results are written out in their case. Some files
//!   compute theirs with `exact.rs`, the case writer's own exact working.
//! - **The exact decimal files.** `decimal_cases.rs`, `decimal_sum_cases.rs` and
//!   `decimal_edge_cases.rs` write out every expected result. `decimal_scan.rs` computes its
//!   own, as its opening comment explains. The rows added to `decimal_cases.rs` come from the
//!   brief, five of them on pairs supplied without their answers. The rows of
//!   `decimal_sum_cases.rs` and `decimal_edge_cases.rs` were aimed at described wrong builds,
//!   some on supplied pairs. All of them give their expected answers independently of the
//!   scan.
//! - **`build_cases.rs` and `build_failure_cases.rs`** are the builders' own checks, not the
//!   case writer's.
//! - **The line operations** (brief 3.9). `line_badness_cases.rs` and `line_share_cases.rs`
//!   read their rows from `fixtures/line_badness.cases` and `fixtures/line_share.cases`.
//!   `line_scan.rs` holds the two seeded scans, with their draws in `line_draws.rs` and the
//!   reckoning they are held to in `line_reckoning.rs`; `line_control_cases.rs` shows that
//!   reckoning can fail. Their method is in `docs/proofs/NUMBERS_LINE_CASE_NOTES.md`.
//!
//! The record of who wrote which cases, and what each had seen, is in
//! `docs/plans/NUMBERS_DECIMAL_CASES_NOTES.md` for the exact decimal files.

#[path = "cases/angle_cases.rs"]
mod angle_cases;
#[path = "cases/build_cases.rs"]
mod build_cases;
#[path = "cases/build_failure_cases.rs"]
mod build_failure_cases;
#[path = "cases/cancel_cases.rs"]
mod cancel_cases;
#[path = "cases/child_count_cases.rs"]
mod child_count_cases;
#[path = "cases/child_grid_cases.rs"]
mod child_grid_cases;
#[path = "cases/crossing_cases.rs"]
mod crossing_cases;
#[path = "cases/decimal_cases.rs"]
mod decimal_cases;
#[path = "cases/decimal_edge_cases.rs"]
mod decimal_edge_cases;
#[path = "cases/decimal_rounding_cases.rs"]
mod decimal_rounding_cases;
#[path = "cases/decimal_scan.rs"]
mod decimal_scan;
#[path = "cases/decimal_scan_pairs.rs"]
mod decimal_scan_pairs;
#[path = "cases/decimal_sum_cases.rs"]
mod decimal_sum_cases;
#[path = "cases/double_cases.rs"]
mod double_cases;
#[path = "cases/double_limit_cases.rs"]
mod double_limit_cases;
#[path = "cases/double_scan.rs"]
mod double_scan;
#[path = "cases/exact.rs"]
mod exact;
#[path = "cases/fallback_cases.rs"]
mod fallback_cases;
#[path = "cases/fault_cases.rs"]
mod fault_cases;
#[path = "cases/fault_draws.rs"]
mod fault_draws;
#[path = "cases/fault_sample_cases.rs"]
mod fault_sample_cases;
#[path = "cases/general_cases.rs"]
mod general_cases;
#[path = "cases/interface_cases.rs"]
mod interface_cases;
#[path = "cases/interface_scan.rs"]
mod interface_scan;
#[path = "cases/length_cases.rs"]
mod length_cases;
#[path = "cases/line_badness_cases.rs"]
mod line_badness_cases;
#[path = "cases/line_control_cases.rs"]
mod line_control_cases;
#[path = "cases/line_draws.rs"]
mod line_draws;
#[path = "cases/line_reckoning.rs"]
mod line_reckoning;
#[path = "cases/line_scan.rs"]
mod line_scan;
#[path = "cases/line_share_cases.rs"]
mod line_share_cases;
#[path = "cases/no_double_cases.rs"]
mod no_double_cases;
#[path = "cases/numeric_boundary_cases.rs"]
mod numeric_boundary_cases;
#[path = "cases/placement_cases.rs"]
mod placement_cases;
#[path = "cases/ratio_cases.rs"]
mod ratio_cases;
#[path = "cases/refusal_cases.rs"]
mod refusal_cases;
#[path = "cases/repeat_cases.rs"]
mod repeat_cases;
#[path = "cases/rounding_cases.rs"]
mod rounding_cases;
#[path = "cases/rounding_table_cases.rs"]
mod rounding_table_cases;
#[path = "cases/seeded.rs"]
mod seeded;
#[path = "cases/support.rs"]
mod support;
#[path = "cases/trait_cases.rs"]
mod trait_cases;
#[path = "cases/turn_cases.rs"]
mod turn_cases;
#[path = "cases/walk_cases.rs"]
mod walk_cases;

use std::fmt::Debug;

/// Notes the case called `case` as failing when `got` is not `want`.
fn expect<T: PartialEq + Debug>(failures: &mut Vec<String>, case: &str, got: &T, want: &T) {
    if got != want {
        failures.push(format!("{case}: got {got:?}, want {want:?}"));
    }
}

/// Fails the test once, naming every failing case (X2).
fn finish(failures: &[String]) {
    assert!(
        failures.is_empty(),
        "{} failing cases: {}",
        failures.len(),
        failures.join(" | ")
    );
}
