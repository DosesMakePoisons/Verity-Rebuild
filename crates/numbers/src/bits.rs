//! Reading a double's 64 bits, and the exact count of steps a finite double comes to when
//! it is multiplied by a measure (brief, Dbl 2 and Dbl 3). Whole-number work only: no
//! double type is named or used.
//!
//! The bits are laid out as IEEE 754 lays out a 64-bit double: the top bit is the sign, the
//! next 11 the exponent, the low 52 the fraction. An exponent of 2,047 is not-a-number or
//! an infinity. An exponent of 0 is the fraction times 2^-1074. Any other exponent `e` is
//! (2^52 + the fraction) times 2^(e - 1,075). So a finite double is a whole number below
//! 2^53 times a power of two from 2^-1074 to 2^971.
//!
//! Used by: `double`.

use crate::angle;
use crate::ratio::Ratio;
use crate::refusal::Refusal;
use crate::rounding::{Direction, Loss, Mark};
use crate::working::{self, Division};

/// A finite double times a measure, exactly, as a count of steps: `top` times two to the
/// `power`, over `bottom`, below zero when `is_below_zero`.
///
/// Used by: the four functions of `double`.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Measured {
    is_below_zero: bool,
    /// The double's whole number times the size of the measure's top, from zero up: below
    /// 2^53 times at most 2^63, so at most 116 bits.
    top: i128,
    /// The power of two the double carries, from -1,074 to 971.
    power: i32,
    /// The measure's bottom, above zero and at most 2^63 - 1.
    bottom: i128,
}

/// What a count of steps comes to once its power of two is applied.
#[derive(Debug, Clone, Copy)]
enum Worth {
    /// An exact division whose top and bottom each fit 128 bits.
    Fraction(Division),
    /// Not zero, yet too near zero to state: its bottom in lowest terms is past 2^127 - 1.
    /// Its top is below 2^116, so it is nearer zero than 2^116 over 2^127, which is
    /// 1/2,048 of a step (Dbl 3). Its loss is then a mark, not a fraction.
    TooFine,
    /// Too far from zero for any count: its top is past 2^127 - 1. Its bottom is below
    /// 2^63, so it is more than 2^64 steps from zero.
    TooLarge,
}

/// The top bit, which holds the sign.
const SIGN_BIT: u64 = 1 << 63;

/// How many low bits hold the fraction.
const FRACTION_BITS: u32 = 52;

/// The low 52 bits, which hold the fraction.
const FRACTION_MASK: u64 = (1 << FRACTION_BITS) - 1;

/// The 11 bits of the exponent, once the fraction is shifted away.
const EXPONENT_MASK: u64 = 0x7FF;

/// The exponent that marks not-a-number and the infinities.
const NOT_FINITE_EXPONENT: u64 = 2_047;

/// The one that stands in front of the fraction for every exponent but 0.
const IMPLIED_ONE: u64 = 1 << FRACTION_BITS;

/// What is taken from an exponent to give the power of two that the whole number carries.
const EXPONENT_OFFSET: i32 = 1_075;

/// The power of two that an exponent of 0 carries.
const SMALLEST_POWER: i32 = -1_074;

impl Measured {
    /// Reads the bits and multiplies by the measure. It gives `not_finite` for an exponent
    /// of 2,047, whatever the sign, the fraction or the measure, before anything else, and
    /// for nothing else. It gives `working_fault` for no input. An exponent of at most
    /// 2,046 fits 32 bits and, less 1,075, lies from -1,075 to 971. An exponent of 0 then
    /// takes the power -1,074 instead, so the power kept lies from -1,074 to 971. And a
    /// whole number below 2^53 times a top of at most 2^63 - 1 in size is below 2^116.
    ///
    /// Used by: the four functions of `double`.
    pub(crate) fn new(bits: u64, measure: Ratio) -> Result<Measured, Refusal> {
        let fault = Refusal::WorkingFault;
        let exponent = (bits >> FRACTION_BITS) & EXPONENT_MASK;
        if exponent == NOT_FINITE_EXPONENT {
            return Err(Refusal::NotFinite);
        }
        let fraction = bits & FRACTION_MASK;
        let lowered = i32::try_from(exponent).or(Err(fault))?;
        let lowered = lowered.checked_sub(EXPONENT_OFFSET).ok_or(fault)?;
        let (whole, power) = if exponent == 0 {
            (fraction, SMALLEST_POWER)
        } else {
            (fraction | IMPLIED_ONE, lowered)
        };
        let top_size = i128::from(measure.top().unsigned_abs());
        let top = i128::from(whole).checked_mul(top_size).ok_or(fault)?;
        let has_sign_bit = bits & SIGN_BIT != 0;
        Ok(Measured {
            is_below_zero: top != 0 && has_sign_bit != (measure.top() < 0),
            top,
            power,
            bottom: i128::from(measure.bottom()),
        })
    }

