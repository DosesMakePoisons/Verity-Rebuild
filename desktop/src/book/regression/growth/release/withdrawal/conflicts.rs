//! A03.5. Real conflicts cannot borrow the stale measurement exception.
use super::*;

pub(super) fn blocked<'a>(d: &mut Draft<'a>, b: &mut Book<'a>, e: &mut Editor<'a>) -> R<()> {
    let live = b.work.live.clone();
    let stamp = e.draft_stamp();
    assert!(d.retry(b, e).is_err());
    assert!(d.withdraw(b, e, true).is_err());
    assert_eq!(d.review()?.2, "Hello");
    assert!(live == b.work.live && e.matches_draft(&stamp));
    Ok(())
}

#[test]
fn a05b_only_restored_target_can_resume() -> R<()> {
    let cap = capture()?;
    let (mut b, mut e) = grown(&cap)?;
    e.select_all()?;
    let mut draft = Draft::paste(&mut b, &mut e, "Hello")?;
    let i = b.active;
    let original = b.work.doc.stories[i].clone();
    b.work.doc.stories[i].paragraphs[0].text.push('!');
    assert!(draft.submit(&mut b, &mut e).is_err());
    blocked(&mut draft, &mut b, &mut e)?;
    assert!(b.work.doc.stories[i].paragraphs[0].text.ends_with('!'));
    b.work.doc.stories[i] = original;
    b.work.doc.stories[i].frames[0].rect[2] += 1;
    blocked(&mut draft, &mut b, &mut e)?;
    b.work.doc.stories[i].frames[0].rect[2] -= 1;
    let key = transform::key(&b.work.doc.stories[i].frames[2].id, true);
    b.work.doc.pages[8].angles.insert(key.clone(), 300);
    blocked(&mut draft, &mut b, &mut e)?;
    b.work.doc.pages[8].angles.remove(&key);
    b.work.live.slots.swap(0, 1);
    blocked(&mut draft, &mut b, &mut e)?;
    b.work.live.slots.swap(0, 1);
    let page = std::mem::replace(&mut b.work.doc.pages[1].id, uid());
    blocked(&mut draft, &mut b, &mut e)?;
    b.work.doc.pages[1].id = page;
    let live = b.work.live.clone();
    change_owner(&mut b)?;
    blocked(&mut draft, &mut b, &mut e)?;
    b.work.live = live;
    let session = std::mem::replace(&mut b.session, std::sync::Arc::new(()));
    blocked(&mut draft, &mut b, &mut e)?;
    b.session = session;
    let selection = e.locations();

    e.place_test_caret(0, 0)?;
    blocked(&mut draft, &mut b, &mut e)?;
    e.place_test_caret(0, 5)?;
    assert_eq!(selection, e.locations());
    let mut other = b.work.live.editor(b.cap, &b.work.doc.stories[i])?;
    other.revision = e.revision;
    blocked(&mut draft, &mut b, &mut other)?;
    draft.retry(&mut b, &mut e)?.finish(&mut b, &e)?;
    assert_eq!(b.work.doc.stories[i].frames.len(), 2);
    assert_eq!(b.work.total(), 9);
    Ok(())
}

#[test]
fn a05b_after_install_resume_only_even_when_first_sync_stops() -> R<()> {
    let cap = capture()?;
    let (mut b, mut e) = grown(&cap)?;
    e.select_all()?;
    let mut draft = Draft::paste(&mut b, &mut e, "Hello")?;
    stop(Point::InstalledDraft, || draft.submit(&mut b, &mut e));
    assert_eq!(b.work.doc.stories[b.active].frames.len(), 2);
    let live = b.work.live.clone();
    assert!(draft.withdraw(&mut b, &mut e, true).is_err());
    assert!(live == b.work.live);
    assert!(Draft::paste(&mut b, &mut e, "Extra").is_err());
    draft.retry(&mut b, &mut e)?.finish(&mut b, &e)?;
    assert!(draft.withdraw(&mut b, &mut e, true).is_err());
    assert!(live.document == b.work.live.document);
    Ok(())
}

#[test]
fn a05b_interruption_inside_edit_cannot_replace_boundary() -> R<()> {
    let cap = capture()?;
    let (mut b, mut e) = grown(&cap)?;
    e.select_all()?;
    let stamp = e.draft_stamp();
    let live = b.work.live.clone();
    for point in [
        Point::BeforeAccept,
        Point::BeforeHosts,
        Point::BeforeHistory,
    ] {
        stop(point, || Draft::paste(&mut b, &mut e, "Hello"));
        assert!(e.matches_draft(&stamp) && b.work.live == live);
    }
    Ok(())
}

#[test]
fn a05b_rebuilt_but_refused_must_not_restore_obsolete_measurement() -> R<()> {
    let cap = capture()?;
    let (mut b, mut e) = grown(&cap)?;
    e.select_all()?;
    let stamp = e.draft_stamp();
    let mut draft = Draft::paste(&mut b, &mut e, "Hello")?;
    spend(&mut b)?;
    assert!(draft.submit(&mut b, &mut e).is_err());
    refuse_release(|| draft.retry(&mut b, &mut e));
    draft.withdraw(&mut b, &mut e, true)?;
    assert!(e.matches_draft(&stamp));
    assert!(e.flow.as_ref().unwrap().proposal_id().is_none());
    e.paste("Hello")?;
    b.publish(&e)?;
    assert_eq!(b.work.doc.stories[b.active].frames.len(), 2);
    Ok(())
}

