//! The pieces a paragraph is turned into for the breaker, and the request: what the breaker
//! is asked for one paragraph (build guide, section 2; the brief, section 3; ruling A2).
//!
//! The measurer makes the pieces; the breaker reads them and makes none. Every number a
//! request carries is checked once, against the published ranges, by `Request::new`.
//!
//! Used by: `lib.rs`, `scheme.rs`, `exact.rs`, `search/line.rs`, `search/first_fit.rs`,
//! `search/walk.rs`, `search/whole_paragraph.rs` and `set.rs`; the desktop host's
//! comparison of lines, `desktop/src/font/pieces.rs`; the builder's checks in
//! `tests/cases/build_cases.rs`.

use verity_numbers::length::Length;
use verity_numbers::ratio::Ratio;

use crate::refusal::Refusal;

/// The largest any width, stretch, shrink or tab interval may be: 2^37 units (ruling A2).
const MOST_LENGTH: i64 = 1 << 37;
/// The largest size of a piece's charge, either way (ruling A2).
const MOST_PIECE_CHARGE: i64 = 1_000_000;
/// The ceiling of the work limit, field 16 (ruling A3).
const WORK_CEILING: u64 = 2_000_000;

/// One item in the list a paragraph is turned into for the breaker.
///
/// Used by: `Request`, `RequestParts`, `Request::pieces`, `search/line.rs`, `search/walk.rs`,
/// `set.rs` and the way in's checks in `lib.rs`; the desktop host's comparison of lines; the
/// builder's checks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Piece {
    /// A piece of fixed width that cannot be broken, such as a word or part of one.
    Box {
        /// Its width.
        width: Length,
        /// How far its letters may widen and narrow (reading 39).
        letters: LetterGive,
    },
    /// A space that may stretch or shrink.
    Glue(Glue),
    /// A place where a line may end.
    BreakPoint(BreakPoint),
    /// A piece that moves the line on to the next tab stop.
    Tab,
}

/// How far the gap between a box and the next one on its line may widen and narrow. Neither
/// limit is ever passed (decision 59; readings 39 and 40).
///
/// Used by: `Piece::Box`, `LineFacts`, `search/line.rs`; the desktop host's comparison of
/// lines; the builder's checks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LetterGive {
    /// How far the gap may widen.
    pub widen: Length,
    /// How far it may narrow; no more than the box's own width counts.
    pub narrow: Length,
}

/// A space: its natural width, its stretch by order and its shrink.
///
/// Used by: `Piece::Glue`, `Width`, `search/line.rs`, `set.rs`, the way in's checks in
/// `lib.rs`; the desktop host's comparison of lines; the builder's checks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Glue {
    /// Its width when neither stretched nor shrunk.
    pub natural: Length,
    /// How far it may stretch, by order.
    pub stretch: Stretch,
    /// How far it may shrink. It never closes up past nought, so no more than `natural` counts.
    pub shrink: Length,
}

/// A stretch by order: the finite stretch, and the three orders of infinite stretch.
///
/// Used by: `Glue`, `LineFacts`, `search/line.rs`, `set.rs`, the way in's checks in `lib.rs`,
/// Exact's answers; the desktop host's comparison of lines; the builder's checks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stretch {
    /// The finite stretch.
    pub finite: Length,
    /// The first order of infinite stretch.
    pub fil: Length,
    /// The second order of infinite stretch.
    pub fill: Length,
    /// The third order of infinite stretch.
    pub filll: Length,
}

/// A place where a line may end: its kind, its own charge, and the width it adds if taken.
///
/// Used by: `Piece::BreakPoint`, `search/walk.rs`, the way in's checks in `lib.rs`; the desktop
/// host's comparison of lines; the builder's checks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BreakPoint {
    /// What kind of break it is.
    pub kind: BreakKind,
    /// Its own charge.
    pub charge: Charge,
    /// The width it adds to the line if a line ends there, such as a hyphen's.
    pub adds: Length,
}

