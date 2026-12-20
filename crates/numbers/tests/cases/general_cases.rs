//! Named cases that hold for every type (brief 3.1; guide G1, R10, N3, X8): one spelling for
//! equal values (Gen 1), the refusals' fixed names and their order (Gen 4), and the cause
//! handed back by every one of the 18 named roundings in every direction and for every cause
//! (Gen 5). Task list groups K-Gen1, K-Gen4 and K-Gen5; K-Gen6 is in `no_double_cases.rs`.

use verity_numbers::angle::Angle;
use verity_numbers::child_steps::ChildSteps;
use verity_numbers::decimal::Decimal;
use verity_numbers::double::{
    angle_from_bits, child_steps_from_bits, length_from_bits, skew_from_bits,
};
use verity_numbers::length::Length;
use verity_numbers::ratio::Ratio;
use verity_numbers::refusal::Refusal;
use verity_numbers::rounding::{Cause, Direction, Rounded, Rounding};
use verity_numbers::unrounded::{UnroundedChildSteps, UnroundedLength};

use super::support::{Named, REFUSALS, named, plain, published_name, refused, rounding};
use super::{expect, finish};

/// Every direction. The `match` below has no wildcard, so a new direction fails to build
/// until this list is visited (X8).
const DIRECTIONS: [Direction; 3] = [Direction::Nearest, Direction::Down, Direction::Up];

/// Every cause, under the same guard.
const CAUSES: [Cause; 6] = [
    Cause::Typed,
    Cause::Scale,
    Cause::ParentGrid,
    Cause::WorkingLimit,
    Cause::LinePlace,
    Cause::LineBadness,
];

/// Where each direction stands in `DIRECTIONS`; a new direction will not build here.
fn direction_place(direction: Direction) -> usize {
    match direction {
        Direction::Nearest => 0,
        Direction::Down => 1,
        Direction::Up => 2,
    }
}

/// Where each cause stands in `CAUSES`; a new cause will not build here.
fn cause_place(cause: Cause) -> usize {
    match cause {
        Cause::Typed => 0,
        Cause::Scale => 1,
        Cause::ParentGrid => 2,
        Cause::WorkingLimit => 3,
        Cause::LinePlace => 4,
        Cause::LineBadness => 5,
    }
}

/// One named rounding, called with a valid input that loses something, handing back the
/// cause it was given, or `None` if it refused.
type Call = fn(Rounding) -> Option<Cause>;

