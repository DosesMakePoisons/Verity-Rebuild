//! Subdivide is a one-time operation. The new points follow later changes in size.
use super::{BOX, Draft, Identity, Test, draw, edit, empty, explain, mm, picture, refused, select};
use verity_document::fixtures::length;
use verity_numbers::length::Length;
use verity_studio::code::picture_trial::{Command, EdgeEdit, Field, Side, Vertex};

fn position(point: Vertex) -> (Length, Length) {
    (point.x.result(), point.y.result())
}

fn compare(draft: &Draft, id: Identity, action: (Side, EdgeEdit), text: &str) -> Test<Draft> {
    let visual = draft.edit_edge(id, action.0, action.1).map_err(explain)?;
    let docket = draft.preview_edge(id, text).map_err(explain)?;
    assert_eq!(visual, docket);
    assert_eq!(visual.changed, [id]);
    Ok(visual.draft)
}

#[test]
fn one_cut_is_the_default_and_the_count_is_adjustable_before_accepting() -> Test {
    let mut state = empty()?.read_pictures(BOX).map_err(explain)?;
    let before = state.current().clone();
    let id = select(&before, "box")?;
    let mut control = picture(&before, id)?.cut_control(Side::Top)?;
    assert_eq!((control.label, control.cuts), ("Number of cuts", 1));
    state
        .preview_edge(id, Side::Top, EdgeEdit::Subdivide(control.cuts))
        .map_err(explain)?;
    let first = before.preview_edge(id, "subdivide top").map_err(explain)?;
    assert_eq!(state.current(), &first.draft);
    let spans = picture(state.current(), id)?.edge_segments(Side::Top)?;
    let [left, right] = spans.as_slice() else {
        return Err("expected two segments".into());
    };
    assert_eq!(left.end, right.start);
    assert_eq!(position(left.end), (mm(30)?, mm(0)?));
    control.cuts = 2;
    state
        .preview_edge(id, Side::Top, EdgeEdit::Subdivide(control.cuts))
        .map_err(explain)?;
    let thirds = first
        .draft
        .preview_edge(id, "subdivide top cuts: 2")
        .map_err(explain)?;
    assert_eq!(state.current(), &thirds.draft);
    let item = picture(state.current(), id)?;
    assert_eq!(item.cut_control(Side::Top)?.cuts, 2);
    assert_eq!(item.edge_segments(Side::Top)?.len(), 3);
    assert_eq!(item.edge_segments(Side::Bottom)?.len(), 1);
    assert!(
        state
            .preview_edge(id, Side::Top, EdgeEdit::Subdivide(0))
            .is_err()
    );
    assert_eq!(state.current(), &thirds.draft);
    state.revert();
    assert_eq!(state.current(), &before);
    assert_eq!(state.source(), BOX);
    Ok(())
}

#[test]
fn moving_a_vertex_changes_both_adjacent_segments_and_reverses_exactly() -> Test {
    let draft = draw(BOX)?;
    let id = select(&draft, "box")?;
    let split = compare(
        &draft,
        id,
        (Side::Top, EdgeEdit::Subdivide(2)),
        "subdivide top cuts: 2",
    )?;
    let moved = compare(
        &split,
        id,
        (
            Side::Top,
            EdgeEdit::MoveVertex {
                number: 1,
                dx: mm(5)?,
                dy: mm(-4)?,
            },
        ),
        "move top vertex 1 by y: -4mm x: 5mm",
    )?;
    let item = picture(&moved, id)?;
    let spans = item.edge_segments(Side::Top)?;
    let [left, middle, right] = spans.as_slice() else {
        return Err("expected thirds".into());
    };
    assert_eq!(position(left.start), (mm(0)?, mm(0)?));
    assert_eq!(position(left.end), (mm(25)?, mm(-4)?));
    assert_eq!(left.end, middle.start);
    assert_eq!(position(middle.end), (mm(40)?, mm(0)?));
    assert_eq!(middle.end, right.start);
    assert_eq!(position(right.end), (mm(60)?, mm(0)?));
    assert_eq!((item.width, item.height), (mm(60)?, mm(40)?));
    let back = moved
        .preview_edge(id, "move top vertex 1 by x: -5mm y: 4mm")
        .map_err(explain)?;
    assert_eq!(back.draft, split);
    let resized = edit(&moved, id, "width: 120mm")?;
    let spans = picture(&resized, id)?.edge_segments(Side::Top)?;
    assert_eq!(
        position(spans.first().ok_or("left")?.end),
        (mm(50)?, mm(-8)?)
    );
    Ok(())
}

