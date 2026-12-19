//! D14 path editing. Check the actual page positions and filled spans alongside
//! the typed requests. Used by: the curve, point and tangent controls.
use super::{Draft, Test, cutouts::close, draw, exact, explain, make, mm, select};
use verity_document::Identity;
use verity_studio::code::picture_trial::{
    BezierHandles, HandleEnd, HandleMode, JoinedOutline, OutlineEdit, Preview,
};

const BOX: &str = "rectangle box { width:60mm height:30mm fill:blue stroke:red }";
const BEND: &str = "curve edge 1 by y: -6mm";

fn path(draft: &Draft, id: Identity) -> Test<&JoinedOutline> {
    draft
        .joined_outline(id)
        .ok_or_else(|| "missing path".into())
}

fn handles(draft: &Draft, id: Identity, n: u16) -> Test<BezierHandles> {
    path(draft, id)?
        .edge(n)
        .and_then(|e| e.handles)
        .ok_or_else(|| "missing handles".into())
}

fn command(draft: &Draft, id: Identity, text: &str) -> Test<Preview> {
    draft.preview_edge(id, text).map_err(explain)
}

fn arch() -> Test<(Draft, Identity)> {
    let plain = make(&draw(BOX)?, "path: box")?;
    let id = select(&plain, "box")?;
    Ok((command(&plain, id, BEND)?.draft, id))
}

#[test]
fn turn_a_box_edge_into_a_measured_bend_then_straighten_it() -> Test {
    let shapes = draw(BOX)?;
    let id = select(&shapes, "box")?;
    let picture = shapes.picture(id).ok_or("box")?;
    let path_preview = shapes.convert_to_path(id).map_err(explain)?;
    assert_eq!(
        path_preview,
        shapes.preview_boolean("path: @box").map_err(explain)?
    );
    let plain = path_preview.draft;
    assert_eq!(plain.region(id)?, shapes.region(id)?);
    let style = plain
        .compound(id)
        .and_then(|c| c.style.as_ref())
        .ok_or("style")?;
    assert_eq!(style.fill, picture.fill);
    assert_eq!(style.stroke, picture.stroke);
    let button = OutlineEdit::Curve {
        edge: 1,
        bend: Some((mm(0)?, mm(-6)?)),
    };
    let curved = plain.edit_outline(id, button).map_err(explain)?;
    assert_eq!(curved, command(&plain, id, BEND)?);
    assert_eq!(curved.changed, [id]);
    let points = handles(&curved.draft, id, 1)?;
    assert_eq!(points.start, (mm(20)?, mm(-8)?));
    assert_eq!(points.end, (mm(40)?, mm(-8)?));
    let area = curved.draft.region(id)?;
    assert!(area.contains(mm(30)?, mm(-5)?));
    assert!(!area.contains(mm(30)?, mm(-7)?));
    assert!(!area.contains(mm(1)?, mm(-5)?));
    close(area.area()?, 203_995, 204_005)?;
    let reset = command(&curved.draft, id, "straighten edge 1")?;
    assert_eq!(
        reset,
        curved
            .draft
            .edit_outline(id, OutlineEdit::Straighten(1))
            .map_err(explain)?
    );
    assert_eq!(path(&reset.draft, id)?, path(&plain, id)?);
    exact(reset.draft.region(id)?.area()?, 1800)?;
    assert_eq!(
        plain.region(id)?.spans_at(mm(1)?)?,
        reset.draft.region(id)?.spans_at(mm(1)?)?
    );
    Ok(())
}

