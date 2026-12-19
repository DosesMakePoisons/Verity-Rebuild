//! Apply keeps the selected result. Merge makes another independent outline.
//! Used by: D14 Boolean edge, vertex and connection previews.
use super::{Draft, Test, draw, edit, exact, explain, make, mm, select};
use verity_document::Identity;
use verity_studio::code::picture_trial::{JoinedOutline, OutlineEdit, Preview};

const PLATE: &str = "rectangle plate {width: 60mm height: 40mm}
    rectangle tool {x: 20mm y: 10mm width: 20mm height: 20mm}";
const CUT: &str = "subtract panel: tool from plate";
const PAIR: &str = "square a {width:20mm} square b {x:10mm y:10mm width:20mm}";

fn path(draft: &Draft, id: Identity) -> Test<&JoinedOutline> {
    draft
        .joined_outline(id)
        .ok_or_else(|| "missing outline".into())
}

fn change(draft: &Draft, id: Identity, source: &str) -> Test<Preview> {
    draft.preview_edge(id, source).map_err(explain)
}

#[test]
fn apply_keeps_the_current_cut_and_releases_only_its_source_relationship() -> Test {
    let live = make(&draw(PLATE)?, CUT)?;
    let panel = select(&live, "panel")?;
    let tool = select(&live, "tool")?;
    let plate = select(&live, "plate")?;
    let before = live.clone();
    let error = live
        .preview_edge(panel, "subdivide cut edge 1")
        .err()
        .ok_or("live edit")?;
    assert!(error.reason.contains("Apply") && error.reason.contains("merge"));
    assert_eq!(error.span, 0..9);
    let typed = OutlineEdit::DeleteEdge(1);
    assert_eq!(
        live.edit_outline(panel, typed)
            .err()
            .ok_or("live button")?
            .reason,
        error.reason
    );
    assert_eq!(live, before);
    let moved = edit(&live, tool, "x: 25mm")?;
    assert_ne!(moved.region(panel)?, live.region(panel)?);
    let applied = moved.apply_boolean(panel).map_err(explain)?;
    assert_eq!(
        applied,
        moved.preview_boolean("Apply: @panel").map_err(explain)?
    );
    assert_eq!(applied.changed, [panel]);
    assert!(applied.removed.is_empty());
    let draft = applied.draft;
    assert_eq!(select(&draft, "panel")?, panel);
    assert_eq!(draft.compound(panel).ok_or("shape")?.definition, None);
    assert_eq!(draft.region(panel)?, moved.region(panel)?);
    assert_eq!(draft.picture(plate), moved.picture(plate));
    assert_eq!(draft.picture(tool), moved.picture(tool));
    let shifted = change(&draft, panel, "move cut edge 1 by y: 5mm")?;
    exact(shifted.draft.region(panel)?.area()?, 2100)?;
    let fresh = edit(&shifted.draft, tool, "x: 0mm")?;
    assert_eq!(fresh.region(panel)?, shifted.draft.region(panel)?);
    assert_eq!(path(&fresh, panel)?, path(&shifted.draft, panel)?);
    Ok(())
}

#[test]
fn merge_copies_a_live_cut_and_subdivision_moves_only_the_copy() -> Test {
    let live = make(&draw(PLATE)?, CUT)?;
    let panel = select(&live, "panel")?;
    let tool = select(&live, "tool")?;
    let draft = make(&live, "merge copy: panel")?;
    assert_eq!(draft, live.merge("copy", &[panel]).map_err(explain)?.draft);
    let id = select(&draft, "copy")?;
    let outline = path(&draft, id)?;
    assert_eq!((outline.edges().len(), outline.vertices().len()), (8, 8));
    assert_eq!(outline.vertices().iter().filter(|p| p.cut).count(), 4);
    let edges: Vec<_> = outline.edges().iter().filter(|e| e.cut).collect();
    assert_eq!(edges.len(), 4);
    let edge = edges.first().ok_or("cut")?.number;
    let split = change(&draft, id, "subdivide cut edge 1")?;
    let button = OutlineEdit::Subdivide { edge, cuts: 1 };
    assert_eq!(split, draft.edit_outline(id, button).map_err(explain)?);
    assert_eq!(split.draft.region(id)?, draft.region(id)?);
    let mid = path(&split.draft, id)?.vertex(9).ok_or("midpoint")?;
    assert!(mid.cut && !mid.bridge);
    assert_eq!((mid.x, mid.y), (mm(30)?, mm(10)?));
    let drag = change(&split.draft, id, "move cut vertex 5 by y: -5mm")?;
    let visual = OutlineEdit::MoveVertex {
        vertex: 9,
        dx: mm(0)?,
        dy: mm(-5)?,
    };
    assert_eq!(drag, split.draft.edit_outline(id, visual).map_err(explain)?);
    assert_eq!(drag.changed, [id]);
    assert!(!drag.draft.region(id)?.contains(mm(30)?, mm(7)?));
    assert!(drag.draft.region(panel)?.contains(mm(30)?, mm(7)?));
    let slide = drag.draft.move_by(tool, mm(15)?, mm(0)?).map_err(explain)?;
    assert_eq!(slide.changed, [tool, panel]);
    assert_eq!(slide.draft.region(id)?, drag.draft.region(id)?);
    assert_ne!(slide.draft.region(panel)?, drag.draft.region(panel)?);
    Ok(())
}

