//! General Undo and Redo use the current mode and selection to choose
//! between artwork and story history. Explicit artwork commands call
//! `Book::object_history` directly. The offer after a missed Add goes to
//! `Book::undo_missed_add` with its own proof.
use super::R;
use crate::App;

impl<'a> App<'a> {
    pub fn history(&mut self, redo: bool) -> R<()> {
        let Some(b) = &mut self.book else {
            return self.editor.history(redo);
        };
        b.check_edit_boundary(&self.editor)?;
        let previous = (b.page, b.viewing.browse);
        if b.transform.enabled || b.single_art().is_some() {
            b.object_history(&mut self.editor, redo)?;
        } else {
            b.story_history(&mut self.editor, redo)?;
        }
        // Keep a new destination chosen by replay, including browse-only pages.
        if previous == (b.page, b.viewing.browse) {
            self.reveal_editor();
        }
        Ok(())
    }
}
