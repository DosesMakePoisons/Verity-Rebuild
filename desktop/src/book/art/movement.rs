//! A manual move has one artwork step and one checked Document transition.
use super::*;
use verity_document::{Change, Document, Identity, Outcome, PagePlace};

#[derive(Clone, Serialize, Deserialize)]
pub(super) struct Movement {
    slot: usize,
    target: usize,
    after: bool,
    page: u64,
    anchor: u64,
    owner: u64,
    old: usize,
    new: usize,
    // Only the interval crossed by the drag, including the target.
    span: Vec<u64>,
}

fn location(live: &native::Live, slot: usize) -> R<(Identity, PagePlace)> {
    let id = *live.slots.get(slot).ok_or("Missing page slot")?;
    let place = live.document.page_place(id).map_err(|e| format!("{e:?}"))?;
    Ok((id, place))
}

fn interval(doc: &Document, owner: Identity, a: usize, b: usize) -> R<Vec<u64>> {
    let row = doc.row(owner).ok_or("Missing docket")?;
    Ok(row
        .order()
        .skip(a.min(b))
        .take(a.abs_diff(b) + 1)
        .map(|id| id.value())
        .collect())
}

impl Movement {
    fn prepare(live: &native::Live, slot: usize, target: usize, after: bool) -> R<Option<Self>> {
        let (page, from) = location(live, slot)?;
        let (anchor, to) = location(live, target)?;
        if from.docket != to.docket {
            return Ok(None);
        }
        let old = from.position;
        let new = to.position + usize::from(after) - usize::from(old < to.position);
        if old == new {
            return Ok(None);
        }
        Ok(Some(Self {
            slot,
            target,
            after,
            page: page.value(),
            anchor: anchor.value(),
            owner: from.docket.value(),
            old,
            new,
            span: interval(&live.document, from.docket, old, to.position)?,
        }))
    }

    pub(super) fn check(&self, step: &Step, slots: &[Identity]) -> R<()> {
        step.check_sequence()?;
        let forward = self.old < self.new;
        let (first, last) = if forward {
            (self.page, self.anchor)
        } else {
            (self.anchor, self.page)
        };
        if slots.get(self.slot).map(|id| id.value()) != Some(self.page)
            || slots.get(self.target).map(|id| id.value()) != Some(self.anchor)
            || self.old == self.new
            || self.old.max(self.new) >= slots.len()
            || self.span.first() != Some(&first)
            || self.span.last() != Some(&last)
            || self.span.len()
                != self.old.abs_diff(self.new) + 1 + usize::from(forward != self.after)
        {
            return Err("Invalid page move identities".into());
        }
        if step.growth.is_some() || !step.peers.is_empty() || self.slot == self.target {
            return Err("Mixed page movement".into());
        }
        let mut seq = step.before.sequence.clone().unwrap_or_default();
        seq.move_manual(self.slot, self.target, self.after)?;
        if Some(&seq) != step.after.sequence.as_ref() || step.before.sequence == step.after.sequence
        {
            return Err("Invalid move sequence".into());
        }
        Ok(())
    }

    // A later linked insertion before the drag shifts both ends equally.
    // Count only added slots in the same docket, then check the original
    // interval and identities as usual. Never retarget a changed interval.
    pub(super) fn account_for_growth(
        &mut self,
        live: &native::Live,
        original: &Page,
        projected: &Page,
    ) -> R<()> {
        if original.sequence == projected.sequence {
            return Ok(());
        }
        let old = original.sequence.clone().unwrap_or_default();
        let current = projected.sequence.clone().unwrap_or_default();
        let mut offset = 0;
        for &slot in current.pages.iter().take_while(|&&s| s != self.slot) {
            offset += usize::from(
                !old.pages.contains(&slot) && location(live, slot)?.1.docket.value() == self.owner,
            );
        }
        self.old = self.old.checked_add(offset).ok_or("Invalid move start")?;
        self.new = self.new.checked_add(offset).ok_or("Invalid move end")?;
        Ok(())
    }

    // Validate the original interval both on the way in and after reversing
    // the move. A changed neighbor must never redirect a saved gesture.
    pub(super) fn trial(&self, live: &native::Live, redo: bool) -> R<Document> {
        let (page, from) = location(live, self.slot)?;
        let (anchor, to) = location(live, self.target)?;
        let (expected, dest) = if redo {
            (self.old, self.new)
        } else {
            (self.new, self.old)
        };
        if page.value() != self.page
            || anchor.value() != self.anchor
            || from.docket != to.docket
            || from.docket.value() != self.owner
            || from.position != expected
        {
            return Err("Page move target changed".into());
        }
        let Outcome::Done(next, _, _) = live
            .document
            .apply(Change::MovePage(page, dest))
            .map_err(|e| format!("Page move: {e:?}"))?
        else {
            return Err("Page move no longer applies".into());
        };
        let before = if redo { &live.document } else { &next };
        let position = before
            .page_place(anchor)
            .map_err(|e| format!("{e:?}"))?
            .position;
        let insert = position + usize::from(self.after) - usize::from(self.old < position);
        if self.new != insert || interval(before, from.docket, self.old, position)? != self.span {
            return Err("Page move order changed".into());
        }
        Ok(next)
    }
}

impl Book<'_> {
    pub(in crate::book) fn commit_move(
        &mut self,
        cmd: pages::Action,
        seq: &pages::Sequence,
    ) -> R<bool> {
        let pages::Action::Move(slot, target, after) = cmd else {
            return Ok(false);
        };
        if self.doc.pages[slot].auto.is_some() || self.doc.pages[target].auto.is_some() {
            return Ok(false);
        }
        let Some(movement) = Movement::prepare(&self.live, slot, target, after)? else {
            return Ok(false);
        };
        let before = self.doc.pages[0].clone();
        let mut after = before.clone();
        after.sequence = Some(seq.clone());
        let mut step = Step::artwork(before, after);
        movement.check(&step, &self.live.slots)?;
        let next = movement.trial(&self.live, true)?;
        step.movement = Some(movement);
        self.live.document = next;
        self.doc.pages[0].clone_from(&step.after);
        self.art.observed[0].clone_from(&step.after);
        self.art.push(step);
        self.history_dirty = true;
        Ok(true)
    }
}
