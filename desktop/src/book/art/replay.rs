//! Replay a page command under the page checkpoint. The projected cover accounts for
//! later story growth. Keep the original step on the opposite stack.
use super::*;
use crate::book::destination::Destination;
#[cfg(test)]
use crate::editing::interruption::{Point::*, at};

const CHANGED: &str = "Artwork history changed";

impl<'a> Book<'a> {
    pub(super) fn replay_page(&mut self, e: &mut Editor<'a>, step: &Step, redo: bool) -> R<()> {
        let select = self.transform.enabled;
        let (fallback, destination) = self.try_replay(|b| b.prepare_replay(e, step, redo))?;
        if let Some(editor) = fallback {
            self.display_visit(e, editor);
        }
        self.display_visit(e, destination);
        self.transform.enabled = select;
        Ok(())
    }

    fn prepare_replay(
        &mut self,
        e: &Editor<'a>,
        step: &Step,
        redo: bool,
    ) -> R<(Option<Destination>, Destination)> {
        let (from, to) = step.transition(redo);
        if from != &self.work.doc.pages[0] {
            return Err(CHANGED.into());
        }
        let rank = self.work.rank(self.visible_page());
        // When contents inputs are unchanged, every other displayed slot
        // must keep its original position relative to its neighbours.
        let previous = self.work.paging.inputs.clone();
        let expected = step
            .growth
            .as_ref()
            .map(|g| self.work.replay_order(g.slot, to, redo))
            .transpose()?;
        let peers = check_peers(&self.work.doc.pages, step, redo)?;
        if let Some(m) = &step.movement {
            m.check(step, &self.work.live.slots)?;
            self.work.live.document = m.trial(&self.work.live, redo)?;
        } else if let Some(g) = &step.growth {
            step.check_growth(g)?;
            self.work.live.replay_growth(g, redo)?;
        }
        for (slot, target) in peers {
            self.work.doc.pages[slot].clone_from(target);
            self.work.art.observed[slot].clone_from(target);
        }
        self.work.doc.pages[0].clone_from(to);
        self.work.art.observed[0].clone_from(to);
        let count = self.work.doc.pages.len();
        let standing = self.standing_sequence();
        self.reset_candidate(standing.as_ref())?;
        #[cfg(test)]
        at(ReplayOrder)?;
        if self.work.doc.pages.len() != count
            || self.work.doc.pages != self.work.art.observed
            || (previous == self.work.paging.inputs
                && expected.is_some_and(|order| order != self.work.paging.order))
        {
            return Err("The contents changed during page replay. Check the page order.".into());
        }
        self.verify_contents_order(count)?;
        let page = self.work.paging.order[rank.min(self.work.total() - 1)];
        #[cfg(test)]
        at(ReplayFrame)?;
        let destination = self.plan_visit(e, page)?;
        // A browse-only target cannot keep an editor on the removed page.
        let fallback = (!self.work.paging.order.contains(&self.page)
            && !self
                .work
                .doc
                .stories
                .iter()
                .any(|s| s.frames.iter().any(|f| f.page == page)))
        .then(|| self.surviving_view(e, page))
        .transpose()?;
        // Publication already settled the editors. No new stories or
        // changes to text history belong to this step.
        #[cfg(test)]
        at(ReplaySync)?;
        self.work.live.sync(&mut self.work.doc, &self.editors, e)?;
        self.advance_artwork(usize::from(redo))?;
        self.changes.dirty = true;
        Ok((fallback, destination))
    }
}

impl Publication {
    fn replay_order(&self, slot: usize, to: &Page, redo: bool) -> R<Vec<usize>> {
        let mut order = self.paging.order.clone();
        if redo {
            // As for Add, leave automatic siblings before the next manual page.
            let manual = &to.sequence.as_ref().ok_or(CHANGED)?.pages;
            let at = manual.iter().position(|&p| p == slot).ok_or(CHANGED)?;
            let pos = match manual.get(at + 1) {
                Some(next) => order.iter().position(|p| p == next).ok_or(CHANGED)?,
                None => order.len(),
            };
            order.insert(pos, slot);
        } else {
            let pos = order.iter().position(|&p| p == slot).ok_or(CHANGED)?;
            order.remove(pos);
        }
        Ok(order)
    }
}
