//! A drag retains its accepted publication independently of live installation.
//! Materialise branches only on an explicit recovery request.
use super::*;
use crate::book::resize_recovery::Layout;
use crate::editor::history::Location;

pub(super) struct Checkpoint {
    parts: Parts,
    pages: Vec<Page>,
    selection: [Location; 2],
    proposed: Option<[Location; 2]>,
}

impl Book<'_> {
    // Project into a copy. Saving must still see the same uncached prefix on
    // every editor, even if an unrelated story fails to encode.
    fn private_parts(&self, e: &Editor) -> R<Parts> {
        let cursors = self
            .editors
            .iter()
            .flatten()
            .flat_map(|ed| &ed.cached)
            .chain(&e.cached)
            .map(|c| (c, c.get()))
            .collect::<Vec<_>>();
        let result = self
            .work
            .live
            .clone()
            .parts(self.cap, &self.work.doc, (&self.editors, e));
        for (c, n) in cursors {
            c.set(n);
        }
        self.work.finish_parts(result?)
    }

    pub(crate) fn keep_layout(&self, e: &mut Editor) -> R<()> {
        if e.active_frame().is_none() || e.flow.as_ref().is_none_or(|h| h.checkpoint.is_some()) {
            return Ok(());
        }
        let checkpoint = Checkpoint {
            parts: {
                let mut p = self.private_parts(e)?;
                selection(&mut p, &self.work.doc.stories[self.active], e.locations())?;
                p
            },
            pages: self.work.doc.pages.clone(),
            selection: e.locations(),
            proposed: None,
        };
        e.flow.as_mut().unwrap().checkpoint = Some(checkpoint);
        Ok(())
    }

    pub(in crate::book) fn layouts(&mut self, e: &Editor) -> R<Vec<Layout>> {
        let competing = self.resize_competition(e);
        let host = e.flow.as_ref().ok_or("No linked story")?;
        let stage = host.staged.as_ref().ok_or("Missing proposed layout")?;
        let prior = host.checkpoint.as_ref().ok_or("Missing original layout")?;
        let mut result = vec![layout("Before", &host.source, prior.parts.clone())?];
        let mut proposed = prior.parts.clone();
        let (sequence, added) = stage.continuations(&prior.pages, &host.template)?;
        if !added.is_empty() {
            let mut cover = prior.pages[0].clone();
            cover.sequence = Some(sequence);
            proposed.insert("page/0".into(), ok(serde_json::to_vec(&cover))?);
        }
        for (i, p) in added.iter().enumerate() {
            proposed.insert(
                format!("page/{}", prior.pages.len() + i),
                ok(serde_json::to_vec(p))?,
            );
        }
        let mut live = self.work.live.clone();
        live.document = stage.doc.clone();
        live.slots.clone_from(&stage.slots);
        proposed.remove(ownership::SLOTS);
        live.store_slots(&mut proposed)?;
        let base = host.run.owner.value();
        let key = format!("step/{base}/0");
        let mut steps: Vec<Entry> = read_stack(&mut proposed, &key)?;
        steps.push(stacks::encode_entry(
            self.cap,
            (host.template.clone(), prior.selection, stage.growth.clone()),
        )?);
        store_stack(&mut proposed, &key, &steps)?;
        read_stack::<Entry>(&mut proposed, &format!("step/{base}/1"))?;
        selection(
            &mut proposed,
            &host.template,
            prior.proposed.unwrap_or_else(|| e.locations()),
        )?;
        result.push(layout("Resized", &stage.doc, proposed)?);
        if competing {
            result.push(self.competing_layout(e, host, prior)?);
        }
        Ok(result)
    }

    fn competing_layout(&self, e: &Editor, host: &FlowHost, prior: &Checkpoint) -> R<Layout> {
        let mut doc = self.work.live.document.clone();
        let current = &self.work.doc.stories[self.active];
        let stage = host.staged.as_ref().ok_or("Missing layout")?;
        let mut parts = self.private_parts(e)?;
        let base = host.run.owner.value();
        let (original, slots) = if stage.installed.get() {
            selection(&mut parts, current, e.locations())?;
            (&stage.doc, &stage.slots)
        } else {
            accepted_history(&mut parts, prior, base)?;
            selection(&mut parts, current, prior.selection)?;
            (&host.source, &host.slots)
        };
        let row = original.row(host.run.owner).ok_or("Missing story")?;
        let Own::Story(story) = &row.own else {
            return Err("Missing story".into());
        };
        let expected = project_story(original, story.clone(), slots)?;
        let differs = current != &expected
            && !evidence::matches_story(&doc, host.run.owner, current, &self.work.live.slots);
        if differs && doc != *original {
            return Err("Two different story changes need checking".into());
        }
        if differs {
            let mut edits = vec![];
            diff_rows(&doc, base, story_rows(current, base, slots)?, &mut edits)?;
            doc = checked(doc.replay(&edits, Direction::Forward))?;
        }
        if self.work.live.slots != *slots {
            remap_history(self.cap, &mut parts, &self.work.live, slots)?;
        }
        layout("Current", &doc, parts)
    }
}

