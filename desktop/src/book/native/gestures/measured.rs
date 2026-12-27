//! A measurement belongs to one private draft. A later edit cannot reuse it.
use super::*;
use crate::book::native::combined::RemovalGroup;
use crate::book::native::evidence::matches_story;
use verity_studio::pagination::{
    Allocation, Demand,
    contraction::{Decision, Unknown},
    measured_fragments,
};

pub(crate) struct Staged {
    pub(super) doc: Document,
    pub(super) slots: Vec<Identity>,
    pub(super) additions: std::cell::OnceCell<Vec<Page>>,
    pub(super) growth: Vec<(usize, usize)>,
    pub(super) committed: Option<(verity_door::story::Stamp, u64)>,
    pub(super) identity: Arc<()>,
    pub(super) completed: std::cell::OnceCell<Vec<String>>,
    pub(super) installed: std::cell::Cell<bool>,
    pub(super) reserved: bool,
    pub(super) resize: Option<usize>,
    release: Option<Allocation>,
}

// Publication and history must use the same insertion points. Resolve all
// of them while the draft is private, including earlier pages in this edit.
fn growth_slots(doc: &Document, slots: &[Identity], start: usize) -> R<Vec<(usize, usize)>> {
    let mut growth = vec![];
    for (i, &id) in slots.iter().enumerate().skip(start) {
        let place = checked(doc.page_place(id))?;
        let prior = doc
            .row(place.docket)
            .and_then(|row| row.order().nth(place.position.checked_sub(1)?))
            .ok_or("Missing preceding host")?;
        let slot = slots[..i]
            .iter()
            .position(|&p| p == prior)
            .ok_or("Missing prior slot")?;
        growth.push((i, slot));
    }
    Ok(growth)
}

impl FlowHost<'_> {
    pub(super) fn stage(
        &self,
        (doc, slots): (Document, Vec<Identity>),
        count: usize,
        trial: &Reflow<'_, '_, Fonts>,
    ) -> R<Staged> {
        let release = if count < self.template.frames.len() {
            Some(self.measure_release(&doc, count, trial)?)
        } else {
            None
        };
        let growth = growth_slots(&doc, &slots, self.slots.len())?;
        Ok(Staged {
            committed: None,
            additions: Default::default(),
            identity: Arc::new(()),
            completed: std::cell::OnceCell::new(),
            installed: std::cell::Cell::new(false),
            reserved: false,
            resize: None,
            doc,
            slots,
            growth,
            release,
        })
    }

    // Only the removed suffix supplies candidates. The final chain may have
    // skipped empty frames or used several frames on a single page.
    fn measure_release(
        &self,
        doc: &Document,
        count: usize,
        trial: &Reflow<'_, '_, Fonts>,
    ) -> R<Allocation> {
        let LinkedRun {
            owner,
            docket,
            defaults,
        } = self.run;
        let before = checked(self.source.story_hosts(owner, docket))?;
        let after = checked(doc.story_hosts(owner, docket))?;
        if before.len() != self.template.frames.len() || before.get(..count) != Some(&after) {
            return Err("The linked frames changed during layout".into());
        }
        let mut released: Vec<_> = before[count..].iter().map(|&(_, p)| p).collect();
        released.dedup();
        let (fit, _) = self.measure(doc, trial)?;
        let demand = Demand {
            owner,
            docket,
            start: None,
            ends: &fit.ends,
        };
        let fragments = checked(measured_fragments(doc, demand, &fit.pages))?;
        let Some(Own::Docket(d)) = doc.row(docket).map(|r| &r.own) else {
            return Err("Missing docket".into());
        };
        Ok(Allocation {
            fragments,
            unplaced: usize::from(fit.remainder.is_some()),
            surplus: released.clone(),
            released,
            contraction: d.pagination.resolved(defaults).contraction,
            changes: vec![],
        })
    }

    fn same_pages(&self, book: &Book) -> bool {
        self.page_keys
            .iter()
            .eq(book.work.doc.pages.iter().map(|p| &p.id))
    }

    pub(super) fn check_release(&self, book: &Book, stage: &Staged, text: &Text) -> R<()> {
        let current = &book.work.doc.stories[book.active];
        if stage.release.is_none() && text.frames.len() >= current.frames.len() {
            return Ok(());
        }
        if stage.release.is_none()
            || book.work.live.bases.get(&current.id) != Some(&self.run.owner.value())
            || !self.same_pages(book)
            || !matches_story(&self.source, self.run.owner, current, &self.slots)
            || !matches_story(&stage.doc, self.run.owner, text, &stage.slots)
        {
            return Err("The story or its pages changed during layout".into());
        }
        let protected = book.work.protected_frames(current);
        // Sustain a late use at the release check without changing the book.
        #[cfg(test)]
        let protected =
            if crate::editing::interruption::at(crate::editing::interruption::Point::Release)
                .is_err()
            {
                current.frames.len()
            } else {
                protected
            };
        if text.frames.len() < protected {
            return Err("This frame is still in use".into());
        }
        Ok(())
    }
}

