//! Artwork and its history use append-only slots. Docket order can differ.
use super::*;
use crate::publication_format::IndentSteps;
use std::collections::BTreeSet;

pub(super) const SLOTS: &str = "page-slots";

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
            archive,
            document,
            slots,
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

        let draft = self.growth_base()?;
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

pub(super) fn read_slots(document: &Document, bytes: &[u8]) -> R<Vec<Identity>> {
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

pub(super) fn binding(doc: &Document, slots: &[Identity], t: &Text) -> R<crate::editor::Binding> {
    let pages = t
        .frames
        .iter()
        .map(|f| slots.get(f.page).copied().ok_or("Missing frame host"))
        .collect::<Result<Vec<_>, _>>()?;
    let mut binding = crate::editor::Binding::new(doc.clone(), pages)?;
    binding.slots = slots.to_vec();
    Ok(binding)
}
impl Source {
    pub(in crate::book) fn binding(&self, t: &Text) -> R<crate::editor::Binding> {
        binding(&self.document, &self.slots, t)
    }
    pub(in crate::book) fn legacy(cap: &Capture, count: usize) -> R<Self> {
        let document = foundation(cap, count)?;
        let slots = document.pages().collect();
        Ok(Self {
            document,
            slots,
            archive: Archive::default(),
        })
    }
}
impl Live {
    pub(in crate::book) fn editor<'a>(
        &self,
        cap: &'a Capture,
        t: &Text,
        indent: IndentSteps,
    ) -> R<Editor<'a>> {
        let binding = binding(&self.document, &self.slots, t)?;
        Editor::restore_bound(cap, t, &binding, indent)
    }
}

impl Live {
    pub(super) fn growth_base(&self) -> R<Document> {
        // The next frame in the last story can be exactly counter + 1.
        // Finish that namespace before asking Document to allocate a page.
        let mut snapshot = self.document.snapshot();
        let base = snapshot.counter / STRIDE * STRIDE;
        if self.bases.values().any(|&b| b == base) {
            snapshot.counter = local(base, STRIDE - 1)?.value();
        }
        Document::open(snapshot).map_err(|e| format!("{e:?}"))
    }
}
impl Publication {
    /// Plan on a private revision. Existing body stories were measured by the host.
    pub(in crate::book) fn contents(&self, source: &str, tail: usize, ends: &[usize]) -> R<Live> {
        use verity_document::{DocketPagination, Overflow};
        use verity_studio::pagination::{Demand, allocate_contents};
        let live = &self.live;
        let owner = local(*live.bases.get(source).ok_or("Missing contents owner")?, 0)?;
        let last = *live.slots.get(tail).ok_or("Missing contents page")?;
        let draft = live.growth_base()?;
        let docket = draft.page_place(last).map_err(|e| e.sentence())?.docket;
        let Own::Docket(facts) = &draft.row(docket).ok_or("Missing contents docket")?.own else {
            return Err("Invalid contents docket".into());
        };
        let mut policy = facts.pagination;
        // Old magazine files have a compact manual header and a separate automatic contents field.
        let legacy = matches!(policy.numbering,verity_document::Numbering::Start(n) if policy==DocketPagination::legacy(policy.facing,n));
        if legacy || policy.overflow == Overflow::Inherit {
            policy.overflow = Overflow::Automatic;
        }
        policy.continuation_format = policy
            .continuation_format
            .or(draft.page_format(last).map_err(|e| e.sentence())?);
        let run = Demand {
            owner,
            docket,
            start: Some(last),
            ends,
        };
        let unavailable = self
            .sequence()
            .removed
            .iter()
            .map(|&slot| live.slots.get(slot).copied().ok_or("Missing removed page"))
            .collect::<Result<Vec<_>, _>>()?;
        let result = allocate_contents(&draft, run, policy, &unavailable)
            .map_err(|e| e.message(|_| None))?;
        if result.unplaced != 0 {
            return Err("Contents overflow requires another body frame".into());
        }
        let mut projected = live.clone();
        if result.fragments.iter().any(|f| draft.row(f.page).is_some()) {
            return Err("Contents needs an empty body on the assigned page".into());
        }
        for f in result.fragments {
            projected.slots.push(f.page);
            projected.next = projected.next.max(f.page.value() / STRIDE + 1);
        }
        let Outcome::Done(doc, ..) = draft
            .apply_group(result.changes)
            .map_err(|e| e.sentence())?
        else {
            return Err("Missing contents growth".into());
        };
        projected.document = doc;
        Ok(projected)
    }
}
