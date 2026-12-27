//! CL13. Controls for Save and recovery, recorded before any production move.
//! Each case owns a disposable folder under TEMP and never names a network path.
use super::*;
use std::cell::Cell;
use std::rc::Rc;

const RIVAL: &[u8] = b"another editor's edition";

// File, identity, hash, bytes written, then journal, recovering, dirty and history_dirty.
type Facts = (
    Option<PathBuf>,
    Option<Identity>,
    [u8; 32],
    usize,
    [bool; 4],
    Vec<Page>,
);

fn facts(book: &Book) -> Facts {
    (
        book.disk.path.clone(),
        book.disk.identity,
        book.disk.hash,
        book.disk.last_bytes,
        [
            book.disk.journal,
            book.disk.recovering,
            book.changes.dirty,
            book.changes.history_dirty,
        ],
        book.changes.saved_pages.clone(),
    )
}

fn words(book: &Book, editor: &Editor) -> R<Vec<String>> {
    let mut story = book.work.doc.stories[book.active].clone();
    editor.snapshot(&mut story)?;
    Ok(story.paragraphs.into_iter().map(|p| p.text).collect())
}

struct Fixture<'a> {
    app: App<'a>,
    dir: PathBuf,
    home: PathBuf,
    original: Vec<u8>,
    undone: Vec<String>,
    redone: Vec<String>,
}

// A journal at home without a retained writer. Two corrections follow and the
// second is undone, so a real redo is waiting when the issue is saved.
fn fixture(cap: &Capture) -> R<Fixture<'_>> {
    let dir = std::env::temp_dir().join(format!("verity-cl13-{}", uid()));
    ok(fs::create_dir(&dir))?;
    let home = dir.join("home.v11");
    let mut app = regression::issue(cap)?;
    let book = app.book.as_mut().ok_or("Missing book")?;
    book.write(&app.editor, &home)?;
    let original = ok(fs::read(&home))?;
    app.editor.place_test_caret(0, 0)?;
    app.editor.paste("First correction. ")?;
    let undone = words(book, &app.editor)?;
    app.editor.paste("Second correction. ")?;
    let redone = words(book, &app.editor)?;
    app.editor.history(false)?;
    book.publish(&app.editor)?;
    assert!(book.changes.dirty && undone != redone && words(book, &app.editor)? == undone);
    assert!(
        book.disk.journal && book.disk.writer.is_none() && book.disk.path.as_ref() == Some(&home)
    );
    Ok(Fixture {
        app,
        dir,
        home,
        original,
        undone,
        redone,
    })
}

// A fresh name becomes the saved revision and its history replays after reopening.
fn settle(cap: &Capture, mut f: Fixture, name: &str) -> R<Vec<u8>> {
    let fresh = f.dir.join(name);
    let book = f.app.book.as_mut().ok_or("Missing book")?;
    book.write(&f.app.editor, &fresh)?;
    let bytes = ok(fs::read(&fresh))?;
    assert!(book.disk.path.as_ref() == Some(&fresh) && book.disk.journal && !book.disk.recovering);
    assert!(
        !book.changes.dirty
            && !book.changes.history_dirty
            && book.changes.saved_pages == book.work.doc.pages
    );
    assert!(book.disk.hash == fingerprint(&bytes) && book.disk.last_bytes == bytes.len());
    assert!(book.disk.identity == Some(identity(&ok(fs::File::open(&fresh))?)?));
    assert_eq!(book.save_status(&f.app.editor).label(), "Saved");
    assert!(ok(fs::read(&f.home))? == f.original);
    let (page, story) = (book.page, book.active);
    drop(f.app);
    let (mut book, mut editor) = Book::load(cap, Some(fresh))?;
    book.focus(&mut editor, page, story)?;
    assert_eq!(words(&book, &editor)?, f.undone);
    editor.history(true)?;
    assert_eq!(words(&book, &editor)?, f.redone);
    drop(book);
    ok(fs::remove_dir_all(&f.dir))?;
    Ok(bytes)
}

