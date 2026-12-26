//! The saved page order kept on the first physical sheet: the stored sequence,
//! its validation and the initial reading order derived from it.
use super::{Issue, Page, R};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
#[derive(Clone, Serialize, Deserialize, PartialEq, Eq)]
pub(super) struct Sequence {
    pub(super) pages: Vec<usize>,
    pub(super) removed: Vec<usize>,
}
impl Default for Sequence {
    fn default() -> Self {
        Self {
            pages: (0..crate::paper::STARTING_PAGES).collect(),
            removed: vec![],
        }
    }
}
impl Sequence {
    pub(super) fn move_manual(&mut self, slot: usize, target: usize, after: bool) -> R<()> {
        let prior = self
            .pages
            .iter()
            .position(|&n| n == slot)
            .ok_or("Missing moved page")?;
        self.pages.remove(prior);
        let at = self
            .pages
            .iter()
            .position(|&n| n == target)
            .ok_or("Missing move target")?;
        self.pages.insert(at + usize::from(after), slot);
        Ok(())
    }
}
pub(super) fn validate(doc: &Issue, p: &Page) -> R<()> {
    let Some(s) = &p.sequence else { return Ok(()) };
    let mut seen = BTreeSet::new();
    if p.id != doc.pages[0].id
        || s.pages.is_empty()
        || !s
            .pages
            .iter()
            .chain(&s.removed)
            .all(|&i| i < doc.pages.len() && seen.insert(i))
    {
        return Err("Invalid page sequence".into());
    }
    Ok(())
}
pub(super) fn initial(doc: &Issue) -> R<Vec<usize>> {
    validate(doc, &doc.pages[0])?;
    Ok(doc.pages[0].sequence.clone().unwrap_or_default().pages)
}
