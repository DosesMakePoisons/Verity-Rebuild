//! A linked story can add pages after a cover edit. The cover also holds
//! the reading order, which an unrelated artwork Undo must leave intact.
use super::*;
use std::borrow::Cow;

pub(super) struct Insertions(BTreeMap<usize, usize>);

pub(super) fn insertions(
    doc: &Issue,
    live: &native::Live,
    editors: &[Option<Editor>],
    active: Option<&Editor>,
) -> Insertions {
    let mut added = BTreeMap::new();
    for (t, editor) in doc.stories.iter().zip(editors) {
        match (editor, active) {
            (Some(e), _) => record(&mut added, live, &t.id, e),
            (None, Some(e)) => record(&mut added, live, &t.id, e),
            _ => {}
        }
    }
    let mut result = Insertions(added);
    for slot in (0..live.slots.len()).filter(|&i| live.archived_slot(i)) {
        result.omit(slot);
    }
    result
}

fn record(added: &mut BTreeMap<usize, usize>, live: &native::Live, key: &str, editor: &Editor) {
    for (slot, prior) in editor.past_growth() {
        if prior < slot && live.assigned_to(slot, key) {
            added.insert(slot, prior);
        }
    }
}

// Add only verified later continuations to both sides of the old step.
// A different move, an unexplained removal or a stale predecessor must
// still fail the normal comparison against the complete cover.
fn project_orders(
    added: &Insertions,
    pair: (&Page, &Page),
    cover: &Page,
    redo: bool,
) -> Option<(pages::Sequence, pages::Sequence)> {
    let (a, b) = pair;
    let mut before = a.sequence.clone().unwrap_or_default();
    let mut after = b.sequence.clone().unwrap_or_default();
    let current = cover.sequence.clone().unwrap_or_default();
    for (&slot, &prior) in &added.0 {
        if before.pages.contains(&slot)
            || after.pages.contains(&slot)
            || !current.pages.contains(&slot)
        {
            continue;
        }
        for order in [&mut before, &mut after] {
            let at = order.pages.iter().position(|&p| p == prior)?;
            order.pages.insert(at + 1, slot);
        }
    }
    let from = if redo { &before } else { &after };
    (*from == current).then_some((before, after))
}

impl Insertions {
    // In a private order, a later continuation can follow an archived one.
    // Bridge only a verified insertion. An unknown predecessor stays missing.
    fn omit(&mut self, slot: usize) {
        let Some(prior) = self.0.remove(&slot) else {
            return;
        };
        for after in self.0.values_mut().filter(|p| **p == slot) {
            *after = prior;
        }
    }

    // The projected copy is temporary. Keep the original on both stacks.
    pub(super) fn project<'a>(&self, step: &'a Step, cover: &Page, redo: bool) -> Cow<'a, Step> {
        let mut pairs = std::iter::once((&step.before, &step.after))
            .chain(step.peers.iter().map(|(a, b)| (a, b)));
        let Some(pair) = pairs.find(|(a, _)| a.id == cover.id) else {
            return Cow::Borrowed(step);
        };
        let from = if redo { pair.0 } else { pair.1 };
        if from.sequence == cover.sequence {
            return Cow::Borrowed(step);
        }
        let Some((before, after)) = project_orders(self, pair, cover, redo) else {
            return Cow::Borrowed(step);
        };
        let mut copy = step.clone();
        let mut pairs = std::iter::once((&mut copy.before, &mut copy.after))
            .chain(copy.peers.iter_mut().map(|(a, b)| (a, b)));
        let Some((a, b)) = pairs.find(|(a, _)| a.id == cover.id) else {
            return Cow::Borrowed(step);
        };
        let (from, to, order) = if redo { (a, b, after) } else { (b, a, before) };
        if from.sequence == to.sequence {
            to.sequence.clone_from(&cover.sequence);
        } else {
            to.sequence = Some(order);
        }
        from.sequence.clone_from(&cover.sequence);
        Cow::Owned(copy)
    }
}

impl History {
    pub(in crate::book) fn start(
        &mut self,
        doc: &Issue,
        live: &native::Live,
        editors: &[Option<Editor>],
    ) -> R<()> {
        let added = insertions(doc, live, editors, None);
        self.check(doc, live, (&added, None))?;
        self.observed.clone_from(&doc.pages);
        Ok(())
    }

    fn check(
        &self,
        doc: &Issue,
        live: &native::Live,
        (added, order): (&Insertions, Option<&[usize]>),
    ) -> R<()> {
        for (side, list) in self.stacks.iter().enumerate() {
            validate_stack(doc, list, side == 1, (&live.slots, added, order))?;
        }
        Ok(())
    }
}

impl Book<'_> {
    pub(in crate::book) fn check_art_order(&self, e: &Editor, order: &[usize]) -> R<()> {
        let mut added = insertions(&self.doc, &self.live, &self.editors, Some(e));
        self.art.check(&self.doc, &self.live, (&added, None))?;
        for &slot in self.order.iter().filter(|i| !order.contains(i)) {
            added.omit(slot);
        }
        self.art.check(&self.doc, &self.live, (&added, Some(order)))
    }
}

impl Step {
    pub(super) fn changes_levels(&self) -> bool {
        self.before.levels != self.after.levels
            || self.peers.iter().any(|(a, b)| a.levels != b.levels)
    }

    pub(super) fn changes_fields(&self) -> bool {
        let changed =
            |a: &Page, b: &Page| a.fields != b.fields || a.equation_ids().ne(b.equation_ids());
        self.changes_levels()
            || changed(&self.before, &self.after)
            || self.peers.iter().any(|(a, b)| changed(a, b))
    }
}
