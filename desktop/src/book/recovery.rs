//! Keep the recovered generation intact until a fresh publication has been installed.
use super::*;

pub(super) const FRESH: &str = "Use a new filename without an existing backup.";

fn named_backup(path: &Path) -> bool {
    path.file_name().is_some_and(|name| {
        name.to_string_lossy()
            .trim_end_matches([' ', '.'])
            .to_ascii_lowercase()
            .ends_with(".bak")
    })
}

pub(super) fn backup(path: &Path) -> R<bool> {
    if named_backup(path) {
        return Ok(true);
    }
    match fs::canonicalize(path) {
        Ok(target) => Ok(named_backup(&target)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(e.to_string()),
    }
}

pub(super) fn destination(path: &Path) -> R<()> {
    if backup(path)? {
        return Err(FRESH.into());
    }
    Ok(())
}

impl Book<'_> {
    pub(super) fn save_copy(&self, path: &Path, data: &[u8], fresh: bool) -> R<()> {
        let mut temp = path.as_os_str().to_owned();
        temp.push(format!(".{}.tmp", uid()));
        let temp = PathBuf::from(temp);
        let file = ok(fs::File::create_new(&temp))?;
        let result = verify(file, &temp, data).and_then(|()| self.install_copy(&temp, path, fresh));
        if fresh || result.is_err() {
            return finish_copy(&temp, path, result);
        }
        Ok(())
    }

    fn install_copy(&self, temp: &Path, path: &Path, fresh: bool) -> R<()> {
        let mut sibling = path.as_os_str().to_owned();
        sibling.push(".bak");
        let sibling = PathBuf::from(sibling);
        // Reserve .bak for an ancestor of the *new* journal. An incumbent may
        // be a legacy file, an unrelated edition or a damaged primary.
        match fs::symlink_metadata(&sibling) {
            Ok(_) => return Err(FRESH.into()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(e.to_string()),
        }
        if fresh {
            return fs::hard_link(temp, path).map_err(|e| format!("{FRESH} {e}"));
        }
        if ok(path.try_exists())? {
            preserve_previous(path)?;
        }
        ok(fs::rename(temp, path))
    }
}

// A fresh installation uses a hard link. Until the temporary name is
// gone, Record cannot safely append to the new file.
fn finish_copy(temp: &Path, destination: &Path, result: R<()>) -> R<()> {
    match fs::remove_file(temp) {
        Ok(()) => result,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => result,
        Err(e) => {
            let message = match result {
                Ok(()) => format!(
                    "The copy at {} was created. Save under another name before continuing.",
                    destination.display()
                ),
                Err(reason) => reason,
            };
            Err(format!(
                "{message} Could not remove {}. {e}",
                temp.display()
            ))
        }
    }
}

fn preserve_previous(path: &Path) -> R<()> {
    let mut prior = path.as_os_str().to_owned();
    prior.push(format!(".previous-{}.bak", uid()));
    let previous = PathBuf::from(prior);
    let data = ok(fs::read(path))?;
    verify(ok(fs::File::create_new(&previous))?, &previous, &data)?;
    if ok(fs::read(path))? != data {
        return Err("Destination changed during Save As".into());
    }
    Ok(())
}

fn verify(mut file: fs::File, temp: &Path, data: &[u8]) -> R<()> {
    ok(file.write_all(data))?;
    ok(file.sync_all())?;
    drop(file);
    if ok(fs::read(temp))? != data {
        return Err("Save verification failed".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recovery_keeps_good_backup_and_torn_primary() -> R<()> {
        let cap = capture()?;
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join(uid());
        ok(fs::create_dir_all(&dir))?;
        let primary = dir.join("book.v11");
        let backup = dir.join("book.v11.bak");
        let fresh = dir.join("new.v11");
        let (mut original, editor) = Book::load(&cap, None)?;
        assert!(original.write(&editor, &dir.join("other.BaK")).is_err());
        original.write(&editor, &primary)?;
        let good = ok(fs::read(&primary))?;
        ok(fs::write(&backup, &good))?;
        let torn = [&good[..], &[0u8; 9]].concat();
        ok(fs::write(&primary, &torn))?;
        assert!(Book::load(&cap, Some(primary.clone())).is_err());
        let (mut book, editor) = Book::load(&cap, Some(backup.clone()))?;
        assert!(book.write(&editor, &backup).is_err());
        assert!(book.write(&editor, &primary).is_err());
        assert!(ok(fs::read(&primary))? == torn);
        assert!(ok(fs::read(&backup))? == good);
        let other = dir.join("other.v11");
        ok(fs::write(&other, b"arrived during recovery"))?;
        assert!(book.write(&editor, &other).is_err());
        assert_eq!(ok(fs::read(&other))?.as_slice(), b"arrived during recovery");
        book.write(&editor, &fresh)?;
        assert!(!book.recovering);
        book.optional.insert("optional/probe".into(), vec![1]);
        book.write(&editor, &fresh)?;
        drop(book);
        let (saved, _) = Book::load(&cap, Some(fresh))?;
        assert_eq!(saved.optional["optional/probe"], [1]);
        assert!(ok(fs::read(&backup))? == good);
        assert!(ok(fs::read(&primary))? == torn);
        Ok(())
    }

    #[cfg(windows)]
    #[test]
    fn a_locked_temporary_name_cannot_report_a_finished_recovery() -> R<()> {
        use std::os::windows::fs::OpenOptionsExt;
        let cap = capture()?;
        let dir = std::env::temp_dir().join(uid());
        ok(fs::create_dir(&dir))?;
        let source = dir.join("original.v11");
        let temp = dir.join("recovered.tmp");
        let fresh = dir.join("recovered.v11");
        let (mut book, editor) = Book::load(&cap, None)?;
        book.write(&editor, &source)?;
        let original = ok(fs::read(&source))?;
        verify(ok(fs::File::create_new(&temp))?, &temp, &original)?;
        book.install_copy(&temp, &fresh, true)?;
        // Hold the temporary name open without sharing deletion.
        let lock = ok(fs::OpenOptions::new().read(true).share_mode(1).open(&temp))?;
        let error = finish_copy(&temp, &fresh, Ok(())).unwrap_err();
        assert!(error.contains("was created"));
        assert!(error.contains("recovered.tmp") && error.contains("recovered.v11"));
        assert_eq!(ok(fs::read(&temp))?, original);
        assert_eq!(ok(fs::read(&fresh))?, original);
        drop(lock);
        finish_copy(&temp, &fresh, Ok(()))?;
        assert!(!ok(temp.try_exists())?);
        let (mut restored, editor) = Book::load(&cap, Some(fresh.clone()))?;
        restored.optional.insert("optional/probe".into(), vec![1]);
        restored.write(&editor, &fresh)?;
        drop(restored);
        let (saved, _) = Book::load(&cap, Some(fresh.clone()))?;
        assert_eq!(saved.optional["optional/probe"], [1]);
        assert_eq!(ok(fs::read(fresh.with_extension("v11.bak")))?, original);
        assert_eq!(ok(fs::read(source))?, original);
        Ok(())
    }

    fn previous_edition(dir: &Path, name: &str) -> R<PathBuf> {
        let prefix = format!("{name}.previous-");
        let prior = ok(fs::read_dir(dir))?
            .flatten()
            .find(|entry| entry.file_name().to_string_lossy().starts_with(&prefix))
            .ok_or("Missing prior edition")?;
        Ok(prior.path())
    }

    #[test]
    fn converting_or_replacing_preserves_old_bytes_and_allows_another_save() -> R<()> {
        let cap = capture()?;
        let dir = std::env::temp_dir().join(uid());
        ok(fs::create_dir(&dir))?;
        let legacy = include_bytes!("../../tideline.json");
        let old = [OLD_MAGIC, &fingerprint(legacy), legacy].concat();
        for (i, legacy_open) in [true, false].into_iter().enumerate() {
            let name = format!("edition-{i}.v11");
            let path = dir.join(&name);
            ok(fs::write(&path, &old))?;
            let (mut b, e) = Book::load(&cap, legacy_open.then_some(path.clone()))?;
            b.write(&e, &path)?;
            let first = ok(fs::read(&path))?;
            let archive = previous_edition(&dir, &name)?;
            assert!(ok(fs::read(&archive))? == old);
            b.optional.insert("optional/probe".into(), vec![42]);
            b.write(&e, &path)?;
            drop(b);
            let sibling = path.with_extension("v11.bak");
            assert!(ok(fs::read(&sibling))? == first);
            let change = verity_door::measure::Change {
                name: "span",
                value: "2100",
                actor: "Lab",
            };
            let report = ok(verity_door::measure::review(&path, change, None))?;
            let token = report.split_whitespace().last().ok_or("No confirmation")?;
            ok(verity_door::measure::review(&path, change, Some(token)))?;
            let (reopened, _) = Book::load(&cap, Some(path.clone()))?;
            assert_eq!(reopened.optional["optional/probe"], [42]);
            assert_eq!(
                ok(verity_door::measure::read(&reopened.optional, "span"))?,
                Some(2100)
            );
            let backup = ok(fs::read(&sibling))?;
            ok(fs::write(&path, b"torn"))?;
            let (mut other, editor) = Book::load(&cap, None)?;
            assert!(other.write(&editor, &path).is_err());
            assert_eq!(ok(fs::read(&path))?, b"torn");
            assert!(ok(fs::read(&sibling))? == backup);
            assert!(ok(fs::read(&archive))? == old);
        }
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn alias_of_backup_is_protected() -> R<()> {
        let dir = std::env::temp_dir().join(uid());
        ok(fs::create_dir(&dir))?;
        let target = dir.join("journal.BAK");
        let alias = dir.join("alias.v11");
        ok(fs::write(&target, b"original"))?;
        ok(std::os::unix::fs::symlink(target, &alias))?;
        assert!(backup(&alias)?);
        assert!(destination(&alias).is_err());
        Ok(())
    }
}
