//! Use an open Pages panel while the private journal grows and branches.
use super::super::navigation::panel;
use super::*;
use native::combined::TrialView;

fn window() -> View {
    View::portrait((1280, 440))
}

pub(super) fn open<'a>(cap: &'a Capture, path: &Path, facing: bool) -> R<TrialView<'a>> {
    let view = TrialView::open(cap, &ok(fs::read(path))?, (window(), facing))?;
    panel(&view, window())?;
    Ok(view)
}

// Compare the carried panel with an independent native open. The tile hit,
// highlight, text, links and every cached picture must agree with this issue.
pub(super) fn check(
    view: &mut TrialView,
    path: &Path,
    (caret, displayed): (usize, usize),
) -> R<()> {
    let bytes = ok(fs::read(path))?;
    assert!(view.refresh(&bytes, window())?);
    let (book, editor) = view.current();
    assert_eq!((book.page, book.visible_page()), (caret, displayed));
    assert_eq!(
        book.work.doc.stories[book.active].frames[editor.slot_index()].page,
        caret
    );
    assert_eq!(
        book.viewing.previews.borrow().len(),
        book.work.live.slots.len()
    );
    assert!(book.viewing.previews.borrow().iter().all(Option::is_none));
    let cold = TrialView::open(book.cap, &bytes, (window(), view.docks.facing))?;
    let (fresh, other) = cold.current();
    assert_eq!(book.active, fresh.active);
    assert_eq!(editor.locations(), other.locations());
    assert_eq!(book.work.paging.order, fresh.work.paging.order);
    assert!(panel(view, window())? == panel(&cold, window())?);
    assert!(*book.viewing.previews.borrow() == *fresh.viewing.previews.borrow());
    assert!(book.inline_at(&book.work.doc.stories[26], (0, 13)) == Some(threads::Dest(32, None)));
    assert!(
        book.field_dest(&book.work.doc.stories[11]) == Some(threads::Dest(book.active, Some(0)))
    );
    let photo = book.work.doc.pages[8].objects[0].asset.as_ref().unwrap();
    assert!(book.pictures.images.contains_key(photo));
    Ok(())
}

fn write_more(cap: &Capture, path: &Path, page: Option<usize>, words: usize) -> R<()> {
    let prior = ok(fs::read(path))?;
    let (mut book, mut editor) = reopen(cap, path)?;
    book.viewing.browse = page;
    branches::replace(&mut book, &mut editor, words)?;
    let (doc, parts) = book.next_trial(&editor, &prior)?;
    append(path, &prior, &doc, parts)
}

#[test]
fn growth_records_a_new_browsing_choice_before_the_edit() -> R<()> {
    let cap = capture()?;
    let path = transform_dir()?.join("browsed.v11");
    start(&cap, &path)?;
    let mut view = open(&cap, &path, true)?;
    write_more(&cap, &path, Some(7), 5)?;
    check(&mut view, &path, (11, 7))?;
    let tip = snapshot(&path)?;
    advance(&cap, &path, false)?;
    check(&mut view, &path, (8, 7))?;
    advance(&cap, &path, true)?;
    check(&mut view, &path, (11, 7))?;
    assert!(snapshot(&path)? == tip);
    Ok(())
}

#[test]
fn a_delayed_redo_cannot_repaint_a_new_branch() -> R<()> {
    let cap = capture()?;
    let path = transform_dir()?.join("delayed.v11");
    start(&cap, &path)?;
    grow_again(&cap, &path, Addition::Story)?;
    let abandoned = ok(fs::read(&path))?;
    let mut view = open(&cap, &path, false)?;
    advance(&cap, &path, false)?;
    check(&mut view, &path, (8, 8))?;
    let old = path.with_file_name("previous.v11");
    ok(fs::copy(&path, &old))?;
    advance(&cap, &old, true)?;
    extend(&cap, &old, true)?;
    write_more(&cap, &path, None, 6)?;
    check(&mut view, &path, (14, 14))?;
    let current = ok(fs::read(&path))?;
    let pixels = panel(&view, window())?;
    let late = ok(fs::read(old))?;
    assert!(late.len() > current.len());
    for bytes in [late, abandoned] {
        assert!(view.refresh(&bytes, window()).is_err());
        assert_eq!(view.current().0.visible_page(), 14);
        assert!(panel(&view, window())? == pixels);
    }
    assert_eq!(ok(fs::read(&path))?, current);
    branches::boundary(&cap, &path, true)
}

