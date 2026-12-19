//! Space for a new box and enclosed holes are different questions.
//! Used by: the geometry inspector and negative space highlights.
use super::{Band, Boolean, Cell, Region, ResultOf, Run, combine_runs};
use std::collections::{BTreeMap, BTreeSet};
use verity_numbers::length::Length;

const COMPLEX: &str = "Select a smaller area for the fit measurement.";

impl Cell {
    pub(in super::super) fn size(self) -> ResultOf<u128> {
        u128::from(self.right.count().abs_diff(self.left.count()))
            .checked_mul(u128::from(self.bottom.count().abs_diff(self.top.count())))
            .ok_or(COMPLEX)
    }

    /// Width and height, if both fit the page grid. Used by: the fit readout.
    /// # Errors
    /// A selection spanning opposite grid limits can exceed one length.
    pub fn dimensions(self) -> ResultOf<(Length, Length)> {
        let why = "This span is wider or taller than one grid length.";
        Ok((
            self.right.minus(self.left).map_err(|_| why)?,
            self.bottom.minus(self.top).map_err(|_| why)?,
        ))
    }
}

#[derive(Default)]
struct Best {
    area: u128,
    cell: Option<Cell>,
}

impl Best {
    fn consider(&mut self, top: Length, bottom: Length, runs: &[Run]) -> ResultOf<()> {
        for run in runs {
            let cell = Cell {
                left: run.left,
                right: run.right,
                top,
                bottom,
            };
            self.include(cell)?;
        }
        Ok(())
    }

    fn include(&mut self, cell: Cell) -> ResultOf<()> {
        let area = cell.size()?;
        let earlier = self
            .cell
            .is_some_and(|old| (cell.top, cell.left) < (old.top, old.left));
        if area > self.area || area == self.area && earlier {
            self.cell = Some(cell);
            self.area = area;
        }
        Ok(())
    }

    // A maximum rectangle starts and ends at band boundaries. At each new
    // band only the horizontal runs common to every row so far can survive.
    fn starting_at(&mut self, first: &Band, rest: &[Band], budget: &mut usize) -> ResultOf<()> {
        let mut bottom = first.bottom;
        let mut runs = first.runs.clone();
        self.consider(first.top, bottom, &runs)?;
        let mut remaining = rest.iter();
        while let Some(next) = remaining.next()
            && bottom == next.top
            && !runs.is_empty()
        {
            *budget = budget
                .checked_sub(runs.len().saturating_add(next.runs.len()))
                .ok_or(COMPLEX)?;
            runs = combine_runs(&runs, &next.runs, Boolean::Intersect);
            bottom = next.bottom;
            self.consider(first.top, bottom, &runs)?;
        }
        Ok(())
    }
}

impl Region {
    /// Largest upright rectangle within the measurement cells. Ties prefer top then left.
    /// On a sampled region this is an estimated fit.
    /// Used by: finding room for a picture inside the available space.
    /// # Errors
    /// Refuse a search exceeding the interactive comparison budget.
    pub fn largest_rectangle(&self) -> ResultOf<Option<Cell>> {
        let mut best = Best::default();
        let mut budget = 1_000_000;
        let mut rest = self.bands.as_slice();
        while let Some((first, later)) = rest.split_first() {
            best.starting_at(first, later, &mut budget)?;
            rest = later;
        }
        Ok(best.cell)
    }

    /// Empty areas cut off from the outside. A point contact has no open width.
    /// Used by: the enclosed-space inspector.
    /// # Errors
    /// Refuse a complement too fragmented to preview.
    pub fn holes(&self) -> ResultOf<Self> {
        let Some(bounds) = self.bounds() else {
            return Ok(Self::default());
        };
        let empty = Self::from_cell(bounds).combine(Boolean::Subtract, self)?;
        let exterior = outside(&empty, bounds);
        if exterior.is_empty() {
            return Ok(empty);
        }
        let mut result = Self {
            estimated: self.estimated,
            ..Self::default()
        };
        for band in empty.bands {
            let runs = band
                .runs
                .into_iter()
                .filter(|part| !exterior.contains(&(band.top, part.left)))
                .collect();
            result.push(band.top, band.bottom, runs);
        }
        Ok(result)
    }
}

// A run is unique by its top left corner. Connect adjacent bands only where
// two openings share an interval with positive length.
type Key = (Length, Length);
type Neighbors = BTreeMap<Key, Vec<Key>>;

fn adjacent(above: &Band, below: &Band, neighbors: &mut Neighbors) {
    if above.bottom != below.top {
        return;
    }
    let mut upper = above.runs.iter().peekable();
    let mut lower = below.runs.iter().peekable();
    while let (Some(&a), Some(&b)) = (upper.peek(), lower.peek()) {
        if a.left < b.right && b.left < a.right {
            let from = (above.top, a.left);
            let to = (below.top, b.left);
            neighbors.entry(from).or_default().push(to);
            neighbors.entry(to).or_default().push(from);
        }
        if a.right <= b.right {
            upper.next();
        }
        if b.right <= a.right {
            lower.next();
        }
    }
}

fn outside(empty: &Region, bounds: Cell) -> BTreeSet<Key> {
    let mut neighbors = Neighbors::new();
    for (above, below) in empty.bands.iter().zip(empty.bands.iter().skip(1)) {
        adjacent(above, below, &mut neighbors);
    }
    let mut pending: Vec<_> = empty
        .cells()
        .filter(|cell| {
            cell.left == bounds.left
                || cell.right == bounds.right
                || cell.top == bounds.top
                || cell.bottom == bounds.bottom
        })
        .map(|cell| (cell.top, cell.left))
        .collect();
    let mut visited = BTreeSet::new();
    while let Some(key) = pending.pop() {
        if visited.insert(key)
            && let Some(next) = neighbors.remove(&key)
        {
            pending.extend(next);
        }
    }
    visited
}
