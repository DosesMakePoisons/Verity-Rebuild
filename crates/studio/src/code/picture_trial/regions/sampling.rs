//! Measurement preview only. Put more strips near the poles of each ellipse
//! and split again at every vertex. Keep the original edges for Boolean queries.
//! Used by: region cells, area, gap, hole and fit estimates.
#[path = "corners.rs"]
mod corners;
use super::{Cell, Part, Picture, Region, ResultOf, Run, section::Edge, tilt::Tilt, turn::Turn};
use crate::code::picture_trial::{Side, geometry::SCALE};
use std::collections::BTreeSet;
use verity_numbers::quarter_turn::QuarterTurns;
use verity_numbers::{length::Length, ratio::Ratio};

const RANGE: &str = "This outline reaches beyond the grid.";
const COMPLEX: &str = "There are too many crossings to preview. Use fewer vertices.";

#[derive(Default)]
struct Outline {
    edges: Vec<Edge>,
    cuts: BTreeSet<Length>,
}

impl Region {
    // A bridge is a small closed path in page space. Retain the exact grid
    // endpoints for later queries, independently of the sloped area estimate.
    pub(super) fn polygon(points: &[(Length, Length)]) -> ResultOf<Self> {
        let mut outline = Outline::default();
        let mut previous = *points.last().ok_or("Select two parts to connect.")?;
        for &point in points {
            outline.edges.extend(Edge::line(previous, point));
            previous = point;
        }
        outline.measure()
    }

    pub(super) fn joined(edges: Vec<Edge>) -> ResultOf<Self> {
        let mut outline = Outline::default();
        let estimated = edges.iter().any(|e| e.curved() || e.sloped());
        // Concentrate strips near cubic turns and ellipse poles. Bound
        // the sampling work when many arcs have the same vertical range.
        let ranges: BTreeSet<_> = edges.iter().filter_map(Edge::curve_range).collect();
        let count = i64::try_from(ranges.len()).map_err(|_| COMPLEX)?;
        let steps = 768_i64.checked_div(count).unwrap_or_default().clamp(1, 192);
        for range in ranges {
            let height = range.1.minus(range.0).map_err(|_| RANGE)?;
            outline.sample_curve(range, height, (2, steps))?;
        }
        outline.edges = edges;
        let mut shape = outline.measure()?;
        if shape.bands.is_empty() {
            return Err("Leave some area inside this shape.");
        }
        shape.estimated = estimated;
        Ok(shape)
    }

    pub(super) fn sample_box(picture: &Picture, frame: Cell, turn: Turn) -> ResultOf<Self> {
        let mut outline = Outline::default();
        outline.sides(picture, (frame, turn))?;
        if picture.corner != Length::ZERO {
            outline.corners(frame, picture.corner, turn)?;
        }
        outline.measure()
    }

    pub(super) fn sample_oval(picture: &Picture, frame: Cell, turn: Turn) -> ResultOf<Self> {
        let mut outline = Outline::default();
        let quarter = picture.rotation.quarter_turns();
        let same = picture.width == picture.height
            || matches!(quarter, Some(QuarterTurns::Zero | QuarterTurns::Two));
        let aligned = picture.width.count().rem_euclid(2) == picture.height.count().rem_euclid(2);
        let bounds = if same {
            outline.oval(frame);
            frame
        } else if quarter.is_some() && aligned {
            let swapped = frame.quarter_box(turn)?;
            outline.oval(swapped);
            swapped
        } else {
            let ellipse = Tilt::new(frame, turn)?;
            outline
                .edges
                .extend([Edge::tilted(ellipse, true), Edge::tilted(ellipse, false)]);
            ellipse.bounds
        };
        let height = bounds.bottom.minus(bounds.top).map_err(|_| RANGE)?;
        outline.curve_cuts(bounds, height, 2)?;
        outline.measure()
    }
}

impl Outline {
    fn oval(&mut self, frame: Cell) {
        for left in [true, false] {
            self.edges
                .push(Edge::arc(frame, left, frame.top, frame.bottom));
        }
    }

    fn curve_cuts(&mut self, frame: Cell, extent: Length, divisor: i64) -> ResultOf<()> {
        self.sample_curve((frame.top, frame.bottom), extent, (divisor, 192))
    }

