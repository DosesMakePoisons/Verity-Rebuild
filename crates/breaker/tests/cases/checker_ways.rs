//! The checker's choice of a set of breaks (roster W1; brief section 10): it lists every set
//! Exact's search may take for a small paragraph, reckons each whole set afresh with
//! `checker.rs`, and picks one. It calls nothing of the breaker, keeps no candidates and never
//! compares two sets before both have reached the paragraph's end. It drops a set only at a line
//! that no rule allows, since such a set is not one.
//!
//! **Which lines a set may take from a start,** worked anew for each start and slot:
//!
//! 1. The ends open to a try are the spaces and typed hyphens (ruling A1), the paragraph's end,
//!    and the last-resort break points `checker_splits.rs` opens to a line from there: for
//!    nothing inside a stretch too wide for every slot (reading 37), and on the third try for a
//!    charge inside one too wide for only some, the line's own or the next among them (reading
//!    38). A line must hold a box (addendum 3).
//! 2. A set may take any open end at which the try can set the line.
//! 3. If there is none, and the line to every open end is wider by its natural width than its
//!    slot, the start is stuck (reading 34). A set then takes one line: to the last last-resort
//!    break point, open or not, at which the line fits; else to the first end of all, last-resort
//!    break points included, as an overrun.
//! 4. If there is none and the line to some open end fits by its natural width, that end was
//!    refused for another reason, such as a loosest strain, and no set goes on from there
//!    (readings 34 and 36).
//!
//! **Which set wins:** the fewest lines kept by step 3, then the Exact tie order (reading 35).
//!
//! **Which try stands:** a try after the first is asked for only when an extra give is set and
//! the try before has no set or its winner has a ruined line. The second adds the give (readings
//! 31 and 32). The third adds it too and charges for a split; it is not made when no stretch is
//! too wide for some slots and not for all (reading 38). The last try with a set stands, but the
//! third only where it betters the second's set: fewer lines kept by step 3, or as many and a
//! lower total.
//!
//! Three points the lead settled in addendum 4. A ruined line is one that scores the worst the
//! settings allow **or more**: a tight line can score more than a loosest strain below 1 allows.
//! An overrun that ends at a last-resort point is reported as an overrun alone. And a line kept
//! by step 3 on a later try is costed with the added give, as every line of that try is.
//!
//! Used by: `seen.rs`, `search_scan.rs`, `split_scan.rs`, `checker_cases.rs`.

use verity_breaker::exact::ExactFields;
use verity_breaker::piece::{BreakKind, Piece, RequestParts};

use super::checker::{
    CheckerEnd, CheckerFinding, CheckerRefusal, CheckerSet, Taken, Trial, break_point_at, judge,
    reckon_set, refuse_uncovered, set_of_no_lines, units, worst_allowed,
};
use super::checker_splits::{
    Opening, Stretch, break_points_of_the_try, index_of, line_between, opening_of, stretch_around,
    stretches_of,
};
use super::checker_sums::{holds_box, sums_of};

/// The most break points of the try a paragraph may hold.
const MOST_BREAK_POINTS: usize = 16;

/// The most sets listed on one try: every set of 16 break points.
const MOST_SETS: usize = 65_536;

/// A try with the stretches its ends cut the paragraph into.
struct Opened<'a> {
    trial: Trial<'a>,
    stretches: Vec<Stretch>,
}

/// The set a try gives, and the lines it was reckoned from.
struct Won {
    set: CheckerSet,
    taken: Vec<Taken>,
}

/// What the tries give a paragraph.
///
/// Used by: `cheapest_set`; `split_scan.rs`.
pub(crate) struct Tried {
    /// The set that stands, if any try has one.
    pub(crate) set: Option<CheckerSet>,
    pub(crate) third: ThirdTry,
}

