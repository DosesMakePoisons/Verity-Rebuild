//! R1.14–15 and R1.23–26. Use the actual toolbar and retained commands.
// H9 reason: Every visit case drives the same three toolbar choices through the shared fail_add, choice and navigate helpers, and is read together to see that no route is missed.
use super::*;
use crate::editing::interruption::{
    Point::{self, *},
    failure,
};
use acceptance::{Step, observe, trial::parts};
use workspace::{button_action, button_x};

mod cl08;
mod cl09;

const AGAIN: &str = "Visit page again";
const STAY: &str = "Stay here";
const UNDO: &str = "Undo page addition";

fn view(a: &App) -> (usize, usize, Option<usize>, (i64, i64)) {
    let b = a.book.as_ref().unwrap();
    (b.active, b.page, b.viewing.browse, a.view.offset)
}
fn click(a: &mut App, label: &str) -> R<()> {
    let x = button_x(a, label)?;
    studio_press(a, x, 12)
}
fn fail_add(a: &mut App, point: Point) -> R<()> {
    a.view.offset = (51, 73);
    let prior = view(a);
    let selection = a.editor.locations();
    let stamp = a.editor.draft_stamp();
    let b = a.book.as_ref().unwrap();
    let count = b.work.total();
    let before = history(b)?;
    let reason = failure(point, || a.execute(Do::Page(Add)));
    println!("Interrupted {point:?} {reason}");
    assert!(reason.contains("page was added") && reason.contains(&format!("{point:?}")));
    assert_eq!(prior, view(a));
    assert_eq!(selection, a.editor.locations());
    assert!(a.editor.matches_draft(&stamp));
    let b = a.book.as_ref().unwrap();
    assert_eq!(b.work.total(), count + 1);
    assert_eq!(history(b)?, [before[0] + 1, 0]);
    assert!(a.transforming() && b.changes.dirty && !b.retry_available());
    assert!(
        b.editors[b.active].is_none() && b.editors.iter().flatten().count() + 1 == b.editors.len()
    );
    for label in [AGAIN, STAY, UNDO] {
        button_x(a, label)?;
    }
    Ok(())
}
fn choice(action: &str, point: Point) -> R<()> {
    let cap = capture()?;
    for select in [false, true] {
        let mut a = issue(&cap)?;
        paragraph(&mut a)?;
        let i = a.book.as_ref().unwrap().active;
        if select {
            a.enter_select();
        }
        fail_add(&mut a, point)?;
        let again = button_action(&a, AGAIN)?;
        let prior = view(&a);
        let b = a.book.as_ref().unwrap();
        let doc = b.work.live.document.clone();
        let (result, trace) = observe(None, || click(&mut a, action));
        result?;
        if action != UNDO {
            assert!(trace.is_empty(), "{trace:?}");
            let b = a.book.as_ref().unwrap();
            assert_eq!(doc, b.work.live.document);
            assert_eq!(history(b)?, [1, 0]);
            assert_eq!(b.visible_page(), if action == AGAIN { 8 } else { prior.1 });
            assert!(a.transforming());
        }
        assert!(button_x(&a, AGAIN).is_err());
        let after = view(&a);
        a.execute(again)?;
        assert_eq!(after, view(&a));
        if action != UNDO {
            shortcut(&mut a, "z")?;
        }
        let b = a.book.as_ref().unwrap();
        assert_eq!(b.work.total(), 8);
        assert_eq!(history(b)?, [0, 1]);
        assert_eq!(
            b.work.doc.stories[i].paragraphs[0].text,
            "A paragraph before Add."
        );
        shortcut(&mut a, "y")?;
        assert_eq!(a.book.as_ref().unwrap().work.total(), 9);
    }
    Ok(())
}
#[test]
fn visit15_stay() -> R<()> {
    choice(STAY, BeforeVisit)
}
#[test]
fn visit15_undo() -> R<()> {
    choice(UNDO, VisitLookup)
}
#[test]
fn visit15_retry() -> R<()> {
    choice(AGAIN, VisitSync)
}
#[test]
fn visit15_final_frame() -> R<()> {
    choice(AGAIN, VisitFrames)
}
#[test]
fn visit15_after_view_starts() -> R<()> {
    choice(STAY, VisitPresented)
}

