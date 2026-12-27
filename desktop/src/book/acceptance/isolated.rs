//! Full comparison for an interruption and explicit recovery only.
//! Normal publication keeps only a cursor and changed story indices.
use super::*;
use crate::editing::completion::Checked;
#[cfg(test)]
use crate::editing::completion::{Completion, Next};
use crate::editor::history::{Location, Saved};
use std::sync::Arc;
use verity_document::Identity;
use verity_door::story::Stamp;

#[cfg(test)]
pub(in crate::book) mod handoff;
#[cfg(test)]
pub(in crate::book) mod withdrawal;

struct Version {
    revision: u64,
    stamp: Stamp,
    hosts: (Identity, Vec<Identity>),
    slots: Vec<Identity>,
    selection: [Location; 2],
    proposal: Option<Arc<()>>,
    template: Option<Text>,
    history: R<[Vec<Saved>; 2]>,
    floor: u64,
    draft: R<Text>,
    context: R<crate::editor::boundary::Context>,
}
impl Version {
    fn read(e: &Editor, template: &Text) -> Self {
        let mut draft = template.clone();
        Self {
            revision: e.revision,
            stamp: e.draft_stamp(),
            hosts: e.binding(),
            slots: e.slots.clone(),
            template: e.flow.as_ref().map(|host| host.template.clone()),
            proposal: e.flow.as_ref().and_then(FlowHost::proposal_id),
            selection: e.locations(),
            history: e.entire_history(template),
            floor: e.fragment_floor(),
            context: e.edit_context(),
            draft: e.snapshot(&mut draft).map(|()| draft),
        }
    }
    fn matches(&self, e: &Editor, template: &Text) -> bool {
        let current = Self::read(e, template);
        let proposal = match (&self.proposal, &current.proposal) {
            (Some(old), Some(new)) => Arc::ptr_eq(old, new),
            (None, None) => true,
            _ => false,
        };
        proposal
            && self.context == current.context
            && self.template == current.template
            && self.revision == e.revision
            && self.hosts == current.hosts
            && e.matches_draft(&self.stamp)
            && self.slots == current.slots
            && self.selection == current.selection
            && self.floor == current.floor
            && self.draft.is_ok()
            && self.draft == current.draft
            && self.history.is_ok()
            && self.history == current.history
    }
}

pub(in crate::book) struct Basis {
    session: Arc<()>,
    pub(super) live: native::Live,
    pages: Vec<Page>,
    stories: Vec<Text>,
    saved: Vec<Page>,
    artwork: art::History,
    assets: BTreeMap<String, String>,
    inline: Vec<threads::Inline>,
    positions: BTreeMap<(usize, u64), usize>,
    pagination: Option<overflow::Inputs>,
    editors: Vec<Version>,
    order: Vec<usize>,
    owner: (usize, usize, Option<usize>),
    dirty: (bool, bool),
    diagnostic: Option<overflow::Diagnostic>,
    held: bool,
    file: (Option<PathBuf>, Option<recovery::Identity>, [u8; 32]),
    attempt: Option<journal::State>,
}

impl Checked for Current<'_, '_, '_> {
    type Basis = Basis;
    fn basis(&self) -> Basis {
        let b = &self.book;
        Basis {
            session: b.session.clone(),
            live: b.work.live.clone(),
            pages: b.work.doc.pages.clone(),
            stories: b.work.doc.stories.clone(),
            saved: b.changes.saved_pages.clone(),
            artwork: b.work.art.clone(),
            assets: b.work.doc.assets.clone(),
            inline: b.work.inline.clone(),
            positions: b.work.paging.positions.clone(),
            pagination: b.work.paging.inputs.clone(),
            editors: b
                .editors
                .iter()
                .zip(&b.work.doc.stories)
                .map(|(slot, text)| match slot {
                    Some(e) => Version::read(e, text),
                    None => Version::read(self.editor, text),
                })
                .collect(),
            order: b.work.paging.order.clone(),
            owner: (b.active, b.page, b.viewing.browse),
            dirty: (b.changes.history_dirty, b.changes.dirty),
            diagnostic: b.work.paging.overflow_error.clone(),
            held: self.gesture_active(),
            file: (b.disk.path.clone(), b.disk.identity, b.disk.hash),
            attempt: b.disk.storage.attempt_state(),
        }
    }
    fn matches(&self, expected: &Basis) -> bool {
        self.book.guard_publication().is_ok()
            && self.editor.active_frame().is_none()
            && self
                .book
                .editors
                .iter()
                .flatten()
                .all(|e| e.active_frame().is_none())
            && self.same_work(expected)
    }
    fn queued(&self) -> bool {
        !self.book.work.live.invalidated.is_empty()
    }
    fn validate_queue(&self) -> R<()> {
        let b = &self.book;
        let cache = b.viewing.previews.borrow();
        let valid = |&i: &usize| {
            i < cache.len()
                && i < b.work.live.slots.len()
                && i < b.work.doc.pages.len()
                && cache[i]
                    .as_ref()
                    .is_none_or(|entry| entry.0.id == b.work.doc.pages[i].id)
        };
        if !b.work.live.invalidated.iter().all(valid) {
            return Err("Unverified preview slot".into());
        }
        Ok(())
    }
}

