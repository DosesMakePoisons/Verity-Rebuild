//! The checker for the breaker's two builds (roster W1; brief section 10, "small cases worked
//! out in full").
//!
//! For a small paragraph it lists every set of breaks, costs each whole set by its own reading
//! of the Exact scheme, and picks the cheapest by the Exact tie order. It is test code of the
//! breaker's one test program. It shares nothing with the builds but the brief: it calls no
//! function of `verity_breaker` and reads only the plain data of `RequestParts` and
//! `ExactFields`. From Numbers it takes `line::badness`. Nothing is kept from one set to the
//! next: every line of every set is added up afresh from its own pieces.
//!
//! Its reading of Exact, rule by rule, with every worked example, is in
//! `docs/proofs/BREAKER_CHECKER_NOTES.md`. A "reading" cited below is one of the numbered
//! readings of the order `docs/handoffs/BREAKER_CHECKER.md`, or of its addenda 1 to 3
//! (`docs/handoffs/BREAKER_ADDENDUM_3.md` holds readings 25 to 29). A "ruling" A1 to A5 is in
//! section 2 of `docs/plans/BREAKER_MILESTONE_1_TASKS_2026-12-20.md`. A "decision" is the
//! brief's.
//!
//! Used by: `checker_cases.rs`, and the breaker's cases that hold a build to it.

use std::cmp::Ordering;

use verity_breaker::exact::{ExactFields, LastLine};
use verity_breaker::piece::{AfterWidths, BreakKind, BreakPoint, Glue, Piece, RequestParts, Width};
use verity_numbers::length::Length;
use verity_numbers::line;
use verity_numbers::ratio::Ratio;

/// Where a line ends: at a break point, named by its index in the pieces, or at the
/// paragraph's end.
///
/// Used by: `CheckerLine`; the cases.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CheckerEnd {
    Break(usize),
    ParagraphEnd,
}

/// One line of a set, as the checker reckons it.
///
/// Used by: `CheckerSet`; the cases.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct CheckerLine {
    /// The break point the line ends at, by its index in the pieces.
    pub(crate) end: CheckerEnd,
    /// All the line adds to the total, in ten-thousandths.
    pub(crate) cost: i128,
    /// Whether Exact's one try could set this line, by its shortfall and its give alone. The
    /// kind of break point it ends at is not looked at.
    pub(crate) settable: bool,
}

/// One set of breaks with its lines in order, and their total in ten-thousandths.
///
/// Used by: `cost_of_set`, `cheapest_set`; the cases.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CheckerSet {
    pub(crate) lines: Vec<CheckerLine>,
    pub(crate) total: i128,
}

/// Why the checker gives no set.
///
/// Used by: `cost_of_set`, `cheapest_set`; the cases.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CheckerRefusal {
    /// `cheapest_set` only: more than 16 break points the try allows.
    TooManyBreakPoints,
    /// `ends` names a piece that is no break point, or is out of order.
    NotASet,
    /// `cheapest_set` only: no set has every line settable.
    NoLegalSet,
    /// No widths, and the last width is to repeat.
    NoWidths,
    /// A number or a piece its reading of Exact does not cover.
    OutsideItsReading,
}

/// Costs the one set of breaks whose lines end at the break points `ends`.
///
/// `ends` names each break point by its index in the pieces, in order; the last line ends at
/// the paragraph's end. An end may be a break point of any kind. Each line is marked with
/// whether Exact's one try could set it. With `NoMoreRoom` every line is given, as if the last
/// width repeated; with `NoMoreRoom` and no widths, no line is set, and the set of no lines is
/// given (decision 61).
///
/// It refuses, in this order: `OutsideItsReading` for an input outside its reading;
/// `NoWidths`; `NotASet`, also for a set with a line that holds no box (addendum 3); and
/// `OutsideItsReading` for a line whose shortfall or give passes 2^37 units in size.
///
/// Used by: `checker_cases.rs`; the breaker's cases.
pub(crate) fn cost_of_set(
    parts: &RequestParts,
    fields: &ExactFields,
    ends: &[usize],
) -> Result<CheckerSet, CheckerRefusal> {
    refuse_uncovered(parts, fields)?;
    if !is_set(&parts.pieces, ends) {
        return Err(CheckerRefusal::NotASet);
    }
    if parts.widths.is_empty() {
        return Ok(set_of_no_lines());
    }
    reckon_set(parts, fields, ends).ok_or(CheckerRefusal::OutsideItsReading)
}

