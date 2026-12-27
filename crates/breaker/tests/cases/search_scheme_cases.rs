//! The cases of task T14 that need the whole-paragraph search, and the limit on candidates kept
//! (tasks T14 and T16; decisions 36, 53, 56, 58 and 63; the brief, sections 4, 4a and 6; readings
//! 11 and 13; X1, X2, X4). They run the search under `test_scheme.rs`'s schemes and
//! `search_scheme.rs`'s, and show that it keeps candidates apart by a memory it cannot read,
//! obeys "stop considering this start", never assumes that a total does not fall, and assumes no
//! unit. A line's cost under these schemes is its shortfall in units plus its break's charge, so
//! every cost here was added up by hand.

use verity_breaker::piece::{AfterWidths, BreakKind};
use verity_breaker::scheme::Scheme;

use super::first_fit_reckoning::{EndOfLine, FirstTry, ends_of, first_fit};
use super::request_text::{Written, parts};
use super::search_scheme::{Remembers, SearchScheme, TooLong, search_scheme};
use super::seen::{AnswerSeen, Outcome, refused, run};
use super::test_scheme::TestScheme;
use super::whole_paragraph::whole_parts;
use super::{expect, finish};

/// The test schemes' one try: a space and a typed hyphen.
const ALLOWS: [BreakKind; 2] = [BreakKind::Space, BreakKind::TypedHyphen];

/// The method and fallback reason of a paragraph the search answers.
const FOUND: (&str, Option<&str>) = ("whole_paragraph", None);

/// The method and fallback reason of a paragraph with no legal set.
const NO_LEGAL: (&str, Option<&str>) = ("first_fit", Some("fell_back_no_legal_answer"));

/// What a case compares: each line's end and cost, the total, and the method and fallback reason.
type Run = (
    Vec<(EndOfLine, i128)>,
    i128,
    (&'static str, Option<&'static str>),
);

/// The whole-paragraph outcome of `written` under `scheme`.
fn outcome_under(scheme: &dyn Scheme, written: &Written<'_>) -> Result<Outcome, String> {
    Ok(run(whole_parts(written, AfterWidths::LastRepeats)?, scheme))
}

/// The whole-paragraph answer to `written` under `scheme`.
fn answer_under(scheme: &dyn Scheme, written: &Written<'_>) -> Result<AnswerSeen, String> {
    outcome_under(scheme, written)?.map_err(|refusal| format!("refused as {refusal:?}"))
}

/// The run of an answer.
fn run_of(answer: &AnswerSeen) -> Run {
    let lines = answer.lines.iter().map(|line| (line.end, line.cost));
    (
        lines.collect(),
        answer.total,
        (answer.method, answer.fallback),
    )
}

/// The run a case expects, from its lines; the total is their costs' sum.
fn run_from(lines: &[(EndOfLine, i128)], outcome: (&'static str, Option<&'static str>)) -> Run {
    let total = lines.iter().map(|(_, cost)| cost).sum();
    (lines.to_vec(), total, outcome)
}

/// A line ending at the break point at `at`, costing `cost`.
const fn at(at: usize, cost: i128) -> (EndOfLine, i128) {
    (EndOfLine::Break(at), cost)
}

/// The last line, costing `cost`.
const fn last(cost: i128) -> (EndOfLine, i128) {
    (EndOfLine::ParagraphEnd, cost)
}

/// A paragraph in units, with the starting settings.
const fn plain<'a>(pieces: &'a str, widths: &'a str) -> Written<'a> {
    Written {
        pieces,
        widths,
        settings: "-",
    }
}

