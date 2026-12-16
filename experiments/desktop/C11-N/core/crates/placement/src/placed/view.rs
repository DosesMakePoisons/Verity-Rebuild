//! Borrowed text, logical movement and selection geometry on a single checked answer.
//! Used by: page views, editing previews and offscreen readers.
use super::{Caret, Error, Identity, Length, Placed, Position, Row, lookup};
use verity_text_seam::End;

/// The measured line and its exact authored slice. No generated hyphen in the slice.
/// Used by: hosts displaying logical lines.
#[derive(Debug)]
pub struct LineView<'a> {
    /// Original UTF-8 bytes without a second copy.
    pub text: &'a str,
    /// Stops, ending, alignment and local placement.
    pub row: &'a Row,
    /// First legal stop in page space.
    pub first: Caret,
    /// Last legal stop in page space.
    pub last: Caret,
}

/// Navigation in flow order. Vertical moves use a caller-retained page x.
/// Used by: keyboard callers.
#[derive(Debug, Copy, Clone)]
pub enum Move {
    /// Previous stop including the other side of a wrap.
    Previous,
    /// Following stop including the other side of a wrap.
    Next,
    /// First stop on this line.
    Home,
    /// Last stop on this line.
    End,
    /// Previous line at preferred page x.
    Up(Length),
    /// Following line at preferred page x.
    Down(Length),
}

/// A selected segment on one baseline, in source order.
/// Used by: selection painting and inspection.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct Highlight {
    /// Inclusive selection boundary.
    pub from: Caret,
    /// Exclusive selection boundary.
    pub to: Caret,
    /// The selection continues through the paragraph separator.
    pub separator: bool,
}

impl Placed<'_> {
    /// Read one global line with both page endpoints.
    /// # Errors
    /// Rejects unknown lines and unavailable source boundaries.
    pub fn line(&self, index: usize) -> Result<LineView<'_>, Error> {
        let row = self.rows.get(index).ok_or(Error::Missing)?;
        let first = self.project(row, index, row.run.stops.first().ok_or(Error::Missing)?)?;
        let last = self.project(row, index, row.run.stops.last().ok_or(Error::Missing)?)?;
        let text = self
            .draft
            .paragraphs()
            .get(row.start.0)
            .and_then(|p| p.text().get(first.source.1..last.source.1))
            .ok_or(Error::Missing)?;
        Ok(LineView {
            text,
            row,
            first,
            last,
        })
    }

    /// Visit only this page's lines in flow order, including repeated frames.
    pub fn page_lines(&self, page: Identity) -> impl Iterator<Item = Result<LineView<'_>, Error>> {
        self.page(page)
            .flat_map(move |(i, _)| self.bounds(i).map(move |index| self.line(index)))
    }

    /// Navigate from an exact occurrence. None indicates the visible flow edge.
    /// # Errors
    /// Rejects a source stop or page projection inconsistent with this layout.
    pub fn navigate(&self, at: Caret, movement: Move) -> Result<Option<Caret>, Error> {
        let line = self.line(at.line)?;
        let row = line.row;
        let index = row
            .run
            .stops
            .binary_search_by_key(&at.source.1, |s| s.byte)
            .map_err(|_| Error::Missing)?;
        let stop = row.run.stops.get(index).ok_or(Error::Missing)?;
        if self.project(row, at.line, stop)? != at {
            return Err(Error::Missing);
        }
        match movement {
            Move::Home => Ok(Some(line.first)),
            Move::End => Ok(Some(line.last)),
            Move::Up(x) => at
                .line
                .checked_sub(1)
                .map(|i| self.nearest(i, x))
                .transpose(),
            Move::Down(x) => self
                .following(at.line)
                .map(|i| self.nearest(i, x))
                .transpose(),
            Move::Previous | Move::Next => self.step(at, index, movement),
        }
    }

    fn following(&self, line: usize) -> Option<usize> {
        line.checked_add(1).filter(|&i| self.rows.get(i).is_some())
    }

    fn step(&self, at: Caret, index: usize, movement: Move) -> Result<Option<Caret>, Error> {
        let row = self.rows.get(at.line).ok_or(Error::Missing)?;
        let stops = &row.run.stops;
        let back = matches!(movement, Move::Previous);
        let adjacent = if back {
            index.checked_sub(1)
        } else {
            index.checked_add(1)
        };
        if let Some(stop) = adjacent.and_then(|i| stops.get(i)) {
            return self.project(row, at.line, stop).map(Some);
        }
        if back {
            at.line
                .checked_sub(1)
                .map(|i| self.line(i).map(|l| l.last))
                .transpose()
        } else {
            self.following(at.line)
                .map(|i| self.line(i).map(|l| l.first))
                .transpose()
        }
    }

    /// Normalize a drag between two visible stops. A collapsed span has no highlight.
    /// # Errors
    /// Both ends must be present, even for a collapsed span. No snapping into clusters.
    pub fn highlights(&self, a: Position, b: Position) -> Result<Vec<Highlight>, Error> {
        let (start, end) = (a.min(b), a.max(b));
        let left = self.carets(start)?.last().ok_or(Error::Missing)?.line;
        let last = *self.carets(end)?.first().ok_or(Error::Missing)?;
        if start == end {
            return Ok(Vec::new());
        }
        let right = if end.1 == 0 {
            last.line.checked_sub(1).ok_or(Error::Missing)?
        } else {
            last.line
        };
        (left..=right)
            .map(|i| {
                let l = self.line(i)?;
                let from = self.boundary(&l, start.max(l.first.source))?;
                let to = self.boundary(&l, end.min(l.last.source))?;
                let separator = l.row.run.end == End::Paragraph && end.0 != l.last.source.0;
                Ok(Highlight {
                    from,
                    to,
                    separator,
                })
            })
            .collect()
    }
    fn boundary(&self, l: &LineView<'_>, p: Position) -> Result<Caret, Error> {
        self.project(l.row, l.first.line, lookup(l.row, p).ok_or(Error::Missing)?)
    }
}

impl Placed<'_> {
    /// Baseline distance to the preceding line within the same frame.
    /// A frame start has no such distance. Ink bounds are independent.
    /// # Errors
    /// Rejects unknown lines or an unrepresentable distance.
    pub fn baseline_gap(&self, index: usize) -> Result<Option<Length>, Error> {
        let here = self.rows.get(index).ok_or(Error::Missing)?;
        let prev = index.checked_sub(1).and_then(|i| self.rows.get(i));
        prev.filter(|r| r.slot.room == here.slot.room)
            .map(|r| {
                here.slot
                    .baseline
                    .minus(r.slot.baseline)
                    .map_err(|_| Error::Range)
            })
            .transpose()
    }
}
