//! Page commands on the open book. Resolve a page target, check the request,
//! run Add, Duplicate, Delete or Move as one reversible trial and report it.
//! The reading sequence is read from the first physical sheet. `page_order`
//! owns the saved sequence and `page_draft` builds blank and copied pages.
use super::*;
mod follow_up;
pub(super) use follow_up::{Choice, Missed};
mod preparation;
mod target;
mod trial;
use page_order::{Sequence, initial};
pub(super) use target::EditTarget;
impl Sequence {
    pub(super) fn enabled(&self, b: &Book, n: usize) -> bool {
        self.pages.contains(&n) || b.work.doc.pages[n].auto.is_some() && !self.removed.contains(&n)
    }
    fn remove(&mut self, n: usize) {
        self.pages.retain(|p| *p != n);
        self.removed.push(n);
    }
}
pub(super) use verity_studio::pages::commands::Edit as Action;
pub(super) type PageTarget = verity_studio::pages::commands::Target<String>;

impl App<'_> {
    pub(super) fn page_action(&mut self, cmd: Action) -> R<()> {
        let b = self.book.as_mut().ok_or("Open a publication")?;
        // Publishing pending text can replace or reorder overflow pages.
        let request = target::Request::capture(b, cmd)?;
        request.check(b, &self.editor, self.drag || self.docks.dragging())?;
        let n = b.visible_page();
        b.retry_input(&self.editor)
            .map_err(|reason| b.refuse_page_input(cmd, reason))?;
        #[cfg(test)]
        regression::page_baseline::after_input(b, &self.editor)?;
        request.verify(b, &self.editor, self.drag || self.docks.dragging())?;
        let placement = target::Placement::capture(b);
        #[cfg(test)]
        regression::page_baseline::before_change(b, &self.editor)?;
        request.verify(b, &self.editor, self.drag || self.docks.dragging())?;
        let seq = placement.checked_sequence(b)?;
        #[cfg(test)]
        use regression::page_baseline::acceptance::trial::pagination as probe;
        #[cfg(test)]
        probe::start(b, &self.editor)?;
        let prior = b.work.paging.overflow_error.clone();
        let Some(focus) = b.try_page(&self.editor, cmd, seq)? else {
            return Ok(());
        };
        self.finish_page(cmd, focus, prior)?;
        self.report_page(cmd, n);
        Ok(())
    }
}
impl<'a> Book<'a> {
    pub(super) fn reset_order(&mut self) -> R<()> {
        self.work.paging.order = initial(&self.work.doc)?;
        self.invalidate_page_order();
        self.repaginate();
        Ok(())
    }
}

impl Publication {
    pub(super) fn sequence(&self) -> Sequence {
        self.doc.pages[0].sequence.clone().unwrap_or_default()
    }
    pub(super) fn insertion(&self, s: &Sequence, target: usize, after: bool) -> usize {
        let cut = self.rank(target) + usize::from(after);
        self.paging.order[..cut]
            .iter()
            .filter(|i| s.pages.contains(i))
            .count()
    }
}
