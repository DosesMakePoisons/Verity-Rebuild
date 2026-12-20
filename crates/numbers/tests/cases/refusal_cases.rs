//! Named cases for Gen 7 and the brief's first table (brief 3.1; guide N2, R10, L17): every
//! refusal is caused, by its fixed name, in each statement the table lists for it. The table
//! of pairs below is copied from the brief; each row of `CAUSED` causes one pair. A pair with
//! no row fails, and so does a row whose call gives anything but its refusal. `working_fault`
//! has no row of the brief's table and no input causes it (ruling C16; plan s3.12): it is
//! listed as caused by no input, and `fault_cases.rs` (K-Fault) stands in its place. Every
//! other refusal must have at least one pair. Task list group K-Gen7.

use verity_numbers::angle::Angle;
use verity_numbers::child_steps::ChildSteps;
use verity_numbers::decimal::Decimal;
use verity_numbers::double::{
    angle_from_bits, child_steps_from_bits, length_from_bits, skew_from_bits,
};
use verity_numbers::length::Length;
use verity_numbers::line;
use verity_numbers::measure::{
    CHILD_STEPS_PER_MILLIMETRE, NANODEGREES_PER_DEGREE, UNITS_PER_MILLIMETRE,
};
use verity_numbers::ratio::Ratio;
use verity_numbers::refusal::Refusal::{
    self, AngleRange, ChildStepRange, DecimalRange, DivideByZero, LengthRange, NoWeight, NotFinite,
    RatioRange, SkewRange, StrainRange, UnroundedRange, WeightRange, ZeroBottom,
};
use verity_numbers::rounding::Cause::Typed;
use verity_numbers::rounding::Direction::Nearest;
use verity_numbers::rounding::Rounding;
use verity_numbers::skew::Skew;
use verity_numbers::unrounded::{UnroundedChildSteps, UnroundedLength};

use super::support::{LIMIT, Named, REFUSALS, named, published_name, refused, rounding};
use super::{expect, finish};

/// Every (refusal, statement) pair of the brief's first table, column "Met in".
const PAIRS: [(Refusal, &str); 36] = [
    (NotFinite, "Dbl 1"),
    (NotFinite, "Dbl 2"),
    (ZeroBottom, "Rat 2"),
    (DivideByZero, "Rat 4"),
    (DivideByZero, "Len 5"),
    (DivideByZero, "Chi 6"),
    (DivideByZero, "Dec 6"),
    (RatioRange, "Rat 2"),
    (RatioRange, "Rat 3"),
    (RatioRange, "Rat 5"),
    (DecimalRange, "Dec 1"),
    (DecimalRange, "Dec 3"),
    (DecimalRange, "Dec 4"),
    (DecimalRange, "Dec 5"),
    (DecimalRange, "Dec 6"),
    (LengthRange, "Len 2"),
    (LengthRange, "Len 3"),
    (LengthRange, "Len 5"),
    (LengthRange, "Chi 6"),
    (LengthRange, "Chi 11"),
    (LengthRange, "Dec 7"),
    (LengthRange, "Dbl 1"),
    (ChildStepRange, "Chi 2"),
    (ChildStepRange, "Chi 3"),
    (ChildStepRange, "Chi 6"),
    (ChildStepRange, "Chi 11"),
    (ChildStepRange, "Dec 7"),
    (ChildStepRange, "Dbl 1"),
    (UnroundedRange, "Chi 10"),
    (AngleRange, "Ang 2"),
    (SkewRange, "Skw 1"),
    (SkewRange, "Dec 7"),
    (SkewRange, "Dbl 1"),
    // The three refusals brief 3.9 adds, from its Lin 5 and Lin 8 (task file, section 2).
    (StrainRange, "Lin 5"),
    (NoWeight, "Lin 8"),
    (WeightRange, "Lin 8"),
];

/// 2^37, the largest size of a strain's top or bottom (3.9, Lin 1).
const STRAIN_LIMIT: i64 = 137_438_953_472;

/// One call that must be refused, made so that only the statement's own operation refuses.
type Call = fn() -> Result<(), Refusal>;

/// The rounding every row uses.
fn near() -> Rounding {
    rounding(Nearest, Typed)
}

