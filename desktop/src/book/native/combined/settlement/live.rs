//! Reuse one confirmed output for screen, proof, export and navigation.
//! Only a linked story with changing inline text needs another measurement.
//! Other paragraph positions already come from the live editors.
mod legacy;
mod routes;
use super::*;
use verity_studio::pagination::confirm_sequence;

impl Book<'_> {
    pub(in crate::book) fn live_table(&self) -> R<&Destinations> {
        self.work
            .paging
            .destinations
            .get_or_init(|| self.reading_table())
            .as_ref()
            .map_err(Clone::clone)
    }

    fn reading_table(&self) -> R<Destinations> {
        self.work.check_overflow()?;
        targets::check_headings(self)?;
        let doc = &self.work.live.document;
        let pages = self.work.manual_pages()?;
        let shared = Arc::new(doc.clone());
        let mut positions = self.work.paging.positions.clone();
        let reading = self.reading_policy(doc, &pages);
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
                && book.work.has_inline(i)
                && positions.keys().any(|&(owner, _)| owner == i)
                && book.work.paging.order.contains(&t.frames[0].page)
        };
        for (i, text) in book
            .work
            .doc
            .stories
            .iter()
            .enumerate()
            .filter(|(i, t)| needs_layout(*i, t))
        {
            // Measure the same placeholders the editor shows for broken links.
            let copy = book
                .work
                .inline_copy(text, true, |d| Ok(self.target(d)?.label.clone()))?;
            let editor = self.measure_text(text, copy.as_ref().unwrap_or(text))?;
            update_positions(&mut next, (i, text), &editor)?;
        }
        self.record_targets(&next, Some(&book.work.paging.order))?;
        Ok(next)
    }
}
