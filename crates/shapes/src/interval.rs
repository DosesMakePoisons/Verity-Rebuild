//! Outward intervals for general transforms and curve evaluation. Each basic inexact
//! operation expands to adjacent binary64 values. Non-finite endpoints are refused.
//! Used by: transform and bounds.

#![expect(
    clippy::float_arithmetic,
    reason = "Directed enclosures live only in this module"
)]
#![expect(
    clippy::float_cmp,
    reason = "Only exact binary identities may skip interval expansion"
)]
use super::{Failure, Level};
use verity_numbers::{
    double,
    length::Length,
    ratio::Ratio,
    rounding::{Cause, Direction, Rounding},
};

#[derive(Clone, Copy, Debug)]
pub(crate) struct Band(pub(crate) f64, pub(crate) f64);

fn small(x: f64, y: f64) -> f64 {
    if x.total_cmp(&y).is_lt() { x } else { y }
}
fn large(x: f64, y: f64) -> f64 {
    if x.total_cmp(&y).is_gt() { x } else { y }
}

fn sum(x: f64, y: f64, upper: bool) -> f64 {
    let s = x + y;
    let b = s - x;
    let lost = (x - (s - b)) + (y - b);
    if upper && lost > 0.0 {
        s.next_up()
    } else if !upper && lost < 0.0 {
        s.next_down()
    } else {
        s
    }
}

impl Band {
    pub(crate) const ZERO: Self = Self(0.0, 0.0);
    const ONE: Self = Self(1.0, 1.0);

    #[expect(
        clippy::cast_precision_loss,
        clippy::as_conversions,
        reason = "Integers outside the exact binary64 range are explicitly enclosed"
    )]
    fn integer(n: i64) -> Self {
        let f = n as f64;
        if n.unsigned_abs() <= 9_007_199_254_740_992 {
            Self(f, f)
        } else {
            Self(f.next_down(), f.next_up())
        }
    }
    pub(crate) fn length(v: Length) -> Self {
        Self::integer(v.count())
    }
    fn ratio(r: Ratio) -> Self {
        if r.bottom().unsigned_abs().is_power_of_two()
            && r.top().unsigned_abs() <= 9_007_199_254_740_992
        {
            let v = Self::integer(r.top()).0 / Self::integer(r.bottom()).0;
            Self(v, v)
        } else if r.bottom() == 1 {
            Self::integer(r.top())
        } else {
            Self::integer(r.top()).div(Self::integer(r.bottom()))
        }
    }
    fn check(self) -> Result<Self, Failure> {
        if self.0 <= self.1 && self.0 >= -1.0e150 && self.1 <= 1.0e150 {
            Ok(self)
        } else {
            Err(Failure::Range)
        }
    }
    pub(crate) fn join(self, b: Self) -> Self {
        Self(small(self.0, b.0), large(self.1, b.1))
    }
    pub(crate) fn plus(self, b: Self) -> Self {
        Self(sum(self.0, b.0, false), sum(self.1, b.1, true))
    }
    pub(crate) fn neg(self) -> Self {
        Self(-self.1, -self.0)
    }
    fn mul(self, b: Self) -> Self {
        if self.0 == 0.0 && self.1 == 0.0 || b.0 == 0.0 && b.1 == 0.0 {
            return Self::ZERO;
        }
        if self.0 == 1.0 && self.1 == 1.0 {
            return b;
        }
        if b.0 == 1.0 && b.1 == 1.0 {
            return self;
        }
        if self.0 == -1.0 && self.1 == -1.0 {
            return b.neg();
        }
        if b.0 == -1.0 && b.1 == -1.0 {
            return self.neg();
        }
        let p = self.0 * b.0;
        if self.0 == self.1 && b.0 == b.1 && p.is_normal() && (power(self.0) || power(b.0)) {
            return Self(p, p);
        }
        let (ll, lh, hl, hh) = (self.0 * b.0, self.0 * b.1, self.1 * b.0, self.1 * b.1);
        Self(
            small(small(ll, lh), small(hl, hh)).next_down(),
            large(large(ll, lh), large(hl, hh)).next_up(),
        )
    }
    // Divisors are positive factorial factors, ratio denominators or folded skew cosines.
    fn div(self, b: Self) -> Self {
        self.mul(Self((1.0 / b.1).next_down(), (1.0 / b.0).next_up()))
    }
    pub(crate) fn half(self) -> Self {
        let a = self.0 * 0.5;
        let b = self.1 * 0.5;
        Self(
            if a + a == self.0 { a } else { a.next_down() },
            if b + b == self.1 { b } else { b.next_up() },
        )
    }
    pub(crate) fn mid(self, b: Self) -> Self {
        self.plus(b).half()
    }
    pub(crate) fn within(self, b: Self) -> bool {
        self.0 >= b.0 && self.1 <= b.1
    }
    pub(crate) fn clipped_radius(self, other: Self) -> Self {
        Self(small(self.0, other.0), small(self.1, other.1))
    }
    pub(crate) fn outward(self, origin: Length) -> Result<(Length, Length), Failure> {
        self.check()?;
        Ok((
            round(self.0, origin, Direction::Down)?,
            round(self.1, origin, Direction::Up)?,
        ))
    }
    pub(crate) fn nearest(self, origin: Length) -> Result<Length, Failure> {
        self.check()?;
        let a = round(self.0, origin, Direction::Nearest)?;
        if a == round(self.1, origin, Direction::Nearest)? {
            Ok(a)
        } else {
            Err(Failure::Uncertain)
        }
    }
}

