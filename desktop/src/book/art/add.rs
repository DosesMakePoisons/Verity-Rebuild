//! Admit exactly one page command. The token never enters saved history.
use super::*;
use movement::Movement;
use std::sync::Arc;

const INVALID: &str = "Could not verify the new page's Undo entry";

pub(in crate::book) struct PageEntry {
    capture: Arc<()>,
    previous: [Vec<Step>; 2],
    peers: Vec<(Page, Page)>,
    movement: Option<Movement>,
}

impl Book<'_> {
    // Prepare the native move before capture. The ordinary capture still owns
    // its sequence edit, including moves which leave native order unchanged.
    pub(in crate::book) fn begin_page(
        &mut self,
        cmd: pages::Action,
        copy: Option<&Page>,
    ) -> R<PageEntry> {
        let movement = match cmd {
            pages::Action::Move(from, to, after)
                if self.work.doc.pages[from].auto.is_none()
                    && self.work.doc.pages[to].auto.is_none() =>
            {
                Movement::prepare(&self.work.live, from, to, after)?
            }
            _ => None,
        };
        if let Some(m) = &movement {
            self.work.live.document = m.trial(&self.work.live, true)?;
        }
        let mut peers = vec![];
        if let Some(copy) = copy
            && !copy.shared.is_empty()
        {
            let mut bare = copy.clone();
            bare.shared.clear();
            peers.push((bare, copy.clone()));
        }
        let capture = Arc::new(());
        self.work.art.add = Some(capture.clone());
        Ok(PageEntry {
            capture,
            previous: std::mem::take(&mut self.work.art.stacks),
            peers,
            movement,
        })
    }
}

impl PageEntry {
    fn entry<'a>(&self, h: &'a mut History) -> R<&'a mut Step> {
        let [undo, redo] = &mut h.stacks;
        let [step] = undo.as_mut_slice() else {
            return Err(INVALID.into());
        };
        if !redo.is_empty()
            || !h.detached.is_empty()
            || h.add.is_some()
            || !step
                .add
                .as_ref()
                .is_some_and(|id| Arc::ptr_eq(id, &self.capture))
            || step.peers != self.peers
            || step.insert.is_some()
        {
            return Err(INVALID.into());
        }
        step.check_sequence()?;
        Ok(step)
    }

    pub(in crate::book) fn attach(&self, b: &mut Book, growth: Option<native::Growth>) -> R<()> {
        let step = self.entry(&mut b.work.art)?;
        if step.growth.is_some()
            || step.movement.is_some()
            || (growth.is_some() && self.movement.is_some())
        {
            return Err(INVALID.into());
        }
        if let Some(m) = &self.movement {
            m.check(step, &b.work.live.slots)?;
            step.movement = Some(m.clone());
        }
        if let Some(g) = growth {
            step.check_growth(&g)?;
            step.growth = Some(g);
        }
        Ok(())
    }

    pub(in crate::book) fn accept(
        self,
        h: &mut History,
        (before, after): (&Page, &Page),
        growth: Option<&native::Growth>,
    ) -> R<()> {
        let step = self.entry(h)?;
        if step.before != *before
            || step.after != *after
            || step.growth.as_ref() != growth
            || step.movement != self.movement
        {
            return Err(INVALID.into());
        }
        let mut step = h.stacks[0].pop().ok_or(INVALID)?;
        step.add = None;
        h.stacks = self.previous;
        h.push(step);
        Ok(())
    }
}
