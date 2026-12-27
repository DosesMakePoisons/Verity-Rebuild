//! A04 post-sync guarantees, exercised against the desktop operations.
use super::*;
use crate::book::acceptance::isolated::start;
use crate::editing::completion::Next;

#[test]
fn a04_finish_contents_before_returning() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    a.jump_heading(10)?;
    let b = a.book.as_mut().unwrap();
    let i = b.field_index()?;
    let key = b.work.doc.stories[i].id.clone();
    b.work.doc.pages[b.page]
        .fields
        .insert(key, fields::Role::Contents(3));
    let before = history(b)?;
    let (answer, trace) = observe(None, || start(b, &a.editor)?.finish(b, &a.editor));
    answer?;
    assert_eq!(b.work.total(), 9);
    assert_eq!(history(b)?, [before[0] + 1, 0]);
    assert!(
        b.work.live.invalidated.is_empty(),
        "left {:?}",
        b.work.live.invalidated
    );
    assert!(trace.ends_with(&[Paginate, Final, Previews, Fields, Dirty]));
    unchanged(b, &a.editor)
}

#[test]
fn a04_finish_after_native_sync_preserves_redo() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let file = Trial::new()?;
    save(&mut a, &file.path())?;
    paragraph(&mut a)?;
    let draft = bytes(&mut a)?;
    a.editor.history(false)?;
    let b = a.book.as_mut().unwrap();
    let native = b.work.live.document.clone();
    let saved = b.changes.saved_pages.clone();
    let mut work = start(b, &a.editor)?;
    assert_eq!(b.work.live.document, native);
    assert!(b.changes.history_dirty && b.save_status(&a.editor).label() != "Saved");
    let (answer, trace) = observe(None, || work.finish(b, &a.editor));
    answer?;
    assert_eq!(trace, &TEXT[4..]);
    assert!(b.changes.dirty && b.changes.saved_pages == saved);
    a.editor.history(true)?;
    b.publish(&a.editor)?;
    assert_eq!(
        ok(serde_json::to_vec(&b.work.doc.stories[b.active]))?,
        draft
    );
    Ok(())
}

#[test]
fn a04_finish_after_pagination_without_restarting() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    paragraph(&mut a)?;
    let b = a.book.as_mut().unwrap();
    let mut work = start(b, &a.editor)?;
    let (failed, _) = observe(Some(Final), || work.finish(b, &a.editor));
    assert!(failed.is_err());
    let pages = b.work.doc.pages.clone();
    let art = history(b)?;
    let (answer, trace) = observe(None, || work.finish(b, &a.editor));
    answer?;
    assert_eq!(trace, [Final, Fields, Dirty]);
    assert!(b.work.doc.pages == pages);
    assert_eq!(history(b)?, art);
    assert_eq!(b.work.paging.positions, b.heading_positions(&a.editor)?);
    unchanged(b, &a.editor)
}

#[test]
fn a04_finish_every_boundary_matches_uninterrupted_text() -> R<()> {
    use Next::*;
    let cap = capture()?;
    let mut a = issue(&cap)?;
    paragraph(&mut a)?;
    let b = a.book.as_mut().unwrap();
    let (result, trace) = observe(None, || {
        let mut work = start(b, &a.editor)?;
        for next in [
            Positions,
            Shared,
            Drain,
            Capture,
            Destinations,
            Paginate,
            Final,
            Fields,
            Dirty,
        ] {
            assert_eq!(work.next(), next);
            work.step(b, &a.editor)?;
        }
        work.finish(b, &a.editor)?;
        assert!(work.finish(b, &a.editor).is_err());
        Ok(())
    });
    result?;
    assert_eq!(trace, TEXT);
    assert!(b.changes.dirty && b.changes.history_dirty);
    unchanged(b, &a.editor)
}

#[test]
fn a04_finish_second_drain_is_all_or_nothing() -> R<()> {
    let cap = capture()?;
    for change in ["none", "key", "slot", "queue", "owner", "text"] {
        check_second_drain(&cap, change)?;
    }
    Ok(())
}

