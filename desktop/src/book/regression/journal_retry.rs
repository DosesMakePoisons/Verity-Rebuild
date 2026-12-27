//! Ordinary journal Save must never replay the edit or lose the prior generation.
use super::*;
#[cfg(feature = "journal-tests")]
mod faults;
use std::io::{BufRead, BufReader};
use std::os::windows::process::CommandExt;
use std::process::{Command as Process, Stdio};

pub(super) struct Trial(PathBuf);
impl Trial {
    pub(super) fn new() -> R<Self> {
        let path = std::env::temp_dir().join(format!("verity-journal-{}", uid()));
        ok(fs::create_dir(&path))?;
        Ok(Self(path))
    }
    pub(super) fn path(&self) -> PathBuf {
        self.0.join("issue.v11")
    }
}
impl Drop for Trial {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

// J02. A second process holds a byte just beyond the verified prefix.
// Its input pipe closes even if an assertion fails.
fn reader(locked: bool) -> R<()> {
    let cap = capture()?;
    let dir = Trial::new()?;
    let path = dir.path();
    let backup = path.with_extension("v11.bak");
    let mut app = issue(&cap)?;
    let b = app.book.as_mut().unwrap();
    b.work
        .optional
        .insert("optional/example.invalid/retry".into(), vec![4, 0, 255]);
    b.write(&app.editor, &path)?;
    let base = ok(fs::read(&path))?;
    let original = b.work.live.document.clone();
    let story = b.active;
    save_dialog(b, &app.editor, false, &mut app.bar)?;
    assert!(b.disk.last_bytes == 0 && !b.changes.dirty && !backup.exists());
    shortcut(&mut app, "a")?;
    type_in(&mut app, "A correction after proofing")?;
    let b = app.book.as_mut().unwrap();
    let mut child = ok(Process::new("powershell.exe")
        .creation_flags(0x0800_0000)
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            r"
        $ErrorActionPreference='Stop'
        $f=[IO.File]::Open($env:VERITY_TRIAL,'Open','Read','ReadWrite')
        if($env:VERITY_LOCK -eq 'true'){$f.Lock($f.Length,1)}
        [Console]::WriteLine($f.Length)
        [void][Console]::Read()
        $f.Dispose()",
        ])
        .env("VERITY_TRIAL", &path)
        .env("VERITY_LOCK", locked.to_string())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn())?;
    let mut line = String::new();
    ok(BufReader::new(child.stdout.take().unwrap()).read_line(&mut line))?;
    assert_eq!(line.trim(), base.len().to_string());
    if locked {
        for _ in 0..2 {
            let error = save_dialog(b, &app.editor, false, &mut app.bar).unwrap_err();
            println!("locked: {error}");
            assert!(b.changes.dirty && b.changes.history_dirty && app.bar.report.is_empty());
            use std::io::Read;
            let mut file = ok(fs::File::open(&path))?;
            let mut held = vec![0; base.len()];
            assert_eq!(ok(file.metadata())?.len(), base.len() as u64);
            ok(file.read_exact(&mut held))?;
            assert!(held == base && ok(fs::read(&backup))? == base);
        }
    } else {
        save_dialog(b, &app.editor, false, &mut app.bar)?;
    }
    drop(child.stdin.take());
    assert!(ok(child.wait())?.success());
    let doc = b.work.live.document.clone();
    let parts = b.magazine_parts(&app.editor)?;
    let control = dir.0.join("reference.v11");
    ok(fs::write(&control, &base))?;
    let mut writer = ok(RecordSession::open_magazine(&control, fingerprint(&base)))?;
    let (_, delta) = ok(writer.replace_magazine_parts(&doc, parts.clone()))?;
    assert!(delta > 0);
    if locked {
        save_dialog(b, &app.editor, false, &mut app.bar)?;
    }
    assert!(!b.changes.dirty && !b.changes.history_dirty && b.disk.last_bytes == delta);
    assert!(ok(fs::read(&control))? == ok(fs::read(&path))?);
    save_dialog(b, &app.editor, false, &mut app.bar)?;
    assert_eq!(b.disk.last_bytes, 0);
    assert!(ok(fs::read(&path))? == ok(fs::read(&control))? && ok(fs::read(backup))? == base);
    assert!(ok(magazine::read(&ok(fs::read(&path))?))? == (doc.clone(), parts));
    drop(app);
    let (mut copy, mut editor) = Book::load(&cap, Some(path))?;
    copy.focus(&mut editor, 2, story)?;
    editor.history(false)?;
    copy.publish(&editor)?;
    assert_eq!(copy.work.live.document, original);
    editor.history(true)?;
    copy.publish(&editor)?;
    assert_eq!(copy.work.live.document, doc);
    Ok(())
}

