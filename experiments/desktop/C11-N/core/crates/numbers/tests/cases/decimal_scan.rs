//! The scan of the exact side of the decimal (brief 3.5, Dec 3 and Dec 4's exact multiply;
//! guide N8, X8, X12). It walks `plus`, `minus` and `multiply` and holds each answer against a
//! rule written in this file. The rule works in whole numbers and calls no operation of
//! Numbers. Which decimals the scan walks is in `decimal_scan_pairs.rs`. `cases.rs` takes both
//! in, beside the written-out examples in `decimal_cases.rs`, `decimal_sum_cases.rs` and
//! `decimal_edge_cases.rs`.
//!
//! Its expected results are computed when it runs, not written out. The owner's ruling on X7
//! allows that, but such a result is trusted only after a reviewer has read two things:
//!
//! - **The method.** That is the rule below, read against the brief. `rule_sum` and
//!   `rule_difference` carry the larger count of places. `rule_product` carries the sum of
//!   the counts. `kept` refuses `decimal_range` past 18 nines or past 18 places, and reduces
//!   nothing. `at_places` lines up the digits.
//! - **Representative examples written out by hand.** These are every row of the three files
//!   named above. None of them uses a line of this rule, so a misreading in the rule can show
//!   there.
//!
//! The walk takes 109 end digits at every count of places from 0 to 18, which is 2,071 ends,
//! and every ordered pair of them. It then takes 20,000 pairs drawn from a fixed seed. It fails
//! on the number of pairs that differ from the rule, showing the first few.
//!
//! **What its self-checks establish.**
//!
//! - The end digits are the promised members, 109 of them. They are also worked a second way,
//!   by multiplying by ten again and again, and the two must agree. The second working is
//!   another build of the same rule for choosing them: it guards against a slip in the
//!   arithmetic, not against a misreading of that rule.
//! - Each end digit appears at every count of places from 0 to 18, and there are 2,071 ends.
//! - The grid makes the promised number of comparisons, and the sample its promised number.
//! - In the grid, the first side is the greater in as many comparisons as promised, so both
//!   orders are walked. "Greater" is the order of the written pair, digits first and then
//!   places, not the order of the two decimals by amount.
//! - Each walk, the grid and the sample, reaches both a decimal and a refusal. This counts
//!   what the rule gave, not what the build gave.
//! - On each side of the sample, at least one value has at least 15 digits and is not an end
//!   digit, so the sample reaches beyond the small sizes its draw favours.
//!
//! **What they do not establish.** They do not prove that every pair of the grid was visited.
//! The scan proves nothing for a pair it does not walk, and it catches no misreading of the
//! brief that its rule shares with the build.

use verity_numbers::decimal::Decimal;
use verity_numbers::refusal::Refusal;

use super::decimal_cases::{NINES, shown};
use super::decimal_scan_pairs::{
    PROMISED_END_PAIRS, PROMISED_REVERSED_PAIRS, PROMISED_SAMPLE, SAMPLE, check_ends, drawn,
    end_digits, ends, is_wide,
};
use super::seeded::Seeded;
use super::support::{Named, plain, refused};
use super::{expect, finish};

/// A decimal as the scan writes it: its digits and its places.
pub(crate) type Written = (i64, u8);

/// What the rule gives for a pair, or `None` where the scan's own working passed its bound.
type Ruled = Option<Result<Written, Named>>;

/// The most places a decimal holds (Dec 1).
pub(crate) const MOST_PLACES: u8 = 18;

/// How many differing pairs a failing walk shows in its message. The walk fails on the number
/// of differing pairs, whatever this is set to.
const SHOWN: usize = 4;

/// One exact operation as the scan calls it, and the rule it is held to.
struct Operation {
    case: &'static str,
    call: fn(Decimal, Decimal) -> Result<Decimal, Refusal>,
    rule: fn(Written, Written) -> Ruled,
}

/// One walk of an operation: its name in a failing case, how many pairs it promises, and, for
/// the grid, how many of them have the greater side first.
struct Walk {
    name: &'static str,
    promised: usize,
    reversed: Option<usize>,
}

/// What one walk found, counted in one pass.
#[derive(Default)]
struct Tally {
    walked: usize,
    reversed: usize,
    differing: usize,
    first_differing: Vec<String>,
    taken: usize,
    refusals: usize,
}

/// 10 to the power `exponent`. Called with 0 to 18 only: at most 10^18, below 2^60.
pub(crate) fn power_of_ten(exponent: u8) -> Option<i128> {
    10_i128.checked_pow(u32::from(exponent))
}

/// The decimal the rule gives for whole `digits` at `places`: refused as `decimal_range` when
/// the places pass 18 or the digits pass 18 nines in size (Dec 1, the brief's first table),
/// with no other change to either (Dec 2: places are kept, zeros are not stripped).
fn kept(digits: i128, places: u8) -> Ruled {
    let too_many_digits = digits.unsigned_abs() > u128::from(NINES.unsigned_abs());
    if places > MOST_PLACES || too_many_digits {
        return Some(refused(Refusal::DecimalRange));
    }
    Some(Ok((i64::try_from(digits).ok()?, places)))
}

/// `written`'s digits put at `places`, which is at least its own count. The digits are at most
/// 10^18 - 1 in size and the power at most 10^18, so the product is below 10^36: 120 bits.
fn at_places(written: Written, places: u8) -> Option<i128> {
    i128::from(written.0).checked_mul(power_of_ten(places.checked_sub(written.1)?)?)
}

