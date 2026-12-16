//! Lossless in-memory path. Each tag is also the number of following points.
//! Used by: streamed bounds and equality tests.

use super::{Path, Piece, Point};

/// A validated path split into two streams. No serialized representation is implied.
/// Used by: obstacle preparation and bounds.
#[derive(Debug)]
pub struct Packed {
    start: Point,
    closed: bool,
    tags: Vec<u8>,
    points: Vec<Point>,
}

impl Packed {
    /// Preserve controls, endpoint order and closure. Reserve exactly the required counts.
    /// Used by: obstacle preparation and bounds.
    pub fn from_path(p: Path<'_>) -> Self {
        let n = p.pieces().iter().map(|v| v.points()).sum();
        let mut points = Vec::with_capacity(n);
        let mut tags = Vec::with_capacity(p.pieces().len());
        for &piece in p.pieces() {
            append(&mut points, &mut tags, piece);
        }
        Self {
            start: p.start(),
            closed: p.is_closed(),
            tags,
            points,
        }
    }

    // The only mutable access preserves closure, verb order and point counts.
    pub(crate) fn coordinates(&mut self) -> impl Iterator<Item = &mut Point> {
        std::iter::once(&mut self.start).chain(&mut self.points)
    }
    pub(crate) fn curved(&self) -> bool {
        self.tags.iter().any(|&tag| tag != 1)
    }
    /// Starting coordinate.
    pub fn start(&self) -> Point {
        self.start
    }
    /// Closure is independent of coincident points.
    pub fn is_closed(&self) -> bool {
        self.closed
    }
    /// Exact logical payload sizes, excluding the start and container.
    pub fn counts(&self) -> (usize, usize) {
        (self.tags.len(), self.points.len())
    }
    /// Borrow the streams and reconstruct one piece at a time.
    pub fn pieces(&self) -> impl Iterator<Item = Piece> + '_ {
        let mut points = self.points.iter().copied();
        self.tags.iter().map_while(move |&tag| {
            let a = points.next()?;
            match tag {
                1 => Some(Piece::Line(a)),
                2 => Some(Piece::Quadratic(a, points.next()?)),
                3 => Some(Piece::Cubic(a, points.next()?, points.next()?)),
                _ => None,
            }
        })
    }
}

fn append(points: &mut Vec<Point>, tags: &mut Vec<u8>, piece: Piece) {
    match piece {
        Piece::Line(a) => {
            points.push(a);
            tags.push(1);
        }
        Piece::Quadratic(a, b) => {
            points.extend([a, b]);
            tags.push(2);
        }
        Piece::Cubic(a, b, c) => {
            points.extend([a, b, c]);
            tags.push(3);
        }
    }
}
