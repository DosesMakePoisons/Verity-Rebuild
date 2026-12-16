//! An exact fraction of one grid's steps: the working behind both unrounded counts (build
//! guide N7; brief, Chi 9 to Chi 11).
//!
//! The fraction is a signed top over a bottom above zero, in lowest terms, each at most
//! 2^127 - 1 in size, with zero as 0/1. It does not know which grid it is on; the two types
//! of `unrounded` keep the grids apart. A top's size is worked as a whole number from zero
//! up, in signed 128 bits, so a checked step on sizes fails exactly when a size would pass
//! 2^127 - 1, on either side of zero. That failure is the real refusal `unrounded_range`.
//!
//! Used by: `unrounded`.

use crate::grid::GridChange;
use crate::ratio::Ratio;
use crate::refusal::Refusal;
use crate::rounding::{Direction, ExactLoss};
use crate::working::{self, Division};

/// An exact place on one grid, as a fraction of that grid's steps.
///
/// Used by: `UnroundedLength`, `UnroundedChildSteps`, and the `new` of each.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Fraction {
    top: i128,
    bottom: i128,
}

impl Fraction {
    /// A whole count of steps, over 1.
    ///
    /// Used by: `UnroundedLength::new`, `UnroundedChildSteps::new`.
    pub(crate) fn whole(count: i64) -> Fraction {
        Fraction {
            top: i128::from(count),
            bottom: 1,
        }
    }

    /// The fraction with its sign changed.
    ///
    /// Used by: `UnroundedLength::negate`, `UnroundedChildSteps::negate`.
    pub(crate) fn negate(self) -> Fraction {
        // The top is at least -(2^127 - 1), so the change of sign is exact.
        Fraction {
            top: self.top.saturating_neg(),
            bottom: self.bottom,
        }
    }

    /// Adds a whole count exactly, by the *add* of Chi 10: the top is divided into a whole
    /// part and a remainder, the count is added to the whole part, and the new top is the
    /// whole part times the bottom, plus the remainder. The count times the bottom is never
    /// formed, because it can pass 128 bits where the sum does not. The bottom is unchanged
    /// and shares no factor with the new top.
    ///
    /// It gives `unrounded_range` when the sum's top would pass 2^127 - 1 in size, and for
    /// nothing else. It gives `working_fault` for no input: a fraction's bottom is always
    /// above zero, so the dividing cannot fail; the step moved to the remainder is one step
    /// toward zero; the remainder is smaller than the bottom; and the new top's size is
    /// from zero up, so it takes its sign back.
    ///
    /// Used by: `UnroundedLength::plus`, `UnroundedChildSteps::plus`.
    pub(crate) fn plus(self, count: i64) -> Result<Fraction, Refusal> {
        let (fault, past_limit) = (Refusal::WorkingFault, Refusal::UnroundedRange);
        let floor = self.top.checked_div_euclid(self.bottom).ok_or(fault)?;
        let above_floor = self.top.checked_rem_euclid(self.bottom).ok_or(fault)?;
        // A whole part that passes 128 bits with the count is a sum past the limit.
        let whole = floor.checked_add(i128::from(count)).ok_or(past_limit)?;
        // The remainder is never below zero. Where the whole part is below zero, it gives
        // one whole step to the remainder, so both have the sign of the sum. The two sizes
        // below then add up to the size of the new top, and a product or a sum of them that
        // fails is a top that truly is past the limit.
        let (whole, rest) = if whole < 0 && above_floor > 0 {
            let moved = above_floor.checked_sub(self.bottom).ok_or(fault)?;
            (whole.checked_add(1).ok_or(fault)?, moved)
        } else {
            (whole, above_floor)
        };
        // A whole part of -2^127 has no size in 128 bits: it too is past the limit.
        let whole_size = whole.checked_abs().ok_or(past_limit)?;
        let rest_size = rest.checked_abs().ok_or(fault)?;
        let top_size = whole_size
            .checked_mul(self.bottom)
            .and_then(|product| product.checked_add(rest_size))
            .ok_or(past_limit)?;
        Ok(Fraction {
            top: working::with_sign(top_size, whole < 0 || rest < 0)?,
            bottom: self.bottom,
        })
    }

