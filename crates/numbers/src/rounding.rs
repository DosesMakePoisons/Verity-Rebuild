//! Named rounding: what a rounding takes and what it hands back (build guide N3; brief, Rnd
//! 1 to Rnd 5).
//!
//! There is no default rounding. Every operation that can lose value takes a `Rounding`,
//! which names the direction and the cause, and hands back a `Rounded`: the rounded result,
//! what was lost, and the cause it was given. The rounding itself is worked in `working`.
//!
//! Used by: `working`, `length`, `child_steps`, `fraction`, `unrounded`, `decimal`, `bits`,
//! `double`.

use crate::refusal::Refusal;
use crate::working::Division;

/// Which way a rounding goes. There are no other directions.
///
/// Used by: `Rounding`, `Division::round`, `Fraction::round`, `Measured::round`,
/// `Measured::round_too_fine`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    /// To the nearest whole number; an exact half goes away from zero.
    Nearest,
    /// Toward minus infinity.
    Down,
    /// Toward plus infinity.
    Up,
}

/// The caller's reason for a rounding, one of a closed list. Numbers does not check that a
/// cause suits the operation.
///
/// Used by: `Rounding`, `Rounded`, `Rounded::cause`, `Rounded::new`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cause {
    /// A number the author typed.
    Typed,
    /// A size or an offset times a scale ratio, where the result stays on its own page.
    Scale,
    /// Any rounding that brings a point onto its parent's grid, scaled on the way or not.
    ParentGrid,
    /// The middle rounding of a walk whose working did not fit, and nothing else. Under
    /// down or up it also says that the walk's result is a bound.
    WorkingLimit,
    /// A text engine placing a glyph or a caret on the line grid.
    LinePlace,
}

impl Cause {
    /// The cause's short fixed name, which is published and never reused.
    ///
    /// Used by: none yet.
    pub fn name(self) -> &'static str {
        match self {
            Self::Typed => "typed",
            Self::Scale => "scale",
            Self::ParentGrid => "parent_grid",
            Self::WorkingLimit => "working_limit",
            Self::LinePlace => "line_place",
        }
    }
}

/// A direction together with a cause: what every named rounding is handed, so the caller
/// names both every time. Every pairing is valid, so it is written out as a struct literal.
///
/// Used by: the 18 named roundings: `Length::scale`, `Length::scale_to_child_steps`,
/// `ChildSteps::scale`, `ChildSteps::scale_to_length`, `ChildSteps::to_length`,
/// `UnroundedLength::round`, `UnroundedChildSteps::round`, `Decimal::multiply_to_places`,
/// `Decimal::to_places`, `Decimal::divide`, `Decimal::to_length`, `Decimal::to_child_steps`,
/// `Decimal::to_angle`, `Decimal::to_skew`, `double::length_from_bits`,
/// `double::child_steps_from_bits`, `double::angle_from_bits`, `double::skew_from_bits`; and
/// the three private `Length::rounded`, `ChildSteps::rounded` and `Decimal::rounded`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rounding {
    /// Which way to round.
    pub direction: Direction,
    /// Why the caller is rounding.
    pub cause: Cause,
}

/// What stands for a loss too fine to state as a fraction: which side of the exact value the
/// result lies on, and whether the loss is almost nothing or almost a whole step. Only the
/// rounding from a double's bits gives one.
///
/// Used by: `Loss`, `Measured::round_too_fine`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mark {
    /// The loss is above -1/2,048 of a step and below 0.
    JustBelow,
    /// The loss is above 0 and below 1/2,048 of a step.
    JustAbove,
    /// The loss is above -1 step and below -2,047/2,048 of one.
    AlmostStepBelow,
    /// The loss is above 2,047/2,048 of a step and below 1 step.
    AlmostStepAbove,
}

impl Mark {
    /// The mark's short fixed name, which is published.
    ///
    /// Used by: none yet.
    pub fn name(self) -> &'static str {
        match self {
            Self::JustBelow => "just_below",
            Self::JustAbove => "just_above",
            Self::AlmostStepBelow => "almost_step_below",
            Self::AlmostStepAbove => "almost_step_above",
        }
    }
}

/// What a rounding lost, stated exactly: the result minus the exact value, as a fraction of
/// one step of the grid or the place landed on. The top is signed, the bottom is above zero,
/// and the fraction is in lowest terms. When nothing was lost it is 0/1 and nothing else.
/// For an angle it is counted from the rounded count before that comes into range.
///
/// Used by: `Loss`, `Division::round`, `Fraction::round`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExactLoss {
    top: i128,
    bottom: i128,
}

impl ExactLoss {
    /// The top of the fraction: below zero when the result is below the exact value.
    ///
    /// Used by: Studio paper recognition.
    pub fn top(self) -> i128 {
        self.top
    }

    /// The bottom of the fraction, always above zero.
    ///
    /// Used by: none yet.
    pub fn bottom(self) -> i128 {
        self.bottom
    }

    /// Makes a loss from the exact division it is, and brings it to lowest terms here, so
    /// that what a loss promises does not rest on the caller. It gives `working_fault` only
    /// for a division whose bottom is not above zero, as `Division::lowest_terms` says.
    ///
    /// Used by: `Division::round`.
    pub(crate) fn new(lost: Division) -> Result<ExactLoss, Refusal> {
        let lost = lost.lowest_terms()?;
        Ok(ExactLoss {
            top: lost.top,
            bottom: lost.bottom,
        })
    }
}

/// What a named rounding lost: an exact fraction of one step, or a mark where the fraction's
/// bottom, in lowest terms, would pass 2^127 - 1. Every rounding outside `double` gives the
/// exact fraction.
///
/// Used by: `Rounded`, `Rounded::lost`, `Rounded::new`, `Length::rounded`,
/// `ChildSteps::rounded`, `UnroundedLength::round`, `UnroundedChildSteps::round`,
/// `Decimal::rounded`, `Decimal::to_angle`, `Decimal::to_skew`, `Measured::round`,
/// `Measured::round_too_fine`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Loss {
    /// The loss as an exact fraction of one step.
    Exact(ExactLoss),
    /// The loss was too fine to state as a fraction.
    Mark(Mark),
}

/// What a named rounding hands back: the rounded result, what was lost, and the cause the
/// caller gave. The direction is not handed back; the caller named it. Ignoring the result triggers
/// a warning that the project lint gate treats as an error. Only Numbers makes one.
///
/// Used by: the same 21 items as `Rounding`.
#[must_use]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rounded<T> {
    result: T,
    lost: Loss,
    cause: Cause,
}

impl<T: Copy> Rounded<T> {
    /// What the rounding gave: a length, a count of child steps, a decimal, an angle or a
    /// skew, each a whole number of its own steps.
    ///
    /// Used by: Studio length reading and formatting.
    pub fn result(self) -> T {
        self.result
    }

    /// What the rounding lost: the result minus the exact value.
    ///
    /// Used by: Studio paper recognition.
    pub fn lost(self) -> Loss {
        self.lost
    }

    /// The cause the caller gave, unchanged.
    ///
    /// Used by: none yet.
    pub fn cause(self) -> Cause {
        self.cause
    }

    /// Puts together what a rounding hands back.
    ///
    /// Used by: `Length::rounded`, `ChildSteps::rounded`, `UnroundedLength::round`,
    /// `UnroundedChildSteps::round`, `Decimal::rounded`, `Decimal::to_angle`,
    /// `Decimal::to_skew`, and the four functions of `double`.
    pub(crate) fn new(result: T, lost: Loss, cause: Cause) -> Rounded<T> {
        Rounded {
            result,
            lost,
            cause,
        }
    }
}
