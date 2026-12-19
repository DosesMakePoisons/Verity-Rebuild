//! Physical layout inputs use the same grid as the existing page reader.
use super::*;
use verity_numbers::rounding::{Cause, Loss};
use verity_studio::code::{PhysicalUnit, measure};

#[test]
fn aliases_keep_source_and_agree_to_the_grid_step() -> Test {
    for input in ["1in", "1 inch", "1.000 inches", "2.54cm", "25.4 mm", "72pt"] {
        let field = measure(input)?;
        assert_eq!(field.source, input);
        assert_eq!(field.placement.result(), length(3_657_600)?);
        assert_eq!(field.placement.cause(), Cause::Typed);
        let Loss::Exact(loss) = field.placement.lost() else {
            return Err("missing loss".into());
        };
        assert_eq!(loss.top(), 0);
    }
    let offset = measure(" -25.0 cm ")?;
    assert_eq!(offset.unit, PhysicalUnit::Centimetre);
    assert_eq!(offset.source, " -25.0 cm ");
    assert_eq!(offset.placement.result().count(), -36_000_000);
    Ok(())
}

#[test]
fn hint_loss_is_separate_from_placement_loss() -> Test {
    let field = measure("5.00 mm")?;
    let original = field.placement.result();
    let hint = PhysicalUnit::Inch.display(original, 4)?;
    assert_eq!(hint.result().digits(), 1969);
    assert_eq!(hint.result().places(), 4);
    assert_eq!(hint.cause(), Cause::Scale);
    let Loss::Exact(loss) = hint.lost() else {
        return Err("missing display loss".into());
    };
    assert_ne!(loss.top(), 0);
    assert_eq!(field.source, "5.00 mm");
    assert_eq!(field.places, 2);
    assert_eq!(
        field.direction,
        verity_numbers::rounding::Direction::Nearest
    );
    assert_eq!(field.placement.result().count(), 720_000);
    for (source, count, numerator) in [("0.00001mm", 1, -11), ("-0.00001 mm", -1, 11)] {
        let placed = measure(source)?.placement;
        assert_eq!(placed.result().count(), count);
        let Loss::Exact(loss) = placed.lost() else {
            return Err("missing grid loss".into());
        };
        assert_eq!((loss.top(), loss.bottom()), (numerator, 25));
    }
    assert!(PhysicalUnit::Point.display(original, 255).is_err());
    Ok(())
}

#[test]
fn docket_pages_use_the_same_units_and_reopen_exactly() -> Test {
    let doc = book()?;
    let source = format_docket(&doc, FRONT)?;
    let metric = source.replace("595.275591pt x 841.889764pt", "21 cm x 29.70 cm");
    assert_ne!(metric, source);
    unchanged(&doc, FRONT, &metric)?;
    let resize = source.replacen("595.275591pt x 841.889764pt", "8.5inch x 11 inches", 1);
    let Err(reason) = plan_docket_edit(&doc, FRONT, &resize) else {
        return Err("existing size changed".into());
    };
    assert_eq!(reason.reason, "Existing page dimensions are read-only");
    let doc = start()?;
    let letter = r#"docket #d1 "Main" { facing: single first_number: 1
        page { size: 8.5inch x 11 inches, format: none }
    }"#;
    let plan = plan_docket_edit(&doc, FRONT, letter).map_err(explain)?;
    let Outcome::Done(next, writes, _) = plan.checked_outcome(&doc)? else {
        return Err("page edit".into());
    };
    let reopened = Document::open(next.snapshot()).map_err(|e| format!("{e:?}"))?;
    let page = reopened.pages().next().ok_or("cover")?;
    let size = reopened
        .page_facts(page)
        .map_err(|e| format!("{e:?}"))?
        .size;
    assert_eq!(size.width, measure("215.9mm")?.placement.result());
    assert_eq!(size.height, measure("279.4mm")?.placement.result());
    let exact = format_docket(&reopened, FRONT)?;
    assert!(exact.contains("612pt x 792pt"));
    for equivalent in [
        "8.5inch × 11 inches",
        "215.9 mm x 27.94 cm",
        "US Letter",
        "Letter",
    ] {
        unchanged(
            &reopened,
            FRONT,
            &exact.replace("612pt x 792pt", equivalent),
        )?;
    }
    unchanged(&reopened, FRONT, &format_docket(&reopened, FRONT)?)?;
    let undo = reopened
        .replay(&writes, Direction::Backward)
        .map_err(|e| format!("{e:?}"))?;
    assert_eq!(undo.snapshot().rows, doc.snapshot().rows);
    assert_eq!(undo.replay(&writes, Direction::Forward), Ok(reopened));
    Ok(())
}

