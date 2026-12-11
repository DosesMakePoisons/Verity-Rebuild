//! Named cases for the length (brief 3.2; guide N1, N2, N3, H5, H7, I4) and the table of
//! named rounding in brief 3.4, by `Length::scale`. Task list groups K-Len1 to K-Len8 and
//! K-Rnd-table.

use std::convert::identity;

use verity_numbers::length::Length;
use verity_numbers::measure::{
    CHILD_STEPS_PER_INCH, CHILD_STEPS_PER_MILLIMETRE, CHILD_STEPS_PER_POINT,
    NANODEGREES_PER_DEGREE, UNITS_PER_INCH, UNITS_PER_MILLIMETRE, UNITS_PER_POINT,
};
use verity_numbers::ratio::Ratio;
use verity_numbers::refusal::Refusal;
use verity_numbers::rounding::Cause::Scale;
use verity_numbers::rounding::Direction::{Down, Nearest, Up};
use verity_numbers::rounding::Rounding;

use super::support::{Case, LIMIT, Named, Seen, plain, refused, rounding, seen, took};
use super::{expect, finish};

/// 2^63 - 1, the largest top or bottom of a ratio (decision 3).
const MOST: i64 = i64::MAX;

/// `count` units times `top`/`bottom`, as a case sees it.
pub(crate) fn times(count: i64, (top, bottom): (i64, i64), how: Rounding) -> Seen<i64> {
    let got = Length::new(count).and_then(|length| length.scale(Ratio::new(top, bottom)?, how));
    seen(got, Length::count)
}

/// `first` plus `second`, both counts of units, as a case sees it.
fn sum(first: i64, second: i64) -> Result<i64, Named> {
    let got = Length::new(first).and_then(|length| length.plus(Length::new(second)?));
    plain(got, Length::count)
}

/// `first` minus `second`, both counts of units, as a case sees it.
fn difference(first: i64, second: i64) -> Result<i64, Named> {
    let got = Length::new(first).and_then(|length| length.minus(Length::new(second)?));
    plain(got, Length::count)
}

#[test]
fn measure_cases() {
    let cases = [
        (
            "N1 Len 1 50,800 units to the point",
            UNITS_PER_POINT,
            50_800,
        ),
        (
            "N1 Len 1 3,657,600 units to the inch",
            UNITS_PER_INCH,
            3_657_600,
        ),
        (
            "N1 Len 1 144,000 units to the millimetre",
            UNITS_PER_MILLIMETRE,
            144_000,
        ),
        (
            "N7 Chi 1 50,800,000 child steps to the point",
            CHILD_STEPS_PER_POINT,
            50_800_000,
        ),
        (
            "N7 Chi 1 3,657,600,000 child steps to the inch",
            CHILD_STEPS_PER_INCH,
            3_657_600_000,
        ),
        (
            "N7 Chi 1 144,000,000 child steps to the millimetre",
            CHILD_STEPS_PER_MILLIMETRE,
            144_000_000,
        ),
        (
            "N5 Len 1 1,000,000,000 nanodegrees to the degree",
            NANODEGREES_PER_DEGREE,
            1_000_000_000,
        ),
    ];
    let mut failures = Vec::new();
    for (case, measure, top) in cases {
        expect(
            &mut failures,
            case,
            &(measure.top(), measure.bottom()),
            &(top, 1),
        );
    }
    finish(&failures);
}

#[test]
#[allow(
    clippy::too_many_lines,
    reason = "one long, flat table of cases (code standard, section 5)"
)]
fn length_cases() {
    let cases: Vec<Case<Result<i64, Named>>> = vec![
        (
            "N1 Len 2 the largest length is taken",
            plain(Length::new(LIMIT), Length::count),
            Ok(LIMIT),
        ),
        (
            "N1 Len 2 the smallest length is taken",
            plain(Length::new(-LIMIT), Length::count),
            Ok(-LIMIT),
        ),
        (
            "N1 Len 2 zero is taken",
            plain(Length::new(0), Length::count),
            Ok(0),
        ),
        (
            "H5 Len 2 one past the largest is length_range",
            plain(Length::new(LIMIT + 1), Length::count),
            refused(Refusal::LengthRange),
        ),
        (
            "H5 Len 2 one past the smallest is length_range",
            plain(Length::new(-LIMIT - 1), Length::count),
            refused(Refusal::LengthRange),
        ),
        (
            "H5 Len 2 i64::MAX is length_range",
            plain(Length::new(i64::MAX), Length::count),
            refused(Refusal::LengthRange),
        ),
        (
            "H5 Len 2 i64::MIN is length_range",
            plain(Length::new(i64::MIN), Length::count),
            refused(Refusal::LengthRange),
        ),
        (
            "N1 Len 2 ZERO is the count 0",
            Ok(Length::ZERO.count()),
            Ok(0),
        ),
        ("N1 Len 3 3 plus 4 is 7", sum(3, 4), Ok(7)),
        ("N1 Len 3 3 minus 4 is -1", difference(3, 4), Ok(-1)),
        (
            "N1 Len 3 largest plus 1 is length_range",
            sum(LIMIT, 1),
            refused(Refusal::LengthRange),
        ),
        (
            "N1 Len 3 smallest minus 1 is length_range",
            difference(-LIMIT, 1),
            refused(Refusal::LengthRange),
        ),
        (
            "H7 Len 3 largest plus largest is length_range",
            sum(LIMIT, LIMIT),
            refused(Refusal::LengthRange),
        ),
        (
            "H7 Len 3 largest minus smallest is length_range",
            difference(LIMIT, -LIMIT),
            refused(Refusal::LengthRange),
        ),
        (
            "N1 Len 3 largest plus smallest is zero",
            sum(LIMIT, -LIMIT),
            Ok(0),
        ),
        (
            "N1 Len 3 largest minus largest is zero",
            difference(LIMIT, LIMIT),
            Ok(0),
        ),
        (
            "N1 Len 4 the largest negated is the smallest",
            plain(Length::new(LIMIT).map(Length::negate), Length::count),
            Ok(-LIMIT),
        ),
        (
            "N1 Len 4 the smallest negated is the largest",
            plain(Length::new(-LIMIT).map(Length::negate), Length::count),
            Ok(LIMIT),
        ),
        (
            "G1 Len 4 zero negated is zero",
            Ok(Length::ZERO.negate().count()),
            Ok(0),
        ),
    ];
    let mut failures = Vec::new();
    for (case, got, want) in &cases {
        expect(&mut failures, case, got, want);
    }
    let order = [-LIMIT, -5, 0, 3, LIMIT].map(Length::new);
    let ordered = order.windows(2).all(|pair| match pair {
        [Ok(lower), Ok(higher)] => lower < higher && lower != higher,
        _ => false,
    });
    expect(
        &mut failures,
        "N1 Len 4 order goes by count",
        &ordered,
        &true,
    );
    expect(
        &mut failures,
        "N1 Len 4 equal counts are equal lengths",
        &Length::new(7),
        &Length::new(7),
    );
    finish(&failures);
}