fn check_second_drain(cap: &verity_door::Capture, change: &str) -> R<()> {
    let mut a = issue(cap)?;
    a.jump_heading(10)?;
    let b = a.book.as_mut().unwrap();
    let key = b.work.doc.stories[b.field_index()?].id.clone();
    b.work.doc.pages[b.page]
        .fields
        .insert(key, fields::Role::Contents(3));
    let mut work = start(b, &a.editor)?;
    work.until(b, &a.editor, Next::SecondDrain)?;
    assert_eq!(b.work.live.invalidated, [8, 8, 8]);
    assert_eq!(b.work.total(), 9);
    let pages = b.work.doc.pages.clone();
    let art = history(b)?;
    match change {
        "key" => b.work.doc.pages[8].id = uid(),
        "slot" => b.work.live.slots.swap(7, 8),
        "queue" => assert_eq!(b.work.live.invalidated.pop(), Some(8)),
        "owner" => b.active += 1,
        "text" => a.editor.paste("later")?,
        _ => {}
    }
    if change != "none" {
        let pending = b.work.live.invalidated.clone();
        for _ in 0..2 {
            let (answer, trace) = observe(None, || work.finish(b, &a.editor));
            assert!(answer.is_err() && trace.is_empty(), "{change}");
            assert_eq!(b.work.live.invalidated, pending);
            assert_eq!(work.next(), Next::SecondDrain);
        }
        return Ok(());
    }
    let (result, trace) = observe(None, || work.step(b, &a.editor));
    result?;
    assert_eq!(trace, [Previews]);
    assert!(b.work.live.invalidated.is_empty() && b.viewing.previews.borrow()[8].is_none());
    let (result, trace) = observe(None, || work.finish(b, &a.editor));
    result?;
    assert_eq!(trace, [Fields, Dirty]);
    assert!(pages == b.work.doc.pages);
    assert_eq!(history(b)?, art);
    unchanged(b, &a.editor)
}

#[test]
fn a04_finish_quiet_queue_never_partially_drains() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let b = a.book.as_mut().unwrap();
    b.publish(&a.editor)?;
    let mut pixels = vec![0; 1280 * 740];
    studio::navigator(b, (&a.editor, &a.docks), (a.view, &mut pixels))?;
    let warm = |i: usize| b.viewing.previews.borrow()[i].as_ref().unwrap().1.clone();
    let expected = warm(2);
    let unaffected = warm(3);
    b.work.live.invalidated = vec![2, 2, usize::MAX];
    let mut blocked = start(b, &a.editor)?;
    assert!(blocked.finish(b, &a.editor).is_err());
    assert_eq!(b.work.live.invalidated, [2, 2, usize::MAX]);
    assert_eq!(b.viewing.previews.borrow()[2].as_ref().unwrap().1, expected);
    // Separate request on a corrected fixture. Never patch a pending record.
    b.work.live.invalidated.pop();
    let key = b.viewing.previews.borrow()[2]
        .as_ref()
        .unwrap()
        .0
        .id
        .clone();
    b.viewing.previews.borrow_mut()[2].as_mut().unwrap().0.id = uid();
    assert!(start(b, &a.editor)?.finish(b, &a.editor).is_err());
    assert_eq!(b.work.live.invalidated, [2, 2]);
    b.viewing.previews.borrow_mut()[2].as_mut().unwrap().0.id = key;
    let (result, trace) = observe(None, || start(b, &a.editor)?.finish(b, &a.editor));
    result?;
    assert_eq!(trace, QUIET);
    assert!(b.viewing.previews.borrow()[2].is_none());
    assert_eq!(
        b.viewing.previews.borrow()[3].as_ref().unwrap().1,
        unaffected
    );
    studio::navigator(b, (&a.editor, &a.docks), (a.view, &mut pixels))?;
    assert_eq!(b.viewing.previews.borrow()[2].as_ref().unwrap().1, expected);
    Ok(())
}

