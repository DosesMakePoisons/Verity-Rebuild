//! A length: a whole number of units (build guide N1; brief, Len 1 to Len 8).
//!
//! A unit is the grid step, 50,800 to the point. Adding is exact; anything that can lose
//! value is a named rounding; a length that will not fit is a refusal, never a wrap-round.
//! A count of child steps is a different type (`child_steps`), reached only by a named move
//! between the grids.
//!
//! Used by: `child_steps`, `unrounded`, `quarter_turn`, `decimal`, `double`, `line`, and,
//! outside Numbers, Document, Record, Shapes, Studio, Text Seam, the breaker, the stand-in and
//! the desktop host directly, and Placement and Window through Text Seam.

use crate::child_steps::ChildSteps;
use crate::grid;
use crate::ratio::Ratio;
use crate::refusal::Refusal;
use crate::rounding::{Loss, Rounded, Rounding};
use crate::working::{self, Division};

/// A whole number of units from -9,007,199,254,740,991 to 9,007,199,254,740,991, which is
/// 2^53 - 1 each way. Compare and equal go by count.
///
/// Used by: `ChildSteps::scale_to_length`, `ChildSteps::to_length`, `UnroundedLength::new`,
/// `UnroundedLength::plus`, `UnroundedLength::round`, `QuarterTurns::turn_lengths`,
/// `Decimal::to_length`, `double::length_from_bits`, `line::share_by_weights`, and, outside
/// Numbers, Document, Record, Shapes, Studio, Text Seam, the breaker, the stand-in and the
/// desktop host directly, and Placement and Window through Text Seam.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Length {
    count: i64,
}

impl Length {
    /// No length at all. It is the origin to give `UnroundedLength::round` for a point that
    /// has no origin to add (Chi 11).
    ///
    /// Used by: Placement, Shapes, Studio, Text Seam, the breaker, the stand-in and the desktop
    /// host.
    pub const ZERO: Length = Length { count: 0 };

    /// Makes a length from a count of units.
    ///
    /// # Errors
    ///
    /// `length_range` when the count is outside a length's limits.
    ///
    /// Used by: `Length::plus`, `Length::minus`, Placement, Record, Shapes, Studio, Text Seam,
    /// the breaker, Window and the desktop host.
    pub fn new(count: i64) -> Result<Length, Refusal> {
        Length::from_wide(i128::from(count))
    }

    /// The count of units, exactly as held.
    ///
    /// Used by: `UnroundedLength::new`, `UnroundedLength::plus`, `UnroundedLength::round`,
    /// `line::share_by_weights`, Document, Placement, Record, Shapes, Studio, Text Seam, the
    /// breaker, Window, the stand-in and the desktop host.
    pub fn count(self) -> i64 {
        self.count
    }

    /// Adds two lengths exactly.
    ///
    /// # Errors
    ///
    /// `length_range` when the sum is outside a length's limits. `working_fault` for no
    /// input: the sum of two counts is at most 54 bits.
    ///
    /// Used by: Placement, Shapes, Studio, Text Seam and Window.
    pub fn plus(self, other: Length) -> Result<Length, Refusal> {
        let sum = self.count.checked_add(other.count);
        Length::new(sum.ok_or(Refusal::WorkingFault)?)
    }

    /// Subtracts `other` exactly.
    ///
    /// # Errors
    ///
    /// `length_range` when the difference is outside a length's limits. `working_fault` for
    /// no input: the difference of two counts is at most 54 bits.
    ///
    /// Used by: Placement, Studio, Text Seam, Window, the stand-in and the desktop host.
    pub fn minus(self, other: Length) -> Result<Length, Refusal> {
        let difference = self.count.checked_sub(other.count);
        Length::new(difference.ok_or(Refusal::WorkingFault)?)
    }

    /// Changes the sign, exactly. Never refused: the limits are the same on both sides of
    /// zero.
    ///
    /// Used by: `QuarterTurns::turn_lengths`, Shapes and Studio.
    #[must_use]
    pub fn negate(self) -> Length {
        // The count is at least -(2^53 - 1), so the change of sign is exact.
        Length {
            count: self.count.saturating_neg(),
        }
    }

