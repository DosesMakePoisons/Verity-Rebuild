//! Horizontal runs for exact boxes and sampled curved previews. Cells include their top and
//! left edges. A shared edge has no area and disappears inside a union.
//! Used by: compound shapes, overlap and negative space queries.
#[path = "bezier.rs"]
mod bezier;
pub use bezier::BezierHandles;
#[path = "joined.rs"]
mod joined;
pub use joined::{HandleEnd, HandleMode, JoinedEdge, JoinedOutline, JoinedVertex, OutlineEdit};
#[path = "bridge.rs"]
mod bridge;
#[path = "selection.rs"]
mod selection;
pub use selection::{PartSelection, ShapePart};
#[path = "fit.rs"]
mod fit;
#[path = "outline.rs"]
mod outline;
#[path = "sampling.rs"]
mod sampling;
#[path = "section.rs"]
mod section;
#[path = "tilt.rs"]
mod tilt;
#[path = "turn.rs"]
mod turn;
use super::{Boolean, ResultOf};
use crate::code::picture_trial::{Picture, ShapeKind};
use outline::Part;
use std::collections::{BTreeMap, BTreeSet};
use verity_numbers::length::Length;

/// A filled rectangular part of a region. Used by: read-only geometry previews.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cell {
    /// First horizontal position.
    pub left: Length,
    /// First vertical position.
    pub top: Length,
    /// Exclusive right boundary.
    pub right: Length,
    /// Exclusive bottom boundary.
    pub bottom: Length,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Run {
    left: Length,
    right: Length,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Band {
    top: Length,
    bottom: Length,
    runs: Vec<Run>,
}

/// A filled area, possibly empty, disconnected or containing holes.
/// Used by: reversible shape combinations and measurements.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Region {
    bands: Vec<Band>,
    // Preserve the outline independently of the measurement strips.
    outline: Vec<Part>,
    estimated: bool,
}

impl Picture {
    pub(in super::super) fn supports_boolean(&self) -> bool {
        self.shape.is_some()
    }
}

impl Cell {
    fn placement(picture: &Picture) -> ResultOf<Self> {
        if !picture.supports_boolean() {
            return Err(
                "Choose a shape in this draft. Imported pictures have no editable outline.",
            );
        }
        let right = picture
            .left
            .plus(picture.width)
            .map_err(|_| "The right edge is outside the grid.")?;
        let bottom = picture
            .top
            .plus(picture.height)
            .map_err(|_| "The bottom edge is outside the grid.")?;
        Ok(Self {
            left: picture.left,
            top: picture.top,
            right,
            bottom,
        })
    }
}

impl Region {
    pub(super) fn frame(picture: &Picture) -> ResultOf<Self> {
        let frame = Cell::placement(picture)?;
        let rotation = turn::Turn::new(picture.rotation);
        if matches!(picture.shape, Some(ShapeKind::Circle | ShapeKind::Ellipse)) {
            return Self::sample_oval(picture, frame, rotation);
        }
        if picture.rotation.quarter_turns().is_some()
            && picture.corner == Length::ZERO
            && !picture.has_moved_vertices()
        {
            return Ok(Self::from_cell(frame.quarter_box(rotation)?));
        }
        Self::sample_box(picture, frame, rotation)
    }

    pub(in super::super) fn from_cell(cell: Cell) -> Self {
        let run = Run {
            left: cell.left,
            right: cell.right,
        };
        Self {
            bands: vec![Band {
                top: cell.top,
                bottom: cell.bottom,
                runs: vec![run],
            }],
            ..Self::default()
        }
    }

    /// Whether the measurements use sampled spans. Used by: inspector approximation labels.
    pub fn measurements_are_estimates(&self) -> bool {
        self.estimated
    }

