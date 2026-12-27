//! Rehearse one edit on private rows. Nothing here can install a page change.
//! The borrowed book pins its artwork, links, slot keys and all other history.
mod continuation;
mod growth;
#[cfg(test)]
mod journal;
#[cfg(test)]
pub(in crate::book) use journal::{Receipt, TrialJournal};
mod navigation;
#[cfg(test)]
pub(in crate::book) use navigation::TrialView;
mod records;
mod replay;
mod sequence;
mod settlement;
use super::*;
use crate::editor::history::Location;
use records::Checkpoint;
#[cfg(test)]
pub(in crate::book) use records::{CONTROL, POSITIONS};
use verity_document::PageRole;
use verity_studio::pagination::Fragment;

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Host {
    owner: u64,
    position: usize,
    growth: Growth,
}

#[derive(Clone, PartialEq, Eq)]
pub(in crate::book) struct Version {
    pub(in crate::book) document: Document,
    pub(in crate::book) order: Vec<usize>,
    pub(in crate::book) selection: [Location; 2],
    // An independent page choice. Otherwise follow the active endpoint.
    shown: Option<u64>,
    archive: Archive,
}

pub(in crate::book) struct Combined<'b, 'a> {
    book: &'b Book<'a>,
    before: &'b Document,
    before_shown: Option<u64>,
    owner: Identity,
    positions: Vec<Host>,
    measured: Option<&'b [Fragment]>,
    step: Entry,
    index: usize,
    floor: u64,
    short: Version,
}

impl<'b, 'a> Combined<'b, 'a> {
    // Only a rechecked measurement supplies pages. A text-only step
    // in a reopened test journal has no proposed pages.
    pub(super) fn capture(
        book: &'b Book<'a>,
        editor: &Editor,
        (before, owner): (&'b Document, Identity),
        group: Option<(RemovalGroup, &'b [Fragment])>,
    ) -> R<Self> {
        book.guard_publication()?;
        let (hosts, measured) = match group {
            Some((plan, fragments)) => (plan.hosts, Some(fragments)),
            None => (Vec::new(), None),
        };
        let live = &book.work.live;
        let story = &book.work.doc.stories[book.active];
        let (index, undo) = editor.undo_step(story)?;
        let valid_frames = if hosts.is_empty() {
            undo.0.frames == story.frames
        } else {
            undo.0.frames.len() > story.frames.len()
        };
        if !undo.2.is_empty()
            || !valid_frames
            || !evidence::matches_story(before, owner, &undo.0, &live.slots)
        {
            return Err("Missing original linked frames".into());
        }
        let step = stacks::encode_entry(book.cap, undo)?;
        let mut short = Version::measured(book, editor.locations());
        short.detach(&live.slots, &hosts)?;
        book.check_art_order(editor, &short.order)?;
        if let Some(expected) = measured {
            short.confirm(book, Some((owner, expected)))?;
        }
        let start = sequence::Focus {
            owner: owner.value(),
            selection: step.1,
        };
        let (before_shown, shown) = start.page_choices(editor, before, &short.document)?;
        short.shown = shown;
        Ok(Self {
            book,
            before,
            before_shown,
            owner,
            positions: hosts,
            measured,
            step,
            index,
            floor: editor.fragment_floor(),
            short,
        })
    }

    // Restore pages before restoring the story. On Redo the shorter chain
    // must match the measured draft before any page can leave the trial.
    pub(in crate::book) fn replay(&self) -> R<(Version, Version)> {
        self.replay_records(self.records()?)
    }

    pub(in crate::book) fn replay_records(&self, records: Parts) -> R<(Version, Version)> {
        let cap = self.book.cap;
        let measured = Some(&self.book.work.live.document);
        let (undo, inverse) = replay(
            cap,
            (&self.short.document, measured),
            records.clone(),
            false,
        )?;
        if &undo.document != self.before
            || undo.order != self.book.work.paging.order
            || undo.selection != self.step.1
            || undo.shown != self.before_shown
            || !undo.archive.is_empty()
        {
            return Err("Undo changed the linked story or its pages".into());
        }
        // Reload the inverse as a new operation. Redo cannot borrow the
        // original editor, its stacks or its in-memory list of positions.
        let (redo, repeated) = replay(cap, (&undo.document, measured), inverse, true)?;
        if redo != self.short || repeated != records {
            return Err("Redo changed the archived pages or history".into());
        }
        Ok((undo, redo))
    }
}

/// Only returns private rows and records. The live book has no installation path.
pub(in crate::book) fn replay(
    cap: &Capture,
    (doc, measured): (&Document, Option<&Document>),
    parts: Parts,
    redo: bool,
) -> R<(Version, Parts)> {
    let mut saved = Checkpoint::read(doc, parts)?;
    if saved.command.complete() != measured.is_none() {
        return Err("Incomplete linked history".into());
    }
    saved.apply(cap, measured, redo)?;
    saved.finish()
}

#[cfg(test)]
pub(in crate::book) fn open_trial<'a>(cap: &'a Capture, bytes: &[u8]) -> R<(Book<'a>, Editor<'a>)> {
    let (doc, parts) = ok(magazine::read(bytes))?;
    open_records(cap, &doc, parts)
}

#[cfg(test)]
fn open_records<'a>(cap: &'a Capture, doc: &Document, parts: Parts) -> R<(Book<'a>, Editor<'a>)> {
    let saved = Checkpoint::read(doc, parts)?;
    if !saved.command.complete() {
        return Err("Missing the private magazine".into());
    }
    saved.check_projection(cap)?;
    saved.open_view(cap)
}

