//! Read desktop resources after the edited rows and destinations have settled.
//! The checks borrow the book for this review only. Unknown records stay opaque.
use super::*;
use std::collections::BTreeSet;
use verity_studio::pagination::contraction::{Evidence, HostUse};

pub(super) fn matches_story(
    doc: &Document,
    owner: Identity,
    text: &Text,
    slots: &[Identity],
) -> bool {
    story_rows(text, owner.value(), slots).is_ok_and(|rows| {
        rows.iter()
            .all(|row| doc.row(row.id).is_some_and(|r| r.own == row.own))
    })
}

type Slots = BTreeMap<Identity, usize>;

impl Book<'_> {
    // The artwork index and the reading order can differ. Match them by ID
    // and account for every page in the reading order or native archive.
    fn release_slots(&self, measured: &Document) -> Option<Slots> {
        let slots: Slots = self
            .work
            .live
            .slots
            .iter()
            .enumerate()
            .map(|(i, &p)| (p, i))
            .collect();
        let mut keys = BTreeSet::new();
        if slots.len() != self.work.doc.pages.len()
            || slots.len() != self.work.live.slots.len()
            || !self
                .work
                .doc
                .pages
                .iter()
                .all(|p| !p.id.is_empty() && keys.insert(&p.id))
            || self.work.paging.order.len() + self.work.live.archive.page_count() != slots.len()
            || page_order::initial(&self.work.doc).ok()? != self.work.paging.order
        {
            return None;
        }
        let order = self
            .work
            .paging
            .order
            .iter()
            .map(|&i| self.work.live.slots[i]);
        measured.pages().eq(order).then_some(slots)
    }

    pub(super) fn release_resources(&self, measured: &Document, editor: &Editor) -> Option<Slots> {
        if !self.work.live.archive.is_empty() {
            return None;
        }
        self.replay_resources(measured, editor)
    }

    // Reopened trials may have ordinary page-growth Redo records. Account
    // for every slot and validate the archived stories on the full rows.
    pub(super) fn replay_resources(&self, measured: &Document, editor: &Editor) -> Option<Slots> {
        let slots = self.release_slots(measured)?;
        if editor.active_frame().is_some()
            || self.gesture.is_some()
            || self.transform.drag.is_some()
            || self.pending_docket()
            || self.check_overflow().is_err()
        {
            return None;
        }
        if self.work.live.archive.is_empty() {
            check_stories(self, measured)?;
        } else {
            check_stories(self, &self.work.live.archive.combined(measured).ok()?)?;
        }
        if self.heading_positions(editor).ok()? != self.work.paging.positions {
            return None;
        }
        library::validate(&self.work.doc).ok()?;
        for page in &self.work.doc.pages {
            fields::validate(&self.work.doc, page).ok()?;
            page_order::validate(&self.work.doc, page).ok()?;
        }
        check_objects(self)?;
        (self.field_targets_resolve() && self.inline_targets_resolve()).then_some(slots)
    }

    fn field_targets_resolve(&self) -> bool {
        use fields::Role;
        self.work.doc.stories.iter().all(|t| match self.role(t) {
            Some(Role::Running) => self
                .entries(1)
                .into_iter()
                .any(|(d, _)| self.reading(d).0 <= self.rank(t.frames[0].page)),
            Some(role @ (Role::Reference(..) | Role::Paragraph(..) | Role::Template(..))) => {
                self.bound_dest(role).is_some()
            }
            Some(Role::Continue(key)) => self.destination(key).is_some_and(|i| {
                matches!(
                    self.role(&self.work.doc.stories[i]),
                    Some(Role::Contents(_))
                )
            }),
            Some(Role::Equation(key)) => self.equation_number(key).is_ok(),
            Some(Role::Measurement(key)) => {
                matches!(
                    verity_door::measure::read(&self.work.optional, key),
                    Ok(Some(_))
                )
            }
            Some(Role::Plain | Role::Heading(_) | Role::Number(_) | Role::Contents(_)) => true,
            None => match self.copy_role(t) {
                Some(Role::Template(_, key)) => self.destination(&key).is_some(),
                _ => true,
            },
        })
    }

    pub(super) fn page_evidence(
        &self,
        page: Identity,
        (owner, active): (usize, &Editor),
        slots: Option<&Slots>,
    ) -> Evidence {
        let Some(&slot) = slots.and_then(|map| map.get(&page)) else {
            return Evidence::Incomplete;
        };
        let p = &self.work.doc.pages[slot];
        if !p.objects.is_empty() || !p.angles.is_empty() || p.name != CONTINUATION_NAME {
            return Evidence::Blocked(HostUse::Artwork);
        }
        if let Some(reason) = self.work.art.page_use(slot, &p.id) {
            return Evidence::Blocked(reason);
        }
        if p.auto.is_some()
            || p.sequence.is_some()
            || !p.shared.is_empty()
            || !p.levels.is_empty()
            || !p.fields.is_empty()
            || self.editors.iter().enumerate().any(|(i, editor)| {
                i != owner
                    && editor.as_ref().map_or_else(
                        || active.history_uses_page(page, slot),
                        |e| e.history_uses_page(page, slot),
                    )
            })
        {
            return Evidence::Blocked(HostUse::Dependency);
        }
        // The first page may have changed colour after growth. A mismatch
        // alone cannot establish who changed the continuation's paper.
        let first = self.work.doc.stories[owner].frames[0].page;
        if p.paper != self.work.doc.pages[first].paper
            || !self.work.optional.is_empty()
            || self.work.extension_required
            || self.work.doc.pages != self.work.art.observed
        {
            return Evidence::Incomplete;
        }
        Evidence::Clear
    }
}