#[test]
fn independent_handles_allow_an_s_curve_and_move_with_their_anchor() -> Test {
    let (draft, id) = arch()?;
    let text = "move edge 1 end handle to x: 40mm y: 8mm";
    let changed = command(&draft, id, text)?;
    let pick = OutlineEdit::SetHandle {
        edge: 1,
        end: HandleEnd::End,
        point: (mm(40)?, mm(8)?),
    };
    assert_eq!(changed, draft.edit_outline(id, pick).map_err(explain)?);
    let step = OutlineEdit::MoveHandle {
        edge: 1,
        end: HandleEnd::End,
        delta: (mm(0)?, mm(16)?),
    };
    assert_eq!(changed, draft.edit_outline(id, step).map_err(explain)?);
    assert_eq!(
        changed,
        command(&draft, id, "move edge 1 end handle by y: 16mm")?
    );
    let shape = changed.draft.region(id)?;
    assert!(shape.contains(mm(15)?, mm(-2)?));
    assert!(!shape.contains(mm(45)?, mm(2)?));
    assert!(shape.contains(mm(45)?, mm(3)?));
    assert_eq!(shape.spans_at(mm(0)?)?, [(mm(0)?, mm(30)?)]);
    let shifted = command(&changed.draft, id, "move vertex 1 by x: 2mm")?;
    let controls = handles(&shifted.draft, id, 1)?;
    assert_eq!(controls.start, (mm(22)?, mm(-8)?));
    assert_eq!(controls.end, (mm(40)?, mm(8)?));
    let moved = shifted
        .draft
        .move_by(id, mm(-5)?, mm(10)?)
        .map_err(explain)?;
    let controls = handles(&moved.draft, id, 1)?;
    assert_eq!(controls.start, (mm(17)?, mm(2)?));
    assert_eq!(controls.end, (mm(35)?, mm(18)?));
    assert!(moved.draft.region(id)?.contains(mm(10)?, mm(8)?));
    Ok(())
}

#[test]
fn subdivision_keeps_the_cubic_and_aligned_handles_keep_separate_lengths() -> Test {
    let (arch, id) = arch()?;
    let split = command(&arch, id, "subdivide edge 1")?.draft;
    assert_eq!(split.region(id)?, arch.region(id)?);
    let midpoint = path(&split, id)?.vertex(5).ok_or("midpoint")?;
    assert_eq!((midpoint.x, midpoint.y), (mm(30)?, mm(-6)?));
    assert_eq!(midpoint.mode, HandleMode::Aligned);
    let first = handles(&split, id, 1)?;
    let second = handles(&split, id, 5)?;
    assert_eq!(first.end, (mm(20)?, mm(-6)?));
    assert_eq!(second.start, (mm(40)?, mm(-6)?));
    let turn = command(&split, id, "move edge 1 end handle to x:30mm y:-11mm")?.draft;
    assert_eq!(handles(&turn, id, 5)?.start, (mm(30)?, mm(4)?));
    let linked = command(&turn, id, "handles vertex 5: mirrored")?;
    let snap = OutlineEdit::Handles {
        vertex: 5,
        mode: HandleMode::Mirrored,
    };
    assert_eq!(linked, turn.edit_outline(id, snap).map_err(explain)?);
    assert_eq!(handles(&linked.draft, id, 5)?.start, (mm(30)?, mm(-1)?));
    let moved = command(&linked.draft, id, "move edge 5 start handle by x:1mm")?.draft;
    assert_eq!(handles(&moved, id, 1)?.end, (mm(29)?, mm(-11)?));
    let free = command(&moved, id, "handles vertex 5: free")?.draft;
    let dragged = command(&free, id, "move edge 5 start handle by x:3mm")?;
    assert_eq!(handles(&dragged.draft, id, 1)?, handles(&free, id, 1)?);
    Ok(())
}

#[test]
fn automatic_and_vector_handles_track_the_neighborhood_until_dragged() -> Test {
    let plain = make(&draw(BOX)?, "path: box")?;
    let id = select(&plain, "box")?;
    let split = command(&plain, id, "subdivide edge 1")?.draft;
    let auto = command(&split, id, "handles vertex 5: auto")?.draft;
    assert_eq!(handles(&auto, id, 1)?.end, (mm(20)?, mm(0)?));
    let raised = command(&auto, id, "move vertex 5 by y: -9mm")?.draft;
    let left = handles(&raised, id, 1)?;
    let right = handles(&raised, id, 5)?;
    assert_eq!((left.end.1, right.start.1), (mm(-9)?, mm(-9)?));
    assert!(left.end.0 < mm(20)? && right.start.0 > mm(40)?);
    let manual = command(&raised, id, "move edge 1 end handle by y: -3mm")?.draft;
    assert_eq!(
        path(&manual, id)?.vertex(5).ok_or("join")?.mode,
        HandleMode::Aligned
    );
    assert!(handles(&manual, id, 5)?.start.1 > mm(-9)?);
    let vector = command(&raised, id, "handles vertex 5: vector")?.draft;
    assert_eq!(handles(&vector, id, 1)?.end, (mm(20)?, mm(-6)?));
    let moved = command(&vector, id, "move vertex 1 by y: 3mm")?.draft;
    assert_eq!(handles(&moved, id, 1)?.end, (mm(20)?, mm(-5)?));
    let free = command(&moved, id, "move edge 1 end handle by x: 2mm")?.draft;
    assert_eq!(
        path(&free, id)?.vertex(5).ok_or("join")?.mode,
        HandleMode::Free
    );
    assert_eq!(handles(&free, id, 5)?, handles(&moved, id, 5)?);
    Ok(())
}

