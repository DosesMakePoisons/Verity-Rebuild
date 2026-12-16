//! Exact dyadic subdivision for the strip query. A leaf blocks its full control hull.
//! Used by: strip.

use super::{
    Piece, Point, Run,
    strip::{Event, count, crossing},
};

// All inputs are multiplied by 3 * 8^23. This leaves at least three factors of two
// per split and allows exact quadratic elevation. Even a sum stays below 2^125.
const SCALE: i128 = 3_i128 << 69;
#[derive(Clone, Copy)]
struct Axis(i128, i128, i128, i128);

#[expect(
    clippy::arithmetic_side_effects,
    reason = "Grid, elevation and all differences fit 125 bits"
)]
impl Axis {
    fn new(a: i128, b: i128, c: Option<i128>, d: i128) -> Self {
        let end = d * SCALE;
        let start = a * SCALE;
        if let Some(v) = c {
            Self(start, b * SCALE, v * SCALE, end)
        } else {
            Self(
                start,
                (a + 2 * b) * (SCALE / 3),
                (2 * b + d) * (SCALE / 3),
                end,
            )
        }
    }
    fn split(self) -> (Self, Self) {
        let Self(a, b, c, d) = self;
        let first = i128::midpoint(a, b);
        let inner = i128::midpoint(b, c);
        let last = i128::midpoint(c, d);
        let left = i128::midpoint(first, inner);
        let right = i128::midpoint(inner, last);
        let mid = i128::midpoint(left, right);
        (Self(a, first, left, mid), Self(mid, right, last, d))
    }
    fn range(self) -> (i128, i128) {
        let Self(a, b, c, d) = self;
        (a.min(b).min(c).min(d), a.max(b).max(c).max(d))
    }
}

pub(crate) fn project(start: Point, piece: Piece, h: Run, out: &mut Vec<Event>) {
    let (first, second, end) = match piece {
        Piece::Quadratic(b, d) => (b, None, d),
        Piece::Cubic(b, c, d) => (b, Some(c), d),
        Piece::Line(_) => return,
    };
    let x = Axis::new(
        count(start.x),
        count(first.x),
        second.map(|v| count(v.x)),
        count(end.x),
    );
    let y = Axis::new(
        count(start.y),
        count(first.y),
        second.map(|v| count(v.y)),
        count(end.y),
    );
    let mut sweep = Sweep {
        top: count(h.left).saturating_mul(SCALE),
        bottom: count(h.right).saturating_mul(SCALE),
        out,
    };
    sweep.visit(x, y, 23);
}
struct Sweep<'a> {
    top: i128,
    bottom: i128,
    out: &'a mut Vec<Event>,
}
impl Sweep<'_> {
    fn visit(&mut self, x: Axis, y: Axis, depth: u8) {
        let (low, high) = y.range();
        if low >= self.bottom || high <= self.top {
            return;
        }
        let (lo, hi) = x.range();
        let inside =
            low >= self.top && high <= self.bottom && lo == x.0.min(x.3) && hi == x.0.max(x.3);
        if inside || depth == 0 || hi.saturating_sub(lo) <= SCALE {
            self.out.push(Event {
                lo: lo.div_euclid(SCALE),
                hi: hi.saturating_neg().div_euclid(SCALE).saturating_neg(),
                delta: crossing(y.0, y.3, self.top),
            });
            return;
        }
        let (left, right) = x.split();
        let (c, d) = y.split();
        self.visit(left, c, depth.saturating_sub(1));
        self.visit(right, d, depth.saturating_sub(1));
    }
}

#[cfg(test)]
#[path = "../tests/internal/bend.rs"]
mod checks;
