//! A page command has finished. Only the destination remains outstanding.
//! This receipt belongs to the open book and never enters a magazine.
//! `finish_page` shows the accepted page through `scroll::visit` and keeps a
//! `Missed` receipt when that fails. `follow_up` spends the receipt on Again,
//! Stay or Undo, and a successful choice clears it. `pages::trial` supplies
//! the accepted result and `art` the undo of a missed Add.
use super::{Action, EditTarget, trial};
use crate::App;
use crate::book::page_order::Sequence;
use crate::book::{Book, COUNTER, R, art, overflow};
use verity_document::Identity;

#[derive(Clone, Copy)]
pub(in crate::book) enum Choice {
    Again,
    Stay,
    Undo,
}

pub(in crate::book) struct Missed {
    pub(in crate::book) request: u64,
    target: Option<EditTarget>,
    display: Vec<usize>,
    sequence: Option<Sequence>,
    native: Vec<Identity>,
    slots: Vec<Identity>,
    keys: Vec<String>,
    pub(in crate::book) undo: Option<art::UndoAdd>,
}

impl Missed {
    fn capture(b: &Book, page: usize, undo: Option<art::UndoAdd>) -> Self {
        Self {
            request: COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed),
            target: b
                .work
                .edit_target(b.work.rank(page))
                .filter(|t| b.work.resolve_edit(t) == Ok(page)),
            display: b.work.paging.order.clone(),
            sequence: b.work.doc.pages[0].sequence.clone(),
            native: b.work.live.document.pages().collect(),
            slots: b.work.live.slots.clone(),
            keys: b.work.doc.pages.iter().map(|p| p.id.clone()).collect(),
            undo,
        }
    }
    fn resolve(&self, b: &Book) -> R<usize> {
        const STALE: &str = "The page order changed. Choose the page again.";
        if self.display != b.work.paging.order
            || self.sequence != b.work.doc.pages[0].sequence
            || self.slots != b.work.live.slots
            || b.work.live.document.pages().ne(self.native.iter().copied())
            || self.keys.iter().ne(b.work.doc.pages.iter().map(|p| &p.id))
        {
            return Err(STALE.into());
        }
        b.work.resolve_edit(self.target.as_ref().ok_or(STALE)?)
    }
}

impl App<'_> {
    pub(super) fn finish_page(
        &mut self,
        cmd: Action,
        accepted: trial::Accepted,
        prior: Option<overflow::Diagnostic>,
    ) -> R<()> {
        // The page trial synchronised the accepted input and the candidate.
        // Displaying that result must never publish a third time.
        if matches!(cmd, Action::Add) {
            self.book.as_mut().unwrap().viewing.missed_visit = None;
        }
        let trial::Accepted { page, fallback } = accepted;
        if let Some(view) = fallback {
            let b = self.book.as_mut().unwrap();
            b.display_visit(&mut self.editor, view);
            b.center(&self.docks, &mut self.view);
            b.reveal_thumbnail(&mut self.docks, self.view);
            self.feedback.click = None;
            self.drag = false;
        }
        let result = self.show_visit(page);
        self.select_view();
        if let Err(cause) = result {
            let b = self.book.as_mut().unwrap();
            let undo = matches!(cmd, Action::Add)
                .then(|| art::UndoAdd::capture(b, &self.editor, page, prior).ok())
                .flatten();
            b.viewing.missed_visit = Some(Box::new(Missed::capture(b, page, undo)));
            let done = match cmd {
                Action::Add => "The page was added",
                Action::Duplicate => "The page was duplicated",
                _ => "The page command finished",
            };
            let message = format!("{done}, but the destination could not be shown. {cause}");
            self.bar.report.clone_from(&message);
            return Err(message);
        }
        Ok(())
    }
    fn select_view(&mut self) {
        self.enter_select();
        let b = self.book.as_mut().unwrap();
        if b.viewing.browse.is_some() {
            b.clear_object_selection();
        }
    }

    pub(in crate::book) fn follow_up(&mut self, request: u64, choice: Choice) -> R<()> {
        let b = self.book.as_mut().ok_or("Publication")?;
        let Some(visit) = &b.viewing.missed_visit else {
            return Ok(());
        };
        if visit.request != request {
            return Err("The visit changed. Choose the page again.".into());
        }
        b.check_edit_boundary(&self.editor)?;
        if self.drag
            || b.field_active()
            || self.bar.field.is_some()
            || !self.bar.preedit.is_empty()
            || b.gesture.is_some()
            || b.transform.drag.is_some()
            || self.docks.dragging()
            || b.has_input(&self.editor)
            || b.has_proposal(&self.editor)
            || self.editor.active_frame().is_some()
            || self.editor.tools.adjusting()
            || b.preview_held()
        {
            return Err("Finish the current edit before changing pages.".into());
        }
        let report = match choice {
            Choice::Stay => "Stayed on the current page",
            Choice::Again => {
                let page = visit.resolve(b)?;
                self.show_visit(page)?;
                "Page displayed"
            }
            Choice::Undo => {
                let page = visit.resolve(b)?;
                b.undo_missed_add(&self.editor, page)?;
                "Page addition undone"
            }
        };
        self.book.as_mut().unwrap().viewing.missed_visit = None;
        self.select_view();
        self.bar.message.clear();
        self.bar.report = report.into();
        Ok(())
    }
}

impl Book<'_> {
    pub(crate) fn visit_pending(&self) -> bool {
        self.viewing.missed_visit.is_some()
    }
}
