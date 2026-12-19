//! Private linked-story trials for automatic desktop dockets.
mod measured;
use super::*;
use crate::editor::{Binding, Projection};
use crate::font::Fonts;
use measured::Staged;
use std::sync::Arc;
use verity_document::{DocketPagination, Overflow};
use verity_door::story::{Position, Reflow, placement::Caret};
use verity_door::story::{measure::Direction as Reading, placement::Plan};
use verity_studio::pagination::{Error, Fit, Input, Limits, LinkedRun, linked_flow};

pub(crate) fn generated_key(story: &str, page: Identity) -> String {
    format!("flow-{story}-{}", page.value())
}

pub(crate) struct FlowHost<'a> {
    cap: &'a Capture,
    source: Document,
    capacity: Document,
    run: LinkedRun,
    slots: Vec<Identity>,
    pub(crate) template: Text,
    protected: usize,
    // The displayed sheet can be independent of either selection endpoint.
    pub(super) viewed: Option<(Identity, bool)>,
    page_keys: Vec<String>,
    staged: Option<Staged>,
}

fn checked<T, E: std::fmt::Debug>(r: Result<T, E>) -> R<T> {
    r.map_err(|e| format!("{e:?}"))
}

impl<'a> FlowHost<'a> {
    pub(crate) fn new(
        cap: &'a Capture,
        (source, slots): (Document, Vec<Identity>),
        template: Text,
        owner: Identity,
    ) -> R<Option<Self>> {
        if template.frames.len() < 2 {
            return Ok(None);
        }
        let first = *slots
            .get(template.frames[0].page)
            .ok_or("Missing first host")?;
        let docket = checked(source.page_place(first))?.docket;
        let Some(Own::Docket(facts)) = source.row(docket).map(|r| &r.own) else {
            return Err("Missing docket".into());
        };
        let defaults = facts.pagination;
        if defaults.overflow != Overflow::Automatic {
            return Ok(None);
        }
        let run = LinkedRun {
            owner,
            docket,
            defaults: DocketPagination::legacy(defaults.facing, 1),
        };
        Ok(Some(Self {
            cap,
            capacity: source.clone(),
            source,
            slots,
            template,
            protected: 0,
            viewed: None,
            run,
            page_keys: vec![],
            staged: None,
        }))
    }

    fn draft(&self, base_doc: &Document, text: &Text) -> R<Document> {
        let mut edits = vec![];
        let base = self.run.owner.value();
        let rows = story_rows(text, base, &self.slots)?;
        diff_rows(base_doc, base, rows, &mut edits)?;
        checked(base_doc.replay(&edits, Direction::Forward))
    }

    fn measure(&self, draft: &Document, trial: &Reflow<'_, '_, Fonts>) -> R<(Fit, usize)> {
        // Host text is never used. The proposal owns the entire story, including
        // origins, overrides and unchanged paragraphs shared with the last pass.
        let story = checked(
            self.cap
                .linked_story(Arc::new(draft.clone()), self.run.owner, ""),
        )?;
        let hosts = checked(story.hosts(&story.stamp()))?;
        let plan = frame_plan(draft, hosts.frames)?;
        let trial = checked(trial.measure(&story, &plan))?;
        let used = trial
            .frames
            .iter()
            .rposition(|r| !r.is_empty())
            .ok_or("No placed lines")?
            + 1;
        Ok((
            Fit {
                pages: trial.pages,
                ends: trial.ends,
                remainder: trial.placed.remainder(),
            },
            used,
        ))
    }

    fn layout(&self, text: &mut Text, trial: &Reflow<'_, '_, Fonts>) -> R<Staged> {
        let base = self.run.owner.value();
        let draft = self.draft(&self.capacity, text)?;
        let input = Input {
            source: &draft,
            candidate: &draft,
            page_count_changed: &Default::default(),
            limits: Limits {
                pages: 128,
                passes: 4,
            },
        };
        let rect = text.frames.last().ok_or("No continuation geometry")?.rect;
        let mut used = 0;
        let mut pages = draft.clone();
        let pass = checked(linked_flow(
            &input,
            self.run,
            |doc| {
                let (fit, count) = self.measure(doc, trial).map_err(Error::Measurement)?;
                used = count;
                pages = doc.clone();
                Ok(fit)
            },
            |_, page| {
                Ok(model::Frame {
                    page,
                    key: generated_key(&text.id, page),
                    rect,
                    anchor: None,
                })
            },
        ))?;
        // Native slots use a per-story frame namespace. Project the reviewed
        // attachments through story_rows, keeping the allocator's page IDs.
        let mut slots = self.slots.clone();
        attach(text, &mut slots, pass.changes);
        let has_tail = used < text.frames.len();
        // Growth reserves the next story namespace. Releasing frames
        // spends no page IDs, so replay on the exact original counter.
        if has_tail && slots == self.slots && self.source != self.capacity {
            pages = self.draft(&self.source, text)?;
        }
        let projected = if has_tail {
            release::detach(
                &pages,
                (&self.source, self.run.owner, &slots),
                text,
                used.max(self.protected),
            )?
        } else {
            let mut check = vec![];
            diff_rows(&pages, base, story_rows(text, base, &slots)?, &mut check)?;
            checked(pages.replay(&check, Direction::Forward))?
        };
        self.stage((projected, slots), text.frames.len(), trial)
    }

    pub(crate) fn preview(
        &mut self,
        mut text: Text,
        trial: &Reflow<'_, '_, Fonts>,
        selection: ((Position, Position), (Caret, Caret)),
    ) -> R<Projection<'a>> {
        let staged = self.layout(&mut text, trial)?;
        let mut binding = Binding::new(
            staged.doc.clone(),
            text.frames.iter().map(|f| staged.slots[f.page]).collect(),
        )?;
        binding.slots.clone_from(&staged.slots);
        let result = binding.project((self.cap, &text), trial, selection)?;
        self.staged = Some(staged);
        Ok(result)
    }
}

