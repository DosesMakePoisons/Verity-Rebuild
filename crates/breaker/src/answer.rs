//! The answer: what the breaker gives back for a request, its lines and the fixed names
//! saying how they were reached (build guide, section 2; the brief, section 6; decision 74).
//!
//! The names are published (ruled 2026-12-19), so a change inside the search never touches
//! them. Every number is counted in the request's step.
//!
//! Used by: `lib.rs`, `search/first_fit.rs`, `search/walk.rs`, `search/whole_paragraph.rs`,
//! `set.rs`; the desktop host's line breaking, `desktop/src/font/pieces.rs`; the
//! builder's checks in `tests/cases/build_cases.rs`
//! and `tests/cases/whole_paragraph_cases.rs`.

use verity_numbers::length::Length;
use verity_numbers::rounding::Rounded;

use crate::scheme::Cost;

/// What the breaker gives back for a request: the lines, the method and any fallback
/// reason, the total, the work done, and where the text stopped if the room ended.
///
/// Used by: `break_paragraph`; the desktop host's line breaking; the builder's checks.
#[must_use]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Answer {
    pub(crate) lines: Vec<Line>,
    pub(crate) method: Method,
    pub(crate) fallback_reason: Option<FallbackReason>,
    pub(crate) total: Cost,
    pub(crate) work: u64,
    pub(crate) rest: Option<usize>,
}

/// One line of an answer: where it starts and ends, where each piece stands on it, what it
/// costs and what is reported about it.
///
/// Used by: `Answer`, `Answer::lines`, `set.rs`; the desktop host's line breaking; the
/// builder's checks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    pub(crate) first: usize,
    pub(crate) end: LineEnd,
    pub(crate) places: Vec<Place>,
    pub(crate) cost: Cost,
    pub(crate) findings: Vec<Finding>,
}

/// Where a piece stands along its line, in two exact parts: the natural length before it,
/// and the share of the shortfall placed before it. The place is their sum, and its loss is
/// the shared part's alone (reading 16).
///
/// Used by: `Line::places`, `set.rs`; the desktop host's line breaking; the builder's
/// checks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Place {
    /// The natural length before the piece on the line, with the whole give of the letters
    /// before it on a line loose enough to use it all (reading 42).
    pub natural: Length,
    /// The shortfall shared out before it, under `line_place`; none on a line set at its
    /// natural width.
    pub shared: Option<Rounded<Length>>,
}

/// Where a line ends.
///
/// Used by: `Line`, `Line::end`, `search/first_fit.rs`, `search/walk.rs`,
/// `search/whole_paragraph.rs`, `set.rs`; the desktop host's line breaking; the builder's
/// checks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineEnd {
    /// At the break point with this place in the pieces.
    Break(usize),
    /// At the paragraph's end.
    ParagraphEnd,
}

/// How the lines were reached, under a published name.
///
/// Used by: `Answer`, `Answer::method`, `lib.rs`; the builder's checks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Method {
    /// `first_fit`.
    FirstFit,
    /// `whole_paragraph`.
    WholeParagraph,
}

/// Why the fallback set the lines, or some of them, under a published name.
///
/// Used by: `Answer`, `Answer::fallback_reason`, `lib.rs`, `search/whole_paragraph.rs`; the
/// desktop host's line breaking; the builder's checks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FallbackReason {
    /// `fell_back_out_of_budget`: the search went past a limit.
    OutOfBudget,
    /// `fell_back_no_legal_answer`: no set of breaks kept every line within its limits, or each
    /// that did was so badly spaced that a long word was split instead.
    NoLegalAnswer,
}

/// Something the answer reports about one line, under a published name.
///
/// Used by: `Line`, `Line::findings`, `search/first_fit.rs`, `search/walk.rs`, `set.rs`; the
/// desktop host's comparison of lines; the builder's checks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Finding {
    /// `last_resort_break`: the line ends at a last-resort break. Either first fit set it and no
    /// other end fitted, or it splits a word too wide for some line. An overrun that ends at
    /// one is reported as an overrun alone.
    LastResortBreak,
    /// `overrun`: nothing in the line could be broken, and it runs past its edge.
    Overrun {
        /// How far its natural width passes the line's width.
        excess: Length,
    },
}

impl Method {
    /// The method's published name.
    ///
    /// Used by: the desktop host's comparison of lines; the builder's checks.
    pub fn name(self) -> &'static str {
        match self {
            Self::FirstFit => "first_fit",
            Self::WholeParagraph => "whole_paragraph",
        }
    }
}

impl FallbackReason {
    /// The fallback reason's published name.
    ///
    /// Used by: the desktop host's comparison of lines; the builder's checks.
    pub fn name(self) -> &'static str {
        match self {
            Self::OutOfBudget => "fell_back_out_of_budget",
            Self::NoLegalAnswer => "fell_back_no_legal_answer",
        }
    }
}

impl Finding {
    /// The finding's published name.
    ///
    /// Used by: the builder's checks.
    pub fn name(&self) -> &'static str {
        match self {
            Self::LastResortBreak => "last_resort_break",
            Self::Overrun { .. } => "overrun",
        }
    }
}

impl Answer {
    /// The lines, in order.
    ///
    /// Used by: the desktop host's line breaking; the builder's checks.
    pub fn lines(&self) -> &[Line] {
        &self.lines
    }

    /// How the lines were reached.
    ///
    /// Used by: the desktop host's comparison of lines; the builder's checks.
    pub fn method(&self) -> Method {
        self.method
    }

    /// Why the fallback set the lines, or none when it did not. With the method
    /// `whole_paragraph` it set only the lines that have a finding.
    ///
    /// Used by: the desktop host's line breaking and its comparison of lines; the builder's
    /// checks.
    pub fn fallback_reason(&self) -> Option<FallbackReason> {
        self.fallback_reason
    }

    /// The sum of the lines' costs.
    ///
    /// Used by: the builder's checks.
    pub fn total(&self) -> Cost {
        self.total
    }

    /// The work done, in units.
    ///
    /// Used by: the builder's checks.
    pub fn work(&self) -> u64 {
        self.work
    }

    /// The first piece not placed when the room ended, or none when every piece was placed.
    ///
    /// Used by: the builder's checks.
    pub fn rest(&self) -> Option<usize> {
        self.rest
    }
}

impl Line {
    /// The first piece after the line's start.
    ///
    /// Used by: the desktop host's line breaking; the builder's checks.
    pub fn first(&self) -> usize {
        self.first
    }

    /// Where the line ends.
    ///
    /// Used by: the desktop host's line breaking; the builder's checks.
    pub fn end(&self) -> LineEnd {
        self.end
    }

    /// One place for each piece from `first` up to and including the break point the line
    /// ends at, or to the last piece at the paragraph's end, then one for where the line
    /// ends (reading 16).
    ///
    /// Used by: the desktop host's line breaking; the builder's checks.
    pub fn places(&self) -> &[Place] {
        &self.places
    }

    /// All the line adds to the total: its cost and its charges, questions 4 and 5.
    ///
    /// Used by: the builder's checks.
    pub fn cost(&self) -> Cost {
        self.cost
    }

    /// What is reported about the line.
    ///
    /// Used by: the desktop host's comparison of lines; the builder's checks.
    pub fn findings(&self) -> &[Finding] {
        &self.findings
    }
}
