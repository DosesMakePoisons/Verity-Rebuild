//! Exact's second try, and the lines addendum 4 lets the search keep or split (readings 30 to 37;
//! decisions 35 and 36; X1, X2, X4). Its third try (reading 38) is in `third_try_cases.rs`. The
//! lines and costs of paragraphs that need a second try are rows of
//! `fixtures/whole_paragraph.cases`. Here are Exact's tries and its answer to `may_improve`, read
//! through the trait; the work limit on both sides of a second try; what is said when the room
//! ends before a line with a finding; and the places of lines the whole-paragraph search sets.
//! `improve_cases.rs` asks the same questions under another scheme.

use verity_breaker::piece::{AfterWidths, RequestParts};
use verity_breaker::scheme::{Cost, Scheme, Score, WayOfBreaking};

use super::exact_cases::exact_with;
use super::first_fit_reckoning::{FindingSeen, kind_number};
use super::request_text::Written;
use super::seen::{AnswerSeen, PlaceSeen};
use super::setting_cases::place_of;
use super::whole_paragraph::{
    MOST_WORK, answer_to, differences, fallen_back, wanted, whole_answer, whole_parts,
};
use super::{expect, finish};

/// The method and fallback reason of an answer with nothing to report.
const FOUND: (&str, Option<&str>) = ("whole_paragraph", None);

/// Those of an answer of the search's in which a line carries a finding (reading 36).
const FLAGGED: (&str, Option<&str>) = ("whole_paragraph", Some("fell_back_no_legal_answer"));

/// A try as a case compares it: the kinds it allows, by number and in order, the give it adds and
/// what it charges for a split.
type TrySeen = (Vec<u8>, i64, Option<i128>);

/// Exact's tries.
fn tries_of(settings: &str) -> Result<Vec<TrySeen>, String> {
    let exact = exact_with(settings)?;
    let tries = exact.tries().iter().map(|one_try| {
        let mut kinds: Vec<u8> = one_try.allows.iter().copied().map(kind_number).collect();
        kinds.sort_unstable();
        let charge = one_try.split_charge.map(|charge| charge.0);
        (kinds, one_try.added.count(), charge)
    });
    Ok(tries.collect())
}

/// The three tries of Exact with an extra give of 7, the third charging `charge` for a split.
fn with_three(charge: i128) -> Vec<TrySeen> {
    let kinds = || vec![0, 1];
    vec![
        (kinds(), 0, None),
        (kinds(), 7, None),
        (kinds(), 7, Some(charge)),
    ]
}

#[test]
fn exact_second_try_cases() {
    let mut failures = Vec::new();
    let cases = [
        ("extra=0", vec![(vec![0, 1], 0, None)]),
        // Half of (1,000 + 1,000,000) squared.
        ("extra=7", with_three(501_000_500_000)),
        // Half of (700 + 4,219) squared, 24,196,561, rounded down.
        ("loosest=3/4 line=7 extra=7", with_three(12_098_280)),
    ];
    for (settings, want) in cases {
        expect(
            &mut failures,
            &format!("readings 31 38 Exact's tries under `{settings}`"),
            &tries_of(settings),
            &Ok(want),
        );
    }
    finish(&failures);
}

/// What Exact under `settings` answers to `may_improve` after its first try, for a winner whose
/// highest score is `worst`.
fn may_improve(settings: &str, worst: i64) -> Result<bool, String> {
    let exact = exact_with(settings)?;
    let first_try = exact.tries().first().ok_or("Exact makes no try")?;
    let winner = WayOfBreaking {
        total: Cost(0),
        lines: 1,
        route: &[],
        worst: Score(worst),
    };
    Ok(exact.may_improve(first_try, &winner))
}

