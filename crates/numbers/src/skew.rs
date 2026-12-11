//! A skew: a slant, as a whole number of nanodegrees (build guide N5; brief, Skw 1).
//!
//! A skew lies strictly between -90 and +90 degrees, because at a quarter turn a slant has
//! no finite size. It is its own type, so it cannot be swapped with the angle that sits
//! beside it in a transform, and nothing mixes the two.
//!
//! Used by: `decimal`, `double`.

use crate::refusal::Refusal;
use crate::working::Limit;

/// The largest skew, in nanodegrees: one short of a quarter turn (decision 13). The
/// smallest is its negative.
const LARGEST_SKEW: Limit = Limit(89_999_999_999);

/// A whole number of nanodegrees from -89,999,999,999 to 89,999,999,999. Compare and equal
/// go by count.
///
/// Used by: `Decimal::to_skew`, `double::skew_from_bits`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Skew {
    count: i64,
}

impl Skew {
    /// Makes a skew from a count of nanodegrees.
    ///
    /// # Errors
    ///
    /// `skew_range` when the count is outside -89,999,999,999 to 89,999,999,999.
    ///
    /// Used by: `Skew::from_wide`.
    pub fn new(count: i64) -> Result<Skew, Refusal> {
        if LARGEST_SKEW.holds(count) {
            Ok(Skew { count })
        } else {
            Err(Refusal::SkewRange)
        }
    }

    /// The count of nanodegrees, exactly as held.
    ///
    /// Used by: none yet.
    pub fn count(self) -> i64 {
        self.count
    }

    /// Changes the sign, exactly. Never refused: the limits are the same on both sides of
    /// zero.
    ///
    /// Used by: none yet.
    #[must_use]
    pub fn negate(self) -> Skew {
        // The count is at least -89,999,999,999, so the change of sign is exact.
        Skew {
            count: self.count.saturating_neg(),
        }
    }

    /// Makes a skew from a working count of nanodegrees, which may be far past a skew's
    /// limits. Its one refusal is `skew_range`: a count that does not fit 64 bits is out
    /// of range too.
    ///
    /// Used by: `Decimal::to_skew`, `double::skew_from_bits`.
    pub(crate) fn from_wide(count: i128) -> Result<Skew, Refusal> {
        Skew::new(i64::try_from(count).or(Err(Refusal::SkewRange))?)
    }
}
