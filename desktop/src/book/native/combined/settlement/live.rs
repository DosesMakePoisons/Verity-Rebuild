//! Reuse one confirmed output for screen, proof, export and navigation.
//! Only a linked story with changing inline text needs another measurement.
//! Other paragraph positions already come from the live editors.
use super::*;
use verity_studio::pagination::{Destination, Reading, confirm_sequence, protection::Target};

impl Book<'_> {
    pub(in crate::book) fn live_table(&self) -> R<&Destinations> {
        self.destinations
            .get_or_init(|| self.reading_table())
            .as_ref()
            .map_err(Clone::clone)
    }

    pub(in crate::book) fn page_route(&self, slot: usize) -> R<Destination<'_>> {
        let id = *self.live.slots.get(slot).ok_or("Missing page slot")?;
        self.live_table()?
            .resolve(&Target::Page(id))
            .map_err(explain)
    }

    pub(in crate::book) fn page_side(&self, slot: usize) -> R<&Side> {
        self.page_route(slot).map(|d| d.side)
    }

    pub(in crate::book) fn route(&self, Dest(i, paragraph): Dest) -> R<Destination<'_>> {
        let text = self.doc.stories.get(i).ok_or("Missing destination story")?;
        let serial = paragraph
            .map(|j| {
                text.paragraphs
                    .get(j)
                    .map(|p| p.serial)
                    .ok_or("Missing destination paragraph")
            })
            .transpose()?;
        let target = self.live.content_key(&self.live.document, text, serial)?;
        self.live_table()?.resolve(&target).map_err(explain)
    }

    pub(in crate::book) fn destination_slot(&self, dest: Dest) -> R<usize> {
        let page = self.route(dest)?.page;
        self.order
            .iter()
            .copied()
            .find(|&slot| self.live.slots.get(slot) == Some(&page))
            .ok_or_else(|| "Missing destination page".into())
    }

    fn reading_table(&self) -> R<Destinations> {
        self.check_overflow()?;
        targets::check_headings(self)?;
        let doc = &self.live.document;
        let pages = self
            .order
            .iter()
            .map(|&slot| {
                self.live
                    .slots
                    .get(slot)
                    .copied()
                    .ok_or("Missing page slot")
            })
            .collect::<Result<Vec<_>, _>>()?;
        let shared = Arc::new(doc.clone());
        let mut positions = self.positions.clone();
        let reading = if self.magazine_numbers() {
            Reading::Magazine(&pages)
        } else {
            Reading::Dockets(&pages, DocketPagination::legacy(Facing::Single, 1))
        };
        confirm_sequence(doc, reading, PASSES, |sides| {
            let mut pass = Measurement::new(self, &shared, sides, &positions);
            let next = pass.reading_positions().map_err(Error::Measurement)?;
            let pending = positions != next;
            let layout = pass.layout;
            positions = next;
            Ok((layout, pending))
        })
        .map_err(explain)
    }

    // The bundled magazine borrowed its storage dockets from the capture.
    // Their sample start numbers were never printed on the magazine. Match
    // the original policies by identity, leaving explicit numbering intact.
    fn magazine_numbers(&self) -> bool {
        let base = self.cap.publication_base();
        let doc = &self.live.document;
        doc.dockets().eq(base.dockets()) && doc.dockets().all(|id| same_numbering(doc, &base, id))
    }
}

fn same_numbering(a: &Document, b: &Document, id: Identity) -> bool {
    let policy = |d: &Document| {
        let Own::Docket(facts) = &d.row(id)?.own else {
            return None;
        };
        let p = facts.pagination;
        Some((
            p.numbering,
            p.number_style,
            p.folio_visibility,
            p.opening_page,
        ))
    };
    policy(a) == policy(b)
}

fn explain(error: Error) -> String {
    error.message(|_| None)
}

impl Measurement<'_, '_> {
    fn reading_positions(&mut self) -> R<Positions> {
        let mut next = self.positions.clone();
        let book = self.book;
        let positions = self.positions;
        let needs_layout = |i: usize, t: &Text| {
            t.frames.len() > 1
                && book.has_inline(i)
                && positions.keys().any(|&(owner, _)| owner == i)
                && book.order.contains(&t.frames[0].page)
        };
        for (i, text) in book
            .doc
            .stories
            .iter()
            .enumerate()
            .filter(|(i, t)| needs_layout(*i, t))
        {
            // Measure the same placeholders the editor shows for broken links.
            let copy = book.inline_copy(text, true, |d| Ok(self.target(d)?.label.clone()))?;
            let editor = self.measure_text(text, copy.as_ref().unwrap_or(text))?;
            update_positions(&mut next, (i, text), &editor)?;
        }
        self.record_targets(&next, Some(&book.order))?;
        Ok(next)
    }
}
