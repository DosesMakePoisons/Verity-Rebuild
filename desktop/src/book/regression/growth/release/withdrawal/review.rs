//! Follow-up controls from the independent A05b review.
use super::*;

#[test]
fn a05b_clean_rebuild_refusal_keeps_allocation_unsaved() -> R<()> {
    let cap = capture()?;
    let (mut b, mut e) = grown(&cap)?;
    let file = Trial::new()?;
    saved(&mut b, &e, &file.path())?;
    e.select_all()?;
    let mut draft = Draft::paste(&mut b, &mut e, "Hello")?;
    spend(&mut b)?;
    b.changes.dirty = false;
    assert!(!b.changes.history_dirty);
    let independent = b.work.live.clone();
    assert!(draft.submit(&mut b, &mut e).is_err());
    refuse_release(|| draft.retry(&mut b, &mut e));
    assert!(draft.withdraw(&mut b, &mut e, true)?);
    assert!(b.work.live == independent);
    assert_eq!(b.save_status(&e).label(), "Unsaved changes");
    b.publish(&e)?;
    assert_eq!(b.save_status(&e).label(), "Unsaved changes");
    saved(&mut b, &e, &file.path())?;
    let (again, _) = Book::load(&cap, Some(file.path()))?;
    assert_eq!(again.work.live.document, independent.document);
    Ok(())
}

#[test]
fn a05b_private_editor_carries_the_actual_publication_mode() -> R<()> {
    let cap = capture()?;
    let (mut b, mut e) = grown(&cap)?;
    e.select_all()?;
    e.flip_publication_mode();
    let mut draft = Draft::paste(&mut b, &mut e, "Hello")?;
    assert!(!e.is_magazine());
    refuse_release(|| draft.submit(&mut b, &mut e));
    e.flip_publication_mode();
    assert!(draft.withdraw(&mut b, &mut e, true).is_err());
    e.flip_publication_mode();
    draft.retry(&mut b, &mut e)?.finish(&mut b, &e)?;
    assert!(!e.is_magazine());
    Ok(())
}

#[test]
fn a05b_counter_rollback_and_other_artwork_changes_are_conflicts() -> R<()> {
    let cap = capture()?;
    let (mut b, mut e) = grown(&cap)?;
    e.select_all()?;
    let lower = b.work.live.document.clone();
    spend(&mut b)?;
    let mut draft = Draft::paste(&mut b, &mut e, "Hello")?;
    refuse_release(|| draft.submit(&mut b, &mut e));
    let higher = std::mem::replace(&mut b.work.live.document, lower);
    super::conflicts::blocked(&mut draft, &mut b, &mut e)?;
    b.work.live.document = higher;
    b.work.doc.pages[3].objects[0].rect[2] += 1;
    super::conflicts::blocked(&mut draft, &mut b, &mut e)?;
    b.work.doc.pages[3].objects[0].rect[2] -= 1;
    place_photo(&mut b, 3)?;
    super::conflicts::blocked(&mut draft, &mut b, &mut e)?;
    b.work.doc.pages[3].objects.pop();
    let prior = b.work.art.clone();
    b.work.doc.pages[3].objects[0].rect[0] += 1;
    assert!(b.work.art.capture(&mut b.work.doc.pages, b.page));
    super::conflicts::blocked(&mut draft, &mut b, &mut e)?;
    b.work.art = prior;
    b.work.doc.pages[3].objects[0].rect[0] -= 1;
    let key = transform::key(&b.work.doc.stories[b.active].frames[2].id, true);
    b.work.doc.pages[8].angles.insert(key.clone(), 300);
    assert!(b.work.art.capture(&mut b.work.doc.pages, b.page));
    b.work.doc.pages[8].angles.remove(&key);
    assert!(b.work.art.capture(&mut b.work.doc.pages, b.page));
    assert!(b.work.frame_uses(&b.work.doc.stories[b.active])[2] == (0, true));
    super::conflicts::blocked(&mut draft, &mut b, &mut e)
}

#[test]
fn a05b_later_parked_input_must_survive_both_refusals() -> R<()> {
    let cap = capture()?;
    let (mut b, mut e) = grown(&cap)?;
    e.select_all()?;
    let mut draft = Draft::paste(&mut b, &mut e, "Hello")?;
    refuse_release(|| draft.submit(&mut b, &mut e));
    let parked = b.editors[10].as_mut().unwrap();
    parked.place_test_caret(0, 0)?;
    parked.paste("Extra")?;
    let stamp = parked.draft_stamp();
    spend(&mut b)?;
    super::conflicts::blocked(&mut draft, &mut b, &mut e)?;
    let parked = b.editors[10].as_ref().unwrap();
    assert!(parked.matches_draft(&stamp) && parked.draft_words()?.starts_with("Extra"));
    Ok(())
}
