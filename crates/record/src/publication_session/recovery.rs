//! Explicit journal repair and read-only recovery.
//! Used by the Record recovery tests with independently retained receipts.
use super::{Document, Parts, RecordSession, Seed, changed, fingerprint, io, read, seed_backup};
use std::path::Path;

/// Complete a known interrupted backup from a freshly verified primary.
/// The caller must establish ownership, even for an empty backup. A missing backup
/// is created. Existing bytes must be an exact prefix. Nothing is truncated.
/// # Errors
/// Refuses stale receipts, detected hard links, backup symlinks, conflicting writers
/// and divergent backups. The primary path may follow a symbolic link.
pub fn resume_backup(path: &Path, expected: [u8; 32]) -> io::Result<()> {
    let session = RecordSession::open_magazine(path, expected)?;
    super::links::single(&session.file, path)?;
    let mut name = path.as_os_str().to_owned();
    name.push(".bak");
    let mut attempt = super::Attempt::new(session.state.verified.length, expected);
    seed_backup(
        Path::new(&name),
        &session.state.pending,
        Seed::Resume,
        (&mut attempt, &mut |_, _| Ok(())),
    )?;
    Ok(())
}

/// Recover the exact committed snapshot identified by its byte length and file seal.
/// Supply the trusted total length and full digest for the intended generation.
/// Either stream can supply the prefix if the other retains the complete suffix.
/// Neither input changes. The caller chooses which receipt to recover.
/// # Errors
/// Refuses incomplete evidence or a snapshot that fails production replay.
pub fn recover(
    primary: &[u8],
    backup: &[u8],
    length: usize,
    expected: [u8; 32],
) -> io::Result<(Document, Parts)> {
    for bytes in [primary, backup] {
        if let Some(candidate) = bytes.get(..length)
            && fingerprint(candidate) == expected
        {
            return read(candidate);
        }
    }
    // A truncated primary can still repair the beginning of a damaged backup.
    for (head, tail) in [(backup, primary), (primary, backup)] {
        let Some(committed) = tail.get(..length) else {
            continue;
        };
        if let Some(snapshot) = repair_prefix(committed, head, expected) {
            return snapshot;
        }
    }
    Err(changed())
}

fn repair_prefix(
    committed: &[u8],
    head: &[u8],
    expected: [u8; 32],
) -> Option<io::Result<(Document, Parts)>> {
    // Complete candidates were checked before attempting a splice.
    let prefix = if let Some(whole) = head.get(..committed.len()) {
        whole
    } else {
        if let Some(snapshot) = combine(committed, head, expected) {
            return Some(snapshot);
        }
        head
    };
    // A torn write can leave garbage after the last sealed generation.
    combine(committed, shorter_prefix(prefix)?, expected)
}

fn combine(
    committed: &[u8],
    prefix: &[u8],
    expected: [u8; 32],
) -> Option<io::Result<(Document, Parts)>> {
    let candidate = [prefix, committed.get(prefix.len()..)?].concat();
    (fingerprint(&candidate) == expected).then(|| read(&candidate))
}

// An intact stream offers no shorter boundary after a torn write.
fn shorter_prefix(bytes: &[u8]) -> Option<&[u8]> {
    let mut rest = bytes.strip_prefix(super::MAGIC)?;
    let mut prior = [0; 32];
    while let Ok((_, current, next)) = super::frame(rest, prior) {
        prior = current;
        rest = next;
    }
    if rest.is_empty() {
        return None;
    }
    bytes.get(..bytes.len().checked_sub(rest.len())?)
}

#[cfg(test)]
mod tests {
    use super::super::{CHUNK, Seek, Write, base, fs, wire};
    use super::*;
    #[test]
    fn an_invalid_mirror_suffix_offers_another_candidate() -> io::Result<()> {
        let doc = Document::new(crate::cases::start()).map_err(|_| changed())?;
        let intact = base(&doc, &Parts::new())?;
        assert_eq!(shorter_prefix(&intact), None);
        assert_eq!(shorter_prefix(&[]), None);
        assert_eq!(shorter_prefix(b"wrong magic"), None);
        let torn = [intact.as_slice(), &[255; 8]].concat();
        assert_eq!(shorter_prefix(&torn), Some(intact.as_slice()));
        Ok(())
    }

