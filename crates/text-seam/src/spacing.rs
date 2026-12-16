//! Authored paragraph contributions and observed vertical distances.
//! Used by: preflight and spacing inspectors.
use super::{Error, Length};
use verity_document::story::{Draft, Error as StoryError};

/// Where the incoming paragraph starts.
/// Used by: callers supplying the frame decision.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Boundary {
    /// Adjacent paragraphs in a continuous column.
    Within,
    /// Ordinary transition to another frame or column.
    Natural,
    /// Keep the incoming paragraph's authored top space at the frame start.
    KeepBefore,
}

/// Authored contributions remain inspectable even when suppressed.
/// Used by: paragraph spacing review.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Spacing {
    /// Previous paragraph's outgoing contribution, absent at story start.
    pub after: Option<Length>,
    /// Current paragraph's incoming contribution.
    pub before: Length,
    /// Additional space after frame policy, excluding line leading.
    pub applied: Length,
}

/// Resolve adjacent authored contributions in a single immutable draft.
/// A story start acts as a natural frame start unless explicitly overridden.
/// # Errors
/// Returns a source error for a missing paragraph, or a checked arithmetic error.
pub fn spacing(
    draft: &Draft<'_>,
    index: usize,
    boundary: Boundary,
) -> Result<Spacing, SpacingError> {
    let before = draft
        .resolved(index)
        .map_err(SpacingError::Source)?
        .formats
        .space_before;
    let after = index
        .checked_sub(1)
        .map(|i| draft.resolved(i).map(|s| s.formats.space_after))
        .transpose()
        .map_err(SpacingError::Source)?;
    let applied = match (boundary, after) {
        (Boundary::Within, Some(out)) => out.plus(before).map_err(SpacingError::Sum)?,
        (Boundary::KeepBefore, _) => before,
        (Boundary::Natural, _) | (Boundary::Within, None) => Length::ZERO,
    };
    Ok(Spacing {
        after,
        before,
        applied,
    })
}

/// The source and arithmetic failure paths remain distinct.
/// Used by: paragraph measurement callers.
#[derive(Debug, PartialEq, Eq)]
pub enum SpacingError {
    /// Document failed to supply the requested style.
    Source(StoryError),
    /// The exact combined space exceeds the grid.
    Sum(verity_numbers::refusal::Refusal),
}

/// Vertical ink extent in the frame's own coordinates.
/// Used by: engines that can supply actual drawn bounds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ink {
    top: Length,
    bottom: Length,
}

impl Ink {
    /// Coordinates increase downwards. A zero-height mark is valid.
    /// # Errors
    /// Refuses a bottom above the top.
    pub fn new(top: Length, bottom: Length) -> Result<Self, Error> {
        if bottom < top {
            return Err(Error::InvertedInk);
        }
        Ok(Self { top, bottom })
    }
}

/// An observed line in a caller-identified coordinate space.
/// Used by: vertical measurements within a single layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Line {
    /// Local frame or column identifier within this layout.
    pub frame: u64,
    /// Downward distance to the baseline from frame origin.
    pub baseline: Length,
    /// Actual ink bounds if known. Blank or unmeasured lines may lack them.
    pub ink: Option<Ink>,
}

/// Two distinct measurements of the distance between lines.
/// Used by: inspectors showing clearance separately from baseline advance.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Gap {
    /// Distance between baselines.
    pub advance: Length,
    /// Signed visible clearance. Negative means overlap. None means unavailable.
    pub clearance: Option<Length>,
}

impl Line {
    /// Compare successive lines from the same layout.
    /// # Errors
    /// Refuses cross-frame comparisons, reversed or equal baselines and overflow.
    pub fn gap(self, next: Self) -> Result<Gap, Error> {
        if self.frame != next.frame {
            return Err(Error::DifferentFrames);
        }
        if self.baseline >= next.baseline {
            return Err(Error::Order);
        }
        let advance = next
            .baseline
            .minus(self.baseline)
            .map_err(Error::Arithmetic)?;
        let clearance = self
            .ink
            .zip(next.ink)
            .map(|(a, b)| b.top.minus(a.bottom))
            .transpose()
            .map_err(Error::Arithmetic)?;
        Ok(Gap { advance, clearance })
    }
}
