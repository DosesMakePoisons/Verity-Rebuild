//! Named cases for the angle, the skew and the flip (brief 3.6, Ang 1 to Ang 5, Ang 7 and
//! Skw 1; guide N5, N6, G1, X8). Task list groups K-Ang1 to K-Ang5, K-Ang7 and K-Skw1. The
//! quarter turns of counts, Ang 6, are in `turn_cases.rs`.

use verity_numbers::angle::Angle;
use verity_numbers::length::Length;
use verity_numbers::quarter_turn::QuarterTurns;
use verity_numbers::ratio::Ratio;
use verity_numbers::refusal::Refusal;
use verity_numbers::rounding::Cause::Scale;
use verity_numbers::rounding::Direction::Nearest;
use verity_numbers::skew::Skew;

use super::length_cases::times;
use super::support::{Case, Named, plain, refused, rounding, took};
use super::{expect, finish};

/// A half turn, 180 degrees, in nanodegrees.
const HALF_TURN: i64 = 180_000_000_000;

/// A quarter turn, 90 degrees, in nanodegrees.
const QUARTER: i64 = 90_000_000_000;

/// `first` and `second`, each brought into range, joined by `join`, as a count.
fn joined(first: i64, second: i64, join: fn(Angle, Angle) -> Angle) -> i64 {
    join(
        Angle::new_by_whole_turns(first),
        Angle::new_by_whole_turns(second),
    )
    .count()
}

#[test]
#[allow(
    clippy::too_many_lines,
    reason = "one long, flat table of cases (code standard, section 5)"
)]
fn angle_cases() {
    let made = |count: i64| plain(Angle::new(count), Angle::count);
    let turned = |count: i64| Angle::new_by_whole_turns(count).count();
    let cases: Vec<Case<Result<i64, Named>>> = vec![
        (
            "N5 Ang 1 one degree is 1,000,000,000 nanodegrees",
            made(1_000_000_000),
            Ok(1_000_000_000),
        ),
        (
            "N5 Ang 2 180,000,000,000 is angle_range",
            made(HALF_TURN),
            refused(Refusal::AngleRange),
        ),
        (
            "N5 Ang 2 -180,000,000,001 is angle_range",
            made(-HALF_TURN - 1),
            refused(Refusal::AngleRange),
        ),
        (
            "N5 Ang 2 i64::MAX is angle_range",
            made(i64::MAX),
            refused(Refusal::AngleRange),
        ),
        (
            "N5 Ang 2 -180,000,000,000 is taken",
            made(-HALF_TURN),
            Ok(-HALF_TURN),
        ),
        (
            "N5 Ang 2 179,999,999,999 is taken",
            made(HALF_TURN - 1),
            Ok(HALF_TURN - 1),
        ),
        (
            "N5 Ang 3 180,000,000,000 gives -180,000,000,000",
            Ok(turned(HALF_TURN)),
            Ok(-HALF_TURN),
        ),
        (
            "N5 Ang 3 360,000,000,000 gives 0",
            Ok(turned(2 * HALF_TURN)),
            Ok(0),
        ),
        (
            "N5 Ang 3 i64::MAX gives -43,145,224,193",
            Ok(turned(i64::MAX)),
            Ok(-43_145_224_193),
        ),
        (
            "N5 Ang 3 -180,000,000,001 gives 179,999,999,999",
            Ok(turned(-HALF_TURN - 1)),
            Ok(HALF_TURN - 1),
        ),
        (
            "N5 Ang 3 i64::MIN gives 43,145,224,192",
            Ok(turned(i64::MIN)),
            Ok(43_145_224_192),
        ),
        (
            "N5 Ang 3 -180,000,000,000 stays",
            Ok(turned(-HALF_TURN)),
            Ok(-HALF_TURN),
        ),
        (
            "N5 Ang 3 -360,000,000,000 gives 0",
            Ok(turned(-2 * HALF_TURN)),
            Ok(0),
        ),
        (
            "G1 Ang 4 179,999,999,999 plus 1 is -180,000,000,000",
            Ok(joined(HALF_TURN - 1, 1, Angle::plus)),
            Ok(-HALF_TURN),
        ),
        (
            "G1 Ang 4 -180,000,000,000 minus 1 is 179,999,999,999",
            Ok(joined(-HALF_TURN, 1, Angle::minus)),
            Ok(HALF_TURN - 1),
        ),
        (
            "G1 Ang 4 170 degrees plus 170 degrees is -20 degrees",
            Ok(joined(170_000_000_000, 170_000_000_000, Angle::plus)),
            Ok(-20_000_000_000),
        ),
        (
            "G1 Ang 4 -170 degrees minus 170 degrees is 20 degrees",
            Ok(joined(-170_000_000_000, 170_000_000_000, Angle::minus)),
            Ok(20_000_000_000),
        ),
        (
            "G1 Ang 4 the half turn plus the half turn is 0",
            Ok(joined(-HALF_TURN, -HALF_TURN, Angle::plus)),
            Ok(0),
        ),
        (
            "N5 Ang 4 30 degrees minus 50 degrees is -20 degrees",
            Ok(joined(30_000_000_000, 50_000_000_000, Angle::minus)),
            Ok(-20_000_000_000),
        ),
        (
            "G1 Ang 4 the half turn negated is itself",
            Ok(Angle::new_by_whole_turns(-HALF_TURN).negate().count()),
            Ok(-HALF_TURN),
        ),
        (
            "N5 Ang 4 -90 degrees negated is 90 degrees",
            Ok(Angle::new_by_whole_turns(-QUARTER).negate().count()),
            Ok(QUARTER),
        ),
        (
            "G1 Ang 4 0 negated is 0",
            Ok(Angle::new_by_whole_turns(0).negate().count()),
            Ok(0),
        ),
    ];
    let mut failures = Vec::new();
    for (case, got, want) in &cases {
        expect(&mut failures, case, got, want);
    }
    let ordered = Angle::new(-QUARTER)
        .and_then(|lower| Ok(lower < Angle::new(QUARTER)? && lower == Angle::new(-QUARTER)?));
    expect(
        &mut failures,
        "N5 Ang 1 order and equality go by count",
        &ordered,
        &Ok(true),
    );
    finish(&failures);
}

