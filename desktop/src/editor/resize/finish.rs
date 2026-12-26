//! End a resize gesture: commit it as one undo step, or restore the original frame.
use super::{Editor, Gesture, Step};

impl Editor<'_> {
    pub fn finish_resize(&mut self, commit: bool) -> Result<(), String> {
        self.guard_sync()?;
        if commit {
            self.guard_cancel()?;
        }
        if !commit || !self.resize_changed() {
            return self.restore_frame(false);
        }
        let Some(g) = self.end_frame() else {
            return Ok(());
        };
        if let Some(proxy) = self.proxy.take() {
            self.plan = proxy.plan;
            let before = self.undo.len();
            let result = self.title_size(None);
            finish_scale(self, g, before, result.is_ok());
        } else {
            self.record_frame(g);
        }
        Ok(())
    }

    fn record_frame(&mut self, g: Gesture<'_>) {
        let growth = self.flow.as_ref().map(|f| f.growth()).unwrap_or_default();
        self.record(Step::Geometry(g.original, g.selection, growth));
        let positions = self.locations();
        if let Some(flow) = &mut self.flow {
            flow.keep_selection(positions);
            flow.record_resize(
                self.story.stamp(),
                self.revision,
                g.selection.1.frame.get() as usize - 1,
            );
        }
    }
}
fn record_scale(editor: &mut Editor<'_>, g: Gesture<'_>, before: usize) {
    if editor.undo.len() > before {
        editor.undo.pop();
        editor
            .undo
            .push(Step::Scaled(g.original, g.selection, vec![]));
    } else {
        editor.record(Step::Geometry(g.original, g.selection, vec![]));
    }
}
fn finish_scale(editor: &mut Editor<'_>, g: Gesture<'_>, before: usize, success: bool) {
    if success {
        record_scale(editor, g, before);
    } else {
        editor.plan = g.original;
        editor.restore_selection(g.selection);
    }
}
