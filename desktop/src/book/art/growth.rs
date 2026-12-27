//! A technical insert can add several pages and change the sequence sheet itself.
use super::*;
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Insert {
    pages: Vec<native::Growth>,
    pub(super) focus: usize,
    selection: [Option<String>; 2],
}
impl Insert {
    pub(super) fn new(
        pages: Vec<native::Growth>,
        focus: usize,
        selection: [Option<String>; 2],
    ) -> Self {
        Self {
            pages,
            focus,
            selection,
        }
    }
    pub(super) fn check(&self, step: &Step, slots: &[verity_document::Identity]) -> R<()> {
        if self.pages.is_empty()
            || step.movement.is_some()
            || step.growth.is_some()
            || step.frames.is_some()
            || !step.detached.is_empty()
        {
            return Err("Invalid insert history".into());
        }
        let mut seq = step
            .after
            .sequence
            .clone()
            .ok_or("Missing insert sequence")?;
        let prior = step.before.sequence.clone().unwrap_or_default();
        if self.focus >= slots.len()
            || self
                .pages
                .iter()
                .any(|g| g.slot == self.focus || g.slot >= slots.len())
        {
            return Err("Invalid insert focus or page".into());
        }
        let start = seq
            .pages
            .iter()
            .position(|&s| s == self.pages[0].slot)
            .ok_or("Missing inserted page")?;
        let end = start.checked_add(self.pages.len()).ok_or("Insert size")?;
        if seq
            .pages
            .get(start..end)
            .is_none_or(|part| part.iter().copied().ne(self.pages.iter().map(|g| g.slot)))
        {
            return Err("Invalid insert order".into());
        }
        seq.pages.drain(start..end);
        if seq != prior {
            return Err("Unexpected insert sequence change".into());
        }
        Ok(())
    }
    pub(super) fn replay(&self, live: &mut native::Live, redo: bool) -> R<()> {
        let mut draft = live.clone();
        if redo {
            self.pages
                .iter()
                .try_for_each(|page| draft.replay_growth(page, true))?;
        } else {
            self.pages
                .iter()
                .rev()
                .try_for_each(|page| draft.replay_growth(page, false))?;
        }
        *live = draft;
        Ok(())
    }
    pub(super) fn select(&self, b: &mut Book, redo: bool) {
        let id = &self.selection[usize::from(redo)];
        let index = b.work.doc.pages[b.page]
            .objects
            .iter()
            .position(|o| Some(&o.id) == id.as_ref());
        b.select_art(index);
    }
}
impl Book<'_> {
    pub(in crate::book) fn selected_id(&self) -> Option<String> {
        self.single_art()
            .map(|i| self.work.doc.pages[self.page].objects[i].id.clone())
    }
}

impl History {
    // The recorded artwork action must own all the new slots, in order.
    pub(in crate::book) fn adds_pages(&self, redo: bool, added: std::ops::Range<usize>) -> bool {
        let Some(step) = self.stacks[usize::from(redo)].last() else {
            return false;
        };
        match (&step.growth, &step.insert) {
            (Some(page), None) => std::iter::once(page.slot).eq(added),
            (None, Some(group)) => group.pages.iter().map(|p| p.slot).eq(added),
            _ => false,
        }
    }
}
