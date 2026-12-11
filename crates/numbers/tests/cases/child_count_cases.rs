//! Named cases for counts of child steps among their own kind, the exact step down and the
//! step back up (brief 3.7, Chi 2, Chi 3, Chi 5; guide N7, X9, X10), and the unrounded count
//! made, negated, scaled by zero and rounded with an origin (Chi 9 to Chi 11). Task list
//! groups K-Chi2, K-Chi3, K-Chi5, K-Chi9 and K-Chi10.

use verity_numbers::child_steps::ChildSteps;
use verity_numbers::length::Length;
use verity_numbers::ratio::Ratio;
use verity_numbers::refusal::Refusal;
use verity_numbers::rounding::Cause::ParentGrid;
use verity_numbers::rounding::Direction::{Down, Nearest, Up};
use verity_numbers::rounding::Rounded;
use verity_numbers::unrounded::{UnroundedChildSteps, UnroundedLength};

use super::seeded::Seeded;
use super::support::{Case, LIMIT, Named, plain, refused, rounding, seen, took};
use super::{expect, finish};

/// The largest length whose child steps fit: 9,007,199,254,740 units (Chi 3).
const DOWN_LIMIT: i64 = 9_007_199_254_740;

/// `count` units down to child steps (Chi 3).
fn down(count: i64) -> Result<i64, Named> {
    plain(
        Length::new(count).and_then(Length::to_child_steps),
        ChildSteps::count,
    )
}

#[test]
#[allow(
    clippy::too_many_lines,
    reason = "one long, flat table of cases (code standard, section 5)"
)]
fn child_count_cases() {
    let sum = |first: i64, second: i64| {
        plain(
            ChildSteps::new(first).and_then(|one| one.plus(ChildSteps::new(second)?)),
            ChildSteps::count,
        )
    };
    let difference = |first: i64, second: i64| {
        plain(
            ChildSteps::new(first).and_then(|one| one.minus(ChildSteps::new(second)?)),
            ChildSteps::count,
        )
    };
    let range = || refused(Refusal::ChildStepRange);
    let cases: Vec<Case<Result<i64, Named>>> = vec![
        (
            "N7 Chi 2 the largest count is taken",
            plain(ChildSteps::new(LIMIT), ChildSteps::count),
            Ok(LIMIT),
        ),
        (
            "N7 Chi 2 the smallest count is taken",
            plain(ChildSteps::new(-LIMIT), ChildSteps::count),
            Ok(-LIMIT),
        ),
        (
            "N7 Chi 2 one past the largest is child_step_range",
            plain(ChildSteps::new(LIMIT + 1), ChildSteps::count),
            range(),
        ),
        (
            "N7 Chi 2 one past the smallest is child_step_range",
            plain(ChildSteps::new(-LIMIT - 1), ChildSteps::count),
            range(),
        ),
        (
            "N7 Chi 2 ZERO is the count 0",
            Ok(ChildSteps::ZERO.count()),
            Ok(0),
        ),
        ("N7 Chi 2 3 plus 4 is 7", sum(3, 4), Ok(7)),
        ("N7 Chi 2 3 minus 4 is -1", difference(3, 4), Ok(-1)),
        (
            "N7 Chi 2 the largest plus 1 is child_step_range",
            sum(LIMIT, 1),
            range(),
        ),
        (
            "N7 Chi 2 the smallest minus 1 is child_step_range",
            difference(-LIMIT, 1),
            range(),
        ),
        (
            "N7 Chi 2 the largest negated is the smallest",
            plain(
                ChildSteps::new(LIMIT).map(ChildSteps::negate),
                ChildSteps::count,
            ),
            Ok(-LIMIT),
        ),
        (
            "N7 Chi 3 X9 9,007,199,254,740 units go down to 9,007,199,254,740,000 child steps",
            down(DOWN_LIMIT),
            Ok(9_007_199_254_740_000),
        ),
        (
            "N7 Chi 3 X9 -9,007,199,254,740 units go down to -9,007,199,254,740,000",
            down(-DOWN_LIMIT),
            Ok(-9_007_199_254_740_000),
        ),
        (
            "N7 Chi 3 X9 9,007,199,254,741 units is child_step_range",
            down(DOWN_LIMIT + 1),
            range(),
        ),
        (
            "N7 Chi 3 X9 -9,007,199,254,741 units is child_step_range",
            down(-DOWN_LIMIT - 1),
            range(),
        ),
        (
            "N7 Chi 3 X9 the largest length does not wrap going down",
            down(LIMIT),
            range(),
        ),
        (
            "N7 Chi 3 X9 1 unit is 1,000 child steps",
            down(1),
            Ok(1_000),
        ),
        (
            "N7 Chi 3 X9 -7 units is -7,000 child steps",
            down(-7),
            Ok(-7_000),
        ),
    ];
    let mut failures = Vec::new();
    for (case, got, want) in &cases {
        expect(&mut failures, case, got, want);
    }
    let ordered = ChildSteps::new(-3)
        .and_then(|lower| Ok(lower < ChildSteps::new(3)? && lower == ChildSteps::new(-3)?));
    expect(
        &mut failures,
        "N7 Chi 2 order and equality go by count",
        &ordered,
        &Ok(true),
    );
    finish(&failures);
}

