//! A broad bridge spans the endpoints of the two selected lines, regardless
//! of which way the lines run. Point picks use a strip of physical width.
//! Used by: the pending connection preview and its confirmed outline.
use super::{
    Cell, Region, ResultOf,
    selection::{Point, midpoint},
    turn::nearest,
};
use verity_numbers::length::Length;

const RANGE: &str =
    "The bridge extends beyond the grid. Move the parts closer or use a smaller width.";
const WIDTH: &str = "Choose a positive bridge width.";

impl Region {
    pub(in super::super) fn bridge(
        first: (Point, Point),
        second: (Point, Point),
        width: Option<Length>,
    ) -> ResultOf<Self> {
        if width.is_none()
            && let Some(points) = span(first, second)
        {
            return Self::patch(&points);
        }
        let thickness = match width {
            Some(value) => value,
            None => crate::code::measure("1pt")?.placement.result(),
        };
        if thickness <= Length::ZERO {
            return Err(WIDTH);
        }
        let start = midpoint(first.0, first.1)?;
        let end = midpoint(second.0, second.1)?;
        if start == end {
            return Ok(Self::default());
        }
        let (x, y) = normal(start, end, thickness)?;
        let corners = [
            offset(start, x, y)?,
            offset(end, x, y)?,
            offset(end, x.saturating_neg(), y.saturating_neg())?,
            offset(start, x.saturating_neg(), y.saturating_neg())?,
        ];
        Self::patch(&corners)
    }

    fn patch(points: &[Point]) -> ResultOf<Self> {
        if let Some(cell) = rectangle(points) {
            return Ok(Self::from_cell(cell));
        }
        let shape = Self::polygon(points)?;
        if shape.bounds().is_none() {
            return Err("Choose a wider bridge or move the parts apart.");
        }
        Ok(shape)
    }
}

// Signed perpendicular to the center line, scaled to the full width. Each
// component is a doubled half-width. The 54-bit deltas leave room for eight
// fractional bits when squaring for the length.
fn normal(a: Point, b: Point, width: Length) -> ResultOf<(i128, i128)> {
    const SUB: i128 = 256;
    let dx = i128::from(b.0.count().saturating_sub(a.0.count())).saturating_mul(SUB);
    let dy = i128::from(b.1.count().saturating_sub(a.1.count())).saturating_mul(SUB);
    let sum = dx
        .saturating_pow(2)
        .checked_add(dy.saturating_pow(2))
        .ok_or(RANGE)?;
    let length = sum.isqrt();
    let scale = |value: i128| nearest(value.saturating_mul(i128::from(width.count())), length);
    Ok((scale(dy.saturating_neg()), scale(dx)))
}

fn offset(point: Point, x: i128, y: i128) -> ResultOf<Point> {
    let place = |value: Length, delta: i128| {
        let change = delta.saturating_add(1).div_euclid(2);
        let count = i128::from(value.count()).saturating_add(change);
        Length::new(i64::try_from(count).map_err(|_| RANGE)?).map_err(|_| RANGE)
    };
    Ok((place(point.0, x)?, place(point.1, y)?))
}

fn span((a, b): (Point, Point), (c, d): (Point, Point)) -> Option<Vec<Point>> {
    if a == b && c == d {
        return None;
    }
    let points = hull([a, b, c, d]);
    (points.len() >= 3).then_some(points)
}

fn rectangle(points: &[Point]) -> Option<Cell> {
    if points.len() != 4 {
        return None;
    }
    let left = points.iter().map(|p| p.0).min()?;
    let right = points.iter().map(|p| p.0).max()?;
    let top = points.iter().map(|p| p.1).min()?;
    let bottom = points.iter().map(|p| p.1).max()?;
    let corners = [(left, top), (left, bottom), (right, top), (right, bottom)];
    (left < right && top < bottom && corners.iter().all(|p| points.contains(p))).then_some(Cell {
        left,
        top,
        right,
        bottom,
    })
}

// Trace each half of the convex outline. Remove duplicate and collinear
// points so reversed lines cannot create a bow tie across the gap.
fn hull(mut points: [Point; 4]) -> Vec<Point> {
    points.sort_unstable();
    let mut lower = chain(points);
    lower.extend(chain(points.into_iter().rev()));
    lower
}

fn chain(points: impl IntoIterator<Item = Point>) -> Vec<Point> {
    let mut side = Vec::new();
    for point in points {
        while let [.., a, b] = side.as_slice()
            && !left_turn(*a, *b, point)
        {
            side.pop();
        }
        side.push(point);
    }
    side.pop();
    side
}

fn left_turn(a: Point, b: Point, c: Point) -> bool {
    let delta = |p: Length, q: Length| i128::from(p.count().saturating_sub(q.count()));
    delta(b.0, a.0).saturating_mul(delta(c.1, a.1))
        > delta(b.1, a.1).saturating_mul(delta(c.0, a.0))
}
