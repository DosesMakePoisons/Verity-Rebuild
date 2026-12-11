//! Named cases for the walks of Chi 13 that meet the limit of the working (brief 3.7; guide
//! N7, decisions 18, 19 and 21, Rnd 4, L12), each followed by hand by the rule of Chi 12 with
//! the public operations and checked whole: "at the limit", "the fallback", "two fallbacks",
//! "down, through a fallback", "down and up, with a scale below zero still to come", "a
//! failed add", "the 1,000 cancels" and "a local distance past the range". Where Chi 12 turns
//! a fallback's direction, the case writes the direction it turns to. Task list groups
//! K-Chi10 and K-Chi13.

use verity_numbers::child_steps::ChildSteps;
use verity_numbers::length::Length;
use verity_numbers::refusal::Refusal;
use verity_numbers::rounding::Cause::{ParentGrid, Scale, WorkingLimit};
use verity_numbers::rounding::Direction::{self, Down, Nearest, Up};
use verity_numbers::unrounded::{UnroundedChildSteps, UnroundedLength};

use super::support::{LIMIT, rounding};
use super::walk_cases::{Event, Trace, Walk, check_walks, largest, ratio, refusal, rounded};

/// The first ratio of "at the limit": 9,223,372,036,854,775,781/9,223,372,036,854,775,783.
const FIRST: (i64, i64) = (9_223_372_036_854_775_781, 9_223_372_036_854_775_783);
/// Its second ratio: 9,999,999,999,999,997/9,999,999,999,999,999.
const SECOND: (i64, i64) = (9_999_999_999_999_997, 9_999_999_999_999_999);
/// The unrounded count of "at the limit", in units: its top and its bottom, above 2^126.
const TOP: i128 = 91_957_019_207_442_086_949_464_237_767_365_639_029;
const BOTTOM: i128 = 92_233_720_368_547_748_606_627_963_145_224_217_000;
/// What rounding it to 1 loses, over `BOTTOM`.
const LOSS: i128 = 276_701_161_105_661_657_163_725_377_858_577_971;
/// q: 7,968,000,000,000,000,001/8,000,000,000,000,000,001, a little over 0.996.
const Q: (i64, i64) = (7_968_000_000_000_000_001, 8_000_000_000_000_000_001);
/// The bottom of q, and of q in lowest terms after the factor 9 is cancelled.
const Q_BOTTOM: i128 = 8_000_000_000_000_000_001;
const Q_NINTH: i128 = 888_888_888_888_888_889;

/// "At the limit": 997 child steps times `FIRST` onto a child grid, origin 0, then times
/// `SECOND` to units. It fits, with a bottom above 2^126.
fn at_the_limit(trace: &mut Trace) -> Option<UnroundedLength> {
    let first = ratio(trace, FIRST.0, FIRST.1)?;
    let second = ratio(trace, SECOND.0, SECOND.1)?;
    let local = UnroundedChildSteps::new(trace.fits(ChildSteps::new(997))?);
    let local = trace.fits(local.scale(first))?;
    let added = trace.fits(local.plus(ChildSteps::ZERO))?;
    trace.fits(added.scale_to_length(second))
}

/// "At the limit", rounded `direction` after the count `count` is added.
fn at_the_limit_plus(trace: &mut Trace, count: i64, direction: Direction) -> Option<()> {
    let local = at_the_limit(trace)?;
    let count = trace.fits(Length::new(count))?;
    let added = trace.fits(local.plus(count))?;
    trace.rounded(
        added.round(Length::ZERO, rounding(direction, ParentGrid)),
        Length::count,
    )?;
    Some(())
}

/// "At the limit", with +2 added: refused.
fn at_the_limit_plus_two(trace: &mut Trace) -> Option<()> {
    let local = at_the_limit(trace)?;
    let two = trace.fits(Length::new(2))?;
    trace.fails(local.plus(two));
    Some(())
}

/// "The fallback": as "at the limit" from 1,997 child steps. The second scale does not fit,
/// so the first is rounded, the origin 0 added, and the scale taken again from that count.
fn the_fallback(trace: &mut Trace) -> Option<()> {
    let first = ratio(trace, FIRST.0, FIRST.1)?;
    let second = ratio(trace, SECOND.0, SECOND.1)?;
    let local = UnroundedChildSteps::new(trace.fits(ChildSteps::new(1_997))?);
    let local = trace.fits(local.scale(first))?;
    let added = trace.fits(local.plus(ChildSteps::ZERO))?;
    trace.fails(added.scale_to_length(second));
    let count = trace.rounded(
        local.round(ChildSteps::ZERO, rounding(Nearest, WorkingLimit)),
        ChildSteps::count,
    )?;
    let local = trace.fits(UnroundedChildSteps::new(count).scale_to_length(second))?;
    trace.rounded(
        local.round(Length::ZERO, rounding(Nearest, ParentGrid)),
        Length::count,
    )?;
    Some(())
}

