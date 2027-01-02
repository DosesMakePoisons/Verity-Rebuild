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
    pub(crate) dedicated_first: bool,
    pub(crate) direction: Direction,
    pub(crate) clearance: Option<&'a dyn Clearance>,
}

/// A failure to compose or check an answer.
/// Used by: engines and callers handling partial support.
#[derive(Debug, PartialEq, Eq)]
pub enum Failure {
    /// An invalid dimension or too many rooms.
    Rooms,
    /// The provider could not certify the complete strip.
    Clearance,
    /// The bounded search for a clear strip was exhausted.
    SearchLimit,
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
/// Used by: caret inspection. Add the band's left edge and row offset to obtain the physical position.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stop {
    /// UTF-8 byte offset in this paragraph.
    pub byte: usize,
    /// Relative to the band's left edge, including rounding evidence.
    pub advance: Rounded<Length>,
}

/// Why a line was not set the way its paragraph asks for, under a published name.
/// Used by: engines, and hosts that tell the author.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fallback {
    /// The search for the paragraph's breaks went past a limit.
    OutOfBudget,
    /// No set of breaks kept every line of the paragraph within its limits.
    NoLegalAnswer,
    /// The paragraph could not be planned, so this line was filled on its own.
    NoPlan,
    /// The planned line ran past its edge, so this line was filled on its own.
    PlanRanOver,
}

impl Fallback {
    /// The published name. The first two are the breaker's own names for the same causes.
    /// Used by: the desktop host's checks.
    pub fn name(self) -> &'static str {
        match self {
            Self::OutOfBudget => "fell_back_out_of_budget",
            Self::NoLegalAnswer => "fell_back_no_legal_answer",
            Self::NoPlan => "filled_without_a_plan",
            Self::PlanRanOver => "filled_after_plan_ran_over",
        }
    }

    /// One sentence for the author.
    /// Used by: the desktop host's margin mark.
    pub fn sentence(self) -> &'static str {
        match self {
            Self::OutOfBudget => {
                "This paragraph was too long to search in full, so its lines were set one at a time."
            }
            Self::NoLegalAnswer => {
                "No way of breaking this paragraph kept every line within its limits, so it was set as near to them as it could be."
            }
            Self::NoPlan => {
                "The line breaker could not plan this paragraph, so this line was filled as far as it would go."
            }
            Self::PlanRanOver => {
                "The planned line ran past the edge, so this line was filled as far as it would go."
            }
        }
    }
}

/// Source coverage for a line in the provisional horizontal model.
/// Used by: placement consumers and answer checks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Run {
    /// Includes the start and end boundaries. Empty text has one stop.
    pub stops: Vec<Stop>,
    /// Reason for breaking.
    pub end: End,
    /// Positive excess of the last advance over the band when a single group cannot fit.
    pub overrun: Option<Length>,
    /// Why the line was set another way than its paragraph asks for, or none when it was not.
    pub fallback: Option<Fallback>,
}

/// One placement, separate from authored paragraph data.
/// Used by: downstream placement and proof cases.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Slot {
    /// Top of the checked strip in room coordinates.
    pub top: Length,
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
    /// The validated voluntary frame advance for this occurrence, if any.
    pub(crate) advance: Option<(Position, usize)>,
    /// Cumulative blocked strips at this placement, including earlier rooms.
    pub(crate) skipped: u32,
    /// Authored paragraph index and first byte.
    pub start: Position,
    /// Derived position.
    pub slot: Slot,
    /// Start offset from the physical band left. Centering rounds down once.
    pub offset: Rounded<Length>,
    /// Source boundaries and measured advances.
    pub run: std::sync::Arc<Run>,
}

/// Engine-specific decisions stay behind this interface.
/// Used by: stand-in and alternate line breakers.
pub trait Engine {
    /// Opt in only with a stable token unique to immutable font and engine inputs.
    fn cache_token(&self) -> Option<std::sync::Arc<()>> {
        None
    }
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
            dedicated_first: false,
            direction,
            clearance: None,
        })
    }
    /// Resolve every strip through one deterministic source for both layout and replay.
    #[must_use]
    pub fn with_clearance(mut self, clearance: &'a dyn Clearance) -> Self {
        self.clearance = Some(clearance);
        self
    }
    /// Reserve the first room exclusively for paragraph zero in this prototype.
    #[must_use]
    pub fn dedicated_first(mut self, enabled: bool) -> Self {
        self.dedicated_first = enabled;
        self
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

/// A whole line strip in room-local coordinates.
/// Used by: clearance providers preparing page-space queries.
#[derive(Debug, Clone, Copy)]
pub struct StripRequest {
    /// Ordered room index.
    pub room: usize,
    /// Distance from the top to the start of the strip.
    pub top: Length,
    /// Baseline at the end of the strip.
    pub bottom: Length,
    /// Unindented room width.
    pub width: Length,
    /// Logical start used to break ties.
    pub direction: Direction,
}

/// A deterministic geometry source for one layout and its replay.
/// Used by: placement without a dependency on any shape representation.
pub trait Clearance: std::fmt::Debug {
    /// Consecutive frames can share a page. Standalone rooms are separate pages.
    fn same_page(&self, _a: usize, _b: usize) -> bool {
        false
    }
    /// True only if every strip is the full room width, independent of its origin.
    fn unobstructed(&self) -> bool {
        false
    }
    /// Reuse is safe only while the entire geometry is unchanged.
    fn geometry_token(&self) -> Option<std::sync::Arc<()>> {
        None
    }
    /// Return a clear horizontal interval before indentation, or none to skip this strip.
    /// # Errors
    /// Refuse uncertified geometry rather than assuming a clear line.
    fn clear(&self, request: StripRequest) -> Result<Option<Band>, Failure>;
}
