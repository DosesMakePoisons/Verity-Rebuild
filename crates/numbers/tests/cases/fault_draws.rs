//! The inputs for K-Fault's sample (`fault_sample_cases.rs`): the ends of each operand's
//! range, zero and one each side of it, laid out so that every ordered pair of ends of any
//! two operands meets in some draw (counted by `pair_cases`), and 1,200 fixed-seed draws
//! (X12). Task list group K-Fault (amended 2026-12-10; the pairing fixed after review).

use std::collections::BTreeSet;

use verity_numbers::rounding::Direction::{self, Down, Nearest, Up};

use super::seeded::Seeded;
use super::support::LIMIT;
use super::{expect, finish};

/// 2^63 - 1, and the most digits a decimal holds.
const MOST: i64 = i64::MAX;
const NINES: i64 = 999_999_999_999_999_999;

/// The ends, zero and each side of it, for a whole-number operand: those of a length and a
/// count of child steps, those of `i64`, and those of an angle and a skew.
const COUNTS: [i64; 18] = [
    i64::MIN,
    -LIMIT - 1,
    -LIMIT,
    -LIMIT + 1,
    -1,
    0,
    1,
    LIMIT - 1,
    LIMIT,
    LIMIT + 1,
    i64::MAX,
    9_007_199_254_740,
    -180_000_000_000,
    179_999_999_999,
    180_000_000_000,
    89_999_999_999,
    -90_000_000_000,
    90_000_000_000,
];
/// The ends of a ratio's top and bottom, zero, each side of it, and makers' refusals.
const RATIOS: [(i64, i64); 16] = [
    (MOST, 1),
    (-MOST, 1),
    (1, MOST),
    (-1, MOST),
    (MOST, MOST - 1),
    (-MOST, MOST - 1),
    (0, 1),
    (1, 1),
    (-1, 1),
    (1, 2),
    (-1, 2),
    (i64::MIN, 2),
    (i64::MIN, 1),
    (1, i64::MIN),
    (5, 0),
    (1_000, 1),
];
/// The ends of a decimal's digits and places, zero, each side of it, and two past them.
const DECIMALS: [(i64, u8); 12] = [
    (NINES, 18),
    (-NINES, 18),
    (NINES, 0),
    (-NINES, 0),
    (0, 0),
    (0, 18),
    (1, 0),
    (-1, 0),
    (1, 18),
    (-1, 18),
    (NINES + 1, 0),
    (5, 19),
];
/// Counts of places asked for: the ends, and two past them.
const PLACES: [u8; 6] = [0, 1, 17, 18, 19, 255];
/// A double's bits: zero both ways, the smallest and largest finite both ways, the
/// infinities, a not-a-number, 1 both ways, 2^53, 2^-127 and the largest subnormal.
const BITS: [u64; 14] = [
    0,
    0x8000_0000_0000_0000,
    1,
    0x8000_0000_0000_0001,
    0x7FEF_FFFF_FFFF_FFFF,
    0xFFEF_FFFF_FFFF_FFFF,
    0x7FF0_0000_0000_0000,
    0xFFF0_0000_0000_0000,
    0x7FF8_0000_0000_0000,
    0x3FF0_0000_0000_0000,
    0xBFF0_0000_0000_0000,
    0x4340_0000_0000_0000,
    0x3800_0000_0000_0000,
    0x000F_FFFF_FFFF_FFFF,
];
const DIRECTIONS: [Direction; 3] = [Nearest, Down, Up];

/// The operands of one call; each operation takes those it needs.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Draw {
    pub(crate) count: i64,
    pub(crate) other: i64,
    pub(crate) ratio: (i64, i64),
    pub(crate) second: (i64, i64),
    pub(crate) decimal: (i64, u8),
    pub(crate) divisor: (i64, u8),
    pub(crate) places: u8,
    pub(crate) bits: u64,
    pub(crate) direction: Direction,
}

/// The item of `list` at `index`, going round.
fn pick<T: Copy>(list: &[T], index: usize, fallback: T) -> T {
    index
        .checked_rem(list.len())
        .and_then(|at| list.get(at))
        .copied()
        .unwrap_or(fallback)
}

/// A prime no smaller than the longest list of ends (`COUNTS`, 18).
const ROUND: usize = 19;

/// The edge draws: for each `first` and `second` from 0 to 18, operand number k takes the
/// end (`first` + k x `second`) mod 19, taken round its own list. As 19 is prime and the
/// multipliers 0 to 8 differ, any two operands meet all 19 x 19 pairs of those numbers, so
/// every pair of their ends: 361 draws. `pair_cases` below counts this rather than trusting
/// the argument.
pub(crate) fn edge_draws() -> Vec<Draw> {
    let mut draws = Vec::new();
    for (first, second) in
        (0..ROUND).flat_map(|first| (0..ROUND).map(move |second| (first, second)))
    {
        let end = |operand: usize| {
            let mixed = first.saturating_add(second.saturating_mul(operand));
            mixed.checked_rem(ROUND).unwrap_or(0)
        };
        draws.push(Draw {
            count: pick(&COUNTS, end(0), 0),
            other: pick(&COUNTS, end(1), 0),
            ratio: pick(&RATIOS, end(2), (1, 1)),
            second: pick(&RATIOS, end(3), (1, 1)),
            decimal: pick(&DECIMALS, end(4), (0, 0)),
            divisor: pick(&DECIMALS, end(5), (1, 0)),
            places: pick(&PLACES, end(6), 0),
            bits: pick(&BITS, end(7), 0),
            direction: pick(&DIRECTIONS, end(8), Nearest),
        });
    }
    draws
}