    /// Disjoint measurement cells in reading order. Curves and sloped edges use sampled strips.
    /// Used by: area, gap and fit previews.
    pub fn cells(&self) -> impl Iterator<Item = Cell> + '_ {
        self.bands.iter().flat_map(|band| {
            band.runs.iter().map(|run| Cell {
                top: band.top,
                bottom: band.bottom,
                left: run.left,
                right: run.right,
            })
        })
    }

    /// The smallest box enclosing the measurement cells, if any. Used by: selection bounds.
    pub fn bounds(&self) -> Option<Cell> {
        self.cells().reduce(|a, b| Cell {
            top: a.top.min(b.top),
            bottom: a.bottom.max(b.bottom),
            left: a.left.min(b.left),
            right: a.right.max(b.right),
        })
    }

    // The outer points of a rotated diamond can fall between measurement
    // rows. Include the actual outline extrema before fitting a repeat.
    pub(in super::super) fn artwork_bounds(&self) -> ResultOf<Option<Cell>> {
        let Some(mut frame) = self.bounds() else {
            return Ok(None);
        };
        if let [Part::Boundary(edges)] = self.outline.as_slice() {
            edges.iter().try_for_each(|e| e.expand_bounds(&mut frame))?;
        }
        Ok(Some(frame))
    }

    /// Test the turned outline directly, including arcs and moved vertices.
    /// Used by: selection and hole checks.
    pub fn contains(&self, x: Length, y: Length) -> bool {
        if self.outline.is_empty() {
            return self.at(y).iter().any(|run| x >= run.left && x < run.right);
        }
        self.inside_outline(x, y)
    }

    fn at(&self, y: Length) -> &[Run] {
        let index = self.bands.partition_point(|band| band.bottom <= y);
        self.bands
            .get(index)
            .filter(|band| band.top <= y)
            .map_or(&[], |band| &band.runs)
    }

    fn push(&mut self, top: Length, bottom: Length, runs: Vec<Run>) {
        if runs.is_empty() {
            return;
        }
        if let Some(last) = self.bands.last_mut()
            && last.bottom == top
            && last.runs == runs
        {
            last.bottom = bottom;
            return;
        }
        self.bands.push(Band { top, bottom, runs });
    }

    pub(in super::super) fn translate(&mut self, dx: Length, dy: Length) -> ResultOf<()> {
        self.translate_outline(dx, dy)?;
        let shift = |x: Length, delta| {
            x.plus(delta)
                .map_err(|_| "The merged shape would leave the grid.")
        };
        for band in &mut self.bands {
            band.top = shift(band.top, dy)?;
            band.bottom = shift(band.bottom, dy)?;
            band.translate(dx)?;
        }
        Ok(())
    }

    /// Apply a Boolean to two regions. Subtract removes the second from the first.
    /// Used by: shape operations and coverage queries.
    /// # Errors
    /// Refuse an excessively fragmented preview.
    pub fn combine(&self, operation: Boolean, other: &Self) -> ResultOf<Self> {
        let cuts: BTreeSet<_> = self
            .bands
            .iter()
            .chain(&other.bands)
            .flat_map(|band| [band.top, band.bottom])
            .collect();
        let mut result = Self::default();
        let mut budget = 65_536_usize;
        for (&top, &bottom) in cuts.iter().zip(cuts.iter().skip(1)) {
            let runs = combine_runs(self.at(top), other.at(top), operation);
            budget = budget
                .checked_sub(runs.len())
                .ok_or("This result has too many pieces to preview. Select fewer shapes.")?;
            result.push(top, bottom, runs);
        }
        result.estimated = self.estimated || other.estimated;
        result.outline = self.join_outlines(operation, other)?;
        Ok(result)
    }
}

impl Band {
    fn translate(&mut self, dx: Length) -> ResultOf<()> {
        let shift = |x: Length| {
            x.plus(dx)
                .map_err(|_| "The merged shape would leave the grid.")
        };
        for run in &mut self.runs {
            run.left = shift(run.left)?;
            run.right = shift(run.right)?;
        }
        Ok(())
    }
}

// Both sources can start or stop at the same coordinate. Toggle both before
// deciding whether the result starts or ends there.
fn combine_runs(a: &[Run], b: &[Run], operation: Boolean) -> Vec<Run> {
    let mut events = BTreeMap::<Length, u8>::new();
    for (source, mask) in [(a, 1), (b, 2)] {
        for run in source {
            *events.entry(run.left).or_default() ^= mask;
            *events.entry(run.right).or_default() ^= mask;
        }
    }
    let mut active = 0;
    let mut start = None;
    let mut runs = Vec::new();
    for (x, toggles) in events {
        active ^= toggles;
        let inside = operation.includes(active & 1 != 0, active & 2 != 0);
        if inside && start.is_none() {
            start = Some(x);
        } else if !inside && let Some(left) = start.take() {
            runs.push(Run { left, right: x });
        }
    }
    runs
}
