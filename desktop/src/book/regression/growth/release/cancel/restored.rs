//! Compare the next real edit with a separately reopened, untouched publication.
use super::*;
use crate::book::regression::journal_retry::Trial;
use verity_window::Key;

fn after(reverse: bool, fault: Option<Fault>) -> R<()> {
    let cap = capture()?;
    let file = Trial::new()?;
    let (mut live, mut editor) = grown(&cap)?;
    let b = &mut live;
    let e = &mut editor;
    b.focus(e, 0, b.active)?;
    saved(b, e, &file.path())?;
    let (mut control, mut cold) = Book::load(&cap, Some(file.path()))?;
    control.focus(&mut cold, 0, b.active)?;
    for (book, editor) in [(&mut *b, &mut *e), (&mut control, &mut cold)] {
        book.prepare_flow(editor)?;
        editor.range21(reverse)?;
    }
    let page = b.page;
    let selection = e.state21();
    assert_ne!(selection.0.0.page, selection.0.1.page);
    e.drag21()?;
    e.move21(60)?;
    if fault.is_some() {
        arm(fault);
        assert!(e.finish_resize(false).is_err());
        assert!(e.finish_resize(false).is_err());
        arm(None);
    }
    e.finish_resize(false)?;
    assert_eq!(b.page, page);
    assert_eq!(selection, e.state21());
    assert!(!b.changes.dirty && !b.changes.history_dirty);
    e.compare_layout(&cold)?;
    let arrow = if reverse { Key::Down } else { Key::Up };
    e.key(arrow, false)?;
    cold.key(arrow, false)?;
    e.compare_layout(&cold)?;
    assert_eq!(e.state21().0, cold.state21().0);
    for (book, editor) in [(&mut *b, &mut *e), (&mut control, &mut cold)] {
        book.follow(editor)?;
        book.prepare_flow(editor)?;
        editor.edit(Command::Text(" New line"))?;
        book.publish(editor)?;
    }
    e.compare_layout(&cold)?;
    assert_eq!(e.draft_words()?, cold.draft_words()?);
    assert_eq!(e.binding(), cold.binding());
    assert_eq!(b.work.live.document, control.work.live.document);
    Ok(())
}

#[test]
fn resize21_vertical_and_next_text() -> R<()> {
    for reverse in [false, true] {
        for f in [None, Some(Rebuild), Some(Adopt)] {
            after(reverse, f)?;
        }
    }
    Ok(())
}

#[test]
fn resize21_untouched_finish_and_previous_undo() -> R<()> {
    let cap = capture()?;
    let (mut b, mut e) = grown(&cap)?;
    b.prepare_flow(&mut e)?;
    let words = e.draft_words()?;
    let history = e.entire_history(&b.work.doc.stories[b.active])?;
    e.drag21()?;
    arm(Some(Rebuild));
    e.finish_resize(true)?;
    assert_eq!(hits(), 0);
    arm(None);
    assert!(history == e.entire_history(&b.work.doc.stories[b.active])?);
    e.drag21()?;
    e.move21(60)?;
    arm(Some(Adopt));
    assert!(e.finish_resize(false).is_err());
    e.return_to_frame()?;
    arm(None);
    b.story_history(&mut e, false)?;
    assert_ne!(words, e.draft_words()?);
    assert_eq!(e.draft_words()?, "Hello Hello");
    Ok(())
}
