//! Ordered upright rooms and the source spans returned by a line breaker.
//! Used by: provisional paragraph composition and answer verification.
use crate::{Band, Direction, Length, Question};
use verity_document::story::{Draft, Position};
use verity_numbers::rounding::Rounded;

/// A rectangular column in its own coordinates. The first baseline is one leading down.
/// Used by: trial placement callers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Room {
    /// Available width, before logical indents.
    pub width: Length,
    /// Inclusive bottom measured from zero.
    pub height: Length,
}

/// A single checked in-memory source, ordered columns and logical direction.
/// Used by: native readers and synthetic composition.
#[derive(Debug)]
pub struct Flow<'a> {
    pub(crate) draft: &'a Draft<'a>,
    pub(crate) rooms: &'a [Room],
    pub(crate) direction: Direction,
}

/// A failure to compose or check an answer.
/// Used by: engines and callers handling partial support.
#[derive(Debug, PartialEq, Eq)]
pub enum Failure {
    /// An invalid dimension or too many rooms.
    Rooms,
    /// Document cannot resolve this paragraph.
    Source(verity_document::story::Error),
    /// No usable band under the current indent policy.
    Band(crate::Error),
    /// Numeric refusal from the common grid.
    Number(verity_numbers::refusal::Refusal),
    /// Unsupported feature, before returning any partial work.
    Unsupported(&'static str),
    /// An invalid range, caret, baseline, room, break or remainder.
    Invalid(&'static str),
}

impl From<verity_numbers::refusal::Refusal> for Failure {
    fn from(value: verity_numbers::refusal::Refusal) -> Self {
        Self::Number(value)
    }
}

/// A line ending and the reason for it.
/// Used by: line inspection and reflow comparison.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum End {
    /// Includes the final byte, or the empty paragraph.
    Paragraph,
    /// Consumes a trailing run of ordinary spaces.
    Space,
    /// Emergency boundary inside a word.
    Cut,
    /// A synthetic hyphen contributes to the last stop without consuming a source byte.
    Hyphen,
}

/// A legal source boundary and the accumulated advance rounded once.
/// Used by: caret inspection. Add the band's left edge to obtain the physical position.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stop {
    /// UTF-8 byte offset in this paragraph.
    pub byte: usize,
    /// Relative to the band's left edge, including rounding evidence.
    pub advance: Rounded<Length>,
}

/// Source coverage for a start-aligned line in the provisional horizontal model.
/// Used by: placement consumers and answer checks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Run {
    /// Includes the start and end boundaries. Empty text has one stop.
    pub stops: Vec<Stop>,
    /// Reason for breaking.
    pub end: End,
    /// Positive excess of the last advance over the band when a single group cannot fit.
    pub overrun: Option<Length>,
}

/// One placement, separate from authored paragraph data.
/// Used by: downstream placement and proof cases.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Slot {
    /// Index of this occurrence in the supplied room list.
    pub room: usize,
    /// Baseline from the top of the room.
    pub baseline: Length,
    /// Physical limits inside the room.
    pub band: Band,
}

/// Ordered source and placement data for an engine answer.
/// Used by: the checked layout result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    /// Authored paragraph index and first byte.
    pub start: Position,
    /// Derived position.
    pub slot: Slot,
    /// Source boundaries and measured advances.
    pub run: Run,
}

/// Engine-specific decisions stay behind this interface.
/// Used by: stand-in and alternate line breakers.
pub trait Engine {
    /// Fixed name and rules version.
    fn identity(&self) -> (&'static str, u32);
    /// Validate the entire paragraph, including content beyond the available rooms.
    /// # Errors
    /// Identify unsupported source or direction explicitly.
    fn supports(&self, source: &Question<'_>, direction: Direction) -> Result<(), Failure>;
    /// Compose one line after supports succeeds. The caller supplies the previous end byte and positive available width.
    /// # Errors
    /// Return a typed refusal for unsupported content or arithmetic failures.
    fn line(&self, source: &Question<'_>, start: usize, width: Length) -> Result<Run, Failure>;
}

/// A result borrowing the exact request. No durable line identities are created.
/// Used by: native and headless consumers.
#[derive(Debug)]
pub struct Layout<'a> {
    /// The question that produced this answer.
    pub source: &'a Flow<'a>,
    /// Engine name and version.
    pub engine: (&'static str, u32),
    /// Lines in reading order.
    pub rows: Vec<Row>,
    /// First unplaced paragraph and byte, or none if everything fit.
    pub remainder: Option<Position>,
}

impl<'a> Flow<'a> {
    /// Borrow one draft and up to 65,536 rooms. Zero rooms means all text is left over.
    /// # Errors
    /// Dimensions must be positive and the room count bounded.
    pub fn new(
        draft: &'a Draft<'a>,
        rooms: &'a [Room],
        direction: Direction,
    ) -> Result<Self, Failure> {
        if rooms.len() > 65_536
            || rooms
                .iter()
                .any(|r| r.width <= Length::ZERO || r.height <= Length::ZERO)
        {
            return Err(Failure::Rooms);
        }
        Ok(Self {
            draft,
            rooms,
            direction,
        })
    }
    /// Ordered columns used to interpret the local positions.
    pub fn rooms(&self) -> &[Room] {
        self.rooms
    }
    /// Resolve a paragraph of the same revision as the answer.
    /// # Errors
    /// Refuses unknown positions and invalid effective styles.
    pub fn question(&self, index: usize) -> Result<Question<'a>, Failure> {
        Question::new(self.draft, index).map_err(Failure::Source)
    }
}
