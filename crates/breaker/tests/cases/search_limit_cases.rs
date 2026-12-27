//! The search's work limit, widths that mean the same, and the end of the room, under Exact
//! (task T16; decisions 9, 30, 36, 54 and 61; X1, X2, X4). The limits on pieces and on candidates
//! kept are in `search_long_cases.rs` and `search_scheme_cases.rs`.
//!
//! **The work limit** is tried on both sides without stating any count of work: a paragraph is
//! asked with the limit at its ceiling, and the work its answer reports becomes the next limit.
//! At that limit the answer is the same, since the search falls back only when it needs one more
//! unit; at one less it falls back.

use verity_breaker::exact::Exact;
use verity_breaker::piece::{AfterWidths, RequestParts, WayOfSearching};

use super::first_fit_reckoning::EndOfLine;
use super::request_text::{Written, fields, parts};
use super::seen::{AnswerSeen, Outcome, published, refused, run};
use super::whole_paragraph::{
    MOST_WORK, Wanted, answer_to, differences, fallen_back, lines_ending, wanted, whole_answer,
    whole_parts,
};
use super::{expect, finish};

/// Example C's words, in lines of the width given beside it.
const EXAMPLE_C: &str = "b30 g12/6/4 s b28 g12/6/4 s b26 g12/6/4 s b24 g12/6/4 s b30 g12/6/4 s b28 g12/6/4 s b26 g12/6/4 s b24 g12/6/4 s b20";

/// Example D's words.
const EXAMPLE_D: &str = "b30 g12/6/4 s b28 g12/6/4 s b26 g12/6/4 s b24 g12/6/4 s b22 g12/6/4 s b30 g12/6/4 s b26 g12/6/4 s b24";

/// Paragraphs the search answers when it has work enough: the case, the pieces, the widths and
/// the settings. The first has one legal set, so its last unit of work is a line judged; a judged
/// last line leaves candidates of several classes at the paragraph's end, so the last unit of the
/// one after example C may be a comparison.
const ANSWERED: [(&str, &str, &str, &str); 8] = [
    ("one legal set", "b10 s b10", "10", "-"),
    ("example C", EXAMPLE_C, "134", "-"),
    (
        "example C with the last line judged",
        EXAMPLE_C,
        "134",
        "last=judged",
    ),
    ("example D", EXAMPLE_D, "134,96,134", "-"),
    (
        "two sets at one total",
        "b8 h/0/2 b2 s b5 h/0/5 b3 s b4",
        "10",
        "-",
    ),
    (
        "a line with a tab",
        "b10 g5/5/2 s b10 s t b10 g5/5/2 s b20 g5/5/2 s b10 g5/5/2 s b15",
        "50",
        "tab=20",
    ),
    (
        "a word kept as an overrun, reading 34",
        "b8 g2/1/1 s b25 g2/1/1 s b8",
        "20",
        "-",
    ),
    (
        "a word split where a line reaches it, reading 37",
        "b8 g2/1/1 s b10 r b20 r b20 g2/2/1 s b8",
        "20",
        "-",
    ),
];

/// The answer to `written` for the whole paragraph with a work limit of `limit`.
fn answer_within(written: &Written<'_>, limit: u64) -> Result<AnswerSeen, String> {
    let asked = RequestParts {
        work_limit: limit,
        ..whole_parts(written, AfterWidths::LastRepeats)?
    };
    answer_to(written, asked)
}

/// The failures of one paragraph at its own work, at one unit less, and at limits of 0 and 1.
fn walk_work(case: &str, written: &Written<'_>) -> Result<Vec<String>, String> {
    let mut failures = Vec::new();
    let answer = answer_within(written, MOST_WORK)?;
    failures.extend(differences(case, &answer, &wanted(written)?));
    let work = answer.work;
    expect(
        &mut failures,
        &format!("decision 36 {case}: a limit of exactly the work it reports changes nothing"),
        &answer_within(written, work)?,
        &answer,
    );
    let less = work
        .checked_sub(1)
        .ok_or("the search reports no work at all")?;
    let fallback = fallen_back(written, "fell_back_out_of_budget")?;
    for limit in [less, 0, 1] {
        failures.extend(differences(
            &format!("decisions 9 30 36 {case}: a work limit of {limit}, too few"),
            &answer_within(written, limit)?,
            &fallback,
        ));
    }
    Ok(failures)
}

