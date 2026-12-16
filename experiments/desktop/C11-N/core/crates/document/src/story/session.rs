//! In-memory review and reversible groups bound to one editing session.
//! Used by: keyboard, script and direct editing trials.

use super::{Action, Arc, Draft, Error, Paragraph};

/// A proposed revision. Drop to cancel, consume once to accept.
/// Used by: inspection before a grouped edit.
#[derive(Debug)]
pub struct Review<'a> {
    expected: Arc<()>,
    proposed: Draft<'a>,
}

impl<'a> Review<'a> {
    /// Inspect exactly the draft that acceptance will install.
    pub fn proposed(&self) -> &Draft<'a> {
        &self.proposed
    }
}

/// One in-memory history. A held review expires even if Undo restores the same text.
/// Used by: draft callers before native persistence.
#[derive(Debug)]
pub struct Session<'a> {
    revision: Arc<()>,
    current: Draft<'a>,
    past: Vec<Draft<'a>>,
    future: Vec<Draft<'a>>,
}

impl<'a> Session<'a> {
    /// Start an independent editing session.
    pub fn new(current: Draft<'a>) -> Self {
        Self {
            revision: Arc::new(()),
            current,
            past: vec![],
            future: vec![],
        }
    }

    /// The accepted draft, excluding pending reviews.
    pub fn current(&self) -> &Draft<'a> {
        &self.current
    }

    /// Evaluate a complete sequence privately against successive versions.
    /// # Errors
    /// Returns the first refusal without exposing any partial result.
    pub fn preview<'b>(
        &self,
        actions: impl IntoIterator<Item = Action<'b>>,
    ) -> Result<Review<'a>, Error> {
        let mut proposed = self.current.clone();
        for action in actions {
            proposed.step(action)?;
        }
        Ok(Review {
            expected: self.revision.clone(),
            proposed,
        })
    }

    /// Commit a reviewed group as one step. A net no-op preserves Redo.
    /// # Errors
    /// Refuses reviews from another session or another revision.
    pub fn accept(&mut self, review: Review<'a>) -> Result<bool, Error> {
        if !Arc::ptr_eq(&self.revision, &review.expected) {
            return Err(Error::Stale);
        }
        if unchanged(&self.current, &review.proposed) {
            return Ok(false);
        }
        self.past
            .push(std::mem::replace(&mut self.current, review.proposed));
        self.future.clear();
        self.revision = Arc::new(());
        Ok(true)
    }

    /// Restore the previous accepted draft, if any.
    pub fn undo(&mut self) -> bool {
        let Some(previous) = self.past.pop() else {
            return false;
        };
        self.future
            .push(std::mem::replace(&mut self.current, previous));
        self.revision = Arc::new(());
        true
    }

    /// Reapply the next undone draft, if any.
    pub fn redo(&mut self) -> bool {
        let Some(next) = self.future.pop() else {
            return false;
        };
        self.past.push(std::mem::replace(&mut self.current, next));
        self.revision = Arc::new(());
        true
    }
}

fn unchanged(a: &Draft<'_>, b: &Draft<'_>) -> bool {
    a.sizes == b.sizes
        && a.paragraphs.len() == b.paragraphs.len()
        && a.paragraphs
            .iter()
            .zip(&b.paragraphs)
            .all(|(p, q)| Arc::ptr_eq(p, q) || same(p, q))
}

fn same(a: &Paragraph, b: &Paragraph) -> bool {
    a.same_paragraph(b)
        && a.role == b.role
        && a.local == b.local
        && a.text == b.text && a.ink==b.ink && a.advances==b.advances
        && a.attachments == b.attachments
}
