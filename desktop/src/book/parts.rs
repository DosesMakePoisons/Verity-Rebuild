//! Assemble the complete desktop inventory for Save and private history replay.
//! The reader, artwork history, native stories and layout recovery share the numbered stack format.
use super::{Book, Editor, R, Serialize, magazine, ok, package};

impl<'a> Book<'a> {
    // The journal and a private history replay must agree on all records,
    // including cached story steps, original images and both artwork stacks.
    pub(super) fn magazine_parts(&mut self, e: &Editor) -> R<magazine::Parts> {
        let mut parts = self
            .work
            .live
            .parts(self.cap, &self.work.doc, (&self.editors, e))?;
        if let Some(bytes) = self.linked_selection(e)? {
            parts.insert("linked-selection".into(), bytes);
        }
        self.finish_parts(parts)
    }
    pub(super) fn finish_parts(&self, mut parts: magazine::Parts) -> R<magazine::Parts> {
        store_stack(&mut parts, "inline", &self.work.inline)?;
        self.work.art.store(&mut parts)?;
        parts.extend(self.work.optional.clone());
        if self.work.extension_required {
            parts.insert(package::FEATURE.into(), vec![1]);
        }
        Ok(parts)
    }
}
pub(super) fn store_stack<T: Serialize>(
    parts: &mut magazine::Parts,
    key: &str,
    list: &[T],
) -> R<()> {
    for (i, item) in list.iter().enumerate() {
        parts.insert(format!("{key}/{i}"), ok(serde_json::to_vec(item))?);
    }
    Ok(())
}
pub(super) fn read_stack<T: serde::de::DeserializeOwned>(
    parts: &mut magazine::Parts,
    key: &str,
) -> R<Vec<T>> {
    let mut list = Vec::new();
    while let Some(bytes) = parts.remove(&format!("{key}/{}", list.len())) {
        list.push(ok(serde_json::from_slice(&bytes))?);
    }
    Ok(list)
}
