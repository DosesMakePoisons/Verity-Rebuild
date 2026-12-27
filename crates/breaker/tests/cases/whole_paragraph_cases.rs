//! The named cases of the whole-paragraph search under Exact (task T16; decisions 6, 9, 29, 30,
//! 41, 53, 54, 56 and 58; X1, X2, X4). The rows are in `fixtures/whole_paragraph.cases`. For each
//! row, what the row writes is first held to `whole_paragraph.rs`'s own working from the checker,
//! so a slip in the table shows as the case writer's; then the build's answer is held to the
//! row. Then every row of `fixtures/first_fit.cases` whose costs are settled is asked again for
//! the whole paragraph, and three paragraphs of one line, whose costs wait for the owner.
//!
//! No row tries step 5 of the tie order, the kind of break. It needs two break points at one
//! position in the text, and the brief does not say when two pieces are at one position.

use super::first_fit_reckoning::{EXACT_TRY, EndOfLine, FindingSeen, Reckoned, first_fit};
use super::request_text::{Written, parts};
use super::whole_paragraph::{
    Wanted, differences, has_overrun, lines_ending, wanted, whole_answer,
};
use super::{expect, finish};

const ROWS: &str = include_str!("../fixtures/whole_paragraph.cases");

/// First fit's own table, asked again here for the whole paragraph.
const FIRST_FIT_ROWS: &str = include_str!("../fixtures/first_fit.cases");

/// The rows of a table, without its comments.
fn rows(table: &str) -> impl Iterator<Item = &str> {
    table
        .lines()
        .filter(|line| !line.starts_with('#') && !line.is_empty())
}

/// The columns of a row.
fn columns(row: &str) -> Vec<&str> {
    row.split(" | ").collect()
}

/// The ends a row writes, `8` or `end`.
fn ends_written(text: &str) -> Option<Vec<EndOfLine>> {
    text.split(' ')
        .map(|token| {
            if token == "end" {
                return Some(EndOfLine::ParagraphEnd);
            }
            token.parse().ok().map(EndOfLine::Break)
        })
        .collect()
}

/// The answer the row writes for `written`: its lines, costs, total and outcome. A fallback's
/// findings are T12's.
fn row_wanted(written: &Written<'_>, answer: [&str; 4]) -> Result<Wanted, String> {
    let [ends, costs, total, outcome] = answer;
    let mut lines = lines_ending(&ends_written(ends).ok_or("its ends cannot be read")?);
    let costs: Option<Vec<i128>> = costs.split(' ').map(|cost| cost.parse().ok()).collect();
    let (method, fallback) = match outcome {
        "found" => ("whole_paragraph", None),
        "no_legal" => ("first_fit", Some("fell_back_no_legal_answer")),
        _ => return Err(format!("`{outcome}` is no outcome")),
    };
    if fallback.is_some() {
        let reckoned = first_fit(&parts(written)?, EXACT_TRY)?;
        for (line, by_rule) in lines.iter_mut().zip(reckoned) {
            line.findings = by_rule.findings;
        }
    }
    Ok(Wanted {
        lines,
        costs: Some(costs.ok_or("its costs cannot be read")?),
        total: Some(
            total
                .parse()
                .map_err(|_| "its total cannot be read".to_owned())?,
        ),
        method,
        fallback,
        rest: None,
    })
}

/// The failures of one row.
fn walk_row(row: &str) -> Result<Vec<String>, String> {
    let &[case, pieces, widths, settings, ends, costs, total, outcome] = columns(row).as_slice()
    else {
        return Err(format!("the row cannot be cut into eight columns: {row}"));
    };
    let written = Written {
        pieces,
        widths,
        settings,
    };
    let in_case = |why: String| format!("{case}: {why}");
    let want = row_wanted(&written, [ends, costs, total, outcome]).map_err(in_case)?;
    let mut failures = Vec::new();
    expect(
        &mut failures,
        &format!("{case}: the row against the checker and T12"),
        &want,
        &wanted(&written).map_err(in_case)?,
    );
    let got = whole_answer(&written).map_err(in_case)?;
    failures.extend(differences(case, &got, &want));
    Ok(failures)
}

#[test]
fn whole_paragraph_table_cases() {
    let mut failures = Vec::new();
    let mut walked = 0_usize;
    for row in rows(ROWS) {
        walked = walked.saturating_add(1);
        failures.extend(walk_row(row).unwrap_or_else(|why| vec![why]));
    }
    expect(&mut failures, "X2 every row is walked", &walked, &19);
    finish(&failures);
}

