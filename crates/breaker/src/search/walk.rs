//! The walk both ways of searching share: a line's slot, its ends in text order, what is
//! measured at each, and the questions the scheme is asked about a line (the task list,
//! section 4.4; readings 11, 13, 20, 23, 24 and 27).
//!
//! A line's ends are walked once, in text order, from the first end after its first box:
//! each break point of a kind the walk takes, then the paragraph's end. Each end costs one
//! unit of work, and one more for each piece a tab's scan reads. The walk stops by the proved
//! stop, tested after every end, or at the paragraph's end.
//!
//! The builder's reading: a break point with no box after it is not an end, since the line
//! after it would hold no box (addendum 3); so a paragraph with no box at all is one line.
//!
//! Used by: `search/first_fit.rs`, `search/whole_paragraph.rs`, `set.rs`.

use verity_numbers::length::Length;

use crate::answer::{Finding, LineEnd};
use crate::piece::{BreakKind, BreakPoint, Charge, LetterGive, Piece, Request, Width};
use crate::refusal::Refusal;
use crate::scheme::{
    Cost, Declaration, DeclaredRange, EndKind, LineFacts, LineOrder, Memory, Scheme, WidthsAhead,
};
use crate::search::line::{self, Measure, Running};

/// One line the search chose, with what its setting needs.
///
/// Used by: `Walked`, `search/first_fit.rs`, `search/whole_paragraph.rs`, `set.rs`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Chosen {
    /// The first piece after the line's start.
    pub(crate) first: usize,
    /// Where it ends.
    pub(crate) end: LineEnd,
    /// The line's slot: its width and standing give.
    pub(crate) slot: Width,
    /// The facts the scheme was handed for it.
    pub(crate) facts: LineFacts,
    /// Its cost and its charges together.
    pub(crate) cost: Cost,
    /// What is reported about it, if anything.
    pub(crate) finding: Option<Finding>,
}

/// What a way of searching gives back: the chosen lines, their total, the work done, and the
/// first piece not placed when the slots ran out.
///
/// Used by: `search/first_fit.rs`, `search/whole_paragraph.rs`, `break_paragraph`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Walked {
    /// The lines, in order.
    pub(crate) lines: Vec<Chosen>,
    /// The sum of their costs.
    pub(crate) total: Cost,
    /// The work done.
    pub(crate) work: u64,
    /// The first piece not placed, or none.
    pub(crate) rest: Option<usize>,
}

/// A line's slot, its number, and whether the widths still differ from it on.
///
/// Used by: `LineWalk`, `Walk::slot`, `search/first_fit.rs`.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Slot {
    /// The slot's width and standing give.
    pub(crate) width: Width,
    line: u32,
    ahead: WidthsAhead,
}

/// One end the walk measured.
///
/// Used by: `Walk::next_end`, `search/first_fit.rs`, `search/whole_paragraph.rs`.
#[derive(Debug, Clone, Copy)]
pub(crate) struct End {
    /// Where it is.
    pub(crate) at: LineEnd,
    /// Its kind.
    pub(crate) kind: EndKind,
    charge: Charge,
    /// The line's totals through it.
    pub(crate) measure: Measure,
    /// The units of work it costs.
    pub(crate) units: u64,
    /// Whether the line's numbers lie within the scheme's declared ranges.
    pub(crate) is_within: bool,
    /// Whether the walk stops here: at the paragraph's end, or by the proved stop.
    pub(crate) is_last: bool,
}

/// One line's walk: its start, its slot, its running totals and the next piece to take.
///
/// Used by: `Walk`, `search/first_fit.rs`, `search/whole_paragraph.rs`.
#[derive(Debug, Clone, Copy)]
pub(crate) struct LineWalk {
    start: usize,
    /// The line's slot.
    pub(crate) slot: Slot,
    first_box: Option<usize>,
    running: Running,
    next: usize,
}

/// The walk over a paragraph on one try: the request, the scheme and what the try allows.
///
/// Used by: `search/first_fit.rs`, `search/whole_paragraph.rs`.
pub(crate) struct Walk<'a> {
    request: &'a Request,
    scheme: &'a dyn Scheme,
    declaration: &'a Declaration,
    attempt: usize,
    /// The kinds of break point the walk takes as ends (reading 19).
    pub(crate) kinds: Vec<BreakKind>,
    /// The give the try adds to every line.
    added: Length,
    /// The place of the paragraph's last box.
    last_box: Option<usize>,
    /// The first slot from which every width is the same.
    pub(crate) tail_from: usize,
}

