//! Each cut is measured from the original straight span. Adjacent segments
//! share a single rounded endpoint even if the grid does not divide evenly.
//! Used by: edge previews and final checks after a resize or linked movement.
use super::super::geometry::SCALE;
use super::{Division, Field, Picture, ResultOf, Segment, Side, Vertex};
use verity_numbers::{length::Length, ratio::Ratio, unrounded::UnroundedLength};

const RANGE: &str = "This vertex is outside the grid. Use a smaller move.";
const SMALL: &str = "The cuts need more room. Use fewer cuts or a longer straight edge.";

#[derive(Clone, Copy)]
pub(super) struct Frame {
    side: Side,
    corner: Length,
    width: Length,
    height: Length,
}

impl Side {
    fn across(self) -> bool {
        matches!(self, Self::Top | Self::Bottom)
    }

    fn along(self, point: Vertex) -> Length {
        if self.across() {
            point.x.result()
        } else {
            point.y.result()
        }
    }

    fn ordered(self, start: Vertex, end: Vertex) -> ResultOf<()> {
        if self.along(start) >= self.along(end) {
            return Err(
                "Keep each point between its neighbors. Move it less or give the cuts more room.",
            );
        }
        Ok(())
    }

    fn dimension(self) -> Field {
        if self.across() {
            Field::Width
        } else {
            Field::Height
        }
    }
}

impl Picture {
    pub(super) fn edge_frame(&self, side: Side) -> ResultOf<Frame> {
        if !self.shape_field_active(Field::Corner) {
            return Err("Choose a straight side of a rectangle or square.");
        }
        let trim = |size: Length| {
            size.minus(self.corner)
                .and_then(|part| part.minus(self.corner))
                .map_err(|_| SMALL)
        };
        let (width, height) = if side.across() {
            (trim(self.width)?, self.height)
        } else {
            (self.width, trim(self.height)?)
        };
        if width <= Length::ZERO || height <= Length::ZERO {
            return Err(SMALL);
        }
        Ok(Frame {
            side,
            corner: self.corner,
            width,
            height,
        })
    }

    /// Inspect the stroke spans and movable points in local coordinates.
    /// Used by: the edge picker and preview comparisons.
    /// # Errors
    /// Refuse an unavailable side or an unrepresentable point.
    pub fn edge_segments(&self, side: Side) -> ResultOf<Vec<Segment>> {
        self.segments(side, self.divisions.get(&side))
    }

    // An inserted point on an untouched side must not bend a straight line
    // when the points are rotated and rounded to the page grid.
    pub(in super::super) fn fill_segments(&self, side: Side) -> ResultOf<Vec<Segment>> {
        self.segments(
            side,
            self.divisions.get(&side).filter(|d| !d.moved.is_empty()),
        )
    }

    fn segments(&self, side: Side, edits: Option<&Division>) -> ResultOf<Vec<Segment>> {
        let frame = self.edge_frame(side)?;
        let single = Division::default();
        let division = edits.unwrap_or(&single);
        let mut result = Vec::new();
        division.walk(frame, |span| {
            result.push(span);
            Ok(())
        })?;
        Ok(result)
    }

    pub(in super::super) fn check_edges(&self) -> Result<(), (Field, &'static str)> {
        // Keep the cuts for a later switch back to a box.
        if !self.shape_field_active(Field::Corner) {
            return Ok(());
        }
        for (&side, division) in &self.divisions {
            self.check_side(side, division)
                .map_err(|why| (side.dimension(), why))?;
        }
        Ok(())
    }

    fn check_side(&self, side: Side, division: &Division) -> ResultOf<()> {
        let frame = self.edge_frame(side)?;
        division.walk(frame, |segment| {
            let point = segment.end;
            self.left.plus(point.x.result()).map_err(|_| RANGE)?;
            self.top.plus(point.y.result()).map_err(|_| RANGE)?;
            Ok(())
        })
    }
}

impl Frame {
    fn original(self, index: u16, count: u16) -> ResultOf<(Ratio, Ratio)> {
        let along = Ratio::new(i64::from(index), i64::from(count)).map_err(|_| RANGE)?;
        let far = matches!(self.side, Side::Right | Side::Bottom);
        let across = Ratio::new(i64::from(far), 1).map_err(|_| RANGE)?;
        if self.side.across() {
            Ok((along, across))
        } else {
            Ok((across, along))
        }
    }

    fn place(self, (x, y): (Ratio, Ratio)) -> ResultOf<Vertex> {
        let (left, top) = if self.side.across() {
            (self.corner, Length::ZERO)
        } else {
            (Length::ZERO, self.corner)
        };
        let scale = |length, ratio, origin| {
            UnroundedLength::new(length)
                .scale(ratio)
                .and_then(|n| n.round(origin, SCALE))
                .map_err(|_| RANGE)
        };
        Ok(Vertex {
            x: scale(self.width, x, left)?,
            y: scale(self.height, y, top)?,
        })
    }
}

impl Division {
    fn parts(&self) -> u16 {
        self.cuts.saturating_add(1)
    }

    fn point(&self, frame: Frame, index: u16) -> ResultOf<Vertex> {
        let coordinates = match self.moved.get(&index) {
            Some(&pair) => pair,
            None => frame.original(index, self.parts())?,
        };
        frame.place(coordinates)
    }

    pub(super) fn move_segment(
        &mut self,
        frame: Frame,
        number: u16,
        delta: (Length, Length),
    ) -> ResultOf<()> {
        if number < 2 || number > self.cuts {
            return Err(
                "Move a segment between two cuts. At a corner, move the inserted vertex instead.",
            );
        }
        if self.removed.contains(&number) {
            return Err("Restore this segment before moving it.");
        }
        self.move_vertex(frame, number.saturating_sub(1), delta)?;
        self.move_vertex(frame, number, delta)
    }

    pub(super) fn move_vertex(
        &mut self,
        frame: Frame,
        number: u16,
        (dx, dy): (Length, Length),
    ) -> ResultOf<()> {
        if number == 0 || number > self.cuts {
            return Err("Choose an inserted vertex, starting at 1. The corners stay in place.");
        }
        let original = frame.original(number, self.parts())?;
        let (x, y) = self.moved.get(&number).copied().unwrap_or(original);
        let shift = |previous: Ratio, delta: Length, span: Length| {
            Ratio::new(delta.count(), span.count())
                .and_then(|step| previous.plus(step))
                .map_err(|_| RANGE)
        };
        let next = (shift(x, dx, frame.width)?, shift(y, dy, frame.height)?);
        if next == original {
            self.moved.remove(&number);
        } else {
            self.moved.insert(number, next);
        }
        Ok(())
    }

    fn walk(&self, frame: Frame, mut visit: impl FnMut(Segment) -> ResultOf<()>) -> ResultOf<()> {
        let mut start = self.point(frame, 0)?;
        for number in 1..=self.parts() {
            let end = self.point(frame, number)?;
            frame.side.ordered(start, end)?;
            visit(Segment {
                number,
                start,
                end,
                removed: self.removed.contains(&number),
            })?;
            start = end;
        }
        Ok(())
    }
}
