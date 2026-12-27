//! An insertion runs on the shorter order so the allocator cannot borrow
//! a released slot. Native Undo retains the new slots, assets and spent IDs.
use super::*;
#[cfg(test)]
use sequence::{Action, Focus};
use sequence::{Kind, Transition};
use std::ops::Range;

impl Transition {
    pub(super) fn growth(&self) -> R<Option<Range<usize>>> {
        match self.kind {
            Kind::Growth { first, count, .. } | Kind::Insert { first, count } if count > 0 => Ok(
                Some(first..first.checked_add(count).ok_or("Invalid page range")?),
            ),
            Kind::Growth { .. } | Kind::Insert { .. } => Err("Missing added pages".into()),
            _ => Ok(None),
        }
    }
}

impl Checkpoint {
    pub(super) fn projected(&self) -> R<Vec<u8>> {
        let mut parts = self.parts.clone();
        self.current.archive.store(&mut parts)?;
        ok(magazine::base(&self.current.document, &parts))
    }

    pub(super) fn check_projection(&self, cap: &Capture) -> R<()> {
        let mut full = self.clone();
        full.expand(None)?;
        let (book, editor) = full.open_view(cap)?;
        replay::check_release(&full, &book, &editor)
    }

    pub(super) fn replay_growth(
        &mut self,
        cap: &Capture,
        step: &Transition,
        added: Range<usize>,
    ) -> R<()> {
        if added.end > self.slots.len() || !self.command.complete() {
            return Err("Invalid page growth".into());
        }
        self.check_projection(cap)
            .map_err(|s| format!("source projection: {s}"))?;
        let (mut book, mut editor) = self.open_view(cap)?;
        if !self.parts.contains_key(&step.from)
            || (matches!(step.kind, Kind::Insert { .. })
                && !book.work.art.adds_pages(step.redo, added.clone()))
        {
            return Err("Wrong page growth revision".into());
        }
        step.perform(&mut book, &mut editor)?;
        self.move_to(step);
        let focus = self.command.focus();
        if focus.owner != step.owner || matches!(step.kind, Kind::Insert { .. }) {
            focus.restore(&mut book, &mut editor)?;
        }
        self.restore_display(&mut book, &editor)?;
        let mut next = book.magazine_parts(&editor)?;
        records::write_slots(&mut next, &self.slots)?;
        self.current.archive.store(&mut self.parts)?;
        self.check_growth((step, &added), &book.work.paging.order, &next)?;
        self.adopt(&book, &editor, next)?;
        self.command.check_visible(&self.current)?;
        self.check_projection(cap)
            .map_err(|s| format!("target projection: {s}"))
    }

    fn adopt(&mut self, book: &Book, editor: &Editor, mut parts: Parts) -> R<()> {
        let (mut archive, _) = Archive::read(&book.work.live.document, &mut parts)?;
        let mut pending = Archive::default();
        for host in self.applied()? {
            archive.take(&self.slots, &host.growth, &mut pending)?;
        }
        if pending != self.current.archive {
            return Err("Growth changed an earlier released page".into());
        }
        archive.store(&mut parts)?;
        self.parts = parts;
        self.current.document = book.work.live.document.clone();
        self.current.order.clone_from(&book.work.paging.order);
        self.current.selection = editor.locations();
        Ok(())
    }

