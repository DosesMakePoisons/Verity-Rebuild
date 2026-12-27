//! Repair 1A, ordinary text before the first native sync.
use super::*;

// Count entries before Record can open a writer, reconcile/finish a
// backup or install a new file. Equal bytes alone could hide a rewrite.
thread_local! {
    static STORAGE_ENTRIES: Cell<usize> = const {Cell::new(0)};
}
#[cfg(feature = "journal-tests")]
thread_local! {static INSTALLS:Cell<usize>=const{Cell::new(0)};}
#[cfg(feature = "journal-tests")]
pub(in crate::book) fn install_write() {
    INSTALLS.set(INSTALLS.get() + 1);
}
pub(in crate::book) fn storage_entry() {
    STORAGE_ENTRIES.set(STORAGE_ENTRIES.get() + 1);
}
pub(in crate::book) fn without_storage<T>(action: impl FnOnce() -> T) -> T {
    #[cfg(feature = "journal-tests")]
    let writes = (magazine::trials::writes(), INSTALLS.get());
    let before = STORAGE_ENTRIES.get();
    let result = dialogs::without_prompts(action);
    #[cfg(feature = "journal-tests")]
    assert_eq!(writes, (magazine::trials::writes(), INSTALLS.get()));
    assert_eq!(
        STORAGE_ENTRIES.get(),
        before,
        "Rejected input reached file storage"
    );
    result
}
mod cl06;
pub(in crate::book) mod controls;
mod decisions;
mod docket;
mod end_to_end;
mod live;
pub(in crate::book) mod recovery;
mod refusal_first;
mod routes;

#[test]
fn a01_invalidating_derived_rows_does_not_hide_new_text() -> R<()> {
    let cap = capture()?;
    let trial = Trial::new()?;
    let mut a = issue(&cap)?;
    save(&mut a, &trial.path())?;
    a.book.as_mut().unwrap().work.live.invalidate();
    assert_eq!(status(&a), "Saved");
    paragraph(&mut a)?;
    assert_eq!(status(&a), "Edit pending");
    interrupt(&mut a, |a| a.execute(Do::Save));
    dialogs::without_prompts(|| assert!(a.execute(Do::Save).is_err()));
    retry(&mut a)?;
    assert_eq!(status(&a), "Unsaved changes");
    Ok(())
}

#[test]
fn a08_undo_before_sync_still_has_redo_to_save() -> R<()> {
    let cap = capture()?;
    let trial = Trial::new()?;
    let mut a = issue(&cap)?;
    save(&mut a, &trial.path())?;
    let i = a.book.as_ref().unwrap().active;
    let original = bytes(&mut a)?;
    paragraph(&mut a)?;
    let added = bytes(&mut a)?;
    a.editor.history(false)?;
    assert!(bytes(&mut a)? == original);
    a.book.as_mut().unwrap().publish(&a.editor)?;
    assert_eq!(status(&a), "Unsaved changes");
    save(&mut a, &trial.path())?;
    reopen(&mut a, &trial.path())?;
    a.book.as_mut().unwrap().focus(&mut a.editor, 2, i)?;
    a.editor.history(true)?;
    assert!(bytes(&mut a)? == added);
    Ok(())
}

fn status(a: &App) -> &'static str {
    a.book.as_ref().unwrap().save_status(&a.editor).label()
}

fn retry(a: &mut App) -> R<()> {
    key(a, N::F5)
}

// Use the real story row error from R1.02. Restore the mapping before any
// status query, so the missing mapping itself cannot make the test pass.
fn interrupt<T>(a: &mut App, command: impl FnOnce(&mut App) -> R<T>) -> String {
    let slots = std::mem::take(&mut a.book.as_mut().unwrap().work.live.slots);
    let result = without_storage(|| command(a));
    a.book.as_mut().unwrap().work.live.slots = slots;
    let cause = result.err().expect("First sync should have failed");
    assert!(cause.contains("Page"), "{cause}");
    cause
}

