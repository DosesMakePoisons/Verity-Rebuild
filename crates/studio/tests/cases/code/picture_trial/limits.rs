//! D14. Refusals, follower chains, crop boundaries and older dialect controls.
use super::{
    Cause, Command, Draft, Edit, Field, Gap, Identity, IdentityCounter, Length, Loss, PAIR,
    Property, Resize, Test, edit, explain, length, mm, pair, picture, refused,
};
use verity_studio::code::{bindings, plan_docket_edit};

#[test]
fn word_trials_stay_out_of_other_readers() -> Test {
    let (draft, first, _) = pair()?;
    let doc = verity_document::fixtures::start()?;
    assert!(plan_docket_edit(&doc, Identity::STARTING_DOCKET, PAIR).is_err());
    assert!(bindings::Draft::read(PAIR, IdentityCounter::START).is_err());
    for bad in [
        "",
        "value @a = 2",
        "width: 60",
        "width: 0mm",
        "height: -1mm",
        "width: 60mm locked locked",
        "width: 60mm }",
        "width: 10pt top: 2cm anything",
        "width: 60mm height: 60mm",
        "width: 90mm width: 60mm",
        "resize: compress",
        "resize: crop both",
        "resize: crop right height: 45mm",
        "resize: crop left width: 60mm left: 10mm",
        "left: 1mm left: 2mm right of @b",
        "left: -1mm right of @b",
        "left: -0.000001mm right of @b",
        "left: 5mm right of@b",
        "set @a.width to 60mm",
        "bring @a forward",
        "lines(@a.caption)",
    ] {
        refused(&draft, first, bad)?;
    }
    for bad in [
        "image @a { top: 1mm } image @a { width: 1mm }",
        "image @a { top: 1mm } width: 5mm",
        "image @b { width: 15mm",
        "image @unknown { width: 1mm }",
    ] {
        assert!(draft.preview_images(bad).is_err(), "{bad}");
    }
    Ok(())
}

#[test]
fn diagnostics_keep_utf8_spans_and_scalar_columns() -> Test {
    let (draft, first, _) = pair()?;
    for (source, word, line, column) in [
        ("// 🌊\r\nwidth: 5px", "px", 2, 9),
        ("// light\n  resize: crop west", "west", 2, 16),
        ("top: 4cm\nwidth: 4..0mm", "4..0mm", 2, 8),
        ("left: 5mm right of @岸", "@岸", 1, 20),
        ("width: 9cm\n width: 10mm", "10mm", 2, 9),
        ("width: 1mm\ntop:", "", 2, 5),
    ] {
        let error = refused(&draft, first, source)?;
        assert_eq!((error.line, error.column), (line, column), "{source}");
        assert_eq!(source.get(error.span), Some(word), "{source}");
    }
    let coastal = Draft::new(IdentityCounter::START, &[("@岸", mm(2)?, mm(3)?)])?;
    let text = "image @岸 { width: 3px }";
    let error = coastal.preview_images(text).err().ok_or("accepted px")?;
    assert_eq!(error.column, 20);
    assert_eq!(text.get(error.span), Some("px"));
    Ok(())
}

#[test]
fn a_late_conflict_discards_the_whole_group() -> Test {
    let (draft, first, second) = pair()?;
    let before = draft.clone();
    let text = "image @a { resize: crop right width: 60mm locked }
image @b { top: 25mm left: 6mm right of @a }";
    let error = draft.preview_images(text).err().ok_or("changed gap")?;
    assert!(error.reason.contains("locked"));
    assert_eq!(text.get(error.span), Some("6mm right of @a"));
    let too_far = length(9_007_199_254_740_991)?
        .minus(mm(100)?)
        .map_err(|_| "fixture")?;
    let result = draft.preview(
        first,
        &[
            Edit::SetLocked(Property::Top(mm(1)?)),
            Edit::Set(Property::Left(too_far)),
        ],
    );
    let refusal = result.err().ok_or("overflowed B's right edge")?;
    assert!(refusal.reason.contains("@b"));
    assert!(
        draft
            .preview(
                first,
                &[Edit::Set(Property::RightOf(Gap {
                    after: Identity::PROJECT,
                    distance: Length::ZERO
                }))]
            )
            .is_err()
    );
    assert!(
        refused(&draft, first, "left: 2mm right of @b")?
            .reason
            .contains("loop")
    );
    assert!(
        refused(&draft, first, "left: 2mm right of @a")?
            .reason
            .contains("loop")
    );
    assert_eq!(draft, before);
    assert_eq!(picture(&draft, second)?.left, mm(105)?);
    Ok(())
}

#[test]
fn locked_chains_follow_final_edges_in_reverse_order() -> Test {
    let fresh = Draft::new(
        IdentityCounter::START,
        &[
            ("@end", mm(3)?, mm(2)?),
            ("@b", mm(30)?, mm(20)?),
            ("@a", mm(90)?, mm(60)?),
        ],
    )?;
    let source = "image @end { left: 2mm right of @b locked }
image @b { left: 5mm right of @a locked }
image @a { left: 10mm }";
    let linked = fresh.preview_images(source).map_err(explain)?.draft;
    let first = linked.id("@a").ok_or("missing A")?;
    let last = linked.id("@end").ok_or("missing end")?;
    assert_eq!(picture(&linked, last)?.left, mm(137)?);
    let preview = linked
        .preview_text(first, "resize: crop both sides width: 60mm")
        .map_err(explain)?;
    assert_eq!(preview.changed.len(), 3);
    assert_eq!(picture(&preview.draft, last)?.left, mm(122)?);
    assert!(
        refused(&linked, first, "left: 0mm right of @end")?
            .reason
            .contains("loop")
    );
    Ok(())
}