/// Finds the cheapest set of breaks by trying every set.
///
/// It tries every set of the `Space` and `TypedHyphen` break points (ruling A1: Exact's one
/// try). A choice of break points that leaves a line with no box is not a set (addendum 3).
/// A set is legal when every line of it is settable and no line's shortfall or give passes
/// 2^37 units in size. Among the legal sets it gives the first by the Exact tie order
/// (decision 29, reading 15). With `NoMoreRoom` and no widths it gives the set of no lines.
///
/// It refuses, in this order: `OutsideItsReading` for an input outside its reading;
/// `NoWidths`; `TooManyBreakPoints`; and `NoLegalSet`.
///
/// Used by: `checker_cases.rs`; the breaker's cases.
pub(crate) fn cheapest_set(
    parts: &RequestParts,
    fields: &ExactFields,
) -> Result<CheckerSet, CheckerRefusal> {
    refuse_uncovered(parts, fields)?;
    if parts.widths.is_empty() {
        return Ok(set_of_no_lines());
    }
    let allowed = break_points_of_the_try(&parts.pieces);
    if allowed.len() > MOST_BREAK_POINTS {
        return Err(CheckerRefusal::TooManyBreakPoints);
    }
    let mut cheapest: Option<CheckerSet> = None;
    for ends in every_set(&allowed) {
        let reckoned = if is_set(&parts.pieces, &ends) {
            reckon_set(parts, fields, &ends)
        } else {
            None
        };
        let Some(set) = reckoned else {
            continue;
        };
        let is_legal = set.lines.iter().all(|line| line.settable);
        let is_first = match &cheapest {
            Some(kept) => comes_first(&parts.pieces, &set, kept),
            None => true,
        };
        if is_legal && is_first {
            cheapest = Some(set);
        }
    }
    cheapest.ok_or(CheckerRefusal::NoLegalSet)
}

/// The largest width, stretch, shrink, shortfall or give Exact takes: 2^37 units (ruling A2;
/// brief section 4).
const MOST_UNITS: i128 = 137_438_953_472;

/// The ceiling of a badness, 10,000.00, as a count of hundredths.
const CEILING: i128 = 1_000_000;

/// The most break points `cheapest_set` tries every set of.
const MOST_BREAK_POINTS: usize = 16;

/// A line's class, in the order the charge for uneven neighbours counts classes apart.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Class {
    Tight,
    Normal,
    Loose,
    VeryLoose,
}

/// One line of a set, before it is judged.
struct Line<'a> {
    /// The pieces from the line's start to its end, the break point at its end left out.
    pieces: &'a [Piece],
    /// The break point the line ends at; none at the paragraph's end.
    end: Option<&'a BreakPoint>,
    /// Whether the line starts after a taken break, and not at the paragraph's beginning.
    follows_break: bool,
    /// The class of the line before; none before line one (decision 57).
    class_before: Option<Class>,
    /// The width the line must fill, with its standing give.
    width: &'a Width,
}

/// What a line holds, added up in units.
struct Sums {
    natural: i128,
    stretch: i128,
    shrink: i128,
    /// Whether the line holds any glue piece that takes room (readings 6, 7, 9 and 12).
    has_glue: bool,
}

/// A line judged: its score in hundredths, its class, and whether the one try could set it.
struct JudgedLine {
    score: i128,
    class: Class,
    settable: bool,
}