// The stored diagnostic belongs to pagination. A04 must neither consume it
// nor force a new layout when a following call sees the same inputs.
#[test]
fn a04_finish_keeps_pagination_error_and_cached_refusal() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    a.jump_heading(10)?;
    let b = a.book.as_mut().unwrap();
    let mut snap = b.work.live.document.snapshot();
    snap.counter = (1 << 53) - 1;
    b.work.live.document = verity_document::Document::open(snap).map_err(|e| format!("{e:?}"))?;
    let key = b.work.doc.stories[b.field_index()?].id.clone();
    b.work.doc.pages[b.page]
        .fields
        .insert(key, fields::Role::Contents(3));
    let mut work = start(b, &a.editor)?;
    work.until(b, &a.editor, Next::Paginate)?;
    let before = b.work.live.document.clone();
    work.step(b, &a.editor)?;
    let warning = b.work.check_overflow().unwrap_err();
    assert!(b.work.paging.inputs.is_some());
    assert_eq!(work.next(), Next::Final);
    let (result, trace) = observe(None, || work.finish(b, &a.editor));
    result?;
    assert_eq!(trace, [Final, Fields, Dirty]);
    assert_eq!(b.work.live.document, before);
    assert_eq!(b.work.total(), 8);
    assert_eq!(b.work.check_overflow().unwrap_err(), warning);
    b.paginate();
    assert_eq!(b.work.check_overflow().unwrap_err(), warning);
    assert_eq!(b.work.live.document, before);
    Ok(())
}

#[test]
fn a04_finish_private_drag_keeps_its_owner() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let pos = a.view.screen(230, 300);
    let b = a.book.as_mut().unwrap();
    b.publish(&a.editor)?;
    b.select_art(Some(1));
    let prior = history(b)?;
    assert!(b.on_page(&mut a.editor, a.view, (pos, (230, 300)))?);
    move_pointer(&mut a, (pos.0 + 13, pos.1))?;
    let b = a.book.as_mut().unwrap();
    assert!(b.gesture.is_some());
    let (result, trace) = observe(None, || start(b, &a.editor)?.finish(b, &a.editor));
    result?;
    assert_eq!(trace, [Flow, First, Clear, History, Previews, Dirty]);
    assert_eq!(history(b)?, prior);
    hold(&mut a, false)?;
    let b = a.book.as_mut().unwrap();
    assert_eq!(history(b)?, [prior[0] + 1, 0]);
    unchanged(b, &a.editor)
}

#[test]
fn a04_finish_capture_and_propagation_are_one_effect() -> R<()> {
    use library::Action::*;
    let cap = capture()?;
    let mut a = issue(&cap)?;
    for pos in [(194, 17), (140, 493), (155, 61), (145, 91)] {
        dock_drag(&mut a, pos, pos)?;
    }
    a.visit(4)?;
    a.library_action(Place(0))?;
    a.library_action(Source(0))?;
    let b = a.book.as_mut().unwrap();
    let j = b.work.doc.pages[4].objects.len() - 1;
    let old = b.work.doc.pages[4].objects[j].asset.clone();
    let new = Some("2".to_string());
    assert_ne!(old, new);
    let before = history(b)?;
    b.work.doc.pages[2].objects[1].asset = new.clone();
    let mut work = start(b, &a.editor)?;
    work.until(b, &a.editor, Next::Capture)?;
    assert_eq!(history(b)?, before);
    assert_eq!(b.work.doc.pages[4].objects[j].asset, old);
    work.step(b, &a.editor)?;
    assert_eq!(work.next(), Next::Destinations);
    assert_eq!(b.work.doc.pages[4].objects[j].asset, new);
    assert_eq!(history(b)?, [before[0] + 1, 0]);
    let (result, trace) = observe(None, || work.finish(b, &a.editor));
    result?;
    assert_eq!(trace, [Destinations, Paginate, Final, Fields, Dirty]);
    assert_eq!(history(b)?, [before[0] + 1, 0]);
    b.object_history(&mut a.editor, false)?;
    assert_eq!(b.work.doc.pages[4].objects[j].asset, old);
    assert_eq!(history(b)?[1], 1);
    unchanged(b, &a.editor)
}

