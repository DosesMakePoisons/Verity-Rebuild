//! D14. A page anchor controls one axis, survives a trim change and precedes gaps.
use super::{
    Cause, Command, Draft, Edit, Field, Gap, Identity, IdentityCounter, Length, Loss, Property,
    Test, edit, explain, length, mm, pair, picture, refused,
};
use verity_document::PageSize;
use verity_studio::code::{
    Paper, bindings,
    picture_trial::{Align, Axis, PageAnchor, Third},
};

const RIGHT: &str = "horizontal: right third of page";
const BOTTOM: &str = "vertical: bottom third of page";

fn page(width: i64, height: i64) -> Test<PageSize> {
    Ok(PageSize {
        width: mm(width)?,
        height: mm(height)?,
    })
}

fn on_a4() -> Test<(Draft, Identity)> {
    let fresh = Draft::new(IdentityCounter::START, &[("@cove", mm(40)?, mm(39)?)])?;
    let id = fresh.id("@cove").ok_or("picture")?;
    let ready = fresh.preview_page(Paper::A4.size()?).map_err(explain)?;
    Ok((ready.draft, id))
}

fn anchor(axis: Axis, third: Third, align: Align) -> Property {
    Property::Anchor(axis, PageAnchor::Third(third, align))
}

#[test]
fn last_column_and_row_center_by_default() -> Test {
    let (draft, id) = on_a4()?;
    let (start, end) = Third::Last.bounds(mm(210)?)?;
    assert_eq!((start.result(), end.result()), (mm(140)?, mm(210)?));
    let visual = draft
        .preview(
            id,
            &[
                Edit::Set(anchor(Axis::Horizontal, Third::Last, Align::Center)),
                Edit::Set(anchor(Axis::Vertical, Third::Last, Align::Center)),
            ],
        )
        .map_err(explain)?;
    let source = format!("{BOTTOM}\n{RIGHT}");
    let typed = draft.preview_text(id, &source).map_err(explain)?;
    assert_eq!(typed, visual);
    assert_eq!(typed.changed, [id]);
    assert!(typed.losses.is_empty());
    let image = picture(&typed.draft, id)?;
    assert_eq!((image.left, image.top), (mm(155)?, mm(228)?));
    assert_eq!((image.width, image.height), (mm(40)?, mm(39)?));
    assert_eq!(image.hidden, picture(&draft, id)?.hidden);
    assert_eq!(
        image.horizontal,
        Some(PageAnchor::Third(Third::Last, Align::Center))
    );
    let again = typed.draft.preview_text(id, &source).map_err(explain)?;
    assert!(again.changed.is_empty());
    Ok(())
}

#[test]
fn picker_and_docket_agree_across_the_whole_page() -> Test {
    use Align::{Center, End, Start};
    use Third::{First, Last, Middle};
    let (draft, id) = on_a4()?;
    for (area, column, row, across, down) in [
        (First, "left", "top", 0, 0),
        (Middle, "middle", "middle", 70, 99),
        (Last, "right", "bottom", 140, 198),
    ] {
        for (align, word, shift, drop) in [
            (Start, "start", 0, 0),
            (Center, "center", 15, 30),
            (End, "end", 30, 60),
        ] {
            let source = format!(
                "horizontal: {column} third of page align {word}\nvertical: {row} third of page align {word}"
            );
            let typed = draft.preview_text(id, &source).map_err(explain)?;
            let picker = draft
                .preview(
                    id,
                    &[
                        Edit::Set(anchor(Axis::Vertical, area, align)),
                        Edit::Set(anchor(Axis::Horizontal, area, align)),
                    ],
                )
                .map_err(explain)?;
            assert_eq!(typed, picker, "{source}");
            let image = picture(&typed.draft, id)?;
            assert_eq!(mm(across)?.plus(mm(shift)?), Ok(image.left), "{source}");
            assert_eq!(mm(down)?.plus(mm(drop)?), Ok(image.top), "{source}");
        }
    }
    Ok(())
}

#[test]
fn fit_is_checked_after_sizing_without_implicit_shrinkage() -> Test {
    let (initial, first, _) = pair()?;
    assert!(
        refused(&initial, first, RIGHT)?
            .reason
            .contains("page size")
    );
    let draft = initial
        .preview_page(Paper::A4.size()?)
        .map_err(explain)?
        .draft;
    let error = refused(&draft, first, RIGHT)?;
    let visual = draft.preview(
        first,
        &[Edit::Set(anchor(
            Axis::Horizontal,
            Third::Last,
            Align::Center,
        ))],
    );
    assert_eq!(
        error.reason,
        visual.err().ok_or("oversize accepted")?.reason
    );
    assert!(error.reason.contains("20 mm too wide"));
    assert_eq!(RIGHT.get(error.span), Some("right third of page"));
    let fit = edit(
        &draft,
        first,
        &format!("{RIGHT} width: 70mm resize: stretch"),
    )?;
    assert_eq!(picture(&fit, first)?.left, mm(140)?);
    assert_eq!(picture(&fit, first)?.width, mm(70)?);
    let failure = refused(&fit, first, "top: 3mm width: 71mm")?;
    assert_eq!("top: 3mm width: 71mm".get(failure.span), Some("71mm"));
    let height = refused(
        &draft,
        first,
        &format!("resize: stretch height: 100mm {BOTTOM}"),
    )?;
    assert!(height.reason.contains("1 mm too tall"));
    assert_eq!(picture(&draft, first)?.width, mm(90)?);
    assert_eq!(picture(&fit, first)?.top, mm(20)?);
    Ok(())
}

