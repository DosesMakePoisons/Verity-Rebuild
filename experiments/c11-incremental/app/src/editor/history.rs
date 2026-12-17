//! One stack per story. A scaled headline changes both the native story and the frame plan.
use super::*;
pub(super) enum Step {
    Text(Selection),
    Scaled(Plan<'static>, Selection),
    Geometry(Plan<'static>, Selection),
}
impl Editor<'_> {
    pub(super) fn record(&mut self, step: Step) {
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
            let stamp = self.story.stamp();
            let changed = ok(if redo {
                self.story.redo(&stamp)
            } else {
                self.story.undo(&stamp)
            })?;
            if !changed {
                return Err("Unexpected history boundary".into());
            }
        }
        let prior = self.selection;
        let mut swap = |plan| std::mem::replace(&mut self.plan, plan);
        let (selection, inverse) = match from.pop().ok_or("History boundary")? {
            Step::Text(sel) => (sel, Step::Text(prior)),
            Step::Scaled(plan, sel) => (sel, Step::Scaled(swap(plan), prior)),
            Step::Geometry(plan, sel) => (sel, Step::Geometry(swap(plan), prior)),
        };
        to.push(inverse);
        self.pending = None;
        self.restore_selection(selection);
        Ok(())
    }
}
