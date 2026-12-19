//! D14. Page edges can meet the matching picture edge or its midpoint.
use super::{
    Command, Draft, Edit, Field, Identity, IdentityCounter, Loss, Property, Test, edit, explain,
    length, mm, picture, refused,
};
use verity_document::PageSize;
use verity_studio::code::{
    Paper,
    picture_trial::{Align, Axis, Edge, PageAnchor},
};

fn ready() -> Test<(Draft, Identity)> {
    let fresh = Draft::new(IdentityCounter::START, &[("@a", mm(40)?, mm(30)?)])?;
    let id = fresh.id("@a").ok_or("missing picture")?;
    let page = fresh
        .preview_page(Paper::A4.size()?)
        .map_err(explain)?
        .draft;
    Ok((edit(&page, id, "x: 10mm y: 20mm")?, id))
}

fn anchor(axis: Axis, edge: Edge, point: Align) -> Property {
    Property::Anchor(axis, PageAnchor::Edge(edge, point))
}

#[test]
fn edges_change_only_the_requested_axis() -> Test {
    use Axis::{Horizontal, Vertical};
    use Edge::{End, Start};
    let (draft, id) = ready()?;
    for (side, axis, edge, point, left, top, out_x, out_y) in [
        ("left", Horizontal, Start, Align::Start, 0, 20, -20, 20),
        ("right", Horizontal, End, Align::End, 170, 20, 190, 20),
        ("top", Vertical, Start, Align::Start, 10, 0, 10, -15),
        ("bottom", Vertical, End, Align::End, 10, 267, 10, 282),
    ] {
        for (text, contact, x, y) in [
            (format!("align: {side}"), point, left, top),
            (
                format!("align: middle to {side} edge"),
                Align::Center,
                out_x,
                out_y,
            ),
        ] {
            let visual = draft
                .preview(id, &[Edit::Set(anchor(axis, edge, contact))])
                .map_err(explain)?;
            let typed = draft.preview_text(id, &text).map_err(explain)?;
            assert_eq!(visual, typed, "{text}");
            let image = picture(&typed.draft, id)?;
            assert_eq!((image.left, image.top), (mm(x)?, mm(y)?), "{text}");
            assert_eq!(image.hidden, picture(&draft, id)?.hidden);
        }
    }
    Ok(())
}

#[test]
fn corners_set_both_axes_in_one_request() -> Test {
    use Edge::{End, Start};
    let (draft, id) = ready()?;
    for (name, horizontal, vertical, left, top, mid_x, mid_y) in [
        ("top left", Start, Start, 0, 0, -20, -15),
        ("top right", End, Start, 170, 0, 190, -15),
        ("bottom left", Start, End, 0, 267, -20, 282),
        ("bottom right", End, End, 170, 267, 190, 282),
    ] {
        let inside = edit(&draft, id, &format!("align: corner {name}"))?;
        let image = picture(&inside, id)?;
        assert_eq!((image.left, image.top), (mm(left)?, mm(top)?));
        let text = format!("align: middle to {name} corner locked");
        let typed = draft.preview_text(id, &text).map_err(explain)?;
        let visual = draft
            .preview(
                id,
                &[
                    Edit::SetLocked(anchor(Axis::Horizontal, horizontal, Align::Center)),
                    Edit::SetLocked(anchor(Axis::Vertical, vertical, Align::Center)),
                ],
            )
            .map_err(explain)?;
        assert_eq!(visual, typed);
        let image = picture(&typed.draft, id)?;
        assert_eq!((image.left, image.top), (mm(mid_x)?, mm(mid_y)?));
        assert_eq!((image.width, image.height), (mm(40)?, mm(30)?));
        assert!(
            image.locked.contains(&Field::Horizontal) && image.locked.contains(&Field::Vertical)
        );
    }
    Ok(())
}

#[test]
fn locked_midpoints_follow_page_and_picture_resizes() -> Test {
    let (draft, id) = ready()?;
    let anchored = edit(&draft, id, "align: middle to corner bottom-right locked")?;
    let larger = anchored
        .preview_page(PageSize {
            width: mm(300)?,
            height: mm(400)?,
        })
        .map_err(explain)?
        .draft;
    let next = edit(&larger, id, "width: 20mm")?;
    let image = picture(&next, id)?;
    assert_eq!((image.left, image.top), (mm(290)?, length(56_520_000)?));
    refused(&next, id, "align: corner top left")?;
    refused(&next, id, "x: 0mm")?;
    let locked = draft
        .command(id, Command::Lock(Field::Top))
        .map_err(explain)?
        .draft;
    let before = locked.clone();
    refused(&locked, id, "align: corner right bottom")?;
    assert_eq!(locked, before);
    Ok(())
}

#[test]
fn half_steps_report_the_local_midpoint_rounding() -> Test {
    let fresh = Draft::new(IdentityCounter::START, &[("@odd", length(5)?, length(3)?)])?;
    let id = fresh.id("@odd").ok_or("picture")?;
    let page = fresh
        .preview_page(PageSize {
            width: length(20)?,
            height: length(30)?,
        })
        .map_err(explain)?
        .draft;
    let preview = page
        .preview_text(id, "align: middle to top right corner")
        .map_err(explain)?;
    let image = picture(&preview.draft, id)?;
    assert_eq!((image.left, image.top), (length(17)?, length(-2)?));
    assert_eq!(preview.losses.len(), 2);
    for (_, _, value) in preview.losses {
        let Loss::Exact(loss) = value.lost() else {
            return Err("missing loss".into());
        };
        assert_eq!((loss.top(), loss.bottom()), (-1, 2));
    }
    Ok(())
}

#[test]
fn missing_or_competing_directions_never_pick_a_corner() -> Test {
    let (draft, id) = ready()?;
    for text in [
        "align: corner",
        "align: middle to edge",
        "align: middle to corner",
        "align: top bottom",
        "align: corner right left",
        "x: 20mm align: top right corner",
        "align: right align: left",
        "align: top y: 1mm",
    ] {
        refused(&draft, id, text)?;
    }
    let conflict = "align: corner left right";
    let error = refused(&draft, id, conflict)?;
    assert_eq!(conflict.get(error.span), Some("right"));
    let placed = edit(&draft, id, "x: 3/3rd of page align: right")?;
    assert_eq!(picture(&placed, id)?.left, mm(170)?);
    let vertical = edit(&draft, id, "y: 1/3rd of page align: bottom")?;
    assert_eq!(picture(&vertical, id)?.top, mm(69)?);
    Ok(())
}
