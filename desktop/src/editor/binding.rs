//! Resolve frame occurrences to real pages in one retained publication revision.
use super::*;
use std::sync::Arc;
use verity_document::{Change, Document, Outcome};
pub(crate) struct Binding {
    pub(crate) doc: Arc<Document>,
    pub(super) docket: Identity,
    pub(crate) slots: Vec<Identity>,
    pub(super) pages: Vec<Identity>,
}
impl Binding {
    pub(crate) fn new(doc: Document, pages: Vec<Identity>) -> Result<Self, String> {
        Self::shared(Arc::new(doc), pages)
    }

    pub(crate) fn shared(doc: Arc<Document>, pages: Vec<Identity>) -> Result<Self, String> {
        let first = *pages.first().ok_or("Missing frame")?;
        let docket = ok(doc.page_place(first))?.docket;
        Ok(Self {
            slots: doc.pages().collect(),
            doc,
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
impl Editor<'_> {
    // Use the same source units as linked measurements. Each paragraph,
    // including the last, contributes one separator after its UTF-8 bytes.
    pub(crate) fn line_breaks(
        &self,
        text: &crate::book::Text,
    ) -> Result<Vec<(Identity, usize)>, String> {
        let mut offsets = vec![0usize];
        let mut total = 0;
        for p in &text.paragraphs {
            total += p.text.len() + 1;
            offsets.push(total);
        }
        let ui = self.current()?;
        let rows = ui.layout().rows();
        let mut ends = vec![];
        for (i, row) in rows.iter().enumerate() {
            let page = self.plan.frames()[row.slot.room].page;
            let end = rows
                .get(i + 1)
                .map_or(total, |next| offsets[next.start.0] + next.start.1);
            ends.push((page, end));
        }
        Ok(ends)
    }

    #[cfg(test)]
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
        self.finish_resize(accept)?;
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
        let slots = self.slots.clone();
        let depth = self.undo.len();
        self.begin_transform(0, (0, 1), (0, 0))?;
        self.tools.bypass = true;
        self.preview_resize(View::portrait((676, 876)), (0, -60))?;
        let preview = self.selection;
        assert_eq!(self.plan.frames().len(), 3);
        assert_eq!(preview.1.frame.get(), 3);
        assert_eq!(preview.1.source, original.1.source);
        let trial = self.plan.frames().to_vec();
        self.finish_resize(accept)?;
        assert_eq!(self.selection, if accept { preview } else { original });
        if !accept {
            assert_eq!(self.slots, slots);
            let plan = ok(Plan::new(trial, Direction::LeftToRight))?;
            assert!(
                self.story
                    .place(&self.story.stamp(), &plan, &self.font)
                    .is_err()
            );
            self.current()?;
        }
        assert_eq!(self.undo.len(), depth + usize::from(accept));
        Ok(())
    }
}

// The native allocator uses durable frame IDs. The editor numbers occurrences
// from one, so project the checked lines onto its actual final slots.
pub(crate) struct Projection<'a> {
    pub(super) story: Story<'a>,
    pub(super) plan: Plan<'static>,
    pub(super) slots: Vec<Identity>,
    pub(super) selection: Selection,
}

impl Binding {
    pub(crate) fn project<'a>(
        self,
        (cap, text): (&'a Capture, &crate::book::Text),
        trial: &verity_door::story::Reflow<'_, '_, Fonts>,
        ((a, b), old): ((P, P), Selection),
    ) -> Result<Projection<'a>, String> {
        let plan = publication::restore_plan(text, |i| self.page(i))?;
        let story = ok(cap.publication_story(self.doc, self.docket, ""))?;
        let layout = ok(trial.place(&story, &plan))?;
        if layout.remainder().is_some() {
            return Err(format!("Overflow at {:?}", layout.remainder()));
        }
        let resolve = |pos, prior| remap_caret(&ok(layout.carets(pos))?, prior);
        let focus = resolve(b, old.1)?;
        let anchor = if a == b { focus } else { resolve(a, old.0)? };
        Ok(Projection {
            story,
            plan,
            slots: self.slots,
            selection: (anchor, focus),
        })
    }
}
