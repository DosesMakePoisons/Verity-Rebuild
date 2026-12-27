//! First fit: take as much as fits on each line, in turn (the brief, section 6; the task
//! list, section 4.4; readings 2, 11, 19 and 24).
//!
//! Each line's ends are walked once, those of the scheme's first try and the last-resort
//! break points. The line takes the last end that fits, else the last last-resort end that
//! fits, else its first end as an overrun, each from the ends already measured. Only the
//! chosen line is asked questions 2 to 5 and 7. A line past the scheme's declared ranges does
//! not fit; the overrun is asked even so, and a refusal the scheme gives is passed on.
//!
//! Used by: `break_paragraph`, for the author's own first fit and as the fallback;
//! `search/whole_paragraph.rs`, for one line where the search is stuck.

use crate::answer::{Finding, LineEnd};
use crate::limits::Work;
use crate::piece::{AfterWidths, BreakKind, Request};
use crate::refusal::Refusal;
use crate::scheme::{Cost, Declaration, EndKind, Memory, Scheme};
use crate::search::line;
use crate::search::walk::{Chosen, End, Slot, Walk, Walked, add_cost};

/// Where a line starts.
///
/// Used by: `take_line`, `search/whole_paragraph.rs`.
pub(crate) struct Start {
    /// Its first piece.
    pub(crate) at: usize,
    /// Its slot.
    pub(crate) slot: Slot,
    /// The memory before it.
    pub(crate) memory: Memory,
}

/// Sets the paragraph's lines by first fit from its start, with the scheme's first try,
/// until the paragraph ends or, with no more room, the slots do. No limit stops it.
///
/// # Errors
///
/// A refusal the scheme gives for a line, passed on; `scheme_range` for a score, cost or
/// charge outside the declared ranges (reading 13), or a total past 128 bits;
/// `length_range`, from Numbers, for an overrun too wide to state, or a line whose glue adds
/// up to more stretch or shrink than a length holds; `piece_range` for counts past 32 bits.
///
/// Used by: `break_paragraph`.
pub(crate) fn run(
    request: &Request,
    scheme: &dyn Scheme,
    declaration: &Declaration,
) -> Result<Walked, Refusal> {
    let mut walk = Walk::new(request, scheme, declaration, 0);
    // The kinds the first try allows; a last-resort end is walked besides.
    let ordinary = walk.kinds.clone();
    walk.kinds.push(BreakKind::LastResort);
    let mut work = Work::new();
    let mut lines: Vec<Chosen> = Vec::new();
    let mut total = Cost(0);
    let mut memory = scheme.first_memory();
    let mut start = 0;
    // Every line ends at a break point after its first box, or at the paragraph's end, so
    // each start is later than the one before and the loop ends.
    let rest = loop {
        let has_room =
            lines.len() < request.widths().len() || request.after() == AfterWidths::LastRepeats;
        let slot = walk.slot(lines.len())?.filter(|_| has_room);
        let Some(slot) = slot else {
            break (start < request.pieces().len()).then_some(start);
        };
        let from = Start {
            at: start,
            slot,
            memory,
        };
        let (chosen, after) = take_line(&walk, &from, &ordinary, &mut work)?;
        total = add_cost(total, chosen.cost)?;
        memory = after;
        lines.push(chosen);
        match chosen.end {
            LineEnd::Break(at) => start = at.saturating_add(1),
            LineEnd::ParagraphEnd => break None,
        }
    };
    Ok(Walked {
        lines,
        total,
        work: work.done(),
        rest,
    })
}

/// Walks the ends of one line, chooses one, and costs it. The walk takes last-resort break
/// points besides the `ordinary` kinds. Gives the line and the memory after it.
///
/// # Errors
///
/// As `run`, for the one line.
///
/// Used by: `run`, `search/whole_paragraph.rs`.
pub(crate) fn take_line(
    walk: &Walk<'_>,
    from: &Start,
    ordinary: &[BreakKind],
    work: &mut Work,
) -> Result<(Chosen, Memory), Refusal> {
    let width = line::count(from.slot.width.width);
    let mut line = walk.open(from.at, from.slot);
    let first = walk.next_end(&mut line);
    let mut end = first;
    let mut fitting: Option<End> = None;
    let mut last_resort: Option<End> = None;
    loop {
        work.count(end.units);
        let fits = end.is_within && end.measure.natural <= width;
        let is_ordinary = match end.kind {
            EndKind::At(kind) => ordinary.contains(&kind),
            EndKind::ParagraphEnd => true,
        };
        if fits && is_ordinary {
            fitting = Some(end);
        } else if fits {
            last_resort = Some(end);
        }
        if end.is_last {
            break;
        }
        end = walk.next_end(&mut line);
    }
    let (taken, finding) = match (fitting, last_resort) {
        (Some(end), _) => (end, None),
        (None, Some(end)) => (end, Some(Finding::LastResortBreak)),
        // A line past the declared ranges can be too loose, which is not an overrun (brief,
        // section 3).
        (None, None) if first.measure.natural <= width => (first, None),
        (None, None) => {
            let excess = line::length_of(first.measure.natural.saturating_sub(width))?;
            (first, Some(Finding::Overrun { excess }))
        }
    };
    let facts = walk.facts(&line, &taken, from.memory)?;
    let (chosen, after) = walk.cost(&line, &taken, facts)?;
    Ok((Chosen { finding, ..chosen }, after))
}
