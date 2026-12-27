//! Turn shaped glyphs into the breaker's pieces, and its answer back into glyph places.
//! Only the comparison of the old and new line breaking uses this, so it is built for tests
//! alone. Glyph advances come from the same sub-steps today's line breaking measures in, so
//! both start from the same widths. They still place glyphs differently: today's ends a
//! full line one count short of its edge, and moves letters only once the spaces have moved.
//! Used by: `comparison_tests.rs`.
use super::*;
use verity_breaker::{
    answer::{Answer, Finding, LineEnd},
    break_paragraph,
    exact::{Exact, ExactFields, LastLine},
    piece::{
        AfterWidths, BreakKind, BreakPoint, Charge, Glue, LetterGive, Piece, Request, RequestParts,
        Stretch, WayOfSearching, Width,
    },
};

/// Guide units in one window count, which is one point.
const COUNT: i64 = 50_800;
/// Tab stops repeat every 48 window counts, as today.
const TAB: i64 = 48;
/// A gap between letters may open by a 1/80 of the type size and close by a 1/125, as today.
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

/// One paragraph's glyphs as pieces. `units[i]` is the glyph piece `i` came from; a break
/// point comes from none.
pub(super) struct Pieces {
    pieces: Vec<Piece>,
    units: Vec<Option<usize>>,
}

impl Pieces {
    /// Every glyph is a box, a space or a tab. A line may break after a run of spaces, before
    /// a tab and, as a last resort, between the letters of a word.
    pub(super) fn new(units: &[Unit], justify: bool) -> R<Self> {
        let mut made = Self {
            pieces: vec![],
            units: vec![],
        };
        for (i, unit) in units.iter().enumerate() {
            let before = i
                .checked_sub(1)
                .and_then(|i| break_between(&units[i], unit));
            made.push_break(before);
            let letters = units.get(i + 1).filter(|_| justify);
            let letters = letters.map_or(Ok(FIXED), |next| letters_between(unit, next))?;
            made.push(piece(unit, justify, letters)?, Some(i));
        }
        Ok(made)
    }

    fn push_break(&mut self, kind: Option<BreakKind>) {
        if let Some(kind) = kind {
            self.push(break_point(kind), None);
        }
    }

    fn push(&mut self, piece: Piece, unit: Option<usize>) {
        self.pieces.push(piece);
        self.units.push(unit);
    }
}

fn break_between(before: &Unit, unit: &Unit) -> Option<BreakKind> {
    if unit.tab || (before.space && !unit.space) {
        Some(BreakKind::Space)
    } else if before.space || before.tab || unit.space {
        None
    } else {
        Some(BreakKind::LastResort)
    }
}

fn break_point(kind: BreakKind) -> Piece {
    let charge = match kind {
        BreakKind::Space | BreakKind::TypedHyphen | BreakKind::AddedHyphen => 0,
        BreakKind::LastResort => LAST_RESORT_CHARGE,
    };
    Piece::BreakPoint(BreakPoint {
        kind,
        charge: Charge(charge),
        adds: Length::ZERO,
    })
}

/// Letters that keep their usual gap.
const FIXED: LetterGive = LetterGive {
    widen: Length::ZERO,
    narrow: Length::ZERO,
};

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
/// `units`, then the end of the line.
pub(super) struct SetLine {
    pub(super) units: (usize, usize),
    pub(super) stops: Vec<i64>,
    pub(super) splits_word: bool,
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
    stops.push(line.places().last().map_or(Ok(0), stop)?);
    Ok(SetLine {
        units,
        stops,
        splits_word: line.findings().contains(&Finding::LastResortBreak),
        overruns: line
            .findings()
            .iter()
            .any(|finding| matches!(finding, Finding::Overrun { .. })),
    })
}

fn stop(place: &verity_breaker::answer::Place) -> R<i64> {
    let shared = place.shared.map_or(Length::ZERO, |shared| shared.result());
    let exact = place.natural.plus(shared).map_err(text)?;
    Ok(rounded(exact, (1, COUNT), Cause::LinePlace)?.count())
}