#[test]
fn work_limit_cases() {
    let mut failures = Vec::new();
    for (case, pieces, widths, settings) in ANSWERED {
        let written = Written {
            pieces,
            widths,
            settings,
        };
        match walk_work(case, &written) {
            Ok(found) => failures.extend(found),
            Err(why) => failures.push(format!("{case}: {why}")),
        }
    }
    finish(&failures);
}

/// The failures of a paragraph whose last width is written again `copies` more times.
fn walk_copies(case: &str, written: &Written<'_>, copies: usize) -> Result<Vec<String>, String> {
    let last = written.widths.rsplit(',').next().unwrap_or(written.widths);
    let mut widths = written.widths.to_owned();
    for _ in 0..copies {
        widths.push(',');
        widths.push_str(last);
    }
    let longer = Written {
        widths: &widths,
        ..*written
    };
    let once = whole_answer(written)?;
    let mut failures = Vec::new();
    expect(
        &mut failures,
        &format!(
            "decisions 36 54 {case}: {copies} more copies of the last width give the same answer and the same work"
        ),
        &whole_answer(&longer)?,
        &once,
    );
    expect(
        &mut failures,
        &format!(
            "decisions 36 54 {case}: {copies} more copies never cause a fallback at the limit that was enough"
        ),
        &answer_within(&longer, once.work)?,
        &once,
    );
    Ok(failures)
}

#[test]
fn repeated_width_cases() {
    let mut failures = Vec::new();
    for (case, pieces, widths, settings) in ANSWERED {
        let written = Written {
            pieces,
            widths,
            settings,
        };
        for copies in [1, 2, 300] {
            match walk_copies(case, &written, copies) {
                Ok(found) => failures.extend(found),
                Err(why) => failures.push(format!("{case}: {why}")),
            }
        }
    }
    finish(&failures);
}

/// The words 6, 3 and 3 with spaces of 1 that give nothing (the brief, section 6).
const SIX_THREE_THREE: &str = "b6 g1/0/0 s b3 g1/0/0 s b3";

/// One case of the room's end: the widths, the settings, the way of searching, then the lines
/// placed with their costs, and the first piece not placed.
struct Room {
    case: &'static str,
    widths: &'static str,
    settings: &'static str,
    way: WayOfSearching,
    lines: &'static [(EndOfLine, i128)],
    rest: Option<usize>,
}

/// The brief's table, one line of room, then its case of a second width. Its ragged give is given
/// as the standing give. Costs are the brief's, in ten-thousandths.
fn rooms() -> [Room; 6] {
    [
        Room {
            case: "the review's numbers: 6, then 3 3 at 368.96 beats 6 3, then 3 at 2,700, so one word is placed",
            widths: "10+0/10/0",
            settings: "-",
            way: WayOfSearching::WholeParagraph,
            lines: &[(EndOfLine::Break(2), 2_689_600)],
            rest: Some(3),
        },
        Room {
            case: "the headline numbers: 6, then 3 3 at 68.45, so one word is placed",
            widths: "10+0/10/0",
            settings: "line=1 last=judged",
            way: WayOfSearching::WholeParagraph,
            lines: &[(EndOfLine::Break(2), 547_600)],
            rest: Some(3),
        },
        Room {
            case: "the body numbers: 6 3, then 3 at 2,700 beats 64,128.76, so two words are placed",
            widths: "10+0/3/0",
            settings: "-",
            way: WayOfSearching::WholeParagraph,
            lines: &[(EndOfLine::Break(5), 1_000_000)],
            rest: Some(6),
        },
        Room {
            case: "first fit with the review's numbers takes as much as fits: two words",
            widths: "10+0/10/0",
            settings: "-",
            way: WayOfSearching::FirstFit,
            lines: &[(EndOfLine::Break(5), 1_000_000)],
            rest: Some(6),
        },
        Room {
            case: "widths 10 then 7: 6, then 3 3, and nothing is left over",
            widths: "10+0/10/0,7+0/7/0",
            settings: "-",
            way: WayOfSearching::WholeParagraph,
            lines: &[
                (EndOfLine::Break(2), 2_689_600),
                (EndOfLine::ParagraphEnd, 1_000_000),
            ],
            rest: None,
        },
        Room {
            case: "widths 10 then 3: 6 3, then 3, so the same first width gets another line",
            widths: "10+0/10/0,3+0/3/0",
            settings: "-",
            way: WayOfSearching::WholeParagraph,
            lines: &[
                (EndOfLine::Break(5), 1_000_000),
                (EndOfLine::ParagraphEnd, 26_000_000),
            ],
            rest: None,
        },
    ]
}

