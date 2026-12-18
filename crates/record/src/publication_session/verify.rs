//! Bounded parallel verification of the sealed journal prefix.
//! Used by magazine saves before either pinned file is extended.
use super::{CHUNK, Verified, changed, fs::File, io, links, verify_region};
use std::{io::Read, path::Path, thread};

use super::extents::Run;
type Pinned<'a> = (&'a mut File, &'a Path, &'a Verified);

fn inspect((file, path, verified): Pinned<'_>, runs: &[Run<'_>]) -> io::Result<u64> {
    let count = verified.check(file, path, runs)?;
    links::single(file, path)?;
    Ok(count)
}

pub(super) fn before_mirror(
    primary: Pinned<'_>,
    backup: Pinned<'_>,
    runs: &[Run<'_>],
) -> io::Result<u64> {
    // Neither file is extended until both pinned names and both contents pass.
    // The primary name is checked again after the mirror has been synced.
    thread::scope(|scope| {
        let job = thread::Builder::new().spawn_scoped(scope, || inspect(primary, runs))?;
        let mirror = inspect(backup, runs)?;
        let original = job.join().map_err(|_| changed())??;
        Ok(original.saturating_add(mirror))
    })
}

pub(super) fn names(primary: Option<(&File, &Path)>, file: &File, path: &Path) -> io::Result<()> {
    let Some((original, name)) = primary else {
        return links::single(file, path);
    };
    thread::scope(|scope| {
        let task = thread::Builder::new().spawn_scoped(scope, || links::single(original, name))?;
        links::single(file, path)?;
        task.join().map_err(|_| changed())?
    })
}

type Seal = [u8; 32];

pub(super) fn blocks(file: &mut File, seals: &[Seal], runs: &[Run<'_>]) -> io::Result<()> {
    let mut cursor = 0;
    let mut buffer = Vec::new();
    for run in runs {
        // A newly committed attachment may still be ahead of the mirror.
        let end = run
            .start
            .checked_add(run.blocks.len())
            .ok_or_else(changed)?;
        if seals.get(..end).is_none() {
            break;
        }
        hashed(file, seals.get(cursor..run.start).ok_or_else(changed)?)?;
        compare(file, run.blocks, &mut buffer)?;
        cursor = end;
    }
    hashed(file, seals.get(cursor..).ok_or_else(changed)?)
}

fn compare(file: &mut File, blocks: &[[u8; CHUNK]], buffer: &mut Vec<u8>) -> io::Result<()> {
    for chunk in blocks.chunks(16) {
        let bytes = chunk.as_flattened();
        buffer.resize(bytes.len(), 0);
        file.read_exact(buffer)?;
        if buffer != bytes {
            return Err(changed());
        }
    }
    Ok(())
}

fn hashed(file: &mut File, seals: &[Seal]) -> io::Result<()> {
    let workers = thread::available_parallelism()
        .map_or(1, usize::from)
        .div_ceil(2)
        .min(12);
    // Reuse one read buffer across batches, even for long histories.
    let mut data = vec![0; seals.len().min(256).saturating_mul(CHUNK)];
    for batch in seals.chunks(256) {
        let bytes = data
            .get_mut(..batch.len().saturating_mul(CHUNK))
            .ok_or_else(changed)?;
        file.read_exact(bytes)?;
        let group = batch.len().div_ceil(workers).max(8);
        parallel(bytes, batch, group)?;
    }
    Ok(())
}

fn parallel(bytes: &[u8], seals: &[Seal], group: usize) -> io::Result<()> {
    thread::scope(|scope| {
        let mut jobs = Vec::new();
        let mut groups = bytes
            .as_chunks::<CHUNK>()
            .0
            .chunks(group)
            .zip(seals.chunks(group));
        let (first, expected) = groups.next().ok_or_else(changed)?;
        for (region, expected) in groups {
            jobs.push(thread::Builder::new().spawn_scoped(scope, move || check(region, expected))?);
        }
        check(first, expected)?;
        for job in jobs {
            job.join().map_err(|_| changed())??;
        }
        Ok(())
    })
}

fn check(bytes: &[[u8; CHUNK]], seals: &[Seal]) -> io::Result<()> {
    for (block, seal) in bytes.iter().zip(seals) {
        verify_region(block, seal)?;
    }
    Ok(())
}

#[cfg(test)]
use super::{Seek, Write, fs, wire};
#[test]
fn first_check_detects_same_length_damage_without_a_timestamp_change() -> io::Result<()> {
    let path = std::env::temp_dir().join(format!(
        "verity-rotation-{}-{:?}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos()
    ));
    let mut file = fs::File::create_new(&path)?;
    let original = vec![42; 6 * CHUNK + 7];
    file.write_all(&original)?;
    file.sync_all()?;
    let mut verified = Verified::new(&file.metadata()?, &original);
    file.seek(io::SeekFrom::Start(wire::to_count(2 * CHUNK)))?;
    file.write_all(&[99])?;
    file.sync_all()?;
    // Model storage returning a wrong byte while metadata stays consistent.
    verified.modified = file.metadata()?.modified().ok();
    assert!(verified.check(&mut file, &path, &[]).is_err());
    drop(file);
    fs::remove_file(path)
}

// Full interior blocks borrow the current attachment. Replaced data and
// boundary blocks must continue to use their original independent seals.
#[test]
fn only_current_complete_blocks_borrow_payloads() -> io::Result<()> {
    use super::{Document, Parts, RecordSession, base, fingerprint};
    let folder = crate::cases::Folder::create("extents")?;
    let path = folder.path();
    let doc = Document::new(crate::cases::start()).map_err(|_| changed())?;
    let payload = |n| Parts::from([("art".into(), vec![n; 3 * CHUNK])]);
    let mut parts = payload(12);
    parts.insert("z".into(), vec![3; 12]);
    let original = base(&doc, &parts)?;
    fs::write(&path, &original)?;
    let mut session = RecordSession::open_magazine(&path, fingerprint(&original))?;
    check_extent(&session, 12)?;
    let (seal, _) = session.save_magazine(&doc, payload(73))?;
    check_extent(&session, 73)?;
    assert_eq!(session.save_magazine(&doc, payload(73))?, (seal, 0));
    drop(session);
    let mut session = RecordSession::open_magazine(&path, seal)?;
    check_extent(&session, 73)?;
    session.replace_magazine_parts(&doc, Parts::from([("art".into(), vec![4])]))?;
    assert!(session.state.extents.runs(&session.state.parts).is_empty());
    let bytes = fs::read(&path)?;
    let stamp = session.file.metadata()?.modified()?;
    session
        .file
        .seek(io::SeekFrom::Start(wire::to_count(CHUNK)))?;
    session.file.write_all(&[99])?;
    session.file.sync_all()?;
    session.file.set_modified(stamp)?;
    assert!(session.save_magazine(&doc, payload(8)).is_err());
    assert_eq!(fs::metadata(path)?.len(), wire::to_count(bytes.len()));
    Ok(())
}

#[cfg(test)]
fn check_extent(session: &super::RecordSession<super::Tip>, value: u8) -> io::Result<()> {
    let runs = session.state.extents.runs(&session.state.parts);
    let [run] = runs.as_slice() else {
        return Err(changed());
    };
    assert_eq!(run.blocks.len(), 2);
    assert!(run.blocks.as_flattened().iter().all(|&b| b == value));
    Ok(())
}
