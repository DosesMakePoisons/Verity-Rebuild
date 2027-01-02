//! Check the margin marks in an open publication: they are on the editing page alone, and the
//! sentence of one is never cut by the sheet beside it.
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
