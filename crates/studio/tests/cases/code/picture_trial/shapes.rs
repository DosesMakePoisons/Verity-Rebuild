//! D14 named shapes. The same placements, swatches and links drive both entry points.
use super::{
    Draft, Edit, Field, Identity, IdentityCounter, Property, Test, edit, explain, length, mm,
    picture, refused,
};
use verity_document::publication::{ColorSpec, RgbSpace};
use verity_studio::code::{
    Paper, bindings,
    picture_trial::{Paint, ReferenceKind, SHAPE_FIELDS, ShapeKind},
    plan_docket_edit,
};

#[path = "edges.rs"]
mod edges;
#[path = "regions.rs"]
mod regions;
#[path = "shape_sizes.rs"]
mod sizes;

const BOX: &str = "rectangle box {
    x: 20mm y: 30mm
    width: 60mm height: 40mm
    fill: #ADD8E6 stroke: #000000 stroke-width: 1pt
}";
const DOT: &str = "circle dot { x: 50mm y: 50mm radius: 15mm fill: red }";

fn empty() -> Test<Draft> {
    Draft::new(IdentityCounter::START, &[]).map_err(String::from)
}

fn draw(source: &str) -> Test<Draft> {
    Ok(empty()?.preview_images(source).map_err(explain)?.draft)
}

fn select(draft: &Draft, name: &str) -> Test<Identity> {
    draft.id(name).ok_or_else(|| format!("Missing {name}"))
}

#[test]
fn empty_blocks_create_visible_shapes_and_report_each_new_identity() -> Test {
    let draft = empty()?;
    let mut created = Vec::new();
    let mut current = draft.clone();
    for (name, kind, width) in [
        ("box", ShapeKind::Rectangle, 30),
        ("tile", ShapeKind::Square, 20),
        ("dot", ShapeKind::Circle, 20),
        ("halo", ShapeKind::Ellipse, 30),
    ] {
        let visual = current.create_shape(name, kind, &[]).map_err(explain)?;
        let id = select(&visual.draft, name)?;
        let item = picture(&visual.draft, id)?;
        assert_eq!(item.shape, Some(kind));
        assert_eq!((item.width, item.height), (mm(width)?, mm(20)?));
        assert_eq!(item.fill, None);
        assert_eq!(item.stroke, Some(ColorSpec::Rgb(RgbSpace::Srgb, [0; 3])));
        assert_eq!(item.stroke_width, length(50_800)?);
        assert_eq!(visual.changed, [id]);
        created.push(id);
        current = visual.draft;
    }
    let text = "rectangle box { } square @tile {} circle dot {} oval halo {}";
    let preview = draft.preview_images(text).map_err(explain)?;
    assert_eq!(preview.changed, created);
    assert_eq!(preview.draft, current);
    assert_eq!(draw(&text.replace("oval", "ellipse"))?, current);
    assert_eq!(draft.id("box"), None);
    Ok(())
}

#[test]
fn visual_rectangle_and_circle_are_the_same_operations_as_the_examples() -> Test {
    let draft = empty()?;
    let visual = draft
        .create_shape(
            "box",
            ShapeKind::Rectangle,
            &[
                Edit::Set(Property::Left(mm(20)?)),
                Edit::Set(Property::Top(mm(30)?)),
                Edit::Set(Property::Width(mm(60)?)),
                Edit::Set(Property::Height(mm(40)?)),
                Edit::Set(Property::Fill([173, 216, 230])),
                Edit::Set(Property::Stroke([0, 0, 0])),
                Edit::Set(Property::StrokeWidth(length(50_800)?)),
            ],
        )
        .map_err(explain)?;
    assert_eq!(visual, draft.preview_images(BOX).map_err(explain)?);
    let visual = draft
        .create_shape(
            "dot",
            ShapeKind::Circle,
            &[
                Edit::Set(Property::Left(mm(50)?)),
                Edit::Set(Property::Top(mm(50)?)),
                Edit::Set(Property::Radius(mm(15)?)),
                Edit::Set(Property::Fill([255, 0, 0])),
            ],
        )
        .map_err(explain)?;
    assert_eq!(visual, draft.preview_images(DOT).map_err(explain)?);
    let circle = picture(&visual.draft, select(&visual.draft, "dot")?)?;
    assert_eq!((circle.width, circle.height), (mm(30)?, mm(30)?));
    assert_eq!((circle.left, circle.top), (mm(50)?, mm(50)?));
    Ok(())
}

