//! Named cases for drift, by repetition (brief section 6; guide X10, X12, G1, N6, N7): adds,
//! fixed-seed moves in five orders, quarter turns, flips, sums of angles, and the chain of 300
//! levels followed by Chi 12. A repetition that ends where it began would also pass if nothing
//! were done, so each has a single step checked beside it. Task list groups K-X10-adds,
//! K-X10-moves, K-X10-turns, K-X10-angles and K-X10-chain.

use verity_numbers::angle::Angle;
use verity_numbers::child_steps::ChildSteps;
use verity_numbers::length::Length;
use verity_numbers::quarter_turn::QuarterTurns;
use verity_numbers::ratio::Ratio;
use verity_numbers::refusal::Refusal;
use verity_numbers::rounding::Cause::{ParentGrid, Scale};
use verity_numbers::rounding::Direction::Nearest;
use verity_numbers::unrounded::{UnroundedChildSteps, UnroundedLength};

use super::seeded::Seeded;
use super::support::{Named, named, rounding};
use super::walk_cases::{Event, Trace, Walk, check_walks, ratio, rounded};
use super::{expect, finish};

/// A quarter turn, 90 degrees, in nanodegrees.
const QUARTER: i64 = 90_000_000_000;

/// `count` units added to zero `times` times: the first sum, and the last.
fn added(count: i64, times: u32) -> Result<(i64, i64), Refusal> {
    let step = Length::new(count)?;
    let first = Length::ZERO.plus(step)?;
    let last = (1..times).try_fold(first, |sum, _| sum.plus(step))?;
    Ok((first.count(), last.count()))
}

/// `start` plus each move, in the order given.
fn total(start: i64, moves: &[i64]) -> Result<i64, Refusal> {
    let start = Length::new(start)?;
    let sum = moves
        .iter()
        .try_fold(start, |sum, step| sum.plus(Length::new(*step)?))?;
    Ok(sum.count())
}

