//! True outline membership is independent of the sampled area preview.
use super::{Area, Boolean, Combination, Test, draw, edit, explain, make, mm, select};
use verity_studio::code::picture_trial::{EdgeEdit, Side};

const PANEL: &str = "rectangle plate { width: 60mm height: 40mm }
circle hole { x: 20mm y: 10mm radius: 10mm }";

pub(super) fn close(area: Area, low: u128, high: u128) -> Test {
    assert!(area.is_estimate());
    let shown = area.square_mm()?;
    let hundredths = shown
        .numerator
        .checked_mul(100)
        .and_then(|n| n.checked_div(shown.denominator))
        .ok_or("area")?;
    assert!(
        (low..=high).contains(&hundredths),
        "{hundredths} hundredths of a square millimetre"
    );
    Ok(())
}

#[test]
fn a_circle_cuts_a_round_hole_and_leaves_the_corners_intact() -> Test {
    let draft = draw(PANEL)?;
    let first = select(&draft, "plate")?;
    let second = select(&draft, "hole")?;
    let cut = draft
        .preview_boolean("subtract panel: hole from plate")
        .map_err(explain)?;
    let visual = draft
        .combine(
            "panel",
            Combination {
                operation: Boolean::Subtract,
                first,
                second,
            },
        )
        .map_err(explain)?;
    assert_eq!(cut, visual);
    let id = select(&cut.draft, "panel")?;
    let panel = cut.draft.region(id)?;
    assert!(!panel.contains(mm(30)?, mm(20)?));
    assert!(panel.contains(mm(21)?, mm(11)?));
    assert!(panel.contains(mm(39)?, mm(29)?));
    assert!(!panel.contains(mm(36)?, mm(27)?));
    close(panel.area()?, 208_580, 208_590)?;
    let holes = cut.draft.query_holes("holes in panel").map_err(explain)?;
    close(holes.area()?, 31412, 31420)?;
    assert!(holes.contains(mm(30)?, mm(20)?));
    assert!(!holes.contains(mm(21)?, mm(11)?));
    let space = cut
        .draft
        .query_space("negative space in plate: panel")
        .map_err(explain)?;
    assert!(space.empty.is_estimate());
    assert!(!space.total.is_estimate());
    assert_eq!(space.empty, holes.area()?);
    Ok(())
}

#[test]
fn the_cut_follows_its_circle_and_a_merged_copy_keeps_its_own_outline() -> Test {
    let live = make(&draw(PANEL)?, "subtract panel: @hole from plate")?;
    let draft = make(&live, "merge print: panel")?;
    let hole = select(&draft, "hole")?;
    let panel = select(&draft, "panel")?;
    let print = select(&draft, "print")?;
    let slide = draft.move_by(hole, mm(35)?, mm(0)?).map_err(explain)?;
    assert_eq!(slide.changed, [hole, panel]);
    assert!(slide.draft.region(panel)?.contains(mm(30)?, mm(20)?));
    assert!(!slide.draft.region(print)?.contains(mm(30)?, mm(20)?));
    assert!(
        slide
            .draft
            .query_holes("holes in panel")
            .map_err(explain)?
            .bounds()
            .is_none()
    );
    let shift = slide
        .draft
        .move_by(print, mm(-40)?, mm(10)?)
        .map_err(explain)?;
    let shifted = shift.draft.region(print)?;
    assert!(!shifted.contains(mm(-10)?, mm(30)?));
    assert!(shifted.contains(mm(-19)?, mm(21)?));
    let oval = edit(&draft, hole, "width & !height: 30mm")?;
    close(oval.region(panel)?.area()?, 192_870, 192_882)?;
    Ok(())
}

