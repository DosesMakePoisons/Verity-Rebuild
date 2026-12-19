//! A selection stays in the original shape's coordinates. Resolve it on the
//! page after sizing, edge edits, placement and rotation have settled.
//! Used by: Connect and the trial geometry picker.
use super::{Cell, Picture, Region, ResultOf, turn::Turn};
use crate::code::picture_trial::{Draft, Field, Side, Vertex};
use verity_document::Identity;
use verity_numbers::length::Length;

/// An authored part on a particular object. Used by: two-part selection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PartSelection {
    /// Stable draft identity, independent of the displayed name.
    pub object: Identity,
    /// Which part to pick on this object.
    pub part: ShapePart,
}

/// Addresses on a source shape or compound outline. Used by: Connect and the picker.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShapePart {
    /// The filled interior.
    Face,
    /// An entire straight side between the two corners.
    Line(Side),
    /// A single numbered line between neighboring vertices, starting at one.
    Segment(Side, u16),
    /// An inserted point. Numbering is the same as Move Vertex.
    Vertex(Side, u16),
    /// Original corner, clockwise from the top left, starting at one.
    Corner(u16),
    /// A straight edge of a compound shape, including an exposed bridge edge.
    JoinedEdge(u16),
    /// A shared vertex of a compound shape.
    JoinedVertex(u16),
}

pub(super) type Point = (Length, Length);
const MISSING: &str = "Choose a shape in this draft.";
const CORNER: &str = "Choose a sharp corner on a rectangle or square.";
const VERTEX: &str = "Choose an inserted vertex on this side, starting at 1.";
const SEGMENT: &str = "Choose an existing segment on this side, starting at 1.";

impl ShapePart {
    fn corner(number: u16, frame: Cell) -> ResultOf<Point> {
        match number {
            1 => Ok((frame.left, frame.top)),
            2 => Ok((frame.right, frame.top)),
            3 => Ok((frame.right, frame.bottom)),
            4 => Ok((frame.left, frame.bottom)),
            _ => Err("Choose a corner from 1 to 4, clockwise from the top left."),
        }
    }

    fn ends(picture: &Picture, side: Side, number: Option<u16>) -> ResultOf<(Vertex, Vertex)> {
        let segments = picture.edge_segments(side)?;
        if let Some(n) = number {
            let segment = segments.iter().find(|s| s.number == n).ok_or(SEGMENT)?;
            return (!segment.removed)
                .then_some((segment.start, segment.end))
                .ok_or("Restore the deleted segment before connecting it.");
        }
        if segments.iter().any(|s| s.removed) || picture.fill_segments(side)?.len() != 1 {
            return Err("Choose a numbered segment on this edited side.");
        }
        Ok((
            segments.first().ok_or(SEGMENT)?.start,
            segments.last().ok_or(SEGMENT)?.end,
        ))
    }

    fn line(picture: &Picture, side: Side, number: Option<u16>) -> ResultOf<(Point, Point)> {
        let (a, b) = Self::ends(picture, side, number)?;
        let frame = Cell::placement(picture)?;
        let turn = Turn::new(picture.rotation);
        Ok((turn.vertex(frame, a)?, turn.vertex(frame, b)?))
    }

    fn vertex(picture: &Picture, side: Side, number: u16) -> ResultOf<Point> {
        let segments = picture.edge_segments(side)?;
        let next = segments
            .get(usize::from(number))
            .filter(|_| number > 0)
            .ok_or(VERTEX)?;
        let frame = Cell::placement(picture)?;
        Turn::new(picture.rotation).vertex(frame, next.start)
    }
}

pub(super) fn midpoint((x, y): Point, (end, bottom): Point) -> ResultOf<Point> {
    let middle = |a: Length, b: Length| {
        let value = a.count().saturating_add(b.count()).div_euclid(2);
        Length::new(value).map_err(|_| "The connection point is outside the grid.")
    };
    Ok((middle(x, end)?, middle(y, bottom)?))
}

impl PartSelection {
    fn sharp_corner(picture: &Picture, n: u16) -> ResultOf<Point> {
        if picture.corner != Length::ZERO || !picture.shape_field_active(Field::Corner) {
            return Err(CORNER);
        }
        let frame = Cell::placement(picture)?;
        Turn::new(picture.rotation).point(frame, ShapePart::corner(n, frame)?)
    }

    fn center(self, draft: &Draft) -> Option<Point> {
        let frame = match draft.picture(self.object) {
            Some(picture) => Cell::placement(picture).ok()?,
            None => draft.compound(self.object)?.region.bounds()?,
        };
        midpoint((frame.left, frame.top), (frame.right, frame.bottom)).ok()
    }

    fn face(self, draft: &Draft, other: Self) -> ResultOf<Point> {
        let area = draft.region(self.object)?;
        let center = self
            .center(draft)
            .ok_or("Choose a face with a filled interior.")?;
        if area.contains(center.0, center.1) {
            return Ok(center);
        }
        area.face_point(other.center(draft).unwrap_or(center))
    }

    fn joined_vertex(self, draft: &Draft, number: u16) -> ResultOf<Point> {
        let vertex = draft
            .joined_outline(self.object)
            .and_then(|path| path.vertex(number))
            .ok_or("Choose a vertex on this shape.")?;
        Ok((vertex.x, vertex.y))
    }

    fn joined_edge(self, draft: &Draft, number: u16) -> ResultOf<(Point, Point)> {
        let edge = draft
            .joined_outline(self.object)
            .and_then(|path| path.edge(number))
            .ok_or("Choose an edge on this shape.")?;
        if edge.removed {
            return Err("Restore the deleted edge before connecting it.");
        }
        if edge.curved() {
            return Err("Choose a vertex on this curve or a straight edge.");
        }
        Ok((
            self.joined_vertex(draft, edge.start)?,
            self.joined_vertex(draft, edge.end)?,
        ))
    }

    pub(in super::super) fn resolve(self, draft: &Draft, other: Self) -> ResultOf<(Point, Point)> {
        let picture = || draft.picture(self.object).ok_or(MISSING);
        let point = match self.part {
            ShapePart::Line(side) => return ShapePart::line(picture()?, side, None),
            ShapePart::Segment(side, n) => return ShapePart::line(picture()?, side, Some(n)),
            ShapePart::Vertex(side, n) => ShapePart::vertex(picture()?, side, n)?,
            ShapePart::JoinedEdge(n) => return self.joined_edge(draft, n),
            ShapePart::JoinedVertex(n) => self.joined_vertex(draft, n)?,
            ShapePart::Corner(n) => Self::sharp_corner(picture()?, n)?,
            ShapePart::Face => self.face(draft, other)?,
        };
        Ok((point, point))
    }
}

impl Region {
    // For an open notch or a hole through the center, pick material facing
    // the other object. Verify each candidate against the actual fill.
    fn face_point(&self, target: Point) -> ResultOf<Point> {
        let distance = |(x, y): &Point| {
            let dx = u128::from(target.0.count().abs_diff(x.count()));
            let dy = u128::from(target.1.count().abs_diff(y.count()));
            dx.saturating_pow(2).saturating_add(dy.saturating_pow(2))
        };
        let candidates = self
            .cells()
            .filter_map(|cell| midpoint((cell.left, cell.top), (cell.right, cell.bottom)).ok());
        let mut ranked: Vec<_> = candidates.collect();
        ranked.sort_by_key(distance);
        ranked
            .into_iter()
            .take(64)
            .find(|&(x, y)| self.contains(x, y))
            .ok_or("Choose a filled area or select a specific line or vertex.")
    }
}
