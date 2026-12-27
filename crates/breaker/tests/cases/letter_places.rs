//! Where each piece of a line must stand when its letters give, worked in exact fractions from the
//! line's own pieces and held to the places an answer gives (addendum 5, reading 42; readings 8,
//! 10, 16, 28, 39 and 40; X1, X4). It is asked of the answers of `letter_scan.rs` and of the rows of
//! `letter_cases.rs`, and takes only which pieces take room, a tab's advance and one gap's give
//! from the checker's `checker_sums.rs`.
//!
//! **How a line shares.** Its room is its width less its natural width.
//!
//! - It stands at its natural width when the room is nought, when it overruns, when it is a free
//!   last line that falls short, and when no glue on it can help.
//! - Below nought, glue and letters close up together in proportion to their give.
//! - Above nought and at most the glue's stretch and the letters' widening, they open together in
//!   proportion.
//! - Past that each letter gap takes its whole give, held in the place's natural length, and the
//!   glue shares what is left.
//!
//! **What is held.** Each place's natural length exactly; its shared part to the nearest unit of the
//! exact fraction, a half away from nought, with the true loss, under `line_place`. Then, apart from
//! that working, from the places alone: the line ends on its width; a gap that gives nothing keeps
//! its natural length, so nothing before a tab moves and nothing opens after the last box; no
//! letter gap opens or closes past its limit and no glue closes past its own, each allowed the one
//! unit that rounding its two ends can add.

use verity_breaker::exact::{ExactFields, LastLine};
use verity_breaker::piece::{Piece, RequestParts, Width};
use verity_numbers::rounding::Cause;

use super::checker::{break_point_at, units};
use super::checker_sums::{holds_tab, letter_give_of, tab_advance, takes_room};
use super::first_fit_reckoning::{EndOfLine, FindingSeen};
use super::seen::{AnswerSeen, LineSeen, Lost, PlaceSeen};

/// How a line's room is shared out.
///
/// Used by: `Shared`; `letter_scan.rs`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Sharing {
    /// It stands at its natural width.
    Natural,
    /// Glue and letters close up together.
    Closing,
    /// Glue and letters open together.
    Opening,
    /// The letters are at their limit and the glue takes the rest.
    PastLetters,
}

/// A line whose places have been worked out.
///
/// Used by: `places_of_answer`; `letter_scan.rs`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Shared {
    pub(crate) how: Sharing,
    /// Its width less its natural width.
    pub(crate) room: i128,
    /// How far its glue may stretch and shrink in all.
    pub(crate) stretch: i128,
    pub(crate) shrink: i128,
    /// How far its letters may widen and narrow in all, as far as they count.
    pub(crate) widen: i128,
    pub(crate) narrow: i128,
    /// Whether it falls short with letters that could widen and no stretch for them to help.
    pub(crate) has_idle_letters: bool,
}

/// What lies between a place and the next: a natural length, and how far it gives.
#[derive(Debug, Clone, Copy, Default)]
struct Span {
    natural: i128,
    stretch: i128,
    shrink: i128,
    widen: i128,
    narrow: i128,
}

/// A sum that did not fit, which no small paragraph makes.
const TOO_WIDE: &str = "a sum of the places passed 128 bits";

/// The exact sum of `part` over `spans`.
fn total(spans: &[Span], part: fn(&Span) -> i128) -> Result<i128, String> {
    let mut parts = spans.iter().map(part);
    let sum = parts.try_fold(0_i128, i128::checked_add);
    sum.ok_or_else(|| TOO_WIDE.to_owned())
}

/// The span after the piece at `index` of a line's `pieces`, `place` being the natural length
/// before it.
fn span_of(
    (pieces, index): (&[Piece], usize),
    follows_break: bool,
    (place, tab_every): (i128, i128),
) -> Option<Span> {
    let (before, from_here) = pieces.split_at_checked(index)?;
    let (piece, after) = from_here.split_first()?;
    let nothing = Span::default();
    Some(match piece {
        Piece::Box { width, .. } => {
            let (widen, narrow) = letter_give_of(piece, after);
            Span {
                natural: units(*width),
                widen,
                narrow,
                ..nothing
            }
        }
        Piece::Glue(glue) if takes_room(follows_break, before, after) => {
            let natural = units(glue.natural);
            let gives = !holds_tab(after);
            Span {
                natural,
                stretch: if gives { units(glue.stretch.finite) } else { 0 },
                shrink: if gives {
                    units(glue.shrink).min(natural)
                } else {
                    0
                },
                ..nothing
            }
        }
        Piece::Tab => Span {
            natural: tab_advance(place, tab_every)?,
            ..nothing
        },
        Piece::Glue(_) | Piece::BreakPoint(_) => nothing,
    })
}

