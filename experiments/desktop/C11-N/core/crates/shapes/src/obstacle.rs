//! Prepare each independent object once, then intersect its clear runs per page band.
//! Used by: text wrapping.
use super::{
    Chain, Coverage, Failure, Fill, Packed, Path, Point, QueryError, Region, Run, Strip,
    strip::{count, grid},
};
use verity_numbers::{length::Length, rounding::Loss};
fn exact(loss: Loss) -> bool {
    matches!(loss, Loss::Exact(v) if v.top() == 0)
}
/// Preparation never silently drops a contour.
/// Used by: obstacle construction.
#[derive(Debug, PartialEq, Eq)]
pub enum WrapError {
    /// The transform could not certify a point.
    Transform(Failure),
    /// Unexpected intermediate rounding invalidates the one-cell bound.
    Intermediate,
    /// A negative stroke or gap is invalid.
    Negative,
    /// Obstacle contours must be closed.
    Open,
}

#[derive(Default)]
struct Projection {
    guard: bool,
    vertical: Option<Run>,
    curved: bool,
}
impl Projection {
    fn ring(&mut self, path: Path<'_>, chain: &Chain<'_>) -> Result<Packed, WrapError> {
        if !path.is_closed() {
            return Err(WrapError::Open);
        }
        let mut ring = Packed::from_path(path);
        self.curved |= ring.curved();
        for point in ring.coordinates() {
            self.place(point, chain)?;
        }
        Ok(ring)
    }
    fn place(&mut self, p: &mut Point, chain: &Chain<'_>) -> Result<(), WrapError> {
        let q = chain.place(*p).map_err(WrapError::Transform)?;
        if !q.steps.is_empty() {
            return Err(WrapError::Intermediate);
        }
        // Nearest rounding moves every control at most half a grid unit per axis.
        self.guard |= q
            .exact_walk
            .is_none_or(|(x, y)| !exact(x.lost()) || !exact(y.lost()));
        *p = Point::new(q.point.x, q.point.y);
        let span = self.vertical.get_or_insert(Run {
            left: p.y,
            right: p.y,
        });
        span.left = span.left.min(p.y);
        span.right = span.right.max(p.y);
        Ok(())
    }
}
/// One projected compound outline. Different objects never cancel each other's fill.
/// Used by: page strip queries.
pub struct Obstacle {
    rings: Vec<Packed>,
    vertical: Option<Run>,
    curved: bool,
    fill: Fill,
    pad: i128,
}

impl Obstacle {
    /// Prepare for reuse across bands. Stroke is a centered round-join width in page
    /// units. Clearance is also in page units. Square expansion encloses round offsets.
    /// For miters supply the expanded outline instead. Retain the source separately.
    /// # Errors
    /// Rejects open paths, negative distances or uncertified placements.
    #[expect(
        clippy::too_many_arguments,
        reason = "Two independent page distances and one outline with fill and transform"
    )]
    pub fn new(
        paths: &[Path<'_>],
        fill: Fill,
        chain: &Chain<'_>,
        stroke: Length,
        gap: Length,
    ) -> Result<Self, WrapError> {
        if stroke < Length::ZERO || gap < Length::ZERO {
            return Err(WrapError::Negative);
        }
        let mut projection = Projection::default();
        let rings = paths
            .iter()
            .map(|&p| projection.ring(p, chain))
            .collect::<Result<Vec<_>, _>>()?;
        let radius = count(stroke).strict_add(1).div_euclid(2);
        Ok(Self {
            rings,
            vertical: projection.vertical,
            curved: projection.curved,
            fill,
            pad: radius
                .strict_add(count(gap))
                .strict_add(i128::from(projection.guard)),
        })
    }

    fn exclude(&self, strip: Strip, result: &mut Coverage) -> Result<(), QueryError> {
        result.enclosed_curve |= self.curved;
        let expand = |r: Run| -> Result<Run, QueryError> {
            Ok(Run {
                left: grid(count(r.left).strict_sub(self.pad))?,
                right: grid(count(r.right).strict_add(self.pad))?,
            })
        };
        let outer = Strip {
            width: expand(strip.width)?,
            height: expand(strip.height)?,
        };
        // All points of a Bezier lie inside the control hull. Validate expansion
        // first so a far object cannot hide a coordinate-range refusal.
        if self.vertical.is_none_or(|v| disjoint(v, outer.height)) {
            return Ok(());
        }
        let paths = self
            .rings
            .iter()
            .map(|p| (p.start(), p.is_closed(), p.pieces()));
        let mut c = super::strip::sweep(outer, paths, self.fill, Region::Outside)?;
        for r in &mut c.runs {
            // Compare before converting a possibly empty interval back to Length.
            let l = count(r.left).strict_add(self.pad);
            let h = count(r.right).strict_sub(self.pad);
            r.left = grid(l.min(count(strip.width.right)))?;
            r.right = grid(h.max(count(strip.width.left)))?;
        }
        // The intersection below discards collapsed gaps.
        result.runs = intersect(&result.runs, &c.runs);
        Ok(())
    }
}
impl Strip {
    /// Interpret this band in page units and return room clear of every object.
    /// Touching is allowed. An empty list leaves the full width.
    /// # Errors
    /// Rejects an empty band or expansion beyond the coordinate range.
    pub fn around(self, objects: &[Obstacle]) -> Result<Coverage, QueryError> {
        let mut result = self.available(&[], Fill::EvenOdd, Region::Outside)?;
        for object in objects {
            object.exclude(self, &mut result)?;
        }
        Ok(result)
    }
}
fn intersect(mut a: &[Run], mut b: &[Run]) -> Vec<Run> {
    let mut out = Vec::new();
    while let ([x, xs @ ..], [y, ys @ ..]) = (a, b) {
        let left = x.left.max(y.left);
        let right = x.right.min(y.right);
        if left < right {
            out.push(Run { left, right });
        }
        if x.right <= y.right {
            a = xs;
        } else {
            b = ys;
        }
    }
    out
}

fn disjoint(span: Run, band: Run) -> bool {
    span.right <= band.left || span.left >= band.right
}
#[cfg(test)]
#[path = "../tests/internal/disjoint.rs"]
mod checks;
