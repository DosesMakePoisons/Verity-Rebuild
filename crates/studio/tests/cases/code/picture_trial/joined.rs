//! Confirmation retains a single editable outline. No source or hidden seam
//! is needed to move a handle. Used by: D14 command and picking comparisons.
use super::{Draft, Test, draw, explain, make, mm, select};
use verity_document::Identity;
use verity_studio::code::picture_trial::{JoinedOutline, OutlineEdit, Preview};

const PAIR: &str = "square a {width: 10mm} square b {x: 30mm width: 10mm}";
const SIDES: &str = "connect: a.right & b.left";

fn join(shapes: &Draft, command: &str) -> Test<(Draft, Identity)> {
    let preview = shapes.preview_connect(command).map_err(explain)?.draft;
    let joined = preview
        .preview_connect("confirm: panel")
        .map_err(explain)?
        .draft;
    let id = select(&joined, "panel")?;
    Ok((joined, id))
}

fn path(draft: &Draft, id: Identity) -> Test<&JoinedOutline> {
    draft
        .joined_outline(id)
        .ok_or_else(|| "missing handles".into())
}

fn edit(draft: &Draft, id: Identity, text: &str) -> Test<Preview> {
    draft.preview_edge(id, text).map_err(explain)
}

fn closed(outline: &JoinedOutline) {
    for p in outline.vertices() {
        let degree = outline
            .edges()
            .iter()
            .filter(|e| e.start == p.number || e.end == p.number)
            .count();
        assert!(
            degree >= 2 && degree.is_multiple_of(2),
            "unpaired vertex {}",
            p.number
        );
    }
}

#[test]
fn flush_sides_keep_both_bridge_edges_and_four_shared_junctions() -> Test {
    let (draft, id) = join(&draw(PAIR)?, SIDES)?;
    let outline = path(&draft, id)?;
    closed(outline);
    assert_eq!((outline.vertices().len(), outline.edges().len()), (8, 8));
    assert_eq!(outline.vertices().iter().filter(|p| p.bridge).count(), 4);
    let spans: Vec<_> = outline.edges().iter().filter(|e| e.bridge).collect();
    assert_eq!(spans.len(), 2);
    let edge = spans.first().ok_or("top")?;
    let start = outline.vertex(edge.start).ok_or("start")?;
    let end = outline.vertex(edge.end).ok_or("end")?;
    assert_eq!(
        (start.x, start.y, end.x, end.y),
        (mm(10)?, mm(0)?, mm(30)?, mm(0)?)
    );
    let button = draft
        .edit_outline(
            id,
            OutlineEdit::Subdivide {
                edge: edge.number,
                cuts: 1,
            },
        )
        .map_err(explain)?;
    let text = edit(&draft, id, "subdivide bridge edge 1")?;
    assert_eq!(button, text);
    assert_eq!(text.draft.region(id)?, draft.region(id)?);
    assert_eq!(text.changed, [id]);
    let split = path(&text.draft, id)?;
    assert_eq!((split.vertices().len(), split.edges().len()), (9, 9));
    let cut = split.vertex(9).ok_or("new point")?;
    assert!(cut.bridge);
    assert_eq!((cut.x, cut.y), (mm(20)?, mm(0)?));
    assert_eq!(split.vertex(start.number), Some(start));
    assert_eq!(split.edge(edge.number).ok_or("child")?.end, 9);
    let drag = OutlineEdit::MoveVertex {
        vertex: 9,
        dx: mm(0)?,
        dy: mm(4)?,
    };
    let moved = text.draft.edit_outline(id, drag).map_err(explain)?;
    assert_eq!(moved, edit(&text.draft, id, "move vertex 9 by y: 4mm")?);
    assert_eq!(
        moved,
        edit(&text.draft, id, "move bridge vertex 5 by y: 4mm")?
    );
    let shape = moved.draft.region(id)?;
    assert!(!shape.contains(mm(20)?, mm(3)?));
    assert!(shape.contains(mm(20)?, mm(5)?));
    assert!(shape.contains(mm(3)?, mm(1)?));
    assert_eq!(
        shape.spans_at(mm(2)?)?,
        [(mm(0)?, mm(15)?), (mm(25)?, mm(40)?)]
    );
    super::cutouts::close(shape.area()?, 35_999, 36_001)?;
    closed(path(&moved.draft, id)?);
    Ok(())
}

