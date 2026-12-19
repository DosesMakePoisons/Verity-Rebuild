//! Square grid steps stay exact through clipping and overlap removal.
//! Used by: shape, frame and page measurements in the trial.
use super::{Boolean, Cell, Draft, Region, ResultOf};
use verity_document::Identity;
use verity_numbers::{length::Length, measure::UNITS_PER_MILLIMETRE};

/// Exact quantity in the requested unit. Used by: area and percentage displays.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Measure {
    /// Top of the reduced fraction.
    pub numerator: u128,
    /// Positive bottom of the reduced fraction.
    pub denominator: u128,
}

impl Measure {
    fn new(numerator: u128, denominator: u128) -> ResultOf<Self> {
        if denominator == 0 {
            return Err("Choose a boundary with a positive area.");
        }
        let (mut a, mut b) = (numerator, denominator);
        while let Some(rest) = a.checked_rem(b) {
            (a, b) = (b, rest);
        }
        Ok(Self {
            numerator: numerator.checked_div(a).ok_or(RANGE)?,
            denominator: denominator.checked_div(a).ok_or(RANGE)?,
        })
    }
}

const RANGE: &str = "This area is outside the measurement range.";

/// Area as a whole number of square grid steps. Used by: region and space queries.
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Area(u128, bool);

impl Area {
    /// True when curves, sloped edges or moved vertices contributed sampled strips.
    /// Used by: the approximate area and clearance labels.
    pub fn is_estimate(self) -> bool {
        self.1
    }

    /// Count before converting units. Used by: comparisons and subsequent measurements.
    pub fn square_steps(self) -> u128 {
        self.0
    }

    /// Square millimetres for the measured area. Used by: the geometry inspector.
    /// # Errors
    /// Refuse a unit scale outside the working range.
    pub fn square_mm(self) -> ResultOf<Measure> {
        let step = u128::from(UNITS_PER_MILLIMETRE.top().unsigned_abs());
        Measure::new(self.0, step.checked_mul(step).ok_or(RANGE)?)
    }

    /// Exact percentage of a reference area. Used by: the negative space readout.
    /// # Errors
    /// A percentage needs a nonempty reference.
    pub fn percent_of(self, total: Self) -> ResultOf<Measure> {
        Measure::new(self.0.checked_mul(100).ok_or(RANGE)?, total.0)
    }
}

impl Region {
    /// Count each filled cell once and omit any holes. Used by: area comparisons.
    /// # Errors
    /// Refuse an area beyond the working range.
    pub fn area(&self) -> ResultOf<Area> {
        let steps = self.cells().try_fold(0_u128, |sum, cell| {
            sum.checked_add(cell.size()?).ok_or(RANGE)
        })?;
        Ok(Area(steps, self.measurements_are_estimates()))
    }
}

/// Where to count space. Used by: the selection and page measurement controls.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scope {
    /// Current page trim.
    Page,
    /// Actual interior of a named shape, excluding holes.
    Inside(Identity),
}

/// Coverage within a boundary. Used by: the read-only negative space preview.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Space {
    /// Total area inside the boundary.
    pub total: Area,
    /// Occupied portion, clipped to the boundary with overlaps counted once.
    pub covered: Area,
    /// Empty area.
    pub empty: Area,
    /// Measured share that is empty, out of one hundred.
    pub empty_percent: Measure,
    /// Where the remaining space is, for highlighting.
    pub available: Region,
}

impl Draft {
    /// Measure the area unused by the selected shapes. No identity or edit is created.
    /// Used by: negative space comparisons.
    /// # Errors
    /// Refuse unsupported shapes, missing trim or a zero-area boundary.
    pub fn negative_space(&self, scope: Scope, sources: &[Identity]) -> ResultOf<Space> {
        let boundary = match scope {
            Scope::Inside(id) => self.region(id)?,
            Scope::Page => {
                let page = self
                    .page()
                    .ok_or("Set a page size before measuring its empty space.")?;
                Region::from_cell(Cell {
                    left: Length::ZERO,
                    top: Length::ZERO,
                    right: page.width,
                    bottom: page.height,
                })
            }
        };
        let occupied = self.coverage(sources)?;
        let available = boundary.combine(Boolean::Subtract, &occupied)?;
        let total = boundary.area()?;
        let empty = available.area()?;
        let covered = Area(
            total.0.checked_sub(empty.0).ok_or(RANGE)?,
            empty.is_estimate(),
        );
        Ok(Space {
            total,
            covered,
            empty,
            empty_percent: empty.percent_of(total)?,
            available,
        })
    }
}

/// Separation at the closest pair of filled cells. Used by: clearance and overlap readouts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Clearance {
    /// Horizontal separation at the closest points.
    pub x: Length,
    /// Vertical separation at the same points.
    pub y: Length,
    /// True when clearance uses a sampled outline.
    pub estimated: bool,
    /// Shortest straight gap when it fits exactly on the grid. Otherwise show both components.
    pub distance: Option<Length>,
    /// Positive for overlap. Touching edges have zero gap and zero overlap.
    pub overlap: Area,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Gap {
    squared: u128,
    x: u64,
    y: u64,
}

fn separation(a: Cell, b: Cell) -> ResultOf<Gap> {
    let gap = |start: Length, end: Length| {
        if end < start {
            start.count().abs_diff(end.count())
        } else {
            0
        }
    };
    let x = gap(a.left.max(b.left), a.right.min(b.right));
    let y = gap(a.top.max(b.top), a.bottom.min(b.bottom));
    let squared = u128::from(x)
        .checked_pow(2)
        .and_then(|xx| xx.checked_add(u128::from(y).checked_pow(2)?))
        .ok_or(RANGE)?;
    Ok(Gap { squared, x, y })
}

fn nearest(a: &Region, b: &Region) -> ResultOf<Gap> {
    let mut closest = None;
    let mut budget = 1_000_000_usize;
    for first in a.cells() {
        for second in b.cells() {
            budget = budget
                .checked_sub(1)
                .ok_or("Select fewer pieces to measure the closest gap.")?;
            let gap = separation(first, second)?;
            closest = Some(closest.map_or(gap, |prior: Gap| prior.min(gap)));
        }
        if closest.is_some_and(|gap| gap.squared == 0) {
            break;
        }
    }
    closest.ok_or("Choose two shapes that both have area.")
}

impl Draft {
    /// Find the shortest edge gap and the shared area. Used by: measurement tools.
    /// # Errors
    /// Refuse empty shapes, excessive work or a distance too large for the grid.
    pub fn clearance(&self, a: Identity, b: Identity) -> ResultOf<Clearance> {
        let first = self.region(a)?;
        let second = self.region(b)?;
        let overlap = first.combine(Boolean::Intersect, &second)?.area()?;
        let gap = nearest(&first, &second)?;
        let length = |value: u128| {
            i64::try_from(value)
                .ok()
                .and_then(|count| Length::new(count).ok())
        };
        let root = gap.squared.isqrt();
        let distance = if root.checked_pow(2) == Some(gap.squared) {
            length(root)
        } else {
            None
        };
        let why = "This gap is larger than one grid length.";
        Ok(Clearance {
            estimated: overlap.is_estimate(),
            x: length(u128::from(gap.x)).ok_or(why)?,
            y: length(u128::from(gap.y)).ok_or(why)?,
            distance,
            overlap,
        })
    }
}
