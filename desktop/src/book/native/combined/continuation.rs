//! Extend a private journal one native edit at a time. A branch clears
//! only the future of the stack that actually received the new edit.
use super::*;
use sequence::{Action, Kind, Transition};

impl Checkpoint {
    fn source(&self, book: &Book, before: &Document) -> R<()> {
        if fingerprint(&self.native_bytes()?) != book.disk.hash
            || self.current.document != *before
            || self.current.order != book.work.paging.order
            || self.slots != book.work.live.slots
        {
            return Err("The new edit does not follow this saved revision".into());
        }
        Ok(())
    }

    pub(super) fn branch(&mut self, edit: &Combined, next: &Parts) -> R<()> {
        self.source(edit.book, edit.before)?;
        let owner = edit.owner.value();
        let floor = format!("floor/{owner}");
        let prior = self.parts.get(&floor).ok_or("Missing fragment floor")?;
        let earlier = u64::from_be_bytes(prior.as_slice().try_into().map_err(|_| "Invalid floor")?);
        if earlier == 0 || earlier > edit.floor {
            return Err("Invalid fragment floor".into());
        }
        self.retain_history(next, edit.action(), (owner, &[floor]))
    }

    fn retain_history(
        &mut self,
        next: &Parts,
        action: Action,
        (owner, changed): (u64, &[String]),
    ) -> R<()> {
        let stack = action.stack(owner);
        let prefix = format!("{stack}/1/");
        self.parts.retain(|key, _| !key.starts_with(&prefix));
        let step = action.key(owner);
        let past = format!("{stack}/0/");
        if self.parts.keys().filter(|k| k.starts_with(&past)).count() != action.index
            || self.parts.contains_key(&step)
            || !next.contains_key(&step)
            || next.len() != self.parts.len() + 1
            || self.parts.iter().any(|(key, data)| {
                !changed.contains(key) && key != "linked-selection" && next.get(key) != Some(data)
            })
        {
            return Err("Earlier history or saved resources changed".into());
        }
        self.hosts.truncate(self.command.count());
        Ok(())
    }
}

impl Transition {
    // Artwork moves the same entry across stacks. Both sides of the
    // placement must match even when all native text rows are identical.
    pub(super) fn picture(&self, old: &Parts, next: &Parts) -> R<Vec<String>> {
        let Kind::Artwork { before, after } = self.kind else {
            return Ok(vec![]);
        };
        let (keys, start, end) = moved_pictures(old, next)?;
        let (from, to) = if self.redo {
            (before, after)
        } else {
            (after, before)
        };
        if old.get(&self.from) != next.get(&self.to) || start != from || end != to {
            return Err("The saved picture or its placement changed".into());
        }
        Ok(keys)
    }
}

// The only way to submit another edit is through a reopened test book.
// No ordinary file or UI command calls these entry points.
#[cfg(test)]
impl Book<'_> {
    pub(in crate::book) fn next_trial(
        &mut self,
        editor: &Editor,
        prior: &[u8],
    ) -> R<(Document, Parts)> {
        let (doc, source) = ok(magazine::read(prior))?;
        let mut previous = Checkpoint::read(&doc, source)?;
        let mut parts = self.magazine_parts(editor)?;
        records::write_slots(&mut parts, &self.work.live.slots)?;
        if self.work.live.slots.len() > previous.slots.len() {
            return previous.record_growth(self, editor, parts);
        }
        previous.expand(None)?;
        let (doc, result) = if previous.current.document == self.work.live.document {
            previous.picture_step(self, parts)?
        } else {
            self.story_step(editor, previous, parts)?
        };
        records::verify_step(self.cap, &doc, &result)?;
        Ok((doc, result))
    }

    fn story_step(
        &self,
        editor: &Editor,
        previous: Checkpoint,
        parts: Parts,
    ) -> R<(Document, Parts)> {
        let before = previous.current.document.clone();
        let (review, trial) = self.combined_review(editor);
        let edit = match trial {
            Some(release) => release,
            None if review.is_empty() => {
                let story = &self.work.doc.stories[self.active];
                let base = self.work.live.bases.get(&story.id).ok_or("Missing story")?;
                Combined::capture(self, editor, (&before, local(*base, 0)?), None)?
            }
            None => return Err("Incomplete page review".into()),
        };
        edit.checkpoint(Some(parts), Some(previous))
    }
}

#[cfg(test)]
impl Checkpoint {
    fn picture_step(mut self, book: &Book, next: Parts) -> R<(Document, Parts)> {
        self.source(book, &book.work.live.document)?;
        let (pages, before, after) = moved_pictures(&self.parts, &next)?;
        let archived = self.applied()?;
        let surviving = |slot: usize| {
            self.current.order.contains(&slot) && !archived.iter().any(|h| h.growth.slot == slot)
        };
        let unavailable = pages
            .iter()
            .any(|key| !key[5..].parse().is_ok_and(surviving));
        if unavailable {
            return Err("Picture page is unavailable".into());
        }
        let index = self
            .parts
            .keys()
            .filter(|k| k.starts_with("art/0/"))
            .count();
        let action = Action {
            index,
            kind: Kind::Artwork { before, after },
        };
        let focus = self.command.focus();
        self.retain_history(&next, action, (focus.owner, &pages))?;
        if self.parts.get("linked-selection") != next.get("linked-selection") {
            return Err("The picture edit moved the story selection".into());
        }
        self.parts = next;
        let order = self.current.order.clone();
        self.current.detach(&self.slots, &self.applied()?)?;
        records::replace_order(&mut self.parts, &order, &self.current.order)?;
        self.command
            .push((focus, action), &book.work.live.document, &self.current);
        self.command.check(&self.hosts)?;
        let (version, parts) = self.finish()?;
        Ok((version.document, parts))
    }
}

// A grouped artwork step can move placements on several pages. Bind the
// page keys and both sets of placements without copying the image data.
fn moved_pictures(prior: &Parts, next: &Parts) -> R<(Vec<String>, records::Stamp, records::Stamp)> {
    let mut keys = Vec::new();
    for (key, bytes) in prior {
        if !key.starts_with("page/") || next.get(key) == Some(bytes) {
            continue;
        }
        let target = next.get(key).ok_or("Missing picture page")?;
        check_placements(bytes, target)?;
        keys.push(key.clone());
    }
    if keys.is_empty() {
        return Err("No changed picture".into());
    }
    let stamp = |parts: &Parts| -> R<records::Stamp> {
        let pages: Vec<_> = keys.iter().map(|k| (k, fingerprint(&parts[k]))).collect();
        Ok(fingerprint(&ok(serde_json::to_vec(&pages))?))
    };
    let (start, end) = (stamp(prior)?, stamp(next)?);
    Ok((keys, start, end))
}

fn check_placements(bytes: &[u8], target: &[u8]) -> R<()> {
    let mut before: Page = ok(serde_json::from_slice(bytes))?;
    let after: Page = ok(serde_json::from_slice(target))?;
    if before == after {
        return Err("Missing picture move".into());
    }
    for (old, new) in before.objects.iter_mut().zip(&after.objects) {
        if old.asset.is_some() && old.insert.is_none() {
            old.rect = new.rect;
        }
    }
    if before != after {
        return Err("Other page content changed".into());
    }
    Ok(())
}
