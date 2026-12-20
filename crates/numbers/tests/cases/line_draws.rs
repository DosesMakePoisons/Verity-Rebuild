//! The draws of the seeded scans in `line_scan.rs` (guide X12): which strains and which
//! sharings each scan walks, and how many of each kind. It uses the fixed-seed generator of
//! `seeded.rs` and the standard library alone, and calls nothing of Numbers.
//!
//! - **Strains,** in five kinds: small ones; ones of every size up to 2^37; ones at the edge
//!   of the ceiling, the least top whose cube is at least 100 times the cube of the bottom and
//!   three either side of it; ones with a top and bottom near 2^37 and near each other; and
//!   ones drawn as past the limit (a fraction reduces, so many end inside it).
//! - **Sharings,** in four kinds: small ones; two equal weights with an odd total, so that
//!   the first place is an exact half (the last place is always the whole total); wide ones;
//!   and ones with a total of 0, 1, 2, or at or one short of an end of a length's range.
//!   Some draws have a weight below nought, so that both refusals are reached.

use super::seeded::Seeded;

/// 2^37, the largest size of a strain's top or bottom (Lin 1).
const STRAIN_LIMIT: i64 = 137_438_953_472;

/// 2^40: how far past the limit the strain scan draws.
const FAR: i64 = 1_099_511_627_776;

/// The largest length: 2^53 - 1 (decision 2).
pub(crate) const LENGTH_LIMIT: i64 = 9_007_199_254_740_991;

/// The kinds of strain the scan draws, and how many of each.
#[derive(Debug, Clone, Copy)]
pub(crate) enum StrainBatch {
    Small,
    Wide,
    NearCeiling,
    NearOne,
    PastLimit,
}

pub(crate) const STRAIN_BATCHES: [(StrainBatch, usize); 5] = [
    (StrainBatch::Small, 4_000),
    (StrainBatch::Wide, 8_000),
    (StrainBatch::NearCeiling, 6_000),
    (StrainBatch::NearOne, 2_000),
    (StrainBatch::PastLimit, 2_000),
];

/// The kinds of sharing the scan draws, and how many of each.
#[derive(Debug, Clone, Copy)]
pub(crate) enum SharingBatch {
    Small,
    Halves,
    Wide,
    Edge,
}

pub(crate) const SHARING_BATCHES: [(SharingBatch, usize); 4] = [
    (SharingBatch::Small, 3_000),
    (SharingBatch::Halves, 2_000),
    (SharingBatch::Wide, 6_000),
    (SharingBatch::Edge, 3_000),
];

/// The totals the edge batch draws from: 0, 1 and 2, and the largest length and one less,
/// each with a random sign.
const EDGE_TOTALS: [i64; 5] = [0, 1, 2, LENGTH_LIMIT - 1, LENGTH_LIMIT];

/// A whole number from 0 to 2^width, the width drawn from 0 to `most`, so that every size of
/// number is as likely as any other.
fn sized(seeded: &mut Seeded, most: i64) -> Option<i64> {
    let width = u32::try_from(seeded.within(0, most)).ok()?;
    Some(seeded.within(0, 2_i64.checked_pow(width)?))
}

/// `size` with a sign drawn at random.
fn signed(seeded: &mut Seeded, size: i64) -> Option<i64> {
    if seeded.within(0, 1) == 0 {
        return Some(size);
    }
    size.checked_neg()
}

/// The least top whose cube is at least 100 times the cube of `bottom`: the edge of the
/// ceiling (Lin 3), found by halving the range of tops.
fn smallest_top(bottom: i64) -> Option<i64> {
    let target = i128::from(bottom).checked_pow(3)?.checked_mul(100)?;
    let (mut low, mut high) = (0_i64, 2_i64.checked_pow(38)?);
    while low < high {
        let middle = low.checked_add(high.checked_sub(low)?.checked_div(2)?)?;
        if i128::from(middle).checked_pow(3)? >= target {
            high = middle;
        } else {
            low = middle.checked_add(1)?;
        }
    }
    Some(low)
}

/// A top and a bottom for `batch`, to be made into a strain.
pub(crate) fn draw_strain(batch: StrainBatch, seeded: &mut Seeded) -> Option<(i64, i64)> {
    match batch {
        StrainBatch::Small => Some((seeded.within(-40, 40), seeded.within(1, 40))),
        StrainBatch::Wide => {
            let top = sized(seeded, 37)?;
            let bottom = sized(seeded, 37)?.max(1);
            Some((signed(seeded, top)?, bottom))
        }
        StrainBatch::NearCeiling => {
            let bottom = sized(seeded, 34)?.max(1);
            let top = smallest_top(bottom)?.checked_add(seeded.within(-3, 3))?;
            Some((signed(seeded, top)?, bottom))
        }
        StrainBatch::NearOne => {
            let bottom = STRAIN_LIMIT.checked_sub(seeded.within(3, 1_000))?;
            let top = bottom.checked_add(seeded.within(-3, 3))?;
            Some((signed(seeded, top)?, bottom))
        }
        StrainBatch::PastLimit => {
            // Drawn as past the limit; the third arm reduces to 1 or -1 over 1.
            let past = seeded.within(STRAIN_LIMIT.checked_add(1)?, FAR);
            let other = seeded.within(1, FAR);
            match seeded.within(0, 2) {
                0 => Some((signed(seeded, past)?, other)),
                1 => Some((seeded.within(-40, 40), past)),
                _ => Some((signed(seeded, past)?, past)),
            }
        }
    }
}

/// A total and weights for `batch`.
pub(crate) fn draw_sharing(batch: SharingBatch, seeded: &mut Seeded) -> Option<(i64, Vec<i64>)> {
    match batch {
        SharingBatch::Small => {
            let total = seeded.within(-30, 30);
            let count = seeded.within(0, 5);
            let weights = (0..count).map(|_| seeded.within(-1, 6)).collect();
            Some((total, weights))
        }
        SharingBatch::Halves => {
            let weight = seeded.within(1, 1_000);
            let total = seeded.within(0, 500_000).checked_mul(2)?.checked_add(1)?;
            Some((signed(seeded, total)?, vec![weight, weight]))
        }
        SharingBatch::Wide => {
            let total = sized(seeded, 53)?.min(LENGTH_LIMIT);
            let weights = draw_wide_weights(seeded)?;
            Some((signed(seeded, total)?, weights))
        }
        SharingBatch::Edge => {
            let total = *EDGE_TOTALS.get(usize::try_from(seeded.within(0, 4)).ok()?)?;
            let count = seeded.within(1, 5);
            let most = i64::MAX.checked_div(count)?;
            let weights = (0..count).map(|_| edge_weight(seeded, most)).collect();
            Some((signed(seeded, total)?, weights))
        }
    }
}

/// A weight for the edge batch: nought one time in four, otherwise from nought to `most`.
fn edge_weight(seeded: &mut Seeded, most: i64) -> i64 {
    if seeded.within(0, 3) == 0 {
        0
    } else {
        seeded.within(0, most)
    }
}

/// From one to six weights of every size up to 2^62, one in twelve below nought.
fn draw_wide_weights(seeded: &mut Seeded) -> Option<Vec<i64>> {
    let mut weights = Vec::new();
    for _ in 0..seeded.within(1, 6) {
        let weight = sized(seeded, 62)?;
        let is_below_nought = seeded.within(0, 11) == 0;
        weights.push(if is_below_nought {
            weight.checked_neg()?
        } else {
            weight
        });
    }
    Some(weights)
}
