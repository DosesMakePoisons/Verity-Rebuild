//! A03.2–4. Verify the editor's linked draft against the actual publication.
use super::*;
mod batch;
mod conflicts;
use crate::book::acceptance::isolated::start;
use crate::book::regression::page_baseline::acceptance::{Step, observe, unchanged};

fn proposal(cap: &Capture) -> R<(Book<'_>, Editor<'_>)> {
    let (mut b, mut e) = Book::load(cap, None)?;
    add_story(&mut b, &mut e)?;
    b.prepare_flow(&mut e)?;
    e.place_test_caret(0, 11)?;
    e.edit(Command::Text(" Hello Hello"))?;
    assert_eq!(e.page_step(false), [(8, 1), (9, 8)]);
    Ok((b, e))
}

#[test]
fn a03_handoff_growth_keeps_first_page_artwork_undoable() -> R<()> {
    let cap = capture()?;
    let (mut b, mut e) = proposal(&cap)?;
    let x = b.work.doc.pages[0].objects[1].rect[0];
    b.work.doc.pages[0].objects[1].rect[0] += 7;
    let mut handoff = Handoff::begin(&mut b, &e)?;
    handoff.advance(&mut b, &e)?;
    handoff.advance(&mut b, &e)?;
    assert_eq!(b.work.art.observed[0].objects[1].rect[0], x);
    let key = std::mem::replace(&mut b.work.doc.pages[8].id, uid());
    assert!(handoff.complete(&mut b, &e).is_err());
    b.work.doc.pages[8].id = key;
    let mut work = handoff.complete(&mut b, &e)?;
    assert_eq!(b.work.art.observed[0].objects[1].rect[0], x);
    assert!(b.work.art.observed[0].sequence == b.work.doc.pages[0].sequence);
    let (result, trace) = observe(None, || work.finish(&mut b, &e));
    result?;
    assert_eq!(trace.iter().filter(|&&s| s == Step::Artwork).count(), 1);
    let slots = b.work.live.slots.clone();
    let rows = b.work.live.document.clone();
    for redo in [false, true] {
        b.object_history(&mut e, redo)?;
        assert_eq!(
            b.work.doc.pages[0].objects[1].rect[0],
            if redo { x + 7 } else { x }
        );
        assert_eq!(b.work.live.document, rows);
        assert_eq!(b.work.live.slots, slots);
        assert_eq!(membership(&b), [0, 1, 8, 9, 2, 3, 4, 5, 6, 7]);
        assert_eq!(membership(&b), b.work.sequence().pages);
    }
    unchanged(&mut b, &e)
}

#[test]
fn a03_handoff_rejects_replaced_page_before_growth() -> R<()> {
    let cap = capture()?;
    let (mut b, e) = proposal(&cap)?;
    let before = b.work.live.document.clone();
    let key = std::mem::replace(&mut b.work.doc.pages[1].id, uid());
    assert!(start(&mut b, &e).is_err());
    assert_eq!(b.work.live.document, before);
    assert_eq!(b.work.total(), 8);
    b.work.doc.pages[1].id = key;
    start(&mut b, &e)?.finish(&mut b, &e)?;
    assert_eq!(b.work.total(), 10);
    Ok(())
}

#[test]
fn a03_handoff_detects_changed_parked_story_after_sync() -> R<()> {
    let cap = capture()?;
    let (mut b, e) = proposal(&cap)?;
    let mut work = start(&mut b, &e)?;
    let original = b.work.doc.stories[10].clone();
    b.work.doc.stories[10].paragraphs[0].text.push('!');
    assert!(work.step(&mut b, &e).is_err());
    b.work.doc.stories[10] = original;
    work.finish(&mut b, &e)?;
    unchanged(&mut b, &e)
}

use crate::book::acceptance::isolated::handoff::{Handoff, Pending};
use crate::book::regression::journal_retry::Trial;
use crate::editing::completion::Next;
use crate::editing::interruption::{Point, stop};

