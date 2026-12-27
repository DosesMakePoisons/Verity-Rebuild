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
//! If the scheme's fallback allows, a word too wide for every line may be split by any line
//! that reaches it, and a try with a charge for it may split a word too wide for only some.
//! Where a line still starts with no end that can be set, first fit sets that one line, and the
//! search goes on from its end. A way with fewer such lines goes before any with more, so a
//! legal answer is always kept (addendum 4).
//!
//! Used by: `break_paragraph`.

use std::cmp::Ordering;
use std::collections::BTreeMap;

use crate::answer::{FallbackReason, LineEnd};
use crate::limits::{Budget, MOST_PIECES, OutOfBudget, Work};
use crate::piece::{AfterWidths, BreakKind, Request};
use crate::refusal::Refusal;
use crate::scheme::{
    Cost, Declaration, FallbackRun, LineFacts, Memory, Scheme, Score, Settable, TieOrder, Try,
    WayOfBreaking,
};
use crate::search::first_fit::{self, Start};
use crate::search::line;
use crate::search::walk::{Chosen, End, LineWalk, Slot, Walk, Walked, add_cost};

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
    /// How many of them first fit set, where the search was stuck.
    stuck: usize,
    /// The highest score among the others, or nought.
    worst: Score,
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
    stuck: usize,
    worst: Score,
    memory: Memory,
}

/// What first fit needs to set a line where the search is stuck.
struct WhereStuck<'a> {
    /// The try's walk, with last-resort break points taken as ends too.
    walk: Walk<'a>,
    /// The kinds the try itself allows.
    ordinary: Vec<BreakKind>,
}

/// The winner of a try, held while a later try may better it.
struct Held {
    /// The try's number, counted from nought.
    attempt: usize,
    stuck: usize,
    total: Cost,
    lines: Vec<Chosen>,
}

impl Held {
    /// Whether this winner is better than one from a try alike but for a charge: with fewer
    /// lines set where the search was stuck, or as many and a lower total.
    fn betters(&self, held: &Self) -> bool {
        (self.stuck, self.total) < (held.stuck, held.total)
    }
}

/// One try of the search.
struct Search<'a> {
    request: &'a Request,
    scheme: &'a dyn Scheme,
    walk: Walk<'a>,
    /// None when the scheme's fallback sets no line where the search is stuck.
    where_stuck: Option<WhereStuck<'a>>,
    /// Whether the try has a charge for words too wide for only some slots, and there are none.
    lacks_charged_splits: bool,
    /// Every candidate kept, each at a fixed place. A candidate is replaced only before its
    /// break point is visited, so no link leads to one that is later replaced.
    candidates: Vec<Candidate>,
    /// The candidates whose break point is still to be visited.
    open: BTreeMap<Key, usize>,
    /// The candidates that reached the paragraph's end.
    ends: BTreeMap<Key, usize>,
}

