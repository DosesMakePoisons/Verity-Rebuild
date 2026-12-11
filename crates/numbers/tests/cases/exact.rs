//! The case writer's own exact working, kept apart from the part so that a case can check the
//! part against it: whole-number division with a direction, and lowest terms (brief section 6,
//! "worked a second way by the case writer, with whole-number division and no use of the
//! part's rounding"; X7). It follows the brief's rules, not the part's code, which the case
//! writer has not seen.

use std::cmp::Ordering;

use verity_numbers::rounding::Direction;

use super::support::Lost;

/// `top`/`bottom` in lowest terms, the bottom above zero, or `None` for a bottom of zero.
pub(crate) fn lowest(top: i128, bottom: i128) -> Option<(i128, i128)> {
    let mut larger = top.unsigned_abs();
    let mut smaller = bottom.unsigned_abs();
    while smaller != 0 {
        let rest = larger.checked_rem(smaller)?;
        larger = smaller;
        smaller = rest;
    }
    let common = i128::try_from(larger).ok()?;
    let top = top.checked_div(common)?;
    let bottom = bottom.checked_div(common)?;
    if bottom < 0 {
        return Some((top.checked_neg()?, bottom.checked_neg()?));
    }
    Some((top, bottom))
}

/// `top`/`bottom`, with `bottom` above zero, rounded to a whole number in `direction`, an
/// exact half going away from zero (decision 6). Hands back the whole number and the loss,
/// the whole number minus the exact value, in lowest terms (decision 4). The remainder is
/// compared with what is left of the bottom and never doubled (Rnd 4).
pub(crate) fn divide(top: i128, bottom: i128, direction: Direction) -> Option<(i128, Lost)> {
    let floor = top.checked_div_euclid(bottom)?;
    let rest = top.checked_rem_euclid(bottom)?;
    if rest == 0 {
        return Some((floor, Lost::Exact(0, 1)));
    }
    let short = bottom.checked_sub(rest)?;
    let upward = match direction {
        Direction::Down => false,
        Direction::Up => true,
        Direction::Nearest => match rest.cmp(&short) {
            Ordering::Less => false,
            Ordering::Greater => true,
            Ordering::Equal => top > 0,
        },
    };
    if upward {
        let (lost_top, lost_bottom) = lowest(short, bottom)?;
        return Some((floor.checked_add(1)?, Lost::Exact(lost_top, lost_bottom)));
    }
    let (lost_top, lost_bottom) = lowest(rest, bottom)?;
    Some((floor, Lost::Exact(lost_top.checked_neg()?, lost_bottom)))
}

/// `value` times `top`, over `bottom`, all whole numbers that fit 64 bits, rounded as
/// `divide` rounds; `None` only where a product passes 128 bits.
pub(crate) fn times(
    value: i64,
    (top, bottom): (i64, i64),
    direction: Direction,
) -> Option<(i128, Lost)> {
    let product = i128::from(value).checked_mul(i128::from(top))?;
    divide(product, i128::from(bottom), direction)
}
