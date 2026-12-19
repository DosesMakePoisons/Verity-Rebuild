//! Rotation about a shape's placement center, before combining its filled outline.
//! Used by: D14 live and independent result comparisons.
use super::{Test, cutouts::close, draw, edit, exact, explain, make, mm, refused, select};
use verity_document::fixtures::length;
use verity_numbers::angle::Angle;
use verity_studio::code::picture_trial::{Edit, Property, Region};

const PLATE: &str = "rectangle plate { width: 60mm height: 60mm }
    oval cutter { x: 10mm y: 25mm width: 40mm height: 10mm }";
const CUT: &str = "subtract panel: cutter from plate";

#[test]
fn the_rotation_control_and_docket_turn_the_live_hole_together() -> Test {
    let draft = make(&draw(PLATE)?, CUT)?;
    let cutter = select(&draft, "cutter")?;
    let panel = select(&draft, "panel")?;
    let plate = select(&draft, "plate")?;
    let before = draft.region(panel)?;
    assert_eq!(
        before.spans_at(mm(30)?)?,
        [(mm(0)?, mm(10)?), (mm(50)?, mm(60)?)]
    );
    let angle = Angle::new(45_000_000_000).map_err(|_| "angle")?;
    let gesture = draft
        .preview(cutter, &[Edit::Set(Property::Rotate(angle))])
        .map_err(explain)?;
    let typed = draft
        .preview_text(cutter, "rotate: 45deg")
        .map_err(explain)?;
    assert_eq!(gesture, typed);
    assert_eq!(typed.changed, [cutter, panel]);
    assert_eq!(draft.picture(plate), typed.draft.picture(plate));
    let turned = typed.draft.region(panel)?;
    assert!(!turned.contains(mm(30)?, mm(30)?));
    assert!(!turned.contains(mm(40)?, mm(40)?));
    assert!(turned.contains(mm(40)?, mm(20)?));
    assert!(turned.contains(mm(47)?, mm(30)?));
    close(turned.area()?, 328_580, 328_590)?;
    let holes = typed.draft.query_holes("holes in panel").map_err(explain)?;
    close(holes.area()?, 31_412, 31_420)?;
    assert!(holes.contains(mm(40)?, mm(40)?));
    assert!(!holes.contains(mm(40)?, mm(20)?));
    let reversed = edit(&typed.draft, cutter, "rotate: -45°")?;
    assert!(!reversed.region(panel)?.contains(mm(40)?, mm(20)?));
    assert!(reversed.region(panel)?.contains(mm(40)?, mm(40)?));
    let vertical = edit(&reversed, cutter, "rotate: 90deg")?;
    assert_eq!(
        vertical.region(panel)?.spans_at(mm(30)?)?,
        [(mm(0)?, mm(25)?), (mm(35)?, mm(60)?)]
    );
    let restored = edit(&vertical, cutter, "rotate: 0deg")?;
    assert_eq!(restored, draft);
    Ok(())
}

fn check_rows(shape: &Region) -> Test {
    let step = length(1)?;
    for row in -5..=60 {
        let y = mm(row)?;
        let spans = shape.spans_at(y)?;
        for &(left, right) in &spans {
            assert!(shape.contains(left, y));
            assert!(!shape.contains(right, y));
            assert!(shape.contains(right.minus(step).map_err(|_| "end")?, y));
            assert!(!shape.contains(left.minus(step).map_err(|_| "start")?, y));
        }
        for col in -5..=60 {
            let x = mm(col)?;
            assert_eq!(
                shape.contains(x, y),
                spans.iter().any(|&(a, b)| a <= x && x < b)
            );
        }
    }
    Ok(())
}