#[test]
fn locked_append_can_retry_once() -> R<()> {
    for _ in 0..5 {
        reader(true)?;
    }
    Ok(())
}
#[test]
fn unlocked_reader() -> R<()> {
    reader(false)
}

#[test]
fn journal_name_is_protected_from_open_until_release() -> R<()> {
    let cap = capture()?;
    let dir = Trial::new()?;
    let path = dir.path();
    let other = dir.0.join("moved.v11");
    let mut app = issue(&cap)?;
    app.book.as_mut().unwrap().write(&app.editor, &path)?;
    drop(app);
    let (mut b, e) = Book::load(&cap, Some(path.clone()))?;
    assert!(fs::rename(&path, &other).is_err());
    assert!(fs::remove_file(&path).is_err());
    b.write(&e, &path)?;
    drop(b);
    ok(fs::rename(path, other))
}

#[test]
fn a_detected_length_change_stays_blocked_even_after_restoration() -> R<()> {
    let dir = Trial::new()?;
    let path = dir.path();
    let cap = capture()?;
    let (mut book, e) = Book::load(&cap, None)?;
    book.write(&e, &path)?;
    let prior = ok(fs::read(&path))?;
    ok(fs::write(&path, &prior[..prior.len() - 1]))?;
    assert!(book.save(&e, false).is_err());
    assert!(book.disk.storage.pending() && !book.changes.dirty);
    ok(fs::write(&path, &prior))?;
    assert!(book.save(&e, false).is_err());
    assert!(ok(fs::read(&path))? == prior && !path.with_extension("v11.bak").exists());
    Ok(())
}

#[test]
fn foreign_backup_and_hard_links_cannot_redirect_an_edit() -> R<()> {
    for hard_link in [true, false] {
        let cap = capture()?;
        let dir = Trial::new()?;
        let path = dir.path();
        let sibling = path.with_extension("v11.bak");
        let mut app = issue(&cap)?;
        app.book.as_mut().unwrap().write(&app.editor, &path)?;
        let prior = ok(fs::read(&path))?;
        if hard_link {
            ok(fs::hard_link(&path, &sibling))?;
        } else {
            ok(fs::write(&sibling, b"another publication"))?;
        }
        let other = ok(fs::read(&sibling))?;
        type_in(&mut app, "kept")?;
        let b = app.book.as_mut().unwrap();
        assert!(b.save(&app.editor, false).is_err() && b.changes.dirty);
        assert!(ok(fs::read(&path))? == prior && ok(fs::read(&sibling))? == other);
        let copy = dir.0.join("recovered.v11");
        dialogs::replies([("rescue", "Yes"), ("save", copy.to_str().unwrap())]);
        assert!(b.save(&app.editor, true)?);
        assert!(
            ok(magazine::read(&ok(fs::read(&copy))?))?
                == (b.work.live.document.clone(), b.magazine_parts(&app.editor)?)
        );
        assert!(ok(fs::read(&path))? == prior && ok(fs::read(&sibling))? == other);
    }
    Ok(())
}