#[test]
fn a_locked_column_moves_the_locked_follower_and_leaves_its_row_independent() -> Test {
    let (initial, first, second) = pair()?;
    let draft = initial
        .preview_page(Paper::A4.size()?)
        .map_err(explain)?
        .draft;
    let source = "image @b { vertical: bottom third of page align end locked }
image @a { horizontal: right third of page locked width: 40mm resize: stretch }";
    let linked = draft.preview_images(source).map_err(explain)?.draft;
    assert_eq!(picture(&linked, first)?.left, mm(155)?);
    assert_eq!(picture(&linked, second)?.left, mm(200)?);
    assert_eq!(picture(&linked, second)?.top, mm(277)?);
    let larger = linked.preview_page(page(240, 330)?).map_err(explain)?;
    assert_eq!(larger.changed, [first, second]);
    let moved = picture(&larger.draft, first)?;
    assert_eq!(moved.left, mm(180)?);
    assert!(moved.locked.contains(&Field::Horizontal));
    let follower = picture(&larger.draft, second)?;
    assert_eq!((follower.left, follower.top), (mm(225)?, mm(310)?));
    assert_eq!(
        follower.follows,
        Some(Gap {
            after: first,
            distance: mm(5)?
        })
    );
    let narrow = edit(&larger.draft, first, "width: 20mm")?;
    assert_eq!(picture(&narrow, first)?.left, mm(190)?);
    assert_eq!(picture(&narrow, second)?.left, mm(215)?);
    let returned = larger
        .draft
        .preview_page(Paper::A4.size()?)
        .map_err(explain)?;
    assert_eq!(returned.draft, linked);
    let error = linked
        .preview_page(page(90, 330)?)
        .err()
        .ok_or("accepted small page")?;
    assert!(error.reason.contains("@a") && error.reason.contains("10 mm too wide"));
    assert_eq!(linked.page(), Some(Paper::A4.size()?));
    assert_eq!(picture(&linked, second)?.top, mm(277)?);
    Ok(())
}

#[test]
fn incompatible_positions_fail_as_a_group() -> Test {
    let (draft, id) = on_a4()?;
    let before = draft.clone();
    let left = Edit::Set(Property::Left(mm(10)?));
    let right = Edit::Set(Property::Anchor(
        Axis::Horizontal,
        PageAnchor::Inset(mm(10)?),
    ));
    let width = Edit::Set(Property::Width(mm(40)?));
    let typed = "left: 10mm width: 40mm\nright: 10mm";
    let error = refused(&draft, id, typed)?;
    let visual = draft
        .preview(id, &[right, width, left])
        .err()
        .ok_or("fixed both edges")?;
    assert_eq!(visual.reason, error.reason);
    let adjacent = "left: 10mm right: 10mm width: 40mm";
    assert_eq!(refused(&draft, id, adjacent)?.reason, visual.reason);
    let commented = "left: 10mm right // from trim\n: 10mm";
    assert_eq!(refused(&draft, id, commented)?.reason, visual.reason);
    assert_eq!((error.line, error.column), (2, 8));
    assert_eq!(typed.get(error.span), Some("10mm"));
    for source in [
        "left: 155mm horizontal: right third of page",
        "horizontal: right third of page right: 15mm",
        "vertical: top third of page top: 5mm",
        "top: 10mm height: 39mm bottom: 10mm",
        "bottom: 0mm vertical: bottom third of page",
        "horizontal: left third of page horizontal: right third of page",
    ] {
        refused(&draft, id, source)?;
    }
    let inset = edit(&draft, id, "right: 10mm bottom: 8mm")?;
    assert_eq!(
        (picture(&inset, id)?.left, picture(&inset, id)?.top),
        (mm(160)?, mm(250)?)
    );
    let resized = inset.preview_page(page(240, 330)?).map_err(explain)?.draft;
    assert_eq!(
        (picture(&resized, id)?.left, picture(&resized, id)?.top),
        (mm(190)?, mm(283)?)
    );
    assert_eq!(draft, before);
    Ok(())
}

