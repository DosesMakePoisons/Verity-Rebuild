//! One stack per story. A scaled headline changes both the native story and the frame plan.
use super::*;
pub(super) enum Step {
    Text(Selection),
    Scaled(Plan<'static>, Selection, Vec<(usize, usize)>),
    Geometry(Plan<'static>, Selection, Vec<(usize, usize)>),
}
impl Step {
    fn growth(&self) -> &[(usize, usize)] {
        match self {
            Step::Text(_) => &[],
            Step::Geometry(_, _, g) | Step::Scaled(_, _, g) => g,
        }
    }
}
impl Editor<'_> {
    pub(crate) fn past_growth(&self) -> impl Iterator<Item = (usize, usize)> + '_ {
        self.undo.iter().flat_map(Step::growth).copied()
    }

    // A different story can still name this page in a saved frame or as
    // the insertion point for a page it grew. Check both history branches.
    pub(crate) fn history_uses_page(&self, page: Identity, slot: usize) -> bool {
        self.undo.iter().chain(&self.redo).any(|step| match step {
            Step::Text(_) => false,
            Step::Geometry(plan, _, growth) | Step::Scaled(plan, _, growth) => {
                plan.frames().iter().any(|f| f.page == page)
                    || growth
                        .iter()
                        .any(|&(added, prior)| slot == added || slot == prior)
            }
        })
    }

    pub(crate) fn page_step(&self, redo: bool) -> &[(usize, usize)] {
        let list = if redo { &self.redo } else { &self.undo };
        list.last().map_or(&[], Step::growth)
    }
    pub(crate) fn frame_step(&self, redo: bool) -> Option<&Plan<'static>> {
        let list = if redo { &self.redo } else { &self.undo };
        match list.last()? {
            Step::Text(_) => None,
            Step::Geometry(plan, ..) | Step::Scaled(plan, ..) => Some(plan),
        }
    }
    pub(super) fn record(&mut self, step: Step) {
        self.revision += 1;
        self.cached[1].set(0);
        self.undo.push(step);
        self.redo.clear();
    }
    pub fn history(&mut self, redo: bool) -> Result<(), String> {
        self.guard_sync()?;
        self.guard_cancel()?;
        self.flow = None;
        let (from, to) = if redo {
            (&mut self.redo, &mut self.undo)
        } else {
            (&mut self.undo, &mut self.redo)
        };
        let Some(step) = from.last() else {
            return Ok(());
        };
        // Leave both stacks intact if native history declines the transition.
        if !matches!(step, Step::Geometry(..)) {
            apply_history(&mut self.story, redo)?;
        }
        let prior = self.selection;
        let mut swap = |plan| std::mem::replace(&mut self.plan, plan);
        let (selection, inverse) = match from.pop().ok_or("History boundary")? {
            Step::Text(sel) => (sel, Step::Text(prior)),
            Step::Scaled(plan, sel, growth) => (sel, Step::Scaled(swap(plan), prior, growth)),
            Step::Geometry(plan, sel, growth) => (sel, Step::Geometry(swap(plan), prior, growth)),
        };
        self.revision += 1;
        let retained = &self.cached[usize::from(redo)];
        retained.set(retained.get().min(from.len()));
        to.push(inverse);
        self.pending = None;
        self.restore_selection(selection);
        Ok(())
    }
}
pub(crate) type Location = (usize, usize, u64);
pub(crate) type Saved = (crate::book::Text, [Location; 2], Vec<(usize, usize)>);
impl<'doc> Editor<'doc> {
    pub(crate) fn fragment_floor(&self) -> u64 {
        self.story.fragment_floor()
    }
    pub(crate) fn reserve_fragments(&mut self, floor: u64) {
        self.story.reserve_fragments(floor)
    }
    // Compare the actual branches, including the prefix already projected at Save.
    pub(crate) fn entire_history(
        &self,
        template: &crate::book::Text,
    ) -> Result<[Vec<Saved>; 2], String> {
        Ok([
            export_history(self, template, false, 0)?,
            export_history(self, template, true, 0)?,
        ])
    }

    pub(crate) fn export_steps(
        &self,
        template: &crate::book::Text,
        redo: bool,
    ) -> Result<Vec<Saved>, String> {
        export_history(self, template, redo, self.cached[usize::from(redo)].get())
    }