/// The kinds of break point.
///
/// Used by: `BreakPoint`, `EndKind`, `Try`, `search/first_fit.rs`, `search/walk.rs`,
/// `search/whole_paragraph.rs`, Exact's tries; the desktop host's comparison of lines; the
/// builder's checks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BreakKind {
    /// After the last space of a run.
    Space,
    /// After a hyphen typed in the text.
    TypedHyphen,
    /// At a hyphen the measurer adds.
    AddedHyphen,
    /// Inside a word, taken only when nothing else fits, or when the word is too wide for
    /// some line.
    LastResort,
}

/// A charge, as a whole count on the scheme's own scale. Below nought, it rewards.
///
/// Used by: `BreakPoint`, `LineFacts`, `Declaration`, `search/walk.rs`, the way in's checks in
/// `lib.rs`, Exact's answers and declaration; the desktop host's comparison of lines; the
/// builder's checks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Charge(pub i64);

/// One slot's width, and the give the line in it has of its own.
///
/// Used by: `RequestParts`, `search/walk.rs`, the way in's checks in `lib.rs`; the desktop
/// host's comparison of lines; the builder's checks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Width {
    /// The width the line must fill.
    pub width: Length,
    /// The give the line has of its own, whatever is set on it. Text that is not justified has
    /// spaces with no stretch, so its give must stand here: without it every line but the last
    /// scores the worst, and the search cannot tell a full line from a short one.
    pub standing_give: Glue,
}

/// What follows the last width in the list.
///
/// Used by: `RequestParts`, `Request::new`, `search/first_fit.rs`, `search/whole_paragraph.rs`;
/// the desktop host's comparison of lines; the builder's checks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AfterWidths {
    /// The last width repeats for every later line.
    LastRepeats,
    /// No room follows: the lines stop when the slots end.
    NoMoreRoom,
}

/// The choice between first fit and whole paragraph.
///
/// Used by: `RequestParts`, `lib.rs`; the desktop host's comparison of lines; the builder's
/// checks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WayOfSearching {
    /// Take as much as fits on each line, in turn.
    FirstFit,
    /// Choose the set of breaks with the lowest total.
    WholeParagraph,
}

/// The parts of a request, as the caller writes them, before they are checked.
///
/// Used by: `Request::new`; the desktop host's comparison of lines; the builder's checks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RequestParts {
    /// The step its numbers are counted in, in guide units.
    pub step: Ratio,
    /// The paragraph's pieces, in text order.
    pub pieces: Vec<Piece>,
    /// The widths of its lines, in order.
    pub widths: Vec<Width>,
    /// What follows the last width.
    pub after: AfterWidths,
    /// How far apart the tab stops stand, from the line's start. At nought a tab takes no room,
    /// so the text on either side of it touches.
    pub tab_every: Length,
    /// The way of searching the author chose.
    pub way_of_searching: WayOfSearching,
    /// The most work the whole-paragraph search may do.
    pub work_limit: u64,
}

/// What the breaker is asked for one paragraph: its pieces, the widths of its lines and the
/// settings the search reads, each checked against its range. The scheme is handed over
/// beside it.
///
/// Used by: `break_paragraph`, `search/first_fit.rs`, `search/walk.rs`,
/// `search/whole_paragraph.rs`, `set.rs`; the desktop host's comparison of lines; the builder's
/// checks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
    step: Ratio,
    pieces: Vec<Piece>,
    widths: Vec<Width>,
    after: AfterWidths,
    tab_every: Length,
    way_of_searching: WayOfSearching,
    work_limit: u64,
}

impl Request {
    /// Makes a request from its parts, checking every number once against its published
    /// range. The step is not checked here; the way in checks it against the scheme's.
    ///
    /// # Errors
    ///
    /// The parts are checked in the order of `RequestParts`' fields, and the first number
    /// found outside its range decides (reading 3). Every piece, in list order, each piece's
    /// numbers in field order: `piece_range` for a width, natural width, stretch, shrink or
    /// `adds` outside nought to 2^37, a charge outside -1,000,000 to 1,000,000, or a letter
    /// give outside nought to 2^37. Then `no_widths` for no widths while the last is to repeat.
    /// Then every width, in list order: `width_range` for a width, or any number of its
    /// standing give, outside nought to 2^37. Then `piece_range` for a tab interval outside
    /// nought to 2^37. Then `setting_range` for a work limit above 2,000,000.
    ///
    /// Used by: the desktop host's comparison of lines; the builder's checks.
    pub fn new(parts: RequestParts) -> Result<Self, Refusal> {
        for piece in &parts.pieces {
            check_piece(piece)?;
        }
        if parts.widths.is_empty() && parts.after == AfterWidths::LastRepeats {
            return Err(Refusal::NoWidths);
        }
        for width in &parts.widths {
            check_length(width.width, Refusal::WidthRange)?;
            check_glue(&width.standing_give, Refusal::WidthRange)?;
        }
        check_length(parts.tab_every, Refusal::PieceRange)?;
        if parts.work_limit > WORK_CEILING {
            return Err(Refusal::SettingRange);
        }
        Ok(Self {
            step: parts.step,
            pieces: parts.pieces,
            widths: parts.widths,
            after: parts.after,
            tab_every: parts.tab_every,
            way_of_searching: parts.way_of_searching,
            work_limit: parts.work_limit,
        })
    }

