//! Named cases for the rounded side of the decimal (brief 3.5, Dec 4's multiply to places,
//! Dec 5 to Dec 7; guide N3, N5, N8, L31, L32). Task list groups K-Dec4 (to places), K-Dec5,
//! K-Dec6 and K-Dec7.

use verity_numbers::angle::Angle;
use verity_numbers::child_steps::ChildSteps;
use verity_numbers::decimal::Decimal;
use verity_numbers::length::Length;
use verity_numbers::measure::{
    CHILD_STEPS_PER_MILLIMETRE, NANODEGREES_PER_DEGREE, UNITS_PER_MILLIMETRE, UNITS_PER_POINT,
};
use verity_numbers::refusal::Refusal;
use verity_numbers::rounding::Cause::Typed;
use verity_numbers::rounding::Direction::{Down, Nearest, Up};
use verity_numbers::rounding::{Direction, Rounding};
use verity_numbers::skew::Skew;

use super::decimal_cases::{NINES, shown};
use super::support::{Case, Seen, refused, rounding, seen, took};
use super::{expect, finish};

/// `first` times `second` to `places`, as a case sees it.
fn product(first: (i64, u8), second: (i64, u8), places: u8, how: Rounding) -> Seen<(i64, u8)> {
    let got = Decimal::new(first.0, first.1)
        .and_then(|one| one.multiply_to_places(Decimal::new(second.0, second.1)?, places, how));
    seen(got, shown)
}

/// `value` to `places`, as a case sees it.
fn to_places(value: (i64, u8), places: u8, how: Rounding) -> Seen<(i64, u8)> {
    seen(
        Decimal::new(value.0, value.1).and_then(|one| one.to_places(places, how)),
        shown,
    )
}

/// `value` divided by `divisor` to `places`, as a case sees it.
fn quotient(value: (i64, u8), divisor: (i64, u8), places: u8, how: Rounding) -> Seen<(i64, u8)> {
    let got = Decimal::new(value.0, value.1)
        .and_then(|one| one.divide(Decimal::new(divisor.0, divisor.1)?, places, how));
    seen(got, shown)
}

/// The rounding of a typed number in `direction`.
fn typed(direction: Direction) -> Rounding {
    rounding(direction, Typed)
}

