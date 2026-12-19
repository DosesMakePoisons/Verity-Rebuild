//! Boolean tools keep original identities. Empty space uses the actual clipped union.
use super::{Draft, Test, draw, edit, explain, mm, picture, refused, select};
use verity_document::PageSize;
use verity_studio::code::picture_trial::{
    Area, Boolean, Combination, Measure, ReferenceKind, Scope,
};

#[path = "bezier.rs"]
mod bezier;
#[path = "connect.rs"]
mod connect;
#[path = "cutouts.rs"]
mod cutouts;
#[path = "joined.rs"]
mod joined;
#[path = "merged.rs"]
mod merged;
#[path = "rotation.rs"]
mod rotation;

const PAIR: &str = "rectangle sheet { width: 100mm height: 60mm }
rectangle a { x: 10mm y: 10mm width: 40mm height: 30mm }
rectangle b { x: 30mm y: 20mm width: 40mm height: 30mm }";

fn exact(area: Area, mm2: u128) -> Test {
    assert_eq!(
        area.square_mm()?,
        Measure {
            numerator: mm2,
            denominator: 1
        }
    );
    Ok(())
}

fn make(draft: &Draft, text: &str) -> Test<Draft> {
    Ok(draft.preview_boolean(text).map_err(explain)?.draft)
}

#[test]
fn live_booleans_match_the_controls_and_keep_each_source() -> Test {
    let draft = draw(PAIR)?;
    let first = select(&draft, "a")?;
    let second = select(&draft, "b")?;
    for (operation, source, mm2, inside) in [
        (
            Boolean::Union,
            "Combine badge: @a & b",
            2000,
            [true, true, true],
        ),
        (
            Boolean::Subtract,
            "subtract badge: b from a",
            800,
            [true, false, false],
        ),
        (
            Boolean::Intersect,
            "intersect badge: a & @b",
            400,
            [false, true, false],
        ),
        (
            Boolean::Exclude,
            "exclude badge: @a & @b",
            1600,
            [true, false, true],
        ),
    ] {
        let recipe = Combination {
            operation,
            first,
            second,
        };
        let visual = draft.combine("badge", recipe).map_err(explain)?;
        assert_eq!(visual, draft.preview_boolean(source).map_err(explain)?);
        let id = select(&visual.draft, "badge")?;
        assert_eq!(visual.changed, [id]);
        let item = visual.draft.compound(id).ok_or("compound")?;
        assert_eq!(item.definition, Some(recipe));
        let region = draft.evaluate(recipe)?;
        assert_eq!(item.region, region);
        exact(region.area()?, mm2)?;
        assert_eq!(
            [
                region.contains(mm(15)?, mm(15)?),
                region.contains(mm(35)?, mm(25)?),
                region.contains(mm(60)?, mm(45)?)
            ],
            inside
        );
        assert_eq!(picture(&visual.draft, first)?, picture(&draft, first)?);
        assert_eq!(picture(&visual.draft, second)?, picture(&draft, second)?);
    }
    assert_eq!(draft.id("badge"), None);
    Ok(())
}

#[test]
fn a_live_result_can_drive_another_result_and_a_merge_is_independent() -> Test {
    let draft = make(&draw(PAIR)?, "combine badge: a & b")?;
    let live = make(&draft, "subtract margin: badge from sheet")?;
    let badge = select(&live, "badge")?;
    let a = select(&live, "a")?;
    let b = select(&live, "b")?;
    let margin = select(&live, "margin")?;
    let copy = make(&live, "merge print-copy: badge")?;
    assert_eq!(
        copy,
        live.merge("print-copy", &[a, b]).map_err(explain)?.draft
    );
    let print = select(&copy, "print-copy")?;
    assert_eq!(copy.compound(print).ok_or("copy")?.definition, None);
    let update = copy.move_by(b, mm(20)?, mm(0)?).map_err(explain)?;
    assert_eq!(update.changed, [b, badge, margin]);
    exact(update.draft.region(badge)?.area()?, 2400)?;
    exact(update.draft.region(margin)?.area()?, 3600)?;
    exact(update.draft.region(print)?.area()?, 2000)?;
    let shifted = copy.move_by(print, mm(-10)?, mm(-10)?).map_err(explain)?;
    assert_eq!(shifted.changed, [print]);
    assert!(shifted.draft.region(print)?.contains(mm(0)?, mm(0)?));
    assert!(!copy.region(print)?.contains(mm(0)?, mm(0)?));
    assert!(copy.move_by(badge, mm(1)?, mm(0)?).is_err());
    let text = "combine poster: @pr";
    let menu = copy
        .reference_menu(text, text.len(), None)
        .ok_or("completion")?;
    assert!(
        menu.choices
            .iter()
            .any(|row| row.kind == ReferenceKind::Compound && row.id == print)
    );
    Ok(())
}

