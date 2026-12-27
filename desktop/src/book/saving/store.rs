//! Append to the current journal or install a verified fresh copy at the chosen path.
use super::Intent;
use crate::book::{Book, Editor, R, journal, ok, recovery};
use std::path::Path;
use verity_record::{fingerprint, magazine};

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
        let data = ok(magazine::base(&self.live.document, &parts))?;
        let hash = fingerprint(&data);
        let _original = if matches!(intent, Intent::Rescue) {
            None
        } else {
            self.disk
                .path
                .as_deref()
                .map(|source| self.disk.check_original(source))
                .transpose()?
        };
        let installation = recovery::install(path, &data)?;
        let storage =
            journal::Storage::installed(path, installation.id, data.len()).map_err(|e| {
                format!(
                    "A copy was created at {} but cannot be protected. Keep your work open. {e}",
                    path.display()
                )
            })?;
        let rescue = self.disk.storage.rescue();
        self.disk.storage = storage;
        if rescue {
            self.disk.storage.notice =
                Some("Saved a new copy. The original still needs checking.".into());
        }
        self.disk.recovering = false;
        self.disk.writer = None;
        self.disk.journal = true;
        self.disk.last_bytes = data.len();
        self.mark_saved();
        self.disk.hash = hash;
        self.disk.identity = Some(installation.id);
        self.disk.path = Some(path.into());
        Ok(())
    }
}
