//! Named cases for one level's crossing of the child grid (brief 3.7, Chi 1, Chi 4, Chi 6,
//! Chi 7; guide N7, L20): a unit halved in child steps, the rounded step up to units, the four
//! crossings of a scale and a change of grid as one named rounding, and the trap of rounding
//! too soon. Task list groups K-Chi1, K-Chi4, K-Chi6 and K-Chi7. The rest of the child grid is
//! in `child_count_cases.rs`, `crossing_cases.rs`, `walk_cases.rs` and `fallback_cases.rs`.

use verity_numbers::child_steps::ChildSteps;
use verity_numbers::length::Length;
use verity_numbers::ratio::Ratio;
use verity_numbers::refusal::Refusal;
use verity_numbers::rounding::Cause::{ParentGrid, Scale};
use verity_numbers::rounding::Direction::{Down, Nearest, Up};
use verity_numbers::rounding::{Direction, Rounding};

use super::support::{Case, LIMIT, Seen, refused, rounding, seen, took};
use super::{expect, finish};

/// The largest length whose child steps fit: 9,007,199,254,740 units (Chi 3).
const DOWN_LIMIT: i64 = 9_007_199_254_740;

/// `count` child steps to units by `to_length` (Chi 4).
fn up(count: i64, direction: Direction) -> Seen<i64> {
    let how = rounding(direction, ParentGrid);
    seen(
        ChildSteps::new(count).and_then(|steps| steps.to_length(how)),
        Length::count,
    )
}

/// `count` child steps times `top`/`bottom` on the child grid (Chi 6).
fn child_times(count: i64, (top, bottom): (i64, i64), how: Rounding) -> Seen<i64> {
    let got = ChildSteps::new(count).and_then(|steps| steps.scale(Ratio::new(top, bottom)?, how));
    seen(got, ChildSteps::count)
}

/// `count` child steps times `top`/`bottom`, to units (Chi 6).
fn child_to_units(count: i64, (top, bottom): (i64, i64), how: Rounding) -> Seen<i64> {
    let got = ChildSteps::new(count)
        .and_then(|steps| steps.scale_to_length(Ratio::new(top, bottom)?, how));
    seen(got, Length::count)
}

/// `count` units times `top`/`bottom`, to child steps (Chi 6).
fn units_to_child(count: i64, (top, bottom): (i64, i64), how: Rounding) -> Seen<i64> {
    let got = Length::new(count)
        .and_then(|length| length.scale_to_child_steps(Ratio::new(top, bottom)?, how));
    seen(got, ChildSteps::count)
}

