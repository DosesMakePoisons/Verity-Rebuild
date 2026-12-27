//! 05. A real failed publication must own its unfinished edit until recovery.
use super::*;
use crate::editing::interruption::{Point, stop};
use crate::editing::pending::Scope;
use winit::event::Ime;

#[test]
fn live05_adopted_paragraph_never_claims_saved() -> R<()> {
    let cap = capture()?;
    for point in [
        Point::AfterFirst,
        Point::Positions,
        Point::Shared,
        Point::Drain,
        Point::Capture,
        Point::Destinations,
        Point::Paginate,
        Point::Fields,
        Point::Dirty,
    ] {
        let trial = Trial::new()?;
        let mut a = issue(&cap)?;
        save(&mut a, &trial.path())?;
        let disk = ok(fs::read(trial.path()))?;
        paragraph(&mut a)?;
        let stamp = a.editor.draft_stamp();
        stop(point, || a.execute(Do::Save));
        assert_eq!(status(&a), "Edit pending", "{point:?}");
        let b = a.book.as_ref().unwrap();
        let adopted = b.work.live.document.clone();
        assert_eq!(b.recovery_scope(), Some(Scope::Partial));
        assert!(b.retry_available());
        without_storage(|| {
            assert!(a.execute(Do::Page(Add)).is_err());
            assert!(a.execute(Do::Save).is_err());
            assert!(a.execute(Do::Open).is_err());
            assert!(a.history(false).is_err());
            retry(&mut a)
        })?;
        let b = a.book.as_ref().unwrap();
        assert_eq!(status(&a), "Unsaved changes");
        assert_eq!(b.work.live.document, adopted);
        assert_eq!(b.work.total(), 8);
        assert!(a.editor.matches_draft(&stamp) && b.work.live.invalidated.is_empty());
        assert_eq!(disk, ok(fs::read(trial.path()))?);
        save(&mut a, &trial.path())?;
        reopen(&mut a, &trial.path())?;
        assert_eq!(
            a.book.as_ref().unwrap().work.doc.stories[26].paragraphs[0].text,
            "A paragraph before Add."
        );
    }
    Ok(())
}

#[test]
fn live05_linked_rejection_keeps_copy_and_verified_retry() -> R<()> {
    let cap = capture()?;
    let trial = Trial::new()?;
    let mut a = issue(&cap)?;
    let i = linked(&mut a, &trial.path())?;
    let stamp = a.editor.draft_stamp();
    let b = a.book.as_mut().unwrap();
    b.work.live.slots.swap(0, 1);
    assert!(b.publish(&a.editor).is_err());
    assert_eq!(b.recovery_scope(), Some(Scope::Unadopted));
    assert!(b.copy_pending(|_| Err("busy".into())).is_err());
    b.copy_pending(|text| {
        assert_eq!(text, "Hello Hello Hello");
        Ok(())
    })?;
    assert!(without_storage(|| b.close(&a.editor)).is_err());
    assert!(retry(&mut a).is_err());
    a.input(Event::Ime(Ime::Commit("é".into())))?;
    assert!(a.editor.matches_draft(&stamp));
    let b = a.book.as_mut().unwrap();
    b.copy_pending(|text| {
        assert_eq!(text, "é");
        Ok(())
    })?;
    b.work.live.slots.swap(0, 1);
    without_storage(|| retry(&mut a))?;
    let b = a.book.as_ref().unwrap();
    assert_eq!(b.work.total(), 9);
    assert_eq!(
        b.work.doc.stories[i].paragraphs[0].text,
        "Hello Hello Hello"
    );
    assert_eq!(status(&a), "Unsaved changes");
    Ok(())
}

#[test]
fn live05_growth_resumes_once_no_manual_page_or_save() -> R<()> {
    let cap = capture()?;
    let trial = Trial::new()?;
    let mut a = issue(&cap)?;
    let i = linked(&mut a, &trial.path())?;
    let disk = ok(fs::read(trial.path()))?;
    let prior = a.book.as_ref().unwrap().page;
    let stop_reason =
        crate::editing::interruption::failure(Point::AfterFlow, || a.page_action(Add));
    assert!(stop_reason.ends_with("Test stop at AfterFlow"));
    let b = a.book.as_ref().unwrap();
    assert_eq!(b.work.total(), 9);
    assert_eq!(b.recovery_scope(), Some(Scope::Partial));
    let slots = b.work.live.slots.clone();
    let order = orders(b);
    assert!(a.page_action(Add).is_err());
    stop(Point::Positions, || retry(&mut a));
    stop(Point::Destinations, || retry(&mut a));
    without_storage(|| retry(&mut a))?;
    let b = a.book.as_ref().unwrap();
    assert_eq!(b.work.live.slots, slots);
    assert_eq!(orders(b), order);
    assert_eq!(b.page, prior);
    assert_eq!(b.work.doc.stories[i].frames.len(), 3);
    assert_eq!(disk, ok(fs::read(trial.path()))?);
    assert_eq!(status(&a), "Unsaved changes");
    assert!(!b.recovery_active());
    Ok(())
}

