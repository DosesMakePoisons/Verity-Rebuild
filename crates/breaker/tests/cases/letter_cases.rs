//! The named cases of letters that give (addendum 5, readings 39 to 43; X1, X2, X4). The rows of
//! `fixtures/letters.cases` were worked by hand. For each row the build's lines, their findings and
//! costs, their total and the first line's places must be the row's. Under Exact the row is held to
//! the checker, to T12 and to `letter_places.rs` as well, so a slip in the row shows here too.
//!
//! Then Exact asked about one line through its trait (reading 41), at each edge of the strain and
//! one unit past it, and where its stretch and the added give are both nought, which no line the
//! search walks ever is.

use verity_breaker::exact::Exact;
use verity_breaker::piece::{AfterWidths, LetterGive};
use verity_breaker::scheme::{LineFacts, Scheme, Settable};
use verity_numbers::length::Length;

use super::exact_cases::{exact_with, facts, later};
use super::first_fit_reckoning::{EXACT_TRY, EndOfLine, FindingSeen, ends_of, first_fit};
use super::letter_places::places_of_answer;
use super::request_text::{Written, fields, length_of, parts};
use super::seen::{AnswerSeen, PlaceSeen, as_reckoned, checked_cost, published, run, run_exact};
use super::setting_cases::place_of;
use super::test_scheme::TestScheme;
use super::whole_paragraph::{differences, wanted, whole_answer, whole_parts};
use super::{expect, finish};

const ROWS: &str = include_str!("../fixtures/letters.cases");

/// A line as a row writes it: its end, its findings and its cost.
type LineWritten = (EndOfLine, Vec<FindingSeen>, i128);

/// One row of the table, cut into its columns.
struct Row<'a> {
    case: &'a str,
    written: Written<'a>,
    asked: &'a str,
    lines: Vec<LineWritten>,
    places: Option<Vec<PlaceSeen>>,
}

/// One line a row writes: `4:121000000`, `end:26000000`, `1!lr:1032256` or `end!over6:334158400`.
fn line_of(token: &str) -> Option<LineWritten> {
    let (end, cost) = token.split_once(':')?;
    let (end, finding) = end.split_once('!').unwrap_or((end, ""));
    let end = match end {
        "end" => EndOfLine::ParagraphEnd,
        at => EndOfLine::Break(at.parse().ok()?),
    };
    let findings = match finding {
        "" => Vec::new(),
        "lr" => vec![FindingSeen::LastResortBreak],
        over => vec![FindingSeen::Overrun(
            over.strip_prefix("over")?.parse().ok()?,
        )],
    };
    Some((end, findings, cost.parse().ok()?))
}

/// Cuts a row into its columns.
fn cut(row: &str) -> Option<Row<'_>> {
    let columns: Vec<&str> = row.split(" | ").collect();
    let [case, pieces, widths, settings, asked, lines, places] = columns.as_slice() else {
        return None;
    };
    let places = match *places {
        "-" => None,
        places => Some(
            places
                .split_whitespace()
                .map(place_of)
                .collect::<Option<_>>()?,
        ),
    };
    Some(Row {
        case,
        written: Written {
            pieces,
            widths,
            settings,
        },
        asked,
        lines: lines
            .split_whitespace()
            .map(line_of)
            .collect::<Option<_>>()?,
        places,
    })
}

/// The answer to a row, asked as it says.
fn answer_of(row: &Row<'_>) -> Result<AnswerSeen, String> {
    let outcome = match row.asked {
        "whole" => return whole_answer(&row.written),
        "first" => run_exact(&row.written)?,
        scheme => run(parts(&row.written)?, &TestScheme::named(scheme)?),
    };
    outcome.map_err(|refusal| format!("refused as {refusal:?}"))
}

/// Where the case writer's other reckonings differ from an answer under Exact.
fn against_reckonings(row: &Row<'_>, answer: &AnswerSeen) -> Result<Vec<String>, String> {
    let mut failures = Vec::new();
    let asked = match row.asked {
        "whole" => {
            failures.extend(differences("checker", answer, &wanted(&row.written)?));
            whole_parts(&row.written, AfterWidths::LastRepeats)?
        }
        "first" => {
            let asked = parts(&row.written)?;
            let lines = first_fit(&asked, EXACT_TRY)?;
            expect(&mut failures, "T12", &as_reckoned(answer), &lines);
            let costs = checked_cost(&row.written, &ends_of(&lines))?;
            let total = costs.map(|(_, total)| total);
            expect(&mut failures, "checker", &Ok(answer.total), &total);
            asked
        }
        _ => return Ok(failures),
    };
    failures.extend(places_of_answer(&asked, &fields(&row.written)?, answer)?.1);
    Ok(failures)
}

