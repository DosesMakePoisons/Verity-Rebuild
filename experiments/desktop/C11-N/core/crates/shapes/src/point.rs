//! Local and page coordinates in whole units.
//! Used by: path pieces and primitive shapes.

use super::Refusal;
use std::marker::PhantomData;
use verity_numbers::length::Length;
use verity_numbers::quarter_turn::QuarterTurns;

/// Coordinates in an object's own space.
/// Used by: Point and Piece.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Local {}

/// Coordinates in a containing page.
/// Used by: Point.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {}

/// A position. The space tag adds no stored coordinate.
/// A page point cannot start a local line.
/// ```compile_fail
/// use verity_numbers::length::Length;
/// use verity_shapes::{Page, Piece, Point};
/// let p = Point::<Page>::new(Length::ZERO, Length::ZERO);
/// let _line = Piece::Line(p);
/// ```
/// Used by: Path and Piece.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Point<Space = Local> {
    /// First coordinate.
    pub x: Length,
    /// Second coordinate.
    pub y: Length,
    space: PhantomData<Space>,
}

impl<Space> Point<Space> {
    /// Place two already checked lengths in the chosen space.
    /// Used by: shape construction.
    pub fn new(x: Length, y: Length) -> Self {
        Self {
            x,
            y,
            space: PhantomData,
        }
    }

    /// Shift both coordinates or return no point.
    /// # Errors
    /// Preserve the first Numbers refusal, checking x before y.
    /// Used by: local edits and page moves.
    pub fn shifted(self, dx: Length, dy: Length) -> Result<Self, verity_numbers::refusal::Refusal> {
        Ok(Self::new(self.x.plus(dx)?, self.y.plus(dy)?))
    }

    /// Turn about this space's origin without rounding.
    /// Used by: whole moves.
    #[must_use]
    pub fn turned(self, turns: QuarterTurns) -> Self {
        let (x, y) = turns.turn_lengths(self.x, self.y);
        Self::new(x, y)
    }
}

/// Positive dimensions in local units.
/// Used by: Rectangle and `Shape::Ellipse`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Size {
    width: Length,
    height: Length,
}

impl Size {
    /// Check both dimensions without computing an opposite corner.
    /// # Errors
    /// A zero or negative dimension gives an empty size.
    /// Used by: primitive construction.
    pub fn new(width: Length, height: Length) -> Result<Self, Refusal> {
        if width <= Length::ZERO || height <= Length::ZERO {
            return Err(Refusal::EmptySize);
        }
        Ok(Self { width, height })
    }

    /// Original width.
    /// Used by: primitive evaluation.
    pub fn width(self) -> Length {
        self.width
    }

    /// Original height.
    /// Used by: primitive evaluation.
    pub fn height(self) -> Length {
        self.height
    }
}