    /// Takes whole turns out of a count of nanodegrees whose `power` is above zero, as that
    /// power of two is applied, so the working fits however large the double (Dbl 2). The
    /// power is then 0. A count whose power is 0 or less is handed back as it is. Only the
    /// size is changed, so a half still goes by the sign of the exact value.
    ///
    /// It gives `working_fault` for no input. One whole turn's worth of the top is the
    /// bottom, from 1 to 2^63 - 1, times the 360,000,000,000 nanodegrees of a turn, which
    /// are below 2^39: above zero and below 2^102. So each remainder can be taken, the top
    /// is kept below 2^102, and doubled it is below 2^103.
    ///
    /// Used by: `double::angle_from_bits`.
    pub(crate) fn without_whole_turns(self) -> Result<Measured, Refusal> {
        if self.power <= 0 {
            return Ok(self);
        }
        let fault = Refusal::WorkingFault;
        let turn = i128::from(angle::WHOLE_TURN);
        let turn = self.bottom.checked_mul(turn).ok_or(fault)?;
        let mut top = self.top.checked_rem(turn).ok_or(fault)?;
        for _ in 0..self.power {
            let doubled = top.checked_mul(2).ok_or(fault)?;
            top = doubled.checked_rem(turn).ok_or(fault)?;
        }
        Ok(Measured {
            is_below_zero: self.is_below_zero && top != 0,
            top,
            power: 0,
            ..self
        })
    }

    /// Rounds the count to a whole number of steps, once, and says what was lost: the
    /// exact fraction, or a mark where that fraction cannot be stated. `None` is a real
    /// answer: the count is more than 2^64 steps from zero, outside the range of a length,
    /// a count of child steps and a skew. It gives `working_fault` for no input, as `worth`
    /// and `Division::round` say: every division `worth` hands back has a bottom above zero.
    ///
    /// Used by: the four functions of `double`.
    pub(crate) fn round(self, direction: Direction) -> Result<Option<(i128, Loss)>, Refusal> {
        match self.worth()? {
            Worth::Fraction(exact) => {
                let (whole, lost) = exact.round(direction)?;
                Ok(Some((whole, Loss::Exact(lost))))
            }
            Worth::TooFine => Ok(Some(self.round_too_fine(direction))),
            Worth::TooLarge => Ok(None),
        }
    }

    /// Applies the power of two: on the top from 2^0 up, and on the bottom below that. The
    /// top may then be too large, or the bottom too fine; neither is a failure. It gives
    /// `working_fault` for no input, as the two functions it calls say.
    fn worth(self) -> Result<Worth, Refusal> {
        if self.top == 0 {
            Ok(Worth::Fraction(Division { top: 0, bottom: 1 }))
        } else if self.power < 0 {
            self.with_power_on_bottom()
        } else {
            self.with_power_on_top()
        }
    }

    /// Multiplies the top by the power of two, for a power from 2^0 up. It gives
    /// `working_fault` for no input: `worth` sends it no power below 2^0, and the top is
    /// from zero up, so it takes its sign back. A power below 2^0 is checked for here all the
    /// same, so the answer is a fault and never a wrong count, whoever calls.
    fn with_power_on_top(self) -> Result<Worth, Refusal> {
        let doublings = u32::try_from(self.power).or(Err(Refusal::WorkingFault))?;
        let twos = 2_i128.checked_pow(doublings);
        let Some(top) = twos.and_then(|twos| self.top.checked_mul(twos)) else {
            return Ok(Worth::TooLarge);
        };
        let top = working::with_sign(top, self.is_below_zero)?;
        let bottom = self.bottom;
        Ok(Worth::Fraction(Division { top, bottom }))
    }

    /// Multiplies the bottom by the power of two, for a power below 2^0, after everything
    /// that cancels has been cancelled.
    ///
    /// It gives `working_fault` for no input. `worth` sends it no power above 2^0 and no top
    /// of zero. A top that is not zero has at most 127 low zero bits, so the shift can be
    /// taken. No more twos are cancelled than the power holds. The bottom is above zero, so
    /// the cancelling cannot fail, and the top is from zero up, so it takes its sign back.
    ///
    /// It does not rest on `worth` for safety, only for the answer. The power's sign and the
    /// shift are both checked here: a power above 2^0, or a shift by 128 bits, which a top
    /// of zero would ask for under a power of 2^-128 or less, is a fault. Unchecked, that
    /// shift would stop a debug build and give a wrong count in a release build.
    fn with_power_on_bottom(self) -> Result<Worth, Refusal> {
        let fault = Refusal::WorkingFault;
        let halvings = self.power.checked_neg().ok_or(fault)?;
        let twos = u32::try_from(halvings).or(Err(fault))?;
        // Twos in the top cancel against the power of two. If any of that power is left,
        // the top is odd, so the common factor of top and bottom is all that is left to
        // cancel, and the bottom times the power left is the bottom in lowest terms.
        let cancelled = self.top.trailing_zeros().min(twos);
        let twos_left = twos.checked_sub(cancelled).ok_or(fault)?;
        let halved = Division {
            top: self.top.checked_shr(cancelled).ok_or(fault)?,
            bottom: self.bottom,
        };
        let reduced = halved.lowest_terms()?;
        let twos_left = 2_i128.checked_pow(twos_left);
        let Some(bottom) = twos_left.and_then(|twos| reduced.bottom.checked_mul(twos)) else {
            return Ok(Worth::TooFine);
        };
        let top = working::with_sign(reduced.top, self.is_below_zero)?;
        Ok(Worth::Fraction(Division { top, bottom }))
    }

    /// The whole number and the mark for a count that is not zero and is nearer zero than
    /// 1/2,048 of a step. The mark goes by the sign of the count, not of the double.
    fn round_too_fine(self, direction: Direction) -> (i128, Loss) {
        let (whole, mark) = match (self.is_below_zero, direction) {
            (false, Direction::Nearest | Direction::Down) => (0, Mark::JustBelow),
            (false, Direction::Up) => (1, Mark::AlmostStepAbove),
            (true, Direction::Nearest | Direction::Up) => (0, Mark::JustAbove),
            (true, Direction::Down) => (-1, Mark::AlmostStepBelow),
        };
        (whole, Loss::Mark(mark))
    }
}