/// The spans of a line, one from each of its places to the next. The last runs from the last piece,
/// or from the break point the line ends at, to where the line ends: what the break adds and the
/// standing give stand in it.
fn spans_of(parts: &RequestParts, line: &LineSeen, width: &Width) -> Option<Vec<Span>> {
    let (last, end) = match line.end {
        EndOfLine::Break(at) => (at, Some(break_point_at(&parts.pieces, at)?)),
        EndOfLine::ParagraphEnd => (parts.pieces.len(), None),
    };
    let pieces = parts.pieces.get(line.first..last)?;
    let mut spans = Vec::new();
    let mut place = 0_i128;
    for index in 0..pieces.len() {
        let here = (place, units(parts.tab_every));
        let span = span_of((pieces, index), line.first > 0, here)?;
        place = place.checked_add(span.natural)?;
        spans.push(span);
    }
    let standing = &width.standing_give;
    let natural = units(standing.natural);
    // At the paragraph's end the standing give follows the last piece itself.
    let mut last_span = match end {
        Some(_) => Span::default(),
        None => spans.pop().unwrap_or_default(),
    };
    let adds = end.map_or(0, |point| units(point.adds));
    last_span.natural = last_span.natural.checked_add(natural)?.checked_add(adds)?;
    last_span.stretch = last_span
        .stretch
        .checked_add(units(standing.stretch.finite))?;
    last_span.shrink = last_span
        .shrink
        .checked_add(units(standing.shrink).min(natural))?;
    spans.push(last_span);
    Some(spans)
}

/// How the room of a line of `spans` is shared, the letters' give struck out of them where no glue
/// gives for them to help (reading 40).
fn shared_of(spans: &mut [Span], width: i128, stands_natural: bool) -> Result<Shared, String> {
    let natural = total(spans, |span| span.natural)?;
    let stretch = total(spans, |span| span.stretch)?;
    let shrink = total(spans, |span| span.shrink)?;
    let carried = total(spans, |span| span.widen)?;
    for span in spans.iter_mut() {
        span.widen = if stretch > 0 { span.widen } else { 0 };
        span.narrow = if shrink > 0 { span.narrow } else { 0 };
    }
    let widen = total(spans, |span| span.widen)?;
    let narrow = total(spans, |span| span.narrow)?;
    let room = width.checked_sub(natural).ok_or(TOO_WIDE)?;
    let open = stretch.checked_add(widen).ok_or(TOO_WIDE)?;
    let how = if stands_natural || room == 0 || (room > 0 && stretch == 0) {
        Sharing::Natural
    } else if room < 0 {
        Sharing::Closing
    } else if room <= open {
        Sharing::Opening
    } else {
        Sharing::PastLetters
    };
    Ok(Shared {
        how,
        room,
        stretch,
        shrink,
        widen,
        narrow,
        has_idle_letters: room > 0 && stretch == 0 && carried > 0,
    })
}

/// Whether `shared` is `room` times `running` over `sum`, to the nearest unit, a half away from
/// nought, with its true loss, under `line_place`.
fn is_nearest(
    shared: (i64, Lost, Cause),
    room: i128,
    (running, sum): (i128, i128),
) -> Option<bool> {
    let (result, lost, cause) = shared;
    let given = i128::from(result).checked_mul(sum)?;
    let exact = room.checked_mul(running)?;
    let past = given.checked_sub(exact)?;
    let twice = past.unsigned_abs().checked_mul(2)?;
    let is_rounded = match twice.cmp(&sum.unsigned_abs()) {
        std::cmp::Ordering::Less => true,
        std::cmp::Ordering::Equal => given.unsigned_abs() > exact.unsigned_abs(),
        std::cmp::Ordering::Greater => false,
    };
    let is_true_loss = match lost {
        Lost::Exact(top, bottom) => {
            bottom > 0 && top.checked_mul(sum)? == past.checked_mul(bottom)?
        }
        Lost::Mark => false,
    };
    Some(is_rounded && is_true_loss && matches!(cause, Cause::LinePlace))
}

