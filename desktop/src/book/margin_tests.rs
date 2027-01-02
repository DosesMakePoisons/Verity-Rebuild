//! Check the margin marks in an open publication: every story on a page of the editing view has
//! them, no other picture of a page does, and the sentence of one is never cut by the sheet
//! beside it.
use super::*;
use crate::editor::Hover;
use verity_door::story::Composition;

const DOT: u32 = 0x8a7fb0;

/// The sample publication on one of its linked story's two pages, where the first paragraph to
/// start there now starts with a word too long for its line.
fn marked(cap: &Capture, slot: usize) -> R<App<'_>> {
    let mut a = regression::issue(cap)?;
    let b = a.book.as_mut().ok_or("book")?;
    let page = b.work.doc.stories[b.active].frames[slot].page;
    b.focus(&mut a.editor, page, b.active)?;
    let starts_here = |&i: &usize| a.editor.mark_slot(i) == Some(slot);
    let first = (0..8).find(starts_here).ok_or("no paragraph starts here")?;
    a.editor.place_test_caret(first, 0)?;
    a.editor.format(Format::Compose(Composition::KnuthPlass))?;
    let long = "floccinaucinihilipilification".repeat(3);
    a.editor.edit(verity_window::Command::Text(&long))?;
    Ok(a)
}

fn workspace(a: &App, hover: Option<Hover>) -> R<Vec<u32>> {
    let (width, height) = a.view.size;
    let mut out = vec![0; (width * (height + bar::MAGAZINE_HEIGHT + bar::FOOT)) as usize];
    let book = a.book.as_ref().ok_or("book")?;
    let parts = (&a.editor, &a.bar, &a.docks);
    book.workspace(parts, (a.view, &mut out), (true, false, hover))?;
    Ok(out)
}

fn dots(pixels: &[u32]) -> usize {
    pixels.iter().filter(|&&pixel| pixel == DOT).count()
}

#[test]
fn only_the_editing_page_shows_a_margin_mark() -> R<()> {
    let cap = crate::capture()?;
    let mut a = marked(&cap, 0)?;
    assert!(dots(&workspace(&a, None)?) > 0, "no mark on the page");
    let b = a.book.as_ref().ok_or("book")?;
    let v = View::portrait((1280, 740));
    for published in [false, true] {
        let mut page = vec![0; 1280 * 740];
        painting::paint_page(b, &a.editor, (v, &mut page), (b.page, None, published))?;
        assert_eq!(dots(&page), 0, "published {published}");
    }
    assert!(a.mark_view().is_some());
    a.bar.hide_frames = true;
    assert_eq!(dots(&workspace(&a, None)?), 0);
    assert!(a.mark_view().is_none());
    Ok(())
}

/// Every dot pixel on the canvas.
fn places(a: &App, pixels: &[u32]) -> Vec<(i64, i64)> {
    let width = a.view.size.0 as usize;
    let found = (0..pixels.len()).filter(|&i| pixels[i] == DOT);
    let place = |i| ((i % width) as i64, (i / width) as i64);
    let canvas = |(x, y)| (x, y - i64::from(bar::MAGAZINE_HEIGHT));
    found.map(place).map(canvas).collect()
}

fn edit_story(a: &mut App, page: usize, story: usize) -> R<()> {
    let b = a.book.as_mut().ok_or("book")?;
    b.focus(&mut a.editor, page, story)
}

/// How many marks were drawn for the stories that are not being edited.
fn others(a: &App) -> R<usize> {
    let b = a.book.as_ref().ok_or("book")?;
    Ok(b.viewing.marks.borrow().len())
}

/// The pixels of one whole dot.
const WHOLE: usize = 7 * 7 - 4;
/// The heading of the page that `marked` marks at its first slot.
const HEADING: usize = 23;

