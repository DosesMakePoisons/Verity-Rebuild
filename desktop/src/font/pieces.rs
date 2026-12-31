//! Turn shaped glyphs into the breaker's pieces, and its answer back into glyph places.
//! Glyph advances come from the same sub-steps the other line breaking measures in, so all
//! start from the same widths.
//! Used by: `plans.rs`, `comparison_tests.rs`.
use super::*;
use verity_breaker::{
    answer::{Answer, LineEnd},
    break_paragraph,
    exact::{Exact, ExactFields, LastLine},
    piece::{
        AfterWidths, BreakKind, BreakPoint, Charge, Glue, LetterGive, Piece, Request, RequestParts,
        Stretch, WayOfSearching, Width,
    },
};

/// Guide units in one window count, which is one point.
const COUNT: i64 = 50_800;
/// Tab stops repeat every 48 window counts, as in all line breaking here.
const TAB: i64 = 48;
/// A gap between letters may open by a 1/80 of the type size and close by a 1/125.
const LETTERS_OPEN: i64 = 80;
const LETTERS_CLOSE: i64 = 125;
const LAST_RESORT_CHARGE: i64 = 1_000_000;
const WORK_LIMIT: u64 = 2_000_000;

type R<T> = Result<T, String>;

fn text<E: std::fmt::Debug>(e: E) -> String {
    format!("{e:?}")
}

fn rounded(length: Length, (top, bottom): (i64, i64), cause: Cause) -> R<Length> {
    let ratio = Ratio::new(top, bottom).map_err(text)?;
    let direction = Round::Nearest;
    let scaled = length.scale(ratio, Rounding { direction, cause });
    Ok(scaled.map_err(text)?.result())
}

/// One paragraph's glyphs as pieces. `units[i]` is the glyph that starts at piece `i`, or none.
pub(super) struct Pieces {
    pieces: Vec<Piece>,
    units: Vec<Option<usize>>,
}

impl Pieces {
    /// Every glyph is a box, a space or a tab. A line may break after a run of spaces, before
    /// a tab and, as a last resort, between the letters of a word. It may also break inside a
    /// run of spaces, and the spaces after that break stand at the start of the next line. An
    /// empty box before each of them holds their room, since a line drops the space at its edges.
    pub(super) fn new(units: &[Unit], justify: bool) -> R<Self> {
        let mut made = Self {
            pieces: vec![],
            units: vec![],
        };
        for (i, unit) in units.iter().enumerate() {
            let before = i.checked_sub(1).map(|i| &units[i]);
            let start = made.push_before(before, unit, i)?;
            let letters = units.get(i + 1).filter(|_| justify);
            let letters = letters.map_or(Ok(FIXED), |next| letters_between(unit, next))?;
            made.push(piece(unit, justify, letters)?, start);
        }
        Ok(made)
    }

    /// Adds what stands before glyph `i`, and gives back `i` if the glyph starts at its own piece
    /// and not at an empty box before it.
    fn push_before(&mut self, before: Option<&Unit>, unit: &Unit, i: usize) -> R<Option<usize>> {
        let after_space = before.is_some_and(|before| before.space);
        if let Some(kind) = before.and_then(|before| break_between(before, unit)) {
            // The caret needs one count to stand after the space that ends a line.
            let adds = counts(i64::from(after_space))?;
            self.push(break_point(kind, adds), None);
        }
        let Some(empty) = empty_before(after_space, unit)? else {
            return Ok(Some(i));
        };
        self.push(empty, Some(i));
        Ok(None)
    }

    fn push(&mut self, piece: Piece, unit: Option<usize>) {
        self.pieces.push(piece);
        self.units.push(unit);
    }
}

fn break_between(before: &Unit, unit: &Unit) -> Option<BreakKind> {
    if unit.tab || before.space {
        Some(BreakKind::Space)
    } else if before.tab || unit.space {
        None
    } else {
        Some(BreakKind::LastResort)
    }
}

fn break_point(kind: BreakKind, adds: Length) -> Piece {
    let charge = match kind {
        BreakKind::Space | BreakKind::TypedHyphen | BreakKind::AddedHyphen => 0,
        BreakKind::LastResort => LAST_RESORT_CHARGE,
    };
    Piece::BreakPoint(BreakPoint {
        kind,
        charge: Charge(charge),
        adds,
    })
}

/// Letters that keep their usual gap.
const FIXED: LetterGive = LetterGive {
    widen: Length::ZERO,
    narrow: Length::ZERO,
};

/// The box with nothing in it that some glyphs need before them.
fn empty_before(after_space: bool, unit: &Unit) -> R<Option<Piece>> {
    let width = if unit.tab {
        // Text less than half a count short of a tab stop is drawn on it, so it has passed it.
        Length::new(COUNT / 2).map_err(text)?
    } else if unit.space && after_space {
        // This keeps the space from being dropped when it starts a line.
        Length::ZERO
    } else {
        return Ok(None);
    };
    Ok(Some(Piece::Box {
        width,
        letters: FIXED,
    }))
}

