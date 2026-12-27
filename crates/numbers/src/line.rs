//! The two operations the line breaker calls (build guide N3; brief, 3.9, Lin 1 to Lin 8):
//! the badness of a line from its strain, and a length shared out by weights.
//!
//! Each fixes its own direction and cause, so neither takes a rounding from its caller.
//! Every multiplying and dividing is worked in signed 128-bit whole numbers (N2), and a cube
//! is never held as a ratio (N4). The weights alone are added in 64 bits, each sum checked.
//! Nothing here keeps state.
//!
//! Used by: the breaker: Exact's score in `exact.rs`, and the setting of a line in `set.rs`.

use crate::decimal::Decimal;
use crate::length::Length;
use crate::ratio::Ratio;
use crate::refusal::Refusal;
use crate::rounding::{Cause, Direction, ExactLoss, Loss, Rounded, Rounding};
use crate::working::{self, Division, Limit};

/// A badness is counted in hundredths: a hundred of them make one, and two decimal places
/// hold them (Lin 2).
const HUNDREDTHS_IN_ONE: i128 = 100;
const DECIMAL_PLACES_OF_HUNDREDTH: u8 = 2;

/// Gives the badness of a line from its strain, the shortfall over the give: one hundred
/// times the cube of the size of the strain, rounded once to the nearest hundredth, an exact
/// half away from zero, and never more than 10,000.00. A strain below nought has the
/// badness of its size. The result carries the cause `line_badness`. The ceiling applies when
/// the cube of the strain's top, in size, is at least 100 times the cube of its bottom; the
/// result is then 10,000.00. Below that test the result is rounded once to the nearest
/// hundredth, and may also show 10,000.00 without the ceiling having applied. The loss is the
/// result minus the exact value, in hundredths. Where the ceiling applies it is the true
/// loss, which is below nought and may be far more than half a step: for a strain of 5 it is
/// -250,000 hundredths.
///
/// # Errors
///
/// `strain_range` when the strain's top, in size, or its bottom, as the ratio is held in
/// lowest terms, is past 2^37, checked before any working. `working_fault` for no input; the
/// bound that rules out each step is written beside it.
///
/// Used by: the breaker's Exact, for its score (`exact.rs`).
pub fn badness(strain: Ratio) -> Result<Rounded<Decimal>, Refusal> {
    /// The most the strain's top may be in size, and its bottom: 2^37 (Lin 1).
    const STRAIN_LIMIT: Limit = Limit(1 << 37);
    /// The badness is this many times the cube of the strain's size (guide, section 2).
    const BADNESS_FACTOR: i128 = 100;
    /// The most a badness can be (guide, section 2).
    const CEILING: i128 = 10_000;
    /// The cubed top is this many times the cubed bottom where the badness reaches the
    /// ceiling: the ceiling over the factor (guide, section 2).
    const CEILING_OVER_FACTOR: i128 = CEILING / BADNESS_FACTOR;

    if !STRAIN_LIMIT.holds(strain.top()) || !STRAIN_LIMIT.holds(strain.bottom()) {
        return Err(Refusal::StrainRange);
    }
    let fault = Refusal::WorkingFault;
    // The top's size and the bottom are each at most 2^37, so each cube is at most 2^111.
    let top_size = i128::from(strain.top().unsigned_abs());
    let top_cubed = top_size.checked_pow(3).ok_or(fault)?;
    let bottom_cubed = i128::from(strain.bottom()).checked_pow(3).ok_or(fault)?;
    // The ceiling is tested as the cubed top against 100 times the cubed bottom, which is
    // below 2^118. It is never 10,000 times the one against 1,000,000 times the other: the
    // second can pass 2^127 (Lin 4).
    let cubed_top_at_ceiling = bottom_cubed.checked_mul(CEILING_OVER_FACTOR).ok_or(fault)?;
    // The exact badness in hundredths is 10,000 times the cubed top over the cubed bottom;
    // the top is below 2^125 (Lin 4).
    let in_hundredths = top_cubed
        .checked_mul(BADNESS_FACTOR * HUNDREDTHS_IN_ONE)
        .ok_or(fault)?;
    if top_cubed < cubed_top_at_ceiling {
        let exact = Division {
            top: in_hundredths,
            bottom: bottom_cubed,
        };
        let (digits, lost) = exact.round(Direction::Nearest)?;
        return make_badness(digits, lost);
    }
    // Only now is 1,000,000 times the cubed bottom formed. The test has passed, so the cubed
    // bottom is at most the cubed top over 100, and this is at most 10,000 times the cubed
    // top, below 2^125 (Lin 4).
    let ceiling_in_hundredths = CEILING * HUNDREDTHS_IN_ONE;
    let ceiling_top = bottom_cubed
        .checked_mul(ceiling_in_hundredths)
        .ok_or(fault)?;
    // The ceiling's top is at most the exact top, as just shown, and both are below 2^125, so
    // the difference is from just above -2^125 up to nought and fits.
    let lost = Division {
        top: ceiling_top.checked_sub(in_hundredths).ok_or(fault)?,
        bottom: bottom_cubed,
    };
    make_badness(ceiling_in_hundredths, ExactLoss::new(lost)?)
}

