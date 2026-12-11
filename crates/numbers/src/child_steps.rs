//! A count of child steps: a whole number of steps of the child grid (build guide N7; brief,
//! Chi 1 to Chi 7).
//!
//! A child page may use the child grid, which has 1,000 child steps to the unit. A count of
//! child steps is its own type and is never mixed with a length: it reaches a length only
//! by a named move between the grids. It adds, subtracts, changes sign and compares as a
//! length does, among its own kind only.
//!
//! Used by: `length`, `unrounded`, `quarter_turn`, `decimal`, `double`.

use crate::grid;
use crate::length::Length;
use crate::ratio::Ratio;
use crate::refusal::Refusal;
use crate::rounding::{Loss, Rounded, Rounding};
use crate::working::{self, Division};

/// A whole number of child steps from -9,007,199,254,740,991 to 9,007,199,254,740,991, the
/// limits of a length, so it reaches about 62.5 km. Compare and equal go by count.
///
/// Used by: `Length::scale_to_child_steps`, `Length::to_child_steps`,
/// `UnroundedChildSteps::new`, `UnroundedChildSteps::plus`, `UnroundedChildSteps::round`,
/// `QuarterTurns::turn_child_steps`, `Decimal::to_child_steps`,
/// `double::child_steps_from_bits`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct ChildSteps {
    count: i64,
}

impl ChildSteps {
    /// No child steps at all. It is the origin to give `UnroundedChildSteps::round` for a
    /// point that has no origin to add (Chi 11).
    ///
    /// Used by: none yet.
    pub const ZERO: ChildSteps = ChildSteps { count: 0 };

    /// Makes a count of child steps.
    ///
    /// # Errors
    ///
    /// `child_step_range` when the count is outside the limits.
    ///
    /// Used by: `ChildSteps::plus`, `ChildSteps::minus`.
    pub fn new(count: i64) -> Result<ChildSteps, Refusal> {
        ChildSteps::from_wide(i128::from(count))
    }

    /// The count of child steps, exactly as held.
    ///
    /// Used by: `UnroundedChildSteps::new`, `UnroundedChildSteps::plus`,
    /// `UnroundedChildSteps::round`.
    pub fn count(self) -> i64 {
        self.count
    }

    /// Adds two counts exactly.
    ///
    /// # Errors
    ///
    /// `child_step_range` when the sum is outside the limits. `working_fault` for no input:
    /// the sum of two counts is at most 54 bits.
    ///
    /// Used by: none yet.
    pub fn plus(self, other: ChildSteps) -> Result<ChildSteps, Refusal> {
        let sum = self.count.checked_add(other.count);
        ChildSteps::new(sum.ok_or(Refusal::WorkingFault)?)
    }

    /// Subtracts `other` exactly.
    ///
    /// # Errors
    ///
    /// `child_step_range` when the difference is outside the limits. `working_fault` for no
    /// input: the difference of two counts is at most 54 bits.
    ///
    /// Used by: none yet.
    pub fn minus(self, other: ChildSteps) -> Result<ChildSteps, Refusal> {
        let difference = self.count.checked_sub(other.count);
        ChildSteps::new(difference.ok_or(Refusal::WorkingFault)?)
    }

    /// Changes the sign, exactly. Never refused: the limits are the same on both sides of
    /// zero.
    ///
    /// Used by: `QuarterTurns::turn_child_steps`.
    #[must_use]
    pub fn negate(self) -> ChildSteps {
        // The count is at least -(2^53 - 1), so the change of sign is exact.
        ChildSteps {
            count: self.count.saturating_neg(),
        }
    }

    /// Multiplies by a ratio and stays on the child grid: a named rounding of the count
    /// times the top, over the bottom. The range is checked on the rounded result. To
    /// divide, turn the ratio over first. Lost is counted in child steps.
    ///
    /// # Errors
    ///
    /// `child_step_range` when the rounded result is outside the limits. `working_fault` for
    /// no input: the count times the top is at most 116 bits, formed in 128, and a ratio's
    /// bottom is above zero, so the rounding cannot fail.
    ///
    /// Used by: none yet.
    pub fn scale(self, ratio: Ratio, rounding: Rounding) -> Result<Rounded<ChildSteps>, Refusal> {
        let exact = Division {
            top: working::wide_product(self.count, ratio.top()),
            bottom: i128::from(ratio.bottom()),
        };
        ChildSteps::rounded(exact, rounding)
    }

    /// Multiplies by a ratio and goes up to units, as one named rounding and never two: the
    /// count times the top, over the bottom times 1,000, rounded once. Lost is counted in
    /// units.
    ///
    /// # Errors
    ///
    /// `length_range` when the rounded result is outside a length's limits. `working_fault`
    /// for no input: a ratio's bottom times 1,000 is above zero and at most 73 bits, so it
    /// can be formed and the rounding cannot fail.
    ///
    /// Used by: none yet.
    pub fn scale_to_length(
        self,
        ratio: Ratio,
        rounding: Rounding,
    ) -> Result<Rounded<Length>, Refusal> {
        let top = working::wide_product(self.count, ratio.top());
        let bottom = i128::from(ratio.bottom())
            .checked_mul(grid::CHILD_STEPS_PER_UNIT)
            .ok_or(Refusal::WorkingFault)?;
        Length::rounded(Division { top, bottom }, rounding)
    }

    /// Goes up to units: a named rounding of the count over 1,000. Lost is counted in
    /// units. For every count it gives what `scale_to_length` by 1/1 gives.
    ///
    /// # Errors
    ///
    /// `working_fault`, and that for no input. A count over 1,000 is no larger than the
    /// count, and every count is inside a length's limits, so the result is never out of
    /// range; and the bottom is 1,000, so the rounding cannot fail.
    ///
    /// Used by: none yet.
    pub fn to_length(self, rounding: Rounding) -> Result<Rounded<Length>, Refusal> {
        let exact = Division {
            top: i128::from(self.count),
            bottom: grid::CHILD_STEPS_PER_UNIT,
        };
        // `rounded` can give `length_range`, but not here, by the bound above. So any
        // refusal it gives is a working fault and not a length out of range.
        Length::rounded(exact, rounding).or(Err(Refusal::WorkingFault))
    }

    /// Makes a count of child steps from a working value, which may be far past the
    /// limits. Its one refusal is `child_step_range`.
    ///
    /// Used by: `ChildSteps::new`, `ChildSteps::rounded`, `Length::to_child_steps`,
    /// `UnroundedChildSteps::round`, `double::child_steps_from_bits`.
    pub(crate) fn from_wide(count: i128) -> Result<ChildSteps, Refusal> {
        let count = grid::count_in_range(count).ok_or(Refusal::ChildStepRange)?;
        Ok(ChildSteps { count })
    }

    /// Rounds an exact count of child steps to a whole count, once, and hands back the
    /// count, the loss and the cause. It gives `child_step_range` when the rounded result
    /// is outside the limits. It gives `working_fault` only for a division whose bottom is
    /// not above zero, which no caller passes.
    ///
    /// Used by: `ChildSteps::scale`, `Length::scale_to_child_steps`,
    /// `Decimal::to_child_steps`.
    pub(crate) fn rounded(
        exact: Division,
        rounding: Rounding,
    ) -> Result<Rounded<ChildSteps>, Refusal> {
        let (whole, lost) = exact.round(rounding.direction)?;
        let steps = ChildSteps::from_wide(whole)?;
        Ok(Rounded::new(steps, Loss::Exact(lost), rounding.cause))
    }
}