    /// Multiplies by a ratio: a named rounding of the count times the top, over the bottom.
    /// The range is checked on the rounded result. With a bottom of 1, or times 0/1, nothing
    /// is lost. To divide, turn the ratio over first. Lost is counted in units.
    ///
    /// # Errors
    ///
    /// `length_range` when the rounded result is outside a length's limits. `working_fault`
    /// for no input: the count times the top is at most 116 bits, formed in 128, and a
    /// ratio's bottom is above zero, so the rounding cannot fail.
    ///
    /// Used by: Studio, Text Seam alignment, the stand-in line breaker and the desktop host's
    /// line breaker.
    pub fn scale(self, ratio: Ratio, rounding: Rounding) -> Result<Rounded<Length>, Refusal> {
        let exact = Division {
            top: working::wide_product(self.count, ratio.top()),
            bottom: i128::from(ratio.bottom()),
        };
        Length::rounded(exact, rounding)
    }

    /// Multiplies by a ratio and goes down to the child grid, as one named rounding and
    /// never two: the count times the top times 1,000, over the bottom, rounded once. Lost
    /// is counted in child steps.
    ///
    /// # Errors
    ///
    /// `child_step_range` when the rounded result is outside the limits. `working_fault` for
    /// no input: the count times the top is at most 116 bits, so times 1,000 it is at most
    /// 126, and a ratio's bottom is above zero, so the rounding cannot fail.
    ///
    /// Used by: none yet.
    pub fn scale_to_child_steps(
        self,
        ratio: Ratio,
        rounding: Rounding,
    ) -> Result<Rounded<ChildSteps>, Refusal> {
        let top = working::wide_product(self.count, ratio.top())
            .checked_mul(grid::CHILD_STEPS_PER_UNIT)
            .ok_or(Refusal::WorkingFault)?;
        let bottom = i128::from(ratio.bottom());
        ChildSteps::rounded(Division { top, bottom }, rounding)
    }

    /// Goes down to the child grid: times 1,000, exact, with no rounding.
    ///
    /// # Errors
    ///
    /// `child_step_range` when the count of child steps is outside the limits.
    /// `working_fault` for no input: the count times 1,000 is at most 63 bits.
    ///
    /// Used by: Shapes in `place_across`.
    pub fn to_child_steps(self) -> Result<ChildSteps, Refusal> {
        let steps = i128::from(self.count)
            .checked_mul(grid::CHILD_STEPS_PER_UNIT)
            .ok_or(Refusal::WorkingFault)?;
        ChildSteps::from_wide(steps)
    }

    /// Makes a length from a working value, which may be far past a length's limits. Its
    /// one refusal is `length_range`.
    ///
    /// Used by: `Length::new`, `Length::rounded`, `UnroundedLength::round`,
    /// `double::length_from_bits`.
    pub(crate) fn from_wide(count: i128) -> Result<Length, Refusal> {
        let count = grid::count_in_range(count).ok_or(Refusal::LengthRange)?;
        Ok(Length { count })
    }

    /// Rounds an exact count of units to a length, once, and hands back the length, the
    /// loss and the cause. It gives `length_range` when the rounded result is outside a
    /// length's limits. It gives `working_fault` only for a division whose bottom is not
    /// above zero, which no caller passes.
    ///
    /// Used by: `Length::scale`, `ChildSteps::scale_to_length`, `ChildSteps::to_length`,
    /// `Decimal::to_length`, `line::share_by_weights`.
    pub(crate) fn rounded(exact: Division, rounding: Rounding) -> Result<Rounded<Length>, Refusal> {
        let (whole, lost) = exact.round(rounding.direction)?;
        let length = Length::from_wide(whole)?;
        Ok(Rounded::new(length, Loss::Exact(lost), rounding.cause))
    }
}
