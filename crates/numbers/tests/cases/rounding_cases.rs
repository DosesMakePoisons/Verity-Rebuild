//! Named cases for named rounding itself (brief 3.4; guide N3): what it hands back (Rnd 2),
//! the size of the loss and its agreement with the case writer's own division over a
//! fixed-seed sample (Rnd 3, X12), a half found with a bottom near 2^127 (Rnd 4), and the
//! causes' fixed names (Rnd 5). Task list groups K-Rnd2 to K-Rnd5.

use verity_numbers::angle::Angle;
use verity_numbers::child_steps::ChildSteps;
use verity_numbers::decimal::Decimal;
use verity_numbers::length::Length;
use verity_numbers::ratio::Ratio;
use verity_numbers::refusal::Refusal;
use verity_numbers::rounding::Cause::{ParentGrid, Scale, Typed, WorkingLimit};
use verity_numbers::rounding::Direction::{Down, Nearest, Up};
use verity_numbers::rounding::{Cause, Direction};
use verity_numbers::skew::Skew;

use super::exact::times;
use super::length_cases::times as length_times;
use super::seeded::Seeded;
use super::support::{Case, LIMIT, Lost, Seen, refused, rounding, seen, took};
use super::{expect, finish};

/// 2^63 - 1, the largest top or bottom of a ratio (decision 3).
const MOST: i64 = i64::MAX;

/// A decimal as a case compares it.
fn shown(decimal: Decimal) -> (i64, u8) {
    (decimal.digits(), decimal.places())
}

#[test]
fn handed_back_cases() {
    let how = rounding(Up, Typed);
    let mut failures = Vec::new();
    let length = Length::new(3).and_then(|length| length.scale(Ratio::new(1, 2)?, how));
    expect(
        &mut failures,
        "N3 Rnd 2 a length rounding hands back result, lost and cause",
        &seen(length, Length::count),
        &took(2, (1, 2), Typed),
    );
    let steps = ChildSteps::new(3).and_then(|steps| steps.scale(Ratio::new(1, 2)?, how));
    expect(
        &mut failures,
        "N3 Rnd 2 a child-step rounding hands back result, lost and cause",
        &seen(steps, ChildSteps::count),
        &took(2, (1, 2), Typed),
    );
    let decimal = Decimal::new(125, 2).and_then(|decimal| decimal.to_places(1, how));
    expect(
        &mut failures,
        "N3 Rnd 2 a decimal rounding hands back result, lost and cause",
        &seen(decimal, shown),
        &took((13, 1), (1, 2), Typed),
    );
    let angle = Decimal::new(15, 1).and_then(|decimal| decimal.to_angle(Ratio::new(1, 1)?, how));
    expect(
        &mut failures,
        "N3 Rnd 2 an angle rounding hands back result, lost and cause",
        &seen(angle, Angle::count),
        &took(2, (1, 2), Typed),
    );
    let skew = Decimal::new(15, 1).and_then(|decimal| decimal.to_skew(Ratio::new(1, 1)?, how));
    expect(
        &mut failures,
        "N3 Rnd 2 a skew rounding hands back result, lost and cause",
        &seen(skew, Skew::count),
        &took(2, (1, 2), Typed),
    );
    finish(&failures);
}

/// The case writer's own answer for `count` times `top`/`bottom`, by `Length::scale`.
fn worked(count: i64, ratio: (i64, i64), direction: Direction) -> Seen<i64> {
    match times(count, ratio, direction) {
        Some((whole, lost)) => match i64::try_from(whole) {
            Ok(whole) if (-LIMIT..=LIMIT).contains(&whole) => Ok((whole, lost, Scale)),
            Ok(_) | Err(_) => refused(Refusal::LengthRange),
        },
        None => refused(Refusal::NotFinite),
    }
}

/// Whether `lost` lies where Rnd 3 keeps a loss in `direction`.
fn is_inside(lost: Lost, direction: Direction) -> bool {
    let Lost::Exact(top, bottom) = lost else {
        return false;
    };
    let size = top.unsigned_abs();
    let whole = bottom.unsigned_abs();
    let within_half = size.checked_mul(2).is_some_and(|twice| twice <= whole);
    bottom > 0
        && match direction {
            Direction::Nearest => within_half,
            Direction::Down => top <= 0 && size < whole,
            Direction::Up => top >= 0 && size < whole,
        }
}

