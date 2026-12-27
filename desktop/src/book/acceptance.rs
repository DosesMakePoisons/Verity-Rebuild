//! Adapt the current editors and publication to the in-memory acceptance rule.
#[cfg(test)]
use super::regression::page_baseline::acceptance::{self as audit, Step as At};
use super::*;
use crate::editing::acceptance::{self, Failure, Pass, Session};
use crate::editing::pending::Receipt;
use crate::editing::permission::{Decision, Request};

mod choices;
pub(super) mod isolated;
mod resume;
pub(super) use resume::Stopped;

impl Book<'_> {
    pub(crate) fn publish(&mut self, e: &Editor) -> R<()> {
        self.publish_reviewed(e).map(drop)
    }

    // Return this edit's advisory decisions only. Never keep a clearance for a later edit.
    pub(super) fn publish_reviewed(&mut self, e: &Editor) -> R<native::PageReview> {
        self.publish_checked(e).map_err(|failure| failure.cause)
    }

    // Keep the refusal receipt on the insert path. The caller cannot infer
    // ownership by looking at the pending slot after an error.
    pub(super) fn publish_checked(&mut self, e: &Editor) -> Result<native::PageReview, Failure> {
        e.guard_cancel()?;
        self.guard_publication()?;
        self.settle_input(e)
    }

    // Called under an exclusive trial only after the user's input has settled.
    pub(super) fn publish_candidate(
        &mut self,
        e: &Editor,
        standing: Option<&overflow::Standing>,
    ) -> Result<native::PageReview, Failure> {
        e.guard_cancel()?;
        self.guard_publication()?;
        acceptance::accept_with(
            &mut Current {
                book: self,
                editor: e,
            },
            |session| {
                #[cfg(test)]
                audit::hit(At::Paginate);
                session.book.check_candidate(standing)
            },
        )
    }

    // A fresh page request can retry the earlier edit, never a previous
    // page command. Incidental publication cannot enter this path.
    pub(super) fn retry_input(&mut self, e: &Editor) -> R<()> {
        match self.request(Request::Page, e)? {
            Decision::CheckRetry => self.check_retry(e)?,
            Decision::Proceed | Decision::Settle => {}
            _ => return Err(self.pending_error()),
        }
        self.settle_input(e)
            .map(drop)
            .map_err(|failure| failure.cause)
    }

    // The settling half of the file boundary. It asks the same file request
    // as check_edit_boundary, then publishes ordinary work here.
    pub(super) fn settle_before_change(&mut self, e: &Editor) -> R<()> {
        if self.request(Request::File, e)? == Decision::Settle {
            self.publish(e)?;
        }
        Ok(())
    }

    // Only explicit Retry may leave a detached proposal open.
    pub(super) fn retry_text(&mut self, e: &Editor) -> R<()> {
        if self.retry_available() && !self.pending_docket() {
            self.hold_preview(e);
        }
        // A partial edit requires a verified continuation. This entry
        // can only restart a wholly unaccepted draft with its own evidence.
        if self.request(Request::Retry, e)? != Decision::CheckRetry {
            return Err(self.pending_error());
        }
        self.check_retry(e)?;
        self.settle_input(e)
            .map(drop)
            .map_err(|failure| failure.cause)
    }

    fn settle_input(&mut self, e: &Editor) -> Result<native::PageReview, Failure> {
        if self.work.live.story_count() == self.work.doc.stories.len()
            && (self.has_input(e) || self.has_proposal(e))
        {
            return self.accept_live(e);
        }
        acceptance::accept(&mut Current {
            book: self,
            editor: e,
        })
    }
}

struct Current<'b, 'a, 'e> {
    book: &'b mut Book<'a>,
    editor: &'b Editor<'e>,
}
impl Session for Current<'_, '_, '_> {
    type Review = native::PageReview;

    fn flow(&mut self) -> R<bool> {
        #[cfg(test)]
        audit::hit(At::Flow);
        self.book.publish_flow(self.editor)
    }
    fn sync(&mut self, pass: Pass) -> R<bool> {
        #[cfg(not(test))]
        let _ = pass;
        #[cfg(test)]
        match pass {
            Pass::First => audit::hit(At::First),
            Pass::Final => {
                use audit::trial::pagination as probe;
                probe::stop(probe::Fault::FinalSync)?;
                audit::boundary(At::Final)?;
            }
        }
        self.book
            .work
            .live
            .sync(&mut self.book.work.doc, &self.book.editors, self.editor)
    }
    fn remember(&mut self, cause: &str) -> Option<Receipt> {
        #[cfg(test)]
        audit::hit(At::Record);
        let receipt = self.book.remember_refusal(self.editor, cause);
        #[cfg(test)]
        if receipt.is_some() {
            audit::hit(At::Recorded);
        }
        receipt
    }
    fn clear(&mut self) {
        #[cfg(test)]
        audit::hit(At::Clear);
        self.book.refused.failed_input = None;
        self.book.refused.warned_close = false;
    }
    fn text_history(&mut self, changed: bool) {
        #[cfg(test)]
        audit::hit(At::History);
        self.book.changes.history_dirty |= changed;
    }
    fn refresh_positions(&mut self) -> R<()> {
        #[cfg(test)]
        audit::hit(At::Positions);
        self.book.refresh_positions(self.editor)
    }
    fn invalidate_shared_text(&mut self) {
        #[cfg(test)]
        audit::hit(At::Shared);
        self.book.invalidate_shared_text();
    }
    fn drain_previews(&mut self) {
        #[cfg(test)]
        audit::hit(At::Previews);
        for i in self.book.work.live.invalidated.drain(..) {
            self.book.viewing.previews.borrow_mut()[i] = None;
        }
    }
    fn gesture_active(&self) -> bool {
        self.book.gesture.is_some()
    }
    fn capture_artwork(&mut self) -> bool {
        #[cfg(test)]
        audit::hit(At::Capture);
        let b = &mut *self.book;
        let changed = b.work.art.capture(&mut b.work.doc.pages, b.page);
        #[cfg(test)]
        if changed {
            audit::hit(At::Artwork);
        }
        b.changes.history_dirty |= changed;
        changed
    }
    fn discard_destinations(&mut self) {
        #[cfg(test)]
        audit::hit(At::Destinations);
        self.book.work.paging.destinations.take();
    }
    fn paginate(&mut self) {
        #[cfg(test)]
        audit::hit(At::Paginate);
        self.book.paginate();
    }
    fn invalidate_fields(&mut self) {
        #[cfg(test)]
        audit::hit(At::Fields);
        self.book.invalidate_fields();
    }
    fn reconcile_dirty(&mut self) {
        #[cfg(test)]
        audit::hit(At::Dirty);
        let b = &mut *self.book;
        b.changes.dirty = b.changes.history_dirty || b.changes.saved_pages != b.work.doc.pages;
    }
    fn review(&self) -> Self::Review {
        #[cfg(test)]
        audit::hit(At::Review);
        self.book.review_release(self.editor)
    }
}
