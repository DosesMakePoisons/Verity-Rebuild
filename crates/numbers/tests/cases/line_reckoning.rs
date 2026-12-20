//! The case writer's own reckoning for the seeded scans of `line_scan.rs` (brief 3.9; guide
//! N2, N3, X7, X8). It calls nothing of Numbers: it holds whole numbers and the standard
//! library alone, so a misreading in the part cannot reach it.
//!
//! **Method.** It does not work an result out again the way the part does. It is handed the
//! part's result and holds it to the result's defining property, with whole numbers only:
//!
//! - **Badness.** With the strain `top/bottom` in lowest terms, let `a` be the size of its top
//!   and `b` its bottom. The exact value in hundredths is `10,000 a^3 / b^3`. The result's
//!   digits `r` are in hundredths. Below the ceiling (`a^3` under `100 b^3`), the result is the
//!   nearest hundredth when twice the gap `r b^3 - 10,000 a^3` is less than `b^3` in size, with
//!   no exact half to break (the proof is in the method note). At the ceiling, `r` is
//!   1,000,000 and the gap is below nought. In both, the loss is the gap over `b^3` in lowest
//!   terms.
//! - **Sharing.** With a total `t`, the running sum of the weights `s` and the whole sum `w`,
//!   the exact place is `t s / w`. A place `p` is the nearest unit when twice the gap
//!   `p w - t s` is at most `w` in size, and where it is exactly `w` the place is the one
//!   farther from nought, so the gap has the sign of `t` (the half goes away from zero). The
//!   loss is the gap over `w` in lowest terms, and the place lies from nought to `t`.
//!
//! Every product is formed with a checked operation. The results the part should give keep
//! each product below 2^127 (Lin 4, Lin 7); a product that does not fit is a defect in the
//! result, named as such, never a wrong pass.

use super::exact::lowest;

/// 2^37, the largest size of a strain's top or bottom (Lin 1).
const STRAIN_LIMIT: i128 = 137_438_953_472;

/// The ceiling, 10,000.00, in hundredths (Lin 2).
const CEILING: i128 = 1_000_000;

/// 100 times 100: one hundred times the cube, then hundredths of it.
const HUNDREDS_OF_HUNDREDTHS: i128 = 10_000;

/// How a strain stands to the limit and the ceiling, from the rule alone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    /// Its top or its bottom is past 2^37 in size: refused (Lin 5).
    PastLimit,
    /// The cube of its top is at least 100 times the cube of its bottom (Lin 3).
    AtCeiling,
    /// Under the ceiling, so rounded once to the nearest hundredth (Lin 2).
    UnderCeiling,
}

/// A strain held in lowest terms: its top, of either sign, and its bottom, above nought.
#[derive(Debug, Clone, Copy)]
pub(crate) struct StrainHeld {
    pub(crate) top: i64,
    pub(crate) bottom: i64,
}

/// A badness the part gave, as the reckoning reads it.
#[derive(Debug, Clone, Copy)]
pub(crate) struct BadnessHeld {
    pub(crate) digits: i64,
    pub(crate) places: u8,
    pub(crate) lost: (i128, i128),
}

/// One place of a sharing, with the sums that fix its exact value.
#[derive(Debug, Clone, Copy)]
pub(crate) struct PlaceSums {
    pub(crate) total: i64,
    pub(crate) running: i64,
    pub(crate) whole: i64,
}

/// What the rule says of a list of weights (Lin 8).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Verdict {
    /// A weight below nought, or a sum past 2^63 - 1.
    WeightRange,
    /// No weight, or every weight nought.
    NoWeight,
    /// A list that can share, with the sum of its weights.
    Shares(i64),
}

/// The message for a product the reckoning could not form in 128 bits.
fn too_wide() -> String {
    "the reckoning's own working passed 128 bits, so the result is far from the value".to_owned()
}

/// The kind of `strain`, as held in lowest terms with a bottom above nought.
pub(crate) fn kind(strain: StrainHeld) -> Option<Kind> {
    let size = i128::from(strain.top.unsigned_abs());
    let bottom = i128::from(strain.bottom);
    if size > STRAIN_LIMIT || bottom > STRAIN_LIMIT {
        return Some(Kind::PastLimit);
    }
    let cube_top = size.checked_pow(3)?;
    let hundred_cubes = bottom.checked_pow(3)?.checked_mul(100)?;
    if cube_top >= hundred_cubes {
        return Some(Kind::AtCeiling);
    }
    Some(Kind::UnderCeiling)
}

