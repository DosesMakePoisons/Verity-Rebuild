//! A decimal: a whole number of digits with a fixed count of decimal places, so 1.20 and
//! 1.2 are different values (build guide N8; brief, Dec 1 to Dec 7 and Rat 7).
//!
//! Adding, subtracting and the exact multiply lose nothing. Going to fewer places, dividing,
//! multiplying to a count of places, and becoming whole steps are named roundings. A result
//! that will not fit is a refusal.
//!
//! Used by: `line`, Document, Studio, the breaker and the desktop host.

use std::cmp::Ordering;

use crate::angle::Angle;
use crate::child_steps::ChildSteps;
use crate::length::Length;
use crate::ratio::Ratio;
use crate::refusal::Refusal;
use crate::rounding::{Loss, Rounded, Rounding};
use crate::skew::Skew;
use crate::working::{self, Division, Limit};

/// A whole number of digits of at most 18 nines in size, with a count of places from 0 to
/// 18. Its amount is the digits over ten to the power of the places. Two decimals are equal
/// only with the same digits and the same places; `compare_amount` asks the other question.
/// The order is by amount, then by places, fewer first: 1.2, then 1.20, then 1.3.
///
/// Used by: `line::badness`, `line::make_badness`, Document, Studio, the breaker's Exact and
/// the desktop host.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Decimal {
    digits: i64,
    places: u8,
}

/// The largest digits a decimal holds: 18 nines. The smallest is its negative.
const LARGEST_DIGITS: Limit = Limit(999_999_999_999_999_999);

/// The most decimal places a decimal holds.
const MOST_PLACES: u8 = 18;

/// A change of the count of places an exact value is counted in.
#[derive(Debug, Clone, Copy)]
struct Places {
    /// The count of places the value is counted in now.
    held: u32,
    /// The count of places it is to be counted in.
    wanted: u32,
}

impl Decimal {
    /// Makes a decimal from its digits and its count of places, so `new(120, 2)` is 1.20.
    ///
    /// # Errors
    ///
    /// `decimal_range` for digits of more than 18 digits, or for more than 18 places.
    ///
    /// Used by: `line::make_badness`, Studio length reading and display, and the desktop
    /// host's docket input.
    pub fn new(digits: i64, places: u8) -> Result<Decimal, Refusal> {
        Decimal::from_wide(i128::from(digits), places)
    }

    /// The digits, exactly as held: 120 for 1.20.
    ///
    /// Used by: Document amount spelling, Studio point and millimetre formatting, and the
    /// breaker's Exact score.
    pub fn digits(self) -> i64 {
        self.digits
    }

    /// The count of decimal places, exactly as held: 2 for 1.20.
    ///
    /// Used by: Document amount spelling.
    pub fn places(self) -> u8 {
        self.places
    }

    /// Compares two decimals by amount alone, exactly, so 1.20 and 1.2 are `Equal`.
    ///
    /// Used by: `Decimal::cmp`.
    pub fn compare_amount(self, other: Decimal) -> Ordering {
        self.digits_beside(other).cmp(&other.digits_beside(self))
    }

    /// Adds two decimals exactly. The sum carries the larger count of places: 1.20 plus 1.2
    /// is 2.40.
    ///
    /// # Errors
    ///
    /// `decimal_range` when the sum needs more than 18 digits. `working_fault` for no
    /// input: each side is below 10^36, so the sum is below 2 x 10^36, which is 121 bits.
    ///
    /// Used by: `Decimal::minus`, Document and the desktop host's docket input.
    pub fn plus(self, other: Decimal) -> Result<Decimal, Refusal> {
        let places = self.places.max(other.places);
        let sum = self.digits_beside(other);
        let sum = sum.checked_add(other.digits_beside(self));
        Decimal::from_wide(sum.ok_or(Refusal::WorkingFault)?, places)
    }

    /// Subtracts `other` exactly. The difference carries the larger count of places: 1.20
    /// minus 1.2 is 0.00.
    ///
    /// # Errors
    ///
    /// `decimal_range` when the difference needs more than 18 digits. `working_fault` for
    /// no input, as in `plus`.
    ///
    /// Used by: Document.
    pub fn minus(self, other: Decimal) -> Result<Decimal, Refusal> {
        self.plus(other.negate())
    }

