//! D14 page decorations reuse one source and keep the requested size and gap.
//! Used by: readouts, visual comparisons, clipping and reference checks.
use super::{Draft, IdentityCounter, Test, explain, length, mm};
use verity_document::PageSize;
use verity_studio::code::picture_trial::{
    Cell, ReferenceKind, Side,
    border::{Border, BorderField, BorderLayout, PREVIEW_LIMIT},
};

const SQUARE: &str = "square diamond {width:10mm fill:blue}";
const TOP: &str = "border { repeat: @diamond edge: top gap: 5mm }";
const FRAME: &str = "border { repeat: @diamond gap: 5mm inset: 7mm }";

fn page(width: i64, height: i64) -> Test<PageSize> {
    Ok(PageSize {
        width: mm(width)?,
        height: mm(height)?,
    })
}

fn sheet(width: i64, height: i64) -> Test<Draft> {
    let empty = Draft::new(IdentityCounter::START, &[])?;
    Ok(empty
        .preview_page(page(width, height)?)
        .map_err(explain)?
        .draft)
}

fn blocks(draft: &Draft, text: &str) -> Test<Draft> {
    Ok(draft.preview_images(text).map_err(explain)?.draft)
}

fn layout(draft: &Draft) -> Test<BorderLayout> {
    draft
        .border_layout()?
        .ok_or_else(|| "missing border".into())
}

fn bounds(display: &BorderLayout, n: u64) -> Test<Cell> {
    Ok(display.mark(n).ok_or("missing mark")?.bounds)
}

#[test]
fn seven_marks_fit_exactly_and_four_more_millimetres_split_evenly() -> Test {
    let plain = blocks(&sheet(100, 50)?, SQUARE)?;
    let diamond = plain.id("diamond").ok_or("name")?;
    let mut rule = Border::new(diamond);
    rule.edge = Some(Side::Top);
    rule.gap = mm(5)?;
    let preview = plain.set_border(Some(rule)).map_err(explain)?;
    assert_eq!(preview, plain.preview_images(TOP).map_err(explain)?);
    assert!(preview.changed.is_empty() && preview.border_changed);
    assert_eq!(preview.draft.border(), Some(rule));
    assert_eq!(plain.border(), None);
    let first = layout(&preview.draft)?;
    rule.corners = false;
    let visual = plain.set_border(Some(rule)).map_err(explain)?;
    let single = "border {repeat:diamond edge:top corners:clear gap:5mm}";
    assert_eq!(visual, plain.preview_images(single).map_err(explain)?);
    assert_eq!(layout(&visual.draft)?, first);
    assert_eq!(first.count(), 7);
    assert_eq!(first.warning(), None);
    assert_eq!(bounds(&first, 1)?.left, mm(0)?);
    assert_eq!(bounds(&first, 7)?.right, mm(100)?);
    assert!(first.mark(0).is_none() && first.mark(8).is_none());
    let wider = preview
        .draft
        .preview_page(page(104, 50)?)
        .map_err(explain)?;
    assert!(wider.border_changed && wider.changed.is_empty());
    let second = layout(&wider.draft)?;
    let run = second.runs().first().ok_or("top")?;
    assert_eq!((run.count, run.leading, run.trailing), (7, mm(2)?, mm(2)?));
    assert_eq!(bounds(&second, 1)?.left, mm(2)?);
    assert_eq!(bounds(&second, 7)?.right, mm(102)?);
    let mut previous = mm(-3)?;
    for mark in second.marks() {
        assert_eq!(mark.source, diamond);
        assert_eq!(mark.bounds.left.minus(previous), Ok(mm(5)?));
        assert_eq!(mark.bounds.dimensions()?, (mm(10)?, mm(10)?));
        previous = mark.bounds.right;
    }
    assert_eq!(wider.draft.picture(diamond), plain.picture(diamond));
    let off = wider
        .draft
        .preview_images("border: none")
        .map_err(explain)?;
    assert_eq!(off, wider.draft.set_border(None).map_err(explain)?);
    assert!(off.border_changed && off.draft.border_layout()?.is_none());
    Ok(())
}

