//! Verify an automatic text proposal before installation and on resume. A revision alone
//! cannot attest to an editor commit or identify a continuation.
use super::*;
use crate::book::native::evidence::matches_story;
use verity_door::story::Stamp;

impl FlowHost<'_> {
    // Only the editor calls this, after hosts, Undo and selection are in place.
    pub(crate) fn mark_committed(&mut self, stamp: Stamp, revision: u64) {
        if let Some(stage) = &mut self.staged {
            stage.committed = Some((stamp, revision));
        }
    }

    pub(crate) fn proposal_id(&self) -> Option<Arc<()>> {
        self.staged.as_ref().map(|stage| stage.identity.clone())
    }

    fn validate(&self, book: &Book, editor: &Editor, stage: &Staged) -> R<()> {
        let live = &book.work.live;
        let current = &book.work.doc.stories[book.active];
        let owner = self.run.owner;
        let Some((stamp, revision)) = &stage.committed else {
            return Err("Unfinished linked editor commit".into());
        };
        if stage.installed.get()
            || editor.revision != *revision
            || !editor.matches_draft(stamp)
            || stamp.owner() != self.run.docket
            || live.bases.get(&current.id) != Some(&owner.value())
            || live
                .versions
                .get(&current.id)
                .and_then(|v| v.checked_add(1))
                != Some(*revision)
            || live.rescan
            || self.template != *current
            || self.source != live.document
            || self.slots != live.slots
            || self.capacity != live.growth_base()?
            || !self
                .page_keys
                .iter()
                .eq(book.work.doc.pages.iter().map(|p| &p.id))
            || !matches_story(&self.source, owner, current, &self.slots)
            || self.protected != book.protected_frames(current)
        {
            return Err("Linked source or editor changed".into());
        }
        let mut text = current.clone();
        editor.snapshot(&mut text)?;
        let pages = text.frames.iter().map(|f| stage.slots.get(f.page).copied());
        if stage.slots != editor.slots
            || !stage.slots.starts_with(&self.slots)
            || pages.ne(editor.binding().1.into_iter().map(Some))
            || editor.page_step(false) != stage.growth
            || !matches_story(&stage.doc, owner, &text, &stage.slots)
            || text.frames.len() < self.protected
        {
            return Err("Linked result or page history changed".into());
        }
        self.check_release(book, stage, &text)?;
        self.check_order(book, stage)
    }

    fn check_order(&self, book: &Book, stage: &Staged) -> R<()> {
        let mut order = page_order::initial(&book.work.doc)?;
        if order != book.work.paging.order
            || book.work.art.observed.len() != book.work.doc.pages.len()
            || book.viewing.previews.borrow().len() != book.work.doc.pages.len()
            || book.work.art.observed[0].sequence != book.work.doc.pages[0].sequence
            || book.work.art.observed[0].id != book.work.doc.pages[0].id
            || self
                .source
                .pages()
                .map(Some)
                .ne(order.iter().map(|&i| self.slots.get(i).copied()))
        {
            return Err("Unverified original page sequence".into());
        }
        for &(slot, prior) in &stage.growth {
            let at = order
                .iter()
                .position(|&i| i == prior)
                .ok_or("Missing predecessor")?;
            order.insert(at + 1, slot);
        }
        if stage
            .doc
            .pages()
            .map(Some)
            .ne(order.iter().map(|&i| stage.slots.get(i).copied()))
        {
            return Err("Unverified continuation order".into());
        }
        Ok(())
    }
}

