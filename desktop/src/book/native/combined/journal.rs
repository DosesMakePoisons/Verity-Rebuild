//! The native trial alone can write the two private records. Its editor
//! owns the accepted revision even when Record refuses a save.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::book) struct Receipt {
    pub(super) length: usize,
    seal: records::Stamp,
}

impl Receipt {
    pub(super) fn of(bytes: &[u8]) -> Self {
        Self {
            length: bytes.len(),
            seal: fingerprint(bytes),
        }
    }

    pub(super) fn matches_prefix(&self, bytes: &[u8]) -> bool {
        bytes.get(..self.length).map(fingerprint) == Some(self.seal)
    }

    // Recover only the requested generation. Verify the native history
    // before installing a fresh file. Both input streams stay read-only.
    pub(in crate::book) fn recover_copy(
        self,
        cap: &Capture,
        (primary, backup): (&[u8], &[u8]),
        destination: &Path,
    ) -> R<()> {
        recovery::destination(destination)?;
        let state = ok(magazine::recover(primary, backup, self.length, self.seal))?;
        TrialJournal::install(cap, destination, state).map(drop)
    }
}

type OpenDraft<'a> = fn(&'a Capture, &[u8]) -> R<(Book<'a>, Editor<'a>)>;

pub(in crate::book) struct TrialJournal<'a> {
    book: Book<'a>,
    editor: Editor<'a>,
    // All story, image and archive records come from the current native book.
    private: Parts,
    path: PathBuf,
    length: usize,
}

impl<'a> TrialJournal<'a> {
    pub(in crate::book) fn open(cap: &'a Capture, path: &Path) -> R<Self> {
        recovery::destination(path)?;
        let bytes = ok(fs::read(path))?;
        Self::bind(cap, path, Receipt::of(&bytes), ok(magazine::read(&bytes))?)
    }

    fn install(cap: &'a Capture, path: &Path, state: (Document, Parts)) -> R<Self> {
        let bytes = ok(magazine::base(&state.0, &state.1))?;
        let mut fresh = Self::bind(cap, path, Receipt::of(&bytes), state)?;
        let (doc, parts) = fresh.snapshot()?;
        if ok(magazine::base(&doc, &parts))? != bytes {
            return Err("Recovered history changed during reopening".into());
        }
        recovery::install(path, &bytes)?;
        Ok(fresh)
    }

    // An uncertain append may already be on disk. Save the accepted
    // revision separately without touching or replaying the old journal.
    pub(in crate::book) fn save_pending_as(&mut self, path: &Path) -> R<()> {
        recovery::destination(path)?;
        if self.path == path || !self.book.changes.dirty {
            return Err("Choose a new file for the unsaved edit".into());
        }
        *self = Self::install(self.book.cap, path, self.snapshot()?)?;
        Ok(())
    }

    fn bind(
        cap: &'a Capture,
        path: &Path,
        committed: Receipt,
        (doc, parts): (Document, Parts),
    ) -> R<Self> {
        let mut private = Parts::new();
        for key in [CONTROL, POSITIONS] {
            private.insert(
                key.into(),
                parts.get(key).ok_or("Missing trial history")?.clone(),
            );
        }
        let (mut book, editor) = open_records(cap, &doc, parts)?;
        // The native projection omits the trial command. Pin the writer
        // to the complete journal that supplied this edit instead.
        book.disk.hash = committed.seal;
        Ok(Self {
            book,
            editor,
            private,
            path: path.into(),
            length: committed.length,
        })
    }

    pub(in crate::book) fn current(&self) -> (&Book<'a>, &Editor<'a>) {
        (&self.book, &self.editor)
    }

    pub(in crate::book) fn receipt(&self) -> Receipt {
        Receipt {
            length: self.length,
            seal: self.book.disk.hash,
        }
    }

    pub(in crate::book) fn snapshot(&mut self) -> R<(Document, Parts)> {
        let mut parts = self.book.magazine_parts(&self.editor)?;
        parts.extend(self.private.clone());
        // Verify the stored command against the rebuilt parts before
        // returning them. Pass image bytes through without cloning them.
        let checked = Checkpoint::read(&self.book.work.live.document, parts)?;
        let (current, records) = checked.finish()?;
        Ok((current.document, records))
    }

