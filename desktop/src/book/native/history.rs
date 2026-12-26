//! Retain detached rows for append-only artwork slots without publishing them.
use super::*;
use std::collections::BTreeSet;

#[derive(Clone, Default, PartialEq, Eq)]
pub(super) struct Archive(BTreeMap<Identity, Vec<Row>>, BTreeMap<Identity, Identity>);

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(in crate::book) struct Growth {
    pub(in crate::book) slot: usize,
    page: u64,
    after: u64,
    owner: u64,
}

impl Growth {
    pub(super) fn follow(&mut self, prior: Identity) {
        self.after = prior.value();
    }

    #[cfg(test)]
    pub(super) fn predecessor(&self) -> u64 {
        self.after
    }
}

impl Live {
    pub(super) fn accept_revision(&mut self, revised: Document, includes_archive: bool) -> R<()> {
        if includes_archive {
            #[cfg(test)]
            crate::editing::interruption::at(crate::editing::interruption::Point::BeforeSplit)?;
            (self.document, self.archive) = self.archive.split(&revised)?;
        } else {
            self.document = revised;
        }
        Ok(())
    }

    pub(in crate::book) fn growth(&self, slot: usize, source: usize) -> R<Growth> {
        let page = *self.slots.get(slot).ok_or("Missing added page")?;
        let after = *self.slots.get(source).ok_or("Missing insertion point")?;
        let owner = self
            .document
            .page_place(after)
            .map_err(|e| format!("{e:?}"))?
            .docket;
        Ok(Growth {
            slot,
            page: page.value(),
            after: after.value(),
            owner: owner.value(),
        })
    }

    pub(in crate::book) fn replay_growth(&mut self, growth: &Growth, redo: bool) -> R<()> {
        #[cfg(test)]
        crate::book::regression::page_baseline::acceptance::trial::tables::growth()?;
        self.document = self
            .archive
            .replay(&self.document, (&self.slots, growth), redo)?;
        Ok(())
    }
}

impl Archive {
    // Both live growth and the private contraction check replay the same
    // rows. Only the caller decides whether the resulting revision is live.
    pub(super) fn replay(
        &mut self,
        doc: &Document,
        (slots, growth): (&[Identity], &Growth),
        restore: bool,
    ) -> R<Document> {
        let page = *slots.get(growth.slot).ok_or("Missing history slot")?;
        let after = Identity::new(growth.after).ok_or("Invalid insertion point")?;
        let place = doc.page_place(after).map_err(|e| format!("{e:?}"))?;
        if page.value() != growth.page || place.docket.value() != growth.owner {
            return Err("Page history target changed".into());
        }
        if restore {
            let rows = self.0.get(&page).ok_or("Missing page history")?;
            let mut edits = rows.iter().cloned().map(Edit::Made).collect::<Vec<_>>();
            edits.push(Edit::List {
                id: place.docket,
                list: 1,
                place: place.position + 1,
                earlier: vec![],
                new: vec![page],
            });
            let result = doc
                .replay(&edits, Direction::Forward)
                .map_err(|e| format!("Page Redo: {e:?}"))?;
            self.0.remove(&page);
            self.1.remove(&page);
            return Ok(result);
        }
        let actual = doc.page_place(page).map_err(|e| format!("{e:?}"))?;
        if actual.docket != place.docket || actual.position != place.position + 1 {
            return Err("Page history order changed".into());
        }
        let (next, rows) = detach(doc, BTreeSet::from([page]))?;
        self.0.extend(rows.0);
        self.1.extend(rows.1);
        Ok(next)
    }
}

fn frame_page(doc: &Document, id: Identity) -> Option<Identity> {
    match &doc.row(id)?.own {
        Own::Frame(frame) => Some(frame.page),
        _ => None,
    }
}

// Isolated stories follow their page. Refuse a thread crossing the boundary.
fn detach(doc: &Document, pages: BTreeSet<Identity>) -> R<(Document, Archive)> {
    let mut snap = doc.snapshot();
    let mut owners = pages.iter().map(|&id| (id, id)).collect::<BTreeMap<_, _>>();
    for r in &snap.rows {
        let Own::Story(story) = &r.own else { continue };
        let mut targets = story
            .frames
            .iter()
            .filter_map(|id| frame_page(doc, *id))
            .filter(|p| pages.contains(p));
        let Some(page) = targets.next() else { continue };
        if targets.filter(|&p| p == page).count() + 1 != story.frames.len() {
            return Err("A linked story crosses this page".into());
        }
        owners.insert(r.id, page);
        owners.extend(
            story
                .frames
                .iter()
                .chain(&story.paragraphs)
                .map(|&id| (id, page)),
        );
    }
    let mut archive = Archive::default();
    let mut kept = Vec::new();
    for mut row in snap.rows {
        if let Some(&page) = owners.get(&row.id) {
            archive.0.entry(page).or_default().push(row);
            continue;
        }
        if matches!(row.own, Own::Docket(_)) {
            archive.1.extend(
                row.order
                    .iter()
                    .filter(|id| pages.contains(id))
                    .map(|&page| (page, row.id)),
            );
            row.order.retain(|id| !pages.contains(id));
        }
        kept.push(row);
    }
    snap.rows = kept;
    Ok((
        Document::open(snap).map_err(|e| format!("Page Undo: {e:?}"))?,
        archive,
    ))
}

