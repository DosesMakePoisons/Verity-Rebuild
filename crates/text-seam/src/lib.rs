//! Read-only text measurements for a resolved Document paragraph.
//! Used by: Door and in-memory text trials.
#![forbid(unsafe_code)]
#![deny(clippy::float_arithmetic)]

use verity_document::{
    Formats,
    story::{Draft, Error as StoryError, Paragraph},
};
/// The project grid used for every coordinate and distance.
/// Used by: text measurement callers.
pub use verity_numbers::length::Length;
use verity_numbers::refusal::Refusal;

/// A failed measurement. The caller retains the original authored values.
/// Used by: text inspectors.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// No positive width remains inside the supplied room.
    NoRoom,
    /// The supplied width is zero or negative.
    InvalidWidth,
    /// Ink bounds were inverted.
    InvertedInk,
    /// Baselines in one frame must advance down the page.
    Order,
    /// The lines belong to independent coordinate spaces.
    DifferentFrames,
    /// Hanging outside the supplied room needs an explicit policy.
    Outside,
    /// The checked grid operation failed.
    Arithmetic(Refusal),
}

/// The direction of logical start for this paragraph.
/// Used by: physical band calculation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    /// Logical start at physical left.
    LeftToRight,
    /// Logical start at physical right.
    RightToLeft,
}

/// A usable interval in a supplied strip, measured from physical left.
/// Used by: horizontal composition.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Band {
    /// Inclusive left edge.
    pub left: Length,
    /// Exclusive right edge.
    pub right: Length,
}

/// One borrowed paragraph and its resolved format on an immutable draft.
/// Used by: text consumers without access to the rest of the document.
#[derive(Debug)]
pub struct Question<'a> {
    paragraph: &'a Paragraph,
    formats: Formats,
}

impl<'a> Question<'a> {
    /// Resolve once against the same draft as the borrowed paragraph.
    /// # Errors
    /// Propagates missing paragraph or invalid effective formatting.
    pub fn new(draft: &'a Draft<'_>, index: usize) -> Result<Self, StoryError> {
        let paragraph = draft
            .paragraphs()
            .get(index)
            .ok_or(StoryError::MissingParagraph)?;
        let formats = draft.resolved(index)?.formats;
        Ok(Self { paragraph, formats })
    }
    /// The authored source with its role and inline references.
    pub fn paragraph(&self) -> &'a Paragraph {
        self.paragraph
    }
    /// Effective values after inheritance and local changes.
    pub fn formats(&self) -> &Formats {
        &self.formats
    }

    /// Calculate the available band for line zero or a continuation line.
    /// The first indent is additive at logical start, including in right-to-left text.
    /// # Errors
    /// Rejects out-of-room hanging indents, exhausted space and overflow.
    pub fn band(&self, width: Length, direction: Direction, line: usize) -> Result<Band, Error> {
        let f = &self.formats;
        let mut start = f.start_indent;
        if line == 0 {
            start = start.plus(f.first_indent).map_err(Error::Arithmetic)?;
        }
        if start < Length::ZERO {
            return Err(Error::Outside);
        }
        if width <= Length::ZERO {
            return Err(Error::InvalidWidth);
        }
        let (left, end) = match direction {
            Direction::LeftToRight => (start, f.end_indent),
            Direction::RightToLeft => (f.end_indent, start),
        };
        let right = width.minus(end).map_err(Error::Arithmetic)?;
        if left >= right {
            return Err(Error::NoRoom);
        }
        Ok(Band { left, right })
    }
}

mod spacing;
pub use spacing::{Boundary, Gap, Ink, Line, Spacing, SpacingError, spacing};

mod breaks;
pub use breaks::{BreakError, Breaks, Reach, Retarget};

mod flow;
pub use flow::{
    Clearance, End, Engine, Failure, Fallback, Flow, Layout, Room, Row, Run, Slot, Stop,
    StripRequest,
};
mod cache;
mod cursor;
pub use cache::{Cache, Checked, CompositionPlan};
