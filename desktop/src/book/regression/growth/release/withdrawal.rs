//! A05b. Compare recovery with the actual behaviour of the unguarded editor.
use super::*;
use crate::book::acceptance::isolated::withdrawal::Draft;
use crate::book::regression::journal_retry::Trial;
use crate::book::regression::page_baseline::acceptance::trial::parts;
use crate::editing::interruption::{Point, refuse_release, stop};
mod conflicts;
mod live;
mod original;
mod review;

// A separate allocation spends identities while leaving the story and all hosts intact.
fn spend(b: &mut Book) -> R<()> {
    let mut snapshot = b.work.live.document.snapshot();
    snapshot.counter += 1 << 32;
    b.work.live.document =
        verity_document::Document::open(snapshot).map_err(|e| format!("{e:?}"))?;
    b.changes.dirty = true;
    Ok(())
}

fn branches<'a>(b: &mut Book<'a>, e: &mut Editor<'a>) -> R<()> {
    for text in ["Hallo Hallo Hallo", "Hullo Hullo Hullo"] {
        b.prepare_flow(e)?;
        e.select_all()?;
        e.paste(text)?;
        b.publish(e)?;
        b.follow(e)?;
    }
    b.story_history(e, false)?;
    b.publish(e)?;
    b.follow(e)?;
    e.select_all()?;
    assert_eq!(e.draft_words()?, "Hallo Hallo Hallo");
    let [undo, redo] = e.entire_history(&b.work.doc.stories[b.active])?;
    assert!(!undo.is_empty() && redo.len() == 1);
    Ok(())
}

#[test]
fn a05b_restore_both_branches_and_selection() -> R<()> {
    let cap = capture()?;
    let (mut b, mut e) = grown(&cap)?;
    branches(&mut b, &mut e)?;
    let before = parts(&b, &e)?;
    let selection = e.locations();
    let revision = e.revision;
    let stamp = e.draft_stamp();
    let history = e.entire_history(&b.work.doc.stories[b.active])?;
    let mut draft = Draft::paste(&mut b, &mut e, "Hello")?;
    refuse_release(|| draft.submit(&mut b, &mut e));
    refuse_release(|| draft.retry(&mut b, &mut e));
    draft.withdraw(&mut b, &mut e, true)?;
    assert_eq!(e.locations(), selection);
    assert!(
        history == e.entire_history(&b.work.doc.stories[b.active])?,
        "Lost the earlier Redo"
    );
    assert!(e.matches_draft(&stamp));
    assert_eq!(e.revision, revision);
    assert!(before == parts(&b, &e)?);
    Ok(())
}

#[test]
fn a05b_remeasure_preserves_one_formatted_step() -> R<()> {
    let cap = capture()?;
    let (mut b, mut e) = Book::load(&cap, None)?;
    add_story(&mut b, &mut e)?;
    b.prepare_flow(&mut e)?;
    e.place_test_caret(0, 11)?;
    e.format(crate::editor::Format::Color(2))?;
    let mut draft = Draft::paste(&mut b, &mut e, " Hello Hello")?;
    let selection = e.locations();
    let revision = e.revision;
    let history = e.entire_history(&b.work.doc.stories[b.active])?;
    let mut expected = b.work.doc.stories[b.active].clone();
    e.snapshot(&mut expected)?;
    let reserved = e.slots.clone();
    spend(&mut b)?;
    b.work.doc.pages[3].objects[0].rect[0] += 5;
    let art = b.work.doc.pages[3].clone();
    // The isolated Draft owns this attempt. A live publish would claim it too.
    assert!(b.linked_proposal(&e).is_err());
    assert!(draft.submit(&mut b, &mut e).is_err());
    draft.retry(&mut b, &mut e)?.finish(&mut b, &e)?;
    assert!(draft.retry(&mut b, &mut e).is_err());
    assert!(draft.withdraw(&mut b, &mut e, true).is_err());
    assert_ne!(reserved, e.slots);
    assert_eq!(e.revision, revision);
    assert_eq!(e.locations(), selection);
    assert!(history == e.entire_history(&b.work.doc.stories[b.active])?);
    assert!(expected.paragraphs == b.work.doc.stories[b.active].paragraphs);
    assert!(expected.paragraphs[0].runs.len() >= 2);
    assert_eq!(e.draft_words()?, "Hello Hello Hello Hello");
    assert!(b.work.doc.pages[3] == art);
    assert_eq!(membership(&b), [0, 1, 8, 9, 2, 3, 4, 5, 6, 7]);
    Ok(())
}

#[test]
fn a05b_confirm_only_this_edit_then_correct_save_and_reopen() -> R<()> {
    let cap = capture()?;
    for clean in [true, false] {
        correction(&cap, clean)?;
    }
    Ok(())
}