impl Book<'_> {
    // Only a fully verified proposal may take the linked path. A parked
    // proposal cannot be installed via the active editor or ordinary sync.
    pub(in crate::book) fn linked_proposal(&self, editor: &Editor) -> R<bool> {
        for (story, parked) in self
            .work
            .doc
            .stories
            .iter()
            .zip(&self.editors)
            .filter_map(|(t, slot)| Some((t, slot.as_ref()?)))
        {
            self.verify_parked(story, parked)?;
        }
        if let Some(host) = &editor.flow
            && let Some(stage) = &host.staged
            && stage.completed.get().is_none()
        {
            host.validate(self, editor, stage)?;
            return Ok(true);
        }
        // A completed proposal returning to focus needs the same proof as
        // a parked one. It must not start a second adoption.
        self.verify_parked(&self.work.doc.stories[self.active], editor)?;
        Ok(false)
    }

    // Equal versions also occur between adoption and completion. Only the
    // successful delivery of this exact proposal permits it to be parked.
    pub(in crate::book) fn finish_proposal(&self, editor: &Editor) {
        if let Some(host) = &editor.flow {
            host.prior.take();
        }
        if let Some(stage) = editor.flow.as_ref().and_then(|host| host.staged.as_ref()) {
            stage
                .completed
                .get_or_init(|| self.work.doc.pages.iter().map(|p| p.id.clone()).collect());
        }
    }

    fn verify_parked(&self, story: &Text, editor: &Editor) -> R<()> {
        let Some(host) = &editor.flow else {
            return self.verify_ordinary(story, editor);
        };
        let Some(stage) = &host.staged else {
            return self.verify_ordinary(story, editor);
        };
        let conflict = "Another editor owns a proposal";
        let keys = stage.completed.get().ok_or(conflict)?;
        let (stamp, revision) = stage.committed.as_ref().ok_or(conflict)?;
        if editor.revision != *revision
            || !editor.matches_draft(stamp)
            || host.template.id != story.id
            || self.work.live.versions.get(&story.id) != Some(revision)
            || self.work.live.bases.get(&story.id) != Some(&host.run.owner.value())
            || editor.slots != stage.slots
            || !self.work.live.slots.starts_with(&stage.slots)
            || !keys
                .iter()
                .eq(self.work.doc.pages.iter().take(keys.len()).map(|p| &p.id))
            || !matches_story(&stage.doc, host.run.owner, story, &stage.slots)
            || !matches_story(
                &self.work.live.document,
                host.run.owner,
                story,
                &self.work.live.slots,
            )
        {
            return Err(conflict.into());
        }
        Ok(())
    }

    fn verify_ordinary(&self, current: &Text, editor: &Editor) -> R<()> {
        if !self.work.live.edited(&current.id, editor.revision) {
            return Ok(());
        }
        let (docket, hosts) = editor.binding();
        if current
            .frames
            .iter()
            .map(|f| self.work.live.slots.get(f.page).copied())
            .ne(hosts.into_iter().map(Some))
            || current
                .frames
                .iter()
                .any(|f| editor.slots.get(f.page) != self.work.live.slots.get(f.page))
        {
            return Err("Changed ordinary frame binding".into());
        }
        if current.frames.len() < 2 || self.role(current).is_some() {
            return Ok(());
        }
        let page = self
            .work
            .live
            .slots
            .get(current.frames[0].page)
            .ok_or("Missing first host")?;
        let owner = checked(self.work.live.document.page_place(*page))?.docket;
        if owner != docket {
            return Err("Changed ordinary story owner".into());
        }
        let Some(Own::Docket(docket)) = self.work.live.document.row(owner).map(|row| &row.own)
        else {
            return Err("Missing story owner".into());
        };
        if docket.pagination.overflow == Overflow::Automatic {
            return Err("Missing linked measurement".into());
        }
        Ok(())
    }

    // Check the actual installed rows and allocation before permitting first sync.
    #[cfg(test)]
    pub(in crate::book) fn has_installed_proposal(&self, editor: &Editor, before: &Live) -> bool {
        self.check_installation(editor, &before.installation())
            && self.work.live.archive == before.archive
            && self.work.live.history == before.history
            && self.work.live.bases == before.bases
    }
    pub(in crate::book) fn check_installation(
        &self,
        editor: &Editor,
        before: &Installation,
    ) -> bool {
        let Some(host) = &editor.flow else {
            return false;
        };
        let Some(stage) = &host.staged else {
            return false;
        };
        let current = &self.work.doc.stories[self.active];
        let mut queue = before.invalidated.clone();
        queue.extend(
            host.template
                .frames
                .iter()
                .chain(&current.frames)
                .map(|frame| frame.page),
        );
        let mut keys = std::collections::BTreeSet::new();
        self.work.live.document == stage.doc
            && self.work.live.invalidated == queue
            && self.work.live.next == before.next.max(stage.doc.snapshot().counter / STRIDE + 1)
            && self
                .work
                .doc
                .pages
                .iter()
                .all(|p| !p.id.is_empty() && keys.insert(&p.id))
            && self.work.live.document.pages().map(Some).eq(self
                .work
                .paging
                .order
                .iter()
                .map(|&i| self.work.live.slots.get(i).copied()))
            && self.work.live.slots == stage.slots
            && self.work.live.versions.get(&current.id) == Some(&editor.revision)
            && self.work.doc.pages.len() == stage.slots.len()
            && self.work.art.observed.len() == self.work.doc.pages.len()
            && self.work.paging.order == self.sequence().pages
            && matches_story(
                &self.work.live.document,
                host.run.owner,
                current,
                &self.work.live.slots,
            )
    }
}