/// For each pair, the call that causes it.
const CAUSED: [(Refusal, &str, Call); 40] = [
    (NotFinite, "Dbl 1", || {
        length_from_bits(0x7FF0_0000_0000_0000, Ratio::new(1, 1)?, near()).map(drop)
    }),
    (NotFinite, "Dbl 2", || {
        angle_from_bits(0x7FF8_0000_0000_0000, Ratio::new(0, 1)?, near()).map(drop)
    }),
    (ZeroBottom, "Rat 2", || Ratio::new(5, 0).map(drop)),
    (DivideByZero, "Rat 4", || {
        Ratio::new(0, 1)?.turn_over().map(drop)
    }),
    (DivideByZero, "Len 5", || {
        Length::new(5)?
            .scale(Ratio::new(0, 1)?.turn_over()?, near())
            .map(drop)
    }),
    (DivideByZero, "Chi 6", || {
        ChildSteps::new(5)?
            .scale_to_length(Ratio::new(0, 1)?.turn_over()?, near())
            .map(drop)
    }),
    (DivideByZero, "Dec 6", || {
        Decimal::new(1, 0)?
            .divide(Decimal::new(0, 1)?, 2, near())
            .map(drop)
    }),
    (RatioRange, "Rat 2", || Ratio::new(i64::MIN, 1).map(drop)),
    (RatioRange, "Rat 3", || {
        Ratio::new(i64::MAX, 1)?
            .multiply(Ratio::new(2, 1)?)
            .map(drop)
    }),
    (RatioRange, "Rat 5", || {
        Ratio::new(1, i64::MAX)?
            .plus(Ratio::new(1, i64::MAX - 1)?)
            .map(drop)
    }),
    (DecimalRange, "Dec 1", || {
        Decimal::new(1_000_000_000_000_000_000, 0).map(drop)
    }),
    (DecimalRange, "Dec 3", || {
        Decimal::new(1, 1)?
            .plus(Decimal::new(999_999_999_999_999_999, 0)?)
            .map(drop)
    }),
    (DecimalRange, "Dec 4", || {
        Decimal::new(0, 18)?.multiply(Decimal::new(0, 1)?).map(drop)
    }),
    (DecimalRange, "Dec 5", || {
        Decimal::new(999_999_999_999_999_999, 0)?
            .to_places(1, near())
            .map(drop)
    }),
    (DecimalRange, "Dec 6", || {
        Decimal::new(999_999_999_999_999_999, 0)?
            .divide(Decimal::new(1, 1)?, 0, near())
            .map(drop)
    }),
    (LengthRange, "Len 2", || Length::new(LIMIT + 1).map(drop)),
    (LengthRange, "Len 3", || {
        Length::new(LIMIT)?.plus(Length::new(1)?).map(drop)
    }),
    (LengthRange, "Len 5", || {
        Length::new(LIMIT)?
            .scale(Ratio::new(2, 1)?, near())
            .map(drop)
    }),
    (LengthRange, "Chi 6", || {
        ChildSteps::new(LIMIT)?
            .scale_to_length(Ratio::new(2_000, 1)?, near())
            .map(drop)
    }),
    (LengthRange, "Chi 11", || {
        UnroundedLength::new(Length::new(LIMIT)?)
            .round(Length::new(1)?, near())
            .map(drop)
    }),
    (LengthRange, "Dec 7", || {
        Decimal::new(999_999_999_999_999_999, 0)?
            .to_length(UNITS_PER_MILLIMETRE, near())
            .map(drop)
    }),
    (LengthRange, "Dbl 1", || {
        length_from_bits(0x4340_0000_0000_0000, Ratio::new(1, 1)?, near()).map(drop)
    }),
    (ChildStepRange, "Chi 2", || {
        ChildSteps::new(LIMIT + 1).map(drop)
    }),
    (ChildStepRange, "Chi 3", || {
        Length::new(9_007_199_254_741)?.to_child_steps().map(drop)
    }),
    (ChildStepRange, "Chi 6", || {
        Length::new(LIMIT)?
            .scale_to_child_steps(Ratio::new(1, 1)?, near())
            .map(drop)
    }),
    (ChildStepRange, "Chi 11", || {
        UnroundedChildSteps::new(ChildSteps::new(LIMIT)?)
            .round(ChildSteps::new(1)?, near())
            .map(drop)
    }),
    (ChildStepRange, "Dec 7", || {
        Decimal::new(999_999_999_999_999_999, 0)?
            .to_child_steps(CHILD_STEPS_PER_MILLIMETRE, near())
            .map(drop)
    }),
    (ChildStepRange, "Dbl 1", || {
        child_steps_from_bits(0x4340_0000_0000_0000, Ratio::new(1, 1)?, near()).map(drop)
    }),
    (UnroundedRange, "Chi 10", || {
        let first = Ratio::new(9_223_372_036_854_775_781, 9_223_372_036_854_775_783)?;
        let second = Ratio::new(9_999_999_999_999_997, 9_999_999_999_999_999)?;
        let local = UnroundedChildSteps::new(ChildSteps::new(1_997)?).scale(first)?;
        local.scale_to_length(second).map(drop)
    }),
    (AngleRange, "Ang 2", || {
        Angle::new(180_000_000_000).map(drop)
    }),
    (SkewRange, "Skw 1", || Skew::new(90_000_000_000).map(drop)),
    (SkewRange, "Dec 7", || {
        Decimal::new(899_999_999_995, 10)?
            .to_skew(NANODEGREES_PER_DEGREE, near())
            .map(drop)
    }),
    (SkewRange, "Dbl 1", || {
        skew_from_bits(0x4056_8000_0000_0000, NANODEGREES_PER_DEGREE, near()).map(drop)
    }),
    (NotFinite, "Dbl 2", || {
        skew_from_bits(0xFFF0_0000_0000_0000, Ratio::new(0, 1)?, near()).map(drop)
    }),
    (StrainRange, "Lin 5", || {
        line::badness(Ratio::new(STRAIN_LIMIT + 1, 1)?).map(drop)
    }),
    (StrainRange, "Lin 5", || {
        line::badness(Ratio::new(1, STRAIN_LIMIT + 1)?).map(drop)
    }),
    (NoWeight, "Lin 8", || {
        line::share_by_weights(Length::new(10)?, &[]).map(drop)
    }),
    (NoWeight, "Lin 8", || {
        line::share_by_weights(Length::new(10)?, &[0, 0]).map(drop)
    }),
    (WeightRange, "Lin 8", || {
        line::share_by_weights(Length::new(10)?, &[1, -1, 2]).map(drop)
    }),
    (WeightRange, "Lin 8", || {
        line::share_by_weights(Length::new(10)?, &[i64::MAX, 1]).map(drop)
    }),
];

