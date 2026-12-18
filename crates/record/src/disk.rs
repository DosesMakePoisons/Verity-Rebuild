//! File operations shared by the local disk and the tests' stand-ins.
//! Used by: inspection, append, publication and recovery.
use crate::RecordError;
use crate::write::staging::{Cleanup, Temporary};
use std::{
    fs::File,
    io::{self, Read, Seek, Write},
    path::Path,
};

/// Storage operations on the original handles for inspection, creation and append.
/// Used by: `inspect::open_on`, `append::append_on` and `write::create_on`.
pub(crate) trait Disk {
    /// Open and claim the existing file for one writer.
    /// # Errors
    /// Returns the original open or lock refusal.
    /// Used by: `append_on`.
    fn lock(&mut self, path: &Path) -> Result<File, RecordError> {
        crate::append_io::open_locked(path)
    }

    /// Measure the file before appending.
    /// # Errors
    /// Returns the metadata error.
    /// Used by: `append_io::commit`.
    fn length(&mut self, file: &mut File) -> io::Result<u64> {
        Ok(file.metadata()?.len())
    }

    /// Write one prefix and report the actual byte count.
    /// # Errors
    /// Returns the underlying write error.
    /// Used by: `append_io::write_part`, `Publication::publish`.
    fn write(&mut self, file: &mut File, bytes: &[u8]) -> io::Result<usize> {
        file.write(bytes)
    }

    /// Finish all writes, including any change to file length.
    /// # Errors
    /// Returns the sync error.
    /// Used by: `append_io::write_part`, `append_io::rollback`, `Publication::publish`.
    fn finish(&mut self, file: &File) -> io::Result<()> {
        file.sync_all()
    }

    /// Remove the verified tail.
    /// # Errors
    /// Returns the truncate error.
    /// Used by: `append_io::rollback`.
    fn truncate(&mut self, file: &File, start: u64) -> io::Result<()> {
        file.set_len(start)
    }

    /// Claim a fresh staging file in the destination directory.
    /// Used by: `Publication::publish`.
    fn stage(&mut self, path: &Path) -> io::Result<Temporary> {
        Temporary::new(path)
    }

    /// Publish without replacing the winner of a race.
    /// Used by: `Publication::publish`.
    fn link(&mut self, temporary: &Temporary, path: &Path) -> io::Result<()> {
        temporary.link(path)
    }

    /// Inspect the target itself after an ambiguous publication result.
    /// Used by: `Publication::failed_link`.
    fn lookup(&mut self, path: &Path) -> io::Result<std::fs::Metadata> {
        std::fs::symlink_metadata(path)
    }

    /// Release the staging handle before checking the directory.
    /// Used by: `Temporary::finish`.
    fn close(&mut self, file: File) -> io::Result<()> {
        drop(file);
        Ok(())
    }

    /// Verify removal of the temporary name or finish the anonymous file's directory.
    /// Used by: `Temporary::finish`.
    fn confirm(&mut self, cleanup: Cleanup) -> io::Result<Option<std::path::PathBuf>> {
        cleanup.confirm()
    }

    /// Borrow the original handle at its current position for a scan or asset check.
    /// Used by: `inspect_handle`, `Inspection::asset_on`.
    fn reader<'a>(&'a mut self, file: &'a mut File) -> impl Read + Seek + 'a {
        file
    }

    /// Open the named file for reading.
    /// # Errors
    /// Returns the system open error.
    /// Used by: `inspect::open_on` and `append_io::fresh_reader`.
    fn open_read(&mut self, path: &Path) -> io::Result<File> {
        File::open(path)
    }
}

/// Files on the host operating system.
/// Used by: `open_file`, `append_title`, `create_new` and tests.
pub(crate) struct LocalDisk;
impl Disk for LocalDisk {}

/// Retry interrupted writes and count the bytes accepted by the write calls.
/// The count alone gives no assurance of durability.
/// Used by: `append_io::write_part`, `Publication::publish`.
pub(crate) fn write_bytes(
    bytes: &[u8],
    count: &mut usize,
    mut write: impl FnMut(&[u8]) -> io::Result<usize>,
) -> io::Result<()> {
    loop {
        let remaining = bytes
            .get(*count..)
            .ok_or_else(|| io::Error::other("Invalid write offset."))?;
        if remaining.is_empty() {
            break;
        }
        let result = write(remaining);
        if let Err(error) = &result
            && matches!(error.kind(), io::ErrorKind::Interrupted)
        {
            continue;
        }
        let written = result?;
        if written == 0 {
            return Err(io::ErrorKind::WriteZero.into());
        }
        if written > remaining.len() {
            return Err(io::ErrorKind::InvalidData.into());
        }
        *count = count
            .checked_add(written)
            .ok_or_else(|| io::Error::other("Invalid write count."))?;
    }
    Ok(())
}