/// The failures of one row.
fn walk_row(row: &Row<'_>) -> Result<Vec<String>, String> {
    let answer = answer_of(row)?;
    let mut failures = Vec::new();
    let lines = answer.lines.iter();
    let got: Vec<LineWritten> = lines
        .map(|line| (line.end, line.findings.clone(), line.cost))
        .collect();
    expect(&mut failures, "the lines", &got, &row.lines);
    let total: i128 = row.lines.iter().map(|(_, _, cost)| cost).sum();
    expect(&mut failures, "the total", &answer.total, &total);
    if let Some(places) = &row.places {
        let first = answer.lines.first().map(|line| &line.places);
        expect(&mut failures, "the places", &first, &Some(places));
    }
    failures.extend(against_reckonings(row, &answer)?);
    Ok(failures)
}

#[test]
fn letter_table_cases() {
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
        let found = walk_row(&row).unwrap_or_else(|why| vec![why]);
        failures.extend(found.into_iter().map(|why| format!("{}: {why}", row.case)));
    }
    finish(&failures);
}

/// A line asked of Exact: its room, its glue's stretch (its shrink, below nought), what the try
/// adds, and how far its letters may widen (narrow, below nought).
struct Strained {
    room: i64,
    glue: i64,
    added: i64,
    letters: i64,
}

/// What Exact says of a line: whether it can be set, its score in hundredths, and its class, from
/// tight at 0 to very loose at 3.
type Judged = (bool, i64, u8);

/// Each line asked: its case, the loosest strain, the line, and what Exact must say.
const STRAINED: [(&str, &str, Strained, Judged); 14] = [
    // 6 + 5 + 4 = 15 is the whole give.
    (
        "D = 7 of 15, below a half, is normal",
        "-",
        line(7, 6, 5, 4),
        (true, 1_016, 1),
    ),
    (
        "D = 8 of 15, above a half, is loose",
        "-",
        line(8, 6, 5, 4),
        (true, 1_517, 2),
    ),
    ("D = 10, S + L", "-", line(10, 6, 5, 4), (true, 2_963, 2)),
    (
        "D = 11, one past S + L",
        "-",
        line(11, 6, 5, 4),
        (true, 3_944, 2),
    ),
    (
        "D = 15, S + A + L, is a strain of 1",
        "loosest=1/1",
        line(15, 6, 5, 4),
        (true, 10_000, 2),
    ),
    // (16 - 4) / 11, whose cube is 1728/1331.
    (
        "D = 16, one past, is 12/11 and very loose",
        "-",
        line(16, 6, 5, 4),
        (true, 12_983, 3),
    ),
    (
        "D = 16 is past a loosest strain of 1",
        "loosest=1/1",
        line(16, 6, 5, 4),
        (false, 12_983, 3),
    ),
    (
        "D = 16 is at a loosest strain of 12/11",
        "loosest=12/11",
        line(16, 6, 5, 4),
        (true, 12_983, 3),
    ),
    (
        "D = 4 with letters alone to give is a strain of 1",
        "-",
        line(4, 0, 0, 4),
        (true, 10_000, 2),
    ),
    // Reading 30: a line with no give can be set, at the worst score.
    (
        "D = 5 past letters alone has no give",
        "-",
        line(5, 0, 0, 4),
        (true, 1_000_000, 3),
    ),
    // 5 / (5 + 4).
    (
        "S nought and A not",
        "-",
        line(5, 0, 5, 4),
        (true, 1_715, 2),
    ),
    // Below nought, the shrink is 3 and the letters narrow 2; what the try adds is no shrink.
    (
        "D = -2 of 5 is normal",
        "-",
        line(-2, 3, 5, 2),
        (true, 640, 1),
    ),
    (
        "D = -5, all the shrink and the narrowing",
        "-",
        line(-5, 3, 5, 2),
        (true, 10_000, 0),
    ),
    (
        "D = -6, one past them, cannot be set",
        "-",
        line(-6, 3, 5, 2),
        (false, 17_280, 0),
    ),
];

/// A line asked, its numbers in the order of `Strained`'s fields.
const fn line(room: i64, glue: i64, added: i64, letters: i64) -> Strained {
    Strained {
        room,
        glue,
        added,
        letters,
    }
}

/// What `exact` says of `line`.
fn judged(exact: &Exact, line: &Strained) -> Result<Judged, String> {
    let give = length_of(line.letters)?;
    let letters = if line.room < 0 {
        LetterGive {
            widen: Length::ZERO,
            narrow: give,
        }
    } else {
        LetterGive {
            widen: give,
            narrow: Length::ZERO,
        }
    };
    let asked = LineFacts {
        letters,
        added: length_of(line.added)?,
        ..facts(&later(line.room, line.glue), exact.first_memory())?
    };
    let score = exact
        .score(&asked)
        .map_err(|refusal| published(refusal).to_owned())?;
    let is_set = matches!(exact.can_set(&asked), Settable::Yes);
    Ok((is_set, score.0, exact.class(&asked, score).0))
}

#[test]
fn letter_strain_cases() {
    let mut failures = Vec::new();
    for (case, settings, line, want) in &STRAINED {
        let got = exact_with(settings).and_then(|exact| judged(&exact, line));
        expect(
            &mut failures,
            &format!("reading 41 {case}"),
            &got,
            &Ok(*want),
        );
    }
    finish(&failures);
}
