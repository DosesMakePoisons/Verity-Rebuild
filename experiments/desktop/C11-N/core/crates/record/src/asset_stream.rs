//! Reads verified asset chunks from the captured file.
//! Used by: Record asset lookup and callers consuming an original picture or font.
use crate::digest::ASSET_CHUNK;
use crate::digest::Fingerprint;
use crate::fingerprint;
use std::fs::File;
use std::io::{self, BufRead, Cursor, Read, Take};

/// Reads the checked bytes of one original asset, within its selected part.
/// Used by: `Inspection::asset_bytes`, `native_file::assets::read_asset`.
#[derive(Debug)]
pub struct AssetBytes<'a> {
    reader: Take<&'a mut File>,
    remaining: std::vec::IntoIter<Fingerprint>,
    checked: Cursor<Vec<u8>>,
}

impl<'a> AssetBytes<'a> {
    /// Borrow the file at the first body byte. The length keeps the reader out of the next part
    /// and the hashes bind each chunk to the verified copy.
    /// Used by: `Inspection::asset_on`.
    pub(crate) fn new(file: &'a mut File, length: u64, hashes: Vec<Fingerprint>) -> Self {
        Self {
            reader: file.take(length),
            remaining: hashes.into_iter(),
            checked: Cursor::default(),
        }
    }
}

impl Read for AssetBytes<'_> {
    /// Reads bytes from the verified chunk, checking the next chunk before exposing any of it.
    /// Returns zero at the end. A read failure or a changed chunk returns an I/O error.
    /// Used by: the standard library read helpers in `native_file::assets::read_asset`.
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        if out.is_empty() || !self.checked.fill_buf()?.is_empty() {
            return self.checked.read(out);
        }
        let Some(expected) = self.remaining.as_slice().first() else {
            return Ok(0);
        };
        let chunk_length = self.reader.limit().min(crate::wire::to_count(ASSET_CHUNK));
        let mut block = vec![0; usize::try_from(chunk_length).map_err(io::Error::other)?];
        self.reader.read_exact(&mut block)?;
        if fingerprint(&block) != *expected {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "The verified asset bytes changed.",
            ));
        }
        self.remaining.next();
        self.checked = Cursor::new(block);
        self.checked.read(out)
    }
}
