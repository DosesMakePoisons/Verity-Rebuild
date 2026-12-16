//! Closed exterior bounds. Curves are subdivided in page space with a finite work budget.
//! Used by: shape evaluation.

use super::{
    Chain, Failure, Packed, Page, Piece, Point, Shape, Size, exact,
    interval::{Band, Matrix},
};
use verity_numbers::{length::Length, rounding::Direction};

/// Ordered inclusive edges on the page grid.
/// Used by: geometry queries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bounds {
    /// Lowest x and y.
    pub low: Point<Page>,
    /// Highest x and y.
    pub high: Point<Page>,
}

impl Bounds {
    fn join(self, b: Self) -> Self {
        Self {
            low: Point::new(self.low.x.min(b.low.x), self.low.y.min(b.low.y)),
            high: Point::new(self.high.x.max(b.high.x), self.high.y.max(b.high.y)),
        }
    }
}

impl Chain<'_> {
    /// Tighten Bézier hulls without replacing any authored controls.
    /// # Errors
    /// Refuses out-of-range working or edges instead of clipping.
    /// Used by: placement queries.
    pub fn bounds(&self, shape: Shape<'_>) -> Result<Bounds, Failure> {
        match shape {
            Shape::Rectangle(r) => self.primitive(r.size(), Some(r.radius())),
            Shape::Ellipse(s) => self.primitive(s, None),
            Shape::Path(p) => self.path(p.start(), p.pieces().iter().copied()),
        }
    }

    /// Use the same evaluator without expanding the two streams into a vector.
    /// # Errors
    /// Same as the ordinary path query.
    pub fn packed_bounds(&self, p: &Packed) -> Result<Bounds, Failure> {
        self.path(p.start(), p.pieces())
    }

    fn edges(&self, (x, y): (Band, Band)) -> Result<Bounds, Failure> {
        let (a, b) = self.origin();
        let (left, right) = x.outward(a)?;
        let (top, bottom) = y.outward(b)?;
        Ok(Bounds {
            low: Point::new(left, top),
            high: Point::new(right, bottom),
        })
    }

    fn at(&self, p: Point) -> Result<Bounds, Failure> {
        if let Some(m) = self.matrix {
            return self.edges(map(m, p)?);
        }
        Ok(Bounds {
            low: exact::walk(self.levels, p, Direction::Down)?.point,
            high: exact::walk(self.levels, p, Direction::Up)?.point,
        })
    }

    fn corners(&self, w: Length, h: Length) -> Result<Bounds, Failure> {
        let z = Length::ZERO;
        let mut out = self.at(Point::new(z, z))?;
        for p in [Point::new(w, z), Point::new(z, h), Point::new(w, h)] {
            out = out.join(self.at(p)?);
        }
        Ok(out)
    }
    fn primitive(&self, size: Size, corner: Option<Length>) -> Result<Bounds, Failure> {
        let (width, height) = (size.width(), size.height());
        let zero = Length::ZERO;
        if self.matrix.is_none() || corner == Some(zero) {
            return self.corners(width, height);
        }
        let matrix = self.matrix.ok_or(Failure::Range)?;
        let (wide, tall) = (Band::length(width), Band::length(height));
        let (x, y) = (wide.half(), tall.half());
        let Some(radius) = corner else {
            return self.edges(matrix.oval(x, y, (x, y))?);
        };
        let d = Band::length(radius).clipped_radius(x).clipped_radius(y);
        let mut out = self.edges(matrix.oval(d, d, (d, d))?)?;
        let (right, bottom) = (wide.plus(d.neg()), tall.plus(d.neg()));
        for (cx, cy) in [(right, d), (d, bottom), (right, bottom)] {
            out = out.join(self.edges(matrix.oval(cx, cy, (d, d))?)?);
        }
        Ok(out)
    }

    fn path(
        &self,
        mut first: Point,
        pieces: impl Iterator<Item = Piece>,
    ) -> Result<Bounds, Failure> {
        let initial = first;
        let mut extremes = (first, first);
        let mut cover = None;
        let mut matrix = self.matrix;
        for piece in pieces {
            let (next, band) = self.segment(first, piece, &mut matrix)?;
            cover = band.map(|(x, y)| merge(cover, x, y)).or(cover);
            extremes = include(extremes, next);
            first = next;
        }
        if let Some(m) = self.matrix {
            let pair = cover.ok_or(Failure::Range)?;
            let start = map(m, initial)?;
            return self.edges(merge(Some(pair), start.0, start.1));
        }
        // Upright output axes are independent signed permutations. Only the
        // two opposite local extrema need the exact Numbers walk.
        let mut out = self.at(extremes.0)?.join(self.at(extremes.1)?);
        if let Some(pair) = cover {
            out = out.join(self.edges(pair)?);
        }
        Ok(out)
    }
}
type Pair = (Band, Band);
fn include((a, b): (Point, Point), p: Point) -> (Point, Point) {
    (
        Point::new(a.x.min(p.x), a.y.min(p.y)),
        Point::new(b.x.max(p.x), b.y.max(p.y)),
    )
}
fn merge(cover: Option<Pair>, x: Band, y: Band) -> Pair {
    cover.map_or((x, y), |(u, v)| (u.join(x), v.join(y)))
}
impl Chain<'_> {
    fn segment(
        &self,
        first: Point,
        piece: Piece,
        matrix: &mut Option<Matrix>,
    ) -> Result<(Point, Option<Pair>), Failure> {
        let (control, second, end) = match piece {
            Piece::Line(p) => return Ok((p, self.matrix.map(|m| map(m, p)).transpose()?)),
            Piece::Quadratic(a, b) => (a, None, b),
            Piece::Cubic(a, b, c) => (a, Some(b), c),
        };
        let m = match *matrix {
            Some(m) => m,
            None => Matrix::prepare(self.levels)?,
        };
        *matrix = Some(m);
        let start = map(m, first)?;
        let control1 = map(m, control)?;
        let control2 = second.map(|point| map(m, point)).transpose()?;
        let endpoint = map(m, end)?;
        let x = curve(
            (start.0, control1.0, control2.map(|v| v.0), endpoint.0),
            &mut 96,
            16,
        );
        let y = curve(
            (start.1, control1.1, control2.map(|v| v.1), endpoint.1),
            &mut 96,
            16,
        );
        Ok((end, Some((x, y))))
    }
}
fn map(m: Matrix, point: Point) -> Result<(Band, Band), Failure> {
    m.map(Band::length(point.x), Band::length(point.y))
}