impl<'a> Walk<'a> {
    /// The walk on try number `attempt`, counted from nought. A scheme with no such try
    /// allows no break point and adds no give.
    ///
    /// Used by: `search/first_fit.rs`, `search/whole_paragraph.rs`.
    pub(crate) fn new(
        request: &'a Request,
        scheme: &'a dyn Scheme,
        declaration: &'a Declaration,
        attempt: usize,
    ) -> Self {
        let allowed = scheme.tries().get(attempt);
        let widths = request.widths();
        let tail_from = widths
            .last()
            .and_then(|last| widths.iter().rposition(|width| width != last))
            .map_or(0, |differs| differs.saturating_add(1));
        Self {
            request,
            scheme,
            declaration,
            attempt,
            kinds: allowed.map_or_else(Vec::new, |found| found.allows.clone()),
            added: allowed.map_or(Length::ZERO, |found| found.added),
            last_box: request.pieces().iter().rposition(is_box),
            tail_from,
        }
    }

    /// The slot of line `index`, counted from nought, as if the last width repeated, or none
    /// when there are no widths. Line numbers count from one and are counted as one once the
    /// widths repeat (decision 54).
    ///
    /// # Errors
    ///
    /// `piece_range` for a line number past 32 bits.
    ///
    /// Used by: `search/first_fit.rs`, `search/whole_paragraph.rs`.
    pub(crate) fn slot(&self, index: usize) -> Result<Option<Slot>, Refusal> {
        let widths = self.request.widths();
        let Some(width) = widths.get(index).or_else(|| widths.last()) else {
            return Ok(None);
        };
        Ok(Some(Slot {
            width: *width,
            line: line::count_of(index.min(self.tail_from).saturating_add(1))?,
            ahead: if index >= self.tail_from {
                WidthsAhead::Same
            } else {
                WidthsAhead::Differ
            },
        }))
    }

    /// Opens the walk of a line that starts at piece `start` in `slot`.
    ///
    /// Used by: `search/first_fit.rs`, `search/whole_paragraph.rs`.
    pub(crate) fn open(&self, start: usize, slot: Slot) -> LineWalk {
        let mut from_start = self.request.pieces().iter().skip(start);
        let first_box = from_start.position(is_box);
        LineWalk {
            start,
            slot,
            first_box: first_box.map(|at| at.saturating_add(start)),
            running: Running::new(start == 0, self.request.tab_every()),
            next: start,
        }
    }

    /// Goes on to the line's next end and measures it. It is not called again after an end
    /// that is the last.
    ///
    /// Used by: `search/first_fit.rs`, `search/whole_paragraph.rs`.
    pub(crate) fn next_end(&self, walk: &mut LineWalk) -> End {
        let mut end = None;
        while end.is_none()
            && let Some(piece) = self.request.pieces().get(walk.next)
        {
            end = self.end_at(walk, piece);
            walk.running.take(piece);
            walk.next = walk.next.saturating_add(1);
        }
        end.unwrap_or_else(|| self.measure(walk, None))
    }

    /// Measures the next piece as an end, if the walk takes it as one: a break point of a
    /// kind the walk takes, after the line's first box and before the paragraph's last.
    fn end_at(&self, walk: &LineWalk, piece: &Piece) -> Option<End> {
        let Piece::BreakPoint(point) = piece else {
            return None;
        };
        let after_first_box = walk.first_box.is_some_and(|first| walk.next > first);
        let box_after = self.last_box.is_some_and(|last| walk.next < last);
        let is_end = after_first_box && box_after && self.kinds.contains(&point.kind);
        is_end.then(|| self.measure(walk, Some(*point)))
    }