#[test]
fn a05b_no_second_measurement_after_another_allocation() -> R<()> {
    let cap = capture()?;
    let (mut b, mut e) = grown(&cap)?;
    e.select_all()?;
    let mut draft = Draft::paste(&mut b, &mut e, "Hello")?;
    spend(&mut b)?;
    assert!(draft.submit(&mut b, &mut e).is_err());
    refuse_release(|| draft.retry(&mut b, &mut e));
    let stamp = e.draft_stamp();
    spend(&mut b)?;
    assert!(draft.retry(&mut b, &mut e).is_err());
    assert!(e.matches_draft(&stamp));
    assert!(draft.withdraw(&mut b, &mut e, true)?);
    Ok(())
}

#[test]
fn a05b_original_history_required_at_equal_stamp_and_revision() -> R<()> {
    let cap = capture()?;
    let (mut b, mut e) = grown(&cap)?;
    branches(&mut b, &mut e)?;
    let mut draft = Draft::paste(&mut b, &mut e, "Hello")?;
    refuse_release(|| draft.submit(&mut b, &mut e));
    let stamp = e.draft_stamp();
    let revision = e.revision;
    e.with_missing_step(|editor| blocked(&mut draft, &mut b, editor))?;
    assert!(e.matches_draft(&stamp) && e.revision == revision);
    assert!(draft.withdraw(&mut b, &mut e, true)?);
    Ok(())
}

#[test]
fn a05b_lost_confirmation_cannot_authorise_undo() -> R<()> {
    let cap = capture()?;
    let (mut b, mut e) = grown(&cap)?;
    e.select_all()?;
    let mut draft = Draft::paste(&mut b, &mut e, "Hello")?;
    stop(Point::ConfirmBatch, || draft.submit(&mut b, &mut e));
    let accepted = b.work.live.clone();
    assert!(draft.withdraw(&mut b, &mut e, true).is_err());
    assert!(draft.retry(&mut b, &mut e).is_err());
    assert!(accepted == b.work.live && b.work.doc.stories[b.active].frames.len() == 2);
    Ok(())
}

#[cfg(feature = "journal-tests")]
#[test]
fn a05b_incomplete_backup_and_earlier_unsaved_edits_survive() -> R<()> {
    use magazine::trials::{Fault, during};
    let cap = capture()?;
    let (mut b, mut e) = grown(&cap)?;
    let file = Trial::new()?;
    let path = file.path();
    let backup = path.with_extension("v11.bak");
    saved(&mut b, &e, &path)?;
    branches(&mut b, &mut e)?;
    assert!(during(Fault::MirrorPartial, || b.save(&e, false)).is_err());
    let primary = ok(fs::read(&path))?;
    let partial = ok(fs::read(&backup))?;
    assert!(b.disk.storage.incomplete() && partial.len() < primary.len());
    let before = parts(&b, &e)?;
    crate::book::regression::page_baseline::pending::without_storage(|| {
        let mut draft = Draft::paste(&mut b, &mut e, "Hello")?;
        refuse_release(|| draft.submit(&mut b, &mut e));
        draft.withdraw(&mut b, &mut e, true)
    })?;
    assert!(b.disk.storage.incomplete() && b.changes.dirty && parts(&b, &e)? == before);
    assert_eq!(b.save_status(&e).label(), "Check save");
    assert!(ok(fs::read(path))? == primary && ok(fs::read(backup))? == partial);
    Ok(())
}

#[test]
fn a05b_preserves_pending_ink_and_rejects_changed_formatting_context() -> R<()> {
    use crate::editor::Format;
    let cap = capture()?;
    let (mut b, mut e) = grown(&cap)?;
    e.view_slot(0)?;
    e.place_test_caret(0, 1)?;
    e.format(Format::Color(2))?;
    let context = e.edit_context()?;
    let mut draft = Draft::paste(&mut b, &mut e, "i")?;
    spend(&mut b)?;
    assert!(draft.submit(&mut b, &mut e).is_err());
    e.format(Format::Color(3))?;
    assert!(draft.withdraw(&mut b, &mut e, true).is_err());
    assert!(draft.retry(&mut b, &mut e).is_err());
    assert_eq!(draft.review()?.2, "Hiello Hello Hello");
    e.format(Format::Color(2))?;
    assert!(draft.withdraw(&mut b, &mut e, true)?);
    assert!(e.edit_context()? == context);
    Ok(())
}

#[test]
fn a05b_independent_picture_move_does_not_erase_typing_ink() -> R<()> {
    let cap = capture()?;
    let (mut b, mut e) = grown(&cap)?;
    e.place_test_caret(0, 17)?;
    e.format(crate::editor::Format::Color(2))?;
    let context = e.edit_context()?;
    let mut draft = Draft::paste(&mut b, &mut e, " Hello")?;
    b.work.doc.pages[3].objects[0].rect[0] += 3;
    let art = b.work.doc.pages[3].clone();
    assert!(draft.submit(&mut b, &mut e).is_err());
    assert!(draft.withdraw(&mut b, &mut e, true)?);
    assert!(context == e.edit_context()?);
    assert!(art == b.work.doc.pages[3]);
    assert_eq!(b.work.total(), 9);
    Ok(())
}