#[test]
fn switching_a_wide_box_to_circle_gives_an_oval_in_exactly_the_same_box() -> Test {
    let source = format!("// Keep this spelling 🟦\r\n{BOX}\r\n");
    let draft = empty()?;
    let mut written = draft.read_pictures(&source).map_err(explain)?;
    let old = written.current().clone();
    let id = select(&old, "@box")?;
    let mut expected = picture(&old, id)?.clone();
    expected.shape = Some(ShapeKind::Ellipse);
    written.preview_text(id, "type: circle").map_err(explain)?;
    assert_eq!(select(written.current(), "box")?, id);
    assert_eq!(picture(written.current(), id)?, &expected);
    assert_eq!(written.current(), &edit(&old, id, "type: oval")?);
    let visual = old
        .preview(id, &[Edit::Set(Property::Type(ShapeKind::Circle))])
        .map_err(explain)?;
    assert_eq!(&visual.draft, written.current());
    let text = "x: 5mm right of @";
    let menu = visual
        .draft
        .reference_menu(text, text.len(), None)
        .ok_or("no shapes")?;
    let choice = menu.choices.first().ok_or("missing box")?;
    assert_eq!(choice.kind, ReferenceKind::Shape(ShapeKind::Ellipse));
    assert_eq!(ShapeKind::Ellipse.name(), "oval");
    let round = edit(written.current(), id, "radius: 15mm")?;
    let item = picture(&round, id)?;
    assert_eq!(
        (item.shape, item.width, item.height),
        (Some(ShapeKind::Circle), mm(30)?, mm(30)?)
    );
    written.revert();
    assert_eq!(written.source(), source);
    assert_eq!(written.current(), &old);
    Ok(())
}

#[test]
fn starting_dimensions_define_the_ratio_and_rounding_survives_a_change_of_type() -> Test {
    let source = "rectangle banner { height: 2cm corner: 3mm width: 9cm }";
    let draft = draw(source)?;
    let id = select(&draft, "banner")?;
    let half = edit(&draft, id, "width: 45mm")?;
    assert_eq!(picture(&half, id)?.height, mm(10)?);
    let oval = edit(&half, id, "type: ellipse")?;
    assert_eq!(edit(&oval, id, "type: rectangle")?, half);
    let sharp = edit(&oval, id, "corner: 0mm type: rectangle")?;
    assert_eq!(picture(&sharp, id)?.corner, mm(0)?);
    let changed = edit(&sharp, id, "height & !width: 20mm")?;
    assert_eq!(picture(&changed, id)?.width, mm(45)?);
    assert_eq!(picture(&changed, id)?.height, mm(20)?);
    let square = edit(&changed, id, "type: square resize: stretch width: 20mm")?;
    assert_eq!(picture(&square, id)?.shape, Some(ShapeKind::Square));
    let taller = edit(&square, id, "height: 21mm")?;
    assert_eq!(picture(&taller, id)?.shape, Some(ShapeKind::Rectangle));
    Ok(())
}

#[test]
fn named_strokes_can_stay_live_or_be_sampled_once_and_hidden() -> Test {
    let draft = draw(
        "color blue = #0055AA rectangle box { fill: blue stroke: @blue locked stroke-width: 2pt } circle dot {}",
    )?;
    let id = select(&draft, "box")?;
    let dot = select(&draft, "dot")?;
    let original = picture(&draft, id)?;
    assert_eq!(
        original.fill,
        Some(ColorSpec::Rgb(RgbSpace::Srgb, [0, 0, 65535]))
    );
    assert_eq!(
        original.stroke,
        Some(ColorSpec::Rgb(RgbSpace::Srgb, [0, 0x5555, 0xaaaa]))
    );
    let matched = edit(&draft, dot, "@box.stroke: match")?;
    assert_eq!(
        matched,
        draft
            .preview(dot, &[Edit::Match(Paint::Stroke, id)])
            .map_err(explain)?
            .draft
    );
    let updated = matched.define_color("blue", [3, 4, 5]).map_err(explain)?;
    assert_eq!(updated.changed, [id]);
    assert_ne!(picture(&updated.draft, id)?.stroke, original.stroke);
    assert_eq!(picture(&updated.draft, dot)?.stroke, original.stroke);
    refused(&draft, id, "stroke: none")?;
    let clear = edit(&matched, dot, "fill: none stroke: none stroke-width: 2pt")?;
    let item = picture(&clear, dot)?;
    assert_eq!((&item.stroke, &item.fill), (&None, &None));
    let back = edit(&clear, dot, "stroke: red")?;
    assert_eq!(picture(&back, dot)?.stroke_width, length(101_600)?);
    let text = "stroke: @";
    let menu = draft
        .reference_menu(text, text.len(), None)
        .ok_or("no palette")?;
    assert_eq!(menu.choices.len(), 1);
    assert_eq!(
        menu.choices.first().map(|entry| entry.insert.as_str()),
        Some("@blue")
    );
    Ok(())
}

