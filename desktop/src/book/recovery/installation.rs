//! Install a verified copy under a free name and hold it until Book adopts the revision.
use super::{FRESH, Folder, Identity, TAKEN, identity, link_error, sibling};
#[cfg(test)]
use super::{
    before_install,
    failures::{Step, before, delayed::inspection},
};
use crate::book::{R, ok, uid};
use std::fs;
use std::io::{Read, Seek, Write};
use std::os::windows::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::time::Duration;
use verity_record::magazine;
use winapi_util::file::information;

const DELETE_ON_CLOSE: u32 = 0x0400_0000;
const OPEN_REPARSE: u32 = 0x0020_0000;
const STALE: &str = "The file changed while saving. Keep this issue open and choose another name.";
const REMAIN: &str = "The temporary name may remain.";
// Windows ERROR_DELETE_PENDING: the name still exists while its removal waits.
const DELETE_PENDING: i32 = 303;
// Pauses in milliseconds between observations of a still visible temporary name.
const SETTLE: [u64; 6] = [1, 2, 4, 8, 16, 32];

fn absent(path: &Path, reason: &str) -> R<()> {
    match fs::symlink_metadata(path) {
        Ok(_) => Err(reason.into()),
        Err(e) if e.raw_os_error() == Some(2) => Ok(()),
        Err(e) if e.raw_os_error() == Some(5) => Err(link_error(e)),
        Err(e) => Err(e.to_string()),
    }
}

// The temporary name of a linked copy can stay visible, delete-pending, while
// another reader such as a scanner holds it. Only this observation is repeated,
// briefly, and the name is never opened or removed. Anything but a real absence
// refuses: an error, a lasting delay or an occupant that is not a plain file of
// the written size. Used by confirm.
fn released(temp: &Path, size: usize) -> R<()> {
    let size = u64::try_from(size).ok();
    for attempt in 0..=SETTLE.len() {
        #[cfg(test)]
        inspection(temp);
        match fs::symlink_metadata(temp) {
            Err(e) if e.raw_os_error() == Some(2) => return Ok(()),
            Err(e) if e.raw_os_error() == Some(5) => return Err(link_error(e)),
            Err(e) if e.raw_os_error() != Some(DELETE_PENDING) => return Err(e.to_string()),
            Ok(m) if !m.is_file() || Some(m.len()) != size => break,
            _ => {}
        }
        if let Some(&ms) = SETTLE.get(attempt) {
            std::thread::sleep(Duration::from_millis(ms));
        }
    }
    Err(REMAIN.into())
}

pub(super) fn claim(parent: &Path) -> R<(PathBuf, fs::File)> {
    for _ in 0..8 {
        let name = parent.join(format!(".verity-{}.tmp", uid()));
        let file = fs::File::options()
            .read(true)
            .write(true)
            .create_new(true)
            .share_mode(1)
            .custom_flags(DELETE_ON_CLOSE)
            .open(&name);
        match file {
            Ok(file) => return Ok((name, file)),
            Err(e) if e.raw_os_error() == Some(80) => {}
            Err(e) => return Err(e.to_string()),
        }
    }
    Err("No unused temporary name is available.".into())
}

fn verify(file: &mut fs::File, expected: &[u8]) -> R<()> {
    ok(file.rewind())?;
    let mut observed = Vec::new();
    ok(file.read_to_end(&mut observed))?;
    if observed != expected {
        return Err(STALE.into());
    }
    ok(magazine::read(&observed))?;
    Ok(())
}

// Retain the final handle and folder until Book has adopted the verified revision.
pub(in crate::book) struct Installation {
    _folder: Folder,
    _file: fs::File,
    pub(in crate::book) id: Identity,
}

pub(super) fn confirm(
    folder: Folder,
    path: &Path,
    stage: (&Path, Identity),
    data: &[u8],
) -> R<Installation> {
    let (temp, id) = stage;
    #[cfg(test)]
    before(Step::Inspect)?;
    released(temp, data.len())?;
    let mut file = ok(fs::File::options()
        .read(true)
        .share_mode(1)
        .custom_flags(OPEN_REPARSE)
        .open(path))?;
    if identity(&file)? != id || ok(information(&file))?.number_of_links() != 1 {
        return Err(STALE.into());
    }
    verify(&mut file, data)?;
    #[cfg(test)]
    before(Step::Directory)?;
    folder.finish()?;
    #[cfg(test)]
    before(Step::Adopt)?;
    absent(&sibling(path), FRESH)?;
    Ok(Installation {
        _folder: folder,
        _file: file,
        id,
    })
}

pub(in crate::book) fn install(path: &Path, data: &[u8]) -> R<Installation> {
    #[cfg(test)]
    crate::book::regression::page_baseline::pending::storage_entry();
    let absolute = ok(std::path::absolute(path))?;
    let path = absolute.as_path();
    let folder = Folder::hold(path)?;
    absent(path, TAKEN)?;
    absent(&sibling(path), FRESH)?;
    #[cfg(test)]
    before(Step::Claim)?;
    let (temp, mut file) = claim(path.parent().ok_or(FRESH)?)?;
    let id = identity(&file)?;
    #[cfg(test)]
    before(Step::Write)?;
    #[cfg(all(test, feature = "journal-tests"))]
    crate::book::regression::page_baseline::pending::install_write();
    ok(file.write_all(data))?;
    #[cfg(test)]
    before(Step::Flush)?;
    ok(file.sync_all())?;
    #[cfg(test)]
    before(Step::Read)?;
    verify(&mut file, data)?;
    folder.check()?;
    absent(&sibling(path), FRESH)?;
    #[cfg(test)]
    before_install(path);
    // No branch may rename over an occupant. A collision is decided here,
    // even when the chooser and all previous checks saw a free name.
    #[cfg(test)]
    before(Step::Link)?;
    fs::hard_link(&temp, path).map_err(link_error)?;
    #[cfg(test)]
    before(Step::Linked)?;
    // Bridge cleanup with a live reference to the new name. Until the
    // restrictive handle in confirm takes over, the file ID cannot be recycled.
    let check = || -> R<Installation> {
        let witness = ok(fs::File::options()
            .read(true)
            .custom_flags(OPEN_REPARSE)
            .open(path))?;
        if identity(&witness)? != id {
            return Err(STALE.into());
        }
        drop(file);
        confirm(folder, path, (&temp, id), data)
    };
    check().map_err(|e|format!(
        "A copy was created at {} but could not be confirmed. Keep your work open and save under another name. Check {}. {e}",
        path.display(),temp.display()
    ))
}
