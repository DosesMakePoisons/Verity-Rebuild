//! Named cases for the rounding from a double across the edge of its type's range (brief Dbl 1,
//! Dec 7, decision 16; guide N5, N1, N7, G1): the range is checked after the rounding, in the
//! direction asked, so where nearest falls out of range a direction toward zero still gives
//! the last legal count. Added after review, 2026-12-10, with the precedence of `not_finite`
//! over a range name for an infinity times a large ratio (Gen 4). Every number was worked by
//! the case writer with exact fractions. Task list groups K-Dbl1 and K-Dbl4.

use verity_numbers::child_steps::ChildSteps;
use verity_numbers::double::{child_steps_from_bits, length_from_bits, skew_from_bits};
use verity_numbers::length::Length;
use verity_numbers::ratio::Ratio;
use verity_numbers::refusal::Refusal;
use verity_numbers::rounding::Cause::Typed;
use verity_numbers::rounding::Direction::{self, Down, Nearest, Up};
use verity_numbers::skew::Skew;

use super::support::{Case, LIMIT, Seen, refused, rounding, seen, took};
use super::{expect, finish};

/// 89,999,999,999.5 and its negative, exactly.
const SKEW_HALF: u64 = 0x4234_F46B_03FF_8000;
const MINUS_SKEW_HALF: u64 = 0xC234_F46B_03FF_8000;
/// A double just under 90 degrees: 395,824,185,997,161/2^42, which is
/// 773,094,113,275,705,078,125/2^33 nanodegrees, a little over 89,999,999,999.5.
const NEAR_NINETY: u64 = 0x4056_7FFF_FFFF_7690;
const MINUS_NEAR_NINETY: u64 = 0xC056_7FFF_FFFF_7690;
/// (2^54 - 1)/3 = 6,004,799,503,160,661, exactly a double; times 3/2 it is exactly the
/// largest count plus 1/2.
const THIRD: u64 = 0x4335_5555_5555_5555;
const MINUS_THIRD: u64 = 0xC335_5555_5555_5555;
/// The largest skew.
const MOST_SKEW: i64 = 89_999_999_999;
/// What is lost rounding `NEAR_NINETY` down: 4,295,012,717/2^33.
const NEAR_LOSS: (i128, i128) = (4_295_012_717, 8_589_934_592);

/// `bits` times `top`/`bottom` to a skew, rounded `direction`.
fn skew(bits: u64, (top, bottom): (i64, i64), direction: Direction) -> Seen<i64> {
    let got = Ratio::new(top, bottom)
        .and_then(|ratio| skew_from_bits(bits, ratio, rounding(direction, Typed)));
    seen(got, Skew::count)
}

/// `bits` times 3/2 to a length, rounded `direction`.
fn length(bits: u64, direction: Direction) -> Seen<i64> {
    let got = Ratio::new(3, 2)
        .and_then(|ratio| length_from_bits(bits, ratio, rounding(direction, Typed)));
    seen(got, Length::count)
}

/// `bits` times 3/2 to a count of child steps, rounded `direction`.
fn child_steps(bits: u64, direction: Direction) -> Seen<i64> {
    let got = Ratio::new(3, 2)
        .and_then(|ratio| child_steps_from_bits(bits, ratio, rounding(direction, Typed)));
    seen(got, ChildSteps::count)
}

