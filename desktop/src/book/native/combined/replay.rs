//! Apply one direction to private data. Return a fresh inverse record.
//! No borrowed editor, document or captured placement survives a reopen.
use super::*;
use records::replace_order;
use sequence::{Focus, Kind, Transition};
use verity_studio::pagination::contraction::Evidence;

impl Checkpoint {
    pub(super) fn apply(
        &mut self,
        cap: &Capture,
        measured: Option<&Document>,
        redo: bool,
    ) -> R<()> {
        let step = self.command.transition(&self.parts, redo)?;
        if let Some(range) = step.growth()? {
            return self.replay_growth(cap, &step, range);
        }
        self.expand(measured)?;
        if self.command.complete() {
            self.magazine_step(cap, &step)?;
        } else {
            self.editor_step(cap, &step)?;
            self.move_to(&step);
        }
        self.command.check_full(&self.current, measured)?;
        let order = self.current.order.clone();
        self.current.detach(&self.slots, &self.applied()?)?;
        if self.command.complete() {
            replace_order(&mut self.parts, &order, &self.current.order)?;
        }
        Ok(())
    }

    // Open every archived host at its original position before touching
    // either story stack. The complete native revision is checked again.
    pub(super) fn expand(&mut self, measured: Option<&Document>) -> R<()> {
        let order = self.current.order.clone();
        for host in self.applied()? {
            self.current.restore(&self.slots, &host)?;
        }
        if !self.current.archive.is_empty() {
            return Err("Extra archived pages".into());
        }
        self.command.check_full(&self.current, measured)?;
        if self.command.complete() {
            replace_order(&mut self.parts, &order, &self.current.order)?;
        }
        check_hosts(self)
    }

    // The complete form uses the native magazine reader and native Undo
    // and Redo, including the inactive stories and both artwork stacks.
    fn magazine_step(&mut self, cap: &Capture, step: &Transition) -> R<()> {
        let (mut book, mut editor) = self.open_view(cap)?;
        if !self.parts.contains_key(&step.from) {
            return Err("Missing saved history step".into());
        }
        check_release(self, &book, &editor)?;
        step.perform(&mut book, &mut editor)?;
        if book.work.paging.order != self.current.order {
            return Err("Story history changed page order or identities".into());
        }
        self.move_to(step);
        let target = self.command.focus();
        if target.owner != step.owner || matches!(step.kind, Kind::Artwork { .. }) {
            target.restore(&mut book, &mut editor)?;
        }
        self.restore_display(&mut book, &editor)?;
        check_release(self, &book, &editor)?;
        let mut next = book.magazine_parts(&editor)?;
        records::write_slots(&mut next, &self.slots)?;
        self.check_inverse(&next, step)?;
        self.parts = next;
        self.current.document = book.work.live.document;
        self.current.selection = editor.locations();
        Ok(())
    }

    // The page order is already restored. Permit the selected stack entry,
    // focus and, for a picture move, the exact recorded page change.
    fn check_inverse(&self, next: &Parts, step: &Transition) -> R<()> {
        let from = &step.from;
        let to = &step.to;
        if self.parts.contains_key(to) || next.contains_key(from) || !next.contains_key(to) {
            return Err("The linked step was not the next history entry".into());
        }
        let picture = step.picture(&self.parts, next)?;
        let changed = self.parts.iter().any(|(key, data)| {
            key != from
                && key != "linked-selection"
                && next.get(key) != Some(data)
                && !picture.contains(key)
        });
        if changed || next.len() != self.parts.len() || !next.contains_key("linked-selection") {
            return Err("Another saved record changed during story replay".into());
        }
        Ok(())
    }

    // During typing, keep the earlier steps and image bytes with the book.
    // Decode only the affected editor step on the restored page order.
    fn editor_step(&mut self, cap: &Capture, step: &Transition) -> R<()> {
        let doc = &self.current.document;
        let owner = local(step.owner, 0)?;
        let Some(Own::Story(story)) = doc.row(owner).map(|r| &r.own) else {
            return Err("Missing linked story".into());
        };
        let mut text = rows::project_story(doc, story.clone(), &self.slots)?;
        let binding = ownership::binding(doc, &self.slots, &text)?;
        let history = self.take_history(step)?;
        let mut editor = Editor::restore_bound(
            cap,
            &text,
            &binding,
            crate::publication_format::PublicationFormat::BUILT_IN.indent,
        )?;
        history.restore((cap, &binding), &text, &mut editor)?;
        editor.resume(self.current.selection)?;
        editor.history(step.redo)?;
        editor.snapshot(&mut text)?;
        if editor.fragment_floor() != history.floor {
            return Err("Story history changed its next identity".into());
        }
        let base = step.owner;
        let mut edits = vec![];
        let rows = story_rows(&text, base, &self.slots)?;
        diff_rows(&self.current.document, base, rows, &mut edits)?;
        self.current.document = self
            .current
            .document
            .replay(&edits, Direction::Forward)
            .map_err(|e| format!("Story replay: {e:?}"))?;
        self.current.selection = editor.locations();
        let mut inverse = editor.export_steps(&text, !step.redo)?;
        let entry = stacks::encode_entry(cap, inverse.pop().ok_or("Missing inverse story step")?)?;
        self.parts
            .insert(step.to.clone(), ok(serde_json::to_vec(&entry))?);
        let selection = (&text.id, self.current.selection);
        self.parts.insert(
            "linked-selection".into(),
            ok(serde_json::to_vec(&selection))?,
        );
        Ok(())
    }