#[test]
fn widening_reveals_the_same_source_after_scaling() -> Test {
    let (draft, first, second) = pair()?;
    let crop = edit(&draft, first, "resize: crop left width: 60mm")?;
    let mut repeated = crop.clone();
    for _ in 0..200 {
        repeated = edit(&repeated, first, "width: 6cm")?;
    }
    assert_eq!(repeated, crop);
    refused(&crop, first, "width: 91mm")?;
    refused(&crop, first, "resize: crop right width: 61mm")?;
    let scaled = edit(&crop, first, "resize: proportional width: 30mm")?;
    assert_eq!(
        picture(&scaled, first)?.hidden,
        picture(&crop, first)?.hidden
    );
    let open = edit(&scaled, first, "resize: crop left width: 45mm")?;
    assert_eq!(
        picture(&open, first)?.hidden,
        picture(&draft, first)?.hidden
    );
    assert_eq!(picture(&open, first)?.left, mm(25)?);
    assert_eq!(picture(&open, second)?.left, mm(75)?);
    refused(&scaled, first, "resize: crop left width: 46mm")?;
    Ok(())
}

#[test]
fn odd_step_crop_returns_its_loss_and_reverses() -> Test {
    let opening = Draft::new(IdentityCounter::START, &[("@a", length(9)?, length(6)?)])?;
    let first = opening.id("@a").ok_or("missing A")?;
    let both = edit(&opening, first, "resize: crop both sides")?;
    let cropped = both
        .preview(first, &[Edit::Set(Property::Width(length(6)?))])
        .map_err(explain)?;
    let [(_, Field::Left, shift)] = cropped.losses.as_slice() else {
        return Err("missing half-step loss".into());
    };
    assert_eq!(shift.cause(), Cause::Scale);
    let Loss::Exact(amount) = shift.lost() else {
        return Err("missing signed loss".into());
    };
    assert_eq!((amount.top(), amount.bottom()), (1, 2));
    let image = picture(&cropped.draft, first)?;
    assert_eq!(image.left, length(2)?);
    assert_eq!(image.resize, Resize::CropBoth);
    let back = cropped
        .draft
        .preview(first, &[Edit::Set(Property::Width(length(9)?))])
        .map_err(explain)?;
    assert_eq!(back.draft, both);
    Ok(())
}

#[test]
fn a_one_time_gap_cannot_move_its_own_reference() -> Test {
    let (draft, first, second) = pair()?;
    let reverse = Gap {
        after: second,
        distance: mm(5)?,
    };
    assert!(draft.command(first, Command::SetGapOnce(reverse)).is_err());
    assert_eq!(picture(&draft, first)?.left, mm(10)?);
    Ok(())
}

#[test]
fn a_rounded_edit_cannot_hide_a_change_to_a_locked_instruction() -> Test {
    let (draft, first, second) = pair()?;
    let fixed = edit(&draft, first, "width: 90mm locked")?;
    refused(&fixed, first, "width: 90.000001mm")?;
    refused(&fixed, second, "left: 5.000001mm right of @a")?;
    assert_eq!(edit(&fixed, first, "width: 9.00cm")?, fixed);
    assert_eq!(edit(&fixed, second, "left: 0.5cm right of @a")?, fixed);
    Ok(())
}

#[test]
fn crop_edges_must_agree_with_the_column_alignment() -> Test {
    let (blank, first, second) = pair()?;
    let draft = blank
        .preview_page(verity_studio::code::Paper::A4.size()?)
        .map_err(explain)?
        .draft;
    for (alignment, choice, word, opposed, left, follower) in [
        ("start", Resize::CropRight, "right", "left", 140, 185),
        ("center", Resize::CropBoth, "both sides", "right", 155, 200),
        ("end", Resize::CropLeft, "left", "both sides", 170, 215),
    ] {
        let anchor =
            format!("width: 60mm horizontal: right third of page align {alignment} locked");
        let placed = edit(&draft, first, &anchor)?;
        let before = placed.clone();
        let proposed = format!("width: 40mm resize: crop {word}");
        let typed = placed.preview_text(first, &proposed).map_err(explain)?;
        let visual = placed
            .preview(
                first,
                &[
                    Edit::Set(Property::Resize(choice)),
                    Edit::Set(Property::Width(mm(40)?)),
                ],
            )
            .map_err(explain)?;
        assert_eq!(typed, visual);
        let shown = picture(&typed.draft, first)?;
        assert_eq!(shown.left, mm(left)?);
        assert_eq!(picture(&typed.draft, second)?.left, mm(follower)?);
        assert!(shown.locked.contains(&Field::Horizontal));
        assert_ne!(shown.hidden, picture(&placed, first)?.hidden);
        let conflict = format!("width: 40mm resize: crop {opposed}");
        let error = refused(&placed, first, &conflict)?;
        assert!(error.reason.contains("anchor"));
        assert_eq!(conflict.get(error.span), Some("40mm"));
        assert_eq!(placed, before);
    }
    Ok(())
}

#[test]
fn locks_on_literals_and_page_anchors_protect_the_same_axis() -> Test {
    let (blank, first, _) = pair()?;
    let draft = blank
        .preview_page(verity_studio::code::Paper::A4.size()?)
        .map_err(explain)?
        .draft;
    for (original, alternative) in [
        ("left: 10mm locked", "horizontal: middle third of page"),
        ("top: 20mm locked", "vertical: bottom third of page"),
        ("bottom: 20mm locked", "bottom: 30mm"),
        ("right: 10mm locked", "right: 15mm"),
        (
            "vertical: top third of page locked",
            "vertical: middle third of page",
        ),
    ] {
        let fixed = edit(&draft, first, original)?;
        let error = refused(&fixed, first, alternative)?;
        assert!(error.reason.contains("locked"), "{original}");
    }
    Ok(())
}
