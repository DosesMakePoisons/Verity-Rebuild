//! The checker's own cases (roster W1; guide X1, X2, X4, X7).
//!
//! The rows are in `fixtures/checker.cases`, one worked example a row; the form of a row is
//! written at the top of that file. Each row names the rule it shows, gives a small paragraph,
//! its widths and its settings, asks for one set costed or for the cheapest set, and writes
//! what the checker must give: every line with its end, its cost and whether the try could
//! set it, then the total; or a refusal. Every row was worked by hand in exact fractions,
//! apart from the checker (X7); the working is in `docs/proofs/BREAKER_CHECKER_NOTES.md`. No
//! build of the breaker is used here.
//!
//! A row whose name starts with `control` is wrong on purpose in exactly one way. The checker
//! must differ from it, which shows the comparison can fail.
//!
//! A row whose name starts with `waiting` holds the checker to reading 7 as it is written,
//! where a paragraph's only line pays the charge for a lone last word. That point is held for
//! the owner (addendum 3). If he rules that an only line does not pay, each such row's cost
//! falls by 2,500 and the checker changes with it.
//!
//! Used by: the breaker's one test program.

use verity_breaker::exact::{ExactFields, LastLine};
use verity_breaker::piece::{
    AfterWidths, BreakKind, BreakPoint, Charge, Glue, LetterGive, Piece, RequestParts, Stretch,
    WayOfSearching, Width,
};
use verity_numbers::length::Length;
use verity_numbers::ratio::Ratio;

use super::checker::{
    CheckerEnd, CheckerFinding, CheckerLine, CheckerRefusal, CheckerSet, cost_of_set,
};
use super::checker_ways::cheapest_set;

const ROWS: &str = include_str!("../fixtures/checker.cases");

/// What the checker gives, or what a row says it must give.
type Given = Result<CheckerSet, CheckerRefusal>;

/// What a row asks the checker for.
enum Asked {
    /// The cost of the set whose lines end at these break points.
    Ends(Vec<usize>),
    /// The cheapest set.
    Cheapest,
}

/// One row read.
struct Row<'a> {
    name: &'a str,
    parts: RequestParts,
    fields: ExactFields,
    asked: Asked,
    want: Given,
}

/// A length written as a whole count of units.
fn length_of(written: &str) -> Option<Length> {
    Length::new(written.parse().ok()?).ok()
}

/// A ratio written as `top/bottom`.
fn ratio_of(written: &str) -> Option<Ratio> {
    let (top, bottom) = written.split_once('/')?;
    Ratio::new(top.parse().ok()?, bottom.parse().ok()?).ok()
}

/// A cost written with exactly four decimal places, as a count of ten-thousandths.
fn ten_thousandths_of(written: &str) -> Option<i128> {
    let (whole, fraction) = written.split_once('.')?;
    if fraction.len() != 4 {
        return None;
    }
    let whole: i128 = whole.parse().ok()?;
    let fraction: i128 = fraction.parse().ok()?;
    whole.checked_mul(10_000)?.checked_add(fraction)
}

/// A glue written as `12+6-4`: natural width, stretch, shrink. Stretch of the three infinite
/// orders follows a `^`, as in `12+6-4^1,0,0`.
fn glue_of(written: &str) -> Option<Glue> {
    let (finite, orders) = written.split_once('^').unwrap_or((written, "0,0,0"));
    let (natural, give) = finite.split_once('+')?;
    let (stretch, shrink) = give.split_once('-')?;
    let mut orders = orders.split(',').map(length_of);
    let stretch = Stretch {
        finite: length_of(stretch)?,
        fil: orders.next()??,
        fill: orders.next()??,
        filll: orders.next()??,
    };
    Some(Glue {
        natural: length_of(natural)?,
        stretch,
        shrink: length_of(shrink)?,
    })
}

/// A box written as its width, `30`, or with its letter give, `85/21/0`: how far its letters
/// may widen and narrow.
fn box_of(written: &str) -> Option<Piece> {
    let (width, give) = written.split_once('/').unwrap_or((written, "0/0"));
    let (widen, narrow) = give.split_once('/')?;
    Some(Piece::Box {
        width: length_of(width)?,
        letters: LetterGive {
            widen: length_of(widen)?,
            narrow: length_of(narrow)?,
        },
    })
}

/// A break point of `kind`, written after its kind as nothing, `$50` for its charge, `+1` for
/// what it adds, or both, `$50+1`.
fn break_point_of(kind: BreakKind, written: &str) -> Option<Piece> {
    let (charge, adds) = written.split_once('+').unwrap_or((written, "0"));
    let charge = match charge.strip_prefix('$') {
        Some(amount) => amount.parse().ok()?,
        None if charge.is_empty() => 0,
        None => return None,
    };
    Some(Piece::BreakPoint(BreakPoint {
        kind,
        charge: Charge(charge),
        adds: length_of(adds)?,
    }))
}