#[test]
fn corners_are_shared_once_and_can_be_left_clear_without_resizing_the_artwork() -> Test {
    let page = sheet(114, 84)?;
    let named = blocks(&page, &format!("{FRAME} {SQUARE}"))?;
    let first = layout(&named)?;
    assert_eq!(first.count(), 20);
    let corners: Vec<_> = first
        .marks()
        .filter(|m| m.side.is_none())
        .map(|m| (m.bounds.left, m.bounds.top))
        .collect();
    assert_eq!(
        corners,
        [
            (mm(7)?, mm(7)?),
            (mm(97)?, mm(7)?),
            (mm(97)?, mm(67)?),
            (mm(7)?, mm(67)?)
        ]
    );
    let counts: Vec<_> = first.runs().iter().map(|run| run.count).collect();
    assert_eq!(counts, [5, 3, 5, 3]);
    for mark in first.marks() {
        let b = mark.bounds;
        assert!(b.left >= mm(7)? && b.top >= mm(7)? && b.right <= mm(107)? && b.bottom <= mm(77)?);
        assert_eq!(first.region(mark.number)?.bounds(), Some(b));
    }
    let clear = blocks(
        &named,
        "border {corners:clear inset:7mm gap:5mm repeat:diamond}",
    )?;
    let second = layout(&clear)?;
    assert_eq!(second.count(), 16);
    assert_eq!(first.runs(), second.runs());
    assert!(second.marks().all(|item| item.side.is_some()));
    assert_eq!(named.id("diamond"), clear.id("diamond"));
    Ok(())
}

#[test]
fn a_rule_tracks_resize_rotation_and_palette_without_creating_more_objects() -> Test {
    let draft = blocks(
        &sheet(100, 50)?,
        "color ink = #005577 rectangle stamp {width:10mm height:5mm fill:@ink}
        border {edge:bottom repeat:stamp gap:5mm}",
    )?;
    let id = draft.id("stamp").ok_or("name")?;
    let changed = draft.preview_text(id, "rotate:90deg").map_err(explain)?;
    assert!(changed.border_changed);
    let turned = layout(&changed.draft)?;
    assert_eq!(turned.count(), 10);
    let first = bounds(&turned, 1)?;
    assert_eq!(first.dimensions()?, (mm(5)?, mm(10)?));
    assert_eq!(first.bottom, mm(50)?);
    let resized = changed
        .draft
        .preview_text(id, "width:20mm")
        .map_err(explain)?;
    assert!(resized.border_changed);
    assert_eq!(layout(&resized.draft)?.count(), 7);
    let painted = resized
        .draft
        .preview_images("color ink = #BB0055")
        .map_err(explain)?;
    assert!(painted.border_changed);
    assert_eq!(painted.changed, [id]);
    let unrelated = painted
        .draft
        .preview_images("square other {}")
        .map_err(explain)?;
    assert!(!unrelated.border_changed);
    let prompt = "border {repeat: @";
    let menu = unrelated
        .draft
        .reference_menu(prompt, prompt.len(), None)
        .ok_or("menu")?;
    assert_eq!(menu.choices.len(), 2);
    assert!(
        menu.choices
            .iter()
            .all(|r| matches!(r.kind, ReferenceKind::Shape(_)))
    );
    Ok(())
}

#[test]
fn the_preview_is_bounded_and_an_odd_step_goes_to_the_far_end() -> Test {
    let seed = Draft::new(IdentityCounter::START, &[("grain", length(1)?, mm(1)?)])?;
    let page = seed.preview_page(page(1000, 20)?).map_err(explain)?.draft;
    let draft = blocks(&page, "border {repeat:grain edge:right}")?;
    assert_eq!(layout(&draft)?.count(), 20);
    let wide = blocks(&draft, "border {repeat:grain edge:top}")?;
    let display = layout(&wide)?;
    assert_eq!(display.count(), 144_000_000);
    assert_eq!(
        u64::try_from(display.marks().count()).ok(),
        Some(PREVIEW_LIMIT)
    );
    assert!(display.warning().is_some());
    assert_eq!(bounds(&display, display.count())?.right, mm(1000)?);
    let odd = PageSize {
        width: length(14_400_001)?,
        height: mm(40)?,
    };
    let sheet = wide.preview_page(odd).map_err(explain)?.draft;
    let boxed = blocks(&sheet, &format!("{SQUARE} {TOP}"))?;
    let border = layout(&boxed)?;
    let run = border.runs().first().ok_or("edge")?;
    assert_eq!((run.leading, run.trailing), (mm(0)?, length(1)?));
    Ok(())
}