/// A length as a count of units, wide enough to add up.
fn units(length: Length) -> i128 {
    i128::from(length.count())
}

/// Whether a length is within nought to 2^37 units (ruling A2).
fn is_in_range(length: Length) -> bool {
    (0..=MOST_UNITS).contains(&units(length))
}

/// Whether a glue's numbers are in range and its stretch of each infinite order is nought.
fn is_covered_glue(glue: &Glue) -> bool {
    let stretch = &glue.stretch;
    let infinite_orders_are_nought =
        units(stretch.fil) == 0 && units(stretch.fill) == 0 && units(stretch.filll) == 0;
    infinite_orders_are_nought
        && is_in_range(glue.natural)
        && is_in_range(stretch.finite)
        && is_in_range(glue.shrink)
}

/// Whether a piece is one the checker's reading covers: every width in range, a break point's
/// charge within nought to 1,000,000 (ruling A2, Exact's range), and no letter give.
fn is_covered_piece(piece: &Piece) -> bool {
    match piece {
        Piece::Box { width, letters } => {
            is_in_range(*width) && units(letters.widen) == 0 && units(letters.narrow) == 0
        }
        Piece::Glue(glue) => is_covered_glue(glue),
        Piece::BreakPoint(break_point) => {
            (0..=1_000_000).contains(&break_point.charge.0) && is_in_range(break_point.adds)
        }
        Piece::Tab => true,
    }
}

/// Whether every field of Exact's settings is in its range (ruling A3). A loosest strain is
/// above nought, with a top and a bottom of at most 2^37 (reading 29).
fn has_covered_fields(fields: &ExactFields) -> bool {
    let is_loosest_covered = match fields.loosest {
        Some(strain) => {
            (1..=MOST_UNITS).contains(&i128::from(strain.top()))
                && i128::from(strain.bottom()) <= MOST_UNITS
        }
        None => true,
    };
    is_loosest_covered
        && (0..=1_000).contains(&fields.line_charge)
        && (0..=1_000_000).contains(&fields.uneven_neighbours)
        && (0..=10_000_000).contains(&fields.lone_last_word)
}

/// Refuses a request or settings outside the checker's reading, then a list of no widths whose
/// last width is to repeat. No widths with no more room is not refused: it sets no line.
fn refuse_uncovered(parts: &RequestParts, fields: &ExactFields) -> Result<(), CheckerRefusal> {
    let is_one_unit = parts.step.top() == 1 && parts.step.bottom() == 1;
    let is_covered = is_one_unit
        && has_covered_fields(fields)
        && is_in_range(parts.tab_every)
        && parts.pieces.iter().all(is_covered_piece)
        && parts
            .widths
            .iter()
            .all(|width| is_in_range(width.width) && is_covered_glue(&width.standing_give));
    match (is_covered, parts.widths.is_empty(), &parts.after) {
        (true, false, AfterWidths::LastRepeats | AfterWidths::NoMoreRoom)
        | (true, true, AfterWidths::NoMoreRoom) => Ok(()),
        (true, true, AfterWidths::LastRepeats) => Err(CheckerRefusal::NoWidths),
        (false, _, _) => Err(CheckerRefusal::OutsideItsReading),
    }
}

/// The set of no lines: what no widths and no more room give (decision 61).
fn set_of_no_lines() -> CheckerSet {
    CheckerSet {
        lines: Vec::new(),
        total: 0,
    }
}

/// Whether `ends` is a set of breaks: each names a break point, each is later in the pieces
/// than the one before, and every line holds a box. The one line of a paragraph of no pieces
/// needs no box (ruling A5; addendum 3).
fn is_set(pieces: &[Piece], ends: &[usize]) -> bool {
    let names_break_points = ends
        .iter()
        .all(|index| break_point_at(pieces, *index).is_some());
    let is_in_order = ends
        .iter()
        .zip(ends.iter().skip(1))
        .all(|(end, next)| end < next);
    let every_line_holds_a_box = match lines_of(pieces, ends) {
        Some(lines) => pieces.is_empty() || lines.into_iter().all(holds_box),
        None => false,
    };
    names_break_points && is_in_order && every_line_holds_a_box
}

