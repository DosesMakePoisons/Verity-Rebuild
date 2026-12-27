//! Remove only an unused generated suffix. Page rows stay in the publication.
use super::*;
use verity_document::PageRole;

impl Book<'_> {
    pub(super) fn check_frame_step(&self, editor: &Editor, redo: bool) -> R<()> {
        let Some(plan) = editor.frame_step(redo) else {
            return Ok(());
        };
        let current = &self.work.doc.stories[self.active];
        let count = plan.frames().len();
        if count == current.frames.len() {
            return Ok(());
        }
        if count < current.frames.len() && count < self.work.protected_frames(current) {
            return Err("This frame is still in use".into());
        }
        let mut prior = Text {
            id: current.id.clone(),
            frames: current.frames.clone(),
            paragraphs: vec![],
        };
        editor.snapshot_plan(plan, &mut prior)?;
        check_chain(
            &self.work.live.document,
            &self.work.live.slots,
            current,
            &prior,
        )
    }
}

impl Publication {
    pub(super) fn protected_frames(&self, text: &Text) -> usize {
        text.frames
            .iter()
            .rposition(|room| {
                !generated(
                    &self.live.document,
                    self.live.slots[room.page],
                    &text.id,
                    room,
                ) || transform::angle(&self.doc.pages[room.page], &room.id, true) != 0
                    || self.art.uses_frame(&room.id)
            })
            .map_or(0, |i| i + 1)
    }
}

// These are the two roles that can lose their last generated frame.
// Opening a saved issue must accept the same empty hosts as release.
fn assignment(doc: &Document, page: Identity) -> Option<Identity> {
    role_owner(&doc.page_facts(page).ok()?.role)
}

pub(super) fn role_owner(role: &PageRole) -> Option<Identity> {
    match role {
        PageRole::Continuation { owner } => Some(*owner),
        PageRole::Reserved { allowed_owner, .. } => *allowed_owner,
        PageRole::Authored => None,
    }
}

impl Source {
    pub(in crate::book) fn assigned_page(&self, slot: usize) -> bool {
        self.slots
            .get(slot)
            .and_then(|&id| assignment(&self.document, id))
            .is_some()
    }
}

impl Live {
    pub(in crate::book) fn assigned_to(&self, slot: usize, key: &str) -> bool {
        self.slots
            .get(slot)
            .and_then(|&page| {
                assignment(&self.document, page).or_else(|| self.archive.assigned_owner(page))
            })
            .is_some_and(|owner| self.bases.get(key) == Some(&owner.value()))
    }

    pub(in crate::book) fn archived_slot(&self, slot: usize) -> bool {
        self.slots
            .get(slot)
            .is_some_and(|id| self.archive.contains(id))
    }
}

fn generated(doc: &Document, page: Identity, story: &str, room: &Room) -> bool {
    if room.anchor.is_some() || room.id != generated_key(story, page) {
        return false;
    }
    let Some(owner) = assignment(doc, page) else {
        return false;
    };
    matches!(doc.row(owner).map(|row| &row.own), Some(Own::Story(s)) if s.key == story)
}

// The saved step holds the ordered rooms and both carets. Reject a transition
// that would need to invent a key, a page assignment or an attachment on replay.
pub(super) fn check_chain(
    doc: &Document,
    slots: &[Identity],
    current: &Text,
    prior: &Text,
) -> R<()> {
    let (short, long) = if current.frames.len() <= prior.frames.len() {
        (current, prior)
    } else {
        (prior, current)
    };
    for (i, room) in long.frames.iter().enumerate() {
        let page = *slots.get(room.page).ok_or("Missing history page")?;
        match short.frames.get(i) {
            Some(other) if room.id == other.id && room.page == other.page => {}
            Some(_) => return Err("History target".into()),
            None if generated(doc, page, &long.id, room) => {}
            None => return Err("The saved frame no longer belongs to this story".into()),
        }
    }
    Ok(())
}

// The native frame namespace encodes the chain position. Verify the actual
// rows fit that encoding before relying on the existing editor history.
pub(super) fn detach(
    measured: &Document,
    (source, owner, slots): (&Document, Identity, &[Identity]),
    text: &mut Text,
    keep: usize,
) -> R<Document> {
    let Some(Own::Story(before)) = measured.row(owner).map(|r| &r.own) else {
        return Err("Missing measured story".into());
    };
    let Some(Own::Story(original)) = source.row(owner).map(|r| &r.own) else {
        return Err("Missing linked story".into());
    };
    if before.frames != original.frames
        || original.key != text.id
        || before.frames.len() != text.frames.len()
        || keep == 0
    {
        return Err("The measured frame order changed".into());
    }
    let mut after = before.clone();
    let mut writes = vec![];
    for (i, room) in text.frames.iter().enumerate().skip(keep).rev() {
        let page = *slots.get(room.page).ok_or("Missing frame host")?;
        if !generated(measured, page, &text.id, room) {
            break;
        }
        let id = after.frames.pop().ok_or("Missing frame identity")?;
        let row = measured.row(id).ok_or("Missing measured frame")?;
        if id != rows::frame_id(owner.value(), i)?
            || !matches!(&row.own, Own::Frame(f) if f.page == page && f.key == room.id && f.rect == room.rect && f.anchor.is_none())
        {
            return Err("The frame cannot be restored exactly".into());
        }
        writes.push(Edit::Removed(row.to_row()));
    }
    if writes.is_empty() {
        return Ok(measured.clone());
    }
    let count = after.frames.len();
    writes.push(Edit::Own {
        id: owner,
        earlier: Own::Story(before.clone()),
        new: Own::Story(after),
    });
    let draft = measured
        .replay(&writes, Direction::Forward)
        .map_err(|e| format!("Frame release: {e:?}"))?;
    if draft.replay(&writes, Direction::Backward).as_ref() != Ok(measured) {
        return Err("Incomplete frame history".into());
    }
    text.frames.truncate(count);
    Ok(draft)
}