    /// Changes the sign, exactly, and keeps the places. Never refused. Zero has no sign.
    ///
    /// Used by: `Decimal::minus`, Document and the Studio signed length, angle and binding
    /// readers.
    #[must_use]
    pub fn negate(self) -> Decimal {
        // The digits are at least -(10^18 - 1), so the change of sign is exact.
        Decimal {
            digits: self.digits.saturating_neg(),
            places: self.places,
        }
    }

    /// Multiplies two decimals exactly. The product carries the sum of the two counts of
    /// places: 1.20 times 1.2 is 1.440.
    ///
    /// # Errors
    ///
    /// `decimal_range` when the product has more than 18 places or more than 18 digits,
    /// even when it is zero. `working_fault` for no input: two counts of at most 18 places
    /// add up to at most 36.
    ///
    /// Used by: Document.
    pub fn multiply(self, other: Decimal) -> Result<Decimal, Refusal> {
        let places = self.places.checked_add(other.places);
        let product = working::wide_product(self.digits, other.digits);
        Decimal::from_wide(product, places.ok_or(Refusal::WorkingFault)?)
    }

    /// Multiplies two decimals and rounds the exact product, once, to `places` places: a
    /// named rounding. The product is formed whole, below 10^36; the two inputs are never
    /// rounded first. At or above the sum of the two counts of places nothing is lost. Lost
    /// is in steps of the last place kept.
    ///
    /// # Errors
    ///
    /// `decimal_range` for `places` above 18, or when the rounded result needs more than 18
    /// digits. `working_fault` for no input, as `recounted` and `rounded` say.
    ///
    /// Used by: none yet.
    pub fn multiply_to_places(
        self,
        other: Decimal,
        places: u8,
        rounding: Rounding,
    ) -> Result<Rounded<Decimal>, Refusal> {
        let top = working::wide_product(self.digits, other.digits);
        // The product of the digits is counted in the places of both decimals together.
        let held = places_sum(self.places, other.places);
        let wanted = u32::from(places);
        let product = recounted(Division { top, bottom: 1 }, Places { held, wanted })?;
        Decimal::rounded(product, places, rounding)
    }

    /// Changes the count of places. To more places is exact; to the same count is the same
    /// value; to fewer is a named rounding and is never refused. Lost is counted in steps
    /// of the last place kept, and is 0/1 where nothing is lost.
    ///
    /// # Errors
    ///
    /// `decimal_range` for `places` above 18, or when more places need more than 18 digits.
    /// `working_fault` for no input, as `recounted` and `rounded` say.
    ///
    /// Used by: none yet.
    pub fn to_places(self, places: u8, rounding: Rounding) -> Result<Rounded<Decimal>, Refusal> {
        let (top, held, wanted) = (
            i128::from(self.digits),
            u32::from(self.places),
            u32::from(places),
        );
        let digits = recounted(Division { top, bottom: 1 }, Places { held, wanted })?;
        Decimal::rounded(digits, places, rounding)
    }

    /// Divides by `divisor` and rounds the quotient, once, to `places` places: a named
    /// rounding. A zero dividend gives zero, nothing lost. Lost is counted in steps of the
    /// last place asked for.
    ///
    /// # Errors
    ///
    /// `divide_by_zero` for a zero divisor, whatever its places, before anything else. Then
    /// `decimal_range` for `places` above 18, or when the rounded quotient needs more than
    /// 18 digits. `working_fault` for no input, as `recounted` and `rounded` say.
    ///
    /// Used by: Studio physical length display.
    pub fn divide(
        self,
        divisor: Decimal,
        places: u8,
        rounding: Rounding,
    ) -> Result<Rounded<Decimal>, Refusal> {
        if divisor.digits == 0 {
            return Err(Refusal::DivideByZero);
        }
        // Both sets of digits take the divisor's sign, so the bottom is above zero.
        let sign = divisor.digits.signum();
        let quotient = Division {
            top: working::wide_product(self.digits, sign),
            bottom: working::wide_product(divisor.digits, sign),
        };
        // The digits of one over the digits of the other are counted in the dividend's
        // places less the divisor's. So they hold the dividend's places, where what is
        // wanted is the places asked for and the divisor's together.
        let held = u32::from(self.places);
        let wanted = places_sum(places, divisor.places);
        let quotient = recounted(quotient, Places { held, wanted })?;
        Decimal::rounded(quotient, places, rounding)
    }

