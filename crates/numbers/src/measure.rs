//! The measures: the ratio of steps to one of something typed (brief, Len 1 and Chi 1).
//!
//! A typed number becomes whole steps by a named rounding of the number times its measure
//! (`Decimal::to_length` and the like, and the functions of `double`). Each measure has a
//! bottom of 1. A child step is 1/1,000 of a unit, so each child measure is 1,000 times the
//! unit's.
//!
//! Used by: the Studio physical length reader and display conversions.

use crate::ratio::Ratio;

/// Units to the point, which is 1/72 inch.
///
/// Used by: Studio physical lengths.
pub const UNITS_PER_POINT: Ratio = Ratio::whole(50_800);

/// Units to the inch.
///
/// Used by: Studio physical lengths.
pub const UNITS_PER_INCH: Ratio = Ratio::whole(3_657_600);

/// Units to the millimetre.
///
/// Used by: Studio physical lengths.
pub const UNITS_PER_MILLIMETRE: Ratio = Ratio::whole(144_000);

/// Child steps to the point.
///
/// Used by: none yet.
pub const CHILD_STEPS_PER_POINT: Ratio = Ratio::whole(50_800_000);

/// Child steps to the inch.
///
/// Used by: none yet.
pub const CHILD_STEPS_PER_INCH: Ratio = Ratio::whole(3_657_600_000);

/// Child steps to the millimetre.
///
/// Used by: none yet.
pub const CHILD_STEPS_PER_MILLIMETRE: Ratio = Ratio::whole(144_000_000);

/// Nanodegrees to the degree, for an angle or a skew.
///
/// Used by: none yet.
pub const NANODEGREES_PER_DEGREE: Ratio = Ratio::whole(1_000_000_000);