#[test]
fn quarter_turn_count_cases() {
    let cases: [(&str, i64, Option<QuarterTurns>); 10] = [
        ("N6 Ang 5 0 is no quarter turn", 0, Some(QuarterTurns::Zero)),
        (
            "N6 Ang 5 90,000,000,000 is one quarter turn",
            QUARTER,
            Some(QuarterTurns::One),
        ),
        (
            "N6 Ang 5 -180,000,000,000 is two quarter turns",
            -HALF_TURN,
            Some(QuarterTurns::Two),
        ),
        (
            "N6 Ang 5 -90,000,000,000 is three quarter turns",
            -QUARTER,
            Some(QuarterTurns::Three),
        ),
        (
            "N6 Ang 5 90,000,000,001 is not a quarter turn",
            QUARTER + 1,
            None,
        ),
        (
            "N6 Ang 5 89,999,999,999 is not a quarter turn",
            QUARTER - 1,
            None,
        ),
        ("N6 Ang 5 1 is not a quarter turn", 1, None),
        ("N6 Ang 5 -1 is not a quarter turn", -1, None),
        (
            "N6 Ang 5 179,999,999,999 is not a quarter turn",
            HALF_TURN - 1,
            None,
        ),
        (
            "N6 Ang 5 45 degrees is not a quarter turn",
            45_000_000_000,
            None,
        ),
    ];
    let mut failures = Vec::new();
    for (case, count, want) in cases {
        expect(
            &mut failures,
            case,
            &Angle::new(count).map(Angle::quarter_turns),
            &Ok(want),
        );
    }
    finish(&failures);
}