    fn sample_curve(
        &mut self,
        (top, bottom): (Length, Length),
        extent: Length,
        (divisor, steps): (i64, i64),
    ) -> ResultOf<()> {
        // The square spacing keeps the error at the tips small. Mirror the same
        // cut at both ends so symmetric shapes remain symmetric on an odd grid.
        let denominator = steps.saturating_pow(2).saturating_mul(divisor);
        // One central strip at the widest part keeps even a tangent edge measurable.
        let half = extent.count().checked_div(divisor).ok_or(RANGE)?;
        let near = if extent.count().rem_euclid(divisor) == 0 {
            half.saturating_sub(1)
        } else {
            half
        };
        let offset = Length::new(near).map_err(|_| RANGE)?;
        self.cuts.insert(top.plus(offset).map_err(|_| RANGE)?);
        self.cuts.insert(bottom.minus(offset).map_err(|_| RANGE)?);
        for i in 0..steps {
            let delta = Ratio::new(i.saturating_pow(2), denominator)
                .and_then(|part| extent.scale(part, SCALE))
                .map_err(|_| RANGE)?
                .result();
            self.cuts.insert(top.plus(delta).map_err(|_| RANGE)?);
            self.cuts.insert(bottom.minus(delta).map_err(|_| RANGE)?);
        }
        Ok(())
    }

    fn side(&mut self, picture: &Picture, side: Side, (frame, turn): (Cell, Turn)) -> ResultOf<()> {
        let page = |point| turn.vertex(frame, point);
        // A deleted stroke segment still belongs to the closed fill boundary.
        for segment in picture.fill_segments(side)? {
            self.edges
                .extend(Edge::line(page(segment.start)?, page(segment.end)?));
        }
        Ok(())
    }

    fn sides(&mut self, picture: &Picture, placement: (Cell, Turn)) -> ResultOf<()> {
        let diameter = picture.corner.plus(picture.corner).map_err(|_| RANGE)?;
        let sides = [
            (Side::Top, picture.width),
            (Side::Bottom, picture.width),
            (Side::Left, picture.height),
            (Side::Right, picture.height),
        ];
        for (side, _) in sides.into_iter().filter(|&(_, span)| span != diameter) {
            self.side(picture, side, placement)?;
        }
        Ok(())
    }

    fn add_cuts(&mut self) -> ResultOf<()> {
        self.cuts
            .extend(self.edges.iter().flat_map(|edge| [edge.top, edge.bottom]));
        let top = *self.cuts.first().ok_or("This outline has no area.")?;
        let bottom = *self.cuts.last().ok_or("This outline has no area.")?;
        let height = bottom.minus(top).map_err(|_| RANGE)?;
        // Sample sloped segments, keeping every authored vertex as a row boundary.
        if !self.edges.iter().any(|edge| edge.sloped()) {
            return Ok(());
        }
        for n in 1..256 {
            let y = Ratio::new(n, 256)
                .and_then(|part| height.scale(part, SCALE))
                .and_then(|v| top.plus(v.result()))
                .map_err(|_| RANGE)?;
            self.cuts.insert(y);
        }
        Ok(())
    }

    fn measure(mut self) -> ResultOf<Region> {
        self.add_cuts()?;
        self.edges.sort_by_key(|edge| edge.top);
        let mut pending = self.edges.as_slice();
        let mut active = Vec::<Edge>::new();
        let mut result = Region::default();
        let mut budget = 131_072_usize;
        for (&top, &bottom) in self.cuts.iter().zip(self.cuts.iter().skip(1)) {
            active.retain(|edge| edge.bottom > top);
            let count = pending.partition_point(|edge| edge.top <= top);
            let (new, rest) = pending.split_at(count);
            active.extend_from_slice(new);
            pending = rest;
            budget = budget.checked_sub(active.len()).ok_or(COMPLEX)?;
            let y = top.count().saturating_add(bottom.count());
            result.push(top, bottom, runs(&active, y)?);
        }
        result.outline.push(Part::Boundary(self.edges));
        result.estimated = true;
        Ok(result)
    }
}

fn runs(active: &[Edge], y: i64) -> ResultOf<Vec<Run>> {
    pair_crossings(active.iter().map(|edge| edge.crossing(y)))
}

pub(super) fn pair_crossings(points: impl Iterator<Item = ResultOf<Length>>) -> ResultOf<Vec<Run>> {
    let mut xs = BTreeSet::new();
    for crossing in points {
        let x = crossing?;
        if !xs.insert(x) {
            xs.remove(&x);
        }
    }
    let mut result = Vec::new();
    let mut crossings = xs.into_iter();
    while let Some(left) = crossings.next() {
        let right = crossings.next().ok_or("The fill boundary is open.")?;
        result.push(Run { left, right });
    }
    Ok(result)
}
