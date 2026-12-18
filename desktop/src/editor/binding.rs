//! Resolve frame occurrences to real pages in one retained publication revision.
use super::*;
use std::sync::Arc;
use verity_document::{Change, Document, Outcome};
pub(crate) struct Binding {
    pub(super) doc: Arc<Document>,
    pub(super) docket: Identity,
    pub(crate) slots: Vec<Identity>,
    pub(super) pages: Vec<Identity>,
}
impl Binding {
    pub(crate) fn new(doc: Document, pages: Vec<Identity>) -> Result<Self, String> {
        let first = *pages.first().ok_or("Missing frame")?;
        let docket = ok(doc.page_place(first))?.docket;
        Ok(Self {
            slots: doc.pages().collect(),
            doc: Arc::new(doc),
            docket,
            pages,
        })
    }
    pub(super) fn page(&self, i: usize) -> Result<Identity, String> {
        self.pages
            .get(i)
            .copied()
            .ok_or("Missing frame host".into())
    }
    pub(super) fn temporary(cap: &Capture, t: &crate::book::Text) -> Result<Self, String> {
        let mut doc = cap.publication_base();
        let owner = Identity::STARTING_DOCKET;
        let mut hosts = std::collections::BTreeMap::new();
        let indices = t
            .frames
            .iter()
            .map(|room| {
                let index = hosts.len();
                *hosts.entry(room.page).or_insert(index)
            })
            .collect::<Vec<_>>();
        let count = ok(doc.page_count(owner))?;
        let first = doc
            .row(owner)
            .and_then(|r| r.order().next())
            .ok_or("Missing sample page")?;
        let size = ok(doc.page_facts(first))?.size;
        let changes = (count..hosts.len()).map(|i| Change::AddPage(owner, i, size));
        if let Outcome::Done(next, ..) = ok(doc.apply_group(changes))? {
            doc = next;
        }
        let ids = doc
            .row(owner)
            .ok_or("Missing temporary docket")?
            .order()
            .collect::<Vec<_>>();
        let pages = indices.into_iter().map(|i| ids[i]).collect();
        Self::new(doc, pages)
    }
}
#[cfg(test)]
impl Editor<'_> {
    pub(crate) fn binding(&self) -> (Identity, Vec<Identity>) {
        (
            self.story.stamp().owner(),
            self.plan.frames().iter().map(|f| f.page).collect(),
        )
    }
}

pub(crate) fn restore_actions(t: &crate::book::Text) -> Result<Vec<Action<'_>>, String> {
    let mut actions = vec![];
    for (i, p) in t
        .paragraphs
        .iter()
        .enumerate()
        .take(t.paragraphs.len().saturating_sub(1))
    {
        actions.push(Action::Split(P(i, p.text.len())));
    }
    // Allocate all temporary splits before importing durable IDs. Otherwise
    // a high origin in an early paragraph advances later temporary IDs.
    for (i, p) in t.paragraphs.iter().enumerate() {
        super::publication::restore_paragraph(i, p, &mut actions)?;
    }
    Ok(actions)
}
#[cfg(test)]
impl Editor<'_> {
    pub(crate) fn check_linked_resize(
        &mut self,
        reverse: bool,
        accept: bool,
    ) -> Result<(), String> {
        self.show_slot(0)?;
        self.select_all()?;
        if reverse {
            self.selection = (self.selection.1, self.selection.0)
        }
        let before = self.selection;
        let depth = self.undo.len();
        self.begin_transform(0, (0, 1), (0, 0))?;
        self.tools.bypass = true;
        self.preview_resize(View::portrait((676, 876)), (0, 60))?;
        let preview = self.selection;
        assert_eq!(
            (preview.0.source, preview.1.source),
            (before.0.source, before.1.source)
        );
        assert_ne!(before.0.page, before.1.page);
        assert_eq!(preview.0.page, preview.1.page);
        self.finish_resize(accept);
        assert_eq!(self.selection, if accept { preview } else { before });
        assert_eq!(self.undo.len(), depth + usize::from(accept));
        Ok(())
    }
}

#[cfg(test)]
impl Editor<'_> {
    pub(crate) fn shrink_linked(&mut self, accept: bool) -> Result<(), String> {
        self.show_slot(0)?;
        self.select_all()?;
        let original = self.selection;
        let depth = self.undo.len();
        self.begin_transform(0, (0, 1), (0, 0))?;
        self.tools.bypass = true;
        self.preview_resize(View::portrait((676, 876)), (0, -60))?;
        let preview = self.selection;
        assert_eq!(self.plan.frames().len(), 3);
        assert_eq!(preview.1.frame.get(), 3);
        assert_eq!(preview.1.source, original.1.source);
        self.finish_resize(accept);
        assert_eq!(self.selection, if accept { preview } else { original });
        assert_eq!(self.undo.len(), depth + usize::from(accept));
        Ok(())
    }
}
