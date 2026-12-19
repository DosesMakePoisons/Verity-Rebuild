//! A private review belongs to exactly one live revision.
use super::{Error, Input, Layout, Limits, Pass, settle::settle};
use std::sync::Arc;
use verity_document::{Change, Direction, Document, Identity, Outcome, Write};

/// A settled proposal. Drop to cancel or consume once at Apply.
#[derive(Debug)]
pub struct Review {
    expected: Arc<()>,
    outcome: Outcome,
    layout: Layout,
}

impl Review {
    /// Stable measured results for preview and navigation.
    pub fn layout(&self) -> &Layout {
        &self.layout
    }

    /// The proposed revision and ordered writes and reads, or a net no-op.
    pub fn outcome(&self) -> &Outcome {
        &self.outcome
    }
}

#[derive(Debug)]
struct Step {
    writes: Vec<Write>,
    reads: Vec<Identity>,
    before: Option<Identity>,
    after: Option<Identity>,
}

/// Headless, in-memory publication history. A saved revision requires the
/// host to acknowledge a successful write. No desktop or disk state is held.
#[derive(Debug)]
pub struct Session {
    revision: Arc<()>,
    doc: Document,
    focus: Option<Identity>,
    dirty: bool,
    past: Vec<Step>,
    future: Vec<Step>,
}

fn navigate(doc: &Document, focus: Option<Identity>) -> Result<(), Error> {
    if let Some(id) = focus {
        doc.page_place(id).map_err(|_| Error::Navigation(id))?;
    }
    Ok(())
}

impl Session {
    /// Open a clean session with optional page focus.
    ///
    /// # Errors
    /// Refuses an initial focus outside the document.
    pub fn new(doc: Document, focus: Option<Identity>) -> Result<Self, Error> {
        navigate(&doc, focus)?;
        Ok(Self {
            revision: Arc::new(()),
            doc,
            focus,
            dirty: false,
            past: vec![],
            future: vec![],
        })
    }

    /// Current publication, excluding unaccepted drafts.
    pub fn document(&self) -> &Document {
        &self.doc
    }

    /// Current page selection.
    pub fn focus(&self) -> Option<Identity> {
        self.focus
    }

    /// Whether content or history has changed since the last save.
    pub fn dirty(&self) -> bool {
        self.dirty
    }

    /// Mark the current content and history as saved.
    pub fn mark_saved(&mut self) {
        self.dirty = false;
    }

    /// Available Undo and Redo steps, in that order.
    pub fn history_depth(&self) -> (usize, usize) {
        (self.past.len(), self.future.len())
    }

    /// Dependencies retained with the latest applied group.
    pub fn last_reads(&self) -> &[Identity] {
        self.past.last().map_or(&[], |step| step.reads.as_slice())
    }

    /// Measure a proposed source edit until both content and layout settle.
    ///
    /// # Errors
    /// Refuses invalid changes, failed measurement, cycles and exhausted budgets.
    pub fn prepare(
        &self,
        edits: &[Change],
        limits: Limits,
        measure: impl FnMut(Input<'_>) -> Result<Pass, Error>,
    ) -> Result<Review, Error> {
        let (outcome, layout) = settle((&self.doc, &self.doc), edits, limits, measure)?;
        Ok(Review {
            expected: self.revision.clone(),
            outcome,
            layout,
        })
    }

    /// Read destinations for a settled proposal, including a no-op.
    /// Used by preview before applying a review.
    ///
    /// # Errors
    /// Refuses a stale review, invalid output policy or inconsistent placements.
    pub fn destinations(
        &self,
        review: &Review,
        defaults: verity_document::DocketPagination,
    ) -> Result<super::Destinations, Error> {
        if !Arc::ptr_eq(&self.revision, &review.expected) {
            return Err(Error::Stale);
        }
        let doc = match review.outcome() {
            Outcome::Done(doc, ..) => doc,
            Outcome::NothingToDo => &self.doc,
        };
        super::Destinations::build(doc, super::output_plan(doc, defaults)?, review.layout())
    }

    /// Install all changes and focus together. A net no-op preserves Redo.
    ///
    /// # Errors
    /// Refuses a stale review or a missing final navigation target.
    pub fn apply(&mut self, review: Review, focus: Option<Identity>) -> Result<bool, Error> {
        if !Arc::ptr_eq(&self.revision, &review.expected) {
            return Err(Error::Stale);
        }
        let Outcome::Done(next, writes, reads) = review.outcome else {
            return Ok(false);
        };
        navigate(&next, focus)?;
        self.past.push(Step {
            writes,
            reads,
            before: self.focus,
            after: focus,
        });
        self.future.clear();
        self.install(next, focus);
        Ok(true)
    }

    fn install(&mut self, doc: Document, focus: Option<Identity>) {
        self.doc = doc;
        self.focus = focus;
        self.revision = Arc::new(());
        self.dirty = true;
    }

    /// Replay one exact group backward for Undo or forward for Redo.
    ///
    /// # Errors
    /// A failed replay or invalid restored focus preserves both stacks.
    pub fn replay(&mut self, direction: Direction) -> Result<bool, Error> {
        let (from, to) = match direction {
            Direction::Backward => (&mut self.past, &mut self.future),
            Direction::Forward => (&mut self.future, &mut self.past),
        };
        let Some(step) = from.last() else {
            return Ok(false);
        };
        let focus = match direction {
            Direction::Backward => step.before,
            Direction::Forward => step.after,
        };
        let next = self
            .doc
            .replay(&step.writes, direction)
            .map_err(Error::Replay)?;
        navigate(&next, focus)?;
        if let Some(step) = from.pop() {
            to.push(step);
        }
        self.install(next, focus);
        Ok(true)
    }
}