/// Holds `result`, the part's badness for `strain`, to its defining property. The strain must
/// not be past the limit.
pub(crate) fn badness_check(strain: StrainHeld, result: &BadnessHeld) -> Result<(), String> {
    let cube_top = i128::from(strain.top.unsigned_abs()).checked_pow(3);
    let cube_bottom = i128::from(strain.bottom).checked_pow(3);
    let (Some(cube_top), Some(cube_bottom)) = (cube_top, cube_bottom) else {
        return Err(too_wide());
    };
    let exact = HUNDREDS_OF_HUNDREDTHS
        .checked_mul(cube_top)
        .ok_or_else(too_wide)?;
    let ceiling_at = cube_bottom.checked_mul(100).ok_or_else(too_wide)?;
    if result.places != 2 {
        return Err(format!("the result has {} places, not 2", result.places));
    }
    let digits = i128::from(result.digits);
    let at_ceiling = cube_top >= ceiling_at;
    if at_ceiling && digits != CEILING {
        return Err(format!(
            "past the ceiling the result is {digits} hundredths, not 1,000,000"
        ));
    }
    let scaled = digits.checked_mul(cube_bottom).ok_or_else(too_wide)?;
    let gap = scaled.checked_sub(exact).ok_or_else(too_wide)?;
    let twice = gap.unsigned_abs().checked_mul(2).ok_or_else(too_wide)?;
    let is_nearest = u128::try_from(cube_bottom).is_ok_and(|bottom_size| twice < bottom_size);
    if at_ceiling && gap >= 0 {
        return Err("the loss at the ceiling is not below nought".to_owned());
    }
    if !at_ceiling && !is_nearest {
        return Err(format!(
            "{digits} hundredths is not the nearest to the exact value"
        ));
    }
    check_loss(gap, cube_bottom, result.lost)
}

/// Holds the loss `lost` to `gap` over `bottom` in lowest terms.
fn check_loss(gap: i128, bottom: i128, lost: (i128, i128)) -> Result<(), String> {
    let want = lowest(gap, bottom).ok_or_else(too_wide)?;
    if want == lost {
        return Ok(());
    }
    Err(format!(
        "the loss is {}/{}, and the result implies {}/{}",
        lost.0, lost.1, want.0, want.1
    ))
}

/// What the rule says of `weights` (Lin 8): any weight below nought, or a sum past 2^63 - 1, is
/// `WeightRange`, whatever else the list holds; then no weight, or all nought, is `NoWeight`.
pub(crate) fn verdict(weights: &[i64]) -> Verdict {
    let mut sum = 0_i128;
    for weight in weights {
        if *weight < 0 {
            return Verdict::WeightRange;
        }
        sum = sum.saturating_add(i128::from(*weight));
    }
    if sum > i128::from(i64::MAX) {
        return Verdict::WeightRange;
    }
    match i64::try_from(sum) {
        Ok(0) => Verdict::NoWeight,
        Ok(whole) => Verdict::Shares(whole),
        Err(_) => Verdict::WeightRange,
    }
}

/// Holds `count` and `lost`, the part's place and loss at `place_sums`, to the defining
/// property of Lin 7.
pub(crate) fn place_check(
    place_sums: &PlaceSums,
    count: i64,
    lost: (i128, i128),
) -> Result<(), String> {
    let place_by_whole = i128::from(count).checked_mul(i128::from(place_sums.whole));
    let total_by_running = i128::from(place_sums.total).checked_mul(i128::from(place_sums.running));
    let (Some(place_by_whole), Some(total_by_running)) = (place_by_whole, total_by_running) else {
        return Err(too_wide());
    };
    let gap = place_by_whole
        .checked_sub(total_by_running)
        .ok_or_else(too_wide)?;
    let twice = gap.unsigned_abs().checked_mul(2).ok_or_else(too_wide)?;
    let whole = u128::from(place_sums.whole.unsigned_abs());
    if twice > whole {
        return Err(format!(
            "{count} is not the nearest unit to the exact place (gap {gap})"
        ));
    }
    if twice == whole && (gap > 0) != (place_sums.total > 0) {
        return Err(format!("{count} is an exact half taken toward nought"));
    }
    let (low, high) = (place_sums.total.min(0), place_sums.total.max(0));
    if count < low || count > high {
        return Err(format!(
            "{count} is not from nought to the total {}",
            place_sums.total
        ));
    }
    check_loss(gap, i128::from(place_sums.whole), lost)
}
