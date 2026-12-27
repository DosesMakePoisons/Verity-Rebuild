//! An exact ratio of two whole numbers, so a scale such as 1:50 is exact (build guide N4;
//! brief, Rat 1 to Rat 7).
//!
//! A ratio is always in lowest terms, with its sign on the top and zero as 0/1, so equal
//! ratios are stored the same way. A flip is a ratio with a negative top (N6). No ratio
//! operation rounds; a result that will not fit is a refusal.
//!
//! Used by: `measure`, `length`, `child_steps`, `fraction`, `unrounded`, `decimal`, `bits`,
//! `double`, `line`, and, outside Numbers, Document, Shapes, Studio, Text Seam, the breaker,
//! the stand-in and the desktop host.

use std::cmp::Ordering;

use crate::refusal::Refusal;
use crate::working::{self, Division, Limit};

/// An exact ratio. The top is from -(2^63 - 1) to 2^63 - 1 and the bottom from 1 to
/// 2^63 - 1, in lowest terms.
///
/// Used by: the seven constants of `measure`; `Length::scale`,
/// `Length::scale_to_child_steps`; `ChildSteps::scale`, `ChildSteps::scale_to_length`;
/// `UnroundedLength::scale`, `UnroundedLength::scale_to_child_steps`;
/// `UnroundedChildSteps::scale`, `UnroundedChildSteps::scale_to_length`; `Fraction::scale`;
/// `Decimal::to_ratio`, `Decimal::to_length`, `Decimal::to_child_steps`,
/// `Decimal::to_angle`, `Decimal::to_skew`, `Decimal::times_measure`; `Measured::new`;
/// `double::length_from_bits`, `double::child_steps_from_bits`, `double::angle_from_bits`,
/// `double::skew_from_bits`; `line::badness`; and, outside Numbers, Document, Shapes, Studio,
/// Text Seam, the breaker, the stand-in and the desktop host.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ratio {
    top: i64,
    bottom: i64,
}

/// The largest top a ratio holds, and the largest bottom: 2^63 - 1 (decision 3). The
/// smallest top is its negative, so changing a ratio's sign always fits.
const LARGEST_TOP: Limit = Limit(i64::MAX);

impl Ratio {
    /// Makes the ratio `top / bottom`. A negative bottom gives its sign to the top, common
    /// factors are cancelled, and only then are the limits checked, so -2^63 over 2 is taken.
    ///
    /// # Errors
    ///
    /// `zero_bottom` for a bottom of zero, before anything else. `ratio_range` when the
    /// ratio in lowest terms has a top or a bottom past 2^63 - 1 in size. `working_fault`
    /// for no input: the bottom is not zero and takes its own sign, so it is above zero,
    /// and the cancelling, in 128 bits, cannot fail.
    ///
    /// Used by: `Decimal::to_ratio`, Shapes, Studio, Text Seam, the breaker, the stand-in and
    /// the desktop host.
    pub fn new(top: i64, bottom: i64) -> Result<Ratio, Refusal> {
        if bottom == 0 {
            return Err(Refusal::ZeroBottom);
        }
        // Worked in 128 bits, because -2^63 with its sign changed is 2^63 and does not fit
        // 64 (Rat 2). Both numbers take the bottom's sign, which puts the bottom above zero.
        let sign = bottom.signum();
        let exact = Division {
            top: working::wide_product(top, sign),
            bottom: working::wide_product(bottom, sign),
        };
        Ratio::from_lowest_terms(exact.lowest_terms()?)
    }

    /// The top, which carries the sign.
    ///
    /// Used by: `Length::scale`, `Length::scale_to_child_steps`, `ChildSteps::scale`,
    /// `ChildSteps::scale_to_length`, `Fraction::scale`, `Decimal::times_measure`,
    /// `Measured::new`, `line::badness`, Document, Shapes, Studio physical length display,
    /// cropping and area measuring, the breaker's Exact and way in, and the desktop host.
    pub fn top(self) -> i64 {
        self.top
    }

    /// The bottom, always above zero.
    ///
    /// Used by: the same items as `top`, except that Studio calls it only for physical length
    /// display, and the breaker only in Exact.
    pub fn bottom(self) -> i64 {
        self.bottom
    }

