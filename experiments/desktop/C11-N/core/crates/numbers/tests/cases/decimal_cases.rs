//! Named cases for the exact side of the decimal (brief 3.5, Dec 1 to Dec 4's exact multiply;
//! guide N8, L31, X8). Task list groups K-Dec1, K-Dec2, K-Dec3 and K-Dec4 (exact).

use std::cmp::Ordering;

use verity_numbers::decimal::Decimal;
use verity_numbers::refusal::Refusal;

use super::support::{Case, Named, plain, refused};
use super::{expect, finish};

/// The most digits a decimal holds: 18 nines (Dec 1).
pub(crate) const NINES: i64 = 999_999_999_999_999_999;

/// A decimal as a case compares it: its digits and its places.
pub(crate) fn shown(decimal: Decimal) -> (i64, u8) {
    (decimal.digits(), decimal.places())
}

/// `first` and `second`, each given as digits and places, joined by `join`, as a case sees it.
pub(crate) fn joined(
    first: (i64, u8),
    second: (i64, u8),
    join: fn(Decimal, Decimal) -> Result<Decimal, Refusal>,
) -> Result<(i64, u8), Named> {
    let got =
        Decimal::new(first.0, first.1).and_then(|one| join(one, Decimal::new(second.0, second.1)?));
    plain(got, shown)
}

#[test]
fn decimal_making_cases() {
    let mut failures = Vec::new();
    let cases: Vec<Case<Result<(i64, u8), Named>>> = vec![
        (
            "N8 Dec 1 18 nines with 18 places is taken",
            plain(Decimal::new(NINES, 18), shown),
            Ok((NINES, 18)),
        ),
        (
            "N8 Dec 1 minus 18 nines with 18 places is taken",
            plain(Decimal::new(-NINES, 18), shown),
            Ok((-NINES, 18)),
        ),
        (
            "N8 Dec 1 10^18 is decimal_range",
            plain(Decimal::new(NINES + 1, 0), shown),
            refused(Refusal::DecimalRange),
        ),
        (
            "N8 Dec 1 -10^18 is decimal_range",
            plain(Decimal::new(-NINES - 1, 0), shown),
            refused(Refusal::DecimalRange),
        ),
        (
            "N8 Dec 1 i64::MIN is decimal_range",
            plain(Decimal::new(i64::MIN, 0), shown),
            refused(Refusal::DecimalRange),
        ),
        (
            "N8 Dec 2 1.20 keeps its 2 places",
            plain(Decimal::new(120, 2), shown),
            Ok((120, 2)),
        ),
    ];
    for (case, got, want) in &cases {
        expect(&mut failures, case, got, want);
    }
    for places in 0..=u8::MAX {
        let want = if places <= 18 {
            Ok((7, places))
        } else {
            refused(Refusal::DecimalRange)
        };
        let case = format!("N8 Dec 1 X8 7 with {places} places is taken only from 0 to 18");
        expect(
            &mut failures,
            &case,
            &plain(Decimal::new(7, places), shown),
            &want,
        );
    }
    finish(&failures);
}

#[test]
#[allow(
    clippy::too_many_lines,
    reason = "one long, flat table of cases (code standard, section 5)"
)]
fn decimal_compare_cases() {
    let decimal = |digits: i64, places: u8| Decimal::new(digits, places);
    let mut failures = Vec::new();
    let equal = decimal(120, 2).and_then(|longer| Ok(longer == decimal(12, 1)?));
    expect(
        &mut failures,
        "N8 Dec 2 L31 1.20 is not the same value as 1.2",
        &equal,
        &Ok(false),
    );
    let amount = decimal(120, 2).and_then(|longer| Ok(longer.compare_amount(decimal(12, 1)?)));
    expect(
        &mut failures,
        "N8 Dec 2 1.20 and 1.2 are one amount",
        &amount,
        &Ok(Ordering::Equal),
    );
    let amount = decimal(13, 1).and_then(|more| Ok(more.compare_amount(decimal(120, 2)?)));
    expect(
        &mut failures,
        "N8 Dec 2 1.3 is a larger amount than 1.20",
        &amount,
        &Ok(Ordering::Greater),
    );
    let amount = decimal(-5, 1).and_then(|less| Ok(less.compare_amount(decimal(0, 0)?)));
    expect(
        &mut failures,
        "N8 Dec 2 -0.5 is a smaller amount than 0",
        &amount,
        &Ok(Ordering::Less),
    );
    let zeros = [decimal(0, 0), decimal(0, 1), decimal(0, 2)];
    let distinct =
        matches!(zeros, [Ok(none), Ok(one), Ok(two)] if none != one && one != two && none != two);
    expect(
        &mut failures,
        "N8 Dec 2 0, 0.0 and 0.00 are three values",
        &distinct,
        &true,
    );
    let one_amount = match zeros {
        [Ok(none), Ok(one), Ok(two)] => [
            none.compare_amount(one),
            one.compare_amount(two),
            none.compare_amount(two),
        ],
        _ => [Ordering::Less; 3],
    };
    expect(
        &mut failures,
        "N8 Dec 2 0, 0.0 and 0.00 are one amount",
        &one_amount,
        &[Ordering::Equal; 3],
    );
    let order = [decimal(12, 1), decimal(120, 2), decimal(13, 1)];
    let ordered = match order {
        [Ok(first), Ok(second), Ok(third)] => {
            [first.cmp(&second), second.cmp(&third), first.cmp(&third)]
        }
        _ => [Ordering::Equal; 3],
    };
    expect(
        &mut failures,
        "N8 Dec 2 the order is 1.2, then 1.20, then 1.3",
        &ordered,
        &[Ordering::Less; 3],
    );
    let partial = decimal(12, 1).and_then(|first| Ok(first < decimal(120, 2)?));
    expect(
        &mut failures,
        "N8 Dec 2 PartialOrd agrees: 1.2 < 1.20",
        &partial,
        &Ok(true),
    );
    let negative = decimal(-120, 2).and_then(|first| Ok(first.cmp(&decimal(-12, 1)?)));
    expect(
        &mut failures,
        "N8 Dec 2 by amount first: -1.20 and -1.2, fewer places first",
        &negative,
        &Ok(Ordering::Greater),
    );
    finish(&failures);
}

