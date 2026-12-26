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
        let same = self.file.as_deref() == Some(path);
        if same && (!matches!(intent, Intent::Save) || !self.journal) {
            return Err(recovery::FRESH.into());
        }
        if same && self.journal {
            return self.append_journal(path, parts);
        }
        let data = ok(magazine::base(&self.live.document, &parts))?;
        let hash = fingerprint(&data);
        let _original = if matches!(intent, Intent::Rescue) {
            None
        } else {
            self.file
                .as_deref()
                .map(|source| self.check_original(source))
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
        let rescue = self.storage.rescue();
        self.storage = storage;
        if rescue {
            self.storage.notice =
                Some("Saved a new copy. The original still needs checking.".into());
        }
        self.recovering = false;
        self.writer = None;
        self.journal = true;
        self.last_bytes = data.len();
        self.mark_saved();
        self.disk_hash = hash;
        self.file_identity = Some(installation.id);
        self.file = Some(path.into());
        Ok(())
    }
}
