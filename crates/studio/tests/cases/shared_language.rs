//! Stage 0 controls against existing public interfaces, before sharing the Docket reader.
//! Run in Studio's cases program. These checks do not install an evaluator or change a save.

use std::cmp::Ordering;
use std::collections::BTreeSet;
use verity_document::fixtures::{done, length, start};
use verity_document::{Change, Identity, Outcome, PageSize};
use verity_numbers::{decimal::Decimal, ratio::Ratio};
use verity_studio::code::{format_docket, plan_docket_edit, plan_with_verified_empty_pages};

const DOCKET: Identity = Identity::STARTING_DOCKET;
const HEADER: &str = r#"docket #d1 "Main" { facing: single first_number: 1"#;

// N1, N3, X9. Compare new dimensions with independent grid counts before formatting.
#[test]
fn page_dimensions_have_explicit_units() -> Result<(), String> {
    let original = start()?;
    let before = original.snapshot();
    for (width, height, across, down) in [
        ("1in", "72pt", 3_657_600, 3_657_600),
        ("72 pt", "25.4 mm", 3_657_600, 3_657_600),
        ("25.400mm", "1.000in", 3_657_600, 3_657_600),
        ("640pt", "840pt", 32_512_000, 42_672_000),
    ] {
        let source = format!("{HEADER} page {{ size: {width} x {height}, format: none }} }}");
        let trial = plan_docket_edit(&original, DOCKET, &source).map_err(|e| e.reason)?;
        let expected = PageSize {
            width: length(across)?,
            height: length(down)?,
        };
        assert_eq!(
            trial.changes(),
            [Change::AddPage(DOCKET, 0, expected)],
            "{source}"
        );
    }
    assert_eq!(original.snapshot(), before);
    Ok(())
}

// R10, X9. A four-byte character counts once on screen. Escapes count as written.
#[test]
fn a_bad_identity_after_quoted_unicode_has_distinct_byte_and_column_positions() -> Result<(), String>
{
    let original = start()?;
    let source = r#"docket #d1 "Élan \"Δ\" 🌊" { facing: single first_number: 1 page #pX { size: 1in x 1in, format: none } }"#;
    let error = plan_docket_edit(&original, DOCKET, source)
        .err()
        .ok_or("expected a page identity diagnostic")?;
    assert_eq!((error.line, error.column), (1, 65));
    assert_eq!(error.span, 69..72);
    assert_eq!(source.get(error.span), Some("#pX"));
    Ok(())
}

// D11, R7. Equal page dimensions cannot identify a page. Reordering must keep both IDs.
#[test]
fn equal_pages_keep_their_identities_across_reorder_and_rename() -> Result<(), String> {
    let base = start()?;
    let square = PageSize {
        width: length(3_657_600)?,
        height: length(3_657_600)?,
    };
    let (first, _) = done(&base, Change::AddPage(DOCKET, 0, square))?;
    let (original, _) = done(&first, Change::AddPage(DOCKET, 1, square))?;
    let mut ids = original.pages();
    let left = ids.next().ok_or("first page")?;
    let right = ids.next().ok_or("second page")?;
    let page = |id: Identity| format!("page #p{} {{ size: 1in x 72pt, format: none }}", id.value());
    let source = format!(
        "{} {} {} }}",
        HEADER.replace("Main", "Renamed"),
        page(right),
        page(left)
    );
    let plan = plan_docket_edit(&original, DOCKET, &source).map_err(|e| e.reason)?;
    let Outcome::Done(trial, _, _) = plan.checked_outcome(&original)? else {
        return Err("expected a move and rename".into());
    };
    assert_eq!(trial.pages().collect::<Vec<_>>(), [right, left]);
    assert_eq!(trial.snapshot().counter, original.snapshot().counter);
    assert!(format_docket(&trial, DOCKET)?.contains("Renamed"));
    assert_eq!(original.pages().collect::<Vec<_>>(), [left, right]);
    Ok(())
}

// D11, R7. This is a full-docket request. A scoped reader must preserve omitted pages.
#[test]
fn full_docket_omission_can_mean_deletion_only_after_verification() -> Result<(), String> {
    let square = PageSize {
        width: length(3_657_600)?,
        height: length(3_657_600)?,
    };
    let (original, _) = done(&start()?, Change::AddPage(DOCKET, 0, square))?;
    let page = original.pages().next().ok_or("page")?;
    let before = original.snapshot();
    let source = format!("{HEADER} }}");
    let error = plan_docket_edit(&original, DOCKET, &source)
        .err()
        .ok_or("missing external verification")?;
    assert!(error.reason.contains(&format!("#p{}", page.value())));
    let verified = BTreeSet::from([page]);
    let plan = plan_with_verified_empty_pages(&original, DOCKET, &source, &verified)
        .map_err(|e| e.reason)?;
    assert_eq!(plan.changes(), [Change::DeletePage(page)]);
    let (changed, _) = done(&original, Change::SetTitle("New edition".into()))?;
    assert!(plan.checked_outcome(&changed).is_err());
    assert_eq!(original.snapshot(), before);
    Ok(())
}

// C2, N8. These are independent amounts for the three D9 conversion comparisons.
#[test]
fn decimal_places_and_distinct_amounts_survive_before_display() -> Result<(), String> {
    let decimal = |digits, places| Decimal::new(digits, places).map_err(|e| format!("{e:?}"));
    let precise = decimal(120, 2)?;
    let short = decimal(12, 1)?;
    assert_eq!((precise.places(), short.places()), (2, 1));
    assert_ne!(precise, short);
    assert_eq!(precise.compare_amount(short), Ordering::Equal);
    let smaller = decimal(100_000_000_000_000_001, 8)?;
    let larger = decimal(100_000_000_000_000_002, 8)?;
    assert_eq!(smaller.compare_amount(larger), Ordering::Less);
    Ok(())
}

// C3, N4. Compare exact arithmetic with known answers, independent of the future evaluator.
#[test]
fn exact_ratio_and_pressure_controls() -> Result<(), String> {
    let ratio = |top, bottom| Ratio::new(top, bottom).map_err(|e| format!("{e:?}"));
    let third = ratio(1, 3)?;
    let unit = third.multiply(ratio(3, 1)?).map_err(|e| format!("{e:?}"))?;
    assert_eq!((unit.top(), unit.bottom()), (1, 1));
    let half_density = ratio(1_000, 2)?;
    for (speed, expected) in [(3, 4_500), (4, 8_000)] {
        let input = ratio(speed, 1)?;
        let pressure = input
            .multiply(input)
            .and_then(|square| half_density.multiply(square))
            .map_err(|e| format!("{e:?}"))?;
        assert_eq!(
            (pressure.top(), pressure.bottom()),
            (expected, 1),
            "{speed}"
        );
    }
    Ok(())
}