    /// The decimal as an exact ratio in lowest terms, so 0.02 is 1/50 and both 1.20 and 1.2
    /// are 6/5 (Rat 7).
    ///
    /// # Errors
    ///
    /// `working_fault`, and that for no input. Ten to at most 18 places is from 1 to 10^18,
    /// which is below 2^63; and digits and a bottom of at most 10^18 in size are inside a
    /// ratio's limits, so `Ratio::new` refuses none.
    ///
    /// Used by: Document, Studio condition thresholds and the desktop host's docket input.
    pub fn to_ratio(self) -> Result<Ratio, Refusal> {
        let fault = Refusal::WorkingFault;
        let bottom = 10_i64.checked_pow(u32::from(self.places)).ok_or(fault)?;
        // `Ratio::new` can give `zero_bottom` and `ratio_range`, but not here, by the bound
        // above. So any refusal it gives is a working fault and not that cause.
        Ratio::new(self.digits, bottom).or(Err(fault))
    }

    /// Becomes a length: a named rounding of the decimal times `measure`, the units in one
    /// of what was typed, so 12.5 by `UNITS_PER_MILLIMETRE` is 1,800,000. Lost is in units.
    ///
    /// # Errors
    ///
    /// `length_range` when the rounded result is outside a length's limits. `working_fault`
    /// for no input, as `times_measure` and `Division::round` say.
    ///
    /// Used by: the Studio physical length reader and metre reader.
    pub fn to_length(self, measure: Ratio, rounding: Rounding) -> Result<Rounded<Length>, Refusal> {
        Length::rounded(self.times_measure(measure)?, rounding)
    }

    /// Becomes a count of child steps: a named rounding of the decimal times `measure`, the
    /// child steps in one of what was typed. Lost is counted in child steps.
    ///
    /// # Errors
    ///
    /// `child_step_range` when the rounded result is outside the limits. `working_fault`
    /// for no input, as `times_measure` and `Division::round` say.
    ///
    /// Used by: none yet.
    pub fn to_child_steps(
        self,
        measure: Ratio,
        rounding: Rounding,
    ) -> Result<Rounded<ChildSteps>, Refusal> {
        ChildSteps::rounded(self.times_measure(measure)?, rounding)
    }

    /// Becomes an angle: a named rounding of the decimal times `measure`, the nanodegrees
    /// in one of what was typed. The rounded count is brought into range by whole turns, so
    /// a typed 180 degrees is stored as -180,000,000,000. Lost is counted in nanodegrees,
    /// from the rounded count before it comes into range.
    ///
    /// # Errors
    ///
    /// `working_fault`, and that for no input: the product and the rounding cannot fail,
    /// as `times_measure` and `Division::round` say, and whole turns bring any whole count
    /// into range. Never `angle_range`.
    ///
    /// Used by: the Studio angle reader.
    pub fn to_angle(self, measure: Ratio, rounding: Rounding) -> Result<Rounded<Angle>, Refusal> {
        let (count, lost) = self.times_measure(measure)?.round(rounding.direction)?;
        let angle = Angle::from_wide(count)?;
        Ok(Rounded::new(angle, Loss::Exact(lost), rounding.cause))
    }

    /// Becomes a skew: a named rounding of the decimal times `measure`, the nanodegrees in
    /// one of what was typed. The range is checked after the rounding, so 89.9999999995
    /// degrees is 89,999,999,999 down and refused nearest or up. Lost is in nanodegrees.
    ///
    /// # Errors
    ///
    /// `skew_range` when the rounded result is not strictly between -90 and +90 degrees.
    /// `working_fault` for no input, as `times_measure` and `Division::round` say.
    ///
    /// Used by: none yet.
    pub fn to_skew(self, measure: Ratio, rounding: Rounding) -> Result<Rounded<Skew>, Refusal> {
        let (count, lost) = self.times_measure(measure)?.round(rounding.direction)?;
        let skew = Skew::from_wide(count)?;
        Ok(Rounded::new(skew, Loss::Exact(lost), rounding.cause))
    }

    /// Makes a decimal from working digits, checking both limits. Its one refusal is
    /// `decimal_range`: digits that do not fit 64 bits are past 18 digits too.
    fn from_wide(digits: i128, places: u8) -> Result<Decimal, Refusal> {
        let digits = i64::try_from(digits).or(Err(Refusal::DecimalRange))?;
        if LARGEST_DIGITS.holds(digits) && places <= MOST_PLACES {
            Ok(Decimal { digits, places })
        } else {
            Err(Refusal::DecimalRange)
        }
    }

