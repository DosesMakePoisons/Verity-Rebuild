//! Studio's private, whole-number preview of a turn about the placement center.
//! Start from the authored angle and original coordinates on every preview.
//! Used by: shape outlines and connection points. No transformed coordinates are baked into a document.
use super::{Cell, ResultOf};
use verity_numbers::{angle::Angle, length::Length, quarter_turn::QuarterTurns};

pub(super) const RANGE: &str = "The rotated outline extends beyond the page grid.";
pub(super) const UNIT: i128 = 1_000_000_000_000_000_000;
const QUARTER: i64 = 90_000_000_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Turn {
    pub sin: i128,
    pub cos: i128,
}

// All divisors here are positive. Round intermediate values halfway away
// from zero. The grid placement rule is applied separately in position().
pub(super) fn nearest(n: i128, d: i128) -> i128 {
    let half = d.saturating_div(2);
    n.saturating_add(n.signum().saturating_mul(half))
        .checked_div(d)
        .unwrap_or_default()
}

fn term(previous: i128, square: i128, divisor: i128) -> i128 {
    nearest(
        previous.saturating_mul(square).saturating_neg(),
        UNIT.saturating_mul(divisor),
    )
}

// Reduce first to at most 45 degrees. Fixed-point Taylor evaluation through
// terms 24 and 25 gives a deterministic preview without host floating point.
fn folded(rest: i64) -> Turn {
    const PI: i128 = 3_141_592_653_589_793_238;
    let radians = nearest(i128::from(rest).saturating_mul(PI), 180_000_000_000);
    let square = nearest(radians.saturating_mul(radians), UNIT);
    let (mut odd, mut even) = (radians, UNIT);
    let (mut sin, mut cos) = (odd, even);
    for degree in (2_i128..=24).step_by(2) {
        odd = term(odd, square, degree.saturating_mul(degree.saturating_add(1)));
        even = term(
            even,
            square,
            degree.saturating_mul(degree.saturating_sub(1)),
        );
        sin = sin.saturating_add(odd);
        cos = cos.saturating_add(even);
    }
    Turn { sin, cos }
}

impl Turn {
    pub(super) fn new(angle: Angle) -> Self {
        if let Some(quarter) = angle.quarter_turns() {
            return match quarter {
                QuarterTurns::Zero => Self { sin: 0, cos: UNIT },
                QuarterTurns::One => Self { sin: UNIT, cos: 0 },
                QuarterTurns::Two => Self { sin: 0, cos: -UNIT },
                QuarterTurns::Three => Self { sin: -UNIT, cos: 0 },
            };
        }
        let quarter = angle
            .count()
            .saturating_add(45_000_000_000)
            .div_euclid(QUARTER);
        let rest = angle
            .count()
            .saturating_sub(quarter.saturating_mul(QUARTER));
        let Self { sin, cos } = folded(rest);
        match quarter.rem_euclid(4) {
            0 => Self { sin, cos },
            1 => Self {
                sin: cos,
                cos: sin.saturating_neg(),
            },
            2 => Self {
                sin: sin.saturating_neg(),
                cos: cos.saturating_neg(),
            },
            _ => Self {
                sin: cos.saturating_neg(),
                cos: sin,
            },
        }
    }

    // Vectors are twice a page offset to retain half-grid centers.
    pub(super) fn vector(self, dx: i64, dy: i64) -> (i128, i128) {
        let (x, y) = (i128::from(dx), i128::from(dy));
        (
            x.saturating_mul(self.cos)
                .saturating_sub(y.saturating_mul(self.sin)),
            x.saturating_mul(self.sin)
                .saturating_add(y.saturating_mul(self.cos)),
        )
    }

    pub(super) fn vertex(
        self,
        frame: Cell,
        vertex: crate::code::picture_trial::Vertex,
    ) -> ResultOf<(Length, Length)> {
        let x = frame.left.plus(vertex.x.result()).map_err(|_| RANGE)?;
        let y = frame.top.plus(vertex.y.result()).map_err(|_| RANGE)?;
        self.point(frame, (x, y))
    }

    pub(super) fn point(self, frame: Cell, (x, y): (Length, Length)) -> ResultOf<(Length, Length)> {
        let (cx, cy) = frame.center_twice();
        let dx = x.count().saturating_mul(2).saturating_sub(cx);
        let dy = y.count().saturating_mul(2).saturating_sub(cy);
        let (along, down) = self.vector(dx, dy);
        Ok((position(cx, along)?, position(cy, down)?))
    }
}

fn position(center: i64, offset: i128) -> ResultOf<Length> {
    let value = i128::from(center)
        .saturating_mul(UNIT)
        .saturating_add(offset);
    // A quarter turn can put both parallel edges on half steps. Snap both
    // toward the next grid line to preserve the width and half-open membership.
    let step = UNIT.saturating_mul(2);
    let count = value.saturating_add(UNIT).div_euclid(step);
    Length::new(i64::try_from(count).map_err(|_| RANGE)?).map_err(|_| RANGE)
}

impl Cell {
    pub(super) fn center_twice(self) -> (i64, i64) {
        (
            self.left.count().saturating_add(self.right.count()),
            self.top.count().saturating_add(self.bottom.count()),
        )
    }

    pub(super) fn quarter_box(self, turn: Turn) -> ResultOf<Self> {
        let (a, b) = turn.point(self, (self.left, self.top))?;
        let (c, d) = turn.point(self, (self.right, self.bottom))?;
        Ok(Self {
            left: a.min(c),
            right: a.max(c),
            top: b.min(d),
            bottom: b.max(d),
        })
    }
}
