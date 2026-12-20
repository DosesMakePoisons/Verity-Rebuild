//! What a case sees of a result, so that whole results can be compared with one `expect`.
//!
//! A named rounding hands back a `Rounded`, which only Numbers can make, so a case reads its
//! three parts into a plain tuple: the result through a view such as `Length::count`, what was
//! lost, and the cause. A refusal is seen as itself together with its fixed name, and the name
//! a case expects is written here from the brief's first table, never read from the build.

use verity_numbers::refusal::Refusal;
use verity_numbers::rounding::{Cause, Direction, Loss, Mark, Rounded, Rounding};

/// The largest length, and the largest count of child steps: 2^53 - 1 (decision 2).
pub(crate) const LIMIT: i64 = 9_007_199_254_740_991;

/// What was lost, as a case compares it: an exact fraction's top and bottom, or a mark.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Lost {
    Exact(i128, i128),
    Mark(Mark),
}

/// A refusal and the fixed name it gave.
pub(crate) type Named = (Refusal, &'static str);

/// A named rounding as a case sees it.
pub(crate) type Seen<V> = Result<(V, Lost, Cause), Named>;

/// One named case of a flat table: its name, what the build gave, and what the brief says.
pub(crate) type Case<T> = (&'static str, T, T);

/// The rounding a call is given, written as a struct literal as the plan asks.
pub(crate) fn rounding(direction: Direction, cause: Cause) -> Rounding {
    Rounding { direction, cause }
}

/// Every refusal: the ten of the brief's first table in its order, then `working_fault`, the
/// one no input causes (ruling C16; plan s3.1). `published_name` below matches on every
/// variant with no wildcard, so a new refusal fails to build until this list is visited.
pub(crate) const REFUSALS: [Refusal; 14] = [
    Refusal::NotFinite,
    Refusal::ZeroBottom,
    Refusal::DivideByZero,
    Refusal::RatioRange,
    Refusal::DecimalRange,
    Refusal::LengthRange,
    Refusal::ChildStepRange,
    Refusal::UnroundedRange,
    Refusal::AngleRange,
    Refusal::SkewRange,
    Refusal::StrainRange,
    Refusal::NoWeight,
    Refusal::WeightRange,
    Refusal::WorkingFault,
];

/// The published name of each refusal, copied from the brief's first table (Gen 4), and
/// `working_fault` from the owner's ruling C16.
pub(crate) fn published_name(refusal: Refusal) -> &'static str {
    match refusal {
        Refusal::NotFinite => "not_finite",
        Refusal::ZeroBottom => "zero_bottom",
        Refusal::DivideByZero => "divide_by_zero",
        Refusal::RatioRange => "ratio_range",
        Refusal::DecimalRange => "decimal_range",
        Refusal::LengthRange => "length_range",
        Refusal::ChildStepRange => "child_step_range",
        Refusal::UnroundedRange => "unrounded_range",
        Refusal::AngleRange => "angle_range",
        Refusal::SkewRange => "skew_range",
        Refusal::StrainRange => "strain_range",
        Refusal::NoWeight => "no_weight",
        Refusal::WeightRange => "weight_range",
        Refusal::WorkingFault => "working_fault",
    }
}

/// A loss as a case compares it.
pub(crate) fn lost_of(loss: Loss) -> Lost {
    match loss {
        Loss::Exact(exact) => Lost::Exact(exact.top(), exact.bottom()),
        Loss::Mark(mark) => Lost::Mark(mark),
    }
}

/// A refusal as a case compares it: the refusal and the name the build gave it.
pub(crate) fn named(refusal: Refusal) -> Named {
    (refusal, refusal.name())
}

/// A named rounding as a case sees it, its result read through `view`.
pub(crate) fn seen<T: Copy, V>(got: Result<Rounded<T>, Refusal>, view: fn(T) -> V) -> Seen<V> {
    got.map(|rounded| {
        (
            view(rounded.result()),
            lost_of(rounded.lost()),
            rounded.cause(),
        )
    })
    .map_err(named)
}

/// A result that is not a rounding, read through `view`.
pub(crate) fn plain<T, V>(got: Result<T, Refusal>, view: fn(T) -> V) -> Result<V, Named> {
    got.map(view).map_err(named)
}

/// What a case expects of a refusal: the refusal, with the name the brief gives it.
pub(crate) fn refused<V>(refusal: Refusal) -> Result<V, Named> {
    Err((refusal, published_name(refusal)))
}

/// What a case expects of a rounding: the result, the exact loss `top`/`bottom`, the cause.
#[allow(
    clippy::unnecessary_wraps,
    reason = "it is compared with a whole `Seen`, so it is one"
)]
pub(crate) fn took<V>(value: V, (top, bottom): (i128, i128), cause: Cause) -> Seen<V> {
    Ok((value, Lost::Exact(top, bottom), cause))
}

/// What a case expects of a rounding from a double whose loss is a mark.
#[allow(
    clippy::unnecessary_wraps,
    reason = "it is compared with a whole `Seen`, so it is one"
)]
pub(crate) fn marked<V>(value: V, mark: Mark, cause: Cause) -> Seen<V> {
    Ok((value, Lost::Mark(mark), cause))
}