#[test]
fn drag_the_whole_bridge_then_split_an_original_edge_and_move_its_corner() -> Test {
    let (draft, id) = join(&draw(PAIR)?, SIDES)?;
    let edge = path(&draft, id)?
        .edges()
        .iter()
        .find(|e| e.bridge)
        .ok_or("bridge")?;
    let drag = OutlineEdit::MoveEdge {
        edge: edge.number,
        dx: mm(0)?,
        dy: mm(-3)?,
    };
    let raised = draft.edit_outline(id, drag).map_err(explain)?;
    assert_eq!(raised, edit(&draft, id, "move bridge edge 1 by y: -3mm")?);
    let shape = raised.draft.region(id)?;
    assert!(shape.contains(mm(5)?, mm(-1)?));
    assert!(shape.contains(mm(35)?, mm(-1)?));
    assert!(!shape.contains(mm(1)?, mm(-2)?));
    super::cutouts::close(shape.area()?, 48_999, 49_001)?;
    let cuts = edit(&raised.draft, id, "subdivide edge 1 cuts: 3")?;
    assert_eq!(cuts.draft.region(id)?, shape);
    let shifted = edit(&cuts.draft, id, "move vertex 1 by x: -5mm")?;
    assert!(shifted.draft.region(id)?.contains(mm(-3)?, mm(1)?));
    closed(path(&shifted.draft, id)?);
    Ok(())
}

#[test]
fn changing_a_joined_cut_updates_live_results_and_leaves_a_merged_copy_alone() -> Test {
    let (joined, id) = join(&draw(PAIR)?, SIDES)?;
    let plate = joined
        .preview_images("rectangle plate {x: -5mm y: -5mm width: 50mm height: 20mm}")
        .map_err(explain)?
        .draft;
    let live = make(&plate, "subtract rim: panel from plate")?;
    let rim = select(&live, "rim")?;
    let copy = make(&live, "merge saved: rim")?;
    let saved = select(&copy, "saved")?;
    let split = edit(&copy, id, "subdivide bridge edge 1 cuts: 3")?;
    assert_eq!(split.changed, [id]);
    let changed = edit(&split.draft, id, "move bridge edge 3 by y: 5mm")?;
    assert_eq!(changed.changed, [id, rim]);
    assert!(changed.draft.region(rim)?.contains(mm(17)?, mm(2)?));
    assert!(!changed.draft.region(saved)?.contains(mm(17)?, mm(2)?));
    assert_eq!(changed.draft.region(saved)?, copy.region(saved)?);
    let moved = changed
        .draft
        .move_by(id, mm(-10)?, mm(15)?)
        .map_err(explain)?
        .draft;
    let node = path(&moved, id)?.vertex(9).ok_or("translated cut")?;
    assert_eq!((node.x, node.y), (mm(5)?, mm(20)?));
    let again = edit(&moved, id, "move vertex 9 by y: -5mm")?;
    assert!(again.draft.region(id)?.contains(mm(5)?, mm(16)?));
    Ok(())
}

#[test]
fn hidden_gaps_stay_closed_for_fill_and_invalid_moves_are_atomic() -> Test {
    let (draft, id) = join(&draw(PAIR)?, SIDES)?;
    let gap = edit(&draft, id, "delete bridge edge 1")?;
    assert_eq!(draft.region(id)?, gap.draft.region(id)?);
    assert!(
        gap.draft
            .preview_edge(id, "subdivide bridge edge 1")
            .is_err()
    );
    let back = edit(&gap.draft, id, "restore bridge edge 1")?;
    assert_eq!(back.draft, draft);
    let before = draft.clone();
    for (text, word) in [
        ("subdivide bridge edge 3", "3"),
        ("subdivide edge 1 cuts: 0", "0"),
        ("move vertex 0 by x: 5mm", "0"),
        ("move vertex 500 by y: 2mm", "500"),
        ("move bridge vertex 1 by x: 20mm", "by x: 20mm"),
        ("subdivide edge 1 cuts: 65535", "cuts: 65535"),
        ("move edge 1 by y: 2mm extra", "extra"),
    ] {
        let error = draft
            .preview_edge(id, text)
            .err()
            .ok_or_else(|| format!("accepted {text}"))?;
        assert_eq!(text.get(error.span), Some(word), "{text}");
    }
    assert_eq!(draft, before);
    Ok(())
}

