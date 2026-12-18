//! Horizontal projection and fill across an entire open-height strip.
//! Used by: the placement adapter and geometry checks.

use super::{Path, Piece, Point, bend};
use verity_numbers::length::Length;

/// How multiple closed runs contribute to the same filled shape.
/// Used by: strip and point queries.
#[derive(Clone, Copy, Debug)]
pub enum Fill {
    /// Toggle at every crossing.
    EvenOdd,
    /// Opposite orientations cancel.
    NonZero,
}
impl Fill {
    fn inside(self, n: i64) -> bool {
        match self {
            Self::EvenOdd => n & 1 != 0,
            Self::NonZero => n != 0,
        }
    }
}
/// Which side of a boundary to use for text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Region {
    /// Clear of every contour and its fill.
    Outside,
    /// Wholly within the fill.
    Inside,
}
/// Error before returning geometry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QueryError {
    /// Width and height must be positive.
    EmptyStrip,
    /// Require explicit closure for filled geometry.
    OpenPath,
    /// A point query needs a curve solver.
    CurvedPoint,
    /// A grid conversion or crossing count exceeded its range.
    Range,
}
/// Result of exact polygon containment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Relation {
    /// At least one contour contains this point on an edge.
    Boundary,
    /// The fill rule decides the side.
    Side(Region),
}
/// A positive interval. Touching its edges is permitted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Run {
    /// Lower coordinate.
    pub left: Length,
    /// Upper coordinate.
    pub right: Length,
}
/// Local coordinates for a rectangular line reservation.
#[derive(Clone, Copy, Debug)]
pub struct Strip {
    /// Horizontal limits.
    pub width: Run,
    /// Vertical limits, in increasing order.
    pub height: Run,
}
/// Disjoint usable runs, in increasing x order.
#[derive(Debug, PartialEq, Eq)]
pub struct Coverage {
    /// Room available over the full height.
    pub runs: Vec<Run>,
    /// The supplied contours include a curve. This can be true even when the curve
    /// lies entirely outside the strip.
    pub enclosed_curve: bool,
}

#[derive(Clone, Copy)]
pub(crate) struct Event {
    pub(crate) lo: i128,
    pub(crate) hi: i128,
    pub(crate) delta: i64,
}
pub(crate) fn count(x: Length) -> i128 {
    i128::from(x.count())
}
pub(crate) fn crossing(a: i128, b: i128, top: i128) -> i64 {
    i64::from(a <= top).saturating_sub(i64::from(b <= top))
}

pub(crate) fn grid(x: i128) -> Result<Length, QueryError> {
    let n = i64::try_from(x).map_err(|_| QueryError::Range)?;
    Length::new(n).map_err(|_| QueryError::Range)
}

// Each product has at most 108 significant bits from two 54-bit differences.
// The denominator is strictly positive. Outward rounding never passes either endpoint.
#[expect(
    clippy::arithmetic_side_effects,
    reason = "Length differences fit 54 bits, products fit 108 bits"
)]
fn intercept(a: Point, b: Point, y: i128) -> (i128, i128) {
    let dy = count(b.y) - count(a.y);
    let n = (count(b.x) - count(a.x)) * (y - count(a.y));
    (
        count(a.x) + n.div_euclid(dy),
        count(a.x) - (-n).div_euclid(dy),
    )
}

fn line(a: Point, b: Point, h: Run) -> Option<Event> {
    let (low, high) = if a.y <= b.y { (a, b) } else { (b, a) };
    if low.y >= h.right || high.y <= h.left {
        return None;
    }
    if low.y == high.y {
        return Some(Event {
            lo: count(a.x.min(b.x)),
            hi: count(a.x.max(b.x)),
            delta: 0,
        });
    }
    let start = intercept(low, high, count(h.left.max(low.y)));
    let end = intercept(low, high, count(h.right.min(high.y)));
    Some(Event {
        lo: start.0.min(end.0),
        hi: start.1.max(end.1),
        delta: crossing(count(a.y), count(b.y), count(h.left)),
    })
}

fn contours<'a>(
    paths: &[Path<'a>],
) -> impl Iterator<Item = (Point, bool, impl Iterator<Item = Piece> + 'a)> {
    paths
        .iter()
        .map(|p| (p.start(), p.is_closed(), p.pieces().iter().copied()))
}