fn correction(cap: &Capture, clean: bool) -> R<()> {
    let file = Trial::new()?;
    let (mut b, mut e) = grown(cap)?;
    if !clean {
        saved(&mut b, &e, &file.path())?;
    }
    branches(&mut b, &mut e)?;
    b.work.doc.pages[3].objects[0].rect[0] += 7;
    b.publish(&e)?;
    if clean {
        saved(&mut b, &e, &file.path())?;
    }
    let disk = ok(fs::read(file.path()))?;
    let art = b.work.doc.pages[3].clone();
    let before = parts(&b, &e)?;
    let live = b.work.live.clone();
    let status = if clean { "Saved" } else { "Unsaved changes" };
    assert_eq!(b.save_status(&e).label(), status);
    let mut draft = Draft::paste(&mut b, &mut e, "Hello")?;
    let stamp = e.draft_stamp();
    refuse_release(|| draft.submit(&mut b, &mut e));
    refuse_release(|| draft.retry(&mut b, &mut e));
    let (id, prior, pending) = draft.review()?;
    assert_eq!(id, b.work.doc.stories[b.active].id);
    assert_eq!(prior, "Hallo Hallo Hallo");
    assert_eq!(pending, "Hello");
    assert!(!draft.withdraw(&mut b, &mut e, false)?);
    stop(Point::RestoreDraft, || draft.withdraw(&mut b, &mut e, true));
    assert!(e.matches_draft(&stamp) && live == b.work.live);
    assert_eq!(b.save_status(&e).label(), "Edit pending");
    assert!(draft.withdraw(&mut b, &mut e, true)?);
    assert!(live == b.work.live && parts(&b, &e)? == before && b.work.doc.pages[3] == art);
    assert_eq!(b.work.total(), 9);
    assert_eq!(b.save_status(&e).label(), status);
    assert!(ok(fs::read(file.path()))? == disk);
    correct(&mut b, &mut e)?;
    saved(&mut b, &e, &file.path())?;
    let (again, _) = Book::load(cap, Some(file.path()))?;
    assert!(again.work.doc.stories[b.active] == b.work.doc.stories[b.active]);
    assert!(again.work.doc.pages[3] == art);
    assert_eq!(again.work.total(), 9);
    Ok(())
}

fn correct<'a>(b: &mut Book<'a>, e: &mut Editor<'a>) -> R<()> {
    for (redo, words) in [
        (true, "Hullo Hullo Hullo"),
        (false, "Hallo Hallo Hallo"),
        (false, "Hello Hello Hello"),
        (true, "Hallo Hallo Hallo"),
    ] {
        b.story_history(e, redo)?;
        b.publish(e)?;
        b.follow(e)?;
        assert_eq!(e.draft_words()?, words);
    }
    e.select_all()?;
    let mut fix = Draft::paste(b, e, "Hallo Hello Hello")?;
    fix.submit(b, e)?.finish(b, e)?;
    assert_eq!(
        b.work.doc.stories[b.active].paragraphs[0].text,
        "Hallo Hello Hello"
    );
    Ok(())
}

#[test]
fn a05b_withdraw_after_stale_plan_or_failed_rebuild_keeps_independent_work() -> R<()> {
    let cap = capture()?;
    for interrupt in [false, true] {
        let (mut b, mut e) = grown(&cap)?;
        branches(&mut b, &mut e)?;
        let parked = b.editors[10].as_mut().unwrap();
        parked.place_test_caret(0, 0)?;
        parked.paste("Lantern")?;
        let parked = parked.draft_stamp();
        let stamp = e.draft_stamp();
        let mut draft = Draft::paste(&mut b, &mut e, "Hello")?;
        let rejected = e.draft_stamp();
        spend(&mut b)?;
        b.work.doc.pages[3].objects[0].rect[0] += 3;
        let pages = b.work.doc.pages.clone();
        let live = b.work.live.clone();
        assert!(draft.submit(&mut b, &mut e).is_err());
        if interrupt {
            stop(Point::Remeasure, || draft.retry(&mut b, &mut e));
            assert!(draft.retry(&mut b, &mut e).is_err());
        }
        assert!(e.matches_draft(&rejected));
        assert!(draft.withdraw(&mut b, &mut e, true)?);
        assert!(e.matches_draft(&stamp));
        assert!(b.editors[10].as_ref().unwrap().matches_draft(&parked));
        assert!(b.work.live == live && b.work.doc.pages == pages && b.changes.dirty);
        assert_eq!(b.save_status(&e).label(), "Edit pending");
        b.publish(&e)?;
        assert!(
            b.work.doc.stories[10].paragraphs[0]
                .text
                .starts_with("Lantern")
        );
    }
    Ok(())
}
