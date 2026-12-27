//! Append to the current journal or install a verified fresh copy at the chosen path.
use super::Intent;
use crate::book::{Book, Editor, R, ok, recovery};
use std::path::Path;
use verity_record::magazine;

impl Book<'_> {
    pub(super) fn store(&mut self, e: &Editor, path: &Path, intent: Intent) -> R<()> {
        self.check_file_action(e)?;
        self.publish(e)?;
        recovery::destination(path)?;
        let parts = self.magazine_parts(e)?;
        let same = self.disk.path.as_deref() == Some(path);
        if same && (!matches!(intent, Intent::Save) || !self.disk.journal) {
            return Err(recovery::FRESH.into());
        }
        if same && self.disk.journal {
            return self.append_journal(path, parts);
        }
        let data = ok(magazine::base(&self.work.live.document, &parts))?;
        let _original = if matches!(intent, Intent::Rescue) {
            None
        } else {
            self.disk
                .path
                .as_deref()
                .map(|source| self.disk.check_original(source))
                .transpose()?
        };
        self.disk.install(path, &data)?;
        self.mark_saved();
        Ok(())
    }
}