#[test]
fn live05_partial_retry_checks_basis_and_keeps_two_stories() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let trial = Trial::new()?;
    let i = linked(&mut a, &trial.path())?;
    let b = a.book.as_mut().unwrap();
    let parked = b.editors[10].as_mut().unwrap();
    parked.place_test_caret(0, 0)?;
    parked.paste("Earlier draft ")?;
    let expected = parked.draft_words()?;
    stop(Point::AfterFlow, || b.publish(&a.editor));
    assert_eq!(b.recovery_scope(), Some(Scope::Partial));
    b.copy_pending(|text| {
        assert!(text.contains("Hello Hello Hello") && text.contains(&expected));
        Ok(())
    })?;
    let id = std::mem::replace(&mut b.work.doc.pages[8].id, uid());
    let accepted = b.work.live.clone();
    assert!(retry(&mut a).is_err());
    let b = a.book.as_mut().unwrap();
    assert!(accepted == b.work.live);
    b.work.doc.pages[8].id = id;
    retry(&mut a)?;
    let b = a.book.as_ref().unwrap();
    assert!(
        b.work.doc.stories[10].paragraphs[0]
            .text
            .starts_with("Earlier draft ")
    );
    assert_eq!(b.work.doc.stories[i].frames.len(), 3);
    assert_eq!(b.work.total(), 9);
    Ok(())
}

#[test]
fn live05_window_close_needs_separate_loss_confirmation() -> R<()> {
    let cap = capture()?;
    let trial = Trial::new()?;
    let mut a = issue(&cap)?;
    let path = trial.path();
    save(&mut a, &path)?;
    let original = ok(fs::read(&path))?;
    paragraph(&mut a)?;
    let stamp = a.editor.draft_stamp();
    without_storage(|| {
        let b = a.book.as_mut().unwrap();
        let slots = b.work.live.slots.split_off(3);
        assert!(!a.window_close());
        a.book.as_mut().unwrap().work.live.slots.extend(slots);
        assert!(a.execute(Do::Open).is_err());
    });
    for consent in ["Cancel", "Leave"] {
        dialogs::replies([("pending-close", "Leave"), ("confirm-loss", consent)]);
        assert_eq!(a.window_close(), consent == "Leave");
        dialogs::without_prompts(|| ());
        assert!(a.editor.matches_draft(&stamp));
        assert_eq!(ok(fs::read(&path))?, original);
    }
    dialogs::replies([("pending-close", "Retry")]);
    assert!(!a.window_close());
    dialogs::without_prompts(|| ());
    assert_eq!(status(&a), "Unsaved changes");
    assert_eq!(ok(fs::read(&path))?, original);
    Ok(())
}

#[cfg(feature = "journal-tests")]
#[test]
fn live05_retry_never_finishes_backup_or_appends() -> R<()> {
    use magazine::trials::{Fault, during, writes};
    let cap = capture()?;
    let trial = Trial::new()?;
    let mut a = issue(&cap)?;
    let path = trial.path();
    save(&mut a, &path)?;
    let old = ok(fs::read(&path))?;
    let b = a.book.as_mut().unwrap();
    b.work.optional.insert("optional/earlier".into(), vec![1]);
    assert!(during(Fault::Created, || b.save(&a.editor, false)).is_err());
    paragraph(&mut a)?;
    stop(Point::AfterFirst, || a.execute(Do::Save));
    let b = a.book.as_ref().unwrap();
    assert_eq!(status(&a), "Check save");
    let warning = b.pending_error();
    assert!(warning.contains("Edit pending") && warning.contains("incomplete"));
    without_storage(|| retry(&mut a))?;
    let b = a.book.as_mut().unwrap();
    assert!(b.disk.storage.incomplete());
    let before = writes();
    dialogs::replies([("finish", "No")]);
    assert!(!b.save(&a.editor, false)?);
    assert_eq!(before, writes());
    dialogs::replies([("finish", "Yes")]);
    assert!(!b.save(&a.editor, false)?);
    assert_eq!(before[0], writes()[0]);
    assert_eq!(old, ok(fs::read(&path))?);
    assert!(!b.disk.storage.incomplete());
    assert!(b.save(&a.editor, false)?);
    assert!(writes()[0] > before[0]);
    assert_eq!(status(&a), "Saved");
    Ok(())
}

