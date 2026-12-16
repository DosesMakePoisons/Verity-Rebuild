//! Named cases for Chi 10's test on the reduced result alone, where the 1,000 of a step to the
//! child grid meets a count whose top is past 2^117 (brief 3.7, Chi 10 and the scale method
//! under the second table of 3.1; guide N7). The count's top is T = 3 x `LIMIT` x (2^63 - 1),
//! 249,230,249,209,671,698,472,326,115,474,014,211, 118 bits; T times 1,000 is 128 bits, past
//! 2^127 - 1. The 1,000 cancels against the bottoms and the reduced result fits, so a build
//! that multiplies the 1,000 in first (fault f24), or forms the tops before cancelling (f24b),
//! refuses the step. Each walk is checked whole, as in `walk_cases.rs`. Task list group K-Chi10
//! (amended 2026-12-10).

use verity_numbers::child_steps::ChildSteps;
use verity_numbers::length::Length;
use verity_numbers::rounding::Cause::ParentGrid;
use verity_numbers::rounding::Direction::{self, Down, Nearest, Up};
use verity_numbers::unrounded::{UnroundedChildSteps, UnroundedLength};

use super::support::{LIMIT, rounding};
use super::walk_cases::{Event, Trace, Walk, check_walks, ratio, rounded};

/// 2^63 - 1, the largest top or bottom of a ratio (decision 3).
const MOST: i64 = i64::MAX;
/// 6 x `LIMIT` / 7, the point both walks come back to, rounded: nearest and up
/// 7,720,456,504,063,707, lost +3/7; down 7,720,456,504,063,706, lost -4/7.
const BACK_UP: i64 = 7_720_456_504_063_707;
const BACK_DOWN: i64 = 7_720_456_504_063_706;

/// `LIMIT` units made unrounded, times `first` and then 3/1: exactly 3 x `LIMIT` x M over
/// `first`'s bottom.
fn to_t(trace: &mut Trace, first: (i64, i64)) -> Option<UnroundedLength> {
    let first = ratio(trace, first.0, first.1)?;
    let three = ratio(trace, 3, 1)?;
    let largest = trace.fits(Length::new(LIMIT))?;
    let local = trace.fits(UnroundedLength::new(largest).scale(first))?;
    trace.fits(local.scale(three))
}

/// From the child grid back to 6 x `LIMIT` / 7: times 1/M, then times `last`, then rounded in
/// `direction` with no origin.
fn back(
    trace: &mut Trace,
    local: UnroundedChildSteps,
    last: (i64, i64),
    direction: Direction,
) -> Option<()> {
    let undo = ratio(trace, 1, MOST)?;
    let last = ratio(trace, last.0, last.1)?;
    let local = trace.fits(local.scale(undo))?;
    let local = trace.fits(local.scale(last))?;
    trace.rounded(
        local.round(ChildSteps::ZERO, rounding(direction, ParentGrid)),
        ChildSteps::count,
    )?;
    Some(())
}

/// (a) The 1,000 cancels against the count's bottom, 125, and the ratio's, 8: `LIMIT` times
/// M/125 and 3/1 is T/125; to the child grid by 1/8 it is exactly T/1; then 1/M and 2/7.
fn against_both_bottoms(trace: &mut Trace, direction: Direction) -> Option<()> {
    let local = to_t(trace, (MOST, 125))?;
    let eighth = ratio(trace, 1, 8)?;
    let local = trace.fits(local.scale_to_child_steps(eighth))?;
    back(trace, local, (2, 7), direction)
}

/// (b) The 1,000 cancels against the ratio's bottom alone: `LIMIT` times M/1 and 3/1 is T/1;
/// to the child grid by 7/1,000 it is exactly 21 x `LIMIT` x M, 121 bits; then 1/M and 2/49.
fn against_the_ratio(trace: &mut Trace, direction: Direction) -> Option<()> {
    let local = to_t(trace, (MOST, 1))?;
    let step = ratio(trace, 7, 1_000)?;
    let local = trace.fits(local.scale_to_child_steps(step))?;
    back(trace, local, (2, 49), direction)
}

#[test]
fn thousand_against_a_large_top_cases() {
    let pg = ParentGrid;
    let near = vec![rounded(BACK_UP, (3, 7), pg)];
    let down = vec![rounded(BACK_DOWN, (-4, 7), pg)];
    let cases: Vec<(&str, Walk, Vec<Event>)> = vec![
        (
            "N7 Chi 10 the 1,000 cancels against both bottoms: T/125 to the child grid by 1/8 fits, and back, nearest, is 7,720,456,504,063,707, lost +3/7",
            |trace| against_both_bottoms(trace, Nearest),
            near.clone(),
        ),
        (
            "N7 Chi 10 the same, down, is 7,720,456,504,063,706, lost -4/7",
            |trace| against_both_bottoms(trace, Down),
            down.clone(),
        ),
        (
            "N7 Chi 10 the same, up, is 7,720,456,504,063,707, lost +3/7",
            |trace| against_both_bottoms(trace, Up),
            near.clone(),
        ),
        (
            "N7 Chi 10 the 1,000 cancels against the ratio's bottom: T/1 to the child grid by 7/1,000 fits, and back, nearest, is 7,720,456,504,063,707",
            |trace| against_the_ratio(trace, Nearest),
            near.clone(),
        ),
        (
            "N7 Chi 10 the same, down, is 7,720,456,504,063,706, lost -4/7",
            |trace| against_the_ratio(trace, Down),
            down,
        ),
        (
            "N7 Chi 10 the same, up, is 7,720,456,504,063,707, lost +3/7",
            |trace| against_the_ratio(trace, Up),
            near,
        ),
    ];
    check_walks(&cases);
}
