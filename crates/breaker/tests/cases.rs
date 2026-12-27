//! The one test program for the breaker (X3), the case writer's part. The lead joins it with the
//! builders' own line (`build_cases.rs`) when the cases are brought in. It calls only the public
//! interface fixed in `docs/plans/BREAKER_MILESTONE_1_TASKS_2026-12-20.md`, section 4.1, with
//! addenda 1 to 5 (among them `LineFacts::glue_pieces`, `Scheme::is_set_at_natural_width` and
//! `answer::Place`), and uses nothing but the breaker, Numbers and the standard library.
//!
//! **How a test reports.** Every case names the rule and the statement it proves (X4). A test
//! walks a named list of cases and fails once at the end, naming every failing case (X1, X2).
//! The seeded scans name the first few failing draws and count the rest. Random input comes
//! from fixed seeds (X12).
//!
//! **What the files hold.**
//!
//! - `request_text.rs` reads the text form the tables write a request in; `seen.rs` reads what
//!   a build gives back into plain values a case can compare.
//! - `first_fit_reckoning.rs` is task T12, the case writer's own first fit from the brief's rule.
//! - `first_fit_cases.rs`, `exact_cases.rs`, `exact_line_cases.rs`, `exact_cost_cases.rs`,
//!   `refusal_cases.rs`, `name_cases.rs`, `setting_cases.rs` and `long_cases.rs` are task T13's
//!   named cases; `first_fit_scan.rs` holds first fit to T12 and to the checker on seeded
//!   draws from `draws.rs`.
//! - `test_scheme.rs` and `test_scheme_cases.rs` are the first part of task T14.
//! - `answer_writer.rs` is task T15.
//! - `whole_paragraph.rs` works out what a whole-paragraph answer must be, from the checker and
//!   T12. `whole_paragraph_cases.rs`, `search_limit_cases.rs` and `search_long_cases.rs` are task
//!   T16's named cases, and `search_scan.rs` its seeded scan, on draws from `search_draws.rs`.
//! - `tries_cases.rs` and `improve_cases.rs` hold addendum 4's second try, `third_try_cases.rs` and
//!   the seeded `split_scan.rs` its third, and `wide_draws.rs` the draws of words too wide for
//!   their lines. `checker.rs`, `checker_sums.rs`, `checker_ways.rs` and `checker_splits.rs` are
//!   the checker of task T11, and `checker_cases.rs` its own cases. It was written apart from these cases; the case
//!   writer brought both into line with addenda 4 and 5.
//! - `letter_cases.rs` and the seeded `letter_scan.rs` hold addendum 5, how letters give, on draws
//!   given letters by `letter_draws.rs`. `letter_places.rs` works out where each piece must stand.
//! - `search_scheme.rs` and `search_scheme_cases.rs` are the rest of task T14, with T16's cases
//!   that need a scheme of the case writer's own.
//!
//! Every expected answer was worked by the case writer from the brief, apart from either build;
//! the method is in `docs/proofs/BREAKER_CASE_NOTES.md` (X7).

#[path = "cases/answer_writer.rs"]
mod answer_writer;
#[path = "cases/build_cases.rs"]
mod build_cases;
#[path = "cases/build_whole_paragraph_cases.rs"]
mod build_whole_paragraph_cases;
#[path = "cases/checker.rs"]
mod checker;
#[path = "cases/checker_cases.rs"]
mod checker_cases;
#[path = "cases/checker_splits.rs"]
mod checker_splits;
#[path = "cases/checker_sums.rs"]
mod checker_sums;
#[path = "cases/checker_ways.rs"]
mod checker_ways;
#[path = "cases/draws.rs"]
mod draws;
#[path = "cases/exact_cases.rs"]
mod exact_cases;
#[path = "cases/exact_cost_cases.rs"]
mod exact_cost_cases;
#[path = "cases/exact_line_cases.rs"]
mod exact_line_cases;
#[path = "cases/first_fit_cases.rs"]
mod first_fit_cases;
#[path = "cases/first_fit_reckoning.rs"]
mod first_fit_reckoning;
#[path = "cases/first_fit_scan.rs"]
mod first_fit_scan;
#[path = "cases/improve_cases.rs"]
mod improve_cases;
#[path = "cases/letter_cases.rs"]
mod letter_cases;
#[path = "cases/letter_draws.rs"]
mod letter_draws;
#[path = "cases/letter_places.rs"]
mod letter_places;
#[path = "cases/letter_scan.rs"]
mod letter_scan;
#[path = "cases/long_cases.rs"]
mod long_cases;
#[path = "cases/name_cases.rs"]
mod name_cases;
#[path = "cases/refusal_cases.rs"]
mod refusal_cases;
#[path = "cases/request_text.rs"]
mod request_text;
#[path = "cases/search_draws.rs"]
mod search_draws;
#[path = "cases/search_limit_cases.rs"]
mod search_limit_cases;
#[path = "cases/search_long_cases.rs"]
mod search_long_cases;
#[path = "cases/search_scan.rs"]
mod search_scan;
#[path = "cases/search_scheme.rs"]
mod search_scheme;
#[path = "cases/search_scheme_cases.rs"]
mod search_scheme_cases;
#[path = "cases/seeded.rs"]
mod seeded;
#[path = "cases/seen.rs"]
mod seen;
#[path = "cases/setting_cases.rs"]
mod setting_cases;
#[path = "cases/split_scan.rs"]
mod split_scan;
#[path = "cases/test_scheme.rs"]
mod test_scheme;
#[path = "cases/test_scheme_cases.rs"]
mod test_scheme_cases;
#[path = "cases/third_try_cases.rs"]
mod third_try_cases;
#[path = "cases/tries_cases.rs"]
mod tries_cases;
#[path = "cases/whole_paragraph.rs"]
mod whole_paragraph;
#[path = "cases/whole_paragraph_cases.rs"]
mod whole_paragraph_cases;
#[path = "cases/wide_draws.rs"]
mod wide_draws;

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