#[test]
fn a_live_boolean_follows_a_curved_cutter_and_apply_keeps_real_handles() -> Test {
    let (arch, id) = arch()?;
    let base = arch
        .preview_images("rectangle plate {x:-10mm y:-15mm width:80mm height:60mm}")
        .map_err(explain)?
        .draft;
    let live = make(&base, "subtract frame: box from plate")?;
    let frame = select(&live, "frame")?;
    let copy = make(&live, "merge copy: frame")?;
    let saved = select(&copy, "copy")?;
    let handle = command(&copy, id, "move edge 1 start handle by y: -8mm")?;
    assert_eq!(handle.changed, [id, frame]);
    assert!(handle.draft.region(saved)?.contains(mm(30)?, mm(-7)?));
    assert!(!handle.draft.region(frame)?.contains(mm(30)?, mm(-7)?));
    let applied = make(&handle.draft, "apply: frame")?;
    let inner = path(&applied, frame)?;
    assert!(
        inner
            .edges()
            .iter()
            .filter(|e| e.cut && e.handles.is_some())
            .count()
            >= 2
    );
    assert!(inner.edges().len() < 12);
    let drag = command(&applied, frame, "move cut edge 1 start handle by x: 2mm")?;
    assert_eq!(drag.changed, [frame]);
    assert_ne!(drag.draft.region(frame)?, applied.region(frame)?);
    let straight = command(&drag.draft, id, "straighten edge 1")?;
    assert_eq!(straight.changed, [id]);
    assert_eq!(drag.draft.region(frame)?, straight.draft.region(frame)?);
    Ok(())
}

#[test]
fn a_bridge_can_be_bent_split_and_straightened_one_piece_at_a_time() -> Test {
    let shapes = draw("square a {width:10mm} square b {width:10mm x:40mm}")?;
    let pending = shapes
        .preview_connect("connect: a.right & b.left")
        .map_err(explain)?;
    let joined = pending
        .draft
        .confirm_connection(Some("panel"))
        .map_err(explain)?
        .draft;
    let id = select(&joined, "panel")?;
    let raised = command(&joined, id, "curve bridge edge 1 by y: -6mm")?.draft;
    assert!(raised.region(id)?.contains(mm(25)?, mm(-5)?));
    let split = command(&raised, id, "subdivide bridge edge 1 cuts: 2")?.draft;
    let outline = path(&split, id)?;
    assert_eq!(
        outline
            .edges()
            .iter()
            .filter(|e| e.bridge && e.handles.is_some())
            .count(),
        3
    );
    assert_eq!(raised.region(id)?, split.region(id)?);
    let straight = command(&split, id, "straighten bridge edge 3")?.draft;
    assert!(!straight.region(id)?.contains(mm(25)?, mm(-6)?));
    let copied = make(&straight, "merge copy: panel")?;
    let copy = select(&copied, "copy")?;
    assert_eq!(path(&copied, copy)?, path(&straight, id)?);
    let drag = command(&copied, copy, "move bridge edge 1 start handle by x: 1mm")?;
    assert_eq!(drag.changed, [copy]);
    Ok(())
}

#[test]
fn a_circle_cut_can_be_given_bezier_handles_or_a_straight_side() -> Test {
    let basic = draw("square base { width:40mm } circle cutter {x:10mm y:10mm radius:10mm}")?;
    let live = make(&basic, "subtract panel: cutter from base")?;
    let draft = make(&live, "apply: panel")?;
    let id = select(&draft, "panel")?;
    let converted = command(&draft, id, "curve cut edge 1")?.draft;
    let first = path(&converted, id)?
        .edges()
        .iter()
        .find(|e| e.cut)
        .ok_or("cut arc")?;
    let controls = handles(&converted, id, first.number)?;
    assert_eq!((controls.start.1, controls.end.1), (mm(10)?, mm(30)?));
    let moved = command(&converted, id, "move cut edge 1 start handle by x: -4mm")?;
    assert!(!moved.draft.region(id)?.contains(mm(9)?, mm(20)?));
    let flat = command(&moved.draft, id, "straighten cut edge 1")?.draft;
    assert_eq!(
        flat.region(id)?.spans_at(mm(20)?)?,
        [(mm(0)?, mm(20)?), (mm(30)?, mm(40)?)]
    );
    assert!(flat.region(id)?.contains(mm(15)?, mm(20)?));
    Ok(())
}