// From 2^53 up to 2^54, the distance is an exact even integer. Halving it
// lets Numbers handle origin cancellation without first making an invalid length.
fn round(v: f64, origin: Length, direction: Direction) -> Result<Length, Failure> {
    let how = Rounding {
        direction,
        cause: Cause::ParentGrid,
    };
    let one = Ratio::new(1, 1)?;
    if v.abs() >= 9_007_199_254_740_992.0 {
        let half = double::length_from_bits((v * 0.5).to_bits(), one, how)?.result();
        return Ok(half.plus(origin)?.plus(half)?);
    }
    Ok(double::length_from_bits(v.to_bits(), one, how)?
        .result()
        .plus(origin)?)
}

// Fold the integer angle before introducing pi. Taylor through degrees 25 and 24.
// For |x| < 0.786 the first omitted terms are both smaller than 1e-28.
fn trig(angle: i64) -> (Band, Band) {
    let quarter = 90_000_000_000_i64;
    let quadrant = angle.saturating_add(45_000_000_000).div_euclid(quarter);
    let rest = angle.saturating_sub(quadrant.saturating_mul(quarter));
    let (mut s, mut c) = (Band::ZERO, Band::ONE);
    if rest != 0 {
        let pi = std::f64::consts::PI;
        let x = Band::integer(rest)
            .mul(Band(pi.next_down(), pi.next_up()))
            .div(Band::integer(180_000_000_000));
        let square = x.mul(x).neg();
        let (mut sine_term, mut cosine_term) = (x, Band::ONE);
        s = x;
        for step in 1..=12_i64 {
            let degree = step.saturating_mul(2);
            sine_term = sine_term.mul(square).div(Band::integer(
                degree.saturating_mul(degree.saturating_add(1)),
            ));
            cosine_term = cosine_term.mul(square).div(Band::integer(
                degree.saturating_mul(degree.saturating_sub(1)),
            ));
            s = s.plus(sine_term);
            c = c.plus(cosine_term);
        }
        let tail = remainder();
        s = s.plus(tail);
        c = c.plus(tail);
        // Exact (N6). By Niven's theorem the halves are the only other rational
        // sines in this range.
        s = match rest {
            30_000_000_000 => Band(0.5, 0.5),
            -30_000_000_000 => Band(-0.5, -0.5),
            _ => s,
        };
    }
    match quadrant.rem_euclid(4) {
        0 => (s, c),
        1 => (c, s.neg()),
        2 => (s.neg(), c.neg()),
        _ => (c.neg(), s),
    }
}

// The tangent of a skew. At ±45 degrees it is exactly ±1 (N6).
// Refused when the cosine band does not lie above zero.
// Used by: `Matrix::then` and `reverse`.
fn tangent(skew: i64) -> Result<Band, Failure> {
    match skew {
        45_000_000_000 => return Ok(Band::ONE),
        -45_000_000_000 => return Ok(Band(-1.0, -1.0)),
        _ => {}
    }
    let (sine, cosine) = trig(skew);
    if cosine.0 <= 0.0 {
        return Err(Failure::Range);
    }
    Ok(sine.div(cosine))
}

