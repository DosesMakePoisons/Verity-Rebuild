//! Lookups through the confirmed reading table.
//! Each route asks the parent's `live_table` and resolves one page or
//! paragraph target. A lookup can build the cached table through that call.
//! It writes nothing else and never changes the document or the order.
//! Used across `book` for folios, link labels, visits and output.
use super::explain;
use crate::book::{Book, R, threads::Dest};
use verity_studio::pagination::{Destination, Side, protection::Target};

impl Book<'_> {
    pub(in crate::book) fn page_route(&self, slot: usize) -> R<Destination<'_>> {
        let id = *self.work.live.slots.get(slot).ok_or("Missing page slot")?;
        self.live_table()?
            .resolve(&Target::Page(id))
            .map_err(explain)
    }

    pub(in crate::book) fn page_side(&self, slot: usize) -> R<&Side> {
        self.page_route(slot).map(|d| d.side)
    }

    pub(in crate::book) fn route(&self, Dest(i, paragraph): Dest) -> R<Destination<'_>> {
        let text = self
            .work
            .doc
            .stories
            .get(i)
            .ok_or("Missing destination story")?;
        let serial = paragraph
            .map(|j| {
                text.paragraphs
                    .get(j)
                    .map(|p| p.serial)
                    .ok_or("Missing destination paragraph")
            })
            .transpose()?;
        let target = self
            .work
            .live
            .content_key(&self.work.live.document, text, serial)?;
        self.live_table()?.resolve(&target).map_err(explain)
    }

    pub(in crate::book) fn destination_slot(&self, dest: Dest) -> R<usize> {
        let page = self.route(dest)?.page;
        self.work
            .paging
            .order
            .iter()
            .copied()
            .find(|&slot| self.work.live.slots.get(slot) == Some(&page))
            .ok_or_else(|| "Missing destination page".into())
    }
}
