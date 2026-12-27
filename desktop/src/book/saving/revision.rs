//! Check the original file against the opened revision and mark verified work saved.
use crate::book::{Book, R, ok, opening, recovery};
use std::fs;
use std::path::Path;
use verity_record::fingerprint;

impl Book<'_> {
    pub(in crate::book) fn mark_saved(&mut self) {
        self.dirty = false;
        self.history_dirty = false;
        self.saved_pages = self.doc.pages.clone();
    }

    pub(super) fn check_original(&self, path: &Path) -> R<fs::File> {
        use std::io::Read;
        use std::os::windows::fs::OpenOptionsExt;
        // A retained Record writer already denies competing writes and removals.
        let share = if self.disk.writer.is_some() { 3 } else { 1 };
        let mut file = ok(fs::File::options().read(true).share_mode(share).open(path))?;
        let mut disk = Vec::new();
        ok(file.read_to_end(&mut disk))?;
        if Some(recovery::identity(&file)?) != self.disk.identity
            || fingerprint(opening::reader::file_body(&disk)?) != self.disk.hash
        {
            return Err(
                "The publication changed on disk. Keep your work open and check the original."
                    .into(),
            );
        }
        Ok(file)
    }
}
