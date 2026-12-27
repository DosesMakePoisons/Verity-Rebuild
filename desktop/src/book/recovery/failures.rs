//! F06–07. Force individual storage failures without changing the release build.
use super::*;
mod cl13;
mod confirmation;
pub(super) mod delayed;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Step {
    Claim,
    Write,
    Flush,
    Read,
    Link,
    Linked,
    Inspect,
    Directory,
    Adopt,
}

thread_local! {
    static FAIL: std::cell::Cell<Option<Step>> = const { std::cell::Cell::new(None) };
    static EXIT: std::cell::Cell<Option<Step>> = const { std::cell::Cell::new(None) };
}

pub(super) fn before(step: Step) -> R<()> {
    if EXIT.get() == Some(step) {
        // Only the dedicated single-case child reaches this point.
        std::process::exit(46);
    }
    if FAIL.get() == Some(step) {
        FAIL.set(None);
        return Err(format!("injected failure at {step:?}"));
    }
    Ok(())
}

// The OS closes the temporary handle without Rust unwinding. This exercises
// loss of the process, not power loss or the storage device's write cache.
#[test]
fn process_exit_at_install() -> R<()> {
    const CHILD: &str = "VERITY_INSTALL_EXIT_TRIAL";
    const CASE: &str = "book::recovery::failures::process_exit_at_install";
    let cap = capture()?;
    if let Ok(value) = std::env::var(CHILD) {
        let (step, token) = value.split_once('-').unwrap();
        assert!(token.chars().all(|c| c.is_ascii_hexdigit()));
        let dir = std::env::temp_dir().join(format!("verity-exit-{token}"));
        let (mut book, editor) = Book::load(&cap, Some(dir.join("source.v11")))?;
        book.work.optional.insert("optional/exit".into(), vec![46]);
        EXIT.set(Some(match step {
            "Link" => Step::Link,
            "Linked" => Step::Linked,
            _ => return Err("unknown installation step".into()),
        }));
        book.write(&editor, &dir.join("copy.v11"))?;
        return Err("child missed the installation step".into());
    }
    for step in [Step::Link, Step::Linked] {
        let token = uid();
        let dir = std::env::temp_dir().join(format!("verity-exit-{token}"));
        ok(fs::create_dir(&dir))?;
        let (mut book, editor) = Book::load(&cap, None)?;
        let home = dir.join("source.v11");
        book.write(&editor, &home)?;
        let original = ok(fs::read(&home))?;
        let status = ok(std::process::Command::new(ok(std::env::current_exe())?)
            .args(["--exact", CASE])
            .env(CHILD, format!("{step:?}-{token}"))
            .status())?;
        assert_eq!(status.code(), Some(46));
        assert!(ok(fs::read(&home))? == original);
        let copy = dir.join("copy.v11");
        if step == Step::Linked {
            let (mut saved, editor) = Book::load(&cap, Some(copy.clone()))?;
            assert_eq!(saved.work.optional["optional/exit"], [46]);
            saved.work.optional.remove("optional/exit");
            assert!(
                ok(magazine::read(&original))?
                    == (
                        saved.work.live.document.clone(),
                        saved.magazine_parts(&editor)?
                    )
            );
            drop(saved);
            ok(fs::remove_file(copy))?;
        }
        drop(book);
        ok(fs::remove_file(home))?;
        ok(fs::remove_dir(dir))?;
    }
    Ok(())
}

#[test]
fn refusal_keeps_the_original_until_every_step_is_verified() -> R<()> {
    let cap = capture()?;
    let dir = std::env::temp_dir().join(uid());
    ok(fs::create_dir(&dir))?;
    let home = dir.join("source.v11");
    let mut app = regression::issue(&cap)?;
    let book = app.book.as_mut().unwrap();
    book.write(&app.editor, &home)?;
    let original = ok(fs::read(&home))?;
    let hash = book.disk.hash;
    app.editor.place_test_caret(0, 5)?;
    app.editor.edit(Command::Break)?;
    book.publish(&app.editor)?;
    let intended = (
        book.work.live.document.clone(),
        book.magazine_parts(&app.editor)?,
    );
    for step in [
        Step::Claim,
        Step::Write,
        Step::Flush,
        Step::Read,
        Step::Link,
        Step::Inspect,
        Step::Directory,
        Step::Adopt,
    ] {
        let path = dir.join(format!("{step:?}.v11"));
        FAIL.set(Some(step));
        let message = book.write(&app.editor, &path).unwrap_err();
        assert!(
            FAIL.take().is_none() && message.contains("injected failure"),
            "{step:?} {message}"
        );
        assert!(
            book.changes.dirty
                && book.changes.history_dirty
                && book.disk.path.as_ref() == Some(&home)
        );
        assert!(book.disk.hash == hash && ok(fs::read(&home))? == original);
        assert!(
            book.work.live.document == intended.0
                && book.magazine_parts(&app.editor)? == intended.1
        );
        if matches!(step, Step::Inspect | Step::Directory | Step::Adopt) {
            assert!(message.contains("was created"));
            assert!(ok(magazine::read(&ok(fs::read(&path))?))? == intended);
            ok(fs::remove_file(&path))?;
        }
        assert_eq!(ok(fs::read_dir(&dir))?.count(), 1, "{step:?}");
    }
    let copy = dir.join("retry.v11");
    book.write(&app.editor, &copy)?;
    assert!(ok(magazine::read(&ok(fs::read(&copy))?))? == intended);
    drop(app);
    ok(fs::remove_file(copy))?;
    ok(fs::remove_file(home))?;
    ok(fs::remove_dir(dir))
}

#[test]
fn pinned_ancestor_cannot_be_moved_during_install() -> R<()> {
    let cap = capture()?;
    let dir = std::env::temp_dir().join(uid());
    let folder = dir.join("issues");
    ok(fs::create_dir_all(&folder))?;
    let target = folder.join("autumn.v11");
    let (mut book, editor) = Book::load(&cap, None)?;
    at_install(|path| {
        let parent = path.parent().unwrap().parent().unwrap();
        assert!(fs::rename(parent, parent.with_extension("moved")).is_err());
    });
    book.write(&editor, &target)?;
    drop(book);
    ok(fs::remove_file(&target))?;
    ok(fs::remove_dir(folder))?;
    ok(fs::remove_dir(dir))
}