/// Sets the paragraph's lines by the cheapest set of breaks, on the first of the scheme's
/// tries that succeeds and that the scheme would not improve on. When it would, the last
/// winner stands if no later try finishes with one, or if one that only splits more words does
/// no better. With no more room it plans as if the last
/// width repeated and gives back only the lines in real slots.
///
/// # Errors
///
/// Unless an earlier try left a winner, `FellBack` with `OutOfBudget` when one more unit of
/// work is needed at the work limit, when a try keeps more than 50,000 candidates, or for
/// more than 100,000 pieces; with `NoLegalAnswer` when no try succeeds. `Refused` for a
/// refusal the scheme gives, passed on; with `scheme_range`, for a number it gives back
/// outside its declared ranges, or a total past 128 bits; and with `piece_range`, for a
/// count of lines past 32 bits, which the limit on pieces rules out.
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
    let mut held: Option<Held> = None;
    let tries = scheme.tries();
    for (attempt, allowed) in tries.iter().enumerate() {
        let mut search = Search::new(request, scheme, declaration, attempt);
        let search_splits = search.where_stuck.is_some();
        // Whether this try is try `earlier` with only a charge for splitting words added.
        let only_adds_splits = |earlier: usize| {
            let earlier = tries.get(earlier).filter(|_| search_splits);
            earlier.is_some_and(|earlier| adds_only_splits(earlier, allowed))
        };
        let repeats = attempt.checked_sub(1).is_some_and(only_adds_splits);
        if repeats && search.lacks_charged_splits {
            continue;
        }
        let best = match search.best_way(attempt, allowed, &mut budget) {
            Ok(best) => best,
            Err(NotFound::FellBack(_)) if held.is_some() => break,
            Err(error) => return Err(error),
        };
        let Some((best, winner)) = best.and_then(|at| Some((at, search.candidates.get(at)?)))
        else {
            continue;
        };
        let made = Held {
            attempt,
            stuck: winner.stuck,
            total: winner.total,
            lines: search.lines(best),
        };
        let stands = |held: &Held| only_adds_splits(held.attempt) && !made.betters(held);
        if held.as_ref().is_none_or(|held| !stands(held)) {
            held = Some(made);
        }
        let has_next = attempt.saturating_add(1) < tries.len();
        if !has_next || !search.may_improve(allowed, best)? {
            break;
        }
    }
    let held = held.ok_or(NotFound::FellBack(FallbackReason::NoLegalAnswer))?;
    Ok(in_real_slots(request, held.lines, &budget)?)
}

impl<'a> Search<'a> {
    /// The search on try number `attempt`, with nothing kept yet.
    fn new(
        request: &'a Request,
        scheme: &'a dyn Scheme,
        declaration: &'a Declaration,
        attempt: usize,
    ) -> Self {
        let new_walk = || Walk::new(request, scheme, declaration, attempt);
        let mut walk = new_walk();
        let mut lacks_charged_splits = false;
        let where_stuck = match scheme.fallback() {
            FallbackRun::FirstFitFromStart => None,
            FallbackRun::FirstFitWhereStuck => {
                lacks_charged_splits = !walk.split_too_wide();
                let mut stuck = new_walk();
                let ordinary = stuck.kinds.clone();
                stuck.kinds.push(BreakKind::LastResort);
                Some(WhereStuck {
                    walk: stuck,
                    ordinary,
                })
            }
        };
        Self {
            request,
            scheme,
            walk,
            where_stuck,
            lacks_charged_splits,
            candidates: Vec::new(),
            open: BTreeMap::new(),
            ends: BTreeMap::new(),
        }
    }

