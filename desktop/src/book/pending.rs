//! Pending edit feedback for page commands, copy and close. Permission and
//! refusal checks share the scan of changed editors. The refusal module keeps
//! the evidence for a failed first sync.
use super::{Book, R, Text, pages};
use crate::editing::pending::Composition;
#[cfg(test)]
use crate::editing::pending::{Draft, Scope};
use crate::editor::Editor;

mod access;

impl Book<'_> {
    // Shared by the draft evidence in refusal, the work query in access and
    // the test interruption below.
    pub(super) fn changed_editors<T>(
        &self,
        active: &Editor,
        mut inspect: impl FnMut(&Text, &Editor) -> T,
    ) -> impl Iterator<Item = T> {
        self.work
            .doc
            .stories
            .iter()
            .zip(&self.editors)
            .filter(move |(t, slot)| {
                self.work
                    .live
                    .edited(&t.id, slot.as_ref().map_or(active.revision, |e| e.revision))
            })
            .map(move |(t, slot)| match slot {
                Some(editor) => inspect(t, editor),
                None => inspect(t, active),
            })
    }

    pub(in crate::book) fn loss_message(&self) -> String {
        let mut message = format!(
            "Leaving loses all unsaved text, artwork, pages and history, including earlier accepted changes. No backup will be finished.\r\n{}",
            self.pending_error()
        );
        if self.disk.storage.pending() {
            message.push_str(
                "\r\nThe last write may be uncertain. Check both the file and its backup.",
            )
        }
        let mut describe = |id: &str, words: &str| {
            message.push_str(&format!("\r\n\r\nPending story {id}\r\n{words}"));
        };
        for draft in self.refused.resume.iter().flat_map(|stop| &stop.drafts) {
            describe(&draft.evidence, draft.words());
        }
        for draft in self
            .refused
            .failed_input
            .iter()
            .flat_map(|failed| failed.drafts())
        {
            describe(draft.evidence.story_id(), draft.words());
        }
        message
    }
    pub(crate) fn hold_composition(&mut self, update: Composition) {
        #[cfg(test)]
        if let Some(stop) = &mut self.refused.interrupted {
            stop.feedback.update(update);
            return;
        }
        if let Some(stop) = &mut self.refused.resume {
            stop.feedback.update(update);
            return;
        }
        if let Some(failed) = &mut self.refused.failed_input {
            failed.update(update);
        }
    }
    pub(super) fn copy_pending(&mut self, copy: impl FnOnce(&str) -> R<()>) -> R<()> {
        #[cfg(test)]
        if let Some(stop) = &mut self.refused.interrupted {
            return stop.feedback.retrieve(&stop.drafts, copy);
        }
        if let Some(stop) = &mut self.refused.resume {
            return stop.feedback.retrieve(&stop.drafts, copy);
        }
        self.refused
            .failed_input
            .as_mut()
            .ok_or("No pending edit")?
            .retrieve(copy)
    }
    pub(super) fn refuse_page_input(&mut self, cmd: pages::Action, reason: String) -> String {
        if matches!(cmd, pages::Action::Add)
            && let Some(stop) = &mut self.refused.resume
        {
            stop.feedback.add_refused = true;
            return Self::add_stopped(&reason);
        }
        if matches!(cmd, pages::Action::Add)
            && let Some(failed) = &mut self.refused.failed_input
        {
            failed.note_add();
            return Self::add_stopped(&reason);
        }
        reason
    }
}

#[cfg(test)]
pub(super) struct Interruption {
    pub(super) scope: Scope,
    pub(super) feedback: crate::editing::pending::Feedback,
    drafts: Vec<Draft<()>>,
}

#[cfg(test)]
impl Book<'_> {
    // The fixture explicitly names the active story even when already
    // installed. Only changed parked editors belong to this test batch.
    pub(super) fn simulate_interruption(&mut self, scope: Scope, e: &Editor) {
        self.hold_preview(e);
        let mut drafts = vec![Draft::new((), e.draft_words())];
        drafts.extend(
            self.changed_editors(e, |story, editor| {
                (story.id != self.work.doc.stories[self.active].id)
                    .then(|| Draft::new((), editor.draft_words()))
            })
            .flatten(),
        );
        self.refused.interrupted = Some(Interruption {
            scope,
            feedback: Default::default(),
            drafts,
        });
    }
}