/// What became of the third try (reading 38).
///
/// Used by: `Tried`; `split_scan.rs`.
pub(crate) enum ThirdTry {
    /// It was not asked for.
    NotAsked,
    /// It was asked for and not made, since no stretch is too wide for only some slots.
    Skipped,
    /// It was made, and has no set.
    NoSet,
    /// It was made, and its set is no better than the second's, which stands.
    NoGain,
    /// It was made, and its set stands.
    Stands {
        /// The set the second try gave, if it had one.
        second: Option<CheckerSet>,
        /// The lines that pay for a split, in order.
        paid: Vec<PaidSplit>,
    },
}

/// A line that pays to split a word too wide for only some slots.
///
/// Used by: `ThirdTry`; `split_scan.rs`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct PaidSplit {
    /// The line's slot, counted from nought.
    pub(crate) slot: usize,
    /// Whether the word is too wide for that slot.
    pub(crate) in_its_own: bool,
    /// Whether it is too wide for the slot after.
    pub(crate) in_the_next: bool,
}

/// One end a line may be measured to, from one start in one slot.
struct Measured {
    end: CheckerEnd,
    natural: i128,
    /// The width of its slot.
    room: i128,
    /// Whether the end is open to the try.
    is_open: bool,
    /// Whether it is a last-resort break point.
    is_last_resort: bool,
    /// What a line pays to end there.
    paid: i128,
    standing: Standing,
}

/// How a line stands with the try.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Standing {
    /// Its numbers are past Exact's ranges (reading 11).
    PastRange,
    Unset,
    Settable,
}

/// Finds the set of breaks Exact's search must give, by listing every set.
///
/// It refuses, in this order: `OutsideItsReading` for an input outside its reading; `NoWidths`;
/// `TooManyBreakPoints`; and `NoLegalSet`, when no try has a way to the paragraph's end. With
/// `NoMoreRoom` and no widths it gives the set of no lines.
///
/// Used by: `seen.rs`, `search_scan.rs`, `checker_cases.rs`.
pub(crate) fn cheapest_set(
    parts: &RequestParts,
    fields: &ExactFields,
) -> Result<CheckerSet, CheckerRefusal> {
    let tried = tries_of(parts, fields)?;
    tried.set.ok_or(CheckerRefusal::NoLegalSet)
}

/// The tries of a paragraph, each made only when the one before asks for it. It refuses as
/// `cheapest_set` does, but for `NoLegalSet`: there it gives no set.
///
/// Used by: `cheapest_set`; `split_scan.rs`.
pub(crate) fn tries_of(
    parts: &RequestParts,
    fields: &ExactFields,
) -> Result<Tried, CheckerRefusal> {
    refuse_uncovered(parts, fields)?;
    let not_asked = |set| Tried {
        set,
        third: ThirdTry::NotAsked,
    };
    if parts.widths.is_empty() {
        return Ok(not_asked(Some(set_of_no_lines())));
    }
    let worst = worst_allowed(fields).ok_or(CheckerRefusal::OutsideItsReading)?;
    let asks_for_more = |won: &Option<Won>| won.as_ref().is_none_or(|won| won.set.worst >= worst);
    let set_of = |won: Option<Won>| won.map(|won| won.set);
    let first_try = Trial {
        parts,
        fields,
        added: 0,
        split_charge: None,
    };
    let first = won_on(&open(first_try)?)?;
    if units(fields.extra_give) == 0 || !asks_for_more(&first) {
        return Ok(not_asked(set_of(first)));
    }
    let second_try = Trial {
        added: units(fields.extra_give),
        ..first_try
    };
    let mut opened = open(second_try)?;
    let second = won_on(&opened)?;
    if !asks_for_more(&second) {
        return Ok(not_asked(set_of(second)));
    }
    let second = set_of(second);
    if !opened
        .stretches
        .iter()
        .any(Stretch::is_too_wide_for_some_only)
    {
        return Ok(Tried {
            set: second.or(set_of(first)),
            third: ThirdTry::Skipped,
        });
    }
    let charge = split_charge(fields, worst).ok_or(CheckerRefusal::OutsideItsReading)?;
    opened.trial.split_charge = Some(charge);
    Ok(match won_on(&opened)? {
        Some(third) if !betters(&third.set, second.as_ref()) => Tried {
            set: second,
            third: ThirdTry::NoGain,
        },
        Some(third) => Tried {
            third: ThirdTry::Stands {
                second,
                paid: paid_splits(&opened, &third.taken),
            },
            set: Some(third.set),
        },
        None => Tried {
            set: second.or(set_of(first)),
            third: ThirdTry::NoSet,
        },
    })
}

