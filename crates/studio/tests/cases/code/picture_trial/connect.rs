//! A pending bridge follows the picked parts, without adding a third object.
//! Used by: D14 Connect comparisons, movement and confirmation checks.
use super::{Draft, Test, draw, edit, exact, explain, make, mm, picture, refused, select};
use verity_studio::code::picture_trial::{Connection, PartSelection, Region, ShapePart, Side};

const PAIR: &str = "square a {width: 10mm} square b {x: 30mm width: 10mm}";
const JOIN: &str = "connect: a.right line & b.left line";

fn bridge(draft: &Draft) -> Test<&Region> {
    Ok(&draft.pending_connection().ok_or("missing preview")?.bridge)
}

fn connect(draft: &Draft, source: &str) -> Test<Draft> {
    Ok(draft.preview_connect(source).map_err(explain)?.draft)
}

fn control(draft: &Draft, first: ShapePart, second: ShapePart) -> Test<Connection> {
    Ok(Connection {
        first: PartSelection {
            object: select(draft, "a")?,
            part: first,
        },
        second: PartSelection {
            object: select(draft, "b")?,
            part: second,
        },
        width: None,
    })
}

#[test]
fn each_source_moves_independently_until_one_union_is_confirmed() -> Test {
    let draft = draw(PAIR)?;
    let a = select(&draft, "a")?;
    let b = select(&draft, "b")?;
    let picks = control(
        &draft,
        ShapePart::Line(Side::Right),
        ShapePart::Line(Side::Left),
    )?;
    let visual = draft.connect(picks).map_err(explain)?;
    assert_eq!(visual, draft.preview_connect(JOIN).map_err(explain)?);
    assert!(visual.changed.is_empty() && visual.removed.is_empty() && visual.bridge_changed);
    assert_eq!(
        visual.draft,
        connect(&draft, "Connect: @a.right & @b.left")?
    );
    exact(bridge(&visual.draft)?.area()?, 200)?;
    let shift = visual.draft.move_by(a, mm(-5)?, mm(0)?).map_err(explain)?;
    assert_eq!(shift.changed, [a]);
    assert!(shift.bridge_changed);
    assert_eq!(picture(&shift.draft, b)?, picture(&draft, b)?);
    exact(bridge(&shift.draft)?.area()?, 250)?;
    let move_b = shift.draft.preview_text(b, "x: 40mm").map_err(explain)?;
    assert_eq!(move_b.changed, [b]);
    assert!(move_b.bridge_changed);
    assert_eq!(picture(&move_b.draft, a)?, picture(&shift.draft, a)?);
    let pending = move_b.draft;
    exact(bridge(&pending)?.area()?, 350)?;
    assert_eq!(bridge(&pending)?.spans_at(mm(5)?)?, [(mm(5)?, mm(40)?)]);
    let done = pending.confirm_connection(Some("panel")).map_err(explain)?;
    assert_eq!(
        done,
        pending.preview_connect("confirm: panel").map_err(explain)?
    );
    assert_eq!(done.changed, [a]);
    assert_eq!(done.removed, [b]);
    assert!(done.bridge_changed);
    let joined = done.draft;
    assert_eq!(select(&joined, "panel")?, a);
    assert!(joined.id("a").is_none() && joined.id("b").is_none());
    assert!(joined.picture(a).is_none() && joined.region(b).is_err());
    assert!(joined.pending_connection().is_none());
    exact(joined.region(a)?.area()?, 550)?;
    assert_eq!(joined.region(a)?.spans_at(mm(5)?)?, [(mm(-5)?, mm(50)?)]);
    let dragged = joined.move_by(a, mm(-10)?, mm(12)?).map_err(explain)?;
    assert_eq!(dragged.changed, [a]);
    assert_eq!(
        dragged.draft.region(a)?.spans_at(mm(17)?)?,
        [(mm(-15)?, mm(40)?)]
    );
    Ok(())
}

#[test]
fn cancel_keeps_intervening_edits_and_does_not_consume_an_identity() -> Test {
    let draft = draw(PAIR)?;
    let b = select(&draft, "b")?;
    let pending = connect(&draft, JOIN)?;
    let change = "x: 50mm rotate: 35deg";
    let moved = edit(&pending, b, change)?;
    assert_ne!(bridge(&pending)?, bridge(&moved)?);
    let canceled = moved.cancel_connection().map_err(explain)?;
    assert_eq!(canceled, moved.preview_connect("cancel").map_err(explain)?);
    assert!(canceled.bridge_changed && canceled.changed.is_empty());
    assert_eq!(canceled.draft, edit(&draft, b, change)?);
    let joined = connect(&pending, "confirm")?;
    assert_eq!(joined.id("a"), draft.id("a"));
    assert_eq!(joined.id("b"), None);
    assert_ne!(
        select(
            &joined.preview_images("circle b {}").map_err(explain)?.draft,
            "b"
        )?,
        b
    );
    Ok(())
}

