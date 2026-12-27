//! Repair 1A. The publisher can choose where to add a blank after recovery.
mod restart;
use super::*;
use crate::editing::interruption::{Point, failure, stop};
use crate::editing::pending::Scope;

const HOST: usize = 3; // page 4 in this single-Docket issue
const NEXT: usize = 8;
const GROWN: [usize; 9] = [0, 1, 2, HOST, NEXT, 4, 5, 6, 7];

fn check_growth(b: &Book, story: usize) {
    let order = orders(b);
    assert_eq!(order.native, GROWN);
    assert_eq!(order.manual, GROWN);
    assert_eq!(order.display, GROWN);
    let t = &b.work.doc.stories[story];
    assert_eq!(t.paragraphs[0].text, "Hello Hello Hello");
    assert_eq!(
        t.frames.iter().map(|f| f.page).collect::<Vec<_>>(),
        [HOST, HOST, NEXT]
    );
    assert_eq!(b.work.live.slots.len(), 9);
}

fn page_four(point: Option<Point>, follow: bool) -> R<()> {
    let cap = capture()?;
    let trial = Trial::new()?;
    let path = trial.path();
    let mut a = issue(&cap)?;
    let story = linked_on(&mut a, &path, HOST)?;
    let disk = ok(fs::read(&path))?;
    let b = a.book.as_mut().unwrap();
    assert_eq!(b.visible_page(), HOST);
    assert_eq!(b.work.rank(HOST), 3);
    let history_before = history(b)?;
    let parked = b.editors[10].as_mut().unwrap();
    parked.place_test_caret(0, 0)?;
    parked.paste("Earlier copy. ")?;
    let second = parked.draft_words()?;
    if let Some(point) = point {
        let cause = without_storage(|| failure(point, || a.execute(Do::Page(Add))));
        assert!(
            cause.ends_with(&format!("Test stop at {point:?}")),
            "{cause}"
        );
        let b = a.book.as_ref().unwrap();
        assert_eq!(status(&a), "Edit pending");
        assert_eq!(b.visible_page(), HOST);
        assert_eq!(history(b)?, history_before);
        assert_eq!(b.recovery_scope(), Some(Scope::Partial));
        check_growth(b, story);
        let slots = b.work.live.slots.clone();
        without_storage(|| {
            assert!(a.execute(Do::Page(Add)).is_err());
            assert!(a.execute(Do::Save).is_err());
            stop(Point::Positions, || retry(&mut a));
        });
        let b = a.book.as_ref().unwrap();
        check_growth(b, story);
        assert_eq!(&b.work.live.slots[..slots.len()], slots);
        let accepted = b.work.live.document.clone();
        let identity = b.work.live.slots.clone();
        without_storage(|| {
            assert!(a.execute(Do::Page(Add)).is_err());
            stop(Point::Positions, || retry(&mut a));
            assert_eq!(status(&a), "Edit pending");
            stop(Point::Destinations, || retry(&mut a));
            assert_eq!(status(&a), "Edit pending");
            assert!(a.execute(Do::Page(Add)).is_err());
            retry(&mut a)
        })?;
        let b = a.book.as_ref().unwrap();
        assert_eq!(b.work.live.document, accepted);
        assert_eq!(b.work.live.slots, identity);
        assert!(!b.recovery_active());
    } else {
        without_storage(|| b.publish(&a.editor))?;
    }
    let b = a.book.as_mut().unwrap();
    check_growth(b, story);
    assert_eq!(b.visible_page(), HOST);
    assert_eq!(history(b)?, history_before);
    assert_eq!(b.editors[10].as_ref().unwrap().draft_words()?, second);
    assert!(
        b.work.doc.stories[10].paragraphs[0]
            .text
            .starts_with("Earlier copy. ")
    );
    let stories = ok(serde_json::to_vec(&b.work.doc.stories))?;
    let accepted = b.work.live.clone();
    without_storage(|| b.publish(&a.editor))?;
    assert!(accepted == b.work.live);
    if follow {
        b.follow(&mut a.editor)?;
    }
    let target = if follow { NEXT } else { HOST };
    assert_eq!(b.visible_page(), target);
    assert_eq!(status(&a), "Unsaved changes");
    assert_eq!(disk, ok(fs::read(&path))?);
    assert!(!path.with_extension("v11.bak").exists());
    // The shared Add harness compares every old frame, page and story,
    // then checks Undo and Redo on both sides of two fresh loads.
    let c = add(&mut a, &path, false, false)?;
    assert_eq!(c.source, target);
    assert_eq!(c.history, history_before);
    assert_eq!(c.stories, stories);
    let b = a.book.as_ref().unwrap();
    let pages = if follow {
        [HOST, NEXT, 9]
    } else {
        [HOST, 9, NEXT]
    };
    for order in [orders(b).native, orders(b).manual, orders(b).display] {
        assert_eq!(order[3..6], pages);
    }
    a.execute(Do::Save)?;
    restart::check(&path, story, follow)?;
    Ok(())
}