    fn check_growth(
        &self,
        (step, added): (&Transition, &Range<usize>),
        order: &[usize],
        next: &Parts,
    ) -> R<()> {
        let (old, new) = if step.redo {
            (&self.current.order[..], order)
        } else {
            (order, &self.current.order[..])
        };
        check_order(old, new, added)?;
        if self.parts.contains_key(&step.to)
            || !next.contains_key(&step.to)
            || next.contains_key(&step.from)
        {
            return Err("Page growth moved the wrong history entry".into());
        }
        let insert = matches!(step.kind, Kind::Insert { .. });
        if insert && self.parts.get(&step.from) != next.get(&step.to) {
            return Err("Grouped history changed".into());
        }
        let mut allowed = std::collections::BTreeSet::from([
            step.from.clone(),
            step.to.clone(),
            "linked-selection".into(),
            "page/0".into(),
        ]);
        for slot in added.clone() {
            let id = self.slots[slot].value();
            allowed.insert(format!("detached/{id}"));
            allowed.insert(format!("detached-owner/{id}"));
        }
        if insert {
            allowed.extend(added.clone().map(|slot| format!("page/{slot}")));
            let at = new
                .iter()
                .position(|&i| i == added.start)
                .ok_or("Missing group")?;
            let prior = at.checked_sub(1).ok_or("Missing insert host")?;
            allowed.insert(format!("page/{}", new[prior]));
        }
        if self
            .parts
            .keys()
            .chain(next.keys())
            .any(|k| !allowed.contains(k) && self.parts.get(k) != next.get(k))
        {
            return Err("Growth changed unrelated records".into());
        }
        Ok(())
    }
}

fn check_order(before: &[usize], after: &[usize], added: &Range<usize>) -> R<()> {
    let remaining = after.iter().copied().filter(|i| !added.contains(i));
    let extra = after.iter().copied().filter(|i| added.contains(i));
    if before.iter().any(|i| added.contains(i))
        || extra.ne(added.clone())
        || remaining.ne(before.iter().copied())
    {
        return Err("Unexpected page insertion or order".into());
    }
    Ok(())
}

#[cfg(test)]
impl Checkpoint {
    pub(super) fn record_growth(
        mut self,
        book: &Book,
        editor: &Editor,
        next: Parts,
    ) -> R<(Document, Parts)> {
        let first = self.slots.len();
        let slots = &book.work.live.slots;
        if !slots.starts_with(&self.slots) || fingerprint(&self.projected()?) != book.disk.hash {
            return Err("The starting pages or saved history changed".into());
        }
        let added = first..slots.len();
        check_order(&self.current.order, &book.work.paging.order, &added)?;
        let (start, action) = self.insertion(book, editor, added)?;
        let mut prior = self.parts.clone();
        self.current.archive.store(&mut prior)?;
        self.slots.clone_from(slots);
        self.hosts.truncate(self.command.count());
        if matches!(action.kind, Kind::Growth { .. }) {
            let (prior, shown) =
                start.page_choices(editor, &self.current.document, &book.work.live.document)?;
            self.command.set_start_view(prior);
            self.current.shown = shown;
        }
        self.adopt(book, editor, next)?;
        let (full, places) = self.restore_positions(action.kind)?;
        self.command.push((start, action), &full, &self.current);
        self.command.reserve(&full, places, &slots[first..])?;
        self.command.check(&self.hosts)?;
        let (version, records) = self.finish()?;
        let doc = version.document;
        let cap = book.cap;
        let (undo, inverse) = super::replay(cap, (&doc, None), records.clone(), false)?;
        check_prior(&prior, &inverse, (action, start.owner), book)?;
        let (redo, repeated) = super::replay(cap, (&undo.document, None), inverse, true)?;
        if redo.document != doc || repeated != records {
            return Err("Page growth did not replay exactly".into());
        }
        Ok((doc, records))
    }

    fn insertion(&self, book: &Book, editor: &Editor, added: Range<usize>) -> R<(Focus, Action)> {
        let first = added.start;
        let count = added.len();
        let page_step = editor.page_step(false);
        if !page_step.iter().map(|p| p.0).eq(added) {
            let index = self
                .parts
                .keys()
                .filter(|key| key.starts_with("art/0/"))
                .count();
            return Ok((
                self.command.focus(),
                Action {
                    index,
                    kind: Kind::Insert { first, count },
                },
            ));
        }

        let story = &book.work.doc.stories[book.active];
        let owner = *book.work.live.bases.get(&story.id).ok_or("Missing story")?;
        let (index, undo) = editor.undo_step(story)?;
        if !evidence::matches_story(
            &self.current.document,
            local(owner, 0)?,
            &undo.0,
            &self.slots,
        ) {
            return Err("The grown story changed".into());
        }
        let kind = Kind::Growth {
            first,
            count,
            after: editor.locations(),
        };
        Ok((
            Focus {
                owner,
                selection: undo.1,
            },
            Action { index, kind },
        ))
    }

