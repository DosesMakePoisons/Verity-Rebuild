//! Unrounded counts: a point's exact place on one grid, held as a fraction of that grid's
//! steps until it is rounded (build guide N7; brief, Chi 8 to Chi 12).
//!
//! Through several levels a point is rounded once, at the top, wherever the working fits.
//! The caller carries an unrounded count up one level at a time: it adds the origin of the
//! level below (`plus`), scales by the level's ratio onto the parent's grid (a `scale`),
//! and rounds at the top (`round`). Numbers knows nothing of depth and has no walk; the
//! rule a walk follows is Chi 12 of the brief. An unrounded count is a working value only:
//! nothing stores one, compares two or reads one back. There is one type for each grid.
//!
//! Used by: `quarter_turn`.

use crate::child_steps::ChildSteps;
use crate::fraction::Fraction;
use crate::grid::GridChange;
use crate::length::Length;
use crate::ratio::Ratio;
use crate::refusal::Refusal;
use crate::rounding::{Loss, Rounded, Rounding};

/// A point's exact place on the unit grid: a fraction of a unit in lowest terms, its top
/// and bottom each at most 2^127 - 1 in size. It may lie beyond the largest length.
///
/// Used by: `UnroundedChildSteps::scale_to_length`,
/// `QuarterTurns::turn_unrounded_lengths`.
#[derive(Debug, Clone, Copy)]
pub struct UnroundedLength {
    place: Fraction,
}

impl UnroundedLength {
    /// Makes an unrounded count that is exactly the length. Never refused.
    ///
    /// Used by: none yet.
    pub fn new(length: Length) -> UnroundedLength {
        let place = Fraction::whole(length.count());
        UnroundedLength { place }
    }

    /// Changes the sign, exactly. Never refused.
    ///
    /// Used by: `QuarterTurns::turn_unrounded_lengths`.
    #[must_use]
    pub fn negate(self) -> UnroundedLength {
        let place = self.place.negate();
        UnroundedLength { place }
    }

    /// Adds a length exactly, such as the origin of the level below. The length's range is
    /// not checked against the sum.
    ///
    /// # Errors
    ///
    /// `unrounded_range` only when the sum in lowest terms has a top past 2^127 - 1 in size.
    /// `working_fault` for no input, as `Fraction::plus` says.
    ///
    /// Used by: none yet.
    pub fn plus(self, count: Length) -> Result<UnroundedLength, Refusal> {
        let place = self.place.plus(count.count())?;
        Ok(UnroundedLength { place })
    }

    /// Multiplies by a ratio exactly and stays on the unit grid. A zero ratio gives zero.
    /// To divide, turn the ratio over first.
    ///
    /// # Errors
    ///
    /// `unrounded_range` only when the result in lowest terms has a top or a bottom past
    /// 2^127 - 1 in size. `working_fault` for no input, as `Fraction::scale` says.
    ///
    /// Used by: none yet.
    pub fn scale(self, ratio: Ratio) -> Result<UnroundedLength, Refusal> {
        let place = self.place.scale(ratio, GridChange::Stay)?;
        Ok(UnroundedLength { place })
    }

    /// Multiplies by a ratio exactly and lands on the child grid: times 1,000 in the same
    /// working value. A zero ratio gives zero.
    ///
    /// # Errors
    ///
    /// `unrounded_range` only when the result in lowest terms has a top or a bottom past
    /// 2^127 - 1 in size. `working_fault` for no input, as `Fraction::scale` says.
    ///
    /// Used by: none yet.
    pub fn scale_to_child_steps(self, ratio: Ratio) -> Result<UnroundedChildSteps, Refusal> {
        let place = self.place.scale(ratio, GridChange::ToChildSteps)?;
        Ok(UnroundedChildSteps { place })
    }

    /// Rounds onto the unit grid: a named rounding. The origin, a length, is added to the
    /// rounded whole number, and the range is checked on that sum alone, so the rounded
    /// distance need not itself be a length (decision 21). Give `Length::ZERO` where there
    /// is no origin. Lost is the rounding's own, counted in units, and is always an exact
    /// fraction.
    ///
    /// # Errors
    ///
    /// `length_range` when the sum is outside a length's limits, which includes a sum that
    /// would pass 128 bits. Never `unrounded_range`. `working_fault` for no input, as
    /// `Fraction::round` says.
    ///
    /// Used by: none yet.
    pub fn round(self, origin: Length, rounding: Rounding) -> Result<Rounded<Length>, Refusal> {
        let (whole, lost) = self.place.round(rounding.direction)?;
        let place = whole.checked_add(i128::from(origin.count()));
        let place = Length::from_wide(place.ok_or(Refusal::LengthRange)?)?;
        Ok(Rounded::new(place, Loss::Exact(lost), rounding.cause))
    }
}

