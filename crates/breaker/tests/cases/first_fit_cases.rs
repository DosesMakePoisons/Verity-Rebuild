//! The named cases of first fit under Exact (task T13; decisions 9, 28, 30, 35, 41, 42, 54 to 58;
//! X1, X2, X4). The rows are in `fixtures/first_fit.cases`. For each row:
//!
//! - the row's lines equal T12's reckoning of the same request, so a slip in the table or in the
//!   reckoning shows here and is the case writer's;
//! - the build's lines (first piece, end and findings) equal T12's, its method is `first_fit`
//!   with no fallback reason, and nothing is left unplaced (the last width repeats);
//! - the total is the sum of the lines' costs (guide section 2, "Cost");
//! - each line's cost and the total equal the row's, worked by hand, and the checker's
//!   `cost_of_set` for the same breaks. A row that writes `waiting` turns on a point held for
//!   the owner (addendum 3: whether a paragraph's only line pays the lone-last-word charge), so
//!   its costs are held to nothing, not even to the checker, until he rules.
//!
//! Then example C's cheapest set from the checker, and the checker's settable mark on a lone word
//! and on two boxes joined by glue with no give (addendum 1).

use super::first_fit_reckoning::{EXACT_TRY, EndOfLine, FindingSeen, Reckoned, ends_of, first_fit};
use super::request_text::{Written, parts};
use super::seen::run_exact;
use super::seen::{AnswerSeen, Checked, CheckedLine, as_reckoned, checked_cheapest, checked_cost};
use super::{expect, finish};

const ROWS: &str = include_str!("../fixtures/first_fit.cases");

/// One row of the table, cut into its columns.
struct Row<'a> {
    case: &'a str,
    written: Written<'a>,
    lines: &'a str,
    costs: &'a str,
    total: &'a str,
}

/// Cuts a row into its seven columns.
fn cut(row: &str) -> Option<Row<'_>> {
    let mut columns = row.split(" | ");
    let case = columns.next()?;
    let written = Written {
        pieces: columns.next()?,
        widths: columns.next()?,
        settings: columns.next()?,
    };
    let lines = columns.next()?;
    let costs = columns.next()?;
    let total = columns.next()?;
    Some(Row {
        case,
        written,
        lines,
        costs,
        total,
    })
}

/// One line the table writes: `8`, `end`, `4!lr` or `3!over30`.
fn line_of(token: &str) -> Option<(EndOfLine, Vec<FindingSeen>)> {
    let (end, finding) = match token.split_once('!') {
        Some((end, finding)) => (end, Some(finding)),
        None => (token, None),
    };
    let end = if end == "end" {
        EndOfLine::ParagraphEnd
    } else {
        EndOfLine::Break(end.parse().ok()?)
    };
    let findings = match finding {
        None => Vec::new(),
        Some("lr") => vec![FindingSeen::LastResortBreak],
        Some(over) => vec![FindingSeen::Overrun(
            over.strip_prefix("over")?.parse().ok()?,
        )],
    };
    Some((end, findings))
}

/// The lines the table writes, each with its first piece: the first line starts at piece 0 and
/// each later one after the break before it.
pub(crate) fn written_lines(text: &str) -> Option<Vec<Reckoned>> {
    let mut lines = Vec::new();
    let mut first = 0_usize;
    for token in text.split_whitespace() {
        let (end, findings) = line_of(token)?;
        lines.push(Reckoned {
            first,
            end,
            findings,
        });
        if let EndOfLine::Break(at) = end {
            first = at.checked_add(1)?;
        }
    }
    Some(lines)
}

/// What a row writes of its costs.
enum CostsWritten {
    /// Each line's cost, in ten-thousandths.
    Lines(Vec<i128>),
    /// The costs wait on a point held for the owner.
    Waiting,
}

/// The costs the table writes, or nothing if they cannot be read.
fn written_costs(text: &str) -> Option<CostsWritten> {
    if text == "waiting" {
        return Some(CostsWritten::Waiting);
    }
    let costs = text.split_whitespace().map(|cost| cost.parse().ok());
    Some(CostsWritten::Lines(costs.collect::<Option<Vec<i128>>>()?))
}

/// The ends and costs of an answer's lines, and its total, as the checker writes a set.
fn as_checked(answer: &AnswerSeen) -> (Vec<(EndOfLine, i128)>, i128) {
    let lines = answer
        .lines
        .iter()
        .map(|line| (line.end, line.cost))
        .collect();
    (lines, answer.total)
}

/// The ends and costs of the checker's lines, and its total.
fn checked_lines(lines: &[CheckedLine], total: i128) -> (Vec<(EndOfLine, i128)>, i128) {
    (
        lines.iter().map(|line| (line.end, line.cost)).collect(),
        total,
    )
}

/// The sum of the lines' costs, if it fits.
fn sum_of(answer: &AnswerSeen) -> Option<i128> {
    answer
        .lines
        .iter()
        .try_fold(0_i128, |sum, line| sum.checked_add(line.cost))
}

