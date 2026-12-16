//! Which decimals the scan in `decimal_scan.rs` walks (guide N8, X8, X12): the end digits, each
//! at every count of places, and the pairs drawn from a fixed seed. It also holds the checks
//! that the ends are the promised ones, and the counts each walk promises. `decimal_scan.rs` is
//! its only user; how a walk compares a pair, and the rule it is held to, are there.

use std::collections::BTreeSet;

use verity_numbers::decimal::Decimal;

use super::decimal_cases::NINES;
use super::decimal_scan::{MOST_PLACES, Written, power_of_ten};
use super::expect;
use super::seeded::Seeded;

/// How many pairs the seeded sample draws for each operation (X12).
pub(crate) const SAMPLE: usize = 20_000;

/// What the opening comment of `decimal_scan.rs` promises: the number of end digits and of
/// ends, and the pairs each walk takes. They are written apart from the code that makes the
/// walk, so that a change to one alone fails.
const PROMISED_DIGITS: usize = 109;
const PROMISED_ENDS: usize = 2_071;
pub(crate) const PROMISED_END_PAIRS: usize = 4_289_041;
pub(crate) const PROMISED_SAMPLE: usize = 20_000;

/// The grid's pairs whose first side is the greater, places included: all 2,071 ends differ, so
/// of the 2,071 x 2,071 ordered pairs, 2,071 are a side with itself and half the rest, 2,071 x
/// 2,070 / 2, have the greater side first.
pub(crate) const PROMISED_REVERSED_PAIRS: usize = 2_143_485;

/// A sampled side counts as wide with at least 15 digits, and when it is not one of the end
/// digits, so that the sample shows it reaches beyond the small sizes it favours.
const WIDE: i64 = 100_000_000_000_000;

/// The digits the walk takes: 0, and each of 10^k - 1, 10^k and 10^k + 1, for k from 0 to 18,
/// that lies from 1 to 18 nines, with its negative. So each power of ten a sum can be scaled
/// by meets digits on both sides of where it passes 18 digits (Dec 3), and the products
/// (10^i - 1)(10^j + 1), 10^i x 10^j and the like, with i + j = 18, sit on both sides of 18
/// nines (Dec 4).
pub(crate) fn end_digits() -> BTreeSet<i64> {
    let powers = (0..=MOST_PLACES)
        .filter_map(power_of_ten)
        .filter_map(|power| i64::try_from(power).ok());
    let near = powers.flat_map(|power| [power.checked_sub(1), Some(power), power.checked_add(1)]);
    let inside = near.flatten().filter(|value| (1..=NINES).contains(value));
    let signed = inside.flat_map(|value| [Some(value), value.checked_neg()]);
    signed.flatten().chain([0]).collect()
}

/// Each of `digits` at every count of places, 0 to 18, each with its decimal.
pub(crate) fn ends(digits: &BTreeSet<i64>, failures: &mut Vec<String>) -> Vec<(Written, Decimal)> {
    let mut list = Vec::new();
    for &digits in digits {
        for places in 0..=MOST_PLACES {
            match Decimal::new(digits, places) {
                Ok(decimal) => list.push(((digits, places), decimal)),
                Err(refusal) => failures.push(format!(
                    "N8 Dec 1 the scan's end {digits} with {places} places: refused {refusal:?}"
                )),
            }
        }
    }
    list
}

/// Notes as failing any way the walk's ends differ from what the opening comment of
/// `decimal_scan.rs` promises: the end digits, member by member and in number, and each of them
/// at every count of places.
pub(crate) fn check_ends(
    failures: &mut Vec<String>,
    digits: &BTreeSet<i64>,
    ends: &[(Written, Decimal)],
) {
    let by_hand = end_digits_by_hand().unwrap_or_default();
    expect(
        failures,
        "N8 X8 the scan's end digits are 0, and 10^k - 1, 10^k and 10^k + 1 in range, signed",
        digits,
        &by_hand,
    );
    expect(
        failures,
        "N8 X8 the scan walks 109 end digits",
        &digits.len(),
        &PROMISED_DIGITS,
    );
    expect(
        failures,
        "N8 X8 the scan walks 2,071 ends",
        &ends.len(),
        &PROMISED_ENDS,
    );
    let held: BTreeSet<Written> = ends.iter().map(|(written, _)| *written).collect();
    let wanted = by_hand
        .iter()
        .flat_map(|&value| (0..=18_u8).map(move |places| (value, places)));
    let missing: Vec<Written> = wanted.filter(|end| !held.contains(end)).collect();
    expect(
        failures,
        "N8 X8 every end digit is walked at every count of places, 0 to 18",
        &missing,
        &Vec::new(),
    );
}

/// One drawn decimal. Each draw chooses a ceiling of digits from 0 to 18, then signed digits
/// within that ceiling, then places from 0 to 18. Choosing the ceiling first favours small
/// sizes far more than one draw over the whole range would. The ceilings come out roughly,
/// not exactly, alike in number. Any number under a ceiling can come, zero included.
pub(crate) fn drawn(seeded: &mut Seeded) -> Option<(Written, Decimal)> {
    let count = u8::try_from(seeded.within(0, 18)).ok()?;
    let largest = i64::try_from(power_of_ten(count)?.checked_sub(1)?).ok()?;
    let digits = seeded.within(largest.checked_neg()?, largest);
    let places = u8::try_from(seeded.within(0, 18)).ok()?;
    Some(((digits, places), Decimal::new(digits, places).ok()?))
}

/// Whether a sampled side is wide: at least 15 digits, and not one of the end digits.
pub(crate) fn is_wide(side: Written, end_digits: &BTreeSet<i64>) -> bool {
    side.0.unsigned_abs() >= WIDE.unsigned_abs() && !end_digits.contains(&side.0)
}

/// The end digits worked a second way, by multiplying by ten again and again rather than by
/// `power_of_ten`. A power left out of `end_digits` then shows as a missing member. 10^18 + 1
/// is the largest value formed, below 2^63.
fn end_digits_by_hand() -> Option<BTreeSet<i64>> {
    let mut powers = vec![1_i64];
    while powers.len() < 19 {
        let next = powers.last()?.checked_mul(10)?;
        powers.push(next);
    }
    let mut digits = BTreeSet::from([0_i64]);
    for power in powers {
        let near = [power.checked_sub(1)?, power, power.checked_add(1)?];
        let inside: Vec<i64> = near
            .into_iter()
            .filter(|value| (1..=NINES).contains(value))
            .collect();
        for value in inside {
            digits.insert(value);
            digits.insert(value.checked_neg()?);
        }
    }
    Some(digits)
}
