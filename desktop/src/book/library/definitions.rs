//! Checks page definitions, library item kinds and link
//! validity. Looks up definitions in display order.
//! Reads the publication and answers or refuses.
use super::Link;
use crate::book::{Book, Issue, Object, Page, R};
use std::collections::BTreeMap;

impl Page {
    pub(in crate::book) fn defines(&self) -> bool {
        self.shared.iter().any(|(k, v)| k == &v.source)
    }
    pub(super) fn art_by_id(&self, id: &str) -> Option<&Object> {
        self.objects.iter().find(|o| o.id == id)
    }
}
pub(super) fn kind(doc: &Issue, n: usize, k: &str) -> R<&'static str> {
    if let Some(o) = doc.pages[n].art_by_id(k) {
        return Ok(if o.asset.is_some() { "Image" } else { "Shape" });
    }
    if doc
        .stories
        .iter()
        .any(|t| t.id == k && t.frames.len() == 1 && t.frames[0].page == n)
    {
        return Ok("Text");
    }
    Err("Missing library item".into())
}
pub(in crate::book) fn validate(doc: &Issue) -> R<()> {
    let links = || {
        doc.pages
            .iter()
            .enumerate()
            .flat_map(|(n, p)| p.shared.iter().map(move |pair| (n, pair)))
    };
    let mut defs = BTreeMap::new();
    for (n, (k, v)) in links() {
        if k == &v.source && defs.insert(k, (v, kind(doc, n, k)?)).is_some() {
            return Err("Duplicate definition".into());
        }
    }
    for (n, (k, v)) in links() {
        if defs.get(&v.source) != Some(&(v, kind(doc, n, k)?)) {
            return Err("Broken library link".into());
        }
    }
    Ok(())
}
impl Book<'_> {
    pub(super) fn definitions(&self) -> impl Iterator<Item = (usize, &Link)> {
        self.work.paging.order.iter().flat_map(|&n| {
            self.work.doc.pages[n]
                .shared
                .iter()
                .filter(|(id, l)| **id == l.source)
                .map(move |(_, l)| (n, l))
        })
    }
    pub(in crate::book) fn definition_ids(&self) -> impl Iterator<Item = &str> {
        self.definitions().map(|(_, l)| l.source.as_str())
    }
    pub(super) fn definition(&self, i: usize) -> R<(usize, Link)> {
        self.definitions()
            .nth(i)
            .map(|(n, l)| (n, l.clone()))
            .ok_or("Missing definition".into())
    }
}