#[test]
fn a_mark_stays_where_it_is_when_another_story_is_edited() -> R<()> {
    let cap = crate::capture()?;
    let mut a = marked(&cap, 0)?;
    let b = a.book.as_ref().ok_or("book")?;
    let (page, story) = (b.page, b.active);
    let active = places(&a, &workspace(&a, None)?);
    assert_eq!((active.len(), others(&a)?), (WHOLE, 0));
    edit_story(&mut a, page, HEADING)?;
    assert!(places(&a, &workspace(&a, None)?) == active, "moved");
    assert_eq!(others(&a)?, 1);

    let b = a.book.as_mut().ok_or("book")?;
    let v = View::portrait((1280, 740));
    for published in [false, true] {
        let mut out = vec![0; 1280 * 740];
        paint_page(b, &a.editor, (v, &mut out), (page, None, published))?;
        assert_eq!(dots(&out), 0, "published {published}");
    }
    b.select_art(Some(0));
    assert_eq!(dots(&workspace(&a, None)?), WHOLE, "picture selected");
    let b = a.book.as_mut().ok_or("book")?;
    b.select_art(None);
    let key = transform::key(&b.work.doc.stories[story].frames[0].id, true);
    b.work.doc.pages[page].angles.insert(key.clone(), 300);
    assert_eq!(dots(&workspace(&a, None)?), 0, "turned frame");
    let b = a.book.as_mut().ok_or("book")?;
    b.work.doc.pages[page].angles.remove(&key);
    b.transform.enabled = true;
    assert_eq!(dots(&workspace(&a, None)?), 0, "Select mode");
    a.book.as_mut().ok_or("book")?.transform.enabled = false;
    a.bar.proof = Some(a.book.as_ref().ok_or("book")?.work.number(page));
    assert_eq!(dots(&workspace(&a, None)?), 0, "Preview");
    a.bar.proof = None;
    a.bar.hide_frames = true;
    assert_eq!((dots(&workspace(&a, None)?), others(&a)?), (0, 0), "hidden");
    a.bar.hide_frames = false;

    edit_story(&mut a, page, story)?;
    assert!(places(&a, &workspace(&a, None)?) == active, "moved back");
    assert_eq!(others(&a)?, 0, "drawn twice");
    Ok(())
}

// The page beside or below is painted on a strip or a sheet of its own, so its dot could land in
// the wrong place, or be found where it is not drawn.
#[test]
fn a_mark_shows_on_a_page_that_is_not_being_edited() -> R<()> {
    let cap = crate::capture()?;
    for (slot, page, story, facing, pan) in [
        // The page above, from the same linked story and from another. Then the page below.
        (0, 3, 26, false, (0, 500)),
        (0, 3, 29, false, (0, 500)),
        (1, 2, 23, false, (0, -500)),
        // The left sheet of a spread, and the right one.
        (1, 4, 32, true, (270, 0)),
        (0, 1, 8, true, (270, 0)),
    ] {
        let name = format!("slot {slot} from page {page}, story {story}");
        let mut a = marked(&cap, slot)?;
        let home = a.book.as_ref().ok_or("book")?.page;
        a.docks.panels_hidden = true;
        let dot = places(&a, &workspace(&a, None)?);
        let from = a.view.offset;
        a.docks.facing = facing;
        edit_story(&mut a, page, story)?;
        a.canvas_pan(pan);
        let b = a.book.as_ref().ok_or("book")?;
        let to = b.shift(&a.docks, a.view, home).offset;
        let moved = |&(x, y): &(i64, i64)| (x + to.0 - from.0, y + to.1 - from.1);
        let expected: Vec<_> = dot.iter().map(moved).collect();
        assert_eq!(expected.len(), WHOLE, "{name}");
        assert!(places(&a, &workspace(&a, None)?) == expected, "{name}");
        let found = b.drawn_mark(&a.docks, a.view, expected[WHOLE / 2]);
        assert_eq!(found, Some(0), "{name}");
    }
    Ok(())
}

// A linked copy is set afresh each time it is painted, so its marks exist nowhere else. While the
// copy is the one being edited, its guides speak for it.
#[test]
fn a_linked_copy_shows_a_mark_of_its_own() -> R<()> {
    let cap = crate::capture()?;
    let mut a = regression::issue(&cap)?;
    let (source, copy, other) = (24, 29, 28);
    let b = a.book.as_mut().ok_or("book")?;
    let stories = &mut b.work.doc.stories;
    let long = &mut stories[source].paragraphs;
    long.truncate(1);
    long[0].text = "floccinaucinihilipilification".repeat(4);
    long[0].runs = vec![(long[0].text.len(), 0, 0, 0, 0, 0)];
    long[0].style = [2, 0, 19, 25, 0, 0, 0, 0, 0];
    (long[0].heights, long[0].advance) = (vec![], vec![]);
    let (from, to) = (stories[source].id.clone(), stories[copy].id.clone());
    let link = serde_json::json!({"source": from, "style": false, "name": "Long"});
    b.work.doc.pages[3]
        .shared
        .insert(to, ok(serde_json::from_value(link))?);
    edit_story(&mut a, 3, other)?;
    assert_eq!((dots(&workspace(&a, None)?), others(&a)?), (WHOLE, 1));
    edit_story(&mut a, 3, copy)?;
    workspace(&a, None)?;
    assert_eq!(others(&a)?, 0);
    Ok(())
}

#[test]
fn a_dot_the_left_sheet_covers_is_not_found() -> R<()> {
    let cap = crate::capture()?;
    let mut a = marked(&cap, 0)?;
    a.docks.facing = true;
    a.docks.panels_hidden = true;
    edit_story(&mut a, 1, 8)?;
    while a.view.scale > 35 {
        a.canvas_zoom((640, 370), false);
    }
    assert_eq!((dots(&workspace(&a, None)?), others(&a)?), (0, 0));
    Ok(())
}

