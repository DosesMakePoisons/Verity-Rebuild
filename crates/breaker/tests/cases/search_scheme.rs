//! A scheme for the whole-paragraph cases of task T14 (decisions 53, 56 and 63; the brief,
//! section 4a). It scores, costs and declares as `test_scheme.rs`'s plain scheme does: a line's
//! cost is its shortfall plus its break's signed charge, and a line too long to shrink cannot be
//! set. It differs in what the search must take on trust:
//!
//! - **Its memory** (`Remembers`): the count of lines in a row that end in a hyphen, with a limit
//!   of two, kept in any one of the memory's four numbers; or the whole way so far, so that no
//!   two ways are ever alike and the search must keep them all.
//! - **A line too long** (`TooLong`): the answer is "stop considering this start", as TeX gives,
//!   or a plain no.
//! - **Whether a try succeeded** can be no whatever was found.

use verity_breaker::piece::BreakKind;
use verity_breaker::refusal::Refusal;
use verity_breaker::scheme::{
    Class, Cost, Declaration, EndKind, FallbackRun, LineFacts, Memory, Scheme, Score, Settable,
    TieOrder, Try, WayOfBreaking,
};

use super::test_scheme::TestScheme;

/// What the scheme remembers of earlier lines.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Remembers {
    /// The hyphens in a row, in the memory's number at this index, from 0 to 3.
    HyphensAt(usize),
    /// Every earlier line's natural width, one after another.
    EveryLine,
}

/// What the scheme answers for a line too long to shrink.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TooLong {
    StopThisStart,
    No,
}

/// The scheme.
#[derive(Debug)]
pub(crate) struct SearchScheme {
    pub(crate) scoring: TestScheme,
    pub(crate) remembers: Remembers,
    pub(crate) too_long: TooLong,
    pub(crate) can_succeed: bool,
}

/// The scheme that scores as the plain test scheme and can succeed.
pub(crate) fn search_scheme(
    remembers: Remembers,
    too_long: TooLong,
) -> Result<SearchScheme, String> {
    Ok(SearchScheme {
        scoring: TestScheme::named("test")?,
        remembers,
        too_long,
        can_succeed: true,
    })
}

/// The memory as one number, its first part the highest.
fn joined(memory: Memory) -> u64 {
    memory
        .0
        .iter()
        .fold(0, |joined, part| (joined << 16) | u64::from(*part))
}

/// The memory whose parts are `joined`'s, the first the highest. A part never passes 16 bits, so
/// the nought that stands in for a failed step is never reached.
fn parted(joined: u64) -> Memory {
    Memory([48_u32, 32, 16, 0].map(|shift| u16::try_from((joined >> shift) & 0xFFFF).unwrap_or(0)))
}

/// The count of lines in a row ending in a hyphen, this line included, kept at `index`.
fn hyphens(line: &LineFacts, index: usize) -> u16 {
    match line.end {
        EndKind::At(BreakKind::TypedHyphen | BreakKind::AddedHyphen) => line
            .memory
            .0
            .get(index)
            .copied()
            .unwrap_or(0)
            .saturating_add(1),
        EndKind::At(BreakKind::Space | BreakKind::LastResort) | EndKind::ParagraphEnd => 0,
    }
}

impl Scheme for SearchScheme {
    fn declaration(&self) -> Declaration {
        self.scoring.declaration()
    }

    fn tries(&self) -> &[Try] {
        self.scoring.tries()
    }

    fn fallback(&self) -> FallbackRun {
        self.scoring.fallback()
    }

    fn tie_order(&self) -> TieOrder {
        self.scoring.tie_order()
    }

    fn first_memory(&self) -> Memory {
        Memory([0, 0, 0, 0])
    }

    fn can_set(&self, line: &LineFacts) -> Settable {
        // Below nought when the line is too long even with its shrink all used.
        let room_left = line
            .width
            .count()
            .saturating_sub(line.natural.count())
            .saturating_add(line.shrink.count());
        if room_left < 0 {
            return match self.too_long {
                TooLong::StopThisStart => Settable::StopThisStart,
                TooLong::No => Settable::No,
            };
        }
        match self.remembers {
            Remembers::HyphensAt(index) if hyphens(line, index) > 2 => Settable::No,
            Remembers::HyphensAt(_) | Remembers::EveryLine => Settable::Yes,
        }
    }

    fn score(&self, line: &LineFacts) -> Result<Score, Refusal> {
        self.scoring.score(line)
    }

    fn class(&self, line: &LineFacts, score: Score) -> Class {
        self.scoring.class(line, score)
    }

    fn cost(&self, line: &LineFacts, score: Score) -> Cost {
        self.scoring.cost(line, score)
    }

    fn charges(&self, line: &LineFacts, class: Class) -> Cost {
        self.scoring.charges(line, class)
    }

    fn remember(&self, line: &LineFacts, _class: Class) -> Memory {
        match self.remembers {
            Remembers::HyphensAt(index) => {
                let count = u64::from(hyphens(line, index));
                let places = [count << 48, count << 32, count << 16, count];
                parted(places.get(index).copied().unwrap_or(0))
            }
            // Each line is written as its natural width in noughts and then a one, so two ways
            // of up to 63 units in all are the same number only when their lines are the same.
            Remembers::EveryLine => {
                let shift = u32::try_from(line.natural.count()).unwrap_or(0);
                let moved = joined(line.memory).checked_shl(shift).unwrap_or(0);
                parted(moved | 1)
            }
        }
    }

    fn is_set_at_natural_width(&self, line: &LineFacts) -> bool {
        self.scoring.is_set_at_natural_width(line)
    }

    fn succeeded(&self, attempt: &Try, ways: &[WayOfBreaking<'_>]) -> bool {
        self.can_succeed && self.scoring.succeeded(attempt, ways)
    }
}
