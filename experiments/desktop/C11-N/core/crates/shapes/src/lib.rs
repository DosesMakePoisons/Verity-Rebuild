//! Exact geometry in an object's own space. A page point is a separate type.
//! The caller owns the source and identifies the particular object and page.
//! Used by: the shape trials, later placement.

#![forbid(unsafe_code)]
#![deny(clippy::float_arithmetic)]

mod path;
mod point;

pub use path::{Path, Piece};
pub use point::{Local, Page, Point, Size};
use verity_numbers::length::Length;

/// A geometry invariant failed before any evaluation.
/// Used by: size, rectangle and path construction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// Both dimensions must be positive.
    EmptySize,
    /// A corner radius cannot be negative.
    NegativeRadius,
    /// A start point needs at least one piece.
    EmptyPath,
    /// Start, controls and endpoints exceeded the path limit.
    TooManyPoints,
}

/// The original rectangle dimensions and requested corner radius.
/// Used by: `Shape::Rectangle`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rectangle {
    size: Size,
    radius: Length,
}

impl Rectangle {
    /// Keep even an oversized radius so a later resize can reveal it.
    /// # Errors
    /// A negative radius gives a negative radius refusal.
    /// Used by: shape construction.
    pub fn new(size: Size, radius: Length) -> Result<Self, Refusal> {
        if radius < Length::ZERO {
            return Err(Refusal::NegativeRadius);
        }
        Ok(Self { size, radius })
    }

    /// Original dimensions.
    /// Used by: rectangle evaluation.
    pub fn size(self) -> Size {
        self.size
    }

    /// Authored radius, before drawing limits.
    /// Used by: rectangle evaluation.
    pub fn radius(self) -> Length {
        self.radius
    }
}

/// A borrowed description of one local shape. Transforms belong to the caller.
/// Used by: shape evaluation and tests.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Shape<'a> {
    /// A square corner has zero radius.
    Rectangle(Rectangle),
    /// Equal dimensions give a circle.
    Ellipse(Size),
    /// A single open or closed run.
    Path(Path<'a>),
}

mod bounds;
mod compact;
mod exact;
mod interval;
mod transform;
pub use bounds::Bounds;
pub use compact::Packed;
pub use transform::{Chain, Failure, Level, Placement, Step};

mod bend;
mod strip;
pub use strip::{Coverage, Fill, QueryError, Region, Relation, Run, Strip};
mod grids;
pub use grids::{Coordinates, GridLevel, GridPlacement, place_across};
mod obstacle;
pub use obstacle::{Obstacle, WrapError};