#[test]
fn deleting_and_restoring_one_segment_keeps_the_fill_and_other_segments() -> Test {
    let draft = draw(BOX)?;
    let id = select(&draft, "box")?;
    let split = compare(
        &draft,
        id,
        (Side::Bottom, EdgeEdit::Subdivide(2)),
        "subdivide bottom cuts: 2",
    )?;
    let gap = compare(
        &split,
        id,
        (Side::Bottom, EdgeEdit::DeleteSegment(2)),
        "delete bottom segment 2",
    )?;
    let item = picture(&gap, id)?;
    assert_eq!(item.fill, picture(&draft, id)?.fill);
    let spans = item.edge_segments(Side::Bottom)?;
    let [a, b, c] = spans.as_slice() else {
        return Err("expected thirds".into());
    };
    assert!(!a.removed && b.removed && !c.removed);
    assert_eq!(position(b.start), (mm(20)?, mm(40)?));
    assert_eq!(position(b.end), (mm(40)?, mm(40)?));
    assert!(gap.preview_edge(id, "subdivide bottom cuts: 3").is_err());
    let locked = gap
        .command(id, Command::Lock(Field::Stroke))
        .map_err(explain)?
        .draft;
    assert!(locked.preview_edge(id, "reset bottom").is_err());
    assert!(locked.preview_edge(id, "restore bottom segment 2").is_err());
    let restored = compare(
        &gap,
        id,
        (Side::Bottom, EdgeEdit::RestoreSegment(2)),
        "restore bottom segment 2",
    )?;
    assert_eq!(restored, split);
    let reset = compare(
        &restored,
        id,
        (Side::Bottom, EdgeEdit::Reset),
        "reset bottom",
    )?;
    assert_eq!(reset, draft);
    Ok(())
}

#[test]
fn rounded_sides_start_after_the_corner_and_scale_with_a_linked_box() -> Test {
    let draft = draw("square tile {width:30mm corner:3mm} square twin {width:30mm}")?;
    let id = select(&draft, "tile")?;
    let other = select(&draft, "twin")?;
    let linked = draft
        .preview_link("Link.Size: tile & twin")
        .map_err(explain)?
        .draft;
    let split = compare(
        &linked,
        id,
        (Side::Right, EdgeEdit::Subdivide(1)),
        "subdivide right",
    )?;
    let moved = split
        .preview_edge(id, "move right vertex 1 by x: -5mm")
        .map_err(explain)?
        .draft;
    let resized = edit(&moved, other, "width & !height: 60mm")?;
    let item = picture(&resized, id)?;
    let spans = item.edge_segments(Side::Right)?;
    let [a, b] = spans.as_slice() else {
        return Err("expected halves".into());
    };
    assert_eq!(position(a.start), (mm(60)?, mm(3)?));
    assert_eq!(position(a.end), (mm(50)?, mm(15)?));
    assert_eq!(position(b.end), (mm(60)?, mm(27)?));
    assert_eq!(
        picture(&resized, other)?.edge_segments(Side::Right)?.len(),
        1
    );
    refused(&resized, other, "height & !width: 6mm")?;
    let oval = edit(&resized, id, "type: oval")?;
    assert!(oval.preview_edge(id, "subdivide left").is_err());
    assert_eq!(edit(&oval, id, "type: rectangle")?, resized);
    Ok(())
}

#[test]
fn uneven_grid_steps_share_exact_endpoints_and_a_collapsed_resize_is_refused() -> Test {
    let draft = draw("rectangle tile { width: 1mm height: 1mm resize: stretch }")?;
    let id = select(&draft, "tile")?;
    let split = draft
        .preview_edge(id, "subdivide left cuts: 2")
        .map_err(explain)?
        .draft;
    let short = edit(&split, id, "height: 0.00007mm")?;
    let spans = picture(&short, id)?.edge_segments(Side::Left)?;
    let [a, b, c] = spans.as_slice() else {
        return Err("missing segments".into());
    };
    assert_eq!(a.end, b.start);
    assert_eq!(b.end, c.start);
    assert_eq!(a.end.y.result(), length(3)?);
    assert_eq!(b.end.y.result(), length(7)?);
    assert_eq!(c.end.y.result(), length(10)?);
    let full = edit(&short, id, "height: 1mm")?;
    assert_eq!(split, full);
    let text = "fill: red\nheight: 0.00001mm";
    let error = refused(&short, id, text)?;
    assert_eq!(text.get(error.span), Some("0.00001mm"));
    assert_eq!(picture(&short, id)?.fill, None);
    Ok(())
}

