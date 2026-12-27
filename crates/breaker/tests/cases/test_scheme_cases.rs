//! Task T14, its first part: the search run through first fit under the test scheme of
//! `test_scheme.rs` (decision 63; the task list, section 4.3; readings 19 and 20; addenda 1 and 2;
//! X1, X2, X4). These show that the search assumes no unit, that a total may fall below nought,
//! that a scheme with no tries still sets every line, and that the setting follows the scheme's
//! own answer. The cases that need the whole-paragraph search come with the second order. The
//! declaration's refusals are rows of `fixtures/refusals.cases`.

use verity_breaker::piece::BreakKind;
use verity_numbers::rounding::Cause;

use super::exact_cases::declaration_of;
use super::first_fit_reckoning::{EndOfLine, FirstTry, Reckoned, first_fit};
use super::request_text::{Written, parts};
use super::seen::{
    AnswerSeen, Lost, Outcome, PlaceSeen, RefusalSeen, as_reckoned, refused, run, run_exact,
};
use super::test_scheme::{PLAIN, TestScheme};
use super::{expect, finish};

/// The test scheme's one try: a space and a typed hyphen.
const ALLOWS: [BreakKind; 2] = [BreakKind::Space, BreakKind::TypedHyphen];

/// The outcome of a written request under the test scheme called `name`.
fn under(name: &str, written: &Written<'_>) -> Result<Outcome, String> {
    let scheme = TestScheme::named(name)?;
    Ok(run(parts(written)?, &scheme))
}

/// Each line's first piece, end and cost, and the total: what two runs are compared on.
type Run = (Vec<(usize, EndOfLine, i128)>, i128);

/// The run of an answer.
fn run_of(answer: &AnswerSeen) -> Run {
    let lines = answer
        .lines
        .iter()
        .map(|line| (line.first, line.end, line.cost))
        .collect();
    (lines, answer.total)
}

/// A paragraph counted in steps of 1,000 units, the same counted in units, and the lines it
/// sets: each line's first piece, its end, and its cost, which is the line's shortfall in units,
/// worked by hand. The scheme declares at most 50 steps, or 50,000 units, for a shortfall or a
/// give, and a line past either is ruled out alone (reading 11; the brief, section 4).
type Stepped = (
    &'static str,
    Written<'static>,
    Written<'static>,
    &'static [(usize, EndOfLine, i128)],
);

/// The stepped paragraphs.
const STEPPED: [Stepped; 2] = [
    (
        "width 45: the whole paragraph would fall short by 5 with a give of 60, past 50, so the line ends one word sooner, short by 20",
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
        &[
            (0, EndOfLine::Break(5), 20_000),
            (6, EndOfLine::ParagraphEnd, 35_000),
        ],
    ),
    (
        "widths 100 then 90: every line that fits falls short by more than 50, so each line takes its first end, until the last falls short by 20",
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
        &[
            (0, EndOfLine::Break(2), 90_000),
            (3, EndOfLine::Break(5), 60_000),
            (6, EndOfLine::ParagraphEnd, 20_000),
        ],
    ),
];

/// The run of a written request under the test scheme called `name`.
fn run_under(name: &str, written: &Written<'_>) -> Result<Result<Run, RefusalSeen>, String> {
    under(name, written).map(|outcome| outcome.map(|answer| run_of(&answer)))
}

#[test]
fn step_cases() {
    let mut failures = Vec::new();
    for (case, stepped, units, lines) in &STEPPED {
        let total = lines.iter().map(|(_, _, cost)| cost).sum();
        let want: Run = (lines.to_vec(), total);
        let name = format!("decision 63 reading 11 T14 {case}: counted in steps of 1,000");
        expect(
            &mut failures,
            &name,
            &run_under("test-thousand", stepped),
            &Ok(Ok(want.clone())),
        );
        let name = format!(
            "decision 63 reading 11 T14 {case}: counted in units, under a scheme declaring one unit, the same"
        );
        expect(
            &mut failures,
            &name,
            &run_under("test-unit-most", units),
            &Ok(Ok(want)),
        );
    }
    finish(&failures);
}

