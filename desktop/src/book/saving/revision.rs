//! Check the original file against the opened revision and mark verified work saved.
use crate::book::{Book, R, journal::IssueFile, ok, opening, recovery};
use std::fs;
use std::path::Path;
use verity_record::fingerprint;

impl Book<'_> {
    pub(in crate::book) fn mark_saved(&mut self) {
        self.changes.dirty = false;
        self.changes.history_dirty = false;
        self.changes.saved_pages = self.work.doc.pages.clone();
    }
}

impl IssueFile {
    pub(super) fn check_original(&self, path: &Path) -> R<fs::File> {
        use std::io::Read;
        use std::os::windows::fs::OpenOptionsExt;
        // A retained Record writer already denies competing writes and removals.
        let share = if self.writer.is_some() { 3 } else { 1 };
        let mut file = ok(fs::File::options().read(true).share_mode(share).open(path))?;
        let mut disk = Vec::new();
        ok(file.read_to_end(&mut disk))?;
        if Some(recovery::identity(&file)?) != self.identity
            || fingerprint(opening::reader::file_body(&disk)?) != self.hash
        {
            return Err(
                "The publication changed on disk. Keep your work open and check the original."
                    .into(),
            );
        }
        Ok(file)
    }
}
