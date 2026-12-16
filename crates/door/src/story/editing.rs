//! Reviewed groups on the same Document history used by native callers.
//! Used by: trusted story hosts.
use super::{Action, Arc, Error, Selection, Span, Stamp, Story, View};
use verity_document::story::Review;

/// A one-use proposal. Drop it to cancel.
/// Used by: callers inspecting a group before acceptance.
pub struct Plan<'a> {
    expected: Stamp,
    review: Review<'a>,
}

impl Plan<'_> {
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
