//! Compare live recovery with the interrupted cases archived for 02.
use super::*;
use crate::book::regression::journal_retry::Trial;
use crate::book::regression::page_baseline::acceptance::{Step, observe, unchanged};
use crate::editing::interruption::{Point, stop};

fn stage<'a>(b: &mut Book<'a>, e: &mut Editor<'a>, grow: bool) -> R<()> {
    b.prepare_flow(e)?;
    if grow {
        e.place_test_caret(0, 11)?;
        e.edit(Command::Text(" Hello"))?;
    } else {
        e.select_all()?;
        e.paste("Hallo Hallo")?;
    }
    assert_eq!(e.flow.as_ref().unwrap().growth().len(), usize::from(grow));
    Ok(())
}

#[test]
fn a03_rejected_plan_survives_retry_but_preparation_discards_it() -> R<()> {
    let cap = capture()?;
    for prepare in [false, true] {
        let (mut b, mut e) = Book::load(&cap, None)?;
        add_story(&mut b, &mut e)?;
        stage(&mut b, &mut e, true)?;
        let stamp = e.draft_stamp();
        let before = b.work.live.document.clone();
        let selection = e.locations();
        b.work.live.slots.swap(0, 1);
        assert_eq!(
            b.publish(&e).unwrap_err(),
            "Linked story changed during preview"
        );
        assert!(b.retry_edit(&mut e).is_err());
        assert!(e.matches_draft(&stamp) && b.retry_available());
        assert_eq!(e.locations(), selection);
        if prepare {
            assert!(b.prepare_flow(&mut e).is_err());
        }
        assert_eq!(b.work.live.document, before);
        assert_eq!(e.flow.as_ref().unwrap().growth(), [(8, 1)]);
        b.work.live.slots.swap(0, 1);
        b.retry_edit(&mut e)?;
        assert_eq!(b.work.total(), 9);
        unchanged(&mut b, &e)?;
    }
    Ok(())
}

#[test]
fn a03_adopted_story_can_look_saved_until_another_call() -> R<()> {
    let cap = capture()?;
    for growth in [false, true] {
        let (mut b, mut e) = Book::load(&cap, None)?;
        add_story(&mut b, &mut e)?;
        let file = Trial::new()?;
        saved(&mut b, &e, &file.path())?;
        let disk = ok(fs::read(file.path()))?;
        let old = b.work.live.document.clone();
        stage(&mut b, &mut e, growth)?;
        assert_eq!(b.save_status(&e).label(), "Edit pending");
        let revision = e.revision;
        stop(Point::AfterFlow, || b.publish(&e));
        let accepted = b.work.live.document.clone();
        assert_ne!(old, accepted);
        let slots = b.work.live.slots.clone();
        assert_eq!(b.work.total(), 8 + usize::from(growth));
        assert_eq!(
            b.work.doc.stories[b.active].frames.len(),
            2 + usize::from(growth)
        );
        assert_eq!(membership(&b), b.work.paging.order);
        assert_eq!(b.save_status(&e).label(), "Edit pending");
        assert!(b.changes.dirty && b.changes.history_dirty && b.retry_available());
        assert!(b.publish(&e).is_err());
        let (result, trace) = observe(None, || b.retry_edit(&mut e));
        result?;
        assert!(trace.contains(&Step::Positions) && trace.contains(&Step::Paginate));
        assert!(!trace.contains(&Step::Flow));
        assert_eq!(b.work.live.document, accepted);
        assert_eq!(slots, b.work.live.slots);
        assert_eq!(revision, e.revision);
        assert_eq!(disk, ok(fs::read(file.path()))?);
        unchanged(&mut b, &e)?;
    }
    Ok(())
}

#[test]
fn a03_other_story_fails_after_linked_installation() -> R<()> {
    let cap = capture()?;
    let (mut b, mut e) = Book::load(&cap, None)?;
    add_story(&mut b, &mut e)?;
    stage(&mut b, &mut e, true)?;
    let other = b.editors[10].as_mut().unwrap();
    other.place_test_caret(0, 0)?;
    other.paste("Lantern")?;
    let stamp = other.draft_stamp();
    let old = b.work.live.document.clone();
    let page = b.work.doc.stories[10].frames[0].page;
    let original = ok(serde_json::to_vec(&b.work.doc.stories[10]))?;
    b.work.doc.stories[10].frames[0].page = usize::MAX;
    let (result, trace) = observe(None, || b.publish(&e));
    assert_eq!(result.unwrap_err(), "Changed ordinary frame binding");
    assert!(!trace.contains(&Step::First));
    assert_eq!(old, b.work.live.document);
    assert_eq!(b.work.total(), 8);
    assert!(b.retry_available());
    b.work.doc.stories[10].frames[0].page = page;
    assert_eq!(original, ok(serde_json::to_vec(&b.work.doc.stories[10]))?);
    assert!(b.editors[10].as_ref().unwrap().matches_draft(&stamp));
    // A changed second story cannot redirect the original proposal.
    assert!(b.retry_edit(&mut e).is_err());
    Ok(())
}

