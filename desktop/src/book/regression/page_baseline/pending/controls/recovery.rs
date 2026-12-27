//! Confirmation is separate from retrying the earlier text.
use super::*;

#[derive(Debug, PartialEq)]
struct Layout {
    story: Vec<u8>,
    photo: [i64; 4],
    caption: [i64; 4],
    angle: i32,
}
fn layout(a: &mut App) -> R<Layout> {
    Ok(Layout {
        story: bytes(a)?,
        photo: page_art(a).rect,
        caption: caption(a).rect,
        angle: art_angle(a),
    })
}

fn depths(a: &App, prior: &Text) -> R<([usize; 2], [usize; 2])> {
    Ok((
        history(a.book.as_ref().unwrap())?,
        [
            a.editor.export_steps(prior, false)?.len(),
            a.editor.export_steps(prior, true)?.len(),
        ],
    ))
}
fn recover_control(a: &mut App, c: Control, pointer: bool) -> R<Vec<u8>> {
    let before = orders(a.book.as_ref().unwrap());
    let prior = current(a)?;
    let start = depths(a, &prior)?;
    let rev = a.editor.revision;
    let doc = a.book.as_ref().unwrap().work.live.document.clone();
    let caption_before = caption(a).rect;
    begin(a, c)?;
    let draft = start_failure(a, c, pointer)?;
    verify_pending(a, &draft, &before)?;
    assert!(finish(a, c, true).is_err(), "{c:?}");
    assert!(active(a, c), "{c:?}");
    assert_eq!(a.editor.revision, rev);
    assert_eq!(depths(a, &prior)?, start);
    assert_eq!(caption(a).rect, caption_before);
    assert_eq!(a.book.as_ref().unwrap().work.live.document, doc);
    assert!(a.history(false).is_err());
    assert!(a.history(true).is_err());
    assert!(a.execute(Do::Page(Add)).is_err());
    verify_pending(a, &draft, &before)?;
    a.input(Event::Focused(false))?;
    a.input(Event::Focused(true))?;
    assert!(active(a, c), "{c:?}");
    verified_retry(a, &draft, &before)?;
    assert!(active(a, c));
    let b = a.book.as_ref().unwrap();
    assert_eq!(
        ok(serde_json::to_vec(&b.work.doc.stories[b.active]))?,
        ok(serde_json::to_vec(&prior))?
    );
    assert!(b.check_file_action(&a.editor).is_err());
    assert_eq!(depths(a, &prior)?, start);
    assert_eq!(caption(a).rect, caption_before);
    assert_eq!(a.editor.revision, rev);
    assert!(a.history(false).is_err());
    assert!(a.visit(1).is_err());
    assert!(a.execute(Do::Page(Add)).is_err());
    // A stray mouse movement after retry must not change the held destination.
    move_pointer(a, (101, 104))?;
    a.held_key_input(&K::Named(N::Enter), true, false)?;
    assert!(!active(a, c));
    assert_eq!(orders(a.book.as_ref().unwrap()), before);
    assert_eq!(parked(a)?, draft);
    let expected = if matches!(c, Frame | Spacing) {
        ([0, 0], [1, 0])
    } else {
        ([1, 0], [0, 0])
    };
    assert_eq!(depths(a, &prior)?, expected, "{c:?}");
    Ok(draft)
}

fn round_trip(a: &mut App, old: &Layout, new: &Layout, text: &[u8]) -> R<()> {
    for (redo, expected) in [(false, old), (true, new)] {
        a.history(redo)?;
        a.book.as_mut().unwrap().publish(&a.editor)?;
        assert_eq!(&layout(a)?, expected);
        assert_eq!(parked(a)?, text);
    }
    Ok(())
}
fn check_control(c: Control) -> R<()> {
    let cap = capture()?;
    let mut ordinary = issue(&cap)?;
    let old = layout(&mut ordinary)?;
    begin(&mut ordinary, c)?;
    finish(&mut ordinary, c, true)?;
    let new = layout(&mut ordinary)?;
    assert_ne!(old, new);
    for pointer in [false, true] {
        let mut a = issue(&cap)?;
        let count = STORAGE_ENTRIES.get();
        let draft = recover_control(&mut a, c, pointer)?;
        assert_eq!(STORAGE_ENTRIES.get(), count);
        assert_eq!(layout(&mut a)?, new, "{c:?}");
        round_trip(&mut a, &old, &new, &draft)?;
        let trial = Trial::new()?;
        let i = a.book.as_ref().unwrap().active;
        save(&mut a, &trial.path())?;
        reopen(&mut a, &trial.path())?;
        a.book.as_mut().unwrap().focus(&mut a.editor, 2, i)?;
        assert_eq!(layout(&mut a)?, new);
        if !matches!(c, Frame | Spacing) {
            a.enter_select();
        }
        round_trip(&mut a, &old, &new, &draft)?;
    }
    Ok(())
}
#[test]
fn exit_transform() -> R<()> {
    check_control(Transform)
}
#[test]
fn exit_rotation() -> R<()> {
    check_control(Rotate)
}
#[test]
fn exit_dimension() -> R<()> {
    check_control(Dimension)
}
#[test]
fn exit_frame() -> R<()> {
    check_control(Frame)
}
#[test]
fn exit_spacing() -> R<()> {
    check_control(Spacing)
}
#[test]
fn exit_artwork() -> R<()> {
    check_control(Artwork)
}

