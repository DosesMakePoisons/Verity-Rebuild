//! A05b. One isolated replacement and its accepted editor. No public
//! command, replay of typing, publication rollback or general Undo.
use super::*;
use crate::editing::interruption::{Point, at};
use crate::editor::boundary::Context;
use handoff::{Handoff, Pending};

const CONFLICT: &str = "Cannot verify the rejected editor draft";

pub(in crate::book) struct Draft<'a> {
    original: Option<Editor<'a>>,
    context: Context,
    uses: Vec<(i32, bool)>,
    handoff: Handoff,
    refused: bool,
    rebuilt: bool,
    original_counter: u64,
}

impl<'a> Draft<'a> {
    pub(in crate::book) fn paste(
        book: &mut Book<'a>,
        editor: &mut Editor<'a>,
        value: &str,
    ) -> R<Self> {
        book.guard_publication()?;
        check_slots(book, editor)?;
        let mut proposal = book.private_linked(editor)?;
        let text = &book.work.doc.stories[book.active];
        let uses = book.work.frame_uses(text);
        proposal.paste(value)?;
        proposal.flow.as_mut().ok_or(CONFLICT)?.reserve_draft()?;
        let context = proposal.edit_context()?;
        if !proposal.flow.as_ref().is_some_and(FlowHost::uninstalled)
            || editor.revision.checked_add(1) != Some(proposal.revision)
        {
            return Err("Expected one complete linked edit".into());
        }
        let handoff = Handoff::begin(book, &proposal)?;
        let version = &handoff.expected.editors[book.active];
        if !version.matches(&proposal, &book.work.doc.stories[book.active]) {
            return Err(CONFLICT.into());
        }
        Ok(Self {
            original: Some(std::mem::replace(editor, proposal)),
            context,
            uses,
            handoff,
            refused: false,
            rebuilt: false,
            original_counter: book.work.live.document.snapshot().counter,
        })
    }

    // Keep both complete stories readable even if a different editor or
    // book now occupies the display slot.
    pub(in crate::book) fn review(&self) -> R<(&str, String, String)> {
        let original = self.original.as_ref().ok_or(CONFLICT)?;
        let basis = &self.handoff.expected;
        let i = basis.owner.0;
        let text = basis.editors[i].draft.as_ref().map_err(Clone::clone)?;
        let words = text
            .paragraphs
            .iter()
            .map(|p| p.text.as_str())
            .collect::<Vec<_>>()
            .join("\r\n");
        Ok((&basis.stories[i].id, original.draft_words()?, words))
    }

    pub(in crate::book) fn submit(&mut self, b: &mut Book<'a>, e: &mut Editor<'a>) -> R<Work> {
        if self.refused || self.original.is_none() {
            return Err("No first attempt due".into());
        }
        let result = self.advance(b, e, false);
        self.refused = result.is_err();
        result
    }

    pub(in crate::book) fn retry(&mut self, b: &mut Book<'a>, e: &mut Editor<'a>) -> R<Work> {
        if !self.refused {
            return Err("No rejected input".into());
        }
        self.advance(b, e, true)
    }

    fn advance(&mut self, b: &mut Book<'a>, e: &mut Editor<'a>, retry: bool) -> R<Work> {
        if !matches!(self.handoff.pending(), Pending::Validate | Pending::Install) {
            return self.handoff.complete(b, e);
        }
        let verified = self.verify(b, e);
        let stale = self.handoff.causes.record(verified)?;
        if retry && stale {
            let result = self.rebuild(b, e);
            self.handoff.causes.record(result)?;
        }
        if self.handoff.pending() == Pending::Validate {
            self.handoff.advance(b, e)?;
        }
        self.handoff.advance(b, e)?;
        if self.handoff.pending() != (Pending::First { linked: true }) {
            return Err(CONFLICT.into());
        }
        self.original = None;
        self.handoff.causes.record(at(Point::InstalledDraft))?;
        self.handoff.complete(b, e)
    }