#[test]
fn a_position_must_be_released_before_another_link_takes_over() -> Test {
    let (initial, first, second) = pair()?;
    let draft = initial
        .preview_page(Paper::A4.size()?)
        .map_err(explain)?
        .draft;
    assert!(refused(&draft, second, RIGHT)?.reason.contains("locked"));
    let free = draft
        .command(second, Command::Unlock(Field::Left))
        .map_err(explain)?
        .draft;
    assert!(refused(&free, second, RIGHT)?.reason.contains("Freeze"));
    let fixed = free
        .command(second, Command::FreezeHere)
        .map_err(explain)?
        .draft;
    let linked = edit(&fixed, second, &format!("{RIGHT} locked {BOTTOM}"))?;
    assert!(
        linked
            .command(second, Command::FreezePage(Axis::Horizontal))
            .is_err()
    );
    assert!(
        linked
            .command(
                second,
                Command::SetGapOnce(Gap {
                    after: first,
                    distance: mm(5)?
                })
            )
            .is_err()
    );
    for bad in [
        "left: 0mm",
        "left: 5mm right of @a",
        "horizontal: left third of page",
        "right: 2mm",
    ] {
        assert!(refused(&linked, second, bad)?.reason.contains("locked"));
    }
    let free = linked
        .command(second, Command::Unlock(Field::Horizontal))
        .map_err(explain)?
        .draft;
    refused(&free, second, "left: 5mm right of @a")?;
    let frozen = free
        .command(second, Command::FreezePage(Axis::Horizontal))
        .map_err(explain)?
        .draft;
    let resized = frozen.preview_page(page(240, 330)?).map_err(explain)?.draft;
    assert_eq!(picture(&resized, second)?.left, mm(160)?);
    assert_ne!(
        picture(&resized, second)?.top,
        picture(&linked, second)?.top
    );
    let reattached = edit(&resized, second, "left: 5mm right of @a")?;
    assert_eq!(picture(&reattached, second)?.left, mm(105)?);
    Ok(())
}

#[test]
fn thirds_share_cuts_without_double_rounding() -> Test {
    for (span, cuts) in [
        (10, [0, 3, 7, 10]),
        (11, [0, 4, 7, 11]),
        (12, [0, 4, 8, 12]),
    ] {
        let [zero, one, two, end] = cuts;
        for (third, low, high) in [
            (Third::First, zero, one),
            (Third::Middle, one, two),
            (Third::Last, two, end),
        ] {
            let (start, finish) = third.bounds(length(span)?)?;
            assert_eq!(
                (start.result(), finish.result()),
                (length(low)?, length(high)?)
            );
        }
    }
    let fresh = Draft::new(IdentityCounter::START, &[("@a", length(2)?, length(1)?)])?;
    let id = fresh.id("@a").ok_or("picture")?;
    let trim = PageSize {
        width: length(10)?,
        height: length(10)?,
    };
    let draft = fresh.preview_page(trim).map_err(explain)?.draft;
    let preview = draft.preview_text(id, RIGHT).map_err(explain)?;
    // The exact center gives 22/3. Centering between rounded cuts would give 7.5.
    assert_eq!(picture(&preview.draft, id)?.left, length(7)?);
    let [(_, Field::Horizontal, loss)] = preview.losses.as_slice() else {
        return Err("missing loss".into());
    };
    assert_eq!(loss.cause(), Cause::Scale);
    let Loss::Exact(exact) = loss.lost() else {
        return Err("exact position".into());
    };
    assert_eq!((exact.top(), exact.bottom()), (-1, 3));
    let vertical_only = preview
        .draft
        .preview_text(id, "top: 1mm")
        .map_err(explain)?;
    assert!(vertical_only.losses.is_empty());
    assert!(
        draft
            .preview_page(PageSize {
                width: Length::ZERO,
                ..trim
            })
            .is_err()
    );
    Ok(())
}

#[test]
fn a_third_needs_an_axis_and_a_reference_area() -> Test {
    let (draft, id) = on_a4()?;
    let error = refused(&draft, id, "3/3rd")?;
    assert!(error.reason.contains(RIGHT) && error.reason.contains(BOTTOM));
    assert_eq!(error.span, 0..5);
    for bad in [
        "horizontal: bottom third of page",
        "vertical: right third of page",
        "horizontal: right third",
        "vertical: bottom third of frame",
        "vertical: top third of page align left",
        "horizontal: 3/3",
    ] {
        refused(&draft, id, bad)?;
    }
    let numbers =
        bindings::Draft::read("formula @ratio = 3/3", IdentityCounter::START).map_err(explain)?;
    let ratio = numbers.id("@ratio").ok_or("ratio")?;
    assert_eq!(
        numbers
            .trial()
            .get(ratio)
            .ok_or("missing answer")?
            .amount
            .spelling(),
        "1"
    );
    Ok(())
}
