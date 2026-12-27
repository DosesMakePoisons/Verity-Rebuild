//! General Undo and combined replay both reach `story_history`. Settle input
//! first. Before removing continuations, check both artwork stacks and
//! prepare native changes on a copy. If preparation fails after the editor
//! steps, try to reverse that step. Once installed, the replay stands even
//! if refreshing positions, resetting order or focusing the page fails.
use super::{Live, diff_rows, generated_key, local, story_rows};
use crate::book::{Book, R, Text, ok, page_order};
use crate::editor::Editor;
use verity_document::{Direction, Identity, Own, PageRole};
impl<'a> Book<'a> {
    pub(in crate::book) fn story_history(&mut self, e: &mut Editor<'a>, redo: bool) -> R<()> {
        self.settle_before_change(e)?;
        let added = e.page_step(redo).to_vec();
        if added.is_empty() {
            self.check_frame_step(e, redo)?;
            return e.history(redo);
        }
        let mut live = self.work.live.clone();
        let mut order = self.work.sequence();
        if !redo {
            self.check_growth_undo(e, &order, &added)?;
        }
        let t = &self.work.doc.stories[self.active];
        let base = live.bases.get(&t.id).ok_or("Missing story identity")?;
        let owner = local(*base, 0)?;
        restore_pages(&mut live, &mut order, &added, redo)?;
        check_pages(self, &live, &added, owner)?;
        e.history(redo)?;
        let mut prepare = || -> R<Text> {
            let mut text = t.clone();
            e.snapshot(&mut text)?;
            let mut edits = vec![];
            diff_rows(
                &live.document,
                owner.value(),
                story_rows(&text, owner.value(), &live.slots)?,
                &mut edits,
            )?;
            live.document = live
                .document
                .replay(&edits, Direction::Forward)
                .map_err(|e| format!("{e:?}"))?;
            release_pages(
                &mut live,
                &mut order,
                &added,
                ([t, &text][usize::from(redo)], !redo),
            )?;
            Ok(text)
        };
        let text = match prepare() {
            Ok(text) => text,
            Err(err) => {
                e.history(!redo)?;
                return Err(err);
            }
        };
        live.versions.insert(t.id.clone(), e.revision);
        self.work.live = live;
        self.work.doc.stories[self.active] = text;
        self.work.doc.pages[0].sequence = Some(order);
        self.work.art.observed[0] = self.work.doc.pages[0].clone();
        self.changes.history_dirty = true;
        self.invalidate_shared_text();
        self.refresh_positions(e)?;
        self.reset_order()?;
        let page = self.work.doc.stories[self.active].frames[e.slot_index()].page;
        self.focus(e, page, self.active)
    }
}

impl Book<'_> {
    // A cover edit can still need this reading order. Check both artwork
    // stacks before touching the live editor or consuming its Undo.
    fn check_growth_undo(
        &self,
        e: &Editor,
        order: &page_order::Sequence,
        added: &[(usize, usize)],
    ) -> R<()> {
        let kept: Vec<_> = order
            .pages
            .iter()
            .copied()
            .filter(|&i| !added.iter().any(|&(slot, _)| slot == i))
            .collect();
        self.check_art_order(e, &kept)
            .map_err(|_| "Artwork history still needs this page order".into())
    }
}

fn restore_pages(
    live: &mut Live,
    order: &mut page_order::Sequence,
    added: &[(usize, usize)],
    redo: bool,
) -> R<()> {
    if !redo {
        return Ok(());
    }

    for &(slot, prior) in added {
        let growth = live.growth(slot, prior)?;
        live.replay_growth(&growth, true)?;
        let at = order
            .pages
            .iter()
            .position(|&s| s == prior)
            .ok_or("Missing page before continuation")?;
        order.pages.insert(at + 1, slot);
    }
    Ok(())
}
fn check_pages(book: &Book, live: &Live, added: &[(usize, usize)], owner: Identity) -> R<()> {
    let t = &book.work.doc.stories[book.active];
    for &(slot, _) in added {
        let page = *live.slots.get(slot).ok_or("Missing continuation slot")?;
        let facts = live.document.page_facts(page).map_err(|e| e.sentence())?;
        let p = &book.work.doc.pages[slot];
        if facts.role != (PageRole::Continuation { owner })
            || !p.objects.is_empty()
            || !p.fields.is_empty()
            || book
                .work
                .doc
                .stories
                .iter()
                .any(|s| s.id != t.id && s.frames.iter().any(|f| f.page == slot))
        {
            return Err("The continuation has other work on it".into());
        }
    }
    Ok(())
}
fn release_pages(
    live: &mut Live,
    order: &mut page_order::Sequence,
    added: &[(usize, usize)],
    (current, undo): (&Text, bool),
) -> R<()> {
    for &(slot, prior) in added.iter().rev() {
        if !current
            .frames
            .iter()
            .any(|f| f.page == slot && f.id == generated_key(&current.id, live.slots[slot]))
        {
            return Err("Missing generated frame".into());
        }
        if undo {
            let growth = live.growth(slot, prior)?;
            live.replay_growth(&growth, false)?;
            order.pages.retain(|&p| p != slot);
        }
    }
    Ok(())
}

impl<'a> Book<'a> {
    pub(in crate::book) fn linked_selection(&self, e: &Editor) -> R<Option<Vec<u8>>> {
        let t = &self.work.doc.stories[self.active];
        if t.frames.len() < 2 || self.work.role(t).is_some() {
            return Ok(None);
        }
        let page = self.work.live.slots[t.frames[0].page];
        let Ok(place) = self.work.live.document.page_place(page) else {
            return Ok(None);
        };
        if !matches!(self.work.live.document.row(place.docket).map(|r|&r.own),Some(Own::Docket(d)) if d.pagination.overflow==verity_document::Overflow::Automatic)
        {
            return Ok(None);
        }
        ok(serde_json::to_vec(&(&t.id, e.locations()))).map(Some)
    }

    pub(in crate::book) fn restore_linked_selection(
        &mut self,
        e: &mut Editor<'a>,
        bytes: &[u8],
    ) -> R<()> {
        let (key, positions): (String, [crate::editor::history::Location; 2]) =
            ok(serde_json::from_slice(bytes))?;
        self.resume_linked(e, &key, positions)
    }

    pub(in crate::book) fn resume_linked(
        &mut self,
        e: &mut Editor<'a>,
        key: &str,
        positions: [crate::editor::history::Location; 2],
    ) -> R<()> {
        let i = self
            .work
            .destination(key)
            .ok_or("Missing selection story")?;
        let index = usize::try_from(positions[1].2)
            .ok()
            .and_then(|n| n.checked_sub(1))
            .ok_or("Invalid selection frame")?;
        let page = self.work.doc.stories[i]
            .frames
            .get(index)
            .ok_or("Missing selection frame")?
            .page;
        if self.work.paging.order.contains(&page) {
            self.focus(e, page, i)?;
            e.resume(positions)?;
            self.follow(e)?;
        }
        Ok(())
    }
}
