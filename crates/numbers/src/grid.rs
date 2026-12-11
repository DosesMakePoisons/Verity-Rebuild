//! What the unit grid and the child grid share (build guide N1, N7): the limits of a
//! count, the 1,000 child steps to the unit, and the change of grid a scale may make.
//!
//! A length counts units and a count of child steps counts child steps. Both have the same
//! limits, and the types keep them apart; this file holds what is the same for both.
//!
//! Used by: `length`, `child_steps`, `fraction`, `unrounded`.

use crate::working::{Division, Limit};

/// Whether a scale stays on its grid or lands on the other one. A scale and a change of
/// grid are worked as one value and rounded once, never twice (Chi 6, Chi 10): a count
/// rounded onto the parent's grid before it is scaled lands in a different place.
///
/// Used by: `Fraction::scale`, `UnroundedLength::scale`,
/// `UnroundedLength::scale_to_child_steps`, `UnroundedChildSteps::scale`,
/// `UnroundedChildSteps::scale_to_length`.
#[derive(Debug, Clone, Copy)]
pub(crate) enum GridChange {
    /// The result is on the grid the count is on.
    Stay,
    /// From units to child steps: times 1,000.
    ToChildSteps,
    /// From child steps to units: over 1,000.
    ToUnits,
}

/// Child steps to the unit (decision 17). Going down to the child grid multiplies by it and
/// going up divides by it. It is not public: a case that used it would agree with a build
/// that had it wrong.
///
/// Used by: `GridChange::factor`, `Length::scale_to_child_steps`, `Length::to_child_steps`,
/// `ChildSteps::scale_to_length`, `ChildSteps::to_length`.
pub(crate) const CHILD_STEPS_PER_UNIT: i128 = 1_000;

/// The largest count of units or of child steps: 2^53 - 1 (decision 2). The smallest is its
/// negative. Every count, and the count on either side of it, is then a double of its own.
const LARGEST_COUNT: Limit = Limit(9_007_199_254_740_991);

impl GridChange {
    /// What the change multiplies a count by: 1,000 over 1, 1 over 1,000, or 1 over 1.
    ///
    /// Used by: `Fraction::scale`.
    pub(crate) fn factor(self) -> Division {
        let (top, bottom) = match self {
            Self::Stay => (1, 1),
            Self::ToChildSteps => (CHILD_STEPS_PER_UNIT, 1),
            Self::ToUnits => (1, CHILD_STEPS_PER_UNIT),
        };
        Division { top, bottom }
    }
}

/// The count as 64 bits, or `None` when it is outside a count's limits. `None` is a real
/// answer here, the range refusal of whichever grid the caller is on.
///
/// Used by: `Length::from_wide`, `ChildSteps::from_wide`.
pub(crate) fn count_in_range(count: i128) -> Option<i64> {
    let count = i64::try_from(count).ok()?;
    LARGEST_COUNT.holds(count).then_some(count)
}