#[test]
fn e03b_automatic_resize_requires_explicit_cancel_before_text_retry() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    crate::book::regression::growth::automatic(a.book.as_mut().unwrap())?;
    let old = layout(&mut a)?;
    let before = orders(a.book.as_ref().unwrap());
    begin(&mut a, Frame)?;
    assert!(a.editor.flow.is_some());
    let draft = start_failure(&mut a, Frame, true)?;
    assert!(finish(&mut a, Frame, true).is_err());
    assert!(retry(&mut a).unwrap_err().contains("Escape"));
    verify_pending(&mut a, &draft, &before)?;
    a.held_key_input(&K::Named(N::Escape), true, false)?;
    assert_eq!(layout(&mut a)?, old);
    verified_retry(&mut a, &draft, &before)?;
    assert_eq!(layout(&mut a)?, old);
    Ok(())
}

#[test]
fn e03b_first_failure_at_release_preserves_revision_and_history() -> R<()> {
    let cap = capture()?;
    for c in [Frame, Artwork, Spacing, Transform] {
        let mut a = issue(&cap)?;
        let prior = current(&mut a)?;
        let old = layout(&mut a)?;
        let before = orders(a.book.as_ref().unwrap());
        let rev = a.editor.revision;
        begin(&mut a, c)?;
        let draft = stage(&mut a)?;
        interrupt(&mut a, |a| finish(a, c, true));
        assert!(active(&a, c));
        assert_eq!(a.editor.revision, rev);
        assert_eq!(depths(&a, &prior)?, ([0, 0], [0, 0]));
        verify_pending(&mut a, &draft, &before)?;
        a.book.as_mut().unwrap().work.live.invalidate();
        verified_retry(&mut a, &draft, &before)?;
        let b = a.book.as_ref().unwrap();
        assert!(b.work.doc.stories[b.active].frames == prior.frames);
        key(&mut a, N::Escape)?;
        assert_eq!(layout(&mut a)?, old);
        assert_eq!(depths(&a, &prior)?, ([0, 0], [0, 0]));
    }
    Ok(())
}

#[test]
fn e03b_held_move_cannot_bypass_composition_or_changed_target() -> R<()> {
    use winit::event::Ime;
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let before = orders(a.book.as_ref().unwrap());
    begin(&mut a, Transform)?;
    let draft = start_failure(&mut a, Transform, true)?;
    a.input(Event::Ime(Ime::Preedit("pre".into(), None)))?;
    assert!(retry(&mut a).unwrap_err().contains("Copy"));
    a.book.as_mut().unwrap().copy_pending(|s| {
        assert_eq!(s, "pre");
        Ok(())
    })?;
    let b = a.book.as_mut().unwrap();
    let page = b.work.doc.stories[PARKED].frames[0].page;
    let id = std::mem::take(&mut b.work.doc.pages[page].id);
    assert!(retry(&mut a).unwrap_err().contains("changed"));
    assert!(active(&a, Transform));
    verify_pending(&mut a, &draft, &before)?;
    a.book.as_mut().unwrap().work.doc.pages[page].id = id;
    verified_retry(&mut a, &draft, &before)?;
    key(&mut a, N::Escape)?;
    assert_eq!(history(a.book.as_ref().unwrap())?, [0, 0]);
    Ok(())
}