// A leaf always returns the entire control hull. The budget limits tightness only.
fn curve(
    (start, control1, control2, endpoint): (Band, Band, Option<Band>, Band),
    budget: &mut u8,
    depth: u8,
) -> Band {
    let edge = start.join(endpoint);
    let hull = edge.join(control1).join(control2.unwrap_or(control1));
    if hull.within(edge) || *budget == 0 || depth == 0 {
        return hull;
    }
    *budget = budget.saturating_sub(1);
    let next = depth.saturating_sub(1);
    let left = start.mid(control1);
    let (right, inner_left, inner_right, mid) = if let Some(v) = control2 {
        let middle = control1.mid(v);
        let right_half = v.mid(endpoint);
        let l2 = left.mid(middle);
        let r2 = middle.mid(right_half);
        (right_half, Some(l2), Some(r2), l2.mid(r2))
    } else {
        let right_half = control1.mid(endpoint);
        (right_half, None, None, left.mid(right_half))
    };
    let first = curve((start, left, inner_left, mid), budget, next);
    let last = curve(
        (
            mid,
            inner_right.unwrap_or(right),
            inner_right.map(|_| right),
            endpoint,
        ),
        budget,
        next,
    );
    first.join(last)
}

#[cfg(test)]
#[path = "../tests/internal/bounds.rs"]
mod checks;
