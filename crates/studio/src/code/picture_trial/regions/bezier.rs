//! Cubic Bézier math on the page grid. Keep both controls through subdivision
//! and clipping. Only split at vertical extrema for horizontal ray crossings.
//! Used by: editable paths, Boolean boundaries and measurement previews.
use super::{Cell, ResultOf, section::Edge, selection::Point, turn::nearest};
use std::cmp::Ordering;
use verity_numbers::length::Length;

const OUTSIDE: &str = "That handle would leave the page grid.";
// Up to 55 bits for coordinate differences, 20 for substeps and 50 for t.
const UNIT: i128 = 1 << 50;
const STEP: i128 = 1 << 20;

type Pair = (i128, i128);

/// Two Bézier control points in page coordinates. Used by: the path inspector.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BezierHandles {
    /// Handle attached to the start vertex, as (x, y).
    pub start: (Length, Length),
    /// Handle attached to the end vertex, as (x, y).
    pub end: (Length, Length),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Cubic {
    pub start: Point,
    pub handles: BezierHandles,
    pub end: Point,
}

fn fine(n: Length) -> i128 {
    i128::from(n.count()).saturating_mul(STEP)
}

fn grid(n: i128) -> ResultOf<Length> {
    let count = n.saturating_add(STEP / 2).div_euclid(STEP);
    Length::new(i64::try_from(count).map_err(|_| OUTSIDE)?).map_err(|_| OUTSIDE)
}

fn expand((x, y): Point) -> Pair {
    (fine(x), fine(y))
}

fn mix(a: i128, b: i128, t: i128) -> i128 {
    let delta = b.saturating_sub(a).saturating_mul(t);
    a.saturating_add(nearest(delta, UNIT))
}

fn blend(a: Pair, b: Pair, t: i128) -> Pair {
    (mix(a.0, b.0, t), mix(a.1, b.1, t))
}

fn ratio(i: u16, n: u16) -> i128 {
    nearest(i128::from(i).saturating_mul(UNIT), i128::from(n))
}

pub(super) fn shift(point: &mut Point, dx: Length, dy: Length) -> ResultOf<()> {
    point.0 = point.0.plus(dx).map_err(|_| OUTSIDE)?;
    point.1 = point.1.plus(dy).map_err(|_| OUTSIDE)?;
    Ok(())
}

impl BezierHandles {
    pub(super) fn translate(&mut self, dx: Length, dy: Length) -> ResultOf<()> {
        shift(&mut self.start, dx, dy)?;
        shift(&mut self.end, dx, dy)
    }
}

impl Cubic {
    pub(super) fn translate(&mut self, dx: Length, dy: Length) -> ResultOf<()> {
        shift(&mut self.start, dx, dy)?;
        shift(&mut self.end, dx, dy)?;
        self.handles.translate(dx, dy)
    }

    // De Casteljau with three independent parameters gives both the point
    // (t,t,t) and the two control points of any interval (a,a,b), (a,b,b).
    fn polar(self, a: i128, b: i128, c: i128) -> Pair {
        let start = expand(self.start);
        let first = expand(self.handles.start);
        let last = expand(self.handles.end);
        let end = expand(self.end);
        let mid = blend(first, last, a);
        blend(
            blend(blend(start, first, a), mid, b),
            blend(mid, blend(last, end, a), b),
            c,
        )
    }

    fn control(self, a: i128, b: i128, c: i128) -> ResultOf<Point> {
        let point = self.polar(a, b, c);
        Ok((grid(point.0)?, grid(point.1)?))
    }

    fn interval(self, a: i128, b: i128) -> ResultOf<Self> {
        Ok(Self {
            start: self.control(a, a, a)?,
            handles: BezierHandles {
                start: self.control(a, a, b)?,
                end: self.control(a, b, b)?,
            },
            end: self.control(b, b, b)?,
        })
    }

    pub(super) fn section(self, from: u16, to: u16, n: u16) -> ResultOf<Self> {
        self.interval(ratio(from, n), ratio(to, n))
    }

    fn reversed(self) -> Self {
        Self {
            start: self.end,
            end: self.start,
            handles: BezierHandles {
                start: self.handles.end,
                end: self.handles.start,
            },
        }
    }

