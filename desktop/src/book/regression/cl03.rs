//! Page feedback wording, and Add after typing through the dock and search.
use super::*;
use pages::Action::{Add, Delete, Move};
use workspace::Do;

const UPDATED: &str = "Pages updated   /   Ctrl+Z to undo";
const DELETED: &str = "Page deleted   /   Ctrl+Z to undo";
const REPLACEABLE: &str = "Page deleted. Overflow can create a replacement. Ctrl+Z to undo";
const RETAINED: &str = "Deleted page retained in thread history. Ctrl+Z restores it";

/// Leaves one unpublished paragraph in the focused story.
fn typed(a: &mut App) -> R<(usize, Vec<u8>)> {
    a.set_mode(Mode::Text);
    a.editor.place_test_caret(0, 0)?;
    a.editor.paste("Typed before the page command.\r\n")?;
    Ok((a.book.as_ref().unwrap().active, bytes(a)?))
}

fn search(a: &mut App, query: &str) -> R<()> {
    shortcut(a, "k")?;
    type_in(a, query)?;
    key(a, N::Enter)
}

fn silent(a: &App) {
    let report = a.bar.report.as_str();
    assert!(
        ![UPDATED, DELETED, REPLACEABLE, RETAINED]
            .iter()
            .any(|msg| report.starts_with(msg)),
        "{report}"
    );
}

fn delete_reports(a: &mut App, wording: &str) -> R<()> {
    let b = a.book.as_ref().unwrap();
    let (n, pages) = (b.visible_page(), b.work.paging.order.len());
    a.execute(Do::Page(Delete))?;
    let b = a.book.as_ref().unwrap();
    assert!(a.bar.report.starts_with(wording), "{}", a.bar.report);
    assert!(!a.bar.report.contains("Pages updated"));
    assert!(
        !b.work.paging.order.contains(&n),
        "{:?}",
        b.work.paging.order
    );
    assert!(b.work.sequence().removed.contains(&n));
    if wording == REPLACEABLE {
        // Contents still need the space. Reflow supplies a different sheet.
        assert_eq!(
            b.work.paging.order.len(),
            pages,
            "{:?}",
            b.work.paging.order
        );
        assert!(
            b.work
                .paging
                .order
                .iter()
                .any(|&i| i >= pages && b.work.doc.pages[i].auto.is_some())
        );
    } else {
        assert_eq!(b.work.paging.order.len(), pages - 1);
    }
    Ok(())
}

/// Grow the contents onto two automatic pages and select the first.
fn automatic_page(a: &mut App) -> R<()> {
    let active = a.book.as_ref().unwrap().active;
    for j in 0..36 {
        a.execute(Do::AddText)?;
        type_in(a, &format!("Section {j}"))?;
        a.assign(fields::Action::Heading(2))?;
    }
    a.jump_heading(10)?;
    a.assign(fields::Action::Contents(3))?;
    a.book.as_mut().unwrap().focus(&mut a.editor, 2, active)?;
    a.visit(8)?;
    let b = a.book.as_ref().unwrap();
    assert_eq!(b.visible_page(), 8);
    assert!(b.work.doc.pages[8].auto.is_some());
    Ok(())
}

#[test]
fn cl03_add_after_typing_reports_update_by_dock_and_search() -> R<()> {
    let cap = capture()?;
    for dock in [true, false] {
        let mut a = issue(&cap)?;
        let (story, text) = typed(&mut a)?;
        let pages = a.book.as_ref().unwrap().work.doc.pages.len();
        if dock {
            dock_drag(&mut a, (82, 56), (82, 56))?;
        } else {
            search(&mut a, "add page")?;
        }
        let b = a.book.as_ref().unwrap();
        assert!(b.work.doc.pages.len() > pages && b.visible_page() == b.work.doc.pages.len() - 1);
        assert!(a.bar.palette.is_none() && b.changes.dirty && b.changes.history_dirty);
        assert!(ok(serde_json::to_vec(&b.work.doc.stories[story]))? == text);
        assert!(
            a.bar.report.starts_with(UPDATED),
            "dock={dock} {}",
            a.bar.report
        );
        assert_eq!(b.work.doc.pages.len(), pages + 1);
    }
    Ok(())
}

#[test]
fn cl03_delete_names_ordinary_linked_and_automatic_pages() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    a.execute(Do::Page(Add))?;
    delete_reports(&mut a, DELETED)?;
    let mut a = issue(&cap)?;
    assert_eq!(a.book.as_ref().unwrap().visible_page(), 2);
    delete_reports(&mut a, RETAINED)?;
    let mut a = issue(&cap)?;
    automatic_page(&mut a)?;
    delete_reports(&mut a, REPLACEABLE)
}

#[test]
fn cl03_stale_search_add_keeps_typing_and_claims_nothing() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    a.execute(Do::Page(Move(2, 1, true)))?;
    silent(&a);
    assert_eq!(
        a.execute(Do::Page(Move(2, 2, false))).unwrap_err(),
        "Choose two different pages"
    );
    silent(&a);
    let (story, text) = typed(&mut a)?;
    let (pages, order) = {
        let b = a.book.as_ref().unwrap();
        (b.work.doc.pages.clone(), b.work.paging.order.clone())
    };
    shortcut(&mut a, "k")?;
    type_in(&mut a, "add page")?;
    // Focus moves after the search captured its page and before the command runs.
    a.book.as_mut().unwrap().viewing.browse = Some(4);
    assert_eq!(
        key(&mut a, N::Enter).unwrap_err(),
        "Search target changed. Reopen search."
    );
    silent(&a);
    let b = a.book.as_mut().unwrap();
    assert!(a.bar.palette.is_none() && b.work.doc.pages == pages && b.work.paging.order == order);
    b.viewing.browse = None;
    assert!(bytes(&mut a)? == text);
    search(&mut a, "add page")?;
    let b = a.book.as_ref().unwrap();
    assert_eq!(
        (b.work.doc.pages.len(), b.visible_page()),
        (pages.len() + 1, pages.len())
    );
    assert!(ok(serde_json::to_vec(&b.work.doc.stories[story]))? == text);
    assert!(a.bar.report.starts_with(UPDATED), "{}", a.bar.report);
    Ok(())
}
