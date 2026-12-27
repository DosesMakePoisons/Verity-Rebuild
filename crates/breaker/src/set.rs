//! Setting a chosen line: where each piece stands along it (the task list, section 4.4;
//! decision 35; addenda 1 and 2; readings 10, 16 and 28; guide rule S7).
//!
//! A line the scheme sets at its natural width, an overrun, a line with a shortfall of
//! nought and one with no give to share by are set at their natural width. Every other line
//! shares its shortfall among its glue after the last tab, in proportion to each glue's
//! stretch, or to its shrink when the shortfall is below nought, with the standing give as the
//! last weight, by `line::share_by_weights`, whose one rounding is `line_place`. So the
//! standing give's share moves no piece. It runs after the breaks are chosen and moves no
//! break.
//!
//! The gaps between letters share too, each by its box's give, until all of it is used. Past
//! that every gap takes its whole give, with no rounding, and the glue shares the rest
//! (addendum 5).
//!
//! The builder's reading: the stretch shared by is the highest order the line holds, as
//! TeX's is; under Exact that is always the finite order. The try's added give takes no
//! share.
//!
//! Used by: `break_paragraph`.

use verity_numbers::length::Length;
use verity_numbers::line;
use verity_numbers::refusal::Refusal as NumberRefusal;

use crate::answer::{Finding, Line, LineEnd, Place};
use crate::piece::{Glue, Piece, Request};
use crate::refusal::Refusal;
use crate::scheme::Scheme;
use crate::search::line::{count, length_of, narrow_of, next_stop, shrink_of, stretch_of};
use crate::search::walk::Chosen;

/// Sets one chosen line, asking the scheme once whether it is set at its natural width.
///
/// # Errors
///
/// `length_range`, from Numbers, for a place past a length's limits; a refusal from
/// `line::share_by_weights`, passed on, which its weights rule out.
///
/// Used by: `break_paragraph`.
pub(crate) fn set_line(
    request: &Request,
    scheme: &dyn Scheme,
    chosen: &Chosen,
) -> Result<Line, Refusal> {
    let is_overrun = matches!(chosen.finding, Some(Finding::Overrun { .. }));
    let at_natural = scheme.is_set_at_natural_width(&chosen.facts) || is_overrun;
    Ok(Line {
        first: chosen.first,
        end: chosen.end,
        places: places(request, chosen, at_natural)?,
        cost: chosen.cost,
        findings: chosen.finding.into_iter().collect(),
    })
}

/// The places of a line: one for each piece from its first up to and including its end's
/// break point, or the last piece at the paragraph's end, then one for where it ends.
fn places(request: &Request, chosen: &Chosen, at_natural: bool) -> Result<Vec<Place>, Refusal> {
    let (mut naturals, sharing) = natural_lengths(request, chosen);
    let facts = &chosen.facts;
    let mut natural = count(facts.natural);
    let mut shortfall = count(facts.width).saturating_sub(natural);
    let mut weights = weights(&sharing, chosen, shortfall)?;
    let widen = count(facts.letters.widen);
    let is_past_letters = shortfall > count(facts.stretch.finite).saturating_add(widen);
    if is_past_letters && weights.has_letters && !at_natural {
        let taken = weights.hold_letters();
        for (before, held) in naturals.iter_mut().zip(taken) {
            *before = before.saturating_add(held);
        }
        natural = natural.saturating_add(widen);
        shortfall = shortfall.saturating_sub(widen);
    }
    let weights = weights.each;
    let is_shared = weights.iter().any(|weight| *weight > 0) && !at_natural && shortfall != 0;
    let shared = if is_shared {
        // A leading weight of nought gives the place before the line's first piece.
        let mut all = vec![0];
        all.extend(weights);
        line::share_by_weights(length_of(shortfall)?, &all)?
    } else {
        Vec::new()
    };
    let mut shared_places = shared.iter().copied();
    let mut made = Vec::with_capacity(naturals.len().saturating_add(1));
    for before in naturals {
        made.push(Place {
            natural: length_of(before)?,
            shared: shared_places.next(),
        });
    }
    made.push(Place {
        natural: length_of(natural)?,
        shared: shared.last().copied(),
    });
    Ok(made)
}

/// What a piece gives towards its line's shortfall.
enum Give<'a> {
    /// Nothing: a break point, a tab, or a piece whose room is fixed.
    Nothing,
    /// A glue that takes room after the line's last tab.
    Space(&'a Glue),
    /// The gap after a box that another box follows: how far it widens and narrows.
    Letters { widen: i128, narrow: i128 },
}

/// The weights a line's shortfall is shared by.
struct Weights {
    /// One for each piece on the line, then the standing give's.
    each: Vec<i64>,
    /// Which of them are letters'.
    are_letters: Vec<bool>,
    /// Whether any letters' weight is above nought.
    has_letters: bool,
}

impl Weights {
    /// Takes the letters out of the sharing. Gives what they take in all before each piece.
    fn hold_letters(&mut self) -> Vec<i128> {
        let mut held: i128 = 0;
        let mut before = Vec::with_capacity(self.each.len());
        for (weight, is_letters) in self.each.iter_mut().zip(&self.are_letters) {
            before.push(held);
            let all = i128::from(*weight);
            held = held.saturating_add(all.saturating_mul(i128::from(*is_letters)));
            *weight = weight.saturating_mul(i64::from(!is_letters));
        }
        before
    }
}

