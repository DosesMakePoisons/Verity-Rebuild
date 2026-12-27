//! Repair 4B.1 acceptance cases. Under ruling Alpha every whole file needs a new name.
//! The occupied, twin, legacy in-place and late arrival cases must fail on the 4A baseline.
use super::*;

const OCCUPANT: &[u8] = b"another editor's edition";
const ARRIVAL: &[u8] = b"arrived at the link";

fn room() -> R<PathBuf> {
    let dir = std::env::temp_dir().join(uid());
    ok(fs::create_dir(&dir))?;
    Ok(dir)
}
fn names(dir: &Path) -> R<Vec<String>> {
    let mut list = Vec::new();
    for entry in ok(fs::read_dir(dir))? {
        list.push(ok(entry)?.file_name().to_string_lossy().into_owned());
    }
    list.sort();
    Ok(list)
}
fn live<'b, 'a>(app: &'b App<'a>) -> R<&'b Book<'a>> {
    app.book.as_ref().ok_or_else(|| "Missing book".into())
}
fn save_to(app: &mut App, path: &Path) -> R<()> {
    app.book
        .as_mut()
        .ok_or("Missing book")?
        .write(&app.editor, path)
}
fn ctrl_s(app: &mut App) -> R<bool> {
    app.book
        .as_mut()
        .ok_or("Missing book")?
        .save(&app.editor, false)
}
// A journal at `home` holding "kept words", with `words` typed and not yet saved.
fn drafted<'a>(cap: &'a Capture, home: &Path, words: &str) -> R<App<'a>> {
    let mut app = issue(cap)?;
    shortcut(&mut app, "a")?;
    type_in(&mut app, "kept words")?;
    save_to(&mut app, home)?;
    shortcut(&mut app, "a")?;
    type_in(&mut app, words)?;
    Ok(app)
}
// The attempt must fail and leave the live work, association and flags alone.
fn refused(app: &mut App, target: &Path, fresh: bool) -> R<String> {
    let work = bytes(app)?;
    let book = app.book.as_mut().ok_or("Missing book")?;
    book.publish(&app.editor)?;
    let before = (
        book.disk.path.clone(),
        book.changes.dirty,
        book.disk.journal,
        book.disk.hash,
    );
    let attempt = book.write_mode(&app.editor, target, fresh);
    let error = attempt.err().ok_or("A whole file was installed")?;
    assert!(
        before
            == (
                book.disk.path.clone(),
                book.changes.dirty,
                book.disk.journal,
                book.disk.hash
            )
    );
    assert!(bytes(app)? == work);
    Ok(error)
}
fn assert_saved(cap: &Capture, path: &Path, active: usize, words: &str) -> R<()> {
    let (mut book, mut editor) = Book::load(cap, Some(path.to_path_buf()))?;
    book.focus(&mut editor, 2, active)?;
    let mut story = book.work.doc.stories[active].clone();
    editor.snapshot(&mut story)?;
    assert_eq!(story.paragraphs[0].text, words);
    Ok(())
}

#[test]
fn an_occupied_name_refuses_and_keeps_the_dirty_issue_with_redo() -> R<()> {
    let cap = capture()?;
    let dir = room()?;
    let (home, other) = (dir.join("home.v11"), dir.join("other.v11"));
    let mut app = drafted(&cap, &home, "first draft")?;
    shortcut(&mut app, "a")?;
    type_in(&mut app, "newer words")?;
    let redo = bytes(&mut app)?;
    app.editor.history(false)?;
    assert!(bytes(&mut app)? != redo);
    let first = ok(fs::read(&home))?;
    ok(fs::write(&other, OCCUPANT))?;
    let listed = names(&dir)?;
    for fresh in [false, true] {
        refused(&mut app, &other, fresh)?;
        assert!(live(&app)?.changes.dirty);
        assert_eq!(ok(fs::read(&other))?, OCCUPANT);
        assert!(ok(fs::read(&home))? == first);
        assert_eq!(names(&dir)?, listed, "no archive, backup or temporary file");
    }
    app.editor.history(true)?;
    assert!(bytes(&mut app)? == redo);
    assert!(ctrl_s(&mut app)?);
    let active = live(&app)?.active;
    assert!(!live(&app)?.changes.dirty);
    drop(app);
    assert!(ok(fs::read(home.with_extension("v11.bak")))? == first);
    assert_eq!(ok(fs::read(&other))?, OCCUPANT);
    assert_saved(&cap, &home, active, "newer words")?;
    ok(fs::remove_dir_all(dir))
}

#[test]
fn one_session_wins_a_new_name_and_the_loser_retries_elsewhere() -> R<()> {
    let cap = capture()?;
    let dir = room()?;
    let [a_home, b_home, spring, second, twin] =
        ["a.v11", "b.v11", "spring.v11", "spring 2.v11", "twin.v11"].map(|name| dir.join(name));
    let mut a = drafted(&cap, &a_home, "edition A")?;
    let mut b = drafted(&cap, &b_home, "edition B")?;
    let originals = (ok(fs::read(&a_home))?, ok(fs::read(&b_home))?);
    save_to(&mut a, &spring)?;
    let won = ok(fs::read(&spring))?;
    assert!(live(&a)?.disk.path.as_deref() == Some(spring.as_path()) && !live(&a)?.changes.dirty);
    ok(fs::copy(&spring, &twin))?;
    let listed = names(&dir)?;
    refused(&mut b, &spring, false)?;
    assert!(live(&b)?.changes.dirty && live(&b)?.disk.path.as_deref() == Some(b_home.as_path()));
    // The winner's own unchanged work meets identical bytes and stays clean on Spring.
    refused(&mut a, &twin, false)?;
    assert!(!live(&a)?.changes.dirty);
    assert!(ok(fs::read(&spring))? == won && ok(fs::read(&twin))? == won);
    assert_eq!(names(&dir)?, listed);
    save_to(&mut b, &second)?;
    assert!(live(&b)?.disk.path.as_deref() == Some(second.as_path()) && !live(&b)?.changes.dirty);
    let active = live(&b)?.active;
    drop((a, b));
    assert!(originals == (ok(fs::read(&a_home))?, ok(fs::read(&b_home))?));
    assert!(ok(fs::read(&spring))? == won && ok(fs::read(&twin))? == won);
    assert_saved(&cap, &spring, active, "edition A")?;
    assert_saved(&cap, &second, active, "edition B")?;
    ok(fs::remove_dir_all(dir))
}

