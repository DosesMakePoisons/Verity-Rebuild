//! The setting of a chosen line: its places and their losses (task T13; the task list, the last
//! paragraph of 4.4, as addendum 1 opens it; decision 35; guide N3; readings 8, 10, 16 and 28;
//! X1, X2, X4). The rows are in `fixtures/places.cases`, each place worked by hand. On every row
//! two properties of reading 16 are held as well: a line set at its natural width has nothing
//! shared, and a line whose shortfall is shared ends with the whole shortfall, nothing lost,
//! under `line_place`. Then the same paragraph under a free and a judged last line (addendum 1),
//! and a stretched line held to Numbers' own sharing (addendum 2).

use verity_numbers::length::Length;
use verity_numbers::line;
use verity_numbers::rounding::Cause;

use super::request_text::Written;
use super::seen::{AnswerSeen, Lost, PlaceSeen, lost_of, run_exact};
use super::{expect, finish};

const ROWS: &str = include_str!("../fixtures/places.cases");

/// A shared place as a case compares it: its count of units, what it lost, and its cause; or
/// nothing shared.
type SharedPlace = Option<(i64, Lost, Cause)>;

/// A place a row writes: `40`, or `40+3~1/2`.
pub(crate) fn place_of(text: &str) -> Option<PlaceSeen> {
    let Some((natural, shared)) = text.split_once('+') else {
        return Some(PlaceSeen {
            natural: text.parse().ok()?,
            shared: None,
        });
    };
    let (result, lost) = shared.split_once('~')?;
    let (top, bottom) = lost.split_once('/')?;
    let lost = Lost::Exact(top.parse().ok()?, bottom.parse().ok()?);
    let shared = Some((result.parse().ok()?, lost, Cause::LinePlace));
    Some(PlaceSeen {
        natural: natural.parse().ok()?,
        shared,
    })
}

/// The answer for a written request under Exact, or why there is none.
fn answer_of(written: &Written<'_>) -> Result<AnswerSeen, String> {
    run_exact(written)?.map_err(|refusal| format!("refused as {refusal:?}"))
}

/// The places of line `index` of the answer.
fn places_of(answer: &AnswerSeen, index: usize) -> Option<Vec<PlaceSeen>> {
    answer.lines.get(index).map(|line| line.places.clone())
}

/// Reading 16's two properties of a line's places.
fn properties(case: &str, places: &[PlaceSeen]) -> Vec<String> {
    let mut failures = Vec::new();
    let shared: Vec<bool> = places.iter().map(|place| place.shared.is_some()).collect();
    let all_or_none =
        shared.iter().all(|is_shared| *is_shared) || shared.iter().all(|is_shared| !*is_shared);
    expect(
        &mut failures,
        &format!("{case}: reading 16 every place is shared or none is"),
        &all_or_none,
        &true,
    );
    if let Some(Some((_, lost, cause))) = places.last().map(|place| place.shared) {
        let name =
            format!("{case}: reading 16 the last shared place loses nothing, under line_place");
        expect(
            &mut failures,
            &name,
            &(lost, cause),
            &(Lost::Exact(0, 1), Cause::LinePlace),
        );
    }
    failures
}

#[test]
fn places_table_cases() {
    let mut failures = Vec::new();
    let rows = ROWS
        .lines()
        .map(str::trim)
        .filter(|row| !row.is_empty() && !row.starts_with('#'));
    for text in rows {
        let columns: Vec<&str> = text.split(" | ").collect();
        let [case, pieces, widths, settings, index, places] = columns.as_slice() else {
            failures.push(format!("{text}: the row cannot be read"));
            continue;
        };
        let written = Written {
            pieces,
            widths,
            settings,
        };
        let want: Option<Vec<PlaceSeen>> = places.split_whitespace().map(place_of).collect();
        let got = answer_of(&written)
            .map(|answer| index.parse().ok().and_then(|at| places_of(&answer, at)));
        if let Ok(Some(got)) = &got {
            failures.extend(properties(case, got));
        }
        expect(&mut failures, case, &got, &Ok(want));
    }
    finish(&failures);
}

/// The paragraph of addendum 1: one line whose strain is above nought but whose badness rounds to
/// nought, and example A, whose last line is a lone word.
const FREE_AND_JUDGED: [(&str, &str); 2] = [
    ("b40 g10/100/0 b40", "91"),
    (
        "b30 g10/5/3 s b30 g10/5/3 s b30 g10/5/3 s b30 g10/5/3 s b30 g10/5/3 s b30",
        "200",
    ),
];

/// An answer's breaks and its work, as two runs are compared.
fn breaks_and_work(answer: &AnswerSeen) -> (Vec<usize>, u64) {
    (
        answer.lines.iter().map(|line| line.first).collect(),
        answer.work,
    )
}

#[test]
fn free_and_judged_cases() {
    let mut failures = Vec::new();
    for (pieces, widths) in FREE_AND_JUDGED {
        let free = answer_of(&Written {
            pieces,
            widths,
            settings: "-",
        });
        let judged = answer_of(&Written {
            pieces,
            widths,
            settings: "last=judged",
        });
        let name = format!(
            "addendum 1 field 12 `{pieces}` has the same breaks and the same work, free or judged"
        );
        expect(
            &mut failures,
            &name,
            &free.map(|answer| breaks_and_work(&answer)),
            &judged.map(|answer| breaks_and_work(&answer)),
        );
    }
    finish(&failures);
}

#[test]
fn numbers_sharing_cases() {
    let mut failures = Vec::new();
    let written = Written {
        pieces: "b30 g10/5/3 s b30 g10/5/3 s b30 g10/5/3 s b30 g10/5/3 s b30 g10/5/3 s b30",
        widths: "200",
        settings: "-",
    };
    // The places after each of the four glue pieces that take room: pieces 2, 5, 8 and 11.
    let got: Result<Vec<SharedPlace>, String> = answer_of(&written).map(|answer| {
        let places = places_of(&answer, 0).unwrap_or_default();
        [2_usize, 5, 8, 11]
            .iter()
            .map(|at| places.get(*at).and_then(|place| place.shared))
            .collect()
    });
    let want: Result<Vec<SharedPlace>, String> = Length::new(10)
        .map_err(|refusal| refusal.name().to_owned())
        .and_then(|shortfall| {
            line::share_by_weights(shortfall, &[5, 5, 5, 5])
                .map_err(|refusal| refusal.name().to_owned())
        })
        .map(|shared| {
            shared
                .iter()
                .map(|rounded| {
                    Some((
                        rounded.result().count(),
                        lost_of(rounded.lost()),
                        rounded.cause(),
                    ))
                })
                .collect()
        });
    expect(
        &mut failures,
        "addendum 2 reading 16 example A's shared places are line::share_by_weights's for 10 by 5 5 5 5",
        &got,
        &want,
    );
    finish(&failures);
}