#[test]
#[allow(
    clippy::too_many_lines,
    reason = "one long, flat table of cases (code standard, section 5)"
)]
fn decimal_rounding_cases() {
    let near = typed(Nearest);
    let big = (123_456_789_123_456_789, 9);
    let cases: Vec<Case<Seen<(i64, u8)>>> = vec![
        (
            "N8 Dec 4 123456789.123456789 times 2.000000001 to 9 places, nearest",
            product(big, (2_000_000_001, 9), 9, near),
            took(
                (246_913_578_370_370_367, 9),
                (-123_456_789, 1_000_000_000),
                Typed,
            ),
        ),
        (
            "N8 Dec 4 0.0000000001 squared to 18 places, nearest, is 0, lost -1/100",
            product((1, 10), (1, 10), 18, near),
            took((0, 18), (-1, 100), Typed),
        ),
        (
            "N8 Dec 4 1.20 times 1.2 to 3 places loses nothing",
            product((120, 2), (12, 1), 3, near),
            took((1_440, 3), (0, 1), Typed),
        ),
        (
            "N8 Dec 4 1.20 times 1.2 to 5 places loses nothing",
            product((120, 2), (12, 1), 5, near),
            took((144_000, 5), (0, 1), Typed),
        ),
        (
            "N8 Dec 4 0.35 times 0.35 to 1 place, nearest, is 0.1, lost -9/40; rounding the inputs first would give 0.2",
            product((35, 2), (35, 2), 1, near),
            took((1, 1), (-9, 40), Typed),
        ),
        (
            "N8 Dec 4 1.45 times 1.45 to 1 place, nearest, is 2.1, lost -1/40; inputs rounded first give 2.0 or 2.3",
            product((145, 2), (145, 2), 1, near),
            took((21, 1), (-1, 40), Typed),
        ),
        (
            "N8 Dec 4 1.20 times 1.2 to 1 place, down, is 1.4, lost -2/5",
            product((120, 2), (12, 1), 1, typed(Down)),
            took((14, 1), (-2, 5), Typed),
        ),
        (
            "N8 Dec 4 to 19 places is decimal_range",
            product((12, 1), (12, 1), 19, near),
            refused(Refusal::DecimalRange),
        ),
        (
            "N8 Dec 4 18 nines times 10 to no places is decimal_range",
            product((NINES, 0), (10, 0), 0, near),
            refused(Refusal::DecimalRange),
        ),
        (
            "N8 Dec 5 1.2 to 2 places is 1.20, nothing lost",
            to_places((12, 1), 2, near),
            took((120, 2), (0, 1), Typed),
        ),
        (
            "N8 Dec 5 1.2 to 1 place is the same value",
            to_places((12, 1), 1, typed(Up)),
            took((12, 1), (0, 1), Typed),
        ),
        (
            "N8 Dec 5 1.25 to 1 place, nearest, is 1.3, lost +1/2",
            to_places((125, 2), 1, near),
            took((13, 1), (1, 2), Typed),
        ),
        (
            "N8 Dec 5 -1.25 to 1 place, nearest, is -1.3, lost -1/2",
            to_places((-125, 2), 1, near),
            took((-13, 1), (-1, 2), Typed),
        ),
        (
            "N8 Dec 5 L32 20.695475 to 2 places, nearest, is 20.70, lost +181/400",
            to_places((20_695_475, 6), 2, near),
            took((2_070, 2), (181, 400), Typed),
        ),
        (
            "N8 Dec 5 L32 20.695475 to 2 places, up, is 20.70, lost +181/400",
            to_places((20_695_475, 6), 2, typed(Up)),
            took((2_070, 2), (181, 400), Typed),
        ),
        (
            "N8 Dec 5 L32 20.695475 to 2 places, down, is 20.69, lost -219/400",
            to_places((20_695_475, 6), 2, typed(Down)),
            took((2_069, 2), (-219, 400), Typed),
        ),
        (
            "N8 Dec 5 18 nines to 1 place is decimal_range",
            to_places((NINES, 0), 1, near),
            refused(Refusal::DecimalRange),
        ),
        (
            "N8 Dec 5 1.2 to 19 places is decimal_range",
            to_places((12, 1), 19, near),
            refused(Refusal::DecimalRange),
        ),
        (
            "N8 Dec 5 18 nines with 18 places to none, nearest, is 1, never refused",
            to_places((NINES, 18), 0, near),
            took((1, 0), (1, 1_000_000_000_000_000_000), Typed),
        ),
        (
            "N8 Dec 6 1 by 3 to 4 places, nearest, is 0.3333, lost -1/3",
            quotient((1, 0), (3, 0), 4, near),
            took((3_333, 4), (-1, 3), Typed),
        ),
        (
            "N8 Dec 6 1 by 3 to 4 places, up, is 0.3334, lost +2/3",
            quotient((1, 0), (3, 0), 4, typed(Up)),
            took((3_334, 4), (2, 3), Typed),
        ),
        (
            "N8 Dec 6 1 by 8 to 2 places, nearest, is 0.13",
            quotient((1, 0), (8, 0), 2, near),
            took((13, 2), (1, 2), Typed),
        ),
        (
            "N8 Dec 6 1 by 8 to 2 places, down, is 0.12",
            quotient((1, 0), (8, 0), 2, typed(Down)),
            took((12, 2), (-1, 2), Typed),
        ),
        (
            "N8 Dec 6 -1 by 8 to 2 places, nearest, is -0.13",
            quotient((-1, 0), (8, 0), 2, near),
            took((-13, 2), (-1, 2), Typed),
        ),
        (
            "N8 Dec 6 -1 by 8 to 2 places, up, is -0.12",
            quotient((-1, 0), (8, 0), 2, typed(Up)),
            took((-12, 2), (1, 2), Typed),
        ),
        (
            "N8 Dec 6 1 by -8 to 2 places, nearest, is -0.13",
            quotient((1, 0), (-8, 0), 2, near),
            took((-13, 2), (-1, 2), Typed),
        ),
        (
            "N8 Dec 6 1 by 0 is divide_by_zero",
            quotient((1, 0), (0, 0), 2, near),
            refused(Refusal::DivideByZero),
        ),
        (
            "N8 Dec 6 1 by 0.0 is divide_by_zero",
            quotient((1, 0), (0, 1), 2, near),
            refused(Refusal::DivideByZero),
        ),
        (
            "N8 Dec 6 1 by 0.00 is divide_by_zero",
            quotient((1, 0), (0, 2), 2, near),
            refused(Refusal::DivideByZero),
        ),
        (
            "N8 Dec 6 0 by 7 is 0, nothing lost",
            quotient((0, 0), (7, 0), 2, near),
            took((0, 2), (0, 1), Typed),
        ),
        (
            "N8 Dec 6 18 nines by 0.1 to no places is decimal_range",
            quotient((NINES, 0), (1, 1), 0, near),
            refused(Refusal::DecimalRange),
        ),
        (
            "N8 Dec 6 18 nines by 18 nines with 18 places to 18 places is decimal_range",
            quotient((NINES, 0), (NINES, 18), 18, near),
            refused(Refusal::DecimalRange),
        ),
        (
            "N8 Dec 6 1 by 7 to 19 places is decimal_range",
            quotient((1, 0), (7, 0), 19, near),
            refused(Refusal::DecimalRange),
        ),
    ];
    let mut failures = Vec::new();
    for (case, got, want) in &cases {
        expect(&mut failures, case, got, want);
    }
    finish(&failures);
}

