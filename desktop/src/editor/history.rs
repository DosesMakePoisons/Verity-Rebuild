//! One stack per story. A scaled headline changes both the native story and the frame plan.
use super::*;
pub(super) enum Step {
    Text(Selection),
    Scaled(Plan<'static>, Selection),
    Geometry(Plan<'static>, Selection),
}
impl Editor<'_> {
    pub(super) fn record(&mut self, step: Step) {
        self.revision += 1;
        self.cached[1].set(0);
        self.undo.push(step);
        self.redo.clear();
    }
    pub fn history(&mut self, redo: bool) -> Result<(), String> {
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
            Step::Scaled(plan, sel) => (sel, Step::Scaled(swap(plan), prior)),
            Step::Geometry(plan, sel) => (sel, Step::Geometry(swap(plan), prior)),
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
pub(crate) type Saved = (crate::book::Text, [Location; 2]);
impl<'doc> Editor<'doc> {
    pub(crate) fn fragment_floor(&self) -> u64 {
        self.story.fragment_floor()
    }
    pub(crate) fn reserve_fragments(&mut self, floor: u64) {
        self.story.reserve_fragments(floor)
    }
    pub(crate) fn export_steps(
        &self,
        template: &crate::book::Text,
        redo: bool,
    ) -> Result<Vec<Saved>, String> {
        export_history(self, template, redo)
    }
    pub(crate) fn import_steps(
        &mut self,
        cap: &'doc Capture,
        past: Vec<Saved>,
        future: Vec<Saved>,
    ) -> Result<(), String> {
        let (undo, left) = restore_history(cap, past)?;
        let (redo, right) = restore_history(cap, future)?;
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
) -> Result<Vec<Saved>, String> {
    let mut versions = editor.story.history(redo);
    let mut view = ok(editor.story.read(&editor.story.stamp()))?;
    let mut plan = &editor.plan;
    let mut steps = Vec::new();
    let stack = if redo { &editor.redo } else { &editor.undo };
    for step in stack
        .iter()
        .skip(editor.cached[usize::from(redo)].get())
        .rev()
    {
        if !matches!(step, Step::Geometry(..)) {
            view = versions.next().ok_or("Missing text version")?;
        }
        let sel = match step {
            Step::Text(sel) => sel,
            Step::Scaled(previous, sel) | Step::Geometry(previous, sel) => {
                plan = previous;
                sel
            }
        };
        let mut t = crate::book::Text {
            id: template.id.clone(),
            frames: template.frames.clone(),
            paragraphs: vec![],
        };
        Editor::snapshot_version(plan, view, &mut t)?;
        let position = |c: Caret| (c.source.0, c.source.1, c.frame.get());
        steps.push((t, [position(sel.0), position(sel.1)]));
    }
    steps.reverse();
    Ok(steps)
}
fn restore_history<'a>(
    cap: &'a Capture,
    items: Vec<Saved>,
) -> Result<(Vec<Story<'a>>, Vec<Step>), String> {
    let mut sessions = vec![];
    let mut steps = vec![];
    for (t, [a, b]) in items {
        let editor = Editor::restore(cap, &t)?;
        let ui = editor.current()?;
        let find = |(i, n, f): Location| -> Result<Caret, String> {
            ok(ui.layout().carets(P(i, n)))?
                .into_iter()
                .find(|c| c.frame.get() == f)
                .ok_or("Missing history caret".into())
        };
        let sel = (find(a)?, find(b)?);
        drop(ui);
        sessions.push(editor.story);
        steps.push(Step::Scaled(editor.plan, sel));
    }
    Ok((sessions, steps))
}