#[test]
fn a01_template_and_journal_report_actual_editor_state() -> R<()> {
    let cap = capture()?;
    let trial = Trial::new()?;
    let path = trial.path();
    let mut a = issue(&cap)?;
    assert_eq!(status(&a), "New publication");
    paragraph(&mut a)?;
    assert_eq!(status(&a), "Edit pending");
    a.book.as_mut().unwrap().publish(&a.editor)?;
    assert_eq!(status(&a), "Unsaved changes");
    let count = STORAGE_ENTRIES.get();
    save(&mut a, &path)?;
    assert!(STORAGE_ENTRIES.get() > count);
    assert_eq!(status(&a), "Saved");
    reopen(&mut a, &path)?;
    let before = ok(fs::read(&path))?;
    a.visit(2)?;
    assert_eq!(status(&a), "Saved");
    paragraph(&mut a)?;
    assert_eq!(status(&a), "Edit pending");
    let count = STORAGE_ENTRIES.get();
    a.execute(Do::Save)?;
    assert!(STORAGE_ENTRIES.get() > count);
    assert_eq!(status(&a), "Saved");
    assert!(ok(fs::read(&path))? != before);
    Ok(())
}

#[test]
fn a01_parked_editor_is_pending_until_accepted() -> R<()> {
    let cap = capture()?;
    let trial = Trial::new()?;
    let mut a = issue(&cap)?;
    save(&mut a, &trial.path())?;
    let story = a.book.as_ref().unwrap().active;
    paragraph(&mut a)?;
    let text = bytes(&mut a)?;
    let b = a.book.as_mut().unwrap();
    b.focus(&mut a.editor, 1, 10)?;
    assert_ne!(story, b.active);
    assert_eq!(status(&a), "Edit pending");
    let b = a.book.as_mut().unwrap();
    b.publish(&a.editor)?;
    assert!(ok(serde_json::to_vec(&b.work.doc.stories[story]))? == text);
    assert_eq!(status(&a), "Unsaved changes");
    save(&mut a, &trial.path())?;
    reopen(&mut a, &trial.path())?;
    assert!(
        ok(serde_json::to_vec(
            &a.book.as_ref().unwrap().work.doc.stories[story]
        ))? == text
    );
    assert_eq!(status(&a), "Saved");
    Ok(())
}

#[test]
fn a02_repeated_refusal_retry_edit_does_not_repeat_add_or_save() -> R<()> {
    let cap = capture()?;
    let trial = Trial::new()?;
    let path = trial.path();
    let mut a = issue(&cap)?;
    save(&mut a, &path)?;
    let disk = ok(fs::read(&path))?;
    let b = a.book.as_ref().unwrap();
    let original = b.work.live.document.clone();
    let saved = b.changes.saved_pages.clone();
    let story = b.active;
    let old = orders(b);
    let prior = history(b)?;
    let hash = b.disk.hash;
    paragraph(&mut a)?;
    let text = bytes(&mut a)?;
    let caret = a.editor.cursor_source();
    let rev = a.editor.revision;
    for attempt in 0..2 {
        if attempt == 0 {
            interrupt(&mut a, |a| a.execute(Do::Page(Add)));
        } else {
            interrupt(&mut a, retry);
        }
        let b = a.book.as_ref().unwrap();
        assert_eq!(status(&a), "Edit pending");
        assert_eq!(b.work.live.document, original);
        assert!(b.changes.saved_pages == saved && b.work.doc.pages == saved);
        assert_eq!(b.disk.hash, hash);
        assert_eq!(history(b)?, prior);
        assert_eq!(orders(b), old);
        assert_eq!(a.editor.revision, rev);
        assert_eq!(a.editor.cursor_source(), caret);
        assert!(bytes(&mut a)? == text);
    }
    retry(&mut a)?;
    assert_eq!(status(&a), "Unsaved changes");
    let b = a.book.as_mut().unwrap();
    let accepted = b.work.live.document.clone();
    b.publish(&a.editor)?;
    assert_eq!(b.work.live.document, accepted);
    assert_eq!(history(b)?, prior);
    assert_eq!(orders(b), old);
    assert_eq!(a.editor.revision, rev);
    assert!(ok(serde_json::to_vec(&b.work.doc.stories[story]))? == text);
    assert!(ok(fs::read(&path))? == disk);
    assert!(!path.with_extension("v11.bak").exists());
    save(&mut a, &path)?;
    assert!(ok(fs::read(path.with_extension("v11.bak")))? == disk);
    reopen(&mut a, &path)?;
    assert_eq!(status(&a), "Saved");
    let b = a.book.as_mut().unwrap();
    assert_eq!(b.work.live.document, accepted);
    assert_eq!(orders(b), old);
    assert!(ok(serde_json::to_vec(&b.work.doc.stories[story]))? == text);
    save(&mut a, &path)?;
    assert_eq!(a.book.as_ref().unwrap().disk.last_bytes, 0);
    Ok(())
}