#[test]
fn unread_memory_cases() {
    // Two ways reach the hyphen at 5 in two lines of the same class: 1 then 5 costs 3 and has
    // ended both lines in hyphens; 3 then 5 costs 6 and has ended one. The next line fits only
    // b10, which ends at the break at 7.
    let hyphen_next = plain("b6 h/-3/0 b3 s b5 h b10 h b7", "10");
    let space_next = plain("b6 h/-3/0 b3 s b5 h b10 s b7", "10");
    let mut failures = Vec::new();
    for index in 0..4 {
        let scheme = search_scheme(Remembers::HyphensAt(index), TooLong::StopThisStart);
        let answer = |written: &Written<'_>| {
            let scheme: &SearchScheme = scheme.as_ref().map_err(Clone::clone)?;
            answer_under(scheme, written).map(|answer| run_of(&answer))
        };
        expect(
            &mut failures,
            &format!(
                "decision 53 the hyphen count in memory number {index}: a third hyphen in a row is not allowed, so only the dearer way can go on"
            ),
            &answer(&hyphen_next),
            &Ok(run_from(&[at(3, 1), at(5, 5), at(7, 0), last(3)], FOUND)),
        );
        expect(
            &mut failures,
            &format!(
                "decision 53 the hyphen count in memory number {index}: when the next line ends at a space, the cheaper way goes on"
            ),
            &answer(&space_next),
            &Ok(run_from(&[at(1, 1), at(5, 2), at(7, 0), last(3)], FOUND)),
        );
    }
    finish(&failures);
}

#[test]
fn every_way_over_the_hyphen_limit_falls_back() {
    let written = plain("b10 h b10 h b10 h b10", "10");
    let got = search_scheme(Remembers::HyphensAt(0), TooLong::StopThisStart)
        .and_then(|scheme| answer_under(&scheme, &written))
        .map(|answer| (answer.method, answer.fallback));
    let mut failures = Vec::new();
    expect(
        &mut failures,
        "decisions 53 58 every set ends three lines in a row in hyphens, past the limit of two: no legal answer",
        &got,
        &Ok(NO_LEGAL),
    );
    finish(&failures);
}

/// A case of a line too long: the pieces, the answer when the scheme stops the start, and the
/// answer when it only says no.
type Stopped = (&'static str, &'static str, Run, Run);

/// The cases of a line too long, each in lines of 10.
fn stopped_cases() -> [Stopped; 2] {
    [
        (
            "brief 4a the box 9, the hyphen of 2 and the box 1: the stop at the hyphen loses the perfect line, so no set is left",
            "b9 h/0/2 b1",
            run_from(&[last(0)], NO_LEGAL),
            run_from(&[last(0)], FOUND),
        ),
        (
            "brief 4a a word before them: the stop drops only the paragraph's start, so the start at 1 still answers",
            "b5 s b4 h/0/2 b1",
            run_from(&[at(1, 5), last(5)], FOUND),
            run_from(&[last(0)], FOUND),
        ),
    ]
}

#[test]
fn stop_this_start_cases() {
    let mut failures = Vec::new();
    for (case, pieces, stopped, not_stopped) in stopped_cases() {
        for (too_long, want) in [
            (TooLong::StopThisStart, stopped),
            (TooLong::No, not_stopped),
        ] {
            let got = search_scheme(Remembers::HyphensAt(0), too_long)
                .and_then(|scheme| answer_under(&scheme, &plain(pieces, "10")))
                .map(|answer| run_of(&answer));
            expect(
                &mut failures,
                &format!("{case}; the scheme answers {too_long:?}"),
                &got,
                &Ok(want),
            );
        }
    }
    finish(&failures);
}

/// A case of signed charges: the pieces, the width, and the lines with their costs.
type Signed = (
    &'static str,
    &'static str,
    &'static str,
    &'static [(EndOfLine, i128)],
);