    /// Multiplies two ratios exactly. Factors are cancelled across before anything is
    /// multiplied, so a product that fits in lowest terms is never refused.
    ///
    /// # Errors
    ///
    /// `ratio_range` only when the result in lowest terms does not fit. `working_fault` for
    /// no input: a ratio's bottom is above zero, so the cancelling cannot fail, and each
    /// product is of two numbers of at most 2^63 - 1 in size, so at most 126 bits.
    ///
    /// Used by: Document, Shapes, Studio centimetre and metre conversion and cropping, and
    /// the desktop host.
    pub fn multiply(self, other: Ratio) -> Result<Ratio, Refusal> {
        let fault = Refusal::WorkingFault;
        let one = Division {
            top: i128::from(self.top),
            bottom: i128::from(other.bottom),
        };
        let across = Division {
            top: i128::from(other.top),
            bottom: i128::from(self.bottom),
        };
        let (one, across) = (one.lowest_terms()?, across.lowest_terms()?);
        Ratio::from_lowest_terms(Division {
            top: one.top.checked_mul(across.top).ok_or(fault)?,
            bottom: one.bottom.checked_mul(across.bottom).ok_or(fault)?,
        })
    }

    /// Turns the ratio over: swaps top and bottom and keeps the sign on the top.
    ///
    /// # Errors
    ///
    /// `divide_by_zero` for 0/1, its one refusal.
    ///
    /// Used by: Document, Shapes and Studio.
    pub fn turn_over(self) -> Result<Ratio, Refusal> {
        match self.top.cmp(&0) {
            Ordering::Equal => Err(Refusal::DivideByZero),
            Ordering::Greater => Ok(Ratio {
                top: self.bottom,
                bottom: self.top,
            }),
            // Below zero: the sign is taken off, the two are swapped, and it is put back.
            Ordering::Less => self.negate().turn_over().map(Ratio::negate),
        }
    }

    /// Changes the ratio's sign, which flips an axis. Zero stays 0/1, and twice gives the
    /// same ratio back. Never refused.
    ///
    /// Used by: `Ratio::turn_over`, `Ratio::minus`, Document and the desktop host.
    #[must_use]
    pub fn negate(self) -> Ratio {
        // The top is at least -(2^63 - 1), so the change of sign is exact.
        Ratio {
            top: self.top.saturating_neg(),
            bottom: self.bottom,
        }
    }

    /// Adds two ratios exactly. The sum is worked in 128 bits and cancelled, and only then
    /// are the limits checked, so a sum that fits in lowest terms is never refused (C3).
    ///
    /// # Errors
    ///
    /// `ratio_range` only when the sum in lowest terms does not fit. `working_fault` for no
    /// input: each cross product is at most (2^63 - 1)^2 in size, so their sum is below
    /// 2^127; and the bottom is the product of two bottoms above zero, so the cancelling
    /// cannot fail.
    ///
    /// Used by: `Ratio::minus`, Document and Studio cropping.
    pub fn plus(self, other: Ratio) -> Result<Ratio, Refusal> {
        let top = working::wide_product(self.top, other.bottom)
            .checked_add(working::wide_product(other.top, self.bottom))
            .ok_or(Refusal::WorkingFault)?;
        let bottom = working::wide_product(self.bottom, other.bottom);
        Ratio::from_lowest_terms(Division { top, bottom }.lowest_terms()?)
    }

    /// Subtracts `other` exactly, as `plus` adds.
    ///
    /// # Errors
    ///
    /// `ratio_range` only when the difference in lowest terms does not fit. `working_fault`
    /// for no input, as in `plus`.
    ///
    /// Used by: Document and Studio cropping.
    pub fn minus(self, other: Ratio) -> Result<Ratio, Refusal> {
        self.plus(other.negate())
    }

    /// The ratio `steps / 1`, for a whole number written out in the source, such as a
    /// measure. It is not checked, and it is the one maker of the part that is not: a top of
    /// -2^63 would break what `negate` rests on. Each of its callers is a constant far
    /// inside the limits.
    ///
    /// Used by: the seven constants of `measure`.
    pub(crate) const fn whole(steps: i64) -> Ratio {
        Ratio {
            top: steps,
            bottom: 1,
        }
    }

    /// Makes a ratio from a division already in lowest terms, checking the limits. A top
    /// or a bottom that does not fit 64 bits is past them, and so is a top of -2^63.
    fn from_lowest_terms(exact: Division) -> Result<Ratio, Refusal> {
        let top = i64::try_from(exact.top).or(Err(Refusal::RatioRange))?;
        let bottom = i64::try_from(exact.bottom).or(Err(Refusal::RatioRange))?;
        if LARGEST_TOP.holds(top) {
            Ok(Ratio { top, bottom })
        } else {
            Err(Refusal::RatioRange)
        }
    }
}

impl PartialOrd for Ratio {
    fn partial_cmp(&self, other: &Ratio) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Ratio {
    /// Compares two ratios exactly, by their cross products, each at most 126 bits (Rat 6).
    /// Both bottoms are above zero, so the order of the products is the order of the ratios.
    fn cmp(&self, other: &Ratio) -> Ordering {
        working::wide_product(self.top, other.bottom)
            .cmp(&working::wide_product(other.top, self.bottom))
    }
}
