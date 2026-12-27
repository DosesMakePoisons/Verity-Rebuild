//! How the checker adds up a line's pieces: its natural width, how far its glue and its letters
//! give, and which of its pieces take room (readings 5, 7, 12, 28, 39 and 40; ruling A5). Every
//! line is added up afresh from its own pieces, and nothing here judges it.
//!
//! Like the rest of the checker it calls nothing of the breaker.
//!
//! Used by: `checker.rs`, `checker_splits.rs`, `checker_ways.rs`, `letter_places.rs`.

use verity_breaker::piece::{Glue, Piece};

use super::checker::{Line, units};

/// What a line holds, added up in units.
///
/// Used by: `sums_of`; `checker.rs`, `checker_splits.rs`, `checker_ways.rs`.
pub(crate) struct Sums {
    pub(crate) natural: i128,
    pub(crate) stretch: i128,
    pub(crate) shrink: i128,
    /// How far its letters may widen and narrow in all: nought where its glue has no stretch, or
    /// no shrink, for them to help (reading 40).
    pub(crate) widen: i128,
    pub(crate) narrow: i128,
    /// Whether the line holds any glue piece that takes room (readings 7 and 12).
    pub(crate) has_glue: bool,
}

/// Adds up what a line holds: its boxes, its glue that takes room, its tabs' advances, what
/// its break point adds, and its standing give.
///
/// A tab starts at the place the pieces before it on the line reach. The standing give stands
/// after the line's last piece, so its natural width moves no tab's start (reading 28). Letters
/// only help the glue, the standing give's included: they widen only where it stretches, and
/// narrow only where it shrinks. The give a try adds is not in it (reading 40).
///
/// Used by: `checker.rs`, `checker_splits.rs`, `checker_ways.rs`.
pub(crate) fn sums_of(line: &Line, tab_every: i128) -> Option<Sums> {
    let mut sums = Sums {
        natural: 0,
        stretch: 0,
        shrink: 0,
        widen: 0,
        narrow: 0,
        has_glue: false,
    };
    for (index, piece) in line.pieces.iter().enumerate() {
        let (before, from_here) = line.pieces.split_at_checked(index)?;
        let after = from_here.get(1..)?;
        match piece {
            Piece::Box { width, .. } => {
                add_natural(&mut sums, units(*width))?;
                let (widen, narrow) = letter_give_of(piece, after);
                sums.widen = sums.widen.checked_add(widen)?;
                sums.narrow = sums.narrow.checked_add(narrow)?;
            }
            Piece::Tab => {
                let advance = tab_advance(sums.natural, tab_every)?;
                add_natural(&mut sums, advance)?;
            }
            Piece::Glue(glue) if takes_room(line.follows_break, before, after) => {
                sums.has_glue = true;
                add_glue(&mut sums, glue, after)?;
            }
            Piece::Glue(_) | Piece::BreakPoint(_) => {}
        }
    }
    if let Some(break_point) = line.end {
        add_natural(&mut sums, units(break_point.adds))?;
    }
    add_glue(&mut sums, &line.width.standing_give, &[])?;
    if sums.stretch == 0 {
        sums.widen = 0;
    }
    if sums.shrink == 0 {
        sums.narrow = 0;
    }
    Some(sums)
}

/// How far the gap after `piece` may widen and narrow, `after` being the pieces after it on the
/// line. Only a box has such a gap, and it gives nothing when no box follows on the line, or when
/// a tab does. It narrows by at most the box's own width (reading 39).
///
/// Used by: `sums_of`; `letter_places.rs`.
pub(crate) fn letter_give_of(piece: &Piece, after: &[Piece]) -> (i128, i128) {
    match piece {
        Piece::Box { width, letters } if holds_box(after) && !holds_tab(after) => (
            units(letters.widen),
            units(letters.narrow).min(units(*width)),
        ),
        Piece::Box { .. } | Piece::Glue(_) | Piece::BreakPoint(_) | Piece::Tab => (0, 0),
    }
}

/// Adds a width to a line's natural width.
fn add_natural(sums: &mut Sums, width: i128) -> Option<()> {
    sums.natural = sums.natural.checked_add(width)?;
    Some(())
}

/// Adds a glue's natural width to a line, and its stretch and shrink unless a tab stands
/// among `after`, the pieces after it on the line (ruling A5). A glue never closes up past
/// nought, so its shrink counts at most its natural width (brief, section 3).
fn add_glue(sums: &mut Sums, glue: &Glue, after: &[Piece]) -> Option<()> {
    add_natural(sums, units(glue.natural))?;
    if !holds_tab(after) {
        sums.stretch = sums.stretch.checked_add(units(glue.stretch.finite))?;
        sums.shrink = sums
            .shrink
            .checked_add(units(glue.shrink).min(units(glue.natural)))?;
    }
    Some(())
}

/// Whether a tab stands among `pieces`.
///
/// Used by: `letter_give_of`, `add_glue`; `letter_places.rs`.
pub(crate) fn holds_tab(pieces: &[Piece]) -> bool {
    pieces.iter().any(|piece| match piece {
        Piece::Tab => true,
        Piece::Box { .. } | Piece::Glue(_) | Piece::BreakPoint(_) => false,
    })
}

/// Whether a glue piece takes room on its line (reading 12), given the pieces before it and
/// after it on the line.
///
/// It takes room when a box or a tab stands after it, and, on a line that follows a taken
/// break, a box or a tab stands before it too. The paragraph's end is a taken break, and its
/// beginning is not (ruling A5).
///
/// Used by: `sums_of`; `letter_places.rs`.
pub(crate) fn takes_room(follows_break: bool, before: &[Piece], after: &[Piece]) -> bool {
    let is_past_line_start = !follows_break || holds_box_or_tab(before);
    is_past_line_start && holds_box_or_tab(after)
}

/// Whether a box or a tab stands among `pieces`.
fn holds_box_or_tab(pieces: &[Piece]) -> bool {
    pieces.iter().any(|piece| match piece {
        Piece::Box { .. } | Piece::Tab => true,
        Piece::Glue(_) | Piece::BreakPoint(_) => false,
    })
}

/// How far a tab that starts at `place` moves the line on: to the first stop strictly after
/// it, stops every `tab_every` from the line's start (ruling A5). An interval of nought takes
/// no room (reading 5).
///
/// Used by: `sums_of`; `letter_places.rs`.
pub(crate) fn tab_advance(place: i128, tab_every: i128) -> Option<i128> {
    if tab_every == 0 {
        return Some(0);
    }
    tab_every.checked_sub(place.checked_rem(tab_every)?)
}

/// Whether a box stands among `pieces`.
///
/// Used by: `letter_give_of`; `checker.rs`, `checker_ways.rs`.
pub(crate) fn holds_box(pieces: &[Piece]) -> bool {
    pieces.iter().any(|piece| match piece {
        Piece::Box { .. } => true,
        Piece::Glue(_) | Piece::BreakPoint(_) | Piece::Tab => false,
    })
}
