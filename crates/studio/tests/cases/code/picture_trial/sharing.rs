//! D14. The first picture supplies starting values. Either picture can edit the result.
use super::{
    Command, Draft, Edit, Field, Identity, IdentityCounter, Property, Resize, Test, edit, explain,
    length, mm, picture, refused,
};
use verity_numbers::angle::Angle;
use verity_studio::code::{
    Paper,
    picture_trial::{Align, Axis, PageAnchor, Third},
};

fn ready() -> Test<(Draft, Identity, Identity, Identity)> {
    let fresh = Draft::new(
        IdentityCounter::START,
        &[
            ("@c", mm(30)?, mm(30)?),
            ("@b", mm(20)?, mm(20)?),
            ("@a", mm(90)?, mm(60)?),
        ],
    )?;
    let a = fresh.id("@a").ok_or("missing A")?;
    let b = fresh.id("@b").ok_or("missing B")?;
    let c = fresh.id("@c").ok_or("missing C")?;
    let page = fresh
        .preview_page(Paper::A4.size()?)
        .map_err(explain)?
        .draft;
    Ok((page, a, b, c))
}

fn linked(draft: &Draft, instruction: &str) -> Test<Draft> {
    Ok(draft.preview_link(instruction).map_err(explain)?.draft)
}

#[test]
fn one_request_from_either_picture_changes_all_shared_values() -> Test {
    let (draft, a, b, _) = ready()?;
    let placed = draft
        .preview_images("image @a { x: 10mm y: 20mm } image @b { x: 105mm y: 25mm }")
        .map_err(explain)?
        .draft;
    let held = linked(&placed, "Link.Color&Size&Rotate&Placement&Gap: @a & @b")?;
    let angle = Angle::new(25_000_000_000).map_err(|_| "angle")?;
    let gesture = held
        .preview(
            b,
            &[
                Edit::Set(Property::Width(mm(60)?)),
                Edit::Set(Property::Color([21, 35, 66])),
                Edit::Set(Property::Rotate(angle)),
            ],
        )
        .map_err(explain)?;
    for id in [a, b] {
        let typed = held
            .preview_text(id, "color: #152342 width: 60mm rotate: 25°")
            .map_err(explain)?;
        assert_eq!(gesture, typed);
        let other = picture(&typed.draft, id)?;
        assert_eq!(
            (other.width, other.height, other.rotation),
            (mm(60)?, mm(40)?, angle)
        );
        assert!(other.color.is_some());
    }
    assert_eq!(picture(&gesture.draft, b)?.left, mm(75)?);
    let unlinked = linked(&gesture.draft, "Unlink.Size&Rotate: @a & @b")?;
    let changed = edit(&unlinked, b, "width: 30mm rotate: 0deg color: #000000")?;
    let first = picture(&changed, a)?;
    assert_eq!((first.width, first.rotation), (mm(60)?, angle));
    assert_eq!(first.color, picture(&changed, b)?.color);
    Ok(())
}

#[test]
fn chains_share_each_selected_property_only_where_linked() -> Test {
    let (draft, a, b, c) = ready()?;
    let two = linked(&draft, "Link.Size&Color: @a & @b")?;
    let three = linked(&two, "Link.Ratio&Color&Rotate: @b & @c")?;
    let scaled = edit(&three, c, "width: 45mm")?;
    assert_eq!(picture(&scaled, c)?.height, mm(30)?);
    assert_eq!(picture(&scaled, b)?.width, mm(90)?);
    let next = edit(
        &scaled,
        c,
        "height & !width: 15mm rotate: 90deg color: #883366",
    )?;
    assert_eq!(picture(&next, c)?.width, mm(45)?);
    for id in [a, b] {
        let other = picture(&next, id)?;
        assert_eq!((other.width, other.height), (mm(90)?, mm(30)?));
        assert_eq!(other.color, picture(&next, c)?.color);
    }
    assert_eq!(picture(&next, a)?.rotation.count(), 0);
    assert_eq!(picture(&next, b)?.rotation.count(), 90_000_000_000);
    let moved = edit(&next, b, "width: 60mm")?;
    assert_eq!(picture(&moved, a)?.height, mm(20)?);
    assert_eq!(picture(&moved, c)?.width, mm(45)?);
    assert!(moved.preview_link("Link.Color: @c & @a").is_err());
    refused(&moved, c, "x: 3mm right of @a")?;
    let free = linked(&moved, "Unlink.Ratio: @b & @c")?;
    assert!(picture(&free, a)?.shared_ratio.is_none());
    let flat = edit(&free, c, "resize: stretch height: 5mm")?;
    assert_eq!(picture(&flat, a)?.height, mm(20)?);
    Ok(())
}