impl<'a> Book<'a> {
    pub(crate) fn prepare_flow(&self, e: &mut Editor<'a>) -> R<()> {
        e.flow = None;
        let t = &self.doc.stories[self.active];
        if t.frames.len() < 2 || self.role(t).is_some() {
            return Ok(());
        }
        let Some(&base) = self.live.bases.get(&t.id) else {
            return Ok(());
        };
        let first = self.live.slots[t.frames[0].page];
        let Ok(place) = self.live.document.page_place(first) else {
            return Ok(());
        };
        let docket = self.live.document.row(place.docket).map(|r| &r.own);
        if !matches!(docket, Some(Own::Docket(d)) if d.pagination.overflow == Overflow::Automatic) {
            return Ok(());
        }
        e.flow = FlowHost::new(
            self.cap,
            (self.live.document.clone(), self.live.slots.clone()),
            t.clone(),
            local(base, 0)?,
        )?;
        if let Some(host) = &mut e.flow {
            host.capacity = self.live.growth_base()?;
            host.page_keys = self.doc.pages.iter().map(|p| p.id.clone()).collect();
            host.protected = self.protected_frames(t);
            let slot = self.visible_page();
            let page = self.live.slots.get(slot).ok_or("Missing displayed page")?;
            host.viewed = Some((*page, self.browse.is_some()));
        }
        Ok(())
    }

    pub(in crate::book) fn publish_flow(&mut self, e: &Editor) -> R<bool> {
        let Some(host) = &e.flow else {
            return Ok(false);
        };
        let Some(stage) = &host.staged else {
            return Ok(false);
        };
        let t = &self.doc.stories[self.active];
        if e.active_frame().is_some()
            || self.live.versions.get(&t.id) == Some(&e.revision)
            || t.id != host.template.id
        {
            return Ok(false);
        }
        if self.live.slots != host.slots || self.live.document != host.source {
            return Err("Linked story changed during preview".into());
        }
        let (doc, slots) = (&stage.doc, &stage.slots);
        let mut text = t.clone();
        e.snapshot(&mut text)?;
        host.check_release(self, stage, &text)?;
        let mut sequence = self.sequence();
        let mut additions = vec![];
        for &(i, slot) in &stage.growth {
            let at = sequence
                .pages
                .iter()
                .position(|&p| p == slot)
                .ok_or("Hidden continuation host")?;
            sequence.pages.insert(at + 1, i);
            additions.push(continuation(self.doc.pages[t.frames[0].page].paper));
        }
        if !additions.is_empty() {
            self.pagination = None;
            self.order.clone_from(&sequence.pages);
            self.doc.pages[0].sequence = Some(sequence);
            self.art.observed[0] = self.doc.pages[0].clone();
            self.art.observed.extend(additions.iter().cloned());
            self.doc.pages.extend(additions);
            self.previews
                .borrow_mut()
                .resize_with(self.doc.pages.len(), || None);
        }
        self.live
            .invalidated
            .extend(t.frames.iter().chain(&text.frames).map(|f| f.page));
        self.live.document = doc.clone();
        self.live.slots.clone_from(slots);
        self.live.next = self.live.next.max(doc.snapshot().counter / STRIDE + 1);
        self.live.versions.insert(t.id.clone(), e.revision);
        self.doc.stories[self.active] = text;
        Ok(true)
    }
}

impl<'a> FlowHost<'a> {
    pub(crate) fn discard(&mut self) {
        self.staged = None;
    }

    // A resize can temporarily admit new pages. Restore the original docket
    // and its slot order together, keeping the editing session and its history.
    pub(crate) fn cancel_resize(
        &mut self,
        story: &mut verity_door::story::Story<'a>,
        slots: &mut Vec<Identity>,
    ) -> R<()> {
        if self.staged.take().is_some() {
            let original = checked(self.cap.publication_story(
                Arc::new(self.source.clone()),
                self.run.docket,
                "",
            ))?;
            checked(story.adopt_hosts(&original))?;
            slots.clone_from(&self.slots);
        }
        Ok(())
    }

    pub(crate) fn growth(&self) -> Vec<(usize, usize)> {
        self.staged
            .as_ref()
            .map(|s| s.growth.clone())
            .unwrap_or_default()
    }
}

fn continuation(paper: u32) -> Page {
    Page {
        shared: Default::default(),
        id: uid(),
        name: CONTINUATION_NAME.into(),
        paper,
        sequence: None,
        auto: None,
        levels: Default::default(),
        angles: Default::default(),
        fields: Default::default(),
        objects: vec![],
    }
}

fn frame_plan(draft: &Document, hosts: &[(Identity, Identity)]) -> R<Plan<'static>> {
    let mut frames = vec![];
    for &(id, page) in hosts {
        let Some(Own::Frame(f)) = draft.row(id).map(|r| &r.own) else {
            return Err("Missing frame".into());
        };
        frames.push(crate::paper::text_frame(id.value(), page, f.rect)?);
    }
    let plan = checked(Plan::new(frames, Reading::LeftToRight))?;
    Ok(plan)
}

fn attach(text: &mut Text, slots: &mut Vec<Identity>, changes: Vec<Change>) {
    for change in changes {
        let Change::AttachFrame(_, _, frame) = change else {
            continue;
        };
        let page = slots
            .iter()
            .position(|&p| p == frame.page)
            .unwrap_or_else(|| {
                slots.push(frame.page);
                slots.len() - 1
            });
        text.frames.push(Room {
            id: frame.key,
            page,
            rect: frame.rect,
            anchor: None,
        });
    }
}
