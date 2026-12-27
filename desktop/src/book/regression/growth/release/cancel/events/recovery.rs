//! An unrepairable preview must never trap a publisher's unsaved text.
use super::*;
use crate::book::regression::journal_retry::Trial;
use workspace::Do;
fn blocked(a: &mut App, path: &Path) -> R<()> {
    let e = &a.editor;
    let b = a.book.as_ref().unwrap();
    let doc = b.work.live.document.clone();
    let proposal = e.flow.as_ref().unwrap().proposal_id().unwrap();
    let state = e.state21();
    let slots = e.slots.clone();
    let draft = e.draft_words()?;
    let rev = e.revision;
    let disk = ok(fs::read(path))?;
    let size = a.view.size;
    let mut pixels = vec![0; (size.0 * (size.1 + bar::MAGAZINE_HEIGHT + bar::FOOT)) as usize];
    b.workspace(
        (&a.editor, &a.bar, &a.docks),
        (a.view, &mut pixels),
        (true, true, None),
    )?;
    a.input(button(true, false))?;
    a.input(button(true, true))?;
    a.input(motion(110))?;
    a.input(Event::ModifiersChanged(Default::default()))?;
    a.input(Event::Ime(winit::event::Ime::Commit("x".into())))?;
    key(a, N::Enter)?;
    let _ = type_in(a, "x");
    assert!(a.editor.edit(Command::Text("x")).is_err());
    assert!(a.editor.history(false).is_err());
    assert!(a.editor.history(true).is_err());
    assert!(a.editor.drag21().is_err());
    assert!(a.tool(Tool::Undo).is_err());
    assert!(a.tool(Tool::Redo).is_err());
    assert!(a.visit(3).is_err());
    assert!(a.execute(Do::Open).is_err());
    assert!(a.execute(Do::Page(pages::Action::Add)).is_err());
    assert!(a.execute(Do::Insert(insert::Kind::Table)).is_err());
    let b = a.book.as_mut().unwrap();
    assert!(b.go(&mut a.editor, 3).is_err());
    assert!(b.focus(&mut a.editor, 0, b.active).is_err());
    assert!(b.prepare_event(&mut a.editor).is_err());
    assert!(b.prepare_flow(&mut a.editor).is_err());
    assert!(b.publish(&a.editor).is_err());
    assert!(b.write(&a.editor, path).is_err());
    assert!(b.export_pages(&a.editor, path).is_err());
    assert!(b.close(&a.editor).is_err());
    assert_eq!(doc, b.work.live.document);
    assert!(std::sync::Arc::ptr_eq(
        &proposal,
        &a.editor.flow.as_ref().unwrap().proposal_id().unwrap()
    ));
    assert_eq!(state, a.editor.state21());
    assert_eq!(slots, a.editor.slots);
    assert_eq!(draft, a.editor.draft_words()?);
    assert_eq!(rev, a.editor.revision);
    assert!(disk == ok(fs::read(path))?);
    assert!(!a.window_close());
    assert!(
        a.bar.message.contains("Retry Cancel")
            && a.bar.message.contains("Return to the original frame")
    );
    Ok(())
}
fn fallback(f: Fault) -> R<()> {
    let cap = capture()?;
    let file = Trial::new()?;
    let path = file.path();
    let mut a = issue(&cap)?;
    let b = a.book.as_mut().unwrap();
    add_story(b, &mut a.editor)?;
    saved(b, &a.editor, &path)?;
    grow(b, &mut a.editor)?;
    b.prepare_flow(&mut a.editor)?;
    let e = &mut a.editor;
    e.range21(true)?;
    let state = e.state21();
    let binding = e.binding();
    let words = e.draft_words()?;
    let prior = e.entire_history(&b.work.doc.stories[b.active])?;
    let native = b.work.live.document.clone();
    assert!(b.changes.dirty);
    e.drag21()?;
    e.move21(60)?;
    arm(Some(f));
    assert!(a.finish_layout(false).is_err());
    assert!(a.finish_layout(false).is_err());
    assert_eq!(hits(), 2);
    dialogs::without_prompts(|| blocked(&mut a, &path))?;
    key(&mut a, N::F6)?;
    assert_eq!(hits(), 2);
    arm(None);
    let b = a.book.as_mut().unwrap();
    assert!(a.editor.active_frame().is_none());
    assert_eq!(state, a.editor.state21());
    assert_eq!(binding, a.editor.binding());
    assert_eq!(native, b.work.live.document);
    assert!(prior == a.editor.entire_history(&b.work.doc.stories[b.active])?);
    assert!(b.changes.dirty);
    dialogs::replies([("close", "Cancel")]);
    assert!(!b.close(&a.editor)?);
    let i = b.active;
    saved(b, &a.editor, &path)?;
    let (mut fresh, mut editor) = Book::load(&cap, Some(path))?;
    fresh.focus(&mut editor, 8, i)?;
    assert_eq!(words, editor.draft_words()?);
    assert_eq!(native, fresh.work.live.document);
    fresh.story_history(&mut editor, false)?;
    assert_eq!(editor.draft_words()?, "Hello Hello");
    Ok(())
}
#[test]
fn resize21_persistent_failure() -> R<()> {
    for f in [Rebuild, Adopt] {
        fallback(f)?;
    }
    Ok(())
}
