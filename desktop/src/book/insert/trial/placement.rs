//! Check the native chain independently of the visible part order.
use super::*;
use verity_document::{Identity, PageRole};

const INVALID: &str = "Could not verify the insert pages";

pub(super) struct Placement {
    source: usize,
    first: usize,
    stories: usize,
    sequence: Option<page_order::Sequence>,
    native: Vec<Identity>,
    slots: Vec<Identity>,
    blanks: Vec<Text>,
    pub(super) growth: Vec<native::Growth>,
}

impl Placement {
    pub(super) fn prepare(b: &mut Book, parts: &mut Vec<(usize, usize)>, count: usize) -> R<Self> {
        let source = parts.last().ok_or(INVALID)?.1;
        let first = b.work.doc.pages.len();
        let stories = b.work.doc.stories.len();
        let mut native = b.work.live.document.pages().collect::<Vec<_>>();
        let mut sequence = b.work.doc.pages[0].sequence.clone();
        let mut growth = vec![];
        if count > parts.len() {
            let at = b.work.insertion(&b.work.sequence(), source, true);
            let pos = native
                .iter()
                .position(|id| *id == b.work.live.slots[source])
                .ok_or(INVALID)?;
            let seq = sequence.get_or_insert_default();
            growth = b.stage_blanks(source, count - parts.len())?;
            let added = first..first + growth.len();
            let next = pos + 1;
            native.splice(next..next, b.work.live.slots[added.clone()].iter().copied());
            seq.pages.splice(at..at, added.clone());
            let existing = parts.len();
            parts.extend((existing..).zip(added));
        }
        let plan = Self {
            source,
            first,
            stories,
            sequence,
            native,
            slots: b.work.live.slots.clone(),
            blanks: b.work.doc.stories[stories..].to_vec(),
            growth,
        };
        if !plan.growth.is_empty() {
            b.work.doc.pages[0].sequence.clone_from(&plan.sequence);
            #[cfg(test)]
            audit::trial::preparation::at(b, audit::trial::preparation::Stop::SequenceWritten)?;
            b.reset_candidate(None)?;
            #[cfg(test)]
            audit::trial::preparation::at(b, audit::trial::preparation::Stop::OrderRebuilt)?;
        }
        Ok(plan)
    }

    // Preparation appends observed blanks. Only the sequence may have
    // changed on existing sheets before placement starts.
    pub(super) fn baseline(&self, b: &Book) -> R<Vec<Page>> {
        let mut pages = b.work.art.observed.clone();
        pages[0].sequence.clone_from(&self.sequence);
        if b.work.doc.pages != pages {
            return Err(INVALID.into());
        }
        Ok(pages)
    }

    pub(super) fn verify(&self, b: &Book) -> R<()> {
        let first_auto = self.slots.len();
        let end = self.stories + self.blanks.len();
        if b.work.live.slots.len() != b.work.doc.pages.len()
            || !b.work.live.slots.starts_with(&self.slots)
            || b.work.doc.pages[0].sequence != self.sequence
            || b.work.live.story_count() != b.work.doc.stories.len()
            || b.editors.len() != b.work.doc.stories.len()
            || b.work.doc.stories.len() != end + 3 * (b.work.doc.pages.len() - first_auto)
            || b.work.doc.stories.get(self.stories..end) != Some(self.blanks.as_slice())
            || self.blanks.len() != self.growth.len() * 2
            || b.work
                .live
                .document
                .pages()
                .filter(|id| !b.work.live.slots[first_auto..].contains(id))
                .ne(self.native.iter().copied())
        {
            return Err(INVALID.into());
        }
        let mut previous = self.source;
        for offset in 0..self.growth.len() {
            let slot = self.first + offset;
            self.verify_blank(b, previous, offset)?;
            previous = slot;
        }
        b.verify_contents_order(first_auto)
    }

    fn verify_blank(&self, b: &Book, previous: usize, offset: usize) -> R<()> {
        let slot = self.first + offset;
        let start = self.stories + 2 * offset;
        if b.work.live.growth(slot, previous)? != self.growth[offset] {
            return Err(INVALID.into());
        }
        let doc = &b.work.live.document;
        let source = self.slots[previous];
        let id = self.slots[slot];
        let prior = doc.page_place(source).map_err(|e| e.sentence())?;
        let place = doc.page_place(id).map_err(|e| e.sentence())?;
        let facts = doc.page_facts(source).map_err(|e| e.sentence())?;
        let added = doc.page_facts(id).map_err(|e| e.sentence())?;
        if place.docket != prior.docket
            || place.position != prior.position + 1
            || added.role != PageRole::Authored
            || added.size != facts.size
            || added.working != facts.working
            || !matches!(
                b.work.doc.pages[slot]
                    .fields
                    .get(&b.work.doc.stories[start + 1].id),
                Some(fields::Role::Number(false))
            )
        {
            return Err(INVALID.into());
        }
        let bound = |i: usize| {
            matches!(b.work.doc.stories[i].frames.as_slice(),[room] if room.page==slot)
                && b.editors[i]
                    .as_ref()
                    .is_some_and(|e| e.binding() == (place.docket, vec![id]))
        };
        if !bound(start) || !bound(start + 1) {
            return Err(INVALID.into());
        }
        Ok(())
    }
}
