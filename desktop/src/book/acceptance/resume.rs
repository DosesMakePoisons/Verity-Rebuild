//! Synchronous publication owns the cursor until it finishes or returns
//! a failure. Only an interruption takes the full comparison snapshot.
use super::isolated::Basis;
use super::*;
use crate::editing::completion::{Checked, Completion};
#[cfg(test)]
use crate::editing::interruption::{Point, at};
use crate::editing::pending::{Draft, Feedback, Scope};
use crate::editing::permission::Reason;

#[cfg(test)]
fn after_growth(linked: bool) -> R<()> {
    if linked {
        crate::editor::resize_fault::stop(crate::editor::resize_fault::Fault::AfterGrowth)?;
    }
    Ok(())
}
enum Stage {
    Proposal,
    First(bool),
    Finish(Completion<Basis>),
    Uncertain,
}

pub(in crate::book) struct Stopped {
    stage: Stage,
    expected: Basis,
    pub(super) rebuilt: bool,
    withdraw: bool,
    pub(in crate::book) resize: Option<usize>,
    pub(in crate::book) feedback: Feedback,
    pub(in crate::book) drafts: Vec<Draft<String>>,
    pub(in crate::book) cause: String,
    pub(in crate::book) latest: Option<String>,
}

impl Stopped {
    pub(in crate::book) fn scope(&self) -> Scope {
        match self.stage {
            Stage::Proposal => Scope::Unadopted,
            Stage::Uncertain => Scope::Uncertain,
            _ => Scope::Partial,
        }
    }

    pub(super) fn verify(&self, s: &Current) -> R<()> {
        if self.feedback.has_composition() {
            return Err(s.book.explain(Reason::Composition));
        }
        if !s.matches(&self.expected) {
            return Err(s.book.explain(Reason::Changed));
        }
        Ok(())
    }
}

impl Current<'_, '_, '_> {
    fn install(&mut self, stage: &mut Stage) -> R<()> {
        let proposal = self.book.has_proposal(self.editor);
        if proposal && self.editor.active_frame().is_some() {
            return Err("Cancel the frame preview before retrying the linked edit".into());
        }
        let before = if proposal {
            self.book.work.check_source(self.editor)?;
            self.book
                .linked_proposal(self.editor)?
                .then_some(())
                .ok_or("Missing linked measurement")?;
            Some(self.book.work.live.installation())
        } else {
            None
        };
        let linked = self.flow()?;
        if linked {
            *stage = Stage::Uncertain;
            self.book.changes.dirty = true;
            self.book.changes.history_dirty = true;
            before
                .as_ref()
                .is_none_or(|before| self.book.check_installation(self.editor, before))
                .then_some(())
                .ok_or("Cannot verify installed linked story")?;
        } else if before.is_some() {
            return Err("Missing linked installation".into());
        }
        *stage = Stage::First(linked);
        #[cfg(test)]
        at(Point::AfterFlow)?;
        Ok(())
    }
    fn confirm(&self, linked: bool) -> R<()> {
        if linked {
            self.book.verify_batch(self.editor)?;
        }
        Ok(())
    }
    fn run(&mut self, stage: &mut Stage) -> R<native::PageReview> {
        if matches!(stage, Stage::Proposal) {
            self.install(stage)?;
        }
        if let Stage::First(linked) = *stage {
            #[cfg(test)]
            after_growth(linked)?;
            let synced = self.sync(Pass::First)?;
            *stage = Stage::Uncertain;
            self.book.changes.dirty |= linked || synced;
            #[cfg(test)]
            at(Point::ConfirmBatch)?;
            self.confirm(linked)?;
            *stage = Stage::Finish(Completion::begin(self, linked, synced));
            #[cfg(test)]
            at(Point::AfterFirst)?;
        }
        let Stage::Finish(work) = stage else {
            return Err("Unverified publication".into());
        };
        let answer = work.finish(self, Ok)?;
        self.book.work.finish_proposal(self.editor);
        self.book.refused.warned_close = false;
        Ok(answer)
    }

    fn retain(&mut self, stage: Stage, parked: Vec<usize>, cause: String) -> Failure {
        if matches!(stage, Stage::First(false)) {
            let recorded = self.remember(&cause);
            return Failure { cause, recorded };
        }
        self.book.hold_preview(self.editor);
        let mut drafts = vec![Draft::new(
            self.book.work.doc.stories[self.book.active].id.clone(),
            self.editor.draft_words(),
        )];
        drafts.extend(parked.into_iter().filter_map(|i| {
            self.book.editors[i]
                .as_ref()
                .map(|e| Draft::new(self.book.work.doc.stories[i].id.clone(), e.draft_words()))
        }));
        let resize = self.editor.sync_origin();
        if resize.is_some() {
            self.book.changes.dirty = true;
            self.book.changes.history_dirty = true;
        }
        let mut expected = self.basis();
        let withdraw = resize.is_none()
            && matches!(stage, Stage::Proposal)
            && self
                .editor
                .flow
                .as_ref()
                .is_some_and(|host| host.prior.borrow().is_some());
        if withdraw {
            self.book
                .work
                .original_binding(self.editor, &mut expected.live);
        }
        let mut feedback = Feedback::default();
        if let Some(previous) = self.book.refused.failed_input.take() {
            feedback.add_refused = previous.feedback().add_refused;
        }
        self.book.refused.resume = Some(Box::new(Stopped {
            stage,
            expected,
            rebuilt: false,
            withdraw,
            resize,
            feedback,
            drafts,
            cause: cause.clone(),
            latest: None,
        }));
        cause.into()
    }
}