const SIGNED: [Signed; 5] = [
    (
        "a reward of 1,000 makes two loose lines, at -980, beat one perfect line at nought",
        "b10 s/-1000/0 b10",
        "20",
        &[at(1, -990), last(10)],
    ),
    (
        "a way that costs 10 so far, more than a whole set at nought already found, still wins at -26 by a later reward",
        "b5 s b5 s/-50/6 b5",
        "15",
        &[at(1, 10), at(3, -46), last(10)],
    ),
    (
        "the same with a way at 19 that is reached only from the start at 1, after the whole set at nought is known: it wins at -56",
        "b5 s b5 s/0/11 b5 s/-90/15 b5",
        "20",
        &[at(1, 15), at(3, 4), at(5, -90), last(15)],
    ),
    (
        "two rewards at the published limit, -1,000,000 each",
        "b10 s/-1000000/0 b10 s/-1000000/0 b10",
        "30",
        &[at(1, -999_980), at(3, -999_980), last(20)],
    ),
    (
        "charges above nought: the break charged 3 is taken before the one charged 7",
        "b10 s/7/0 b10 s/3/0 b10",
        "20",
        &[at(3, 3), last(10)],
    ),
];

#[test]
fn signed_charge_cases() {
    let mut failures = Vec::new();
    for (case, pieces, width, lines) in SIGNED {
        let got = search_scheme(Remembers::HyphensAt(0), TooLong::No)
            .and_then(|scheme| answer_under(&scheme, &plain(pieces, width)))
            .map(|answer| run_of(&answer));
        expect(
            &mut failures,
            &format!("brief 4a decision 63 {case}"),
            &got,
            &Ok(run_from(lines, FOUND)),
        );
    }
    finish(&failures);
}

/// A paragraph counted in steps of 1,000 units and the same counted in units, then the lines with
/// their costs in units, and the outcome. The scheme takes at most 50 steps, or 50,000 units, for
/// a shortfall or a give.
type Stepped = (
    &'static str,
    Written<'static>,
    Written<'static>,
    &'static [(EndOfLine, i128)],
    (&'static str, Option<&'static str>),
);

const STEPPED: [Stepped; 3] = [
    (
        "the second break is charged 7, so the search ends line one at the first, where first fit would not; the whole paragraph on one line has a give of 60 steps, past 50, and is ruled out alone",
        Written {
            pieces: "b10 g5/30/0 s b10 g5/30/0 s/7/0 b10",
            widths: "45",
            settings: "step=1000/1",
        },
        Written {
            pieces: "b10000 g5000/30000/0 s b10000 g5000/30000/0 s/7/0 b10000",
            widths: "45000",
            settings: "-",
        },
        &[at(2, 35_000), last(20_000)],
        FOUND,
    ),
    (
        "with no charge the two sets of two lines tie at 55,000, and the later break wins",
        Written {
            pieces: "b10 g5/30/0 s b10 g5/30/0 s b10",
            widths: "45",
            settings: "step=1000/1",
        },
        Written {
            pieces: "b10000 g5000/30000/0 s b10000 g5000/30000/0 s b10000",
            widths: "45000",
            settings: "-",
        },
        &[at(5, 20_000), last(35_000)],
        FOUND,
    ),
    (
        "every first line falls short by more than 50 steps or is too long, so no set is legal",
        Written {
            pieces: "b10 g5/0/0 s b30 g5/0/0 s b70",
            widths: "100,90",
            settings: "step=1000/1",
        },
        Written {
            pieces: "b10000 g5000/0/0 s b30000 g5000/0/0 s b70000",
            widths: "100000,90000",
            settings: "-",
        },
        &[at(2, 90_000), at(5, 60_000), last(20_000)],
        NO_LEGAL,
    ),
];

#[test]
fn search_step_cases() {
    let mut failures = Vec::new();
    for (case, stepped, units, lines, outcome) in &STEPPED {
        for (name, written) in [("test-thousand", stepped), ("test-unit-most", units)] {
            let got = TestScheme::named(name)
                .and_then(|scheme| answer_under(&scheme, written))
                .map(|answer| run_of(&answer));
            expect(
                &mut failures,
                &format!("decision 63 reading 11 T14 {case}: under {name}"),
                &got,
                &Ok(run_from(lines, *outcome)),
            );
        }
    }
    finish(&failures);
}

