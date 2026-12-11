//! The rounding from a double: the one place where a double becomes a whole number of steps
//! (build guide G1, N3; brief, Dbl 1 to Dbl 4).
//!
//! No double type enters the part. A double comes in as its raw 64 bits, laid out as IEEE
//! 754 lays out a 64-bit double, and is read by whole-number work alone. A finite double is
//! a whole number below 2^53 times a power of two, so its product with a measure is always
//! an exact fraction, and that fraction is rounded once, by name. The working is in `bits`.
//!
//! Used by: none yet.

use crate::angle::Angle;
use crate::bits::Measured;
use crate::child_steps::ChildSteps;
use crate::length::Length;
use crate::ratio::Ratio;
use crate::refusal::Refusal;
use crate::rounding::{Rounded, Rounding};
use crate::skew::Skew;

/// Rounds a double, given as its bits, times `measure`, the units in one of what the double
/// counts, to a length: a named rounding. Lost is counted in units, and is a mark where the
/// exact fraction's bottom would pass 2^127 - 1.
///
/// # Errors
///
/// `not_finite` for the bits of not-a-number or of an infinity, whatever the measure, before
/// anything else. `length_range` when the rounded result is outside a length's limits,
/// which includes a double too large to work in 128 bits. `working_fault` for no input, as
/// `Measured::new` and `Measured::round` say.
///
/// Used by: none yet.
pub fn length_from_bits(
    bits: u64,
    measure: Ratio,
    rounding: Rounding,
) -> Result<Rounded<Length>, Refusal> {
    let exact = Measured::new(bits, measure)?;
    let rounded = exact.round(rounding.direction)?;
    let (count, lost) = rounded.ok_or(Refusal::LengthRange)?;
    let length = Length::from_wide(count)?;
    Ok(Rounded::new(length, lost, rounding.cause))
}

/// Rounds a double, given as its bits, times `measure`, the child steps in one of what the
/// double counts, to a count of child steps: a named rounding. Lost is counted in child
/// steps, and is a mark where the exact fraction's bottom would pass 2^127 - 1.
///
/// # Errors
///
/// `not_finite` for the bits of not-a-number or of an infinity, whatever the measure, before
/// anything else. `child_step_range` when the rounded result is outside the limits, which
/// includes a double too large to work in 128 bits. `working_fault` for no input, as
/// `Measured::new` and `Measured::round` say.
///
/// Used by: none yet.
pub fn child_steps_from_bits(
    bits: u64,
    measure: Ratio,
    rounding: Rounding,
) -> Result<Rounded<ChildSteps>, Refusal> {
    let exact = Measured::new(bits, measure)?;
    let rounded = exact.round(rounding.direction)?;
    let (count, lost) = rounded.ok_or(Refusal::ChildStepRange)?;
    let steps = ChildSteps::from_wide(count)?;
    Ok(Rounded::new(steps, lost, rounding.cause))
}

/// Rounds a double, given as its bits, times `measure`, the nanodegrees in one of what the
/// double counts, to an angle: a named rounding. The rounded count is brought into range by
/// whole turns, however large the double, so 180.0 degrees is stored as -180,000,000,000.
/// Lost is counted in nanodegrees, from the rounded count before it comes into range.
///
/// # Errors
///
/// `not_finite` for the bits of not-a-number or of an infinity, whatever the measure, and
/// that is its one real refusal. Never `angle_range`. `working_fault` for no input: after
/// `without_whole_turns` no power of two above 2^0 is left to carry the top past 128 bits,
/// and the other steps cannot fail, as `Measured` and `Angle::from_wide` say.
///
/// Used by: none yet.
pub fn angle_from_bits(
    bits: u64,
    measure: Ratio,
    rounding: Rounding,
) -> Result<Rounded<Angle>, Refusal> {
    let exact = Measured::new(bits, measure)?.without_whole_turns()?;
    let rounded = exact.round(rounding.direction)?;
    // `None` says the top passed 128 bits, and after `without_whole_turns` it cannot. The
    // power is then never above 0. A power that was above 0 has been worked into the top,
    // which is then below one whole turn's worth, under 2^102. At a power of 0 the top is
    // as it was, under 2^116, and is multiplied by 1. A power below 0 goes on the bottom,
    // which can make the count too fine but never too large. So `None` is a working fault.
    let (count, lost) = rounded.ok_or(Refusal::WorkingFault)?;
    let angle = Angle::from_wide(count)?;
    Ok(Rounded::new(angle, lost, rounding.cause))
}

/// Rounds a double, given as its bits, times `measure`, the nanodegrees in one of what the
/// double counts, to a skew: a named rounding. The range is checked after the rounding.
/// Lost is counted in nanodegrees.
///
/// # Errors
///
/// `not_finite` for the bits of not-a-number or of an infinity, whatever the measure, before
/// anything else. `skew_range` when the rounded result is not strictly between -90 and +90
/// degrees, which includes a double too large to work in 128 bits. `working_fault` for no
/// input, as `Measured::new` and `Measured::round` say.
///
/// Used by: none yet.
pub fn skew_from_bits(
    bits: u64,
    measure: Ratio,
    rounding: Rounding,
) -> Result<Rounded<Skew>, Refusal> {
    let exact = Measured::new(bits, measure)?;
    let rounded = exact.round(rounding.direction)?;
    let (count, lost) = rounded.ok_or(Refusal::SkewRange)?;
    let skew = Skew::from_wide(count)?;
    Ok(Rounded::new(skew, lost, rounding.cause))
}