#[test]
fn live05_linked_rejection_survives_private_input_and_emergency_close() -> R<()> {
    let cap = capture()?;
    let trial = Trial::new()?;
    let mut a = issue(&cap)?;
    linked(&mut a, &trial.path())?;
    let b = a.book.as_mut().unwrap();
    b.work.live.slots.swap(0, 1);
    assert!(b.publish(&a.editor).is_err());
    b.work.live.slots.swap(0, 1);
    let stamp = a.editor.draft_stamp();
    assert!(!a.window_close());
    a.drag = true;
    without_storage(|| assert!(!a.window_close()));
    a.drag = false;
    assert!(a.editor.matches_draft(&stamp));
    assert!(a.execute(Do::Open).is_err());
    retry(&mut a)?;
    assert_eq!(status(&a), "Unsaved changes");
    Ok(())
}

#[test]
fn live05_review_frame_decline_keeps_committed_proposal() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let trial = Trial::new()?;
    let story = linked(&mut a, &trial.path())?;
    let stamp = a.editor.draft_stamp();
    let p = a.view.screen(40, 60);
    assert!(a.editor.start_resize(a.view, p)?);
    let b = a.book.as_mut().unwrap();
    assert!(b.publish(&a.editor).is_err());
    assert_eq!(b.recovery_scope(), Some(Scope::Unadopted));
    assert!(b.retry_available() && b.work.total() == 8);
    assert!(
        b.undo_pending(&mut a.editor)
            .unwrap_err()
            .contains("preview")
    );
    assert!(retry(&mut a).is_err());
    a.held_key_input(&K::Named(N::Escape), true, false)?;
    assert!(a.editor.matches_draft(&stamp));
    without_storage(|| retry(&mut a))?;
    let b = a.book.as_ref().unwrap();
    assert_eq!(b.work.total(), 9);
    assert_eq!(
        b.work.doc.stories[story].paragraphs[0].text,
        "Hello Hello Hello"
    );
    Ok(())
}

#[test]
fn live05_review_f4_explains_clean_partial_and_uncertain() -> R<()> {
    let cap = capture()?;
    for (point, word) in [
        (Point::AfterFirst, "already"),
        (Point::ConfirmBatch, "cannot verify"),
    ] {
        let mut a = issue(&cap)?;
        assert_eq!(key(&mut a, N::F4).unwrap_err(), "No pending edit to undo");
        assert_eq!(
            a.execute(Do::UndoPending).unwrap_err(),
            "No pending edit to undo"
        );
        paragraph(&mut a)?;
        let b = a.book.as_mut().unwrap();
        stop(point, || b.publish(&a.editor));
        let accepted = b.work.live.document.clone();
        assert!(
            without_storage(|| key(&mut a, N::F4))
                .unwrap_err()
                .contains(word)
        );
        assert_eq!(accepted, a.book.as_ref().unwrap().work.live.document);
    }
    Ok(())
}

#[test]
fn live05_review_no_insert_trial_with_unsettled_editor() -> R<()> {
    use crate::book::regression::page_baseline::acceptance::observe;
    let cap = capture()?;
    for automatic in [false, true] {
        let mut a = issue(&cap)?;
        let trial = Trial::new()?;
        if automatic {
            linked(&mut a, &trial.path())?;
        } else {
            paragraph(&mut a)?;
        }
        let stamp = a.editor.draft_stamp();
        let b = a.book.as_mut().unwrap();
        let before = b.work.live.clone();
        let (result, trace) = observe(None, || b.check_trial_entry(&a.editor));
        assert!(result.is_err() && trace.is_empty());
        assert!(before == b.work.live && !b.recovery_active() && a.editor.matches_draft(&stamp));
        b.publish(&a.editor)?;
    }
    Ok(())
}

#[test]
fn live05_review_parked_proposal_is_never_installed_on_another_story() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let trial = Trial::new()?;
    let i = linked(&mut a, &trial.path())?;
    let b = a.book.as_mut().unwrap();
    let old = b.work.live.clone();
    let other = b.editors[10].take().unwrap();
    b.editors[i] = Some(std::mem::replace(&mut a.editor, other));
    b.active = 10;
    assert!(b.publish(&a.editor).is_err());
    assert!(b.retry_edit(&mut a.editor).is_err());
    assert!(b.undo_pending(&mut a.editor).is_err());
    assert!(old == b.work.live && b.work.total() == 8);
    assert!(b.loss_message().contains("Hello Hello Hello"));
    b.copy_pending(|s| {
        assert!(s.contains("Hello Hello Hello"));
        Ok(())
    })
}
