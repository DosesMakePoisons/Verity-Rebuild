//! Reversible page work under the exclusive book borrow. Earlier typing has
//! already been accepted. No visit or other reader runs inside this boundary.
//! Owns the checkpoint shared by page commands and insert replay, with its
//! capture, restore and refusal. `command` sequences the page candidate.
use crate::book::destination::Destination;
use crate::book::page_order::Sequence;
use crate::book::pages::Action;
#[cfg(test)]
use crate::book::regression;
use crate::book::{Book, R, art, native, overflow};
use crate::editing::acceptance::Failure;
use crate::editor::Editor;
use std::collections::BTreeMap;

mod add;
mod command;

pub(super) struct Accepted {
    pub(super) page: usize,
    pub(super) fallback: Option<Destination>,
}

struct Checkpoint {
    live: native::Live,
    art: art::History,
    stories: usize,
    links: usize,
    order: Vec<usize>,
    positions: BTreeMap<(usize, u64), usize>,
    browse: Option<usize>,
    flags: (bool, bool, bool),
    pagination: Option<overflow::Inputs>,
    diagnostic: Option<overflow::Diagnostic>,
}

impl Checkpoint {
    fn capture(b: &Book) -> R<Self> {
        // New stories and links can only be appended. Existing pages have
        // already been observed by publication, including shared artwork.
        if b.work.art.observed != b.work.doc.pages
            || b.work.live.story_count() != b.work.doc.stories.len()
        {
            return Err("Finish the earlier edit before changing pages".into());
        }
        Ok(Self {
            live: b.work.live.clone(),
            art: b.work.art.clone(),
            stories: b.work.doc.stories.len(),
            links: b.work.inline.len(),
            order: b.work.paging.order.clone(),
            positions: b.work.paging.positions.clone(),
            browse: b.viewing.browse,
            flags: (
                b.changes.dirty,
                b.changes.history_dirty,
                b.refused.warned_close,
            ),
            pagination: b.work.paging.inputs.clone(),
            diagnostic: b.work.paging.overflow_error.clone(),
        })
    }
    fn refuse(self, b: &mut Book, failure: Failure) -> String {
        let appended = b.work.doc.pages.len() != self.art.observed.len();
        self.restore(b);
        let reason = failure.withdraw(&mut b.refused.failed_input);
        if appended {
            format!("The page command stopped. No page change was made. {reason}")
        } else {
            reason
        }
    }

    fn restore(self, b: &mut Book) {
        b.work.live = self.live;
        b.work.art = self.art;
        b.work.doc.pages.clone_from(&b.work.art.observed);
        b.work.doc.stories.truncate(self.stories);
        b.editors.truncate(self.stories);
        b.work.inline.truncate(self.links);
        b.work.paging.order = self.order;
        b.work.paging.positions = self.positions;
        b.viewing.browse = self.browse;
        (
            b.changes.dirty,
            b.changes.history_dirty,
            b.refused.warned_close,
        ) = self.flags;
        b.work.paging.inputs = self.pagination;
        b.work.paging.overflow_error = self.diagnostic;
        b.invalidate_page_order();
    }
}

impl<'a> Book<'a> {
    pub(super) fn try_page(
        &mut self,
        e: &Editor<'a>,
        cmd: Action,
        seq: Sequence,
    ) -> R<Option<Accepted>> {
        let checkpoint = Checkpoint::capture(self)?;
        #[cfg(test)]
        regression::page_baseline::acceptance::trial::addition::start(self, e)?;
        match self.stage_page(e, (cmd, seq), &checkpoint) {
            Ok(focus) => Ok(focus),
            Err(failure) => Err(checkpoint.refuse(self, failure)),
        }
    }

    // Replay only rearranges existing slots. The caller must leave editor
    // exchange and caret changes until this reversible work succeeds.
    pub(in crate::book) fn try_replay<T>(&mut self, stage: impl FnOnce(&mut Self) -> R<T>) -> R<T> {
        let checkpoint = Checkpoint::capture(self)?;
        stage(self).inspect_err(|_| checkpoint.restore(self))
    }

    pub(in crate::book) fn surviving_view(&self, e: &Editor<'a>, focus: usize) -> R<Destination> {
        let page = std::iter::once(focus)
            .chain(self.work.paging.order.iter().copied())
            .find(|&page| {
                self.work
                    .doc
                    .stories
                    .iter()
                    .any(|t| t.frames.iter().any(|f| f.page == page))
            })
            .ok_or("No surviving page has a text frame")?;
        self.plan_visit(e, page)
    }
}
