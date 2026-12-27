//! Lists longer than any loop bound a careless build might use, and a running total near its
//! bound (task T13; the brief, sections 4 and 6; reading 2.5.4 of the task list: first fit runs
//! whatever the count of pieces; X1, X2, X4). Every request here is first fit under Exact. Its
//! lines must equal T12's, and each line's cost and the total equal a sum worked by hand: every
//! line of these paragraphs but the last costs the same, so the total is that cost times the
//! lines before the last, plus the last. A difference is named at its first line, not printed
//! whole. Then a fault placed last in each long list, which a check that stops early misses.

use super::first_fit_reckoning::{EXACT_TRY, first_fit};
use super::request_text::{Written, parts};
use super::seen::{AnswerSeen, as_reckoned, refused, run_exact};
use super::{expect, finish};

/// A long paragraph, its widths and settings, and the cost of each line but the last, and of the
/// last.
struct Long {
    case: &'static str,
    pieces: String,
    widths: String,
    settings: &'static str,
    each: i128,
    last: i128,
}

/// `count` boxes `box_text`, with `between` after every box but the last.
fn repeated(box_text: &str, between: &str, count: usize) -> Vec<String> {
    let mut pieces = Vec::new();
    for index in 0..count {
        if index > 0 {
            pieces.push(between.to_owned());
        }
        pieces.push(box_text.to_owned());
    }
    pieces
}

/// The first line at which `got` and `want` differ, if any, and their lengths if those differ.
fn first_difference<T: PartialEq + std::fmt::Debug>(got: &[T], want: &[T]) -> Option<String> {
    if let Some((at, (got, want))) = got
        .iter()
        .zip(want)
        .enumerate()
        .find(|(_, (got, want))| got != want)
    {
        return Some(format!("line {at}: got {got:?}, want {want:?}"));
    }
    (got.len() != want.len()).then(|| format!("{} lines, want {}", got.len(), want.len()))
}

/// The answer's costs, line by line.
fn costs_of(answer: &AnswerSeen) -> Vec<i128> {
    answer.lines.iter().map(|line| line.cost).collect()
}

/// The failures of one long paragraph.
fn walk_long(long: &Long) -> Result<Vec<String>, String> {
    let written = Written {
        pieces: &long.pieces,
        widths: &long.widths,
        settings: long.settings,
    };
    let mut failures = Vec::new();
    let reckoned = first_fit(&parts(&written)?, EXACT_TRY)?;
    let answer = run_exact(&written)?.map_err(|refusal| format!("refused as {refusal:?}"))?;
    if let Some(difference) = first_difference(&as_reckoned(&answer), &reckoned) {
        failures.push(format!(
            "{}: the lines differ from T12's at {difference}",
            long.case
        ));
    }
    let before = reckoned.len().saturating_sub(1);
    let mut want = vec![long.each; before];
    want.push(long.last);
    if let Some(difference) = first_difference(&costs_of(&answer), &want) {
        failures.push(format!("{}: the costs differ at {difference}", long.case));
    }
    let total = i128::try_from(before)
        .ok()
        .and_then(|lines| lines.checked_mul(long.each))
        .and_then(|sum| sum.checked_add(long.last));
    expect(
        &mut failures,
        &format!("{}: the total", long.case),
        &Some(answer.total),
        &total,
    );
    expect(
        &mut failures,
        &format!("{}: the method", long.case),
        &answer.method,
        &"first_fit",
    );
    Ok(failures)
}

/// The widths of the long-widths case: 70,000 of them, 2 and 4 in turn.
fn alternate_widths() -> String {
    let widths: Vec<&str> = (0..70_000)
        .map(|index| if index % 2 == 0 { "2" } else { "4" })
        .collect();
    widths.join(",")
}

/// A run of `pairs` break points, each after glue that may stretch and shrink 1 when `glue` is
/// set, between two boxes of 40.
fn run_of_breaks(pairs: usize, glue: bool) -> String {
    let mut pieces = vec!["b40".to_owned()];
    for _ in 0..pairs {
        pieces.extend(glue.then(|| "g1/1/1".to_owned()));
        pieces.push("s".to_owned());
    }
    pieces.push("b40".to_owned());
    pieces.join(" ")
}

