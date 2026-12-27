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

use std::ops::Range;

use verity_numbers::length::Length;

use crate::answer::{Finding, LineEnd};
use crate::piece::{BreakKind, BreakPoint, Charge, Piece, Request, Width};
use crate::refusal::Refusal;
use crate::scheme::{
    Cost, Declaration, DeclaredRange, EndKind, LineFacts, LineOrder, Memory, Scheme, Score,
    WidthsAhead,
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
    /// Its score.
    pub(crate) score: Score,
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
/// Used by: `LineWalk`, `Walk::slot`, `search/first_fit.rs`, `search/whole_paragraph.rs`.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Slot {
    /// The slot's width and standing give.
    pub(crate) width: Width,
    line: u32,
    ahead: WidthsAhead,
    /// The width and standing give of the slot after it.
    next: Width,
}

/// The pieces from one end the walk takes to the next: a word, as far as breaking goes.
#[derive(Debug, Clone)]
struct Run {
    /// From its first piece up to its end.
    pieces: Range<usize>,
    /// The least width it has at the start of a line whose standing give does not shrink.
    narrowest: i128,
    /// The least width it has where the standing give shrinks, so that its letters narrow.
    narrowest_beside_give: i128,
}

impl Run {
    /// Whether it fits a slot, squeezed.
    fn fits(&self, slot: &Width) -> bool {
        if shrinks(slot) {
            self.narrowest_beside_give <= room_in(slot)
        } else {
            self.narrowest <= room_in(slot)
        }
    }
}