    /// Makes the try, and gives the place of its winner, or none when it did not succeed.
    fn best_way(
        &mut self,
        attempt: usize,
        allowed: &Try,
        budget: &mut Budget,
    ) -> Result<Option<usize>, NotFound> {
        budget.open_try(attempt)?;
        self.visit_all(budget)?;
        if !self.has_succeeded(allowed)? {
            return Ok(None);
        }
        Ok(self.best_end(budget)?)
    }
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
            stuck: 0,
            worst: Score(0),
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
            stuck: candidate.stuck,
            worst: candidate.worst,
            memory: candidate.memory,
        })
    }

    /// Tries every end of the next line, until the walk's last end or the scheme says to stop
    /// considering this start. When none can be set and even the first is too wide, the
    /// search is stuck here, and first fit may set the line.
    fn visit(&mut self, from: &Reached, budget: &mut Budget) -> Result<(), NotFound> {
        let Some(slot) = self.walk.slot(from.lines)? else {
            return Ok(());
        };
        let mut line = self.walk.open(from.start, slot);
        let mut end = self.walk.next_end(&mut line);
        let mut is_stuck = end.measure.natural > line::count(slot.width.width);
        budget.count(end.units)?;
        let mut answer = self.judge(from, (&line, &end), budget)?;
        while !end.is_last && answer != Settable::StopThisStart {
            is_stuck = is_stuck && answer != Settable::Yes;
            end = self.walk.next_end(&mut line);
            budget.count(end.units)?;
            answer = self.judge(from, (&line, &end), budget)?;
        }
        is_stuck = is_stuck && answer != Settable::Yes;
        if is_stuck {
            self.keep_first_fit(from, slot, budget)?;
        }
        Ok(())
    }

    /// Keeps the line first fit sets from a start where the search is stuck, if the scheme's
    /// fallback allows it. A line it can set with nothing to report is left out: the start is
    /// not stuck for want of width, and the scheme refused that line. So is a line first fit
    /// cannot state or score: if no way reaches the end without it, first fit from the
    /// paragraph's start gives the refusal.
    fn keep_first_fit(
        &mut self,
        from: &Reached,
        slot: Slot,
        budget: &mut Budget,
    ) -> Result<(), NotFound> {
        let Some(stuck) = &self.where_stuck else {
            return Ok(());
        };
        let start = Start {
            at: from.start,
            slot,
            memory: from.memory,
        };
        let mut work = Work::new();
        let taken = first_fit::take_line(&stuck.walk, &start, &stuck.ordinary, &mut work);
        budget.count(work.done())?;
        let reported = taken.ok().filter(|(chosen, _)| chosen.finding.is_some());
        let Some((chosen, memory)) = reported else {
            return Ok(());
        };
        let made = Candidate {
            stuck: from.stuck.saturating_add(1),
            worst: from.worst,
            ..candidate_after(from, chosen, memory)?
        };
        self.keep(&made, budget)?;
        Ok(())
    }

    /// Asks whether the line up to one end can be set and, if so, costs it and keeps the
    /// candidate it makes. Gives the scheme's answer; a line past its declared ranges is a no.
    fn judge(
        &mut self,
        from: &Reached,
        (line, end): (&LineWalk, &End),
        budget: &mut Budget,
    ) -> Result<Settable, NotFound> {
        let Some(facts) = self.facts(line, end, from.memory) else {
            return Ok(Settable::No);
        };
        let answer = self.scheme.can_set(&facts);
        if answer == Settable::Yes {
            let (chosen, memory) = self.walk.cost(line, end, facts)?;
            self.keep(&candidate_after(from, chosen, memory)?, budget)?;
        }
        Ok(answer)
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

    /// Keeps a new candidate if none stands at its key, or if it goes before the one there,
    /// which is one comparison however long the routes.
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

    /// Whether `made` goes before the candidate at `place`: with fewer lines set by first fit
    /// where the search was stuck, or with as many and first in the scheme's tie order. Under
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
        made.stuck.cmp(&standing.stuck).then(order) == Ordering::Less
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
            ways.push(way(end, route)?);
        }
        Ok(self.scheme.succeeded(allowed, &ways))
    }

    /// Asks the scheme whether to make the next try too, given the winner of this one.
    fn may_improve(&self, allowed: &Try, best: usize) -> Result<bool, Refusal> {
        let Some(winner) = self.candidates.get(best) else {
            return Ok(false);
        };
        let route = self.breaks_before(winner);
        Ok(self.scheme.may_improve(allowed, &way(winner, &route)?))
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

/// Whether a try differs from the one before it only by a charge for splitting words too wide
/// for only some lines (reading 38).
fn adds_only_splits(before: &Try, allowed: &Try) -> bool {
    let is_alike = before.allows == allowed.allows && before.added == allowed.added;
    is_alike && before.split_charge.is_none() && allowed.split_charge.is_some()
}

/// The candidate one more line makes, as if the search itself had set the line.
fn candidate_after(from: &Reached, line: Chosen, memory: Memory) -> Result<Candidate, Refusal> {
    Ok(Candidate {
        line,
        before: from.place,
        total: add_cost(from.total, line.cost)?,
        lines: from.lines.saturating_add(1),
        stuck: from.stuck,
        worst: from.worst.max(line.score),
        memory,
    })
}

/// A candidate at the paragraph's end, as the scheme is told of it.
fn way<'a>(end: &Candidate, route: &'a [usize]) -> Result<WayOfBreaking<'a>, Refusal> {
    Ok(WayOfBreaking {
        total: end.total,
        lines: line::count_of(end.lines)?,
        route,
        worst: end.worst,
    })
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