#[test]
fn visit15_repeat_failure_then_fresh_add() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    fail_add(&mut a, BeforeVisit)?;
    let prior = view(&a);
    let again = button_action(&a, AGAIN)?;
    let message = failure(VisitPresented, || a.execute(again));
    assert!(message.contains("VisitPresented"));
    assert_eq!(view(&a), prior);
    a.execute(again)?;
    a.page_action(Add)?;
    let b = a.book.as_ref().unwrap();
    assert_eq!((b.work.total(), b.page, history(b)?), (10, 9, [2, 0]));
    Ok(())
}

#[test]
fn visit15_stale_order_and_identity() -> R<()> {
    let cap = capture()?;
    for fault in 0..6 {
        let mut a = issue(&cap)?;
        fail_add(&mut a, BeforeVisit)?;
        let again = button_action(&a, AGAIN)?;
        let undo = button_action(&a, UNDO)?;
        let b = a.book.as_mut().unwrap();
        match fault {
            0 => b.work.paging.order.swap(5, 6),
            1 => b.work.doc.pages[8].id = uid(),
            2 => b.work.live.slots.swap(5, 6),
            3 => b.work.doc.pages[0]
                .sequence
                .as_mut()
                .unwrap()
                .pages
                .swap(5, 6),
            4 => b.object_history(&mut a.editor, false)?,
            _ => {
                b.work.paging.order.retain(|&i| i != 8);
            }
        }
        let prior = view(&a);
        let b = a.book.as_ref().unwrap();
        let doc = b.work.live.document.clone();
        let pages = b.work.doc.pages.clone();
        let h = history(b)?;
        assert!(a.execute(undo).is_err());
        assert!(a.execute(again).unwrap_err().contains("changed"));
        assert_eq!(view(&a), prior);
        let b = a.book.as_ref().unwrap();
        assert!(doc == b.work.live.document && pages == b.work.doc.pages);
        assert_eq!(h, history(b)?);
    }
    Ok(())
}

#[test]
fn visit15_intervening_history() -> R<()> {
    let cap = capture()?;
    for fault in 0..4 {
        let mut a = issue(&cap)?;
        fail_add(&mut a, BeforeVisit)?;
        let undo = button_action(&a, UNDO)?;
        intervene(&mut a, fault)?;
        let b = a.book.as_ref().unwrap();
        let old = parts(b, &a.editor)?;
        let prior = view(&a);
        assert!(a.execute(undo).is_err());
        assert!(old == parts(a.book.as_ref().unwrap(), &a.editor)?);
        assert_eq!(prior, view(&a));
        click(&mut a, AGAIN)?;
        let b = a.book.as_ref().unwrap();
        assert_eq!(b.page, 8);
        assert_eq!(b.work.total(), 9);
    }
    Ok(())
}

#[test]
fn visit15_no_publication_on_follow_up() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    a.asset_action(assets::Action::Jump(2, 1))?;
    a.library_action(library::Action::Create(false))?;
    a.visit(4)?;
    a.library_action(library::Action::Place(0))?;
    a.library_action(library::Action::Source(0))?;
    paragraph(&mut a)?;
    let b = a.book.as_mut().unwrap();
    let story = b.active;
    let old = history(b)?;
    let prior = b.work.doc.pages[4].objects.last().unwrap().asset.clone();
    b.select_art(Some(1));
    let image = ok(STANDARD.decode(&b.work.doc.assets["2"]))?;
    b.import_named(&image, "Signal.png".into())?;
    assert_ne!(prior, b.work.doc.pages[4].objects.last().unwrap().asset);
    let (result, trace) = observe(None, || a.page_action(Add));
    result?;
    let b = a.book.as_ref().unwrap();
    assert_eq!(
        b.work.doc.stories[story].paragraphs[0].text,
        "A paragraph before Add."
    );
    assert_eq!(
        b.work.doc.pages[4].objects.last().unwrap().asset,
        b.work.doc.pages[2].objects[1].asset
    );
    println!("Add with picture and paragraph {trace:?}");
    assert_eq!(history(b)?, [old[0] + 2, 0]);
    assert_eq!(trace.iter().filter(|&&s| s == Step::Flow).count(), 2);
    Ok(())
}

#[test]
fn visit15_saved_retry_is_view_only() -> R<()> {
    let cap = capture()?;
    let file = Trial::new()?;
    let mut a = issue(&cap)?;
    fail_add(&mut a, BeforeVisit)?;
    save(&mut a, &file.path())?;
    let b = a.book.as_ref().unwrap();
    let before = parts(b, &a.editor)?;
    let doc = b.work.live.document.clone();
    let (result, trace) = observe(None, || click(&mut a, AGAIN));
    result?;
    assert!(trace.is_empty());
    let b = a.book.as_ref().unwrap();
    assert!(!b.changes.dirty && !b.changes.history_dirty);
    assert_eq!(doc, b.work.live.document);
    assert!(before == parts(b, &a.editor)?);
    assert_eq!(b.page, 8);
    reopen(&mut a, &file.path())?;
    assert!(button_x(&a, AGAIN).is_err());
    Ok(())
}