/// The pieces of each line of the set `ends`, in order: line one from the first piece to the
/// first end, each later line from the piece after an end to the next end, the last line to
/// the last piece. Nothing when an end is out of order or past the pieces.
fn lines_of<'a>(pieces: &'a [Piece], ends: &[usize]) -> Option<Vec<&'a [Piece]>> {
    let mut lines = Vec::new();
    let mut first_piece = 0_usize;
    for after_last_piece in ends.iter().copied().chain([pieces.len()]) {
        lines.push(pieces.get(first_piece..after_last_piece)?);
        first_piece = after_last_piece.checked_add(1)?;
    }
    Some(lines)
}

/// Whether a box stands among `pieces`.
fn holds_box(pieces: &[Piece]) -> bool {
    pieces.iter().any(|piece| match piece {
        Piece::Box { .. } => true,
        Piece::Glue(_) | Piece::BreakPoint(_) | Piece::Tab => false,
    })
}

/// The break point at `index` in the pieces, if that piece is one.
fn break_point_at(pieces: &[Piece], index: usize) -> Option<&BreakPoint> {
    match pieces.get(index)? {
        Piece::BreakPoint(break_point) => Some(break_point),
        Piece::Box { .. } | Piece::Glue(_) | Piece::Tab => None,
    }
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

/// The indexes of the break points Exact's one try allows: spaces and typed hyphens (ruling
/// A1). Added hyphens and last-resort breaks are left out.
fn break_points_of_the_try(pieces: &[Piece]) -> Vec<usize> {
    let mut allowed = Vec::new();
    for (index, piece) in pieces.iter().enumerate() {
        let is_allowed = match piece {
            Piece::BreakPoint(break_point) => match break_point.kind {
                BreakKind::Space | BreakKind::TypedHyphen => true,
                BreakKind::AddedHyphen | BreakKind::LastResort => false,
            },
            Piece::Box { .. } | Piece::Glue(_) | Piece::Tab => false,
        };
        if is_allowed {
            allowed.push(index);
        }
    }
    allowed
}

/// Every choice of the break points `allowed`. Each break point in turn is left out or taken,
/// so `n` break points give 2^n choices, each in the order of the pieces. `cheapest_set` drops
/// a choice that is not a set.
fn every_set(allowed: &[usize]) -> Vec<Vec<usize>> {
    let mut sets = vec![Vec::new()];
    for index in allowed {
        let mut taking_it = sets.clone();
        for ends in &mut taking_it {
            ends.push(*index);
        }
        sets.append(&mut taking_it);
    }
    sets
}

/// The lines of the set `ends` and their total. Nothing when a line's shortfall or give passes
/// 2^37 units in size. A sum that does not fit 128 bits gives nothing too; no input within
/// the ranges makes one.
fn reckon_set(parts: &RequestParts, fields: &ExactFields, ends: &[usize]) -> Option<CheckerSet> {
    let mut lines = Vec::new();
    let mut total = 0_i128;
    let mut class_before = None;
    let line_ends = ends.iter().map(|index| CheckerEnd::Break(*index));
    let line_ends = line_ends.chain([CheckerEnd::ParagraphEnd]);
    let lines_cut = lines_of(&parts.pieces, ends)?;
    for (number, (pieces, end)) in lines_cut.into_iter().zip(line_ends).enumerate() {
        let end_break = match end {
            CheckerEnd::Break(index) => break_point_at(&parts.pieces, index),
            CheckerEnd::ParagraphEnd => None,
        };
        let line = Line {
            pieces,
            end: end_break,
            follows_break: number > 0,
            class_before,
            // The slot's own width, or the last width once the list runs out.
            width: parts.widths.get(number).or(parts.widths.last())?,
        };
        let (cost, judged) = reckon_line(&line, units(parts.tab_every), fields)?;
        total = total.checked_add(cost)?;
        lines.push(CheckerLine {
            end,
            cost,
            settable: judged.settable,
        });
        class_before = Some(judged.class);
    }
    Some(CheckerSet { lines, total })
}

/// One line's cost in ten-thousandths, and the line judged.
///
/// The cost is the square of 100 times the line charge plus the score in hundredths. Then
/// each charge is added once, as 10,000 times itself: the break point's own; the charge for
/// uneven neighbours, when the line's class and the class before are more than one class
/// apart; and the charge for a lone last word, when the paragraph's last line holds no glue
/// that takes room (reading 7).
fn reckon_line(line: &Line, tab_every: i128, fields: &ExactFields) -> Option<(i128, JudgedLine)> {
    let sums = sums_of(line, tab_every)?;
    let judged = judge(line, &sums, fields)?;
    let own_charge = match line.end {
        Some(break_point) => break_point.charge.0,
        None => 0,
    };
    let uneven_neighbours = match line.class_before {
        Some(before) if classes_apart(before, judged.class) > 1 => fields.uneven_neighbours,
        Some(_) | None => 0,
    };
    let lone_last_word = if line.end.is_none() && !sums.has_glue {
        fields.lone_last_word
    } else {
        0
    };
    let charges = i128::from(own_charge)
        .checked_add(i128::from(uneven_neighbours))?
        .checked_add(i128::from(lone_last_word))?;
    let scored = i128::from(fields.line_charge)
        .checked_mul(100)?
        .checked_add(judged.score)?;
    let cost = scored
        .checked_mul(scored)?
        .checked_add(charges.checked_mul(10_000)?)?;
    Some((cost, judged))
}

/// How many classes apart two classes are, in the order tight, normal, loose, very loose.
fn classes_apart(first: Class, second: Class) -> u8 {
    classes_above_tight(first).abs_diff(classes_above_tight(second))
}

/// How many classes a class is above tight.
fn classes_above_tight(class: Class) -> u8 {
    match class {
        Class::Tight => 0,
        Class::Normal => 1,
        Class::Loose => 2,
        Class::VeryLoose => 3,
    }
}

/// Adds up what a line holds: its boxes, its glue that takes room, its tabs' advances, what
/// its break point adds, and its standing give.
///
/// A tab starts at the place the pieces before it on the line reach. The standing give stands
/// after the line's last piece, so its natural width moves no tab's start (reading 28).
fn sums_of(line: &Line, tab_every: i128) -> Option<Sums> {
    let mut sums = Sums {
        natural: 0,
        stretch: 0,
        shrink: 0,
        has_glue: false,
    };
    for (index, piece) in line.pieces.iter().enumerate() {
        let (before, from_here) = line.pieces.split_at_checked(index)?;
        let after = from_here.get(1..)?;
        match piece {
            Piece::Box { width, .. } => add_natural(&mut sums, units(*width))?,
            Piece::Tab => {
                let advance = tab_advance(sums.natural, tab_every)?;
                add_natural(&mut sums, advance)?;
            }
            Piece::Glue(glue) if takes_room(line.follows_break, before, after) => {
                sums.has_glue = true;
                add_glue(&mut sums, glue, after)?;
            }
            Piece::Glue(_) | Piece::BreakPoint(_) => {}
        }
    }
    if let Some(break_point) = line.end {
        add_natural(&mut sums, units(break_point.adds))?;
    }
    add_glue(&mut sums, &line.width.standing_give, &[])?;
    Some(sums)
}

/// Adds a width to a line's natural width.
fn add_natural(sums: &mut Sums, width: i128) -> Option<()> {
    sums.natural = sums.natural.checked_add(width)?;
    Some(())
}

/// Adds a glue's natural width to a line, and its stretch and shrink unless a tab stands
/// among `after`, the pieces after it on the line (ruling A5). A glue never closes up past
/// nought, so its shrink counts at most its natural width (brief, section 3).
fn add_glue(sums: &mut Sums, glue: &Glue, after: &[Piece]) -> Option<()> {
    add_natural(sums, units(glue.natural))?;
    let is_before_tab = after.iter().any(|piece| match piece {
        Piece::Tab => true,
        Piece::Box { .. } | Piece::Glue(_) | Piece::BreakPoint(_) => false,
    });
    if !is_before_tab {
        sums.stretch = sums.stretch.checked_add(units(glue.stretch.finite))?;
        sums.shrink = sums
            .shrink
            .checked_add(units(glue.shrink).min(units(glue.natural)))?;
    }
    Some(())
}

/// Whether a glue piece takes room on its line (reading 12), given the pieces before it and
/// after it on the line.
///
/// It takes room when a box or a tab stands after it, and, on a line that follows a taken
/// break, a box or a tab stands before it too. The paragraph's end is a taken break, and its
/// beginning is not (ruling A5).
fn takes_room(follows_break: bool, before: &[Piece], after: &[Piece]) -> bool {
    let is_past_line_start = !follows_break || holds_box_or_tab(before);
    is_past_line_start && holds_box_or_tab(after)
}

/// Whether a box or a tab stands among `pieces`.
fn holds_box_or_tab(pieces: &[Piece]) -> bool {
    pieces.iter().any(|piece| match piece {
        Piece::Box { .. } | Piece::Tab => true,
        Piece::Glue(_) | Piece::BreakPoint(_) => false,
    })
}

/// How far a tab that starts at `place` moves the line on: to the first stop strictly after
/// it, stops every `tab_every` from the line's start (ruling A5). An interval of nought takes
/// no room (reading 5).
fn tab_advance(place: i128, tab_every: i128) -> Option<i128> {
    if tab_every == 0 {
        return Some(0);
    }
    tab_every.checked_sub(place.checked_rem(tab_every)?)
}

/// Judges a line from its sums: whether the one try could set it, its score and its class.
/// Nothing when its shortfall or its give passes 2^37 units in size. The give tested is the
/// one the shortfall selects, also on a free last line that does not use it (reading 27).
fn judge(line: &Line, sums: &Sums, fields: &ExactFields) -> Option<JudgedLine> {
    let shortfall = units(line.width.width).checked_sub(sums.natural)?;
    let give = match shortfall.cmp(&0) {
        Ordering::Greater => sums.stretch,
        Ordering::Less => sums.shrink,
        Ordering::Equal => 0,
    };
    if shortfall.unsigned_abs() > MOST_UNITS.unsigned_abs() || give > MOST_UNITS {
        return None;
    }
    let is_free = match fields.last_line {
        LastLine::Free => line.end.is_none(),
        LastLine::Judged => false,
    };
    // An exact fit has a strain of nought (decision 58). A free last line that falls short is
    // set at its natural width, whatever its give and the loosest strain (readings 8 and 26).
    if shortfall == 0 || (is_free && shortfall > 0) {
        return Some(JudgedLine {
            score: 0,
            class: Class::Normal,
            settable: true,
        });
    }
    if give == 0 {
        judge_without_give(shortfall, sums.has_glue, fields)
    } else {
        judge_with_give(shortfall, give, fields)
    }
}

/// Judges a line whose give is nought and whose shortfall is not.
fn judge_without_give(shortfall: i128, has_glue: bool, fields: &ExactFields) -> Option<JudgedLine> {
    if shortfall < 0 {
        // Reading 25: too wide with nothing to shrink.
        return Some(JudgedLine {
            score: CEILING,
            class: Class::Tight,
            settable: false,
        });
    }
    if has_glue {
        // Reading 9.
        return Some(JudgedLine {
            score: CEILING,
            class: Class::VeryLoose,
            settable: false,
        });
    }
    // Reading 6: a lone word is scored as the worst line the settings allow.
    let score = match fields.loosest {
        Some(strain) => badness_of(strain)?,
        None => CEILING,
    };
    Some(JudgedLine {
        score,
        class: Class::VeryLoose,
        settable: true,
    })
}

/// Judges a line by its strain, the shortfall over a give above nought.
///
/// The try can set it when the strain is from minus one up to the loosest strain allowed,
/// both ends included, with no upper end when the settings name none.
fn judge_with_give(shortfall: i128, give: i128, fields: &ExactFields) -> Option<JudgedLine> {
    let strain = Ratio::new(i64::try_from(shortfall).ok()?, i64::try_from(give).ok()?).ok()?;
    let is_within_shrink = shortfall.checked_add(give)? >= 0;
    let is_within_loosest = match fields.loosest {
        Some(loosest) => {
            let strain_side = shortfall.checked_mul(i128::from(loosest.bottom()))?;
            let loosest_side = give.checked_mul(i128::from(loosest.top()))?;
            strain_side <= loosest_side
        }
        None => true,
    };
    Some(JudgedLine {
        score: badness_of(strain)?,
        class: class_of(shortfall, give)?,
        settable: is_within_shrink && is_within_loosest,
    })
}

/// The class of a strain, the shortfall over a give above nought: normal from -1/2 to 1/2,
/// both included; loose above 1/2 up to 1, so 1 is loose; very loose above 1; tight below
/// -1/2.
fn class_of(shortfall: i128, give: i128) -> Option<Class> {
    let twice_shortfall = shortfall.checked_mul(2)?;
    let class = if twice_shortfall < give.checked_neg()? {
        Class::Tight
    } else if twice_shortfall <= give {
        Class::Normal
    } else if shortfall <= give {
        Class::Loose
    } else {
        Class::VeryLoose
    };
    Some(class)
}

/// The badness of a strain as a count of hundredths, from Numbers.
fn badness_of(strain: Ratio) -> Option<i128> {
    let badness = line::badness(strain).ok()?.result();
    (badness.places() == 2).then(|| i128::from(badness.digits()))
}

/// Whether the set `set` comes before the set `kept` in the Exact tie order (decision 29).
///
/// The lower total comes first; then the set of fewer lines; then the two are told apart at
/// the first line end where they differ, by `breaks_first`.
fn comes_first(pieces: &[Piece], set: &CheckerSet, kept: &CheckerSet) -> bool {
    if set.total != kept.total {
        return set.total < kept.total;
    }
    if set.lines.len() != kept.lines.len() {
        return set.lines.len() < kept.lines.len();
    }
    let mut ends = set.lines.iter().zip(&kept.lines);
    let differing = ends.find(|(line, kept_line)| line.end != kept_line.end);
    match differing {
        Some((line, kept_line)) => breaks_first(pieces, line.end, kept_line.end),
        None => false,
    }
}

/// Whether the line end `end` comes before the different line end `kept` in the tie order.
///
/// The break later in the text comes first. Break points at one position are told apart by
/// kind: a space, a typed hyphen, an added hyphen, a last-resort break. Two of one kind at
/// one position are settled by the later in the pieces (reading 15).
fn breaks_first(pieces: &[Piece], end: CheckerEnd, kept: CheckerEnd) -> bool {
    let (CheckerEnd::Break(index), CheckerEnd::Break(kept_index)) = (end, kept) else {
        // Sets of one count of lines never pair a break with the paragraph's end.
        return false;
    };
    let (position, kept_position) = (position_of(pieces, index), position_of(pieces, kept_index));
    if position != kept_position {
        return position > kept_position;
    }
    let kind = break_point_at(pieces, index).map(|break_point| kinds_before(break_point.kind));
    let kept_kind =
        break_point_at(pieces, kept_index).map(|break_point| kinds_before(break_point.kind));
    if kind != kept_kind {
        return kind < kept_kind;
    }
    index > kept_index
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