#[test]
fn exact_may_improve_cases() {
    let mut failures = Vec::new();
    let cases = [
        ("extra=7", 999_999, false),
        ("extra=7", 1_000_000, true),
        ("loosest=3/2 extra=7", 33_749, false),
        ("loosest=3/2 extra=7", 33_750, true),
        ("extra=7", 0, false),
    ];
    for (settings, worst, want) in cases {
        expect(
            &mut failures,
            &format!("readings 32 33 `{settings}`, a winner whose worst score is {worst}"),
            &may_improve(settings, worst),
            &Ok(want),
        );
    }
    finish(&failures);
}

/// Paragraphs whose first try ends with a ruined line: the case, the pieces and the widths.
const RUINED: [(&str, &str, &str); 3] = [
    (
        "the second try moves both breaks",
        "b2 g2/1/0 s b20 g2/1/0 s b8 g2/1/0 s b20 g2/1/0 s b8",
        "30",
    ),
    (
        "a ruined line before an overrun",
        "b10 g2/1/0 s b10 g2/1/0 s b40",
        "30",
    ),
    (
        "a word split partway along a ruined line",
        "b2 g2/1/0 s b8 r b30",
        "30",
    ),
];

/// The answer to `pieces` in `widths` with an extra give of `extra` and a work limit of `limit`.
fn answer_within(
    (pieces, widths): (&str, &str),
    extra: i64,
    limit: u64,
) -> Result<AnswerSeen, String> {
    let settings = format!("extra={extra}");
    let written = Written {
        pieces,
        widths,
        settings: &settings,
    };
    let asked = RequestParts {
        work_limit: limit,
        ..whole_parts(&written, AfterWidths::LastRepeats)?
    };
    answer_to(&written, asked)
}

/// The failures of one ruined paragraph on both sides of the work its two tries need.
fn walk_ruined(case: &str, paragraph: (&str, &str)) -> Result<Vec<String>, String> {
    let once = Written {
        pieces: paragraph.0,
        widths: paragraph.1,
        settings: "-",
    };
    let twice = Written {
        settings: "extra=10",
        ..once
    };
    let mut failures = Vec::new();
    let first = whole_answer(&once)?;
    let second = whole_answer(&twice)?;
    failures.extend(differences(
        &format!("{case}: one try"),
        &first,
        &wanted(&once)?,
    ));
    failures.extend(differences(
        &format!("{case}: two tries"),
        &second,
        &wanted(&twice)?,
    ));
    expect(
        &mut failures,
        &format!("reading 32 {case}: a limit of exactly the work of both tries changes nothing"),
        &answer_within(paragraph, 10, second.work)?,
        &second,
    );
    let at_first = first.work;
    let less = second.work.saturating_sub(1);
    for limit in [less, at_first.saturating_add(1), at_first] {
        let stands = answer_within(paragraph, 10, limit)?;
        failures.extend(differences(
            &format!("reading 32 {case}: at a limit of {limit} the second try goes past it, so the first winner stands"),
            &stands,
            &wanted(&once)?,
        ));
        // Every end here is one unit, so the work done is one unit past the limit.
        expect(
            &mut failures,
            &format!("addendum 4 {case}: at a limit of {limit} the work of both tries is reported"),
            &stands.work,
            &limit.saturating_add(1),
        );
    }
    failures.extend(differences(
        &format!(
            "reading 36 {case}: one unit under the first try's own work, first fit sets it all"
        ),
        &answer_within(paragraph, 10, at_first.saturating_sub(1))?,
        &fallen_back(&twice, "fell_back_out_of_budget")?,
    ));
    Ok(failures)
}

#[test]
fn second_try_limit_cases() {
    let mut failures = Vec::new();
    for (case, pieces, widths) in RUINED {
        match walk_ruined(case, (pieces, widths)) {
            Ok(found) => failures.extend(found),
            Err(why) => failures.push(format!("{case}: {why}")),
        }
    }
    finish(&failures);
}