#[derive(Clone, Copy)]
pub(crate) struct Matrix {
    a: Band,
    b: Band,
    c: Band,
    d: Band,
    x: Band,
    y: Band,
}
impl Matrix {
    pub(crate) fn prepare(levels: &[Level]) -> Result<Self, Failure> {
        let z = Band::ZERO;
        let mut m = Self {
            a: Band::ONE,
            b: z,
            c: z,
            d: Band::ONE,
            x: z,
            y: z,
        };
        let mut it = levels.iter().peekable();
        while let Some(l) = it.next() {
            m = m.then(l, it.peek().is_some())?;
        }
        Ok(m)
    }
    fn then(self, l: &Level, translate: bool) -> Result<Self, Failure> {
        let zero = Band::ZERO;
        let (sine, cos) = trig(l.angle.count());
        let slope = tangent(l.skew.count())?;
        let (sx, sy) = (Band::ratio(l.x), Band::ratio(l.y));
        let shear = slope.mul(sy);
        let linear = Self {
            a: cos.mul(sx),
            b: sine.mul(sx),
            c: cos.mul(shear).plus(sine.mul(sy).neg()),
            d: sine.mul(shear).plus(cos.mul(sy)),
            x: zero,
            y: zero,
        };
        let horizontal = linear.map(self.a, self.b)?;
        let vertical = linear.map(self.c, self.d)?;
        let (mut x, mut y) = linear.map(self.x, self.y)?;
        if translate {
            x = x.plus(Band::length(l.offset.0)).check()?;
            y = y.plus(Band::length(l.offset.1)).check()?;
        }
        Ok(Self {
            a: horizontal.0,
            b: horizontal.1,
            c: vertical.0,
            d: vertical.1,
            x,
            y,
        })
    }
    pub(crate) fn map(self, x: Band, y: Band) -> Result<(Band, Band), Failure> {
        Ok((
            self.a.mul(x).plus(self.c.mul(y)).plus(self.x).check()?,
            self.b.mul(x).plus(self.d.mul(y)).plus(self.y).check()?,
        ))
    }
    pub(crate) fn oval(
        self,
        x: Band,
        y: Band,
        (w, h): (Band, Band),
    ) -> Result<(Band, Band), Failure> {
        let (cx, cy) = self.map(x, y)?;
        Ok((
            extent(cx, self.a.mul(w), self.c.mul(h))?,
            extent(cy, self.b.mul(w), self.d.mul(h))?,
        ))
    }
}

fn extent(center: Band, x: Band, y: Band) -> Result<Band, Failure> {
    x.check()?;
    y.check()?;
    let square = x.mul(x).plus(y.mul(y));
    let radius = square.1.sqrt().next_up();
    center.plus(Band(-radius, radius)).check()
}

fn remainder() -> Band {
    Band(-1e-28, 1e-28)
}

#[cfg(test)]
#[path = "../tests/internal/interval.rs"]
mod checks;

#[cfg(test)]
#[path = "strict_bits.rs"]
mod strict_bits;

// Reverse each authored level rather than decomposing a rounded product matrix.
pub(crate) fn reverse(
    levels: &[Level],
    target: super::Point<super::Page>,
) -> Result<super::Point, Failure> {
    let (mut x, mut y) = (Band::length(target.x), Band::length(target.y));
    for level in levels.iter().rev() {
        if level.x.top() == 0 || level.y.top() == 0 {
            return Err(Failure::Singular);
        }
        let (sin, cos) = trig(level.angle.count());
        let slope = tangent(level.skew.count())?;
        let dx = x.plus(Band::length(level.offset.0).neg());
        let dy = y.plus(Band::length(level.offset.1).neg());
        let u = cos.mul(dx).plus(sin.mul(dy));
        let v = cos.mul(dy).plus(sin.mul(dx).neg());
        x = u
            .plus(slope.mul(v).neg())
            .mul(Band::ratio(level.x.turn_over()?))
            .check()?;
        y = v.mul(Band::ratio(level.y.turn_over()?)).check()?;
    }
    Ok(super::Point::new(
        x.nearest(Length::ZERO)?,
        y.nearest(Length::ZERO)?,
    ))
}

fn power(v: f64) -> bool {
    v.is_normal() && v.to_bits().trailing_zeros() >= 52
}
