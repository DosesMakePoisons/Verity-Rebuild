//! A03.1, A03.2 and A03.5. Refusal keeps the proposal and the actual pages.
use super::*;

#[test]
fn a03_handoff_private_frame_keeps_its_own_cancel() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let b = a.book.as_mut().unwrap();
    automatic(b)?;
    b.prepare_flow(&mut a.editor)?;
    let view = View {
        size: (1280, 880),
        offset: (320, 20),
        scale: 100,
        paper_size: (640, 840),
    };
    let before = b.work.live.clone();
    let binding = a.editor.binding();
    assert!(a.editor.start_resize(view, (914, 668))?);
    a.editor.preview_resize(view, (860, 668))?;
    assert!(start(b, &a.editor).is_err());
    assert!(a.editor.active_frame().is_some());
    a.editor.finish_resize(false)?;
    assert_eq!(a.editor.binding(), binding);
    assert!(before == b.work.live);
    Ok(())
}

#[test]
fn a03_handoff_rejects_changed_constraints_or_unexplained_plan() -> R<()> {
    let cap = capture()?;
    let (mut b, mut e) = proposal(&cap)?;
    let before = b.work.live.clone();
    let host = e.flow.take();
    assert!(start(&mut b, &e).is_err());
    e.flow = host;
    let template = &mut e.flow.as_mut().unwrap().template;
    let story = std::mem::replace(&mut template.id, uid());
    assert!(start(&mut b, &e).is_err());
    e.flow.as_mut().unwrap().template.id = story;
    let active = b.active;
    b.work.doc.stories[active].frames[0].rect[2] += 1;
    assert!(start(&mut b, &e).is_err());
    b.work.doc.stories[active].frames[0].rect[2] -= 1;
    b.work.doc.pages[0].sequence = Some(b.work.sequence());
    assert!(start(&mut b, &e).is_err());
    b.work.doc.pages[0].sequence = None;
    assert!(b.work.live == before);
    start(&mut b, &e)?.finish(&mut b, &e)?;
    assert_eq!(b.work.total(), 10);
    Ok(())
}

#[test]
fn a03_handoff_retains_protected_frame_until_original_basis_returns() -> R<()> {
    let cap = capture()?;
    let (mut b, mut e) = grown(&cap)?;
    propose_shorter(&mut b, &mut e)?;
    let key = transform::key(&b.work.doc.stories[b.active].frames[2].id, true);
    let before = b.work.live.clone();
    let draft = e.draft_stamp();
    b.work.doc.pages[8].angles.insert(key.clone(), 300);
    for _ in 0..2 {
        assert!(start(&mut b, &e).is_err());
        assert!(b.work.live == before && e.matches_draft(&draft));
        assert_eq!(b.work.doc.stories[b.active].frames.len(), 3);
    }
    b.work.doc.pages[8].angles.remove(&key);
    start(&mut b, &e)?.finish(&mut b, &e)?;
    assert_eq!(b.work.doc.stories[b.active].frames.len(), 2);
    assert_eq!(b.work.total(), 9);
    Ok(())
}

#[test]
fn a03_handoff_only_original_editors_can_finish_the_installed_pages() -> R<()> {
    let cap = capture()?;
    let (mut b, mut e) = proposal(&cap)?;
    let mut work = Handoff::begin(&mut b, &e)?;
    work.advance(&mut b, &e)?;
    work.advance(&mut b, &e)?;
    let before = b.work.live.clone();
    let pages = b.work.doc.pages.clone();
    let other = b.work.live.editor(b.cap, &b.work.doc.stories[10])?;
    let original = b.editors[10].replace(other);
    assert!(work.complete(&mut b, &e).is_err());
    b.editors[10] = original;
    let host = e.flow.take();
    assert!(work.complete(&mut b, &e).is_err());
    e.flow = host;
    b.work.live.slots.swap(8, 9);
    assert!(work.complete(&mut b, &e).is_err());
    b.work.live.slots.swap(8, 9);
    let key = std::mem::replace(&mut b.work.doc.pages[9].id, uid());
    assert!(work.complete(&mut b, &e).is_err());
    b.work.doc.pages[9].id = key;
    b.work.live.invalidate();
    assert!(work.complete(&mut b, &e).is_err());
    b.work.live = before.clone();
    assert!(start(&mut b, &e).is_err());
    assert!(b.work.live == before && b.work.doc.pages == pages);
    let mut completion = work.complete(&mut b, &e)?;
    assert!(work.complete(&mut b, &e).is_err());
    completion.finish(&mut b, &e)?;
    assert_eq!(b.work.total(), 10);
    Ok(())
}

#[test]
fn a03_handoff_only_finished_plans_may_be_parked() -> R<()> {
    let cap = capture()?;
    for stage in ["draft", "installed", "finishing", "done"] {
        park_after(&cap, stage)?;
    }
    Ok(())
}