// Borrow the editor that made the measurement. Its source, final rows,
// frame allocation and selection cannot be replaced while the plan exists.
// The book can still change, so rehearsal checks it again.
pub(in crate::book) struct RemovalPlan<'b, 'a> {
    editor: &'b Editor<'a>,
    host: &'b FlowHost<'a>,
    decisions: PageReview,
    group: Option<RemovalGroup>,
}

impl<'b> RemovalPlan<'b, '_> {
    pub(in crate::book) fn rehearse<'a, 's>(&self, book: &'s Book<'a>) -> R<Combined<'s, 'a>>
    where
        'b: 's,
    {
        book.guard_publication()?;
        if self.group.is_none() {
            return Err("No complete page removal plan".into());
        }
        let current = book
            .plan_removals(self.editor)
            .ok_or("Missing page measurement")?;
        if current.decisions != self.decisions || current.group != self.group {
            return Err("The measured pages or their dependencies changed".into());
        }
        let original = (&self.host.source, self.host.run.owner);
        let release = self
            .host
            .staged
            .as_ref()
            .and_then(|s| s.release.as_ref())
            .ok_or("Missing frame measurement")?;
        let group = current.group.ok_or("Missing page proposal")?;
        let trial = Combined::capture(
            book,
            self.editor,
            original,
            Some((group, &release.fragments)),
        )?;
        trial.replay()?;
        Ok(trial)
    }
}

impl<'a> Book<'a> {
    pub(in crate::book) fn review_release(&self, editor: &Editor) -> PageReview {
        self.combined_review(editor).0
    }

    pub(in crate::book) fn combined_review<'b>(
        &'b self,
        editor: &'b Editor,
    ) -> (PageReview, Option<Combined<'b, 'a>>) {
        let Some(mut plan) = self.plan_removals(editor) else {
            return (vec![], None);
        };
        if plan.group.is_some()
            && let Ok(trial) = plan.rehearse(self)
        {
            return (plan.decisions, Some(trial));
        }
        // A failed group cannot leave a smaller group cleared for use.
        // Keep the reasons for retaining pages that were already protected.
        for (_, decision) in plan
            .decisions
            .iter_mut()
            .filter(|(_, d)| *d == Decision::Eligible)
        {
            *decision = Decision::Unresolved(Unknown::Host);
        }
        (plan.decisions, None)
    }

    pub(in crate::book) fn plan_removals<'b, 'e>(
        &self,
        editor: &'b Editor<'e>,
    ) -> Option<RemovalPlan<'b, 'e>> {
        let host = editor.flow.as_ref()?;
        let stage = host.staged.as_ref()?;
        let release = stage.release.as_ref()?;
        let decisions = self.inspect_release(editor, host, (stage, release));
        let group = RemovalGroup::proposed(self, host.run.owner, &decisions);
        Some(RemovalPlan {
            editor,
            host,
            decisions,
            group,
        })
    }

    fn inspect_release(
        &self,
        editor: &Editor,
        host: &FlowHost,
        (stage, release): (&Staged, &Allocation),
    ) -> PageReview {
        let key = &host.template.id;
        if stage.doc != self.work.live.document
            || stage.slots != self.work.live.slots
            || !host.same_pages(self)
            || self.work.doc.stories[self.active].id != *key
            || self.work.live.bases.get(key) != Some(&host.run.owner.value())
            || self.work.live.versions.get(key) != Some(&editor.revision)
        {
            return release
                .surplus
                .iter()
                .map(|&page| (page, Decision::Unresolved(Unknown::Allocation)))
                .collect();
        }
        let mut resources = None;
        // Studio resolves policy from this exact docket. The copy in the
        // allocation is descriptive and never grants permission to remove.
        release.review_surplus(&stage.doc, host.run, |measured, page| {
            let checks = resources.get_or_insert_with(|| self.release_resources(measured, editor));
            self.page_evidence(page, (self.active, editor), checks.as_ref())
        })
    }
}
