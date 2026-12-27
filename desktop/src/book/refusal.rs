//! Acceptance records drafts here when the first sync fails. Retry checks
//! each original editor and page before trying again. Pending feedback can
//! read the story name without changing the evidence.
use super::{Book, R, Room, Text, acceptance};
use crate::editing::pending::{Draft, Receipt, Refusal};
use crate::editing::permission::Reason;
use crate::editor::Editor;
use verity_document::{Document, Identity};
use verity_door::story::Stamp;

pub(super) type FailedInput = Refusal<Document, Evidence>;

/// Edits that could not be finished and are waiting for Retry or Undo. Used by Book.
#[derive(Default)]
pub(super) struct Refused {
    /// An edit that stopped partway. Its scope says how much of it was accepted.
    pub(super) resume: Option<Box<acceptance::Stopped>>,
    /// Typing refused at the first check, before any of it was accepted.
    pub(super) failed_input: Option<FailedInput>,
    /// Close has already warned about the waiting edit.
    pub(super) warned_close: bool,
    #[cfg(test)]
    pub(super) interrupted: Option<super::pending::Interruption>,
}

pub(super) struct Evidence {
    id: String,
    revision: u64,
    stamp: Stamp,
    frames: Vec<Room>,
    hosts: Vec<(Identity, String)>,
}

impl Evidence {
    // Read only, for the loss message in pending.
    pub(super) fn story_id(&self) -> &str {
        &self.id
    }

    fn matches(&self, b: &Book, t: &Text, editor: &Editor) -> bool {
        t.id == self.id
            && t.frames == self.frames
            && editor.revision == self.revision
            && editor.matches_draft(&self.stamp)
            && t.frames.len() == self.hosts.len()
            && t.frames
                .iter()
                .zip(&self.hosts)
                .all(|(frame, (host, key))| {
                    b.work.live.slots.get(frame.page) == Some(host)
                        && b.work
                            .doc
                            .pages
                            .get(frame.page)
                            .is_some_and(|p| p.id == *key)
                })
    }
}

impl Book<'_> {
    fn capture_draft(&self, t: &Text, editor: &Editor) -> Draft<Evidence> {
        Draft::new(
            Evidence {
                id: t.id.clone(),
                revision: editor.revision,
                stamp: editor.draft_stamp(),
                frames: t.frames.clone(),
                // The live mapping may itself be missing. Use the editor's
                // original host identities, never a replacement at its index.
                hosts: t
                    .frames
                    .iter()
                    .filter_map(|f| {
                        Some((
                            *editor.slots.get(f.page)?,
                            self.work.doc.pages.get(f.page)?.id.clone(),
                        ))
                    })
                    .collect(),
            },
            editor.draft_words(),
        )
    }
    pub(super) fn remember_refusal(&mut self, e: &Editor, cause: &str) -> Option<Receipt> {
        // A newly constructed manual page is not an editor draft.
        if self.work.live.story_count() != self.work.doc.stories.len() {
            return None;
        }
        let drafts = self
            .changed_editors(e, |t, editor| self.capture_draft(t, editor))
            .collect::<Vec<_>>();
        if drafts.is_empty() {
            return None;
        }
        self.hold_preview(e);
        let refusal = Refusal::new(self.work.live.document.clone(), drafts, cause);
        Some(refusal.install(&mut self.refused.failed_input))
    }

    fn matches_drafts(&self, e: &Editor, expected: &[Draft<Evidence>]) -> bool {
        let mut drafts = expected.iter();
        self.changed_editors(e, |t, editor| {
            drafts
                .next()
                .is_some_and(|d| d.evidence.matches(self, t, editor))
        })
        .all(|same| same)
            && drafts.next().is_none()
    }
    pub(super) fn check_retry(&mut self, e: &Editor) -> R<()> {
        let Some(failed) = self.refused.failed_input.as_ref() else {
            return Err(self.pending_error());
        };
        let result = failed.retry(&self.work.live.document, |expected| {
            self.matches_drafts(e, expected)
        });
        if result == Err(Reason::Changed) {
            self.refused
                .failed_input
                .as_mut()
                .unwrap()
                .note_changed_target();
        }
        result.map_err(|reason| self.explain(reason))
    }
}
