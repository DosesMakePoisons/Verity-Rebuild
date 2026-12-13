//! File operations shared by the local disk and the integration tests' stand-ins.
//! Used by: append and `append_io`.
use crate::RecordError;
use std::{
    fs::File,
    io::{self, Write},
    path::Path,
};

/// Operations on the same locked file throughout a title append.
/// Used by: `append_on` and `append_io::commit`.
pub trait Disk {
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
    /// Used by: `append_io::write_part`.
    fn write(&mut self, file: &mut File, bytes: &[u8]) -> io::Result<usize> {
        file.write(bytes)
    }
    /// Finish all writes, including any change to file length.
    /// # Errors
    /// Returns the sync error.
    /// Used by: `append_io::write_part` and `append_io::rollback`.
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

    /// Open the named file for reading.
    /// # Errors
    /// Returns the system open error.
    /// Used by: `append_io::fresh_reader`.
    fn open_read(&mut self, path: &Path) -> io::Result<File> {
        File::open(path)
    }
}

/// Files on the host operating system.
/// Used by: `append_title` and the tests' stand-ins.
pub struct LocalDisk;
impl Disk for LocalDisk {}
