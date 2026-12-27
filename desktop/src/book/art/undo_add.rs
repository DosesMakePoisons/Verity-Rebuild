//! Only the exact Add whose visit failed can be undone from the offer.
//! The menu uses available as an epoch hint. At execution, check verifies
//! the entry, document, editor revisions, dependencies and displayed page.
//! Plan the surviving visit and detach on a copy before moving the entry
//! to Redo. Keep the surviving editor in place.
use super::{History, Step};
use crate::book::{Book, R, ok, overflow};
use crate::editor::Editor;
use verity_record::fingerprint;

const CHANGED: &str = "The edit history changed. The page addition was not undone.";

pub(in crate::book) struct UndoAdd {
    epoch: u64,
    entry: Vec<u8>,
    document: verity_document::Document,
    dependencies: [u8; 32],
    revisions: Vec<u64>,
    diagnostic: Option<overflow::Diagnostic>,
}

fn dependencies(b: &Book) -> R<[u8; 32]> {
    Ok(fingerprint(&ok(serde_json::to_vec(&(
        &b.doc.pages,
        &b.doc.stories,
        &b.inline,
    )))?))
}
fn revisions(b: &Book, e: &Editor) -> Vec<u64> {
    b.editors
        .iter()
        .map(|ed| ed.as_ref().map_or(e.revision, |ed| ed.revision))
        .collect()
}
impl History {
    fn addition(&self, page: usize) -> R<&Step> {
        let top = self.stacks[0].last().ok_or(CHANGED)?;
        let growth = top.growth.as_ref().ok_or(CHANGED)?;
        if growth.slot != page
            || !self.stacks[1].is_empty()
            || !self.detached.is_empty()
            || !top.peers.is_empty()
            || top.insert.is_some()
            || top.movement.is_some()
        {
            return Err(CHANGED.into());
        }
        top.check_growth(growth)?;
        Ok(top)
    }
}

impl UndoAdd {
    pub(in crate::book) fn capture(
        b: &Book,
        e: &Editor,
        page: usize,
        diagnostic: Option<overflow::Diagnostic>,
    ) -> R<Self> {
        Ok(Self {
            epoch: b.art.epoch,
            entry: ok(serde_json::to_vec(b.art.addition(page)?))?,
            document: b.live.document.clone(),
            dependencies: dependencies(b)?,
            revisions: revisions(b, e),
            diagnostic,
        })
    }
    pub(in crate::book) fn available(&self, h: &History) -> bool {
        self.epoch == h.epoch
    }
    fn check(&self, b: &Book, e: &Editor, page: usize) -> R<()> {
        let step = b.art.addition(page)?;
        if !self.available(&b.art)
            || step.after != b.doc.pages[0]
            || self.entry != ok(serde_json::to_vec(step))?
            || self.document != b.live.document
            || self.revisions != revisions(b, e)
            || self.dependencies != dependencies(b)?
            || b.art.observed != b.doc.pages
            || b.page == page
            || b.visible_page() == page
        {
            return Err(CHANGED.into());
        }
        Ok(())
    }
}

impl<'a> Book<'a> {
    pub(in crate::book) fn undo_missed_add(&mut self, e: &Editor<'a>, page: usize) -> R<()> {
        let proof = self
            .viewing
            .missed_visit
            .as_ref()
            .and_then(|visit| visit.undo.as_ref())
            .ok_or(CHANGED)?;
        proof.check(self, e, page)?;
        self.plan_visit(e, self.visible_page())?;
        let step = self.art.addition(page)?;
        let mut live = self.live.clone();
        live.replay_growth(step.growth.as_ref().ok_or(CHANGED)?, false)?;
        // 14 proved the displayed order gained exactly this blank. The
        // dependency and order checks above rule out any later reflow.
        let step = self.art.stacks[0].pop().ok_or(CHANGED)?;
        self.live = live;
        self.doc.pages[0].clone_from(&step.before);
        self.art.observed[0].clone_from(&step.before);
        self.art.stacks[1].push(step);
        self.art.epoch = self.art.epoch.wrapping_add(1);
        self.paging.order.retain(|&slot| slot != page);
        self.paging.overflow_error = proof.diagnostic.clone();
        self.paging.inputs = None;
        self.invalidate_page_order();
        self.changes.history_dirty = true;
        self.changes.dirty = true;
        Ok(())
    }
}
