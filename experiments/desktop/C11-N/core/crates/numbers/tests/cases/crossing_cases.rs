//! Named cases for Chi 11's promise (brief 3.7; guide N7, X12): a count made unrounded,
//! scaled once and rounded with an origin of zero gives exactly what one level's rounding of
//! Chi 6 gives, result, loss or refusal, on both grids and every crossing, over the ends of
//! the range and a fixed-seed sample. No `round` ever gives `unrounded_range`. Task list group
//! K-Chi11.

use verity_numbers::child_steps::ChildSteps;
use verity_numbers::length::Length;
use verity_numbers::ratio::Ratio;
use verity_numbers::refusal::Refusal;
use verity_numbers::rounding::Cause::ParentGrid;
use verity_numbers::rounding::Direction::{Down, Nearest, Up};
use verity_numbers::rounding::Rounding;
use verity_numbers::unrounded::{UnroundedChildSteps, UnroundedLength};

use super::seeded::Seeded;
use super::support::{LIMIT, Seen, named, rounding, seen};
use super::{expect, finish};

/// 2^63 - 1, the largest top or bottom of a ratio (decision 3).
const MOST: i64 = i64::MAX;

/// The two answers for one crossing: by the unrounded count, and by Chi 6.
type Pair = (Seen<i64>, Seen<i64>);

/// Units to units.
fn unit_to_unit(count: i64, ratio: Ratio, how: Rounding) -> Pair {
    let length = Length::new(count);
    let unrounded = length.and_then(|one| {
        UnroundedLength::new(one)
            .scale(ratio)?
            .round(Length::ZERO, how)
    });
    let level = length.and_then(|one| one.scale(ratio, how));
    (seen(unrounded, Length::count), seen(level, Length::count))
}

/// Units to child steps.
fn unit_to_child(count: i64, ratio: Ratio, how: Rounding) -> Pair {
    let length = Length::new(count);
    let unrounded = length.and_then(|one| {
        UnroundedLength::new(one)
            .scale_to_child_steps(ratio)?
            .round(ChildSteps::ZERO, how)
    });
    let level = length.and_then(|one| one.scale_to_child_steps(ratio, how));
    (
        seen(unrounded, ChildSteps::count),
        seen(level, ChildSteps::count),
    )
}

/// Child steps to child steps.
fn child_to_child(count: i64, ratio: Ratio, how: Rounding) -> Pair {
    let steps = ChildSteps::new(count);
    let unrounded = steps.and_then(|one| {
        UnroundedChildSteps::new(one)
            .scale(ratio)?
            .round(ChildSteps::ZERO, how)
    });
    let level = steps.and_then(|one| one.scale(ratio, how));
    (
        seen(unrounded, ChildSteps::count),
        seen(level, ChildSteps::count),
    )
}

/// Child steps to units.
fn child_to_unit(count: i64, ratio: Ratio, how: Rounding) -> Pair {
    let steps = ChildSteps::new(count);
    let unrounded = steps.and_then(|one| {
        UnroundedChildSteps::new(one)
            .scale_to_length(ratio)?
            .round(Length::ZERO, how)
    });
    let level = steps.and_then(|one| one.scale_to_length(ratio, how));
    (seen(unrounded, Length::count), seen(level, Length::count))
}

/// The four crossings of one level, each with its name.
type Crossing = fn(i64, Ratio, Rounding) -> Pair;
const CROSSINGS: [(&str, Crossing); 4] = [
    ("unit to unit", unit_to_unit),
    ("unit to child", unit_to_child),
    ("child to child", child_to_child),
    ("child to unit", child_to_unit),
];

/// The counts and ratios: the ends, zero and each side of it, then fixed-seed draws.
fn sample() -> Vec<(i64, (i64, i64))> {
    let ends = [LIMIT, -LIMIT, 0, 1, -1, 9_007_199_254_740];
    let ratios = [
        (1, 1),
        (0, 1),
        (-1, 1),
        (1, 2),
        (-1, 2),
        (2, 1),
        (MOST, 1),
        (1, MOST),
        (MOST, MOST - 1),
        (-MOST, 3),
        (1, 1_000),
        (1_000, 1),
    ];
    let mut items: Vec<(i64, (i64, i64))> = ends
        .iter()
        .flat_map(|count| ratios.map(|ratio| (*count, ratio)))
        .collect();
    let mut seeded = Seeded::new(0x0043_6869_0011);
    for index in 0..1_500_u32 {
        let count = seeded.within(-LIMIT, LIMIT);
        let ratio = if index.is_multiple_of(3) {
            (seeded.within(-MOST, MOST), seeded.within(1, MOST))
        } else {
            (seeded.within(-5_000, 5_000), seeded.within(1, 5_000))
        };
        items.push((count, ratio));
    }
    items
}

/// One crossing over the whole sample: the inputs whose two answers differ, how many gave
/// `unrounded_range`, and how many ratios of the sample were refused.
fn compare(
    items: &[(i64, (i64, i64))],
    crossing: Crossing,
    how: Rounding,
) -> (Vec<String>, u32, u32) {
    let mut differ = Vec::new();
    let mut working = 0_u32;
    let mut refused_inputs = 0_u32;
    for (count, (top, bottom)) in items {
        let Ok(ratio) = Ratio::new(*top, *bottom) else {
            refused_inputs = refused_inputs.saturating_add(1);
            continue;
        };
        let (unrounded, level) = crossing(*count, ratio, how);
        if unrounded == Err(named(Refusal::UnroundedRange)) {
            working = working.saturating_add(1);
        }
        if unrounded != level {
            differ.push(format!(
                "{count} x {top}/{bottom}: {unrounded:?} against {level:?}"
            ));
        }
    }
    (differ, working, refused_inputs)
}

#[test]
fn one_level_cases() {
    let items = sample();
    let mut failures = Vec::new();
    for (name, crossing) in CROSSINGS {
        for direction in [Nearest, Down, Up] {
            let (differ, working, refused_inputs) =
                compare(&items, crossing, rounding(direction, ParentGrid));
            let first: Vec<&String> = differ.iter().take(3).collect();
            let case = format!(
                "N7 Chi 11 {name}, {direction:?}: made unrounded, scaled and rounded equals Chi 6 for {} inputs; differing: {}, the first {first:?}",
                items.len(),
                differ.len()
            );
            expect(&mut failures, &case, &differ.len(), &0);
            let case = format!(
                "N7 Chi 10 {name}, {direction:?}: from a whole count one scale always fits, and no round gives unrounded_range"
            );
            expect(&mut failures, &case, &working, &0);
            let case = format!(
                "N4 Rat 2 {name}, {direction:?}: every ratio of the sample is within the limits"
            );
            expect(&mut failures, &case, &refused_inputs, &0);
        }
    }
    finish(&failures);
}