    fn take_history(&mut self, step: &Transition) -> R<History> {
        let data = self.parts.remove(&step.from).ok_or("Missing story step")?;
        let entry: Entry = ok(serde_json::from_slice(&data))?;
        let floor = self
            .parts
            .get(&format!("floor/{}", step.owner))
            .ok_or("Missing story floor")?;
        let floor = u64::from_be_bytes(floor.as_slice().try_into().map_err(|_| "Invalid floor")?);
        if !entry.2.is_empty() || floor == 0 || self.parts.len() != 3 {
            return Err("Unexpected linked history records".into());
        }
        let mut history = History {
            floor,
            ..History::default()
        };
        if step.redo {
            history.future.push(entry);
        } else {
            history.past.push(entry);
        }
        Ok(history)
    }
}

fn check_hosts(state: &Checkpoint) -> R<()> {
    let doc = &state.current.document;
    if doc
        .pages()
        .ne(state.current.order.iter().map(|&i| state.slots[i]))
    {
        return Err("Page slots and reading order disagree".into());
    }
    for host in state.applied()? {
        let owner = local(host.owner, 0)?;
        let page = *state
            .slots
            .get(host.growth.slot)
            .ok_or("Missing continuation slot")?;
        let role = &doc.page_facts(page).map_err(|e| e.sentence())?.role;
        if state.current.order.get(host.position) != Some(&host.growth.slot)
            || *role != (PageRole::Continuation { owner })
        {
            return Err("The continuation moved or changed owners".into());
        }
    }
    Ok(())
}

// Recheck the saved book on the measured side of the transition.
// Restoring placements must never override later artwork or dependencies.
pub(super) fn check_release(state: &Checkpoint, book: &Book, editor: &Editor) -> R<()> {
    if state.command.count() == 0 {
        return Ok(());
    }
    let doc = &book.work.live.document;
    let slots = book
        .replay_resources(doc, editor)
        .ok_or("Incomplete page evidence")?;
    let applied = state.applied()?;
    for host in &applied {
        let slot = host.growth.slot;
        let page = state.slots[slot];
        doc.check_page_frames(page, None)
            .map_err(|e| e.sentence())?;
        let owner = local(host.owner, 0)?;
        let key = story_key(doc, host.owner)?;
        let index = book
            .work
            .destination(key)
            .ok_or("Missing continuation owner")?;
        if Host::new(book, owner, page)? != *host
            || book.page_evidence(page, (index, editor), Some(&slots)) != Evidence::Clear
        {
            return Err("Another edit still needs this page".into());
        }
    }
    let mut short = Version::measured(book, editor.locations());
    short.detach(&state.slots, &applied)?;
    book.check_art_order(editor, &short.order)?;
    short.confirm(book, None)
}

fn story_key(doc: &Document, owner: u64) -> R<&str> {
    let Some(Own::Story(story)) = doc.row(local(owner, 0)?).map(|r| &r.own) else {
        return Err("Missing linked story".into());
    };
    Ok(&story.key)
}

impl Focus {
    pub(super) fn restore<'a>(&self, book: &mut Book<'a>, editor: &mut Editor<'a>) -> R<()> {
        let key = story_key(&book.work.live.document, self.owner)?.to_owned();
        book.resume_linked(editor, &key, self.selection)?;
        let active = &book.work.doc.stories[book.active].id;
        if book.work.live.bases.get(active) != Some(&self.owner)
            || editor.locations() != self.selection
        {
            return Err("Could not restore the linked selection".into());
        }
        Ok(())
    }
}

impl Transition {
    pub(super) fn perform<'a>(&self, book: &mut Book<'a>, editor: &mut Editor<'a>) -> R<()> {
        book.settle_before_change(editor)?;
        let (Kind::Story { after } | Kind::Growth { after, .. }) = self.kind else {
            return book.object_history(editor, self.redo);
        };
        let active = &book.work.doc.stories[book.active].id;
        let switched = book.work.live.bases.get(active) != Some(&self.owner);
        if switched && self.redo {
            return Err("Wrong story for Redo".into());
        }
        if switched {
            Focus {
                owner: self.owner,
                selection: after,
            }
            .restore(book, editor)?;
        }
        let floor = editor.fragment_floor();
        book.story_history(editor, self.redo)?;
        book.publish(editor)?;
        book.follow(editor)?;
        if editor.fragment_floor() != floor {
            return Err("Story history changed its next identity".into());
        }
        Ok(())
    }
}

#[test]
fn a05_private_replay_checks_before_story_history() -> R<()> {
    let cap = crate::capture()?;
    let mut a = crate::book::regression::issue(&cap)?;
    let b = a.book.as_mut().unwrap();
    let e = &mut a.editor;
    e.paste("Private history")?;
    b.publish(e)?;
    let step = Transition {
        redo: false,
        target: 0,
        owner: b.work.live.bases[&b.work.doc.stories[b.active].id],
        kind: Kind::Story {
            after: e.locations(),
        },
        from: String::new(),
        to: String::new(),
    };
    b.simulate_interruption(crate::editing::pending::Scope::Uncertain, e);
    let stamp = e.draft_stamp();
    let before = b.work.live.clone();
    let result = step.perform(b, e);
    assert!(e.matches_draft(&stamp) && before == b.work.live);
    assert_eq!(result, Err(b.pending_error()));
    Ok(())
}
