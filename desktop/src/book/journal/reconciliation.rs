//! Decide what an interrupted save left on disk and settle the pending attempt.
use super::{Pending, State};
#[cfg(test)]
use crate::book::regression;
use crate::book::{Book, Editor, Page, R};
use std::io::{self, ErrorKind};
use std::path::Path;
use verity_record::magazine::{self, Attempt, Phase, Resolution};

fn step(phase: Phase) -> &'static str {
    match phase {
        Phase::Check => "Checking the original",
        Phase::Backup => "Checking the backup",
        Phase::MirrorWrite => "Writing the backup",
        Phase::MirrorSync => "Finishing the backup",
        Phase::MirrorRead => "Checking the written backup",
        Phase::Name => "Checking the filename",
        Phase::Write => "Writing the issue",
        Phase::Sync => "Finishing the issue",
        Phase::Read => "Checking the written issue",
    }
}

impl Book<'_> {
    pub(super) fn failed(&mut self, attempt: Attempt, error: io::Error) {
        self.disk.writer = None;
        let freeze = error.kind() == ErrorKind::InvalidData
            || matches!(attempt.phase(), Phase::Sync | Phase::MirrorSync);
        self.disk.storage.pending = Some(Pending {
            cause: format!("{} failed. {error}", step(attempt.phase())),
            pages: if attempt.phase() == Phase::Read {
                self.doc.pages.clone()
            } else {
                Vec::new()
            },
            attempt,
            state: State::Inspect,
        });
        if freeze {
            self.disk.storage.freeze();
        }
    }

    // The pending value belongs to this opening. Take it exactly once. No
    // asynchronous result can be supplied by another Book or a previous Save.
    fn reconcile_save(
        &mut self,
        path: &Path,
        finish: bool,
        requested: bool,
    ) -> R<Option<Vec<Page>>> {
        #[cfg(test)]
        regression::page_baseline::pending::storage_entry();
        let Some(mut pending) = self.disk.storage.pending.take() else {
            return Ok(None);
        };
        if pending.state == State::Frozen || (pending.state == State::Incomplete && !finish) {
            self.disk.storage.pending = Some(pending);
            return Err(self.disk.storage.message());
        }
        self.disk.writer = None;
        let result = self
            .disk
            .storage
            .pins(path)
            .and_then(|pins| pins.inspect(&pending.attempt, finish));
        match result {
            Ok(Resolution::Retry(writer)) if requested => {
                self.disk.writer = Some(writer);
                Ok(None)
            }
            Ok(Resolution::Retry(_)) => {
                pending.state = State::Retry;
                self.disk.storage.pending = Some(pending);
                Ok(None)
            }
            Ok(Resolution::Saved(writer)) => {
                let (length, hash) = pending
                    .attempt
                    .intended()
                    .ok_or("Missing intended journal generation")?;
                self.disk.writer = Some(writer);
                self.disk.last_bytes = usize::try_from(length - self.disk.storage.length)
                    .map_err(|e| e.to_string())?;
                self.disk.hash = hash;
                self.disk.storage.length = length;
                self.disk.storage.notice = Some(format!(
                    "Save reported a problem. We checked the issue and its history. The save finished. {}",
                    pending.cause
                ));
                Ok(Some(pending.pages))
            }
            Ok(Resolution::Incomplete) => {
                pending.state = State::Incomplete;
                self.disk.storage.pending = Some(pending);
                Err(self.disk.storage.message())
            }
            Ok(Resolution::Finished) => {
                self.disk.storage.notice = Some(
                    "Backup finished. Your changes are still open. Save again to write them."
                        .into(),
                );
                pending.state = State::Retry;
                // The mirror is now complete, so retire the interrupted prefix.
                pending.attempt = Attempt::new(self.disk.storage.length, self.disk.hash);
                self.disk.storage.pending = Some(pending);
                Ok(None)
            }
            Err(e) => {
                let freeze = e.kind() == ErrorKind::InvalidData;
                pending.state = State::Inspect;
                self.disk.storage.pending = Some(pending);
                self.disk.storage.freeze_if(freeze);
                Err(format!(
                    "{} File check failed. {e}",
                    self.disk.storage.message()
                ))
            }
        }
    }

    pub(in crate::book) fn finish_backup(&mut self, e: &Editor) -> R<()> {
        self.settle_before_change(e)?;
        if !self.disk.storage.incomplete() {
            return Err(self.disk.storage.message());
        }
        let path = self.disk.path.clone().ok_or("Missing original")?;
        self.reconcile_save(&path, true, true).map(drop)
    }

    pub(super) fn after_refusal(&mut self, path: &Path) -> R<()> {
        if self.reconcile_save(path, false, false)?.is_some() {
            self.mark_saved();
            return Ok(());
        }
        // The base was intact. Do not silently attempt the write again.
        Err(self.disk.storage.message())
    }

    pub(super) fn confirm_previous(&mut self, path: &Path, parts: &magazine::Parts) -> R<bool> {
        let Some(pages) = self.reconcile_save(path, false, true)? else {
            return Ok(false);
        };
        self.saved_pages = pages;
        let writer = self.disk.writer.as_ref().ok_or("Missing verified writer")?;
        if writer.matches_magazine(&self.live.document, parts) {
            self.mark_saved();
            return Ok(true);
        }
        // The old revision landed while more work was accepted.
        self.history_dirty = true;
        self.dirty = true;
        Ok(false)
    }
}
