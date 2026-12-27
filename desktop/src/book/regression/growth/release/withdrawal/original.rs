//! Repeat the original refusal cases against the guarded editor.
use super::*;

#[derive(Debug, Clone, Copy)]
enum Cause {
    Measure,
    Binding,
    Protected,
}

#[test]
fn a05b_original_layout_binding_and_release() -> R<()> {
    let cap = capture()?;
    for cause in [Cause::Measure, Cause::Binding, Cause::Protected] {
        for next in [Next::Empty, Next::Undo, Next::Visible] {
            observe(&cap, cause, next)?;
        }
    }
    Ok(())
}

#[derive(Debug, Clone, Copy)]
enum Next {
    Empty,
    Undo,
    Visible,
}

fn observe(cap: &Capture, cause: Cause, next: Next) -> R<()> {
    let (mut b, mut e) = grown(cap)?;
    let file = Trial::new()?;
    saved(&mut b, &e, &file.path())?;
    let disk = ok(fs::read(file.path()))?;
    propose_shorter(&mut b, &mut e)?;
    let stamp = e.draft_stamp();
    match cause {
        Cause::Measure => spend(&mut b)?,
        Cause::Binding => b.work.live.slots.swap(0, 1),
        Cause::Protected => {
            let key = transform::key(&b.work.doc.stories[b.active].frames[2].id, true);
            b.work.doc.pages[8].angles.insert(key, 300);
        }
    }
    let before = e.entire_history(&b.work.doc.stories[b.active])?;
    assert!(b.publish(&e).is_err());
    assert!(b.publish(&e).is_err());
    assert!(b.write(&e, &file.path()).is_err());
    assert!(ok(fs::read(file.path()))? == disk);
    match next {
        Next::Undo => assert!(b.story_history(&mut e, false).is_err()),
        Next::Empty => assert!(b.prepare_flow(&mut e).is_err()),
        Next::Visible => assert!(b.prepare_event(&mut e).is_err()),
    }
    assert!(before == e.entire_history(&b.work.doc.stories[b.active])?);
    assert!(e.matches_draft(&stamp));
    assert_eq!(e.draft_words()?, "Hello");
    assert_eq!(b.work.doc.stories[b.active].frames.len(), 3);
    if matches!(cause, Cause::Binding) {
        assert!(b.retry_edit(&mut e).is_err());
        assert!(b.undo_pending(&mut e).is_err());
        b.work.live.slots.swap(0, 1);
    }
    if matches!(cause, Cause::Protected) {
        assert!(b.retry_edit(&mut e).is_err());
        dialogs::replies([("undo-pending", "Undo")]);
        assert!(b.undo_pending(&mut e)?);
        assert_eq!(e.draft_words()?, "Hello Hello Hello");
        assert_eq!(b.work.doc.stories[b.active].frames.len(), 3);
    } else {
        b.retry_edit(&mut e)?;
        assert_eq!(b.work.doc.stories[b.active].frames.len(), 2);
        assert_eq!(e.draft_words()?, "Hello");
    }
    assert_eq!(b.save_status(&e).label(), "Unsaved changes");
    Ok(())
}