#[test]
fn a_linked_rotation_updates_a_chain_but_the_merged_hole_stays_put() -> Test {
    let draft = draw(&format!(
        "{PLATE} square handle {{x: 26mm y: 26mm width: 8mm}}"
    ))?;
    let pair = draft
        .preview_link("Link.Rotate: cutter & handle")
        .map_err(explain)?
        .draft;
    let cut = make(&pair, CUT)?;
    let live = make(&cut, "combine badge: panel & handle")?;
    let handle = select(&live, "handle")?;
    let badge = select(&live, "badge")?;
    let panel = select(&live, "panel")?;
    let cutter = select(&live, "cutter")?;
    let turned = edit(&live, handle, "rotate: 22.5deg")?;
    let result = turned.region(badge)?;
    assert!(result.contains(mm(30)?, mm(30)?));
    assert!(!result.contains(mm(45)?, mm(36)?));
    assert!(live.region(badge)?.contains(mm(45)?, mm(36)?));
    assert_eq!(turned, edit(&live, cutter, "rotate: 22.5deg")?);
    check_rows(&result)?;
    let kept = make(&turned, "merge copy: panel")?;
    let copy = select(&kept, "copy")?;
    let changed = edit(&kept, cutter, "rotate: 90deg")?;
    assert!(changed.region(panel)?.contains(mm(45)?, mm(36)?));
    assert!(!changed.region(copy)?.contains(mm(45)?, mm(36)?));
    let moved = changed.move_by(copy, mm(-5)?, mm(-5)?).map_err(explain)?;
    let frozen = moved.draft.region(copy)?;
    assert!(!frozen.contains(mm(40)?, mm(31)?));
    assert!(frozen.contains(mm(40)?, mm(19)?));
    check_rows(&frozen)?;
    Ok(())
}

#[test]
fn all_four_operations_use_the_two_turned_outlines() -> Test {
    let shapes = draw(
        "rectangle bar {x: 10mm y: 25mm width: 40mm height: 10mm rotate: 45deg}
        oval oval1 {x: 10mm y: 25mm width: 40mm height: 10mm rotate: -45deg}",
    )?;
    let points = [(30, 30), (40, 40), (40, 20), (45, 30)];
    for (source, expected) in [
        ("combine result: bar & oval1", [true, true, true, false]),
        ("intersect result: bar & oval1", [true, false, false, false]),
        ("exclude result: bar & oval1", [false, true, true, false]),
        (
            "subtract result: @oval1 from bar",
            [false, true, false, false],
        ),
    ] {
        let draft = make(&shapes, source)?;
        let region = draft.region(select(&draft, "result")?)?;
        for ((x, y), inside) in points.into_iter().zip(expected) {
            assert_eq!(
                region.contains(mm(x)?, mm(y)?),
                inside,
                "{source} at {x},{y}"
            );
        }
        check_rows(&region)?;
    }
    Ok(())
}

#[test]
fn a_quarter_turn_keeps_box_measurements_exact_and_circles_stay_round() -> Test {
    let draft = draw(
        "rectangle bar {x: 10mm y: 25mm width: 40mm height: 10mm rotate: 90deg}
        circle dot {x: 20mm y: 20mm radius: 10mm}",
    )?;
    let bar = select(&draft, "bar")?;
    let dot = select(&draft, "dot")?;
    let region = draft.region(bar)?;
    exact(region.area()?, 400)?;
    assert_eq!(region.spans_at(mm(12)?)?, [(mm(25)?, mm(35)?)]);
    assert_eq!(region, edit(&draft, bar, "rotate: -90deg")?.region(bar)?);
    let live = make(&draft, "intersect lens: bar & dot")?;
    let lens = select(&live, "lens")?;
    let turned = edit(&live, dot, "rotate: 127.123456789deg")?;
    assert_eq!(turned.region(lens)?, live.region(lens)?);
    Ok(())
}