/// Holds the build's costs to the row's and to the checker's, unless the row waits.
fn check_costs(failures: &mut Vec<String>, row: &Row<'_>, answer: &AnswerSeen, checked: &Checked) {
    let case = row.case;
    let name = format!("{case}: the total is the sum of the lines' costs");
    expect(failures, &name, &sum_of(answer), &Some(answer.total));
    let costs = match written_costs(row.costs) {
        Some(CostsWritten::Lines(costs)) => costs,
        Some(CostsWritten::Waiting) => return,
        None => {
            failures.push(format!("{case}: the costs cannot be read"));
            return;
        }
    };
    let got: Vec<i128> = answer.lines.iter().map(|line| line.cost).collect();
    expect(failures, &format!("{case}: each line's cost"), &got, &costs);
    let want_total: Option<i128> = row.total.parse().ok();
    expect(
        failures,
        &format!("{case}: the total"),
        &Some(answer.total),
        &want_total,
    );
    match checked {
        Ok((lines, total)) => {
            let name = format!("{case}: the costs equal the checker's for the same breaks");
            expect(
                failures,
                &name,
                &as_checked(answer),
                &checked_lines(lines, *total),
            );
        }
        Err(why) => failures.push(format!("{case}: the checker gives no set: {why}")),
    }
}

/// Walks one row, naming every failure.
fn walk_row(failures: &mut Vec<String>, row: &Row<'_>) -> Result<(), String> {
    let case = row.case;
    let reckoned = first_fit(&parts(&row.written)?, EXACT_TRY)?;
    let written = written_lines(row.lines).ok_or("the lines cannot be read")?;
    expect(
        failures,
        &format!("{case}: the table agrees with T12's reckoning"),
        &written,
        &reckoned,
    );
    let answer = match run_exact(&row.written)? {
        Ok(answer) => answer,
        Err(refusal) => {
            failures.push(format!("{case}: refused as {refusal:?}, want an answer"));
            return Ok(());
        }
    };
    expect(
        failures,
        &format!("{case}: first fit's lines equal T12's"),
        &as_reckoned(&answer),
        &reckoned,
    );
    expect(
        failures,
        &format!("{case}: the method is first_fit"),
        &answer.method,
        &"first_fit",
    );
    expect(
        failures,
        &format!("{case}: no fallback reason"),
        &answer.fallback,
        &None,
    );
    expect(
        failures,
        &format!("{case}: every piece is placed"),
        &answer.rest,
        &None,
    );
    let checked = checked_cost(&row.written, &ends_of(&reckoned))?;
    check_costs(failures, row, &answer, &checked);
    Ok(())
}

#[test]
fn first_fit_table_cases() {
    let mut failures = Vec::new();
    let rows = ROWS
        .lines()
        .map(str::trim)
        .filter(|row| !row.is_empty() && !row.starts_with('#'));
    for text in rows {
        let Some(row) = cut(text) else {
            failures.push(format!("{text}: the row cannot be read"));
            continue;
        };
        if let Err(why) = walk_row(&mut failures, &row) {
            failures.push(format!("{}: {why}", row.case));
        }
    }
    finish(&failures);
}

/// Example C of the text engine plan, section 2.6.
const EXAMPLE_C: Written<'static> = Written {
    pieces: "b30 g12/6/4 s b28 g12/6/4 s b26 g12/6/4 s b24 g12/6/4 s b30 g12/6/4 s b28 g12/6/4 s b26 g12/6/4 s b24 g12/6/4 s b20",
    widths: "134",
    settings: "-",
};

#[test]
fn checker_cheapest_cases() {
    let mut failures = Vec::new();
    let want = vec![
        CheckedLine {
            end: EndOfLine::Break(11),
            cost: 46_063_369,
            settable: true,
            finding: None,
        },
        CheckedLine {
            end: EndOfLine::Break(23),
            cost: 46_063_369,
            settable: true,
            finding: None,
        },
        CheckedLine {
            end: EndOfLine::ParagraphEnd,
            cost: 26_000_000,
            settable: true,
            finding: None,
        },
    ];
    expect(
        &mut failures,
        "decision 29 plan 2.6 example C: the checker's cheapest is a b c d / e f g h / i at 11,812.6738",
        &checked_cheapest(&EXAMPLE_C),
        &Ok(Ok((want, 118_126_738))),
    );
    finish(&failures);
}

/// What the checker says of the first line of a written request ended at `end`: whether Exact's
/// try could set it.
fn first_settable(written: &Written<'_>, end: usize) -> Result<Option<bool>, String> {
    let checked = checked_cost(written, &[end])?;
    Ok(checked
        .ok()
        .and_then(|(lines, _)| lines.first().map(|line| line.settable)))
}

#[test]
fn checker_settable_cases() {
    let mut failures = Vec::new();
    let lone = Written {
        pieces: "b30 g12/6/4 s b40",
        widths: "50",
        settings: "-",
    };
    // Two boxes of 10 joined by glue of 10 with no give: the same natural width, 30, as the lone
    // word, in the same width.
    let rigid = Written {
        pieces: "b10 g10/0/0 b10 g12/6/4 s b40",
        widths: "50",
        settings: "-",
    };
    let cases = [
        (
            "reading 6 addendum 1 the checker marks a lone word settable",
            first_settable(&lone, 2),
            Ok(Some(true)),
        ),
        (
            "reading 30 the checker marks two boxes joined by glue with no give settable too",
            first_settable(&rigid, 4),
            Ok(Some(true)),
        ),
    ];
    for (case, got, want) in &cases {
        expect(&mut failures, case, got, want);
    }
    finish(&failures);
}