/// Shares a length out by weights, as places along a line. Place `i` is the total times the
/// sum of the first `i` weights, over the sum of all of them, taken once from that running
/// total and rounded to the nearest unit, an exact half away from zero, under the cause
/// `line_place`. Each place hands back its own loss, the result minus the exact value, in
/// units, from -1/2 to +1/2. The places come in the order of the weights, and the last is
/// the total with nothing lost. A share is a place less the one before it, which the caller
/// takes; so the shares add up to the total, and a weight of nought has a share of nought.
///
/// # Errors
///
/// The weights are taken in order and summed, the sum checked at each step. `weight_range`
/// for a weight below nought, even where every other is nought, or for a sum past 2^63 - 1.
/// After that, `no_weight` for no weights or for weights that are all nought. `working_fault`
/// for no input; the bound that rules out each step is written beside it.
///
/// Used by: the breaker's setting of a line (`set.rs`).
pub fn share_by_weights(total: Length, weights: &[i64]) -> Result<Vec<Rounded<Length>>, Refusal> {
    let sum = sum_weights(weights)?;
    let rounding = Rounding {
        direction: Direction::Nearest,
        cause: Cause::LinePlace,
    };
    let mut running: i64 = 0;
    let mut places = Vec::with_capacity(weights.len());
    for &weight in weights {
        // No weight is below nought and all of them add up to `sum`, which fits 64 bits, so
        // a running sum is at most `sum` and never overflows.
        running = running.checked_add(weight).ok_or(Refusal::WorkingFault)?;
        // The total is at most 2^53 - 1 in size and the running sum at most 2^63 - 1, so
        // their product is below 2^116 and fits 128 bits (Lin 7).
        let exact = Division {
            top: working::wide_product(total.count(), running),
            bottom: i128::from(sum),
        };
        // Each place lies from nought to the total, so it is a length and is never refused
        // for its range (Lin 7).
        places.push(Length::rounded(exact, rounding)?);
    }
    Ok(places)
}

/// Adds the weights up, in order, and refuses with `weight_range` for a weight below nought
/// or a sum past 2^63 - 1, and then with `no_weight` for a sum of nought: no weights, or all
/// of them nought.
///
/// Used by: `line::share_by_weights`.
fn sum_weights(weights: &[i64]) -> Result<i64, Refusal> {
    let mut sum: i64 = 0;
    for &weight in weights {
        if weight < 0 {
            return Err(Refusal::WeightRange);
        }
        // The addition fails only for a sum past 2^63 - 1, which is the refusal (Lin 8).
        sum = sum.checked_add(weight).ok_or(Refusal::WeightRange)?;
    }
    if sum == 0 {
        return Err(Refusal::NoWeight);
    }
    Ok(sum)
}

/// Makes the answer of a badness from its digits, counted in hundredths, and its loss.
///
/// Used by: `line::badness`.
fn make_badness(digits: i128, lost: ExactLoss) -> Result<Rounded<Decimal>, Refusal> {
    // The digits are from 0 to 1,000,000, inside a decimal's 18 digits.
    let digits = i64::try_from(digits).or(Err(Refusal::WorkingFault))?;
    let badness =
        Decimal::new(digits, DECIMAL_PLACES_OF_HUNDREDTH).or(Err(Refusal::WorkingFault))?;
    Ok(Rounded::new(badness, Loss::Exact(lost), Cause::LineBadness))
}