    // A save may have cached every step. A replay check still needs the
    // actual nearest step without changing either cache or stack.
    pub(crate) fn undo_step(&self, template: &crate::book::Text) -> Result<(usize, Saved), String> {
        let index = self
            .undo
            .len()
            .checked_sub(1)
            .ok_or("Missing linked Undo")?;
        let prior = export_history(self, template, false, index)?
            .pop()
            .ok_or("Missing story history")?;
        Ok((index, prior))
    }
    pub(crate) fn import_steps(
        &mut self,
        (cap, binding): (&'doc Capture, &Binding),
        past: Vec<Saved>,
        future: Vec<Saved>,
    ) -> Result<(), String> {
        let (undo, left) = restore_history((cap, binding), past, self.indent)?;
        let (redo, right) = restore_history((cap, binding), future, self.indent)?;
        ok(self.story.install_history(undo, redo))?;
        self.undo = left;
        self.redo = right;
        Ok(())
    }
}
fn apply_history(story: &mut Story, redo: bool) -> Result<(), String> {
    let stamp = story.stamp();
    let changed = ok(if redo {
        story.redo(&stamp)
    } else {
        story.undo(&stamp)
    })?;
    if !changed {
        return Err("Unexpected history boundary".into());
    }
    Ok(())
}
fn export_history(
    editor: &Editor,
    template: &crate::book::Text,
    redo: bool,
    skip: usize,
) -> Result<Vec<Saved>, String> {
    let mut versions = editor.story.history(redo);
    let mut view = ok(editor.story.read(&editor.story.stamp()))?;
    let mut plan = &editor.plan;
    let mut steps = Vec::new();
    let stack = if redo { &editor.redo } else { &editor.undo };
    for step in stack.iter().skip(skip).rev() {
        if !matches!(step, Step::Geometry(..)) {
            view = versions.next().ok_or("Missing text version")?;
        }
        let sel = match step {
            Step::Text(sel) => sel,
            Step::Scaled(previous, sel, _) | Step::Geometry(previous, sel, _) => {
                plan = previous;
                sel
            }
        };
        let mut t = crate::book::Text {
            id: template.id.clone(),
            frames: template.frames.clone(),
            paragraphs: vec![],
        };
        editor.snapshot_plan(plan, &mut t)?;
        Editor::snapshot_version(plan, view, &mut t);
        let position = |c: Caret| (c.source.0, c.source.1, c.frame.get());
        steps.push((
            t,
            [position(sel.0), position(sel.1)],
            step.growth().to_vec(),
        ));
    }
    steps.reverse();
    Ok(steps)
}
fn restore_history<'a>(
    (cap, binding): (&'a Capture, &Binding),
    items: Vec<Saved>,
    indent: IndentSteps,
) -> Result<(Vec<Story<'a>>, Vec<Step>), String> {
    let mut sessions = vec![];
    let mut steps = vec![];
    for (t, [a, b], growth) in items {
        let pages = t
            .frames
            .iter()
            .map(|f| {
                binding
                    .slots
                    .get(f.page)
                    .copied()
                    .ok_or("Missing history page")
            })
            .collect::<Result<Vec<_>, _>>()?;
        let prior = Binding {
            doc: binding.doc.clone(),
            docket: binding.docket,
            slots: binding.slots.clone(),
            pages,
        };
        let editor = Editor::restore_bound(cap, &t, &prior, indent)?;
        let sel = editor.locate([a, b])?;
        sessions.push(editor.story);
        steps.push(Step::Scaled(editor.plan, sel, growth));
    }
    Ok((sessions, steps))
}

impl Editor<'_> {
    pub(crate) fn snapshot_plan(
        &self,
        plan: &Plan<'_>,
        t: &mut crate::book::Text,
    ) -> Result<(), String> {
        t.frames.truncate(plan.frames().len());
        for f in plan.frames().iter().skip(t.frames.len()) {
            let page = self
                .slots
                .iter()
                .position(|&p| p == f.page)
                .ok_or("Unknown continuation page")?;
            t.frames.push(crate::book::Room {
                id: crate::book::generated_key(&t.id, f.page),
                page,
                rect: [0; 4],
                anchor: None,
            });
        }
        Ok(())
    }
}

impl Editor<'_> {
    pub(crate) fn locations(&self) -> [Location; 2] {
        [self.selection.0, self.selection.1].map(|c| (c.source.0, c.source.1, c.frame.get()))
    }
    pub(crate) fn resume(&mut self, positions: [Location; 2]) -> Result<(), String> {
        let selection = self.locate(positions)?;
        self.page = selection.1.page;
        self.restore_selection(selection);
        Ok(())
    }
    fn locate(&self, [a, b]: [Location; 2]) -> Result<Selection, String> {
        let ui = self.current()?;
        let find = |(i, n, f): Location| -> Result<Caret, String> {
            ok(ui.layout().carets(P(i, n)))?
                .into_iter()
                .find(|c| c.frame.get() == f)
                .ok_or("Missing history caret".into())
        };
        Ok((find(a)?, find(b)?))
    }
}
