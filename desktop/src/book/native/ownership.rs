//! Artwork and its history use append-only slots. Docket order can differ.
use super::*;
use std::collections::BTreeSet;

const SLOTS: &str = "page-slots";

impl Source {
    pub(super) fn read(document: Document, parts: &mut Parts) -> R<Self> {
        let (archive, document) = Archive::read(&document, parts)?;
        let slots = if let Some(bytes) = parts.remove(SLOTS) {
            read_slots(&document, &bytes)?
        } else if !archive.is_empty() {
            return Err("Missing detached slot map".into());
        } else {
            document.pages().collect()
        };
        Ok(Self {
            document,
            slots,
            archive,
        })
    }
}

impl Live {
    pub(super) fn store_slots(&self, parts: &mut Parts) -> R<()> {
        if self.document.pages().ne(self.slots.iter().copied()) {
            let ids = self.slots.iter().map(|p| p.value()).collect::<Vec<_>>();
            parts.insert(SLOTS.into(), ok(serde_json::to_vec(&ids))?);
        }
        Ok(())
    }

    pub(in crate::book) fn grow(&mut self, source: usize, slot: usize) -> R<()> {
        if slot != self.slots.len() {
            return Err("Artwork page count changed".into());
        }
        let page = *self.slots.get(source).ok_or("Missing source page")?;
        let place = self
            .document
            .page_place(page)
            .map_err(|e| format!("{e:?}"))?;
        let Own::Page(facts) = &self.document.row(page).ok_or("Missing page")?.own else {
            return Err("Invalid source page".into());
        };

        // The next frame in the last story can be exactly counter + 1.
        // Finish that namespace before asking Document to allocate a page.
        let mut snapshot = self.document.snapshot();
        let base = snapshot.counter / STRIDE * STRIDE;
        if self.bases.values().any(|&b| b == base) {
            snapshot.counter = local(base, STRIDE - 1)?.value();
        }
        let draft = Document::open(snapshot).map_err(|e| format!("{e:?}"))?;
        let at = place.position + 1;
        let mut next = changed(&draft, Change::AddPage(place.docket, at, facts.size))?;
        let id = next
            .row(place.docket)
            .and_then(|r| r.order().nth(at))
            .ok_or("Missing added page")?;
        if let Some(format) = facts.working {
            next = changed(&next, Change::LinkFormat(vec![id], Some(format)))?;
        }
        self.next = self.next.max(id.value() / STRIDE + 1);
        self.slots.push(id);
        self.document = next;
        Ok(())
    }
}

fn changed(doc: &Document, request: Change) -> R<Document> {
    match doc
        .apply(request)
        .map_err(|e| format!("Adding page: {e:?}"))?
    {
        Outcome::Done(next, _, _) => Ok(next),
        Outcome::NothingToDo => Err("Page change refused".into()),
    }
}

fn read_slots(document: &Document, bytes: &[u8]) -> R<Vec<Identity>> {
    let ids: Vec<u64> = ok(serde_json::from_slice(bytes))?;
    let mut remaining = document.pages().collect::<BTreeSet<_>>();
    let mut slots = Vec::new();
    for id in ids {
        let page = Identity::new(id).ok_or("Invalid page identity")?;
        if !remaining.remove(&page) {
            return Err("Unknown or repeated artwork page".into());
        }
        slots.push(page);
    }
    if !remaining.is_empty() {
        return Err("Missing artwork page".into());
    }
    Ok(slots)
}
