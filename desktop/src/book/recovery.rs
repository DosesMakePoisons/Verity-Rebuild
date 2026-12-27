//! Keep the recovered generation intact until a fresh publication has been installed.
use super::*;

#[cfg(test)]
type InstallProbe = Box<dyn FnOnce(&Path)>;

#[cfg(test)]
thread_local! {
    static BEFORE_INSTALL: std::cell::RefCell<Option<InstallProbe>> = const { std::cell::RefCell::new(None) };
}

#[cfg(test)]
pub(super) fn at_install(action: impl FnOnce(&Path) + 'static) {
    BEFORE_INSTALL.with(|slot| assert!(slot.replace(Some(Box::new(action))).is_none()));
}

#[cfg(test)]
fn before_install(path: &Path) {
    if let Some(action) = BEFORE_INSTALL.with(std::cell::RefCell::take) {
        action(path);
    }
}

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
        Err(e) if e.raw_os_error() == Some(5) => Err(link_error(e)),
        Err(e) => Err(e.to_string()),
    }
}

pub(super) fn destination(path: &Path) -> R<()> {
    if path
        .file_name()
        .and_then(|s| s.to_str())
        .is_none_or(|s| s.ends_with([' ', '.']) || s.contains(':'))
        || backup(path)?
    {
        return Err(FRESH.into());
    }
    Ok(())
}

mod directory;
#[cfg(test)]
mod failures;
mod installation;
pub(super) use directory::Folder;
pub(super) use directory::{Identity, identity};
pub(super) use installation::{Installation, install};
#[cfg(test)]
use installation::{claim, confirm};
#[cfg(test)]
use std::io::Read;
#[cfg(test)]
use winapi_util::file::information;

const TAKEN: &str = "That filename is taken. Choose another name.";

pub(super) fn sibling(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(".bak");
    PathBuf::from(name)
}

fn link_error(error: std::io::Error) -> String {
    if error.raw_os_error() == Some(183) {
        format!("{TAKEN} {error}")
    } else {
        format!(
            "Cannot confirm the new file. Keep this issue open and check the destination. {error}"
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn denied_link_does_not_claim_that_someone_took_the_name() {
        let denied = link_error(std::io::Error::from_raw_os_error(5));
        assert!(!denied.contains("taken") && denied.contains("os error 5"));
        let taken = link_error(std::io::Error::from_raw_os_error(183));
        assert!(taken.contains("taken") && taken.contains("os error 183"));
    }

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
        assert!(!book.disk.recovering);
        book.work.optional.insert("optional/probe".into(), vec![1]);
        book.write(&editor, &fresh)?;
        drop(book);
        let (saved, _) = Book::load(&cap, Some(fresh))?;
        assert_eq!(saved.work.optional["optional/probe"], [1]);
        assert!(ok(fs::read(&backup))? == good);
        assert!(ok(fs::read(&primary))? == torn);
        Ok(())
    }

    #[cfg(windows)]
    #[test]
    fn a_locked_temporary_name_cannot_report_a_finished_recovery() -> R<()> {
        let cap = capture()?;
        let dir = std::env::temp_dir().join(uid());
        ok(fs::create_dir(&dir))?;
        let source = dir.join("original.v11");
        let fresh = dir.join("recovered.v11");
        let (mut book, editor) = Book::load(&cap, None)?;
        book.write(&editor, &source)?;
        let original = ok(fs::read(&source))?;
        let held = std::rc::Rc::new(std::cell::RefCell::new(None));
        let scanner = held.clone();
        at_install(move |path| {
            let temp = fs::read_dir(path.parent().unwrap())
                .unwrap()
                .flatten()
                .map(|item| item.path())
                .find(|name| name.extension().is_some_and(|s| s == "tmp"))
                .unwrap();
            let lock = fs::File::open(&temp).unwrap();
            *scanner.borrow_mut() = Some((lock, temp));
        });
        let error = book.write(&editor, &fresh).unwrap_err();
        let (lock, temp) = held.borrow_mut().take().unwrap();
        assert!(
            error.contains("was created") && error.contains("recovered.v11"),
            "{error}"
        );
        assert_eq!(book.disk.path.as_ref(), Some(&source));
        drop(lock);
        assert!(!ok(temp.try_exists())?);
        assert_eq!(ok(fs::read(&fresh))?, original);
        let (mut restored, editor) = Book::load(&cap, Some(fresh.clone()))?;
        restored
            .work
            .optional
            .insert("optional/probe".into(), vec![1]);
        restored.write(&editor, &fresh)?;
        drop(restored);
        let (saved, _) = Book::load(&cap, Some(fresh.clone()))?;
        assert_eq!(saved.work.optional["optional/probe"], [1]);
        assert_eq!(ok(fs::read(fresh.with_extension("v11.bak")))?, original);
        assert_eq!(ok(fs::read(source))?, original);
        Ok(())
    }

    #[test]
    fn conversion_requires_a_free_name_and_preserves_the_original() -> R<()> {
        let cap = capture()?;
        let dir = std::env::temp_dir().join(uid());
        ok(fs::create_dir(&dir))?;
        let legacy = include_bytes!("../../tideline.json");
        let old = [OLD_MAGIC, &fingerprint(legacy), legacy].concat();
        for (i, legacy_open) in [true, false].into_iter().enumerate() {
            let name = format!("edition-{i}.v11");
            let archive = dir.join(&name);
            ok(fs::write(&archive, &old))?;
            let (mut b, e) = Book::load(&cap, legacy_open.then_some(archive.clone()))?;
            assert!(b.write(&e, &archive).is_err());
            let path = dir.join(format!("copy-{name}"));
            b.write(&e, &path)?;
            let first = ok(fs::read(&path))?;
            assert!(ok(fs::read(&archive))? == old);
            b.work.optional.insert("optional/probe".into(), vec![42]);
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
            assert_eq!(reopened.work.optional["optional/probe"], [42]);
            assert_eq!(
                ok(verity_door::measure::read(&reopened.work.optional, "span"))?,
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
