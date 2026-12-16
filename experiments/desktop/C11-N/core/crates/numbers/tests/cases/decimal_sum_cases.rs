//! More named cases for the exact sum and difference of decimals (brief 3.5, Dec 3; guide N8,
//! Gen 3, Gen 7), kept apart from `decimal_cases.rs` only so that each file stays under the
//! standard's 400 lines. `cases.rs` takes it in. The rows are aimed at described families of
//! wrong build: zero shortcuts, the limits, lining up the places, and middling sizes. Every
//! expected result is written out by hand, and none uses the scan's rule in `decimal_scan.rs`.
//! A zero here is held to the ordinary rule of Dec 3, like any other value: the larger count of
//! places is carried, and nothing is reduced.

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
fn decimal_zero_and_limit_cases() {
    let cases: Vec<Case<Result<(i64, u8), Named>>> = vec![
        (
            "N8 Dec 3 0.000 plus 2.5 is 2.500",
            joined((0, 3), (25, 1), Decimal::plus),
            Ok((2_500, 3)),
        ),
        (
            "N8 Dec 3 -2.5 plus 0.000 is -2.500",
            joined((-25, 1), (0, 3), Decimal::plus),
            Ok((-2_500, 3)),
        ),
        (
            "N8 Dec 3 0.0 plus -1.234 is -1.234",
            joined((0, 1), (-1_234, 3), Decimal::plus),
            Ok((-1_234, 3)),
        ),
        (
            "N8 Dec 3 1.234 plus 0.0 is 1.234",
            joined((1_234, 3), (0, 1), Decimal::plus),
            Ok((1_234, 3)),
        ),
        (
            "N8 Dec 3 0.00 plus -0.77 is -0.77",
            joined((0, 2), (-77, 2), Decimal::plus),
            Ok((-77, 2)),
        ),
        (
            "N8 Dec 3 0.77 plus 0.00 is 0.77",
            joined((77, 2), (0, 2), Decimal::plus),
            Ok((77, 2)),
        ),
        (
            "N8 Dec 3 0.0 plus 18 nines is decimal_range: 19 digits at 1 place",
            joined((0, 1), (NINES, 0), Decimal::plus),
            refused(Refusal::DecimalRange),
        ),
        (
            "N8 Dec 3 minus 18 nines plus 0.000 is decimal_range: 21 digits at 3 places",
            joined((-NINES, 0), (0, 3), Decimal::plus),
            refused(Refusal::DecimalRange),
        ),
        (
            "N8 Dec 3 1 plus 0 with 18 places is decimal_range: 10^18 at 18 places",
            joined((1, 0), (0, 18), Decimal::plus),
            refused(Refusal::DecimalRange),
        ),
        (
            "N8 Dec 3 0 with 18 places plus -1 is decimal_range: -10^18 at 18 places",
            joined((0, 18), (-1, 0), Decimal::plus),
            refused(Refusal::DecimalRange),
        ),
        (
            "N8 Dec 3 2.5 minus 0.000 is 2.500",
            joined((25, 1), (0, 3), Decimal::minus),
            Ok((2_500, 3)),
        ),
        (
            "N8 Dec 3 0.000 minus 2.5 is -2.500",
            joined((0, 3), (25, 1), Decimal::minus),
            Ok((-2_500, 3)),
        ),
        (
            "N8 Dec 3 -2.5 minus 0.000 is -2.500",
            joined((-25, 1), (0, 3), Decimal::minus),
            Ok((-2_500, 3)),
        ),
        (
            "N8 Dec 3 0.000 minus -2.5 is 2.500",
            joined((0, 3), (-25, 1), Decimal::minus),
            Ok((2_500, 3)),
        ),
        (
            "N8 Dec 3 1.234 minus 0.0 is 1.234",
            joined((1_234, 3), (0, 1), Decimal::minus),
            Ok((1_234, 3)),
        ),
        (
            "N8 Dec 3 0.0 minus 1.234 is -1.234",
            joined((0, 1), (1_234, 3), Decimal::minus),
            Ok((-1_234, 3)),
        ),
        (
            "N8 Dec 3 0.00 minus 0.77 is -0.77",
            joined((0, 2), (77, 2), Decimal::minus),
            Ok((-77, 2)),
        ),
        (
            "N8 Dec 3 18 nines minus 0.0 is decimal_range: 19 digits at 1 place",
            joined((NINES, 0), (0, 1), Decimal::minus),
            refused(Refusal::DecimalRange),
        ),
        (
            "N8 Dec 3 0.0 minus 18 nines is decimal_range: 19 digits at 1 place",
            joined((0, 1), (NINES, 0), Decimal::minus),
            refused(Refusal::DecimalRange),
        ),
        (
            "N8 Dec 3 0 with 18 places minus 1 is decimal_range: -10^18 at 18 places",
            joined((0, 18), (1, 0), Decimal::minus),
            refused(Refusal::DecimalRange),
        ),
        (
            "N8 Dec 3 0.000 plus -2.5 is -2.500",
            joined((0, 3), (-25, 1), Decimal::plus),
            Ok((-2_500, 3)),
        ),
        (
            "N8 Dec 3 0 with 18 places plus -5 at 17 places is -50 at 18 places",
            joined((0, 18), (-5, 17), Decimal::plus),
            Ok((-50, 18)),
        ),
        (
            "N8 Dec 3 minus 18 nines minus 0.0 is decimal_range: 19 digits at 1 place",
            joined((-NINES, 0), (0, 1), Decimal::minus),
            refused(Refusal::DecimalRange),
        ),
        (
            "N8 Dec 3 -1 minus 0 with 18 places is decimal_range: -10^18 at 18 places",
            joined((-1, 0), (0, 18), Decimal::minus),
            refused(Refusal::DecimalRange),
        ),
        (
            "N8 Dec 3 0.0 minus minus 18 nines is decimal_range: 19 digits at 1 place",
            joined((0, 1), (-NINES, 0), Decimal::minus),
            refused(Refusal::DecimalRange),
        ),
        (
            "N8 Dec 3 0 with 18 places minus -1 is decimal_range: 10^18 at 18 places",
            joined((0, 18), (-1, 0), Decimal::minus),
            refused(Refusal::DecimalRange),
        ),
        (
            "N8 Dec 3 0.0 plus 0.000 is 0.000",
            joined((0, 1), (0, 3), Decimal::plus),
            Ok((0, 3)),
        ),
        (
            "N8 Dec 3 0.000 plus 0.0 is 0.000",
            joined((0, 3), (0, 1), Decimal::plus),
            Ok((0, 3)),
        ),
        (
            "N8 Dec 3 0 minus 0 with 18 places is 0 with 18 places",
            joined((0, 0), (0, 18), Decimal::minus),
            Ok((0, 18)),
        ),
        (
            "N8 Dec 3 0 with 18 places minus 0 is 0 with 18 places",
            joined((0, 18), (0, 0), Decimal::minus),
            Ok((0, 18)),
        ),
        (
            "N8 Dec 3 18 nines plus 1 is decimal_range",
            joined((NINES, 0), (1, 0), Decimal::plus),
            refused(Refusal::DecimalRange),
        ),
        (
            "N8 Dec 3 1 plus 18 nines is decimal_range",
            joined((1, 0), (NINES, 0), Decimal::plus),
            refused(Refusal::DecimalRange),
        ),
        (
            "N8 Dec 3 minus 18 nines minus 1 is decimal_range",
            joined((-NINES, 0), (1, 0), Decimal::minus),
            refused(Refusal::DecimalRange),
        ),
        (
            "N8 Dec 3 0.1 minus minus 18 nines at 1 place is decimal_range",
            joined((1, 1), (-NINES, 1), Decimal::minus),
            refused(Refusal::DecimalRange),
        ),
        (
            "N8 Dec 3 minus 18 nines minus 18 nines, both at 18 places, is decimal_range",
            joined((-NINES, 18), (NINES, 18), Decimal::minus),
            refused(Refusal::DecimalRange),
        ),
        (
            "N8 Dec 3 minus (18 nines less 1) plus -1 is minus 18 nines",
            joined((-999_999_999_999_999_998, 0), (-1, 0), Decimal::plus),
            Ok((-NINES, 0)),
        ),
        (
            "N8 Dec 3 -1 minus (18 nines less 1) is minus 18 nines",
            joined((-1, 0), (999_999_999_999_999_998, 0), Decimal::minus),
            Ok((-NINES, 0)),
        ),
        (
            "N8 Dec 3 minus 17 nines plus -0.9 is minus 18 nines at 1 place",
            joined((-99_999_999_999_999_999, 0), (-9, 1), Decimal::plus),
            Ok((-NINES, 1)),
        ),
        (
            "N8 Dec 3 -1 minus -0.000000000000000001 is minus 18 nines at 18 places",
            joined((-1, 0), (-1, 18), Decimal::minus),
            Ok((-NINES, 18)),
        ),
        (
            "N8 Dec 3 -5 x 10^17 plus -(5 x 10^17 - 1) is minus 18 nines",
            joined(
                (-500_000_000_000_000_000, 0),
                (-499_999_999_999_999_999, 0),
                Decimal::plus,
            ),
            Ok((-NINES, 0)),
        ),
    ];
    let mut failures = Vec::new();
    for (case, got, want) in &cases {
        expect(&mut failures, case, got, want);
    }
    finish(&failures);
}