fn visit<I: Iterator<Item = Piece>>(
    paths: impl Iterator<Item = (Point, bool, I)>,
    mut apply: impl FnMut(Point, Piece) -> Result<(), QueryError>,
) -> Result<(), QueryError> {
    for (start, closed, pieces) in paths {
        if !closed {
            return Err(QueryError::OpenPath);
        }
        let mut p = start;
        for piece in pieces {
            apply(p, piece)?;
            p = match piece {
                Piece::Line(v) | Piece::Quadratic(_, v) | Piece::Cubic(_, _, v) => v,
            };
        }
        apply(p, Piece::Line(start))?;
    }
    Ok(())
}

impl Strip {
    /// Sweep projected boundaries. Optional holes use the selected fill rule.
    /// # Errors
    /// Refuses empty strips, open paths and out-of-range working.
    pub fn available(
        self,
        paths: &[Path<'_>],
        fill: Fill,
        side: Region,
    ) -> Result<Coverage, QueryError> {
        if self.width.left >= self.width.right || self.height.left >= self.height.right {
            return Err(QueryError::EmptyStrip);
        }
        sweep(self, contours(paths), fill, side)
    }
}
pub(crate) fn sweep<I: Iterator<Item = Piece>>(
    strip: Strip,
    paths: impl Iterator<Item = (Point, bool, I)>,
    fill: Fill,
    side: Region,
) -> Result<Coverage, QueryError> {
    let mut events = Vec::new();
    let mut curved = false;
    visit(paths, |a, p| {
        if let Piece::Line(b) = p {
            events.extend(line(a, b, strip.height));
        } else {
            curved = true;
            bend::project(a, p, strip.height, &mut events);
        }
        Ok(())
    })?;
    events.sort_unstable_by_key(|e| e.lo);
    let mut cursor = count(strip.width.left);
    let end = count(strip.width.right);
    let mut n = 0_i64;
    let mut runs = Vec::new();
    events.push(Event {
        lo: end,
        hi: end,
        delta: 0,
    });
    for edge in events {
        let next = edge.lo.min(end);
        if next > cursor && fill.inside(n) == (side == Region::Inside) {
            runs.push(Run {
                left: grid(cursor)?,
                right: grid(next)?,
            });
        }
        n = n.checked_add(edge.delta).ok_or(QueryError::Range)?;
        cursor = cursor.max(edge.hi);
        if cursor >= end {
            break;
        }
    }
    Ok(Coverage {
        runs,
        enclosed_curve: curved,
    })
}

// Determinant of two signed 54-bit differences fits in 109 bits.
#[expect(
    clippy::arithmetic_side_effects,
    reason = "The determinant fits in 109 bits"
)]
fn cross(a: Point, b: Point, q: Point) -> i128 {
    (count(b.x) - count(a.x)) * (count(q.y) - count(a.y))
        - (count(b.y) - count(a.y)) * (count(q.x) - count(a.x))
}
impl Fill {
    /// Classify a point in a compound polygon, retaining exact edge contact.
    /// # Errors
    /// Open or curved paths and overflowing counts are refused.
    pub fn classify(self, paths: &[Path<'_>], q: Point) -> Result<Relation, QueryError> {
        classify(self, paths, q)
    }
}
fn classify(fill: Fill, paths: &[Path<'_>], q: Point) -> Result<Relation, QueryError> {
    let Some(n) = winding(paths, q)? else {
        return Ok(Relation::Boundary);
    };
    Ok(Relation::Side(if fill.inside(n) {
        Region::Inside
    } else {
        Region::Outside
    }))
}
fn winding(paths: &[Path<'_>], q: Point) -> Result<Option<i64>, QueryError> {
    let mut n = 0_i64;
    let mut edge = false;
    visit(contours(paths), |a, p| {
        let Piece::Line(b) = p else {
            return Err(QueryError::CurvedPoint);
        };
        let sign = cross(a, b, q);
        edge |= sign == 0
            && (a.x.min(b.x)..=a.x.max(b.x)).contains(&q.x)
            && (a.y.min(b.y)..=a.y.max(b.y)).contains(&q.y);
        let step = crossing(count(a.y), count(b.y), count(q.y));
        if sign.signum() == i128::from(step) {
            n = n.checked_add(step).ok_or(QueryError::Range)?;
        }
        Ok(())
    })?;
    Ok((!edge).then_some(n))
}

#[cfg(test)]
#[path = "../tests/internal/winding.rs"]
mod checks;
