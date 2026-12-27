//! Trial-only sequencing of one page command. Prepare the intended sequence,
//! rebuild and publish the candidate, protect tables, then accept history.
//! The prepared copy stays separate from capture. Generated contents pages
//! never become artwork peers.
use super::{Accepted, Checkpoint, add};
use crate::book::page_draft::Draft;
use crate::book::page_order::Sequence;
use crate::book::pages::Action;
#[cfg(test)]
use crate::book::regression::page_baseline::acceptance::trial::pagination as probe;
use crate::book::{Book, Page, R, art, library, native};
use crate::editing::acceptance::Failure;
use crate::editor::Editor;

const INVALID: &str = "The prepared page change no longer matches the command";

struct Command {
    next: usize,
    cover: Page,
    entry: art::PageEntry,
    blank: Option<add::Blank>,
    copy: Option<Draft>,
    growth: Option<native::Growth>,
    slots: Vec<verity_document::Identity>,
    native: verity_document::Document,
}

impl<'a> Book<'a> {
    pub(super) fn stage_page(
        &mut self,
        e: &Editor<'a>,
        request: (Action, Sequence),
        prior: &Checkpoint,
    ) -> Result<Option<Accepted>, Failure> {
        let n = self.visible_page();
        let rank = self.work.rank(n);
        let Some(command) = Command::prepare(self, e, request, prior)? else {
            return Ok(None);
        };
        let next = command.next;
        let standing = self.standing_sequence();
        #[cfg(test)]
        probe::stop(probe::Fault::Sequence)?;
        self.reset_candidate(standing.as_ref())?;
        #[cfg(test)]
        probe::stop(probe::Fault::Rebuilt)?;
        #[cfg(test)]
        crate::editing::interruption::at(crate::editing::interruption::Point::ManualPublish)?;
        let allowed = standing
            .as_ref()
            .filter(|_| self.work.paging.overflow_error.is_some());
        self.publish_candidate(e, allowed)?;
        self.work.protect_tables(&prior.order, None)?;
        command.accept(self, prior, n)?;
        let focus = if self.work.paging.order.contains(&next) {
            next
        } else {
            self.work.paging.order[rank.min(self.work.total() - 1)]
        };
        // A removed editing page cannot be the view left behind by a
        // failed visit. Prove a surviving editor while rollback is possible.
        let fallback = (!self.work.paging.order.contains(&self.page))
            .then(|| self.surviving_view(e, focus))
            .transpose()?;
        Ok(Some(Accepted {
            page: focus,
            fallback,
        }))
    }
}