// Preview hosts must never determine the competing editor's history.
fn accepted_history(parts: &mut Parts, prior: &Checkpoint, base: u64) -> R<()> {
    let mut original = prior.parts.clone();
    for side in 0..2 {
        let key = format!("step/{base}/{side}");
        read_stack::<Entry>(parts, &key)?;
        let history = read_stack::<Entry>(&mut original, &key)?;
        store_stack(parts, &key, &history)?;
    }
    Ok(())
}

fn selection(parts: &mut Parts, text: &Text, loc: [Location; 2]) -> R<()> {
    parts.insert(
        "linked-selection".into(),
        ok(serde_json::to_vec(&(&text.id, loc)))?,
    );
    Ok(())
}

fn layout(name: &'static str, doc: &Document, parts: Parts) -> R<Layout> {
    Ok(Layout {
        name,
        bytes: ok(magazine::base(doc, &parts))?,
    })
}

// History frame addresses are artwork slots. Follow the page identity when
// the competing publication uses a different mapping.
fn remap_history(cap: &Capture, parts: &mut Parts, live: &Live, old: &[Identity]) -> R<()> {
    let slot = |n: usize| {
        live.slots
            .iter()
            .position(|p| Some(p) == old.get(n))
            .ok_or("Missing competing page")
    };
    for (base, side) in live.bases.values().flat_map(|base| [(base, 0), (base, 1)]) {
        let key = format!("step/{base}/{side}");
        let mut entries = read_stack::<Entry>(parts, &key)?;
        for Entry(data, _, growth) in &mut entries {
            remap_entry(cap, data, growth, &slot)?;
        }
        store_stack(parts, &key, &entries)?;
    }
    Ok(())
}

fn remap_entry(
    cap: &Capture,
    data: &mut String,
    growth: &mut [(usize, usize)],
    slot: &impl Fn(usize) -> Result<usize, &'static str>,
) -> R<()> {
    let (mut issue, _, _) = decode(&ok(STANDARD.decode(&*data))?)?;
    let [story] = issue.stories.as_mut_slice() else {
        return Err("Invalid history story".into());
    };
    for room in &mut story.frames {
        room.page = slot(room.page)?;
    }
    for (added, after) in growth {
        *added = slot(*added)?;
        *after = slot(*after)?;
    }
    *data = STANDARD.encode(encode(cap, &issue, vec![])?);
    Ok(())
}

impl FlowHost<'_> {
    pub(crate) fn keep_selection(&mut self, loc: [Location; 2]) {
        if let Some(checkpoint) = &mut self.checkpoint {
            checkpoint.proposed = Some(loc);
        }
    }
}