#[test]
fn outside_declared_range_cases() {
    // Every line of this paragraph falls short by at least 97, and both schemes declare at most 5.
    let written = plain("b1 s b1", "100");
    let mut failures = Vec::new();
    for name in ["test-narrow-scores", "test-narrow-costs"] {
        let got = TestScheme::named(name)
            .and_then(|scheme| outcome_under(&scheme, &written))
            .map(|outcome| outcome.map(|answer| answer.total));
        expect(
            &mut failures,
            &format!(
                "reading 13 {name}: a number given back outside its declared range is scheme_range in the whole-paragraph search too"
            ),
            &got,
            &Ok(refused("scheme_range")),
        );
    }
    finish(&failures);
}

#[test]
fn try_that_never_succeeds_case() {
    // The brief does not name the reason when sets were found and the scheme still says no, so
    // only the method and the lines are held.
    let written = plain("b10 s b10", "10");
    let got = search_scheme(Remembers::HyphensAt(0), TooLong::No)
        .and_then(|scheme| {
            let scheme = SearchScheme {
                can_succeed: false,
                ..scheme
            };
            answer_under(&scheme, &written)
        })
        .map(|answer| {
            let ends: Vec<EndOfLine> = answer.lines.iter().map(|line| line.end).collect();
            (answer.method, ends)
        });
    let mut failures = Vec::new();
    expect(
        &mut failures,
        "brief 4a question 6 the scheme says what counts as success: when its last try fails, first fit sets the lines",
        &got,
        &Ok((
            "first_fit",
            vec![EndOfLine::Break(1), EndOfLine::ParagraphEnd],
        )),
    );
    finish(&failures);
}

/// `breaks` + 1 boxes of 1 with a space's break point between each two.
fn boxes_and_breaks(breaks: usize) -> String {
    let mut pieces = vec!["b1"];
    for _ in 0..breaks {
        pieces.extend(["s", "b1"]);
    }
    pieces.join(" ")
}

#[test]
fn candidate_limit_cases() {
    // In lines of 20 every set of breaks is legal. When every way is remembered, the ways that
    // reach break k are 2 to the power k - 1, so 14 breaks keep 16,383 candidates and as many
    // sets and one more, under 50,000 however they are counted, and 17 breaks keep 131,071, all
    // of them still able to go on. One unit for each line and each comparison is then under
    // 400,000, so the work limit is not what stops the search.
    let cases = [
        (
            "14 breaks, every way remembered: under the limit",
            14,
            Remembers::EveryLine,
            FOUND,
        ),
        (
            "17 breaks, every way remembered: past 50,000 candidates",
            17,
            Remembers::EveryLine,
            ("first_fit", Some("fell_back_out_of_budget")),
        ),
        (
            "17 breaks, only hyphens remembered: one candidate at each break",
            17,
            Remembers::HyphensAt(0),
            FOUND,
        ),
    ];
    let mut failures = Vec::new();
    for (case, breaks, remembers, outcome) in cases {
        let pieces = boxes_and_breaks(breaks);
        let written = plain(&pieces, "20");
        let first_try = FirstTry {
            allows: &ALLOWS,
            most: 137_438_953_472,
        };
        let reckoned = parts(&written)
            .and_then(|parts| first_fit(&parts, first_try).map(|lines| ends_of(&lines)));
        expect(
            &mut failures,
            &format!("T12 {case}: first fit sets one line, as the cheapest set does"),
            &reckoned,
            &Ok(Vec::new()),
        );
        let shortfall = i128::try_from(breaks)
            .ok()
            .and_then(|breaks| 19_i128.checked_sub(breaks))
            .unwrap_or(0);
        let got = search_scheme(remembers, TooLong::StopThisStart)
            .and_then(|scheme| answer_under(&scheme, &written))
            .map(|answer| run_of(&answer));
        expect(
            &mut failures,
            &format!("decision 36 {case}"),
            &got,
            &Ok(run_from(&[last(shortfall)], outcome)),
        );
    }
    finish(&failures);
}