#[test]
fn shape_properties_use_field_locks_and_keep_live_swatches_separate() -> Test {
    let draft = draw(
        "rectangle box { corner: 2mm locked fill: red locked stroke-width: 2pt locked } circle dot { radius: 5mm locked }",
    )?;
    let id = select(&draft, "box")?;
    for text in ["corner: 1mm", "fill: none", "stroke-width: 1pt"] {
        assert!(refused(&draft, id, text)?.reason.contains("locked"));
    }
    let locked = edit(&draft, id, "type: oval locked")?;
    refused(&locked, id, "type: rectangle")?;
    let dot = select(&draft, "dot")?;
    for text in ["radius: 7mm", "height: 20mm", "type: rectangle"] {
        assert!(refused(&draft, dot, text)?.reason.contains("locked"));
    }
    for term in SHAPE_FIELDS {
        let target = if term.field == Field::Radius { dot } else { id };
        let fresh = draw("rectangle box {} circle dot {}")?;
        fresh.preview_text(target, term.example).map_err(explain)?;
    }
    Ok(())
}

#[test]
fn shapes_follow_thirds_and_a_locked_gap_even_with_forward_references() -> Test {
    let fresh = empty()?
        .preview_page(Paper::A4.size()?)
        .map_err(explain)?
        .draft;
    let source = "circle dot { x: 5mm right of box locked radius: 5mm }
                  rectangle box { x: 2/3rd of page width: 60mm height: 40mm }";
    let draft = fresh.preview_images(source).map_err(explain)?.draft;
    let id = select(&draft, "box")?;
    let dot = select(&draft, "dot")?;
    assert_eq!(picture(&draft, id)?.left, mm(75)?);
    assert_eq!(picture(&draft, dot)?.left, mm(140)?);
    let oval = edit(&draft, id, "type: circle width: 30mm")?;
    assert_eq!(picture(&oval, id)?.left, mm(90)?);
    assert_eq!(picture(&oval, dot)?.left, mm(125)?);
    assert_eq!(picture(&oval, id)?.shape, Some(ShapeKind::Ellipse));
    refused(&oval, dot, "x: 3mm right of box")?;
    let mixed = draft
        .preview_images("image box { fill: yellow } square cap { align: bottom right corner }")
        .map_err(explain)?
        .draft;
    let cap = picture(&mixed, select(&mixed, "cap")?)?;
    assert_eq!((cap.left, cap.top), (mm(190)?, mm(277)?));
    Ok(())
}

#[test]
fn strokes_link_in_both_directions_while_thickness_can_follow_one_way() -> Test {
    let pair = draw("rectangle box {stroke: red stroke-width: 2pt} circle dot {fill: white}")?;
    let a = select(&pair, "box")?;
    let b = select(&pair, "dot")?;
    let shared = pair
        .preview_link("Link.Fill&Stroke: box & dot locked")
        .map_err(explain)?
        .draft;
    let shared = shared
        .preview_link("Follow.Stroke-width: box -> dot")
        .map_err(explain)?
        .draft;
    let updated = edit(&shared, b, "fill: green stroke: blue")?;
    let first = picture(&updated, a)?;
    let second = picture(&updated, b)?;
    assert_eq!(first.fill, second.fill);
    assert_eq!(first.stroke, second.stroke);
    assert_eq!(second.stroke_width, length(101_600)?);
    assert!(updated.preview_link("Unlink.Stroke: dot & box").is_err());
    refused(&updated, b, "stroke-width: 5pt")?;
    let thicker = edit(&updated, a, "stroke-width: 5pt stroke: none")?;
    assert_eq!(picture(&thicker, b)?.stroke, None);
    assert_eq!(picture(&thicker, b)?.stroke_width, length(254_000)?);
    Ok(())
}