#[test]
#[allow(
    clippy::too_many_lines,
    reason = "one long, flat table of cases (code standard, section 5)"
)]
fn typed_decimal_cases() {
    let length = |value: (i64, u8), direction: Direction| {
        seen(
            Decimal::new(value.0, value.1)
                .and_then(|one| one.to_length(UNITS_PER_POINT, typed(direction))),
            Length::count,
        )
    };
    let angle = |value: (i64, u8), direction: Direction| {
        seen(
            Decimal::new(value.0, value.1)
                .and_then(|one| one.to_angle(NANODEGREES_PER_DEGREE, typed(direction))),
            Angle::count,
        )
    };
    let skew = |value: (i64, u8), direction: Direction| {
        seen(
            Decimal::new(value.0, value.1)
                .and_then(|one| one.to_skew(NANODEGREES_PER_DEGREE, typed(direction))),
            Skew::count,
        )
    };
    let millimetres = seen(
        Decimal::new(125, 1).and_then(|one| one.to_length(UNITS_PER_MILLIMETRE, typed(Nearest))),
        Length::count,
    );
    let far = seen(
        Decimal::new(NINES, 0).and_then(|one| one.to_length(UNITS_PER_MILLIMETRE, typed(Nearest))),
        Length::count,
    );
    let far_child = seen(
        Decimal::new(NINES, 0)
            .and_then(|one| one.to_child_steps(CHILD_STEPS_PER_MILLIMETRE, typed(Nearest))),
        ChildSteps::count,
    );
    let fine_child = seen(
        Decimal::new(1, 5)
            .and_then(|one| one.to_child_steps(CHILD_STEPS_PER_MILLIMETRE, typed(Nearest))),
        ChildSteps::count,
    );
    let cases: Vec<Case<Seen<i64>>> = vec![
        (
            "N8 Dec 7 12.5 mm is 1,800,000 units, nothing lost",
            millimetres,
            took(1_800_000, (0, 1), Typed),
        ),
        (
            "N8 Dec 7 L31 1.20 points is 60,960 units",
            length((120, 2), Nearest),
            took(60_960, (0, 1), Typed),
        ),
        (
            "N8 Dec 7 L31 1.2 points is 60,960 units",
            length((12, 1), Nearest),
            took(60_960, (0, 1), Typed),
        ),
        (
            "N8 Dec 7 0.00001 point, nearest, is 1 unit, lost +123/250",
            length((1, 5), Nearest),
            took(1, (123, 250), Typed),
        ),
        (
            "N8 Dec 7 0.00001 point, down, is 0 units, lost -127/250",
            length((1, 5), Down),
            took(0, (-127, 250), Typed),
        ),
        (
            "N8 Dec 7 0.00001 mm is 1,440 child steps, nothing lost",
            fine_child,
            took(1_440, (0, 1), Typed),
        ),
        (
            "N8 Dec 7 18 nines millimetres is length_range",
            far,
            refused(Refusal::LengthRange),
        ),
        (
            "N8 Dec 7 18 nines millimetres is child_step_range in child steps",
            far_child,
            refused(Refusal::ChildStepRange),
        ),
        (
            "N5 Dec 7 180 degrees is stored as -180,000,000,000",
            angle((180, 0), Nearest),
            took(-180_000_000_000, (0, 1), Typed),
        ),
        (
            "N5 Dec 7 90 degrees is 90,000,000,000",
            angle((90, 0), Nearest),
            took(90_000_000_000, (0, 1), Typed),
        ),
        (
            "N5 Dec 7 180.0000000005, nearest, is stored as -179,999,999,999, lost +1/2",
            angle((1_800_000_000_005, 10), Nearest),
            took(-179_999_999_999, (1, 2), Typed),
        ),
        (
            "N5 Dec 7 180.0000000005, down, is stored as -180,000,000,000, lost -1/2",
            angle((1_800_000_000_005, 10), Down),
            took(-180_000_000_000, (-1, 2), Typed),
        ),
        (
            "N5 Dec 7 -180.0000000005, nearest, is stored as 179,999,999,999, lost -1/2",
            angle((-1_800_000_000_005, 10), Nearest),
            took(179_999_999_999, (-1, 2), Typed),
        ),
        (
            "N5 Dec 7 540 degrees is stored as -180,000,000,000",
            angle((540, 0), Nearest),
            took(-180_000_000_000, (0, 1), Typed),
        ),
        (
            "N5 Dec 7 skew 89.9999999995, nearest, is skew_range",
            skew((899_999_999_995, 10), Nearest),
            refused(Refusal::SkewRange),
        ),
        (
            "N5 Dec 7 skew 89.9999999995, up, is skew_range",
            skew((899_999_999_995, 10), Up),
            refused(Refusal::SkewRange),
        ),
        (
            "N5 Dec 7 skew 89.9999999995, down, is 89,999,999,999, lost -1/2",
            skew((899_999_999_995, 10), Down),
            took(89_999_999_999, (-1, 2), Typed),
        ),
        (
            "N5 Dec 7 skew -89.9999999995, nearest, is skew_range",
            skew((-899_999_999_995, 10), Nearest),
            refused(Refusal::SkewRange),
        ),
        (
            "N5 Dec 7 skew -89.9999999995, down, is skew_range",
            skew((-899_999_999_995, 10), Down),
            refused(Refusal::SkewRange),
        ),
        (
            "N5 Dec 7 skew -89.9999999995, up, is -89,999,999,999, lost +1/2",
            skew((-899_999_999_995, 10), Up),
            took(-89_999_999_999, (1, 2), Typed),
        ),
        (
            "N5 Dec 7 skew 45.5 degrees is 45,500,000,000",
            skew((455, 1), Nearest),
            took(45_500_000_000, (0, 1), Typed),
        ),
    ];
    let mut failures = Vec::new();
    for (case, got, want) in &cases {
        expect(&mut failures, case, got, want);
    }
    finish(&failures);
}