    /// The digits this decimal would have at the larger of its own count of places and
    /// `other`'s. Whatever the two decimals, that is at most 18 places more, so the power of
    /// ten is at most 10^18, the digits are below 10^18, and the product is below 10^36: no
    /// step here stops at a limit.
    fn digits_beside(self, other: Decimal) -> i128 {
        let more_places = self.places.max(other.places).abs_diff(self.places);
        let ten_to_more = 10_i128.saturating_pow(u32::from(more_places));
        i128::from(self.digits).saturating_mul(ten_to_more)
    }

    /// The decimal times a measure, as an exact count of steps: the digits times the
    /// measure's top, over ten to the places times the measure's bottom. It gives
    /// `working_fault` for no input: ten to at most 18 places, times a bottom from 1 to
    /// 2^63 - 1, is above zero and at most 123 bits.
    fn times_measure(self, measure: Ratio) -> Result<Division, Refusal> {
        let fault = Refusal::WorkingFault;
        let ten_to_places = 10_i128.checked_pow(u32::from(self.places)).ok_or(fault)?;
        let bottom = ten_to_places.checked_mul(i128::from(measure.bottom()));
        Ok(Division {
            top: working::wide_product(self.digits, measure.top()),
            bottom: bottom.ok_or(fault)?,
        })
    }

    /// Rounds an exact count of steps of the last of `places` places, once, and makes the
    /// decimal. Both limits of a decimal are checked on the rounded result, which gives
    /// `decimal_range`. It gives `working_fault` only for a division whose bottom is not
    /// above zero, which no caller passes.
    fn rounded(
        exact: Division,
        places: u8,
        rounding: Rounding,
    ) -> Result<Rounded<Decimal>, Refusal> {
        let (digits, lost) = exact.round(rounding.direction)?;
        let decimal = Decimal::from_wide(digits, places)?;
        Ok(Rounded::new(decimal, Loss::Exact(lost), rounding.cause))
    }
}

impl PartialOrd for Decimal {
    fn partial_cmp(&self, other: &Decimal) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Decimal {
    /// Orders by amount, then by places, fewer first, so the order agrees with equality.
    fn cmp(&self, other: &Decimal) -> Ordering {
        self.compare_amount(*other)
            .then(self.places.cmp(&other.places))
    }
}

/// The sum of two counts of places. Each is at most 255, so the sum is far inside 32 bits
/// and the adding never stops at a limit.
fn places_sum(first: u8, second: u8) -> u32 {
    u32::from(first).saturating_add(u32::from(second))
}

/// An exact value counted in steps of the last of `held` places, counted instead in steps
/// of the last of `wanted` places. For more places a power of ten goes on the top; for
/// fewer, on the bottom. The bounds below rest on its three callers, which pass a bottom
/// of 1 or, from `divide`, the size of a divisor's digits, which is from 1 to 10^18 - 1.
///
/// On the top, a failed step is `decimal_range`. A power of ten that will not form means
/// 39 places or more are wanted; `divide` adds at most 18 of the divisor's, so more than
/// 18 were asked for. A top past 2^127 - 1 is above 1.7 x 10^38 over a bottom below 10^18,
/// so the result is above 1.7 x 10^20, which has 21 digits (Dec 6); nothing larger is
/// formed.
///
/// On the bottom, a failed step is `working_fault`, which no caller's input causes.
/// `multiply_to_places` drops at most 36 places from a bottom of 1, `to_places` at most 18
/// from a bottom of 1, and `divide` at most 18 from a bottom below 10^18. So the power of
/// ten is at most 10^36, and so is the bottom.
fn recounted(exact: Division, places: Places) -> Result<Division, Refusal> {
    let (fault, past_limit) = (Refusal::WorkingFault, Refusal::DecimalRange);
    if let Some(more_places) = places.wanted.checked_sub(places.held) {
        let ten_to_more = 10_i128.checked_pow(more_places).ok_or(past_limit)?;
        let top = exact.top.checked_mul(ten_to_more).ok_or(past_limit)?;
        return Ok(Division { top, ..exact });
    }
    let fewer_places = places.held.abs_diff(places.wanted);
    let ten_to_fewer = 10_i128.checked_pow(fewer_places).ok_or(fault)?;
    let bottom = exact.bottom.checked_mul(ten_to_fewer).ok_or(fault)?;
    Ok(Division { bottom, ..exact })
}
