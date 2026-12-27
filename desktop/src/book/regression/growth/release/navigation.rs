//! Rehearse page dock changes without moving the live caret or removing pages.
use super::*;
use durable::{advance, write_trial};
use native::combined::TrialView;
use verity_document::Contraction;

#[test]
fn the_active_endpoint_selects_a_surviving_page() -> R<()> {
    let cap = capture()?;
    let (mut b, mut e) = grown(&cap)?;
    update_policy(&mut b, |p| p.contraction = Contraction::Remove)?;
    let slots = b.work.live.slots.clone();
    let PageRole::Continuation { owner } = b.work.live.document.page_facts(slots[8]).unwrap().role
    else {
        return Err("Missing story".into());
    };
    assert_eq!(b.visible_page(), 8);
    shorten(&mut b, &mut e)?;
    let trial = b.plan_removals(&e).unwrap().rehearse(&b)?;
    let (undo, redo) = trial.replay()?;
    let old = undo.navigation(owner.value())?;
    let new = redo.navigation(owner.value())?;
    assert_eq!(
        (old.anchor, old.caret, old.displayed),
        (slots[0], slots[8], slots[8])
    );
    assert_eq!(
        (new.anchor, new.caret, new.displayed),
        (slots[0], slots[0], slots[0])
    );
    assert_eq!(b.work.paging.order.len(), 9);
    Ok(())
}

pub(super) fn panel(view: &TrialView, v: View) -> R<Vec<u32>> {
    let (book, editor) = view.current();
    let mut pixels = vec![0; (v.size.0 * v.size.1) as usize];
    book.draw_docks((editor, &view.docks), (v, &mut pixels))?;
    let rank = book.work.rank(book.visible_page());
    let (target, (x, y)) = book.sheet_at(&view.docks, v, rank)?;
    assert_eq!(book.work.resolve_page(&target)?, book.visible_page());
    assert_eq!(pixels[(y * i64::from(v.size.0) + x) as usize], 0x00786d);
    for (i, entry) in book.viewing.previews.borrow().iter().enumerate() {
        assert_eq!(entry.is_some(), book.work.paging.order.contains(&i));
    }
    Ok(pixels)
}

#[test]
fn the_dock_tracks_the_selected_page_across_both_directions() -> R<()> {
    let cap = capture()?;
    let (mut b, mut e, _) = archive::example_with_photo(&cap, 8)?;
    let original = e.locations();
    let order = b.work.paging.order.clone();
    let old = b.work.page_target(b.work.rank(9)).unwrap();
    let onward = b.work.page_target(b.work.rank(2)).unwrap();
    let path = transform_dir()?.join("dock.v11");
    shorten(&mut b, &mut e)?;
    let end = e.locations();
    let ordinary = write_trial(&mut b, &e, &path)?;
    let bytes = ok(fs::read(&path))?;
    let v = View::portrait((1280, 440));
    let mut view = TrialView::open(&cap, &bytes, (v, false))?;
    let short = panel(&view, v)?;
    let photo = view.current().0.viewing.previews.borrow()[8]
        .clone()
        .unwrap();
    assert!(view.current().0.work.resolve_page(&old).is_err());
    assert!(view.current().0.work.resolve_page(&onward).is_err());
    let mut full = None;
    let saved = ok(magazine::read(&bytes))?;
    for redo in [false, true, false, true] {
        advance(&cap, &path, redo)?;
        let latest = ok(fs::read(&path))?;
        assert!(view.refresh(&latest, v)?);
        let (book, editor) = view.current();
        assert!(book.viewing.previews.borrow().iter().all(Option::is_none));
        let pixels = panel(&view, v)?;
        let cold = TrialView::open(&cap, &latest, (v, false))?;
        assert!(panel(&cold, v)? == pixels);
        let preview = book.viewing.previews.borrow();
        assert!(*preview == *cold.current().0.viewing.previews.borrow());
        let current = preview[8].as_ref().unwrap();
        assert!(current.0 == photo.0);
        assert_eq!(current.1 == photo.1, redo);
        assert_eq!(book.visible_page(), if redo { 0 } else { 9 });
        assert_eq!(editor.locations(), if redo { end } else { original });
        if redo {
            assert!(ok(magazine::read(&latest))? == saved);
            assert!(short == pixels);
            assert_eq!(book.work.paging.order, [0, 1, 8, 2, 3, 4, 5, 6, 7]);
        } else {
            assert_eq!(book.work.paging.order, order);
            assert_eq!(book.work.resolve_page(&old)?, 9);
            assert_eq!(book.work.resolve_page(&onward)?, 2);
            assert!(full.get_or_insert_with(|| pixels.clone()) == &pixels);
        }
    }
    assert_eq!(b.work.paging.order, order);
    assert_eq!(e.locations(), end);
    assert_eq!(ok(fs::read(path.with_extension("live.v11")))?, ordinary);
    Ok(())
}