// A03.1, A03.3, A04.7. The first sync can be quiet even though a page now exists.
#[test]
fn a03_handoff_resumes_at_first_then_positions_then_after_capture() -> R<()> {
    let cap = capture()?;
    for words in [2, 3, 5] {
        let (mut b, mut e) = Book::load(&cap, None)?;
        add_story(&mut b, &mut e)?;
        let file = Trial::new()?;
        saved(&mut b, &e, &file.path())?;
        let disk = ok(fs::read(file.path()))?;
        let old = b.work.live.document.clone();
        b.prepare_flow(&mut e)?;
        e.select_all()?;
        let paragraph = vec!["Hallo"; words].join(" ");
        e.paste(&paragraph)?;
        let selection = e.locations();
        let stamp = e.draft_stamp();
        let mut work = Handoff::begin(&mut b, &e)?;
        assert_eq!(work.pending(), Pending::Validate);
        work.advance(&mut b, &e)?;
        assert_eq!(work.pending(), Pending::Install);
        let key = std::mem::replace(&mut b.work.doc.pages[1].id, uid());
        for _ in 0..2 {
            assert!(work.advance(&mut b, &e).is_err());
            assert_eq!(old, b.work.live.document);
            assert!(e.matches_draft(&stamp));
            assert_eq!(b.work.total(), 8);
        }
        b.work.doc.pages[1].id = key;
        work.advance(&mut b, &e)?;
        assert_eq!(work.pending(), Pending::First { linked: true });
        assert!(b.changes.dirty && b.changes.history_dirty && b.save_status(&e).label() != "Saved");
        assert_eq!(b.work.total(), 6 + words);
        let accepted = b.work.live.document.clone();
        let slots = b.work.live.slots.clone();
        let (result, trace) = observe(None, || work.complete(&mut b, &e));
        let mut remaining = result?;
        assert!(!trace.contains(&Step::Flow));
        assert_eq!(remaining.next(), Next::Positions);
        remaining.until(&mut b, &e, Next::Destinations)?;
        let (result, trace) = observe(None, || remaining.finish(&mut b, &e));
        result?;
        assert!(!trace.contains(&Step::Capture) && trace.ends_with(&[Step::Review]));
        assert_eq!(e.locations(), selection);
        assert_eq!(b.work.doc.stories[b.active].paragraphs[0].text, paragraph);
        assert_eq!(b.work.live.document, accepted);
        assert_eq!(b.work.live.slots, slots);
        assert_eq!(membership(&b), b.work.paging.order);
        assert_eq!(ok(fs::read(file.path()))?, disk);
        unchanged(&mut b, &e)?;
    }
    Ok(())
}

#[test]
fn a03_handoff_keeps_both_drafts_through_failed_row_preparation() -> R<()> {
    let cap = capture()?;
    for linked in [false, true] {
        let (mut b, mut e) = if linked {
            proposal(&cap)?
        } else {
            Book::load(&cap, None)?
        };
        if !linked {
            e.place_test_caret(0, 0)?;
            e.paste("Proof")?;
        }
        let parked = b.editors[10].as_mut().unwrap();
        parked.place_test_caret(0, 0)?;
        parked.paste("Lantern")?;
        let stamp = parked.draft_stamp();
        let before = b.work.doc.stories[10].clone();
        let mut work = Handoff::begin(&mut b, &e)?;
        work.advance(&mut b, &e)?;
        if linked {
            work.advance(&mut b, &e)?;
        }
        let accepted = b.work.live.clone();
        let slots = b.work.live.slots.clone();
        for _ in 0..2 {
            let (result, trace) = observe(None, || work.without_host(&mut b, &e, 10));
            assert_eq!(result.unwrap_err(), "Page");
            assert_eq!(trace, [Step::First]);
            assert_eq!(work.pending(), Pending::First { linked });
            assert!(b.work.live == accepted && b.work.doc.stories[10] == before);
            assert!(b.editors[10].as_ref().unwrap().matches_draft(&stamp));
        }
        let (result, trace) = observe(None, || {
            let mut remaining = work.complete(&mut b, &e)?;
            assert_eq!(remaining.causes(), (Some("Page"), Some("Page")));
            b.work.live.slots.swap(0, 1);
            assert!(remaining.step(&mut b, &e).is_err());
            assert_eq!(
                remaining.causes(),
                (Some("Page"), Some("Cannot verify unfinished input"))
            );
            b.work.live.slots.swap(0, 1);
            remaining.finish(&mut b, &e)
        });
        result?;
        assert!(!trace.contains(&Step::Flow));
        assert_eq!(trace.iter().filter(|&&s| s == Step::First).count(), 1);
        assert!(
            b.work.doc.stories[10].paragraphs[0]
                .text
                .starts_with("Lantern")
        );
        assert_eq!(b.work.live.slots, slots);
        assert!(b.changes.dirty && b.changes.history_dirty);
        unchanged(&mut b, &e)?;
    }
    Ok(())
}

#[test]
fn a03_handoff_refuses_torn_commit_and_equal_revision() -> R<()> {
    let cap = capture()?;
    for point in [
        Point::BeforeAccept,
        Point::BeforeHosts,
        Point::BeforeHistory,
    ] {
        let (mut b, mut e) = Book::load(&cap, None)?;
        add_story(&mut b, &mut e)?;
        let old = b.work.live.document.clone();
        b.prepare_flow(&mut e)?;
        e.place_test_caret(0, 11)?;
        stop(point, || e.edit(Command::Text(" Hello")));
        e.revision += 1;
        assert!(start(&mut b, &e).is_err());
        assert_eq!(old, b.work.live.document);
    }
    let (mut b, mut e) = proposal(&cap)?;
    e.revision -= 1;
    assert!(start(&mut b, &e).is_err());
    assert_eq!(b.work.total(), 8);
    Ok(())
}