/// The runs of pieces too wide for a line, whose last-resort break points are ends too.
struct Splits {
    /// The runs, in text order.
    runs: Vec<Run>,
    /// The roomiest slots. A run that fits none of them must be split somewhere, so any line
    /// may split it at no charge (reading 37).
    roomiest: Vec<Width>,
    /// What a line pays to split a run that some slot has room for (reading 38).
    charge: Option<Cost>,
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

/// The first box, and the first box or tab, at or after a piece.
#[derive(Debug, Clone, Copy)]
struct Ahead {
    first_box: Option<usize>,
    first_solid: Option<usize>,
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
    /// The words the search may split, or none when it splits none.
    splits: Option<Splits>,
    /// The give the try adds to every line.
    added: Length,
    /// For each piece, the first box and the first box or tab at or after it.
    ahead: Vec<Ahead>,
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
            splits: None,
            added: allowed.map_or(Length::ZERO, |found| found.added),
            ahead: firsts_ahead(request.pieces()),
            last_box: request.pieces().iter().rposition(is_box),
            tail_from,
        }
    }

    /// Finds the words too wide for a line even squeezed, and takes the last-resort break
    /// points inside them as ends from now on. A word too wide for every slot may be split by
    /// any line. One too wide for only some may be split where it does not fit, if the try
    /// has a charge for that. Gives whether there is a word of the second sort to split.
    ///
    /// Used by: `search/whole_paragraph.rs`.
    pub(crate) fn split_too_wide(&mut self) -> bool {
        let roomiest = extremes(self.request.widths(), |room| room);
        let charge = self.scheme.tries().get(self.attempt);
        let charge = charge.and_then(|allowed| allowed.split_charge);
        let must_fit = match charge {
            Some(_) => extremes(self.request.widths(), i128::saturating_neg),
            None => Vec::new(),
        };
        let mut runs = runs_of(self.request, &self.kinds, self.last_box);
        let fits_some = |run: &Run| roomiest.iter().any(|slot| run.fits(slot));
        runs.retain(|run| !fits_some(run) || must_fit.iter().any(|slot| !run.fits(slot)));
        let has_charged = runs.iter().any(fits_some);
        self.splits = Some(Splits {
            runs,
            roomiest,
            charge,
        });
        has_charged
    }

    /// What a line in `slot` pays to end at the last-resort break point `at`, or none when it
    /// may not end there: nought inside a word too wide for every slot, and the try's charge
    /// inside one too wide for this slot or the next.
    fn split_cost(&self, slot: &Slot, at: usize) -> Option<Cost> {
        let splits = self.splits.as_ref()?;
        let before = splits.runs.partition_point(|run| run.pieces.end <= at);
        let run = splits.runs.get(before)?;
        if !run.pieces.contains(&at) {
            None
        } else if !splits.roomiest.iter().any(|room| run.fits(room)) {
            Some(Cost(0))
        } else {
            let fits_both = run.fits(&slot.width) && run.fits(&slot.next);
            splits.charge.filter(|_| !fits_both)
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
        let next = widths.get(index.saturating_add(1)).unwrap_or(width);
        Ok(Some(Slot {
            width: *width,
            line: line::count_of(index.min(self.tail_from).saturating_add(1))?,
            ahead: if index >= self.tail_from {
                WidthsAhead::Same
            } else {
                WidthsAhead::Differ
            },
            next: *next,
        }))
    }

    /// Opens the walk of a line that starts at piece `start` in `slot`. After a taken break
    /// the glue and break points before the first box or tab take no room and end no line, so
    /// the walk begins past them. Many starts in one long run would otherwise each read it.
    ///
    /// Used by: `search/first_fit.rs`, `search/whole_paragraph.rs`.
    pub(crate) fn open(&self, start: usize, slot: Slot) -> LineWalk {
        let ahead = self.ahead.get(start);
        let first_solid = ahead.and_then(|ahead| ahead.first_solid);
        let next = if start == 0 {
            0
        } else {
            first_solid.unwrap_or(self.request.pieces().len())
        };
        LineWalk {
            start,
            slot,
            first_box: ahead.and_then(|ahead| ahead.first_box),
            running: Running::new(start == 0, self.request.tab_every()),
            next,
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
        let is_taken = self.kinds.contains(&point.kind)
            || point.kind == BreakKind::LastResort
                && self.split_cost(&walk.slot, walk.next).is_some();
        let is_end = after_first_box && box_after && is_taken;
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
        let narrowest = narrowest.saturating_sub(walk.running.most_narrowing());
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
            letters: measure.letter_lengths()?,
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
        // A last-resort break is reported only when the try does not itself allow the kind.
        let is_last_resort = end.kind == EndKind::At(BreakKind::LastResort)
            && !self.kinds.contains(&BreakKind::LastResort);
        let split = match end.at {
            LineEnd::Break(at) if is_last_resort => self.split_cost(&walk.slot, at),
            LineEnd::Break(_) | LineEnd::ParagraphEnd => None,
        };
        // Nought where nothing is due, whether or not the declared costs hold it.
        let split = split.unwrap_or(Cost(0));
        if split != Cost(0) {
            within(&split, &declared.costs)?;
        }
        let chosen = Chosen {
            first: walk.start,
            end: end.at,
            slot: walk.slot.width,
            facts,
            score,
            // Each lies within the declared costs, which reading 22 bounds far inside 128 bits.
            cost: Cost(cost.0.saturating_add(charges.0).saturating_add(split.0)),
            finding: is_last_resort.then_some(Finding::LastResortBreak),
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

/// For each piece, what lies ahead of it, worked from the last piece back.
fn firsts_ahead(pieces: &[Piece]) -> Vec<Ahead> {
    let mut ahead = Ahead {
        first_box: None,
        first_solid: None,
    };
    let mut made = Vec::with_capacity(pieces.len());
    for (at, piece) in pieces.iter().enumerate().rev() {
        if is_box(piece) {
            ahead.first_box = Some(at);
        }
        if is_box(piece) || *piece == Piece::Tab {
            ahead.first_solid = Some(at);
        }
        made.push(ahead);
    }
    made.reverse();
    made
}

/// The room a slot has for a word: its width less the least its standing give takes.
fn room_in(slot: &Width) -> i128 {
    let standing = &slot.standing_give;
    let least = line::count(standing.natural).saturating_sub(line::shrink_of(standing));
    line::count(slot.width).saturating_sub(least)
}

/// Whether a slot's standing give shrinks.
fn shrinks(slot: &Width) -> bool {
    line::shrink_of(&slot.standing_give) > 0
}

/// The slot of the greatest `measure` of its room among those whose standing give shrinks, and
/// among those whose does not. A run's fit in every slot is known from these.
fn extremes(slots: &[Width], measure: impl Fn(i128) -> i128) -> Vec<Width> {
    let extreme = |is_shrinking: bool| {
        let of_kind = slots.iter().filter(|slot| shrinks(slot) == is_shrinking);
        of_kind.max_by_key(|slot| measure(room_in(slot)))
    };
    [extreme(false), extreme(true)]
        .into_iter()
        .flatten()
        .copied()
        .collect()
}

/// The runs of pieces, each from one break point of these kinds to the next, or from the
/// paragraph's start or to its end, with their least widths at a line's start. A break point
/// after the paragraph's last box ends no line, and so no run.
fn runs_of(request: &Request, kinds: &[BreakKind], last_box: Option<usize>) -> Vec<Run> {
    let pieces = request.pieces();
    let run = |pieces: Range<usize>, running: &Running, adds: Length| Run {
        pieces,
        narrowest: running.narrowest(adds, false),
        narrowest_beside_give: running.narrowest(adds, true),
    };
    let mut runs = Vec::new();
    let mut running = Running::new(true, request.tab_every());
    let mut start = 0;
    for (at, piece) in pieces.iter().enumerate() {
        let box_after = last_box.is_some_and(|last| at < last);
        let Some(point) = break_point_of(piece, kinds).filter(|_| box_after) else {
            running.take(piece);
            continue;
        };
        runs.push(run(start..at, &running, point.adds));
        running = Running::new(false, request.tab_every());
        start = at.saturating_add(1);
    }
    runs.push(run(start..pieces.len(), &running, Length::ZERO));
    runs
}

/// The break point a piece is, if it is of one of these kinds.
fn break_point_of(piece: &Piece, kinds: &[BreakKind]) -> Option<BreakPoint> {
    match piece {
        Piece::BreakPoint(point) if kinds.contains(&point.kind) => Some(*point),
        Piece::Box { .. } | Piece::Glue(_) | Piece::BreakPoint(_) | Piece::Tab => None,
    }
}
