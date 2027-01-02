//! Pointer, wheel and gesture handling.
use super::*;

impl App<'_> {
    pub(super) fn redraw(&self) {
        if let Some((_, w)) = &self.display {
            w.request_redraw();
        }
    }
    /// The view the margin marks are drawn in, or none while the guides leave them out.
    pub(crate) fn mark_view(&self) -> Option<View> {
        if self.bar.hide_frames {
            return None;
        }
        self.book
            .as_ref()
            .map_or(Some(self.view), |b| b.mark_view(&self.docks, self.view))
    }
    /// What the pointer is over when it stands at `p`, below the toolbar.
    pub(super) fn hover(&self, p: (i64, i64)) -> Hover {
        Hover {
            frame: self.editor.hover_frame(self.view, p, !self.bar.hide_frames),
            mark: self.mark_view().and_then(|v| self.editor.mark_at(v, p)),
            at: p,
        }
    }
    /// Whether moving the pointer to `at` changes what is drawn for what it is over.
    pub(super) fn hover_changes(&self, at: (i64, i64)) -> bool {
        let over = |p| {
            let Hover { frame, mark, .. } = self.hover(p);
            let book = self.book.as_ref();
            let other = book.and_then(|b| b.drawn_mark(&self.docks, self.view, p));
            (frame, mark, other)
        };
        self.pointer.map(over) != Some(over(at))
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
        if self.minimized || self.view.size.0 == 0 {
            return;
        }
        let result = self.paint(el);
        if self.exit_after_paint(result) {
            el.exit();
        }
    }

    // The insert was accepted before this window event. Request one
    // redraw. Further failures wait for normal window events, never Apply.
    pub(crate) fn exit_after_paint(&mut self, result: Result<(), String>) -> bool {
        if self.editor.cancel_pending() {
            return false;
        }
        if self
            .book
            .as_ref()
            .is_some_and(|b| b.pending_resize().is_some() || b.viewing.frame_display.is_some())
        {
            self.frame_paint(result);
            return false;
        }
        use book::InsertDisplay::{Requested, Retrying};
        let Some(b) = self
            .book
            .as_mut()
            .filter(|b| b.viewing.insert_display.is_some())
        else {
            return self.finish_paint(result);
        };
        match (b.viewing.insert_display.take(), result) {
            (Some(Retrying), Ok(())) => self.refresh("Insert displayed"),
            (_, Ok(())) => {}
            (Some(Requested), Err(reason)) => {
                b.viewing.insert_display = Some(Retrying);
                self.refresh(&format!("Insert applied. Display interrupted. {reason}"));
            }
            (_, Err(_)) => b.viewing.insert_display = Some(Retrying),
        }
        false
    }
    fn finish_paint(&mut self, result: Result<(), String>) -> bool {
        let Err(reason) = result else { return false };
        self.error = Some(reason);
        true
    }
    pub(super) fn input_event(&mut self, other: Event) {
        let Err(e) = self.input(other) else { return };
        if self.editor.cancel_pending() {
            self.frame_notice();
            return;
        }
        if let Some(b) = &self.book
            && b.pending_resize().is_some()
        {
            self.bar.message = b.pending_error();
            self.refresh("Resize pending");
            return;
        }
        if self.book.as_ref().is_some_and(book::Book::visit_pending) && e == self.bar.report {
            self.bar.message = e;
            self.refresh("Page command complete. Visit interrupted.");
            return;
        }
        if e.starts_with("Save problem.") {
            self.bar.message = e;
            self.refresh("Check Save");
            return;
        }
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
        if self.hover_changes(at) {
            self.redraw();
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
        if let Some(b) = &self.book
            && b.recovery_active()
        {
            let raw = self
                .bar
                .hover
                .filter(|raw| raw.1 < i64::from(bar::STRIP))
                .ok_or_else(|| b.pending_error())?;
            return self.chrome_click(raw);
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
                return self.cancel_window_drag(event);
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
        self.finish_layout(commit)?;
        Ok(true)
    }
    pub(crate) fn finish_layout(&mut self, commit: bool) -> Result<(), String> {
        self.editor.guard_sync()?;
        let frame = self.editor.active_frame().is_some();
        self.editor.check_frame_basis(self.book.as_ref())?;
        if commit && let Some(b) = &mut self.book {
            b.before_release(&self.editor)?;
        }
        let cancelled = frame && (!commit || !self.editor.resize_changed());
        let previous = self.editor.gesture_origin();
        if let Err(err) = self.editor.finish_resize(commit) {
            self.frame_notice();
            return Err(err);
        }
        self.bar.message.clear();
        self.editor.finish_gap(commit)?;
        if frame {
            self.display_frame();
        }
        if frame
            && !cancelled
            && let Some(b) = &mut self.book
        {
            b.publish(&self.editor)?;
            self.follow_resize(previous);
        } else if !cancelled && !self.book.as_ref().is_some_and(book::Book::recovery_active) {
            self.sync_page(previous)?;
        }
        self.cursor();
        self.refresh(if commit && !cancelled {
            "Ctrl+Z to undo"
        } else {
            "Cancelled"
        });
        Ok(())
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
