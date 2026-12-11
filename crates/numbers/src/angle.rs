//! An angle: a whole number of nanodegrees (build guide N5, N6; brief, Ang 1 to Ang 5).
//!
//! An angle runs from -180 degrees inclusive to +180 degrees exclusive, so each direction
//! has one spelling and equal turns compare and seal as equal. A sum, or a rounded angle,
//! comes back into that range by whole turns and is never refused. A positive angle turns
//! the first axis toward the second. A skew is a different type (`skew`).
//!
//! Used by: `decimal`, `bits`, `double`.

use crate::quarter_turn::QuarterTurns;
use crate::refusal::Refusal;

/// A quarter turn, in nanodegrees: 90 degrees.
const QUARTER_TURN: i64 = 90_000_000_000;

/// A half turn, in nanodegrees. An angle is from minus this, inclusive, up to this,
/// exclusive (decision 12).
const HALF_TURN: i64 = 180_000_000_000;

/// A whole turn, in nanodegrees.
///
/// Used by: `Angle::new_by_whole_turns`, `Angle::from_wide`, `Measured::without_whole_turns`.
pub(crate) const WHOLE_TURN: i64 = 360_000_000_000;

/// A whole number of nanodegrees from -180,000,000,000 to 179,999,999,999. Compare and equal
/// go by count.
///
/// Used by: `Decimal::to_angle`, `double::angle_from_bits`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Angle {
    count: i64,
}

impl Angle {
    /// Makes an angle from a count of nanodegrees that is already in range.
    ///
    /// # Errors
    ///
    /// `angle_range` when the count is outside -180,000,000,000 to 179,999,999,999.
    ///
    /// Used by: none yet.
    pub fn new(count: i64) -> Result<Angle, Refusal> {
        if (-HALF_TURN..HALF_TURN).contains(&count) {
            Ok(Angle { count })
        } else {
            Err(Refusal::AngleRange)
        }
    }

    /// Makes an angle from any count of nanodegrees, brought into range by whole turns,
    /// exactly. Never refused: a half turn comes back as -180,000,000,000.
    ///
    /// Used by: `Angle::plus`, `Angle::minus`, `Angle::negate`, `Angle::from_wide`.
    pub fn new_by_whole_turns(count: i64) -> Angle {
        // The remainder is from 0 up to a whole turn. From a half turn up it gives back a
        // whole turn and lands from minus a half turn up to 0, so no step is near a limit.
        let within_turn = count.rem_euclid(WHOLE_TURN);
        let count = if within_turn < HALF_TURN {
            within_turn
        } else {
            within_turn.saturating_sub(WHOLE_TURN)
        };
        Angle { count }
    }

    /// The count of nanodegrees, exactly as held.
    ///
    /// Used by: none yet.
    pub fn count(self) -> i64 {
        self.count
    }

    /// Adds two angles exactly and brings the sum into range by whole turns. Never refused.
    ///
    /// Used by: none yet.
    #[must_use]
    pub fn plus(self, other: Angle) -> Angle {
        // Two counts of at most a half turn in size: the sum is far inside 64 bits.
        Angle::new_by_whole_turns(self.count.saturating_add(other.count))
    }

    /// Subtracts `other` exactly and brings the difference into range by whole turns. Never
    /// refused.
    ///
    /// Used by: none yet.
    #[must_use]
    pub fn minus(self, other: Angle) -> Angle {
        // Two counts of at most a half turn in size: the difference is far inside 64 bits.
        Angle::new_by_whole_turns(self.count.saturating_sub(other.count))
    }

    /// Changes the sign exactly and brings the result into range, so a half turn, sign
    /// changed, is itself. Never refused.
    ///
    /// Used by: none yet.
    #[must_use]
    pub fn negate(self) -> Angle {
        // A count of at most a half turn in size, so the change of sign is exact.
        Angle::new_by_whole_turns(self.count.saturating_neg())
    }

    /// How many quarter turns the angle is, when it is exactly none, one, two or three:
    /// 0, 90, -180 and -90 degrees. Every other angle answers `None` and is shape work's.
    ///
    /// Used by: none yet.
    pub fn quarter_turns(self) -> Option<QuarterTurns> {
        // An angle stops short of +180 degrees, so two quarter turns are held as -180
        // degrees and three as -90 (decision 12). A pattern cannot change a sign, so the
        // two counts are named here.
        const MINUS_HALF_TURN: i64 = -HALF_TURN;
        const MINUS_QUARTER_TURN: i64 = -QUARTER_TURN;
        match self.count {
            0 => Some(QuarterTurns::Zero),
            QUARTER_TURN => Some(QuarterTurns::One),
            MINUS_HALF_TURN => Some(QuarterTurns::Two),
            MINUS_QUARTER_TURN => Some(QuarterTurns::Three),
            _ => None,
        }
    }

    /// Brings a working count of nanodegrees into range by whole turns, however large it
    /// is. It gives `working_fault` for no input, and no other refusal: a count from 0 up to
    /// a whole turn, which is below 2^39, always fits 64 bits.
    ///
    /// Used by: `Decimal::to_angle`, `double::angle_from_bits`.
    pub(crate) fn from_wide(count: i128) -> Result<Angle, Refusal> {
        // Two steps, because the count may be past 64 bits. First it comes into one whole
        // turn, from 0 up, which fits. `new_by_whole_turns` then brings that into an
        // angle's own range, which starts at minus a half turn.
        let within_turn = count.rem_euclid(i128::from(WHOLE_TURN));
        let within_turn = i64::try_from(within_turn).or(Err(Refusal::WorkingFault))?;
        Ok(Angle::new_by_whole_turns(within_turn))
    }
}
