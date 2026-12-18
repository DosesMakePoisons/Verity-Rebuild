//! Artwork history is independent of the active text selection.
use super::*;
mod growth;
mod movement;
#[derive(Clone, Serialize, Deserialize)]
struct Step {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    growth: Option<native::Growth>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    insert: Option<growth::Insert>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    movement: Option<movement::Movement>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    peers: Vec<(Page, Page)>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    frames: Option<Vec<transform::Change>>,
    before: Page,
    after: Page,
    detached: Vec<(String, String)>,
}
#[derive(Default, Clone)]
pub(super) struct History {
    stacks: [Vec<Step>; 2],
    pub(super) observed: Vec<Page>,
    detached: Vec<(String, String)>,
}
impl History {
    fn push(&mut self, step: Step) {
        self.stacks[0].push(step);
        self.stacks[1].clear();
    }
    pub(super) fn extract(&mut self, parts: &mut magazine::Parts) -> R<()> {
        for (side, list) in self.stacks.iter_mut().enumerate() {
            *list = read_stack(parts, &format!("art/{side}"))?;
        }
        Ok(())
    }
    pub(super) fn store(&self, parts: &mut magazine::Parts) -> R<()> {
        for (side, list) in self.stacks.iter().enumerate() {
            store_stack(parts, &format!("art/{side}"), list)?;
        }
        Ok(())
    }
    pub(super) fn start(&mut self, doc: &Issue, slots: &[verity_document::Identity]) -> R<()> {
        for (side, list) in self.stacks.iter().enumerate() {
            validate_stack(doc, list, side == 1, slots)?;
        }
        self.observed.clone_from(&doc.pages);
        Ok(())
    }
    pub(super) fn detach(&mut self, room: &Room, id: &str) {
        self.detached.push((room.id.clone(), id.to_owned()));
    }
    pub(super) fn capture(&mut self, pages: &mut [Page], active: usize) -> bool {
        if pages == self.observed {
            return false;
        }
        library::propagate(&self.observed, pages, active);
        let mut changes = self
            .observed
            .iter_mut()
            .zip(pages.iter())
            .filter(|(old, new)| **old != **new)
            .map(|(old, new)| (std::mem::replace(old, new.clone()), new.clone()))
            .collect::<Vec<_>>();
        if changes.is_empty() {
            return false;
        }
        let pos = changes
            .iter()
            .position(|(a, p)| a.sequence != p.sequence)
            .or_else(|| changes.iter().position(|(_, p)| p.id == pages[active].id))
            .unwrap_or(0);
        let (before, after) = changes.remove(pos);
        let mut step = Step::artwork(before, after);
        step.peers = changes;
        step.detached = std::mem::take(&mut self.detached);
        self.push(step);
        true
    }
    pub(super) fn group_growth(&mut self, growth: native::Growth) -> R<()> {
        let step = self.stacks[0]
            .last_mut()
            .ok_or("Missing sequence history")?;
        step.check_growth(&growth)?;
        step.growth = Some(growth);
        Ok(())
    }
    pub(super) fn available(&self, redo: bool) -> bool {
        !self.stacks[usize::from(redo)].is_empty()
    }
}
impl Step {
    fn artwork(before: Page, after: Page) -> Self {
        Self {
            before,
            after,
            growth: None,
            insert: None,
            movement: None,
            peers: vec![],
            frames: None,
            detached: vec![],
        }
    }
    fn check_sequence(&self) -> R<()> {
        let mut expected = self.before.clone();
        expected.sequence.clone_from(&self.after.sequence);
        if expected != self.after || self.frames.is_some() || !self.detached.is_empty() {
            return Err("Unexpected page history changes".into());
        }
        Ok(())
    }
    fn check_growth(&self, growth: &native::Growth) -> R<()> {
        self.check_sequence()?;
        let mut seq = self.after.sequence.clone().ok_or("Missing page sequence")?;
        let prior = self.before.sequence.clone().unwrap_or_default();
        if prior.pages.contains(&growth.slot) || !seq.pages.contains(&growth.slot) {
            return Err("Invalid added page".into());
        }
        seq.pages.retain(|&slot| slot != growth.slot);
        if seq != prior {
            return Err("Unexpected sequence edit".into());
        }
        Ok(())
    }
    fn transition(&self, redo: bool) -> (&Page, &Page) {
        if redo {
            (&self.before, &self.after)
        } else {
            (&self.after, &self.before)
        }
    }
}
impl<'a> Book<'a> {
    pub fn object_history(&mut self, e: &mut Editor<'a>, redo: bool) -> R<()> {
        if self.gesture.is_some() {
            return Err("Finish moving the artwork first".into());
        }
        self.publish(e)?;
        let side = usize::from(redo);
        let Some(step) = self.art.stacks[side].last().cloned() else {
            return Ok(());
        };
        let (from, to) = step.transition(redo);
        let page = self
            .doc
            .pages
            .iter()
            .position(|p| p == from)
            .ok_or("Artwork history changed")?;
        let peers = check_peers(&self.doc.pages, &step, redo)?;
        if let Some(insert) = &step.insert {
            insert.check(&step, &self.live.slots)?;
            insert.replay(&mut self.live, redo)?;
        } else if let Some(movement) = &step.movement {
            movement.check(&step, &self.live.slots)?;
            self.live.document = movement.trial(&self.live, redo)?;
        } else if let Some(growth) = &step.growth {
            step.check_growth(growth)?;
            self.live.replay_growth(growth, redo)?;
        }
        let arranging = from.sequence != to.sequence;
        let select = self.transform.enabled;
        let old_rank = self.rank(self.page);
        if page != self.page && !arranging {
            self.go(e, page)?;
        }
        if let Some(changes) = &step.frames {
            self.apply_frames(e, changes, redo)?;
        } else if step.growth.is_none() && step.movement.is_none() && step.insert.is_none() {
            move_anchors(self, e, from, to)?;
        }
        restore_links(self, &step, redo);
        let changed = to
            .objects
            .iter()
            .position(|obj| !from.objects.contains(obj)
                || transform::angle(from, &obj.id, false) != transform::angle(to, &obj.id, false));
        self.doc.pages[page].clone_from(to);
        if !select {
            self.select_art(changed);
        }
        self.art.observed[page].clone_from(to);
        for (slot, target) in peers {
            self.doc.pages[slot].clone_from(target);
            self.art.observed[slot].clone_from(target);
        }
        self.invalidate_shared_text();
        if from.levels != to.levels {
            self.refresh_positions(e)?;
        }
        if arranging {
            self.reset_order()?;
            let n = step
                .insert
                .as_ref()
                .map_or(self.order[old_rank.min(self.total() - 1)], |i| i.focus);
            self.go(e, n)?;
            self.transform.enabled = select;
        } else {
            self.paginate();
        }
        if let Some(insert) = &step.insert {
            insert.select(self, redo);
        }
        if let Some(parent) = self.parent_if_hidden() {
            self.go(e, parent)?;
        }
        if from.fields != to.fields
            || from.levels != to.levels
            || from.equation_ids().ne(to.equation_ids())
            || step
                .peers
                .iter()
                .any(|(a, b)| a.equation_ids().ne(b.equation_ids()))
        {
            self.invalidate_fields();
        }
        self.art.stacks[side].pop();
        self.art.stacks[1 - side].push(step);
        self.history_dirty = true;
        self.publish(e)
    }
}
fn validate_stack(
    doc: &Issue,
    list: &[Step],
    redo: bool,
    slots: &[verity_document::Identity],
) -> R<()> {
    let mut pages = doc.pages.clone();
    for step in list.iter().rev() {
        let (from, to) = step.transition(redo);
        if let Some(insert) = &step.insert {
            insert.check(step, slots)?;
        }
        if let Some(growth) = &step.growth {
            step.check_growth(growth)?;
        }
        if let Some(movement) = &step.movement {
            movement.check(step, slots)?;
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
        pages::validate(doc, to)?;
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
fn restore_links(book: &mut Book, step: &Step, redo: bool) {
    for (frame, id) in &step.detached {
        for room in book
            .doc
            .stories
            .iter_mut()
            .flat_map(|s| &mut s.frames)
            .filter(|f| f.id == *frame)
        {
            room.anchor = (!redo).then(|| id.clone());
        }
        book.live.invalidate();
    }
}
fn move_anchors(book: &mut Book, e: &mut Editor, from: &Page, to: &Page) -> R<()> {
    for (obj, prior) in to
        .objects
        .iter()
        .filter_map(|o| from.objects.iter().find(|p| p.id == o.id).map(|p| (o, p)))
    {
        book.anchor(
            e,
            &obj.id,
            (obj.rect[0] - prior.rect[0], obj.rect[1] - prior.rect[1]),
        )?;
    }
    Ok(())
}
impl History {
    pub(super) fn transformed(
        &mut self,
        page: usize,
        after: &Page,
        changes: Vec<transform::Change>,
    ) {
        let before = std::mem::replace(&mut self.observed[page], after.clone());
        let mut step = Step::artwork(before, after.clone());
        step.frames = Some(changes);
        self.push(step);
    }
}

fn check_peers<'a>(pages: &[Page], step: &'a Step, redo: bool) -> R<Vec<(usize, &'a Page)>> {
    let mut seen = std::collections::BTreeSet::from([&step.before.id]);
    let mut changes = vec![];
    for (old, new) in &step.peers {
        let (from, to) = if redo { (old, new) } else { (new, old) };
        let i = pages
            .iter()
            .position(|p| p == from)
            .ok_or("Linked artwork history changed")?;
        if from.id != to.id || !seen.insert(&from.id) {
            return Err("Invalid linked artwork step".into());
        }
        changes.push((i, to));
    }
    Ok(changes)
}