#[test]
fn merging_overlapping_shapes_keeps_only_the_exposed_edges_and_the_new_corners() -> Test {
    let source = draw(PAIR)?;
    let draft = make(&source, "merge badge: a & b")?;
    let id = select(&draft, "badge")?;
    let outline = path(&draft, id)?;
    assert_eq!((outline.edges().len(), outline.vertices().len()), (8, 8));
    let corner = (mm(20)?, mm(10)?);
    let point = outline
        .vertices()
        .iter()
        .find(|p| (p.x, p.y) == corner)
        .ok_or("new corner")?;
    let moved = change(
        &draft,
        id,
        &format!("move vertex {} by x: -5mm", point.number),
    )?;
    assert!(!moved.draft.region(id)?.contains(mm(19)?, mm(9)?));
    assert!(draft.region(id)?.contains(mm(19)?, mm(9)?));
    let split = change(&moved.draft, id, "subdivide edge 1 cuts: 2")?;
    assert_eq!(path(&split.draft, id)?.vertices().len(), 10);
    let gap = change(&split.draft, id, "delete edge 1")?;
    let copy = make(&gap.draft, "merge twin: badge")?;
    let twin = select(&copy, "twin")?;
    assert_eq!(path(&copy, twin)?, path(&copy, id)?);
    let restored = change(&copy, twin, "restore edge 1")?;
    assert_eq!(path(&restored.draft, twin)?, path(&split.draft, id)?);
    assert_eq!(path(&restored.draft, id)?, path(&gap.draft, id)?);
    Ok(())
}

#[test]
fn the_exposed_endpoints_of_an_open_notch_are_shared_with_the_surrounding_edges() -> Test {
    let cut = make(&draw(PAIR)?, "subtract panel: b from a")?;
    let id = select(&cut, "panel")?;
    let draft = make(&cut, "apply: panel")?;
    let outline = path(&draft, id)?;
    assert_eq!((outline.edges().len(), outline.vertices().len()), (6, 6));
    let corners: Vec<_> = outline
        .vertices()
        .iter()
        .filter(|v| v.cut)
        .map(|v| (v.x, v.y))
        .collect();
    assert_eq!(
        corners,
        [(mm(20)?, mm(10)?), (mm(10)?, mm(10)?), (mm(10)?, mm(20)?)]
    );
    assert_eq!(outline.edges().iter().filter(|e| e.cut).count(), 2);
    let moved = change(&draft, id, "move cut vertex 1 by y: -5mm")?;
    assert!(!moved.draft.region(id)?.contains(mm(19)?, mm(7)?));
    assert!(draft.region(id)?.contains(mm(19)?, mm(7)?));
    Ok(())
}