#[test]
#[allow(
    clippy::too_many_lines,
    reason = "one long, flat table of cases (code standard, section 5)"
)]
fn double_across_the_limit_cases() {
    let one = (1, 1);
    let nano = (1_000_000_000, 1);
    let skew_out = || refused(Refusal::SkewRange);
    let length_out = || refused(Refusal::LengthRange);
    let child_out = || refused(Refusal::ChildStepRange);
    let cases: Vec<Case<Seen<i64>>> = vec![
        (
            "N5 Dbl 1 Dec 7 89,999,999,999.5 nanodegrees of skew, down, is 89,999,999,999, lost -1/2",
            skew(SKEW_HALF, one, Down),
            took(MOST_SKEW, (-1, 2), Typed),
        ),
        (
            "N5 Dbl 1 Dec 7 89,999,999,999.5 nanodegrees of skew, nearest, is skew_range",
            skew(SKEW_HALF, one, Nearest),
            skew_out(),
        ),
        (
            "N5 Dbl 1 Dec 7 89,999,999,999.5 nanodegrees of skew, up, is skew_range",
            skew(SKEW_HALF, one, Up),
            skew_out(),
        ),
        (
            "N5 Dbl 1 Dec 7 -89,999,999,999.5 nanodegrees of skew, up, is -89,999,999,999, lost +1/2",
            skew(MINUS_SKEW_HALF, one, Up),
            took(-MOST_SKEW, (1, 2), Typed),
        ),
        (
            "N5 Dbl 1 Dec 7 -89,999,999,999.5 nanodegrees of skew, nearest, is skew_range",
            skew(MINUS_SKEW_HALF, one, Nearest),
            skew_out(),
        ),
        (
            "N5 Dbl 1 Dec 7 -89,999,999,999.5 nanodegrees of skew, down, is skew_range",
            skew(MINUS_SKEW_HALF, one, Down),
            skew_out(),
        ),
        (
            "N5 Dbl 1 decision 16 the double just under 90 degrees, down, is 89,999,999,999, lost -4,295,012,717/8,589,934,592",
            skew(NEAR_NINETY, nano, Down),
            took(MOST_SKEW, (-NEAR_LOSS.0, NEAR_LOSS.1), Typed),
        ),
        (
            "N5 Dbl 1 decision 16 the double just under 90 degrees, nearest, is skew_range",
            skew(NEAR_NINETY, nano, Nearest),
            skew_out(),
        ),
        (
            "N5 Dbl 1 decision 16 the double just under 90 degrees, up, is skew_range",
            skew(NEAR_NINETY, nano, Up),
            skew_out(),
        ),
        (
            "N5 Dbl 1 decision 16 its mirror, up, is -89,999,999,999, lost +4,295,012,717/8,589,934,592",
            skew(MINUS_NEAR_NINETY, nano, Up),
            took(-MOST_SKEW, NEAR_LOSS, Typed),
        ),
        (
            "N5 Dbl 1 decision 16 its mirror, nearest, is skew_range",
            skew(MINUS_NEAR_NINETY, nano, Nearest),
            skew_out(),
        ),
        (
            "N5 Dbl 1 decision 16 its mirror, down, is skew_range",
            skew(MINUS_NEAR_NINETY, nano, Down),
            skew_out(),
        ),
        (
            "N1 Dbl 1 (2^54-1)/3 times 3/2 is the largest length and a half: down is the largest length, lost -1/2",
            length(THIRD, Down),
            took(LIMIT, (-1, 2), Typed),
        ),
        (
            "N1 Dbl 1 the largest length and a half, nearest, is length_range",
            length(THIRD, Nearest),
            length_out(),
        ),
        (
            "N1 Dbl 1 the largest length and a half, up, is length_range",
            length(THIRD, Up),
            length_out(),
        ),
        (
            "N1 Dbl 1 minus the largest length and a half, up, is the smallest length, lost +1/2",
            length(MINUS_THIRD, Up),
            took(-LIMIT, (1, 2), Typed),
        ),
        (
            "N1 Dbl 1 minus the largest length and a half, nearest, is length_range",
            length(MINUS_THIRD, Nearest),
            length_out(),
        ),
        (
            "N1 Dbl 1 minus the largest length and a half, down, is length_range",
            length(MINUS_THIRD, Down),
            length_out(),
        ),
        (
            "N7 Dbl 1 the largest count of child steps and a half, down, is the largest count, lost -1/2",
            child_steps(THIRD, Down),
            took(LIMIT, (-1, 2), Typed),
        ),
        (
            "N7 Dbl 1 the largest count of child steps and a half, nearest, is child_step_range",
            child_steps(THIRD, Nearest),
            child_out(),
        ),
        (
            "N7 Dbl 1 the largest count of child steps and a half, up, is child_step_range",
            child_steps(THIRD, Up),
            child_out(),
        ),
        (
            "N7 Dbl 1 minus the largest count and a half, up, is the smallest count, lost +1/2",
            child_steps(MINUS_THIRD, Up),
            took(-LIMIT, (1, 2), Typed),
        ),
        (
            "N7 Dbl 1 minus the largest count and a half, nearest, is child_step_range",
            child_steps(MINUS_THIRD, Nearest),
            child_out(),
        ),
        (
            "N7 Dbl 1 minus the largest count and a half, down, is child_step_range",
            child_steps(MINUS_THIRD, Down),
            child_out(),
        ),
    ];
    let mut failures = Vec::new();
    for (case, got, want) in &cases {
        expect(&mut failures, case, got, want);
    }
    finish(&failures);
}

#[test]
fn infinity_before_range_cases() {
    let how = rounding(Nearest, Typed);
    let infinity = 0x7FF0_0000_0000_0000_u64;
    let largest = Ratio::new(i64::MAX, 1);
    let length = seen(
        largest.and_then(|ratio| length_from_bits(infinity, ratio, how)),
        Length::count,
    );
    let steps = seen(
        largest.and_then(|ratio| child_steps_from_bits(infinity, ratio, how)),
        ChildSteps::count,
    );
    let skew = seen(
        largest.and_then(|ratio| skew_from_bits(infinity, ratio, how)),
        Skew::count,
    );
    let mut failures = Vec::new();
    let want = refused(Refusal::NotFinite);
    expect(
        &mut failures,
        "R10 Gen 4 Dbl 2 an infinity times (2^63-1)/1 is not_finite, not length_range",
        &length,
        &want,
    );
    expect(
        &mut failures,
        "R10 Gen 4 Dbl 2 an infinity times (2^63-1)/1 is not_finite, not child_step_range",
        &steps,
        &want,
    );
    expect(
        &mut failures,
        "R10 Gen 4 Dbl 2 an infinity times (2^63-1)/1 is not_finite, not skew_range",
        &skew,
        &want,
    );
    finish(&failures);
}