fn park_after(cap: &Capture, stage: &str) -> R<()> {
    let (mut b, mut e) = proposal(cap)?;
    let linked = b.active;
    let mut attempt = Handoff::begin(&mut b, &e)?;
    attempt.advance(&mut b, &e)?;
    if stage != "draft" {
        attempt.advance(&mut b, &e)?;
    }
    if stage == "done" || stage == "finishing" {
        let mut work = attempt.complete(&mut b, &e)?;
        if stage == "done" {
            work.finish(&mut b, &e)?;
        } else {
            assert!(work.interrupt_review(&mut b, &e).is_err());
        }
    }
    let page = b.work.doc.stories[10].frames[0].page;
    b.focus(&mut e, page, 10)?;
    e.place_test_caret(0, 0)?;
    e.paste("Another story")?;
    let before = b.work.live.clone();
    let story = b.work.doc.stories[linked].clone();
    let mut next = Handoff::begin(&mut b, &e)?;
    if stage == "done" {
        next.complete(&mut b, &e)?.finish(&mut b, &e)?;
        assert_eq!(b.work.total(), 10);
        assert!(
            b.work.doc.stories[10].paragraphs[0]
                .text
                .starts_with("Another story")
        );
    } else {
        for _ in 0..2 {
            assert!(
                matches!(next.complete(&mut b, &e), Err(reason) if reason == "Another editor owns a proposal")
            );
            assert!(before == b.work.live);
        }
    }
    assert!(b.work.doc.stories[linked] == story);
    Ok(())
}

#[test]
fn a03_handoff_checks_installed_queue_and_synchronised_rows() -> R<()> {
    let cap = capture()?;
    let (mut b, e) = proposal(&cap)?;
    let old = b.work.live.clone();
    let mut work = Handoff::begin(&mut b, &e)?;
    work.advance(&mut b, &e)?;
    work.advance(&mut b, &e)?;
    assert!(b.has_installed_proposal(&e, &old));
    let last = b.work.live.invalidated.pop().unwrap();
    assert!(!b.has_installed_proposal(&e, &old));
    b.work.live.invalidated.push(last);
    let mut completion = work.complete(&mut b, &e)?;
    assert_eq!(completion.next(), Next::Positions);
    let original = b.work.doc.stories[10].clone();
    b.work.doc.stories[10].paragraphs[0].text.push('!');
    assert!(b.verify_batch(&e).is_err());
    assert!(completion.finish(&mut b, &e).is_err());
    b.work.doc.stories[10] = original;
    b.verify_batch(&e)?;
    completion.finish(&mut b, &e)?;
    Ok(())
}

#[test]
fn a03_handoff_uncertain_batch_cannot_be_submitted_again() -> R<()> {
    let cap = capture()?;
    let (mut b, e) = proposal(&cap)?;
    let parked = b.editors[10].as_mut().unwrap();
    parked.place_test_caret(0, 0)?;
    parked.paste("Lantern")?;
    let mut work = Handoff::begin(&mut b, &e)?;
    stop(Point::ConfirmBatch, || work.complete(&mut b, &e));
    assert_eq!(work.pending(), Pending::Uncertain);
    assert!(
        b.work.doc.stories[10].paragraphs[0]
            .text
            .starts_with("Lantern")
    );
    let installed = b.work.live.clone();
    for _ in 0..2 {
        let (result, trace) = observe(None, || work.complete(&mut b, &e));
        assert!(result.is_err() && trace.is_empty());
        assert!(b.work.live == installed && b.changes.history_dirty && b.changes.dirty);
    }
    Ok(())
}

#[test]
fn a03_handoff_rejects_new_parked_epoch_at_equal_revision() -> R<()> {
    let cap = capture()?;
    let (mut b, e) = proposal(&cap)?;
    let mut work = Handoff::begin(&mut b, &e)?;
    work.advance(&mut b, &e)?;
    let parked = b.editors[10].as_mut().unwrap();
    let stamp = parked.draft_stamp();
    let selection = parked.locations();
    let revision = parked.revision;
    let words = parked.draft_words()?;
    parked.place_test_caret(0, 0)?;
    parked.paste("Lantern")?;
    parked.history(false)?;
    parked.resume(selection)?;
    parked.revision = revision;
    assert!(!parked.matches_draft(&stamp));
    assert_eq!(parked.draft_words()?, words);
    assert_eq!(parked.entire_history(&b.work.doc.stories[10])?[1].len(), 1);
    assert!(work.advance(&mut b, &e).is_err());
    assert_eq!(b.work.total(), 8);
    Ok(())
}

#[test]
fn a03_handoff_changed_docket_cannot_adopt_the_same_page_keys() -> R<()> {
    let cap = capture()?;
    let (mut b, e) = proposal(&cap)?;
    let before = b.work.live.clone();
    change_owner(&mut b)?;
    let changed = b.work.live.clone();
    assert!(start(&mut b, &e).is_err());
    assert!(changed == b.work.live);
    b.work.live = before;
    start(&mut b, &e)?.finish(&mut b, &e)?;
    assert_eq!(b.work.total(), 10);
    Ok(())
}