#[test]
fn verify06_page_four_and_continuation_after_repeated_interruption() -> R<()> {
    if let Some(result) = restart::child() {
        return result;
    }
    for follow in [false, true] {
        page_four(None, follow)?;
        page_four(Some(Point::AfterFlow), follow)?;
        page_four(Some(Point::AfterFirst), follow)?;
    }
    Ok(())
}

#[test]
fn verify06_false_saved_before_and_after_first_sync() -> R<()> {
    let cap = capture()?;
    let trial = Trial::new()?;
    let path = trial.path();
    let mut a = issue(&cap)?;
    save(&mut a, &path)?;
    let disk = ok(fs::read(&path))?;
    let b = a.book.as_ref().unwrap();
    assert_eq!(status(&a), "Saved");
    let story = b.active;
    let before = orders(b);
    paragraph(&mut a)?;
    let text = bytes(&mut a)?;
    let stamp = a.editor.draft_stamp();
    for _ in 0..2 {
        interrupt(&mut a, |a| a.execute(Do::Page(Add)));
        let b = a.book.as_ref().unwrap();
        assert_eq!(b.refused.failed_input.as_ref().unwrap().cause, "Page");
        assert_eq!(status(&a), "Edit pending");
        assert_eq!(orders(b), before);
        assert!(a.editor.matches_draft(&stamp));
        assert_eq!(disk, ok(fs::read(&path))?);
    }
    without_storage(|| stop(Point::AfterFirst, || retry(&mut a)));
    assert_eq!(status(&a), "Edit pending");
    without_storage(|| retry(&mut a))?;
    assert_eq!(status(&a), "Unsaved changes");
    assert_eq!(orders(a.book.as_ref().unwrap()), before);
    assert_eq!(ok(fs::read(&path))?, disk);
    a.execute(Do::Save)?;
    assert_eq!(status(&a), "Saved");
    reopen(&mut a, &path)?;
    assert_eq!(status(&a), "Saved");
    assert_eq!(
        ok(serde_json::to_vec(
            &a.book.as_ref().unwrap().work.doc.stories[story]
        ))?,
        text
    );
    let saved = ok(fs::read(&path))?;
    assert!(saved != disk);
    a.execute(Do::Save)?;
    assert_eq!(a.book.as_ref().unwrap().disk.last_bytes, 0);
    assert!(saved == ok(fs::read(&path))?);
    Ok(())
}

#[test]
fn verify06_before_adoption_then_changed_focus_keeps_only_typing() -> R<()> {
    let cap = capture()?;
    let trial = Trial::new()?;
    let path = trial.path();
    let mut a = issue(&cap)?;
    let story = linked_on(&mut a, &path, HOST)?;
    let disk = ok(fs::read(&path))?;
    let b = a.book.as_mut().unwrap();
    let prior = history(b)?;
    let old = b.work.live.document.clone();
    let stamp = a.editor.draft_stamp();
    b.work.live.slots.swap(0, 1);
    for _ in 0..2 {
        assert!(without_storage(|| a.execute(Do::Page(Add))).is_err());
        let b = a.book.as_ref().unwrap();
        assert_eq!(b.recovery_scope(), Some(Scope::Unadopted));
        assert_eq!(b.work.live.document, old);
        assert!(b.work.total() == 8 && a.editor.matches_draft(&stamp));
        assert_eq!(status(&a), "Edit pending");
    }
    a.book.as_mut().unwrap().work.live.slots.swap(0, 1);
    without_storage(|| retry(&mut a))?;
    INPUT.set(Some(|b, e| {
        assert_eq!(b.visible_page(), HOST);
        b.viewing.browse = Some(NEXT);
        checkpoint(b, e)
    }));
    let error = without_storage(|| a.execute(Do::Page(Add))).unwrap_err();
    assert!(error.contains("Choose the target again"), "{error}");
    let captured = CHECKPOINT.take().ok_or("No focus change")?;
    let b = a.book.as_ref().unwrap();
    assert_eq!(captured.source, NEXT);
    assert_eq!(b.visible_page(), NEXT);
    check_growth(b, story);
    assert_eq!(history(b)?, prior);
    assert_eq!(ok(fs::read(&path))?, disk);
    assert_eq!(status(&a), "Unsaved changes");
    let c = add(&mut a, &path, false, false)?;
    assert_eq!(c.source, NEXT);
    Ok(())
}