#[test]
fn bridge_edits_keep_untouched_arcs_and_a_new_point_can_bend_a_curve() -> Test {
    let pair = "circle a {radius: 5mm} oval b {x: 30mm width: 20mm height: 10mm}";
    let (draft, id) = join(&draw(pair)?, "connect: a.face & b.face width: 2mm")?;
    let outline = path(&draft, id)?;
    closed(outline);
    assert_eq!(outline.edges().iter().filter(|e| e.bridge).count(), 2);
    let center = mm(5)?;
    let arc = outline
        .edges()
        .iter()
        .find(|e| {
            e.curved()
                && outline
                    .vertex(e.start)
                    .zip(outline.vertex(e.end))
                    .is_some_and(|(a, b)| a.x == b.x && a.x == center)
        })
        .ok_or("left arc")?;
    let split = edit(&draft, id, "subdivide bridge edge 1")?;
    let cut = path(&split.draft, id)?.vertices().last().ok_or("cut")?;
    let moved = edit(
        &split.draft,
        id,
        &format!("move vertex {} by y: -3mm", cut.number),
    )?;
    let before = draft.region(id)?;
    let after = moved.draft.region(id)?;
    assert!(!before.contains(mm(20)?, mm(2)?));
    assert!(after.contains(mm(20)?, mm(2)?));
    assert_eq!(before.spans_at(mm(8)?)?, after.spans_at(mm(8)?)?);
    let curve = edit(&moved.draft, id, &format!("subdivide edge {}", arc.number))?;
    assert_eq!(curve.draft.region(id)?, after);
    let tip = path(&curve.draft, id)?.vertices().last().ok_or("arc cut")?;
    assert_eq!((tip.x, tip.y), (mm(0)?, mm(5)?));
    let bend = edit(
        &curve.draft,
        id,
        &format!("move vertex {} by x: -2mm", tip.number),
    )?;
    assert!(bend.draft.region(id)?.contains(mm(-1)?, mm(5)?));
    assert!(bend.draft.region(id)?.area()?.is_estimate());
    closed(path(&bend.draft, id)?);
    Ok(())
}

#[test]
fn a_hole_in_a_joined_shape_keeps_its_own_editable_boundary() -> Test {
    let draft = draw(
        "square base {width:30mm} square hole {x:5mm y:5mm width:20mm}
        circle dot {x:45mm y:10mm radius:5mm}",
    )?;
    let rim = make(&draft, "subtract rim: hole from base")?;
    let (joined, id) = join(&rim, "connect: rim.face & dot.face width: 2mm")?;
    let outline = path(&joined, id)?;
    closed(outline);
    let top = mm(5)?;
    let right = mm(25)?;
    let wall = outline
        .edges()
        .iter()
        .find(|e| {
            outline
                .vertex(e.start)
                .zip(outline.vertex(e.end))
                .is_some_and(|(a, b)| (a.x, a.y, b.x, b.y) == (top, top, right, top))
        })
        .ok_or("hole wall")?;
    let moved = edit(&joined, id, &format!("move edge {} by y: 5mm", wall.number))?;
    let after = moved.draft.region(id)?;
    assert!(!joined.region(id)?.contains(mm(15)?, mm(7)?));
    assert!(after.contains(mm(15)?, mm(7)?));
    assert!(!after.contains(mm(15)?, mm(12)?));
    super::exact(after.holes()?.area()?, 300)?;
    closed(path(&moved.draft, id)?);
    Ok(())
}

#[test]
fn rotated_bridge_and_existing_subdivision_points_remain_selectable() -> Test {
    let draft = draw("square a {width:10mm} square b {x:30mm y:5mm width:10mm rotate:30deg}")?;
    let split = edit(&draft, select(&draft, "a")?, "subdivide top")?;
    let (joined, id) = join(&split.draft, SIDES)?;
    let outline = path(&joined, id)?;
    closed(outline);
    let point = (mm(5)?, mm(0)?);
    let old = outline
        .vertices()
        .iter()
        .find(|p| (p.x, p.y) == point)
        .ok_or("old cut")?;
    let moved = edit(
        &joined,
        id,
        &format!("move vertex {} by y: 2mm", old.number),
    )?;
    assert!(!moved.draft.region(id)?.contains(mm(5)?, mm(1)?));
    let shifted = edit(&moved.draft, id, "move bridge vertex 1 by y: -2mm")?;
    assert_ne!(moved.draft.region(id)?, shifted.draft.region(id)?);
    closed(path(&shifted.draft, id)?);
    Ok(())
}