#[test]
fn step_reckoning_cases() {
    let mut failures = Vec::new();
    for (case, stepped, _, lines) in &STEPPED {
        let first_try = FirstTry {
            allows: &ALLOWS,
            most: 50,
        };
        let reckoned = parts(stepped).and_then(|parts| first_fit(&parts, first_try));
        let got: Result<Vec<(usize, EndOfLine)>, String> =
            reckoned.map(|lines| lines.iter().map(|line| (line.first, line.end)).collect());
        let want: Vec<(usize, EndOfLine)> =
            lines.iter().map(|(first, end, _)| (*first, *end)).collect();
        expect(
            &mut failures,
            &format!("T12 {case}: the reckoning agrees in steps"),
            &got,
            &Ok(want),
        );
    }
    finish(&failures);
}

#[test]
fn step_differs_cases() {
    let mut failures = Vec::new();
    let wrong_step = Written {
        pieces: "b10",
        widths: "100",
        settings: "-",
    };
    expect(
        &mut failures,
        "guide s2 declaration a request in one unit, under a scheme declaring 1,000, is step_differs before any work",
        &under("test-thousand", &wrong_step).map(|outcome| outcome.map(|_| ())),
        &Ok(refused("step_differs")),
    );
    finish(&failures);
}

#[test]
fn signed_total_cases() {
    let cases: [(&str, &str, Run); 3] = [
        (
            "brief 4a signed charges: two rewards of 7 give a total of -14, never held at nought",
            "b10 s/-7/0 b10 s/-7/0 b10",
            (
                vec![
                    (0, EndOfLine::Break(1), -7),
                    (2, EndOfLine::Break(3), -7),
                    (4, EndOfLine::ParagraphEnd, 0),
                ],
                -14,
            ),
        ),
        (
            "brief 4a a reward of 7 and a charge of 3 give -4",
            "b10 s/-7/0 b10 s/3/0 b10",
            (
                vec![
                    (0, EndOfLine::Break(1), -7),
                    (2, EndOfLine::Break(3), 3),
                    (4, EndOfLine::ParagraphEnd, 0),
                ],
                -4,
            ),
        ),
        (
            "brief 4a A2 two rewards at the published limit give -2,000,000",
            "b10 s/-1000000/0 b10 s/-1000000/0 b10",
            (
                vec![
                    (0, EndOfLine::Break(1), -1_000_000),
                    (2, EndOfLine::Break(3), -1_000_000),
                    (4, EndOfLine::ParagraphEnd, 0),
                ],
                -2_000_000,
            ),
        ),
    ];
    let mut failures = Vec::new();
    for (case, pieces, want) in cases {
        let written = Written {
            pieces,
            widths: "10",
            settings: "-",
        };
        let got = under("test", &written).map(|outcome| outcome.map(|answer| run_of(&answer)));
        expect(&mut failures, case, &got, &Ok(Ok(want)));
    }
    finish(&failures);
}

/// The lines T12 reckons for `written` under a try allowing `allows`, and the build's under the
/// test scheme called `name`.
fn lines_both(
    name: &str,
    written: &Written<'_>,
    allows: &[BreakKind],
) -> Result<(Vec<Reckoned>, Vec<Reckoned>), String> {
    let reckoned = first_fit(
        &parts(written)?,
        FirstTry {
            allows,
            most: 137_438_953_472,
        },
    )?;
    let answer = under(name, written)?.map_err(|refusal| format!("refused as {refusal:?}"))?;
    Ok((as_reckoned(&answer), reckoned))
}

#[test]
fn reading_cases() {
    let cases: [(&str, &str, &str, &str, &[BreakKind]); 4] = [
        (
            "decision 63 T14 a fil stretch is read, not refused, and first fit's lines are T12's",
            "test",
            "b10 g5/0/0/7/0/0 s b10 g5/5/0 s b90",
            "100",
            &ALLOWS,
        ),
        (
            "reading 19 a scheme with no tries: the one line ends at the paragraph's end",
            "test-no-tries",
            "b10 g5/5/0 s b10 g5/5/0 s b10",
            "100",
            &[],
        ),
        (
            "reading 19 a scheme with no tries: a line too wide is an overrun at the paragraph's end",
            "test-no-tries",
            "b10 g5/5/0 s b10 g5/5/0 s b10",
            "25",
            &[],
        ),
        (
            "reading 19 a scheme with no tries: last-resort points are still used for a word too wide",
            "test-no-tries",
            "b10 r b10 r b10",
            "25",
            &[],
        ),
    ];
    let mut failures = Vec::new();
    for (case, name, pieces, widths, allows) in cases {
        let written = Written {
            pieces,
            widths,
            settings: "-",
        };
        let got = lines_both(name, &written, allows).map(|(built, reckoned)| built == reckoned);
        expect(&mut failures, case, &got, &Ok(true));
    }
    finish(&failures);
}

