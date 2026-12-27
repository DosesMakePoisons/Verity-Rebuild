//! F08. Exercise the actual commands with scripted native dialog replies.
use super::*;

#[test]
fn a_failed_copy_cannot_close_or_switch_the_issue() -> R<()> {
    let cap = capture()?;
    let mut app = issue(&cap)?;
    let dir = std::env::temp_dir().join(uid());
    ok(fs::create_dir(&dir))?;
    let target = dir.join("spring.v11");
    let name = target.to_str().unwrap();
    ok(fs::write(&target, b"other edition"))?;
    type_in(&mut app, "unsaved")?;
    let text = bytes(&mut app)?;
    let b = app.book.as_mut().unwrap();
    b.publish(&app.editor)?;
    app.bar.report = "Already saved".into();
    dialogs::replies([("save", name)]);
    assert!(save_dialog(b, &app.editor, true, &mut app.bar).is_err());
    assert!(app.bar.report.is_empty() && b.disk.path.is_none() && b.changes.dirty);
    dialogs::replies([("save", "")]);
    assert!(!b.save(&app.editor, true)?);
    dialogs::replies([("close", "Yes"), ("save", name)]);
    assert!(b.close(&app.editor).is_err());
    dialogs::replies([("close", "Yes"), ("save", name)]);
    assert!(open_dialog(b, &mut app.editor, (&mut app.view, &app.docks)).is_err());
    dialogs::replies([("close", "Cancel")]);
    assert!(!b.close(&app.editor)?);
    assert!(b.disk.path.is_none() && b.changes.dirty && b.changes.history_dirty);
    assert!(bytes(&mut app)? == text);
    assert_eq!(ok(fs::read(&target))?, b"other edition");
    ok(fs::remove_file(target))?;
    ok(fs::remove_dir(dir))
}

#[test]
fn save_as_never_appends_even_if_the_chooser_returns_the_current_path() -> R<()> {
    let cap = capture()?;
    let mut app = issue(&cap)?;
    let dir = std::env::temp_dir().join(uid());
    ok(fs::create_dir(&dir))?;
    let path = dir.join("print.v11");
    let other = dir.join("digital.v11");
    let b = app.book.as_mut().unwrap();
    b.write(&app.editor, &path)?;
    let first = ok(fs::read(&path))?;
    type_in(&mut app, "correction")?;
    let b = app.book.as_mut().unwrap();
    dialogs::replies([("save", path.to_str().unwrap())]);
    assert!(b.save(&app.editor, true).is_err());
    assert!(b.changes.dirty && b.disk.path.as_ref() == Some(&path));
    dialogs::replies([("save", other.to_str().unwrap())]);
    save_dialog(b, &app.editor, true, &mut app.bar)?;
    assert!(
        app.bar.report.starts_with("Saved")
            && !b.changes.dirty
            && b.disk.path.as_ref() == Some(&other)
    );
    assert!(ok(fs::read(&path))? == first);
    drop(app);
    ok(fs::remove_file(path))?;
    ok(fs::remove_file(other))?;
    ok(fs::remove_dir(dir))
}