// A story key alone is insufficient. Check its native owner, ordered
// paragraphs (including serials), text, formatting and frame assignments.
fn check_stories(book: &Book, doc: &Document) -> Option<()> {
    let mut seen = BTreeSet::new();
    if book.work.doc.stories.len() != book.work.live.bases.len()
        || book.editors.len() != book.work.doc.stories.len()
    {
        return None;
    }
    for (i, t) in book.work.doc.stories.iter().enumerate() {
        let owner = local(*book.work.live.bases.get(&t.id)?, 0).ok()?;
        if !seen.insert(owner)
            || t.frames.is_empty()
            || !matches_story(doc, owner, t, &book.work.live.slots)
        {
            return None;
        }
        if i != book.active
            && book.work.live.versions.get(&t.id) != Some(&book.editors[i].as_ref()?.revision)
        {
            return None;
        }
    }
    Some(())
}

fn check_objects(book: &Book) -> Option<()> {
    let mut objects = BTreeSet::new();
    for object in book.work.doc.pages.iter().flat_map(|p| &p.objects) {
        if object.id.is_empty() || !objects.insert(&object.id) || !object.extensions.is_empty() {
            return None;
        }
        if let Some(asset) = &object.asset {
            book.work.doc.assets.get(asset)?;
            book.pictures.images.get(asset)?;
        }
    }
    let mut anchors = book
        .work
        .doc
        .stories
        .iter()
        .flat_map(|s| &s.frames)
        .filter_map(|f| f.anchor.as_ref());
    anchors.all(|id| objects.contains(id)).then_some(())
}

// A03 test adapter. Check the entire resulting batch against the installed
// rows, including the archive projection, before handing over to completion.
impl Book<'_> {
    pub(in crate::book) fn verify_batch(&self, active: &Editor) -> R<()> {
        let full = self.work.live.archive.combined(&self.work.live.document)?;
        check_stories(self, &full).ok_or("Unverified story batch")?;
        let key = &self.work.doc.stories[self.active].id;
        if self.work.live.rescan
            || self.work.live.versions.get(key) != Some(&active.revision)
            || self.work.live.versions.len() != self.work.live.bases.len()
        {
            return Err("Incomplete revision bookkeeping".into());
        }
        Ok(())
    }
}
