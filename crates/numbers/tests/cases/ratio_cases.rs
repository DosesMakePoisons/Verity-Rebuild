//! Named cases for the ratio (brief 3.3; guide N4, C3, I6). Task list groups K-Rat1 to
//! K-Rat7. Every ratio a case makes is also checked against Rat 1: its sign on the top, its
//! bottom above zero, in lowest terms.

use std::cmp::Ordering;

use verity_numbers::decimal::Decimal;
use verity_numbers::ratio::Ratio;
use verity_numbers::refusal::Refusal;

use super::exact::lowest;
use super::support::{Case, Named, plain, refused};
use super::{expect, finish};

/// 2^63 - 1, the largest top or bottom of a ratio (decision 3).
const MOST: i64 = i64::MAX;

/// A ratio as a case compares it: its top and bottom.
fn parts(ratio: Ratio) -> (i64, i64) {
    (ratio.top(), ratio.bottom())
}

/// The ratio `top`/`bottom`, as a case sees it.
fn made(top: i64, bottom: i64) -> Result<(i64, i64), Named> {
    plain(Ratio::new(top, bottom), parts)
}

/// `first` times `second`, each given as top and bottom, as a case sees it.
fn product(first: (i64, i64), second: (i64, i64)) -> Result<(i64, i64), Named> {
    let got = Ratio::new(first.0, first.1)
        .and_then(|ratio| ratio.multiply(Ratio::new(second.0, second.1)?));
    plain(got, parts)
}

/// `first` plus `second`, as a case sees it.
fn sum(first: (i64, i64), second: (i64, i64)) -> Result<(i64, i64), Named> {
    let got =
        Ratio::new(first.0, first.1).and_then(|ratio| ratio.plus(Ratio::new(second.0, second.1)?));
    plain(got, parts)
}

/// `first` minus `second`, as a case sees it.
fn difference(first: (i64, i64), second: (i64, i64)) -> Result<(i64, i64), Named> {
    let got =
        Ratio::new(first.0, first.1).and_then(|ratio| ratio.minus(Ratio::new(second.0, second.1)?));
    plain(got, parts)
}

/// `top`/`bottom` turned over, as a case sees it.
fn turned(top: i64, bottom: i64) -> Result<(i64, i64), Named> {
    plain(Ratio::new(top, bottom).and_then(Ratio::turn_over), parts)
}

/// `top`/`bottom` negated `times` times, as a case sees it.
fn negated(top: i64, bottom: i64, times: usize) -> Result<(i64, i64), Named> {
    let got = Ratio::new(top, bottom).map(|ratio| (0..times).fold(ratio, |kept, _| kept.negate()));
    plain(got, parts)
}

/// The decimal `digits` with `places` places, made a ratio, as a case sees it.
fn from_decimal(digits: i64, places: u8) -> Result<(i64, i64), Named> {
    plain(
        Decimal::new(digits, places).and_then(Decimal::to_ratio),
        parts,
    )
}

/// Whether a ratio's two numbers are as Rat 1 says: sign on the top, bottom above zero,
/// lowest terms, and zero as 0/1.
fn is_well_formed((top, bottom): (i64, i64)) -> bool {
    bottom > 0
        && lowest(i128::from(top), i128::from(bottom))
            == Some((i128::from(top), i128::from(bottom)))
}

