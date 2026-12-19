//! Artwork history is independent of the active text selection.
use super::*;
use verity_studio::pagination::contraction::HostUse;

mod growth;
mod linked;
use linked::Insertions;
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
    // A page snapshot is an explicit replay target. Even an unrelated
    // sequence edit may need the slot to restore the previous order.
    pub(super) fn page_use(&self, slot: usize, key: &str) -> Option<HostUse> {
        let mut pages = self.stacks.iter().flatten().flat_map(Step::pages);
        if pages.clone().any(|p| p.id == key) {
            return Some(HostUse::PageTarget);
        }
        pages
            .any(|p| {
                p.sequence
                    .as_ref()
                    .is_some_and(|s| s.pages.contains(&slot) || s.removed.contains(&slot))
            })
            .then_some(HostUse::Dependency)
    }

    pub(super) fn uses_frame(&self, id: &str) -> bool {
        let angle = transform::key(id, true);
        let rotated = |page: &Page| page.angles.contains_key(&angle);
        self.stacks.iter().flatten().any(|step| {
            step.detached.iter().any(|(frame, _)| frame == id)
                || step.frames.iter().flatten().any(|change| change.id == id)
                || step.pages().any(rotated)
        })
    }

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
    fn pages(&self) -> impl Iterator<Item = &Page> + Clone {
        [&self.before, &self.after]
            .into_iter()
            .chain(self.peers.iter().flat_map(|(a, b)| [a, b]))
    }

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
        let Some(saved) = self.art.stacks[side].last() else {
            return Ok(());
        };
        let added = linked::insertions(&self.doc, &self.live, &self.editors, Some(e));
        let mut step = added.project(saved, &self.doc.pages[0], redo).into_owned();
        if let Some(movement) = &mut step.movement {
            movement.account_for_growth(&self.live, &saved.before, &step.before)?;
        }
        self.replay_artwork(e, &step, redo)?;
        let original = self.art.stacks[side].pop().ok_or("Missing artwork step")?;
        self.art.stacks[1 - side].push(original);
        self.history_dirty = true;
        self.publish(e)
    }

    fn replay_artwork(&mut self, e: &mut Editor<'a>, step: &Step, redo: bool) -> R<()> {
        let (from, to) = step.transition(redo);
        let page = self
            .doc
            .pages
            .iter()
            .position(|p| p == from)
            .ok_or("Artwork history changed")?;
        let peers = check_peers(&self.doc.pages, step, redo)?;
        if let Some(insert) = &step.insert {
            insert.check(step, &self.live.slots)?;
            insert.replay(&mut self.live, redo)?;
        } else if let Some(movement) = &step.movement {
            movement.check(step, &self.live.slots)?;
            self.live.document = movement.trial(&self.live, redo)?;
        } else if let Some(growth) = &step.growth {
            step.check_growth(growth)?;
            self.live.replay_growth(growth, redo)?;
        }
        let arranging = from.sequence != to.sequence;
        let select = self.transform.enabled;
        let old_rank = self.rank(self.page);
        let replay = (old_rank, select, redo);
        if page != self.visible_page() && !arranging {
            self.go(e, page)?;
        }
        if let Some(changes) = &step.frames {
            self.apply_frames(e, changes, redo)?;
        } else if step.growth.is_none() && step.movement.is_none() && step.insert.is_none() {
            move_anchors(self, e, from, to)?;
        }
        restore_links(self, step, redo);
        self.destinations.take();
        let changed = to.objects.iter().position(|obj| {
            !from.objects.contains(obj)
                || transform::angle(from, &obj.id, false) != transform::angle(to, &obj.id, false)
        });
        self.doc.pages[page].clone_from(to);
        if !select {
            // A page without a frame is displayed in browse mode. Object
            // indices there do not belong to the active editor's page.
            self.select_art(changed.filter(|_| self.page == page && self.browse.is_none()));
        }
        self.art.observed[page].clone_from(to);
        for (slot, target) in peers {
            self.doc.pages[slot].clone_from(target);
            self.art.observed[slot].clone_from(target);
        }
        self.invalidate_shared_text();
        if step.changes_levels() {
            self.refresh_positions(e)?;
        }
        self.finish_artwork(e, step, replay)
    }

    fn finish_artwork(
        &mut self,
        e: &mut Editor<'a>,
        step: &Step,
        (old_rank, select, redo): (usize, bool, bool),
    ) -> R<()> {
        if step.before.sequence != step.after.sequence {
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
        if step.changes_fields() {
            self.invalidate_fields();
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