#[test]
fn down_and_up_cases() {
    let mut seeded = Seeded::new(0x0043_6869_0005);
    let mut counts = vec![DOWN_LIMIT, -DOWN_LIMIT, 0, 1, -1];
    counts.extend((0..1_000).map(|_| seeded.within(-DOWN_LIMIT, DOWN_LIMIT)));
    let mut failures = Vec::new();
    for direction in [Nearest, Down, Up] {
        let how = rounding(direction, ParentGrid);
        let differ: Vec<i64> = counts
            .iter()
            .copied()
            .filter(|count| {
                let back = Length::new(*count)
                    .and_then(Length::to_child_steps)
                    .and_then(|steps| steps.to_length(how));
                seen(back, Length::count) != took(*count, (0, 1), ParentGrid)
            })
            .collect();
        let first: Vec<&i64> = differ.iter().take(3).collect();
        let case = format!(
            "N7 Chi 5 X10 down then up, {direction:?}, gives back each of {} lengths, nothing lost; differing: {}, the first {first:?}",
            counts.len(),
            differ.len()
        );
        expect(&mut failures, &case, &differ.len(), &0);
    }
    finish(&failures);
}

#[test]
#[allow(
    clippy::too_many_lines,
    reason = "one long, flat table of cases (code standard, section 5)"
)]
fn unrounded_cases() {
    let near = rounding(Nearest, ParentGrid);
    let mut failures = Vec::new();
    for count in [LIMIT, -LIMIT, 0] {
        for direction in [Nearest, Down, Up] {
            let how = rounding(direction, ParentGrid);
            let length = Length::new(count)
                .and_then(|one| UnroundedLength::new(one).round(Length::ZERO, how));
            expect(
                &mut failures,
                &format!(
                    "N7 Chi 9 {count} units made unrounded and rounded {direction:?} is itself"
                ),
                &seen(length, Length::count),
                &took(count, (0, 1), ParentGrid),
            );
            let steps = ChildSteps::new(count)
                .and_then(|one| UnroundedChildSteps::new(one).round(ChildSteps::ZERO, how));
            expect(
                &mut failures,
                &format!(
                    "N7 Chi 9 {count} child steps made unrounded and rounded {direction:?} is itself"
                ),
                &seen(steps, ChildSteps::count),
                &took(count, (0, 1), ParentGrid),
            );
        }
        let length = Length::new(count)
            .and_then(|one| UnroundedLength::new(one).negate().round(Length::ZERO, near));
        expect(
            &mut failures,
            &format!("N7 Chi 9 {count} units made unrounded and negated is its negative"),
            &plain(length.map(Rounded::result), Length::count),
            &plain(Length::new(count).map(Length::negate), Length::count),
        );
        let steps = ChildSteps::new(count).and_then(|one| {
            UnroundedChildSteps::new(one)
                .negate()
                .round(ChildSteps::ZERO, near)
        });
        expect(
            &mut failures,
            &format!("N7 Chi 9 {count} child steps made unrounded and negated is its negative"),
            &plain(steps.map(Rounded::result), ChildSteps::count),
            &plain(
                ChildSteps::new(count).map(ChildSteps::negate),
                ChildSteps::count,
            ),
        );
    }
    let zero = Length::new(5).and_then(|one| {
        UnroundedLength::new(one)
            .scale(Ratio::new(0, 1)?)?
            .round(Length::ZERO, near)
    });
    expect(
        &mut failures,
        "N7 Chi 10 an unrounded count times 0/1 is zero",
        &seen(zero, Length::count),
        &took(0, (0, 1), ParentGrid),
    );
    let zero = ChildSteps::new(LIMIT).and_then(|one| {
        UnroundedChildSteps::new(one)
            .scale_to_length(Ratio::new(0, 1)?)?
            .round(Length::ZERO, near)
    });
    expect(
        &mut failures,
        "N7 Chi 10 an unrounded count times 0/1 to the other grid is zero",
        &seen(zero, Length::count),
        &took(0, (0, 1), ParentGrid),
    );
    let wide = Length::new(LIMIT).and_then(|one| {
        UnroundedLength::new(one)
            .plus(one)?
            .round(Length::new(-LIMIT)?, near)
    });
    expect(
        &mut failures,
        "N7 Chi 10 an add does not check a count's range: the largest plus the largest, then less the largest, is the largest",
        &seen(wide, Length::count),
        &took(LIMIT, (0, 1), ParentGrid),
    );
    let past =
        Length::new(LIMIT).and_then(|one| UnroundedLength::new(one).round(Length::new(1)?, near));
    expect(
        &mut failures,
        "N7 Chi 11 the range is checked on the sum with the origin: the largest plus 1 is length_range",
        &seen(past, Length::count),
        &refused(Refusal::LengthRange),
    );
    let past = ChildSteps::new(-LIMIT)
        .and_then(|one| UnroundedChildSteps::new(one).round(ChildSteps::new(-1)?, near));
    expect(
        &mut failures,
        "N7 Chi 11 the smallest count less 1 is child_step_range",
        &seen(past, ChildSteps::count),
        &refused(Refusal::ChildStepRange),
    );
    let origin = ChildSteps::new(7).and_then(|one| {
        UnroundedChildSteps::new(one)
            .scale(Ratio::new(1, 2)?)?
            .round(ChildSteps::new(-10)?, near)
    });
    expect(
        &mut failures,
        "N7 Chi 11 the origin is added after the rounding: 7/2 rounds to 4, lost +1/2, then -10 gives -6",
        &seen(origin, ChildSteps::count),
        &took(-6, (1, 2), ParentGrid),
    );
    finish(&failures);
}