#[test]
fn face_bridge_has_an_adjustable_width_and_can_join_curves() -> Test {
    let draft = draw("circle a {radius: 5mm} oval b { x: 30mm width: 20mm height: 10mm }")?;
    let mut picks = control(&draft, ShapePart::Face, ShapePart::Face)?;
    picks.width = Some(mm(2)?);
    let pending = connect(&draft, "connect: a.face & @b.face width: 2mm")?;
    assert_eq!(pending, draft.connect(picks).map_err(explain)?.draft);
    exact(bridge(&pending)?.area()?, 70)?;
    assert_eq!(bridge(&pending)?.spans_at(mm(4)?)?, [(mm(5)?, mm(40)?)]);
    assert!(bridge(&pending)?.spans_at(mm(6)?)?.is_empty());
    let wide = connect(&pending, "connect: a.face & b.face width: 4mm")?;
    let done = connect(&wide, "confirm: handle")?;
    let shape = done.region(select(&done, "handle")?)?;
    assert!(shape.contains(mm(1)?, mm(5)?));
    assert!(shape.contains(mm(20)?, mm(3)?));
    assert!(!shape.contains(mm(20)?, mm(2)?));
    assert!(shape.contains(mm(49)?, mm(5)?));
    assert!(!shape.contains(mm(49)?, mm(1)?));
    let add = done
        .preview_images("circle hole {x: 3mm y: 3mm radius: 2mm}")
        .map_err(explain)?
        .draft;
    let cut = make(&add, "subtract key: hole from handle")?;
    let result = cut.region(select(&cut, "key")?)?;
    assert!(!result.contains(mm(5)?, mm(5)?));
    assert!(result.contains(mm(20)?, mm(5)?));
    Ok(())
}

#[test]
fn side_vertices_and_named_corners_track_local_edits_and_turns() -> Test {
    let draft = draw(PAIR)?;
    let a = select(&draft, "a")?;
    let b = select(&draft, "b")?;
    let split = draft
        .preview_edge(a, "subdivide right")
        .map_err(explain)?
        .draft;
    let split = split
        .preview_edge(b, "subdivide left")
        .map_err(explain)?
        .draft;
    let pending = connect(&split, "connect: a.right vertex 1 & b.left vertex 1")?;
    let picks = control(
        &split,
        ShapePart::Vertex(Side::Right, 1),
        ShapePart::Vertex(Side::Left, 1),
    )?;
    assert_eq!(pending, split.connect(picks).map_err(explain)?.draft);
    assert_eq!(bridge(&pending)?.spans_at(mm(5)?)?, [(mm(10)?, mm(30)?)]);
    let bent = pending
        .preview_edge(a, "move right vertex 1 by x: 3mm")
        .map_err(explain)?;
    assert_eq!(bent.changed, [a]);
    assert!(bent.bridge_changed);
    assert_eq!(bridge(&bent.draft)?.spans_at(mm(5)?)?, [(mm(13)?, mm(30)?)]);
    let turned = edit(&bent.draft, a, "rotate: 180deg")?;
    assert_eq!(bridge(&turned)?.spans_at(mm(5)?)?, [(mm(-3)?, mm(30)?)]);
    assert_eq!(picture(&turned, b)?, picture(&split, b)?);
    let tips = connect(&draft, "connect: a.top right & b.top left width: 2mm")?;
    assert_eq!(
        tips,
        connect(&draft, "connect: a.vertex 2 & b.vertex 1 width: 2mm")?
    );
    assert_eq!(bridge(&tips)?.spans_at(mm(0)?)?, [(mm(10)?, mm(30)?)]);
    let other = edit(&tips, a, "rotate: 90deg")?;
    assert!(bridge(&other)?.contains(mm(20)?, mm(5)?));
    assert!(!bridge(&other)?.contains(mm(20)?, mm(0)?));
    Ok(())
}