// Recalculate twice and give Record the unchanged state. Neither a new
// journal entry nor a backup rotation is justified by a settled view.
fn settled(view: &mut TrialView, path: &Path) -> R<()> {
    let bytes = ok(fs::read(path))?;
    let backup = path.with_extension("v11.bak");
    let earlier = ok(fs::read(&backup))?;
    let (doc, parts) = ok(magazine::read(&bytes))?;
    let (book, editor) = view.current();
    let layout = book.settle_pages(&doc, 8)?;
    let selection = editor.locations();
    let warm = book.viewing.previews.borrow().clone();
    let stamp = fingerprint(&bytes);
    let (mut native, active) = reopen(book.cap, path)?;
    let mut file = ok(RecordSession::open_magazine(path, stamp))?;
    for _ in 0..2 {
        assert!(!view.refresh(&bytes, window())?);
        let (b, e) = view.current();
        assert!(b.settle_pages(&doc, 8)? == layout);
        assert_eq!(b.work.live.document, doc);
        assert_eq!(e.locations(), selection);
        assert!(warm == *b.viewing.previews.borrow());
        assert!(!b.changes.dirty && !b.changes.history_dirty);
        native.publish(&active)?;
        let mut saved = native.magazine_parts(&active)?;
        for key in [CONTROL, POSITIONS] {
            saved.insert(key.into(), parts[key].clone());
        }
        assert!(!native.changes.dirty && !native.changes.history_dirty);
        assert!(saved == parts);
        assert_eq!(
            ok(file.replace_magazine_parts(&native.work.live.document, saved))?,
            (stamp, 0)
        );
    }
    drop(file);
    assert_eq!(ok(fs::read(path))?, bytes);
    assert_eq!(ok(fs::read(backup))?, earlier);
    Ok(())
}

#[test]
fn a_skipped_undo_and_redo_keep_the_panel_but_retire_the_old_preview() -> R<()> {
    let cap = capture()?;
    let path = transform_dir()?.join("skipped.v11");
    start(&cap, &path)?;
    grow_again(&cap, &path, Addition::Story)?;
    let mut view = open(&cap, &path, false)?;
    let original = panel(&view, window())?;
    let tip = snapshot(&path)?;
    advance(&cap, &path, false)?;
    let delayed = ok(fs::read(&path))?;
    advance(&cap, &path, true)?;
    assert!(snapshot(&path)? == tip);
    assert!(!view.refresh(&ok(fs::read(&path))?, window())?);
    assert!(view.refresh(&delayed, window()).is_err());
    assert!(panel(&view, window())? == original);
    settled(&mut view, &path)
}

#[test]
fn a_new_story_path_replaces_both_pending_steps_at_the_same_tile() -> R<()> {
    let cap = capture()?;
    let path = transform_dir()?.join("replaced.v11");
    start(&cap, &path)?;
    let mut view = open(&cap, &path, false)?;
    write_more(&cap, &path, Some(7), 5)?;
    check(&mut view, &path, (11, 7))?;
    let (old, _) = view.current();
    let slots = old.work.live.slots.clone();
    let spent = old.work.live.document.snapshot().counter;
    let PageRole::Continuation { owner } =
        old.work.live.document.page_facts(slots[11]).unwrap().role
    else {
        return Err("Missing growth owner".into());
    };
    let rank = old.work.rank(11);
    let target = old.work.page_target(rank).unwrap();
    extend(&cap, &path, false)?;
    check(&mut view, &path, (0, 7))?;
    let floor = view.current().1.fragment_floor();
    for page in [11, 8] {
        advance(&cap, &path, false)?;
        check(&mut view, &path, (page, 7))?;
        assert_eq!(view.current().1.fragment_floor(), floor);
    }
    let future = format!("step/{}/1/", owner.value());
    assert_eq!(
        snapshot(&path)?
            .1
            .keys()
            .filter(|k| k.starts_with(&future))
            .count(),
        2
    );
    settled(&mut view, &path)?;
    // Stop browsing before branching. The discarded page choice must
    // not override the caret when the new pages occupy the same ranks.
    write_more(&cap, &path, None, 5)?;
    check(&mut view, &path, (13, 13))?;
    let (new, editor) = view.current();
    assert!(new.work.live.slots.starts_with(&slots));
    assert_eq!(new.work.rank(13), rank);
    assert!(new.work.resolve_page(&target).is_err());
    assert!(
        new.work.live.slots[12..]
            .iter()
            .all(|id| id.value() > spent)
    );
    assert!(editor.fragment_floor() > floor);
    assert!(editor.page_step(true).is_empty());
    let tip = snapshot(&path)?;
    assert!(!tip.1.keys().any(|k| k.starts_with(&future)));
    branches::boundary(&cap, &path, true)?;
    settled(&mut view, &path)?;
    walk_replacement(&mut view, &path, &tip)?;
    branches::boundary(&cap, &path, true)
}