#[test]
fn pointing_at_the_mark_of_another_story_shows_its_sentence() -> R<()> {
    let cap = crate::capture()?;
    let mut a = marked(&cap, 0)?;
    let page = a.book.as_ref().ok_or("book")?.page;
    edit_story(&mut a, page, HEADING)?;
    let plain = workspace(&a, None)?;
    let on = places(&a, &plain)[WHOLE / 2];
    let beside = (on.0 - 20, on.1);
    let raw = |(x, y): (i64, i64)| (x, y + i64::from(bar::MAGAZINE_HEIGHT));
    a.pointer_moved(raw(beside), bar::MAGAZINE_HEIGHT)?;
    assert!(a.hover_changes(on), "no redraw on to the mark");
    a.pointer_moved(raw(on), bar::MAGAZINE_HEIGHT)?;
    assert!(!a.hover_changes((on.0 + 1, on.1)), "redraw on the mark");
    assert!(a.hover_changes(beside), "no redraw off the mark");

    // The guides of the frame pointed at change too, so look only for the sentence's own paper.
    let boxed = |a: &App, at| -> R<bool> {
        let hover = Hover {
            frame: None,
            ..a.hover(at)
        };
        let (shown, bare) = (workspace(a, Some(hover))?, workspace(a, None)?);
        let mut pairs = bare.iter().zip(&shown);
        Ok(pairs.any(|(before, after)| before != after && *after == 0xf6f4fb))
    };
    assert!(boxed(&a, on)?);
    assert!(!boxed(&a, beside)?);
    // The sheet has moved and the pointer has not. What it is over is found on the new picture.
    a.view.offset.1 -= 30;
    assert!(!boxed(&a, on)?, "the sentence of a mark that has gone");
    a.view.offset.1 += 30;
    assert!(boxed(&a, on)?, "no sentence for a mark that has come");
    Ok(())
}

/// Writes the editing view with a mark, and again with its sentence, to the folder
/// `VERITY_MARKS` names, or else to `verity-marks` in the temporary folder. Run by hand.
#[test]
#[ignore = "writes pictures for a person to judge"]
fn draw_the_mark_and_its_sentence() -> R<()> {
    let folder = std::env::var_os("VERITY_MARKS").map_or_else(
        || std::env::temp_dir().join("verity-marks"),
        std::path::PathBuf::from,
    );
    ok(std::fs::create_dir_all(&folder))?;
    let cap = crate::capture()?;
    let a = marked(&cap, 0)?;
    let plain = workspace(&a, None)?;
    let on = places(&a, &plain)[WHOLE / 2];
    let hover = Hover {
        frame: None,
        ..a.hover(on)
    };
    let pointed = workspace(&a, Some(hover))?;
    let width = a.view.size.0;
    for (name, pixels) in [("mark", plain), ("sentence", pointed)] {
        let height = pixels.len() as u32 / width;
        let picture = image::RgbImage::from_fn(width, height, |x, y| {
            let [_, red, green, blue] = pixels[(y * width + x) as usize].to_be_bytes();
            image::Rgb([red, green, blue])
        });
        ok(picture.save(folder.join(format!("{name}.png"))))?;
    }
    Ok(())
}

#[test]
fn the_sheet_beside_does_not_cut_the_sentence() -> R<()> {
    let cap = crate::capture()?;
    let mut a = marked(&cap, 1)?;
    a.docks.facing = true;
    a.docks.panels_hidden = true;
    // On the left page of a spread, and so far out that the sheet is narrower than the sentence.
    while a.view.scale > 35 {
        a.canvas_zoom((640, 370), false);
    }
    let spine = a.view.screen(a.view.paper_size.0, 0).0 as usize;
    let hover = Hover {
        frame: None,
        mark: Some(0),
        at: (0, 0),
    };
    let (plain, pointed) = (workspace(&a, None)?, workspace(&a, Some(hover))?);
    let width = a.view.size.0 as usize;
    let changed = (0..plain.len()).filter(|&i| plain[i] != pointed[i]);
    let places: Vec<_> = changed.map(|i| (i % width, i / width)).collect();
    let (left, right) = (
        places.iter().map(|p| p.0).min(),
        places.iter().map(|p| p.0).max(),
    );
    let (top, bottom) = (places.first().map(|p| p.1), places.last().map(|p| p.1));
    let (Some(left), Some(right), Some(top), Some(bottom)) = (left, right, top, bottom) else {
        return Err("no sentence".into());
    };
    for corner in [(left, top), (right, top), (left, bottom), (right, bottom)] {
        assert_eq!(
            pointed[corner.1 * width + corner.0],
            DOT,
            "{corner:?} is cut"
        );
    }
    assert!(left < spine && spine < right, "the sentence does not cross");
    assert_eq!(bottom - top + 1, 42);
    Ok(())
}