#[test]
#[allow(
    clippy::too_many_lines,
    reason = "one long, flat table of cases (code standard, section 5)"
)]
fn ratio_cases() {
    let range = || refused(Refusal::RatioRange);
    let cases: Vec<Case<Result<(i64, i64), Named>>> = vec![
        ("N4 Rat 2 4/-6 is -2/3", made(4, -6), Ok((-2, 3))),
        ("N4 Rat 2 -6/-4 is 3/2", made(-6, -4), Ok((3, 2))),
        ("G1 Rat 2 0/7 is 0/1", made(0, 7), Ok((0, 1))),
        ("G1 Rat 2 0/-7 is 0/1", made(0, -7), Ok((0, 1))),
        (
            "N4 Rat 2 -2^63/2 is -4,611,686,018,427,387,904/1",
            made(i64::MIN, 2),
            Ok((-4_611_686_018_427_387_904, 1)),
        ),
        (
            "N4 Rat 2 -2^63/1 is ratio_range",
            made(i64::MIN, 1),
            range(),
        ),
        (
            "N4 Rat 2 1/-2^63 is ratio_range",
            made(1, i64::MIN),
            range(),
        ),
        (
            "N4 Rat 2 -2^63/-2^63 is 1/1, so the working is wider than 64 bits",
            made(i64::MIN, i64::MIN),
            Ok((1, 1)),
        ),
        (
            "N4 Rat 2 (2^63-1)/-(2^63-1) is -1/1",
            made(MOST, -MOST),
            Ok((-1, 1)),
        ),
        (
            "N4 Rat 2 -(2^63-1)/1 is taken",
            made(-MOST, 1),
            Ok((-MOST, 1)),
        ),
        (
            "N4 Rat 2 5/0 is zero_bottom",
            made(5, 0),
            refused(Refusal::ZeroBottom),
        ),
        (
            "N4 Rat 3 (2^63-1)/1 times 1/(2^63-1) is 1/1",
            product((MOST, 1), (1, MOST)),
            Ok((1, 1)),
        ),
        (
            "N4 Rat 3 (2^63-1)/2 times 4/(2^63-1) fits once cancelled: 2/1",
            product((MOST, 2), (4, MOST)),
            Ok((2, 1)),
        ),
        (
            "N4 Rat 3 2/3 times -3/4 is -1/2",
            product((2, 3), (-3, 4)),
            Ok((-1, 2)),
        ),
        (
            "N4 Rat 3 (2^63-1)/1 times 2/1 is ratio_range",
            product((MOST, 1), (2, 1)),
            range(),
        ),
        (
            "N4 Rat 3 1/(2^63-1) times 1/2 is ratio_range",
            product((1, MOST), (1, 2)),
            range(),
        ),
        (
            "N4 Rat 4 0/1 turned over is divide_by_zero",
            turned(0, 1),
            refused(Refusal::DivideByZero),
        ),
        (
            "N4 Rat 4 -2/3 turned over is -3/2, the sign kept on the top",
            turned(-2, 3),
            Ok((-3, 2)),
        ),
        (
            "N4 Rat 4 (2^63-1)/1 turned over is 1/(2^63-1)",
            turned(MOST, 1),
            Ok((1, MOST)),
        ),
        (
            "N4 Rat 4 -(2^63-1)/1 negated is (2^63-1)/1",
            negated(-MOST, 1, 1),
            Ok((MOST, 1)),
        ),
        (
            "N4 Rat 4 -2/3 negated twice is -2/3",
            negated(-2, 3, 2),
            Ok((-2, 3)),
        ),
        ("G1 Rat 4 0/1 negated is 0/1", negated(0, 1, 1), Ok((0, 1))),
        (
            "C3 Rat 5 1/6 plus 1/3 is 1/2",
            sum((1, 6), (1, 3)),
            Ok((1, 2)),
        ),
        (
            "C3 Rat 5 1/2^62 plus 1/2^62 is 1/2^61, cancelled before the limits",
            sum((1, 1 << 62), (1, 1 << 62)),
            Ok((1, 1 << 61)),
        ),
        (
            "C3 Rat 5 (2^62+1)/2^62 minus 1/2^62 is 1/1, though 2^124/2^124 before cancelling",
            difference(((1 << 62) + 1, 1 << 62), (1, 1 << 62)),
            Ok((1, 1)),
        ),
        (
            "C3 Rat 5 1/(2^63-1) plus 1/(2^63-2) is ratio_range",
            sum((1, MOST), (1, MOST - 1)),
            range(),
        ),
        (
            "C3 Rat 5 (2^63-1)/1 plus 1/1 is ratio_range",
            sum((MOST, 1), (1, 1)),
            range(),
        ),
        (
            "C3 Rat 5 1/2 minus 1/3 is 1/6",
            difference((1, 2), (1, 3)),
            Ok((1, 6)),
        ),
        (
            "C3 Rat 5 1/3 minus 1/3 is 0/1",
            difference((1, 3), (1, 3)),
            Ok((0, 1)),
        ),
        ("I6 Rat 7 0.02 is 1/50", from_decimal(2, 2), Ok((1, 50))),
        ("I6 Rat 7 1.20 is 6/5", from_decimal(120, 2), Ok((6, 5))),
        ("I6 Rat 7 1.2 is 6/5", from_decimal(12, 1), Ok((6, 5))),
        ("I6 Rat 7 -0.5 is -1/2", from_decimal(-5, 1), Ok((-1, 2))),
        (
            "I6 Rat 7 the largest decimal with 18 places is a ratio",
            from_decimal(999_999_999_999_999_999, 18),
            Ok((999_999_999_999_999_999, 1_000_000_000_000_000_000)),
        ),
        ("I6 Rat 7 0.00 is 0/1", from_decimal(0, 2), Ok((0, 1))),
    ];
    let mut failures = Vec::new();
    for (case, got, want) in &cases {
        expect(&mut failures, case, got, want);
        if let Ok(made) = got {
            let rule = format!("N4 Rat 1 {case}: sign on the top, bottom above 0, lowest terms");
            expect(&mut failures, &rule, &is_well_formed(*made), &true);
        }
    }
    finish(&failures);
}

#[test]
fn ratio_order_cases() {
    let pair = |first: (i64, i64), second: (i64, i64)| {
        Ratio::new(first.0, first.1).and_then(|one| Ok(one.cmp(&Ratio::new(second.0, second.1)?)))
    };
    let cases: Vec<Case<Result<Ordering, Refusal>>> = vec![
        (
            "N4 Rat 6 (2^63-1)/(2^63-2) is less than (2^63-2)/(2^63-3)",
            pair((MOST, MOST - 1), (MOST - 1, MOST - 2)),
            Ok(Ordering::Less),
        ),
        (
            "N4 Rat 6 (2^63-2)/(2^63-3) is more than (2^63-1)/(2^63-2)",
            pair((MOST - 1, MOST - 2), (MOST, MOST - 1)),
            Ok(Ordering::Greater),
        ),
        (
            "N4 Rat 6 2/4 and 1/2 are equal",
            pair((2, 4), (1, 2)),
            Ok(Ordering::Equal),
        ),
        (
            "N4 Rat 6 -1/2 is less than 1/3",
            pair((-1, 2), (1, 3)),
            Ok(Ordering::Less),
        ),
        (
            "N4 Rat 6 -1/2 is less than -1/3",
            pair((-1, 2), (-1, 3)),
            Ok(Ordering::Less),
        ),
        (
            "N4 Rat 6 -(2^63-1)/1 is less than (2^63-1)/1",
            pair((-MOST, 1), (MOST, 1)),
            Ok(Ordering::Less),
        ),
    ];
    let mut failures = Vec::new();
    for (case, got, want) in &cases {
        expect(&mut failures, case, got, want);
    }
    let less = Ratio::new(1, 3).and_then(|third| Ok(third < Ratio::new(1, 2)?));
    expect(
        &mut failures,
        "N4 Rat 6 PartialOrd agrees: 1/3 < 1/2",
        &less,
        &Ok(true),
    );
    finish(&failures);
}
