//! Recovery choices are synchronous. The dialog owns no editor, permission,
//! file operation or reusable decision. Verify again after user input.
use super::*;
use crate::editing::completion::Checked;
use crate::editing::pending::Scope;
use crate::editing::permission::Reason;

impl<'a> Book<'a> {
    fn private_choice(&self, e: &Editor) -> bool {
        self.pending_docket()
            || self.preview_held()
            || self.has_preview(e)
            || self.pending_rotation()
            || self.field_active()
    }

    pub(in crate::book) fn undo_pending(&mut self, e: &mut Editor<'a>) -> R<bool> {
        if !self.recovery_active() {
            return Err("No pending edit to undo".into());
        }
        self.request(Request::Retry, e)?;
        if self.private_choice(e) {
            return Err("Cancel the private preview before withdrawing the edit".into());
        }
        if !self.can_withdraw() {
            return Err(self.pending_error());
        }
        let stop = self.refused.resume.take().ok_or("No pending draft")?;
        let result = stop.withdraw(self, e);
        if !matches!(result, Ok(true)) {
            self.refused.resume = Some(stop);
        }
        result
    }

    pub(crate) fn close_window(&mut self, e: &mut Editor<'a>, captured: bool) -> R<bool> {
        if self.pending_resize().is_some() {
            return Err(self.pending_error());
        }
        e.guard_cancel()?;
        if self.recovery_active() && captured {
            return Err(self.pending_error());
        }
        if !self.refused.warned_close || self.private_choice(e) || !self.recovery_active() {
            let result = self.close(e);
            self.refused.warned_close = result.is_err()
                && !self.private_choice(e)
                && (self.refused.resume.is_some() || self.refused.failed_input.is_some());
            return result;
        }
        let basis = Current {
            book: self,
            editor: e,
        }
        .basis();
        let message = self.loss_message();
        let answer = dialogs::choice("pending-close", &message, self.retry_available())?;
        if answer == "Leave" && dialogs::choice("confirm-loss", &message, false)? != "Leave" {
            return Ok(false);
        }
        if !matches!(answer.as_str(), "Retry" | "Leave") {
            return Ok(false);
        }
        if self.private_choice(e)
            || !(Current {
                book: self,
                editor: e,
            })
            .same_work(&basis)
        {
            return Err(self.explain(Reason::Changed));
        }
        if answer == "Retry" {
            self.retry_edit(e)?;
            return Ok(false);
        }
        Ok(true)
    }
}

impl Stopped {
    fn withdraw<'a>(&self, b: &mut Book<'a>, e: &mut Editor<'a>) -> R<bool> {
        if self.scope() != Scope::Unadopted {
            return Err("This edit was already accepted".into());
        }
        self.verify(&Current { book: b, editor: e })?;
        let stale = b.draft_source(e)? || self.rebuilt;
        let host = e.flow.as_ref().ok_or("Missing proposal")?;
        let original = host
            .template
            .paragraphs
            .iter()
            .map(|p| p.text.as_str())
            .collect::<Vec<_>>()
            .join("\r\n");
        let prompt = format!(
            "Withdraw only the pending edit in story {}?\r\n\r\nBefore this edit\r\n{}\r\n\r\nRejected version\r\n{}",
            host.template.id,
            original,
            e.draft_words()?
        );
        if dialogs::choice("undo-pending", &prompt, false)? != "Undo" {
            return Ok(false);
        }
        self.verify(&Current { book: b, editor: e })?;
        b.draft_source(e)?;

        #[cfg(test)]
        crate::editing::interruption::at(crate::editing::interruption::Point::RestoreDraft)?;
        e.withdraw_linked()?;
        // Positions have not advanced before adoption.
        b.work.paging.destinations.take();
        b.viewing.previews.borrow_mut().fill_with(|| None);
        // An independent allocator advance survives withdrawal. Until the
        // next Save, quiet publication must not clear that unsaved change.
        b.changes.history_dirty |= stale;
        b.changes.dirty |= b.changes.history_dirty || b.changes.saved_pages != b.work.doc.pages;
        b.refused.warned_close = false;
        Ok(true)
    }
}
