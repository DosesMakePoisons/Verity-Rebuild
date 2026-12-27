//! Exact's third try, which may split a word too wide for only some lines (addendum 4, reading 38;
//! X1, X2, X4). The lines, costs and outcomes are rows of `fixtures/third_try.cases`, each with its
//! working. Here are the work of the third try, and of one that is not made; the work limit on both
//! sides of it; and what is said when the room ends. `improve_cases.rs` asks for charged tries
//! under another scheme, and `split_scan.rs` holds the rule on seeded draws.

use verity_breaker::piece::{AfterWidths, RequestParts};

use super::request_text::Written;
use super::seen::AnswerSeen;
use super::tries_cases::walk_no_first_winner;
use super::whole_paragraph::{answer_to, differences, whole_answer, whole_parts};
use super::whole_paragraph_cases::{row_wanted, rows, walk_row};
use super::{expect, finish};

const ROWS: &str = include_str!("../fixtures/third_try.cases");

/// How many rows it holds.
const WALKED: usize = 20;

#[test]
fn third_try_table_cases() {
    let mut failures = Vec::new();
    let mut walked = 0_usize;
    for row in rows(ROWS) {
        walked = walked.saturating_add(1);
        failures.extend(walk_row(row).unwrap_or_else(|why| vec![why]));
    }
    expect(&mut failures, "X2 every row is walked", &walked, &WALKED);
    finish(&failures);
}