#[test]
fn a_subdivided_edge_supplies_the_actual_fill_even_with_a_stroke_gap() -> Test {
    let draft = draw("square tool {width: 30mm} rectangle plate {width: 50mm height: 50mm}")?;
    let tool = select(&draft, "tool")?;
    let live = make(&draft, "subtract cut: tool from plate")?;
    let id = select(&live, "cut")?;
    let split = live
        .preview_edge(tool, "subdivide top")
        .map_err(explain)?
        .draft;
    assert_eq!(split.region(id)?, live.region(id)?);
    let moved = split
        .preview_edge(tool, "move top vertex 1 by y: 10mm")
        .map_err(explain)?;
    assert_eq!(moved.changed, [tool, id]);
    let cut = moved.draft.region(id)?;
    assert!(cut.contains(mm(15)?, mm(9)?));
    assert!(!cut.contains(mm(15)?, mm(11)?));
    assert!(!cut.contains(mm(2)?, mm(2)?));
    close(cut.area()?, 174_999, 175_001)?;
    let gap = moved
        .draft
        .edit_edge(tool, Side::Top, EdgeEdit::DeleteSegment(1))
        .map_err(explain)?;
    assert_eq!(gap.draft.region(id)?, cut);
    let bigger = edit(&moved.draft, tool, "width: 45mm")?;
    assert!(bigger.region(id)?.contains(mm(22)?, mm(14)?));
    Ok(())
}

#[test]
fn all_four_operations_follow_an_oval_and_a_circle_even_between_sample_rows() -> Test {
    use verity_document::fixtures::length;
    let draft = draw(
        "oval badge {x: -20mm y: -10mm width: 40mm height: 20mm}
        circle dot { x: 5mm y: -10mm radius: 10mm }",
    )?;
    let a = select(&draft, "badge")?;
    let b = select(&draft, "dot")?;
    let oval = draft.region(a)?;
    let bounds = oval.bounds().ok_or("oval bounds")?;
    assert_eq!(
        (bounds.left, bounds.top, bounds.right, bounds.bottom),
        (mm(-20)?, mm(-10)?, mm(20)?, mm(10)?)
    );
    close(oval.area()?, 62_828, 62_838)?;
    assert!(!oval.contains(mm(-19)?, mm(-9)?));
    let just_inside = mm(20)?.minus(length(1)?).map_err(|_| "one step")?;
    assert!(oval.contains(just_inside, mm(0)?));
    let points = [(-15, 0), (10, 0), (22, 0), (18, 8)];
    for (text, expected) in [
        ("combine result: badge & dot", [true, true, true, true]),
        ("intersect result: badge & dot", [false, true, false, false]),
        ("exclude result: badge & dot", [true, false, true, true]),
        (
            "subtract result: dot from badge",
            [true, false, false, false],
        ),
    ] {
        let preview = make(&draft, text)?;
        let shape = preview.region(select(&preview, "result")?)?;
        for ((x, y), answer) in points.into_iter().zip(expected) {
            assert_eq!(shape.contains(mm(x)?, mm(y)?), answer, "{text} at {x}, {y}");
        }
    }
    let gap = draft.clearance(a, b)?;
    assert!(gap.estimated);
    assert_eq!(gap.distance, Some(mm(0)?));
    Ok(())
}

#[test]
fn a_moved_segment_and_rounded_corners_both_change_a_boolean() -> Test {
    let draft = draw(
        "rectangle plate {x: -10mm y: -10mm width: 60mm height: 60mm}
        square stamp {width: 30mm corner: 3mm}",
    )?;
    let stamp = select(&draft, "stamp")?;
    let live = make(&draft, "subtract frame: stamp from plate")?;
    let frame = select(&live, "frame")?;
    let result = live.region(frame)?;
    assert!(result.contains(mm(0)?, mm(0)?));
    assert!(!result.contains(mm(3)?, mm(2)?));
    assert!(result.contains(mm(31)?, mm(15)?));
    let split = live
        .preview_edge(stamp, "subdivide right cuts: 2")
        .map_err(explain)?
        .draft;
    let moved = split
        .preview_edge(stamp, "move right segment 2 by x: 5mm")
        .map_err(explain)?
        .draft;
    let shape = moved.region(frame)?;
    assert!(!shape.contains(mm(34)?, mm(15)?));
    assert!(shape.contains(mm(34)?, mm(5)?));
    assert!(shape.contains(mm(1)?, mm(0)?));
    assert!(!shape.contains(mm(10)?, mm(10)?));
    let restored = moved
        .preview_edge(stamp, "reset right")
        .map_err(explain)?
        .draft;
    assert_eq!(restored.region(frame)?, result);
    Ok(())
}

