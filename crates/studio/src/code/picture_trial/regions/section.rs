//! Horizontal ray crossings for a line or one side of an ellipse.
//! Twice the coordinates allow both grid points and strip midpoints. Differences
//! use at most 55 bits, so a single product fits in a 128-bit working value.
//! Used by: outline membership and measurement strips.
use super::{BezierHandles, Cell, ResultOf, bezier::Cubic, tilt::Tilt};
use std::cmp::Ordering;
use verity_numbers::length::Length;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shape {
    Line(Length, Length),
    Bezier(Cubic),
    Arc { ellipse: Cell, left: bool },
    Tilted { oval: Tilt, left: bool },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Edge {
    pub top: Length,
    pub bottom: Length,
    shape: Shape,
}

fn twice(value: Length) -> i64 {
    value.count().saturating_mul(2)
}

impl Edge {
    pub(super) fn line((x, y): (Length, Length), (end, last): (Length, Length)) -> Option<Self> {
        let (top, bottom, a, b) = match y.cmp(&last) {
            Ordering::Less => (y, last, x, end),
            Ordering::Greater => (last, y, end, x),
            // Horizontal edges are accounted for by the adjoining nonhorizontal edges.
            Ordering::Equal => return None,
        };
        Some(Self {
            top,
            bottom,
            shape: Shape::Line(a, b),
        })
    }

    pub(super) fn cubic(curve: Cubic) -> Option<Self> {
        (curve.start.1 < curve.end.1).then_some(Self {
            top: curve.start.1,
            bottom: curve.end.1,
            shape: Shape::Bezier(curve),
        })
    }

    pub(super) fn expand_bounds(self, frame: &mut Cell) -> ResultOf<()> {
        let a = self.at_row(self.top, false)?;
        let b = self.at_row(self.bottom, false)?;
        frame.left = frame.left.min(a).min(b);
        frame.right = frame.right.max(a).max(b);
        frame.top = frame.top.min(self.top);
        frame.bottom = frame.bottom.max(self.bottom);
        match self.shape {
            Shape::Bezier(curve) => curve.include_turns(frame)?,
            Shape::Arc { ellipse, left } => self.include_equator(ellipse, left, frame),
            Shape::Tilted { oval, .. }
                if self.top == oval.bounds.top && self.bottom == oval.bounds.bottom =>
            {
                frame.left = frame.left.min(oval.bounds.left);
                frame.right = frame.right.max(oval.bounds.right);
            }
            Shape::Tilted { .. } | Shape::Line(..) => (),
        }
        Ok(())
    }

    fn include_equator(self, ellipse: Cell, left: bool, frame: &mut Cell) {
        let center = ellipse.top.count().saturating_add(ellipse.bottom.count());
        if twice(self.top) > center || twice(self.bottom) < center {
            return;
        }
        if left {
            frame.left = frame.left.min(ellipse.left);
        } else {
            frame.right = frame.right.max(ellipse.right);
        }
    }

    pub(super) fn controls(self) -> ResultOf<Option<BezierHandles>> {
        if let Shape::Bezier(curve) = self.shape {
            return curve.clipped(self.top, self.bottom).map(Some);
        }
        Ok(None)
    }

    pub(super) fn arc(ellipse: Cell, left: bool, top: Length, bottom: Length) -> Self {
        Self {
            top,
            bottom,
            shape: Shape::Arc { ellipse, left },
        }
    }

    pub(super) fn tilted(oval: Tilt, left: bool) -> Self {
        Self {
            top: oval.bounds.top,
            bottom: oval.bounds.bottom,
            shape: Shape::Tilted { oval, left },
        }
    }

    pub(super) fn translate(&mut self, dx: Length, dy: Length) -> ResultOf<()> {
        let outside = "Moving this edge would leave the grid.";
        self.top = self.top.plus(dy).map_err(|_| outside)?;
        self.bottom = self.bottom.plus(dy).map_err(|_| outside)?;
        match &mut self.shape {
            Shape::Line(start, end) => {
                *start = start.plus(dx).map_err(|_| outside)?;
                *end = end.plus(dx).map_err(|_| outside)?;
            }
            Shape::Bezier(curve) => curve.translate(dx, dy)?,
            Shape::Arc { ellipse, .. } => ellipse.translate(dx, dy)?,
            Shape::Tilted { oval, .. } => oval.translate(dx, dy)?,
        }
        Ok(())
    }

    pub(super) fn clipped(self, top: Length, bottom: Length) -> Self {
        Self {
            top,
            bottom,
            ..self
        }
    }

    pub(super) fn curved(self) -> bool {
        !matches!(self.shape, Shape::Line(..))
    }

    pub(super) fn curve_range(&self) -> Option<(Length, Length)> {
        match self.shape {
            Shape::Line(..) => None,
            Shape::Bezier(_) => Some((self.top, self.bottom)),
            Shape::Arc { ellipse, .. } => Some((ellipse.top, ellipse.bottom)),
            Shape::Tilted { oval, .. } => Some((oval.bounds.top, oval.bounds.bottom)),
        }
    }

    // Rounded bounds of a tilted oval may extend one grid step past its
    // first active half-row. Keep the common pole of the two sides instead
    // of creating a short horizontal segment across the tip.
    pub(super) fn include_poles(
        self,
        mut top: Length,
        mut bottom: Length,
    ) -> ResultOf<(Length, Length)> {
        let Shape::Tilted { oval, left } = self.shape else {
            return Ok((top, bottom));
        };
        let opposite = Self::tilted(oval, !left);
        if self.top == oval.bounds.top
            && top.count().abs_diff(self.top.count()) == 1
            && self.at_row(self.top, true)? == opposite.at_row(self.top, true)?
        {
            top = self.top;
        }
        if self.bottom == oval.bounds.bottom
            && bottom.count().abs_diff(self.bottom.count()) == 1
            && self.at_row(bottom, true)? == opposite.at_row(bottom, true)?
        {
            bottom = self.bottom;
        }
        Ok((top, bottom))
    }

    pub(super) fn sloped(self) -> bool {
        matches!(self.shape, Shape::Line(a, b) if a != b) || matches!(self.shape, Shape::Bezier(_))
    }

    pub(super) fn crosses(self, x: Length, y: Length) -> bool {
        self.top <= y && y < self.bottom && self.to_right(twice(x), twice(y))
    }

    fn to_right(self, x: i64, y: i64) -> bool {
        match self.shape {
            Shape::Line(a, b) => {
                let rise = i128::from(twice(self.bottom).saturating_sub(twice(self.top)));
                let run = i128::from(twice(b).saturating_sub(twice(a)));
                let dx = i128::from(x.saturating_sub(twice(a)));
                let dy = i128::from(y.saturating_sub(twice(self.top)));
                dx.saturating_mul(rise) < dy.saturating_mul(run)
            }
            Shape::Bezier(curve) => curve.right(x, y),
            Shape::Arc { ellipse, left } => arc_to_right(ellipse, left, x, y),
            Shape::Tilted { oval, left } => oval.to_right(left, x, y),
        }
    }

    // First whole grid position on or past the crossing at an exact page row.
    pub(super) fn at_row(self, y: Length, half_step: bool) -> ResultOf<Length> {
        self.search(twice(y).saturating_add(i64::from(half_step)), 0)
    }

    // Select the first grid cell whose center is on or past this crossing.
    pub(super) fn crossing(self, y: i64) -> ResultOf<Length> {
        self.search(y, 1)
    }

    // All comparisons are made in doubled coordinates.
    fn search(self, y: i64, offset: i64) -> ResultOf<Length> {
        let (mut lo, mut hi) = match self.shape {
            Shape::Bezier(curve) => return curve.crossing(y, offset),
            Shape::Line(a, b) => (a.min(b).count(), a.max(b).count()),
            Shape::Arc { ellipse, .. } => (ellipse.left.count(), ellipse.right.count()),
            Shape::Tilted { oval, .. } => (oval.bounds.left.count(), oval.bounds.right.count()),
        };
        while lo < hi {
            let mid = lo.midpoint(hi).min(hi.saturating_sub(1));
            (lo, hi) = narrow(
                lo,
                hi,
                mid,
                self.to_right(mid.saturating_mul(2).saturating_add(offset), y),
            );
        }
        Length::new(lo).map_err(|_| "The crossing is outside the grid.")
    }
}

fn narrow(low: i64, high: i64, middle: i64, right: bool) -> (i64, i64) {
    if right {
        (middle.saturating_add(1), high)
    } else {
        (low, middle)
    }
}

fn arc_to_right(ellipse: Cell, left: bool, x: i64, y: i64) -> bool {
    let cx = ellipse.left.count().saturating_add(ellipse.right.count());
    let cy = ellipse.top.count().saturating_add(ellipse.bottom.count());
    if left && x >= cx {
        return false;
    }
    if !left && x < cx {
        return true;
    }
    let square = |n: u64| u128::from(n).saturating_pow(2);
    let width = square(ellipse.right.count().abs_diff(ellipse.left.count()));
    let height = square(ellipse.bottom.count().abs_diff(ellipse.top.count()));
    let dx = square(x.abs_diff(cx));
    let dy = square(y.abs_diff(cy));
    // Compare dx² / width² with 1 - dy² / height², all in doubled coordinates.
    let order = compare(dx, width, height.saturating_sub(dy), height);
    if left { order.is_gt() } else { order.is_lt() }
}

// Large ellipses can require more than 128 bits for a cross product.
// Compare whole parts then reciprocal remainders until a difference is known.
pub(super) fn compare(mut a: u128, mut b: u128, mut c: u128, mut d: u128) -> Ordering {
    if let (Some(left), Some(right)) = (a.checked_mul(d), c.checked_mul(b)) {
        return left.cmp(&right);
    }
    let mut reverse = false;
    let ordered = |order: Ordering, flip| if flip { order.reverse() } else { order };
    loop {
        let left = a.checked_div(b);
        let right = c.checked_div(d);
        if left != right {
            return ordered(left.cmp(&right), reverse);
        }
        let left_rest = a.checked_rem(b).unwrap_or_default();
        let right_rest = c.checked_rem(d).unwrap_or_default();
        if left_rest == 0 || right_rest == 0 {
            return ordered(left_rest.cmp(&right_rest), reverse);
        }
        (a, b, c, d) = (b, left_rest, d, right_rest);
        reverse = !reverse;
    }
}
