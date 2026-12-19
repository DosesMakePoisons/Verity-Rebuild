//! Pointer, wheel and gesture handling.
use super::*;

impl App<'_> {
    pub(super) fn redraw(&self) {
        if let Some((_, w)) = &self.display {
            w.request_redraw();
        }
    }
    pub(super) fn clear_hover(&mut self) {
        if self.bar.menu.is_none()
            && self
                .pointer
                .is_some_and(|(_, y)| (0..i64::from(self.view.size.1)).contains(&y))
        {
            self.bar.hover = None;
        }
    }
    pub(super) fn redraw_event(&mut self, el: &ActiveEventLoop) {
        if let Err(e) = self.paint(el) {
            self.error = Some(e);
            el.exit();
        }
    }
    pub(super) fn input_event(&mut self, other: Event) {
        let Err(e) = self.input(other) else { return };
        self.bar.message = if e.contains("Overset") {
            "Not enough room. Reduce the size or spacing, or shorten the text.".into()
        } else {
            format!("Change declined: {e}")
        };
        self.refresh("Change declined")
    }
    pub(super) fn wheel(&mut self, delta: MouseScrollDelta) {
        if self.bar.proof.is_some() {
            return;
        }
        self.feedback.click = None;
        let (dx, dy) = match delta {
            MouseScrollDelta::LineDelta(x, y) => (f64::from(x) * 36., f64::from(y) * 36.),
            MouseScrollDelta::PixelDelta(p) => (p.x, p.y),
        };
        if self.mods.control_key() {
            self.zoom_scroll(dy)
        } else {
            let [x, y, _] = &mut self.feedback.scroll;
            *x += dx;
            *x += f64::from(self.mods.shift_key()) * dy;
            *y += f64::from(!self.mods.shift_key()) * dy;
            let movement = (*x as i64, *y as i64);
            *x = x.fract();
            *y = y.fract();
            self.canvas_pan(movement);
        }
    }
    pub(super) fn zoom_scroll(&mut self, dy: f64) {
        let Some(p) = self.pointer.filter(|&p| self.on_sheet(p)) else {
            return;
        };
        let mut z = (self.feedback.scroll[2] + dy).clamp(-360., 360.);
        while z.abs() >= 36. {
            self.canvas_zoom(p, z > 0.);
            z -= 36. * z.signum();
        }
        self.feedback.scroll[2] = z;
    }
    pub(super) fn pointer_moved(&mut self, raw: (i64, i64), head: u32) -> Result<bool, String> {
        let at = (raw.0, raw.1 - i64::from(head));
        let hover = (at.1 < 0
            || self.bar.menu.is_some()
            || (self.book.is_some() && at.1 >= i64::from(self.view.size.1)))
        .then_some(raw);
        if self.bar.hover != hover {
            self.bar.hover = hover;
            self.redraw();
        }
        if self
            .pointer
            .and_then(|p| self.editor.hover_frame(self.view, p, !self.bar.hide_frames))
            != self
                .editor
                .hover_frame(self.view, at, !self.bar.hide_frames)
            && let Some((_, w)) = &self.display
        {
            w.request_redraw();
        }
        self.pointer = Some(at);
        self.cursor();
        if self.feedback.held.is_some_and(|q| near(at, q)) {
            return Ok(false);
        }
        self.feedback.held = None;
        if self.drag {
            self.feedback.click = None;
        }
        if !self.drag || self.bar.menu.is_some() {
            return Ok(false);
        }
        if let Some(pixel) = self.view.pixel(at) {
            let pixel = self
                .book
                .as_ref()
                .and_then(|b| b.local_pixel(pixel))
                .unwrap_or(pixel);
            self.editor.point(self.editor.drag_target(pixel), true)?;
        }
        Ok(true)
    }
    pub(super) fn press_pointer(&mut self, pressed: bool) -> Result<bool, String> {
        self.drag = false;
        self.feedback.held = None;
        if !pressed {
            self.cursor();
            return Ok(false);
        }
        self.bar.message.clear();
        self.bar.report.clear();
        if self.bar.proof.is_some() {
            return self.proof_click();
        }
        self.finish_transform_field()?;
        if self.bar.field.is_some() && self.bar.menu.is_none() {
            self.finish_field()?;
        }
        if self.bar.hover.is_none() && self.bar.menu.is_none() && self.studio_click()? {
            return Ok(false);
        }
        if let Some(raw) = self.bar.hover {
            return self.press_bar(raw);
        }
        if self.mods.control_key() && self.edit_link()? {
            return Ok(true);
        }
        if self.transforming() {
            self.selection_click(self.pointer.ok_or("Missing pointer")?);
            return Ok(true);
        }
        if let Some(pos) = self.pointer {
            self.activate_sheet(pos)?;
        }
        if self.editor.tools.spacing()
            && let Some(pos) = self.pointer
            && self
                .editor
                .start_tool(self.view, self.guide_pointer(pos), false)?
        {
            self.refresh("Drag to adjust   |   Esc cancels");
            return Ok(false);
        }
        if self.empty_drag() {
            return Ok(false);
        }
        let Some(p) = self.pointer.and_then(|p| self.view.pixel(p)) else {
            return Ok(true);
        };
        let pos = self.pointer.ok_or("missing pointer")?;
        if let Some(b) = &mut self.book
            && b.on_page(&mut self.editor, self.view, (pos, p))?
        {
            self.refresh("Picture or shape selected");
            return Ok(false);
        }
        if self.book.as_ref().is_some_and(book::Book::content_copy) {
            self.inspect_copy()?;
            return Ok(false);
        }
        if let Some(b) = &self.book {
            b.peers(&mut self.editor);
        }
        let count = self.feedback.count(Instant::now(), pos);
        if let Some(q) = self.book.as_ref().and_then(|b| b.local_pixel(p)) {
            self.drag = self.editor.click(q, self.mods.shift_key(), count)?;
            return Ok(true);
        }
        if self.select_edge(pos, count) {
            return Ok(false);
        }
        if self.editor.tools.mode != Mode::Text || self.editor.tools.edge.is_some() {
            self.editor.start_tool(self.view, pos, false)?;
            self.refresh("Drag to adjust   |   Esc cancels");
            return Ok(false);
        }
        if !self.bar.hide_frames && self.editor.start_resize(self.view, pos)? {
            self.refresh("Drag to resize   |   Esc cancels");
            return Ok(false);
        }
        if !self.bar.hide_frames
            && self.editor.edge_at(self.view, pos).is_some()
            && self.editor.frame_at(self.view, pos, false).is_none()
        {
            return Ok(false);
        }
        self.drag = self.editor.click(p, self.mods.shift_key(), count)?;
        if !self.drag || self.mods.shift_key() {
            self.feedback.click = None;
        }
        if self.drag {
            self.feedback.held = Some(pos);
        }
        Ok(true)
    }
    pub(super) fn select_edge(&mut self, pos: (i64, i64), count: u8) -> bool {
        if self.bar.hide_frames || self.editor.tools.spacing() {
            return false;
        }
        let edge = self.editor.edge_at(self.view, pos);
        if count == 2
            && let Some(hit) = edge
        {
            self.editor.tools.edge = Some(hit);
            self.feedback.click = None;
            self.refresh("Edge selected   |   G to move   |   Esc to clear");
            return true;
        }
        if self.editor.tools.edge.is_some() && self.editor.tools.edge != edge {
            self.editor.tools.edge = None;
        }
        false
    }
    pub(super) fn press_bar(&mut self, raw: (i64, i64)) -> Result<bool, String> {
        self.feedback.click = None;
        if self.book.is_some() && self.bar.menu.is_none() && self.chrome_click(raw)? {
            return Ok(true);
        }
        let raw = (
            raw.0,
            raw.1 - i64::from(self.book.is_some()) * i64::from(bar::STRIP),
        );
        let tool = self.bar.click(&self.editor, self.view, raw)?;
        if let Some(b) = &mut self.book
            && b.selected().is_some()
            && matches!(tool, Tool::Set(_) | Tool::Input(_))
        {
            return Err("Select a text frame first".into());
        }
        self.tool(tool)?;
        self.clear_hover();
        Ok(true)
    }
    pub(super) fn gesture_event(&mut self, event: &Event, head: u32) -> Result<bool, String> {
        let finish = match event {
            Event::Resized(_) | Event::Focused(false) | Event::CursorLeft { .. } => {
                self.editor.finish_resize(false)?;
                self.editor.finish_gap(false)?;
                self.bar.message.clear();
                return Ok(false);
            }
            Event::KeyboardInput { event, .. } => self.gesture_key(event),
            Event::ModifiersChanged(m) => {
                self.mods = m.state();
                self.preview_tool();
                return Ok(true);
            }
            Event::MouseWheel { .. } => return Ok(true),
            Event::MouseInput {
                button: MouseButton::Right,
                ..
            } => Some(false),
            Event::MouseInput {
                button: MouseButton::Left,
                state,
                ..
            } => (state.is_pressed() == self.editor.tools.modal).then_some(true),
            Event::CursorMoved { position, .. } => {
                self.pointer = Some((
                    position.x.floor() as i64,
                    position.y.floor() as i64 - i64::from(head),
                ));
                self.preview_tool();
                return Ok(true);
            }
            _ => return Ok(false),
        };
        let Some(commit) = finish else {
            return Ok(true);
        };
        let previous = self.editor.gesture_origin();
        self.editor.finish_resize(commit)?;
        self.bar.message.clear();
        self.editor.finish_gap(commit)?;
        self.sync_page(previous)?;
        self.cursor();
        self.refresh(if commit {
            "Ctrl+Z to undo"
        } else {
            "Cancelled"
        });
        Ok(true)
    }
    pub(super) fn gesture_key(&mut self, event: &winit::event::KeyEvent) -> Option<bool> {
        let mut finish = None;
        if !event.state.is_pressed() || event.repeat {
            return None;
        }
        match event.logical_key.as_ref() {
            K::Named(N::Escape) => finish = Some(false),
            K::Named(N::Enter) => finish = Some(true),
            K::Character("x" | "X") => self.lock_axis(1),
            K::Character("y" | "Y") => self.lock_axis(2),
            _ => {}
        }
        finish
    }
}