#[test]
fn a04_quiet_completion_does_not_repeat_release_review() -> R<()> {
    use verity_document::Contraction;
    use verity_studio::pagination::contraction::Decision;
    let cap = capture()?;
    for interrupt in [false, true] {
        let (mut b, mut e) = grown(&cap)?;
        update_policy(&mut b, |p| p.contraction = Contraction::Remove)?;
        propose_shorter(&mut b, &mut e)?;
        let expected = [(b.work.live.slots[8], Decision::Eligible)];
        if interrupt {
            stop(Point::Review, || b.publish_reviewed(&e));
            let (result, trace) = observe(None, || b.retry_edit(&mut e));
            result?;
            assert_eq!(trace, [Step::Review]);
        } else {
            assert_eq!(b.publish_reviewed(&e)?, expected);
        }
        assert_eq!(b.review_release(&e), expected);
        assert_eq!(b.work.total(), 9);
        unchanged(&mut b, &e)?;
    }
    Ok(())
}

#[test]
// Synthetic cuts only. These bypass discard on a real refusal. There is no
// recoverable failure return between installing slots and recording history.
fn a03_editor_acceptance_precedes_hosts_and_history() -> R<()> {
    let cap = capture()?;
    for point in [
        Point::BeforeAccept,
        Point::BeforeHosts,
        Point::BeforeHistory,
    ] {
        let (mut b, mut e) = Book::load(&cap, None)?;
        add_story(&mut b, &mut e)?;
        b.prepare_flow(&mut e)?;
        e.place_test_caret(0, 11)?;
        let stamp = e.draft_stamp();
        let revision = e.revision;
        let before = b.work.live.document.clone();
        let slots = e.slots.clone();
        stop(point, || e.edit(Command::Text(" Hello")));
        assert_eq!(before, b.work.live.document);
        assert_eq!(e.revision, revision);
        assert!(e.page_step(false).is_empty());
        assert_eq!(e.matches_draft(&stamp), point == Point::BeforeAccept);
        assert_eq!(e.slots == slots, point != Point::BeforeHistory);
        assert_eq!(e.flow.as_ref().unwrap().growth(), [(8, 1)]);
    }
    Ok(())
}

#[test]
fn a03_add_stops_before_blank_and_new_add_uses_current_page() -> R<()> {
    let cap = capture()?;
    for follow in [false, true] {
        let mut a = issue(&cap)?;
        let b = a.book.as_mut().unwrap();
        add_story(b, &mut a.editor)?;
        stage(b, &mut a.editor, true)?;
        let story = b.work.doc.stories[b.active].id.clone();
        assert_eq!(b.visible_page(), 1);
        let why = crate::editing::interruption::failure(Point::AfterFlow, || {
            a.execute(workspace::Do::Page(pages::Action::Add))
        });
        assert!(why.ends_with("Test stop at AfterFlow"));
        assert!(a.execute(workspace::Do::Page(pages::Action::Add)).is_err());
        key(&mut a, N::F5)?;
        let b = a.book.as_mut().unwrap();
        assert_eq!(&membership(b)[..3], &[0, 1, 8]);
        assert_eq!(b.work.total(), 9);
        assert_eq!(a.editor.page_step(false), [(8, 1)]);
        if follow {
            b.follow(&mut a.editor)?;
        }
        a.execute(workspace::Do::Page(pages::Action::Add))?;
        let b = a.book.as_mut().unwrap();
        let expected = if follow { [0, 1, 8, 9] } else { [0, 1, 9, 8] };
        assert_eq!(&membership(b)[..4], &expected);
        assert_eq!(b.work.paging.order, membership(b));
        assert_eq!(b.work.sequence().pages, b.work.paging.order);
        let t = b.work.doc.stories.iter().find(|t| t.id == story).unwrap();
        assert_eq!(t.paragraphs[0].text, "Hello Hello Hello");
        assert_eq!(
            t.frames.iter().map(|f| f.page).collect::<Vec<_>>(),
            [0, 1, 8]
        );
    }
    Ok(())
}

