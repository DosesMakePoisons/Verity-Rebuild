//! Named cases that no public operation returns `working_fault` (the owner's ruling C16; plan
//! s3.12; guide R10, X8, X12). Each of the 43 operations that return a `Result` is called on
//! the 361 edge draws of `fault_draws.rs`, in which every ordered pair of ends of any two
//! operands meets (counted there), and on 1,200 fixed-seed draws. A refusal with a real cause is fine; only
//! `working_fault` fails. This guards and proves no "never" (X8): the proof is the bound
//! beside each step (plan s7). Task list group K-Fault (amended 2026-12-10).

use verity_numbers::angle::Angle;
use verity_numbers::child_steps::ChildSteps;
use verity_numbers::decimal::Decimal;
use verity_numbers::double::{
    angle_from_bits, child_steps_from_bits, length_from_bits, skew_from_bits,
};
use verity_numbers::length::Length;
use verity_numbers::ratio::Ratio;
use verity_numbers::refusal::Refusal;
use verity_numbers::rounding::Cause::Scale;
use verity_numbers::rounding::Rounding;
use verity_numbers::skew::Skew;
use verity_numbers::unrounded::{UnroundedChildSteps, UnroundedLength};

use super::fault_cases::is_working_fault;
use super::fault_draws::{Draw, edge_draws, sample_draws};
use super::support::rounding;
use super::{expect, finish};

fn ratio((top, bottom): (i64, i64)) -> Result<Ratio, Refusal> {
    Ratio::new(top, bottom)
}

fn decimal((digits, places): (i64, u8)) -> Result<Decimal, Refusal> {
    Decimal::new(digits, places)
}

fn how(draw: Draw) -> Rounding {
    rounding(draw.direction, Scale)
}

/// The draw's count made unrounded on the unit grid and scaled by its ratio.
fn unrounded_length(draw: Draw) -> Result<UnroundedLength, Refusal> {
    UnroundedLength::new(Length::new(draw.count)?).scale(ratio(draw.ratio)?)
}

/// The draw's count made unrounded on the child grid and scaled by its ratio.
fn unrounded_steps(draw: Draw) -> Result<UnroundedChildSteps, Refusal> {
    UnroundedChildSteps::new(ChildSteps::new(draw.count)?).scale(ratio(draw.ratio)?)
}

/// One operation, called on one draw; `Ok` or the refusal it gave.
type Call = fn(Draw) -> Result<(), Refusal>;

