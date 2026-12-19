//! Command dispatch, field entry and event routing.
use super::*;

impl<'a> App<'a> {
    pub(super) fn compose(
        &mut self,
        mode: Option<verity_door::story::Composition>,
    ) -> Result<(), String> {
        let whole = mode.is_none();
        let before = self.editor.breaks_by_paragraph(whole)?;
        if let Some(m) = mode {
            self.editor.format(Format::Compose(m))?;
        } else {
            self.editor.cycle_story()?;
        }
        let after = self.editor.breaks_by_paragraph(whole)?;
        let changed = before.iter().zip(&after).filter(|(a, b)| a != b).count();
        let name = bar::mode_name(self.editor.state()?.1.composition);
        self.bar.report = format!(
            "{name}   |   Applied to {} paragraph{}   |   {changed} rewrapped",
            before.len(),
            if before.len() == 1 { "" } else { "s" }
        );
        Ok(())
    }
    pub(super) fn tool(&mut self, action: Tool) -> Result<(), String> {
        let previous = self.editor.slot_index();
        self.bar.message.clear();
        match action {
            Tool::Set(Format::Compose(m)) => self.compose(Some(m))?,
            Tool::Set(f) => self.editor.format(f)?,
            Tool::Frames => {
                self.bar.hide_frames = !self.bar.hide_frames;
                self.editor.mode(Mode::Text);
            }
            Tool::Mode(m) => self.set_mode(m),
            Tool::Snap(bit) => self.editor.tools.disabled ^= bit,
            Tool::Undo => self.history(false)?,
            Tool::Redo => self.history(true)?,
            Tool::Zoom(0) => self.fit_page()?,
            Tool::Zoom(n) => self.canvas_zoom(
                (
                    i64::from(self.view.size.0) / 2,
                    i64::from(self.view.size.1) / 2,
                ),
                n > 0,
            ),
            Tool::None | Tool::Input(_) | Tool::Open(_) => {}
        }
        self.sync_page(previous)
    }
    pub(super) fn set_mode(&mut self, m: Mode) {
        if let Some(b) = &mut self.book {
            b.leave_select();
        }
        self.editor.mode(m);
        if m != Mode::Text {
            self.bar.hide_frames = false;
        }
    }
    pub(super) fn fit_page(&mut self) -> Result<(), String> {
        self.activate_center()?;
        self.view = if let Some(book) = &self.book {
            book.fitted(self.view.size)
        } else {
            View::fit(self.view.size)
        };
        Ok(())
    }
    pub(super) fn finish_field(&mut self) -> Result<(), String> {
        let previous = self.editor.slot_index();
        let Some((id, value)) = &self.bar.field else {
            return Ok(());
        };
        if !self.bar.selected {
            self.editor.format(parse_field(id, value)?)?;
        }
        self.bar.field = None;
        self.bar.menu = None;
        self.sync_page(previous)
    }
    pub(super) fn sync_page(&mut self, previous: usize) -> Result<(), String> {
        if let Some(b) = &mut self.book {
            b.publish(&self.editor)?;
        }
        if let Some(page) = self.book.as_ref().and_then(|b| b.parent_if_hidden()) {
            return self.visit(page);
        }
        if self.editor.slot_index() == previous
            && !self
                .book
                .as_ref()
                .is_some_and(|book| book.linked_inline() && book.accepts_text())
        {
            return Ok(());
        }
        if let Some(b) = &mut self.book
            && b.selected().is_none()
            && self.editor.active_frame().is_none()
        {
            let previous_page = b.page;
            b.follow(&mut self.editor)?;
            b.follow_view(&mut self.view, previous_page);
        }
        Ok(())
    }
    pub(super) fn cursor(&self) {
        let Some((_, window)) = &self.display else {
            return;
        };
        let over = self
            .pointer
            .and_then(|p| self.editor.frame_at(self.view, p, false))
            .is_some();
        window.set_cursor(if self.bar.hover.is_some() {
            CursorIcon::Pointer
        } else if self.bar.proof.is_some() {
            CursorIcon::Default
        } else if self.transforming() {
            CursorIcon::Crosshair
        } else if let Some(cursor) = self
            .pointer
            .and_then(|p| self.editor.tool_cursor(self.view, p))
        {
            cursor
        } else if !self.bar.hide_frames
            && !self.drag
            && let Some(grip) = self
                .pointer
                .and_then(|p| self.editor.grip_cursor(self.view, p))
        {
            grip
        } else if over || self.drag {
            CursorIcon::Text
        } else {
            CursorIcon::Default
        });
    }
    pub(super) fn lock_axis(&mut self, k: u8) {
        self.editor.tools.lock = if self.editor.tools.lock == k { 0 } else { k };
        self.preview_tool();
    }
    pub(super) fn guide_pointer(&self, p: (i64, i64)) -> (i64, i64) {
        self.book
            .as_ref()
            .map_or(p, |b| b.guide_point(self.view, p, true))
    }
    pub(super) fn preview_tool(&mut self) {
        let Some(at) = self.pointer else { return };
        if self.mods.control_key()
            && self.editor.proxy.is_none()
            && self.editor.can_scale()
            && let Some(b) = &self.book
            && let Ok(proxy) = b.proxy(&self.editor)
        {
            self.editor.proxy = Some(Box::new(proxy));
        }
        self.editor.tools.bypass = self.mods.alt_key();
        self.editor.drag_gap(self.view, self.guide_pointer(at).1);
        self.bar.message = self
            .editor
            .preview_resize(self.view, at)
            .err()
            .unwrap_or_default();
        if !self.bar.message.is_empty() {
            self.editor.tools.guides = [None, None];
        }
        self.refresh("Release or Enter to apply   |   Esc to cancel");
    }
    pub(super) fn input(&mut self, event: Event) -> Result<(), String> {
        if let Some(b) = &self.book
            && self.editor.active_frame().is_none()
            && matches!(
                event,
                Event::KeyboardInput { .. } | Event::Ime(_) | Event::MouseInput { .. }
            )
        {
            b.prepare_flow(&mut self.editor)?;
        }
        if self.composition_event(&event)? {
            return Ok(());
        }
        self.route_input(event)?;
        if let Some(b) = &mut self.book {
            b.publish(&self.editor)?;
        }
        Ok(())
    }
    pub(super) fn route_input(&mut self, event: Event) -> Result<(), String> {
        let head = bar::header_height(self.book.is_some());
        // Open dialogs and captured gestures own input even over another panel.
        if self.rotation_event(&event)?
            || self.palette_event(&event)?
            || self.dock_drag_event(&event)?
            || self.transform_event(&event)?
        {
            return Ok(());
        }
        if let Some(b) = &mut self.book
            && b.object_input(&mut self.editor, self.view, &event)?
        {
            self.refresh("Drag to move - bottom right to resize");
            return Ok(());
        }
        if (self.editor.active_frame().is_some() || self.editor.tools.adjusting())
            && self.gesture_event(&event, head)?
        {
            return Ok(());
        }
        if self.docket_pointer(&event)? || self.context_event(&event)? || self.dock_wheel(&event)? {
            return Ok(());
        }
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
                return Ok(());
            }
            Event::CursorLeft { .. } => {
                self.bar.hover = None;
                self.pointer = None;
                self.feedback.click = None;
                self.drag = false;
                self.redraw();
                return Ok(());
            }
            Event::CursorMoved { position, .. } => {
                let raw = (position.x.floor() as i64, position.y.floor() as i64);
                return self
                    .pointer_moved(raw, head)
                    .and_then(|update| self.complete_input(update));
            }
            Event::MouseInput {
                button: MouseButton::Left,
                state,
                ..
            } => {
                return self
                    .press_pointer(state.is_pressed())
                    .and_then(|update| self.complete_input(update));
            }
            Event::MouseWheel { .. } if self.bar.hover.is_some() => return Ok(()),
            Event::MouseWheel { delta, .. } => {
                self.wheel(delta);
            }
            Event::KeyboardInput {
                event,
                is_synthetic: false,
                ..
            } if event.state.is_pressed() => {
                self.feedback.click = None;
                self.bar.message.clear();
                self.bar.report.clear();
                self.press(event.logical_key, event.text.as_deref())?;
                self.clear_hover();
            }
            _ => return Ok(()),
        }
        self.complete_input(true)
    }
    pub(super) fn complete_input(&mut self, update: bool) -> Result<(), String> {
        if !update {
            return Ok(());
        }
        self.cursor();
        self.feedback.blink = Some(Instant::now());
        self.refresh(if self.bar.field.is_some() {
            "Type a value and press Enter   |   Esc cancels"
        } else if !self.feedback.active {
            "Inactive"
        } else if self.book.is_some() && self.editor.at_continuation()?{
            "Continued paragraph. First indent applies on the previous page. Ctrl+Tab inserts a literal tab."
        } else if self.book.is_some() && self.editor.collapsed(){
            "Tab indents   |   Shift+Tab outdents   |   Ctrl+Tab inserts a tab"
        } else if self.editor.collapsed() {
            "Tab inserts a tab   |   F8 frames"
        } else {
            "Selection   |   Type to replace"
        });
        Ok(())
    }
}

fn parse_field(id: &u8, value: &str) -> Result<Format, String> {
    let cmd = if *id == 6 {
        let n = if value.is_empty() {
            0.
        } else {
            value.parse::<f32>().map_err(|_| "Enter a tracking value")?
        };
        Format::Track((n * 10.).round() as i64)
    } else {
        let n = if value.is_empty() && (1..=5).contains(id) {
            0
        } else {
            value
                .parse::<i64>()
                .map_err(|_| "Enter a whole number or press Esc")?
        };
        match id {
            0 => Format::Leading(n),
            1 => Format::First(n),
            2 => Format::Left(n),
            3 => Format::Right(n),
            4 => Format::Before(n),
            5 => Format::After(n),
            _ => Format::Size(n),
        }
    };
    Ok(cmd)
}
