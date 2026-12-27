//! The breaker's one list of refusals (build guide H7; the brief, section 6).
//!
//! A refusal is a returned value, never a panic. Each has a short fixed name that is
//! published (ruled 2026-12-20), so a name is never taken back or given a new meaning. A
//! refusal from Numbers is passed on under its own name.
//!
//! Used by: every function of the crate that returns a `Result`.

use std::fmt;

use verity_numbers::refusal::Refusal as NumberRefusal;

/// Why the breaker declined to give an answer. Only a refusal passed on from Numbers carries
/// data: the Numbers refusal itself.
///
/// Used by: every function of the crate that returns a `Result`, and the builder's checks in
/// `tests/cases/build_cases.rs`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    /// `width_range`: a line's width, or its standing give, outside its range.
    WidthRange,
    /// `piece_range`: a number a piece carries outside its range.
    PieceRange,
    /// `no_widths`: no line widths, while the last width is to repeat.
    NoWidths,
    /// `setting_range`: a line breaking setting, or the work limit, outside its range.
    SettingRange,
    /// `scheme_range`: a scheme that declares, or gives back, a number outside the ranges.
    SchemeRange,
    /// `step_differs`: the request's step is not its scheme's.
    StepDiffers,
    /// A refusal from Numbers, passed on under its own name.
    Number(NumberRefusal),
}

impl Refusal {
    /// The refusal's short fixed name, by which it is found whatever its wording. A refusal
    /// from Numbers gives Numbers' own name.
    ///
    /// Used by: the builder's checks in `tests/cases/build_cases.rs`.
    pub fn name(&self) -> &'static str {
        match self {
            Self::WidthRange => "width_range",
            Self::PieceRange => "piece_range",
            Self::NoWidths => "no_widths",
            Self::SettingRange => "setting_range",
            Self::SchemeRange => "scheme_range",
            Self::StepDiffers => "step_differs",
            Self::Number(refusal) => refusal.name(),
        }
    }
}

impl From<NumberRefusal> for Refusal {
    /// Wraps a refusal from Numbers, which keeps its own name.
    fn from(refusal: NumberRefusal) -> Self {
        Self::Number(refusal)
    }
}

impl fmt::Display for Refusal {
    /// Writes the refusal as one plain sentence. The sentences are proposed; the owner words
    /// them. Each is kept on one line so that a search for the words on screen finds it.
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        let sentence = match self {
            Self::WidthRange => "a line's width or its standing give is out of range",
            Self::PieceRange => "a number a piece carries is out of range",
            Self::NoWidths => "no line widths were given, so no width can repeat",
            Self::SettingRange => "a line breaking setting is out of range",
            Self::SchemeRange => "the scheme declared or gave a number outside the ranges",
            Self::StepDiffers => "the request is counted in a step other than its scheme's",
            Self::Number(refusal) => return refusal.fmt(out),
        };
        out.write_str(sentence)
    }
}
