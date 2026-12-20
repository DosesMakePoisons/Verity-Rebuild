//! Named cases for the badness of a strain (brief 3.9, Lin 1 to Lin 5; guide N3, X1, X2, X4).
//!
//! The rows are in `fixtures/line_badness.cases`: every row of 3.9's table of badness, then
//! the rows the task file adds (2^38 over 2 taken as 2^37 over 1; (2^63 - 1)/1 refused as
//! `strain_range` and never `working_fault`; 1/0 refused as `zero_bottom`, so a give of nought
//! cannot be asked) and a few worked from Lin 2 and Lin 3. Each row names its rule and its
//! statement (X4). Its result is compared whole: the digits and places, the exact loss, and
//! the cause, or the refusal with its fixed name (Gen 4). The negative of each strain is
//! asked too, since badness is of the size of the strain (Lin 2). The results were worked by
//! the case writer in exact fractions, apart from the part (X7); the method is in
//! `docs/proofs/NUMBERS_LINE_CASE_NOTES.md`. The seeded scan is in `line_scan.rs`.

use verity_numbers::decimal::Decimal;
use verity_numbers::line;
use verity_numbers::ratio::Ratio;
use verity_numbers::refusal::Refusal;
use verity_numbers::rounding::Cause;

use super::support::{Named, Seen, seen, took};
use super::{expect, finish};

const ROWS: &str = include_str!("../fixtures/line_badness.cases");

/// The two refusals a row can name, each with the fixed name the brief gives it (Gen 4).
const REFUSALS_NAMED: [Named; 2] = [
    (Refusal::StrainRange, "strain_range"),
    (Refusal::ZeroBottom, "zero_bottom"),
];

/// What a row writes as its result: `5.27 lost -11/32`, or a refusal's fixed name.
fn wanted(written: &str) -> Option<Seen<(i64, u8)>> {
    let Some((amount, lost)) = written.split_once(" lost ") else {
        let named = REFUSALS_NAMED
            .into_iter()
            .find(|(_, name)| *name == written)?;
        return Some(Err(named));
    };
    let (whole, fraction) = amount.split_once('.')?;
    let digits: i64 = format!("{whole}{fraction}").parse().ok()?;
    let places = u8::try_from(fraction.len()).ok()?;
    let (top, bottom) = lost.split_once('/')?;
    let lost: (i128, i128) = (top.parse().ok()?, bottom.parse().ok()?);
    Some(took((digits, places), lost, Cause::LineBadness))
}

/// The strain a row writes as `top/bottom`, made as a caller would make it.
fn strain_of(written: &str) -> Option<Result<Ratio, Refusal>> {
    let (top, bottom) = written.split_once('/')?;
    Some(Ratio::new(top.parse().ok()?, bottom.parse().ok()?))
}

/// What `badness` gives for a strain, as a case sees it: its digits and places, its loss and
/// its cause. A strain that could not be made is the refusal that stopped it.
fn badness_of(strain: Result<Ratio, Refusal>) -> Seen<(i64, u8)> {
    let rounded = strain.and_then(line::badness);
    seen(rounded, |decimal: Decimal| {
        (decimal.digits(), decimal.places())
    })
}

/// One row cut into its case, its strain and its result.
fn cut(row: &str) -> Option<(&str, &str, &str)> {
    let (case, rest) = row.split_once(" | ")?;
    let (strain, written) = rest.split_once(" => ")?;
    Some((case, strain, written))
}

#[test]
fn badness_table_cases() {
    let mut failures = Vec::new();
    let rows = ROWS
        .lines()
        .map(str::trim)
        .filter(|row| !row.is_empty() && !row.starts_with('#'));
    for row in rows {
        let Some((case, written_strain, written)) = cut(row) else {
            failures.push(format!("{row}: the row cannot be read"));
            continue;
        };
        let (Some(strain), Some(want)) = (strain_of(written_strain), wanted(written)) else {
            failures.push(format!("{row}: the strain or the result cannot be read"));
            continue;
        };
        let name = format!("{case}: the badness of {written_strain}");
        expect(&mut failures, &name, &badness_of(strain), &want);
        let name = format!("{case}: the badness of minus {written_strain} is the same (Lin 2)");
        expect(
            &mut failures,
            &name,
            &badness_of(strain.map(Ratio::negate)),
            &want,
        );
    }
    finish(&failures);
}

#[test]
fn badness_cause_name_cases() {
    let mut failures = Vec::new();
    expect(
        &mut failures,
        "N3 Gen 4 the cause of a badness is published as line_badness",
        &Cause::LineBadness.name(),
        &"line_badness",
    );
    finish(&failures);
}