/// The refusal no input causes, with where its cases stand instead (ruling C16).
const CAUSED_BY_NO_INPUT: [(Refusal, &str); 1] = [(
    Refusal::WorkingFault,
    "caused by no input (C16); K-Fault in its place",
)];

#[test]
fn every_refusal_caused_cases() {
    let mut failures = Vec::new();
    for refusal in REFUSALS {
        let in_table = PAIRS.iter().any(|(listed, _)| *listed == refusal);
        let by_no_input = CAUSED_BY_NO_INPUT
            .iter()
            .any(|(listed, _)| *listed == refusal);
        let case = format!(
            "N2 Gen 7 L17 {} has a pair of the brief's table, or is listed as caused by no input, and not both",
            published_name(refusal)
        );
        expect(&mut failures, &case, &(in_table != by_no_input), &true);
    }
    for (refusal, statement) in &PAIRS {
        let has_row = CAUSED
            .iter()
            .any(|(caused, row, _)| caused == refusal && row == statement);
        let case = format!(
            "N2 Gen 7 L17 {} is caused in {statement}",
            published_name(*refusal)
        );
        expect(&mut failures, &case, &has_row, &true);
    }
    for (refusal, statement, call) in CAUSED {
        let case = format!(
            "N2 Gen 7 R10 {statement} refuses with {}",
            published_name(refusal)
        );
        let got: Result<(), Named> = call().map_err(named);
        expect(&mut failures, &case, &got, &refused(refusal));
    }
    finish(&failures);
}