    /// Measures the line up to the next piece, which is `point`, or to the paragraph's end.
    /// It costs one unit of work, and one more for each piece from the line's first through
    /// its end when the line holds a tab (reading 24).
    fn measure(&self, walk: &LineWalk, point: Option<BreakPoint>) -> End {
        let adds = point.map_or(Length::ZERO, |point| point.adds);
        let measure = walk.running.at_end(adds, &walk.slot.width.standing_give);
        let through = walk.next.saturating_add(usize::from(point.is_some()));
        let scanned = if walk.running.has_tab() {
            through.saturating_sub(walk.start)
        } else {
            0
        };
        let width = walk.slot.width.width;
        // The proved stop (decision 56): the narrowest width through this end, leaving out
        // the end's own width, is wider than the line, and no later end can be narrower.
        let narrowest = measure.natural.saturating_sub(line::count(adds));
        let narrowest = narrowest.saturating_sub(measure.shrink);
        End {
            at: point.map_or(LineEnd::ParagraphEnd, |_| LineEnd::Break(walk.next)),
            kind: point.map_or(EndKind::ParagraphEnd, |point| EndKind::At(point.kind)),
            // The paragraph's end carries no charge (reading 20).
            charge: point.map_or(Charge(0), |point| point.charge),
            measure,
            // A count of pieces held in memory fits 64 bits.
            units: u64::try_from(scanned).unwrap_or(u64::MAX).saturating_add(1),
            is_within: line::is_within(
                &measure,
                width,
                self.added,
                self.declaration.most_shortfall_or_give,
            ),
            is_last: point.is_none() || narrowest > line::count(width),
        }
    }

    /// The facts of the line from the walk's start to `end`, with the memory before it.
    ///
    /// # Errors
    ///
    /// `length_range`, from Numbers, for a width or a give too large to state; `piece_range`
    /// for a count of glue past 32 bits.
    ///
    /// Used by: `search/first_fit.rs`, `search/whole_paragraph.rs`.
    pub(crate) fn facts(
        &self,
        walk: &LineWalk,
        end: &End,
        memory: Memory,
    ) -> Result<LineFacts, Refusal> {
        let measure = &end.measure;
        Ok(LineFacts {
            attempt: self.attempt,
            line: walk.slot.line,
            ahead: walk.slot.ahead,
            width: walk.slot.width.width,
            natural: line::length_of(measure.natural)?,
            stretch: measure.stretch_lengths()?,
            shrink: line::length_of(measure.shrink)?,
            // Letters give nothing in this build (decision 60).
            letters: LetterGive {
                widen: Length::ZERO,
                narrow: Length::ZERO,
            },
            glue_pieces: line::count_of(measure.glue_pieces)?,
            added: self.added,
            end: end.kind,
            charge: end.charge,
            order: if walk.start == 0 {
                LineOrder::First
            } else {
                LineOrder::Later
            },
            memory,
        })
    }

    /// Asks the scheme questions 2, 3, 4, 5 and 7 about a line, in that order, and checks
    /// each number against the declared ranges. Gives the line and the memory after it.
    ///
    /// # Errors
    ///
    /// A refusal the scheme gives, passed on; `scheme_range` for a number outside its range
    /// (reading 13).
    ///
    /// Used by: `search/first_fit.rs`, `search/whole_paragraph.rs`.
    pub(crate) fn cost(
        &self,
        walk: &LineWalk,
        end: &End,
        facts: LineFacts,
    ) -> Result<(Chosen, Memory), Refusal> {
        let declared = self.declaration;
        let score = self.scheme.score(&facts)?;
        within(&score, &declared.scores)?;
        let class = self.scheme.class(&facts, score);
        let cost = self.scheme.cost(&facts, score);
        within(&cost, &declared.costs)?;
        let charges = self.scheme.charges(&facts, class);
        within(&charges, &declared.costs)?;
        let after = self.scheme.remember(&facts, class);
        let chosen = Chosen {
            first: walk.start,
            end: end.at,
            slot: walk.slot.width,
            facts,
            // Both lie within the declared costs, which reading 22 bounds far inside 128 bits.
            cost: Cost(cost.0.saturating_add(charges.0)),
            finding: None,
        };
        Ok((chosen, after))
    }
}

/// The total with one more line's cost.
///
/// # Errors
///
/// `scheme_range` for a total past 128 bits: the builder's reading, which needs more than
/// 100,000 lines near the bound of reading 22.
///
/// Used by: `search/first_fit.rs`, `search/whole_paragraph.rs`.
pub(crate) fn add_cost(total: Cost, line: Cost) -> Result<Cost, Refusal> {
    let sum = total.0.checked_add(line.0);
    sum.map(Cost).ok_or(Refusal::SchemeRange)
}

/// Gives `scheme_range` for a number outside its declared range.
fn within<T: Ord>(number: &T, range: &DeclaredRange<T>) -> Result<(), Refusal> {
    if &range.least <= number && number <= &range.most {
        Ok(())
    } else {
        Err(Refusal::SchemeRange)
    }
}

/// Whether a piece is a box.
fn is_box(piece: &Piece) -> bool {
    matches!(piece, Piece::Box { .. })
}
