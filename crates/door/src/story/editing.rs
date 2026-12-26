//! Reviewed groups on the same Document history used by native callers.
//! Used by: trusted story hosts.
use super::{Action, Arc, Error, Selection, Span, Stamp, Story, View};
use verity_document::story::Review;

/// A one-use proposal. Drop it to cancel.
/// Used by: callers inspecting a group before acceptance.
pub struct Plan<'a> {
    pub(super) expected: Stamp,
    review: Review<'a>,
}

impl<'a> Plan<'a> {
    pub(super) fn draft(&self) -> &verity_document::story::Draft<'a> {
        self.review.proposed()
    }
    /// Inspect the exact proposed draft without write access.
    pub fn proposed(&self) -> View<'_> {
        View {
            draft: self.review.proposed(),
        }
    }
}

impl<'a> Story<'a> {
    /// Evaluate actions in order. Each action sees the preceding result.
    /// # Errors
    /// Refuses stale requests before consuming actions, or the first invalid edit.
    pub fn preview<'b>(
        &self,
        expected: &Stamp,
        actions: impl IntoIterator<Item = Action<'b>>,
    ) -> Result<Plan<'a>, Error> {
        self.check(expected)?;
        let review = self.session.preview(actions).map_err(Error::Text)?;
        Ok(Plan {
            expected: expected.clone(),
            review,
        })
    }
    /// Replace all selected ranges against their original coordinates, last first.
    /// # Errors
    /// Refuses stale selections or invalid changes as one group.
    pub fn replace(&self, selection: &Selection, text: &str) -> Result<Plan<'a>, Error> {
        self.preview(
            &selection.stamp,
            selection
                .ranges
                .iter()
                .rev()
                .map(|&Span(a, b)| Action::Replace(a, b, text)),
        )
    }
    /// Install a reviewed change in memory. A no-op keeps pending plans and redo.
    /// # Errors
    /// Requires a plan for this exact version of this story.
    pub fn accept(&mut self, plan: Plan<'a>) -> Result<bool, Error> {
        self.check(&plan.expected)?;
        let changed = self.session.accept(plan.review).map_err(Error::Text)?;
        Ok(self.advance(changed))
    }
    /// Reverse an accepted group if available.
    /// # Errors
    /// Requires the current stamp.
    pub fn undo(&mut self, expected: &Stamp) -> Result<bool, Error> {
        self.check(expected)?;
        let changed = self.session.undo();
        Ok(self.advance(changed))
    }
    /// Apply an undone group if available.
    /// # Errors
    /// Requires the current stamp.
    pub fn redo(&mut self, expected: &Stamp) -> Result<bool, Error> {
        self.check(expected)?;
        let changed = self.session.redo();
        Ok(self.advance(changed))
    }
    fn advance(&mut self, changed: bool) -> bool {
        if changed {
            self.stamp.epoch = Arc::new(());
        }
        changed
    }
}

impl<'a> Story<'a> {
    /// Assign one semantic role to the selected paragraphs without changing local formatting.
    /// # Errors
    /// Refuses selections from another story or revision.
    pub fn role_selected(
        &self,
        selection: &Selection,
        role: super::Role,
    ) -> Result<Plan<'a>, Error> {
        self.preview(
            &selection.stamp,
            selection.paragraph_indices().map(|i| Action::Role(i, role)),
        )
    }

    /// Transform each selected paragraph's own exceptions once in reading order.
    /// Supply a pure function. Dropping a review cannot undo caller side effects.
    /// # Errors
    /// Checks the selection before calling the function. Any invalid format rejects the group.
    pub fn format_selected(
        &self,
        selection: &Selection,
        mut change: impl FnMut(super::Overrides) -> super::Overrides,
    ) -> Result<Plan<'a>, Error> {
        let view = self.read(&selection.stamp)?;
        let mut actions = Vec::new();
        for i in selection.paragraph_indices() {
            actions.push(Action::Format(i, change(view.paragraph(i)?.local())));
        }
        self.preview(&selection.stamp, actions)
    }
}

impl Story<'_> {
    /// First unused paragraph or provenance identity for durable sessions.
    pub fn fragment_floor(&self) -> u64 {
        self.session.fragment_floor()
    }
    /// Retain the allocation ceiling of an earlier branch during restoration.
    pub fn reserve_fragments(&mut self, floor: u64) {
        if floor > self.fragment_floor() {
            self.session.reserve_fragments(floor);
            self.advance(true);
        }
    }
    /// Borrow previous or undone versions, nearest first.
    pub fn history(&self, redo: bool) -> impl Iterator<Item = View<'_>> {
        self.session.history(redo).map(|draft| View { draft })
    }
    /// Import history from other checked versions on the same capture.
    /// # Errors
    /// Rejects a different source or docket and invalidates prior plans.
    pub fn install_history(&mut self, past: Vec<Self>, future: Vec<Self>) -> Result<(), Error> {
        if past.iter().chain(&future).any(|s| s.linked != self.linked) {
            return Err(Error::Stale);
        }
        self.session
            .install_history(
                past.into_iter().map(|s| s.session).collect(),
                future.into_iter().map(|s| s.session).collect(),
            )
            .map_err(Error::Text)?;
        self.advance(true);
        Ok(())
    }
}

/// A single provisional text group and the host pages it displaced.
/// Used by: desktop editors until native acceptance or explicit withdrawal.
pub struct Pending<'a> {
    prior: Stamp,
    current: Stamp,
    group: verity_document::story::Pending<'a>,
    pages: Option<std::borrow::Cow<'a, crate::Pages>>,
}

impl<'a> Story<'a> {
    /// Accept a proposed group while retaining its displaced Redo branch.
    /// # Errors
    /// Requires the original story and the current draft version.
    pub fn accept_pending(&mut self, plan: Plan<'a>) -> Result<Option<Pending<'a>>, Error> {
        self.check(&plan.expected)?;
        let Some(group) = self
            .session
            .accept_pending(plan.review)
            .map_err(Error::Text)?
        else {
            return Ok(None);
        };
        self.advance(true);
        Ok(Some(Pending {
            prior: plan.expected,
            current: self.stamp(),
            group,
            pages: None,
        }))
    }
    /// Keep the original host binding even across a second measurement.
    /// # Errors
    /// Refuses stale receipts and incompatible previews before exchanging pages.
    pub fn bind_pending(&mut self, pending: &mut Pending<'a>, preview: Self) -> Result<(), Error> {
        self.check(&pending.current)?;
        self.check_hosts(&preview)?;
        let old = std::mem::replace(&mut self.pages, preview.pages);
        pending.pages.get_or_insert(old);
        self.advance(true);
        pending.current = self.stamp();
        Ok(())
    }
    /// Restore the prior draft and its read identity without reviving old plans.
    /// # Errors
    /// Refuses intervening versions or a receipt from another story.
    pub fn withdraw_pending(&mut self, pending: &mut Pending<'a>) -> Result<(), Error> {
        self.check(&pending.current)?;
        self.session
            .withdraw_pending(&mut pending.group)
            .map_err(Error::Text)?;
        if let Some(pages) = pending.pages.take() {
            self.pages = pages;
        }
        self.stamp = pending.prior.clone();
        Ok(())
    }
}