#[test]
fn cl13_name_taken_at_install_keeps_the_association_until_a_fresh_retry() -> R<()> {
    let cap = capture()?;
    let mut f = fixture(&cap)?;
    let book = f.app.book.as_mut().ok_or("Missing book")?;
    let before = facts(book);
    let taken = f.dir.join("taken.v11");
    let arrived = Rc::new(Cell::new(false));
    let seen = arrived.clone();
    at_install(move |path| seen.set(fs::write(path, RIVAL).is_ok()));
    let error = book.write(&f.app.editor, &taken).unwrap_err();
    assert!(
        arrived.get(),
        "inconclusive: nothing arrived before the link"
    );
    assert!(error.contains("filename is taken"), "{error}");
    assert!(facts(book) == before);
    assert_eq!(ok(fs::read(&taken))?, RIVAL);
    assert!(ok(fs::read(&f.home))? == f.original);
    assert_eq!(
        ok(fs::read_dir(&f.dir))?.count(),
        2,
        "home and the rival only"
    );
    settle(&cap, f, "fresh.v11").map(drop)
}

#[test]
fn cl13_interruption_after_link_leaves_the_copy_unadopted_until_a_fresh_retry() -> R<()> {
    let cap = capture()?;
    let mut f = fixture(&cap)?;
    let book = f.app.book.as_mut().ok_or("Missing book")?;
    let parts = book.magazine_parts(&f.app.editor)?;
    let intended = ok(magazine::base(&book.work.live.document, &parts))?;
    let before = facts(book);
    let linked = f.dir.join("linked.v11");
    FAIL.set(Some(Step::Linked));
    let error = book.write(&f.app.editor, &linked).unwrap_err();
    assert!(
        FAIL.take().is_none() && error.contains("injected failure at Linked"),
        "{error}"
    );
    assert!(facts(book) == before);
    assert!(ok(fs::read(&linked))? == intended && ok(fs::read(&f.home))? == f.original);
    assert_eq!(
        ok(fs::read_dir(&f.dir))?.count(),
        2,
        "home and the unverified copy only"
    );
    // An unverified name is never adopted later or written over.
    let error = book.write(&f.app.editor, &linked).unwrap_err();
    assert!(error.contains("filename is taken"), "{error}");
    assert!(facts(book) == before && ok(fs::read(&linked))? == intended);
    assert!(settle(&cap, f, "fresh.v11")? == intended);
    Ok(())
}

#[test]
fn cl13_changed_source_fingerprint_refuses_save_as_before_any_destination() -> R<()> {
    let cap = capture()?;
    let mut f = fixture(&cap)?;
    let book = f.app.book.as_mut().ok_or("Missing book")?;
    let parts = book.magazine_parts(&f.app.editor)?;
    let outside = ok(magazine::base(&book.work.live.document, &parts))?;
    assert!(outside != f.original);
    // Another program rewrites the body in place. The file keeps its identity.
    ok(fs::write(&f.home, &outside))?;
    assert!(Some(identity(&ok(fs::File::open(&f.home))?)?) == book.disk.identity);
    let before = facts(book);
    let target = f.dir.join("copy.v11");
    for fresh in [false, true] {
        let error = book.write_mode(&f.app.editor, &target, fresh).unwrap_err();
        assert!(error.contains("changed on disk"), "{fresh} {error}");
    }
    // Declining the recovery copy ends Save As before a name is chosen.
    dialogs::replies([("rescue", "No")]);
    assert!(!book.save(&f.app.editor, true)?);
    dialogs::without_prompts(|| ());
    assert!(facts(book) == before);
    assert_eq!(
        fs::symlink_metadata(&target).unwrap_err().raw_os_error(),
        Some(2)
    );
    assert_eq!(ok(fs::read_dir(&f.dir))?.count(), 1, "home only");
    assert!(ok(fs::read(&f.home))? == outside);
    drop(f.app);
    ok(fs::remove_dir_all(&f.dir))
}