/// "Two fallbacks": 100 child steps times q onto a child grid three times, then times
/// 1,000/1 to units, origins 0. The second and the third scale each fall back.
fn two_fallbacks(trace: &mut Trace) -> Option<()> {
    let q = ratio(trace, Q.0, Q.1)?;
    let to_units = ratio(trace, 1_000, 1)?;
    let count = trace.fits(ChildSteps::new(100))?;
    let mut local = trace.fits(UnroundedChildSteps::new(count).scale(q))?;
    for _ in 0..2 {
        let added = trace.fits(local.plus(ChildSteps::ZERO))?;
        trace.fails(added.scale(q));
        let count = trace.rounded(
            local.round(ChildSteps::ZERO, rounding(Nearest, WorkingLimit)),
            ChildSteps::count,
        )?;
        local = trace.fits(UnroundedChildSteps::new(count).scale(q))?;
    }
    let added = trace.fits(local.plus(ChildSteps::ZERO))?;
    let local = trace.fits(added.scale_to_length(to_units))?;
    trace.rounded(
        local.round(Length::ZERO, rounding(Nearest, ParentGrid)),
        Length::count,
    )?;
    Some(())
}

/// 100 child steps times q, then times `second`, on the child grid: the second scale does
/// not fit, so the first is rounded in the `middle` direction and the top in `top`.
fn with_second(
    trace: &mut Trace,
    second: (i64, i64),
    (middle, top): (Direction, Direction),
) -> Option<()> {
    let q = ratio(trace, Q.0, Q.1)?;
    let second = ratio(trace, second.0, second.1)?;
    let count = trace.fits(ChildSteps::new(100))?;
    let local = trace.fits(UnroundedChildSteps::new(count).scale(q))?;
    let added = trace.fits(local.plus(ChildSteps::ZERO))?;
    trace.fails(added.scale(second));
    let count = trace.rounded(
        local.round(ChildSteps::ZERO, rounding(middle, WorkingLimit)),
        ChildSteps::count,
    )?;
    let local = trace.fits(UnroundedChildSteps::new(count).scale(second))?;
    trace.rounded(
        local.round(ChildSteps::ZERO, rounding(top, ParentGrid)),
        ChildSteps::count,
    )?;
    Some(())
}

/// "A failed add": the levels of "at the limit", with an origin of 2 units for the level
/// that lands on units, and above it a level with the ratio 0/1 on the unit grid, origin 0.
fn failed_add(trace: &mut Trace) -> Option<()> {
    let zero = ratio(trace, 0, 1)?;
    let local = at_the_limit(trace)?;
    let two = trace.fits(Length::new(2))?;
    trace.fails(local.plus(two));
    let count = trace.rounded(
        local.round(two, rounding(Nearest, WorkingLimit)),
        Length::count,
    )?;
    let local = trace.fits(UnroundedLength::new(count).scale(zero))?;
    trace.rounded(
        local.round(Length::ZERO, rounding(Nearest, ParentGrid)),
        Length::count,
    )?;
    Some(())
}

/// "The 1,000 cancels": the largest count of child steps times
/// 1,000,000,000,001/1,000,000,000,003 to units, origin 0, then times
/// 4,000,000,001/1,000,000,000,007 onto a child grid.
fn thousand_cancels(trace: &mut Trace) -> Option<()> {
    let first = ratio(trace, 1_000_000_000_001, 1_000_000_000_003)?;
    let second = ratio(trace, 4_000_000_001, 1_000_000_000_007)?;
    let local = UnroundedChildSteps::new(trace.fits(ChildSteps::new(LIMIT))?);
    let local = trace.fits(local.scale_to_length(first))?;
    let added = trace.fits(local.plus(Length::ZERO))?;
    let local = trace.fits(added.scale_to_child_steps(second))?;
    trace.rounded(
        local.round(ChildSteps::ZERO, rounding(Nearest, ParentGrid)),
        ChildSteps::count,
    )?;
    Some(())
}

/// "A local distance past the range": the largest length times 2/1, with the top origin
/// minus the largest length, is the largest length.
fn past_the_range(trace: &mut Trace) -> Option<()> {
    let double = ratio(trace, 2, 1)?;
    let local = largest(trace)?;
    let local = trace.fits(local.scale(double))?;
    let origin = trace.fits(Length::new(-LIMIT))?;
    trace.rounded(
        local.round(origin, rounding(Nearest, ParentGrid)),
        Length::count,
    )?;
    Some(())
}

/// The same scale by `Length::scale`, which hands back the rounded distance itself.
fn past_the_range_alone(trace: &mut Trace) -> Option<()> {
    let double = ratio(trace, 2, 1)?;
    let largest = trace.fits(Length::new(LIMIT))?;
    trace.fails(largest.scale(double, rounding(Nearest, Scale)));
    Some(())
}