#[test]
fn a_segment_can_bridge_to_a_vertex_or_to_another_segment() -> Test {
    let draft = draw(PAIR)?;
    let a = select(&draft, "a")?;
    let b = select(&draft, "b")?;
    let split = draft
        .preview_edge(a, "subdivide right")
        .map_err(explain)?
        .draft;
    let split = split
        .preview_edge(b, "subdivide left")
        .map_err(explain)?
        .draft;
    let band = connect(&split, "connect: a.right segment 2 & b.left segment 2")?;
    exact(bridge(&band)?.area()?, 100)?;
    assert!(bridge(&band)?.contains(mm(20)?, mm(6)?));
    assert!(!bridge(&band)?.contains(mm(20)?, mm(4)?));
    let tip = connect(&split, "connect: a.right segment 2 & b.left vertex 1")?;
    assert!(bridge(&tip)?.contains(mm(11)?, mm(9)?));
    assert!(!bridge(&tip)?.contains(mm(29)?, mm(9)?));
    let other = connect(&split, "connect: b.left vertex 1 & a.right segment 2")?;
    assert_eq!(bridge(&tip)?, bridge(&other)?);
    Ok(())
}

#[test]
fn two_parts_of_the_same_outline_can_bridge_a_notch() -> Test {
    let draft = draw("square a {width: 30mm}")?;
    let a = select(&draft, "a")?;
    let split = draft
        .preview_edge(a, "subdivide top cuts: 3")
        .map_err(explain)?
        .draft;
    let notch = split
        .preview_edge(a, "move top vertex 2 by y: 10mm")
        .map_err(explain)?
        .draft;
    assert!(!notch.region(a)?.contains(mm(15)?, mm(0)?));
    let pending = connect(
        &notch,
        "connect: a.top vertex 1 & a.top vertex 3 width: 2mm",
    )?;
    let done = pending.preview_connect("confirm").map_err(explain)?;
    assert!(done.removed.is_empty());
    assert_eq!(done.changed, [a]);
    assert!(done.draft.region(a)?.contains(mm(15)?, mm(0)?));
    assert!(!done.draft.region(a)?.contains(mm(15)?, mm(5)?));
    Ok(())
}

#[test]
fn a_live_pick_cannot_be_deleted_or_reassigned_to_another_cut() -> Test {
    let draft = draw(PAIR)?;
    let a = select(&draft, "a")?;
    let b = select(&draft, "b")?;
    let split = draft
        .preview_edge(a, "subdivide right")
        .map_err(explain)?
        .draft;
    let pending = connect(&split, "connect: a.right segment 1 & b.top left")?;
    let before = pending.clone();
    for command in [
        "reset right",
        "subdivide right cuts: 2",
        "delete right segment 1",
    ] {
        assert!(pending.preview_edge(a, command).is_err());
    }
    let text = "fill: blue\ncorner: 3mm";
    let error = refused(&pending, b, text)?;
    assert_eq!(text.get(error.span), Some("3mm"));
    assert_eq!(error.line, 2);
    assert!(pending.preview_connect(JOIN).is_err());
    assert_eq!(before, pending);
    let canceled = connect(&pending, "cancel")?;
    assert!(canceled.preview_edge(a, "reset right").is_ok());
    Ok(())
}

#[test]
fn a_temporary_zero_gap_can_reopen_or_be_confirmed_at_contact() -> Test {
    let draft = draw(PAIR)?;
    let b = select(&draft, "b")?;
    let pending = connect(&draft, JOIN)?;
    let touching = edit(&pending, b, "x: 10mm")?;
    assert!(bridge(&touching)?.bounds().is_none());
    assert_eq!(edit(&touching, b, "x: 30mm")?, pending);
    let done = connect(&touching, "confirm")?;
    exact(done.region(select(&done, "a")?)?.area()?, 200)?;
    Ok(())
}

#[test]
fn the_first_shapes_fill_stroke_and_named_palette_survive_confirmation() -> Test {
    let draft = draw(
        "color ink = #001234
        square a {width:10mm fill: @ink stroke: red stroke-width: 2mm}
        square b {x:30mm width:10mm fill: blue}",
    )?;
    let a = select(&draft, "a")?;
    let source = picture(&draft, a)?;
    let joined = connect(&connect(&draft, JOIN)?, "confirm: band")?;
    let style = joined
        .compound(a)
        .and_then(|c| c.style.as_ref())
        .ok_or("style")?;
    assert_eq!(style.fill, source.fill);
    assert_eq!(style.stroke, source.stroke);
    assert_eq!(style.stroke_width, mm(2)?);
    let update = joined.define_color("ink", [42, 98, 201]).map_err(explain)?;
    assert_eq!(update.changed, [a]);
    let fresh = update
        .draft
        .compound(a)
        .and_then(|c| c.style.as_ref())
        .ok_or("new style")?;
    assert_ne!(fresh.fill, style.fill);
    assert_eq!(fresh.fill_swatch, source.fill_swatch);
    assert_eq!(fresh.stroke, source.stroke);
    Ok(())
}