#[test]
fn work_when_the_first_winner_stands_cases() {
    // An end whose line holds a tab counts one unit and one more for each piece of the line. From
    // the start the space is 1 and the paragraph's end 1 + 5; from the tab the paragraph's end
    // is 1 + 2. So the first try is 10, and the second runs through 11 as it begins, then 12, 18
    // and 21.
    let limits = [
        (10, 11),
        (11, 12),
        (12, 18),
        (17, 18),
        (18, 21),
        (20, 21),
        (21, 21),
    ];
    let mut failures = Vec::new();
    for (limit, want) in limits {
        let written = Written {
            pieces: "b10 g2/1/0 s t b15",
            widths: "30",
            settings: "tab=10 extra=10",
        };
        let got = whole_parts(&written, AfterWidths::LastRepeats)
            .map(|parts| RequestParts {
                work_limit: limit,
                ..parts
            })
            .and_then(|asked| answer_to(&written, asked))
            .map(|answer| (answer.method, answer.work));
        expect(
            &mut failures,
            &format!("addendum 4 at a limit of {limit} the work reported is all the work done"),
            &got,
            &Ok(("whole_paragraph", want)),
        );
    }
    finish(&failures);
}

#[test]
fn second_try_past_the_limit_with_no_first_winner_case() {
    let written = Written {
        pieces: "b10 g2/2/1 s b10 g2/2/1 s b10 g2/2/1 s b10",
        widths: "30+0/1/0",
        settings: "loosest=1/2 extra=40",
    };
    let mut failures = Vec::new();
    match walk_no_first_winner(&written) {
        Ok(found) => failures.extend(found),
        Err(why) => failures.push(why),
    }
    finish(&failures);
}

/// The failures of a paragraph whose first try has no way, at the work of both tries and at every
/// smaller limit.
///
/// Used by: this file; `third_try_cases.rs`, where the second try has no way either.
pub(crate) fn walk_no_first_winner(written: &Written<'_>) -> Result<Vec<String>, String> {
    let within = |limit: u64| {
        let asked = RequestParts {
            work_limit: limit,
            ..whole_parts(written, AfterWidths::LastRepeats)?
        };
        answer_to(written, asked)
    };
    let both = within(MOST_WORK)?;
    let mut failures = differences("readings 31 32 both tries", &both, &wanted(written)?);
    let out_of_budget = fallen_back(written, "fell_back_out_of_budget")?;
    for limit in 0..both.work {
        failures.extend(differences(
            &format!("addendum 4 the first try has no way and a limit of {limit} is passed: out of budget"),
            &within(limit)?,
            &out_of_budget,
        ));
    }
    Ok(failures)
}

#[test]
fn work_of_the_new_rules_cases() {
    let cases = [
        (
            "reading 34 one box too wide has one end, walked once and then again to choose it",
            "b12",
            "10",
            "-",
            2,
        ),
        (
            "reading 37 a word split once: two ends from its start and one from the split, a unit each",
            "b20 r b20",
            "20",
            "-",
            3,
        ),
        (
            "reading 37 the last-resort break of an ordinary word costs nothing: one end from its start",
            "b10 r b10",
            "20",
            "-",
            1,
        ),
        (
            "one try: two ends from its start and one from the break",
            "b10 g2/1/0 s b30",
            "30",
            "-",
            3,
        ),
        (
            "reading 32 decision 36 the same with a second try: 3, 1 for beginning it, and 3 again",
            "b10 g2/1/0 s b30",
            "30",
            "extra=10",
            7,
        ),
    ];
    let mut failures = Vec::new();
    for (case, pieces, widths, settings, want) in cases {
        let written = Written {
            pieces,
            widths,
            settings,
        };
        let got = whole_answer(&written).map(|answer| answer.work);
        expect(&mut failures, case, &got, &Ok(want));
    }
    finish(&failures);
}

/// The method and reason, the findings of each line and the first piece not placed, of a
/// paragraph whose room ends after its widths.
type Ended = (
    (&'static str, Option<&'static str>),
    Vec<Vec<FindingSeen>>,
    Option<usize>,
);