#[cfg(test)]
pub(in crate::book) struct Work(Completion<Basis>, handoff::Causes);

// Uninterrupted convenience for the A04 fixtures. Interruption tests keep
// the Handoff itself until it has transferred ownership to Work.
#[cfg(test)]
pub(in crate::book) fn start(book: &mut Book, editor: &Editor) -> R<Work> {
    handoff::Handoff::begin(book, editor)?.complete(book, editor)
}
#[cfg(test)]
impl Work {
    pub(in crate::book) fn causes(&self) -> (Option<&str>, Option<&str>) {
        (self.1.original.as_deref(), self.1.latest.as_deref())
    }
    pub(in crate::book) fn next(&self) -> Next {
        self.0.next()
    }
    pub(in crate::book) fn step(&mut self, book: &mut Book, editor: &Editor) -> R<()> {
        self.1.record(self.0.step(&mut Current { book, editor }))
    }
    pub(in crate::book) fn until(&mut self, book: &mut Book, editor: &Editor, next: Next) -> R<()> {
        while self.next() != next {
            self.step(book, editor)?;
        }
        Ok(())
    }
    pub(in crate::book) fn finish(
        &mut self,
        book: &mut Book,
        editor: &Editor,
    ) -> R<native::PageReview> {
        let review = self
            .1
            .record(self.0.finish(&mut Current { book, editor }, Ok))?;
        book.work.finish_proposal(editor);
        Ok(review)
    }
    pub(in crate::book) fn interrupt_review(
        &mut self,
        book: &mut Book,
        editor: &Editor,
    ) -> R<native::PageReview> {
        self.1
            .record(self.0.finish(&mut Current { book, editor }, |_| {
                Err("Interrupted delivery".into())
            }))
    }
}

impl Current<'_, '_, '_> {
    pub(super) fn same_work(&self, expected: &Basis) -> bool {
        let b = &self.book;
        Arc::ptr_eq(&expected.session, &b.session)
            && expected.owner == (b.active, b.page, b.viewing.browse)
            && expected.live == b.work.live
            && expected.pages == b.work.doc.pages
            && expected.stories == b.work.doc.stories
            && expected.saved == b.changes.saved_pages
            && expected.artwork.same_history(&b.work.art)
            && expected.assets == b.work.doc.assets
            && expected.inline == b.work.inline
            && expected.positions == b.work.paging.positions
            && expected.pagination == b.work.paging.inputs
            && expected.order == b.work.paging.order
            && expected.dirty == (b.changes.history_dirty, b.changes.dirty)
            && expected.diagnostic == b.work.paging.overflow_error
            && expected.held == self.gesture_active()
            && expected.file == (b.disk.path.clone(), b.disk.identity, b.disk.hash)
            && expected.attempt == b.disk.storage.attempt_state()
            && expected.editors.len() == b.editors.len()
            && expected.editors.iter().enumerate().all(|(i, version)| {
                let slot = b.editors[i].as_ref();
                slot.is_none() == (i == b.active)
                    && match slot {
                        Some(e) => version.matches(e, &b.work.doc.stories[i]),
                        None => version.matches(self.editor, &b.work.doc.stories[i]),
                    }
            })
    }
}