#[test]
#[allow(
    clippy::too_many_lines,
    reason = "one long, flat table of cases (code standard, section 5)"
)]
fn length_scale_cases() {
    let near = rounding(Nearest, Scale);
    let cases: Vec<Case<Seen<i64>>> = vec![
        (
            "N3 Len 5 times 1/1 loses nothing",
            times(12_345, (1, 1), near),
            took(12_345, (0, 1), Scale),
        ),
        (
            "N3 Len 5 times 0/1 is zero and loses nothing",
            times(12_345, (0, 1), near),
            took(0, (0, 1), Scale),
        ),
        (
            "N3 Len 5 a bottom of 1 loses nothing",
            times(-7, (3, 1), near),
            took(-21, (0, 1), Scale),
        ),
        (
            "N1 Len 5 the largest times 2/1 is length_range",
            times(LIMIT, (2, 1), near),
            refused(Refusal::LengthRange),
        ),
        (
            "N1 Len 5 the range is checked on the rounded result: largest times 1/2",
            times(LIMIT, (1, 2), near),
            took(4_503_599_627_370_496, (1, 2), Scale),
        ),
        (
            "I4 Len 6 1,000 mm at 1:50 is 2,880,000 units, nothing lost",
            times(144_000_000, (1, 50), near),
            took(2_880_000, (0, 1), Scale),
        ),
        (
            "N3 Len 6 100 times 1/3 is 33, lost -1/3",
            times(100, (1, 3), near),
            took(33, (-1, 3), Scale),
        ),
        (
            "N3 Len 6 33 times 3/1 is 99, not 100",
            times(33, (3, 1), near),
            took(99, (0, 1), Scale),
        ),
        (
            "N2 Len 7 the largest times (2^63-1)/(2^63-2), down",
            times(LIMIT, (MOST, MOST - 1), rounding(Down, Scale)),
            took(
                LIMIT,
                (-9_007_199_254_740_991, 9_223_372_036_854_775_806),
                Scale,
            ),
        ),
        (
            "N2 Len 7 the largest times (2^63-1)/(2^63-2), nearest",
            times(LIMIT, (MOST, MOST - 1), near),
            took(
                LIMIT,
                (-9_007_199_254_740_991, 9_223_372_036_854_775_806),
                Scale,
            ),
        ),
        (
            "N2 Len 7 the largest times (2^63-1)/(2^63-2), up, is length_range",
            times(LIMIT, (MOST, MOST - 1), rounding(Up, Scale)),
            refused(Refusal::LengthRange),
        ),
        (
            "N3 Len 8 1 unit times -1/2, nearest, is -1, lost -1/2",
            times(1, (-1, 2), near),
            took(-1, (-1, 2), Scale),
        ),
    ];
    let mut failures = Vec::new();
    for (case, got, want) in &cases {
        expect(&mut failures, case, got, want);
    }
    let divided = plain(Ratio::new(0, 1).and_then(Ratio::turn_over), identity);
    expect(
        &mut failures,
        "N3 Len 5 dividing by 0/1 is divide_by_zero, from turning it over",
        &divided,
        &refused(Refusal::DivideByZero),
    );
    let place = Length::new(1)
        .and_then(|length| length.scale(Ratio::new(-1, 2)?, near))
        .and_then(|local| local.result().plus(Length::new(1)?));
    expect(
        &mut failures,
        "N3 Len 8 the origin 1 comes after the rounding: the place is 0",
        &plain(place, Length::count),
        &Ok(0),
    );
    finish(&failures);
}