#[test]
fn applying_an_empty_or_independent_result_preserves_the_whole_draft() -> Test {
    let separate = draw("square a {width:10mm} square b {x:20mm width:10mm}")?;
    let draft = make(&separate, "intersect empty: a & b")?;
    let draft = make(&draft, "merge pair: a & b")?;
    let before = draft.clone();
    for (text, word) in [
        ("apply: a", "a"),
        ("apply: pair", "pair"),
        ("apply: empty", "empty"),
        ("apply: missing", "missing"),
        ("apply: empty extra", "extra"),
    ] {
        let error = draft.preview_boolean(text).err().ok_or("invalid Apply")?;
        assert_eq!(text.get(error.span), Some(word));
    }
    let pair = select(&draft, "pair")?;
    assert!(
        draft
            .preview_edge(pair, "move cut edge 1 by x: 2mm")
            .is_err()
    );
    assert!(
        draft
            .preview_edge(pair, "move vertex 1 by x: 10mm")
            .is_err()
    );
    assert_eq!(draft, before);
    let moved = change(&draft, pair, "move edge 1 by y: 1mm")?;
    assert!(moved.draft.region(pair)?.contains(mm(21)?, mm(0)?));
    Ok(())
}

#[test]
fn curved_holes_can_be_subdivided_and_reshaped_after_apply_or_merge() -> Test {
    for shape in [
        "circle tool {x:20mm y:10mm radius:10mm}",
        "oval tool {x:15mm y:15mm width:30mm height:10mm rotate:37deg}",
    ] {
        let source = format!("rectangle plate {{ width:60mm height:40mm }} {shape}");
        let draft = make(&draw(&source)?, CUT)?;
        let copy = make(&draft, "merge spare: panel")?;
        let spare = select(&copy, "spare")?;
        let applied = make(&copy, "apply: panel")?;
        let panel = select(&applied, "panel")?;
        let outline = path(&applied, panel)?;
        assert_eq!(path(&applied, spare)?, outline);
        let arcs: Vec<_> = outline.edges().iter().filter(|e| e.cut).collect();
        assert_eq!(arcs.len(), 2, "{shape}");
        assert!(arcs.iter().all(|e| e.curved()));
        let split = change(&applied, panel, "subdivide cut edge 1")?;
        assert_eq!(split.draft.region(panel)?, draft.region(panel)?);
        let cut = path(&split.draft, panel)?
            .vertices()
            .last()
            .ok_or("split")?;
        assert!(cut.cut);
        assert_eq!(cut.y, mm(20)?);
        let drag = change(&split.draft, panel, "move cut vertex 3 by x: -2mm")?;
        let point = cut.x.minus(mm(1)?).map_err(|_| "left")?;
        assert!(applied.region(panel)?.contains(point, cut.y));
        assert!(!drag.draft.region(panel)?.contains(point, cut.y));
        assert!(drag.draft.region(spare)?.contains(point, cut.y));
        let area = drag.draft.region(panel)?.area()?;
        assert!(area.is_estimate());
        assert!(area.square_steps() < draft.region(panel)?.area()?.square_steps());
        assert_eq!(drag.draft.region(spare)?, draft.region(panel)?);
    }
    Ok(())
}

#[test]
fn an_applied_cut_drives_live_results_and_another_connection() -> Test {
    let start = draw(PLATE)?;
    let live = make(&start, CUT)?;
    let inverse = make(&live, "subtract plug: panel from plate")?;
    let tab = inverse
        .preview_images("square tab {x:25mm y:20mm width:5mm}")
        .map_err(explain)?
        .draft;
    let id = select(&tab, "panel")?;
    let plug = select(&tab, "plug")?;
    let pending = tab
        .preview_connect("connect: panel.face & tab.face")
        .map_err(explain)?;
    let applied = pending
        .draft
        .preview_boolean("apply: panel")
        .map_err(explain)?;
    assert_eq!(applied.changed, [id]);
    assert!(!applied.bridge_changed);
    assert_eq!(
        pending.draft.pending_connection(),
        applied.draft.pending_connection()
    );
    let draft = applied.draft.cancel_connection().map_err(explain)?.draft;
    let next = draft
        .preview_connect("connect: panel.cut edge 1 & tab.top")
        .map_err(explain)?;
    let drag = change(&next.draft, id, "move cut edge 1 by y: 5mm")?;
    assert_eq!(drag.changed, [id, plug]);
    assert!(drag.bridge_changed);
    exact(drag.draft.region(plug)?.area()?, 300)?;
    let after = edit(&drag.draft, select(&draft, "tool")?, "x: 0mm")?;
    assert_eq!(after.region(plug)?, drag.draft.region(plug)?);
    Ok(())
}

