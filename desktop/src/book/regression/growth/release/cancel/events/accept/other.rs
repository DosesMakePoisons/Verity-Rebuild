//! Cross-check unrelated tools and interrupted publication boundaries.
use super::*;
#[test]
fn resize22_composition() -> R<()> {
    let cap = capture()?;
    for mode in modes() {
        let mut a = narrow(&cap)?;
        let file = Trial::new()?;
        let path = file.path();
        let b = a.book.as_mut().unwrap();
        let e = &mut a.editor;
        let i = b.active;
        e.select_all()?;
        e.format(Format::Compose(mode))?;
        b.publish(e)?;
        saved(b, e, &path)?;
        b.prepare_flow(e)?;
        e.range21(true)?;
        let state = e.state21();
        e.drag21()?;
        e.move21(-32)?;
        assert_eq!(e.binding().1.len(), 3);
        arm(Some(Adopt));
        assert!(e.finish_resize(false).is_err());
        arm(None);
        e.finish_resize(false)?;
        assert_eq!(state, e.state21());
        let (mut control, mut cold) = Book::load(&cap, Some(path))?;
        control.focus(&mut cold, 0, i)?;
        cold.range21(true)?;
        e.compare_layout(&cold)?;
        for (b, e) in [(b, e), (&mut control, &mut cold)] {
            b.prepare_flow(e)?;
            e.drag21()?;
            e.move21(-32)?;
            e.finish_resize(true)?;
            b.publish(e)?;
            assert_eq!(e.state21().3, [state.3[0] + 1, 0]);
            assert_eq!(b.work.doc.pages.len(), 9);
        }
        a.editor.compare_layout(&cold)?;
        assert_eq!(a.editor.binding(), cold.binding());
    }
    Ok(())
}
#[test]
fn resize22_prior() -> R<()> {
    let cap = capture()?;
    let mut a = narrow(&cap)?;
    a.editor.edit(Command::Text("a"))?;
    arm(Some(BeforeGrowth));
    a.pointer = Some((384, 140));
    assert!(a.input(button(true, true)).is_err());
    assert!(a.editor.active_frame().is_none());
    assert!(a.book.as_ref().unwrap().recovery_active());
    arm(None);
    key(&mut a, N::F5)?;
    assert_eq!(a.editor.draft_words()?, "aHello Hello Hello");
    a.editor.place_test_caret(0, 0)?;
    a.book.as_ref().unwrap().prepare_flow(&mut a.editor)?;
    a.editor.edit(Command::Text("b"))?;
    let words = a.editor.draft_words()?;
    a.input(button(true, true))?;
    assert!(a.editor.active_frame().is_some());
    a.input(motion(88))?;
    exit(&mut a, Release)?;
    assert_eq!(words, a.editor.draft_words()?);
    let b = a.book.as_mut().unwrap();
    b.story_history(&mut a.editor, false)?;
    assert_eq!(words, a.editor.draft_words()?);
    Ok(())
}
#[test]
fn resize22_protected_and_draw() -> R<()> {
    let cap = capture()?;
    for protect in [false, true] {
        let mut a = issue(&cap)?;
        let b = a.book.as_mut().unwrap();
        let e = &mut a.editor;
        add_story(b, e)?;
        grow(b, e)?;
        update_policy(b, |p| p.contraction = verity_document::Contraction::Remove)?;
        add_photo(b)?;
        if protect {
            let key = transform::key(&b.work.doc.stories[b.active].frames[2].id, true);
            b.work.doc.pages[8].angles.insert(key, 300);
        }
        b.publish(e)?;
        let pages = b.work.doc.pages.clone();
        b.prepare_flow(e)?;
        e.range21(false)?;
        e.drag21()?;
        e.move21(60)?;
        a.finish_layout(false)?;
        assert!(!a.exit_after_paint(Err("Display".into())));
        assert!(!a.exit_after_paint(Ok(())));
        assert_eq!(a.editor.state21().3, [1, 0]);
        assert!(a.book.as_ref().unwrap().work.doc.pages == pages);
        a.editor.drag21()?;
        a.editor.move21(60)?;
        a.finish_layout(true)?;
        assert_eq!(a.editor.binding().1.len(), if protect { 3 } else { 2 });
        assert!(a.book.as_ref().unwrap().work.doc.pages == pages);
    }
    Ok(())
}
#[test]
fn resize22_title() -> R<()> {
    let cap = capture()?;
    for commit in [false, true] {
        let mut a = issue(&cap)?;
        let b = a.book.as_mut().unwrap();
        let t = overflow::frame(0, [40, 60, 240, 60], "City news", 14);
        let ed = b.work.live.editor(b.cap, &t)?;
        b.work.doc.stories.push(t);
        b.editors.push(Some(ed));
        let e = &mut a.editor;
        b.focus(e, 0, b.editors.len() - 1)?;
        b.publish(e)?;
        b.prepare_flow(e)?;
        let before = b.work.live.document.clone();
        e.drag21()?;
        assert!(e.can_scale() && e.flow.is_none());
        e.proxy = Some(Box::new(b.proxy(e)?));
        e.move21(22)?;
        arm(Some(Adopt));
        e.finish_resize(commit)?;
        assert!(e.proxy.is_none() && hits() == 0);
        arm(None);
        b.publish(e)?;
        assert_eq!(e.state21().3, [usize::from(commit), 0]);
        if commit {
            b.story_history(e, false)?;
            b.publish(e)?;
        }
        assert_eq!(e.draft_words()?, "City news");
        if !commit {
            assert_eq!(before, b.work.live.document);
        }
    }
    Ok(())
}
#[test]
fn resize22_newer() -> R<()> {
    let cap = capture()?;
    for commit in [false, true] {
        for change in 0..3 {
            let mut a = narrow(&cap)?;
            begin(&mut a)?;
            let b = a.book.as_mut().unwrap();
            match change {
                0 => change_owner(b)?,
                1 => b.work.live.slots.swap(0, 1),
                _ => b.work.doc.stories[b.active].frames[0].rect[0] += 1,
            }
            let newer = b.work.live.clone();
            let trial = a.editor.state21();
            let result = a.finish_layout(commit);
            assert!(result.is_err(), "stale {commit} {change} accepted");
            let _ = key(&mut a, N::F5);
            let _ = key(&mut a, N::F6);
            let b = a.book.as_ref().unwrap();
            assert!(b.work.live == newer);
            assert!(b.recovery_active() || a.editor.cancel_pending());
            assert_eq!(a.editor.state21().3[0], trial.3[0]);
            assert!(!a.window_close());
        }
    }
    Ok(())
}
