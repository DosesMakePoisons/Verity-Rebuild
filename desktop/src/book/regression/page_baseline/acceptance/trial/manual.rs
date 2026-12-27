//! R1.20–22. Exercise the real page commands and both persisted history directions.
use super::*;
use crate::editing::interruption::{Point::VisitPresented, failure};
use pages::Action::Duplicate;
mod admission;
mod survivors;

fn share(a: &mut App) -> R<()> {
    a.asset_action(assets::Action::Jump(2, 1))?;
    a.library_action(library::Action::Create(false))?;
    a.visit(2)
}

pub(super) fn round_trip(a: &mut App, old: &Orders) -> R<()> {
    let dir = Trial::new()?;
    let path = dir.path();
    let b = a.book.as_ref().unwrap();
    let done = orders(b);
    let doc = b.work.live.document.clone();
    let slots = b.work.live.slots.clone();
    let page = b.work.doc.pages.clone();
    let text = ok(serde_json::to_vec(&b.work.doc.stories))?;
    let links = b.work.inline.clone();
    let steps = history(b)?;
    assert!(steps[0] > 0 && steps[1] == 0 && b.changes.dirty && b.changes.history_dirty);
    save(a, &path)?;
    reopen(a, &path)?;
    a.enter_select();
    shortcut(a, "z")?;
    let b = a.book.as_ref().unwrap();
    let undo = orders(b);
    assert_eq!(undo.display, old.display);
    assert_eq!(undo.manual, old.manual);
    assert_eq!(
        undo.native
            .iter()
            .copied()
            .filter(|p| old.native.contains(p))
            .collect::<Vec<_>>(),
        old.native
    );
    assert_eq!(history(b)?, [steps[0] - 1, 1]);
    save(a, &path)?;
    reopen(a, &path)?;
    a.enter_select();
    shortcut(a, "y")?;
    let b = a.book.as_ref().unwrap();
    assert_eq!(orders(b), done);
    assert_eq!(history(b)?, steps);
    assert_eq!(b.work.live.document, doc);
    assert_eq!(b.work.live.slots, slots);
    assert!(b.work.doc.pages == page && links == b.work.inline);
    assert!(ok(serde_json::to_vec(&b.work.doc.stories))? == text);
    library::validate(&b.work.doc)
}

#[test]
fn manual17_linked_copy() -> R<()> {
    let cap = capture()?;
    for shared in [false, true] {
        let mut a = issue(&cap)?;
        if shared {
            share(&mut a)?;
        }
        a.jump_heading(26)?;
        a.editor.place_test_caret(0, 0)?;
        a.insert_link(threads::Dest(36, None))?;
        let b = a.book.as_mut().unwrap();
        b.publish(&a.editor)?;
        let old = orders(b);
        let source = b.work.doc.pages[2].clone();
        let stories = b.work.doc.stories.clone();
        let links = b.work.inline.len();
        let old_steps = history(b)?;
        assert!(
            stories
                .iter()
                .any(|t| t.frames.len() > 1 && t.frames.iter().any(|f| f.page == 2))
        );
        a.page_action(Duplicate)?;
        let b = a.book.as_ref().unwrap();
        assert_eq!(b.visible_page(), 8);
        assert_eq!(history(b)?, [old_steps[0] + 1, 0]);
        assert!(source == b.work.doc.pages[2] && stories == b.work.doc.stories[..stories.len()]);
        let copy = &b.work.doc.pages[8];
        assert!(source.id != copy.id && source.objects.len() == copy.objects.len());
        for (src, dst) in source.objects.iter().zip(&copy.objects) {
            assert_ne!(src.id, dst.id);
            assert!(src.asset == dst.asset && src.rect == dst.rect);
            assert!(source.shared.get(&src.id) == copy.shared.get(&dst.id));
        }
        assert_eq!(!copy.shared.is_empty(), shared);
        assert_eq!(b.work.inline.len(), links + 1);
        let added = &b.work.doc.stories[stories.len()..];
        assert_eq!(
            added.len(),
            stories
                .iter()
                .filter(|t| t.frames.iter().any(|f| f.page == 2))
                .count()
        );
        for t in added {
            assert!(t.frames.len() == 1 && t.frames[0].page == 8);
            assert!(
                stories
                    .iter()
                    .all(|s| s.id != t.id && s.frames.iter().all(|f| f.id != t.frames[0].id))
            );
            assert!(
                t.frames[0]
                    .anchor
                    .as_ref()
                    .is_none_or(|k| copy.objects.iter().any(|o| &o.id == k))
            );
        }
        round_trip(&mut a, &old)?;
    }
    Ok(())
}

