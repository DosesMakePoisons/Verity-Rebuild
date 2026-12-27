//! CL15 controls. Every candidate is on disk before a recovered copy opens.
use super::*;

// A saved issue, an accepted letter, a private drag and a frame moved underneath it.
fn conflict<'a>(cap: &'a Capture, path: &Path) -> R<App<'a>> {
    let mut a = narrow(cap)?;
    saved(a.book.as_mut().unwrap(), &a.editor, path)?;
    edit_first(&mut a)?;
    begin(&mut a)?;
    let b = a.book.as_mut().unwrap();
    let i = b.active;
    b.work.doc.stories[i].frames[0].rect[0] += 1;
    assert!(exit(&mut a, Release).is_err());
    let b = a.book.as_ref().unwrap();
    assert!(a.editor.frame_conflict() || b.pending_resize().is_some());
    Ok(a)
}

// Each copy opens alone. Before has two frames, Resized three, Current the moved frame.
fn copies(cap: &Capture, issue: &Path, current: bool) -> R<()> {
    for (name, frames) in [("Before.v11", 2), ("Resized.v11", 3)] {
        let (_, e) = Book::load(cap, Some(issue.with_file_name(name)))?;
        assert_eq!(e.binding().1.len(), frames, "{name}");
        assert_eq!(e.draft_words()?, "aHello Hello Hello", "{name}");
    }
    if current {
        let (b, e) = Book::load(cap, Some(issue.with_file_name("Current.v11")))?;
        assert_eq!(b.work.doc.stories[b.active].frames[0].rect[0], 41);
        assert_eq!(e.draft_words()?, "aHello Hello Hello");
    }
    Ok(())
}

#[test]
fn cl15_rescue_occupied_last_copy_adopts_nothing_until_retry() -> R<()> {
    let cap = capture()?;
    let home = Trial::new()?;
    let path = home.path();
    let mut a = conflict(&cap, &path)?;
    let disk = ok(fs::read(&path))?;
    let b = a.book.as_ref().unwrap();
    let (live, file) = (b.work.live.clone(), b.disk.path.clone());
    let (state, shown) = (a.editor.state21(), a.editor.binding());
    let full = Trial::new()?;
    let taken = full.path().with_file_name("Current.v11");
    ok(fs::write(&taken, b"Occupied"))?;
    let refusal = rescue(&mut a, &full.path(), "Before").unwrap_err();
    let said = format!("{refusal} {}", a.bar.message);
    assert!(
        said.contains("Recovery paused") && said.contains("taken"),
        "{said}"
    );
    assert_eq!(ok(fs::read(&taken))?, b"Occupied");
    let b = a.book.as_ref().unwrap();
    assert!(
        b.work.live == live && b.disk.path == file,
        "Before opened too early"
    );
    assert_eq!(a.editor.state21(), state);
    assert_eq!(a.editor.binding(), shown);
    assert_eq!(a.editor.draft_words()?, "aHello Hello Hello");
    assert!(a.editor.frame_conflict() || b.pending_resize().is_some());
    copies(&cap, &full.path(), false)?;
    assert!(disk == ok(fs::read(&path))?);
    let fresh = Trial::new()?;
    rescue(&mut a, &fresh.path(), "Before")?;
    let b = a.book.as_ref().unwrap();
    assert!(b.disk.path != file && !b.recovery_active());
    assert!(a.bar.message.contains("Before.v11"), "{}", a.bar.message);
    assert!(a.bar.message.contains("Original unchanged"));
    assert!(!a.editor.cancel_pending() && a.editor.active_frame().is_none());
    assert_eq!(a.editor.binding().1.len(), 2);
    assert_eq!(a.editor.draft_words()?, "aHello Hello Hello");
    assert!(a.window_close());
    drop(a);
    copies(&cap, &fresh.path(), true)?;
    assert_eq!(ok(fs::read(&taken))?, b"Occupied");
    assert!(disk == ok(fs::read(&path))?);
    Ok(())
}

#[test]
fn cl15_rescue_cancelled_folder_and_unknown_choice_keep_recovery() -> R<()> {
    let cap = capture()?;
    let home = Trial::new()?;
    let path = home.path();
    let mut a = conflict(&cap, &path)?;
    let disk = ok(fs::read(&path))?;
    let b = a.book.as_ref().unwrap();
    let (live, file) = (b.work.live.clone(), b.disk.path.clone());
    let (state, shown) = (a.editor.state21(), a.editor.binding());
    dialogs::replies([("compare", "Before"), ("recovery-folder", "")]);
    key(&mut a, N::F7)?;
    dialogs::replies([("compare", "Latest")]);
    let refusal = key(&mut a, N::F7).unwrap_err();
    let said = format!("{refusal} {}", a.bar.message);
    assert!(said.contains("Unknown recovery choice"), "{said}");
    for name in ["Before.v11", "Resized.v11", "Current.v11"] {
        assert!(!ok(path.with_file_name(name).try_exists())?, "{name}");
    }
    let b = a.book.as_ref().unwrap();
    assert!(b.work.live == live && b.disk.path == file);
    assert_eq!(a.editor.state21(), state);
    assert_eq!(a.editor.binding(), shown);
    assert!(a.editor.frame_conflict() || b.pending_resize().is_some());
    assert!(disk == ok(fs::read(&path))?);
    let dir = Trial::new()?;
    rescue(&mut a, &dir.path(), "Resized")?;
    assert!(a.bar.message.contains("Resized.v11"), "{}", a.bar.message);
    assert_eq!(a.editor.binding().1.len(), 3);
    assert!(!a.editor.cancel_pending());
    drop(a);
    copies(&cap, &dir.path(), true)?;
    assert!(disk == ok(fs::read(&path))?);
    Ok(())
}
