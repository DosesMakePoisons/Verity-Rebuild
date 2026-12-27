//! Prove the complete Add against the settled edit and the prepared blank.
//! The native predecessor and the next displayed manual page can differ.
use super::Checkpoint;
use crate::book::fields::Role;
use crate::book::{Book, Page, R, Text, native};
use verity_document::{Identity, PageRole};

const INVALID: &str = "Could not verify the added page";

pub(super) struct Blank {
    pub(super) growth: native::Growth,
    page: Page,
    /// The body, then the page number if the page has one.
    stories: Vec<Text>,
}

impl Blank {
    pub(super) fn prepared(b: &Book, prior: &Checkpoint, source: usize, slot: usize) -> R<Self> {
        let stories = b.work.doc.stories.get(prior.stories..).ok_or(INVALID)?;
        let page = b.work.doc.pages.get(slot).ok_or(INVALID)?;
        let fields_match = match stories {
            [_] => page.fields.is_empty(),
            [_, folio] => matches!(page.fields.get(&folio.id), Some(Role::Number(false))),
            _ => false,
        };
        if slot != prior.art.observed.len()
            || slot != prior.live.slots.len()
            || prior.art.observed.iter().any(|p| p.id == page.id)
            || !page.objects.is_empty()
            || page.auto.is_some()
            || !fields_match
        {
            return Err(INVALID.into());
        }
        Ok(Self {
            growth: b.work.live.growth(slot, source)?,
            page: page.clone(),
            stories: stories.to_vec(),
        })
    }

    pub(super) fn verify(&self, b: &Book, prior: &Checkpoint, source: usize) -> R<()> {
        let slot = self.growth.slot;
        let pages = &b.work.doc.pages;
        let old = &prior.art.observed;
        if pages.len() != slot + 1
            || b.work.art.observed != *pages
            || pages[1..slot] != old[1..]
            || pages[slot] != self.page
            || b.work.inline.len() != prior.links
            || b.work.live.story_count() != prior.stories + self.stories.len()
            || b.editors.len() != prior.stories + self.stories.len()
            || b.work.doc.stories.get(prior.stories..) != Some(self.stories.as_slice())
            || !b.changes.dirty
            || !b.changes.history_dirty
        {
            return Err(INVALID.into());
        }
        check_order(b, prior, source, slot)?;
        let (owner, id) = check_native(b, prior, source, &self.growth)?;
        let mut pairs = self.stories.iter().zip(&b.editors[prior.stories..]);
        if !pairs.all(|(story, editor)| {
            matches!(story.frames.as_slice(), [room] if room.page == slot)
                && editor
                    .as_ref()
                    .is_some_and(|e| e.binding() == (owner, vec![id]))
        }) {
            return Err(INVALID.into());
        }
        Ok(())
    }
}

fn check_order(b: &Book, prior: &Checkpoint, source: usize, slot: usize) -> R<()> {
    let mut sheet = prior.art.observed[0].clone();
    let seq = sheet.sequence.get_or_insert_default();
    let rank = prior
        .order
        .iter()
        .position(|&n| n == source)
        .ok_or(INVALID)?;
    let at = prior.order[..=rank]
        .iter()
        .filter(|n| seq.pages.contains(n))
        .count();
    // Insert before the next manual page, leaving automatic siblings together.
    let mut display = prior.order.clone();
    let cut = match seq.pages.get(at) {
        Some(next) => display.iter().position(|n| n == next).ok_or(INVALID)?,
        None => display.len(),
    };
    display.insert(cut, slot);
    seq.pages.insert(at, slot);
    if sheet != b.work.doc.pages[0] || display != b.work.paging.order {
        return Err(INVALID.into());
    }
    Ok(())
}

pub(super) fn check_native(
    b: &Book,
    prior: &Checkpoint,
    source: usize,
    growth: &native::Growth,
) -> R<(Identity, Identity)> {
    let old = &prior.live;
    let live = &b.work.live;
    let (&id, prefix) = live.slots.split_last().ok_or(INVALID)?;
    let after = *old.slots.get(source).ok_or(INVALID)?;
    let from = old.document.page_place(after).map_err(|e| e.sentence())?;
    let to = live.document.page_place(id).map_err(|e| e.sentence())?;
    let facts = old.document.page_facts(after).map_err(|e| e.sentence())?;
    let added = live.document.page_facts(id).map_err(|e| e.sentence())?;
    let mut expected = old.document.pages().collect::<Vec<_>>();
    let at = expected.iter().position(|&n| n == after).ok_or(INVALID)?;
    expected.insert(at + 1, id);
    if prefix != old.slots
        || prefix.contains(&id)
        || live.document.pages().ne(expected)
        || from.docket != to.docket
        || to.position != from.position + 1
        || added.size != facts.size
        || added.working != facts.working
        || added.role != PageRole::Authored
        || live.growth(growth.slot, source)? != *growth
    {
        return Err(INVALID.into());
    }
    Ok((from.docket, id))
}
