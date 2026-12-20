//! Named cases for the one refusal no input causes (the owner's ruling C16; plan s3.12; guide
//! R10; brief Gen 3, Gen 4): its fixed name, the form of its wording, and the three operations
//! refused for no input, `Decimal::to_ratio`, `ChildSteps::to_length` and `Decimal::to_angle`,
//! with `angle_from_bits` at the largest finite double, each `Ok` with the value the case
//! writer worked apart from the part. That no public operation returns it on a sample is in
//! `fault_sample_cases.rs`. Task list group K-Fault (amended 2026-12-10).

use verity_numbers::angle::Angle;
use verity_numbers::child_steps::ChildSteps;
use verity_numbers::decimal::Decimal;
use verity_numbers::double::angle_from_bits;
use verity_numbers::length::Length;
use verity_numbers::measure::NANODEGREES_PER_DEGREE;
use verity_numbers::ratio::Ratio;
use verity_numbers::refusal::Refusal;
use verity_numbers::rounding::Cause::{ParentGrid, Typed};
use verity_numbers::rounding::Direction::{self, Down, Nearest, Up};

use super::exact::{divide, lowest};
use super::support::{LIMIT, Named, REFUSALS, Seen, plain, rounding, seen, took};
use super::{expect, finish};

/// The most digits a decimal holds: 18 nines (Dec 1).
const NINES: i64 = 999_999_999_999_999_999;
/// 2^63 - 1, the largest top of a ratio (decision 3).
const MOST: i64 = i64::MAX;
/// A whole turn and a half turn, in nanodegrees.
const TURN: i128 = 360_000_000_000;
const HALF_TURN: i128 = 180_000_000_000;

/// Whether `refusal` is the one no input causes. The `match` has no wildcard, so a later
/// refusal fails to build until this group is visited.
pub(crate) fn is_working_fault(refusal: Refusal) -> bool {
    match refusal {
        Refusal::NotFinite
        | Refusal::ZeroBottom
        | Refusal::DivideByZero
        | Refusal::RatioRange
        | Refusal::DecimalRange
        | Refusal::LengthRange
        | Refusal::ChildStepRange
        | Refusal::UnroundedRange
        | Refusal::AngleRange
        | Refusal::SkewRange
        | Refusal::StrainRange
        | Refusal::NoWeight
        | Refusal::WeightRange => false,
        Refusal::WorkingFault => true,
    }
}

#[test]
fn refusal_declaration_order() {
    let source = include_str!("../../src/refusal.rs");
    let names = super::interface_scan::enum_variants(source, "Refusal");
    let expected = [
        "NotFinite",
        "ZeroBottom",
        "DivideByZero",
        "RatioRange",
        "DecimalRange",
        "LengthRange",
        "ChildStepRange",
        "UnroundedRange",
        "AngleRange",
        "SkewRange",
        "StrainRange",
        "NoWeight",
        "WeightRange",
        "WorkingFault",
    ];
    assert_eq!(names, expected, "Gen 4 C16 declared refusal order");
}

#[test]
fn working_fault_name_cases() {
    let mut failures = Vec::new();
    let fault = Refusal::WorkingFault;
    expect(
        &mut failures,
        "R10 Gen 4 C16 the refusal no input causes is named working_fault",
        &fault.name(),
        &"working_fault",
    );
    let wording = fault.to_string();
    let form = (wording.is_empty(), wording.contains('\n'));
    expect(
        &mut failures,
        "R10 C16 the wording of working_fault is one line, not empty",
        &form,
        &(false, false),
    );
    for other in REFUSALS
        .into_iter()
        .filter(|refusal| !is_working_fault(*refusal))
    {
        let case = format!(
            "R10 C16 the wording of working_fault differs from that of {}",
            other.name()
        );
        expect(
            &mut failures,
            &case,
            &(other.to_string() == wording),
            &false,
        );
    }
    finish(&failures);
}

/// The case writer's own ratio for the decimal `digits`/10^`places`, in lowest terms.
fn ratio_worked(digits: i64, places: u8) -> Option<(i64, i64)> {
    let bottom = 10_i128.checked_pow(u32::from(places))?;
    let (top, bottom) = lowest(i128::from(digits), bottom)?;
    Some((i64::try_from(top).ok()?, i64::try_from(bottom).ok()?))
}

/// The case writer's own angle for `digits`/10^`places` degrees times `top`/`bottom`, rounded
/// in `direction`, its loss counted before it is brought into range by whole turns (Dec 7,
/// decision 16).
fn angle_worked(
    digits: i64,
    places: u8,
    (top, bottom): (i64, i64),
    direction: Direction,
) -> Seen<i64> {
    let worked = 10_i128.checked_pow(u32::from(places)).and_then(|tens| {
        let exact_top = i128::from(digits).checked_mul(i128::from(top))?;
        let (whole, lost) = divide(exact_top, tens.checked_mul(i128::from(bottom))?, direction)?;
        let stored = whole
            .checked_add(HALF_TURN)?
            .checked_rem_euclid(TURN)?
            .checked_sub(HALF_TURN)?;
        Some((i64::try_from(stored).ok()?, lost, Typed))
    });
    worked.ok_or((Refusal::WorkingFault, "the case writer's working failed"))
}

