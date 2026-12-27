//! Keep the accepted geometry on the same verified path as linked typing.
//! A resize has no withdrawable text draft and cannot be remeasured as one.
use super::*;
use verity_door::story::Stamp;

impl FlowHost<'_> {
    pub(crate) fn record_resize(&mut self, stamp: Stamp, revision: u64, origin: usize) {
        if let Some(stage) = &mut self.staged {
            stage.resize = Some(origin);
            self.mark_committed(stamp, revision);
        }
    }

    // The retained binding belongs to exactly one accepted story and page map.
    pub(crate) fn can_restore(&self, book: &Book, revision: u64) -> bool {
        let live = &book.work.live;
        book.work.doc.stories.get(book.active) == Some(&self.template)
            && self.source == live.document
            && self.slots == live.slots
            && self
                .page_keys
                .iter()
                .eq(book.work.doc.pages.iter().map(|p| &p.id))
            && live.bases.get(&self.template.id) == Some(&self.run.owner.value())
            && live.versions.get(&self.template.id) == Some(&revision)
    }

    pub(crate) fn resize_origin(&self) -> Option<usize> {
        let stage = self.staged.as_ref()?;
        stage.resize.filter(|_| stage.completed.get().is_none())
    }
}

impl Book<'_> {
    pub(crate) fn pending_resize(&self) -> Option<usize> {
        self.refused.resume.as_ref()?.resize
    }
}
