//! CL06. Interrupted editing keeps its original draft evidence, validates a
//! retry against it and resumes only the outstanding work.
use super::*;
use crate::editing::interruption::{Point, failure, stop};
use crate::editing::pending::Scope;
use crate::editor::resize_fault::{self, Fault};

struct Grown {
    slots: Vec<verity_document::Identity>,
    order: Orders,
    history: [usize; 2],
    words: String,
}

fn pending_words(b: &mut Book) -> R<String> {
    let mut words = String::new();
    b.copy_pending(|text| {
        words.push_str(text);
        Ok(())
    })?;
    Ok(words)
}

fn grown(a: &mut App) -> R<Grown> {
    let b = a.book.as_mut().unwrap();
    assert_eq!(b.work.total(), 9);
    assert_eq!(b.recovery_scope(), Some(Scope::Partial));
    Ok(Grown {
        slots: b.work.live.slots.clone(),
        order: orders(b),
        history: history(b)?,
        words: pending_words(b)?,
    })
}

fn pending(a: &mut App, g: &Grown) -> R<()> {
    assert_eq!(status(a), "Edit pending");
    let b = a.book.as_mut().unwrap();
    assert_eq!(b.recovery_scope(), Some(Scope::Partial));
    assert!(b.retry_available() && b.work.total() == 9);
    assert_eq!(b.work.live.slots, g.slots);
    assert_eq!(pending_words(b)?, g.words);
    assert!(a.editor.draft_words()?.contains("Hello Hello Hello"));
    Ok(())
}

// The grown page is slot 8. A retry must compare it with the stopped basis.
fn changed_basis(a: &mut App, g: &Grown) -> R<()> {
    let b = a.book.as_mut().unwrap();
    let accepted = b.work.live.clone();
    let id = std::mem::replace(&mut b.work.doc.pages[8].id, uid());
    let reason = without_storage(|| retry(a)).unwrap_err();
    assert!(reason.contains("changed"), "{reason}");
    let b = a.book.as_mut().unwrap();
    assert!(accepted == b.work.live);
    b.work.doc.pages[8].id = id;
    pending(a, g)
}

fn finished(a: &mut App, g: &Grown, story: usize) -> R<()> {
    assert_eq!(status(a), "Unsaved changes");
    let b = a.book.as_mut().unwrap();
    assert!(!b.recovery_active() && !b.retry_available());
    assert_eq!(b.work.live.slots, g.slots);
    assert_eq!(orders(b), g.order);
    assert_eq!(history(b)?, g.history);
    assert_eq!(b.work.total(), 9);
    let t = &b.work.doc.stories[story];
    assert_eq!(t.frames.len(), 3);
    assert_eq!(t.paragraphs[0].text, "Hello Hello Hello");
    // Nothing is outstanding. A second retry or publication adds nothing.
    let accepted = b.work.live.clone();
    assert!(without_storage(|| b.retry_edit(&mut a.editor)).is_err());
    b.publish(&a.editor)?;
    assert!(accepted == b.work.live && b.work.total() == 9);
    assert_eq!(history(b)?, g.history);
    Ok(())
}

#[test]
fn cl06_growth_stop_retries_changed_basis_and_fault_then_finishes_once() -> R<()> {
    let cap = capture()?;
    let trial = Trial::new()?;
    let mut a = issue(&cap)?;
    let i = linked(&mut a, &trial.path())?;
    let disk = ok(fs::read(trial.path()))?;
    let b = a.book.as_ref().unwrap();
    let (prior, steps) = (b.page, history(b)?);
    let reason = failure(Point::AfterFlow, || a.execute(Do::Page(Add)));
    assert!(reason.contains("Test stop at AfterFlow"), "{reason}");
    let g = grown(&mut a)?;
    assert_eq!(g.history, steps);
    without_storage(|| {
        assert!(a.execute(Do::Page(Add)).is_err());
        assert!(a.execute(Do::Save).is_err());
    });
    pending(&mut a, &g)?;
    changed_basis(&mut a, &g)?;
    // A second fault before the first sync. Growth must not be installed again.
    resize_fault::arm(Some(Fault::AfterGrowth));
    let again = without_storage(|| retry(&mut a));
    let hits = resize_fault::hits();
    resize_fault::arm(None);
    assert!(again.unwrap_err().contains("AfterGrowth"));
    assert_eq!(hits, 1);
    pending(&mut a, &g)?;
    // A third fault after the first sync. Only the finishing work remains.
    stop(Point::Positions, || retry(&mut a));
    pending(&mut a, &g)?;
    without_storage(|| retry(&mut a))?;
    finished(&mut a, &g, i)?;
    assert_eq!(a.book.as_ref().unwrap().page, prior);
    assert!(disk == ok(fs::read(trial.path()))?);
    Ok(())
}