    fn downward(self) -> Self {
        if self.start.1 > self.end.1 {
            self.reversed()
        } else {
            self
        }
    }

    pub(super) fn include_turns(self, frame: &mut Cell) -> ResultOf<()> {
        let across = Heights::new(
            self.start.0,
            self.handles.start.0,
            self.handles.end.0,
            self.end.0,
        );
        for t in across.turns() {
            let x = grid(self.polar(t, t, t).0)?;
            frame.left = frame.left.min(x);
            frame.right = frame.right.max(x);
        }
        Ok(())
    }

    pub(super) fn boundary(self, edges: &mut Vec<Edge>) -> ResultOf<()> {
        let mut prior = 0;
        let down = Heights::new(
            self.start.1,
            self.handles.start.1,
            self.handles.end.1,
            self.end.1,
        );
        for t in down.turns() {
            let part = self.interval(prior, t)?;
            edges.extend(Edge::cubic(part.downward()));
            prior = t;
        }
        Ok(())
    }

    // Every boundary piece runs from top to bottom. Preserve exact endpoint
    // values even when the tangent is horizontal at a pole.
    fn parameter(self, y: i128) -> i128 {
        if y <= fine(self.start.1) {
            return 0;
        }
        if y >= fine(self.end.1) {
            return UNIT;
        }
        bisect(0, UNIT, |t| self.polar(t, t, t).1.cmp(&y))
    }

    pub(super) fn clipped(self, top: Length, bottom: Length) -> ResultOf<BezierHandles> {
        let a = self.parameter(fine(top));
        let b = self.parameter(fine(bottom));
        Ok(self.interval(a, b)?.handles)
    }

    fn x(self, y: i64) -> i128 {
        let t = self.parameter(i128::from(y).saturating_mul(STEP / 2));
        self.polar(t, t, t).0
    }

    pub(super) fn right(self, x: i64, y: i64) -> bool {
        self.x(y) > i128::from(x).saturating_mul(STEP / 2)
    }

    pub(super) fn crossing(self, y: i64, offset: i64) -> ResultOf<Length> {
        let x = self
            .x(y)
            .saturating_sub(i128::from(offset).saturating_mul(STEP / 2));
        let count = x.saturating_add(STEP.saturating_sub(1)).div_euclid(STEP);
        Length::new(i64::try_from(count).map_err(|_| OUTSIDE)?).map_err(|_| OUTSIDE)
    }
}

// The derivative is a quadratic. Its turning point separates the intervals
// on which there can be at most one change of direction.
struct Heights(i128, i128, i128);

impl Heights {
    fn new(first: Length, control: Length, other: Length, last: Length) -> Self {
        let delta = |a: Length, b: Length| fine(b).saturating_sub(fine(a));
        Self(
            delta(first, control),
            delta(control, other),
            delta(other, last),
        )
    }

    fn slope(&self, t: i128) -> i128 {
        mix(mix(self.0, self.1, t), mix(self.1, self.2, t), t)
    }

    fn turns(&self) -> Vec<i128> {
        let mut points = Vec::new();
        let a = self.0.saturating_sub(self.1);
        let b = a.saturating_add(self.2.saturating_sub(self.1));
        let pivot = a.saturating_mul(UNIT).checked_div(b).unwrap_or_default();
        if 0 < pivot && pivot < UNIT {
            points.extend(self.root(0, pivot));
            points.extend(self.root(pivot, UNIT));
        } else {
            points.extend(self.root(0, UNIT));
        }
        points.push(UNIT);
        points
    }

    fn root(&self, low: i128, high: i128) -> Option<i128> {
        let a = self.slope(low).signum();
        let b = self.slope(high).signum();
        if a == 0 || b == 0 || a == b {
            return None;
        }
        Some(bisect(low, high, |t| {
            self.slope(t).signum().saturating_mul(b).cmp(&0)
        }))
    }
}

fn bisect(mut low: i128, mut high: i128, compare: impl Fn(i128) -> Ordering) -> i128 {
    while high.saturating_sub(low) > 1 {
        let mid = low.midpoint(high);
        match compare(mid) {
            Ordering::Less => low = mid,
            Ordering::Equal => return mid,
            Ordering::Greater => high = mid,
        }
    }
    high
}
