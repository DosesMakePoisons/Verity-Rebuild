//! Keep the editor and both cursors in place until the whole insert is ready.
use super::*;
use crate::book::destination::Destination;

impl Step {
    // Single parts, same-size edits and shrink use ordinary artwork records.
    // Look for the model change (or a new part), not a move of existing art.
    pub(super) fn is_insert(&self) -> bool {
        self.insert.is_some()
            || (self.frames.is_none()
                && self.movement.is_none()
                && self.growth.is_none()
                && self.detached.is_empty()
                && self.before.sequence == self.after.sequence
                && std::iter::once((&self.before, &self.after))
                    .chain(self.peers.iter().map(|(a, b)| (a, b)))
                    .any(|(a, b)| changed_model(a, b)))
    }
}

fn changed_model(before: &Page, after: &Page) -> bool {
    after
        .objects
        .iter()
        .filter(|o| o.insert.is_some())
        .any(|o| {
            before
                .objects
                .iter()
                .find(|old| old.id == o.id)
                .is_none_or(|old| old.insert != o.insert)
        })
}

impl<'a> Book<'a> {
    pub(super) fn replay_insert(&mut self, e: &mut Editor<'a>, step: &Step, redo: bool) -> R<()> {
        let select = self.transform.enabled;
        let (visit, changed) = self.try_replay(|b| b.stage_insert(e, step, redo))?;
        if let Some(destination) = visit {
            self.display_visit(e, destination);
            self.transform.enabled = select;
        }
        if let Some(insert) = &step.insert {
            insert.select(self, redo);
        } else if !select {
            self.select_art(changed.filter(|_| self.viewing.browse.is_none()));
        } else if self.selected_targets().iter().any(|target| match target {
            verity_studio::Target::Object(id) => !self.work.doc.pages[self.page]
                .objects
                .iter()
                .any(|o| o.id == *id),
            verity_studio::Target::Frame(_) => false,
        }) {
            self.clear_object_selection();
        }
        Ok(())
    }

    fn stage_insert(
        &mut self,
        e: &Editor<'a>,
        step: &Step,
        redo: bool,
    ) -> R<(Option<Destination>, Option<usize>)> {
        let (from, to) = step.transition(redo);
        let page = self
            .work
            .doc
            .pages
            .iter()
            .position(|p| p == from)
            .ok_or("Artwork history changed")?;
        let peers = check_peers(&self.work.doc.pages, step, redo)?;
        if let Some(insert) = &step.insert {
            insert.check(step, &self.work.live.slots)?;
            insert.replay(&mut self.work.live, redo)?;
        }
        self.work.doc.pages[page].clone_from(to);
        self.work.art.observed[page].clone_from(to);
        for (slot, target) in peers {
            self.work.doc.pages[slot].clone_from(target);
            self.work.art.observed[slot].clone_from(target);
        }
        self.invalidate_page_order();
        let count = self.work.doc.pages.len();
        if step.insert.is_some() {
            self.reset_candidate(None)?;
        } else {
            self.check_candidate(None)?;
        }
        if self.work.doc.pages.len() != count || self.work.doc.pages != self.work.art.observed {
            return Err("The contents changed during insert replay.".into());
        }
        self.verify_contents_order(count)?;
        let focus = step.insert.as_ref().map_or(page, |i| i.focus);
        let visit = (step.insert.is_some() || (page != self.page && page != self.visible_page()))
            .then(|| self.plan_visit(e, focus))
            .transpose()?;
        let changed = to.objects.iter().position(|o| !from.objects.contains(o));
        #[cfg(test)]
        {
            use regression::page_baseline::acceptance::trial::tables;
            tables::stop(tables::Stop::Sync)?;
        }
        self.work.live.sync(&mut self.work.doc, &self.editors, e)?;
        self.advance_artwork(usize::from(redo))?;
        self.changes.dirty = true;
        Ok((visit, changed))
    }
}
