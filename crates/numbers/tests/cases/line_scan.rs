//! The seeded scans of the two line operations (brief 3.9, Lin 2, Lin 3 and Lin 7; guide N3,
//! X7, X8, X12). One scan draws strains and holds each badness to its defining property; one
//! draws totals and weights and holds each sharing to its defining property and to the five
//! properties of Lin 7. They are the sample that, with the bounds of Lin 4 and Lin 7 and the
//! edge rows of `line_badness_cases.rs` and `line_share_cases.rs`, carries every claim of
//! "never" in 3.9 (X8, as 3.9 says it is met).
//!
//! **The reckoning** is in `line_reckoning.rs`. It does not work an result out again the way
//! the part does: it is handed the part's result and holds it to the property that defines it,
//! in whole numbers, calling nothing of Numbers. Its method, and three examples worked by
//! hand, are in `docs/proofs/NUMBERS_LINE_CASE_NOTES.md`, for a person to review before the
//! scans are trusted (X7).
//!
//! **Seeds and counts (X12).** The strain scan is seeded with `BADNESS_SEED` and draws 22,000
//! strains: 4,000 small ones, 8,000 of every size up to 2^37, 6,000 at the edge of the ceiling
//! (the least top whose cube is at least 100 times the cube of the bottom, and three either
//! side of it), 2,000 with a top and bottom near 2^37 and near each other, and 2,000 drawn
//! as past the limit (a fraction reduces, so many of these end inside it and are not
//! refused). The sharing scan is seeded with `SHARING_SEED` and draws 14,000 sharings: 3,000
//! small, 2,000 of two equal weights and an odd total (the first place is an exact half; the
//! last place is always the whole total), 6,000 wide, and 3,000 with a total of 0, 1, 2, or
//! at or one short of an end of a length's range. Each scan walks every draw, fails on
//! the number of draws that differ from the reckoning, showing the first few, and fails if it
//! did not walk the promised number or did not reach every kind of result it promises.
//!
//! **Controls.** `line_control_cases.rs` hands the reckoning results that are right and
//! results that are wrong in one way each, and checks that it passes the first and fails the
//! second, so a scan that passes is not one that could not fail.

use std::cmp::Ordering;
use std::collections::BTreeMap;

use verity_numbers::decimal::Decimal;
use verity_numbers::line;
use verity_numbers::ratio::Ratio;
use verity_numbers::refusal::Refusal;
use verity_numbers::rounding::Cause;

use super::line_draws::{
    LENGTH_LIMIT, SHARING_BATCHES, STRAIN_BATCHES, SharingBatch, StrainBatch, draw_sharing,
    draw_strain,
};
use super::line_reckoning::{
    BadnessHeld, Kind, PlaceSums, StrainHeld, Verdict, badness_check, kind, place_check, verdict,
};
use super::line_share_cases::{Asked, Places, made, properties};
use super::seeded::Seeded;
use super::support::{Lost, Seen, seen};
use super::{expect, finish};

/// The seed of the strain scan: the letters `Lin` and a one.
const BADNESS_SEED: u64 = 0x004C_696E_0001;

/// The seed of the sharing scan: the letters `Lin` and a two.
const SHARING_SEED: u64 = 0x004C_696E_0002;

/// How many differing draws a failing scan shows in its message.
const SHOWN: usize = 4;

/// What a scan promises: its name, how many draws it walks, and the kinds of result it reaches.
struct Promise {
    name: &'static str,
    walked: usize,
    labels: &'static [&'static str],
}

const STRAIN_PROMISE: Promise = Promise {
    name: "N3 Lin 2 Lin 3 X12 the strain scan",
    walked: 22_000,
    labels: &[
        "past the limit",
        "at the ceiling",
        "under the ceiling, rounded up",
        "under the ceiling, rounded down",
        "under the ceiling, exact",
        "under the ceiling, result 10,000.00",
    ],
};

const SHARING_PROMISE: Promise = Promise {
    name: "N3 Lin 7 Lin 8 X12 the sharing scan",
    walked: 14_000,
    labels: &[
        "weight_range",
        "no_weight",
        "shared",
        "an exact half, total above nought",
        "an exact half, total below nought",
        "a weight of nought among others",
        "a total at an end of a length's range",
        "a total of nought",
    ],
};

/// What a scan found, counted in one pass.
#[derive(Default)]
struct Tally {
    walked: usize,
    differing: usize,
    first_differing: Vec<String>,
    reached: BTreeMap<&'static str, usize>,
}

impl Tally {
    fn note(&mut self, label: &'static str) {
        let count = self.reached.entry(label).or_insert(0);
        *count = count.saturating_add(1);
    }

