//! Named cases for the rounding from a double's bits (brief 3.8, Dbl 1 to Dbl 4; guide G1, N3,
//! T4, I5, F1, H3). The bits are written as hexadecimal whole numbers, never as a double, so
//! the test program holds no double either. Task list groups K-Dbl1 to K-Dbl4.

use verity_numbers::angle::Angle;
use verity_numbers::child_steps::ChildSteps;
use verity_numbers::double::{
    angle_from_bits, child_steps_from_bits, length_from_bits, skew_from_bits,
};
use verity_numbers::length::Length;
use verity_numbers::measure::{CHILD_STEPS_PER_POINT, NANODEGREES_PER_DEGREE, UNITS_PER_POINT};
use verity_numbers::ratio::Ratio;
use verity_numbers::refusal::Refusal;
use verity_numbers::rounding::Cause::Typed;
use verity_numbers::rounding::Direction::{self, Down, Nearest, Up};
use verity_numbers::rounding::Mark::{
    self, AlmostStepAbove, AlmostStepBelow, JustAbove, JustBelow,
};
use verity_numbers::skew::Skew;

use super::support::{Case, Seen, marked, named, refused, rounding, seen, took};
use super::{expect, finish};

const ONE_AND_A_HALF: u64 = 0x3FF8_0000_0000_0000;
const HALF: u64 = 0x3FE0_0000_0000_0000;
const TWO_AND_A_HALF: u64 = 0x4004_0000_0000_0000;
const MINUS_HALF: u64 = 0xBFE0_0000_0000_0000;
const MINUS_ZERO: u64 = 0x8000_0000_0000_0000;
const TENTH: u64 = 0x3FB9_9999_9999_999A;
const TWO_TO_MINUS_126: u64 = 0x3810_0000_0000_0000;
const TWO_TO_MINUS_127: u64 = 0x3800_0000_0000_0000;
const MINUS_TWO_TO_MINUS_127: u64 = 0xB800_0000_0000_0000;
const SMALLEST: u64 = 0x0000_0000_0000_0001;
const TWO_TO_53: u64 = 0x4340_0000_0000_0000;
const NEAR_TEN_TO_308: u64 = 0x7FE1_CCF3_85EB_C8A0;
const DEGREES_180: u64 = 0x4066_8000_0000_0000;
const DEGREES_90: u64 = 0x4056_8000_0000_0000;
const INFINITY: u64 = 0x7FF0_0000_0000_0000;
const MINUS_INFINITY: u64 = 0xFFF0_0000_0000_0000;
const NOT_A_NUMBER: u64 = 0x7FF8_0000_0000_0000;
const THREE_TIMES_TWO_TO_MINUS_126: u64 = 0x3828_0000_0000_0000;
const SEVEN_TIMES_TWO_TO_MINUS_124: u64 = 0x385C_0000_0000_0000;
/// 2^126, and 3 x 2^124: the bottoms of the odd-factor cases once reduced.
const TWO_TO_126: i128 = 1 << 126;
const THREE_TWO_TO_124: i128 = 3 << 124;

/// The bits `bits` times `top`/`bottom`, to units, rounded `direction`.
fn units(bits: u64, (top, bottom): (i64, i64), direction: Direction) -> Seen<i64> {
    let got = Ratio::new(top, bottom)
        .and_then(|ratio| length_from_bits(bits, ratio, rounding(direction, Typed)));
    seen(got, Length::count)
}

/// The bits `bits` times a measure, by each of the four functions, nearest.
fn by_all(bits: u64, measure: Ratio) -> [Seen<i64>; 4] {
    let how = rounding(Nearest, Typed);
    [
        seen(length_from_bits(bits, measure, how), Length::count),
        seen(child_steps_from_bits(bits, measure, how), ChildSteps::count),
        seen(angle_from_bits(bits, measure, how), Angle::count),
        seen(skew_from_bits(bits, measure, how), Skew::count),
    ]
}