/// One piece: `B` a box, `G` glue, `T` a tab, and a break point by its kind: `sp` a space, `hy`
/// a typed hyphen, `ah` an added hyphen, `lr` a last-resort break.
fn piece_of(token: &str) -> Option<Piece> {
    if token == "T" {
        return Some(Piece::Tab);
    }
    if let Some(written) = token.strip_prefix('B') {
        return box_of(written);
    }
    if let Some(written) = token.strip_prefix('G') {
        return glue_of(written).map(Piece::Glue);
    }
    let kinds = [
        ("sp", BreakKind::Space),
        ("hy", BreakKind::TypedHyphen),
        ("ah", BreakKind::AddedHyphen),
        ("lr", BreakKind::LastResort),
    ];
    kinds
        .into_iter()
        .find_map(|(prefix, kind)| break_point_of(kind, token.strip_prefix(prefix)?))
}

/// The pieces of a paragraph, or none for `-`.
fn pieces_of(written: &str) -> Option<Vec<Piece>> {
    if written.trim() == "-" {
        return Some(Vec::new());
    }
    written.split_whitespace().map(piece_of).collect()
}

/// A line's width, `134`, or with its standing give after `~G`, as in `10~G0+3-0`.
fn width_of(token: &str) -> Option<Width> {
    let (width, standing) = token.split_once("~G").unwrap_or((token, "0+0-0"));
    Some(Width {
        width: length_of(width)?,
        standing_give: glue_of(standing)?,
    })
}

/// The list of widths, then `repeat` for "the last width repeats" or `end` for "no more room".
fn widths_of(written: &str) -> Option<(Vec<Width>, AfterWidths)> {
    let mut tokens: Vec<&str> = written.split_whitespace().collect();
    let after = match tokens.pop()? {
        "repeat" => AfterWidths::LastRepeats,
        "end" => AfterWidths::NoMoreRoom,
        _ => return None,
    };
    let widths = tokens
        .into_iter()
        .map(width_of)
        .collect::<Option<Vec<Width>>>()?;
    Some((widths, after))
}

/// The step, the tab interval and Exact's fields, each after its word and in this order:
/// `step 1/1 tab 0 line 10 uneven 3000 lone 2500 last free loosest none`, then `extra 7` for an
/// extra give, which is nought when it is not written.
fn settings_of(written: &str) -> Option<(Ratio, Length, ExactFields)> {
    let (written, extra) = written.split_once(" extra ").unwrap_or((written, "0"));
    let words: Vec<&str> = written.split_whitespace().collect();
    let [
        "step",
        step,
        "tab",
        tab,
        "line",
        line_charge,
        "uneven",
        uneven_neighbours,
        "lone",
        lone_last_word,
        "last",
        last,
        "loosest",
        loosest,
    ] = words.as_slice()
    else {
        return None;
    };
    let last_line = match *last {
        "free" => LastLine::Free,
        "judged" => LastLine::Judged,
        _ => return None,
    };
    let loosest = match *loosest {
        "none" => None,
        strain => Some(ratio_of(strain)?),
    };
    let fields = ExactFields {
        loosest,
        line_charge: line_charge.parse().ok()?,
        uneven_neighbours: uneven_neighbours.parse().ok()?,
        lone_last_word: lone_last_word.parse().ok()?,
        last_line,
        extra_give: length_of(extra.trim())?,
    };
    Some((ratio_of(step)?, length_of(tab)?, fields))
}

/// What a row asks for: `cheapest`, or `ends` and the indexes of the break points taken.
fn asked_of(written: &str) -> Option<Asked> {
    if written == "cheapest" {
        return Some(Asked::Cheapest);
    }
    let indexes = written.strip_prefix("ends")?;
    let ends = indexes
        .split_whitespace()
        .map(|index| index.parse().ok())
        .collect::<Option<Vec<usize>>>()?;
    Some(Asked::Ends(ends))
}

/// A refusal written as the checker names it.
fn refusal_of(written: &str) -> Option<CheckerRefusal> {
    let named = [
        ("TooManyBreakPoints", CheckerRefusal::TooManyBreakPoints),
        ("NotASet", CheckerRefusal::NotASet),
        ("NoLegalSet", CheckerRefusal::NoLegalSet),
        ("NoWidths", CheckerRefusal::NoWidths),
        ("OutsideItsReading", CheckerRefusal::OutsideItsReading),
    ];
    let found = named.into_iter().find(|(name, _)| *name == written);
    found.map(|(_, refusal)| refusal)
}

/// One line a row expects, written `end:cost:set`: the index of the break point it ends at,
/// or `end` for the paragraph's end; its cost; and how it stands. A line stands as `set` or
/// `unset`, as `split` when it is set and ends at a last-resort break (reading 37), or, when it is
/// kept where a start is stuck (reading 34), as `kept` at a last-resort break or as `over21`, an
/// overrun of 21.
fn line_of(token: &str) -> Option<CheckerLine> {
    let mut parts = token.split(':');
    let end = match parts.next()? {
        "end" => CheckerEnd::ParagraphEnd,
        index => CheckerEnd::Break(index.parse().ok()?),
    };
    let cost = ten_thousandths_of(parts.next()?)?;
    let last_resort = Some(CheckerFinding::LastResortBreak);
    let (settable, finding, is_kept) = match parts.next()? {
        "set" => (true, None, false),
        "unset" => (false, None, false),
        "split" => (true, last_resort, false),
        "kept" => (true, last_resort, true),
        over => {
            let excess = over.strip_prefix("over")?.parse().ok()?;
            (false, Some(CheckerFinding::Overrun(excess)), true)
        }
    };
    parts.next().is_none().then_some(CheckerLine {
        end,
        cost,
        settable,
        finding,
        is_kept,
    })
}

