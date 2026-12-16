//! Whole-number walk. Only the axis exceeding the fractional working range is rounded.
//! Used by: Chain and Bounds.

use super::{Failure, Level, Placement, Point, Step};
use verity_numbers::{
    length::Length,
    ratio::Ratio,
    refusal::Refusal,
    rounding::{Cause, Direction, Rounding},
    unrounded::UnroundedLength as Value,
};

/// Trace the remaining signed permutation of an input axis only on fallback.
/// Used by: scale.
fn side(levels: &[Level], mut vertical: bool, direction: Direction) -> Result<Direction, Failure> {
    let mut sign = Length::new(1)?;
    for level in levels {
        let ratio = if vertical { level.y } else { level.x };
        if ratio.top() == 0 {
            return Ok(direction);
        }
        if ratio.top().is_negative() {
            sign = sign.negate();
        }
        let turn = level.angle.quarter_turns().ok_or(Failure::Range)?;
        let input = if vertical {
            (Length::ZERO, sign)
        } else {
            (sign, Length::ZERO)
        };
        let (x, y) = turn.turn_lengths(input.0, input.1);
        vertical = y != Length::ZERO;
        sign = if vertical { y } else { x };
    }
    let negative = sign.count().is_negative();
    Ok(match (negative, direction) {
        (true, Direction::Down) => Direction::Up,
        (true, Direction::Up) => Direction::Down,
        _ => direction,
    })
}

struct Walk<'first> {
    levels: &'first [Level],
    direction: Direction,
    steps: Vec<Step>,
}

impl Walk<'_> {
    fn scale(
        &mut self,
        (v, o, r): (Value, Length, Ratio),
        level: usize,
        vertical: bool,
    ) -> Result<Value, Failure> {
        match v.plus(o).and_then(|n| n.scale(r)) {
            Ok(n) => Ok(n),
            Err(Refusal::UnroundedRange) => {
                let rest = self.levels.get(level..).ok_or(Failure::Range)?;
                let direction = side(rest, vertical, self.direction)?;
                let rounding = v.round(
                    o,
                    Rounding {
                        direction,
                        cause: Cause::WorkingLimit,
                    },
                )?;
                self.steps.push(Step {
                    level,
                    vertical,
                    rounding,
                });
                Ok(Value::new(rounding.result()).scale(r)?)
            }
            Err(e) => Err(e.into()),
        }
    }
}

pub(crate) fn walk(levels: &[Level], p: Point, direction: Direction) -> Result<Placement, Failure> {
    let mut plan = Walk {
        levels,
        direction,
        steps: Vec::new(),
    };
    let (mut x, mut y) = (Value::new(p.x), Value::new(p.y));
    let mut origin = (Length::ZERO, Length::ZERO);
    for (index, level) in levels.iter().enumerate() {
        let first = plan.scale((x, origin.0, level.x), index, false)?;
        let second = plan.scale((y, origin.1, level.y), index, true)?;
        (x, y) = level
            .angle
            .quarter_turns()
            .ok_or(Failure::Range)?
            .turn_unrounded_lengths(first, second);
        origin = level.offset;
    }
    let how = Rounding {
        direction,
        cause: Cause::ParentGrid,
    };
    let first = x.round(origin.0, how)?;
    let second = y.round(origin.1, how)?;
    Ok(Placement {
        point: Point::new(first.result(), second.result()),
        exact_walk: Some((first, second)),
        steps: plan.steps,
    })
}
