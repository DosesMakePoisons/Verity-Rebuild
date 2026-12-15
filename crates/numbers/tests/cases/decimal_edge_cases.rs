//! Named cases for the exact decimal at the edges of workings narrower than the brief's, for
//! the product of two zeros, and for sums that cancel at equal places (brief 3.5, Dec 3 and
//! Dec 4's exact multiply; guide N8, Gen 3, Gen 7). Each row is aimed at a described wrong
//! build: one that works in 32 bits, or one that drops the places of a zero result. They sit
//! beside `decimal_cases.rs`, which has 23 lines free under the standard's 400, too few for
//! these rows. `cases.rs` takes this file in. Every expected result is written out by hand and
//! uses no line of the rule in `decimal_scan.rs`.

use verity_numbers::decimal::Decimal;
use verity_numbers::refusal::Refusal;

use super::decimal_cases::{NINES, joined};
use super::support::{Case, Named, refused};
use super::{expect, finish};

#[test]
#[allow(
    clippy::too_many_lines,
    reason = "one long, flat table of cases (code standard, section 5)"
)]
fn decimal_edge_cases() {
    let cases: Vec<Case<Result<(i64, u8), Named>>> = vec![
        (
            "N8 Dec 3 Gen 3 2^31 - 1 minus -1 is 2^31",
            joined((2_147_483_647, 0), (-1, 0), Decimal::minus),
            Ok((2_147_483_648, 0)),
        ),
        (
            "N8 Dec 3 Gen 3 2^31 - 1 plus 1 is 2^31",
            joined((2_147_483_647, 0), (1, 0), Decimal::plus),
            Ok((2_147_483_648, 0)),
        ),
        (
            "N8 Dec 3 Gen 3 -2^31 minus 1 is -2^31 - 1",
            joined((-2_147_483_648, 0), (1, 0), Decimal::minus),
            Ok((-2_147_483_649, 0)),
        ),
        (
            "N8 Dec 3 Gen 3 -2^31 plus -1 is -2^31 - 1",
            joined((-2_147_483_648, 0), (-1, 0), Decimal::plus),
            Ok((-2_147_483_649, 0)),
        ),
        (
            "N8 Dec 3 Gen 3 2^32 - 1 plus 1 is 2^32",
            joined((4_294_967_295, 0), (1, 0), Decimal::plus),
            Ok((4_294_967_296, 0)),
        ),
        (
            "N8 Dec 4 Gen 3 exact: (2^32 - 1) squared is decimal_range: 20 digits",
            joined((4_294_967_295, 0), (4_294_967_295, 0), Decimal::multiply),
            refused(Refusal::DecimalRange),
        ),
        (
            "N8 Dec 4 Gen 3 exact: -(2^32 - 1) times (2^32 - 1) is decimal_range: 20 digits",
            joined((-4_294_967_295, 0), (4_294_967_295, 0), Decimal::multiply),
            refused(Refusal::DecimalRange),
        ),
        (
            "N8 Dec 4 Gen 3 exact: 46341 squared is 2147488281, past 2^31 - 1",
            joined((46_341, 0), (46_341, 0), Decimal::multiply),
            Ok((2_147_488_281, 0)),
        ),
        (
            "N8 Dec 4 Gen 3 exact: 65536 squared is 4294967296, past 2^32 - 1",
            joined((65_536, 0), (65_536, 0), Decimal::multiply),
            Ok((4_294_967_296, 0)),
        ),
        (
            "N8 Dec 4 exact: 0.0 times 0.00 is 0.000, the sum of the counts",
            joined((0, 1), (0, 2), Decimal::multiply),
            Ok((0, 3)),
        ),
        (
            "N8 Dec 4 exact: 0.00 times 0.0 is 0.000, the sum of the counts",
            joined((0, 2), (0, 1), Decimal::multiply),
            Ok((0, 3)),
        ),
        (
            "N8 Dec 4 exact: 0 with 9 places squared is 0 with 18 places",
            joined((0, 9), (0, 9), Decimal::multiply),
            Ok((0, 18)),
        ),
        (
            "N8 Dec 3 0.1 plus -0.1 is 0.0",
            joined((1, 1), (-1, 1), Decimal::plus),
            Ok((0, 1)),
        ),
        (
            "N8 Dec 3 -0.1 plus 0.1 is 0.0",
            joined((-1, 1), (1, 1), Decimal::plus),
            Ok((0, 1)),
        ),
        (
            "N8 Dec 3 0.25 plus -0.25 is 0.00",
            joined((25, 2), (-25, 2), Decimal::plus),
            Ok((0, 2)),
        ),
        (
            "N8 Dec 3 minus 18 nines at 5 places plus 18 nines at 5 places is 0.00000",
            joined((-NINES, 5), (NINES, 5), Decimal::plus),
            Ok((0, 5)),
        ),
        (
            "N8 Dec 3 7 at 18 places plus -7 at 18 places is 0 with 18 places",
            joined((7, 18), (-7, 18), Decimal::plus),
            Ok((0, 18)),
        ),
        (
            "N8 Dec 3 0.1 minus 0.1 is 0.0",
            joined((1, 1), (1, 1), Decimal::minus),
            Ok((0, 1)),
        ),
        (
            "N8 Dec 3 18 nines at 18 places minus itself is 0 with 18 places",
            joined((NINES, 18), (NINES, 18), Decimal::minus),
            Ok((0, 18)),
        ),
    ];
    let mut failures = Vec::new();
    for (case, got, want) in &cases {
        expect(&mut failures, case, got, want);
    }
    finish(&failures);
}