/// A point's exact place on the child grid: a fraction of a child step in lowest terms, its
/// top and bottom each at most 2^127 - 1 in size. It may lie beyond the largest count.
///
/// Used by: `UnroundedLength::scale_to_child_steps`,
/// `QuarterTurns::turn_unrounded_child_steps`.
#[derive(Debug, Clone, Copy)]
pub struct UnroundedChildSteps {
    place: Fraction,
}

impl UnroundedChildSteps {
    /// Makes an unrounded count that is exactly the count of child steps. Never refused.
    ///
    /// Used by: none yet.
    pub fn new(steps: ChildSteps) -> UnroundedChildSteps {
        let place = Fraction::whole(steps.count());
        UnroundedChildSteps { place }
    }

    /// Changes the sign, exactly. Never refused.
    ///
    /// Used by: `QuarterTurns::turn_unrounded_child_steps`.
    #[must_use]
    pub fn negate(self) -> UnroundedChildSteps {
        let place = self.place.negate();
        UnroundedChildSteps { place }
    }

    /// Adds a count of child steps exactly, such as the origin of the level below. The
    /// count's range is not checked against the sum.
    ///
    /// # Errors
    ///
    /// `unrounded_range` only when the sum in lowest terms has a top past 2^127 - 1 in size.
    /// `working_fault` for no input, as `Fraction::plus` says.
    ///
    /// Used by: none yet.
    pub fn plus(self, count: ChildSteps) -> Result<UnroundedChildSteps, Refusal> {
        let place = self.place.plus(count.count())?;
        Ok(UnroundedChildSteps { place })
    }

    /// Multiplies by a ratio exactly and stays on the child grid. A zero ratio gives zero.
    /// To divide, turn the ratio over first.
    ///
    /// # Errors
    ///
    /// `unrounded_range` only when the result in lowest terms has a top or a bottom past
    /// 2^127 - 1 in size. `working_fault` for no input, as `Fraction::scale` says.
    ///
    /// Used by: none yet.
    pub fn scale(self, ratio: Ratio) -> Result<UnroundedChildSteps, Refusal> {
        let place = self.place.scale(ratio, GridChange::Stay)?;
        Ok(UnroundedChildSteps { place })
    }

    /// Multiplies by a ratio exactly and lands on the unit grid: over 1,000 in the same
    /// working value. A zero ratio gives zero.
    ///
    /// # Errors
    ///
    /// `unrounded_range` only when the result in lowest terms has a top or a bottom past
    /// 2^127 - 1 in size. `working_fault` for no input, as `Fraction::scale` says.
    ///
    /// Used by: none yet.
    pub fn scale_to_length(self, ratio: Ratio) -> Result<UnroundedLength, Refusal> {
        let place = self.place.scale(ratio, GridChange::ToUnits)?;
        Ok(UnroundedLength { place })
    }

    /// Rounds onto the child grid: a named rounding. The origin, a count of child steps, is
    /// added to the rounded whole number, and the range is checked on that sum alone, so
    /// the rounded distance need not itself be a count (decision 21). Give
    /// `ChildSteps::ZERO` where there is no origin. Lost is the rounding's own, counted in
    /// child steps, and is always an exact fraction.
    ///
    /// # Errors
    ///
    /// `child_step_range` when the sum is outside the limits, which includes a sum that
    /// would pass 128 bits. Never `unrounded_range`. `working_fault` for no input, as
    /// `Fraction::round` says.
    ///
    /// Used by: none yet.
    pub fn round(
        self,
        origin: ChildSteps,
        rounding: Rounding,
    ) -> Result<Rounded<ChildSteps>, Refusal> {
        let (whole, lost) = self.place.round(rounding.direction)?;
        let place = whole.checked_add(i128::from(origin.count()));
        let place = ChildSteps::from_wide(place.ok_or(Refusal::ChildStepRange)?)?;
        Ok(Rounded::new(place, Loss::Exact(lost), rounding.cause))
    }
}