    /// Multiplies by a ratio, and by or over 1,000 where the grid changes, exactly, by the
    /// *scale* of Chi 10. A zero ratio, or a zero fraction, gives 0/1. The sign is kept
    /// apart, and every factor of the top is cancelled against every factor of the bottom
    /// before anything is multiplied. A product that will not form is then a result that
    /// truly is past the limit, and not a value met on the way to a result that fits.
    ///
    /// It gives `unrounded_range` when the result in lowest terms has a top or a bottom
    /// past 2^127 - 1 in size, and for nothing else. It gives `working_fault` for no input:
    /// a fraction's top is at least -(2^127 - 1), so it has a size; every factor of the
    /// bottom is above zero, so the cancelling cannot fail; and the product of sizes is from
    /// zero up, so it takes its sign back.
    ///
    /// Used by: `UnroundedLength::scale`, `UnroundedLength::scale_to_child_steps`,
    /// `UnroundedChildSteps::scale`, `UnroundedChildSteps::scale_to_length`.
    pub(crate) fn scale(self, ratio: Ratio, change: GridChange) -> Result<Fraction, Refusal> {
        if self.top == 0 || ratio.top() == 0 {
            return Ok(Fraction { top: 0, bottom: 1 });
        }
        let is_below_zero = (self.top < 0) != (ratio.top() < 0);
        let grid = change.factor();
        // The top is at least -(2^127 - 1), so it has a size.
        let top_size = self.top.checked_abs().ok_or(Refusal::WorkingFault)?;
        let ratio_top_size = i128::from(ratio.top().unsigned_abs());
        let mut tops = [top_size, ratio_top_size, grid.top];
        let mut bottoms = [self.bottom, i128::from(ratio.bottom()), grid.bottom];
        for top in &mut tops {
            *top = bottoms.iter_mut().try_fold(*top, cancel)?;
        }
        Ok(Fraction {
            top: working::with_sign(product(tops)?, is_below_zero)?,
            bottom: product(bottoms)?,
        })
    }

    /// Rounds the fraction to a whole number, once, and says what the rounding lost, which
    /// is always an exact fraction, as its bottom is this fraction's own. It gives
    /// `working_fault` for no input, and no other refusal: a fraction's bottom is always
    /// above zero.
    ///
    /// Used by: `UnroundedLength::round`, `UnroundedChildSteps::round`.
    pub(crate) fn round(self, direction: Direction) -> Result<(i128, ExactLoss), Refusal> {
        let exact = Division {
            top: self.top,
            bottom: self.bottom,
        };
        exact.round(direction)
    }
}

/// Cancels the common factor of one factor of a top and one factor of a bottom. The bottom's
/// factor is changed in place, and what is left of the top's is handed back. The bottom's
/// factor must be above zero, as each one `Fraction::scale` passes is. It gives
/// `working_fault` for no such input: the common factor is then from 1 up to the bottom's
/// factor, and dividing by it cannot fail and leaves the bottom's factor above zero.
fn cancel(top: i128, bottom: &mut i128) -> Result<i128, Refusal> {
    let fault = Refusal::WorkingFault;
    let factor = working::common_factor(top, *bottom)?;
    *bottom = bottom.checked_div(factor).ok_or(fault)?;
    top.checked_div(factor).ok_or(fault)
}

/// The product of three sizes that share no factor with the other side of the fraction.
/// It gives `unrounded_range` when the product would pass 2^127 - 1.
fn product(sizes: [i128; 3]) -> Result<i128, Refusal> {
    let product = sizes.into_iter().try_fold(1, i128::checked_mul);
    product.ok_or(Refusal::UnroundedRange)
}