#[test]
fn room_end_cases() {
    let mut failures = Vec::new();
    for room in rooms() {
        let written = Written {
            pieces: SIX_THREE_THREE,
            widths: room.widths,
            settings: room.settings,
        };
        let ends: Vec<EndOfLine> = room.lines.iter().map(|(end, _)| *end).collect();
        let want = Wanted {
            lines: lines_ending(&ends),
            costs: Some(room.lines.iter().map(|(_, cost)| *cost).collect()),
            total: None,
            method: match room.way {
                WayOfSearching::FirstFit => "first_fit",
                WayOfSearching::WholeParagraph => "whole_paragraph",
            },
            fallback: None,
            rest: room.rest,
        };
        let case = format!("decision 61 {}", room.case);
        let asked = parts(&written).map(|parts| RequestParts {
            after: AfterWidths::NoMoreRoom,
            way_of_searching: room.way,
            ..parts
        });
        match asked.and_then(|asked| answer_to(&written, asked)) {
            Ok(got) => failures.extend(differences(&case, &got, &want)),
            Err(why) => failures.push(format!("{case}: {why}")),
        }
    }
    finish(&failures);
}

#[test]
fn imagined_paragraph_cases() {
    let cases = [
        ("the review's numbers", "10+0/10/0", "-", 3_689_600),
        (
            "the headline numbers",
            "10+0/10/0",
            "line=1 last=judged",
            684_500,
        ),
        ("the body numbers", "10+0/3/0", "-", 27_000_000),
    ];
    let mut failures = Vec::new();
    for (case, widths, settings, total) in cases {
        let written = Written {
            pieces: SIX_THREE_THREE,
            widths,
            settings,
        };
        expect(
            &mut failures,
            &format!("brief 6 {case}: the whole paragraph's total when the width repeats"),
            &whole_answer(&written).map(|answer| answer.total),
            &Ok(total),
        );
    }
    finish(&failures);
}

/// The outcome of a paragraph with no widths at all, followed by `after`.
fn without_widths(after: AfterWidths) -> Result<Outcome, String> {
    let written = Written {
        pieces: SIX_THREE_THREE,
        widths: "none",
        settings: "-",
    };
    let exact = Exact::new(fields(&written)?).map_err(|refusal| published(refusal).to_owned())?;
    Ok(run(whole_parts(&written, after)?, &exact))
}

#[test]
fn empty_width_list_cases() {
    let mut failures = Vec::new();
    let placed = |outcome: Outcome| outcome.map(|answer| (answer.lines.len(), answer.rest));
    expect(
        &mut failures,
        "decision 61 no widths, and the last is to repeat: no_widths, since nothing repeats",
        &without_widths(AfterWidths::LastRepeats).map(placed),
        &Ok(refused("no_widths")),
    );
    expect(
        &mut failures,
        "decision 61 no widths and no more room: no line is set, and the text stopped at piece 0",
        &without_widths(AfterWidths::NoMoreRoom).map(placed),
        &Ok(Ok((0, Some(0)))),
    );
    finish(&failures);
}