/// That of `b30 b40 b30` in lines of `widths`.
fn ended(widths: &str) -> Result<Ended, String> {
    let written = Written {
        pieces: "b30 g2/1/1 s b40 g2/1/1 s b30",
        widths,
        settings: "-",
    };
    let answer = answer_to(&written, whole_parts(&written, AfterWidths::NoMoreRoom)?)?;
    let findings = answer.lines.iter().map(|line| line.findings.clone());
    Ok((
        (answer.method, answer.fallback),
        findings.collect(),
        answer.rest,
    ))
}

#[test]
fn finding_past_the_room_cases() {
    let mut failures = Vec::new();
    expect(
        &mut failures,
        "decision 61 reading 36 the overrun is on line two and one line is given back: nothing to report",
        &ended("30"),
        &Ok((FOUND, vec![vec![]], Some(3))),
    );
    expect(
        &mut failures,
        "decision 61 reading 36 with two lines given back the overrun is one of them, and the reason stands",
        &ended("30,30"),
        &Ok((
            FLAGGED,
            vec![vec![], vec![FindingSeen::Overrun(10)]],
            Some(6),
        )),
    );
    finish(&failures);
}

/// The places of a paragraph's first line, set by the whole-paragraph search: the case, the
/// pieces, the widths, the settings and the places, written as in `fixtures/places.cases`.
const PLACES: [(&str, &str, &str, &str, &str); 6] = [
    (
        "decision 35 readings 10 28 a line squeezed by 3: its space shrinks by 6 and the standing give by 3, so the space gives 2 and the standing give, after the last piece, gives 1",
        "b40 g10/5/6 s b50 g10/5/6 s b30",
        "100+3/0/3",
        "-",
        "0+0~0/1 40+0~0/1 50+-2~0/1 50+-2~0/1 100+-2~0/1 100+-2~0/1 103+-3~0/1",
    ),
    (
        "reading 32 a line of the second try: its space of stretch 1 takes all 8, and the added give of 10 takes none",
        "b10 g2/1/1 s b10 g2/2/1 s b30",
        "30",
        "extra=10",
        "0+0~0/1 10+0~0/1 12+8~0/1 12+8~0/1 22+8~0/1 22+8~0/1 22+8~0/1",
    ),
    (
        "readings 10 32 a lone word of the second try has no give but the added, so it is set at its natural width",
        "b10 g2/1/0 s b30",
        "30",
        "extra=10",
        "0 10 10 10",
    ),
    (
        "reading 30 a line of words joined by rigid spaces is set at its natural width",
        "b10 g2/0/0 s b10 g2/0/0 s b10 g2/0/0 s b10",
        "30",
        "-",
        "0 10 12 12 22 22 22",
    ),
    (
        "reading 34 a line kept as an overrun is set at its natural width, its shrink unused",
        "b20 g3/1/2 b20 g2/1/1 s b30",
        "30",
        "-",
        "0 20 23 43 43 43",
    ),
    (
        "reading 37 a line that splits a word shares its shortfall of 2 like any other",
        "b8 g2/1/1 s b8 r b20",
        "20",
        "-",
        "0+0~0/1 8+0~0/1 10+2~0/1 10+2~0/1 18+2~0/1 18+2~0/1",
    ),
];

#[test]
fn whole_paragraph_places_cases() {
    let mut failures = Vec::new();
    for (case, pieces, widths, settings, places) in PLACES {
        let written = Written {
            pieces,
            widths,
            settings,
        };
        let want: Option<Vec<PlaceSeen>> = places.split(' ').map(place_of).collect();
        let got = whole_answer(&written)
            .map(|answer| answer.lines.first().map(|line| line.places.clone()));
        expect(&mut failures, case, &got, &Ok(want));
    }
    finish(&failures);
}
