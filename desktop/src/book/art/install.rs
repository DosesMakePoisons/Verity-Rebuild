//! Only the capture made by this submission can own its pages.
use super::*;
use growth::Insert;
#[cfg(test)]
use insert_probes as probe;
use std::sync::Arc;

const INVALID: &str = "Could not verify the insert Undo entry";

pub(in crate::book) struct Installation {
    token: Arc<()>,
    count: usize,
    epoch: u64,
    primary: (Page, Page),
    peers: Vec<(Page, Page)>,
    insert: Option<Insert>,
}

impl History {
    pub(in crate::book) fn begin_install(
        &mut self,
        pages: &[Page],
        growth: Vec<native::Growth>,
        (focus, selection): (usize, [Option<String>; 2]),
    ) -> R<Installation> {
        if self.add.is_some() || !self.detached.is_empty() || self.observed.len() != pages.len() {
            return Err(INVALID.into());
        }
        // The sequence sheet owns growth even when it also holds a part.
        let slot = if growth.is_empty() { focus } else { 0 };
        let primary = (self.observed[slot].clone(), pages[slot].clone());
        if primary.0 == primary.1 {
            return Err(INVALID.into());
        }
        let peers = self
            .observed
            .iter()
            .zip(pages)
            .enumerate()
            .filter(|(n, (a, b))| *n != slot && a != b)
            .map(|(_, (a, b))| (a.clone(), b.clone()))
            .collect();
        let token = Arc::new(());
        self.add = Some(token.clone());
        Ok(Installation {
            token,
            count: self.stacks[0].len(),
            epoch: self.epoch,
            primary,
            peers,
            insert: (!growth.is_empty()).then_some(Insert::new(growth, focus, selection)),
        })
    }
}

impl Installation {
    fn step<'a>(&self, h: &'a mut History) -> R<&'a mut Step> {
        if h.epoch != self.epoch.wrapping_add(1)
            || h.stacks[0].len() != self.count + 1
            || !h.stacks[1].is_empty()
            || h.add.is_some()
            || !h.detached.is_empty()
        {
            return Err(INVALID.into());
        }
        let step = h.stacks[0].last_mut().ok_or(INVALID)?;
        if !step
            .add
            .as_ref()
            .is_some_and(|t| Arc::ptr_eq(t, &self.token))
            || step.before != self.primary.0
            || step.after != self.primary.1
            || step.peers != self.peers
            || step.growth.is_some()
            || step.movement.is_some()
            || step.frames.is_some()
            || !step.detached.is_empty()
        {
            return Err(INVALID.into());
        }
        Ok(step)
    }

    pub(in crate::book) fn accept(self, b: &mut Book) -> R<()> {
        #[cfg(test)]
        probe::pushed(b)?;
        let step = self.step(&mut b.work.art)?;
        if step.insert.is_some() {
            return Err(INVALID.into());
        }
        if let Some(insert) = &self.insert {
            insert.check(step, &b.work.live.slots)?;
            step.insert = Some(insert.clone());
        }
        #[cfg(test)]
        probe::grouped(b)?;
        let step = self.step(&mut b.work.art)?;
        if step.insert != self.insert {
            return Err(INVALID.into());
        }
        step.add = None;
        Ok(())
    }
}
