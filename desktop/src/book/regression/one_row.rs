//! A publication cut to one row of pages scrolls, zooms and resizes without a crash (DEEP_UI_E-07).
//! The canvases are 1000 wide, below the 1090 at which docks take canvas height, so the canvas
//! is as tall as the window. Room is canvas height less sheet height; a lone row that fits sits
//! at room / 2, and an odd room may put it either side of the half but never lets it move.
use super::*;

// Cut the issue down to its last `keep` pages through the Pages panel action, then fit the page.
fn trimmed(cap: &Capture, size: (u32, u32), keep: usize) -> R<App<'_>> {
    let mut a = issue(cap)?;
    a.canvas_resize(size);
    for i in 0..8 - keep {
        a.visit(i)?;
        a.page_action(pages::Action::Delete)?;
    }
    a.fit_page()?;
    let p = a.view.screen(320, 420);
    move_pointer(&mut a, p)?;
    Ok(a)
}
fn room(a: &App) -> i64 {
    i64::from(a.docks.canvas_height(a.view)) - a.view.sheet_height()
}
fn zoom_wheel(a: &mut App, dy: f64) -> R<()> {
    a.mods = ModifiersState::CONTROL;
    let result = scroll_by(a, dy);
    a.mods = ModifiersState::empty();
    result
}
// Rule DEEP_UI_E-07: the row is within one pixel of centred, and no wheel step either way moves it.
fn pinned(a: &mut App) -> R<i64> {
    let (y, r) = (a.view.offset.1, room(a));
    assert!(y == r / 2 || y == r - r / 2, "row at {y} for room {r}");
    for dy in [-10., 25., -1e6, 1e6] {
        scroll_by(a, dy)?;
        assert_eq!(
            a.view.offset.1, y,
            "a wheel step of {dy} moved the lone row"
        );
    }
    let b = a.book.as_ref().unwrap();
    assert_eq!((b.work.paging.order.len(), b.visible_page()), (1, b.page));
    Ok(y)
}

// Rule DEEP_UI_E-07, wheel route: scale 102 gives an 857 sheet, so room 900 - 857 = 43 is odd.
#[test]
fn scroll_rows_one_page_wheel_odd_room() -> R<()> {
    let cap = capture()?;
    let mut a = trimmed(&cap, (1000, 900), 1)?;
    assert_eq!(a.book.as_ref().unwrap().work.paging.order, [7]);
    assert_eq!(
        (a.view.scale, a.view.sheet_height(), room(&a)),
        (102, 857, 43)
    );
    scroll_by(&mut a, -10.)?;
    pinned(&mut a)?;
    Ok(())
}

// Rule DEEP_UI_E-07, zoom routes: Ctrl+wheel out to 92 gives a 773 sheet and room 127; the toolbar
// zoom back in to 102 gives room 43. Both are odd.
#[test]
fn scroll_rows_one_page_zoom_odd_room() -> R<()> {
    let cap = capture()?;
    let mut a = trimmed(&cap, (1000, 900), 1)?;
    zoom_wheel(&mut a, -36.)?;
    assert_eq!(
        (a.view.scale, a.view.sheet_height(), room(&a)),
        (92, 773, 127)
    );
    pinned(&mut a)?;
    a.tool(Tool::Zoom(1))?;
    assert_eq!((a.view.scale, room(&a)), (102, 43));
    pinned(&mut a)?;
    Ok(())
}

// Rule DEEP_UI_E-07, resize route: a wheel step at room 901 - 857 = 44 starts browsing, so the
// resize to 900 high goes through the scroll limits with room 43.
#[test]
fn scroll_rows_one_page_resize_odd_room() -> R<()> {
    let cap = capture()?;
    let mut a = trimmed(&cap, (1000, 901), 1)?;
    assert_eq!(room(&a), 44);
    scroll_by(&mut a, -10.)?;
    assert!(a.book.as_ref().unwrap().viewing.browse.is_some());
    a.canvas_resize((1000, 900));
    assert_eq!(
        (a.view.size, a.view.scale, room(&a)),
        ((1000, 900), 102, 43)
    );
    pinned(&mut a)?;
    Ok(())
}

// Rule DEEP_UI_E-07 neighbour, HEAD layout unchanged: an even room centres the lone row exactly,
// 44 / 2 = 22 at scale 102 and 128 / 2 = 64 after zooming out to 92.
#[test]
fn scroll_rows_one_page_even_room() -> R<()> {
    let cap = capture()?;
    let mut a = trimmed(&cap, (1000, 901), 1)?;
    scroll_by(&mut a, -10.)?;
    assert_eq!((room(&a), pinned(&mut a)?), (44, 22));
    zoom_wheel(&mut a, -36.)?;
    assert_eq!((a.view.scale, room(&a), pinned(&mut a)?), (92, 128, 64));
    Ok(())
}

// Rule DEEP_UI_E-07 neighbour, HEAD layout unchanged: two rows with odd room 43 and pitch 857 + 36
// scroll from the first row at 43 / 2 = 21 down to the second row at 43 - 21 - 893 = -871.
#[test]
fn scroll_rows_two_pages_odd_room() -> R<()> {
    let cap = capture()?;
    let mut a = trimmed(&cap, (1000, 900), 2)?;
    assert_eq!(
        (a.book.as_ref().unwrap().work.paging.order.clone(), room(&a)),
        (vec![6, 7], 43)
    );
    scroll_by(&mut a, -10.)?;
    assert_eq!(a.view.offset.1, 11);
    scroll_by(&mut a, 1e6)?;
    assert_eq!(
        (a.view.offset.1, a.book.as_ref().unwrap().visible_page()),
        (21, 6)
    );
    scroll_by(&mut a, -1e6)?;
    assert_eq!(
        (a.view.offset.1, a.book.as_ref().unwrap().visible_page()),
        (-871, 7)
    );
    assert_eq!(a.book.as_ref().unwrap().page, 6);
    Ok(())
}

// Rule DEEP_UI_E-07 neighbour, HEAD layout unchanged: zoomed in to 112 the 941 sheet overruns the
// 900 canvas, room -41, and the lone row keeps the 18 pixel margin: from 18 down to -41 - 18 = -59.
#[test]
fn scroll_rows_one_page_taller_than_canvas() -> R<()> {
    let cap = capture()?;
    let mut a = trimmed(&cap, (1000, 900), 1)?;
    zoom_wheel(&mut a, 36.)?;
    assert_eq!(
        (a.view.scale, a.view.sheet_height(), room(&a)),
        (112, 941, -41)
    );
    scroll_by(&mut a, 1e6)?;
    assert_eq!(a.view.offset.1, 18);
    scroll_by(&mut a, -1e6)?;
    assert_eq!(a.view.offset.1, -59);
    scroll_by(&mut a, 30.)?;
    assert_eq!(a.view.offset.1, -29);
    Ok(())
}

// Rule DEEP_UI_E-07, facing pages: one page is one spread. Fitting 1000 wide less the 568 inset
// to a 1280 spread gives scale 33, a 278 sheet and odd room 901 - 278 = 623.
#[test]
fn scroll_rows_one_spread_facing_odd_room() -> R<()> {
    let cap = capture()?;
    let mut a = trimmed(&cap, (1000, 901), 1)?;
    a.execute(workspace::Do::Spreads)?;
    a.fit_page()?;
    assert!(a.docks.facing);
    assert_eq!(
        (a.view.scale, a.view.sheet_height(), room(&a)),
        (33, 278, 623)
    );
    scroll_by(&mut a, -10.)?;
    pinned(&mut a)?;
    Ok(())
}