#[test]
fn all_four_operations_produce_real_junctions_and_no_hidden_edges() -> Test {
    for (source, edges, vertices, degree) in [
        ("combine result: a & b", 8, 8, 2),
        ("intersect result: a & b", 4, 4, 2),
        ("subtract result: b from a", 6, 6, 2),
        ("exclude result: a & b", 12, 10, 4),
    ] {
        let live = make(&draw(PAIR)?, source)?;
        let id = select(&live, "result")?;
        let draft = make(&live, "apply: result")?;
        let path = path(&draft, id)?;
        assert_eq!(
            (path.edges().len(), path.vertices().len()),
            (edges, vertices),
            "{source}"
        );
        let target = (mm(20)?, mm(10)?);
        let junction = path
            .vertices()
            .iter()
            .find(|v| (v.x, v.y) == target)
            .ok_or("junction")?;
        let touching = path
            .edges()
            .iter()
            .filter(|e| e.start == junction.number || e.end == junction.number);
        assert_eq!(touching.count(), degree);
        let split = change(&draft, id, "subdivide edge 1")?;
        assert_eq!(split.draft.region(id)?, live.region(id)?);
        let moved = change(
            &split.draft,
            id,
            &format!("move vertex {} by x: -1mm", junction.number),
        )?;
        assert_ne!(moved.draft.region(id)?, live.region(id)?);
    }
    Ok(())
}

#[test]
fn two_round_boundaries_meet_at_the_new_vertices_of_a_lens() -> Test {
    let circles = draw("circle a {radius:5mm} circle b {x:6mm radius:5mm}")?;
    let live = make(&circles, "intersect lens: a & b")?;
    let draft = make(&live, "apply: lens")?;
    let id = select(&draft, "lens")?;
    let outline = path(&draft, id)?;
    let points: Vec<_> = outline.vertices().iter().map(|v| (v.x, v.y)).collect();
    assert_eq!(points, [(mm(8)?, mm(1)?), (mm(8)?, mm(9)?)]);
    assert_eq!(outline.edges().len(), 2);
    let moved = change(&draft, id, "move vertex 1 by y: -1mm")?;
    assert!(
        moved.draft.region(id)?.area()?.square_steps() > draft.region(id)?.area()?.square_steps()
    );
    Ok(())
}

#[test]
fn a_round_notch_shares_its_ends_with_the_plate_without_tiny_extra_edges() -> Test {
    for left in [-9, -8, -7, -6, -5, -4, -3, -2, -1] {
        let source = format!(
            "rectangle plate {{width:60mm height:40mm}}
            circle tool {{x:{left}mm y:10mm radius:10mm}}"
        );
        let draft = make(&make(&draw(&source)?, CUT)?, "apply: panel")?;
        let id = select(&draft, "panel")?;
        let outline = path(&draft, id)?;
        assert_eq!(outline.edges().len(), 8, "{left}");
        assert_eq!(
            outline
                .edges()
                .iter()
                .filter(|e| e.cut && e.curved())
                .count(),
            3
        );
        let x = mm(0)?;
        assert_eq!(
            outline
                .vertices()
                .iter()
                .filter(|p| p.cut && p.x == x)
                .count(),
            2
        );
        let split = change(&draft, id, "subdivide cut edge 1")?;
        assert_eq!(draft.region(id)?, split.draft.region(id)?);
        // Moving a distant corner keeps the analytic arc at the clipped tip.
        let changed = change(&split.draft, id, "move vertex 2 by y: -5mm")?;
        let before = draft.region(id)?.spans_at(mm(11)?)?;
        let after = changed.draft.region(id)?.spans_at(mm(11)?)?;
        assert_eq!(before, after);
    }
    Ok(())
}

#[test]
fn a_diagonal_square_cut_across_a_side_leaves_only_two_new_junctions() -> Test {
    for degrees in [5, 15, 30, 35, 45, 60] {
        let source = format!(
            "rectangle plate {{width:60mm height:40mm}}
            square tool {{x:-10mm y:10mm width:20mm rotate:{degrees}deg}}"
        );
        let draft = make(&make(&draw(&source)?, CUT)?, "apply: panel")?;
        let id = select(&draft, "panel")?;
        let outline = path(&draft, id)?;
        let expected = if degrees == 45 { 7 } else { 8 };
        assert_eq!(outline.edges().len(), expected, "{degrees}");
        let x = mm(0)?;
        assert_eq!(
            outline
                .vertices()
                .iter()
                .filter(|p| p.cut && p.x == x)
                .count(),
            2
        );
    }
    Ok(())
}
