//! Where the checker lets a line split a word (readings 37 and 38): which last-resort break
//! points are ends for a line, and what the line pays to end there.
//!
//! The ends of a try cut the paragraph into stretches: from its start or the piece after an end,
//! to the next end or the paragraph's end. A stretch is measured as a line of its own in every
//! width listed. It is too wide for a slot when its natural width, less its shrink and its letters'
//! narrowing (reading 43), is wider than the slot; what the end adds, the slot's standing give and,
//! at the paragraph's start, the glue before it all count. A last-resort break point inside a
//! stretch is:
//!
//! - when the stretch is too wide for every slot, an end for every line, at no charge
//!   (reading 37);
//! - when it is too wide for some slots and not for all, an end only on a try with a split charge,
//!   and only for a line whose own slot, or the slot after it, the stretch is too wide for. That
//!   line pays the charge (reading 38). Past the last width listed, a slot is the last width again;
//! - when it is too wide for no slot, an end for no line.
//!
//! Like the rest of the checker it calls nothing of the breaker.
//!
//! Used by: `checker_ways.rs`.

use verity_breaker::piece::{BreakKind, Piece};

use super::checker::{CheckerEnd, Line, Trial, break_point_at, units};
use super::checker_sums::sums_of;

/// The pieces between two neighbouring ends of a try, and the slots they are too wide for.
///
/// Used by: `stretches_of`; `checker_ways.rs`.
pub(crate) struct Stretch {
    /// The first piece.
    first: usize,
    /// The piece after the last: the end's own index, or the count of pieces.
    last: usize,
    /// Whether it is too wide for each width listed, in order. There is always one.
    too_wide: Vec<bool>,
}

/// Whether a last-resort break point is an end for a line.
///
/// Used by: `opening_of`; `checker_ways.rs`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Opening {
    /// It is not.
    Closed,
    /// It is, at no charge (reading 37).
    Free,
    /// It is, and the line pays this many ten-thousandths (reading 38).
    Paid(i128),
}

impl Stretch {
    /// Whether it is too wide for the slot counted from nought.
    pub(crate) fn is_too_wide_for(&self, slot: usize) -> bool {
        let listed = self.too_wide.get(slot).or(self.too_wide.last());
        listed.copied().unwrap_or(false)
    }

    /// Whether it is too wide for some of the widths listed and not for all.
    pub(crate) fn is_too_wide_for_some_only(&self) -> bool {
        self.too_wide.contains(&true) && self.too_wide.contains(&false)
    }

    /// What its last-resort break points are to a line in the slot counted from nought.
    fn opening(&self, slot: usize, charge: Option<i128>) -> Opening {
        if !self.too_wide.contains(&false) {
            return Opening::Free;
        }
        let is_near = self.is_too_wide_for(slot) || self.is_too_wide_for(slot.saturating_add(1));
        match charge {
            Some(charge) if is_near => Opening::Paid(charge),
            Some(_) | None => Opening::Closed,
        }
    }
}

/// The stretch the piece at `index` lies inside, if it is not itself an end of the try.
///
/// Used by: `opening_of`; `checker_ways.rs`.
pub(crate) fn stretch_around(stretches: &[Stretch], index: usize) -> Option<&Stretch> {
    stretches
        .iter()
        .find(|stretch| (stretch.first..stretch.last).contains(&index))
}

/// What the last-resort break point at `index` is to a line in `slot`, on a try that splits for
/// `charge`.
///
/// Used by: `checker_ways.rs`.
pub(crate) fn opening_of(
    stretches: &[Stretch],
    (index, slot): (usize, usize),
    charge: Option<i128>,
) -> Opening {
    stretch_around(stretches, index)
        .map_or(Opening::Closed, |stretch| stretch.opening(slot, charge))
}

/// The stretches of a paragraph between the break points of the try, in order. Nothing when a sum
/// does not fit, which no input within the ranges makes.
///
/// Used by: `checker_ways.rs`.
pub(crate) fn stretches_of(trial: &Trial<'_>) -> Option<Vec<Stretch>> {
    let pieces = &trial.parts.pieces;
    let mut stretches = Vec::new();
    let mut first = 0_usize;
    let points = break_points_of_the_try(pieces);
    let ends = points.into_iter().map(CheckerEnd::Break);
    for end in ends.chain([CheckerEnd::ParagraphEnd]) {
        let mut too_wide = Vec::new();
        for slot in 0..trial.parts.widths.len() {
            let line = line_between(trial, (first, end), slot)?;
            let sums = sums_of(&line, units(trial.parts.tab_every))?;
            let narrowest = sums
                .natural
                .checked_sub(sums.shrink)?
                .checked_sub(sums.narrow)?;
            too_wide.push(narrowest > units(line.width.width));
        }
        let last = index_of(pieces, end);
        stretches.push(Stretch {
            first,
            last,
            too_wide,
        });
        first = last.checked_add(1)?;
    }
    Some(stretches)
}

/// The indexes of the break points Exact's tries allow: spaces and typed hyphens (ruling A1).
///
/// Used by: `stretches_of`; `checker_ways.rs`.
pub(crate) fn break_points_of_the_try(pieces: &[Piece]) -> Vec<usize> {
    let indexes = 0..pieces.len();
    let points = indexes.filter(|index| {
        break_point_at(pieces, *index).is_some_and(|break_point| match break_point.kind {
            BreakKind::Space | BreakKind::TypedHyphen => true,
            BreakKind::AddedHyphen | BreakKind::LastResort => false,
        })
    });
    points.collect()
}

/// Where a line that ends at `end` stops in the pieces.
///
/// Used by: `stretches_of`, `line_between`; `checker_ways.rs`.
pub(crate) fn index_of(pieces: &[Piece], end: CheckerEnd) -> usize {
    match end {
        CheckerEnd::Break(index) => index,
        CheckerEnd::ParagraphEnd => pieces.len(),
    }
}

/// The line from the piece `first` to `end`, in the slot counted from nought.
///
/// Used by: `stretches_of`; `checker_ways.rs`.
pub(crate) fn line_between<'a>(
    trial: &Trial<'a>,
    (first, end): (usize, CheckerEnd),
    slot: usize,
) -> Option<Line<'a>> {
    let pieces = &trial.parts.pieces;
    let widths = &trial.parts.widths;
    Some(Line {
        pieces: pieces.get(first..index_of(pieces, end))?,
        end: match end {
            CheckerEnd::Break(index) => break_point_at(pieces, index),
            CheckerEnd::ParagraphEnd => None,
        },
        follows_break: first > 0,
        class_before: None,
        width: widths.get(slot).or(widths.last())?,
        added: trial.added,
        is_kept: false,
    })
}