#[test]
#[allow(
    clippy::too_many_lines,
    reason = "one long, flat table of cases (code standard, section 5)"
)]
fn child_step_cases() {
    let pg = ParentGrid;
    let cases: Vec<Case<Seen<i64>>> = vec![
        (
            "N7 Chi 1 a unit halves to 500 child steps, exactly",
            child_times(1_000, (1, 2), rounding(Nearest, Scale)),
            took(500, (0, 1), Scale),
        ),
        (
            "N7 Chi 1 and to 250, exactly",
            child_times(500, (1, 2), rounding(Nearest, Scale)),
            took(250, (0, 1), Scale),
        ),
        (
            "N7 Chi 1 and to 125, exactly",
            child_times(250, (1, 2), rounding(Nearest, Scale)),
            took(125, (0, 1), Scale),
        ),
        (
            "N7 Chi 1 half of 125 child steps is not whole: nearest 63, lost +1/2",
            child_times(125, (1, 2), rounding(Nearest, Scale)),
            took(63, (1, 2), Scale),
        ),
        (
            "N7 Chi 1 500 child steps is half a unit: nearest 1, lost +1/2",
            up(500, Nearest),
            took(1, (1, 2), pg),
        ),
        (
            "N7 Chi 1 500 child steps, up, is 1, lost +1/2",
            up(500, Up),
            took(1, (1, 2), pg),
        ),
        (
            "N7 Chi 1 250 child steps is a quarter: nearest 0, lost -1/4",
            up(250, Nearest),
            took(0, (-1, 4), pg),
        ),
        (
            "N7 Chi 1 250 child steps, up, is 1, lost +3/4",
            up(250, Up),
            took(1, (3, 4), pg),
        ),
        (
            "N7 Chi 1 125 child steps is an eighth: up 1, lost +7/8",
            up(125, Up),
            took(1, (7, 8), pg),
        ),
        (
            "N7 Chi 4 1,500 child steps, nearest, is 2",
            up(1_500, Nearest),
            took(2, (1, 2), pg),
        ),
        (
            "N7 Chi 4 1,500 child steps, down, is 1",
            up(1_500, Down),
            took(1, (-1, 2), pg),
        ),
        (
            "N7 Chi 4 -500 child steps, nearest, is -1",
            up(-500, Nearest),
            took(-1, (-1, 2), pg),
        ),
        (
            "N7 Chi 4 -500 child steps, up, is 0",
            up(-500, Up),
            took(0, (1, 2), pg),
        ),
        (
            "N7 Chi 4 1 child step, nearest, is 0, lost -1/1,000",
            up(1, Nearest),
            took(0, (-1, 1_000), pg),
        ),
        (
            "N7 Chi 4 1 child step, up, is 1, lost +999/1,000",
            up(1, Up),
            took(1, (999, 1_000), pg),
        ),
        (
            "N7 Chi 4 125 child steps, nearest, is 0, lost -1/8",
            up(125, Nearest),
            took(0, (-1, 8), pg),
        ),
        (
            "N7 Chi 4 1,000 child steps is 1 unit, nothing lost",
            up(1_000, Nearest),
            took(1, (0, 1), pg),
        ),
        (
            "N7 Chi 4 the largest count goes up, never refused",
            up(LIMIT, Down),
            took(9_007_199_254_740, (-991, 1_000), pg),
        ),
        (
            "N7 Chi 6 unit to unit: 3 times 1/2, the loss in units",
            seen(
                Length::new(3)
                    .and_then(|one| one.scale(Ratio::new(1, 2)?, rounding(Nearest, Scale))),
                Length::count,
            ),
            took(2, (1, 2), Scale),
        ),
        (
            "N7 Chi 6 unit to child: 1 unit times 1/3 is 333, lost -1/3 child step",
            units_to_child(1, (1, 3), rounding(Nearest, Scale)),
            took(333, (-1, 3), Scale),
        ),
        (
            "N7 Chi 6 child to child: 1 child step times 1/3 is 0, lost -1/3",
            child_times(1, (1, 3), rounding(Nearest, Scale)),
            took(0, (-1, 3), Scale),
        ),
        (
            "N7 Chi 6 child to unit: 1 child step times 1/3 is 0, lost -1/3,000 unit",
            child_to_units(1, (1, 3), rounding(Nearest, Scale)),
            took(0, (-1, 3_000), Scale),
        ),
        (
            "N7 Chi 6 unit to child times 0/1 is zero",
            units_to_child(LIMIT, (0, 1), rounding(Up, Scale)),
            took(0, (0, 1), Scale),
        ),
        (
            "N7 Chi 6 child to child times 0/1 is zero",
            child_times(LIMIT, (0, 1), rounding(Up, Scale)),
            took(0, (0, 1), Scale),
        ),
        (
            "N7 Chi 6 child to unit times 0/1 is zero",
            child_to_units(-LIMIT, (0, 1), rounding(Down, Scale)),
            took(0, (0, 1), Scale),
        ),
        (
            "N7 Chi 6 unit to child: the largest length times 1/1 is child_step_range",
            units_to_child(LIMIT, (1, 1), rounding(Nearest, Scale)),
            refused(Refusal::ChildStepRange),
        ),
        (
            "N7 Chi 6 unit to child: 9,007,199,254,740 units times 1/1 fits",
            units_to_child(DOWN_LIMIT, (1, 1), rounding(Nearest, Scale)),
            took(9_007_199_254_740_000, (0, 1), Scale),
        ),
        (
            "N7 Chi 6 child to child: the largest count times 2/1 is child_step_range",
            child_times(LIMIT, (2, 1), rounding(Nearest, Scale)),
            refused(Refusal::ChildStepRange),
        ),
        (
            "N7 Chi 6 child to unit: the largest count times 2,000/1 is length_range",
            child_to_units(LIMIT, (2_000, 1), rounding(Nearest, Scale)),
            refused(Refusal::LengthRange),
        ),
        (
            "N7 Chi 6 child to unit: the largest count times 1,000/1 is the largest length",
            child_to_units(LIMIT, (1_000, 1), rounding(Nearest, Scale)),
            took(LIMIT, (0, 1), Scale),
        ),
        (
            "N7 Chi 6 unit to child in one working value: the largest length times 1/1,000",
            units_to_child(LIMIT, (1, 1_000), rounding(Nearest, Scale)),
            took(LIMIT, (0, 1), Scale),
        ),
        (
            "N7 Chi 7 L20 1,331 child steps times 5/4 to units is 2, lost +269/800",
            child_to_units(1_331, (5, 4), rounding(Nearest, pg)),
            took(2, (269, 800), pg),
        ),
        (
            "N7 Chi 7 L20 the trap: 1,331 child steps to units first is 1, lost -331/1,000",
            up(1_331, Nearest),
            took(1, (-331, 1_000), pg),
        ),
        (
            "N7 Chi 7 L20 and then 1 times 5/4 is 1, lost -1/4",
            seen(
                Length::new(1).and_then(|one| one.scale(Ratio::new(5, 4)?, rounding(Nearest, pg))),
                Length::count,
            ),
            took(1, (-1, 4), pg),
        ),
    ];
    let mut failures = Vec::new();
    for (case, got, want) in &cases {
        expect(&mut failures, case, got, want);
    }
    let divided = ChildSteps::new(5)
        .and_then(|steps| steps.scale(Ratio::new(0, 1)?.turn_over()?, rounding(Nearest, Scale)));
    expect(
        &mut failures,
        "N7 Chi 6 dividing child steps by 0/1 is divide_by_zero",
        &seen(divided, ChildSteps::count),
        &refused(Refusal::DivideByZero),
    );
    finish(&failures);
}
