//! A committed frame and the older paragraph must survive as distinct edits.
use super::*;
use crate::book::regression::journal_retry::Trial;
fn edit_first(a: &mut App) -> R<()> {
    let b = a.book.as_mut().unwrap();
    a.editor.place_test_caret(0, 0)?;
    a.editor.edit(Command::Text("a"))?;
    b.publish(&a.editor)?;
    b.prepare_flow(&mut a.editor)?;
    a.editor.place_test_caret(0, 0)?;
    Ok(())
}
fn interrupted(f: Fault) -> R<()> {
    let cap = capture()?;
    let mut a = narrow(&cap)?;
    edit_first(&mut a)?;
    let old = a.editor.state21().3;
    begin(&mut a)?;
    let expected = a.editor.binding();
    arm(Some(f));
    let result = exit(&mut a, Release);
    println!(
        "{f:?} {result:?} {:?} frames={} hits={}",
        a.editor.state21().3,
        a.book.as_ref().unwrap().work.doc.pages.len(),
        hits()
    );
    assert!(result.is_err());
    assert_eq!(a.editor.state21().3, [old[0] + 1, 0]);
    assert!(a.editor.active_frame().is_none());
    assert_eq!(
        a.book.as_ref().unwrap().work.doc.pages.len(),
        if f == BeforeGrowth { 8 } else { 9 }
    );
    let x = workspace::button_x(&a, "Retry Sync  F5")?;
    assert!(studio_press(&mut a, x, 12).is_err());
    a.input(button(true, false))?;
    println!("retry {f:?} hits={} {:?}", hits(), a.bar.message);
    assert_eq!(hits(), 2);
    arm(None);
    studio_press(&mut a, x, 12)?;
    assert!(a.book.as_ref().unwrap().pending_resize().is_none());
    assert_eq!(a.editor.binding(), expected);
    let b = a.book.as_mut().unwrap();
    assert_eq!(b.work.doc.pages.len(), 9);
    b.story_history(&mut a.editor, false)?;
    assert_eq!(a.editor.state21().3, [old[0], 1]);
    Ok(())
}
#[test]
fn resize22_before() -> R<()> {
    interrupted(BeforeGrowth)
}
#[test]
fn resize22_after() -> R<()> {
    interrupted(AfterGrowth)
}
#[test]
fn resize22_stale() -> R<()> {
    let cap = capture()?;
    let mut a = narrow(&cap)?;
    begin(&mut a)?;
    let b = a.book.as_mut().unwrap();
    let i = b.active;
    b.work.doc.stories[i].frames[0].rect[0] += 1;
    let newer = b.work.doc.stories[i].clone();
    let result = exit(&mut a, Release);
    println!("changed frame release {result:?}");
    assert!(result.is_err());
    assert!(a.book.as_ref().unwrap().work.doc.stories[i].frames[0].rect == newer.frames[0].rect);
    assert_eq!(a.editor.state21().3, [0, 0]);
    Ok(())
}
#[test]
fn resize22_follow() -> R<()> {
    let cap = capture()?;
    for retry in [false, true] {
        let mut a = narrow(&cap)?;
        begin(&mut a)?;
        if retry {
            arm(Some(BeforeGrowth));
            assert!(exit(&mut a, Release).is_err());
        }
        arm(Some(Display));
        if retry {
            key(&mut a, N::F5)?;
        } else {
            exit(&mut a, Release)?;
        }
        assert_eq!(hits(), 1);
        assert!(
            a.bar.message.contains("Resize applied"),
            "{}",
            a.bar.message
        );
        let live = a.book.as_ref().unwrap().work.live.clone();
        assert!(!a.book.as_ref().unwrap().recovery_active());
        assert_eq!(a.editor.state21().3, [1, 0]);
        if !retry {
            arm(None);
        }
        assert!(!a.exit_after_paint(Ok(())));
        assert!(a.book.as_ref().unwrap().work.live == live);
        assert_eq!(a.editor.state21().3, [1, 0]);
        if retry {
            assert_eq!(hits(), 2);
            assert!(a.bar.message.contains("Check the displayed page"));
            assert!(!a.exit_after_paint(Ok(())));
            assert_eq!(hits(), 2);
            arm(None);
        } else {
            assert!(a.bar.message.is_empty());
        }
    }
    Ok(())
}
#[test]
fn resize22_unverified() -> R<()> {
    use crate::editing::interruption::{Point, stop};
    let cap = capture()?;
    let mut a = narrow(&cap)?;
    let file = Trial::new()?;
    let path = file.path();
    saved(a.book.as_mut().unwrap(), &a.editor, &path)?;
    let disk = ok(fs::read(&path))?;
    edit_first(&mut a)?;
    begin(&mut a)?;
    stop(Point::ConfirmBatch, || exit(&mut a, Release));
    let b = a.book.as_ref().unwrap();
    assert!(b.pending_resize().is_some() && !b.retry_available());
    assert!(b.pending_message().unwrap().contains("Cannot verify"));
    let live = b.work.live.clone();
    assert!(key(&mut a, N::F5).is_err());
    dialogs::without_prompts(|| {
        assert!(!a.window_close());
        assert!(!a.window_close());
        assert!(a.execute(Do::Open).is_err());
        assert!(a.execute(Do::Save).is_err());
    });
    assert_eq!(a.editor.state21().3, [2, 0]);
    assert!(a.book.as_ref().unwrap().work.live == live);
    assert!(workspace::button_x(&a, "Retry Sync  F5").is_err());
    studio_press(&mut a, 225, 12)?;
    assert!(!a.exit_after_paint(Err("Display".into())));
    assert!(!a.exit_after_paint(Ok(())));
    assert!(a.book.as_ref().unwrap().work.live == live);
    assert!(ok(fs::read(&path))? == disk);
    println!("BLOCKED after first sync, unverified result preserved");
    Ok(())
}
mod other;
mod replay;
mod rescue;
#[cfg(feature = "journal-tests")]
mod writing;
use workspace::Do;
fn refuse(a: &mut App, path: &Path) -> R<()> {
    let b = a.book.as_ref().unwrap();
    let live = b.work.live.clone();
    let history = a.editor.entire_history(&b.work.doc.stories[b.active])?;
    let version = a.editor.state21();
    let stage = a.editor.flow.as_ref().unwrap().proposal_id().unwrap();
    let disk = ok(fs::read(path))?;
    let size = a.view.size;
    let mut pixels = vec![0; (size.0 * (size.1 + bar::MAGAZINE_HEIGHT + bar::FOOT)) as usize];
    b.workspace(
        (&a.editor, &a.bar, &a.docks),
        (a.view, &mut pixels),
        (true, true, None),
    )?;
    assert!(b.changes.dirty && b.changes.history_dirty);
    assert!(b.pending_message().unwrap().contains("Retry Sync"));
    assert!(!a.exit_after_paint(Err("Interrupted".into())));
    assert!(!a.exit_after_paint(Ok(())));
    assert!(a.error.is_none());
    a.input(Event::Focused(false))?;
    a.input(Event::Focused(true))?;
    a.input(button(true, false))?;
    a.input(motion(120))?;
    a.input(Event::Ime(winit::event::Ime::Commit("x".into())))?;
    let _ = type_in(a, "x");
    let _ = key(a, N::Escape);
    let _ = key(a, N::F6);
    assert!(a.finish_layout(false).is_err());
    for action in [
        Do::Save,
        Do::SaveAs,
        Do::Open,
        Do::Export,
        Do::UndoPending,
        Do::Page(pages::Action::Add),
        Do::Insert(insert::Kind::Table),
    ] {
        assert!(a.execute(action).is_err());
    }
    assert!(a.visit(1).is_err());
    assert!(a.tool(Tool::Undo).is_err());
    assert!(a.tool(Tool::Redo).is_err());
    for _ in 0..2 {
        assert!(!a.window_close());
        assert!(a.bar.message.contains("Retry Sync"));
    }
    let b = a.book.as_mut().unwrap();
    let e = &mut a.editor;
    assert!(e.edit(Command::Text("x")).is_err());
    assert!(e.history(false).is_err());
    assert!(e.history(true).is_err());
    assert!(e.drag21().is_err());
    assert!(b.prepare_event(e).is_err());
    assert!(b.prepare_flow(e).is_err());
    assert!(b.write(e, path).is_err());
    assert!(b.export_pages(e, path).is_err());
    assert!(b.close(e).is_err());
    assert!(b.work.live == live && e.entire_history(&b.work.doc.stories[b.active])? == history);
    assert_eq!(version, e.state21());
    assert!(std::sync::Arc::ptr_eq(
        &stage,
        &e.flow.as_ref().unwrap().proposal_id().unwrap()
    ));
    assert!(disk == ok(fs::read(path))?);
    Ok(())
}
fn held(f: Fault, permanent: bool) -> R<()> {
    let cap = capture()?;
    let mut a = narrow(&cap)?;
    let file = Trial::new()?;
    let path = file.path();
    let b = a.book.as_mut().unwrap();
    let i = b.active;
    saved(b, &a.editor, &path)?;
    edit_first(&mut a)?;
    let words = a.editor.draft_words()?;
    let old = a.editor.binding();
    begin(&mut a)?;
    let new = a.editor.binding();
    arm(Some(f));
    assert!(exit(&mut a, Release).is_err());
    for n in 1..=2 {
        dialogs::without_prompts(|| refuse(&mut a, &path))?;
        assert_eq!(hits(), n);
        assert!(key(&mut a, N::F5).is_err());
    }
    assert_eq!(hits(), 3);
    if permanent {
        dialogs::without_prompts(|| refuse(&mut a, &path))?;
        println!("BLOCKED {f:?} no safe exit after three attempts");
        return Ok(());
    }
    arm(None);
    a.input(motion(88))?;
    key(&mut a, N::F5)?;
    a.input(button(true, true))?;
    assert_eq!(
        a.editor.active_frame(),
        Some(0),
        "First click after F5 must reach the resize handle"
    );
    a.finish_layout(false)?;
    let b = a.book.as_mut().unwrap();
    assert_eq!(b.work.doc.pages.len(), 9);
    saved(b, &a.editor, &path)?;
    drop(a);
    let (mut b, mut e) = Book::load(&cap, Some(path))?;
    b.focus(&mut e, 0, i)?;
    assert_eq!(e.binding(), new);
    assert_eq!(e.state21().3, [2, 0]);
    b.story_history(&mut e, false)?;
    assert_eq!(e.binding(), old);
    assert_eq!(words, e.draft_words()?);
    b.story_history(&mut e, false)?;
    assert_eq!(e.draft_words()?, "Hello Hello Hello");
    Ok(())
}
#[test]
fn resize22_refusals() -> R<()> {
    for f in [BeforeGrowth, AfterGrowth] {
        held(f, false)?;
    }
    Ok(())
}
#[test]
fn resize22_permanent_containment() -> R<()> {
    for f in [BeforeGrowth, AfterGrowth] {
        held(f, true)?;
    }
    Ok(())
}
#[test]
fn resize22_stale_pending() -> R<()> {
    let cap = capture()?;
    for f in [BeforeGrowth, AfterGrowth] {
        let mut a = narrow(&cap)?;
        begin(&mut a)?;
        arm(Some(f));
        assert!(exit(&mut a, Release).is_err());
        arm(None);
        a.editor.revision += 1;
        let b = a.book.as_ref().unwrap();
        let live = b.work.live.clone();
        let state = a.editor.state21();
        assert!(key(&mut a, N::F5).is_err());
        let b = a.book.as_ref().unwrap();
        assert!(b.work.live == live && b.recovery_active());
        assert_eq!(state, a.editor.state21());
        println!("BLOCKED {f:?} conflicting editor refused");
    }
    Ok(())
}
#[test]
fn resize22_paint() -> R<()> {
    let cap = capture()?;
    for accept in [true, false] {
        let mut a = narrow(&cap)?;
        edit_first(&mut a)?;
        begin(&mut a)?;
        a.finish_layout(accept)?;
        let state = a.editor.state21();
        let live = a.book.as_ref().unwrap().work.live.clone();
        assert!(!a.exit_after_paint(Err("Display interrupted".into())));
        assert!(!a.exit_after_paint(Ok(())));
        assert!(a.error.is_none());
        assert!(a.editor.active_frame().is_none());
        assert_eq!(a.editor.state21(), state);
        assert!(a.book.as_ref().unwrap().work.live == live);
    }
    Ok(())
}
#[test]
fn resize22_joint_table() -> R<()> {
    let cap = capture()?;
    let mut a = narrow(&cap)?;
    let b = a.book.as_mut().unwrap();
    let before = b.work.doc.pages.clone();
    let i = b.active;
    b.install(&a.editor, insert::Model::new("Table"), uid())?;
    let with = b.work.doc.pages.clone();
    assert!(before != with);
    b.focus(&mut a.editor, 0, i)?;
    b.prepare_flow(&mut a.editor)?;
    a.editor.drag21()?;
    a.editor.move21(-32)?;
    assert_eq!(a.editor.binding().1.len(), 3);
    arm(Some(Adopt));
    assert!(a.finish_layout(false).is_err());
    dialogs::without_prompts(|| -> R<()> {
        for action in [
            Do::Save,
            Do::Open,
            Do::Page(pages::Action::Add),
            Do::Insert(insert::Kind::Table),
        ] {
            assert!(a.execute(action).is_err());
        }
        assert!(a.tool(Tool::Undo).is_err() && a.visit(1).is_err());
        assert!(!a.window_close());
        Ok(())
    })?;
    arm(None);
    key(&mut a, N::Escape)?;
    assert!(a.book.as_ref().unwrap().work.doc.pages == with);
    a.enter_select();
    shortcut(&mut a, "z")?;
    assert!(a.book.as_ref().unwrap().work.doc.pages == before);
    Ok(())
}
