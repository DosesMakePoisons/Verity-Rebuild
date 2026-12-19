//! In-memory page placement for upright columns and projected outlines.
//! Used by: Door and offscreen composition tests.
#![forbid(unsafe_code)]
use std::{collections::BTreeSet, fmt, num::NonZeroU64};
use verity_document::{Identity, story::Draft};
/// Geometry in page units, reused without a second coordinate system.
/// Used by: native frame builders.
pub use verity_shapes::{Obstacle, Page, Point, Size};
use verity_shapes::{Run, Strip};
use verity_text_seam::{
    Band, Clearance, Direction, Engine, Failure, Flow, Length, Room, StripRequest,
};

/// A host-supplied occurrence in reading order. Its key is local to this plan.
/// Used by: page placement callers.
#[derive(Clone, Copy)]
pub struct Frame<'a> {
    /// Stable within this plan, including repeated pages.
    pub key: NonZeroU64,
    /// Ordinary page in the selected docket.
    pub page: Identity,
    /// Physical top left on that page.
    pub origin: Point<Page>,
    /// Positive unindented dimensions.
    pub size: Size,
    /// Projected exclusions in this page's coordinates.
    pub obstacles: &'a [Obstacle],
}

/// Refusals never return an incomplete placement as a verified one.
/// Used by: Door callers reviewing a layout.
#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    /// Occurrence keys must be unique.
    Duplicate(NonZeroU64),
    /// Invalid column count, gutter or exhausted width.
    Columns,
    /// Page geometry exceeds the exact grid.
    Range,
    /// Text or geometry refused.
    Flow(Failure),
    /// A measured group extends beyond its permitted band.
    Overrun(usize),
    /// Unknown occurrence or line.
    Missing,
}

/// A checked set of occurrences, in caller-supplied reading order.
/// Used by: repeated composition against current and proposed drafts.
pub struct Plan<'a> {
    frames: Vec<Frame<'a>>,
    rooms: Vec<Room>,
    direction: Direction,
}

impl fmt::Debug for Plan<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Plan")
            .field("rooms", &self.rooms.len())
            .finish_non_exhaustive()
    }
}

impl<'a> Plan<'a> {
    /// Validate page arithmetic, unique keys and room limits before composing.
    /// Door checks docket membership against the selected capture.
    /// # Errors
    /// No out-of-range frame or duplicate is silently discarded.
    pub fn new(frames: Vec<Frame<'a>>, direction: Direction) -> Result<Self, Error> {
        if frames.len() > 65_536 {
            return Err(Error::Flow(Failure::Rooms));
        }
        let mut seen = BTreeSet::new();
        let rooms = frames
            .iter()
            .map(|f| checked(f, &mut seen))
            .collect::<Result<_, _>>()?;
        Ok(Self {
            frames,
            rooms,
            direction,
        })
    }

    /// Ordered occurrences including empty frames.
    pub fn frames(&self) -> &[Frame<'a>] {
        &self.frames
    }

    /// Compose and verify page positions.
    /// # Errors
    /// Refuses geometry, engine and coverage failures and overwide groups.
    pub fn place<'b>(
        &'b self,
        draft: &Draft<'b>,
        engine: &impl Engine,
    ) -> Result<Placed<'b>, Error> {
        let flow = Flow::new(draft, &self.rooms, self.direction)
            .map_err(Error::Flow)?
            .with_clearance(self);
        let answer = flow.compose(engine).map_err(Error::Flow)?;
        // Flow::compose already validates each run and alignment; skip redundant full-story
        // clearance self-replay in release builds (CF-06).
        #[cfg(debug_assertions)]
        flow.check(&answer.rows, answer.remainder)
            .map_err(Error::Flow)?;
        Placed::collect(self, draft, answer)
    }

    /// Incrementally compose against a previous `Placed` layout on the same `Plan`, reusing
    /// unchanged prefix rows and halting at exact early-cutoff (CF-06).
    /// # Errors
    /// Refuses geometry, engine and coverage failures and overwide groups.
    pub fn place_incremental<'b>(
        &'b self,
        draft: &Draft<'b>,
        engine: &impl Engine,
        prev: &Placed<'b>,
    ) -> Result<Placed<'b>, Error> {
        if prev.plan_ptr() != std::ptr::from_ref(self) {
            return self.place(draft, engine);
        }
        let flow = Flow::new(draft, &self.rooms, self.direction)
            .map_err(Error::Flow)?
            .with_clearance(self);
        let answer = flow
            .compose_incremental(
                engine,
                prev.draft(),
                prev.rows(),
                prev.remainder(),
                prev.engine(),
            )
            .map_err(Error::Flow)?;
        #[cfg(debug_assertions)]
        flow.check(&answer.rows, answer.remainder)
            .map_err(Error::Flow)?;
        Placed::collect(self, draft, answer)
    }

    /// Compose and explicitly run the full structural self-replay audit (`Flow::check`).
    /// # Errors
    /// Refuses geometry, engine and coverage failures and overwide groups.
    pub fn place_verified<'b>(
        &'b self,
        draft: &Draft<'b>,
        engine: &impl Engine,
    ) -> Result<Placed<'b>, Error> {
        let flow = Flow::new(draft, &self.rooms, self.direction)
            .map_err(Error::Flow)?
            .with_clearance(self);
        let answer = flow.compose(engine).map_err(Error::Flow)?;
        flow.check(&answer.rows, answer.remainder)
            .map_err(Error::Flow)?;
        Placed::collect(self, draft, answer)
    }
}

fn checked(f: &Frame<'_>, seen: &mut BTreeSet<NonZeroU64>) -> Result<Room, Error> {
    if !seen.insert(f.key) {
        return Err(Error::Duplicate(f.key));
    }
    let room = Room {
        width: f.size.width(),
        height: f.size.height(),
    };
    f.origin
        .shifted(room.width, room.height)
        .map_err(|_| Error::Range)?;
    Ok(room)
}

impl Clearance for Plan<'_> {
    fn clear(&self, r: StripRequest) -> Result<Option<Band>, Failure> {
        let f = self.frames.get(r.room).ok_or(Failure::Rooms)?;
        let x = f.origin.x;
        let y = f.origin.y;
        let strip = Strip {
            width: Run {
                left: x,
                right: x.plus(r.width)?,
            },
            height: Run {
                left: y.plus(r.top)?,
                right: y.plus(r.bottom)?,
            },
        };
        let coverage = strip.around(f.obstacles).map_err(|_| Failure::Clearance)?;
        let Some(best) = widest(&coverage.runs, r.direction)? else {
            return Ok(None);
        };
        Ok(Some(Band {
            left: best.left.minus(x)?,
            right: best.right.minus(x)?,
        }))
    }
}

fn widest(runs: &[Run], direction: Direction) -> Result<Option<Run>, Failure> {
    let mut result = None;
    let mut width = Length::ZERO;
    for &run in runs {
        let w = run.right.minus(run.left)?;
        if w > width || (w == width && direction == Direction::RightToLeft) {
            result = Some(run);
            width = w;
        }
    }
    Ok(result)
}

mod placed;
pub use placed::{Candidate, Caret, Highlight, LineView, Move, Placed};
mod columns;
