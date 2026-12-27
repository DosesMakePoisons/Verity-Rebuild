//! The part's one list of refusals (build guide H7, R10; brief, Gen 4 and Gen 7).
//!
//! A refusal is a returned value, never a panic. Each has a short fixed name that is
//! published, so a name is never taken back or given a new meaning. The first ten variants
//! are the causes of the brief's table, in its order; the next three, `StrainRange`,
//! `NoWeight` and `WeightRange`, are those of the two line operations (brief, 3.9). Where
//! two of them hold, an operation names the one that stands earlier here; each operation's
//! own order of checks does that, and its `# Errors` section says which comes first. The
//! last, `WorkingFault`, is not a cause: it is what a step that no input can reach returns
//! (ruling C16).
//!
//! Used by: every function of the part that returns a `Result`, public or private; and,
//! outside Numbers, Shapes, Studio, Text Seam and the breaker.

use std::error::Error;
use std::fmt;

/// Why an operation of Numbers declined to give a result. A refusal says what its name says
/// and no more, so no variant carries data.
///
/// Used by: every function of the part that returns a `Result`, public or private; and,
/// outside Numbers, Shapes, Studio, Text Seam and the breaker.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    /// 64 bits that stand for not-a-number or an infinity.
    NotFinite,
    /// A ratio made with a bottom of zero.
    ZeroBottom,
    /// Dividing by a zero ratio or a zero decimal.
    DivideByZero,
    /// A ratio outside the limits a ratio may hold.
    RatioRange,
    /// A decimal above 18 digits, or a count of places outside 0 to 18.
    DecimalRange,
    /// A length out of range.
    LengthRange,
    /// A count of child steps out of range.
    ChildStepRange,
    /// An unrounded count whose top or bottom, in lowest terms, is past 2^127 - 1.
    UnroundedRange,
    /// An angle out of range.
    AngleRange,
    /// A skew out of range.
    SkewRange,
    /// A strain whose top, in size, or whose bottom, in lowest terms, is past 2^37.
    ///
    /// Used by: `line::badness`, and the breaker's Exact score for a strain past 64 bits.
    StrainRange,
    /// No weight to share by, or every weight is nought.
    ///
    /// Used by: `line::sum_weights`.
    NoWeight,
    /// A weight below nought, or weights that add up to more than 2^63 - 1.
    ///
    /// Used by: `line::sum_weights`; the breaker's `set.rs`.
    WeightRange,
    /// A fault in Numbers itself, not in what it was given: a step that a written bound
    /// shows cannot fail did fail. No input causes it. An operation returns it only where
    /// it has met none of the causes above, and never in place of one.
    ///
    /// Used by: every operation that returns a `Result`, except `Ratio::turn_over` and the
    /// makers `Length::new`, `ChildSteps::new`, `Decimal::new`, `Angle::new` and
    /// `Skew::new`, which have no such step; and private helpers that check
    /// steps proved to be within bounds; and, outside Numbers, the breaker's `Exact::new`.
    WorkingFault,
}

impl Refusal {
    /// The refusal's short fixed name, by which it is found whatever its wording.
    ///
    /// Used by: the breaker's `Refusal::name`, which passes it on.
    pub fn name(self) -> &'static str {
        match self {
            Self::NotFinite => "not_finite",
            Self::ZeroBottom => "zero_bottom",
            Self::DivideByZero => "divide_by_zero",
            Self::RatioRange => "ratio_range",
            Self::DecimalRange => "decimal_range",
            Self::LengthRange => "length_range",
            Self::ChildStepRange => "child_step_range",
            Self::UnroundedRange => "unrounded_range",
            Self::AngleRange => "angle_range",
            Self::SkewRange => "skew_range",
            Self::StrainRange => "strain_range",
            Self::NoWeight => "no_weight",
            Self::WeightRange => "weight_range",
            Self::WorkingFault => "working_fault",
        }
    }
}

impl fmt::Display for Refusal {
    /// Writes the refusal as one plain sentence. Each sentence is kept on one line so that a
    /// search for the words on screen finds it.
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(match self {
            Self::NotFinite => "the number is not finite: it is not-a-number or an infinity",
            Self::ZeroBottom => "a ratio cannot have a bottom of zero",
            Self::DivideByZero => "cannot divide by zero",
            Self::RatioRange => "the ratio is outside the limits a ratio may hold",
            Self::DecimalRange => {
                "the decimal needs more than 18 digits, or places outside 0 to 18"
            }
            Self::LengthRange => "the length is out of range",
            Self::ChildStepRange => "the count of child steps is out of range",
            Self::UnroundedRange => "the exact working value is too large to carry",
            Self::AngleRange => "the angle is not from -180 degrees up to but not including +180",
            Self::SkewRange => "the skew is not strictly between -90 and +90 degrees",
            Self::StrainRange => "the strain's top or bottom is past 2^37 in size",
            Self::NoWeight => "there is no weight to share by, or every weight is nought",
            Self::WeightRange => {
                "a weight is below nought, or the weights add up to more than 2^63 - 1"
            }
            Self::WorkingFault => {
                "a fault in Numbers itself: a step that no input can reach was reached"
            }
        })
    }
}

impl Error for Refusal {}