#[test]
fn visit15_same_other_and_browse() -> R<()> {
    let cap = capture()?;
    for route in 0..3 {
        for point in [VisitSync, VisitLookup, VisitFrames, VisitPresented] {
            let mut a = issue(&cap)?;
            let page = destination(&mut a, route)?;
            a.view.offset = (29, 36);
            let prior = view(&a);
            let selection = a.editor.locations();
            let stamp = a.editor.draft_stamp();
            let steps = history(a.book.as_ref().unwrap())?;
            failure(point, || a.visit(page));
            assert_eq!(prior, view(&a));
            assert!(a.editor.matches_draft(&stamp));
            assert_eq!(selection, a.editor.locations());
            a.visit(page)?;
            let b = a.book.as_ref().unwrap();
            assert_eq!(b.visible_page(), page);
            assert_eq!(b.viewing.browse.is_some(), route == 2);
            assert_eq!(steps, history(b)?);
        }
    }
    Ok(())
}

fn navigate(a: &mut App, route: usize) -> R<()> {
    match route {
        0 => {
            let (_, p) = a.book.as_ref().unwrap().sheet_at(&a.docks, a.view, 1)?;
            let pt = (p.0 + 10, p.1 - 24);
            dock_drag(a, pt, pt)
        }
        1 => key(a, N::PageUp),
        2 => key(a, N::PageDown),
        _ => a.asset_action(assets::Action::Jump(3, 0)),
    }
}
#[test]
fn visit15_navigation_controls() -> R<()> {
    let cap = capture()?;
    for route in 0..4 {
        let mut a = issue(&cap)?;
        let b = a.book.as_mut().unwrap();
        b.work.doc.pages[2].paper ^= 0xff;
        b.publish(&a.editor)?;
        b.object_history(&mut a.editor, false)?;
        b.focus(&mut a.editor, 2, b.active)?;
        let i = b.active;
        paragraph(&mut a)?;
        navigate(&mut a, route)?;
        let b = a.book.as_ref().unwrap();
        let t = &b.work.doc.stories[i].paragraphs;
        assert_eq!(
            t.iter()
                .filter(|p| p.text == "A paragraph before Add.")
                .count(),
            1
        );
        println!(
            "Navigation route {route}, page {}, history {:?}",
            b.visible_page(),
            history(b)?
        );
        assert_eq!(b.visible_page(), if route < 2 { 1 } else { 3 });
        if route == 3 {
            assert_eq!(b.single_art(), Some(0));
        }
        let doc = b.work.live.document.clone();
        a.visit(2)?;
        navigate(&mut a, route)?;
        let b = a.book.as_ref().unwrap();
        assert_eq!(doc, b.work.live.document);
        assert_eq!(history(b)?, [0, 1]);
    }
    Ok(())
}
#[test]
fn visit15_hidden_contents_control() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    a.jump_heading(10)?;
    a.assign(fields::Action::Contents(3))?;
    a.visit(8)?;
    let b = a.book.as_mut().unwrap();
    let old = history(b)?;
    b.work.doc.pages[1]
        .fields
        .remove(&b.work.doc.stories[10].id);
    a.sync_page(a.editor.slot_index())?;
    let b = a.book.as_ref().unwrap();
    assert_eq!(b.visible_page(), 1);
    assert_eq!(history(b)?, [old[0] + 1, 0]);
    let doc = b.work.live.document.clone();
    a.sync_page(a.editor.slot_index())?;
    assert_eq!(doc, a.book.as_ref().unwrap().work.live.document);
    Ok(())
}