/// The failures of one of first fit's rows, asked for the whole paragraph, and whether it fell
/// back. A row whose costs wait for the owner is not asked.
fn walk_first_fit_row(row: &str) -> Result<Option<(Vec<String>, bool)>, String> {
    let &[case, pieces, widths, settings, _, costs, _] = columns(row).as_slice() else {
        return Err(format!("the row cannot be cut into seven columns: {row}"));
    };
    if costs == "waiting" {
        return Ok(None);
    }
    let written = Written {
        pieces,
        widths,
        settings,
    };
    let want = wanted(&written).map_err(|why| format!("{case}: {why}"))?;
    let got = whole_answer(&written).map_err(|why| format!("{case}: {why}"))?;
    let name = format!("T16 the whole paragraph for the first-fit row `{case}`");
    Ok(Some((
        differences(&name, &got, &want),
        want.fallback.is_some(),
    )))
}

#[test]
fn whole_paragraph_of_first_fit_rows() {
    let mut failures = Vec::new();
    let mut fallen_back = 0_usize;
    let mut found = 0_usize;
    for row in rows(FIRST_FIT_ROWS) {
        match walk_first_fit_row(row) {
            Ok(Some((differing, true))) => {
                fallen_back = fallen_back.saturating_add(1);
                failures.extend(differing);
            }
            Ok(Some((differing, false))) => {
                found = found.saturating_add(1);
                failures.extend(differing);
            }
            Ok(None) => {}
            Err(why) => failures.push(why),
        }
    }
    expect(
        &mut failures,
        "X2 rows answered by the whole-paragraph search, and by the fallback",
        &(found > 0, fallen_back > 0),
        &(true, true),
    );
    finish(&failures);
}

/// A paragraph with one possible set of one line, whose cost waits for the owner: its line, method
/// and fallback reason.
type OneLine = (
    &'static str,
    &'static str,
    &'static [FindingSeen],
    &'static str,
    Option<&'static str>,
);

const ONE_LINE: [OneLine; 3] = [
    (
        "decision 56 brief 4 the box 9, the hyphen of 2 and the box 1 in a line 10 wide: the hyphen is too wide, and the search still finds the perfect line after it",
        "b9 h/0/2 b1",
        &[],
        "whole_paragraph",
        None,
    ),
    (
        "brief 4 an empty paragraph is one line with no pieces",
        "none",
        &[],
        "whole_paragraph",
        None,
    ),
    (
        "decision 58 one box of 12 in a line of 10: no legal answer, then an overrun of 2",
        "b12",
        &[FindingSeen::Overrun(2)],
        "first_fit",
        Some("fell_back_no_legal_answer"),
    ),
];

#[test]
fn one_line_cases() {
    let mut failures = Vec::new();
    for (case, pieces, findings, method, fallback) in ONE_LINE {
        let written = Written {
            pieces,
            widths: "10",
            settings: "-",
        };
        let want = Wanted {
            lines: vec![Reckoned {
                first: 0,
                end: EndOfLine::ParagraphEnd,
                findings: findings.to_vec(),
            }],
            costs: None,
            total: None,
            method,
            fallback,
            rest: None,
        };
        match whole_answer(&written) {
            Ok(got) => failures.extend(differences(case, &got, &want)),
            Err(why) => failures.push(format!("{case}: {why}")),
        }
    }
    finish(&failures);
}

/// Example C, whose whole-paragraph answer is `11 23 end` and whose first fit is `8 17 end`.
const EXAMPLE_C: &str = "b30 g12/6/4 s b28 g12/6/4 s b26 g12/6/4 s b24 g12/6/4 s b30 g12/6/4 s b28 g12/6/4 s b26 g12/6/4 s b24 g12/6/4 s b20";

#[test]
fn wide_word_edge_cases() {
    // The last word fits its line exactly, or passes it by one unit; it has no give of its own.
    let cases = [("134", false), ("135", true)];
    let mut failures = Vec::new();
    for (word, is_too_wide) in cases {
        let pieces = format!("{EXAMPLE_C} g12/6/4 s b{word}");
        let written = Written {
            pieces: &pieces,
            widths: "134",
            settings: "-",
        };
        let case = format!("decisions 9 58 example C with a word of {word} after it");
        let want = match wanted(&written) {
            Ok(want) => want,
            Err(why) => {
                failures.push(format!("{case}: {why}"));
                continue;
            }
        };
        expect(
            &mut failures,
            &format!("{case}: only a word past the width of 134 falls back, as an overrun"),
            &(want.fallback.is_some(), has_overrun(&want.lines)),
            &(is_too_wide, is_too_wide),
        );
        match whole_answer(&written) {
            Ok(got) => failures.extend(differences(&case, &got, &want)),
            Err(why) => failures.push(format!("{case}: {why}")),
        }
    }
    finish(&failures);
}
