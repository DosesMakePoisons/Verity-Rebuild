//! A03. In-memory ownership from a committed editor draft up to A04.
//! Only isolated tests can hold this record. No command or file replay.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::book) enum Pending {
    Validate,
    Install,
    First { linked: bool },
    Uncertain,
    Transferred,
}

pub(in crate::book) struct Handoff {
    next: Pending,
    pub(super) expected: Basis,
    pub(super) causes: Causes,
}

#[derive(Default)]
pub(super) struct Causes {
    pub(super) original: Option<String>,
    pub(super) latest: Option<String>,
}
impl Causes {
    pub(super) fn record<T>(&mut self, result: R<T>) -> R<T> {
        if let Err(cause) = &result {
            self.original.get_or_insert_with(|| cause.clone());
            self.latest = Some(cause.clone());
        }
        result
    }
}

impl Handoff {
    pub(in crate::book) fn begin(book: &mut Book, editor: &Editor) -> R<Self> {
        book.guard_publication()?;
        if book.active >= book.editors.len()
            || book.editors.len() != book.work.doc.stories.len()
            || book.work.doc.pages.is_empty()
            || book.work.live.slots.len() != book.work.doc.pages.len()
            || book.work.doc.stories.iter().any(|story| {
                story.frames.is_empty()
                    || story
                        .frames
                        .iter()
                        .any(|f| f.page >= book.work.doc.pages.len())
            })
        {
            return Err("Unverified editor ownership".into());
        }
        Ok(Self {
            next: Pending::Validate,
            expected: Current { book, editor }.basis(),
            causes: Causes::default(),
        })
    }

    // Only after verifying the prior basis and preparing a private
    // measurement. Nothing in the publication changed during that operation.
    pub(super) fn remeasured(&mut self, book: &mut Book, editor: &Editor) {
        self.expected = Current { book, editor }.basis();
        self.next = Pending::Validate;
    }

    pub(in crate::book) fn pending(&self) -> Pending {
        self.next
    }

    pub(in crate::book) fn advance(&mut self, book: &mut Book, editor: &Editor) -> R<()> {
        let mut session = Current { book, editor };
        let result = self.advance_checked(&mut session);
        self.causes.record(result)
    }

    fn verify(&self, session: &Current) -> R<()> {
        if session.editor.active_frame().is_some()
            || session
                .book
                .editors
                .iter()
                .flatten()
                .any(|e| e.active_frame().is_some())
        {
            return Err("Private frame still active".into());
        }
        if !session.matches(&self.expected) {
            return Err("Cannot verify linked handoff".into());
        }
        Ok(())
    }

    fn advance_checked(&mut self, session: &mut Current) -> R<()> {
        self.verify(session)?;
        match self.next {
            Pending::Validate if session.book.linked_proposal(session.editor)? => {
                self.next = Pending::Install;
            }
            Pending::Validate if session.flow()? => {
                self.next = Pending::Uncertain;
                return Err("Unexpected linked installation".into());
            }
            Pending::Validate => self.next = Pending::First { linked: false },
            Pending::Install if session.book.linked_proposal(session.editor)? => {
                self.install(session)?
            }
            Pending::Install => return Err("Missing linked proposal".into()),
            _ => return Err("No linked installation due".into()),
        }
        Ok(())
    }

    fn install(&mut self, session: &mut Current) -> R<()> {
        // Growth owns only the sequence on the first page. Keep the
        // independent before-image for the ordinary artwork capture.
        let mut observed = session.book.work.art.observed[0].clone();
        let adopted = session.flow()?;
        self.next = Pending::Uncertain;
        let book = &mut *session.book;
        book.changes.dirty = true;
        book.changes.history_dirty = true;
        observed
            .sequence
            .clone_from(&book.work.doc.pages[0].sequence);
        book.work.art.observed[0] = observed;
        if !adopted || !book.has_installed_proposal(session.editor, &self.expected.live) {
            return Err("Cannot verify installed linked story".into());
        }
        self.expected = session.basis();
        self.next = Pending::First { linked: true };
        Ok(())
    }

    pub(in crate::book) fn complete(&mut self, book: &mut Book, editor: &Editor) -> R<Work> {
        while matches!(self.next, Pending::Validate | Pending::Install) {
            self.advance(book, editor)?;
        }
        let result = self.sync(&mut Current { book, editor }, None);
        self.causes.record(result)
    }

    // Withhold a real row target inside first sync, after the entry check.
    // Restore it before comparing the result of failed batch preparation.
    pub(in crate::book) fn without_host(
        &mut self,
        book: &mut Book,
        editor: &Editor,
        index: usize,
    ) -> R<()> {
        let result = self.sync(&mut Current { book, editor }, Some(index));
        assert!(
            result.is_err(),
            "Withheld host failed to interrupt first sync"
        );
        self.causes.record(result.map(drop))
    }

    fn sync(&mut self, session: &mut Current, missing: Option<usize>) -> R<Work> {
        let Pending::First { linked } = self.next else {
            return Err("No first sync due".into());
        };
        self.verify(session)?;
        let result = if let Some(index) = missing {
            let page = &mut session.book.work.doc.stories[index].frames[0].page;
            let original = std::mem::replace(page, usize::MAX);
            let result = session.sync(Pass::First);
            session.book.work.doc.stories[index].frames[0].page = original;
            result
        } else {
            session.sync(Pass::First)
        };
        if result.is_err() && !session.matches(&self.expected) {
            self.next = Pending::Uncertain;
        }
        let synced = result?;
        session.book.changes.dirty |= linked || synced;
        self.next = Pending::Uncertain;
        crate::editing::interruption::at(crate::editing::interruption::Point::ConfirmBatch)?;
        session.book.verify_batch(session.editor)?;
        let work = Work(
            Completion::accepted(session, linked, synced),
            std::mem::take(&mut self.causes),
        );
        self.next = Pending::Transferred;
        Ok(work)
    }
}
