//! Equal sides, free resizing and proportion locks on the same draft shapes.
use super::{
    Edit, Property, ShapeKind, Test, draw, edit, empty, explain, mm, picture, refused, select,
};
use verity_studio::code::picture_trial::{Axis, Command, Field, Resize};

#[test]
fn only_changing_width_turns_a_square_into_a_rectangle_and_keeps_its_style() -> Test {
    let draft =
        draw("square tile { x: 10mm y: 15mm width: 20mm corner: 3mm fill: blue stroke: red }")?;
    let id = select(&draft, "tile")?;
    let text = draft
        .preview_text(id, "width & !height: 35mm")
        .map_err(explain)?;
    let gesture = draft
        .preview(id, &[Edit::SizeOnly(Axis::Horizontal, mm(35)?)])
        .map_err(explain)?;
    assert_eq!(gesture, text);
    assert_eq!(text.proportions_changed, [id]);
    let mut expected = picture(&draft, id)?.clone();
    expected.width = mm(35)?;
    expected.shape = Some(ShapeKind::Rectangle);
    assert_eq!(picture(&text.draft, id)?, &expected);
    let scaled = edit(&draft, id, "width: 35mm")?;
    assert_eq!(picture(&scaled, id)?.shape, Some(ShapeKind::Square));
    assert_eq!(picture(&scaled, id)?.height, mm(35)?);
    Ok(())
}

#[test]
fn starting_sides_and_switching_type_use_the_same_box_rule() -> Test {
    let source = "square tile { width: 40mm height: 20mm }";
    let draft = draw(source)?;
    let id = select(&draft, "tile")?;
    let visual = empty()?
        .create_shape(
            "tile",
            ShapeKind::Square,
            &[
                Edit::Set(Property::Width(mm(40)?)),
                Edit::Set(Property::Height(mm(20)?)),
            ],
        )
        .map_err(explain)?;
    assert_eq!(visual.draft, draft);
    assert_eq!(picture(&draft, id)?.shape, Some(ShapeKind::Rectangle));
    let oval = edit(&draft, id, "type: circle")?;
    assert_eq!(picture(&oval, id)?.shape, Some(ShapeKind::Ellipse));
    assert_eq!(edit(&oval, id, "type: square")?, draft);
    let rounded = edit(&draft, id, "corner: 9mm")?;
    refused(&rounded, id, "type: square width & !height: 15mm")?;
    Ok(())
}

#[test]
fn shared_sizes_recheck_both_outlines_after_a_change_at_either_end() -> Test {
    let draft = draw("circle dot {} square tile {}")?;
    let dot = select(&draft, "dot")?;
    let tile = select(&draft, "tile")?;
    let linked = draft
        .preview_link("Link.Size: dot & tile")
        .map_err(explain)?
        .draft;
    let grown = edit(&linked, dot, "radius: 30mm")?;
    assert_eq!(picture(&grown, tile)?.width, mm(60)?);
    for driver in [dot, tile] {
        let resized = edit(&grown, driver, "width & !height: 50mm")?;
        assert_eq!(picture(&resized, tile)?.shape, Some(ShapeKind::Rectangle));
        assert_eq!(picture(&resized, dot)?.shape, Some(ShapeKind::Ellipse));
        for id in [tile, dot] {
            let item = picture(&resized, id)?;
            assert_eq!((item.width, item.height), (mm(50)?, mm(60)?));
        }
    }
    Ok(())
}

#[test]
fn proportional_locks_allow_scaling_and_block_direct_or_linked_stretching() -> Test {
    let pair = draw("circle dot {} square tile {}")?;
    for relation in ["Size", "Ratio"] {
        let linked = pair
            .preview_link(&format!("Link.{relation}: dot & tile"))
            .map_err(explain)?
            .draft;
        let dot = select(&linked, "dot")?;
        let tile = select(&linked, "tile")?;
        for (fixed, other) in [(tile, dot), (dot, tile)] {
            let locked = edit(&linked, fixed, "resize: proportional locked")?;
            assert_eq!(
                locked,
                linked
                    .command(fixed, Command::Lock(Field::Resize))
                    .map_err(explain)?
                    .draft
            );
            let grown = edit(&locked, fixed, "width: 60mm")?;
            let item = picture(&grown, fixed)?;
            assert_eq!((item.width, item.height), (mm(60)?, mm(60)?));
            let before = grown.clone();
            let text = "fill: red\nwidth & !height: 50mm";
            let error = refused(&grown, other, text)?;
            assert!(error.reason.contains("locked"));
            assert_eq!(text.get(error.span), Some("50mm"));
            refused(&grown, fixed, text)?;
            refused(&grown, fixed, "resize: stretch width: 50mm")?;
            assert_eq!(before, grown);
        }
    }
    Ok(())
}

#[test]
fn locking_the_ratio_relationship_keeps_the_link_but_allows_new_proportions() -> Test {
    let pair = draw("square tile {} circle dot { radius: 5mm }")?;
    let linked = pair
        .preview_link("Link.Ratio: tile & dot locked")
        .map_err(explain)?
        .draft;
    let tile = select(&linked, "tile")?;
    let dot = select(&linked, "dot")?;
    let text = edit(&linked, tile, "resize: stretch height: 30mm")?;
    let visual = linked
        .preview(
            tile,
            &[
                Edit::Set(Property::Resize(Resize::Stretch)),
                Edit::Set(Property::Height(mm(30)?)),
            ],
        )
        .map_err(explain)?;
    assert_eq!(text, visual.draft);
    assert_eq!(picture(&text, tile)?.shape, Some(ShapeKind::Rectangle));
    let oval = picture(&text, dot)?;
    assert_eq!(
        (oval.shape, oval.width, oval.height),
        (Some(ShapeKind::Ellipse), mm(10)?, mm(15)?)
    );
    assert!(text.preview_link("Unlink.Ratio: tile & dot").is_err());
    Ok(())
}

#[test]
fn an_existing_proportion_lock_also_rejects_an_incompatible_new_link() -> Test {
    let draft = draw(
        "rectangle card {width: 60mm height: 40mm} square tile {resize: proportional locked}",
    )?;
    for relation in ["Link.Size", "Follow.Ratio"] {
        let text = format!("{relation}: card & tile");
        let error = draft
            .preview_link(&text)
            .err()
            .ok_or("lost the square's lock")?;
        assert!(error.reason.contains("locked"));
        assert_eq!(text.get(error.span), Some("card & tile"));
    }
    let tile = select(&draft, "tile")?;
    let unlocked = draft
        .command(tile, Command::Unlock(Field::Resize))
        .map_err(explain)?
        .draft;
    let next = unlocked
        .preview_link("Link.Size: card & tile")
        .map_err(explain)?
        .draft;
    assert_eq!(picture(&next, tile)?.shape, Some(ShapeKind::Rectangle));
    let fixed = edit(&next, tile, "resize: proportional locked")?;
    let card = select(&fixed, "card")?;
    let rounded = edit(&fixed, card, "width: 50mm")?;
    assert_eq!(
        picture(&rounded, tile)?.height,
        picture(&rounded, card)?.height
    );
    refused(&rounded, card, "height & !width: 22mm")?;
    Ok(())
}