#[test]
fn overlap_is_counted_once_and_the_largest_slot_can_cross_many_bands() -> Test {
    let draft = draw(PAIR)?;
    let before = draft.clone();
    let frame = select(&draft, "sheet")?;
    let a = select(&draft, "a")?;
    let b = select(&draft, "b")?;
    let shown = draft
        .query_space("negative space in sheet: a & b")
        .map_err(explain)?;
    assert_eq!(
        shown,
        draft.negative_space(Scope::Inside(frame), &[a, b, a])?
    );
    exact(shown.total, 6000)?;
    exact(shown.covered, 2000)?;
    exact(shown.empty, 4000)?;
    assert_eq!(
        shown.empty_percent,
        Measure {
            numerator: 200,
            denominator: 3
        }
    );
    let slot = shown.available.largest_rectangle()?.ok_or("fit")?;
    assert_eq!((slot.left, slot.top), (mm(70)?, mm(0)?));
    assert_eq!(slot.dimensions()?, (mm(30)?, mm(60)?));
    let gap = draft.query_gap("gap between @a & b").map_err(explain)?;
    assert_eq!(gap, draft.clearance(a, b)?);
    assert_eq!(gap.distance, Some(mm(0)?));
    exact(gap.overlap, 400)?;
    assert_eq!(draft, before);
    Ok(())
}

#[test]
fn page_measurements_clip_at_the_trim_and_report_full_or_empty_pages() -> Test {
    let draft = draw(
        "rectangle page { x: -10mm width: 20mm height: 40mm }
        rectangle outside {x: 60mm} rectangle cover {width: 50mm height: 40mm}",
    )?;
    let query = "negative space in page: @page & outside";
    assert!(draft.query_space(query).is_err());
    let ready = draft
        .preview_page(PageSize {
            width: mm(50)?,
            height: mm(40)?,
        })
        .map_err(explain)?
        .draft;
    let report = ready.query_space(query).map_err(explain)?;
    exact(report.total, 2000)?;
    exact(report.covered, 400)?;
    assert_eq!(
        report.empty_percent,
        Measure {
            numerator: 80,
            denominator: 1
        }
    );
    let full = ready
        .query_space("negative space in page: cover")
        .map_err(explain)?;
    assert_eq!(full.available.largest_rectangle()?, None);
    exact(full.empty, 0)?;
    let space = ready.negative_space(Scope::Page, &[])?;
    assert_eq!(
        space.empty_percent,
        Measure {
            numerator: 100,
            denominator: 1
        }
    );
    Ok(())
}

#[test]
fn a_cutout_is_a_hole_until_it_reaches_the_outer_edge() -> Test {
    let draft = make(&draw(PAIR)?, "subtract frame: a from sheet")?;
    let frame = select(&draft, "frame")?;
    let a = select(&draft, "a")?;
    let hole = draft.query_holes("holes in frame").map_err(explain)?;
    assert_eq!(hole, draft.region(a)?);
    exact(draft.region(frame)?.area()?, 4800)?;
    assert!(!draft.region(frame)?.contains(mm(25)?, mm(20)?));
    let open = edit(&draft, a, "x: 0mm")?;
    exact(
        open.query_holes("holes in frame")
            .map_err(explain)?
            .area()?,
        0,
    )?;
    exact(open.region(frame)?.area()?, 4800)?;
    let joined = make(&draft, "merge whole: frame & a")?;
    assert_eq!(
        joined.region(select(&joined, "whole")?)?,
        draft.region(select(&draft, "sheet")?)?
    );
    Ok(())
}

#[test]
fn touching_is_distinct_from_overlapping_and_gaps_can_be_diagonal() -> Test {
    let draft = draw("square a {width: 10mm} square b {x: 10mm width: 10mm}")?;
    let live = make(&draft, "intersect overlap: a & b")?;
    let id = select(&live, "overlap")?;
    assert_eq!(live.region(id)?.bounds(), None);
    assert!(live.preview_boolean("merge empty: overlap").is_err());
    let edge = live.query_gap("gap between a & b").map_err(explain)?;
    assert_eq!(edge.distance, Some(mm(0)?));
    exact(edge.overlap, 0)?;
    let together = make(&live, "union both: a & b")?;
    assert_eq!(
        together.region(select(&together, "both")?)?.cells().count(),
        1
    );
    let b = select(&live, "b")?;
    let close = edit(&live, b, "x: 8mm")?;
    exact(close.region(id)?.area()?, 20)?;
    let far = edit(&close, b, "x: 13mm y: 14mm")?;
    let gap = far.query_gap("gap between a & b").map_err(explain)?;
    assert_eq!((gap.x, gap.y, gap.distance), (mm(3)?, mm(4)?, Some(mm(5)?)));
    exact(gap.overlap, 0)?;
    let diagonal = edit(&far, b, "x: 14mm")?;
    assert_eq!(
        diagonal
            .query_gap("gap between a & b")
            .map_err(explain)?
            .distance,
        None
    );
    Ok(())
}

