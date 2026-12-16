//! Public arithmetic at the decimal precision limit and the signed 127-bit magnitude limit.

use verity_numbers::child_steps::ChildSteps;
use verity_numbers::decimal::Decimal;
use verity_numbers::length::Length;
use verity_numbers::ratio::Ratio;
use verity_numbers::refusal::Refusal;
use verity_numbers::rounding::Cause::{ParentGrid, Typed};
use verity_numbers::rounding::Direction::Nearest;
use verity_numbers::unrounded::UnroundedLength;

use super::decimal_cases::shown;
use super::support::{Seen, rounding, seen, took};
use super::{expect, finish};

#[test]
fn eighteen_places_cases() {
    let how = rounding(Nearest, Typed);
    let widened = Decimal::new(1, 1).and_then(|tenth| tenth.to_places(18, how));
    let quotient = Decimal::new(1, 0).and_then(|one| one.divide(Decimal::new(8, 0)?, 18, how));
    let mut failures = Vec::new();
    expect(
        &mut failures,
        "N8 Dec 5 widening 0.1 to 18 places gives exactly 0.100000000000000000",
        &seen(widened, shown),
        &took((100_000_000_000_000_000, 18), (0, 1), Typed),
    );
    expect(
        &mut failures,
        "N8 Dec 6 one eighth to 18 places is exactly 0.125000000000000000",
        &seen(quotient, shown),
        &took((125_000_000_000_000_000, 18), (0, 1), Typed),
    );
    finish(&failures);
}

type Position = Result<UnroundedLength, Refusal>;

/// Three legal scales by 2^42 or its reciprocal change the magnitude by 2^126.
fn scaled_three_times(mut position: UnroundedLength, ratio: Ratio) -> Position {
    for _ in 0..3 {
        position = position.scale(ratio)?;
    }
    Ok(position)
}

fn nearest(position: Position) -> Seen<i64> {
    seen(
        position.and_then(|p| p.round(Length::ZERO, rounding(Nearest, ParentGrid))),
        Length::count,
    )
}

const STEP: i64 = 1 << 42;

/// Construct 2^126 directly, subtract one, then double. The last product is 2^127 - 2.
fn last_even() -> Position {
    let one = Length::new(1)?;
    let power = scaled_three_times(UnroundedLength::new(one), Ratio::new(STEP, 1)?)?;
    power.plus(one.negate())?.scale(Ratio::new(2, 1)?)
}

fn divided_by_two_to_126(position: UnroundedLength) -> Position {
    scaled_three_times(position, Ratio::new(1, STEP)?)
}

#[test]
fn working_limit_and_final_origin_cases() -> Result<(), Refusal> {
    let unit = Length::new(1)?;
    let child_step = ChildSteps::new(1)?;
    let maximum = last_even()?.plus(unit)?;
    // The change of grid multiplies by 1,000. Cancel it to keep the same exact count.
    let child_maximum = maximum.scale_to_child_steps(Ratio::new(1, 1_000)?)?;
    let how = rounding(Nearest, ParentGrid);
    let mut failures = Vec::new();
    for (case, got, want) in [
        (
            "Chi 10 add one unit to the largest working count",
            maximum.plus(unit).err(),
            Refusal::UnroundedRange,
        ),
        (
            "Chi 10 add one child step to the largest working count",
            child_maximum.plus(child_step).err(),
            Refusal::UnroundedRange,
        ),
        (
            "Chi 11 final unit origin takes the position past the limit",
            maximum.round(unit, how).err(),
            Refusal::LengthRange,
        ),
        (
            "Chi 11 final child origin takes the position past the limit",
            child_maximum.round(child_step, how).err(),
            Refusal::ChildStepRange,
        ),
    ] {
        expect(&mut failures, case, &got, &Some(want));
    }
    finish(&failures);
    Ok(())
}

#[test]
fn last_product_and_sum_cases() {
    // Read the exact results through their rounding loss on a smaller grid.
    let even = last_even();
    let largest = even.and_then(|p| p.plus(Length::new(1)?));
    let mut failures = Vec::new();
    expect(
        &mut failures,
        "N7 Chi 10 double (2^126 - 1), then divide by 2^126: nearest 2, loss +1/2^125",
        &nearest(even.and_then(divided_by_two_to_126)),
        &took(2, (1, 1_i128 << 125), ParentGrid),
    );
    expect(
        &mut failures,
        "N7 Chi 10 add one to 2^127 - 2, then divide by 2^126: nearest 2, loss +1/2^126",
        &nearest(largest.and_then(divided_by_two_to_126)),
        &took(2, (1, 1_i128 << 126), ParentGrid),
    );
    finish(&failures);
}

/// D = 2 * (2^63 - 1)^2 fits, as does D + 1. Forming 2 * D would overflow.
const DENOMINATOR: i128 = 170_141_183_460_469_231_694_793_815_568_465_002_498;

fn one_over_denominator() -> Position {
    let reciprocal = Ratio::new(1, i64::MAX)?;
    UnroundedLength::new(Length::new(1)?)
        .scale(reciprocal)?
        .scale(reciprocal)?
        .scale(Ratio::new(1, 2)?)
}

#[test]
fn cancelling_remainder_cases() {
    let tiny = one_over_denominator();
    let almost_one = tiny.and_then(|p| p.negate().plus(Length::new(1)?));
    let cases = [
        (
            "N7 Chi 10 -(1 - 1/D) + 2 is 1 + 1/D",
            almost_one.and_then(|p| p.negate().plus(Length::new(2)?)),
            1,
        ),
        (
            "N7 Chi 10 (1 - 1/D) - 2 is -1 - 1/D",
            almost_one.and_then(|p| p.plus(Length::new(-2)?)),
            -1,
        ),
        (
            "N7 Chi 10 1/D + 1 is 1 + 1/D",
            tiny.and_then(|p| p.plus(Length::new(1)?)),
            1,
        ),
        (
            "N7 Chi 10 -1/D - 1 is -1 - 1/D",
            tiny.and_then(|p| p.negate().plus(Length::new(-1)?)),
            -1,
        ),
    ];
    let mut failures = Vec::new();
    for (name, got, whole) in cases {
        let loss_top = if whole == 1 { -1 } else { 1 };
        expect(
            &mut failures,
            name,
            &nearest(got),
            &took(whole, (loss_top, DENOMINATOR), ParentGrid),
        );
    }
    finish(&failures);
}
