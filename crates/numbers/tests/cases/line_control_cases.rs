//! Controls for the reckoning of `line_reckoning.rs` (guide X6's habit, X7, X12): results that
//! are right, which it must pass, and results that are wrong in one way each, which it must
//! fail. Without them a scan that passes could be a scan that cannot fail. Every row was
//! worked by hand in exact fractions (`docs/proofs/NUMBERS_LINE_CASE_NOTES.md`). Nothing here
//! calls Numbers.

use super::expect;
use super::finish;
use super::line_reckoning::{
    BadnessHeld, Kind, PlaceSums, StrainHeld, Verdict, badness_check, kind, place_check, verdict,
};

/// 2^37, as the brief's table writes it.
const LIMIT: i64 = 137_438_953_472;

/// One badness the reckoning is handed: the case, the strain held as `top/bottom`, the result,
/// and whether the reckoning must pass it.
type BadnessControl = (&'static str, (i64, i64), BadnessHeld, bool);

/// A badness of two places, from its digits and its loss `top/bottom`.
const fn badness_of_digits(digits: i64, lost: (i128, i128)) -> BadnessHeld {
    BadnessHeld {
        digits,
        places: 2,
        lost,
    }
}

const BADNESS_CONTROLS: [BadnessControl; 16] = [
    (
        "3/8 is 5.27, lost -11/32",
        (3, 8),
        badness_of_digits(527, (-11, 32)),
        true,
    ),
    (
        "3/8 rounded up to 5.28, its true loss +21/32: fails on the nearest check alone",
        (3, 8),
        badness_of_digits(528, (21, 32)),
        false,
    ),
    (
        "3/8 rounded down to 5.26, its true loss -43/32: fails on the nearest check alone",
        (3, 8),
        badness_of_digits(526, (-43, 32)),
        false,
    ),
    (
        "3/8 with the sign of its loss turned",
        (3, 8),
        badness_of_digits(527, (11, 32)),
        false,
    ),
    (
        "3/8 with its loss not in lowest terms",
        (3, 8),
        badness_of_digits(527, (-22, 64)),
        false,
    ),
    (
        "3/8 at three places",
        (3, 8),
        BadnessHeld {
            digits: 5_273,
            places: 3,
            lost: (-11, 32),
        },
        false,
    ),
    (
        "13/6 is 1,017.13, lost +1/27",
        (13, 6),
        badness_of_digits(101_713, (1, 27)),
        true,
    ),
    (
        "13/6 sent down to 1,017.12",
        (13, 6),
        badness_of_digits(101_712, (-26, 27)),
        false,
    ),
    (
        "0 is 0.00, nothing lost",
        (0, 1),
        badness_of_digits(0, (0, 1)),
        true,
    ),
    (
        "5 is at the ceiling, lost -250,000",
        (5, 1),
        badness_of_digits(1_000_000, (-250_000, 1)),
        true,
    ),
    (
        "5 at the ceiling with a loss above nought",
        (5, 1),
        badness_of_digits(1_000_000, (250_000, 1)),
        false,
    ),
    (
        "5 not capped",
        (5, 1),
        badness_of_digits(1_250_000, (0, 1)),
        false,
    ),
    (
        "4442/957 is under the ceiling and rounds to 10,000.00, lost above nought",
        (4_442, 957),
        badness_of_digits(1_000_000, (304_120_000, 876_467_493)),
        true,
    ),
    (
        "2,321/500 is at the ceiling, lost -3,322,161/12,500",
        (2_321, 500),
        badness_of_digits(1_000_000, (-3_322_161, 12_500)),
        true,
    ),
    (
        "(2^37 - 1)/2^37 is 100.00, lost above nought",
        (LIMIT - 1, LIMIT),
        badness_of_digits(
            10_000,
            (
                35_417_748_621_264_641_064_960_625,
                162_259_276_829_213_363_391_578_010_288_128,
            ),
        ),
        true,
    ),
    (
        "(2^37 - 1)/2^37 capped, a product past 128 bits is a defect, not a pass",
        (LIMIT - 1, LIMIT),
        badness_of_digits(1_000_000, (0, 1)),
        false,
    ),
];

/// One place the reckoning is handed: the case, its sums, the count, the loss, and
/// whether the reckoning must pass it.
type PlaceControl = (&'static str, PlaceSums, i64, (i128, i128), bool);

const PLACE_CONTROLS: [PlaceControl; 10] = [
    (
        "10 by 1, 1, 1: 3, lost -1/3",
        PlaceSums {
            total: 10,
            running: 1,
            whole: 3,
        },
        3,
        (-1, 3),
        true,
    ),
    (
        "10 by 1, 1, 1: 4, its true loss +2/3, is not the nearest: fails on that check alone",
        PlaceSums {
            total: 10,
            running: 1,
            whole: 3,
        },
        4,
        (2, 3),
        false,
    ),
    (
        "10 by 1, 1, 1: 3 with the sign of its loss turned",
        PlaceSums {
            total: 10,
            running: 1,
            whole: 3,
        },
        3,
        (1, 3),
        false,
    ),
    (
        "9 by 6, 3, 3: 5, an exact half away from nought",
        PlaceSums {
            total: 9,
            running: 6,
            whole: 12,
        },
        5,
        (1, 2),
        true,
    ),
    (
        "9 by 6, 3, 3: 4, an exact half toward nought",
        PlaceSums {
            total: 9,
            running: 6,
            whole: 12,
        },
        4,
        (-1, 2),
        false,
    ),
    (
        "-9 by 6, 3, 3: -5, an exact half away from nought",
        PlaceSums {
            total: -9,
            running: 6,
            whole: 12,
        },
        -5,
        (-1, 2),
        true,
    ),
    (
        "-9 by 6, 3, 3: -4, an exact half toward nought",
        PlaceSums {
            total: -9,
            running: 6,
            whole: 12,
        },
        -4,
        (1, 2),
        false,
    ),
    (
        "7 by 1, 1: 7, nothing lost",
        PlaceSums {
            total: 7,
            running: 2,
            whole: 2,
        },
        7,
        (0, 1),
        true,
    ),
    (
        "7 by 1, 1: 6 is not the total",
        PlaceSums {
            total: 7,
            running: 2,
            whole: 2,
        },
        6,
        (-1, 1),
        false,
    ),
    (
        "0 by 2, 5: 0, nothing lost",
        PlaceSums {
            total: 0,
            running: 2,
            whole: 7,
        },
        0,
        (0, 1),
        true,
    ),
];

#[test]
fn badness_control_cases() {
    let mut failures = Vec::new();
    for (case, (top, bottom), given, must_pass) in BADNESS_CONTROLS {
        let name = format!("N3 Lin 3 X7 control: the reckoning of {case}");
        let passed = badness_check(StrainHeld { top, bottom }, &given).is_ok();
        expect(&mut failures, &name, &passed, &must_pass);
    }
    finish(&failures);
}

#[test]
fn place_control_cases() {
    let mut failures = Vec::new();
    for (case, place, count, lost, must_pass) in PLACE_CONTROLS {
        let name = format!("N3 Lin 7 X7 control: the reckoning of {case}");
        let passed = place_check(&place, count, lost).is_ok();
        expect(&mut failures, &name, &passed, &must_pass);
    }
    finish(&failures);
}

#[test]
fn kind_and_verdict_control_cases() {
    let mut failures = Vec::new();
    let kinds = [
        ("0/1", (0, 1), Kind::UnderCeiling),
        ("4,641/1,000", (4_641, 1_000), Kind::UnderCeiling),
        (
            "2,321/500, which is 4,642/1,000",
            (2_321, 500),
            Kind::AtCeiling,
        ),
        ("4,442/957", (4_442, 957), Kind::UnderCeiling),
        ("5", (5, 1), Kind::AtCeiling),
        ("2^37", (LIMIT, 1), Kind::AtCeiling),
        ("-2^37", (-LIMIT, 1), Kind::AtCeiling),
        ("2^37 + 1", (LIMIT + 1, 1), Kind::PastLimit),
        ("1/(2^37 + 1)", (1, LIMIT + 1), Kind::PastLimit),
        ("(2^37 - 1)/2^37", (LIMIT - 1, LIMIT), Kind::UnderCeiling),
        ("2^37/(2^37 - 1)", (LIMIT, LIMIT - 1), Kind::UnderCeiling),
    ];
    for (case, (top, bottom), want) in kinds {
        let name = format!("N3 Lin 3 Lin 5 X7 control: the kind of {case}");
        expect(
            &mut failures,
            &name,
            &kind(StrainHeld { top, bottom }),
            &Some(want),
        );
    }
    let sums: [(&str, &[i64], Verdict); 8] = [
        ("0, -1, 0", &[0, -1, 0], Verdict::WeightRange),
        ("none", &[], Verdict::NoWeight),
        ("0, 0", &[0, 0], Verdict::NoWeight),
        ("2^62, 2^62", &[1 << 62, 1 << 62], Verdict::WeightRange),
        ("2^63 - 1, 1", &[i64::MAX, 1], Verdict::WeightRange),
        ("1, 2^63 - 2", &[1, i64::MAX - 1], Verdict::Shares(i64::MAX)),
        ("2^63 - 1, 0", &[i64::MAX, 0], Verdict::Shares(i64::MAX)),
        ("5", &[5], Verdict::Shares(5)),
    ];
    for (case, weights, want) in sums {
        let name = format!("N3 Lin 8 X7 control: the verdict on the weights {case}");
        expect(&mut failures, &name, &verdict(weights), &want);
    }
    finish(&failures);
}