#[test]
fn offsets_and_page_dimensions_have_distinct_limits() -> Test {
    for bad in [
        "1",
        "inch",
        "1inchmm",
        "1mm 2pt",
        "1.2.0pt",
        "5px",
        "1e2in",
        "1%",
        "10deg",
        "--2mm",
        "99999999999999999in",
    ] {
        assert!(measure(bad).is_err(), "{bad}");
    }
    let doc = book()?;
    let text = format_docket(&doc, FRONT)?;
    for input in ["210", "25.4", "21..00"] {
        let bad = text.replacen("595.275591pt", input, 1);
        let Err(diag) = plan_docket_edit(&doc, FRONT, &bad) else {
            return Err("missing unit".into());
        };
        assert_eq!(bad.get(diag.span), Some(input));
    }
    for input in ["0mm", "-1 cm", "0.000001mm"] {
        assert!(measure(input).is_ok());
        let bad = text.replacen("595.275591pt", input, 1);
        let Err(diag) = plan_docket_edit(&doc, FRONT, &bad) else {
            return Err("non-positive size".into());
        };
        assert_eq!(diag.reason, "Page dimensions must be positive");
        assert_eq!(bad.get(diag.span), Some(input));
    }
    Ok(())
}

#[test]
fn preset_recognition_never_snaps_a_rounded_custom_size() -> Test {
    use verity_studio::code::Paper;
    assert_eq!(
        Paper::recognize(measure("8.50inch")?, measure("11 in")?),
        Some(Paper::Letter)
    );
    let width = measure("210mm")?;
    let height = measure("29.7 cm")?;
    assert_eq!(Paper::recognize(height, width), Some(Paper::A4));
    // Formatted points restore the grid. Only exact input earns a typed preset hint.
    let points = (measure("595.275591pt")?, measure("841.889764pt")?);
    assert_eq!(points.0.placement.result(), width.placement.result());
    assert_eq!(points.1.placement.result(), height.placement.result());
    assert_eq!(Paper::recognize(points.0, points.1), None);
    assert_eq!(
        Paper::recognize(measure("612pt")?, measure("792pt")?),
        Some(Paper::Letter)
    );
    let near = measure("210.000001mm")?;
    assert_eq!(near.placement.result(), width.placement.result());
    assert_eq!(Paper::recognize(near, height), None);
    let doc = book()?;
    let text = format_docket(&doc, FRONT)?;
    unchanged(
        &doc,
        FRONT,
        &text.replace("595.275591pt x 841.889764pt", "A4"),
    )?;
    Ok(())
}

#[test]
fn a_letter_exception_belongs_to_its_page_and_neighbors() -> Test {
    use verity_document::PageRole;
    use verity_studio::code::{Paper, TrimComparison};
    let a4 = Paper::A4.size()?;
    let letter = Paper::Letter.size()?;
    let mut doc = start()?;
    for (i, size) in [a4, a4, letter, a4].into_iter().enumerate() {
        doc = done(&doc, Change::AddPage(FRONT, i, size))?.0;
    }
    let ids = doc.pages().collect::<Vec<_>>();
    let [first, blank, page, last] = ids.as_slice() else {
        return Err("four pages".into());
    };
    let reserved = PageRole::Reserved {
        purpose: None,
        allowed_owner: None,
    };
    doc = done(&doc, Change::SetPageRole(*blank, reserved))?.0;
    let before = doc.snapshot();
    let inspect =
        |d: &Document, id, size| TrimComparison::inspect(d, id, size).map_err(|e| format!("{e:?}"));
    let check = inspect(&doc, *page, letter)?;
    assert_eq!(
        check.differences(None).collect::<Vec<_>>(),
        [(*first, a4), (*last, a4)]
    );
    assert_eq!(check.differences(Some(check)).count(), 0);
    let turned = inspect(
        &doc,
        *page,
        PageSize {
            width: a4.height,
            height: a4.width,
        },
    )?;
    assert_eq!(turned.differences(Some(check)).count(), 2);
    assert_eq!(inspect(&doc, *page, a4)?.differences(None).count(), 0);
    assert_eq!(inspect(&doc, *last, a4)?.differences(None).count(), 1);
    assert_eq!(doc.snapshot(), before);
    let moved = done(&doc, Change::MovePage(*last, 0))?.0;
    let now = inspect(&moved, *page, letter)?;
    assert_eq!(
        now.differences(Some(check)).collect::<Vec<_>>(),
        [(*first, a4)]
    );
    Ok(())
}