#[test]
fn a_large_ellipse_compares_both_axes_without_overflow() -> Test {
    use verity_document::fixtures::length;
    use verity_studio::code::picture_trial::{Edit, Property, ShapeKind};
    let blank = super::super::empty()?;
    let preview = blank
        .create_shape(
            "wide",
            ShapeKind::Ellipse,
            &[
                Edit::Set(Property::Width(length(8_000_000_000_000_000)?)),
                Edit::Set(Property::Height(length(6_000_000_000_000_000)?)),
            ],
        )
        .map_err(explain)?;
    let shape = preview.draft.region(select(&preview.draft, "wide")?)?;
    let y = length(5_400_000_000_000_000)?;
    assert!(shape.contains(length(6_399_999_999_999_999)?, y));
    assert!(!shape.contains(length(6_400_000_000_000_001)?, y));
    assert!(shape.area()?.is_estimate());
    Ok(())
}

#[test]
fn zero_gap_and_nonzero_overlap_stay_distinct_on_curved_edges() -> Test {
    let draft = draw("circle a {radius: 10mm} circle b {x:20mm radius:10mm}")?;
    let gap = draft.query_gap("gap between a & b").map_err(explain)?;
    assert!(gap.estimated);
    assert_eq!(gap.distance, Some(mm(0)?));
    assert_eq!(gap.overlap.square_steps(), 0);
    let b = select(&draft, "b")?;
    let touch = make(&draft, "intersect shared: a & b")?;
    let shared = select(&touch, "shared")?;
    assert!(touch.region(shared)?.bounds().is_none());
    let overlap = edit(&touch, b, "x: 19mm")?;
    assert!(overlap.region(shared)?.area()?.square_steps() > 0);
    let apart = edit(&touch, b, "x: 21mm")?;
    assert_eq!(
        apart
            .query_gap("gap between a & b")
            .map_err(explain)?
            .distance,
        Some(mm(1)?)
    );
    Ok(())
}

#[test]
fn cutting_the_panel_gives_the_circle_chords_at_each_requested_height() -> Test {
    let draft = make(&draw(PANEL)?, "subtract panel: hole from plate")?;
    let panel = draft.region(select(&draft, "panel")?)?;
    assert_eq!(
        panel.spans_at(mm(20)?)?,
        [(mm(0)?, mm(20)?), (mm(40)?, mm(60)?)]
    );
    assert_eq!(
        panel.spans_at(mm(14)?)?,
        [(mm(0)?, mm(22)?), (mm(38)?, mm(60)?)]
    );
    assert_eq!(panel.spans_at(mm(26)?)?, panel.spans_at(mm(14)?)?);
    assert_eq!(panel.spans_at(mm(9)?)?, [(mm(0)?, mm(60)?)]);
    assert!(panel.spans_at(mm(40)?)?.is_empty());
    Ok(())
}

#[test]
fn cut_spans_and_point_queries_agree_after_nested_booleans_and_movement() -> Test {
    use verity_document::fixtures::length;
    let start = draw(
        "square tile { width: 30mm corner: 2mm }
        oval center { x: 5mm y: 2mm width: 20mm height: 25mm }
        circle dot {x: 10mm y: -2mm radius: 4mm}",
    )?;
    let tile = select(&start, "tile")?;
    let split = start
        .preview_edge(tile, "subdivide top")
        .map_err(explain)?
        .draft;
    let moved = split
        .preview_edge(tile, "move top vertex 1 by y: 6mm")
        .map_err(explain)?
        .draft;
    let ring = make(&moved, "subtract ring: center from tile")?;
    let live = make(&ring, "exclude sign: dot & ring")?;
    let copy = make(&live, "merge frozen: sign")?;
    let id = select(&copy, "frozen")?;
    let shift = copy.move_by(id, mm(-15)?, mm(-4)?).map_err(explain)?;
    let shape = shift.draft.region(id)?;
    for row in -6..=26 {
        let y = mm(row)?;
        let spans = shape.spans_at(y)?;
        for &(left, right) in &spans {
            assert!(shape.contains(left, y));
            assert!(!shape.contains(right, y));
            let last = right.minus(length(1)?).map_err(|_| "end")?;
            assert!(shape.contains(last, y));
        }
        for across in -16..=16 {
            let x = mm(across)?;
            assert_eq!(
                shape.contains(x, y),
                spans.iter().any(|&(l, r)| l <= x && x < r)
            );
        }
    }
    Ok(())
}