fn read_page(key: &str, parts: &mut Parts, archive: &mut Archive) -> R<()> {
    let id = key
        .strip_prefix("detached/")
        .and_then(|v| v.parse().ok())
        .and_then(Identity::new)
        .ok_or("Invalid detached identity")?;
    let rows = publication::decode_rows(&parts.remove(key).ok_or("Missing rows")?)
        .ok_or("Invalid detached rows")?;
    if archive.0.insert(id, rows).is_some() {
        return Err("Repeated detached page".into());
    }
    Ok(())
}

impl Archive {
    pub(super) fn contains(&self, page: &Identity) -> bool {
        self.0.contains_key(page)
    }

    // Keep ordinary growth Redo rows separate from the pending releases.
    pub(super) fn take(
        &mut self,
        slots: &[Identity],
        growth: &Growth,
        pending: &mut Self,
    ) -> R<()> {
        let page = *slots.get(growth.slot).ok_or("Invalid archived slot")?;
        if page.value() != growth.page
            || self.1.get(&page).is_none_or(|d| d.value() != growth.owner)
        {
            return Err("Released page or docket changed".into());
        }
        let rows = self.0.remove(&page).ok_or("Missing released page")?;
        let owner = self.1.remove(&page).ok_or("Missing release owner")?;
        pending.0.insert(page, rows);
        pending.1.insert(page, owner);
        Ok(())
    }

    pub(super) fn page_count(&self) -> usize {
        self.0.len()
    }

    pub(super) fn is_empty(&self) -> bool {
        self.0.is_empty() && self.1.is_empty()
    }

    pub(super) fn assigned_owner(&self, page: Identity) -> Option<Identity> {
        let row = self.0.get(&page)?.iter().find(|row| row.id == page)?;
        let Own::Page(facts) = &row.own else {
            return None;
        };
        release::role_owner(&facts.role)
    }

    pub(super) fn store(&self, parts: &mut Parts) -> R<()> {
        if self.0.len() != self.1.len() {
            return Err("Incomplete page history".into());
        }
        for (id, rows) in &self.0 {
            let owner = self.1.get(id).ok_or("Missing page history owner")?;
            parts.insert(
                format!("detached-owner/{}", id.value()),
                owner.value().to_be_bytes().to_vec(),
            );
            parts.insert(
                format!("detached/{}", id.value()),
                publication::encode_rows(rows.clone()),
            );
        }
        Ok(())
    }

    pub(super) fn read(doc: &Document, parts: &mut Parts) -> R<(Self, Document)> {
        let mut archive = Self::default();
        let keys = parts
            .keys()
            .filter(|k| k.starts_with("detached/"))
            .cloned()
            .collect::<Vec<_>>();
        for key in keys {
            read_page(&key, parts, &mut archive)?;
        }
        for &id in archive.0.keys() {
            let owner = match parts.remove(&format!("detached-owner/{}", id.value())) {
                Some(bytes) => Identity::new(u64::from_be_bytes(
                    bytes.try_into().map_err(|_| "Invalid archive owner")?,
                ))
                .ok_or("Invalid archive owner")?,
                None => doc.dockets().min().ok_or("Missing legacy docket")?,
            };
            archive.1.insert(id, owner);
        }
        let full = archive.combined(doc)?;
        let (active, checked) = archive.split(&full)?;
        if active != *doc || checked != archive {
            return Err("Invalid page history".into());
        }
        Ok((archive, full))
    }

    // This order only binds editor slots. Growth steps and the private
    // release trial each keep their own placement for actual replay.
    pub(super) fn combined(&self, doc: &Document) -> R<Document> {
        if self.0.is_empty() {
            return Ok(doc.clone());
        }
        let mut snap = doc.snapshot();
        for (&page, &owner) in &self.1 {
            let docket = snap
                .rows
                .iter_mut()
                .find(|r| r.id == owner && matches!(r.own, Own::Docket(_)))
                .ok_or("Missing archive docket")?;
            docket.order.push(page);
        }
        snap.rows.extend(self.0.values().flatten().cloned());
        Document::open(snap).map_err(|e| format!("Invalid history rows: {e:?}"))
    }

    pub(super) fn split(&self, full: &Document) -> R<(Document, Self)> {
        if self.0.is_empty() {
            return Ok((full.clone(), Self::default()));
        }
        detach(full, self.0.keys().copied().collect())
    }
}