    fn verify(&self, b: &Book, e: &Editor) -> R<bool> {
        b.guard_publication()?;
        check_slots(b, e)?;
        let x = &self.handoff.expected;
        let i = b.active;
        if self.original.is_none()
            || !Arc::ptr_eq(&x.session, &b.session)
            || x.owner != (i, b.page, b.viewing.browse)
            || x.stories != b.work.doc.stories
            || x.order != b.work.paging.order
            || x.inline != b.work.inline
            || x.saved != b.changes.saved_pages
            || x.assets != b.work.doc.assets
            || x.positions != b.work.paging.positions
            || x.pagination != b.work.paging.inputs
            || x.diagnostic != b.work.paging.overflow_error
            || x.attempt != b.disk.storage.attempt_state()
            || x.dirty.0 != b.changes.history_dirty
            || (x.dirty.1 && !b.changes.dirty)
            || !x.live.same_rows(&b.work.live)
            || x.pages.len() != b.work.doc.pages.len()
            || !same_pages(&x.pages, &b.work.doc.pages)
            || self.uses != b.work.frame_uses(&x.stories[i])
            || self.context != e.edit_context()?
            || !e.flow.as_ref().is_some_and(FlowHost::uninstalled)
            || !x.editors[i].matches(e, &x.stories[i])
            || x.file != (b.disk.path.clone(), b.disk.identity, b.disk.hash)
            || !x.artwork.same_history(&b.work.art)
            || !same_editors(b, x)
        {
            return Err(CONFLICT.into());
        }
        Ok(x.live.document != b.work.live.document || x.pages != b.work.doc.pages)
    }

    fn rebuild(&mut self, b: &mut Book<'a>, e: &mut Editor<'a>) -> R<()> {
        if std::mem::replace(&mut self.rebuilt, true) {
            return Err("Already attempted fresh measurement".into());
        }
        let before = self.original.as_ref().ok_or(CONFLICT)?;
        let host = b.private_linked(before)?.flow.ok_or(CONFLICT)?;
        self.context = e.remeasure_draft(host)?;
        self.handoff.remeasured(b, e);
        Ok(())
    }

    pub(in crate::book) fn withdraw(
        &mut self,
        b: &mut Book<'a>,
        e: &mut Editor<'a>,
        confirm: bool,
    ) -> R<bool> {
        if !self.refused || !matches!(self.handoff.pending(), Pending::Validate | Pending::Install)
        {
            return Err("Only unaccepted input can be withdrawn".into());
        }
        let stale = self.verify(b, e)? || self.rebuilt;
        if !confirm {
            return Ok(false);
        }
        let original = self.original.as_ref().ok_or(CONFLICT)?;
        let positions = b.heading_positions(original)?;
        let fresh = if stale {
            b.private_linked(original)?.flow
        } else {
            None
        };
        at(Point::RestoreDraft)?;
        let mut restored = self.original.take().ok_or(CONFLICT)?;
        if let Some(flow) = fresh {
            restored.flow = Some(flow);
            b.work.paging.destinations.take();
            b.viewing.previews.borrow_mut().fill_with(|| None);
            // The allocator's high-water mark survives an abandoned
            // proposal. Keep it unsaved even through a quiet publish.
            b.changes.history_dirty |=
                self.original_counter != b.work.live.document.snapshot().counter;
            b.changes.dirty |= b.changes.history_dirty || b.changes.saved_pages != b.work.doc.pages;
        }
        *e = restored;
        b.work.paging.positions = positions;
        Ok(true)
    }
}

fn check_slots(b: &Book, e: &Editor) -> R<()> {
    if b.active >= b.editors.len()
        || b.editors.len() != b.work.doc.stories.len()
        || b.work.doc.pages.len() != b.work.live.slots.len()
        || b.work.doc.pages.is_empty()
        || b.editors
            .iter()
            .enumerate()
            .any(|(i, s)| s.is_none() != (i == b.active))
        || b.work.doc.stories.iter().any(|s| {
            s.frames.is_empty() || s.frames.iter().any(|f| f.page >= b.work.doc.pages.len())
        })
        || b.has_preview(e)
        || b.pending_rotation()
        || b.pending_docket()
        || b.preview_held()
    {
        return Err(CONFLICT.into());
    }
    Ok(())
}

fn same_editors(b: &Book, x: &Basis) -> bool {
    b.editors.iter().enumerate().all(|(i, s)| {
        s.as_ref()
            .is_none_or(|e| x.editors[i].matches(e, &x.stories[i]))
    })
}

// A moved picture does not change the linked frame chain. Treat other
// page changes conservatively, even when display names happen to agree.
fn same_pages(before: &[Page], current: &[Page]) -> bool {
    before.iter().zip(current).all(|(old, new)| {
        let mut allowed = old.clone();
        for (object, moved) in allowed.objects.iter_mut().zip(&new.objects) {
            object.rect[..2].copy_from_slice(&moved.rect[..2]);
        }
        allowed == *new
    })
}