/// The 18 named roundings of the plan (section 2), each with its name.
const ROUNDINGS: [(&str, Call); 18] = [
    ("Length::scale", |how| {
        Some(
            Length::new(3)
                .ok()?
                .scale(Ratio::new(1, 2).ok()?, how)
                .ok()?
                .cause(),
        )
    }),
    ("Length::scale_to_child_steps", |how| {
        Some(
            Length::new(1)
                .ok()?
                .scale_to_child_steps(Ratio::new(1, 3).ok()?, how)
                .ok()?
                .cause(),
        )
    }),
    ("ChildSteps::scale", |how| {
        Some(
            ChildSteps::new(3)
                .ok()?
                .scale(Ratio::new(1, 2).ok()?, how)
                .ok()?
                .cause(),
        )
    }),
    ("ChildSteps::scale_to_length", |how| {
        Some(
            ChildSteps::new(1_500)
                .ok()?
                .scale_to_length(Ratio::new(1, 1).ok()?, how)
                .ok()?
                .cause(),
        )
    }),
    ("ChildSteps::to_length", |how| {
        Some(ChildSteps::new(1_500).ok()?.to_length(how).ok()?.cause())
    }),
    ("UnroundedLength::round", |how| {
        Some(
            UnroundedLength::new(Length::new(3).ok()?)
                .scale(Ratio::new(1, 2).ok()?)
                .ok()?
                .round(Length::ZERO, how)
                .ok()?
                .cause(),
        )
    }),
    ("UnroundedChildSteps::round", |how| {
        Some(
            UnroundedChildSteps::new(ChildSteps::new(3).ok()?)
                .scale(Ratio::new(1, 2).ok()?)
                .ok()?
                .round(ChildSteps::ZERO, how)
                .ok()?
                .cause(),
        )
    }),
    ("Decimal::multiply_to_places", |how| {
        Some(
            Decimal::new(15, 1)
                .ok()?
                .multiply_to_places(Decimal::new(15, 1).ok()?, 1, how)
                .ok()?
                .cause(),
        )
    }),
    ("Decimal::to_places", |how| {
        Some(Decimal::new(125, 2).ok()?.to_places(1, how).ok()?.cause())
    }),
    ("Decimal::divide", |how| {
        Some(
            Decimal::new(1, 0)
                .ok()?
                .divide(Decimal::new(3, 0).ok()?, 2, how)
                .ok()?
                .cause(),
        )
    }),
    ("Decimal::to_length", |how| {
        Some(
            Decimal::new(15, 1)
                .ok()?
                .to_length(Ratio::new(1, 1).ok()?, how)
                .ok()?
                .cause(),
        )
    }),
    ("Decimal::to_child_steps", |how| {
        Some(
            Decimal::new(15, 1)
                .ok()?
                .to_child_steps(Ratio::new(1, 1).ok()?, how)
                .ok()?
                .cause(),
        )
    }),
    ("Decimal::to_angle", |how| {
        Some(
            Decimal::new(15, 1)
                .ok()?
                .to_angle(Ratio::new(1, 1).ok()?, how)
                .ok()?
                .cause(),
        )
    }),
    ("Decimal::to_skew", |how| {
        Some(
            Decimal::new(15, 1)
                .ok()?
                .to_skew(Ratio::new(1, 1).ok()?, how)
                .ok()?
                .cause(),
        )
    }),
    ("length_from_bits", |how| {
        Some(
            length_from_bits(0x3FF8_0000_0000_0000, Ratio::new(1, 1).ok()?, how)
                .ok()?
                .cause(),
        )
    }),
    ("child_steps_from_bits", |how| {
        Some(
            child_steps_from_bits(0x3FF8_0000_0000_0000, Ratio::new(1, 1).ok()?, how)
                .ok()?
                .cause(),
        )
    }),
    ("angle_from_bits", |how| {
        Some(
            angle_from_bits(0x3FF8_0000_0000_0000, Ratio::new(1, 1).ok()?, how)
                .ok()?
                .cause(),
        )
    }),
    ("skew_from_bits", |how| {
        Some(
            skew_from_bits(0x3FF8_0000_0000_0000, Ratio::new(1, 1).ok()?, how)
                .ok()?
                .cause(),
        )
    }),
];

#[test]
fn cause_handed_back_cases() {
    let mut failures = Vec::new();
    let directions = DIRECTIONS
        .iter()
        .enumerate()
        .all(|(place, direction)| direction_place(*direction) == place);
    expect(
        &mut failures,
        "N3 Rnd 1 X8 every direction is in the list the cases walk",
        &directions,
        &true,
    );
    let causes = CAUSES
        .iter()
        .enumerate()
        .all(|(place, cause)| cause_place(*cause) == place);
    expect(
        &mut failures,
        "N3 Rnd 5 X8 every cause is in the list the cases walk",
        &causes,
        &true,
    );
    let every_rounding = DIRECTIONS
        .iter()
        .flat_map(|direction| CAUSES.map(|cause| rounding(*direction, cause)));
    let calls = every_rounding.flat_map(|how| ROUNDINGS.map(|(name, call)| (name, call, how)));
    for (name, call, how) in calls {
        let case = format!(
            "N3 Gen 5 X8 {name}, {:?}, hands back the cause {}, unchanged",
            how.direction,
            published_name_of(how.cause)
        );
        expect(&mut failures, &case, &call(how), &Some(how.cause));
    }
    finish(&failures);
}

/// The published name of a cause, from the brief (Rnd 5), for a case's name.
fn published_name_of(cause: Cause) -> &'static str {
    match cause {
        Cause::Typed => "typed",
        Cause::Scale => "scale",
        Cause::ParentGrid => "parent_grid",
        Cause::WorkingLimit => "working_limit",
        Cause::LinePlace => "line_place",
        Cause::LineBadness => "line_badness",
    }
}