/// The sum the rule gives (Dec 3): both sides put at the larger count, then added. Each side is
/// below 10^36 in size, so the sum is below 2 x 10^36: 121 bits.
fn rule_sum(first: Written, second: Written) -> Ruled {
    let places = first.1.max(second.1);
    kept(
        at_places(first, places)?.checked_add(at_places(second, places)?)?,
        places,
    )
}

/// The difference the rule gives (Dec 3): as `rule_sum`, the second side's digits negated
/// first. They are at most 10^18 - 1 in size, so the negation fits 64 bits.
fn rule_difference(first: Written, second: Written) -> Ruled {
    rule_sum(first, (second.0.checked_neg()?, second.1))
}

/// The exact product the rule gives (Dec 4): the digits multiplied, each at most 10^18 - 1 in
/// size, so below 10^36: 120 bits; the places added, at most 36, inside a `u8`.
fn rule_product(first: Written, second: Written) -> Ruled {
    let digits = i128::from(first.0).checked_mul(i128::from(second.0))?;
    kept(digits, first.1.checked_add(second.1)?)
}

impl Tally {
    /// Holds the build's answer for one pair against the rule's.
    fn check(
        &mut self,
        operation: &Operation,
        first: (Written, Decimal),
        second: (Written, Decimal),
    ) {
        self.walked = self.walked.saturating_add(1);
        let is_reversed = first.0 > second.0;
        self.reversed = self.reversed.saturating_add(usize::from(is_reversed));
        let ruled = (operation.rule)(first.0, second.0);
        let got = plain((operation.call)(first.1, second.1), shown);
        match &ruled {
            Some(Ok(_)) => self.taken = self.taken.saturating_add(1),
            Some(Err(_)) => self.refusals = self.refusals.saturating_add(1),
            None => {}
        }
        if ruled.as_ref() == Some(&got) {
            return;
        }
        self.differing = self.differing.saturating_add(1);
        if self.first_differing.len() < SHOWN {
            self.first_differing.push(format!(
                "{:?} and {:?}: got {got:?}, the rule gives {ruled:?}",
                first.0, second.0
            ));
        }
    }

    /// Notes `walk` as failing in four cases:
    ///
    /// - when any pair differed, on the number of them; the first few are shown in the message
    ///   only;
    /// - when it did not walk the number of pairs it promises;
    /// - for the grid, when the number with the greater side first is not the promised one;
    /// - when it reached only one kind of result, which would make it a walk that could not
    ///   fail one way.
    fn report(&self, failures: &mut Vec<String>, operation: &Operation, walk: &Walk) {
        let case = format!(
            "{} {}: the number of pairs that differ from the rule; the first of them: {:?}",
            operation.case, walk.name, self.first_differing
        );
        expect(failures, &case, &self.differing, &0);
        let case = format!(
            "{} {}: the number of pairs walked",
            operation.case, walk.name
        );
        expect(failures, &case, &self.walked, &walk.promised);
        if let Some(reversed) = walk.reversed {
            let case = format!(
                "{} {}: the number of pairs with the greater side first",
                operation.case, walk.name
            );
            expect(failures, &case, &self.reversed, &reversed);
        }
        let case = format!(
            "{} {} reaches a decimal and a refusal",
            operation.case, walk.name
        );
        expect(
            failures,
            &case,
            &(self.taken > 0 && self.refusals > 0),
            &true,
        );
    }
}

/// Walks `operation` over every pair of ends, then over `SAMPLE` pairs drawn from `seed`.
fn scan(operation: &Operation, seed: u64) {
    let mut failures = Vec::new();
    let digits = end_digits();
    let ends = ends(&digits, &mut failures);
    check_ends(&mut failures, &digits, &ends);
    let mut tally = Tally::default();
    for first in &ends {
        for second in &ends {
            tally.check(operation, *first, *second);
        }
    }
    let walk = Walk {
        name: "X8 over every pair of ends",
        promised: PROMISED_END_PAIRS,
        reversed: Some(PROMISED_REVERSED_PAIRS),
    };
    tally.report(&mut failures, operation, &walk);
    let mut seeded = Seeded::new(seed);
    let mut tally = Tally::default();
    let mut wide = (false, false);
    for _ in 0..SAMPLE {
        let Some((first, second)) = drawn(&mut seeded).zip(drawn(&mut seeded)) else {
            failures.push(format!("{} X12 a draw failed", operation.case));
            continue;
        };
        wide = (
            wide.0 || is_wide(first.0, &digits),
            wide.1 || is_wide(second.0, &digits),
        );
        tally.check(operation, first, second);
    }
    let case = format!(
        "{} X12 each side of the sample reaches a wide value",
        operation.case
    );
    expect(&mut failures, &case, &wide, &(true, true));
    let walk = Walk {
        name: "X12 over the seeded sample",
        promised: PROMISED_SAMPLE,
        reversed: None,
    };
    tally.report(&mut failures, operation, &walk);
    finish(&failures);
}

#[test]
fn decimal_plus_scan() {
    let operation = Operation {
        case: "N8 Dec 3 plus",
        call: Decimal::plus,
        rule: rule_sum,
    };
    scan(&operation, 0x0044_6563_0003);
}

#[test]
fn decimal_minus_scan() {
    let operation = Operation {
        case: "N8 Dec 3 minus",
        call: Decimal::minus,
        rule: rule_difference,
    };
    scan(&operation, 0x0044_6563_0103);
}

#[test]
fn decimal_multiply_scan() {
    let operation = Operation {
        case: "N8 Dec 4 exact multiply",
        call: Decimal::multiply,
        rule: rule_product,
    };
    scan(&operation, 0x0044_6563_0004);
}