    // Edit a private expansion. A rejected draft cannot replace a clean
    // issue or an earlier accepted revision still waiting to be saved.
    pub(in crate::book) fn edit(
        &mut self,
        change: impl FnOnce(&mut Book<'a>, &mut Editor<'a>) -> R<()>,
    ) -> R<()> {
        self.apply(resume, change)
    }

    // Allocate on the visible order. Earlier archived pages keep their
    // slots and identities but cannot become insertion points.
    pub(in crate::book) fn grow(
        &mut self,
        change: impl FnOnce(&mut Book<'a>, &mut Editor<'a>) -> R<()>,
    ) -> R<()> {
        self.apply(open_trial, change)
    }

    fn apply(
        &mut self,
        open: OpenDraft<'a>,
        change: impl FnOnce(&mut Book<'a>, &mut Editor<'a>) -> R<()>,
    ) -> R<()> {
        let (doc, parts) = self.snapshot()?;
        let prior = ok(magazine::base(&doc, &parts))?;
        let (mut draft, mut editor) = open(self.book.cap, &prior)?;
        change(&mut draft, &mut editor)?;
        self.accept(draft.next_trial(&editor, &prior)?)
    }

    pub(in crate::book) fn history(&mut self, redo: bool) -> R<()> {
        let (doc, parts) = self.snapshot()?;
        let (next, records) = replay(self.book.cap, (&doc, None), parts, redo)?;
        self.accept((next.document, records))
    }

    fn accept(&mut self, next: (Document, Parts)) -> R<()> {
        let mut checked = Self::bind(self.book.cap, &self.path, self.receipt(), next)?;
        checked.book.changes.history_dirty = true;
        checked.book.publish(&checked.editor)?;
        checked.snapshot()?;
        checked.book.changes.saved_pages = std::mem::take(&mut self.book.changes.saved_pages);
        checked.book.disk.writer = self.book.disk.writer.take();
        checked.book.disk.storage = std::mem::take(&mut self.book.disk.storage);
        checked.book.disk.path = self.book.disk.path.clone();
        checked.book.disk.last_bytes = self.book.disk.last_bytes;
        *self = checked;
        Ok(())
    }

    // Only for a known interrupted mirror owned by this trial. Release
    // the current handle so Record can reopen and verify the primary.
    // Never try repair automatically after a failed save.
    pub(in crate::book) fn resume_owned_backup(&mut self) -> R<()> {
        self.book.disk.writer = None;
        ok(magazine::resume_backup(&self.path, self.book.disk.hash))?;
        // The fixture owns this backup independently of Book. Reopen the
        // verified pair after explicit external repair, retaining the edit.
        self.book.disk.path = None;
        self.book.disk.storage = Default::default();
        Ok(())
    }

    pub(in crate::book) fn save(&mut self) -> R<usize> {
        recovery::destination(&self.path)?;
        let (_, parts) = self.snapshot()?;
        if self.book.disk.path.is_none() {
            self.book.disk.path = Some(self.path.clone());
            let file = ok(fs::File::open(&self.path))?;
            self.book.disk.storage =
                crate::book::journal::Storage::open(&self.path, file, self.length)?;
        }
        self.book.append_journal(&self.path, parts)?;
        self.length += self.book.disk.last_bytes;
        Ok(self.book.disk.last_bytes)
    }
}

impl Book<'_> {
    // Test the two resource checks on exactly the same measured rows.
    pub(in crate::book) fn check_retired_growth(&self, editor: &Editor, pages: &[Identity]) {
        let archive = &self.work.live.archive;
        assert_eq!(archive.page_count(), pages.len());
        assert!(pages.iter().all(|page| archive.contains(page)));
        let doc = &self.work.live.document;
        assert!(self.replay_resources(doc, editor).is_some());
        assert!(self.release_resources(doc, editor).is_none());
    }
}
