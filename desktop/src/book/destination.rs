//! Where an editor lands. Plan the caret stops for a page, then apply them.
//! Planning only reads and may refuse. Displaying a `Destination` returns no
//! error, so a caller can hold the plan until its other checks have passed.
//! `scroll::visit` settles the old editor and moves the viewport around a
//! plan. `pages::trial` and the `art` replays return one from their
//! checkpoints. `interaction` calls `focus` for its direct routes.
use super::{Book, R};
use crate::editor::Editor;
use verity_door::story::{Identity, placement::Caret};

type Stop = (usize, (Identity, Option<Caret>));
pub(super) struct Destination {
    page: usize,
    stops: Vec<Stop>,
}

// Plan. Nothing here changes a caret, an editor or the page on show.
impl<'a> Book<'a> {
    // All checks, including the last editor on the destination, precede
    // changing a caret, switching editors or publishing a new viewport.
    pub(super) fn plan_visit(&self, e: &Editor<'a>, page: usize) -> R<Destination> {
        self.guard_publication()?;
        #[cfg(test)]
        use crate::editing::interruption::{Point::*, at};
        #[cfg(test)]
        at(VisitSync)?;
        let id = *self.work.live.slots.get(page).ok_or("Missing page")?;
        if !self.work.paging.order.contains(&page)
            || self.work.live.document.page_place(id).is_err()
        {
            return Err("Page changed. Choose the page again.".into());
        }
        #[cfg(test)]
        at(VisitLookup)?;
        let stops = self.stops(e, page, false)?;
        if stops.iter().any(|(_, (host, _))| *host != id) {
            return Err("The destination frame changed.".into());
        }
        #[cfg(test)]
        at(VisitFrames)?;
        Ok(Destination { page, stops })
    }

    fn stops(&self, e: &Editor<'a>, page: usize, keep_caret: bool) -> R<Vec<Stop>> {
        // A missing frame or invalid layout in any story must leave every
        // editor on the old sheet. Compute all caret stops before applying any.
        let mut stops = Vec::new();
        for (j, slot) in self
            .work
            .doc
            .stories
            .iter()
            .enumerate()
            .filter_map(|(j, t)| {
                t.frames
                    .iter()
                    .position(|r| r.page == page)
                    .map(|slot| (j, slot))
            })
        {
            let editor = match self.editors.get(j) {
                Some(Some(other)) if j != self.active => other,
                Some(None) if j == self.active => e,
                _ => return Err("Story not available".into()),
            };
            stops.push((j, editor.plan_slot(slot, keep_caret && j == self.active)?));
        }
        Ok(stops)
    }
}

// Display. Apply stops that were planned against the current book.
impl<'a> Book<'a> {
    pub(super) fn display_visit(&mut self, e: &mut Editor<'a>, destination: Destination) {
        let Destination { page, stops } = destination;
        let Some(&(i, _)) = stops.first() else {
            self.viewing.browse = Some(page);
            return;
        };
        self.apply_stops(e, page, stops);
        self.exchange(e, i);
    }

    fn apply_stops(&mut self, e: &mut Editor<'a>, page: usize, stops: Vec<Stop>) {
        for (j, stop) in stops {
            self.editors[j].as_mut().unwrap_or(e).display_slot(stop);
        }
        self.transform = Default::default();
        self.viewing.browse = None;
        self.page = page;
        e.tools.edge = None;
    }

    fn exchange(&mut self, e: &mut Editor<'a>, i: usize) {
        let mode = e.tools.mode;
        let disabled = e.tools.disabled;
        if i != self.active {
            let other = self.editors[i]
                .take()
                .expect("checked before displaying the page");
            self.editors[self.active] = Some(std::mem::replace(e, other));
            self.active = i;
        }
        e.mode(mode);
        e.tools.disabled = disabled;
    }
}

// Direct routes. Each plans and displays within one call.
impl<'a> Book<'a> {
    pub(super) fn focus(&mut self, e: &mut Editor<'a>, page: usize, i: usize) -> R<()> {
        e.guard_cancel()?;
        self.guard_publication()?;
        if i != self.active && !self.editors.get(i).is_some_and(Option::is_some) {
            return Err("Story not available".into());
        }
        self.show_page(e, page, false)?;
        self.exchange(e, i);
        Ok(())
    }

    // Use the same projection as live painting. An unrenderable reference
    // still leaves its editable source available for repair.
    pub fn follow(&mut self, e: &mut Editor<'a>) -> R<()> {
        self.guard_publication()?;
        let mut slot = e.slot_index();
        if self.linked_inline()
            && let Ok(Some(display)) = self.live_inline(self.active, e)
        {
            slot = display.slot_index();
        }
        let target = self.work.doc.stories[self.active].frames[slot].page;
        if !self.work.paging.order.contains(&target) {
            let t = &self.work.doc.stories[self.active];
            let slot = t
                .frames
                .iter()
                .position(|f| f.page == self.page)
                .ok_or("Missing visible frame")?;
            e.clamp_slot(slot)?;
            return Err(
                "This thread reaches a removed page. Undo page deletion to restore that frame."
                    .into(),
            );
        }
        if target != self.page {
            self.show_page(e, target, slot != e.slot_index())?
        }
        Ok(())
    }

    fn show_page(&mut self, e: &mut Editor<'a>, page: usize, keep_caret: bool) -> R<()> {
        let stops = self.stops(e, page, keep_caret)?;
        self.apply_stops(e, page, stops);
        Ok(())
    }
}