#[test]
#[allow(
    clippy::too_many_lines,
    reason = "one long, flat table of cases (code standard, section 5)"
)]
fn fallback_cases() {
    let (pg, wl) = (ParentGrid, WorkingLimit);
    let working = || refusal(Refusal::UnroundedRange);
    let q_loss = (3_200_000_000_000_000_000, Q_BOTTOM);
    let cases: Vec<(&str, Walk, Vec<Event>)> = vec![
        (
            "N7 Chi 13 Rnd 4 L12 at the limit: nearest 1, its doubled remainder past 2^127 - 1",
            |trace| at_the_limit_plus(trace, 0, Nearest),
            vec![rounded(1, (LOSS, BOTTOM), pg)],
        ),
        (
            "N7 Chi 10 at the limit, the count -2 added fits though 2 times the bottom does not; down shows its top",
            |trace| at_the_limit_plus(trace, -2, Down),
            vec![rounded(-2, (-TOP, BOTTOM), pg)],
        ),
        (
            "N7 Chi 10 at the limit, the count -2 added, nearest, is -1",
            |trace| at_the_limit_plus(trace, -2, Nearest),
            vec![rounded(-1, (LOSS, BOTTOM), pg)],
        ),
        (
            "N7 Chi 10 at the limit, the count +2 added is unrounded_range",
            at_the_limit_plus_two,
            vec![working()],
        ),
        (
            "N7 Chi 13 the fallback: the second scale is unrounded_range; 1,997 with working_limit, then 2 with parent_grid",
            the_fallback,
            vec![
                working(),
                rounded(1_997, (3_994, 9_223_372_036_854_775_783), wl),
                rounded(2, (30_000_000_000_003_991, 9_999_999_999_999_999_000), pg),
            ],
        ),
        (
            "N7 Chi 13 two fallbacks: three losses handed on, in order",
            two_fallbacks,
            vec![
                working(),
                rounded(100, q_loss, wl),
                working(),
                rounded(100, q_loss, wl),
                rounded(100, q_loss, pg),
            ],
        ),
        (
            "N7 Chi 13 down, through a fallback: the middle down to 99, the top down to 98",
            |trace| with_second(trace, Q, (Down, Down)),
            vec![
                working(),
                rounded(99, (-4_800_000_000_000_000_001, Q_BOTTOM), wl),
                rounded(98, (-536_888_888_888_888_889, Q_NINTH), pg),
            ],
        ),
        (
            "N7 Chi 13 down, with -q still to come: the middle turned up to 100, the top down to -100",
            |trace| with_second(trace, (-Q.0, Q.1), (Up, Down)),
            vec![
                working(),
                rounded(100, q_loss, wl),
                rounded(-100, (-3_200_000_000_000_000_000, Q_BOTTOM), pg),
            ],
        ),
        (
            "N7 Chi 13 up, with -q still to come: the middle turned down to 99, the top up to -98",
            |trace| with_second(trace, (-Q.0, Q.1), (Down, Up)),
            vec![
                working(),
                rounded(99, (-4_800_000_000_000_000_001, Q_BOTTOM), wl),
                rounded(-98, (536_888_888_888_888_889, Q_NINTH), pg),
            ],
        ),
        (
            "N7 Chi 13 control: down at both roundings with -q would give -99, above the exact -99.2016",
            |trace| with_second(trace, (-Q.0, Q.1), (Down, Down)),
            vec![
                working(),
                rounded(99, (-4_800_000_000_000_000_001, Q_BOTTOM), wl),
                rounded(-99, (-352_000_000_000_000_000, Q_NINTH), pg),
            ],
        ),
        (
            "N7 Chi 13 a failed add: adding 2 is unrounded_range though the level's result would be 0/1; 3, then 0",
            failed_add,
            vec![
                working(),
                rounded(3, (LOSS, BOTTOM), wl),
                rounded(0, (0, 1), pg),
            ],
        ),
        (
            "N7 Chi 13 the 1,000 cancels: it fits, nearest 36,028,797,027,647 child steps",
            thousand_cancels,
            vec![rounded(
                36_028_797_027_647,
                (
                    95_918_508_264_441_482_839_596,
                    1_000_000_000_010_000_000_000_021,
                ),
                pg,
            )],
        ),
        (
            "N7 Chi 13 a local distance past the range: the place is the largest length",
            past_the_range,
            vec![rounded(LIMIT, (0, 1), pg)],
        ),
        (
            "N7 Chi 13 the same scale by Len 5 is length_range",
            past_the_range_alone,
            vec![refusal(Refusal::LengthRange)],
        ),
    ];
    check_walks(&cases);
}
