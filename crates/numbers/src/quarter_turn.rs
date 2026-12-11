//! Quarter turns: right angles as a count, worked exactly in whole numbers (build guide
//! N6; brief, Ang 5 to Ang 7).
//!
//! A positive angle turns the first axis toward the second, so one quarter turn sends
//! (1, 0) to (0, 1). Numbers has no flip operation: a flip of an axis is that axis's scale
//! ratio with its sign changed (`Ratio::negate`). Every angle that is not a quarter turn is
//! shape work's.
//!
//! Used by: `angle`.

use crate::child_steps::ChildSteps;
use crate::length::Length;
use crate::unrounded::{UnroundedChildSteps, UnroundedLength};

/// A count of quarter turns. A turn takes one of these four and nothing else.
///
/// Used by: `Angle::quarter_turns`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuarterTurns {
    /// No turn: 0 degrees.
    Zero,
    /// One quarter turn: 90 degrees.
    One,
    /// Two quarter turns, a half turn: stored as -180 degrees.
    Two,
    /// Three quarter turns: stored as -90 degrees.
    Three,
}

impl QuarterTurns {
    /// Turns two lengths, the first and the second coordinate of one place, exactly. One
    /// turn sends (x, y) to (-y, x); two, to (-x, -y); three, to (y, -x); none gives back
    /// the start. Never refused.
    ///
    /// Used by: none yet.
    pub fn turn_lengths(self, first: Length, second: Length) -> (Length, Length) {
        self.turn(first, second, Length::negate)
    }

    /// Turns two counts of child steps exactly, as `turn_lengths` turns two lengths. Never
    /// refused.
    ///
    /// Used by: none yet.
    pub fn turn_child_steps(
        self,
        first: ChildSteps,
        second: ChildSteps,
    ) -> (ChildSteps, ChildSteps) {
        self.turn(first, second, ChildSteps::negate)
    }

    /// Turns two unrounded counts of the unit grid exactly, as `turn_lengths` turns two
    /// lengths. Never refused.
    ///
    /// Used by: none yet.
    pub fn turn_unrounded_lengths(
        self,
        first: UnroundedLength,
        second: UnroundedLength,
    ) -> (UnroundedLength, UnroundedLength) {
        self.turn(first, second, UnroundedLength::negate)
    }

    /// Turns two unrounded counts of the child grid exactly, as `turn_lengths` turns two
    /// lengths. Never refused.
    ///
    /// Used by: none yet.
    pub fn turn_unrounded_child_steps(
        self,
        first: UnroundedChildSteps,
        second: UnroundedChildSteps,
    ) -> (UnroundedChildSteps, UnroundedChildSteps) {
        self.turn(first, second, UnroundedChildSteps::negate)
    }

    /// Turns two coordinates of any one kind, given that kind's exact change of sign. A
    /// turn only swaps the two and changes signs, so nothing is lost and nothing can be
    /// refused.
    fn turn<T: Copy>(self, first: T, second: T, negate: fn(T) -> T) -> (T, T) {
        match self {
            Self::Zero => (first, second),
            Self::One => (negate(second), first),
            Self::Two => (negate(first), negate(second)),
            Self::Three => (second, negate(first)),
        }
    }
}