#[test]
fn a02_retry_from_toolbar_preserves_text_and_undo() -> R<()> {
    let cap = capture()?;
    let trial = Trial::new()?;
    let path = trial.path();
    let mut a = issue(&cap)?;
    save(&mut a, &path)?;
    let original = bytes(&mut a)?;
    let disk = ok(fs::read(&path))?;
    paragraph(&mut a)?;
    let text = bytes(&mut a)?;
    interrupt(&mut a, |a| a.execute(Do::Page(Add)));
    studio_press(&mut a, 240, 20)?;
    assert!(!a.palette_open());
    assert_eq!(status(&a), "Unsaved changes");
    assert!(bytes(&mut a)? == text);
    assert!(ok(fs::read(path))? == disk);
    shortcut(&mut a, "z")?;
    assert!(bytes(&mut a)? == original);
    shortcut(&mut a, "y")?;
    assert!(bytes(&mut a)? == text);
    Ok(())
}

#[test]
fn a01_legacy_pending_survives_conversion_and_reopen() -> R<()> {
    let cap = capture()?;
    let trial = Trial::new()?;
    let old = trial.path().with_file_name("legacy.v11");
    let body = include_bytes!("../../../../tideline.json");
    let legacy = [OLD_MAGIC, &fingerprint(body), body].concat();
    ok(fs::write(&old, &legacy))?;
    let mut a = issue(&cap)?;
    reopen(&mut a, &old)?;
    a.visit(2)?;
    assert_eq!(status(&a), "Saved");
    paragraph(&mut a)?;
    let text = bytes(&mut a)?;
    let story = a.book.as_ref().unwrap().active;
    assert_eq!(status(&a), "Edit pending");
    save(&mut a, &trial.path())?;
    assert!(ok(fs::read(&old))? == legacy);
    reopen(&mut a, &trial.path())?;
    assert_eq!(status(&a), "Saved");
    assert!(
        ok(serde_json::to_vec(
            &a.book.as_ref().unwrap().work.doc.stories[story]
        ))? == text
    );
    Ok(())
}

#[test]
fn a02_repeated_failure_does_not_hide_the_reason_or_a_new_target() -> R<()> {
    let cap = capture()?;
    let trial = Trial::new()?;
    let mut a = issue(&cap)?;
    save(&mut a, &trial.path())?;
    paragraph(&mut a)?;
    let error = interrupt(&mut a, |a| a.execute(Do::Page(Add)));
    assert!(error.contains("No page was added"), "{error}");
    let b = a.book.as_mut().unwrap();
    let id = std::mem::replace(&mut b.work.doc.pages[2].id, uid());
    assert!(retry(&mut a).is_err());
    let b = a.book.as_mut().unwrap();
    assert!(b.pending_message().unwrap().contains("target changed"));
    b.work.doc.pages[2].id = id;
    retry(&mut a)?;
    assert_eq!(status(&a), "Unsaved changes");
    Ok(())
}
