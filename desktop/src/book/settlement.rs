//! Bridge desktop events to the decision about a second, unfinished edit.
use super::*;
use crate::editing::gesture::{Settlement, settlement};

impl Book<'_> {
    pub(super) fn copy_held(&mut self, copy: impl FnOnce(&str) -> R<()>) -> R<()> {
        copy(&self.transform.uninserted)?;
        self.transform.uninserted.clear();
        Ok(())
    }
    pub(crate) fn hold_ime(&mut self, text: &str) {
        self.transform.uninserted.push_str(text);
    }
    pub(crate) fn preview_held(&self) -> bool {
        self.transform.settlement != Settlement::Free
    }
    pub(crate) fn has_preview(&self, e: &Editor) -> bool {
        e.active_frame().is_some()
            || e.tools.adjusting()
            || self.gesture.is_some()
            || self.transform.drag.is_some()
            || self.transform.field.is_some()
    }
    pub(super) fn hold_preview(&mut self, e: &Editor) {
        let preview = self.has_preview(e);
        let frame = e.active_frame().is_some();
        // A linked resize owns hosts based on the pre-retry document.
        self.transform.settlement = settlement(preview, frame && e.flow.is_some());
    }
    pub(crate) fn before_release(&mut self, e: &Editor) -> R<()> {
        if e.resize_changed() && self.recovery_active() {
            return Err(self.pending_error());
        }
        if self.has_input(e) {
            self.publish(e)?;
        }
        Ok(())
    }
}

impl App<'_> {
    // A held typing retry also needs its verified basis updated after Cancel.
    pub(crate) fn retry_frame(&mut self, retained: bool) -> R<()> {
        self.editor.check_frame_basis(self.book.as_ref())?;
        let verified = self
            .book
            .as_mut()
            .is_some_and(|b| b.before_cancel(&self.editor));
        if retained {
            self.editor.return_to_frame()?;
        } else {
            self.editor.finish_resize(false)?;
        }
        let Some(b) = &mut self.book else {
            return Ok(());
        };
        if verified {
            b.after_cancel(&self.editor);
        }
        b.hold_preview(&self.editor);
        Ok(())
    }

    fn finish_held(&mut self, apply: bool) -> R<()> {
        let verified = !apply && self.book.as_mut().unwrap().before_cancel(&self.editor);
        let result = self.resolve_preview(apply);
        let b = self.book.as_mut().unwrap();
        if verified && result.is_ok() {
            b.after_cancel(&self.editor);
        }
        b.hold_preview(&self.editor);
        self.redraw();
        result
    }
    fn resolve_preview(&mut self, apply: bool) -> R<()> {
        let b = self.book.as_mut().unwrap();
        if apply {
            b.guard_publication()?;
        }
        let key = K::Named(if apply { N::Enter } else { N::Escape });
        if b.gesture.is_some() {
            b.finish_art_drag(&mut self.editor, apply)?;
        } else if b.transform.drag.is_some() {
            self.drag_key(&key)?;
        } else if b.pending_rotation() {
            self.rotation_key(&key, None)?;
        } else if b.transform.field.is_some() && apply {
            self.finish_transform_field()?;
        } else if b.transform.field.is_some() {
            b.transform.field = None;
        } else {
            self.finish_layout(apply)?;
        }
        Ok(())
    }
    pub(crate) fn settlement_key(&mut self, key: &K) -> R<bool> {
        let Some(b) = &self.book else {
            return Ok(false);
        };
        if !b.preview_held() {
            return Ok(false);
        }
        if !b.transform.uninserted.is_empty()
            && self.mods == ModifiersState::CONTROL
            && matches!(key.as_ref(), K::Character("c" | "C"))
        {
            self.book
                .as_mut()
                .unwrap()
                .copy_held(crate::keyboard::copy_recovery_text)?;
            self.redraw();
            return Ok(true);
        }
        if !b.transform.uninserted.is_empty() {
            return Ok(true);
        }
        if self.mods.is_empty() && matches!(key, K::Named(N::Enter | N::Escape)) {
            self.finish_held(*key == K::Named(N::Enter))?;
            return Ok(true);
        }
        if b.recovery_active() {
            self.pending_key(key)?;
            return Ok(true);
        }
        // Keep the recovered layout frozen until explicit confirmation.
        Ok(true)
    }
    pub(crate) fn settlement_event(&mut self, event: &Event) -> R<bool> {
        let Some(b) = &self.book else {
            return Ok(false);
        };
        if !b.preview_held() {
            return Ok(false);
        }
        if !b.transform.uninserted.is_empty() {
            return Ok(true);
        }
        match event {
            Event::KeyboardInput { .. } => {}
            Event::MouseInput {
                button: MouseButton::Right,
                state,
                ..
            } if state.is_pressed() => self.finish_held(false)?,
            _ if b.pending_rotation() => {
                self.rotation_event(event)?;
                self.book.as_mut().unwrap().hold_preview(&self.editor);
            }
            Event::MouseInput {
                button: MouseButton::Left,
                state,
                ..
            } if b.recovery_active()
                && state.is_pressed() == b.transform.drag.as_ref().is_some_and(|d| d.modal)
                && b.transform.field.is_none() =>
            {
                self.finish_held(true)?;
            }

            _ => {}
        }
        Ok(true)
    }
}
