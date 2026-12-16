//! A path borrows the ordered pieces. Closure is independent of matching endpoints.
//! Used by: Shape.

use super::{Point, Refusal};

/// A piece begins where the previous one ended, or at the path start.
/// Used by: Path.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Piece {
    /// A line to its endpoint.
    Line(Point),
    /// One control followed by the endpoint.
    Quadratic(Point, Point),
    /// Two controls in order followed by the endpoint.
    Cubic(Point, Point, Point),
}

impl Piece {
    /// Count each authored point once, including coincident controls.
    /// Used by: `Path::new`.
    pub(crate) fn points(self) -> usize {
        match self {
            Self::Line(_) => 1,
            Self::Quadratic(..) => 2,
            Self::Cubic(..) => 3,
        }
    }
}

/// One run. An implicit closing line adds no authored point.
/// No winding, simplicity or fill rule is inferred.
/// Used by: `Shape::Path`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Path<'a> {
    start: Point,
    pieces: &'a [Piece],
    closed: bool,
}

impl<'a> Path<'a> {
    /// Document draft Obj 7 counts the start, each control and each end.
    /// Used by: `Path::new`.
    pub const MAX_POINTS: usize = 65_536;

    /// Validate the borrowed run without altering it.
    /// # Errors
    /// Refuse an empty path or a run beyond the total point limit.
    /// Used by: shape construction.
    pub fn new(start: Point, pieces: &'a [Piece], closed: bool) -> Result<Self, Refusal> {
        if pieces.is_empty() {
            return Err(Refusal::EmptyPath);
        }
        if pieces.len() >= Self::MAX_POINTS {
            return Err(Refusal::TooManyPoints);
        }
        let mut left = Self::MAX_POINTS.strict_sub(1);
        for piece in pieces {
            left = left
                .checked_sub(piece.points())
                .ok_or(Refusal::TooManyPoints)?;
        }
        Ok(Self {
            start,
            pieces,
            closed,
        })
    }

    /// First local point.
    /// Used by: path evaluation.
    pub fn start(self) -> Point {
        self.start
    }

    /// Every piece as supplied, without a synthetic return to the start.
    /// Used by: path evaluation.
    pub fn pieces(self) -> &'a [Piece] {
        self.pieces
    }

    /// Whether the last point connects back to the first.
    /// Used by: path evaluation.
    pub fn is_closed(self) -> bool {
        self.closed
    }
}