#[test]
fn refused_for_no_input_cases() {
    let mut failures = Vec::new();
    for places in 0..=18_u8 {
        for digits in [NINES, -NINES, 0] {
            let got = plain(
                Decimal::new(digits, places).and_then(Decimal::to_ratio),
                |ratio| (ratio.top(), ratio.bottom()),
            );
            let want: Result<(i64, i64), Named> =
                ratio_worked(digits, places).ok_or((Refusal::WorkingFault, "worked"));
            let case = format!(
                "I6 Rat 7 C16 {digits} with {places} places is Ok as a ratio, never working_fault"
            );
            expect(&mut failures, &case, &got, &want);
        }
    }
    for count in [LIMIT, -LIMIT, 0, 1, -1, 500, -500, 1_000] {
        for direction in [Nearest, Down, Up] {
            let got = seen(
                ChildSteps::new(count)
                    .and_then(|steps| steps.to_length(rounding(direction, ParentGrid))),
                Length::count,
            );
            let want = divide(i128::from(count), 1_000, direction)
                .and_then(|(whole, lost)| Some((i64::try_from(whole).ok()?, lost, ParentGrid)))
                .ok_or((Refusal::WorkingFault, "worked"));
            let case = format!(
                "N7 Chi 4 C16 {count} child steps to units, {direction:?}, is Ok, never working_fault"
            );
            expect(&mut failures, &case, &got, &want);
        }
    }
    finish(&failures);
}

#[test]
fn angle_never_refused_cases() {
    let mut failures = Vec::new();
    let by = [(1_000_000_000, 1), (MOST, 1)];
    for ((digits, places), measure) in [(NINES, 0), (-NINES, 0), (NINES, 18), (-NINES, 18)]
        .into_iter()
        .flat_map(|value| by.map(|measure| (value, measure)))
    {
        for direction in [Nearest, Down, Up] {
            let how = rounding(direction, Typed);
            let got = seen(
                Decimal::new(digits, places)
                    .and_then(|value| value.to_angle(Ratio::new(measure.0, measure.1)?, how)),
                Angle::count,
            );
            let case = format!(
                "N5 Dec 7 C16 {digits} with {places} places, by {}/1 nanodegrees, {direction:?}, is Ok and in range",
                measure.0
            );
            expect(
                &mut failures,
                &case,
                &got,
                &angle_worked(digits, places, measure, direction),
            );
        }
    }
    let spot = Decimal::new(NINES, 18)
        .and_then(|value| value.to_angle(Ratio::new(MOST, 1)?, rounding(Nearest, Typed)));
    expect(
        &mut failures,
        "N5 Dec 7 C16 0.999999999999999999 times (2^63-1)/1, nearest, is -43,145,224,202, lost +223,372,036,854,775,807/10^18",
        &seen(spot, Angle::count),
        &took(
            -43_145_224_202,
            (223_372_036_854_775_807, 1_000_000_000_000_000_000),
            Typed,
        ),
    );
    let spot = Decimal::new(NINES, 0)
        .and_then(|value| value.to_angle(NANODEGREES_PER_DEGREE, rounding(Down, Typed)));
    expect(
        &mut failures,
        "N5 Dec 7 C16 18 nines degrees, down, is -81,000,000,000, nothing lost",
        &seen(spot, Angle::count),
        &took(-81_000_000_000, (0, 1), Typed),
    );
    finish(&failures);
}

#[test]
fn largest_double_angle_cases() {
    let mut failures = Vec::new();
    let largest = [
        (0x7FEF_FFFF_FFFF_FFFF_u64, 1),
        (0xFFEF_FFFF_FFFF_FFFF_u64, -1),
    ];
    let want: [(i64, i64); 2] = [(1_000_000_000, 128_000_000_000), (MOST, 128_267_902_976)];
    for ((bits, sign), (measure, stored)) in largest
        .into_iter()
        .flat_map(|double| want.map(|pair| (double, pair)))
    {
        for direction in [Nearest, Down, Up] {
            let got = seen(
                Ratio::new(measure, 1)
                    .and_then(|ratio| angle_from_bits(bits, ratio, rounding(direction, Typed))),
                Angle::count,
            );
            let case = format!(
                "N5 Dbl 1 C16 the largest finite double, sign {sign}, by {measure}/1 nanodegrees, {direction:?}, is Ok, never angle_range"
            );
            expect(
                &mut failures,
                &case,
                &got,
                &took(stored.saturating_mul(sign), (0, 1), Typed),
            );
        }
    }
    finish(&failures);
}