#[test]
#[allow(
    clippy::too_many_lines,
    reason = "one long, flat table of cases (code standard, section 5)"
)]
fn decimal_line_up_cases() {
    let cases: Vec<Case<Result<(i64, u8), Named>>> = vec![
        (
            "N8 Dec 3 gap 1: 0.3 plus 0.07 is 0.37",
            joined((3, 1), (7, 2), Decimal::plus),
            Ok((37, 2)),
        ),
        (
            "N8 Dec 3 gap 2: 0.0007 minus 0.03 is -0.0293",
            joined((7, 4), (3, 2), Decimal::minus),
            Ok((-293, 4)),
        ),
        (
            "N8 Dec 3 gap 3: 3 at 3 places plus 7 at 6 places is 3007 at 6 places",
            joined((3, 3), (7, 6), Decimal::plus),
            Ok((3_007, 6)),
        ),
        (
            "N8 Dec 3 gap 4: 7 at 4 places minus 3 is -29993 at 4 places",
            joined((7, 4), (3, 0), Decimal::minus),
            Ok((-29_993, 4)),
        ),
        (
            "N8 Dec 3 gap 5: 3 at 1 place plus 7 at 6 places is 300007 at 6 places",
            joined((3, 1), (7, 6), Decimal::plus),
            Ok((300_007, 6)),
        ),
        (
            "N8 Dec 3 gap 6: 7 at 8 places minus 3 at 2 places is -2999993 at 8 places",
            joined((7, 8), (3, 2), Decimal::minus),
            Ok((-2_999_993, 8)),
        ),
        (
            "N8 Dec 3 gap 7: 3 at 3 places plus 7 at 10 places is 30000007 at 10 places",
            joined((3, 3), (7, 10), Decimal::plus),
            Ok((30_000_007, 10)),
        ),
        (
            "N8 Dec 3 gap 8: 7 at 8 places minus 3 is -299999993 at 8 places",
            joined((7, 8), (3, 0), Decimal::minus),
            Ok((-299_999_993, 8)),
        ),
        (
            "N8 Dec 3 gap 9: 3 at 1 place plus 7 at 10 places is 3000000007 at 10 places",
            joined((3, 1), (7, 10), Decimal::plus),
            Ok((3_000_000_007, 10)),
        ),
        (
            "N8 Dec 3 gap 10: 7 at 10 places minus 3 is -29999999993 at 10 places",
            joined((7, 10), (3, 0), Decimal::minus),
            Ok((-29_999_999_993, 10)),
        ),
        (
            "N8 Dec 3 gap 11: 3 plus 7 at 11 places is 300000000007 at 11 places",
            joined((3, 0), (7, 11), Decimal::plus),
            Ok((300_000_000_007, 11)),
        ),
        (
            "N8 Dec 3 gap 12: 7 at 12 places minus 3 is -2999999999993 at 12 places",
            joined((7, 12), (3, 0), Decimal::minus),
            Ok((-2_999_999_999_993, 12)),
        ),
        (
            "N8 Dec 3 gap 13: 3 plus 7 at 13 places is 30000000000007 at 13 places",
            joined((3, 0), (7, 13), Decimal::plus),
            Ok((30_000_000_000_007, 13)),
        ),
        (
            "N8 Dec 3 gap 14: 7 at 14 places minus 3 is -299999999999993 at 14 places",
            joined((7, 14), (3, 0), Decimal::minus),
            Ok((-299_999_999_999_993, 14)),
        ),
        (
            "N8 Dec 3 gap 15: 3 plus 7 at 15 places is 3000000000000007 at 15 places",
            joined((3, 0), (7, 15), Decimal::plus),
            Ok((3_000_000_000_000_007, 15)),
        ),
        (
            "N8 Dec 3 gap 16: 7 at 16 places minus 3 is -29999999999999993 at 16 places",
            joined((7, 16), (3, 0), Decimal::minus),
            Ok((-29_999_999_999_999_993, 16)),
        ),
        (
            "N8 Dec 3 gap 17: 3 plus 7 at 17 places is 300000000000000007 at 17 places",
            joined((3, 0), (7, 17), Decimal::plus),
            Ok((300_000_000_000_000_007, 17)),
        ),
        (
            "N8 Dec 3 gap 18: 1 minus 1 at 18 places is 18 nines at 18 places",
            joined((1, 0), (1, 18), Decimal::minus),
            Ok((NINES, 18)),
        ),
        (
            "N8 Dec 3 Gen 3 184467440737095516 plus 0.16 is decimal_range: 2^64 at 2 places",
            joined((184_467_440_737_095_516, 0), (16, 2), Decimal::plus),
            refused(Refusal::DecimalRange),
        ),
        (
            "N8 Dec 3 Gen 3 18 plus 446744073709551616 at 18 places is decimal_range: 2^64",
            joined((18, 0), (446_744_073_709_551_616, 18), Decimal::plus),
            refused(Refusal::DecimalRange),
        ),
        (
            "N8 Dec 3 Gen 3 -184467440737095516 minus 0.16 is decimal_range: -2^64",
            joined((-184_467_440_737_095_516, 0), (16, 2), Decimal::minus),
            refused(Refusal::DecimalRange),
        ),
        (
            "N8 Dec 3 Gen 3 0.16 minus 184467440737095516 is decimal_range",
            joined((16, 2), (184_467_440_737_095_516, 0), Decimal::minus),
            refused(Refusal::DecimalRange),
        ),
        (
            "N8 Dec 3 1234.5678 plus 987.65 is 2222.2178",
            joined((12_345_678, 4), (98_765, 2), Decimal::plus),
            Ok((22_222_178, 4)),
        ),
        (
            "N8 Dec 3 -1234.5678 plus 987.65 is -246.9178",
            joined((-12_345_678, 4), (98_765, 2), Decimal::plus),
            Ok((-2_469_178, 4)),
        ),
        (
            "N8 Dec 3 -4321 plus -56789.012345 is -61110.012345",
            joined((-4_321, 0), (-56_789_012_345, 6), Decimal::plus),
            Ok((-61_110_012_345, 6)),
        ),
        (
            "N8 Dec 3 123456789.012 minus 9876.54321 is 123446912.46879",
            joined((123_456_789_012, 3), (987_654_321, 5), Decimal::minus),
            Ok((12_344_691_246_879, 5)),
        ),
        (
            "N8 Dec 3 -5555.5 minus 4444.4 is -9999.9",
            joined((-55_555, 1), (44_444, 1), Decimal::minus),
            Ok((-99_999, 1)),
        ),
        (
            "N8 Dec 3 1000 minus 987.654 is 12.346",
            joined((1_000, 0), (987_654, 3), Decimal::minus),
            Ok((12_346, 3)),
        ),
        (
            "N8 Dec 3 -9876543.21 minus -1234567.89 is -8641975.32",
            joined((-987_654_321, 2), (-123_456_789, 2), Decimal::minus),
            Ok((-864_197_532, 2)),
        ),
    ];
    let mut failures = Vec::new();
    for (case, got, want) in &cases {
        expect(&mut failures, case, got, want);
    }
    finish(&failures);
}
