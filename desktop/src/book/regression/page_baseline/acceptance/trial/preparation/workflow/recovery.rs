//! Compare resize recovery and artwork replay over the same linked publication.
use super::*;
use crate::editor::resize_fault::{Fault::Adopt, arm, hits};

fn blocked(a: &mut App, path: &Path) -> R<()> {
    let disk = ok(fs::read(path))?;
    arm(Some(Adopt));
    assert!(a.finish_layout(false).is_err() && hits() == 1);
    assert!(a.editor.cancel_pending());
    let state = a.editor.state21();
    dialogs::without_prompts(|| -> R<()> {
        for action in [
            Do::Save,
            Do::Open,
            Do::Page(Add),
            Do::Insert(insert::Kind::Table),
        ] {
            assert!(a.execute(action).is_err());
        }
        assert!(a.tool(Tool::Undo).is_err() && a.visit(1).is_err());
        assert!(!a.window_close());
        assert!(a.editor.cancel_pending());
        assert!(
            a.bar.message.contains("Retry Cancel")
                && a.bar.message.contains("Return to the original frame")
        );
        Ok(())
    })?;
    assert_eq!(a.editor.state21(), state);
    assert!(ok(fs::read(path))? == disk);
    arm(None);
    Ok(())
}
pub(in crate::book::regression::page_baseline::acceptance::trial) fn cancel(
    a: &mut App,
    i: usize,
    path: &Path,
    fault: bool,
) -> R<()> {
    let b = a.book.as_mut().unwrap();
    b.focus(&mut a.editor, 0, i)?;
    a.set_mode(Mode::Text);
    let b = a.book.as_mut().unwrap();
    b.prepare_flow(&mut a.editor)?;
    a.editor.range21(true)?;
    let state = a.editor.state21();
    let before = Before::read(b, &a.editor)?;
    let binding = a.editor.binding();
    a.editor.drag21()?;
    a.editor.move21(-32)?;
    assert_eq!(a.editor.binding().1.len(), 3);
    if fault {
        blocked(a, path)?;
    }
    a.finish_layout(false)?;
    assert_eq!(state, a.editor.state21());
    assert_eq!(binding, a.editor.binding());
    let b = a.book.as_ref().unwrap();
    assert!(!b.recovery_active() && a.editor.active_frame().is_none());
    assert!(before.parts == parts(b, &a.editor)?);
    assert_eq!(history(b)?, before.history);
    assert_eq!(b.work.live.document, before.doc);
    assert_eq!(orders(b), before.orders);
    assert!(b.work.doc.pages == before.pages && b.work.doc.assets == before.assets);
    Ok(())
}
pub(super) fn replay(
    a: &mut App,
    path: &Path,
    (stories, fault): ((usize, usize), bool),
    prior: &Before,
) -> R<()> {
    save(a, path)?;
    reopen(a, path)?;
    a.enter_select();
    shortcut(a, "z")?;
    let b = a.book.as_ref().unwrap();
    assert_eq!(b.work.paging.order, [0, 1, 9, 8, 2, 3, 4, 5, 6, 7]);
    assert_eq!(history(b)?, [2, 1]);
    shortcut(a, "z")?;
    let b = a.book.as_ref().unwrap();
    assert_eq!(b.work.paging.order, [0, 1, 8, 2, 3, 4, 5, 6, 7]);
    assert_eq!(history(b)?, [1, 2]);
    assert_eq!(
        b.work.doc.stories[stories.0].paragraphs[0].text,
        "Hello Hello Hello"
    );
    assert_eq!(b.work.doc.stories[stories.0].frames.last().unwrap().page, 8);
    shortcut(a, "y")?;
    save(a, path)?;
    reopen(a, path)?;
    assert_eq!(history(a.book.as_ref().unwrap())?, [2, 1]);
    cancel(a, stories.1, path, false)?;
    a.enter_select();
    shortcut(a, "y")?;
    assert_eq!(a.book.as_ref().unwrap().selected_id(), prior.focus.3);
    if fault {
        interrupt_save(a, path)?;
    }
    save(a, path)?;
    reopen(a, path)?;
    let b = a.book.as_ref().unwrap();
    assert_eq!(b.work.live.document, prior.doc);
    assert_eq!(b.work.live.slots, prior.slots);
    assert_eq!(history(b)?, prior.history);
    assert_eq!(orders(b), prior.orders);
    assert!(b.work.doc.pages == prior.pages && b.work.doc.assets == prior.assets);
    assert!(ok(serde_json::to_vec(&b.work.doc.stories))? == prior.stories);
    Ok(())
}

fn interrupt_save(a: &mut App, path: &Path) -> R<()> {
    let b = a.book.as_mut().unwrap();
    let before = Before::read(b, &a.editor)?;
    let base = ok(fs::read(path))?;
    // Lock the journal with a separate handle for this attempt.
    let handle = ok(fs::File::open(path))?;
    ok(handle.try_lock())?;
    let result = b.save(&a.editor, false);
    drop(handle);
    println!("Joint locked Save after Redo {result:?}");
    assert!(result.unwrap_err().contains("Checking the original"));
    before.check(b, &a.editor)?;
    assert!(ok(fs::read(path))? == base);
    Ok(())
}