#[test]
fn skew_cases() {
    let made = |count: i64| plain(Skew::new(count), Skew::count);
    let cases: Vec<Case<Result<i64, Named>>> = vec![
        (
            "N5 Skw 1 90,000,000,000 is skew_range",
            made(QUARTER),
            refused(Refusal::SkewRange),
        ),
        (
            "N5 Skw 1 -90,000,000,000 is skew_range",
            made(-QUARTER),
            refused(Refusal::SkewRange),
        ),
        (
            "N5 Skw 1 i64::MIN is skew_range",
            made(i64::MIN),
            refused(Refusal::SkewRange),
        ),
        (
            "N5 Skw 1 89,999,999,999 is taken",
            made(QUARTER - 1),
            Ok(QUARTER - 1),
        ),
        (
            "N5 Skw 1 -89,999,999,999 is taken",
            made(1 - QUARTER),
            Ok(1 - QUARTER),
        ),
        ("N5 Skw 1 0 is taken", made(0), Ok(0)),
        (
            "N5 Skw 1 89,999,999,999 negated is -89,999,999,999",
            plain(Skew::new(QUARTER - 1).map(Skew::negate), Skew::count),
            Ok(1 - QUARTER),
        ),
    ];
    let mut failures = Vec::new();
    for (case, got, want) in &cases {
        expect(&mut failures, case, got, want);
    }
    let ordered =
        Skew::new(-5).and_then(|lower| Ok(lower < Skew::new(5)? && lower == Skew::new(-5)?));
    expect(
        &mut failures,
        "N5 Skw 1 order and equality go by count",
        &ordered,
        &Ok(true),
    );
    finish(&failures);
}

#[test]
#[allow(
    clippy::too_many_lines,
    reason = "one long, flat table of cases (code standard, section 5)"
)]
fn flip_cases() {
    let near = rounding(Nearest, Scale);
    let mut failures = Vec::new();
    expect(
        &mut failures,
        "N6 Ang 7 a pure flip: 9 times -1/1 is -9, nothing lost",
        &times(9, (-1, 1), near),
        &took(-9, (0, 1), Scale),
    );
    expect(
        &mut failures,
        "N6 Ang 7 a pure flip of the first axis leaves the second: 10 times 1/1 is 10",
        &times(10, (1, 1), near),
        &took(10, (0, 1), Scale),
    );
    expect(
        &mut failures,
        "N6 Ang 7 1 times -1/2, nearest, is -1, lost -1/2",
        &times(1, (-1, 2), near),
        &took(-1, (-1, 2), Scale),
    );
    expect(
        &mut failures,
        "N6 Ang 7 the mirror of it: 1 times 1/2, nearest, is 1, lost +1/2",
        &times(1, (1, 2), near),
        &took(1, (1, 2), Scale),
    );
    let flip = |top: i64, bottom: i64| {
        plain(Ratio::new(top, bottom).map(Ratio::negate), |ratio| {
            (ratio.top(), ratio.bottom())
        })
    };
    expect(
        &mut failures,
        "N6 Ang 7 a flip of the scale 1/1 is -1/1",
        &flip(1, 1),
        &Ok((-1, 1)),
    );
    expect(
        &mut failures,
        "N6 Ang 7 a flip of the scale 5/4 is -5/4",
        &flip(5, 4),
        &Ok((-5, 4)),
    );
    let twice = plain(
        Ratio::new(5, 4).map(|ratio| ratio.negate().negate()),
        |ratio| (ratio.top(), ratio.bottom()),
    );
    expect(
        &mut failures,
        "N6 Ang 7 two flips undo each other",
        &twice,
        &Ok((5, 4)),
    );
    expect(
        &mut failures,
        "N6 Ang 7 zero has no sign: 0/1 flipped is 0/1",
        &flip(0, 1),
        &Ok((0, 1)),
    );
    let flipped = Ratio::new(-1, 1).and_then(|flip| {
        let first = Length::new(9)?.scale(flip, near)?.result();
        Ok((first.count(), Length::new(10)?.count()))
    });
    expect(
        &mut failures,
        "N6 Ang 7 a pure flip of the first axis sends (9, 10) to (-9, 10)",
        &flipped,
        &Ok((-9, 10)),
    );
    finish(&failures);
}
