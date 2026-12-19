//! A rotated ellipse is tested in its original axes. At each page row the
//! derivative of the ellipse equation tells us which side of the chord we are on.
//! Used by: arc hit tests, cut spans and area samples at arbitrary angles.
use super::{
    Cell, ResultOf,
    section::compare,
    turn::{RANGE, Turn, UNIT, nearest},
};
use std::cmp::Ordering;
use verity_numbers::length::Length;

// Substeps of a doubled coordinate. Even the longest grid diameter, scaled
// this way and squared, fits inside a 128-bit working value.
const SUB: i128 = 256;
const DIV: i128 = UNIT / SUB;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Tilt {
    center: (i64, i64),
    inverse: Turn,
    width_squared: u128,
    height_squared: u128,
    pub bounds: Cell,
}

fn squared(value: i128) -> u128 {
    value.unsigned_abs().saturating_pow(2)
}

fn extent(a: i128, b: i128) -> ResultOf<i64> {
    let sum = squared(nearest(a, DIV))
        .checked_add(squared(nearest(b, DIV)))
        .ok_or(RANGE)?;
    let root = sum.isqrt();
    let outward = root.saturating_add(u128::from(root.saturating_pow(2) < sum));
    i64::try_from(outward.div_ceil(SUB.unsigned_abs())).map_err(|_| RANGE)
}

fn limits(center: i64, span: i64) -> ResultOf<(Length, Length)> {
    let low = center.saturating_sub(span).div_euclid(2);
    let high = center.saturating_add(span).saturating_add(1).div_euclid(2);
    Ok((
        Length::new(low).map_err(|_| RANGE)?,
        Length::new(high).map_err(|_| RANGE)?,
    ))
}

impl Tilt {
    pub(super) fn new(frame: Cell, turn: Turn) -> ResultOf<Self> {
        let center = frame.center_twice();
        let (width, height) = frame.dimensions()?;
        let w = i128::from(width.count());
        let h = i128::from(height.count());
        let x = extent(w.saturating_mul(turn.cos), h.saturating_mul(turn.sin))?;
        let y = extent(w.saturating_mul(turn.sin), h.saturating_mul(turn.cos))?;
        let (left, right) = limits(center.0, x)?;
        let (top, bottom) = limits(center.1, y)?;
        Ok(Self {
            center,
            inverse: Turn {
                cos: turn.cos,
                sin: turn.sin.saturating_neg(),
            },
            width_squared: squared(w.saturating_mul(SUB)),
            height_squared: squared(h.saturating_mul(SUB)),
            bounds: Cell {
                left,
                top,
                right,
                bottom,
            },
        })
    }

    pub(super) fn translate(&mut self, dx: Length, dy: Length) -> ResultOf<()> {
        self.bounds.translate(dx, dy)?;
        self.center.0 = self.center.0.saturating_add(dx.count().saturating_mul(2));
        self.center.1 = self.center.1.saturating_add(dy.count().saturating_mul(2));
        Ok(())
    }

    pub(super) fn to_right(self, left: bool, x: i64, y: i64) -> bool {
        let (along, down) = self.inverse.vector(
            x.saturating_sub(self.center.0),
            y.saturating_sub(self.center.1),
        );
        let u = nearest(along, DIV);
        let v = nearest(down, DIV);
        let side = self.equation(u, v);
        if side.is_lt() {
            return !left;
        }
        if side.is_eq() && left {
            return false;
        }
        let first = u.saturating_mul(self.inverse.cos);
        let second = v.saturating_mul(self.inverse.sin);
        // A negative x derivative places the point before both crossings,
        // or exactly at the included left edge when the equation is equal.
        negative_sum(first, self.width_squared, second, self.height_squared)
    }

    fn equation(self, u: i128, v: i128) -> Ordering {
        let Some(rest) = self.height_squared.checked_sub(squared(v)) else {
            return Ordering::Greater;
        };
        compare(squared(u), self.width_squared, rest, self.height_squared)
    }
}

// Sign of a/b + c/d without multiplying the two squared diameters.
fn negative_sum(a: i128, b: u128, c: i128, d: u128) -> bool {
    match (a < 0, c < 0) {
        (true, true) => true,
        (false, false) => false,
        (true, false) => compare(a.unsigned_abs(), b, c.unsigned_abs(), d).is_gt(),
        (false, true) => compare(a.unsigned_abs(), b, c.unsigned_abs(), d).is_lt(),
    }
}