/// The moves in five orders: as drawn, reversed, evens first, sorted, and shuffled by a
/// fixed seed.
fn orders(moves: &[i64]) -> [(&'static str, Vec<i64>); 5] {
    let reversed = moves.iter().rev().copied().collect();
    let evens = moves.iter().step_by(2);
    let evens_first = evens
        .chain(moves.iter().skip(1).step_by(2))
        .copied()
        .collect();
    let mut sorted = moves.to_vec();
    sorted.sort_unstable();
    let mut shuffled = moves.to_vec();
    let mut mixer = Seeded::new(0x0058_3130_0005);
    for index in (1..shuffled.len()).rev() {
        let other = mixer.within(0, i64::try_from(index).unwrap_or(0));
        shuffled.swap(index, usize::try_from(other).unwrap_or(index));
    }
    [
        ("as drawn", moves.to_vec()),
        ("reversed", reversed),
        ("evens first", evens_first),
        ("sorted", sorted),
        ("shuffled", shuffled),
    ]
}

#[test]
fn repeated_move_cases() {
    let mut failures = Vec::new();
    expect(
        &mut failures,
        "N1 X10 5,080 units added 10,000 times is 50,800,000; the first sum is 5,080",
        &added(5_080, 10_000).map_err(named),
        &Ok((5_080, 50_800_000)),
    );
    let mut seeded = Seeded::new(0x0058_3130_0004);
    let moves: Vec<i64> = (0..4_000)
        .map(|_| seeded.within(-1_000_000_000_000, 1_000_000_000_000))
        .collect();
    let start = 123_456_789;
    let worked = moves.iter().try_fold(i128::from(start), |sum, step| {
        sum.checked_add(i128::from(*step))
    });
    let worked = worked
        .and_then(|sum| i64::try_from(sum).ok())
        .ok_or(Refusal::LengthRange);
    for (name, order) in orders(&moves) {
        let case = format!("N1 X10 4,000 fixed-seed moves {name} give the case writer's own total");
        expect(&mut failures, &case, &total(start, &order), &worked);
    }
    let first = moves.first().map(|step| total(start, &[*step]));
    let one = moves
        .first()
        .and_then(|step| start.checked_add(*step))
        .map(Ok);
    expect(&mut failures, "N1 X10 one move alone", &first, &one);
    let undone = worked.and_then(|end| {
        let end = Length::new(end)?;
        let back = moves
            .iter()
            .rev()
            .try_fold(end, |sum, step| sum.minus(Length::new(*step)?))?;
        Ok(back.count())
    });
    expect(
        &mut failures,
        "N1 X10 the moves undone in reverse end at the start",
        &undone,
        &Ok(start),
    );
    finish(&failures);
}

/// A pair of counts.
type Pair = (i64, i64);

/// (9, 10) turned once `times` times: the first three places, and the last.
fn turned(times: usize) -> Result<(Vec<Pair>, Pair), Refusal> {
    let mut place = (Length::new(9)?, Length::new(10)?);
    let mut first = Vec::new();
    for _ in 0..times {
        place = QuarterTurns::One.turn_lengths(place.0, place.1);
        if first.len() < 3 {
            first.push((place.0.count(), place.1.count()));
        }
    }
    Ok((first, (place.0.count(), place.1.count())))
}

/// (9, 10) flipped in the first axis `times` times, by its scale -1/1: the first, and the last.
fn flipped(times: usize) -> Result<(Pair, Pair), Refusal> {
    let flip = Ratio::new(1, 1)?.negate();
    let second = Length::new(10)?;
    let once = Length::new(9)?.scale(flip, rounding(Nearest, Scale))?;
    let mut first = once.result();
    let after_one = (first.count(), second.count());
    for _ in 1..times {
        first = first.scale(flip, rounding(Nearest, Scale))?.result();
    }
    Ok((after_one, (first.count(), second.count())))
}

#[test]
fn repeated_turn_cases() {
    let mut failures = Vec::new();
    let want = (vec![(-10, 9), (-9, -10), (10, -9)], (9, 10));
    expect(
        &mut failures,
        "N6 X10 400 quarter turns from (9, 10) end there; the first three are (-10, 9), (-9, -10), (10, -9)",
        &turned(400).map_err(named),
        &Ok(want),
    );
    expect(
        &mut failures,
        "N6 X10 1,000 flips from (9, 10) end there; the first gives (-9, 10)",
        &flipped(1_000).map_err(named),
        &Ok(((-9, 10), (9, 10))),
    );
    let quarter = Angle::new(QUARTER).map_err(named);
    let sums: Result<Vec<i64>, Named> = quarter.map(|step| {
        let mut sum = Angle::new_by_whole_turns(0);
        (0..4_000)
            .map(|_| {
                sum = sum.plus(step);
                sum.count()
            })
            .collect()
    });
    let first: Result<Vec<i64>, Named> =
        sums.clone().map(|sums| sums.into_iter().take(3).collect());
    expect(
        &mut failures,
        "G1 X10 the first three sums of 90 degrees are 90, -180 and -90 degrees",
        &first,
        &Ok(vec![QUARTER, -2 * QUARTER, -QUARTER]),
    );
    expect(
        &mut failures,
        "G1 X10 90 degrees added 4,000 times is 0",
        &sums.clone().map(|sums| sums.last().copied()),
        &Ok(Some(0)),
    );
    let outside = sums.map(|sums| {
        sums.iter()
            .filter(|sum| !(-2 * QUARTER..2 * QUARTER).contains(*sum))
            .count()
    });
    expect(
        &mut failures,
        "G1 X10 every one of the 4,000 sums is in range",
        &outside,
        &Ok(0),
    );
    finish(&failures);
}

/// One level of the chain on its way up from units: the origin 5 units of the level below
/// added, then times 3/1 onto the child grid.
fn up_to_child(trace: &mut Trace, local: UnroundedLength) -> Option<UnroundedChildSteps> {
    let five = trace.fits(Length::new(5))?;
    let to_child = ratio(trace, 3, 1)?;
    let added = trace.fits(local.plus(five))?;
    trace.fits(added.scale_to_child_steps(to_child))
}

/// One level of the chain on its way up from the child grid: the origin -15,000 child steps
/// of the level below added, then times 1/3 to units.
fn up_to_units(trace: &mut Trace, local: UnroundedChildSteps) -> Option<UnroundedLength> {
    let back = trace.fits(ChildSteps::new(-15_000))?;
    let to_units = ratio(trace, 1, 3)?;
    let added = trace.fits(local.plus(back))?;
    trace.fits(added.scale_to_length(to_units))
}

/// The chain of `pairs` pairs of levels by Chi 12, from 7 child steps: each pair a level with
/// ratio 1/3 from the child grid to units and origin 5 units, then a level with ratio 3/1
/// from units to the child grid and origin -15,000 child steps, the top one rounded once.
fn chain(trace: &mut Trace, pairs: u32) -> Option<()> {
    let to_units = ratio(trace, 1, 3)?;
    let seven = trace.fits(ChildSteps::new(7))?;
    let mut local = trace.fits(UnroundedChildSteps::new(seven).scale_to_length(to_units))?;
    for _ in 1..pairs {
        let child = up_to_child(trace, local)?;
        local = up_to_units(trace, child)?;
    }
    let top = up_to_child(trace, local)?;
    let origin = trace.fits(ChildSteps::new(-15_000))?;
    trace.rounded(
        top.round(origin, rounding(Nearest, ParentGrid)),
        ChildSteps::count,
    )?;
    Some(())
}

/// The first half of a pair alone: 7 child steps times 1/3 to units, with the origin 5.
fn first_half(trace: &mut Trace) -> Option<()> {
    let to_units = ratio(trace, 1, 3)?;
    let seven = trace.fits(ChildSteps::new(7))?;
    let local = trace.fits(UnroundedChildSteps::new(seven).scale_to_length(to_units))?;
    let five = trace.fits(Length::new(5))?;
    trace.rounded(
        local.round(five, rounding(Nearest, ParentGrid)),
        Length::count,
    )?;
    Some(())
}

/// The chain level by level, by Chi 6 at every level: the way decision 9 ruled out. Hands
/// back where it ends.
fn chain_level_by_level() -> Result<i64, Refusal> {
    let how = rounding(Nearest, ParentGrid);
    let (to_units, to_child) = (Ratio::new(1, 3)?, Ratio::new(3, 1)?);
    let (five, back) = (Length::new(5)?, ChildSteps::new(-15_000)?);
    let mut steps = ChildSteps::new(7)?;
    for _ in 0..150 {
        let units = steps.scale_to_length(to_units, how)?.result().plus(five)?;
        steps = units
            .scale_to_child_steps(to_child, how)?
            .result()
            .plus(back)?;
    }
    Ok(steps.count())
}

#[test]
fn chain_cases() {
    let pg = ParentGrid;
    let cases: Vec<(&str, Walk, Vec<Event>)> = vec![
        (
            "N7 X10 a chain of 300 levels from 7 child steps ends at 7: one rounding, nothing lost, no refusal",
            |trace| chain(trace, 150),
            vec![rounded(7, (0, 1), pg)],
        ),
        (
            "N7 X10 one pair alone also gives 7",
            |trace| chain(trace, 1),
            vec![rounded(7, (0, 1), pg)],
        ),
        (
            "N7 X10 the first half of a pair alone: 7/3,000 rounds to 0, lost -7/3,000, and with the origin 5 the place is 5",
            first_half,
            vec![rounded(5, (-7, 3_000), pg)],
        ),
    ];
    check_walks(&cases);
}

#[test]
fn chain_control_cases() {
    let mut failures = Vec::new();
    expect(
        &mut failures,
        "N7 X10 control: the same chain level by level ends at 0",
        &chain_level_by_level().map_err(named),
        &Ok(0),
    );
    finish(&failures);
}