    // Reconstruct the expanded reading order from recorded predecessors.
    // Each boundary retains both the position and the page immediately before it.
    fn restore_positions(&self, kind: Kind) -> R<(Document, Vec<(usize, u64)>)> {
        let mut full = self.current.clone();
        for mut host in self.applied()? {
            host.locate(&full.order, &self.slots, kind)?;
            full.restore(&self.slots, &host)?;
        }
        let positions = self
            .hosts
            .iter()
            .map(|h| {
                full.order
                    .iter()
                    .position(|i| *i == h.growth.slot)
                    .and_then(|at| Some((at, self.slots[full.order[at.checked_sub(1)?]].value())))
                    .ok_or("Missing page position")
            })
            .collect::<Result<Vec<_>, _>>()?;
        Ok((full.document, positions))
    }
}

#[cfg(test)]
fn check_prior(
    prior: &Parts,
    inverse: &Parts,
    (action, owner): (Action, u64),
    book: &Book,
) -> R<()> {
    let future = format!("{}/1/", action.stack(owner));
    let floor = format!("floor/{owner}");
    let story = matches!(action.kind, Kind::Growth { .. });
    if story && prior.get(&floor) > inverse.get(&floor) {
        return Err("Growth lowered the next fragment identity".into());
    }
    let changed = prior.iter().any(|(key, data)| {
        key != "linked-selection"
            && key != ownership::SLOTS
            && !(story && key == &floor)
            && !key.starts_with(&future)
            && inverse.get(key) != Some(data)
    });
    let mut allowed = additions(book, action.kind)?;
    allowed.extend([CONTROL.into(), POSITIONS.into(), format!("{future}0")]);
    let extra = inverse
        .keys()
        .any(|k| !allowed.contains(k) && (!prior.contains_key(k) || k.starts_with(&future)));
    if changed || extra {
        return Err("Growth did not restore the earlier saved records".into());
    }
    Ok(())
}

// Newly allocated pages keep their own text floors and page records
// through native Undo. A grouped insert also retains its rendered artwork.
#[cfg(test)]
fn additions(book: &Book, kind: Kind) -> R<std::collections::BTreeSet<String>> {
    let (Kind::Growth { first, count, .. } | Kind::Insert { first, count }) = kind else {
        return Err("Missing inserted pages".into());
    };
    let mut allowed = std::collections::BTreeSet::new();
    for slot in first..first + count {
        let id = book.work.live.slots[slot].value();
        allowed.insert(format!("page/{slot}"));
        allowed.insert(format!("detached/{id}"));
        allowed.insert(format!("detached-owner/{id}"));
    }
    if matches!(kind, Kind::Insert { .. }) {
        let objects = book.work.doc.pages.iter().flat_map(|p| &p.objects);
        for asset in objects
            .filter(|o| o.insert.is_some())
            .filter_map(|o| o.asset.as_ref())
        {
            allowed.insert(format!("asset/{asset}"));
        }
        let stories = book
            .work
            .doc
            .stories
            .iter()
            .filter(|s| s.frames.iter().all(|f| f.page >= first));
        for story in stories {
            let base = book
                .work
                .live
                .bases
                .get(&story.id)
                .ok_or("Missing added story")?;
            allowed.insert(format!("floor/{base}"));
        }
    }
    Ok(allowed)
}

#[cfg(test)]
impl Host {
    fn locate(&mut self, order: &[usize], slots: &[Identity], kind: Kind) -> R<()> {
        let prior = self.growth.predecessor();
        let at = order
            .iter()
            .position(|&i| slots[i].value() == prior)
            .ok_or("Lost insertion point")?;
        self.position = at + 1;
        // A newer linked run at the same insertion point comes first
        // when native artwork history reconstructs the cover order.
        if let Kind::Growth { first, count, .. } = kind
            && order.get(self.position) == Some(&first)
        {
            self.position += count;
            self.growth.follow(slots[first + count - 1]);
        }
        Ok(())
    }
}