/// The failures of a line's places held to the exact fractions.
fn against_fractions(
    places: &[PlaceSeen],
    spans: &[Span],
    shared: &Shared,
) -> Result<Vec<String>, String> {
    let weight: fn(&Span) -> Option<i128> = match shared.how {
        Sharing::Closing => |span| span.shrink.checked_add(span.narrow),
        Sharing::Opening => |span| span.stretch.checked_add(span.widen),
        Sharing::PastLetters | Sharing::Natural => |span| Some(span.stretch),
    };
    let is_past = shared.how == Sharing::PastLetters;
    let weights: Option<Vec<i128>> = spans.iter().map(weight).collect();
    let weights = weights.ok_or(TOO_WIDE)?;
    let sum: i128 = weights.iter().sum();
    let room = if is_past {
        shared.room.checked_sub(shared.widen).ok_or(TOO_WIDE)?
    } else {
        shared.room
    };
    let mut failures = Vec::new();
    for (index, place) in places.iter().enumerate() {
        let before = spans.get(..index).ok_or("more places than pieces")?;
        let opened = if is_past {
            total(before, |span| span.widen)?
        } else {
            0
        };
        let natural = total(before, |span| span.natural)?
            .checked_add(opened)
            .ok_or(TOO_WIDE)?;
        let running: i128 = weights.iter().take(index).sum();
        let is_right = match place.shared {
            None => shared.how == Sharing::Natural,
            Some(given) => {
                shared.how != Sharing::Natural
                    && is_nearest(given, room, (running, sum)).ok_or(TOO_WIDE)?
            }
        };
        if i128::from(place.natural) != natural || !is_right {
            failures.push(format!(
                "reading 42 place {index} is {place:?}, want {natural} and {room} x {running}/{sum} \
                 ({shared:?})"
            ));
        }
    }
    Ok(failures)
}

/// Where a place stands: its natural length and its shared part together.
fn position(place: &PlaceSeen) -> Option<i128> {
    let shared = place.shared.map_or(0, |(result, _, _)| result);
    i128::from(place.natural).checked_add(i128::from(shared))
}

/// The failures of a line's places held to what no line may do, whatever the sharing.
fn against_limits(
    places: &[PlaceSeen],
    spans: &[Span],
    shared: &Shared,
    width: i128,
) -> Result<Vec<String>, String> {
    let positions: Option<Vec<i128>> = places.iter().map(position).collect();
    let positions = positions.ok_or(TOO_WIDE)?;
    let mut failures = Vec::new();
    if shared.how != Sharing::Natural && positions.last() != Some(&width) {
        failures.push(format!(
            "reading 42 the line ends at {:?}, not on its width of {width}",
            positions.last()
        ));
    }
    let gaps = positions.iter().zip(positions.iter().skip(1));
    for (index, ((from, to), span)) in gaps.zip(spans).enumerate() {
        let own = from.checked_add(span.natural).ok_or(TOO_WIDE)?;
        let given = to.checked_sub(own).ok_or(TOO_WIDE)?;
        let closes = span.shrink.saturating_add(span.narrow);
        // A space's greatest width is a soft limit (decision 59), so its opening has none here.
        let has_firm_limit = span.stretch == 0;
        let gives_nothing = closes == 0 && span.stretch == 0 && span.widen == 0;
        let rounding = i128::from(!gives_nothing);
        let is_within = given.saturating_add(closes) >= rounding.saturating_neg()
            && (!has_firm_limit || given <= span.widen.saturating_add(rounding));
        if !is_within {
            failures.push(format!(
                "decision 59 the gap after place {index} gives {given}, past its limit ({span:?})"
            ));
        }
    }
    Ok(failures)
}

/// Works out how every line of `answer` shares its room, and gives the failures of its places.
///
/// Used by: `letter_cases.rs`, `letter_scan.rs`.
pub(crate) fn places_of_answer(
    parts: &RequestParts,
    fields: &ExactFields,
    answer: &AnswerSeen,
) -> Result<(Vec<Shared>, Vec<String>), String> {
    let is_free = matches!(fields.last_line, LastLine::Free);
    let mut lines = Vec::new();
    let mut failures = Vec::new();
    for (slot, line) in answer.lines.iter().enumerate() {
        let width = parts.widths.get(slot).or(parts.widths.last());
        let width = width.ok_or("a line with no width")?;
        let mut spans = spans_of(parts, line, width).ok_or("a line that cannot be read")?;
        let natural = total(&spans, |span| span.natural)?;
        let overruns = line
            .findings
            .iter()
            .any(|finding| matches!(finding, FindingSeen::Overrun(_)));
        let falls_short = natural < units(width.width);
        let is_free_last = is_free && line.end == EndOfLine::ParagraphEnd && falls_short;
        let shared = shared_of(&mut spans, units(width.width), overruns || is_free_last)?;
        let mut found = Vec::new();
        // One place for each span's start, then the line's end.
        if line.places.len() != spans.len().saturating_add(1) {
            found.push(format!(
                "{} places for {} spans",
                line.places.len(),
                spans.len()
            ));
        }
        found.extend(against_fractions(&line.places, &spans, &shared)?);
        found.extend(against_limits(
            &line.places,
            &spans,
            &shared,
            units(width.width),
        )?);
        failures.extend(found.into_iter().map(|why| format!("line {slot}: {why}")));
        lines.push(shared);
    }
    Ok((lines, failures))
}