/// What a row expects: a refusal, or the lines, ` = ` and the total, then ` +7` when the second
/// try's set stands, with the give it adds. The set of no lines is written `= 0.0000`.
fn want_of(written: &str) -> Option<Given> {
    if let Some(refusal) = refusal_of(written) {
        return Some(Err(refusal));
    }
    let no_lines = written.strip_prefix("= ").map(|total| ("", total));
    let (lines, total) = no_lines.or_else(|| written.split_once(" = "))?;
    let lines = lines
        .split_whitespace()
        .map(line_of)
        .collect::<Option<Vec<CheckerLine>>>()?;
    let (total, added) = total.split_once(" +").unwrap_or((total, "0"));
    Some(Ok(CheckerSet {
        lines,
        total: ten_thousandths_of(total)?,
        added: added.parse().ok()?,
        worst: 0,
    }))
}

/// Reads a row written `name | pieces | widths | settings | asked => expected`.
fn read(row: &str) -> Option<Row<'_>> {
    let (asking, want) = row.split_once(" => ")?;
    let mut sections = asking.split(" | ");
    let name = sections.next()?;
    let pieces = pieces_of(sections.next()?)?;
    let (widths, after) = widths_of(sections.next()?)?;
    let (step, tab_every, fields) = settings_of(sections.next()?)?;
    let asked = asked_of(sections.next()?.trim())?;
    let parts = RequestParts {
        step,
        pieces,
        widths,
        after,
        tab_every,
        way_of_searching: WayOfSearching::WholeParagraph,
        work_limit: 2_000_000,
    };
    sections.next().is_none().then_some(Row {
        name,
        parts,
        fields,
        asked,
        want: want_of(want.trim())?,
    })
}

/// The rows of the table, comments and blank lines left out.
fn rows() -> impl Iterator<Item = &'static str> {
    ROWS.lines()
        .map(str::trim)
        .filter(|row| !row.is_empty() && !row.starts_with('#'))
}

/// What the checker gives for a row. No row writes a set's worst score, so it is left out.
fn given(row: &Row<'_>) -> Given {
    let set = match &row.asked {
        Asked::Ends(ends) => cost_of_set(&row.parts, &row.fields, ends),
        Asked::Cheapest => cheapest_set(&row.parts, &row.fields),
    };
    set.map(|set| CheckerSet { worst: 0, ..set })
}

/// The indexes of the break points a set's lines end at, the paragraph's end left out.
fn break_ends_of(set: &CheckerSet) -> Vec<usize> {
    let ends = set.lines.iter().filter_map(|line| match line.end {
        CheckerEnd::Break(index) => Some(index),
        CheckerEnd::ParagraphEnd => None,
    });
    ends.collect()
}

/// Fails the test once, naming every failing row (X2).
fn finish(failures: &[String]) {
    assert!(
        failures.is_empty(),
        "{} failing rows: {}",
        failures.len(),
        failures.join(" | ")
    );
}

#[test]
fn checker_worked_cases() {
    let mut failures = Vec::new();
    for text in rows() {
        let Some(row) = read(text) else {
            failures.push(format!("{text}: the row cannot be read"));
            continue;
        };
        let got = given(&row);
        let agrees = got == row.want;
        let is_control = row.name.starts_with("control");
        if is_control && agrees {
            failures.push(format!("{}: the control agrees with the checker", row.name));
        }
        if !is_control && !agrees {
            let want = &row.want;
            failures.push(format!("{}: got {got:?}, want {want:?}", row.name));
        }
    }
    finish(&failures);
}

/// Each line's end and cost, and the total.
fn costs_of(set: &CheckerSet) -> (Vec<(CheckerEnd, i128)>, i128) {
    let lines = set.lines.iter().map(|line| (line.end, line.cost));
    (lines.collect(), set.total)
}

/// W1: the first try's cheapest set, costed again alone from its own ends, costs the same.
#[test]
fn checker_cheapest_costed_alone_cases() {
    let mut failures = Vec::new();
    for row in rows().filter_map(read) {
        let Ok(cheapest) = cheapest_set(&row.parts, &row.fields) else {
            continue;
        };
        if cheapest.added > 0 {
            continue;
        }
        let alone = cost_of_set(&row.parts, &row.fields, &break_ends_of(&cheapest));
        let is_past_range = alone == Err(CheckerRefusal::OutsideItsReading);
        let is_overrun_alone = is_past_range && cheapest.lines.iter().any(|line| line.is_kept);
        if !is_overrun_alone && alone.as_ref().map(costs_of) != Ok(costs_of(&cheapest)) {
            failures.push(format!(
                "{}: the cheapest set is {cheapest:?}, but alone it is {alone:?}",
                row.name
            ));
        }
    }
    finish(&failures);
}