    /// Tallies one draw: the kinds of result it reached, or why it differs from the reckoning.
    fn tally_result(&mut self, case: &str, result: Result<Vec<&'static str>, String>) {
        self.walked = self.walked.saturating_add(1);
        match result {
            Ok(labels) => self.note_all(labels),
            Err(why) => self.differ(format!("{case}: {why}")),
        }
    }

    fn note_all(&mut self, labels: Vec<&'static str>) {
        for label in labels {
            self.note(label);
        }
    }

    /// Tallies a draw that may have failed: its case and result, or nothing where it failed.
    fn tally_draw(&mut self, drawn: Option<(String, Result<Vec<&'static str>, String>)>) {
        match drawn {
            Some((case, result)) => self.tally_result(&case, result),
            None => self.tally_result("a draw", Err("the draw itself failed".to_owned())),
        }
    }

    /// Walks `count` strains of `batch`.
    fn strains(&mut self, batch: StrainBatch, count: usize, seeded: &mut Seeded) {
        for _ in 0..count {
            let drawn = draw_strain(batch, seeded).map(strain_case);
            self.tally_draw(drawn);
        }
    }

    /// Walks `count` sharings of `batch`.
    fn sharings(&mut self, batch: SharingBatch, count: usize, seeded: &mut Seeded) {
        for _ in 0..count {
            let drawn = draw_sharing(batch, seeded).map(sharing_case);
            self.tally_draw(drawn);
        }
    }

    fn differ(&mut self, text: String) {
        self.differing = self.differing.saturating_add(1);
        if self.first_differing.len() < SHOWN {
            self.first_differing.push(text);
        }
    }

    /// Reports the scan as failing in three kinds of case: draws that differ, a count of draws
    /// that is not the promised one, and a kind of result the draws never reached.
    fn report(&self, failures: &mut Vec<String>, promise: &Promise) {
        let name = promise.name;
        let case = format!(
            "{name}: the number of draws that differ from the reckoning; the first of them: {:?}",
            self.first_differing
        );
        expect(failures, &case, &self.differing, &0);
        let case = format!("{name}: the number of draws walked");
        expect(failures, &case, &self.walked, &promise.walked);
        for label in promise.labels {
            let reached = self.reached.get(label).copied().unwrap_or(0);
            let case = format!("{name}: the draws reach {label}");
            expect(failures, &case, &(reached > 0), &true);
        }
    }
}

/// A drawn strain's name and what the scan finds of it.
fn strain_case((top, bottom): (i64, i64)) -> (String, Result<Vec<&'static str>, String>) {
    (
        format!("strain {top}/{bottom}"),
        strain_difference(StrainHeld { top, bottom }),
    )
}

/// A drawn sharing's name and what the scan finds of it.
fn sharing_case((total, weights): (i64, Vec<i64>)) -> (String, Result<Vec<&'static str>, String>) {
    (
        format!("{total} by {weights:?}"),
        sharing_difference(total, &weights),
    )
}

/// What `badness` gives for a strain, as a case sees it.
fn badness_seen(strain: Ratio) -> Seen<(i64, u8)> {
    seen(line::badness(strain), |decimal: Decimal| {
        (decimal.digits(), decimal.places())
    })
}

/// Holds the part's badness for the drawn `strain` to the reckoning, and to Lin 2's rule
/// that a strain and its negative give one result. Hands back the kinds of result it reached.
fn strain_difference(drawn: StrainHeld) -> Result<Vec<&'static str>, String> {
    let strain = Ratio::new(drawn.top, drawn.bottom)
        .map_err(|refusal| format!("the draw was refused as {}", refusal.name()))?;
    let held = StrainHeld {
        top: strain.top(),
        bottom: strain.bottom(),
    };
    let how = kind(held).ok_or("the reckoning's own working passed 128 bits")?;
    let got = badness_seen(strain);
    let opposite = badness_seen(strain.negate());
    if got != opposite {
        return Err(format!(
            "minus the strain gives {opposite:?}, not the same {got:?}"
        ));
    }
    if how == Kind::PastLimit {
        let want: Seen<(i64, u8)> = Err((Refusal::StrainRange, "strain_range"));
        if got != want {
            return Err(format!("past the limit: got {got:?}, want {want:?}"));
        }
        return Ok(vec!["past the limit"]);
    }
    let ((digits, places), lost, cause) = got.map_err(|named| format!("refused as {}", named.1))?;
    let Lost::Exact(lost_top, lost_bottom) = lost else {
        return Err(format!("the loss is {lost:?}, not an exact fraction"));
    };
    if cause != Cause::LineBadness {
        return Err(format!("the cause is {}, not line_badness", cause.name()));
    }
    let result = BadnessHeld {
        digits,
        places,
        lost: (lost_top, lost_bottom),
    };
    badness_check(held, &result)?;
    Ok(strain_labels(how, digits, lost_top))
}

