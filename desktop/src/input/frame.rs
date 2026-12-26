//! While a frame is being restored, only window state and recovery keys can change.
use super::*;
mod sync;

impl App<'_> {
    pub(crate) fn frame_notice(&mut self) {
        let message = self.editor.frame_warning();
        self.bar.message = message.into();
        self.refresh(message);
    }

    pub(crate) fn frame_key(&mut self, key: &K) -> Result<(), String> {
        if !self.editor.cancel_pending() {
            return Ok(());
        }
        let result = match key {
            K::Named(N::Escape | N::F5) => self.retry_frame(false),
            K::Named(N::F6) => self.retry_frame(true),
            K::Named(N::F7) if self.mods.is_empty() => return self.rescue_layout(),
            _ => return Ok(()),
        };
        if result.is_err() {
            self.frame_notice();
            return result;
        }
        self.bar.message.clear();
        self.cursor();
        self.display_frame();
        self.refresh("Original frame restored");
        Ok(())
    }

    pub(super) fn frame_event(&mut self, event: &Event) -> Result<(), String> {
        if let Event::KeyboardInput {
            event: key,
            is_synthetic: false,
            ..
        } = event
            && key.state.is_pressed()
            && !key.repeat
        {
            return self.frame_key(&key.logical_key);
        }
        self.frame_window(event);
        self.frame_notice();
        Ok(())
    }

    pub(crate) fn cancel_window_drag(&mut self, event: &Event) -> Result<bool, String> {
        if let Err(err) = self
            .editor
            .check_frame_basis(self.book.as_ref())
            .and_then(|()| self.editor.finish_resize(false))
        {
            self.frame_window(event);
            self.frame_notice();
            return Err(err);
        }
        self.editor.finish_gap(false)?;
        self.display_frame();
        self.bar.message.clear();
        Ok(false)
    }

    pub(crate) fn frame_window(&mut self, event: &Event) {
        let head = bar::header_height(self.book.is_some());
        match event {
            Event::Resized(size) => {
                let head = head + bar::footer(self.book.is_some());
                self.minimized = size.width == 0 || size.height <= head;
                self.canvas_resize((size.width, size.height.saturating_sub(head)));
                self.drag = false;
                self.pointer = None;
                self.feedback.click = None;
            }
            Event::Focused(true) => {
                self.feedback.active = true;
            }
            Event::Focused(false) => {
                self.bar.menu = None;
                self.bar.hover = None;
                self.bar.field = None;
                self.feedback = Feedback::default();
                self.mods = ModifiersState::empty();
                self.drag = false;
                self.pointer = None;
            }
            Event::ModifiersChanged(m) => {
                self.mods = m.state();
            }
            Event::CursorLeft { .. } => {
                self.bar.hover = None;
                self.pointer = None;
                self.feedback.click = None;
                self.drag = false;
                self.redraw();
            }

            _ => {}
        }
    }
}