/// The lengths and ratios of the sample: both ends, zero and each side of it, then
/// fixed-seed draws across the whole range of each.
fn sample() -> Vec<(i64, (i64, i64))> {
    let mut items = vec![
        (LIMIT, (1, 1)),
        (-LIMIT, (1, 1)),
        (LIMIT, (MOST, MOST - 1)),
        (-LIMIT, (MOST, MOST - 1)),
        (LIMIT, (1, MOST)),
        (-LIMIT, (-1, MOST)),
        (LIMIT, (-MOST, MOST)),
        (0, (MOST, 1)),
        (1, (1, 2)),
        (-1, (1, 2)),
        (1, (MOST - 1, MOST)),
        (-1, (MOST - 1, MOST)),
    ];
    let mut seeded = Seeded::new(0x0052_6E64_0003);
    for index in 0..2_000_u32 {
        let count = seeded.within(-LIMIT, LIMIT);
        let wide = index.is_multiple_of(2);
        let (top, bottom) = if wide {
            (seeded.within(-MOST, MOST), seeded.within(1, MOST))
        } else {
            (
                seeded.within(-1_000_000, 1_000_000),
                seeded.within(1, 1_000_000),
            )
        };
        items.push((count, (top, bottom)));
    }
    items
}

/// The sample in one direction: the inputs whose answer differs from the case writer's,
/// and how many losses lie outside where Rnd 3 keeps them.
fn compare(items: &[(i64, (i64, i64))], direction: Direction) -> (Vec<String>, u32) {
    let mut differ = Vec::new();
    let mut outside = 0_u32;
    for (count, ratio) in items {
        let got = length_times(*count, *ratio, rounding(direction, Scale));
        if let Ok((_, lost, _)) = got
            && !is_inside(lost, direction)
        {
            outside = outside.saturating_add(1);
        }
        let want = worked(*count, *ratio, direction);
        if got != want {
            differ.push(format!("{count} x {ratio:?}: got {got:?}, want {want:?}"));
        }
    }
    (differ, outside)
}

#[test]
fn loss_sample_cases() {
    let items = sample();
    let mut failures = Vec::new();
    for direction in [Nearest, Down, Up] {
        let (differ, outside) = compare(&items, direction);
        let first: Vec<&String> = differ.iter().take(3).collect();
        let case = format!(
            "N3 Rnd 3 {direction:?}: {} of {} lengths and ratios differ from the case writer's own division, the first {first:?}",
            differ.len(),
            items.len()
        );
        expect(&mut failures, &case, &differ.len(), &0);
        let case = format!("N3 Rnd 3 {direction:?}: every loss lies where Rnd 3 keeps it");
        expect(&mut failures, &case, &outside, &0);
    }
    finish(&failures);
}

#[test]
fn half_cases() {
    let half = |ratio: (i64, i64), direction: Direction| {
        let how = rounding(direction, Typed);
        let got = Decimal::new(500_000_000_000_000_000, 18)
            .and_then(|decimal| decimal.to_length(Ratio::new(ratio.0, ratio.1)?, how));
        seen(got, Length::count)
    };
    let under = (MOST - 1, MOST);
    let over = (MOST, MOST - 1);
    let cases: Vec<Case<Seen<i64>>> = vec![
        (
            "N3 Rnd 4 0.5 times (2^63-2)/(2^63-1), just under a half, nearest is 0",
            half(under, Nearest),
            took(
                0,
                (-4_611_686_018_427_387_903, 9_223_372_036_854_775_807),
                Typed,
            ),
        ),
        (
            "N3 Rnd 4 0.5 times (2^63-2)/(2^63-1), up is 1",
            half(under, Up),
            took(
                1,
                (4_611_686_018_427_387_904, 9_223_372_036_854_775_807),
                Typed,
            ),
        ),
        (
            "N3 Rnd 4 0.5 times (2^63-1)/(2^63-2), just over a half, nearest is 1",
            half(over, Nearest),
            took(
                1,
                (9_223_372_036_854_775_805, 18_446_744_073_709_551_612),
                Typed,
            ),
        ),
        (
            "N3 Rnd 4 0.5 times (2^63-1)/(2^63-2), down is 0",
            half(over, Down),
            took(
                0,
                (-9_223_372_036_854_775_807, 18_446_744_073_709_551_612),
                Typed,
            ),
        ),
    ];
    let mut failures = Vec::new();
    for (case, got, want) in &cases {
        expect(&mut failures, case, got, want);
    }
    finish(&failures);
}

#[test]
fn cause_name_cases() {
    let cases: [(&str, Cause, &str); 4] = [
        ("N3 Rnd 5 the cause typed is named typed", Typed, "typed"),
        ("N3 Rnd 5 the cause scale is named scale", Scale, "scale"),
        (
            "N3 Rnd 5 the cause parent_grid is named parent_grid",
            ParentGrid,
            "parent_grid",
        ),
        (
            "N3 Rnd 5 the cause working_limit is named working_limit",
            WorkingLimit,
            "working_limit",
        ),
    ];
    let mut failures = Vec::new();
    for (case, cause, name) in cases {
        expect(&mut failures, case, &cause.name(), &name);
    }
    finish(&failures);
}
