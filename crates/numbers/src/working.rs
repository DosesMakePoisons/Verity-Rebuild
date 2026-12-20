//! The 128-bit working that the whole part shares (build guide N2, N3): an exact division
//! of two whole numbers, the cancelling of its common factors, and the one rounding of it.
//!
//! Every multiplying and dividing in the part is done in signed 128-bit whole numbers. Where
//! a written bound shows that a step cannot fail, the step is still checked, and a failure
//! is the refusal `working_fault`, never a made-up value or another cause's name (ruling
//! C16). A failure that an input can cause is never mixed with one that no input can.
//!
//! Used by: `rounding`, `ratio`, `grid`, `length`, `child_steps`, `fraction`, `decimal`,
//! `skew`, `bits`, `line`.

use std::cmp::Ordering;

use crate::refusal::Refusal;
use crate::rounding::{Direction, ExactLoss};

/// An exact division of two whole numbers that has not been worked yet: `top` over
/// `bottom`. The maker promises a bottom above zero; nothing else must agree, so it is
/// written out as a struct literal, which also keeps a top from being passed as a bottom.
/// Its two methods check that promise and give `working_fault` where it is broken.
///
/// Used by: `ExactLoss::new`; `Ratio::new`, `Ratio::multiply`, `Ratio::plus`,
/// `Ratio::from_lowest_terms`; `GridChange::factor`; `Length::scale`,
/// `Length::scale_to_child_steps`, `Length::rounded`; `ChildSteps::scale`,
/// `ChildSteps::scale_to_length`, `ChildSteps::to_length`, `ChildSteps::rounded`;
/// `Fraction::scale`, `Fraction::round`; `Decimal::multiply_to_places`,
/// `Decimal::to_places`, `Decimal::divide`, `Decimal::times_measure`, `Decimal::rounded`,
/// `decimal::recounted`; `bits::Worth`, `Measured::round`, `Measured::worth`,
/// `Measured::with_power_on_top`, `Measured::with_power_on_bottom`, `line::badness`,
/// `line::share_by_weights`.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Division {
    /// The number divided, which carries the sign.
    pub(crate) top: i128,
    /// The number divided by, above zero.
    pub(crate) bottom: i128,
}

impl Division {
    /// The same division in lowest terms, so zero comes back as 0/1. Equal values are then
    /// held the same way (Gen 1), which is what lets them compare and seal as equal.
    ///
    /// # Errors
    ///
    /// `working_fault` for a bottom that is not above zero, which breaks the maker's
    /// promise, and for nothing else. With a bottom above zero the common factor is from 1
    /// up to the bottom, so it fits, and dividing by it cannot fail, whatever the top.
    ///
    /// Used by: `ExactLoss::new`, `Ratio::new`, `Ratio::multiply`, `Ratio::plus`,
    /// `Measured::with_power_on_bottom`.
    pub(crate) fn lowest_terms(self) -> Result<Division, Refusal> {
        let fault = Refusal::WorkingFault;
        if self.bottom <= 0 {
            return Err(fault);
        }
        let factor = common_factor(self.top, self.bottom)?;
        Ok(Division {
            top: self.top.checked_div(factor).ok_or(fault)?,
            bottom: self.bottom.checked_div(factor).ok_or(fault)?,
        })
    }

