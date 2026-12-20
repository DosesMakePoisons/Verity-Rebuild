//! Named cases for a length shared by weights (brief 3.9, Lin 6 to Lin 8; guide N3, X1, X2,
//! X4).
//!
//! The rows are in `fixtures/line_share.cases`: every row of 3.9's table of sharing, then the
//! rows the task file adds (weights 0, -1, 0, which are `weight_range` and not `no_weight`,
//! and a total at each end of a length's range, whose places are never refused) and a few
//! worked from Lin 6 to Lin 8. Each row names its rule and its statement (X4). Its result is
//! compared whole: each place, its exact loss and its cause, or the refusal with its fixed
//! name (Gen 4), and for a shared row the shares, each a place less the one before.
//!
//! **On every row that is shared, five properties of Lin 7 are also held:** the shares add up
//! to the total; the last place is the total with nothing lost; a weight of nought has a
//! share of nought; weights in one proportion give the same places; and a negated total gives
//! negated places and negated losses. They are held against the part's own results for the
//! scaled weights and the negated total, not against the fixture. `line_scan.rs` holds them
//! on its seeded draws too, through `properties`. The results were worked by the case writer
//! in exact fractions, apart from the part (X7); the method is in
//! `docs/proofs/NUMBERS_LINE_CASE_NOTES.md`.

use verity_numbers::length::Length;
use verity_numbers::line;
use verity_numbers::refusal::Refusal;
use verity_numbers::rounding::Cause;

use super::support::{Lost, Named, lost_of, named};
use super::{expect, finish};

const ROWS: &str = include_str!("../fixtures/line_share.cases");

/// One place as a case sees it: its count of units, what it lost, and its cause.
pub(crate) type Place = (i64, Lost, Cause);

/// What the part gives for a total and weights: each place, or the refusal that stopped it.
pub(crate) type Places = Result<Vec<Place>, Named>;

/// A total and the weights it is shared by, with the name of the case that asks.
pub(crate) struct Asked<'a> {
    pub(crate) case: &'a str,
    pub(crate) total: i64,
    pub(crate) weights: &'a [i64],
}

/// The two refusals a row can name, each with the fixed name the brief gives it (Gen 4).
const REFUSALS_NAMED: [Named; 2] = [
    (Refusal::NoWeight, "no_weight"),
    (Refusal::WeightRange, "weight_range"),
];

/// How much each of the weights is multiplied by, to ask again in the same proportion.
const FACTORS: [i64; 3] = [2, 3, 7];

/// The places the part gives for `total` shared by `weights`.
pub(crate) fn made(total: i64, weights: &[i64]) -> Places {
    let length = Length::new(total).map_err(named)?;
    let places = line::share_by_weights(length, weights).map_err(named)?;
    Ok(places
        .into_iter()
        .map(|rounded| {
            (
                rounded.result().count(),
                lost_of(rounded.lost()),
                rounded.cause(),
            )
        })
        .collect())
}

/// The whole numbers written in `text`, in order.
fn numbers_of(text: &str) -> Option<Vec<i64>> {
    text.split_whitespace()
        .map(|word| word.parse().ok())
        .collect()
}

/// A place a row writes, such as `3 lost -1/3`.
fn place_of(written: &str) -> Option<Place> {
    let (count, lost) = written.split_once(" lost ")?;
    let (top, bottom) = lost.split_once('/')?;
    let lost = Lost::Exact(top.parse().ok()?, bottom.parse().ok()?);
    Some((count.parse().ok()?, lost, Cause::LinePlace))
}

/// What a row writes as its result: each place, or a refusal's fixed name.
fn wanted(written: &str) -> Option<Places> {
    if let Some(refusal) = REFUSALS_NAMED
        .into_iter()
        .find(|(_, name)| *name == written)
    {
        return Some(Err(refusal));
    }
    let places = written
        .split(", ")
        .map(place_of)
        .collect::<Option<Vec<Place>>>();
    Some(Ok(places?))
}

/// One row read: its case, its total and weights, its result, and its shares if it has them.
struct Row<'a> {
    case: &'a str,
    total: i64,
    weights: Vec<i64>,
    want: Places,
    shares: Option<Vec<i64>>,
}

/// Reads a row written as `case | total by weights => result`, with ` | shares ...` after a
/// shared result.
fn read(row: &str) -> Option<Row<'_>> {
    let mut parts = row.split(" | ");
    let case = parts.next()?;
    let (asking, written) = parts.next()?.split_once(" => ")?;
    let (total, weights) = asking.split_once(" by")?;
    let shares = match parts.next() {
        Some(text) => Some(numbers_of(text.strip_prefix("shares")?)?),
        None => None,
    };
    Some(Row {
        case,
        total: total.trim().parse().ok()?,
        weights: numbers_of(weights)?,
        want: wanted(written)?,
        shares,
    })
}