#[test]
#[allow(
    clippy::too_many_lines,
    reason = "one long, flat table of cases (code standard, section 5)"
)]
fn double_cases() {
    let one = (1, 1);
    let mark = |value: i64, mark: Mark| marked(value, mark, Typed);
    let points = seen(
        length_from_bits(TENTH, UNITS_PER_POINT, rounding(Nearest, Typed)),
        Length::count,
    );
    let child = seen(
        child_steps_from_bits(TENTH, CHILD_STEPS_PER_POINT, rounding(Nearest, Typed)),
        ChildSteps::count,
    );
    let half_turn = seen(
        angle_from_bits(
            DEGREES_180,
            NANODEGREES_PER_DEGREE,
            rounding(Nearest, Typed),
        ),
        Angle::count,
    );
    let far_turn = seen(
        angle_from_bits(
            NEAR_TEN_TO_308,
            NANODEGREES_PER_DEGREE,
            rounding(Nearest, Typed),
        ),
        Angle::count,
    );
    let far_child = seen(
        child_steps_from_bits(TWO_TO_53, CHILD_STEPS_PER_POINT, rounding(Nearest, Typed)),
        ChildSteps::count,
    );
    let child_limit = Ratio::new(1, 1)
        .and_then(|ratio| child_steps_from_bits(TWO_TO_53, ratio, rounding(Nearest, Typed)));
    let square = seen(
        skew_from_bits(DEGREES_90, NANODEGREES_PER_DEGREE, rounding(Nearest, Typed)),
        Skew::count,
    );
    let cases: Vec<Case<Seen<i64>>> = vec![
        (
            "I5 Dbl 3 the smallest positive subnormal times -1 rounds to zero with just_above",
            units(SMALLEST, (-1, 1), Nearest),
            mark(0, JustAbove),
        ),
        (
            "Dbl 2 a positive binary power can fit after scaling: 2^53 times one half",
            units(TWO_TO_53, (1, 2), Nearest),
            took(1_i64 << 52, (0, 1), Typed),
        ),
        (
            "I5 Dbl 4 2^128 units is length_range",
            units(0x47F0_0000_0000_0000, one, Nearest),
            refused(Refusal::LengthRange),
        ),
        (
            "G1 Dbl 4 1.5, nearest, is 2, lost +1/2",
            units(ONE_AND_A_HALF, one, Nearest),
            took(2, (1, 2), Typed),
        ),
        (
            "G1 Dbl 4 1.5, down, is 1, lost -1/2",
            units(ONE_AND_A_HALF, one, Down),
            took(1, (-1, 2), Typed),
        ),
        (
            "G1 Dbl 4 0.5, nearest, is 1: halves go away from zero",
            units(HALF, one, Nearest),
            took(1, (1, 2), Typed),
        ),
        (
            "G1 Dbl 4 2.5, nearest, is 3, not the even 2",
            units(TWO_AND_A_HALF, one, Nearest),
            took(3, (1, 2), Typed),
        ),
        (
            "G1 Dbl 4 -0.5, up, is 0, lost +1/2",
            units(MINUS_HALF, one, Up),
            took(0, (1, 2), Typed),
        ),
        (
            "G1 Dbl 4 -0.5, nearest, is -1, lost -1/2",
            units(MINUS_HALF, one, Nearest),
            took(-1, (-1, 2), Typed),
        ),
        (
            "G1 Dbl 2 minus zero is 0, nothing lost",
            units(MINUS_ZERO, one, Nearest),
            took(0, (0, 1), Typed),
        ),
        (
            "T4 Dbl 2 all bits clear is 0, nothing lost",
            units(0, one, Nearest),
            took(0, (0, 1), Typed),
        ),
        (
            "T4 Dbl 2 all bits clear, up, is 0: an exponent of 0 with no fraction is zero",
            units(0, one, Up),
            took(0, (0, 1), Typed),
        ),
        (
            "T4 Dbl 2 minus zero, down, is 0",
            units(MINUS_ZERO, one, Down),
            took(0, (0, 1), Typed),
        ),
        (
            "I5 Dbl 4 the double 0.1 in points is 5,080 units, lost -635/2,251,799,813,685,248",
            points,
            took(5_080, (-635, 2_251_799_813_685_248), Typed),
        ),
        (
            "I5 Dbl 4 the double 0.1 in points is 5,080,000 child steps, lost -79,375/281,474,976,710,656",
            child,
            took(5_080_000, (-79_375, 281_474_976_710_656), Typed),
        ),
        (
            "N3 Dbl 4 2^-126 unit, nearest, is 0, lost -1/2^126, still a fraction",
            units(TWO_TO_MINUS_126, one, Nearest),
            took(0, (-1, 1_i128 << 126), Typed),
        ),
        (
            "N3 Dbl 3 2^-127 unit, nearest, is 0, just_below",
            units(TWO_TO_MINUS_127, one, Nearest),
            mark(0, JustBelow),
        ),
        (
            "N3 Dbl 3 2^-127 unit, down, is 0, just_below",
            units(TWO_TO_MINUS_127, one, Down),
            mark(0, JustBelow),
        ),
        (
            "I5 Dbl 3 2^-127 unit, up, is 1, almost_step_above",
            units(TWO_TO_MINUS_127, one, Up),
            mark(1, AlmostStepAbove),
        ),
        (
            "T4 Dbl 2 the smallest double, nearest, is 0, just_below: it is not zero",
            units(SMALLEST, one, Nearest),
            mark(0, JustBelow),
        ),
        (
            "T4 Dbl 2 the smallest double, down, is 0, just_below",
            units(SMALLEST, one, Down),
            mark(0, JustBelow),
        ),
        (
            "T4 Dbl 2 the smallest double, up, is 1, almost_step_above",
            units(SMALLEST, one, Up),
            mark(1, AlmostStepAbove),
        ),
        (
            "T4 Dbl 2 the smallest double times the largest ratio, up, is still 1, almost_step_above",
            units(SMALLEST, (i64::MAX, 1), Up),
            mark(1, AlmostStepAbove),
        ),
        (
            "N3 Dbl 3 -2^-127 unit, nearest, is 0, just_above",
            units(MINUS_TWO_TO_MINUS_127, one, Nearest),
            mark(0, JustAbove),
        ),
        (
            "N3 Dbl 3 -2^-127 unit, up, is 0, just_above",
            units(MINUS_TWO_TO_MINUS_127, one, Up),
            mark(0, JustAbove),
        ),
        (
            "N3 Dbl 3 -2^-127 unit, down, is -1, almost_step_below",
            units(MINUS_TWO_TO_MINUS_127, one, Down),
            mark(-1, AlmostStepBelow),
        ),
        (
            "I5 Dbl 4 the mark goes by the product: 2^-127 times -1/1, nearest, is 0, just_above",
            units(TWO_TO_MINUS_127, (-1, 1), Nearest),
            mark(0, JustAbove),
        ),
        (
            "I5 Dbl 4 2^-127 times -1/1, up, is 0, just_above",
            units(TWO_TO_MINUS_127, (-1, 1), Up),
            mark(0, JustAbove),
        ),
        (
            "I5 Dbl 4 2^-127 times -1/1, down, is -1, almost_step_below",
            units(TWO_TO_MINUS_127, (-1, 1), Down),
            mark(-1, AlmostStepBelow),
        ),
        (
            "I5 Dbl 4 the test is on the reduced bottom: 2^-127 times 2/1 is 0, lost -1/2^126",
            units(TWO_TO_MINUS_127, (2, 1), Nearest),
            took(0, (-1, 1_i128 << 126), Typed),
        ),
        (
            "I5 Dbl 4 an odd factor cancels first: 3 x 2^-126 times 5/3, nearest, is 0, lost -5/2^126",
            units(THREE_TIMES_TWO_TO_MINUS_126, (5, 3), Nearest),
            took(0, (-5, TWO_TO_126), Typed),
        ),
        (
            "I5 Dbl 4 3 x 2^-126 times 5/3, down, is 0, lost -5/2^126",
            units(THREE_TIMES_TWO_TO_MINUS_126, (5, 3), Down),
            took(0, (-5, TWO_TO_126), Typed),
        ),
        (
            "I5 Dbl 4 3 x 2^-126 times 5/3, up, is 1, lost +(2^126-5)/2^126, a fraction, not a mark",
            units(THREE_TIMES_TWO_TO_MINUS_126, (5, 3), Up),
            took(1, (TWO_TO_126 - 5, TWO_TO_126), Typed),
        ),
        (
            "I5 Dbl 4 an odd factor cancels first: 7 x 2^-124 times 1/21, nearest, is 0, lost -1/(3 x 2^124)",
            units(SEVEN_TIMES_TWO_TO_MINUS_124, (1, 21), Nearest),
            took(0, (-1, THREE_TWO_TO_124), Typed),
        ),
        (
            "I5 Dbl 4 7 x 2^-124 times 1/21, up, is 1, lost +(3 x 2^124 - 1)/(3 x 2^124)",
            units(SEVEN_TIMES_TWO_TO_MINUS_124, (1, 21), Up),
            took(1, (THREE_TWO_TO_124 - 1, THREE_TWO_TO_124), Typed),
        ),
        (
            "I5 Dbl 4 2^53 units is length_range",
            units(TWO_TO_53, one, Nearest),
            refused(Refusal::LengthRange),
        ),
        (
            "I5 Dbl 4 the double nearest 10^308 is length_range, not the largest length",
            units(NEAR_TEN_TO_308, one, Nearest),
            refused(Refusal::LengthRange),
        ),
        (
            "G1 Dbl 1 2^53 is child_step_range in child steps",
            seen(child_limit, ChildSteps::count),
            refused(Refusal::ChildStepRange),
        ),
        (
            "G1 Dbl 1 2^53 points is child_step_range in child steps",
            far_child,
            refused(Refusal::ChildStepRange),
        ),
        (
            "G1 Dbl 1 90.0 degrees of skew is skew_range",
            square,
            refused(Refusal::SkewRange),
        ),
        (
            "N5 Dbl 4 180.0 degrees is stored as -180,000,000,000",
            half_turn,
            took(-180_000_000_000, (0, 1), Typed),
        ),
        (
            "N5 Dbl 4 the double nearest 10^308 in degrees is -64,000,000,000, nothing lost",
            far_turn,
            took(-64_000_000_000, (0, 1), Typed),
        ),
    ];
    let mut failures = Vec::new();
    for (case, got, want) in &cases {
        expect(&mut failures, case, got, want);
    }
    finish(&failures);
}

