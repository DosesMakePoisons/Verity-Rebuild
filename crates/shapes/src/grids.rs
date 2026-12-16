//! Typed grid boundaries. Convert scale ratios once per crossing, never round coordinates
//! during normalization. A ratio outside Numbers' range is a refusal.
//! Used by: child page placement.

use super::{Chain, Failure, Level, Point};
use verity_numbers::rounding::Loss;
use verity_numbers::{
    angle::Angle, child_steps::ChildSteps, length::Length, ratio::Ratio, skew::Skew,
};

/// A pair on one named grid. Each level's offset declares its destination grid.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Coordinates {
    /// Document grid.
    Units(Length, Length),
    /// Child grid.
    Child(ChildSteps, ChildSteps),
}
impl Coordinates {
    fn child(self) -> bool {
        matches!(self, Self::Child(..))
    }
    fn counts(self) -> Result<(Length, Length), Failure> {
        Ok(match self {
            Self::Units(x, y) => (x, y),
            Self::Child(x, y) => (Length::new(x.count())?, Length::new(y.count())?),
        })
    }
}
/// A scale, skew, turn and offset between two named grids.
#[derive(Clone, Copy, Debug)]
pub struct GridLevel {
    /// Signed physical scales before grid conversion.
    pub scale: (Ratio, Ratio),
    /// Rotation.
    pub angle: Angle,
    /// Horizontal skew.
    pub skew: Skew,
    /// Translation on the destination grid.
    pub offset: Coordinates,
}
/// Results retain the units of each intermediate working-limit rounding.
pub struct GridPlacement {
    /// Final typed position.
    pub position: Coordinates,
    /// Final losses in destination steps for the exact walk.
    pub losses: Option<(Loss, Loss)>,
    /// Earlier losses in traversal order, with level, second-axis flag and loss in input steps.
    pub earlier: Vec<(usize, bool, Loss)>,
    /// Destination is a child grid for these zero-based levels.
    pub child_levels: Vec<usize>,
}

/// Apply mixed-grid transforms using the same exact and general walks as ordinary placement.
/// # Errors
/// Refuses a ratio that cannot be represented after conversion, uncertain or out-of-range results.
pub fn place_across(start: Coordinates, levels: &[GridLevel]) -> Result<GridPlacement, Failure> {
    let factor_count = Length::new(1)?.to_child_steps()?.count();
    let mut child = start.child();
    let mut child_levels = Vec::new();
    let mut plan = Vec::with_capacity(levels.len());
    for (index, level) in levels.iter().enumerate() {
        let next = level.offset.child();
        if next {
            child_levels.push(index);
        }
        let factor = match (child, next) {
            (false, true) => Ratio::new(factor_count, 1)?,
            (true, false) => Ratio::new(1, factor_count)?,
            _ => Ratio::new(1, 1)?,
        };
        plan.push(Level {
            x: level.scale.0.multiply(factor)?,
            y: level.scale.1.multiply(factor)?,
            angle: level.angle,
            skew: level.skew,
            offset: level.offset.counts()?,
        });
        child = next;
    }
    let (x, y) = start.counts()?;
    let walk = Chain::new(&plan)?.place(Point::new(x, y))?;
    let position = if child {
        Coordinates::Child(
            ChildSteps::new(walk.point.x.count())?,
            ChildSteps::new(walk.point.y.count())?,
        )
    } else {
        Coordinates::Units(walk.point.x, walk.point.y)
    };
    Ok(GridPlacement {
        position,
        losses: walk.exact_walk.map(|(a, b)| (a.lost(), b.lost())),
        earlier: walk
            .steps
            .iter()
            .map(|e| (e.level, e.vertical, e.rounding.lost()))
            .collect(),
        child_levels,
    })
}