/// A paragraph the three tries answer differently, and the work of each, counted by hand: one unit
/// for each end, and one each time a way comes to a place another way has reached.
struct Limited {
    case: &'static str,
    written: Written<'static>,
    /// The work of the first try, and of the first two.
    before: [u64; 2],
    /// The work of all three.
    all: u64,
    /// The ends, costs, total and outcome that the first try gives, then the second and the third.
    answers: [[&'static str; 4]; 3],
}

const LIMITED: [Limited; 2] = [
    // L = 4 + 8 = 12 in lines of 10, then 30, with 3 to add. First try: the end of L is too wide,
    // 1, so the start is stuck and is walked again over the last-resort break and that end, 2;
    // from the break two ends, 2; from the space one, 1: 6. The second: 1 to begin, and 6. The
    // third: 1 to begin, the break and the end of L, 2, and 2 and 1 as before.
    //
    // The piece of 4 is short by 6: over nought it is ruined, over 3 it scores 800.00, 81,000
    // squared, and on the third try it pays 501,000,500,000 too. The word of 8 in 30 is ruined on
    // all three.
    Limited {
        case: "a line kept twice, then paid for",
        written: Written {
            pieces: "b4 r b8 g1/0/0 s b30",
            widths: "10,30",
            settings: "extra=3",
        },
        before: [6, 13],
        all: 19,
        answers: [
            [
                "1!lr 4 end",
                "1002001000000 1002001000000 56000000",
                "2004058000000",
                "flagged",
            ],
            [
                "1!lr 4 end",
                "6561000000 1002001000000 56000000",
                "1008618000000",
                "flagged",
            ],
            [
                "1!lr 4 end",
                "507561500000 1002001000000 56000000",
                "1509618500000",
                "flagged",
            ],
        ],
    },
    // Words of 1, 3 and L = 4 + 8 in lines of 10, 10 and 30, with 12 to add. First try: from the
    // start three ends, 3; from the word of 3 its end and L's, 2; from L in line two its end, 1,
    // then the break and the end again, 2, since it is stuck, and the rest in line three, 1; from
    // L in line three its end, 1; and the two ways to the end are compared, 1: 11. The second: 1
    // and 11. The third: 1; from the start four ends, 4; from the word of 3 three, 3; from L in
    // line two the break and the end, 2; from L in line three its end, 1; and from the break the
    // end, once in line two and once in line three, 2. Two ways meet at the break after two lines,
    // 1, and three at the end, 2: 16.
    //
    // The costs of the second and third are worked in `fixtures/third_try.cases`. On the first the
    // lone words have no give, so both are ruined, very loose, at 27,237,961.
    Limited {
        case: "two lone words, then a split",
        written: Written {
            pieces: "b1 g1/0/0 s b3 g1/0/0 s b4 r b8",
            widths: "10,10,30",
            settings: "loosest=3/4 extra=12",
        },
        before: [11, 23],
        all: 39,
        answers: [
            [
                "2 5 end",
                "27237961 27237961 56000000",
                "110475922",
                "found",
            ],
            ["2 5 end", "27237961 8910225 26000000", "62148186", "found"],
            ["7!lr end", "14618980 26000000", "40618980", "flagged"],
        ],
    },
];

/// The answer to `written` with a work limit of `limit`.
fn within(written: &Written<'_>, limit: u64) -> Result<AnswerSeen, String> {
    let asked = RequestParts {
        work_limit: limit,
        ..whole_parts(written, AfterWidths::LastRepeats)?
    };
    answer_to(written, asked)
}

/// The failures of `written` at `limit`: its answer must be `answer`, and its work `work`.
fn walk_limit(
    (case, written): (&str, &Written<'_>),
    limit: u64,
    answer: [&str; 4],
    work: u64,
) -> Result<Vec<String>, String> {
    let case = format!("reading 38 {case} at a limit of {limit}");
    let got = within(written, limit)?;
    let mut failures = differences(&case, &got, &row_wanted(answer)?);
    expect(
        &mut failures,
        &format!("{case}: the work"),
        &got.work,
        &work,
    );
    Ok(failures)
}

/// The failures of one paragraph at every limit from the work of its first try to just past the
/// work of all three.
fn walk_limited(limited: &Limited) -> Result<Vec<String>, String> {
    let written = &limited.written;
    let [first, second] = limited.before;
    let [on_first, on_second, on_third] = limited.answers;
    let mut failures = Vec::new();
    for limit in first..second {
        let got = within(written, limit)?;
        let case = format!("reading 32 {} at a limit of {limit}", limited.case);
        failures.extend(differences(&case, &got, &row_wanted(on_first)?));
    }
    for limit in second..limited.all {
        // One end past the limit.
        let work = limit.saturating_add(1);
        failures.extend(walk_limit((limited.case, written), limit, on_second, work)?);
    }
    for limit in [limited.all, limited.all.saturating_add(1)] {
        failures.extend(walk_limit(
            (limited.case, written),
            limit,
            on_third,
            limited.all,
        )?);
    }
    Ok(failures)
}

#[test]
fn third_try_limit_cases() {
    let mut failures = Vec::new();
    for limited in &LIMITED {
        let found = walk_limited(limited);
        failures.extend(found.unwrap_or_else(|why| vec![format!("{}: {why}", limited.case)]));
    }
    finish(&failures);
}

#[test]
fn third_try_limit_with_a_try_without_a_way_cases() {
    // The first try is 4: two ends from the start; from the space the end, too wide, and once more
    // to keep it. The second and the third begin and find no line from the start, 3 each: 10.
    let only_first = Written {
        pieces: "b10 g2/1/0 s b30",
        widths: "30,20",
        settings: "loosest=1/2 extra=1",
    };
    let answer = [
        "2 end!over10",
        "5062500 1002056000000",
        "1002061062500",
        "flagged",
    ];
    let mut failures = Vec::new();
    for limit in 4_u64..12 {
        let work = limit.saturating_add(1).min(10);
        let case = "only the first try has a way";
        let found = walk_limit((case, &only_first), limit, answer, work);
        failures.extend(found.unwrap_or_else(|why| vec![why]));
    }
    // Neither try before has a way, so a limit passed anywhere is out of budget.
    let only_third = Written {
        pieces: "b1 g1/0/0 s b3 g1/0/0 s b4 r b8",
        widths: "10+0/1/0,10+0/1/0,30",
        settings: "loosest=1/2 extra=1",
    };
    failures.extend(walk_no_first_winner(&only_third).unwrap_or_else(|why| vec![why]));
    finish(&failures);
}

#[test]
fn third_try_work_cases() {
    let cases = [
        (
            "one width: the third try is not made and costs nothing, so 3, 1 and 3",
            "b10 g2/1/0 s b30",
            "30",
            7,
        ),
        (
            "two widths and no word too wide for either: the same",
            "b10 g2/1/0 s b30",
            "30,31",
            7,
        ),
        (
            "a word split at no charge, too wide for every width: the third try is not made. From the start the space and the last-resort break, whose line of 21 is too wide, 2; from the space that break and the end, 2; from the break the end, 1: 5, 1 and 5",
            "b1 s b20 r b20",
            "20",
            11,
        ),
        (
            "a word too wide for the second width alone, with no last-resort break in it: the third try is made, and costs what the second did: 4, 5 and 5",
            "b10 g2/1/0 s b30",
            "30,20",
            14,
        ),
    ];
    let mut failures = Vec::new();
    for (case, pieces, widths, want) in cases {
        let written = Written {
            pieces,
            widths,
            settings: "extra=1",
        };
        let got = whole_answer(&written).map(|answer| answer.work);
        expect(
            &mut failures,
            &format!("reading 38 {case}"),
            &got,
            &Ok(want),
        );
    }
    finish(&failures);
}

/// The method, the reason, the count of lines and the first piece not placed, when the room ends.
type Ended = (&'static str, Option<&'static str>, usize, Option<usize>);

/// That of `pieces` in `widths` with an extra give of 1.
fn ended(pieces: &str, widths: &str) -> Result<Ended, String> {
    let written = Written {
        pieces,
        widths,
        settings: "extra=1",
    };
    let answer = answer_to(&written, whole_parts(&written, AfterWidths::NoMoreRoom)?)?;
    let lines = answer.lines.len();
    Ok((answer.method, answer.fallback, lines, answer.rest))
}

#[test]
fn split_past_the_room_cases() {
    let mut failures = Vec::new();
    expect(
        &mut failures,
        "readings 36 38 line one, 5+1+4, splits the word of 12 and is given back: the reason stands",
        &ended("b5 g1/0/0 s b4 r b8 g1/0/0 s b21 g1/0/0 s b5", "10,30"),
        &Ok((
            "whole_paragraph",
            Some("fell_back_no_legal_answer"),
            2,
            Some(11),
        )),
    );
    expect(
        &mut failures,
        "readings 36 38 line three, 3+1+6, splits the word of 15 and two lines are given back: no reason",
        &ended("b20 g1/0/0 s b10 g1/0/0 s b3 g1/0/0 s b6 r b9", "20,10"),
        &Ok(("whole_paragraph", None, 2, Some(6))),
    );
    finish(&failures);
}