#[test]
fn invalid_handle_edits_point_to_the_problem_and_leave_the_draft_unchanged() -> Test {
    let (arch, id) = arch()?;
    let split = command(&arch, id, "subdivide edge 1")?.draft;
    let before = split.clone();
    for (text, bad) in [
        (
            "move edge 1 end handle to x: 30mm y: -6mm",
            "end handle to x: 30mm y: -6mm",
        ),
        ("move edge 1 start handle by x: 1mm x: 2mm", "x"),
        ("move edge 2 end handle by y: 5mm", "end handle by y: 5mm"),
        ("curve edge 1", "curve"),
        ("straighten edge 2", "straighten"),
        ("handles vertex 5: unknown", "unknown"),
        ("curve edge 2 by z: 3mm", "z"),
    ] {
        let error = split
            .preview_edge(id, text)
            .err()
            .ok_or_else(|| format!("accepted {text}"))?;
        assert_eq!(text.get(error.span), Some(bad), "{text}");
    }
    assert_eq!(split, before);
    let gap = command(&split, id, "delete edge 1")?;
    assert!(
        gap.draft
            .preview_edge(id, "move edge 1 end handle by y: 2mm")
            .is_err()
    );
    assert_eq!(command(&gap.draft, id, "restore edge 1")?.draft, split);
    Ok(())
}

#[test]
fn conversion_preserves_existing_sources_and_refuses_to_discard_relationships() -> Test {
    let source = draw("square a {width:10mm} square b {x:5mm width:10mm}")?;
    let a = select(&source, "a")?;
    let linked = source
        .preview_link("Link.Size: a & b")
        .map_err(explain)?
        .draft;
    assert!(linked.convert_to_path(a).is_err());
    assert!(linked.preview_boolean("path: b").is_err());
    let locked = source
        .preview_text(a, "width:10mm locked")
        .map_err(explain)?
        .draft;
    assert!(locked.convert_to_path(a).is_err());
    let live = make(&source, "combine badge: a & b")?;
    let badge = select(&live, "badge")?;
    let path = make(&live, "path: a")?;
    let curved = command(&path, a, "curve edge 1")?;
    assert_eq!(curved.changed, [a, badge]);
    assert!(curved.draft.region(badge)?.contains(mm(5)?, mm(-1)?));
    let straight = command(&curved.draft, a, "straighten edge 1")?;
    assert_eq!(straight.changed, [a, badge]);
    assert!(!straight.draft.region(badge)?.contains(mm(5)?, mm(-1)?));
    Ok(())
}

#[test]
fn an_off_center_split_preserves_both_control_pairs_and_the_original_fill() -> Test {
    let (draft, id) = arch()?;
    let split = command(&draft, id, "subdivide edge 1 at 25%")?;
    let control = OutlineEdit::InsertVertex {
        edge: 1,
        numerator: 1,
        denominator: 4,
    };
    assert_eq!(draft.edit_outline(id, control).map_err(explain)?, split);
    assert_eq!(draft.region(id)?, split.draft.region(id)?);
    let point = path(&split.draft, id)?.vertex(5).ok_or("quarter")?;
    assert_eq!(point.x, mm(15)?);
    assert_eq!(point.y.plus(point.y).map_err(|_| "height")?, mm(-9)?);
    let left = handles(&split.draft, id, 1)?;
    let right = handles(&split.draft, id, 5)?;
    assert_eq!(left.start, (mm(5)?, mm(-2)?));
    assert_eq!(right.end, (mm(45)?, mm(-6)?));
    assert_eq!(left.end.0, mm(10)?);
    assert_eq!(right.start.0, mm(30)?);
    let next = command(&split.draft, id, "subdivide edge 5 at: 12.5%")?;
    assert_eq!(path(&next.draft, id)?.vertex(5), Some(point));
    let opened = command(&next.draft, id, "handles vertex 6: free")?;
    assert_eq!(draft.region(id)?, opened.draft.region(id)?);
    for text in [
        "subdivide edge 1 at 100%",
        "subdivide edge 1 at 0%",
        "subdivide edge 1 at 1.234%",
        "subdivide edge 1 at 20",
    ] {
        assert!(draft.preview_edge(id, text).is_err(), "{text}");
    }
    Ok(())
}