// The boundary needs a real, current binding even when the prior editor
// has a previously delivered measurement from an older generation.
#[cfg(test)]
impl<'a> Book<'a> {
    pub(in crate::book) fn private_linked(&self, editor: &Editor<'a>) -> R<Editor<'a>> {
        let t = &self.work.doc.stories[self.active];
        let live = &self.work.live;
        let base = *live.bases.get(&t.id).ok_or("Missing story identity")?;
        if editor
            .flow
            .as_ref()
            .and_then(|host| host.staged.as_ref())
            .is_some_and(|stage| stage.reserved && stage.completed.get().is_none())
            || live.versions.get(&t.id) != Some(&editor.revision)
            || live.rescan
            || self.role(t).is_some()
            || !matches_story(&live.document, local(base, 0)?, t, &live.slots)
        {
            return Err("No accepted editor boundary".into());
        }
        let binding = ownership::binding(&live.document, &live.slots, t)?;
        let mut copy = editor.private_editor(self.cap, t, &binding)?;
        self.prepare_flow(&mut copy)?;
        if copy.flow.is_none() {
            return Err("No automatic measurement".into());
        }
        Ok(copy)
    }

    #[cfg(test)]
    pub(in crate::book) fn frame_uses(&self, text: &Text) -> Vec<(i32, bool)> {
        text.frames
            .iter()
            .map(|f| {
                let angle = transform::angle(&self.work.doc.pages[f.page], &f.id, true);
                (angle, self.work.art.uses_frame(&f.id))
            })
            .collect()
    }
}

impl FlowHost<'_> {
    pub(crate) fn reserve_draft(&mut self) -> R<()> {
        self.staged.as_mut().ok_or("No linked draft")?.reserved = true;
        Ok(())
    }

    pub(crate) fn uninstalled(&self) -> bool {
        self.staged.as_ref().is_some_and(|stage| {
            !stage.installed.get() && stage.completed.get().is_none() && stage.committed.is_some()
        })
    }
}

impl Live {
    // An advance of the allocation counter can invalidate every proposed
    // continuation ID. Never infer unchanged ownership from the counter.
    #[cfg(test)]
    pub(in crate::book) fn same_rows(&self, current: &Self) -> bool {
        let mut prior = self.clone();
        let old = self.document.snapshot();
        let new = current.document.snapshot();
        prior.document = current.document.clone();
        old.counter <= new.counter && old.rows == new.rows && prior == *current
    }
}
impl Book<'_> {
    pub(in crate::book) fn has_proposal(&self, e: &Editor) -> bool {
        e.flow.as_ref().is_some_and(FlowHost::uninstalled)
            || self
                .editors
                .iter()
                .flatten()
                .any(|ed| ed.flow.as_ref().is_some_and(FlowHost::uninstalled))
    }
    pub(in crate::book) fn check_source(&self, e: &Editor) -> R<()> {
        let host = e.flow.as_ref().ok_or("Missing linked proposal")?;
        if host.source != self.work.live.document || host.slots != self.work.live.slots {
            return Err("Linked story changed during preview".into());
        }
        Ok(())
    }
    // Distinguish an allocator advance from a changed story, slot or page.
    pub(in crate::book) fn draft_source(&self, e: &Editor) -> R<bool> {
        let host = e.flow.as_ref().ok_or("No linked editor")?;
        let t = &self.work.doc.stories[self.active];
        let old = host.source.snapshot();
        let now = self.work.live.document.snapshot();
        if !host.uninstalled()
            || host.template != *t
            || host.slots != self.work.live.slots
            || !host
                .page_keys
                .iter()
                .eq(self.work.doc.pages.iter().map(|p| &p.id))
            || self.work.live.bases.get(&t.id) != Some(&host.run.owner.value())
            || self
                .work
                .live
                .versions
                .get(&t.id)
                .and_then(|r| r.checked_add(1))
                != Some(e.revision)
            || old.rows != now.rows
            || old.counter > now.counter
            || !e.matches_draft(&host.staged.as_ref().unwrap().committed.as_ref().unwrap().0)
        {
            return Err("Linked story changed during preview".into());
        }
        Ok(old.counter != now.counter)
    }
    pub(in crate::book) fn original_binding(&self, e: &Editor, expected: &mut Live) {
        let Some(host) = &e.flow else { return };
        expected.slots.clone_from(&host.slots);
        if host.source.snapshot().rows != self.work.live.document.snapshot().rows {
            expected.document = host.source.clone();
        }
    }
}

// publish_flow cannot touch archive, history or bases. Keep the two
// changing inputs to the installation check without cloning those tables.
pub(in crate::book) struct Installation {
    invalidated: Vec<usize>,
    next: u64,
}
impl Live {
    pub(in crate::book) fn installation(&self) -> Installation {
        Installation {
            invalidated: self.invalidated.clone(),
            next: self.next,
        }
    }
}
