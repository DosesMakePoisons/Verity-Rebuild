//! Build native pages and their editors off the book. Only the caller owns
//! reading order, publication, selection and the history step.
use super::*;
use page_draft::{Draft, Look, blank, duplicate};
#[cfg(test)]
use regression::page_baseline::acceptance::trial::preparation::{Stop::*, at};

struct PreparedPage<'a> {
    draft: Draft,
    observed: Page,
    editors: Vec<Editor<'a>>,
}

struct Batch<'a> {
    live: native::Live,
    look: Look,
    pages: Vec<PreparedPage<'a>>,
}

impl<'a> Batch<'a> {
    fn new(b: &Book<'a>) -> Self {
        Self {
            live: b.work.live.clone(),
            look: b.work.page_look(),
            pages: vec![],
        }
    }

    fn push(&mut self, b: &Book<'a>, source: usize, copy: Option<Draft>) -> R<usize> {
        let slot = b.work.doc.pages.len() + self.pages.len();
        let mut draft = copy.unwrap_or_else(|| blank(slot, self.look, &b.work.format));
        #[cfg(test)]
        at(b, Native(slot))?;
        self.live.grow(source, slot)?;
        #[cfg(test)]
        at(b, Allocated(slot))?;
        let mut editors = Vec::with_capacity(draft.stories.len());
        for story in &mut draft.stories {
            #[cfg(test)]
            at(b, EditorAt(slot, editors.len()))?;
            let editor = self.live.editor(b.cap, story, b.work.format.indent)?;
            #[cfg(test)]
            at(b, Snapshot(slot, editors.len()))?;
            editor.snapshot(story)?;
            editors.push(editor);
        }
        // Shared references on a duplicate are recorded by artwork capture.
        let mut observed = draft.page.clone();
        observed.shared.clear();
        self.pages.push(PreparedPage {
            draft,
            observed,
            editors,
        });
        #[cfg(test)]
        at(b, Ready(slot))?;
        Ok(slot)
    }

    fn stage(self, b: &mut Book<'a>) {
        b.work.live = self.live;
        for PreparedPage {
            draft,
            observed,
            editors,
        } in self.pages
        {
            b.work.inline.extend(draft.links);
            b.work.art.observed.push(observed);
            b.work.doc.pages.push(draft.page);
            b.work.doc.stories.extend(draft.stories);
            b.editors.extend(editors.into_iter().map(Some));
            b.viewing.previews.borrow_mut().push(None);
        }
    }
}

impl<'a> Book<'a> {
    #[cfg(test)]
    pub(in crate::book) fn create_page(
        &mut self,
        e: &Editor<'a>,
        source: usize,
        copy: bool,
    ) -> R<usize> {
        self.prepare_page(e, source, copy).map(|(slot, _)| slot)
    }

    pub(super) fn prepare_page(
        &mut self,
        e: &Editor<'a>,
        source: usize,
        copy: bool,
    ) -> R<(usize, Option<Draft>)> {
        #[cfg(test)]
        regression::page_baseline::acceptance::trial::preparation::begin(self, e)?;
        let draft = copy.then(|| duplicate(self, e, source)).transpose()?;
        let mut batch = Batch::new(self);
        let slot = batch.push(self, source, draft)?;
        // Retain exactly the remapped page, snapshots and links, independently
        // of the observed baseline used to capture shared references.
        let expected = copy.then(|| batch.pages[0].draft.clone());
        batch.stage(self);
        Ok((slot, expected))
    }

    // Each extra part follows the previous addition in the same private
    // revision. A later failure drops the entire batch, including its IDs.
    pub(in crate::book) fn stage_blanks(
        &mut self,
        mut source: usize,
        count: usize,
    ) -> R<Vec<native::Growth>> {
        let mut batch = Batch::new(self);
        let mut growth = Vec::with_capacity(count);
        for _ in 0..count {
            let slot = batch.push(self, source, None)?;
            growth.push(batch.live.growth(slot, source)?);
            source = slot;
        }
        batch.stage(self);
        Ok(growth)
    }
}