#[test]
fn too_little_space_warns_and_does_not_shrink_or_clip_a_partial_repeat() -> Test {
    let named = blocks(&sheet(9, 40)?, &format!("{TOP} {SQUARE}"))?;
    let empty = layout(&named)?;
    assert_eq!(empty.count(), 0);
    assert!(empty.warning().is_some());
    assert!(empty.mark(1).is_none());
    let single = named.preview_page(page(10, 40)?).map_err(explain)?.draft;
    assert_eq!(layout(&single)?.count(), 1);
    let full = blocks(&single, "border {repeat:diamond}")?;
    assert_eq!(layout(&full)?.count(), 0);
    let larger = full.preview_page(page(100, 40)?).map_err(explain)?.draft;
    assert!(layout(&larger)?.warning().is_none());
    assert_eq!(layout(&larger)?.count(), 24);
    let inset = blocks(&larger, "border {repeat:diamond inset:1m}")?;
    assert!(layout(&inset)?.warning().is_some());
    assert_eq!(layout(&inset)?.count(), 0);
    Ok(())
}

#[test]
fn border_errors_keep_the_whole_draft_and_highlight_the_original_words() -> Test {
    let named = blocks(&sheet(100, 50)?, &format!("{TOP} {SQUARE}"))?;
    let before = named.clone();
    for (text, word) in [
        ("border {repeat:missing}", "missing"),
        ("border {repeat:diamond gap:-10mm}", "-10mm"),
        ("border {repeat:diamond inset:-.1mm}", "-.1mm"),
        ("border {repeat:diamond edge:center}", "center"),
        ("border {repeat:diamond gap:1mm gap:2mm}", "gap"),
        ("border {gap:5mm}", "}"),
        ("border: none border: none", "border"),
        (
            "image diamond {fill:red} border {repeat:diamond corners:nope}",
            "nope",
        ),
    ] {
        let error = named
            .preview_images(text)
            .err()
            .ok_or_else(|| format!("accepted {text}"))?;
        assert_eq!(text.get(error.span), Some(word), "{text}");
    }
    let mut bad = named.border().ok_or("border")?;
    bad.gap = mm(-10)?;
    let visual = named
        .set_border(Some(bad))
        .err()
        .ok_or("accepted bad gap")?;
    let written = named
        .preview_images("border {repeat:diamond gap:-10mm}")
        .err()
        .ok_or("accepted bad gap")?;
    assert_eq!(visual.reason, written.reason);
    assert_eq!(named, before);
    let result = named
        .preview_images("border {repeat:diamond gap:0.123456mm}")
        .map_err(explain)?;
    assert_eq!(
        result.border_losses.first().map(|(f, _)| *f),
        Some(BorderField::Gap)
    );
    Ok(())
}

#[test]
fn a_repeat_keeps_the_hole_in_a_live_cut_and_recovers_from_an_empty_result() -> Test {
    let start = blocks(
        &sheet(100, 40)?,
        "square tile {x:30mm y:10mm width:10mm} circle tool {x:32mm y:12mm radius:3mm}",
    )?;
    let cut = start
        .preview_boolean("subtract ring: tool from tile")
        .map_err(explain)?
        .draft;
    let ring = cut.id("ring").ok_or("ring")?;
    let tool = cut.id("tool").ok_or("tool")?;
    let draft = blocks(&cut, "border {repeat: ring edge:top gap:5mm}")?;
    let display = layout(&draft)?;
    assert!(display.estimated());
    assert_eq!(display.count(), 7);
    let last = display.region(7)?;
    assert!(last.contains(mm(91)?, mm(5)?));
    assert!(!last.contains(mm(95)?, mm(5)?));
    assert!(!last.contains(mm(100)?, mm(5)?));
    let gone = draft
        .preview_text(tool, "x:0mm y:0mm radius:40mm")
        .map_err(explain)?;
    assert!(gone.border_changed && gone.changed.contains(&ring));
    let empty = layout(&gone.draft)?;
    assert_eq!(empty.count(), 0);
    assert!(empty.warning().is_some());
    let back = gone
        .draft
        .preview_text(tool, "x:32mm y:12mm radius:3mm")
        .map_err(explain)?;
    assert_eq!(layout(&back.draft)?, display);
    Ok(())
}