    /// Rounds the division to a whole number, once, in the direction given, and says what
    /// was lost: the whole number minus the exact value, in lowest terms. Nearest keeps the
    /// loss from -1/2 to +1/2, down above -1 and at most 0, up at least 0 and below 1 (N3;
    /// Rnd 3). Top and bottom may each be as large as 2^127 - 1.
    ///
    /// # Errors
    ///
    /// `working_fault` for a bottom that is not above zero, which breaks the maker's
    /// promise, and for nothing else. With a bottom above zero the dividing cannot fail,
    /// whatever the top. The remainder lies from 0 up to the bottom, so it has a negative,
    /// and what is left of the divisor lies above 0. One is added to the whole part only
    /// beside a remainder, so the bottom is at least 2 and the whole part at most 2^126 in
    /// size. The loss keeps the same bottom, so its lowest terms cannot fail either.
    ///
    /// Used by: `Length::rounded`, `ChildSteps::rounded`, `Fraction::round`,
    /// `Decimal::rounded`, `Decimal::to_angle`, `Decimal::to_skew`, `Measured::round`,
    /// `line::badness`.
    pub(crate) fn round(self, direction: Direction) -> Result<(i128, ExactLoss), Refusal> {
        let fault = Refusal::WorkingFault;
        if self.bottom <= 0 {
            return Err(fault);
        }
        let floor = self.top.checked_div_euclid(self.bottom).ok_or(fault)?;
        let above_floor = self.top.checked_rem_euclid(self.bottom).ok_or(fault)?;
        // What is left of the divisor. A half is found by comparing the two and never by
        // doubling the remainder (Rnd 4): beside a bottom above 2^126 the doubled remainder
        // passes 128 bits.
        let below_ceiling = self.bottom.checked_sub(above_floor).ok_or(fault)?;
        let goes_up = match direction {
            Direction::Down => false,
            Direction::Up => above_floor > 0,
            Direction::Nearest => match above_floor.cmp(&below_ceiling) {
                Ordering::Less => false,
                Ordering::Greater => true,
                // An exact half goes away from zero (decision 6), which keeps a mirror
                // exact: a value and its negative round to a number and its negative.
                Ordering::Equal => self.top > 0,
            },
        };
        let (whole, lost_top) = if goes_up {
            (floor.checked_add(1).ok_or(fault)?, below_ceiling)
        } else {
            (floor, above_floor.checked_neg().ok_or(fault)?)
        };
        let lost = Division {
            top: lost_top,
            bottom: self.bottom,
        };
        Ok((whole, ExactLoss::new(lost)?))
    }
}

/// The product of two 64-bit whole numbers, in 128 bits. Whatever the two are, it is at
/// most 2^126 in size, so it always fits and the multiplying never stops at a limit.
///
/// Used by: `Ratio::new`, `Ratio::plus`, `Ratio::cmp`, `Length::scale`,
/// `Length::scale_to_child_steps`, `ChildSteps::scale`, `ChildSteps::scale_to_length`,
/// `Decimal::multiply`, `Decimal::multiply_to_places`, `Decimal::divide`,
/// `Decimal::times_measure`, `line::share_by_weights`.
pub(crate) fn wide_product(first: i64, second: i64) -> i128 {
    i128::from(first).saturating_mul(i128::from(second))
}

/// The largest whole number that divides both, or zero when both are zero. The signs are
/// not looked at. The second number must be above zero: both callers pass a bottom there,
/// and the bound below rests on it.
///
/// # Errors
///
/// `working_fault`, which no input with a second number above zero causes. The factor
/// fails to fit only when it is 2^127, which takes one number of -2^127 and the other of 0
/// or -2^127. A common factor is no larger than a number that is not zero, so here it is
/// at most the second number and fits.
///
/// Used by: `Division::lowest_terms`, `fraction::cancel`.
pub(crate) fn common_factor(first: i128, second: i128) -> Result<i128, Refusal> {
    let (mut larger, mut smaller) = (first.unsigned_abs(), second.unsigned_abs());
    // Euclid's method. The remainder is `None` once the smaller number is zero, and the
    // larger is then the factor.
    while let Some(rest) = larger.checked_rem(smaller) {
        larger = smaller;
        smaller = rest;
    }
    i128::try_from(larger).or(Err(Refusal::WorkingFault))
}

/// A size with its sign put back. The size must be from zero up, as every caller's is.
///
/// # Errors
///
/// `working_fault`, which no size from zero up causes: each has a negative. Only -2^127,
/// which is below zero, has none.
///
/// Used by: `Fraction::plus`, `Fraction::scale`, `Measured::with_power_on_top`,
/// `Measured::with_power_on_bottom`.
pub(crate) fn with_sign(size: i128, is_below_zero: bool) -> Result<i128, Refusal> {
    if is_below_zero {
        size.checked_neg().ok_or(Refusal::WorkingFault)
    } else {
        Ok(size)
    }
}

/// The largest size a kind of count may have, where the limit is the same on both sides
/// of zero. Every such limit of the part is checked by `holds`, so the check is written
/// once.
///
/// Used by: `ratio`, `grid`, `skew`, `decimal`, `line`, each for its own limit.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Limit(pub(crate) i64);

impl Limit {
    /// Whether the count is no larger in size than the limit.
    ///
    /// Used by: `Ratio::from_lowest_terms`, `grid::count_in_range`, `Skew::new`,
    /// `Decimal::from_wide`, `line::badness`.
    pub(crate) fn holds(self, count: i64) -> bool {
        count.unsigned_abs() <= self.0.unsigned_abs()
    }
}