/// The 43 public operations that return a `Result` (plan s3.12).
const OPERATIONS: [(&str, Call); 43] = [
    ("Ratio::new", |d| ratio(d.ratio).map(drop)),
    ("Ratio::multiply", |d| {
        ratio(d.ratio)?.multiply(ratio(d.second)?).map(drop)
    }),
    ("Ratio::turn_over", |d| {
        ratio(d.ratio)?.turn_over().map(drop)
    }),
    ("Ratio::plus", |d| {
        ratio(d.ratio)?.plus(ratio(d.second)?).map(drop)
    }),
    ("Ratio::minus", |d| {
        ratio(d.ratio)?.minus(ratio(d.second)?).map(drop)
    }),
    ("Length::new", |d| Length::new(d.count).map(drop)),
    ("Length::plus", |d| {
        Length::new(d.count)?.plus(Length::new(d.other)?).map(drop)
    }),
    ("Length::minus", |d| {
        Length::new(d.count)?.minus(Length::new(d.other)?).map(drop)
    }),
    ("Length::scale", |d| {
        Length::new(d.count)?
            .scale(ratio(d.ratio)?, how(d))
            .map(drop)
    }),
    ("Length::scale_to_child_steps", |d| {
        Length::new(d.count)?
            .scale_to_child_steps(ratio(d.ratio)?, how(d))
            .map(drop)
    }),
    ("Length::to_child_steps", |d| {
        Length::new(d.count)?.to_child_steps().map(drop)
    }),
    ("ChildSteps::new", |d| ChildSteps::new(d.count).map(drop)),
    ("ChildSteps::plus", |d| {
        ChildSteps::new(d.count)?
            .plus(ChildSteps::new(d.other)?)
            .map(drop)
    }),
    ("ChildSteps::minus", |d| {
        ChildSteps::new(d.count)?
            .minus(ChildSteps::new(d.other)?)
            .map(drop)
    }),
    ("ChildSteps::scale", |d| {
        ChildSteps::new(d.count)?
            .scale(ratio(d.ratio)?, how(d))
            .map(drop)
    }),
    ("ChildSteps::scale_to_length", |d| {
        ChildSteps::new(d.count)?
            .scale_to_length(ratio(d.ratio)?, how(d))
            .map(drop)
    }),
    ("ChildSteps::to_length", |d| {
        ChildSteps::new(d.count)?.to_length(how(d)).map(drop)
    }),
    ("UnroundedLength::plus", |d| {
        unrounded_length(d)?.plus(Length::new(d.other)?).map(drop)
    }),
    ("UnroundedLength::scale", |d| {
        unrounded_length(d)?.scale(ratio(d.second)?).map(drop)
    }),
    ("UnroundedLength::scale_to_child_steps", |d| {
        unrounded_length(d)?
            .scale_to_child_steps(ratio(d.second)?)
            .map(drop)
    }),
    ("UnroundedLength::round", |d| {
        unrounded_length(d)?
            .round(Length::new(d.other)?, how(d))
            .map(drop)
    }),
    ("UnroundedChildSteps::plus", |d| {
        unrounded_steps(d)?
            .plus(ChildSteps::new(d.other)?)
            .map(drop)
    }),
    ("UnroundedChildSteps::scale", |d| {
        unrounded_steps(d)?.scale(ratio(d.second)?).map(drop)
    }),
    ("UnroundedChildSteps::scale_to_length", |d| {
        unrounded_steps(d)?
            .scale_to_length(ratio(d.second)?)
            .map(drop)
    }),
    ("UnroundedChildSteps::round", |d| {
        unrounded_steps(d)?
            .round(ChildSteps::new(d.other)?, how(d))
            .map(drop)
    }),
    ("Decimal::new", |d| decimal(d.decimal).map(drop)),
    ("Decimal::plus", |d| {
        decimal(d.decimal)?.plus(decimal(d.divisor)?).map(drop)
    }),
    ("Decimal::minus", |d| {
        decimal(d.decimal)?.minus(decimal(d.divisor)?).map(drop)
    }),
    ("Decimal::multiply", |d| {
        decimal(d.decimal)?.multiply(decimal(d.divisor)?).map(drop)
    }),
    ("Decimal::multiply_to_places", |d| {
        decimal(d.decimal)?
            .multiply_to_places(decimal(d.divisor)?, d.places, how(d))
            .map(drop)
    }),
    ("Decimal::to_places", |d| {
        decimal(d.decimal)?.to_places(d.places, how(d)).map(drop)
    }),
    ("Decimal::divide", |d| {
        decimal(d.decimal)?
            .divide(decimal(d.divisor)?, d.places, how(d))
            .map(drop)
    }),
    ("Decimal::to_ratio", |d| {
        decimal(d.decimal)?.to_ratio().map(drop)
    }),
    ("Decimal::to_length", |d| {
        decimal(d.decimal)?
            .to_length(ratio(d.ratio)?, how(d))
            .map(drop)
    }),
    ("Decimal::to_child_steps", |d| {
        decimal(d.decimal)?
            .to_child_steps(ratio(d.ratio)?, how(d))
            .map(drop)
    }),
    ("Decimal::to_angle", |d| {
        decimal(d.decimal)?
            .to_angle(ratio(d.ratio)?, how(d))
            .map(drop)
    }),
    ("Decimal::to_skew", |d| {
        decimal(d.decimal)?
            .to_skew(ratio(d.ratio)?, how(d))
            .map(drop)
    }),
    ("Angle::new", |d| Angle::new(d.count).map(drop)),
    ("Skew::new", |d| Skew::new(d.count).map(drop)),
    ("length_from_bits", |d| {
        length_from_bits(d.bits, ratio(d.ratio)?, how(d)).map(drop)
    }),
    ("child_steps_from_bits", |d| {
        child_steps_from_bits(d.bits, ratio(d.ratio)?, how(d)).map(drop)
    }),
    ("angle_from_bits", |d| {
        angle_from_bits(d.bits, ratio(d.ratio)?, how(d)).map(drop)
    }),
    ("skew_from_bits", |d| {
        skew_from_bits(d.bits, ratio(d.ratio)?, how(d)).map(drop)
    }),
];

#[test]
fn no_working_fault_cases() {
    let draws: Vec<Draw> = edge_draws().into_iter().chain(sample_draws()).collect();
    let mut failures = Vec::new();
    for (name, call) in OPERATIONS {
        let faulted: Vec<&Draw> = draws
            .iter()
            .filter(|draw| call(**draw).is_err_and(is_working_fault))
            .collect();
        let first: Vec<&&Draw> = faulted.iter().take(2).collect();
        let case = format!(
            "R10 Gen 3 C16 X8 {name} returns working_fault for none of {} inputs; the first that did {first:?}",
            draws.len()
        );
        expect(&mut failures, &case, &faulted.len(), &0);
    }
    let reached = OPERATIONS
        .iter()
        .filter(|(_, call)| draws.iter().any(|draw| call(*draw).is_ok()))
        .count();
    expect(
        &mut failures,
        "X6 C16 each of the 43 operations is reached with an Ok somewhere in the draws",
        &reached,
        &OPERATIONS.len(),
    );
    finish(&failures);
}