#[test]
fn length_refusal_wording() {
    let mut failures = Vec::new();
    expect(
        &mut failures,
        "R10 plan section 3.1 gives the exact display wording for length_range",
        &Refusal::LengthRange.to_string().as_str(),
        &"the length is out of range",
    );
    finish(&failures);
}

#[test]
fn refusal_name_cases() {
    let mut failures = Vec::new();
    for refusal in REFUSALS {
        let case = format!(
            "R10 Gen 4 X8 the refusal {refusal:?} is named {}",
            published_name(refusal)
        );
        expect(
            &mut failures,
            &case,
            &refusal.name(),
            &published_name(refusal),
        );
    }
    let infinity = Ratio::new(0, 1).and_then(|zero| {
        length_from_bits(
            0x7FF0_0000_0000_0000,
            zero,
            rounding(Direction::Nearest, Cause::Typed),
        )
    });
    expect(
        &mut failures,
        "R10 Gen 4 an infinity's bits times 0/1 is not_finite, named first",
        &plain(infinity, Rounded::result).map(Length::count),
        &refused(Refusal::NotFinite),
    );
    let divided = Decimal::new(1, 0).and_then(|one| {
        one.divide(
            Decimal::new(0, 0)?,
            19,
            rounding(Direction::Nearest, Cause::Typed),
        )
    });
    expect(
        &mut failures,
        "R10 Gen 4 1 divided by 0 to 19 places is divide_by_zero, not decimal_range",
        &plain(divided, Rounded::result).map(Decimal::digits),
        &refused(Refusal::DivideByZero),
    );
    let divided = Decimal::new(-55, 1).and_then(|value| {
        value.divide(
            Decimal::new(0, 2)?,
            255,
            rounding(Direction::Down, Cause::Typed),
        )
    });
    expect(
        &mut failures,
        "R10 Gen 4 -5.5 divided by 0.00 to 255 places is divide_by_zero, not decimal_range",
        &plain(divided, Rounded::result).map(Decimal::digits),
        &refused(Refusal::DivideByZero),
    );
    expect(
        &mut failures,
        "R10 Gen 4 i64::MIN over 0 is zero_bottom, not ratio_range",
        &plain(Ratio::new(i64::MIN, 0), Ratio::top),
        &refused(Refusal::ZeroBottom),
    );
    finish(&failures);
}

#[test]
fn one_spelling_cases() {
    let parts = |ratio: Ratio| (ratio.top(), ratio.bottom());
    let mut failures = Vec::new();
    let same = Ratio::new(4, -6).and_then(|first| Ok(first == Ratio::new(-2, 3)?));
    expect(&mut failures, "G1 Gen 1 4/-6 equals -2/3", &same, &Ok(true));
    expect(
        &mut failures,
        "G1 Gen 1 4/-6 is held as -2/3",
        &plain(Ratio::new(4, -6), parts),
        &Ok((-2, 3)),
    );
    expect(
        &mut failures,
        "G1 Gen 1 0/7 is held as 0/1",
        &plain(Ratio::new(0, 7), parts),
        &Ok((0, 1)),
    );
    expect(
        &mut failures,
        "G1 Gen 1 0/1 negated is 0/1",
        &plain(Ratio::new(0, 1).map(Ratio::negate), parts),
        &Ok((0, 1)),
    );
    let zero: Result<bool, Named> = Decimal::new(0, 2)
        .map(|value| value.negate() == value)
        .map_err(named);
    expect(
        &mut failures,
        "G1 Gen 1 0.00 negated equals 0.00: no minus zero",
        &zero,
        &Ok(true),
    );
    let angle = Angle::new_by_whole_turns(0).negate().count();
    expect(
        &mut failures,
        "G1 Gen 1 the angle 0 negated is 0",
        &angle,
        &0,
    );
    let turn = Angle::new_by_whole_turns(360_000_000_000) == Angle::new_by_whole_turns(0);
    expect(
        &mut failures,
        "G1 Gen 1 a whole turn and no turn are one angle",
        &turn,
        &true,
    );
    finish(&failures);
}
