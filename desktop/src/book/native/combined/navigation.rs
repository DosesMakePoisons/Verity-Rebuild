//! Page identities follow the two selection endpoints and the displayed sheet
//! independently. A reading position alone cannot identify a sheet after reflow.
use super::*;
use sequence::Focus;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::book) struct Navigation {
    pub(in crate::book) anchor: Identity,
    pub(in crate::book) caret: Identity,
    pub(in crate::book) displayed: Identity,
}

impl Version {
    pub(in crate::book) fn navigation(&self, owner: u64) -> R<Navigation> {
        Focus {
            owner,
            selection: self.selection,
        }
        .navigation(&self.document, self.shown)
    }
}

impl Focus {
    // Only a fresh proposal may choose a replacement. History must restore
    // the recorded selection or refuse, even if another page has the same rank.
    pub(super) fn page_choices(
        &self,
        editor: &Editor,
        before: &Document,
        after: &Document,
    ) -> R<(Option<u64>, Option<u64>)> {
        let (page, browsing) = editor
            .flow
            .as_ref()
            .and_then(|host| host.viewed)
            .ok_or("Missing original page choice")?;
        before.page_facts(page).map_err(|e| e.sentence())?;
        let original = self.navigation(before, None)?;
        let prior = (browsing || page != original.caret).then_some(page.value());
        let next = (browsing && after.page_facts(page).is_ok()).then_some(page.value());
        Ok((prior, next))
    }

    fn navigation(&self, doc: &Document, shown: Option<u64>) -> R<Navigation> {
        let Some(Own::Story(story)) = doc.row(local(self.owner, 0)?).map(|r| &r.own) else {
            return Err("Missing story for the selection".into());
        };
        let anchor = endpoint(doc, story, self.selection[0])?;
        let caret = endpoint(doc, story, self.selection[1])?;
        let displayed = match shown {
            Some(id) => local(id, 0)?,
            None => caret,
        };
        doc.page_facts(displayed).map_err(|e| e.sentence())?;
        Ok(Navigation {
            anchor,
            caret,
            displayed,
        })
    }
}

fn endpoint(
    doc: &Document,
    story: &model::Story,
    (index, byte, occurrence): Location,
) -> R<Identity> {
    let paragraph = story.paragraphs.get(index).and_then(|&id| doc.row(id));
    if !matches!(paragraph.map(|r| &r.own), Some(Own::Paragraph(p)) if p.text.is_char_boundary(byte))
    {
        return Err("The selection no longer matches the text".into());
    }
    let frame = usize::try_from(occurrence)
        .ok()
        .and_then(|i| i.checked_sub(1))
        .and_then(|i| story.frames.get(i))
        .and_then(|&id| doc.row(id));
    let Some(Own::Frame(frame)) = frame.map(|r| &r.own) else {
        return Err("The selection no longer matches a frame".into());
    };
    doc.page_facts(frame.page).map_err(|e| e.sentence())?;
    Ok(frame.page)
}

impl Checkpoint {
    // Open an isolated native copy. The native editor verifies exact caret
    // stops, including direction and frame occurrence, before showing a page.
    pub(super) fn open_view<'a>(&self, cap: &'a Capture) -> R<(Book<'a>, Editor<'a>)> {
        let bytes = if self.current.archive.is_empty() {
            self.native_bytes()?
        } else {
            self.projected()?
        };
        let (mut book, editor) = Book::open_body(cap, &bytes, None, false)?;
        if book.work.live.document != self.current.document
            || book.work.paging.order != self.current.order
            || book.work.live.slots != self.slots
        {
            return Err("The saved story or page order changed".into());
        }
        self.restore_display(&mut book, &editor)?;
        Ok((book, editor))
    }

    // Replay also checks the destination in the native book before any
    // inverse record is written. A page rank alone cannot restore focus.
    pub(super) fn restore_display(&self, book: &mut Book, editor: &Editor) -> R<()> {
        let focus = self.command.focus();
        let story = &book.work.doc.stories[book.active].id;
        if book.work.live.bases.get(story) != Some(&focus.owner)
            || editor.locations() != focus.selection
        {
            return Err("The native selection changed during replay".into());
        }
        let choice = self.command.shown();
        let view = focus.navigation(&book.work.live.document, choice)?;
        let shown = self
            .slots
            .iter()
            .position(|&page| page == view.displayed)
            .ok_or("Missing displayed sheet")?;
        if self.slots.get(book.page) != Some(&view.caret)
            || !book.work.paging.order.contains(&shown)
        {
            return Err("The page dock no longer matches the selection".into());
        }
        let target = book
            .work
            .page_target(book.work.rank(shown))
            .ok_or("Missing page tile")?;
        if book.work.resolve_page(&target)? != shown {
            return Err("The page tile changed during layout".into());
        }
        book.viewing.browse = choice.map(|_| shown);
        Ok(())
    }
}

// The window cannot open a private journal. Only the test harness can
// carry panel state and warm thumbnails across two verified revisions.
#[cfg(test)]
pub(in crate::book) struct TrialView<'a> {
    pub(in crate::book) docks: Workspace,
    book: Book<'a>,
    editor: Editor<'a>,
    // The journal appends on Undo too. Remember its exact prefix without
    // keeping a second copy of the reader's pictures or text.
    receipt: Receipt,
}

#[cfg(test)]
impl<'a> TrialView<'a> {
    pub(in crate::book) fn open(
        cap: &'a Capture,
        bytes: &[u8],
        (v, facing): (View, bool),
    ) -> R<Self> {
        let (book, editor) = open_trial(cap, bytes)?;
        let mut docks = Workspace::default();
        docks.facing = facing;
        book.reveal_thumbnail(&mut docks, v);
        Ok(Self {
            docks,
            book,
            editor,
            receipt: Receipt::of(bytes),
        })
    }

    pub(in crate::book) fn current(&self) -> (&Book<'a>, &Editor<'a>) {
        (&self.book, &self.editor)
    }

    pub(in crate::book) fn refresh(&mut self, bytes: &[u8], v: View) -> R<bool> {
        if !self.receipt.matches_prefix(bytes) {
            return Err("This preview belongs to an earlier or different history".into());
        }
        if bytes.len() == self.receipt.length {
            return Ok(false);
        }
        let mut next = Self::open(self.book.cap, bytes, (v, self.docks.facing))?;
        let changed = self.book.disk.hash != next.book.disk.hash;
        if !changed && self.book.viewing.browse == next.book.viewing.browse {
            // A skipped Undo and Redo may leave identical native records.
            // Even then, a delayed result from between them is now stale.
            self.receipt = next.receipt;
            return Ok(false);
        }
        // All fallible checks precede the handoff. No preview pixels enter
        // the archive. The next draw repopulates only the visible slots.
        next.docks = std::mem::take(&mut self.docks);
        next.book.viewing.previews = std::mem::take(&mut self.book.viewing.previews);
        next.docks.sheet = None;
        if changed {
            next.book.invalidate_page_order();
        }
        next.book.reveal_from(&mut next.docks, v, 0);
        *self = next;
        Ok(true)
    }
}
