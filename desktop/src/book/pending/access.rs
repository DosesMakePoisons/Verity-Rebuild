//! One publication owns the block. Only verified evidence can authorise retry.
use crate::book::{Book, Editor, R};
use crate::editing::pending::{Scope, Work, work};
use crate::editing::permission::{self, Command, Decision, Private, Request, decide};

impl Book<'_> {
    pub(in crate::book) fn recovery_scope(&self) -> Option<Scope> {
        #[cfg(test)]
        if let Some(stop) = &self.refused.interrupted {
            return Some(stop.scope);
        }
        if let Some(stop) = &self.refused.resume {
            return Some(stop.scope());
        }
        self.refused.failed_input.as_ref().map(|_| Scope::Unadopted)
    }
    // Constant time on pointer and guard-only routes, even for parked editors.
    pub(crate) fn recovery_active(&self) -> bool {
        self.recovery_scope().is_some()
    }
    pub(crate) fn retry_available(&self) -> bool {
        self.refused.failed_input.is_some()
            || self
                .refused
                .resume
                .as_ref()
                .is_some_and(|s| s.scope() != Scope::Uncertain)
    }

    // Requests and status can inspect parked editors up to the first change.
    // Dispatch and publication guards avoid this scan.
    pub(in crate::book) fn input_work(&self, e: &Editor) -> Work {
        let scope = self.recovery_scope();
        work(
            scope,
            scope.is_none()
                && (self.work.live.story_count() != self.work.doc.stories.len()
                    || self.changed_editors(e, |_, _| ()).next().is_some()),
        )
    }
    pub(in crate::book) fn has_input(&self, e: &Editor) -> bool {
        self.input_work(e) != Work::Clean
    }

    fn private_input(&self, request: Request, e: &Editor) -> Private {
        if self.pending_docket() {
            Private::Docket
        } else if request == Request::Retry
            && self.transform.settlement == crate::editing::gesture::Settlement::CancelFirst
        {
            Private::LinkedResize
        } else if self.pending_rotation() {
            Private::Rotation
        } else if self.transform.drag.is_some()
            || self.gesture.is_some()
            || e.active_frame().is_some()
            || e.tools.adjusting()
        {
            Private::Drag
        } else if self.field_active() && (self.recovery_active() || self.preview_held()) {
            Private::Field
        } else {
            Private::None
        }
    }

    // The authority for an edit. decide rules over the full input work and
    // the private owner. It reads only and returns what the caller must do.
    pub(in crate::book) fn request(&self, request: Request, e: &Editor) -> R<Decision> {
        if request != Request::Retry && self.pending_resize().is_some() {
            return Err(self.pending_error());
        }
        e.guard_cancel()?;
        let decision = decide(request, self.input_work(e), self.private_input(request, e));
        self.allowed(decision)
    }
    // Guard only. It refuses a blocked file request and never settles. A
    // caller that must settle uses settle_before_change in acceptance.
    pub(in crate::book) fn check_edit_boundary(&self, e: &Editor) -> R<()> {
        self.request(Request::File, e).map(drop)
    }
    fn allowed(&self, decision: Decision) -> R<Decision> {
        match decision {
            Decision::Block(reason) => Err(self.explain(reason)),
            permitted => Ok(permitted),
        }
    }
    // Guard-only callers never initiate settlement. Avoid scanning every
    // parked editor for each pointer event and ordinary publication.
    pub(in crate::book) fn guard_publication(&self) -> R<()> {
        self.allowed(permission::publication(self.recovery_scope()))
            .map(drop)
    }
    // Dispatch admits the route only. The operation behind it still makes
    // its own request or publication check.
    pub(in crate::book) fn guard_dispatch(&self, cmd: Command) -> R<()> {
        self.allowed(permission::dispatch(
            cmd,
            self.recovery_scope(),
            self.preview_held(),
        ))
        .map(drop)
    }
}