#[test]
fn visit15_move_or_delete_before_retry() -> R<()> {
    let cap = capture()?;
    for remove in [false, true] {
        let mut a = issue(&cap)?;
        fail_add(&mut a, BeforeVisit)?;
        let again = button_action(&a, AGAIN)?;
        if remove {
            a.visit(8)?;
            a.page_action(Delete)?;
        } else {
            a.page_action(Move(8, 5, true))?;
        }
        let prior = view(&a);
        let b = a.book.as_ref().unwrap();
        let old = parts(b, &a.editor)?;
        assert!(a.execute(again).unwrap_err().contains("changed"));
        assert_eq!(prior, view(&a));
        assert!(old == parts(a.book.as_ref().unwrap(), &a.editor)?);
        a.page_action(Add)?;
    }
    Ok(())
}
#[test]
fn visit15_missing_secondary_editor() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    fail_add(&mut a, BeforeVisit)?;
    let again = button_action(&a, AGAIN)?;
    let prior = view(&a);
    let slot = a
        .book
        .as_mut()
        .unwrap()
        .editors
        .last_mut()
        .unwrap()
        .take()
        .unwrap();
    assert!(a.execute(again).is_err());
    assert_eq!(prior, view(&a));
    *a.book.as_mut().unwrap().editors.last_mut().unwrap() = Some(slot);
    a.execute(again)?;
    assert_eq!(a.book.as_ref().unwrap().page, 8);
    Ok(())
}
#[test]
fn visit15_undo_refuses_changed_entry_and_dependencies() -> R<()> {
    let cap = capture()?;
    for fault in 0..3 {
        let mut a = issue(&cap)?;
        fail_add(&mut a, BeforeVisit)?;
        let undo = button_action(&a, UNDO)?;
        let b = a.book.as_mut().unwrap();
        match fault {
            0 => b.work.art.add_visit_peer(),
            1 => b.work.doc.stories.last_mut().unwrap().frames[0].page = 0,
            _ => {
                b.work.doc.pages[8].paper ^= 0xff;
                b.work.art.observed.clone_from(&b.work.doc.pages);
            }
        }
        let orig = parts(b, &a.editor)?;
        let doc = b.work.live.document.clone();
        assert!(a.execute(undo).is_err());
        let b = a.book.as_ref().unwrap();
        assert_eq!(doc, b.work.live.document);
        assert!(orig == parts(b, &a.editor)?);
    }
    Ok(())
}
#[test]
fn visit15_retry_does_not_apply_later_draft() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    fail_add(&mut a, BeforeVisit)?;
    let again = button_action(&a, AGAIN)?;
    let undo = button_action(&a, UNDO)?;
    paragraph(&mut a)?;
    let prior = view(&a);
    let stamp = a.editor.draft_stamp();
    let doc = a.book.as_ref().unwrap().work.live.document.clone();
    for cmd in [again, undo] {
        assert!(a.execute(cmd).is_err());
    }
    assert_eq!(prior, view(&a));
    assert!(a.editor.matches_draft(&stamp));
    let b = a.book.as_mut().unwrap();
    assert_eq!(doc, b.work.live.document);
    b.publish(&a.editor)?;
    a.execute(again)?;
    assert_eq!(a.book.as_ref().unwrap().page, 8);
    Ok(())
}
#[test]
fn visit15_undo_failure_keeps_both_stacks() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    fail_add(&mut a, BeforeVisit)?;
    let undo = button_action(&a, UNDO)?;
    let prior = view(&a);
    let b = a.book.as_ref().unwrap();
    let before = parts(b, &a.editor)?;
    let live = b.work.live.clone();
    failure(VisitFrames, || a.execute(undo));
    let b = a.book.as_ref().unwrap();
    assert!(b.work.live == live && before == parts(b, &a.editor)?);
    assert_eq!(view(&a), prior);
    a.execute(undo)?;
    assert_eq!(a.book.as_ref().unwrap().work.total(), 8);
    Ok(())
}

fn intervene(a: &mut App, fault: usize) -> R<()> {
    let b = a.book.as_mut().unwrap();
    if fault < 2 {
        b.work.doc.pages[3].paper ^= 0xff;
        b.publish(&a.editor)?;
        if fault == 1 {
            b.object_history(&mut a.editor, false)?;
        }
    } else {
        paragraph(a)?;
        let b = a.book.as_mut().unwrap();
        b.publish(&a.editor)?;
        if fault == 3 {
            b.story_history(&mut a.editor, false)?;
            // Complete the ordinary input event before asking only for a visit.
            b.publish(&a.editor)?;
        }
    }
    Ok(())
}

fn destination(a: &mut App, route: usize) -> R<usize> {
    let b = a.book.as_mut().unwrap();
    let page = if route == 0 {
        let i = b
            .work
            .doc
            .stories
            .iter()
            .position(|t| t.frames.iter().any(|f| f.page == 2))
            .unwrap();
        b.focus(&mut a.editor, 2, i)?;
        2
    } else {
        3
    };
    if route == 2 {
        for f in b
            .work
            .doc
            .stories
            .iter_mut()
            .flat_map(|t| &mut t.frames)
            .filter(|f| f.page == 3)
        {
            f.page = 4;
        }
    }
    Ok(page)
}

