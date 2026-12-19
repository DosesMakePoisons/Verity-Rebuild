//! Prepared local-to-page chain. Only offsets of intermediate levels join the linear result.
//! Used by: bounds and point placement.

use super::{
    Page, Point, exact,
    interval::{Band, Matrix},
};
use verity_numbers::{
    angle::Angle,
    length::Length,
    ratio::Ratio,
    refusal::Refusal,
    rounding::{Direction, Rounded},
    skew::Skew,
};

/// One unit-grid level. Scale, skew along x, turn, then translate.
/// Used by: Chain.
#[derive(Clone, Copy, Debug)]
pub struct Level {
    /// Signed horizontal ratio.
    pub x: Ratio,
    /// Signed vertical ratio.
    pub y: Ratio,
    /// Positive turns take x toward y.
    pub angle: Angle,
    /// Horizontal slant.
    pub skew: Skew,
    /// Offset in the next containing space.
    pub offset: (Length, Length),
}

/// A calculation never substitutes a plausible point for an uncertain one.
/// Used by: Chain.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Failure {
    /// The same refusal as returned by Numbers.
    Number(Refusal),
    /// The intermediate enclosure left the supported range.
    Range,
    /// The endpoints of the enclosure round differently.
    Uncertain,
    /// A zero scale destroys one input dimension.
    Singular,
    /// No verified lattice point at the proposed coordinate.
    OffGrid,
}

impl From<Refusal> for Failure {
    fn from(value: Refusal) -> Self {
        Self::Number(value)
    }
}

/// A working-limit rounding before a scale, in input-axis order.
/// Used by: Placement.
#[derive(Clone, Copy, Debug)]
pub struct Step {
    /// Zero-based index of the level whose exact working failed.
    pub level: usize,
    /// True for the second axis.
    pub vertical: bool,
    /// The rounded count including the prior origin.
    pub rounding: Rounded<Length>,
}

/// Point and evidence. General rotations have an enclosure instead of exact fractional losses.
/// Used by: `Chain::place`.
#[derive(Debug)]
pub struct Placement {
    /// Coordinate on the page.
    pub point: Point<Page>,
    /// Top rounding reports when the chain is upright.
    pub exact_walk: Option<(Rounded<Length>, Rounded<Length>)>,
    /// Intermediate roundings in traversal order.
    pub steps: Vec<Step>,
}

/// Immutable reusable plan, ordered deepest first. An empty chain is the identity.
/// Used by: shape evaluation.
pub struct Chain<'a> {
    pub(crate) levels: &'a [Level],
    pub(crate) matrix: Option<Matrix>,
}

impl<'a> Chain<'a> {
    /// Prepare the general matrix once. Upright points never need floating arithmetic.
    /// # Errors
    /// Returns a range failure if matrix construction exceeds the working range.
    /// Used by: shape evaluation.
    pub fn new(levels: &'a [Level]) -> Result<Self, Failure> {
        let upright = levels
            .iter()
            .all(|l| l.skew.count() == 0 && l.angle.quarter_turns().is_some());
        let matrix = if upright {
            None
        } else {
            Some(Matrix::prepare(levels)?)
        };
        Ok(Self { levels, matrix })
    }

    pub(crate) fn origin(&self) -> (Length, Length) {
        self.levels
            .last()
            .map_or((Length::ZERO, Length::ZERO), |l| l.offset)
    }

    /// Place a point, rounding a local distance before adding the top origin.
    /// # Errors
    /// Refuses uncertain rounding, an out-of-range calculation or a Numbers failure.
    /// Used by: point queries.
    pub fn place(&self, p: Point) -> Result<Placement, Failure> {
        if let Some(matrix) = self.matrix {
            let (x, y) = matrix.map(Band::length(p.x), Band::length(p.y))?;
            let (ox, oy) = self.origin();
            let point = Point::new(x.nearest(ox)?, y.nearest(oy)?);
            Ok(Placement {
                point,
                exact_walk: None,
                steps: Vec::new(),
            })
        } else {
            exact::walk(self.levels, p, Direction::Nearest)
        }
    }

    /// Place a point with a guaranteed conservative outward integer half-width for obstacle envelopes.
    /// Unlike `place`, this never fails with `Failure::Uncertain` when an interval straddles a midpoint.
    pub(crate) fn place_enclosed(&self, p: Point) -> Result<(Point<Page>, i128, bool), Failure> {
        if let Some(matrix) = self.matrix {
            let (x, y) = matrix.map(Band::length(p.x), Band::length(p.y))?;
            let (ox, oy) = self.origin();
            let enclose_axis = |band: Band, origin: Length| -> Result<(Length, i128), Failure> {
                if let Ok(pt) = band.nearest(origin) {
                    return Ok((pt, 1));
                }
                let (lo, hi) = band.outward(origin)?;
                let lo_i = i128::from(lo.count());
                let hi_i = i128::from(hi.count());
                let mid_i = (lo_i.strict_add(hi_i)).div_euclid(2);
                let margin = (hi_i.strict_sub(mid_i)).max(mid_i.strict_sub(lo_i));
                let mid = Length::new(i64::try_from(mid_i).map_err(|_| Failure::Range)?)?;
                Ok((mid, margin))
            };
            let (px, mx) = enclose_axis(x, ox)?;
            let (py, my) = enclose_axis(y, oy)?;
            Ok((Point::new(px, py), mx.max(my), false))
        } else {
            let q = exact::walk(self.levels, p, Direction::Nearest)?;
            let exact_axis = |r: Rounded<Length>| {
                matches!(r.lost(), verity_numbers::rounding::Loss::Exact(v) if v.top() == 0)
            };
            let margin = i128::from(
                q.exact_walk
                    .is_none_or(|(rx, ry)| !exact_axis(rx) || !exact_axis(ry)),
            );
            Ok((q.point, margin, !q.steps.is_empty()))
        }
    }
}

impl Chain<'_> {
    /// Return a candidate for a new local edit only after a forward round trip.
    /// Several points may map to this cell. Never replace stored geometry on read.
    /// # Errors
    /// Refuses singular, ambiguous, out-of-range or off-grid requests.
    pub fn inverse_candidate(&self, target: Point<Page>) -> Result<Point, Failure> {
        let point = super::interval::reverse(self.levels, target)?;
        let check = self.place(point)?;
        if check.point != target || !check.steps.is_empty() {
            return Err(Failure::OffGrid);
        }
        Ok(point)
    }
}
