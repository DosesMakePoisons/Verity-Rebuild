//! Named cases for Numbers, written from the ruled brief (`docs/briefs/NUMBERS_BRIEF.md`) by
//! the case writer, who has not seen either build. They call only the public interface fixed
//! in `docs/plans/NUMBERS_PLAN.md`, section 2, and use nothing but Numbers and the standard
//! library (guide H14). Every case names the rule and the statement it proves (X4); each test
//! walks a named list and fails once at the end, naming every failing case (X1, X2). Every
//! expected number is written out in its case and was worked again by the case writer with
//! exact arithmetic of its own (X7). Random input comes from fixed seeds (X12).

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
#[path = "cases/decimal_rounding_cases.rs"]
mod decimal_rounding_cases;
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
