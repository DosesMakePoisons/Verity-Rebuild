//! Exact's cost of one line, its charges on a last line and its setting, read through the
//! `Scheme` trait (task T13; the brief, sections 4 and 4a; decision 42; readings 7, 8 and 20;
//! addendum 1; X1, X2, X4): question 4, question 5 for the last line, and whether a line is set at
//! its natural width. The lines are made by `exact_cases.rs` and `exact_line_cases.rs`. A cost is
//! in ten-thousandths (the order, "Units").

use verity_breaker::exact::Exact;
use verity_breaker::scheme::{Scheme, Score};

use super::exact_cases::{Asked, GIVE, Order, exact_with, facts, later};
use super::exact_line_cases::{after_normal, asked_of, last};
use super::seen::published;
use super::{expect, finish};

/// The charges of question 5 on `asked`, after a normal line, at its own class.
fn charges(exact: &Exact, asked: &Asked) -> Result<i128, String> {
    let line = facts(asked, after_normal(exact)?)?;
    let score = exact
        .score(&line)
        .map_err(|refusal| published(refusal).to_owned())?;
    Ok(exact.charges(&line, exact.class(&line, score)).0)
}

/// Whether Exact sets `asked` at its natural width (addendum 1).
fn natural_width(exact: &Exact, asked: &Asked) -> Result<bool, String> {
    Ok(exact.is_set_at_natural_width(&facts(asked, after_normal(exact)?)?))
}

/// Question 4 for `asked` with the score `score`.
fn cost_of(settings: &str, asked: &Asked, score: i64) -> Result<i128, String> {
    let exact = exact_with(settings)?;
    let line = facts(asked, exact.first_memory())?;
    Ok(exact.cost(&line, Score(score)).0)
}

#[test]
fn exact_cost_cases() {
    let charged = |charge: i64| Asked {
        charge,
        ..later(1_000_000, GIVE)
    };
    let cases: [(&str, &str, Asked, i64, i128); 6] = [
        (
            "decision 42 (10 + 12.50) squared, 506.25",
            "-",
            later(1_000_000, GIVE),
            1_250,
            5_062_500,
        ),
        (
            "decision 42 a break's charge of 500 is added once, outside the square",
            "-",
            charged(500),
            1_250,
            10_062_500,
        ),
        (
            "decision 42 A2 a break's charge at its cap, 1,000,000",
            "-",
            charged(1_000_000),
            1_250,
            10_005_062_500,
        ),
        (
            "A2 A3 the largest cost Exact declares: (1,000 + 10,000) squared plus 1,000,000",
            "line=1000",
            charged(1_000_000),
            1_000_000,
            1_220_000_000_000,
        ),
        (
            "A3 the least: no line charge, no score, no charge",
            "line=0",
            later(0, GIVE),
            0,
            0,
        ),
        (
            "reading 20 a line ending at the paragraph's end carries a charge of nought",
            "-",
            last(0, GIVE, 1),
            0,
            1_000_000,
        ),
    ];
    let mut failures = Vec::new();
    for (case, settings, asked, score, want) in &cases {
        expect(
            &mut failures,
            case,
            &cost_of(settings, asked, *score),
            &Ok(*want),
        );
    }
    finish(&failures);
}

#[test]
fn exact_last_line_charge_cases() {
    let cases: [(&str, &str, Asked, i128); 5] = [
        (
            "reading 7 addendum 1 a last line of one box, after another line, pays the lone-last-word charge",
            "-",
            last(40, 0, 0),
            25_000_000,
        ),
        (
            "reading 7 addendum 1 a last line of two boxes joined by glue with no give pays none",
            "-",
            last(40, 0, 1),
            0,
        ),
        (
            "reading 7 the charge applies to a judged last line too",
            "last=judged",
            last(0, 0, 0),
            25_000_000,
        ),
        (
            "field 11 at its cap, 10,000,000",
            "lone=10000000",
            last(40, 0, 0),
            100_000_000_000,
        ),
        ("field 11 at nought", "lone=0", last(40, 0, 0), 0),
    ];
    let mut failures = Vec::new();
    for (case, settings, asked, want) in &cases {
        expect(
            &mut failures,
            case,
            &asked_of(settings, asked, charges),
            &Ok(*want),
        );
    }
    finish(&failures);
}

#[test]
fn exact_natural_width_cases() {
    let cases: [(&str, &str, Asked, bool); 6] = [
        (
            "addendum 1 reading 8 a free last line that falls short is set at its natural width",
            "-",
            last(40, 12, 1),
            true,
        ),
        (
            "addendum 1 the same, its badness rounding to nought",
            "-",
            last(1, 100, 1),
            true,
        ),
        (
            "addendum 1 a judged last line is not",
            "last=judged",
            last(40, 12, 1),
            false,
        ),
        (
            "addendum 1 a line that is not the last is not",
            "-",
            later(40, 12),
            false,
        ),
        (
            "addendum 1 a free last line with a shortfall of nought is not",
            "-",
            last(0, 12, 1),
            false,
        ),
        (
            "addendum 1 a free last line that must be squeezed is not",
            "-",
            last(-6, 8, 1),
            false,
        ),
    ];
    let mut failures = Vec::new();
    for (case, settings, asked, want) in &cases {
        expect(
            &mut failures,
            case,
            &asked_of(settings, asked, natural_width),
            &Ok(*want),
        );
    }
    let first = Asked {
        order: Order::First,
        ..last(40, 12, 1)
    };
    expect(
        &mut failures,
        "addendum 1 a paragraph's only line that falls short, free, is set at its natural width",
        &asked_of("-", &first, natural_width),
        &Ok(true),
    );
    finish(&failures);
}
