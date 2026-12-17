//! Page projections of a checked flow. No second copy of stops or text.
//! Used by: native reads and selection.
use super::{Error, Frame, Identity, Length, NonZeroU64, Page, Plan, Point};
use verity_document::story::Position;
use verity_text_seam::{Layout, Row, Stop};

/// One legal caret occurrence. A soft break can have two occurrences.
/// Used by: page inspection and keyboard navigation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Caret {
    /// Authored byte position.
    pub source: Position,
    /// Occurrence key.
    pub frame: NonZeroU64,
    /// Ordinary page.
    pub page: Identity,
    /// Line in reading order.
    pub line: usize,
    /// Page-space baseline point.
    pub point: Point<Page>,
}

/// Immutable in-memory layout. The plan and source stay borrowed for its lifetime.
/// Used by: frame, page and source queries.
#[derive(Debug)]
pub struct Placed<'a> {
    draft: &'a verity_document::story::Draft<'a>,
    plan: &'a Plan<'a>,
    rows: std::sync::Arc<[Row]>,
    remainder: Option<Position>,
    engine: (&'static str, u32),
}

impl<'a> Placed<'a> {
    pub(super) fn collect(
        plan: &'a Plan<'a>,
        draft: &'a verity_document::story::Draft<'a>,
        answer: Layout<'_>,
    ) -> Result<Self, Error> {
        if let Some(i) = answer.rows.iter().position(|row| row.run.overrun.is_some()) {
            return Err(Error::Overrun(i));
        }
        Ok(Self {
            draft,
            plan,
            rows: answer.rows.into(),
            remainder: answer.remainder,
            engine: answer.engine,
        })
    }
    /// The exact engine name and rules number used for this answer.
    pub fn engine(&self) -> (&'static str, u32) {
        self.engine
    }
    /// All lines in reading order.
    pub fn rows(&self) -> &[Row] {
        &self.rows
    }
    /// First unplaced paragraph and byte, including a possible empty paragraph.
    pub fn remainder(&self) -> Option<Position> {
        self.remainder
    }
    /// Borrow the rows of one frame using ordered room boundaries.
    /// # Errors
    /// Distinguishes an unknown room from an empty frame.
    pub fn frame(&self, index: usize) -> Result<&[Row], Error> {
        self.plan.frames.get(index).ok_or(Error::Missing)?;
        self.rows.get(self.bounds(index)).ok_or(Error::Missing)
    }

    fn bounds(&self, index: usize) -> std::ops::Range<usize> {
        let a = self.rows.partition_point(|r| r.slot.room < index);
        let b = self.rows.partition_point(|r| r.slot.room <= index);
        a..b
    }
    /// All frames placed on one page in flow order, including unused ones.
    pub fn page(&self, page: Identity) -> impl Iterator<Item = (usize, &Frame<'a>)> {
        self.plan
            .frames
            .iter()
            .enumerate()
            .filter(move |(_, f)| f.page == page)
    }

    /// Return every visible occurrence of the exact byte stop, including both
    /// sides of a soft wrap. No interpolation into unsupported clusters.
    /// # Errors
    /// Refuses a coordinate outside the page grid.
    pub fn carets(&self, source: Position) -> Result<Vec<Caret>, Error> {
        let end = self.rows.partition_point(|row| row.start <= source);
        let start = end.saturating_sub(2);
        let candidates = self.rows.get(start..end).ok_or(Error::Missing)?;
        candidates
            .iter()
            .zip(start..)
            .filter_map(|(row, i)| lookup(row, source).map(|stop| self.project(row, i, stop)))
            .collect()
    }

    /// Find the nearest horizontal stop on a given line. Ties prefer reading order.
    /// # Errors
    /// Refuses a missing line or unrepresentable coordinate.
    pub fn nearest(&self, line: usize, x: Length) -> Result<Caret, Error> {
        let row = self.rows.get(line).ok_or(Error::Missing)?;
        let frame = self.plan.frames.get(row.slot.room).ok_or(Error::Missing)?;
        let left = frame
            .origin
            .x
            .plus(row.slot.band.left)
            .and_then(|x| x.plus(row.offset.result()))
            .map_err(|_| Error::Range)?;
        let relative = x.count().checked_sub(left.count()).ok_or(Error::Range)?;
        let stop = row
            .run
            .stops
            .iter()
            .min_by_key(|s| s.advance.result().count().abs_diff(relative))
            .ok_or(Error::Missing)?;
        self.project(row, line, stop)
    }

    fn project(&self, row: &Row, line: usize, stop: &Stop) -> Result<Caret, Error> {
        let f = self.plan.frames.get(row.slot.room).ok_or(Error::Missing)?;
        let x = row
            .slot
            .band
            .left
            .plus(row.offset.result())
            .and_then(|x| x.plus(stop.advance.result()))
            .map_err(|_| Error::Range)?;
        let point = f
            .origin
            .shifted(x, row.slot.baseline)
            .map_err(|_| Error::Range)?;
        Ok(Caret {
            source: Position(row.start.0, stop.byte),
            frame: f.key,
            page: f.page,
            line,
            point,
        })
    }
}