#[test]
fn paragraph_end_charge_cases() {
    let cases = [
        (
            "reading 20 a line ending at the paragraph's end is handed a charge of nought: it costs its score, 0",
            "b10",
            0,
        ),
        (
            "reading 20 the same with a shortfall of 5: it costs 5",
            "b5",
            5,
        ),
    ];
    let mut failures = Vec::new();
    for (case, pieces, want) in cases {
        let written = Written {
            pieces,
            widths: "10",
            settings: "-",
        };
        let got = under("test", &written)
            .map(|outcome| outcome.map(|answer| (answer.lines.len(), answer.total)));
        expect(&mut failures, case, &got, &Ok(Ok((1, want))));
    }
    finish(&failures);
}

/// The places of line `index`, under the test scheme or under Exact.
fn places_under(
    scheme: &str,
    written: &Written<'_>,
    index: usize,
) -> Result<Option<Vec<PlaceSeen>>, String> {
    let outcome = if scheme == "exact" {
        run_exact(written)?
    } else {
        under(scheme, written)?
    };
    let answer = outcome.map_err(|refusal| format!("refused as {refusal:?}"))?;
    Ok(answer.lines.get(index).map(|line| line.places.clone()))
}

/// A place with nothing shared.
const fn natural(natural: i64) -> PlaceSeen {
    PlaceSeen {
        natural,
        shared: None,
    }
}

/// A place with `shared` of the shortfall shared out before it, nothing lost.
const fn shared(natural: i64, shared: i64) -> PlaceSeen {
    PlaceSeen {
        natural,
        shared: Some((shared, Lost::Exact(0, 1), Cause::LinePlace)),
    }
}

/// A stretched line that is not the last, falling short by 10 with one glue piece that takes
/// room.
const FIRST: Written<'static> = Written {
    pieces: "b30 g10/10/0 b30 g10/10/0 s b50",
    widths: "80",
    settings: "-",
};

/// A paragraph whose last line falls short by 10, with one glue piece that takes room.
const LAST: Written<'static> = Written {
    pieces: "b30 g10/5/3 s b30 g10/10/0 b30",
    widths: "80",
    settings: "-",
};

/// Each setting case: its name, the scheme, the request, the line, and its places.
type Setting = (
    &'static str,
    &'static str,
    Written<'static>,
    usize,
    &'static [PlaceSeen],
);

/// The setting cases, worked by hand: under the test scheme only the last line shares its
/// shortfall; under Exact only a free last line that falls short does not.
const SETTINGS: [Setting; 4] = [
    (
        "addendum 1 the test scheme sets a stretched line that is not the last at its natural width",
        "test",
        FIRST,
        0,
        &[
            natural(0),
            natural(30),
            natural(40),
            natural(70),
            natural(70),
            natural(70),
        ],
    ),
    (
        "addendum 1 Exact shares the same line's shortfall of 10",
        "exact",
        FIRST,
        0,
        &[
            shared(0, 0),
            shared(30, 0),
            shared(40, 10),
            shared(70, 10),
            shared(70, 10),
            shared(70, 10),
        ],
    ),
    (
        "addendum 1 the test scheme shares its last line's shortfall of 10",
        "test",
        LAST,
        1,
        &[shared(0, 0), shared(30, 0), shared(40, 10), shared(70, 10)],
    ),
    (
        "addendum 1 reading 8 Exact sets the same free last line at its natural width",
        "exact",
        LAST,
        1,
        &[natural(0), natural(30), natural(40), natural(70)],
    ),
];

#[test]
fn own_setting_cases() {
    let mut failures = Vec::new();
    for (case, scheme, written, line, want) in &SETTINGS {
        let got = places_under(scheme, written, *line);
        expect(&mut failures, case, &got, &Ok(Some(want.to_vec())));
    }
    finish(&failures);
}

#[test]
fn test_declaration_cases() {
    let mut failures = Vec::new();
    let plain = TestScheme::new(PLAIN).map(|scheme| declaration_of(&scheme));
    let want = (
        "test",
        (1, 1),
        137_438_953_472,
        "read",
        (-1_000_000, 1_000_000),
        PLAIN.scores,
        PLAIN.costs,
        None,
    );
    expect(
        &mut failures,
        "decision 63 the test scheme's declaration is read through the trait",
        &plain,
        &Ok(want),
    );
    finish(&failures);
}
