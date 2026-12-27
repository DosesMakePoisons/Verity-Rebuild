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
//! The builder's reading: the stretch shared by is the highest order the line holds, as
//! TeX's is; under Exact that is always the finite order. The try's added give takes no
//! share.
//!
//! Used by: `break_paragraph`.

use verity_numbers::line;
use verity_numbers::refusal::Refusal as NumberRefusal;

use crate::answer::{Finding, Line, LineEnd, Place};
use crate::piece::{Glue, Piece, Request};
use crate::refusal::Refusal;
use crate::scheme::Scheme;
use crate::search::line::{count, length_of, next_stop, shrink_of, stretch_of};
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
    let (naturals, sharing) = natural_lengths(request, chosen);
    let facts = &chosen.facts;
    let shortfall = count(facts.width).saturating_sub(count(facts.natural));
    let weights = weights(&sharing, &chosen.slot.standing_give, shortfall)?;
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
        natural: facts.natural,
        shared: shared.last().copied(),
    });
    Ok(made)
}

/// The natural length before each piece on the line, and for each piece the glue that
/// shares the shortfall, if it is one: glue that takes room, after the line's last tab.
fn natural_lengths<'a>(
    request: &'a Request,
    chosen: &Chosen,
) -> (Vec<i128>, Vec<Option<&'a Glue>>) {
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
            Piece::Glue(glue) if takes_room && after_tab => Some(glue),
            Piece::Box { .. } | Piece::Glue(_) | Piece::BreakPoint(_) | Piece::Tab => None,
        });
        if takes_room {
            natural = advance(natural, piece, every);
        }
    }
    (naturals, sharing)
}

/// The weights to share by: one for each piece on the line, nought for every piece but the
/// glue that shares, then the standing give's.
///
/// # Errors
///
/// `weight_range`, from Numbers, for a weight past 64 bits, which no glue reaches.
fn weights(
    sharing: &[Option<&Glue>],
    standing: &Glue,
    shortfall: i128,
) -> Result<Vec<i64>, Refusal> {
    let mut every: Vec<&Glue> = sharing.iter().flatten().copied().collect();
    every.push(standing);
    let holds = |order: usize| {
        every
            .iter()
            .any(|glue| stretch_of(glue).get(order).is_some_and(|give| *give > 0))
    };
    let order = (0..4).rev().find(|order| holds(*order)).unwrap_or(0);
    let weight = |glue: &Glue| {
        let give = match shortfall.signum() {
            -1 => shrink_of(glue),
            _ => stretch_of(glue).get(order).copied().unwrap_or(0),
        };
        i64::try_from(give).map_err(|_| Refusal::Number(NumberRefusal::WeightRange))
    };
    let mut made = Vec::with_capacity(sharing.len().saturating_add(1));
    for glue in sharing {
        made.push(glue.map_or(Ok(0), weight)?);
    }
    made.push(weight(standing)?);
    Ok(made)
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