/// The kinds of result a checked badness is, for the scan's count of what it reached.
fn strain_labels(how: Kind, digits: i64, lost_top: i128) -> Vec<&'static str> {
    if how == Kind::AtCeiling {
        return vec!["at the ceiling"];
    }
    let direction = match lost_top.cmp(&0) {
        Ordering::Less => "under the ceiling, rounded down",
        Ordering::Greater => "under the ceiling, rounded up",
        Ordering::Equal => "under the ceiling, exact",
    };
    let mut labels = vec![direction];
    if digits == 1_000_000 {
        labels.push("under the ceiling, result 10,000.00");
    }
    labels
}

/// Holds the part's sharing of `total` by `weights` to the reckoning and to the five
/// properties of Lin 7. Hands back the kinds of result it reached.
fn sharing_difference(total: i64, weights: &[i64]) -> Result<Vec<&'static str>, String> {
    let got = made(total, weights);
    let (refusal, label) = match verdict(weights) {
        Verdict::WeightRange => ((Refusal::WeightRange, "weight_range"), "weight_range"),
        Verdict::NoWeight => ((Refusal::NoWeight, "no_weight"), "no_weight"),
        Verdict::Shares(whole) => {
            return shared_difference(
                &Asked {
                    case: "draw",
                    total,
                    weights,
                },
                whole,
                got,
            );
        }
    };
    if got != Err(refusal) {
        return Err(format!(
            "got {got:?}, the reckoning refuses as {}",
            refusal.1
        ));
    }
    Ok(vec![label])
}

/// Holds each place of a sharing that the reckoning says can be made, `got`, to its defining
/// property, and then the five properties.
fn shared_difference(
    asked: &Asked<'_>,
    whole: i64,
    got: Places,
) -> Result<Vec<&'static str>, String> {
    let places = got.map_err(|named| format!("refused as {}", named.1))?;
    if places.len() != asked.weights.len() {
        return Err(format!(
            "{} places for {} weights",
            places.len(),
            asked.weights.len()
        ));
    }
    let mut running = 0_i64;
    let mut has_half = false;
    for (weight, (count, lost, cause)) in asked.weights.iter().zip(&places) {
        running = running
            .checked_add(*weight)
            .ok_or("the running sum passed 2^63 - 1")?;
        let Lost::Exact(top, bottom) = lost else {
            return Err(format!("a loss is {lost:?}, not an exact fraction"));
        };
        if *cause != Cause::LinePlace {
            return Err(format!(
                "a place has the cause {}, not line_place",
                cause.name()
            ));
        }
        let place_sums = PlaceSums {
            total: asked.total,
            running,
            whole,
        };
        place_check(&place_sums, *count, (*top, *bottom))?;
        has_half = has_half || *bottom == 2;
    }
    if let Some(first) = properties(asked, &places).into_iter().next() {
        return Err(first);
    }
    Ok(sharing_labels(asked, has_half))
}

/// The kinds of result a checked sharing is, for the scan's count of what it reached.
fn sharing_labels(asked: &Asked<'_>, has_half: bool) -> Vec<&'static str> {
    let mut labels = vec!["shared"];
    if has_half {
        labels.push(if asked.total > 0 {
            "an exact half, total above nought"
        } else {
            "an exact half, total below nought"
        });
    }
    if asked.weights.contains(&0) {
        labels.push("a weight of nought among others");
    }
    if asked.total.unsigned_abs() == LENGTH_LIMIT.unsigned_abs() {
        labels.push("a total at an end of a length's range");
    }
    if asked.total == 0 {
        labels.push("a total of nought");
    }
    labels
}

#[test]
fn line_badness_scan() {
    let mut seeded = Seeded::new(BADNESS_SEED);
    let mut tally = Tally::default();
    for (batch, count) in STRAIN_BATCHES {
        tally.strains(batch, count, &mut seeded);
    }
    let mut failures = Vec::new();
    tally.report(&mut failures, &STRAIN_PROMISE);
    finish(&failures);
}

#[test]
fn line_sharing_scan() {
    let mut seeded = Seeded::new(SHARING_SEED);
    let mut tally = Tally::default();
    for (batch, count) in SHARING_BATCHES {
        tally.sharings(batch, count, &mut seeded);
    }
    let mut failures = Vec::new();
    tally.report(&mut failures, &SHARING_PROMISE);
    finish(&failures);
}