// Compare authored results against the unchanged path. The two independent
// openings allocate different display keys for generated frames and pages.
#[test]
fn a04_finish_matches_old_contents_and_drops_a_warm_preview() -> R<()> {
    let cap = capture()?;
    let mut old = issue(&cap)?;
    old.jump_heading(10)?;
    old.assign(fields::Action::Start(3))?;
    let control = old.book.as_mut().unwrap();
    assert_eq!(control.work.live.invalidated, [8, 8, 8]);

    let mut a = issue(&cap)?;
    a.jump_heading(10)?;
    let b = a.book.as_mut().unwrap();
    let key = b.work.doc.stories[b.field_index()?].id.clone();
    b.work.doc.pages[b.page]
        .fields
        .insert(key, fields::Role::Contents(3));
    let mut work = start(b, &a.editor)?;
    work.until(b, &a.editor, Next::SecondDrain)?;
    // Warm it explicitly in the fixture. Completion itself must never render.
    let mut pixels = vec![0; 1280 * 740];
    studio::navigator(b, (&a.editor, &a.docks), (a.view, &mut pixels))?;
    let warm = b.viewing.previews.borrow()[8].as_ref().unwrap().1.clone();
    let authored = ok(serde_json::to_vec(&b.work.doc))?;
    work.step(b, &a.editor)?;
    assert!(b.viewing.previews.borrow()[8].is_none());
    work.finish(b, &a.editor)?;
    assert!(b.work.live.invalidated.is_empty());
    assert!(authored == ok(serde_json::to_vec(&b.work.doc))?);
    compare_generated_rows(b, control);
    assert_eq!(b.work.live.slots, control.work.live.slots);
    assert_eq!(orders(b), orders(control));
    assert_eq!(history(b)?, history(control)?);
    assert_eq!(b.work.paging.positions, control.work.paging.positions);
    assert_eq!(
        (b.changes.history_dirty, b.changes.dirty),
        (control.changes.history_dirty, control.changes.dirty)
    );
    assert!(b.work.doc.pages[..8] == control.work.doc.pages[..8]);
    assert!(b.work.doc.assets == control.work.doc.assets);
    assert_eq!(b.work.doc.stories.len(), control.work.doc.stories.len());
    for (left, right) in b.work.doc.stories.iter().zip(&control.work.doc.stories) {
        assert!(
            ok(serde_json::to_vec(&left.paragraphs))? == ok(serde_json::to_vec(&right.paragraphs))?
        );
    }
    control.publish(&old.editor)?;
    studio::navigator(control, (&old.editor, &old.docks), (old.view, &mut pixels))?;
    studio::navigator(b, (&a.editor, &a.docks), (a.view, &mut pixels))?;
    assert!(warm == b.viewing.previews.borrow()[8].as_ref().unwrap().1);
    assert!(warm == control.viewing.previews.borrow()[8].as_ref().unwrap().1);
    Ok(())
}

// Only the fresh keys of the three new stories and their frames vary.
// Match by role order and check the complete native snapshot, including IDs.
fn compare_generated_rows(b: &Book, control: &Book) {
    use verity_document::Own;
    let mut aliases = BTreeMap::new();
    let tail = b.work.doc.stories.len() - 3;
    for (t, old) in b.work.doc.stories[tail..]
        .iter()
        .zip(&control.work.doc.stories[tail..])
    {
        assert_eq!(t.frames[0].page, 8);
        assert_eq!(old.frames[0].page, 8);
        aliases.insert(&t.id, &old.id);
        aliases.insert(&t.frames[0].id, &old.frames[0].id);
    }
    assert_eq!(aliases.len(), 6);
    let mut actual = b.work.live.document.snapshot();
    let mut count = 0;
    for row in &mut actual.rows {
        let key = match &mut row.own {
            Own::Story(t) => &mut t.key,
            Own::Frame(f) => &mut f.key,
            _ => continue,
        };
        if let Some(replacement) = aliases.get(&*key) {
            key.clone_from(replacement);
            count += 1;
        }
    }
    assert_eq!(count, 6);
    assert_eq!(actual, control.work.live.document.snapshot());
}