#[test]
fn a_browsed_sheet_stays_selected_while_the_caret_moves() -> R<()> {
    let cap = capture()?;
    let (mut b, mut e, _) = archive::example_with_photo(&cap, 8)?;
    b.viewing.browse = Some(7);
    let path = transform_dir()?.join("browse.v11");
    shorten(&mut b, &mut e)?;
    write_trial(&mut b, &e, &path)?;
    let v = View::portrait((1280, 440));
    let mut view = TrialView::open(&cap, &ok(fs::read(&path))?, (v, true))?;
    let short = panel(&view, v)?;
    for redo in [false, true] {
        advance(&cap, &path, redo)?;
        let latest = ok(fs::read(&path))?;
        assert!(view.refresh(&latest, v)?);
        let (book, editor) = view.current();
        assert_eq!(book.visible_page(), 7);
        assert_eq!(book.page, if redo { 0 } else { 9 });
        assert_eq!(
            book.work.doc.stories[book.active].frames[editor.slot_index()].page,
            book.page
        );
        let pixels = panel(&view, v)?;
        assert_eq!(short == pixels, redo);
    }
    Ok(())
}

#[test]
fn a_missing_browsed_sheet_follows_the_caret_and_undo_restores_it() -> R<()> {
    let cap = capture()?;
    let (mut b, mut e, asset) = archive::example_with_photo(&cap, 8)?;
    let path = transform_dir()?.join("follow.v11");
    b.viewing.browse = Some(9);
    let original = e.locations();
    b.prepare_flow(&mut e)?;
    e.paste("Hello Hello Hello")?;
    b.publish(&e)?;
    b.follow(&mut e)?;
    let end = e.locations();
    assert_eq!(b.page, 8);
    let plan = b.plan_removals(&e).unwrap();
    let browse = b.viewing.browse;
    b.viewing.browse = Some(2);
    assert!(plan.rehearse(&b).is_err());
    assert_eq!(b.visible_page(), 2);
    b.viewing.browse = browse;
    write_trial(&mut b, &e, &path)?;
    for redo in [false, true] {
        advance(&cap, &path, redo)?;
        let (book, editor) = durable::reopen(&cap, &path)?;
        assert_eq!(book.visible_page(), if redo { 8 } else { 9 });
        assert_eq!(book.page, book.visible_page());
        assert_eq!(book.viewing.browse, (!redo).then_some(9));
        assert_eq!(editor.locations(), if redo { end } else { original });
        assert!(book.pictures.images.contains_key(&asset));
        assert_eq!(book.work.paging.order.contains(&9), !redo);
    }
    assert!(b.work.paging.order.contains(&9));
    Ok(())
}

#[test]
fn unchanged_and_refused_revisions_keep_the_warm_dock_intact() -> R<()> {
    let cap = capture()?;
    let (mut b, mut e, _) = archive::example_with_photo(&cap, 8)?;
    let path = transform_dir()?.join("unchanged.v11");
    shorten(&mut b, &mut e)?;
    let ordinary = write_trial(&mut b, &e, &path)?;
    let bytes = ok(fs::read(&path))?;
    let v = View::portrait((1280, 440));
    let mut view = TrialView::open(&cap, &bytes, (v, false))?;
    let draw = panel(&view, v)?;
    let cache = view.current().0.viewing.previews.borrow().clone();
    let first = view.current().0.viewing.previews.borrow()[0]
        .as_ref()
        .unwrap()
        .1
        .as_ptr();
    let (doc, mut parts) = ok(magazine::read(&bytes))?;
    let layout = view.current().0.settle_pages(&doc, 2)?;
    assert!(view.current().0.settle_pages(&doc, 2)? == layout);
    assert!(parts.remove(native::combined::CONTROL).is_some());
    // Keep the entire verified prefix so the fresh record itself is checked.
    let copy = path.with_file_name("damaged.v11");
    ok(fs::copy(&path, &copy))?;
    durable::append(&copy, &bytes, &doc, parts)?;
    let damaged = ok(fs::read(&copy))?;
    assert!(!view.refresh(&bytes, v)?);
    assert!(view.refresh(&damaged, v).is_err());
    let (book, editor) = view.current();
    assert!(cache == *book.viewing.previews.borrow());
    assert_eq!(
        first,
        book.viewing.previews.borrow()[0]
            .as_ref()
            .unwrap()
            .1
            .as_ptr()
    );
    assert_eq!(editor.locations(), e.locations());
    assert_eq!(book.visible_page(), 0);
    assert!(!book.changes.dirty && !book.changes.history_dirty);
    assert!(draw == panel(&view, v)?);
    assert_eq!(ok(fs::read(&path))?, bytes);
    assert_eq!(ok(fs::read(path.with_extension("live.v11")))?, ordinary);
    Ok(())
}
