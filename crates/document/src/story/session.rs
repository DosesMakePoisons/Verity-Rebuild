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
        let Some(mut previous) = self.past.pop() else {
            return false;
        };
        previous.next_fragment = previous.next_fragment.max(self.current.next_fragment);
        self.future
            .push(std::mem::replace(&mut self.current, previous));
        self.revision = Arc::new(());
        true
    }

    /// Reapply the next undone draft, if any.
    pub fn redo(&mut self) -> bool {
        let Some(mut next) = self.future.pop() else {
            return false;
        };
        next.next_fragment = next.next_fragment.max(self.current.next_fragment);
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
        && a.serial == b.serial
        && a.origins == b.origins
        && a.role == b.role
        && a.rules == b.rules
        && a.local == b.local
        && a.text == b.text
        && a.ink == b.ink
        && a.heights == b.heights
        && a.advances == b.advances
        && a.attachments == b.attachments
}

impl<'a> Session<'a> {
    /// First unused paragraph or provenance identity across all branches.
    pub fn fragment_floor(&self) -> u64 {
        self.current.next_fragment
    }
    /// Restore spent identities even if the branch which allocated them was discarded.
    pub fn reserve_fragments(&mut self, floor: u64) {
        if floor > self.current.next_fragment {
            self.current.next_fragment = floor;
            self.revision = Arc::new(());
        }
    }
    /// Nearest reversible version first. Geometry-only commands live in the host.
    pub fn history(&self, redo: bool) -> impl Iterator<Item = &Draft<'a>> {
        if redo { &self.future } else { &self.past }.iter().rev()
    }
    /// Restore validated versions in stack order and expire outstanding reviews.
    /// # Errors
    /// Reject mismatched source documents and owners.
    pub fn install_history(&mut self, past: Vec<Self>, future: Vec<Self>) -> Result<(), Error> {
        if past.iter().chain(&future).any(|s| {
            !s.current.base.same(&self.current.base) || s.current.owner != self.current.owner
        }) {
            return Err(Error::Stale);
        }
        if let Some(floor) = past.iter().chain(&future).map(Self::fragment_floor).max() {
            self.reserve_fragments(floor);
        }
        self.past = past.into_iter().map(|s| s.current).collect();
        self.future = future.into_iter().map(|s| s.current).collect();
        self.revision = Arc::new(());
        Ok(())
    }
}

/// One provisional step's discarded Redo branch, tied to the resulting revision.
/// Used by: the Door while a desktop editor is awaiting publication.
pub struct Pending<'a> {
    installed: Arc<()>,
    future: Vec<Draft<'a>>,
}

impl<'a> Session<'a> {
    /// Keep Redo available for withdrawal until the caller drops the receipt.
    /// # Errors
    /// Refuses stale reviews without touching either history branch.
    pub fn accept_pending(&mut self, review: Review<'a>) -> Result<Option<Pending<'a>>, Error> {
        let future = std::mem::take(&mut self.future);
        match self.accept(review) {
            Ok(true) => Ok(Some(Pending {
                installed: self.revision.clone(),
                future,
            })),
            answer => {
                self.future = future;
                answer.map(|_| None)
            }
        }
    }
    /// Withdraw only the exact pending group. Never revive a previous review.
    /// Provisional fragments were never published. Restore the original allocation
    /// floor with the draft, including the floor required by the saved Redo branch.
    /// # Errors
    /// Refuses a different session or any intervening history operation.
    pub fn withdraw_pending(&mut self, prior: &mut Pending<'a>) -> Result<(), Error> {
        if !Arc::ptr_eq(&self.revision, &prior.installed) {
            return Err(Error::Stale);
        }
        self.current = self.past.pop().ok_or(Error::Stale)?;
        self.future = std::mem::take(&mut prior.future);
        self.revision = Arc::new(());
        Ok(())
    }
}