#[test]
fn a_waiting_backup_reserves_its_free_name() -> R<()> {
    let cap = capture()?;
    let dir = room()?;
    let (issue, backup) = (dir.join("issue.v11"), dir.join("issue.v11.bak"));
    let mut app = drafted(&cap, &dir.join("home.v11"), "edition A")?;
    ok(fs::write(&backup, OCCUPANT))?;
    let listed = names(&dir)?;
    for (target, fresh) in [(&issue, false), (&issue, true), (&backup, false)] {
        refused(&mut app, target, fresh)?;
        assert!(live(&app)?.changes.dirty);
        assert_eq!(ok(fs::read(&backup))?, OCCUPANT);
        assert_eq!(names(&dir)?, listed);
    }
    drop(app);
    ok(fs::remove_dir_all(dir))
}

#[test]
fn a_legacy_file_converts_only_under_a_new_name() -> R<()> {
    let cap = capture()?;
    let dir = room()?;
    let legacy = include_bytes!("../../../tideline.json");
    let old = [OLD_MAGIC, &fingerprint(legacy), legacy].concat();
    let (path, converted) = (dir.join("legacy.v11"), dir.join("converted.v11"));
    ok(fs::write(&path, &old))?;
    let (mut book, editor) = Book::load(&cap, Some(path.clone()))?;
    for fresh in [false, true] {
        assert!(book.write_mode(&editor, &path, fresh).is_err());
        assert!(book.disk.path.as_deref() == Some(path.as_path()));
        assert!(ok(fs::read(&path))? == old);
        assert_eq!(names(&dir)?, ["legacy.v11"]);
    }
    book.write(&editor, &converted)?;
    let first = ok(fs::read(&converted))?;
    assert!(book.disk.path.as_deref() == Some(converted.as_path()) && !book.changes.dirty);
    book.work.optional.insert("optional/probe".into(), vec![7]);
    book.write(&editor, &converted)?;
    drop(book);
    assert!(ok(fs::read(converted.with_extension("v11.bak")))? == first);
    assert!(ok(fs::read(&path))? == old);
    let (reopened, _) = Book::load(&cap, Some(converted))?;
    assert_eq!(reopened.work.optional["optional/probe"], [7]);
    drop(reopened);
    ok(fs::remove_dir_all(dir))
}

#[test]
fn a_forced_fresh_save_never_lands_on_the_current_journal() -> R<()> {
    let cap = capture()?;
    let dir = room()?;
    let home = dir.join("home.v11");
    let mut app = drafted(&cap, &home, "edition A")?;
    let first = ok(fs::read(&home))?;
    let listed = names(&dir)?;
    refused(&mut app, &home, true)?;
    assert!(live(&app)?.changes.dirty);
    assert!(ok(fs::read(&home))? == first);
    assert_eq!(names(&dir)?, listed);
    // Ordinary Save still appends to the same verified journal.
    assert!(ctrl_s(&mut app)?);
    let active = live(&app)?.active;
    assert!(!live(&app)?.changes.dirty);
    drop(app);
    assert!(ok(fs::read(home.with_extension("v11.bak")))? == first);
    assert_saved(&cap, &home, active, "edition A")?;
    ok(fs::remove_dir_all(dir))
}

#[test]
fn a_file_arriving_at_the_link_is_kept_and_the_save_refused() -> R<()> {
    let cap = capture()?;
    let dir = room()?;
    let (home, retry) = (dir.join("home.v11"), dir.join("retry.v11"));
    let mut app = drafted(&cap, &home, "edition A")?;
    let first = ok(fs::read(&home))?;
    for (i, fresh) in [false, true].into_iter().enumerate() {
        let target = dir.join(format!("late-{i}.v11"));
        let mut expected = names(&dir)?;
        expected.push(format!("late-{i}.v11"));
        expected.sort();
        let ran = std::rc::Rc::new(std::cell::Cell::new(false));
        let seen = ran.clone();
        recovery::at_install(move |path: &Path| seen.set(fs::write(path, ARRIVAL).is_ok()));
        let error = refused(&mut app, &target, fresh)?;
        assert!(
            ran.get(),
            "inconclusive: nothing arrived before the installation"
        );
        assert!(error.contains("taken"), "{error}");
        assert!(live(&app)?.changes.dirty);
        assert_eq!(ok(fs::read(&target))?, ARRIVAL);
        assert!(ok(fs::read(&home))? == first);
        assert_eq!(
            names(&dir)?,
            expected,
            "the arrival is neither archived nor replaced"
        );
    }
    save_to(&mut app, &retry)?;
    assert!(
        live(&app)?.disk.path.as_deref() == Some(retry.as_path()) && !live(&app)?.changes.dirty
    );
    let active = live(&app)?.active;
    drop(app);
    assert!(ok(fs::read(&home))? == first);
    for i in 0..2 {
        assert_eq!(ok(fs::read(dir.join(format!("late-{i}.v11"))))?, ARRIVAL);
    }
    assert_saved(&cap, &retry, active, "edition A")?;
    ok(fs::remove_dir_all(dir))
}