#[test]
fn a_failed_confirmation_keeps_sources_links_and_preview_intact() -> Test {
    let draft = draw(&format!("{PAIR} circle spare {{x: 60mm radius: 4mm}}"))?;
    let linked = draft
        .preview_link("Link.Color: b & spare locked")
        .map_err(explain)?
        .draft;
    let live = make(&draft, "combine other: spare & a")?;
    let locked = edit(&draft, select(&draft, "b")?, "width: 10mm locked")?;
    for test in [linked, live, locked] {
        let pending = connect(&test, JOIN)?;
        let before = pending.clone();
        assert!(pending.preview_connect("confirm").is_err());
        assert_eq!(pending, before);
        assert_eq!(connect(&pending, "cancel")?, test);
    }
    let pending = connect(&draft, JOIN)?;
    let text = "confirm: spare";
    let error = pending
        .preview_connect(text)
        .err()
        .ok_or("duplicate name")?;
    assert_eq!(text.get(error.span), Some("spare"));
    let done = connect(&pending, "confirm: band")?;
    assert_eq!(done.id("spare"), draft.id("spare"));
    Ok(())
}

#[test]
fn bad_selections_name_the_unavailable_part_without_altering_the_draft() -> Test {
    let draft = draw(&format!("{PAIR} circle dot {{radius: 3mm}}"))?;
    for (instruction, word) in [
        ("connect: a.face & missing.face", "missing"),
        ("connect: a.right & dot.left", "left"),
        ("connect: @a.top vertex 1 & b.bottom", "top vertex 1"),
        ("connect: a.face & b.vertex 5", "vertex 5"),
        ("connect: a.left & b.bottom segment 3", "bottom segment 3"),
        ("connect: a.face & b.face width: 0mm", "0mm"),
        ("connect: a.top & a.top", "top"),
        ("connect: a.face & b.face extra", "extra"),
        ("confirm", "confirm"),
        ("cancel", "cancel"),
    ] {
        let error = draft
            .preview_connect(instruction)
            .err()
            .ok_or("invalid connection")?;
        assert_eq!(instruction.get(error.span), Some(word), "{instruction}");
    }
    assert!(draft.pending_connection().is_none());
    let source = "connect: @a.right line & b.left";
    let caret = source.find('.').ok_or("period")?;
    let menu = draft.reference_menu(source, caret, None).ok_or("menu")?;
    assert_eq!(source.get(menu.replace), Some("@a"));
    assert_eq!(menu.choices.len(), 1);
    Ok(())
}

#[test]
fn connect_to_material_on_either_side_of_a_cutout() -> Test {
    let draft = draw(
        "square base {width:30mm} square hole {x:5mm y:5mm width:20mm}
        circle dot {x:-25mm y:10mm radius:5mm}",
    )?;
    let rim = make(&draft, "subtract rim: hole from base")?;
    let pending = connect(&rim, "connect: rim.face & dot.face width: 2mm")?;
    assert!(bridge(&pending)?.contains(mm(-10)?, mm(15)?));
    assert!(!bridge(&pending)?.contains(mm(15)?, mm(15)?));
    let moved = edit(&pending, select(&pending, "dot")?, "x: 45mm")?;
    assert!(bridge(&moved)?.contains(mm(35)?, mm(15)?));
    let joined = connect(&moved, "confirm: handle")?;
    let shape = joined.region(select(&joined, "handle")?)?;
    assert!(!shape.contains(mm(15)?, mm(15)?));
    exact(shape.holes()?.area()?, 400)?;
    Ok(())
}

#[test]
fn width_rounding_belongs_to_the_pending_bridge_alone() -> Test {
    let draft = draw(PAIR)?;
    let result = draft
        .preview_connect("connect: a.face & b.face width: 0.123456mm")
        .map_err(explain)?;
    assert!(result.bridge_width_loss.is_some());
    assert!(result.losses.is_empty() && result.changed.is_empty());
    Ok(())
}