#[test]
fn connect_again_from_an_edited_bridge_without_switching_the_pending_pick() -> Test {
    use verity_studio::code::picture_trial::{Connection, PartSelection, ShapePart, Side};
    let (pair, id) = join(&draw(PAIR)?, SIDES)?;
    let split = edit(&pair, id, "subdivide bridge edge 1")?;
    let third = split
        .draft
        .preview_images("square tab {x:10mm y:-30mm width:10mm}")
        .map_err(explain)?
        .draft;
    let tab = select(&third, "tab")?;
    let left = path(&third, id)?
        .edges()
        .iter()
        .find(|e| e.bridge)
        .ok_or("bridge")?;
    let selection = Connection {
        first: PartSelection {
            object: id,
            part: ShapePart::JoinedEdge(left.number),
        },
        second: PartSelection {
            object: tab,
            part: ShapePart::Line(Side::Bottom),
        },
        width: None,
    };
    let preview = third.connect(selection).map_err(explain)?;
    let text = "connect: panel.bridge edge 1 & tab.bottom";
    assert_eq!(preview, third.preview_connect(text).map_err(explain)?);
    let pending = preview.draft;
    assert!(pending.preview_edge(id, "subdivide bridge edge 1").is_err());
    assert!(pending.preview_edge(id, "delete bridge edge 1").is_err());
    let more = edit(&pending, id, "subdivide bridge edge 2")?;
    assert!(!more.bridge_changed);
    let moved = edit(&more.draft, id, "move bridge edge 1 by y: -2mm")?;
    assert!(moved.bridge_changed);
    assert_eq!(third.region(tab)?, moved.draft.region(tab)?);
    let done = moved.draft.confirm_connection(None).map_err(explain)?;
    assert_eq!(done.removed, [tab]);
    let added = edit(&done.draft, id, "subdivide bridge edge 1")?;
    closed(path(&added.draft, id)?);
    let tip = third
        .preview_connect("connect: panel.vertex 9 & tab.bottom right width: 2mm")
        .map_err(explain)?;
    let local = "connect: panel.bridge vertex 5 & tab.bottom right width: 2mm";
    assert_eq!(tip, third.preview_connect(local).map_err(explain)?);
    let drag = edit(&tip.draft, id, "move vertex 9 by x: 1mm")?;
    assert!(drag.bridge_changed);
    assert_eq!(third.region(tab)?, drag.draft.region(tab)?);
    Ok(())
}

#[test]
fn original_cuts_on_a_turned_side_stay_visible_after_confirmation() -> Test {
    for degrees in [1, 17, 30, 45, 60, 90] {
        let draft = draw(&format!(
            "square a {{width:10mm rotate:{degrees}deg}} square b {{x:30mm y:20mm width:10mm}}"
        ))?;
        let (simple, id) = join(&draft, SIDES)?;
        let split = edit(&draft, select(&draft, "a")?, "subdivide top cuts: 3")?;
        let (pinned, _) = join(&split.draft, SIDES)?;
        assert_eq!(
            path(&pinned, id)?.vertices().len(),
            path(&simple, id)?.vertices().len().saturating_add(3),
            "{degrees} degrees"
        );
        closed(path(&pinned, id)?);
    }
    Ok(())
}

#[test]
fn a_vertical_bridge_can_be_split_again_without_reassigning_the_first_cut() -> Test {
    let pair = draw("square a {width:10mm} square b {y:30mm width:10mm}")?;
    let (draft, id) = join(&pair, "connect: a.bottom & b.top")?;
    let first = edit(&draft, id, "subdivide bridge edge 1")?;
    let second = edit(&first.draft, id, "subdivide bridge edge 1")?;
    let outline = path(&second.draft, id)?;
    closed(outline);
    let mid = outline.vertex(9).ok_or("first cut")?;
    let quarter = outline.vertex(10).ok_or("second cut")?;
    assert_eq!((mid.x, mid.y), (mm(0)?, mm(20)?));
    assert_eq!((quarter.x, quarter.y), (mm(0)?, mm(15)?));
    assert_eq!(second.draft.region(id)?, draft.region(id)?);
    let moved = edit(&second.draft, id, "move bridge vertex 6 by x: 3mm")?;
    let shape = moved.draft.region(id)?;
    assert!(!shape.contains(mm(2)?, mm(15)?));
    assert!(shape.contains(mm(2)?, mm(20)?));
    assert_eq!(path(&moved.draft, id)?.vertex(9), Some(mid));
    Ok(())
}