#[test]
fn not_finite_cases() {
    let mut failures = Vec::new();
    let zero = Ratio::new(0, 1).map_err(named);
    for (name, bits) in [
        ("an infinity", INFINITY),
        ("minus an infinity", MINUS_INFINITY),
        ("a not-a-number", NOT_A_NUMBER),
    ] {
        let got = zero.map(|measure| by_all(bits, measure));
        let want = Ok([(); 4].map(|()| refused(Refusal::NotFinite)));
        expect(
            &mut failures,
            &format!("T4 Dbl 2 {name} times 0/1 is not_finite in all four functions"),
            &got,
            &want,
        );
    }
    let one = Ratio::new(1, 1).map_err(named);
    let got = one.map(|measure| by_all(MINUS_ZERO, measure));
    let want = Ok([(); 4].map(|()| took(0, (0, 1), Typed)));
    expect(
        &mut failures,
        "G1 Dbl 2 minus zero is 0, nothing lost, in all four functions",
        &got,
        &want,
    );
    finish(&failures);
}

#[test]
fn mark_name_cases() {
    let cases: [(&str, Mark, &str); 4] = [
        (
            "N3 Dbl 3 the mark just_below is named just_below",
            JustBelow,
            "just_below",
        ),
        (
            "N3 Dbl 3 the mark just_above is named just_above",
            JustAbove,
            "just_above",
        ),
        (
            "N3 Dbl 3 the mark almost_step_below is named almost_step_below",
            AlmostStepBelow,
            "almost_step_below",
        ),
        (
            "N3 Dbl 3 the mark almost_step_above is named almost_step_above",
            AlmostStepAbove,
            "almost_step_above",
        ),
    ];
    let mut failures = Vec::new();
    for (case, mark, name) in cases {
        expect(&mut failures, case, &mark.name(), &name);
    }
    finish(&failures);
}
