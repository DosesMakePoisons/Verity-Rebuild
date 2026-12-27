//! A page command owns its original selection, including both ends of a drag.
//! Keep navigation targets cheap. Only a command needs native placement.
use super::*;
use verity_document::{Identity, PagePlace};

const CHANGED: &str = "Reading order changed. Choose the target again.";

#[derive(PartialEq, Eq)]
pub(in crate::book) struct EditTarget {
    pub(in crate::book) page: PageTarget,
    slot: usize,
    native: Option<(Identity, PagePlace)>,
    manual: Option<usize>,
    automatic: Option<String>,
}

impl Book<'_> {
    pub(in crate::book) fn edit_target(&self, position: usize) -> Option<EditTarget> {
        let page = self.page_target(position)?;
        let slot = self.work.paging.order[position];
        let sheet = &self.work.doc.pages[slot];
        let native = self.work.live.slots.get(slot).and_then(|&id| {
            self.work
                .live
                .document
                .page_place(id)
                .ok()
                .map(|place| (id, place))
        });
        let manual = match &self.work.doc.pages[0].sequence {
            Some(seq) => seq.pages.iter().position(|&n| n == slot),
            None => Sequence::default().pages.iter().position(|&n| n == slot),
        };
        Some(EditTarget {
            page,
            slot,
            native,
            manual,
            automatic: sheet.auto.as_ref().map(|a| a.source.clone()),
        })
    }

    pub(in crate::book) fn resolve_edit(&self, target: &EditTarget) -> R<usize> {
        // A missing binding can be the reason earlier input fails its first
        // sync. Preserve that recovery path, but never authorize an unbound edit.
        if target.native.is_none()
            || self.edit_target(target.page.position).as_ref() != Some(target)
        {
            return Err(CHANGED.into());
        }
        Ok(target.slot)
    }

    pub(in crate::book) fn verify_visible(&self, target: &EditTarget) -> R<()> {
        if self.visible_page() != self.resolve_edit(target)? {
            return Err(CHANGED.into());
        }
        Ok(())
    }
}

impl Book<'_> {
    pub(in crate::book) fn page_target(&self, position: usize) -> Option<PageTarget> {
        let page = self
            .work
            .doc
            .pages
            .get(*self.work.paging.order.get(position)?)?;
        Some(PageTarget {
            id: page.id.clone(),
            position,
        })
    }
    pub(in crate::book) fn resolve_page(&self, target: &PageTarget) -> R<usize> {
        let position = target.resolve(|i| self.page_target(i).map(|p| p.id))?;
        Ok(self.work.paging.order[position])
    }
    pub(in crate::book) fn check_page(&self, cmd: Action, editing: bool) -> R<()> {
        let n = self.visible_page();
        let deleting = matches!(cmd, Action::Delete);
        cmd.check(
            self.gesture.is_some() || self.transform.drag.is_some() || editing,
            deleting && self.work.doc.pages[n].defines(),
            !deleting
                || self.work.doc.pages[0]
                    .sequence
                    .as_ref()
                    .is_none_or(|seq| seq.pages.iter().any(|&i| i != n)),
        )?;
        Ok(())
    }
}
pub(super) struct Request {
    cmd: Action,
    shown: EditTarget,
    ends: Option<[EditTarget; 2]>,
}

impl Request {
    pub(super) fn capture(b: &Book, cmd: Action) -> R<Self> {
        let target = |slot| {
            b.work
                .paging
                .order
                .iter()
                .position(|&n| n == slot)
                .and_then(|p| b.edit_target(p))
                .ok_or("Contents has changed")
        };
        let ends = match cmd {
            Action::Move(from, to, _) if from == to => {
                return Err("Choose two different pages".into());
            }
            Action::Move(from, to, _) => Some([target(from)?, target(to)?]),
            _ => None,
        };
        Ok(Self {
            cmd,
            shown: target(b.visible_page())?,
            ends,
        })
    }

    pub(super) fn check(&self, b: &Book, e: &Editor, dragging: bool) -> R<()> {
        b.check_page(
            self.cmd,
            dragging || e.active_frame().is_some() || e.tools.adjusting(),
        )?;
        if b.preview_held() {
            return Err("Confirm or cancel the preview first".into());
        }
        Ok(())
    }

    pub(super) fn verify(&self, b: &Book, e: &Editor, dragging: bool) -> R<()> {
        b.verify_visible(&self.shown)?;
        if let Some([from, to]) = &self.ends {
            b.resolve_edit(from)?;
            b.resolve_edit(to)?;
        }
        self.check(b, e, dragging)
    }
}

// Reflow may legitimately have inserted a continuation. Compare the complete
// order only from the point where the earlier work has finished.
pub(super) struct Placement {
    native: Vec<Identity>,
    display: Vec<usize>,
    manual: Option<Sequence>,
}

impl Placement {
    pub(super) fn capture(b: &Book) -> Self {
        Self {
            native: b.work.live.document.pages().collect(),
            display: b.work.paging.order.clone(),
            manual: b.work.doc.pages[0].sequence.clone(),
        }
    }

    pub(super) fn checked_sequence(self, b: &Book) -> R<Sequence> {
        if b.work.live.document.pages().ne(self.native)
            || self.display != b.work.paging.order
            || self.manual != b.work.doc.pages[0].sequence
        {
            return Err(CHANGED.into());
        }
        Ok(self.manual.unwrap_or_default())
    }
}