impl Command {
    fn prepare<'a>(
        b: &mut Book<'a>,
        e: &Editor<'a>,
        (cmd, mut seq): (Action, Sequence),
        prior: &Checkpoint,
    ) -> R<Option<Self>> {
        let n = b.visible_page();
        let mut copy = None;
        let next = match cmd {
            Action::Add | Action::Duplicate => {
                let (page, draft) = b.prepare_page(e, n, matches!(cmd, Action::Duplicate))?;
                copy = draft;
                seq.pages.insert(b.work.insertion(&seq, n, true), page);
                page
            }
            Action::Delete => {
                seq.remove(n);
                usize::MAX
            }
            Action::Move(from, target, after) => {
                move_source(b, &mut seq, (from, target, after))?;
                from
            }
        };
        if matches!(cmd, Action::Move(..)) && seq == b.work.sequence() {
            return Ok(None);
        }
        let blank = matches!(cmd, Action::Add)
            .then(|| add::Blank::prepared(b, prior, n, next))
            .transpose()?;
        let growth = matches!(cmd, Action::Add | Action::Duplicate)
            .then(|| b.work.live.growth(next, n))
            .transpose()?;
        if matches!(cmd, Action::Duplicate) {
            add::check_native(b, prior, n, growth.as_ref().ok_or(INVALID)?)?;
        }
        let mut cover = prior.art.observed[0].clone();
        cover.sequence = Some(seq);
        let entry = b.work.begin_page(cmd, copy.as_ref().map(|d| &d.page))?;
        b.work.doc.pages[0].clone_from(&cover);
        Ok(Some(Self {
            next,
            cover,
            entry,
            blank,
            copy,
            growth,
            slots: b.work.live.slots.clone(),
            native: b.work.live.document.clone(),
        }))
    }

    fn accept(self, b: &mut Book, prior: &Checkpoint, source: usize) -> R<()> {
        #[cfg(test)]
        if self.blank.is_some() {
            art::add_probes::pushed(b)?;
        }
        let growth = self
            .growth
            .as_ref()
            .map(|_| b.work.live.growth(self.next, source))
            .transpose()?;
        #[cfg(test)]
        let growth = growth.map(art::add_probes::growth).transpose()?;
        self.entry.attach(b, growth)?;
        #[cfg(test)]
        if self.blank.is_some() {
            art::add_probes::attached(b)?;
        } else {
            art::add_probes::manual(b)?;
        }
        if let Some(blank) = &self.blank {
            blank.verify(b, prior, source)?;
        } else {
            self.verify(b, prior)?;
        }
        let expected = self
            .blank
            .as_ref()
            .map(|blank| &blank.growth)
            .or(self.growth.as_ref());
        self.entry.accept(
            &mut b.work.art,
            (&prior.art.observed[0], &self.cover),
            expected,
        )
    }

    fn verify(&self, b: &Book, prior: &Checkpoint) -> R<()> {
        let old = &prior.art.observed;
        let pages = &b.work.doc.pages;
        let first = self.slots.len();
        if b.work.art.observed != *pages
            || pages[0] != self.cover
            || pages.get(1..old.len()) != Some(&old[1..])
            || b.work.live.slots.len() != pages.len()
            || !b.work.live.slots.starts_with(&self.slots)
            || b.work.live.story_count() != b.work.doc.stories.len()
            || b.editors.len() != b.work.doc.stories.len()
            || !b.changes.dirty
            || !b.changes.history_dirty
        {
            return Err(INVALID.into());
        }
        let mut stories = prior.stories;
        if let Some(draft) = &self.copy {
            self.verify_copy(b, prior, draft)?;
            stories += draft.stories.len();
        } else if b.work.inline.len() != prior.links
            || (pages.len() == first && b.work.live.document != self.native)
        {
            return Err(INVALID.into());
        }
        if b.work.doc.stories.len() != stories + 3 * (pages.len() - first) {
            return Err(INVALID.into());
        }
        b.verify_contents_order(first)
    }

    fn verify_copy(&self, b: &Book, prior: &Checkpoint, draft: &Draft) -> R<()> {
        let n = self.next;
        let id = self.slots[n];
        let place = b
            .work
            .live
            .document
            .page_place(id)
            .map_err(|e| e.sentence())?;
        let expected = self.native.page_place(id).map_err(|e| e.sentence())?;
        if n != prior.art.observed.len()
            || place != expected
            || b.work.doc.pages[n] != draft.page
            || draft.page.auto.is_some()
            || draft.page.sequence.is_some()
            || !b.work.paging.order.contains(&n)
            || prior.art.observed.iter().any(|p| p.id == draft.page.id)
            || !b.work.doc.stories[prior.stories..].starts_with(&draft.stories)
            || b.work.inline[prior.links..] != draft.links
        {
            return Err(INVALID.into());
        }
        let mut copies = draft.stories.iter().zip(&b.editors[prior.stories..]);
        if !copies.all(|(t, ed)| {
            matches!(t.frames.as_slice(),[f] if f.page==n)
                && ed
                    .as_ref()
                    .is_some_and(|e| e.binding() == (place.docket, vec![id]))
        }) {
            return Err(INVALID.into());
        }
        library::validate(&b.work.doc)
    }
}

fn move_source(b: &Book, seq: &mut Sequence, (from, target, after): (usize, usize, bool)) -> R<()> {
    if seq.pages.contains(&from) && seq.pages.contains(&target) {
        return seq.move_manual(from, target, after);
    }
    seq.pages.retain(|p| *p != from);
    seq.pages.insert(b.work.insertion(seq, target, after), from);
    Ok(())
}
