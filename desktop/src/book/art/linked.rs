//! A linked story can add pages after a cover edit. An unrelated artwork
//! Undo must preserve that reading order. `History::check` simulates both
//! stacks on cloned pages when opening a publication. Before removing
//! continuations, `check_art_order` runs it against the present order and
//! the proposed shorter one. The original steps stay on their stacks.
use super::{History, Step, check_peers};
use crate::book::{Book, Issue, Page, R, fields, native, page_order, transform};
use crate::editor::Editor;
use std::{borrow::Cow, collections::BTreeMap};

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
) -> Option<(page_order::Sequence, page_order::Sequence)> {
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

fn validate_stack(
    doc: &Issue,
    list: &[Step],
    redo: bool,
    (slots, added, order): (&[verity_document::Identity], &Insertions, Option<&[usize]>),
) -> R<()> {
    if list.is_empty() {
        return Ok(());
    }
    let mut pages = doc.pages.clone();
    if let Some(order) = order {
        pages[0].sequence.get_or_insert_default().pages = order.to_vec();
    }
    for saved in list.iter().rev() {
        let projected = added.project(saved, &pages[0], redo);
        let step = projected.as_ref();
        let (from, to) = step.transition(redo);
        if let Some(insert) = &step.insert {
            insert.check(step, slots)?;
        }
        if let Some(growth) = &step.growth {
            step.check_growth(growth)?;
        }
        // Validate the recorded move as written. A later insertion can
        // block replay until its own Undo, without invalidating the file.
        if let Some(movement) = &saved.movement {
            movement.check(saved, slots)?;
        }
        for (slot, target) in check_peers(&pages, step, redo)? {
            validate_target(doc, step, target)?;
            pages[slot].clone_from(target);
        }
        let p = pages
            .iter_mut()
            .find(|p| p.id == from.id)
            .ok_or("Missing artwork page")?;
        if p != from || to.id != from.id || to.name != from.name || to.paper > 0xffffff {
            return Err("Broken artwork history".into());
        }
        page_order::validate(doc, to)?;
        fields::validate(doc, to)?;
        transform::check_angles(to)?;
        validate_target(doc, step, to)?;
        p.clone_from(to);
    }
    Ok(())
}
fn validate_target(doc: &Issue, step: &Step, to: &Page) -> R<()> {
    for o in &to.objects {
        transform::valid_item(o.rect, false, transform::angle(to, &o.id, false))?;
        transform::docket::validate(o, transform::angle(to, &o.id, false))?;
        if o.asset
            .as_ref()
            .is_some_and(|id| !doc.assets.contains_key(id))
        {
            return Err("Invalid saved artwork".into());
        }
    }
    for (_, id) in &step.detached {
        if !step.before.objects.iter().any(|o| o.id == *id)
            || step.after.objects.iter().any(|o| o.id == *id)
        {
            return Err("Invalid artwork anchor".into());
        }
    }
    Ok(())
}

impl Book<'_> {
    pub(in crate::book) fn check_art_order(&self, e: &Editor, order: &[usize]) -> R<()> {
        let mut added = insertions(&self.work.doc, &self.work.live, &self.editors, Some(e));
        self.work
            .art
            .check(&self.work.doc, &self.work.live, (&added, None))?;
        for &slot in self.work.paging.order.iter().filter(|i| !order.contains(i)) {
            added.omit(slot);
        }
        self.work
            .art
            .check(&self.work.doc, &self.work.live, (&added, Some(order)))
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
