//! Drive the editor and its recovery commands without a private test draft.
use super::*;

#[test]
fn live05_restore_selection_and_both_history_branches() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let (mut b, mut e) = grown(&cap)?;
    branches(&mut b, &mut e)?;
    let stamp = e.draft_stamp();
    let selection = e.locations();
    let history = e.entire_history(&b.work.doc.stories[b.active])?;
    let before = parts(&b, &e)?;
    propose_shorter(&mut b, &mut e)?;
    let rejected = e.draft_stamp();
    refuse_release(|| b.publish(&e));
    a.book = Some(b);
    a.editor = e;
    refuse_release(|| key(&mut a, N::F5));
    assert!(shortcut(&mut a, "z").is_err());
    assert!(shortcut(&mut a, "y").is_err());
    assert!(type_in(&mut a, "X").is_err());
    dialogs::replies([("undo-pending", "Cancel")]);
    key(&mut a, N::F4)?;
    assert!(a.editor.matches_draft(&rejected));
    dialogs::replies([("undo-pending", "Undo")]);
    key(&mut a, N::F4)?;
    let b = a.book.as_mut().unwrap();
    assert_eq!(selection, a.editor.locations());
    assert!(a.editor.matches_draft(&stamp));
    assert!(history == a.editor.entire_history(&b.work.doc.stories[b.active])?);
    assert!(before == parts(b, &a.editor)?);
    correct(b, &mut a.editor)
}

#[test]
fn live05_fresh_measurement_never_types_twice() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let (mut b, mut e) = Book::load(&cap, None)?;
    add_story(&mut b, &mut e)?;
    b.prepare_flow(&mut e)?;
    e.place_test_caret(0, 11)?;
    e.format(crate::editor::Format::Color(2))?;
    e.paste(" Hello Hello")?;
    let slots = e.slots.clone();
    let history = e.entire_history(&b.work.doc.stories[b.active])?;
    let revision = e.revision;
    let selection = e.locations();
    let mut expected = b.work.doc.stories[b.active].clone();
    e.snapshot(&mut expected)?;
    spend(&mut b)?;
    b.work.doc.pages[3].objects[0].rect[0] += 5;
    let art = b.work.doc.pages[3].clone();
    assert!(b.publish(&e).is_err());
    a.book = Some(b);
    a.editor = e;
    key(&mut a, N::F5)?;
    let b = a.book.as_ref().unwrap();
    assert_ne!(slots, a.editor.slots);
    // New hosts invalidate the old stamp. Text, formatting and history stay fixed.
    assert_eq!(a.editor.revision, revision);
    assert_eq!(a.editor.locations(), selection);
    assert!(b.work.doc.stories[b.active].paragraphs == expected.paragraphs);
    assert!(history == a.editor.entire_history(&b.work.doc.stories[b.active])?);
    assert_eq!(a.editor.draft_words()?, "Hello Hello Hello Hello");
    assert!(b.work.doc.pages[3] == art);
    assert_eq!(membership(b), [0, 1, 8, 9, 2, 3, 4, 5, 6, 7]);
    Ok(())
}

#[test]
fn live05_refusal_rejects_stale_session_history_and_private_controls() -> R<()> {
    let cap = capture()?;
    let (mut b, mut e) = grown(&cap)?;
    branches(&mut b, &mut e)?;
    let selection = e.locations();
    let stamp = e.draft_stamp();
    propose_shorter(&mut b, &mut e)?;
    refuse_release(|| b.publish(&e));
    let rejected = e.draft_stamp();
    let old = std::mem::replace(&mut b.session, std::sync::Arc::new(()));
    assert!(b.retry_edit(&mut e).is_err() && b.undo_pending(&mut e).is_err());
    b.session = old;
    e.with_missing_step(|e| {
        assert!(b.retry_edit(e).is_err() && b.undo_pending(e).is_err());
        Ok(())
    })?;
    dialogs::replies([("undo-pending", "Undo")]);
    stop(Point::RestoreDraft, || b.undo_pending(&mut e));
    assert!(e.matches_draft(&rejected));
    dialogs::replies([("undo-pending", "Undo")]);
    assert!(b.undo_pending(&mut e)?);
    assert!(e.matches_draft(&stamp));
    assert_eq!(e.locations(), selection);
    Ok(())
}