/// Each place less the one before it, the first place less nought: the shares (Lin 7).
fn shares_of(places: &[Place]) -> Option<Vec<i64>> {
    let mut before = 0_i64;
    let mut shares = Vec::new();
    for (count, _, _) in places {
        shares.push(count.checked_sub(before)?);
        before = *count;
    }
    Some(shares)
}

/// The sum of `values`, or nothing if it passes a signed 64-bit number.
fn sum_of(values: &[i64]) -> Option<i64> {
    values
        .iter()
        .try_fold(0_i64, |sum, value| sum.checked_add(*value))
}

/// Where a weight of nought has a share that is not nought.
fn zero_weights_with_shares(weights: &[i64], shares: &[i64]) -> Vec<usize> {
    let mut found = Vec::new();
    for (place, (weight, share)) in weights.iter().zip(shares).enumerate() {
        if *weight == 0 && *share != 0 {
            found.push(place);
        }
    }
    found
}

/// The weights each multiplied by `factor`, if every product and their sum fit 64 bits.
fn scaled(weights: &[i64], factor: i64) -> Option<Vec<i64>> {
    let products = weights.iter().map(|weight| weight.checked_mul(factor));
    let products = products.collect::<Option<Vec<i64>>>()?;
    sum_of(&products)?;
    Some(products)
}

/// The places with their signs turned, and so their losses (Lin 7).
fn negated(places: &[Place]) -> Option<Vec<Place>> {
    places
        .iter()
        .map(|(count, lost, cause)| {
            let lost = match lost {
                Lost::Exact(top, bottom) => Lost::Exact(top.checked_neg()?, *bottom),
                Lost::Mark(mark) => Lost::Mark(*mark),
            };
            Some((count.checked_neg()?, lost, *cause))
        })
        .collect()
}

/// Holds the five properties of Lin 7 against `places`, the part's result for `asked`, and
/// names every one that fails.
pub(crate) fn properties(asked: &Asked<'_>, places: &[Place]) -> Vec<String> {
    let mut failures = Vec::new();
    let case = asked.case;
    let shares = shares_of(places).unwrap_or_default();
    let name = format!("{case}: Lin 7 the shares add up to the total");
    expect(&mut failures, &name, &sum_of(&shares), &Some(asked.total));
    let name = format!("{case}: Lin 7 the last place is the total, with nothing lost");
    let last = (asked.total, Lost::Exact(0, 1), Cause::LinePlace);
    expect(&mut failures, &name, &places.last(), &Some(&last));
    let name = format!("{case}: Lin 7 a weight of nought has a share of nought");
    let bad = zero_weights_with_shares(asked.weights, &shares);
    expect(&mut failures, &name, &bad, &Vec::new());
    for factor in FACTORS {
        let Some(weights) = scaled(asked.weights, factor) else {
            continue;
        };
        let name = format!("{case}: Lin 7 weights times {factor} give the same places");
        let got = made(asked.total, &weights);
        expect(&mut failures, &name, &got, &Ok(places.to_vec()));
    }
    let name = format!("{case}: Lin 7 the negated total gives negated places and losses");
    let opposite = asked
        .total
        .checked_neg()
        .map(|total| made(total, asked.weights));
    expect(&mut failures, &name, &opposite, &negated(places).map(Ok));
    failures
}

#[test]
fn share_table_cases() {
    let mut failures = Vec::new();
    let rows = ROWS
        .lines()
        .map(str::trim)
        .filter(|row| !row.is_empty() && !row.starts_with('#'));
    for text in rows {
        let Some(row) = read(text) else {
            failures.push(format!("{text}: the row cannot be read"));
            continue;
        };
        let asked = Asked {
            case: row.case,
            total: row.total,
            weights: &row.weights,
        };
        let name = format!("{}: {} shared by {:?}", row.case, row.total, row.weights);
        let got = made(row.total, &row.weights);
        expect(&mut failures, &name, &got, &row.want);
        let Ok(places) = &got else {
            continue;
        };
        failures.extend(properties(&asked, places));
        if let Some(shares) = &row.shares {
            let name = format!(
                "{}: the shares of {} by {:?}",
                row.case, row.total, row.weights
            );
            expect(
                &mut failures,
                &name,
                &shares_of(places).as_ref(),
                &Some(shares),
            );
        }
    }
    finish(&failures);
}

#[test]
fn share_cause_name_cases() {
    let mut failures = Vec::new();
    expect(
        &mut failures,
        "N3 Gen 4 the cause of a place is published as line_place",
        &Cause::LinePlace.name(),
        &"line_place",
    );
    finish(&failures);
}
