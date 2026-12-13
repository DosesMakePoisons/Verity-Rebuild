//! File operations shared by the local disk and the integration tests' stand-ins.
//! Used by: append and `append_io`.
#![cfg_attr(
    not(feature = "io-fault-tests"),
    allow(
        unreachable_pub,
        reason = "Only integration tests need to provide a different disk."
    )
)]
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
}

/// Files on the host operating system.
/// Used by: `append_title` and the tests' stand-ins.
pub struct LocalDisk;
impl Disk for LocalDisk {}
