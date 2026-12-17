//! Upright crossings scale in the typed unrounded grid. General rotations
//! still require a representable normalized ratio.
//! Used by: child page placement.

use super::{Chain, Failure, Level, Point};
use verity_numbers::refusal::Refusal;
use verity_numbers::rounding::{Cause, Direction, Loss, Rounding};
use verity_numbers::unrounded::{UnroundedChildSteps, UnroundedLength};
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

#[derive(Clone, Copy)]
enum GridVal {
    Units(UnroundedLength),
    Child(UnroundedChildSteps),
}

impl GridVal {
    fn from_coords(c: Coordinates) -> (Self, Self) {
        match c {
            Coordinates::Units(x, y) => (
                Self::Units(UnroundedLength::new(x)),
                Self::Units(UnroundedLength::new(y)),
            ),
            Coordinates::Child(x, y) => (
                Self::Child(UnroundedChildSteps::new(x)),
                Self::Child(UnroundedChildSteps::new(y)),
            ),
        }
    }

    fn plus_origin(self, origin: Coordinates, vertical: bool) -> Result<Self, Refusal> {
        match (self, origin) {
            (Self::Units(v), Coordinates::Units(ox, oy)) => {
                Ok(Self::Units(v.plus(axis(vertical, ox, oy))?))
            }
            (Self::Child(v), Coordinates::Child(ox, oy)) => {
                Ok(Self::Child(v.plus(axis(vertical, ox, oy))?))
            }
            _ => Err(Refusal::WorkingFault),
        }
    }

    fn scale_into(self, ratio: Ratio, to_child: bool) -> Result<Self, Refusal> {
        match (self, to_child) {
            (Self::Units(v), false) => Ok(Self::Units(v.scale(ratio)?)),
            (Self::Units(v), true) => Ok(Self::Child(v.scale_to_child_steps(ratio)?)),
            (Self::Child(v), false) => Ok(Self::Units(v.scale_to_length(ratio)?)),
            (Self::Child(v), true) => Ok(Self::Child(v.scale(ratio)?)),
        }
    }

    fn round_working(self, origin: Coordinates, vertical: bool) -> Result<(Self, Loss), Refusal> {
        let how = Rounding {
            direction: Direction::Nearest,
            cause: Cause::WorkingLimit,
        };
        match (self, origin) {
            (Self::Units(v), Coordinates::Units(ox, oy)) => {
                let r = v.round(axis(vertical, ox, oy), how)?;
                Ok((Self::Units(UnroundedLength::new(r.result())), r.lost()))
            }
            (Self::Child(v), Coordinates::Child(ox, oy)) => {
                let r = v.round(axis(vertical, ox, oy), how)?;
                Ok((Self::Child(UnroundedChildSteps::new(r.result())), r.lost()))
            }
            _ => Err(Refusal::WorkingFault),
        }
    }
}

fn place_across_upright(
    start: Coordinates,
    levels: &[GridLevel],
    child_levels: Vec<usize>,
) -> Result<GridPlacement, Failure> {
    let (mut x, mut y) = GridVal::from_coords(start);
    let mut origin = match start {
        Coordinates::Units(..) => Coordinates::Units(Length::ZERO, Length::ZERO),
        Coordinates::Child(..) => Coordinates::Child(ChildSteps::ZERO, ChildSteps::ZERO),
    };
    let mut earlier = Vec::new();
    for (index, level) in levels.iter().enumerate() {
        let mut step_axis = |v, ratio, vertical| {
            let step = AxisStep {
                origin,
                vertical,
                ratio,
                to_child: level.offset.child(),
            };
            let (val, loss) = step.apply(v)?;
            earlier.extend(loss.map(|loss| (index, vertical, loss)));
            Ok::<_, Failure>(val)
        };
        let first = step_axis(x, level.scale.0, false)?;
        let second = step_axis(y, level.scale.1, true)?;
        let turn = level.angle.quarter_turns().ok_or(Failure::Range)?;
        (x, y) = match (first, second) {
            (GridVal::Units(ux), GridVal::Units(uy)) => {
                let (rx, ry) = turn.turn_unrounded_lengths(ux, uy);
                (GridVal::Units(rx), GridVal::Units(ry))
            }
            (GridVal::Child(cx), GridVal::Child(cy)) => {
                let (rx, ry) = turn.turn_unrounded_child_steps(cx, cy);
                (GridVal::Child(rx), GridVal::Child(ry))
            }
            _ => return Err(Failure::Range),
        };
        origin = level.offset;
    }
    let (position, losses) = rounded_position(x, y, origin)?;
    Ok(GridPlacement {
        position,
        losses,
        earlier,
        child_levels,
    })
}

/// Apply mixed-grid transforms using the same exact and general walks as ordinary placement.
/// # Errors
/// Refuses a ratio that cannot be represented after conversion, uncertain or out-of-range results.
pub fn place_across(start: Coordinates, levels: &[GridLevel]) -> Result<GridPlacement, Failure> {
    let mut child_levels = Vec::new();
    for (index, level) in levels.iter().enumerate() {
        if level.offset.child() {
            child_levels.push(index);
        }
    }
    if levels
        .iter()
        .all(|l| l.skew.count() == 0 && l.angle.quarter_turns().is_some())
    {
        return place_across_upright(start, levels, child_levels);
    }
    let factor_count = Length::new(1)?.to_child_steps()?.count();
    let mut child = start.child();
    let mut plan = Vec::with_capacity(levels.len());
    for level in levels {
        let next = level.offset.child();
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

fn axis<T>(vertical: bool, x: T, y: T) -> T {
    if vertical { y } else { x }
}
struct AxisStep {
    origin: Coordinates,
    vertical: bool,
    ratio: Ratio,
    to_child: bool,
}
impl AxisStep {
    fn apply(self, v: GridVal) -> Result<(GridVal, Option<Loss>), Failure> {
        let Self {
            origin,
            vertical,
            ratio,
            to_child,
        } = self;
        match v
            .plus_origin(origin, vertical)
            .and_then(|n| n.scale_into(ratio, to_child))
        {
            Ok(n) => Ok((n, None)),
            Err(Refusal::UnroundedRange) => {
                let (rounded, loss) = v.round_working(origin, vertical)?;
                Ok((rounded.scale_into(ratio, to_child)?, Some(loss)))
            }
            Err(e) => Err(e.into()),
        }
    }
}

fn rounded_position(
    x: GridVal,
    y: GridVal,
    origin: Coordinates,
) -> Result<(Coordinates, Option<(Loss, Loss)>), Failure> {
    let how = Rounding {
        direction: Direction::Nearest,
        cause: Cause::ParentGrid,
    };
    let (position, losses) = match (x, y, origin) {
        (GridVal::Units(ux), GridVal::Units(uy), Coordinates::Units(ox, oy)) => {
            let rx = ux.round(ox, how)?;
            let ry = uy.round(oy, how)?;
            (
                Coordinates::Units(rx.result(), ry.result()),
                Some((rx.lost(), ry.lost())),
            )
        }
        (GridVal::Child(cx), GridVal::Child(cy), Coordinates::Child(ox, oy)) => {
            let rx = cx.round(ox, how)?;
            let ry = cy.round(oy, how)?;
            (
                Coordinates::Child(rx.result(), ry.result()),
                Some((rx.lost(), ry.lost())),
            )
        }
        _ => return Err(Failure::Range),
    };
    Ok((position, losses))
}