#[test]
fn a03_growth_updates_first_page_observation_before_artwork_capture() -> R<()> {
    let cap = capture()?;
    let (mut b, mut e) = Book::load(&cap, None)?;
    add_story(&mut b, &mut e)?;
    stage(&mut b, &mut e, true)?;
    b.work.doc.pages[0].objects[1].rect[0] += 7;
    assert!(b.work.doc.pages[0] != b.work.art.observed[0]);
    let (result, trace) = observe(None, || b.publish(&e));
    result?;
    assert_eq!(b.work.total(), 9);
    assert!(b.work.doc.pages[0] == b.work.art.observed[0]);
    assert!(trace.contains(&Step::Capture) && trace.contains(&Step::Artwork));
    unchanged(&mut b, &e)
}

#[test]
fn a04_finish_rehearses_again_only_on_verified_delivery() -> R<()> {
    use crate::book::acceptance::isolated::start;
    use verity_document::Contraction;
    use verity_studio::pagination::contraction::Decision;
    let cap = capture()?;
    let (mut b, mut e) = grown(&cap)?;
    update_policy(&mut b, |p| p.contraction = Contraction::Remove)?;
    propose_shorter(&mut b, &mut e)?;
    let mut work = start(&mut b, &e)?;
    let (interrupted, trace) = observe(None, || work.interrupt_review(&mut b, &e));
    assert_eq!(interrupted.unwrap_err(), "Interrupted delivery");
    assert!(trace.ends_with(&[Step::Dirty, Step::Review]));
    let pages = b.work.doc.pages.clone();
    let native = b.work.live.document.clone();
    let slot = b.work.live.slots.pop().unwrap();
    assert!(work.finish(&mut b, &e).is_err());
    b.work.live.slots.push(slot);
    let (answer, trace) = observe(None, || work.finish(&mut b, &e));
    assert_eq!(answer?, [(slot, Decision::Eligible)]);
    assert_eq!(trace, [Step::Review]);
    assert!(b.work.doc.pages == pages && b.work.total() == 9);
    assert_eq!(native, b.work.live.document);
    unchanged(&mut b, &e)
}

#[test]
fn a04_finish_linked_growth_survives_repeated_stops() -> R<()> {
    use crate::book::acceptance::isolated::start;
    use crate::editing::completion::Next;
    let cap = capture()?;
    let (mut b, mut e) = Book::load(&cap, None)?;
    add_story(&mut b, &mut e)?;
    let file = Trial::new()?;
    saved(&mut b, &e, &file.path())?;
    let disk = ok(fs::read(file.path()))?;
    stage(&mut b, &mut e, true)?;
    let mut work = start(&mut b, &e)?;
    let accepted = b.work.live.document.clone();
    let slots = b.work.live.slots.clone();
    let focus = (b.page, b.active, e.locations());
    assert_eq!(b.work.total(), 9);
    assert!(b.changes.history_dirty);
    assert_eq!(work.next(), Next::Positions);
    work.until(&mut b, &e, Next::Capture)?;
    work.step(&mut b, &e)?;
    assert_eq!(work.next(), Next::Destinations);
    for _ in 0..2 {
        let (result, trace) = observe(Some(Step::Final), || work.finish(&mut b, &e));
        assert!(result.is_err());
        assert_eq!(trace.last(), Some(&Step::Final));
        assert!(!trace.contains(&Step::Capture));
        assert_eq!(work.next(), Next::Final);
        assert_eq!(b.work.live.document, accepted);
        assert_eq!(b.work.live.slots, slots);
        assert!(b.changes.history_dirty);
    }
    let (result, trace) = observe(None, || work.finish(&mut b, &e));
    result?;
    assert_eq!(
        trace,
        [Step::Final, Step::Fields, Step::Dirty, Step::Review]
    );
    assert_eq!(b.work.live.document, accepted);
    assert_eq!(b.work.live.slots, slots);
    assert_eq!((b.page, b.active, e.locations()), focus);
    assert!(b.changes.dirty && b.changes.history_dirty);
    assert!(disk == ok(fs::read(file.path()))?);
    unchanged(&mut b, &e)
}