#[test]
fn e03b_existing_redo_survives_cancel_and_text_retry() -> R<()> {
    let cap = capture()?;
    for c in [Frame, Artwork] {
        let mut a = issue(&cap)?;
        let prior = current(&mut a)?;
        let old = layout(&mut a)?;
        let before = orders(a.book.as_ref().unwrap());
        begin(&mut a, c)?;
        finish(&mut a, c, true)?;
        let new = layout(&mut a)?;
        a.history(false)?;
        a.book.as_mut().unwrap().publish(&a.editor)?;
        assert_eq!(layout(&mut a)?, old);
        let steps = depths(&a, &prior)?;
        assert_eq!(steps.0[1] + steps.1[1], 1);
        let i = a.book.as_ref().unwrap().active;
        a.book.as_mut().unwrap().focus(&mut a.editor, 2, i)?;
        if c == Frame {
            assert!(a.editor.start_resize(a.view, (914, 668))?);
            move_pointer(&mut a, (860, 668))?;
        } else {
            begin(&mut a, c)?;
        }
        let draft = start_failure(&mut a, c, true)?;
        assert!(finish(&mut a, c, true).is_err());
        assert_eq!(depths(&a, &prior)?, steps);
        key(&mut a, N::Escape)?;
        verified_retry(&mut a, &draft, &before)?;
        assert_eq!(depths(&a, &prior)?, steps);
        a.history(true)?;
        a.book.as_mut().unwrap().publish(&a.editor)?;
        assert_eq!(layout(&mut a)?, new);
        assert_eq!(parked(&a)?, draft);
    }
    Ok(())
}

#[test]
fn e03b_key_dispatch_after_retry_keeps_extra_text_and_checks_artwork() -> R<()> {
    use winit::event::Ime;
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let old = layout(&mut a)?;
    let before = orders(a.book.as_ref().unwrap());
    begin(&mut a, Artwork)?;
    let draft = start_failure(&mut a, Artwork, true)?;
    let f5 = K::Named(N::F5);
    a.held_key_input(&f5, false, false)?;
    a.held_key_input(&f5, true, true)?;
    verify_pending(&mut a, &draft, &before)?;
    verified_retry(&mut a, &draft, &before)?;
    a.input(Event::Ime(Ime::Preedit("w".into(), None)))?;
    a.held_key_input(&K::Named(N::Enter), true, false)?;
    assert!(active(&a, Artwork));
    a.input(Event::Ime(Ime::Commit("word".into())))?;
    a.held_key_input(&K::Named(N::Escape), true, false)?;
    assert!(active(&a, Artwork));
    let b = a.book.as_mut().unwrap();
    assert!(b.copy_held(|_| Err("busy".into())).is_err());
    b.copy_held(|text| {
        assert_eq!(text, "word");
        Ok(())
    })?;
    b.select_art(Some(0));
    assert!(a.held_key_input(&K::Named(N::Enter), true, false).is_err());
    a.held_key_input(&K::Named(N::Escape), true, false)?;
    assert!(!active(&a, Artwork));
    assert_eq!(layout(&mut a)?, old);
    assert_eq!(history(a.book.as_ref().unwrap())?, [0, 0]);
    assert_eq!(parked(&a)?, draft);
    Ok(())
}

#[test]
fn live05_cancel_private_preview_preserves_adopted_parked_story() -> R<()> {
    use crate::editing::interruption::{Point, stop};
    let cap = capture()?;
    for control in CONTROLS {
        let mut a = issue(&cap)?;
        begin(&mut a, control)?;
        let draft = stage(&mut a)?;
        let b = a.book.as_mut().unwrap();
        stop(Point::AfterFirst, || b.publish(&a.editor));
        assert!(b.recovery_active());
        without_storage(|| check_held(&mut a, control))?;
        assert_eq!(parked(&a)?, draft);
        without_storage(|| retry(&mut a)).map_err(|e| format!("{control:?}: {e}"))?;
        assert_eq!(parked(&a)?, draft);
        assert!(!a.book.as_ref().unwrap().recovery_active());
    }
    Ok(())
}

#[test]
fn verify06_cancel_must_not_authorize_a_changed_publication() -> R<()> {
    use crate::editing::interruption::{Point, stop};
    let cap = capture()?;
    for control in CONTROLS {
        let mut a = issue(&cap)?;
        begin(&mut a, control)?;
        let draft = stage(&mut a)?;
        let b = a.book.as_mut().unwrap();
        stop(Point::AfterFirst, || b.publish(&a.editor));
        // Negative control for the verified cancellation in live05. Same
        // slot and rank, different page identity before the user cancels.
        let changed = uid();
        b.work.doc.pages[7].id = changed.clone();
        without_storage(|| check_held(&mut a, control))?;
        let accepted = a.book.as_ref().unwrap().work.live.clone();
        let result = without_storage(|| retry(&mut a));
        assert!(result.is_err(), "{control:?} granted a stale retry");
        let b = a.book.as_ref().unwrap();
        assert!(b.recovery_active() && b.work.live == accepted);
        assert_eq!(b.work.doc.pages[7].id, changed);
        assert_eq!(parked(&a)?, draft);
        assert_eq!(status(&a), "Edit pending");
    }
    Ok(())
}