/// The operands of a draw, each with its name and how many ends it has.
const OPERANDS: [(&str, usize); 9] = [
    ("count", COUNTS.len()),
    ("other", COUNTS.len()),
    ("ratio", RATIOS.len()),
    ("second", RATIOS.len()),
    ("decimal", DECIMALS.len()),
    ("divisor", DECIMALS.len()),
    ("places", PLACES.len()),
    ("bits", BITS.len()),
    ("direction", DIRECTIONS.len()),
];

/// The value of operand number `operand` of `draw`, as a pair of whole numbers to count by.
fn value(draw: &Draw, operand: usize) -> (i128, i128) {
    let direction = match draw.direction {
        Nearest => 0,
        Down => 1,
        Up => 2,
    };
    let values = [
        (i128::from(draw.count), 0),
        (i128::from(draw.other), 0),
        (i128::from(draw.ratio.0), i128::from(draw.ratio.1)),
        (i128::from(draw.second.0), i128::from(draw.second.1)),
        (i128::from(draw.decimal.0), i128::from(draw.decimal.1)),
        (i128::from(draw.divisor.0), i128::from(draw.divisor.1)),
        (i128::from(draw.places), 0),
        (i128::from(draw.bits), 0),
        (direction, 0),
    ];
    values.get(operand).copied().unwrap_or((-1, -1))
}

#[test]
fn pair_cases() {
    let draws = edge_draws();
    let mut failures = Vec::new();
    let pairs = (0..OPERANDS.len())
        .flat_map(|first| (0..OPERANDS.len()).map(move |second| (first, second)));
    for (first, second) in pairs.filter(|(first, second)| first != second) {
        let met: BTreeSet<((i128, i128), (i128, i128))> = draws
            .iter()
            .map(|draw| (value(draw, first), value(draw, second)))
            .collect();
        let ((first_name, first_ends), (second_name, second_ends)) = (
            OPERANDS.get(first).copied().unwrap_or(("?", 0)),
            OPERANDS.get(second).copied().unwrap_or(("?", 0)),
        );
        let case = format!(
            "X8 C16 the edge draws meet every ordered pair of ends of {first_name} and {second_name}"
        );
        expect(
            &mut failures,
            &case,
            &met.len(),
            &first_ends.saturating_mul(second_ends),
        );
    }
    let ratio_pairs: BTreeSet<((i128, i128), (i128, i128))> = draws
        .iter()
        .map(|draw| (value(draw, 2), value(draw, 3)))
        .collect();
    expect(
        &mut failures,
        "X8 C16 the two ratios of the edge draws meet in all 256 ordered pairs",
        &ratio_pairs.len(),
        &256,
    );
    let decimal_pairs: BTreeSet<((i128, i128), (i128, i128))> = draws
        .iter()
        .map(|draw| (value(draw, 4), value(draw, 5)))
        .collect();
    expect(
        &mut failures,
        "X8 C16 the decimal and its divisor meet in all 144 ordered pairs",
        &decimal_pairs.len(),
        &144,
    );
    finish(&failures);
}

/// A ratio drawn across its whole range, or small.
fn drawn_ratio(seeded: &mut Seeded, wide: bool) -> (i64, i64) {
    if wide {
        return (seeded.within(-MOST, MOST), seeded.within(1, MOST));
    }
    (seeded.within(-5_000, 5_000), seeded.within(1, 5_000))
}

/// A decimal drawn across its whole range.
fn drawn_decimal(seeded: &mut Seeded) -> (i64, u8) {
    let places = u8::try_from(seeded.within(0, 18)).unwrap_or(0);
    (seeded.within(-NINES, NINES), places)
}

/// A double's bits: the raw 64 bits, or a sign, a fraction and an exponent near 1.
fn drawn_bits(seeded: &mut Seeded, raw: bool) -> u64 {
    let bits = seeded.next_bits();
    if raw {
        return bits;
    }
    let exponent = u64::try_from(seeded.within(1_023 - 70, 1_023 + 70)).unwrap_or(1_023);
    (bits & 0x800F_FFFF_FFFF_FFFF) | (exponent << 52)
}

/// 1,200 fixed-seed draws (X12).
pub(crate) fn sample_draws() -> Vec<Draw> {
    let mut seeded = Seeded::new(0x0046_6175_6C74);
    (0..1_200_u32)
        .map(|index| {
            let wide = index.is_multiple_of(2);
            let raw = i64::from_ne_bytes(seeded.next_bits().to_ne_bytes());
            let count = if index.is_multiple_of(8) {
                raw
            } else {
                seeded.within(-LIMIT, LIMIT)
            };
            Draw {
                count,
                other: seeded.within(-LIMIT, LIMIT),
                ratio: drawn_ratio(&mut seeded, wide),
                second: drawn_ratio(&mut seeded, !wide),
                decimal: drawn_decimal(&mut seeded),
                divisor: drawn_decimal(&mut seeded),
                places: u8::try_from(seeded.within(0, 20)).unwrap_or(0),
                bits: drawn_bits(&mut seeded, wide),
                direction: pick(&DIRECTIONS, usize::try_from(index).unwrap_or(0), Nearest),
            }
        })
        .collect()
}