// Only the test harness can start a new edit from a private journal.
#[cfg(test)]
pub(in crate::book) fn resume<'a>(cap: &'a Capture, saved: &[u8]) -> R<(Book<'a>, Editor<'a>)> {
    let prior = Checkpoint::expanded(saved)?;
    prior.open_view(cap)
}

// A host decision can stay the same after a picture moves or a link
// changes. Include the native page descriptions and links in the check.
// The photo bytes and the undo stacks stay with the book.
#[derive(PartialEq, Eq)]
pub(super) struct RemovalGroup {
    hosts: Vec<Host>,
    resources: records::Stamp,
    view: (usize, Option<usize>),
}

impl RemovalGroup {
    pub(super) fn proposed(book: &Book, owner: Identity, decisions: &PageReview) -> Option<Self> {
        use verity_studio::pagination::contraction::Decision;
        let mut hosts = vec![];
        for &(page, decision) in decisions {
            match decision {
                Decision::Eligible => hosts.push(Host::new(book, owner, page).ok()?),
                Decision::Retain(_) => (),
                Decision::Unresolved(_) => return None,
            }
        }
        if hosts.is_empty() {
            return None;
        }
        // A slot is permanent, but its reading position can change.
        hosts.sort_by_key(|h| h.position);
        let data = serde_json::to_vec(&(&book.work.doc.pages, &book.work.inline)).ok()?;
        Some(Self {
            hosts,
            resources: fingerprint(&data),
            view: (book.page, book.viewing.browse),
        })
    }
}

impl Host {
    fn reading_order(hosts: &[Self]) -> Vec<Self> {
        let mut pages = hosts.to_vec();
        pages.sort_by_key(|h| h.position);
        pages
    }

    fn new(book: &Book, owner: Identity, page: Identity) -> R<Self> {
        let live = &book.work.live;
        let facts = live.document.page_facts(page).map_err(|e| e.sentence())?;
        if facts.role != (PageRole::Continuation { owner }) {
            return Err("The continuation owner changed".into());
        }
        let position = book
            .work
            .paging
            .order
            .iter()
            .position(|&i| live.slots.get(i) == Some(&page))
            .ok_or("Missing continuation")?;
        let prior = position.checked_sub(1).ok_or("Missing preceding page")?;
        let growth = live.growth(
            book.work.paging.order[position],
            book.work.paging.order[prior],
        )?;
        Ok(Self {
            owner: owner.value(),
            position,
            growth,
        })
    }
}

impl Version {
    fn measured(book: &Book, selection: [Location; 2]) -> Self {
        Self {
            document: book.work.live.document.clone(),
            order: book.work.paging.order.clone(),
            archive: Archive::default(),
            selection,
            shown: None,
        }
    }

    fn detach(&mut self, slots: &[Identity], hosts: &[Host]) -> R<()> {
        if hosts.is_empty() {
            return Ok(());
        }
        // A late refusal must leave even the private version intact for
        // retry. Page rows, reading order and archive move together.
        let mut next = self.clone();
        let total = hosts.len();
        let failed = |number, why| format!("Could not set aside page {number} of {total}. {why}");
        for (index, host) in hosts.iter().rev().enumerate() {
            next.detach_one(slots, host)
                .map_err(|why| failed(index + 1, why))?;
        }
        *self = next;
        Ok(())
    }

    fn detach_one(&mut self, slots: &[Identity], host: &Host) -> R<()> {
        let slot = host.growth.slot;
        if self.order.get(host.position) != Some(&slot) {
            return Err("Continuation order changed".into());
        }
        let page = *slots.get(slot).ok_or("Missing page slot")?;
        self.document
            .check_page_frames(page, None)
            .map_err(|e| e.sentence())?;
        self.document = self
            .archive
            .replay(&self.document, (slots, &host.growth), false)?;
        self.order.remove(host.position);
        Ok(())
    }

    fn restore(&mut self, slots: &[Identity], host: &Host) -> R<()> {
        let slot = host.growth.slot;
        if host.position > self.order.len() || self.order.contains(&slot) {
            return Err("Invalid archived page order".into());
        }
        self.document = self
            .archive
            .replay(&self.document, (slots, &host.growth), true)?;
        self.order.insert(host.position, slot);
        Ok(())
    }
}

#[cfg(test)]
impl Combined<'_, '_> {
    // Exercise the real group path with a bad final predecessor, then
    // retry the same version with the original plan.
    pub(in crate::book) fn check_last_refusal(&self) -> R<()> {
        let mut version = Version::measured(self.book, self.short.selection);
        let measured = version.clone();
        let slots = &self.book.work.live.slots;
        let mut hosts = self.positions.clone();
        let last = hosts.first_mut().ok_or("Empty plan")?;
        // Only the final page claims to follow itself.
        last.growth.follow(slots[last.growth.slot]);
        let reason = version.detach(slots, &hosts).unwrap_err();
        assert_eq!(
            reason,
            "Could not set aside page 3 of 3. Page history order changed"
        );
        assert!(
            version == measured,
            "Partial page removal survived the refusal"
        );
        version.detach(slots, &self.positions)?;
        version.shown = self.short.shown;
        assert!(version == self.short);
        Ok(())
    }
}