#[test]
#[allow(
    clippy::too_many_lines,
    reason = "one long, flat table of cases (code standard, section 5)"
)]
fn decimal_exact_cases() {
    let cases: Vec<Case<Result<(i64, u8), Named>>> = vec![
        (
            "N8 Dec 3 1.20 plus 1.2 is 2.40",
            joined((120, 2), (12, 1), Decimal::plus),
            Ok((240, 2)),
        ),
        (
            "N8 Dec 3 1.20 minus 1.2 is 0.00",
            joined((120, 2), (12, 1), Decimal::minus),
            Ok((0, 2)),
        ),
        (
            "N8 Dec 3 1.2 minus 1.20 is 0.00",
            joined((12, 1), (120, 2), Decimal::minus),
            Ok((0, 2)),
        ),
        (
            "N8 Dec 3 1.5 plus 2 is 3.5",
            joined((15, 1), (2, 0), Decimal::plus),
            Ok((35, 1)),
        ),
        (
            "N8 Dec 3 0.1 plus 18 nines is decimal_range",
            joined((1, 1), (NINES, 0), Decimal::plus),
            refused(Refusal::DecimalRange),
        ),
        (
            "N8 Dec 3 18 nines minus -1 is decimal_range",
            joined((NINES, 0), (-1, 0), Decimal::minus),
            refused(Refusal::DecimalRange),
        ),
        (
            "N8 Dec 3 18 nines plus -18 nines is 0",
            joined((NINES, 0), (-NINES, 0), Decimal::plus),
            Ok((0, 0)),
        ),
        (
            "N8 Dec 3 1.20 negated is -1.20",
            plain(Decimal::new(120, 2).map(Decimal::negate), shown),
            Ok((-120, 2)),
        ),
        (
            "G1 Dec 3 0.00 negated is 0.00",
            plain(Decimal::new(0, 2).map(Decimal::negate), shown),
            Ok((0, 2)),
        ),
        (
            "N8 Dec 3 minus 18 nines negated is 18 nines",
            plain(Decimal::new(-NINES, 18).map(Decimal::negate), shown),
            Ok((NINES, 18)),
        ),
        (
            "N8 Dec 4 exact: 1.20 times 1.2 is 1.440",
            joined((120, 2), (12, 1), Decimal::multiply),
            Ok((1_440, 3)),
        ),
        (
            "N8 Dec 4 exact: -0.5 times 0.5 is -0.25",
            joined((-5, 1), (5, 1), Decimal::multiply),
            Ok((-25, 2)),
        ),
        (
            "N8 Dec 4 exact: 0 with 18 places times 0.0 is decimal_range",
            joined((0, 18), (0, 1), Decimal::multiply),
            refused(Refusal::DecimalRange),
        ),
        (
            "N8 Dec 4 exact: 123456789.123456789 times 2.000000001 is decimal_range",
            joined(
                (123_456_789_123_456_789, 9),
                (2_000_000_001, 9),
                Decimal::multiply,
            ),
            refused(Refusal::DecimalRange),
        ),
        (
            "N8 Dec 4 exact: 0.0000000001 squared is decimal_range",
            joined((1, 10), (1, 10), Decimal::multiply),
            refused(Refusal::DecimalRange),
        ),
        (
            "N8 Dec 4 exact: 0.000000001 squared is 18 places",
            joined((1, 9), (1, 9), Decimal::multiply),
            Ok((1, 18)),
        ),
        (
            "N8 Dec 3 2 plus 0.0 is 2.0: the larger count, though that side is zero",
            joined((2, 0), (0, 1), Decimal::plus),
            Ok((20, 1)),
        ),
        (
            "N8 Dec 3 18 nines plus 0 is 18 nines",
            joined((NINES, 0), (0, 0), Decimal::plus),
            Ok((NINES, 0)),
        ),
        (
            "N8 Dec 3 18 nines plus 0.0 is decimal_range: 19 digits at the larger count",
            joined((NINES, 0), (0, 1), Decimal::plus),
            refused(Refusal::DecimalRange),
        ),
        (
            "N8 Dec 3 1.5 minus 2 is -0.5",
            joined((15, 1), (2, 0), Decimal::minus),
            Ok((-5, 1)),
        ),
        (
            "N8 Dec 3 2 minus 1.5 is 0.5",
            joined((2, 0), (15, 1), Decimal::minus),
            Ok((5, 1)),
        ),
        (
            "N8 Dec 3 0.00000000000000001 plus 0.000000000000000005 is 0.000000000000000015",
            joined((1, 17), (5, 18), Decimal::plus),
            Ok((15, 18)),
        ),
        (
            "N8 Dec 3 18 nines less 1, plus 1, is 18 nines",
            joined((NINES - 1, 0), (1, 0), Decimal::plus),
            Ok((NINES, 0)),
        ),
        (
            "N8 Dec 3 Gen 7 10^17 plus -0.1 is 99999999999999999.9",
            joined((100_000_000_000_000_000, 0), (-1, 1), Decimal::plus),
            Ok((NINES, 1)),
        ),
        (
            "N8 Dec 3 Gen 7 1 minus 0.999999999999999999 is 0.000000000000000001",
            joined((1, 0), (NINES, 18), Decimal::minus),
            Ok((1, 18)),
        ),
        (
            "N8 Dec 3 Gen 7 10 minus 0.999999999999999999 is decimal_range",
            joined((10, 0), (NINES, 18), Decimal::minus),
            refused(Refusal::DecimalRange),
        ),
        (
            "N8 Dec 3 Gen 7 18 nines plus 18 nines with 18 places is decimal_range",
            joined((NINES, 0), (NINES, 18), Decimal::plus),
            refused(Refusal::DecimalRange),
        ),
        (
            "N8 Dec 4 exact: 0 with 17 places times 0.2 is 0 with 18 places",
            joined((0, 17), (2, 1), Decimal::multiply),
            Ok((0, 18)),
        ),
        (
            "N8 Dec 4 exact: 999999999 times 1000000001 is 18 nines",
            joined((999_999_999, 0), (1_000_000_001, 0), Decimal::multiply),
            Ok((NINES, 0)),
        ),
        (
            "N8 Dec 4 exact: -999999999 times 1000000001 is minus 18 nines",
            joined((-999_999_999, 0), (1_000_000_001, 0), Decimal::multiply),
            Ok((-NINES, 0)),
        ),
        (
            "N8 Dec 4 exact: 10^9 squared is decimal_range: 19 digits",
            joined((1_000_000_000, 0), (1_000_000_000, 0), Decimal::multiply),
            refused(Refusal::DecimalRange),
        ),
        (
            "N8 Dec 4 Gen 3 exact: 2^32 squared is decimal_range, never 2^64 wrapped to 0",
            joined((4_294_967_296, 0), (4_294_967_296, 0), Decimal::multiply),
            refused(Refusal::DecimalRange),
        ),
        (
            "N8 Dec 4 exact: 18 nines squared is decimal_range",
            joined((NINES, 0), (NINES, 0), Decimal::multiply),
            refused(Refusal::DecimalRange),
        ),
        (
            "N8 Dec 4 exact: 0.000000000000000005 times 0.2 is decimal_range: 19 places",
            joined((5, 18), (2, 1), Decimal::multiply),
            refused(Refusal::DecimalRange),
        ),
        (
            "N8 Dec 4 exact: 1.0 times 18 nines is decimal_range: 19 digits at 1 place",
            joined((10, 1), (NINES, 0), Decimal::multiply),
            refused(Refusal::DecimalRange),
        ),
        (
            "N8 Dec 4 exact: 18 nines with 18 places times 1 is itself",
            joined((NINES, 18), (1, 0), Decimal::multiply),
            Ok((NINES, 18)),
        ),
        (
            "N8 Dec 4 exact: -0.3 times -0.04 is 0.012",
            joined((-3, 1), (-4, 2), Decimal::multiply),
            Ok((12, 3)),
        ),
    ];
    let mut failures = Vec::new();
    for (case, got, want) in &cases {
        expect(&mut failures, case, got, want);
    }
    finish(&failures);
}