    #[test]
    fn damaged_middle_block_refuses_the_first_save() -> io::Result<()> {
        let folder = crate::cases::Folder::create("damage")?;
        let path = folder.path();
        let doc = Document::new(crate::cases::start()).map_err(|_| changed())?;
        let original = base(&doc, &Parts::from([("opaque".into(), vec![42; 6 * CHUNK])]))?;
        fs::write(&path, &original)?;
        let mut session = RecordSession::open_magazine(&path, fingerprint(&original))?;
        let stamp = session.file.metadata()?.modified()?;
        session
            .file
            .seek(io::SeekFrom::Start(wire::to_count(2 * CHUNK)))?;
        session.file.write_all(&[99])?;
        session.file.sync_all()?;
        session.file.set_modified(stamp)?;
        assert_eq!(session.file.metadata()?.modified()?, stamp);
        let result = session.save_magazine(&doc, Parts::from([("change".into(), vec![1])]));
        drop(session);
        assert!(!folder.0.join("project.verity.bak").try_exists()?);
        assert!(result.is_err());
        Ok(())
    }

    fn damage(file: &mut fs::File) -> io::Result<()> {
        let stamp = file.metadata()?.modified()?;
        file.seek(io::SeekFrom::Start(wire::to_count(15 * CHUNK)))?;
        file.write_all(&[99])?;
        file.sync_all()?;
        file.set_modified(stamp)?;
        assert_eq!(file.metadata()?.modified()?, stamp);
        Ok(())
    }

    #[test]
    fn repeat_save_checks_both_files_even_when_damage_matches() -> io::Result<()> {
        let doc = Document::new(crate::cases::start()).map_err(|_| changed())?;
        let original = base(
            &doc,
            &Parts::from([("opaque".into(), vec![42; 16 * CHUNK])]),
        )?;
        for (primary, mirror) in [(false, true), (true, false), (true, true)] {
            damaged_pair(&doc, &original, primary, mirror)?;
        }
        Ok(())
    }

    fn damaged_pair(
        doc: &Document,
        original: &[u8],
        primary: bool,
        mirror: bool,
    ) -> io::Result<()> {
        let update = |n| Parts::from([("note".into(), vec![n])]);
        let folder = crate::cases::Folder::create("repeat")?;
        let path = folder.path();
        let backup = folder.0.join("project.verity.bak");
        fs::write(&path, original)?;
        let mut session = RecordSession::open_magazine(&path, fingerprint(original))?;
        let (seal, _) = session.save_magazine(doc, update(1))?;
        let saved = fs::read(&path)?;
        if primary {
            damage(&mut session.file)?;
            assert!(session.save_magazine(doc, update(1)).is_err());
        }
        if mirror {
            let (file, _) = session.state.backup.as_mut().ok_or_else(changed)?;
            damage(file)?;
        }
        let before = fs::read(&path)?;
        let sibling = fs::read(&backup)?;
        assert!(session.save_magazine(doc, update(2)).is_err());
        assert_eq!(fs::read(&path)?, before);
        assert_eq!(fs::read(&backup)?, sibling);
        let result = recover(&before, &sibling, saved.len(), seal);
        if primary && mirror {
            assert!(result.is_err());
        } else {
            assert_eq!(result?, read(&saved)?);
        }
        Ok(())
    }
    #[test]
    fn repair_refuses_aliased_sources_and_destinations() -> io::Result<()> {
        let folder = crate::cases::Folder::create("repair-alias")?;
        let path = folder.path();
        let backup = folder.0.join("project.verity.bak");
        let alias = folder.0.join("retained");
        let doc = Document::new(crate::cases::start()).map_err(|_| changed())?;
        let original = base(&doc, &Parts::new())?;
        let seal = fingerprint(&original);
        fs::write(&path, &original)?;
        fs::hard_link(&path, &alias)?;
        assert!(resume_backup(&path, seal).is_err());
        assert!(!backup.try_exists()?);
        fs::write(&backup, super::super::MAGIC)?;
        assert!(resume_backup(&path, seal).is_err());
        assert_eq!(fs::read(&backup)?, super::super::MAGIC);
        fs::remove_file(&alias)?;
        fs::hard_link(&backup, &alias)?;
        assert!(resume_backup(&path, seal).is_err());
        assert_eq!(fs::read(&alias)?, super::super::MAGIC);
        assert_eq!(fs::read(&path)?, original);
        Ok(())
    }
}