#[test]
fn the_shared_ratio_survives_rounding_and_a_change_from_the_other_end() -> Test {
    let draft = Draft::new(
        IdentityCounter::START,
        &[
            ("@a", length(3)?, length(2)?),
            ("@b", length(5)?, length(5)?),
        ],
    )?;
    let a = draft.id("@a").ok_or("missing A")?;
    let b = draft.id("@b").ok_or("missing B")?;
    let held = linked(&draft, "Link.Ratio: @a & @b")?;
    assert_eq!(picture(&held, b)?.height, length(3)?);
    let larger = held
        .preview(b, &[Edit::Set(Property::Width(length(30)?))])
        .map_err(explain)?;
    assert_eq!(picture(&larger.draft, b)?.height, length(20)?);
    assert!(larger.losses.is_empty());
    let flatter = larger
        .draft
        .preview(b, &[Edit::SizeOnly(Axis::Vertical, length(10)?)])
        .map_err(explain)?;
    assert_eq!(picture(&flatter.draft, a)?.height, length(1)?);
    let too_small = flatter
        .draft
        .preview(b, &[Edit::SizeOnly(Axis::Vertical, length(1)?)]);
    assert!(too_small.is_err());
    Ok(())
}

#[test]
fn an_edit_at_the_other_end_respects_locks_and_reports_its_own_source() -> Test {
    let (draft, a, b, _) = ready()?;
    let held = linked(&draft, "Link.Size&Rotate: @a & @b")?;
    for (field, change, word) in [
        (Field::Width, "width: 60mm", "60mm"),
        (Field::Height, "width: 60mm", "60mm"),
        (Field::Rotate, "rotate: -15deg", "-15deg"),
    ] {
        let locked = held
            .command(a, Command::Lock(field))
            .map_err(explain)?
            .draft;
        let error = refused(&locked, b, change)?;
        assert!(error.reason.contains("locked"));
        assert_eq!(change.get(error.span), Some(word));
    }
    let anchored = edit(&held, a, "width: 60mm x: 3/3rd of page align left seam")?;
    let visual = held
        .preview(
            a,
            &[
                Edit::Set(Property::Width(mm(60)?)),
                Edit::Set(Property::Anchor(
                    Axis::Horizontal,
                    PageAnchor::Third(Third::Last, Align::Start),
                )),
            ],
        )
        .map_err(explain)?;
    assert_eq!(anchored, visual.draft);
    assert_eq!(picture(&anchored, a)?.left, mm(140)?);
    let text = "rotate: 45deg\nwidth: 90mm";
    let error = refused(&anchored, b, text)?;
    assert_eq!(text.get(error.span), Some("90mm"));
    assert_eq!(picture(&anchored, a)?.rotation.count(), 0);
    Ok(())
}

#[test]
fn conflicting_edits_do_not_depend_on_picture_order() -> Test {
    let (draft, _, b, _) = ready()?;
    let held = linked(&draft, "Link.Size&Color&Rotate: @a & @b")?;
    for (first, last, word) in [
        ("width: 60mm", "width: 75mm", "75mm"),
        ("rotate: 30deg", "rotate: 31deg", "31deg"),
        ("color: #111111", "color: #222222", "#222222"),
    ] {
        let source = format!("image @a {{ {first} }}\nimage @b {{ {last} }}");
        let error = held
            .preview_images(&source)
            .err()
            .ok_or("accepted a conflict")?;
        assert_eq!((error.line, source.get(error.span)), (2, Some(word)));
    }
    let ratios = linked(&draft, "Link.Ratio: @a & @b")?;
    let two = "image @a { height & !width: 45mm } image @b { height & !width: 6mm }";
    assert!(ratios.preview_images(two).is_err());
    let changed = ratios
        .preview(
            b,
            &[
                Edit::Set(Property::Resize(Resize::Stretch)),
                Edit::Set(Property::Height(mm(5)?)),
            ],
        )
        .map_err(explain)?;
    assert_eq!(
        changed.draft,
        edit(&ratios, b, "resize: stretch height: 5mm")?
    );
    Ok(())
}
