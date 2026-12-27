//! Record the edit focus a search opened on, and refuse any row once that focus has moved.
use super::CHANGED;
use crate::book::{Book, R, pages};
use verity_studio::Selection;

pub(super) struct Focus {
    page: String,
    visible: Option<pages::EditTarget>,
    story: String,
    selecting: bool,
    targets: Selection,
}

impl Focus {
    pub(super) fn capture(b: &Book) -> Self {
        Self {
            visible: b.work.edit_target(b.work.rank(b.visible_page())),
            page: b.work.doc.pages[b.page].id.clone(),
            story: b.work.doc.stories[b.active].id.clone(),
            selecting: b.transform.enabled,
            targets: b.selected_targets().clone(),
        }
    }
    pub(super) fn check(&self, b: &Book) -> R<()> {
        if b.work
            .doc
            .pages
            .get(b.page)
            .is_some_and(|p| p.id == self.page)
            && self
                .visible
                .as_ref()
                .is_some_and(|target| b.work.resolve_edit(target).ok() == Some(b.visible_page()))
            && b.work
                .doc
                .stories
                .get(b.active)
                .is_some_and(|s| s.id == self.story)
            && self.selecting == b.transform.enabled
            && self.targets == *b.selected_targets()
        {
            Ok(())
        } else {
            Err(CHANGED.into())
        }
    }
}