#[test]
fn visit15_pointer_retry_leaves_ordinary_draft_unpublished() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    fail_add(&mut a, BeforeVisit)?;
    paragraph(&mut a)?;
    let doc = a.book.as_ref().unwrap().work.live.document.clone();
    let prior = view(&a);
    let (result, trace) = observe(None, || click(&mut a, AGAIN));
    assert!(result.is_err() && trace.is_empty(), "{result:?} {trace:?}");
    assert_eq!(prior, view(&a));
    assert_eq!(a.book.as_ref().unwrap().work.live.document, doc);
    Ok(())
}

#[test]
fn visit15_deleted_source_uses_surviving_view() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    failure(VisitPresented, || a.page_action(Delete));
    let b = a.book.as_ref().unwrap();
    assert!(b.work.paging.order.contains(&b.page) && a.transforming());
    assert_eq!((b.work.total(), b.visible_page()), (7, 3));
    assert!(button_x(&a, UNDO).is_err());
    click(&mut a, STAY)?;
    shortcut(&mut a, "z")?;
    assert_eq!(a.book.as_ref().unwrap().work.total(), 8);
    Ok(())
}
#[test]
fn visit15_failed_survivor_preparation_refuses_delete() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let old = view(&a);
    let before = orders(a.book.as_ref().unwrap());
    failure(VisitFrames, || a.page_action(Delete));
    assert_eq!(old, view(&a));
    let b = a.book.as_ref().unwrap();
    assert_eq!(before, orders(b));
    assert_eq!(history(b)?, [0, 0]);
    Ok(())
}

#[test]
fn visit15_special_undo_saved_then_reopened() -> R<()> {
    let cap = capture()?;
    let file = Trial::new()?;
    let mut a = issue(&cap)?;
    fail_add(&mut a, BeforeVisit)?;
    let id = a.book.as_ref().unwrap().work.live.slots[8];
    click(&mut a, UNDO)?;
    save(&mut a, &file.path())?;
    reopen(&mut a, &file.path())?;
    let b = a.book.as_mut().unwrap();
    assert_eq!(b.work.total(), 8);
    b.object_history(&mut a.editor, true)?;
    assert_eq!(b.work.total(), 9);
    assert_eq!(b.work.live.slots[8], id);
    Ok(())
}

#[test]
fn visit15_linked_typing_and_manual_retry() -> R<()> {
    let cap = capture()?;
    let file = Trial::new()?;
    let mut a = issue(&cap)?;
    let i = linked(&mut a, &file.path())?;
    failure(BeforeVisit, || a.page_action(Add));
    let b = a.book.as_ref().unwrap();
    assert_eq!(b.work.paging.order, [0, 1, 9, 8, 2, 3, 4, 5, 6, 7]);
    assert_eq!(
        b.work.doc.stories[i].paragraphs[0].text,
        "Hello Hello Hello"
    );
    click(&mut a, AGAIN)?;
    assert_eq!(a.book.as_ref().unwrap().page, 9);
    shortcut(&mut a, "z")?;
    let b = a.book.as_ref().unwrap();
    assert_eq!(b.work.paging.order, [0, 1, 8, 2, 3, 4, 5, 6, 7]);
    assert_eq!(
        b.work.doc.stories[i].paragraphs[0].text,
        "Hello Hello Hello"
    );
    Ok(())
}

#[test]
fn visit15_second_click_never_hits_replacement_toolbar() -> R<()> {
    let cap = capture()?;
    for label in [AGAIN, STAY, UNDO] {
        let mut a = issue(&cap)?;
        fail_add(&mut a, BeforeVisit)?;
        let x = button_x(&a, label)?;
        studio_press(&mut a, x, 12)?;
        let prior = view(&a);
        let b = a.book.as_ref().unwrap();
        let layout = a.docks.active();
        let steps = history(b)?;
        studio_press(&mut a, x, 12)?;
        let b = a.book.as_ref().unwrap();
        assert!(a.bar.palette.is_none(), "{label}");
        assert_eq!(a.docks.active(), layout);
        assert_eq!(view(&a), prior);
        assert_eq!(history(b)?, steps);
    }
    Ok(())
}