#[test]
fn unsupported_outlines_and_bad_sources_never_become_silent_bounding_boxes() -> Test {
    let draft = Draft::new(
        super::IdentityCounter::START,
        &[("@photo", mm(30)?, mm(20)?)],
    )?
    .preview_images("rectangle box {rotate: 0deg locked} square tile {}")
    .map_err(explain)?
    .draft;
    for (text, word) in [
        ("combine logo: box & photo", "photo"),
        ("subtract picture: photo from tile", "photo"),
        ("union logo: box & missing", "missing"),
        ("combine box: box & tile", "box"),
        ("intersect logo: tile & box next", "next"),
    ] {
        let error = draft.preview_boolean(text).err().ok_or("invalid Boolean")?;
        assert_eq!(text.get(error.span), Some(word));
    }
    let live = make(&draft, "combine logo: box & tile")?;
    let before = live.clone();
    let id = select(&live, "box")?;
    let source = "fill: red\nrotate: 20deg";
    let error = refused(&live, id, source)?;
    assert_eq!(source.get(error.span), Some("20deg"));
    refused(&live, id, "type: circle rotate: 1deg")?;
    let split = live
        .preview_edge(id, "subdivide top")
        .map_err(explain)?
        .draft;
    split
        .preview_edge(id, "move top vertex 1 by y: 1mm")
        .map_err(explain)?;
    assert_eq!(before, live);
    Ok(())
}

#[test]
fn an_island_inside_a_hole_has_clearance_on_all_sides() -> Test {
    let source = "color blue = #001234
        rectangle plate { width: 100mm height: 60mm }
        rectangle window { x: 20mm y: 10mm width: 60mm height: 40mm }
        square label { x: 30mm y: 15mm width: 20mm fill: @blue }
        circle dot {}";
    let frame = make(&draw(source)?, "subtract rim: window from plate")?;
    let combined = make(&frame, "combine sign: label & rim")?;
    let clearance = combined
        .query_gap("gap between rim & label")
        .map_err(explain)?;
    assert_eq!(clearance.distance, Some(mm(5)?));
    exact(clearance.overlap, 0)?;
    let holes = combined.query_holes("holes in sign").map_err(explain)?;
    exact(holes.area()?, 2000)?;
    assert!(!holes.contains(mm(35)?, mm(25)?));
    let fit = holes.largest_rectangle()?.ok_or("missing fit")?;
    assert_eq!(fit.dimensions()?, (mm(30)?, mm(40)?));
    let prompt = "negative space in plate: @";
    let list = combined
        .reference_menu(prompt, prompt.len(), None)
        .ok_or("list")?;
    let choices: Vec<_> = list
        .choices
        .iter()
        .map(|entry| entry.insert.as_str())
        .collect();
    assert_eq!(
        choices,
        ["@dot", "@label", "@plate", "@rim", "@sign", "@window"]
    );
    Ok(())
}

#[test]
fn space_is_measured_in_square_steps_even_at_the_grid_extremes() -> Test {
    use verity_document::fixtures::length;
    let side = length(9_007_199_254_740_991)?;
    let draft = draw("square tiny {width: 0.00001mm}")?
        .preview_page(PageSize {
            width: side,
            height: side,
        })
        .map_err(explain)?
        .draft;
    let space = draft
        .query_space("negative space in page: tiny")
        .map_err(explain)?;
    assert_eq!(space.covered.square_steps(), 1);
    assert_eq!(
        space.total.square_steps(),
        space
            .empty
            .square_steps()
            .checked_add(1)
            .ok_or("overflow")?
    );
    let area = space.covered.square_mm()?;
    assert_eq!(
        area,
        Measure {
            numerator: 1,
            denominator: 20_736_000_000
        }
    );
    let inside = draft
        .query_space("negative space in tiny: tiny")
        .map_err(explain)?;
    exact(inside.empty, 0)?;
    Ok(())
}