impl Book<'_> {
    pub(in crate::book) fn resize_competition(&mut self, e: &Editor) -> bool {
        let Some(stop) = self.refused.resume.take() else {
            return true;
        };
        let changed = !Current {
            book: self,
            editor: e,
        }
        .same_work(&stop.expected);
        self.refused.resume = Some(stop);
        changed
    }
    pub(super) fn accept_live(&mut self, e: &Editor) -> Result<native::PageReview, Failure> {
        let parked = self
            .editors
            .iter()
            .enumerate()
            .filter_map(|(i, slot)| {
                self.work
                    .live
                    .edited(&self.work.doc.stories[i].id, slot.as_ref()?.revision)
                    .then_some(i)
            })
            .collect();
        let mut s = Current {
            book: self,
            editor: e,
        };
        let mut stage = Stage::Proposal;
        s.run(&mut stage)
            .map_err(|err| s.retain(stage, parked, err))
    }

    pub(in crate::book) fn draft_omits_frame(&self, e: &Editor, slot: usize) -> bool {
        self.recovery_scope() == Some(Scope::Unadopted)
            && e.flow.as_ref().is_some_and(FlowHost::uninstalled)
            && slot >= e.binding().1.len()
    }

    pub(in crate::book) fn can_withdraw(&self) -> bool {
        self.refused.resume.as_ref().is_some_and(|s| {
            s.withdraw && s.scope() == Scope::Unadopted && !s.feedback.has_composition()
        }) && !self.pending_docket()
            && !self.preview_held()
    }
}

impl<'a> Book<'a> {
    // A private cancellation can replace the frame plan or restore the
    // dragged rectangle. Only a verified, synchronous cancellation may
    // carry the same text checkpoint across that change.
    pub(in crate::book) fn before_cancel(&mut self, e: &Editor) -> bool {
        let Some(stop) = self.refused.resume.take() else {
            return false;
        };
        let matches = Current {
            book: self,
            editor: e,
        }
        .same_work(&stop.expected);
        self.refused.resume = Some(stop);
        matches
    }

    pub(in crate::book) fn after_cancel(&mut self, e: &Editor) {
        if let Some(mut stop) = self.refused.resume.take() {
            stop.expected = Current {
                book: self,
                editor: e,
            }
            .basis();
            self.refused.resume = Some(stop);
        }
    }

    pub(in crate::book) fn retry_edit(&mut self, e: &mut Editor<'a>) -> R<()> {
        if self.refused.resume.is_none() {
            return self.retry_text(e);
        }
        self.request(Request::Retry, e)?;
        let mut stop = self.refused.resume.take().unwrap();
        let result = stop.resume(self, e);
        if let Err(err) = &result {
            stop.latest = Some(err.clone());
            self.refused.resume = Some(stop);
        }
        result
    }
}

impl Stopped {
    fn resume<'a>(&mut self, b: &mut Book<'a>, e: &mut Editor<'a>) -> R<()> {
        self.verify(&Current { book: b, editor: e })?;
        if self.resize.is_none() && matches!(self.stage, Stage::Proposal) && b.draft_source(e)? {
            (!std::mem::replace(&mut self.rebuilt, true))
                .then_some(())
                .ok_or("Already attempted fresh measurement")?;
            let host = b.new_flow()?.ok_or("Missing layout")?;
            e.remeasure_draft(host)?;
        }
        let mut session = Current { book: b, editor: e };
        let result = session.run(&mut self.stage);
        if result.is_err() {
            self.expected = session.basis();
        }
        result.map(drop)
    }
}