fn lookup(row: &Row, source: Position) -> Option<&Stop> {
    if row.start.0 != source.0 {
        return None;
    }
    let i = row
        .run
        .stops
        .binary_search_by_key(&source.1, |s| s.byte)
        .ok()?;
    row.run.stops.get(i)
}

/// One containing frame and the closest insertion stop if it has any rows.
/// Used by: callers presenting overlapping choices without selecting a winner.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Candidate {
    /// Frame occurrence including an otherwise empty frame.
    pub frame: NonZeroU64,
    /// Nearest baseline then nearest horizontal stop, independent of ink.
    pub caret: Option<Caret>,
}

impl Placed<'_> {
    /// Return containing frames in reading order. Right and bottom edges are exclusive.
    /// Empty columns remain candidates. This is a proximity query, not an ink test.
    /// # Errors
    /// Rejects coordinate arithmetic failures.
    pub fn candidates(&self, page: Identity, at: Point<Page>) -> Result<Vec<Candidate>, Error> {
        pick(self, page, at, Self::closest)
    }

    /// Prefer the line whose checked strip contains the point. In spacing gaps
    /// use the nearest baseline. Preserve every frame, including empty ones.
    /// # Errors
    /// Rejects coordinate arithmetic failures.
    pub fn strip_candidates(
        &self,
        page: Identity,
        at: Point<Page>,
    ) -> Result<Vec<Candidate>, Error> {
        pick(self, page, at, Self::in_strip)
    }

    fn in_strip(
        &self,
        index: usize,
        frame: &Frame<'_>,
        at: Point<Page>,
    ) -> Result<Option<Caret>, Error> {
        let y = at.y.minus(frame.origin.y).map_err(|_| Error::Range)?;
        let range = self.bounds(index);
        let start = range.start;
        let rows = self.rows.get(range).ok_or(Error::Missing)?;
        let i = rows.partition_point(|row| row.slot.baseline <= y);
        if rows.get(i).is_some_and(|row| row.slot.top <= y) {
            return self
                .nearest(start.checked_add(i).ok_or(Error::Range)?, at.x)
                .map(Some);
        }
        self.closest(index, frame, at)
    }

    fn closest(
        &self,
        index: usize,
        frame: &Frame<'_>,
        at: Point<Page>,
    ) -> Result<Option<Caret>, Error> {
        let y = at.y.minus(frame.origin.y).map_err(|_| Error::Range)?;
        let bounds = self.bounds(index);
        let start = bounds.start;
        let rows = self.rows.get(bounds).ok_or(Error::Missing)?;
        let stop = |i| self.nearest(start.checked_add(i).ok_or(Error::Range)?, at.x);
        let split = match rows.binary_search_by_key(&y, |r| r.slot.baseline) {
            Ok(i) => return stop(i).map(Some),
            Err(i) => i,
        };
        let next = rows.get(split).map(|r| (split, r));
        let prev = split
            .checked_sub(1)
            .and_then(|i| rows.get(i).map(|r| (i, r)));
        let choice = prev
            .into_iter()
            .chain(next)
            .min_by_key(|(_, row)| row.slot.baseline.count().abs_diff(y.count()));
        choice.map(|(i, _)| stop(i)).transpose()
    }
}

fn contains(frame: &Frame<'_>, at: Point<Page>) -> Result<bool, Error> {
    let end = frame
        .origin
        .shifted(frame.size.width(), frame.size.height())
        .map_err(|_| Error::Range)?;
    Ok((frame.origin.x..end.x).contains(&at.x) && (frame.origin.y..end.y).contains(&at.y))
}

fn pick<'a>(
    placed: &Placed<'a>,
    page: Identity,
    at: Point<Page>,
    choose: impl Fn(&Placed<'a>, usize, &Frame<'_>, Point<Page>) -> Result<Option<Caret>, Error>,
) -> Result<Vec<Candidate>, Error> {
    let mut result = Vec::new();
    for (index, frame) in placed.page(page) {
        if !contains(frame, at)? {
            continue;
        }
        result.push(Candidate {
            frame: frame.key,
            caret: choose(placed, index, frame, at)?,
        });
    }
    Ok(result)
}

mod view;
pub use view::{Highlight, LineView, Move};
impl Plan<'_> {
    /// Bind checked composition to this exact plan and requested draft.
    /// # Errors
    /// Rejects invalid flow and overwide groups.
    pub fn place_cached<'a, 'doc>(
        &'a self,
        draft: &'a verity_document::story::Draft<'doc>,
        engine: &impl verity_text_seam::Engine,
        cache: &super::Cache<'doc>,
    ) -> Result<Placed<'a>, Error> {
        let answer = cache
            .compose(
                draft,
                verity_text_seam::CompositionPlan {
                    rooms: &self.rooms,
                    direction: self.direction,
                    dedicated: self.dedicated_first,
                    clearance: self,
                },
                engine,
            )
            .map_err(Error::Flow)?;
        if let Some(i) = answer.rows.iter().position(|row| row.run.overrun.is_some()) {
            return Err(Error::Overrun(i));
        }
        Ok(Placed {
            draft,
            plan: self,
            rows: answer.rows,
            remainder: answer.remainder,
            engine: answer.engine,
        })
    }
}