#[test]
fn bad_shapes_and_late_errors_leave_no_names_paint_or_identities_behind() -> Test {
    let draft = empty()?;
    let original = draft.clone();
    for (bad, word) in [
        ("circle dot { radius: 0mm }", "0mm"),
        ("circle dot {width: 5mm radius: 2mm}", "2mm"),
        ("square tile {width:20mm height:0mm}", "0mm"),
        ("rectangle box { corner: -1mm }", "-1mm"),
        ("rectangle box { corner: -0.000001mm }", "-0.000001mm"),
        ("rectangle box { corner: 12mm }", "12mm"),
        ("ellipse spot { corner: 2mm }", "2mm"),
        ("rectangle box { radius: 2mm }", "2mm"),
        ("rectangle box { stroke-width: 0pt }", "0pt"),
        ("circle dot { resize: crop left }", "crop left"),
        ("circle dot {} rectangle @dot {}", "@dot"),
        ("rectangle box {type: star}", "star"),
        ("circle dot {fill: @missing}", "@missing"),
        (
            "rectangle box {x: 2mm right of dot} circle dot {x: 2mm right of box}",
            "2mm right of dot",
        ),
    ] {
        let source = format!("// 🌊\ncolor sky = #4488AA\nrectangle first {{fill: @sky}}\n{bad}");
        let error = draft
            .preview_images(&source)
            .err()
            .ok_or_else(|| format!("accepted {bad}"))?;
        assert_eq!(error.line, 4, "{bad}");
        assert_eq!(source.get(error.span), Some(word), "{bad}");
        assert_eq!(draft, original);
    }
    assert_eq!(
        draft.preview_images(BOX).map_err(explain)?.draft,
        draw(BOX)?
    );
    Ok(())
}

#[test]
fn shapes_are_a_trial_and_imported_pictures_keep_their_type() -> Test {
    let document = verity_document::fixtures::start()?;
    assert!(plan_docket_edit(&document, Identity::STARTING_DOCKET, BOX).is_err());
    assert!(bindings::Draft::read(BOX, IdentityCounter::START).is_err());
    let draft = Draft::new(IdentityCounter::START, &[("box", mm(90)?, mm(60)?)])?;
    let id = select(&draft, "box")?;
    assert!(draft.preview_images(BOX).is_err());
    for text in ["type: rectangle", "radius: 4mm", "corner: 2mm"] {
        refused(&draft, id, text)?;
    }
    assert_eq!(picture(&draft, id)?.shape, None);
    Ok(())
}

#[test]
fn rounded_inputs_cannot_bypass_radius_dimension_or_outline_locks() -> Test {
    let draft = draw(
        "circle dot { radius: 10mm locked } circle pin {width: 20mm locked stroke-width: 1pt locked} oval ring { resize: proportional locked }",
    )?;
    let dot = select(&draft, "dot")?;
    let pin = select(&draft, "pin")?;
    refused(&draft, dot, "width: 20.000001mm")?;
    refused(&draft, pin, "radius: 10.000001mm")?;
    refused(&draft, pin, "stroke-width: 1.000001pt")?;
    refused(&draft, select(&draft, "ring")?, "radius: 10mm")?;
    let change = draft
        .preview_text(dot, "stroke-width: 1.000001pt")
        .map_err(explain)?;
    assert!(matches!(
        change.losses.as_slice(),
        [(_, Field::StrokeWidth, _)]
    ));
    Ok(())
}

#[test]
fn changing_an_oval_to_a_circle_can_drive_shared_proportions() -> Test {
    let draft = draw("oval badge {} rectangle box { width: 45mm }")?;
    let first = select(&draft, "badge")?;
    let second = select(&draft, "box")?;
    let linked = draft
        .preview_link("Link.Ratio: badge & box")
        .map_err(explain)?
        .draft;
    let round = edit(&linked, first, "radius: 5mm")?;
    let item = picture(&round, second)?;
    assert_eq!((item.width, item.height), (mm(45)?, mm(45)?));
    assert_eq!(picture(&round, first)?.width, mm(10)?);
    Ok(())
}
