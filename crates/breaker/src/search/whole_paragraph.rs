//! The whole-paragraph search: choose the set of breaks with the lowest total (the brief,
//! section 6; the task list, section 4.4; decisions 29, 36, 53, 54, 56 and 61).
//!
//! The idea is Knuth and Plass's: the best way to go on from a break depends only on what
//! can still change what follows. So one candidate is kept for each break point, line number
//! and memory, and is replaced only by one that goes before it in the scheme's tie order.
//! Break points are visited in text order, and each candidate there tries every end of its
//! next line. A candidate holds its last line and a link to the candidate before it, never a
//! copy of its route.
//!
//! Nothing here assumes that a total cannot fall, or that a memory has a known meaning.
//!
//! Used by: `break_paragraph`.

use std::cmp::Ordering;
use std::collections::BTreeMap;

use crate::answer::{FallbackReason, LineEnd};
use crate::limits::{Budget, MOST_PIECES, OutOfBudget};
use crate::piece::{AfterWidths, Request};
use crate::refusal::Refusal;
use crate::scheme::{
    Cost, Declaration, LineFacts, Memory, Scheme, Settable, TieOrder, Try, WayOfBreaking,
};
use crate::search::line;
use crate::search::walk::{Chosen, End, LineWalk, Walk, Walked, add_cost};

/// Why the search gave no lines.
///
/// Used by: `break_paragraph`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum NotFound {
    /// It could not finish, and the fallback sets the lines, for this reason.
    FellBack(FallbackReason),
    /// The request is refused.
    Refused(Refusal),
}

impl From<Refusal> for NotFound {
    /// Passes a refusal on.
    fn from(refusal: Refusal) -> Self {
        Self::Refused(refusal)
    }
}

impl From<OutOfBudget> for NotFound {
    /// A limit passed is a reason to fall back.
    fn from(_: OutOfBudget) -> Self {
        Self::FellBack(FallbackReason::OutOfBudget)
    }
}

/// What tells two candidates apart: the first piece after the break point, or the count of
/// pieces at the paragraph's end; the next line's number, counted from nought and as one once
/// the widths repeat; and the memory. Their order is the order candidates are visited in.
type Key = (usize, usize, Memory);

/// One way of breaking the paragraph as far as its last line's end.
#[derive(Debug, Clone, Copy)]
struct Candidate {
    /// Its last line.
    line: Chosen,
    /// The place in `Search::candidates` of the candidate it goes on from, or none when its
    /// last line is the paragraph's first.
    before: Option<usize>,
    /// The sum of its lines' costs.
    total: Cost,
    /// How many lines it has.
    lines: usize,
    /// The memory after its last line.
    memory: Memory,
}

/// Where the next line goes on from: the paragraph's start, or a candidate.
#[derive(Debug, Clone, Copy)]
struct Reached {
    /// The first piece of the next line.
    start: usize,
    /// The candidate's place in `Search::candidates`, or none at the paragraph's start.
    place: Option<usize>,
    total: Cost,
    lines: usize,
    memory: Memory,
}

/// One try of the search.
struct Search<'a> {
    request: &'a Request,
    scheme: &'a dyn Scheme,
    walk: Walk<'a>,
    /// Every candidate kept, each at a fixed place. A candidate is replaced only before its
    /// break point is visited, so no link leads to one that is later replaced.
    candidates: Vec<Candidate>,
    /// The candidates whose break point is still to be visited.
    open: BTreeMap<Key, usize>,
    /// The candidates that reached the paragraph's end.
    ends: BTreeMap<Key, usize>,
}

/// Sets the paragraph's lines by the cheapest set of breaks, on the first of the scheme's
/// tries that succeeds. With no more room it plans as if the last width repeated and gives
/// back only the lines in real slots.
///
/// # Errors
///
/// `FellBack` with `OutOfBudget` when one more unit of work is needed at the work limit, when
/// a try keeps more than 50,000 candidates, or for more than 100,000 pieces; with
/// `NoLegalAnswer` when no try succeeds. `Refused` for a refusal the scheme gives, passed on;
/// with `scheme_range`, for a number it gives back outside its declared ranges, or a total
/// past 128 bits; and with `piece_range`, for a count of lines past 32 bits, which the limit
/// on pieces rules out.
///
/// Used by: `break_paragraph`.
pub(crate) fn run(
    request: &Request,
    scheme: &dyn Scheme,
    declaration: &Declaration,
) -> Result<Walked, NotFound> {
    if request.pieces().len() > MOST_PIECES {
        return Err(OutOfBudget.into());
    }
    let mut budget = Budget::new(request.work_limit());
    // With no width to repeat there is nothing to plan by, so no line is set.
    if request.widths().is_empty() {
        return Ok(in_real_slots(request, Vec::new(), &budget)?);
    }
    for (attempt, allowed) in scheme.tries().iter().enumerate() {
        budget.open_try(attempt)?;
        let mut search = Search {
            request,
            scheme,
            walk: Walk::new(request, scheme, declaration, attempt),
            candidates: Vec::new(),
            open: BTreeMap::new(),
            ends: BTreeMap::new(),
        };
        search.visit_all(&mut budget)?;
        if !search.has_succeeded(allowed)? {
            continue;
        }
        if let Some(best) = search.best_end(&mut budget)? {
            return Ok(in_real_slots(request, search.lines(best), &budget)?);
        }
    }
    Err(NotFound::FellBack(FallbackReason::NoLegalAnswer))
}