#[test]
fn cl06_save_stopped_after_growth_resumes_without_saving() -> R<()> {
    let cap = capture()?;
    let trial = Trial::new()?;
    let mut a = issue(&cap)?;
    let i = linked(&mut a, &trial.path())?;
    let disk = ok(fs::read(trial.path()))?;
    resize_fault::arm(Some(Fault::AfterGrowth));
    let first = without_storage(|| a.execute(Do::Save));
    let once = resize_fault::hits();
    let second = without_storage(|| retry(&mut a));
    let twice = resize_fault::hits();
    resize_fault::arm(None);
    assert!(first.unwrap_err().contains("AfterGrowth"));
    assert!(second.unwrap_err().contains("AfterGrowth"));
    assert_eq!([once, twice], [1, 2]);
    let g = grown(&mut a)?;
    pending(&mut a, &g)?;
    // Retry finishes the edit. It never performs the Save that was interrupted.
    without_storage(|| retry(&mut a))?;
    finished(&mut a, &g, i)?;
    assert!(disk == ok(fs::read(trial.path()))?);
    save(&mut a, &trial.path())?;
    assert_eq!(status(&a), "Saved");
    assert!(disk != ok(fs::read(trial.path()))?);
    Ok(())
}

fn park(a: &mut App) -> R<String> {
    let parked = a.book.as_mut().unwrap().editors[10].as_mut().unwrap();
    parked.place_test_caret(0, 0)?;
    parked.paste("Earlier draft ")?;
    parked.draft_words()
}

fn settled(a: &mut App, active: usize, text: &[u8]) -> R<()> {
    assert_eq!(status(a), "Unsaved changes");
    let b = a.book.as_mut().unwrap();
    assert!(!b.recovery_active() && b.work.total() == 8);
    assert!(ok(serde_json::to_vec(&b.work.doc.stories[active]))? == text);
    assert!(
        b.work.doc.stories[10].paragraphs[0]
            .text
            .starts_with("Earlier draft ")
    );
    let accepted = b.work.live.document.clone();
    assert!(without_storage(|| b.retry_edit(&mut a.editor)).is_err());
    b.publish(&a.editor)?;
    assert_eq!(b.work.live.document, accepted);
    Ok(())
}

#[test]
fn cl06_first_sync_refusal_keeps_active_and_parked_evidence() -> R<()> {
    let cap = capture()?;
    let trial = Trial::new()?;
    let mut a = issue(&cap)?;
    save(&mut a, &trial.path())?;
    let disk = ok(fs::read(trial.path()))?;
    paragraph(&mut a)?;
    let text = bytes(&mut a)?;
    let earlier = park(&mut a)?;
    let b = a.book.as_ref().unwrap();
    let (doc, old, steps, active) = (
        b.work.live.document.clone(),
        orders(b),
        history(b)?,
        b.active,
    );
    let host = b.work.doc.stories[10].frames[0].page;
    assert_ne!(host, b.work.doc.stories[active].frames[0].page);
    let cause = interrupt(&mut a, |a| a.execute(Do::Page(Add)));
    assert!(cause.contains("No page was added"), "{cause}");
    assert_eq!(status(&a), "Edit pending");
    let b = a.book.as_mut().unwrap();
    assert_eq!(b.recovery_scope(), Some(Scope::Unadopted));
    let loss = b.loss_message();
    assert!(loss.contains("A paragraph before Add.") && loss.contains(&earlier));
    // Only the parked story's host changes. Its evidence must refuse the retry.
    let id = std::mem::replace(&mut b.work.doc.pages[host].id, uid());
    let reason = without_storage(|| retry(&mut a)).unwrap_err();
    assert!(reason.contains("changed"), "{reason}");
    let b = a.book.as_mut().unwrap();
    assert!(b.work.live.document == doc && b.work.total() == 8 && b.retry_available());
    assert_eq!(b.editors[10].as_ref().unwrap().draft_words()?, earlier);
    b.work.doc.pages[host].id = id;
    assert!(bytes(&mut a)? == text);
    without_storage(|| retry(&mut a))?;
    settled(&mut a, active, &text)?;
    let b = a.book.as_ref().unwrap();
    assert!(b.work.live.document != doc);
    assert_eq!(orders(b), old);
    assert_eq!(history(b)?, steps);
    assert!(disk == ok(fs::read(trial.path()))?);
    Ok(())
}