/// Whether the third try's set is better than the second's, if that has one: fewer lines kept
/// where a start is stuck, or as many and a lower total (reading 38).
fn betters(third: &CheckerSet, second: Option<&CheckerSet>) -> bool {
    second.is_none_or(|second| {
        let (kept, held) = (lines_kept(third), lines_kept(second));
        kept < held || kept == held && third.total < second.total
    })
}

/// What Exact's third try charges for a split: half of what a ruined line costs before its
/// charges, rounded down, `worst` being the worst score the settings allow.
fn split_charge(fields: &ExactFields, worst: i128) -> Option<i128> {
    let scored = i128::from(fields.line_charge)
        .checked_mul(100)?
        .checked_add(worst)?;
    scored.checked_mul(scored)?.checked_div(2)
}

/// The lines of a set that pay for a split.
fn paid_splits(opened: &Opened<'_>, taken: &[Taken]) -> Vec<PaidSplit> {
    let mut paid = Vec::new();
    for (slot, line) in taken.iter().enumerate() {
        let CheckerEnd::Break(index) = line.end else {
            continue;
        };
        if let Some(stretch) = stretch_around(&opened.stretches, index)
            && line.paid > 0
        {
            paid.push(PaidSplit {
                slot,
                in_its_own: stretch.is_too_wide_for(slot),
                in_the_next: stretch.is_too_wide_for(slot.saturating_add(1)),
            });
        }
    }
    paid
}