#[test]
fn manual17_native_and_sequence_moves() -> R<()> {
    let cap = capture()?;
    for (mode, cmd, expected) in [
        (0, Move(4, 2, false), [0, 1, 4, 2, 3, 5, 6, 7]),
        (0, Move(2, 4, true), [0, 1, 3, 4, 2, 5, 6, 7]),
        (1, Move(2, 6, true), [0, 1, 3, 4, 5, 6, 2, 7]),
        (2, Move(3, 2, true), [0, 1, 2, 3, 4, 5, 6, 7]),
    ] {
        let mut a = issue(&cap)?;
        let b = a.book.as_mut().unwrap();
        if mode == 1 {
            ownership::prepare(b)?;
        }
        if mode == 2 {
            let mut seq = b.work.sequence();
            seq.pages.swap(3, 4);
            b.work.doc.pages[0].sequence = Some(seq);
            b.work.art.observed.clone_from(&b.work.doc.pages);
            b.reset_order()?;
        }
        let old = orders(b);
        let before = b.work.live.document.clone();
        a.page_action(cmd)?;
        let b = a.book.as_ref().unwrap();
        let o = orders(b);
        assert_eq!(o.manual, expected);
        assert_eq!(o.display, expected);
        if mode == 0 {
            assert_eq!(o.native, expected);
        } else {
            assert_eq!(b.work.live.document, before);
        }
        assert_eq!(history(b)?, [1, 0]);
        round_trip(&mut a, &old)?;
    }
    Ok(())
}

#[test]
fn manual17_noop_keeps_view_redo() -> R<()> {
    let cap = capture()?;
    for redo in [true, false] {
        let dir = Trial::new()?;
        let mut a = issue(&cap)?;
        if redo {
            a.page_action(Add)?;
            shortcut(&mut a, "z")?;
        }
        a.set_mode(Mode::Text);
        save(&mut a, &dir.path())?;
        let b = a.book.as_ref().unwrap();
        let prior = Before::read(b, &a.editor)?;
        let live = b.work.live.clone();
        a.view.offset = (34, 77);
        a.page_action(Move(2, 1, true))?;
        let b = a.book.as_ref().unwrap();
        prior.check(b, &a.editor)?;
        assert!(live == b.work.live && !a.transforming() && a.view.offset == (34, 77));
        if redo {
            a.enter_select();
            shortcut(&mut a, "y")?;
            assert_eq!(a.book.as_ref().unwrap().work.total(), 9);
        }
    }
    Ok(())
}

#[test]
fn manual17_delete_edges_retry() -> R<()> {
    let cap = capture()?;
    for n in [0, 7] {
        let mut a = issue(&cap)?;
        a.visit(n)?;
        let b = a.book.as_ref().unwrap();
        let old = orders(b);
        let native = b.work.live.document.clone();
        failure(VisitPresented, || a.page_action(Delete));
        let b = a.book.as_ref().unwrap();
        assert_eq!(b.visible_page(), if n == 0 { 1 } else { 6 });
        assert!(b.work.paging.order.contains(&b.page));
        let again = workspace::button_action(&a, "Visit page again")?;
        a.execute(again)?;
        a.execute(again)?;
        let b = a.book.as_ref().unwrap();
        assert_eq!(b.work.sequence().removed, [n]);
        assert_eq!(history(b)?, [1, 0]);
        assert_eq!(b.work.live.document, native);
        round_trip(&mut a, &old)?;
    }
    Ok(())
}

#[test]
fn manual17_protected_delete() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    share(&mut a)?;
    let b = a.book.as_mut().unwrap();
    b.publish(&a.editor)?;
    let prior = Before::read(b, &a.editor)?;
    assert!(
        a.page_action(Delete)
            .unwrap_err()
            .contains("Unlink library sources")
    );
    prior.check(a.book.as_ref().unwrap(), &a.editor)
}

#[test]
fn manual17_replacement() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    a.jump_heading(10)?;
    a.assign(fields::Action::Contents(3))?;
    a.visit(8)?;
    let b = a.book.as_ref().unwrap();
    let old = orders(b);
    let entries = continued(b, 8)?;
    a.page_action(Delete)?;
    let b = a.book.as_ref().unwrap();
    assert_eq!(b.work.sequence().removed, [8]);
    assert_eq!(b.visible_page(), 9);
    assert_ne!(b.work.live.slots[9], b.work.live.slots[8]);
    assert!(continued(b, 9)? == entries);
    round_trip(&mut a, &old)
}