/// The give of the gap between two glyphs, by the smaller of their sizes. Only letters of one
/// word have any.
fn letters_between(unit: &Unit, next: &Unit) -> R<LetterGive> {
    if [unit, next].iter().any(|unit| unit.space || unit.tab) {
        return Ok(FIXED);
    }
    let size = counts(unit.size.min(next.size))?;
    Ok(LetterGive {
        widen: rounded(size, (1, LETTERS_OPEN), Cause::Scale)?,
        narrow: rounded(size, (1, LETTERS_CLOSE), Cause::Scale)?,
    })
}

fn piece(unit: &Unit, justify: bool, letters: LetterGive) -> R<Piece> {
    if unit.tab {
        return Ok(Piece::Tab);
    }
    let advance = Length::new(unit.advance).map_err(text)?;
    let width = rounded(advance, (COUNT, Q), Cause::Scale)?;
    Ok(if !unit.space {
        Piece::Box { width, letters }
    } else if justify {
        let stretch = rounded(width, (1, 2), Cause::Scale)?;
        Piece::Glue(give(width, stretch, rounded(width, (1, 3), Cause::Scale)?))
    } else {
        Piece::Glue(give(width, Length::ZERO, Length::ZERO))
    })
}

fn give(natural: Length, finite: Length, shrink: Length) -> Glue {
    Glue {
        natural,
        stretch: Stretch {
            finite,
            fil: Length::ZERO,
            fill: Length::ZERO,
            filll: Length::ZERO,
        },
        shrink,
    }
}

/// One line set by the breaker, in window counts. `stops` has the start of each glyph of
/// `units`, then where the line's last word ends: no room is counted for the space after it.
pub(super) struct SetLine {
    pub(super) units: (usize, usize),
    pub(super) stops: Vec<i64>,
    #[cfg(test)]
    pub(super) splits_word: bool,
    #[cfg(test)]
    pub(super) overruns: bool,
}

/// Breaks one paragraph with the new breaker, at the ruled starting settings. `first` and
/// `body` are the widths of the first line and of the rest, in window counts. `extra` is the
/// give its later tries add to every line, as a part of the narrowest width.
pub(super) fn set(
    units: &[Unit],
    (first, body): (i64, i64),
    justify: bool,
    extra: (i64, i64),
) -> R<(Vec<SetLine>, Answer)> {
    let Pieces {
        pieces,
        units: from,
    } = Pieces::new(units, justify)?;
    let request = Request::new(RequestParts {
        step: Ratio::new(1, 1).map_err(text)?,
        pieces,
        widths: vec![width(first, justify)?, width(body, justify)?],
        after: AfterWidths::LastRepeats,
        tab_every: counts(TAB)?,
        way_of_searching: WayOfSearching::WholeParagraph,
        work_limit: WORK_LIMIT,
    })
    .map_err(text)?;
    let scheme = Exact::new(ExactFields {
        loosest: None,
        line_charge: 10,
        uneven_neighbours: 3_000,
        lone_last_word: 2_500,
        last_line: LastLine::Free,
        extra_give: rounded(counts(first.min(body))?, extra, Cause::Scale)?,
    })
    .map_err(text)?;
    let answer = break_paragraph(&request, &scheme).map_err(text)?;
    let lines = answer
        .lines()
        .iter()
        .map(|line| set_line(line, &from))
        .collect::<R<_>>()?;
    Ok((lines, answer))
}

fn counts(count: i64) -> R<Length> {
    Length::new(count * COUNT).map_err(text)
}

/// Text that is not justified is judged by its shortfall over 3/10 of the line, so the line
/// itself has that give and its spaces have none.
fn width(count: i64, justify: bool) -> R<Width> {
    let width = counts(count)?;
    let stretch = if justify {
        Length::ZERO
    } else {
        rounded(width, (3, 10), Cause::Scale)?
    };
    Ok(Width {
        width,
        standing_give: give(Length::ZERO, stretch, Length::ZERO),
    })
}

fn set_line(line: &verity_breaker::answer::Line, from: &[Option<usize>]) -> R<SetLine> {
    let end = match line.end() {
        LineEnd::Break(at) => at,
        LineEnd::ParagraphEnd => from.len(),
    };
    let mut stops = vec![];
    let mut glyphs = from[line.first()..end].iter().flatten();
    for (unit, place) in from[line.first()..end].iter().zip(line.places()) {
        if unit.is_some() {
            stops.push(stop(place)?);
        }
    }
    let first = glyphs.next().copied().unwrap_or(0);
    let units = (first, first + stops.len());
    // Not the last place, which has the line's own give in it when it is not justified.
    let words_end = line.places().get(end - line.first());
    stops.push(words_end.map_or(Ok(0), stop)?);
    Ok(SetLine {
        units,
        stops,
        #[cfg(test)]
        splits_word: line
            .findings()
            .contains(&verity_breaker::answer::Finding::LastResortBreak),
        #[cfg(test)]
        overruns: line
            .findings()
            .iter()
            .any(|finding| matches!(finding, verity_breaker::answer::Finding::Overrun { .. })),
    })
}

fn stop(place: &verity_breaker::answer::Place) -> R<i64> {
    let shared = place.shared.map_or(Length::ZERO, |shared| shared.result());
    let exact = place.natural.plus(shared).map_err(text)?;
    Ok(rounded(exact, (1, COUNT), Cause::LinePlace)?.count())
}