/// A try with its stretches, unless the paragraph holds too many break points to list its sets.
fn open(trial: Trial<'_>) -> Result<Opened<'_>, CheckerRefusal> {
    if break_points_of_the_try(&trial.parts.pieces).len() > MOST_BREAK_POINTS {
        return Err(CheckerRefusal::TooManyBreakPoints);
    }
    let stretches = stretches_of(&trial).ok_or(CheckerRefusal::OutsideItsReading)?;
    Ok(Opened { trial, stretches })
}

/// The set that wins on a try, if the try has any.
fn won_on(opened: &Opened<'_>) -> Result<Option<Won>, CheckerRefusal> {
    let pieces = &opened.trial.parts.pieces;
    let mut winner: Option<Won> = None;
    for taken in every_set(opened)? {
        let set = reckon_set(&opened.trial, &taken).ok_or(CheckerRefusal::OutsideItsReading)?;
        let is_first = winner
            .as_ref()
            .is_none_or(|held| goes_first(pieces, &set, &held.set));
        if is_first {
            winner = Some(Won { set, taken });
        }
    }
    Ok(winner)
}

/// Whether the break point at `index` is a last-resort break.
fn is_last_resort(pieces: &[Piece], index: usize) -> bool {
    break_point_at(pieces, index).is_some_and(|break_point| match break_point.kind {
        BreakKind::LastResort => true,
        BreakKind::Space | BreakKind::TypedHyphen | BreakKind::AddedHyphen => false,
    })
}

/// Every set the try may take, each as its lines. A set is grown a line at a time from the
/// paragraph's start, and every line its last start may take makes one more set.
fn every_set(opened: &Opened<'_>) -> Result<Vec<Vec<Taken>>, CheckerRefusal> {
    let mut sets = Vec::new();
    let mut growing: Vec<Vec<Taken>> = vec![Vec::new()];
    while let Some(so_far) = growing.pop() {
        let first = match so_far.last().map(|line| line.end) {
            None => 0,
            Some(CheckerEnd::Break(index)) => index.saturating_add(1),
            Some(CheckerEnd::ParagraphEnd) => {
                sets.push(so_far);
                continue;
            }
        };
        if sets.len() > MOST_SETS {
            return Err(CheckerRefusal::TooManyBreakPoints);
        }
        let lines = lines_from(opened, first, so_far.len());
        for line in lines.ok_or(CheckerRefusal::OutsideItsReading)? {
            let mut longer = so_far.clone();
            longer.push(line);
            growing.push(longer);
        }
    }
    Ok(sets)
}

/// The lines a set may take from the piece `first`, in the slot counted from nought: steps 2 to 4
/// of the opening comment.
fn lines_from(opened: &Opened<'_>, first: usize, slot: usize) -> Option<Vec<Taken>> {
    let ends = measured_from(opened, first, slot)?;
    let open = || ends.iter().filter(|end| end.is_open);
    let settable: Vec<Taken> = open()
        .filter(|end| end.standing == Standing::Settable)
        .map(|end| Taken {
            end: end.end,
            finding: end
                .is_last_resort
                .then_some(CheckerFinding::LastResortBreak),
            is_kept: false,
            paid: end.paid,
        })
        .collect();
    if !settable.is_empty() || open().any(|end| end.natural <= end.room) {
        return Some(settable);
    }
    let fits = |end: &&Measured| {
        end.is_last_resort && end.standing != Standing::PastRange && end.natural <= end.room
    };
    let kept = match (ends.iter().rfind(fits), ends.first()) {
        (Some(end), _) => (end.end, CheckerFinding::LastResortBreak),
        (None, Some(end)) => {
            let excess = end.natural.checked_sub(end.room)?;
            (end.end, CheckerFinding::Overrun(excess))
        }
        (None, None) => return Some(Vec::new()),
    };
    Some(vec![Taken {
        end: kept.0,
        finding: Some(kept.1),
        is_kept: true,
        paid: 0,
    }])
}

/// Whether the first try reaches a start whose first open end is too wide and which is still not
/// stuck, since a later open end fits and is refused for another reason (reading 34). It is asked
/// only of a paragraph `cheapest_set` has read.
///
/// Used by: `search_scan.rs`.
pub(crate) fn meets_a_refused_fit(parts: &RequestParts, fields: &ExactFields) -> Option<bool> {
    let trial = Trial {
        parts,
        fields,
        added: 0,
        split_charge: None,
    };
    let opened = Opened {
        trial,
        stretches: stretches_of(&trial)?,
    };
    let mut starts = vec![(0_usize, 0_usize)];
    while let Some((first, slot)) = starts.pop() {
        let lines = lines_from(&opened, first, slot)?;
        let ends = measured_from(&opened, first, slot)?;
        let first_open = ends.iter().find(|end| end.is_open);
        if lines.is_empty() && first_open.is_some_and(|end| end.natural > end.room) {
            return Some(true);
        }
        starts.extend(lines.iter().filter_map(|line| match line.end {
            CheckerEnd::Break(index) => Some((index.saturating_add(1), slot.saturating_add(1))),
            CheckerEnd::ParagraphEnd => None,
        }));
    }
    Some(false)
}

/// Every end after the first box from the piece `first`, in order, measured in the slot: the ends
/// open to the try, and every last-resort break point.
fn measured_from(opened: &Opened<'_>, first: usize, slot: usize) -> Option<Vec<Measured>> {
    let trial = &opened.trial;
    let pieces = &trial.parts.pieces;
    let of_the_try = break_points_of_the_try(pieces);
    let breaks = first..pieces.len();
    let breaks = breaks.filter(|index| break_point_at(pieces, *index).is_some());
    let ends = breaks.map(CheckerEnd::Break);
    let mut measured = Vec::new();
    for end in ends.chain([CheckerEnd::ParagraphEnd]) {
        let index = index_of(pieces, end);
        let is_last_resort = is_last_resort(pieces, index);
        let is_of_the_try = index == pieces.len() || of_the_try.contains(&index);
        let opening = opening_of(&opened.stretches, (index, slot), trial.split_charge);
        let is_open = is_of_the_try || (is_last_resort && opening != Opening::Closed);
        let line = line_between(trial, (first, end), slot)?;
        let holds_what_a_line_needs = pieces.is_empty() || holds_box(line.pieces);
        if !holds_what_a_line_needs || !(is_open || is_last_resort) {
            continue;
        }
        let sums = sums_of(&line, units(trial.parts.tab_every))?;
        let judged = judge(&line, &sums, trial.fields);
        measured.push(Measured {
            end,
            natural: sums.natural,
            room: units(line.width.width),
            is_open,
            is_last_resort,
            paid: match opening {
                Opening::Paid(charge) if is_last_resort => charge,
                Opening::Paid(_) | Opening::Free | Opening::Closed => 0,
            },
            standing: match judged {
                None => Standing::PastRange,
                Some(judged) if judged.settable => Standing::Settable,
                Some(_) => Standing::Unset,
            },
        });
    }
    Some(measured)
}

/// Whether the set `set` goes before the set `held`: the one with fewer lines kept where a start
/// is stuck (reading 35), then the Exact tie order (decision 29). There the lower total comes
/// first; then the set of fewer lines; then the two are told apart at the first line end where
/// they differ, by `breaks_first`.
fn goes_first(pieces: &[Piece], set: &CheckerSet, held: &CheckerSet) -> bool {
    let (kept, held_kept) = (lines_kept(set), lines_kept(held));
    if kept != held_kept {
        return kept < held_kept;
    }
    if set.total != held.total {
        return set.total < held.total;
    }
    if set.lines.len() != held.lines.len() {
        return set.lines.len() < held.lines.len();
    }
    let mut ends = set.lines.iter().zip(&held.lines);
    let differing = ends.find(|(line, held_line)| line.end != held_line.end);
    match differing {
        Some((line, held_line)) => breaks_first(pieces, line.end, held_line.end),
        None => false,
    }
}

/// How many lines of a set are kept where a start is stuck.
fn lines_kept(set: &CheckerSet) -> usize {
    set.lines.iter().filter(|line| line.is_kept).count()
}

/// Whether the line end `end` comes before the different line end `held` in the tie order.
///
/// The break later in the text comes first. Break points at one position are told apart by
/// kind: a space, a typed hyphen, an added hyphen, a last-resort break. Two of one kind at
/// one position are settled by the later in the pieces (reading 15).
fn breaks_first(pieces: &[Piece], end: CheckerEnd, held: CheckerEnd) -> bool {
    let (CheckerEnd::Break(index), CheckerEnd::Break(held_index)) = (end, held) else {
        // Sets of one count of lines never pair a break with the paragraph's end.
        return false;
    };
    let (position, held_position) = (position_of(pieces, index), position_of(pieces, held_index));
    if position != held_position {
        return position > held_position;
    }
    let kind = break_point_at(pieces, index).map(|break_point| kinds_before(break_point.kind));
    let held_kind =
        break_point_at(pieces, held_index).map(|break_point| kinds_before(break_point.kind));
    if kind != held_kind {
        return kind < held_kind;
    }
    index > held_index
}

/// How many kinds come before this one in the tie order's last step: a space, a typed hyphen,
/// an added hyphen, a last-resort break.
fn kinds_before(kind: BreakKind) -> u8 {
    match kind {
        BreakKind::Space => 0,
        BreakKind::TypedHyphen => 1,
        BreakKind::AddedHyphen => 2,
        BreakKind::LastResort => 3,
    }
}

/// A break point's position in the text: the count of pieces before it that are not break
/// points, so break points with only break points between them share one position (reading
/// 15).
fn position_of(pieces: &[Piece], index: usize) -> usize {
    pieces
        .iter()
        .take(index)
        .filter(|piece| match piece {
            Piece::BreakPoint(_) => false,
            Piece::Box { .. } | Piece::Glue(_) | Piece::Tab => true,
        })
        .count()
}
