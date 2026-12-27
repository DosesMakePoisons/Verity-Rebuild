//! The builder's own checks of the whole-paragraph search. They go through the public
//! interface only, and read a request's words as `build_cases.rs` does. Each case names the
//! rule or reading it checks (X4), and each test fails once, naming every failing case (X2).

use verity_breaker::answer::{Answer, FallbackReason, Method};

use crate::build_cases::{
    broken, exact_answer, finish, placed, rows_of, table, tested, tested_places,
};

/// The fixture holding the tables of these checks.
const TABLES: &str = include_str!("../fixtures/build_whole_paragraph.cases");

#[test]
fn whole_paragraph() {
    table("whole paragraph", &rows_of(TABLES, "exact"), broken);
}

#[test]
fn whole_paragraph_places() {
    table("whole paragraph places", &rows_of(TABLES, "places"), placed);
}

#[test]
fn whole_paragraph_test_scheme() {
    let cases = rows_of(TABLES, "test_scheme");
    table("whole paragraph test scheme", &cases, tested);
}

#[test]
fn highest_order_shares() {
    let cases = rows_of(TABLES, "highest_order");
    table("highest order", &cases, tested_places);
}

// Reading 27 asks no give of a line that fits exactly, but its facts must still be stated: one
// more glue than a length can hold the stretch of is refused, by both ways of searching.
#[test]
fn stretch_past_a_length() {
    let line = |way: &str, glues: usize| {
        let glues = "g0,137438953472 ".repeat(glues);
        broken(&format!("{way} w100 b50 {glues}b50"))
    };
    let cases = [
        ("", 65_535, false),
        ("", 65_536, true),
        ("whole", 65_535, false),
        ("whole", 65_536, true),
    ];
    let mut failures = Vec::new();
    for (way, glues, is_refused) in cases {
        let got = line(way, glues);
        if (got == "length_range") != is_refused {
            failures.push(format!("{way} {glues}: got {got}"));
        }
    }
    finish(&failures);
}

/// How the answer was reached for `boxes` boxes, each as wide as its line, with `between` after
/// every box but the last.
fn reached(boxes: usize, between: &str) -> Result<(Method, Option<FallbackReason>), String> {
    let pieces = vec!["b1"; boxes].join(between);
    let read = |answer: Answer| (answer.method(), answer.fallback_reason());
    exact_answer(&format!("whole work2000000 w1 {pieces}")).map(read)
}

// Decision 36: 100,000 pieces, and 50,000 candidates kept, are within the limits, and one more
// falls back; one line of 100,000 boxes only overruns. With one box to a line each break point keeps one candidate, and the start and
// the end one each, so 49,999 boxes keep 50,000.
#[test]
fn limits() {
    let found = Ok((Method::WholeParagraph, None));
    let fell = |reason| Ok((Method::FirstFit, Some(reason)));
    let cases = [
        ("50,000 candidates", reached(49_999, " s "), found),
        (
            "50,001 candidates",
            reached(50_000, " s "),
            fell(FallbackReason::OutOfBudget),
        ),
        (
            "100,000 pieces",
            reached(100_000, " "),
            Ok((Method::WholeParagraph, Some(FallbackReason::NoLegalAnswer))),
        ),
        (
            "100,001 pieces",
            reached(100_001, " "),
            fell(FallbackReason::OutOfBudget),
        ),
    ];
    let mut failures = Vec::new();
    for (name, got, want) in cases {
        if got != want {
            failures.push(format!("{name}: got {got:?}"));
        }
    }
    finish(&failures);
}