#[test]
fn invalid_commands_do_not_replace_a_move_or_enter_the_property_language() -> Test {
    let draft = draw(BOX)?;
    let id = select(&draft, "box")?;
    let split = draft
        .preview_edge(id, "subdivide top")
        .map_err(explain)?
        .draft;
    let moved = split
        .preview_edge(id, "move top vertex 1 by y: 2mm")
        .map_err(explain)?
        .draft;
    let before = moved.clone();
    for bad in [
        "subdivide top cuts: 2",
        "subdivide left cuts: 0",
        "subdivide right cuts: 65535",
        "delete top segment 3",
        "restore top segment 1",
        "delete bottom segment 1",
        "move top vertex 1 by x: 30mm",
        "move top vertex 2 by y: 4mm",
        "move top vertex 1 by x: 1mm x: 2mm",
        "subdivide top delete top segment 2",
    ] {
        assert!(moved.preview_edge(id, bad).is_err(), "{bad}");
        assert_eq!(before, moved);
    }
    let text = "// 📐\nsubdivide left cuts: 1.5";
    let error = moved
        .preview_edge(id, text)
        .err()
        .ok_or("fractional count")?;
    assert_eq!((error.line, text.get(error.span)), (2, Some("1.5")));
    refused(&draft, id, "subdivide top")?;
    assert!(
        draft
            .preview_images("rectangle ad {subdivide top}")
            .is_err()
    );
    Ok(())
}

#[test]
fn moving_a_middle_segment_shifts_both_vertices_or_neither() -> Test {
    let draft = draw(BOX)?;
    let id = select(&draft, "box")?;
    let split = draft
        .preview_edge(id, "subdivide top cuts: 2")
        .map_err(explain)?
        .draft;
    let moved = compare(
        &split,
        id,
        (
            Side::Top,
            EdgeEdit::MoveSegment {
                number: 2,
                dx: mm(0)?,
                dy: mm(5)?,
            },
        ),
        "move top segment 2 by y: 5mm",
    )?;
    let spans = picture(&moved, id)?.edge_segments(Side::Top)?;
    let [a, b, c] = spans.as_slice() else {
        return Err("expected three segments".into());
    };
    assert_eq!(position(b.start), (mm(20)?, mm(5)?));
    assert_eq!(position(b.end), (mm(40)?, mm(5)?));
    assert_eq!(a.end, b.start);
    assert_eq!(c.start, b.end);
    let before = moved.clone();
    assert!(
        moved
            .preview_edge(id, "move top segment 2 by x: 21mm")
            .is_err()
    );
    assert!(
        moved
            .preview_edge(id, "move top segment 1 by y: 2mm")
            .is_err()
    );
    assert_eq!(before, moved);
    let removed = moved
        .preview_edge(id, "delete top segment 2")
        .map_err(explain)?
        .draft;
    assert!(
        removed
            .preview_edge(id, "move top segment 2 by y: 2mm")
            .is_err()
    );
    Ok(())
}

#[test]
fn a_vertex_outside_the_frame_still_has_to_fit_the_page_grid() -> Test {
    let draft = draw(BOX)?;
    let id = select(&draft, "box")?;
    let split = draft
        .preview_edge(id, "subdivide bottom")
        .map_err(explain)?
        .draft;
    let top = length(9_007_199_254_740_991)?
        .minus(mm(40)?)
        .map_err(|_| "grid")?;
    let placed = split
        .preview(id, &[super::Edit::Set(super::Property::Top(top))])
        .map_err(explain)?
        .draft;
    let outward = "move bottom vertex 1 by y: 1mm";
    let error = placed
        .preview_edge(id, outward)
        .err()
        .ok_or("outside grid")?;
    assert!(error.reason.contains("grid"));
    assert_eq!(outward.get(error.span), Some("vertex 1 by y: 1mm"));
    let inward = placed
        .preview_edge(id, "move bottom vertex 1 by y: -1mm")
        .map_err(explain)?;
    let spans = picture(&inward.draft, id)?.edge_segments(Side::Bottom)?;
    assert_eq!(
        position(spans.first().ok_or("first")?.end),
        (mm(30)?, mm(39)?)
    );
    Ok(())
}