/// The natural length before each piece on the line, and what each piece gives: glue that
/// takes room and boxes that another box follows, after the line's last tab.
fn natural_lengths<'a>(request: &'a Request, chosen: &Chosen) -> (Vec<i128>, Vec<Give<'a>>) {
    let pieces = request.pieces();
    let through = match chosen.end {
        LineEnd::Break(at) => at.saturating_add(1),
        LineEnd::ParagraphEnd => pieces.len(),
    };
    let on_line: Vec<(usize, &Piece)> = pieces
        .iter()
        .enumerate()
        .take(through)
        .skip(chosen.first)
        .collect();
    let is_solid = |piece: &&Piece| matches!(piece, Piece::Box { .. } | Piece::Tab);
    let solid: Vec<usize> = on_line
        .iter()
        .filter(|(_, piece)| is_solid(piece))
        .map(|(at, _)| *at)
        .collect();
    // The glue that takes room lies between the first box or tab, or the paragraph's
    // beginning, and the last box or tab (reading 12).
    let from = if chosen.first == 0 {
        0
    } else {
        solid.first().copied().unwrap_or(through)
    };
    let until = solid.last().map_or(from, |last| last.saturating_add(1));
    let last_tab = on_line
        .iter()
        .rev()
        .find(|(_, piece)| **piece == Piece::Tab)
        .map(|(at, _)| *at);
    let every = count(request.tab_every());
    let mut natural = 0;
    let mut naturals = Vec::with_capacity(on_line.len());
    let mut sharing = Vec::with_capacity(on_line.len());
    for (at, piece) in on_line {
        naturals.push(natural);
        let takes_room = (from..until).contains(&at);
        let after_tab = last_tab.is_none_or(|tab| at > tab);
        sharing.push(match piece {
            Piece::Glue(glue) if takes_room && after_tab => Give::Space(glue),
            Piece::Box { width, letters } if after_tab && at.saturating_add(1) < until => {
                Give::Letters {
                    widen: count(letters.widen),
                    narrow: narrow_of(*width, letters),
                }
            }
            Piece::Box { .. } | Piece::Glue(_) | Piece::BreakPoint(_) | Piece::Tab => Give::Nothing,
        });
        if takes_room {
            natural = advance(natural, piece, every);
        }
    }
    (naturals, sharing)
}

/// The weights to share by: one for each piece on the line, nought for every piece that gives
/// nothing, then the standing give's. Letters have one only where the line's facts say their
/// give counts, and only beside the finite order (reading 40).
///
/// # Errors
///
/// `weight_range`, from Numbers, for a weight past 64 bits, which no piece reaches.
fn weights(sharing: &[Give<'_>], chosen: &Chosen, shortfall: i128) -> Result<Weights, Refusal> {
    let standing = &chosen.slot.standing_give;
    let order = highest_order(sharing, standing);
    let is_squeezed = shortfall < 0;
    let space = |glue: &Glue| {
        if is_squeezed {
            shrink_of(glue)
        } else {
            stretch_of(glue).get(order).copied().unwrap_or(0)
        }
    };
    let letters = chosen.facts.letters;
    let letters_share = if is_squeezed {
        letters.narrow > Length::ZERO
    } else {
        letters.widen > Length::ZERO && order == 0
    };
    let mut each = Vec::with_capacity(sharing.len().saturating_add(1));
    let mut are_letters = Vec::with_capacity(sharing.len().saturating_add(1));
    for give in sharing {
        let (weight, is_letters) = match give {
            Give::Nothing => (0, false),
            Give::Space(glue) => (space(glue), false),
            Give::Letters { .. } if !letters_share => (0, false),
            Give::Letters { narrow, .. } if is_squeezed => (*narrow, true),
            Give::Letters { widen, .. } => (*widen, true),
        };
        each.push(weight_of(weight)?);
        are_letters.push(is_letters);
    }
    each.push(weight_of(space(standing))?);
    are_letters.push(false);
    Ok(Weights {
        each,
        are_letters,
        has_letters: letters_share,
    })
}

/// The highest order of stretch the line holds, its standing give's included.
fn highest_order(sharing: &[Give<'_>], standing: &Glue) -> usize {
    let has = |glue: &Glue, order: usize| stretch_of(glue).get(order).is_some_and(|give| *give > 0);
    let holds = |order: usize| {
        let in_line = sharing.iter().any(|give| match give {
            Give::Space(glue) => has(glue, order),
            Give::Nothing | Give::Letters { .. } => false,
        });
        in_line || has(standing, order)
    };
    (0..4).rev().find(|order| holds(*order)).unwrap_or(0)
}

/// A give as a weight.
fn weight_of(give: i128) -> Result<i64, Refusal> {
    i64::try_from(give).map_err(|_| Refusal::Number(NumberRefusal::WeightRange))
}

/// The natural length after `piece`, from the natural length before it.
fn advance(natural: i128, piece: &Piece, every: i128) -> i128 {
    match piece {
        Piece::Box { width, .. } => natural.saturating_add(count(*width)),
        Piece::Glue(glue) => natural.saturating_add(count(glue.natural)),
        Piece::Tab => next_stop(natural, every),
        Piece::BreakPoint(_) => natural,
    }
}