#[cfg(feature = "journal-tests")]
#[test]
fn verify06_backup_consent_then_one_separate_save_and_reopen() -> R<()> {
    use magazine::trials::{Fault, during, writes};
    let cap = capture()?;
    let trial = Trial::new()?;
    let path = trial.path();
    let backup = path.with_extension("v11.bak");
    let mut a = issue(&cap)?;
    save(&mut a, &path)?;
    let original = ok(fs::read(&path))?;
    let b = a.book.as_mut().unwrap();
    let story = b.active;
    b.work
        .optional
        .insert("optional/earlier".into(), vec![1, 2, 3]);
    assert!(during(Fault::MirrorPartial, || b.save(&a.editor, false)).is_err());
    let partial = ok(fs::read(&backup))?;
    assert!(b.disk.storage.incomplete() && partial.len() < original.len());
    paragraph(&mut a)?;
    let expected = bytes(&mut a)?;
    without_storage(|| {
        stop(Point::AfterFirst, || a.execute(Do::Save));
        assert_eq!(status(&a), "Check save");
        let warning = a.book.as_ref().unwrap().pending_error();
        assert!(warning.contains("Edit pending") && warning.contains("incomplete"));
        assert!(a.execute(Do::Save).is_err());
        stop(Point::Positions, || retry(&mut a));
        retry(&mut a)
    })?;
    let before = writes();
    dialogs::replies([("finish", "No")]);
    a.execute(Do::Save)?;
    assert_eq!(writes(), before);
    assert!(ok(fs::read(&backup))? == partial && ok(fs::read(&path))? == original);
    dialogs::replies([("finish", "Yes")]);
    a.execute(Do::Save)?;
    assert_eq!(writes()[0], before[0]);
    assert!(ok(fs::read(&backup))? == original && ok(fs::read(&path))? == original);
    assert_eq!(status(&a), "Check save");
    let (prior, _) = Book::load(&cap, Some(path.clone()))?;
    assert_ne!(
        ok(serde_json::to_vec(&prior.work.doc.stories[story]))?,
        expected
    );
    drop(prior);
    // Compare with a clean, single append of exactly the accepted issue.
    let b = a.book.as_mut().unwrap();
    let document = b.work.live.document.clone();
    let parts = b.magazine_parts(&a.editor)?;
    let reference = path.with_file_name("single.v11");
    ok(fs::write(&reference, &original))?;
    let mut writer = ok(RecordSession::open_magazine(
        &reference,
        fingerprint(&original),
    ))?;
    ok(writer.replace_magazine_parts(&document, parts))?;
    a.execute(Do::Save)?;
    assert_eq!(status(&a), "Saved");
    assert!(ok(fs::read(&path))? == ok(fs::read(&reference))?);
    assert!(ok(fs::read(&backup))? == original);
    reopen(&mut a, &path)?;
    let b = a.book.as_ref().unwrap();
    assert_eq!(b.work.live.document, document);
    assert_eq!(
        ok(serde_json::to_vec(&b.work.doc.stories[story]))?,
        expected
    );
    assert_eq!(b.work.optional["optional/earlier"], [1, 2, 3]);
    assert_eq!(status(&a), "Saved");
    a.execute(Do::Save)?;
    assert_eq!(a.book.as_ref().unwrap().disk.last_bytes, 0);
    Ok(())
}