#[test]
fn a_curve_handle_changes_every_mark_and_a_rotated_point_is_not_clipped() -> Test {
    let start = blocks(
        &sheet(100, 50)?,
        "square tile {width:10mm} border {repeat:tile edge:top gap:5mm}",
    )?;
    let id = start.id("tile").ok_or("tile")?;
    let turned = start.preview_text(id, "rotate:45deg").map_err(explain)?;
    let diamond = layout(&turned.draft)?;
    let first = bounds(&diamond, 1)?;
    let (width, height) = first.dimensions()?;
    assert_eq!(width, height);
    assert!(width > mm(14)? && width < mm(15)?);
    let path = start.convert_to_path(id).map_err(explain)?;
    assert!(path.border_changed);
    let curved = path
        .draft
        .preview_edge(id, "curve edge 2 by x:-5mm")
        .map_err(explain)?;
    assert!(curved.border_changed);
    let art = layout(&curved.draft)?;
    assert_eq!(art.count(), 5);
    let (width, height) = bounds(&art, 1)?.dimensions()?;
    assert_eq!((width, height), (mm(15)?, mm(10)?));
    let changed = curved
        .draft
        .preview_edge(id, "move edge 2 start handle by x:-4mm")
        .map_err(explain)?;
    assert!(changed.border_changed);
    let new = layout(&changed.draft)?;
    assert!(bounds(&new, 1)?.dimensions()?.0 > width);
    assert_eq!(
        bounds(&new, new.count())?.dimensions()?,
        bounds(&new, 1)?.dimensions()?
    );
    assert_eq!(layout(&start)?.count(), 7);
    Ok(())
}

#[test]
fn confirming_a_bridge_cannot_silently_delete_the_repeated_source() -> Test {
    let start = blocks(
        &sheet(100, 40)?,
        "square a {width:10mm} square b {x:25mm width:10mm} border {repeat:b edge:top}",
    )?;
    let pending = start
        .preview_connect("connect: a.right & b.left")
        .map_err(explain)?
        .draft;
    assert!(pending.confirm_connection(None).is_err());
    assert_eq!(layout(&pending)?.count(), 10);
    let opposite = start
        .preview_connect("connect: b.left & a.right")
        .map_err(explain)?
        .draft;
    let confirmed = opposite
        .confirm_connection(Some("panel"))
        .map_err(explain)?;
    assert!(confirmed.border_changed);
    let border = confirmed.draft.border().ok_or("rule")?;
    assert_eq!(Some(border.repeat), confirmed.draft.id("panel"));
    assert_eq!(layout(&confirmed.draft)?.count(), 2);
    Ok(())
}

#[test]
fn a_photograph_reuses_the_crop_size_without_changing_the_original() -> Test {
    let source = Draft::new(IdentityCounter::START, &[("photo", mm(30)?, mm(10)?)])?;
    let named = source.preview_page(page(100, 60)?).map_err(explain)?.draft;
    let crop = blocks(&named, "image photo {resize:crop right width:20mm}")?;
    let photo = named.id("photo").ok_or("photo")?;
    let framed = blocks(&crop, "border {repeat:photo edge:right gap:5mm inset:2mm}")?;
    let border = layout(&framed)?;
    assert_eq!(border.count(), 4);
    let mark = bounds(&border, 1)?;
    assert_eq!(mark.right, mm(98)?);
    assert_eq!(mark.dimensions()?, (mm(20)?, mm(10)?));
    assert_eq!(crop.picture(photo), framed.picture(photo));
    assert!(framed.region(photo).is_err());
    assert!(source.preview_images("border {repeat:photo}").is_err());
    assert_eq!(
        source.preview_images("border: none").map_err(explain)?,
        source.set_border(None).map_err(explain)?
    );
    Ok(())
}