#[test]
fn rounded_corners_and_a_subdivided_notch_follow_the_turn() -> Test {
    let draft = draw(
        "square cutter {x: 15mm y: 15mm width: 30mm corner: 3mm}
        rectangle plate {width: 60mm height: 60mm}",
    )?;
    let cutter = select(&draft, "cutter")?;
    let live = make(&draft, CUT)?;
    let panel = select(&live, "panel")?;
    let diagonal = edit(&live, cutter, "rotate: 45deg")?;
    let shape = diagonal.region(panel)?;
    assert!(shape.contains(mm(30)?, mm(9)?));
    assert!(!shape.contains(mm(30)?, mm(11)?));
    close(shape.area()?, 270_755, 270_795)?;
    check_rows(&shape)?;
    let split = live
        .preview_edge(cutter, "subdivide top")
        .map_err(explain)?
        .draft;
    let notch = split
        .preview_edge(cutter, "move top vertex 1 by y: 10mm")
        .map_err(explain)?
        .draft;
    let turned = edit(&notch, cutter, "rotate: 90deg")?;
    let cut = turned.region(panel)?;
    assert!(cut.contains(mm(40)?, mm(30)?));
    assert!(!cut.contains(mm(30)?, mm(20)?));
    assert!(!cut.contains(mm(34)?, mm(30)?));
    let oblique = edit(&turned, cutter, "rotate: -32.75deg")?;
    check_rows(&oblique.region(panel)?)?;
    assert_eq!(notch, edit(&oblique, cutter, "rotate: 360deg")?);
    Ok(())
}

#[test]
fn a_turn_beyond_the_grid_refuses_the_whole_edit_at_the_angle() -> Test {
    let original = draw("rectangle bar { width: 2mm height: 30mm } square tile {}")?;
    let id = select(&original, "bar")?;
    let moved = original
        .move_by(id, length(9_007_199_254_000_000)?, mm(0)?)
        .map_err(explain)?;
    let draft = make(&moved.draft, "combine pair: bar & tile")?;
    let before = draft.clone();
    let text = "fill: red rotate: 90deg";
    let error = refused(&draft, id, text)?;
    assert_eq!(text.get(error.span), Some("90deg"));
    assert_eq!(before, draft);
    Ok(())
}

#[test]
fn subdivision_alone_preserves_a_slanted_cut_until_a_vertex_moves() -> Test {
    let shapes = draw(
        "rectangle plate {width: 60mm height: 60mm}
        rectangle cutter {x: 15mm y: 20mm width: 30mm height: 20mm rotate: 33.75deg}",
    )?;
    let live = make(&shapes, CUT)?;
    let panel = select(&live, "panel")?;
    let cutter = select(&live, "cutter")?;
    let split = live
        .preview_edge(cutter, "subdivide top cuts: 6")
        .map_err(explain)?;
    assert_eq!(split.changed, [cutter]);
    assert_eq!(split.draft.region(panel)?, live.region(panel)?);
    let moved = split
        .draft
        .preview_edge(cutter, "move top vertex 2 by y: 3mm")
        .map_err(explain)?;
    assert_eq!(moved.changed, [cutter, panel]);
    assert!(
        moved.draft.region(panel)?.area()?.square_steps()
            > live.region(panel)?.area()?.square_steps()
    );
    check_rows(&moved.draft.region(panel)?)?;
    Ok(())
}

#[test]
fn an_off_center_cut_opens_to_the_edge_and_closes_again() -> Test {
    let shapes = draw(
        "rectangle plate {width: 60mm height: 40mm}
        oval cutter {x: -7mm y: 12mm width: 30mm height: 6mm rotate: 90deg}",
    )?;
    let prompt = "subtract panel: @";
    let list = shapes
        .reference_menu(prompt, prompt.len(), None)
        .ok_or("menu")?;
    assert!(list.choices.iter().any(|entry| entry.insert == "@cutter"));
    let live = make(&shapes, CUT)?;
    let cutter = select(&live, "cutter")?;
    let panel = select(&live, "panel")?;
    let upright = edit(&live, cutter, "y: 15mm")?;
    let hole = upright.query_holes("holes in panel").map_err(explain)?;
    assert!(hole.contains(mm(8)?, mm(18)?));
    let open = edit(&upright, cutter, "rotate: 30deg")?;
    assert!(
        open.query_holes("holes in panel")
            .map_err(explain)?
            .bounds()
            .is_none()
    );
    let shape = open.region(panel)?;
    assert!(!shape.contains(mm(0)?, mm(13)?));
    assert!(!shape.contains(mm(8)?, mm(18)?));
    assert!(shape.contains(mm(8)?, mm(7)?));
    assert!(shape.area()?.square_steps() > upright.region(panel)?.area()?.square_steps());
    check_rows(&shape)?;
    let closed = edit(&open, cutter, "rotate: 90deg")?;
    assert_eq!(closed, upright);
    Ok(())
}