impl Search<'_> {
    /// Goes on from the paragraph's start, then from every candidate, in order: by break
    /// point in the text, then line number, then memory.
    fn visit_all(&mut self, budget: &mut Budget) -> Result<(), NotFound> {
        let paragraph_start = Reached {
            start: 0,
            place: None,
            total: Cost(0),
            lines: 0,
            memory: self.scheme.first_memory(),
        };
        self.visit(&paragraph_start, budget)?;
        // Every candidate made here ends later in the text than the one it goes on from, so
        // the loop ends, and no key comes back once it is taken out.
        while let Some(reached) = self.take_next() {
            self.visit(&reached, budget)?;
        }
        Ok(())
    }

    /// Takes out the next candidate to visit, or none when all are visited.
    fn take_next(&mut self) -> Option<Reached> {
        let ((start, _, _), place) = self.open.pop_first()?;
        let candidate = self.candidates.get(place)?;
        Some(Reached {
            start,
            place: Some(place),
            total: candidate.total,
            lines: candidate.lines,
            memory: candidate.memory,
        })
    }

    /// Tries every end of the next line, until the walk's last end or the scheme says to stop
    /// considering this start.
    fn visit(&mut self, from: &Reached, budget: &mut Budget) -> Result<(), NotFound> {
        let Some(slot) = self.walk.slot(from.lines)? else {
            return Ok(());
        };
        let mut line = self.walk.open(from.start, slot);
        let mut goes_on = true;
        while goes_on {
            let end = self.walk.next_end(&mut line);
            budget.count(end.units)?;
            goes_on = self.judge(from, (&line, &end), budget)? && !end.is_last;
        }
        Ok(())
    }

    /// Asks whether the line up to one end can be set and, if so, costs it and keeps the
    /// candidate it makes. Gives whether a later end from this start may be tried.
    fn judge(
        &mut self,
        from: &Reached,
        (line, end): (&LineWalk, &End),
        budget: &mut Budget,
    ) -> Result<bool, NotFound> {
        let Some(facts) = self.facts(line, end, from.memory) else {
            return Ok(true);
        };
        match self.scheme.can_set(&facts) {
            Settable::Yes => {}
            Settable::No => return Ok(true),
            Settable::StopThisStart => return Ok(false),
        }
        let (chosen, memory) = self.walk.cost(line, end, facts)?;
        let made = Candidate {
            line: chosen,
            before: from.place,
            total: add_cost(from.total, chosen.cost)?,
            lines: from.lines.saturating_add(1),
            memory,
        };
        self.keep(&made, budget)?;
        Ok(true)
    }

    /// The facts of a line, or none for a line past the scheme's declared ranges, which is
    /// ruled out alone (reading 11). The builder's reading: so is a line with a give past a
    /// length's limits, since it cannot be stated to the scheme.
    fn facts(&self, line: &LineWalk, end: &End, memory: Memory) -> Option<LineFacts> {
        if end.is_within {
            self.walk.facts(line, end, memory).ok()
        } else {
            None
        }
    }

    /// Keeps a new candidate if none stands at its key, or if it goes before the one there
    /// in the scheme's tie order, which is one comparison however long the routes.
    fn keep(&mut self, made: &Candidate, budget: &mut Budget) -> Result<(), OutOfBudget> {
        let number = made.lines.min(self.walk.tail_from);
        let (kept, start) = match made.line.end {
            LineEnd::Break(at) => (&mut self.open, at.saturating_add(1)),
            LineEnd::ParagraphEnd => (&mut self.ends, self.request.pieces().len()),
        };
        let key = (start, number, made.memory);
        let Some(place) = kept.get(&key).copied() else {
            budget.keep_candidate()?;
            kept.insert(key, self.candidates.len());
            self.candidates.push(*made);
            return Ok(());
        };
        budget.count(1)?;
        if self.goes_before(made, place)
            && let Some(standing) = self.candidates.get_mut(place)
        {
            *standing = *made;
        }
        Ok(())
    }

    /// Whether `made` goes before the candidate at `place` in the scheme's tie order. Under
    /// decision 29's order: the lower total, then fewer lines, then the later break where the
    /// two first differ. No slot is left empty in this build, and one break point has one
    /// kind, so that order's last two steps never decide.
    fn goes_before(&self, made: &Candidate, place: usize) -> bool {
        let Some(standing) = self.candidates.get(place) else {
            return true;
        };
        let order = match self.scheme.tie_order() {
            TieOrder::Exact => made
                .total
                .cmp(&standing.total)
                .then(made.lines.cmp(&standing.lines))
                .then_with(|| self.later_break_first(made, standing)),
        };
        order == Ordering::Less
    }

    /// Orders two candidates with one end and equally many lines by their first differing
    /// break, the later one first. The links lead backwards, so the difference found last is
    /// the first in the text; the walk stops where the two routes join.
    fn later_break_first(&self, one: &Candidate, other: &Candidate) -> Ordering {
        let pairs = self
            .back_from(one.before)
            .zip(self.back_from(other.before))
            .take_while(|(one, other)| !std::ptr::eq(*one, *other));
        let differing = pairs.filter(|(one, other)| break_of(one) != break_of(other));
        differing.last().map_or(Ordering::Equal, |(one, other)| {
            break_of(other).cmp(&break_of(one))
        })
    }

    /// Asks the scheme whether the try succeeded, given every way kept to the paragraph's
    /// end, in the order of their keys. Each way's breaks are copied out for the question,
    /// which no limit counts.
    fn has_succeeded(&self, allowed: &Try) -> Result<bool, Refusal> {
        let ends = self.ends.values();
        let found = ends.filter_map(|place| self.candidates.get(*place));
        let routes: Vec<(&Candidate, Vec<usize>)> =
            found.map(|end| (end, self.breaks_before(end))).collect();
        let mut ways = Vec::with_capacity(routes.len());
        for (end, route) in &routes {
            ways.push(WayOfBreaking {
                total: end.total,
                lines: line::count_of(end.lines)?,
                route,
            });
        }
        Ok(self.scheme.succeeded(allowed, &ways))
    }

    /// The break points of the lines before a candidate's last line, in text order.
    fn breaks_before(&self, candidate: &Candidate) -> Vec<usize> {
        let mut breaks: Vec<usize> = self
            .back_from(candidate.before)
            .filter_map(break_of)
            .collect();
        breaks.reverse();
        breaks
    }

    /// The place of the winner among the ends by the tie order, one unit of work for each
    /// comparison, or none when no way reached the paragraph's end.
    fn best_end(&self, budget: &mut Budget) -> Result<Option<usize>, OutOfBudget> {
        let mut places = self.ends.values().copied();
        let mut best = places.next();
        for place in places {
            budget.count(1)?;
            best = best.map(|best| self.winner(place, best));
        }
        Ok(best)
    }

    /// The one of two places whose candidate goes before the other's in the tie order.
    fn winner(&self, place: usize, best: usize) -> usize {
        let candidate = self.candidates.get(place);
        if candidate.is_some_and(|made| self.goes_before(made, best)) {
            place
        } else {
            best
        }
    }

    /// The candidate at `place` and those its links lead back to, the last line first.
    fn back_from(&self, place: Option<usize>) -> impl Iterator<Item = &Candidate> {
        let at = |place: Option<usize>| place.and_then(|at| self.candidates.get(at));
        std::iter::successors(at(place), move |candidate| at(candidate.before))
    }

    /// The lines of the candidate at `place`, in text order.
    fn lines(&self, place: usize) -> Vec<Chosen> {
        let mut lines: Vec<Chosen> = self
            .back_from(Some(place))
            .map(|found| found.line)
            .collect();
        lines.reverse();
        lines
    }
}

/// The break point a candidate's last line ends at, or none at the paragraph's end.
fn break_of(candidate: &Candidate) -> Option<usize> {
    match candidate.line.end {
        LineEnd::Break(at) => Some(at),
        LineEnd::ParagraphEnd => None,
    }
}

/// What the search gives back for the planned lines: those in real slots, with their own
/// total, and the first piece not placed (decision 61).
fn in_real_slots(
    request: &Request,
    mut lines: Vec<Chosen>,
    budget: &Budget,
) -> Result<Walked, Refusal> {
    let slots = request.widths().len();
    let rest = match request.after() {
        AfterWidths::NoMoreRoom if slots == 0 => (!request.pieces().is_empty()).then_some(0),
        AfterWidths::NoMoreRoom => {
            let next = lines.get(slots).map(|line| line.first);
            lines.truncate(slots);
            next
        }
        AfterWidths::LastRepeats => None,
    };
    let mut total = Cost(0);
    for line in &lines {
        total = add_cost(total, line.cost)?;
    }
    Ok(Walked {
        lines,
        total,
        work: budget.done(),
        rest,
    })
}