/// The long lists of lines and widths.
fn long_lines() -> Vec<Long> {
    let mut hundred_thousand = repeated("b2", "s", 49_999);
    hundred_thousand.extend(["s".to_owned(), "b2".to_owned(), "b0".to_owned()]);
    vec![
        Long {
            case: "A2 A3 brief 4 99,999 pieces, 50,000 lines each at the largest cost Exact declares, every field at its cap: a total of 60,998,900,000,000,000",
            pieces: repeated("b2", "s/1000000/0", 50_000).join(" "),
            widths: "3".to_owned(),
            settings: "line=1000 uneven=1000000 lone=10000000",
            each: 1_220_000_000_000,
            last: 120_000_000_000,
        },
        Long {
            case: "reading 2.5.4 exactly 100,000 pieces, the published limit, 50,000 lone words",
            pieces: hundred_thousand.join(" "),
            widths: "3".to_owned(),
            settings: "-",
            each: 1_002_001_000_000,
            last: 56_000_000,
        },
        Long {
            case: "reading 2.5.4 100,001 pieces, one past the limit, first fit still runs: 50,001 lone words",
            pieces: repeated("b2", "s", 50_001).join(" "),
            widths: "3".to_owned(),
            settings: "-",
            each: 1_002_001_000_000,
            last: 56_000_000,
        },
        Long {
            case: "decision 54 70,005 lines over 70,000 widths of 2 and 4 in turn, the last repeating: more than 65,536 lines and widths",
            pieces: repeated("b2", "s", 105_010).join(" "),
            widths: alternate_widths(),
            settings: "-",
            each: 1_000_000,
            last: 26_000_000,
        },
    ]
}

/// The long runs of glue and break points: each paragraph is a lone word, then a last line of a
/// lone word.
fn long_runs() -> Vec<Long> {
    let runs = [
        (
            "reading 12 a run of 300 glue and break points: the line ends at the last, and the whole run takes no room",
            300,
            true,
        ),
        (
            "reading 12 a run of 70,000 glue and break points",
            70_000,
            true,
        ),
        (
            "decision 55 a run of 1,000 break points with no glue: the line ends at the last",
            1_000,
            false,
        ),
    ];
    runs.into_iter()
        .map(|(case, pairs, glue)| Long {
            case,
            pieces: run_of_breaks(pairs, glue),
            widths: "50".to_owned(),
            settings: "-",
            each: 1_002_001_000_000,
            last: 56_000_000,
        })
        .collect()
}

#[test]
fn long_list_cases() {
    let mut failures = Vec::new();
    for long in long_lines().into_iter().chain(long_runs()) {
        match walk_long(&long) {
            Ok(found) => failures.extend(found),
            Err(why) => failures.push(format!("{}: {why}", long.case)),
        }
    }
    finish(&failures);
}

#[test]
fn last_place_fault_cases() {
    let mut last_box = repeated("b2", "s", 50_001);
    last_box.push("b-1".to_owned());
    let mut last_charge = repeated("b2", "s", 50_000);
    last_charge.extend(["s/-1/0".to_owned(), "b2".to_owned()]);
    let mut last_fil = repeated("b2", "s", 50_000);
    last_fil.extend(["g0/0/0/1/0/0".to_owned(), "b2".to_owned()]);
    let mut widths: Vec<String> = (0..70_000).map(|_| "3".to_owned()).collect();
    let bad_width = format!("{},-1", widths.join(","));
    widths.push("3+0/0/0/1/0/0".to_owned());
    let bad_standing = widths.join(",");
    let cases = [
        (
            "reading 3 the last of 100,002 pieces, a box of -1, is piece_range",
            last_box.join(" "),
            "3".to_owned(),
            "piece_range",
        ),
        (
            "reading 3 the last break point of 100,001 pieces, a charge of -1 under Exact, is piece_range",
            last_charge.join(" "),
            "3".to_owned(),
            "piece_range",
        ),
        (
            "reading 3 a fil stretch just before the last of 100,001 pieces, under Exact, is piece_range",
            last_fil.join(" "),
            "3".to_owned(),
            "piece_range",
        ),
        (
            "reading 3 the last of 70,001 widths, -1, is width_range",
            "b2".to_owned(),
            bad_width,
            "width_range",
        ),
        (
            "reading 3 the last of 70,001 standing gives, with a fil stretch under Exact, is width_range",
            "b2".to_owned(),
            bad_standing,
            "width_range",
        ),
    ];
    let mut failures = Vec::new();
    for (case, pieces, widths, want) in &cases {
        let written = Written {
            pieces,
            widths,
            settings: "-",
        };
        let got = run_exact(&written).map(|outcome| outcome.map(|answer| answer.lines.len()));
        expect(&mut failures, case, &got, &Ok(refused(want)));
    }
    finish(&failures);
}
