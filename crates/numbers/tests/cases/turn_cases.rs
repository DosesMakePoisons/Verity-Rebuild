//! Named cases for quarter turns of counts (brief 3.6, Ang 6; guide N6, L30, X8): every turn
//! count on every kind of count, the turn that sends (1, 0) to (0, 1), four turns back to the
//! start, and the ends of the range. Unrounded counts are seen through `round`, as the plan
//! offers no other way to read one. Task list group K-Ang6.

use verity_numbers::child_steps::ChildSteps;
use verity_numbers::length::Length;
use verity_numbers::quarter_turn::QuarterTurns;
use verity_numbers::ratio::Ratio;
use verity_numbers::refusal::Refusal;
use verity_numbers::rounding::Cause::ParentGrid;
use verity_numbers::rounding::Direction::Nearest;
use verity_numbers::unrounded::{UnroundedChildSteps, UnroundedLength};

use super::support::{LIMIT, Lost, Named, Seen, named, rounding, seen};
use super::{expect, finish};

/// Every turn count, with where it sends (9, 10) (Ang 6).
const TURNS: [(QuarterTurns, (i64, i64)); 4] = [
    (QuarterTurns::Zero, (9, 10)),
    (QuarterTurns::One, (-10, 9)),
    (QuarterTurns::Two, (-9, -10)),
    (QuarterTurns::Three, (10, -9)),
];

/// (`first`, `second`) units turned by `turn`.
fn lengths(turn: QuarterTurns, first: i64, second: i64) -> Result<(i64, i64), Named> {
    let (first, second) = (
        Length::new(first).map_err(named)?,
        Length::new(second).map_err(named)?,
    );
    let (first, second) = turn.turn_lengths(first, second);
    Ok((first.count(), second.count()))
}

/// (`first`, `second`) child steps turned by `turn`.
fn child_steps(turn: QuarterTurns, first: i64, second: i64) -> Result<(i64, i64), Named> {
    let (first, second) = (
        ChildSteps::new(first).map_err(named)?,
        ChildSteps::new(second).map_err(named)?,
    );
    let (first, second) = turn.turn_child_steps(first, second);
    Ok((first.count(), second.count()))
}

/// (`first`, `second`) units made unrounded, turned by `turn`, and rounded with no origin.
fn unrounded_lengths(turn: QuarterTurns, first: i64, second: i64) -> Result<(i64, i64), Named> {
    let first = UnroundedLength::new(Length::new(first).map_err(named)?);
    let second = UnroundedLength::new(Length::new(second).map_err(named)?);
    let (first, second) = turn.turn_unrounded_lengths(first, second);
    let how = rounding(Nearest, ParentGrid);
    let first = first.round(Length::ZERO, how).map_err(named)?.result();
    let second = second.round(Length::ZERO, how).map_err(named)?.result();
    Ok((first.count(), second.count()))
}

/// (`first`, `second`) child steps made unrounded, turned by `turn`, and rounded with no
/// origin.
fn unrounded_child_steps(turn: QuarterTurns, first: i64, second: i64) -> Result<(i64, i64), Named> {
    let first = UnroundedChildSteps::new(ChildSteps::new(first).map_err(named)?);
    let second = UnroundedChildSteps::new(ChildSteps::new(second).map_err(named)?);
    let (first, second) = turn.turn_unrounded_child_steps(first, second);
    let how = rounding(Nearest, ParentGrid);
    let first = first.round(ChildSteps::ZERO, how).map_err(named)?.result();
    let second = second.round(ChildSteps::ZERO, how).map_err(named)?.result();
    Ok((first.count(), second.count()))
}

/// The four kinds of count a turn takes, each with its name.
type Turner = fn(QuarterTurns, i64, i64) -> Result<(i64, i64), Named>;
const KINDS: [(&str, Turner); 4] = [
    ("lengths", lengths),
    ("child steps", child_steps),
    ("unrounded lengths", unrounded_lengths),
    ("unrounded child steps", unrounded_child_steps),
];

#[test]
fn quarter_turn_cases() {
    let mut failures = Vec::new();
    for (kind, turner) in KINDS {
        for (turn, want) in TURNS {
            let case = format!("N6 Ang 6 {turn:?} turns (9, 10) of {kind} to {want:?}");
            expect(&mut failures, &case, &turner(turn, 9, 10), &Ok(want));
        }
        let case = format!("N6 Ang 6 L30 one turn sends (1, 0) of {kind} to (0, 1)");
        expect(
            &mut failures,
            &case,
            &turner(QuarterTurns::One, 1, 0),
            &Ok((0, 1)),
        );
        let ends = [
            (QuarterTurns::One, (LIMIT, LIMIT)),
            (QuarterTurns::Two, (-LIMIT, LIMIT)),
            (QuarterTurns::Three, (-LIMIT, -LIMIT)),
        ];
        for (turn, want) in ends {
            let case = format!("N6 Ang 6 {turn:?} turns (LIMIT, -LIMIT) of {kind} without refusal");
            expect(
                &mut failures,
                &case,
                &turner(turn, LIMIT, -LIMIT),
                &Ok(want),
            );
        }
    }
    let four = Length::new(9).and_then(|first| {
        let start = (first, Length::new(10)?);
        let (first, second) = (0..4).fold(start, |(first, second), _| {
            QuarterTurns::One.turn_lengths(first, second)
        });
        Ok((first.count(), second.count()))
    });
    expect(
        &mut failures,
        "N6 Ang 6 one turn done four times gives back the start",
        &four,
        &Ok((9, 10)),
    );
    finish(&failures);
}

/// Half of 1 and a third of 1 child step, turned once, each rounded nearest: the turn carries
/// the exact fractions, so -1/3 rounds to 0 (lost +1/3) and 1/2 rounds to 1 (lost +1/2).
fn turned_fractions() -> Result<(Seen<i64>, Seen<i64>), Refusal> {
    let one = UnroundedChildSteps::new(ChildSteps::new(1)?);
    let half = one.scale(Ratio::new(1, 2)?)?;
    let third = one.scale(Ratio::new(1, 3)?)?;
    let (first, second) = QuarterTurns::One.turn_unrounded_child_steps(half, third);
    let how = rounding(Nearest, ParentGrid);
    Ok((
        seen(first.round(ChildSteps::ZERO, how), ChildSteps::count),
        seen(second.round(ChildSteps::ZERO, how), ChildSteps::count),
    ))
}

#[test]
fn quarter_turn_fraction_cases() {
    let want = (
        Ok((0, Lost::Exact(1, 3), ParentGrid)),
        Ok((1, Lost::Exact(1, 2), ParentGrid)),
    );
    let mut failures = Vec::new();
    expect(
        &mut failures,
        "N6 Ang 6 a turn of unrounded counts keeps their exact fractions: (1/2, 1/3) to (-1/3, 1/2)",
        &turned_fractions().map_err(named),
        &Ok(want),
    );
    finish(&failures);
}