    /// The paragraph's pieces, in text order.
    ///
    /// Used by: `search/first_fit.rs`, `search/walk.rs`, `search/whole_paragraph.rs`, `set.rs`, the
    /// way in's checks in `lib.rs`; the builder's checks.
    pub fn pieces(&self) -> &[Piece] {
        &self.pieces
    }

    /// The step the request's numbers are counted in.
    ///
    /// Used by: `break_paragraph`.
    pub(crate) fn step(&self) -> Ratio {
        self.step
    }

    /// The widths of the lines, in order.
    ///
    /// Used by: `search/first_fit.rs`, `search/walk.rs`, `search/whole_paragraph.rs`, the way in's
    /// checks in `lib.rs`.
    pub(crate) fn widths(&self) -> &[Width] {
        &self.widths
    }

    /// What follows the last width.
    ///
    /// Used by: `search/first_fit.rs`, `search/whole_paragraph.rs`.
    pub(crate) fn after(&self) -> AfterWidths {
        self.after
    }

    /// How far apart the tab stops stand.
    ///
    /// Used by: `search/walk.rs`, `set.rs`.
    pub(crate) fn tab_every(&self) -> Length {
        self.tab_every
    }

    /// The way of searching the author chose.
    ///
    /// Used by: `lib.rs`.
    pub(crate) fn way_of_searching(&self) -> WayOfSearching {
        self.way_of_searching
    }

    /// The most work the whole-paragraph search may do.
    ///
    /// Used by: `search/whole_paragraph.rs`.
    pub(crate) fn work_limit(&self) -> u64 {
        self.work_limit
    }
}

/// Checks one piece's numbers in field order, each against its range, with `piece_range`.
///
/// Used by: `Request::new`.
fn check_piece(piece: &Piece) -> Result<(), Refusal> {
    let refusal = Refusal::PieceRange;
    match piece {
        Piece::Box { width, letters } => {
            check_length(*width, refusal)?;
            check_length(letters.widen, refusal)?;
            check_length(letters.narrow, refusal)
        }
        Piece::Glue(glue) => check_glue(glue, refusal),
        Piece::BreakPoint(point) => {
            if point.charge.0.unsigned_abs() > MOST_PIECE_CHARGE.unsigned_abs() {
                return Err(refusal);
            }
            check_length(point.adds, refusal)
        }
        Piece::Tab => Ok(()),
    }
}

/// Checks a glue's numbers in field order: its natural width, its stretch by order, its
/// shrink. Each must be from nought to 2^37, or `refusal` is given.
///
/// Used by: `check_piece`, `Request::new` for a standing give.
fn check_glue(glue: &Glue, refusal: Refusal) -> Result<(), Refusal> {
    check_length(glue.natural, refusal)?;
    check_length(glue.stretch.finite, refusal)?;
    check_length(glue.stretch.fil, refusal)?;
    check_length(glue.stretch.fill, refusal)?;
    check_length(glue.stretch.filll, refusal)?;
    check_length(glue.shrink, refusal)
}

/// Gives `refusal` for a length outside nought to 2^37.
///
/// Used by: `check_piece`, `check_glue`, `Request::new`.
fn check_length(length: Length, refusal: Refusal) -> Result<(), Refusal> {
    if (0..=MOST_LENGTH).contains(&length.count()) {
        Ok(())
    } else {
        Err(refusal)
    }
}