fn walk_replacement(view: &mut TrialView, path: &Path, tip: &Snapshot) -> R<()> {
    let cap = view.current().0.cap;
    let mut middle = None;
    for (redo, page) in [(false, 8), (false, 9), (true, 8), (true, 13)] {
        advance(cap, path, redo)?;
        check(view, path, (page, page))?;
        let (book, editor) = view.current();
        let state = snapshot(path)?;
        assert_eq!(state.0.snapshot().counter, tip.0.snapshot().counter);
        for slot in [10, 11] {
            let id = book.work.live.slots[slot];
            assert!(state.0.row(id).is_none());
            assert!(state.1.contains_key(&format!("detached/{}", id.value())));
            assert!(
                state
                    .1
                    .contains_key(&format!("detached-owner/{}", id.value()))
            );
            assert!(!book.work.paging.order.contains(&slot));
            assert!(book.viewing.previews.borrow()[slot].is_none());
        }
        if page == 8 {
            assert!(editor.page_step(true).iter().map(|p| p.0).eq([12, 13]));
            assert!(middle.get_or_insert_with(|| state.clone()) == &state);
        }
    }
    assert!(snapshot(path)? == *tip);
    Ok(())
}

#[test]
fn replacing_an_undone_table_keeps_assets_and_cannot_restore_its_tiles() -> R<()> {
    let cap = capture()?;
    let path = transform_dir()?.join("table-branch.v11");
    start(&cap, &path)?;
    let mut view = open(&cap, &path, true)?;
    let group = grow_with_control(&cap, &path, Addition::Table, "initial.v11")?;
    check(&mut view, &path, (8, 8))?;
    let (table, _) = view.current();
    let slots = table.work.live.slots.clone();
    let spent = table.work.live.document.snapshot().counter;
    let assets = table.work.doc.assets.clone();
    let target = table.work.page_target(table.work.rank(10)).unwrap();
    assert!(table.work.insert_parts(&group).len() >= 3);
    advance(&cap, &path, false)?;
    check(&mut view, &path, (8, 8))?;
    assert!(view.current().0.work.art.available(true));
    let replacement = grow_again(&cap, &path, Addition::Table)?;
    check(&mut view, &path, (8, 8))?;
    let (branch, _) = view.current();
    let members = branch.work.insert_parts(&replacement);
    assert!(members.len() >= 3);
    assert!(branch.work.insert_parts(&group).is_empty());
    assert!(branch.work.live.slots.starts_with(&slots));
    assert!(
        branch.work.live.slots[slots.len()..]
            .iter()
            .all(|id| id.value() > spent)
    );
    assert!(!branch.work.art.available(true));
    let tip = snapshot(&path)?;
    assert!(!tip.1.keys().any(|k| k.starts_with("art/1/")));
    for (redo, page) in [(false, 8), (false, 9), (true, 8), (true, 8)] {
        advance(&cap, &path, redo)?;
        check(&mut view, &path, (page, page))?;
        let (b, _) = view.current();
        assert!(b.work.insert_parts(&group).is_empty());
        assert!(b.work.resolve_page(&target).is_err());
        assert!(
            assets
                .iter()
                .all(|(k, v)| b.work.doc.assets.get(k) == Some(v))
        );
        for slot in 10..slots.len() {
            assert!(!b.work.paging.order.contains(&slot));
            assert!(b.viewing.previews.borrow()[slot].is_none());
        }
    }
    assert_eq!(view.current().0.work.insert_parts(&replacement), members);
    assert!(snapshot(&path)? == tip);
    assert!(!view.current().0.work.art.available(true));
    branches::boundary(&cap, &path, true)?;
    settled(&mut view, &path)
}

#[test]
fn one_spent_page_among_fresh_pages_refuses_the_whole_branch() -> R<()> {
    let cap = capture()?;
    let path = transform_dir()?.join("mixed-ids.v11");
    start(&cap, &path)?;
    grow_again(&cap, &path, Addition::Story)?;
    advance(&cap, &path, false)?;
    let bytes = ok(fs::read(&path))?;
    let backup = path.with_extension("v11.bak");
    let saved = ok(fs::read(&backup))?;
    let mut view = open(&cap, &path, false)?;
    let (mut b, mut e) = reopen(&cap, &path)?;
    let spent = b.work.live.slots[10];
    let counter = b.work.live.document.snapshot().counter;
    branches::replace(&mut b, &mut e, 5)?;
    let fresh = b.work.live.slots[12];
    assert!(b.work.live.slots[13].value() > counter);
    // Corrupt only the first new slot. The greatest identity still grew.
    b.work.live.slots[12] = spent;
    let error = b.next_trial(&e, &bytes).err().ok_or("Reused a page")?;
    assert_eq!(error, "Page growth reused a spent identity");
    assert_eq!(ok(fs::read(&path))?, bytes);
    assert_eq!(ok(fs::read(&backup))?, saved);
    settled(&mut view, &path)?;
    b.work.live.slots[12] = fresh;
    let (doc, parts) = b.next_trial(&e, &bytes)?;
    append(&path, &bytes, &doc, parts)?;
    check(&mut view, &path, (13, 13))?;
    branches::boundary(&cap, &path, true)
}
