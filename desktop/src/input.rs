//! Command dispatch, field entry and event routing.
use super::*;
mod frame;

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
        self.editor.guard_sync()?;
        self.editor.guard_cancel()?;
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
            book.fitted(&self.docks, self.view.size)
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
        self.follow_page(previous)
    }
    pub(crate) fn follow_page(&mut self, previous: usize) -> Result<(), String> {
        #[cfg(test)]
        crate::editor::resize_fault::stop(crate::editor::resize_fault::Fault::Display)?;
        if let Some(page) = self.book.as_ref().and_then(|b| b.parent_if_hidden()) {
            return self.visit(page);
        }
        if self.editor.slot_index() == previous
            && !self.book.as_ref().is_some_and(|book| {
                book.linked_inline() && book.accepts_text(self.docks.dragging())
            })
        {
            return Ok(());
        }
        if let Some(b) = &mut self.book
            && b.selected().is_none()
            && self.editor.active_frame().is_none()
        {
            let previous_page = b.page;
            b.follow(&mut self.editor)?;
            b.follow_view(&self.docks, &mut self.view, previous_page);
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
        if self.editor.cancel_pending() {
            return;
        }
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
        let checkpoint = self
            .book
            .as_ref()
            .map_or(Ok(()), |b| b.keep_layout(&mut self.editor));
        self.bar.message = checkpoint
            .and_then(|()| self.editor.preview_resize(self.view, at))
            .err()
            .unwrap_or_default();
        if !self.bar.message.is_empty() {
            self.editor.tools.guides = [None, None];
        }
        self.refresh("Release or Enter to apply   |   Esc to cancel");
    }
    pub(super) fn input(&mut self, event: Event) -> Result<(), String> {
        if self.editor.cancel_pending() {
            return self.frame_event(&event);
        }
        if self
            .book
            .as_ref()
            .and_then(book::Book::pending_resize)
            .is_some()
        {
            return self.sync_event(&event);
        }
        if let Event::KeyboardInput {
            event: key,
            is_synthetic,
            ..
        } = &event
            && self.book.as_ref().is_some_and(book::Book::preview_held)
        {
            return self.held_key_input(
                &key.logical_key,
                key.state.is_pressed(),
                key.repeat || *is_synthetic,
            );
        }
        // Neither half of the retry key may prepare a new host or trigger
        // trailing publication. Only the explicit retry owns that work.
        if let Event::KeyboardInput {
            event: key,
            is_synthetic,
            ..
        } = &event
            && key.logical_key == K::Named(N::F5)
            && self.book.is_some()
            && self.mods.is_empty()
        {
            return self.retry_key_input(key.state.is_pressed(), key.repeat || *is_synthetic);
        }
        // A follow-up click owns neither a text host nor trailing publication.
        // Let captured gestures and modal controls keep their usual priority.
        if self.visit_pointer(&event)? {
            return Ok(());
        }
        // A captured release must reconcile older editor input before
        // constructing a new flow host from the current page mapping.
        if let Some(b) = &mut self.book
            && !b.recovery_active()
            && b.has_preview(&self.editor)
            && matches!(&event, Event::MouseInput { button:MouseButton::Left, state, .. } if !state.is_pressed())
        {
            self.editor.check_frame_basis(Some(b))?;
            b.before_release(&self.editor)?;
        }
        if let Some(b) = &mut self.book
            && !b.recovery_active()
            && self.editor.active_frame().is_none()
            && matches!(
                event,
                Event::KeyboardInput { .. } | Event::Ime(_) | Event::MouseInput { .. }
            )
        {
            b.prepare_event(&mut self.editor)?;
        }
        if self.composition_event(&event)? {
            return Ok(());
        }
        self.route_input(event)?;
        self.publish_input()
    }
    // winit owns the platform-specific KeyEvent. The keyboard and tests share
    // the whole held-key route from these three facts through publication.
    pub(crate) fn held_key_input(
        &mut self,
        key: &K,
        pressed: bool,
        skip: bool,
    ) -> Result<(), String> {
        if !pressed || skip || !self.bar.preedit.is_empty() {
            return Ok(());
        }
        let b = self.book.as_mut().ok_or("No publication")?;
        if !b.preview_held() {
            return Err("No held preview".into());
        }
        if !b.recovery_active()
            && self.editor.active_frame().is_none()
            && key == &K::Named(N::Enter)
        {
            b.prepare_event(&mut self.editor)?;
        }
        self.settlement_key(key)?;
        self.publish_input()
    }
    fn visit_pointer(&mut self, event: &Event) -> Result<bool, String> {
        let (raw, press) = match event {
            Event::Focused(false) | Event::Resized(_) => {
                self.feedback.visit_release = false;
                self.feedback.visit_click = None;
                return Ok(false);
            }
            Event::MouseInput {
                button: MouseButton::Left,
                state,
                ..
            } if !state.is_pressed() => {
                return Ok(std::mem::take(&mut self.feedback.visit_release));
            }
            Event::MouseInput {
                button: MouseButton::Left,
                ..
            } => {
                self.feedback.visit_release = false;
                (self.bar.hover, true)
            }
            Event::CursorMoved { position, .. } => (
                Some((position.x.floor() as i64, position.y.floor() as i64)),
                false,
            ),
            _ => return Ok(false),
        };
        // Restoring the toolbar puts Find or a layout preset beneath the
        // pointer. Consume the second press and release of the same click.
        if press
            && self.feedback.visit_click.take().is_some_and(|(time, pos)| {
                time.elapsed() <= Duration::from_millis(450) && raw.is_some_and(|p| near(p, pos))
            })
            && !self.drag
            && self.bar.menu.is_none()
            && self
                .book
                .as_ref()
                .is_some_and(|b| !b.has_preview(&self.editor) && !b.visit_pending())
        {
            self.feedback.visit_release = true;
            return Ok(true);
        }
        let Some(raw) = raw.filter(|&p| self.over_visit_control(p)) else {
            return Ok(false);
        };
        if self.captured_input(event)? {
            self.publish_input()?;
        } else if press {
            self.feedback.visit_release = true;
            self.feedback.click = None;
            self.chrome_click(raw)?;
            self.feedback.visit_click = Some((Instant::now(), raw));
        } else {
            self.pointer_moved(raw, bar::MAGAZINE_HEIGHT)?;
        }
        Ok(true)
    }
    fn publish_input(&mut self) -> Result<(), String> {
        if let Some(b) = &mut self.book
            && !b.recovery_active()
        {
            b.publish(&self.editor)?;
        }
        Ok(())
    }
    fn captured_input(&mut self, event: &Event) -> Result<bool, String> {
        if self.book.as_ref().is_some_and(book::Book::preview_held)
            && matches!(
                event,
                Event::Focused(_)
                    | Event::Resized(_)
                    | Event::CursorLeft { .. }
                    | Event::ModifiersChanged(_)
            )
        {
            return Ok(false);
        }
        if self.settlement_event(event)?
            || self.rotation_event(event)?
            || self.palette_event(event)?
            || self.dock_drag_event(event)?
            || self.transform_event(event)?
        {
            return Ok(true);
        }
        if let Some(b) = &mut self.book
            && b.object_input(&mut self.editor, self.view, event)?
        {
            self.refresh("Drag to move - bottom right to resize");
            return Ok(true);
        }
        if (self.editor.active_frame().is_some() || self.editor.tools.adjusting())
            && self.gesture_event(event, bar::header_height(self.book.is_some()))?
        {
            return Ok(true);
        }
        Ok(self.docket_pointer(event)? || self.context_event(event)? || self.dock_wheel(event)?)
    }
    pub(super) fn route_input(&mut self, event: Event) -> Result<(), String> {
        let head = bar::header_height(self.book.is_some());
        // Open dialogs and captured gestures own input even over another panel.
        if self.captured_input(&event)? {
            return Ok(());
        }
        match event {
            Event::Resized(_) | Event::Focused(_) => self.frame_window(&event),
            Event::CursorLeft { .. } | Event::ModifiersChanged(_) => {
                self.frame_window(&event);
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
                return self.pressed_input(event.logical_key, event.text.as_deref());
            }
            _ => return Ok(()),
        }
        self.complete_input(true)
    }
    // Shared after private owners, synthetic events and key releases have
    // been handled. Shortcut tests use the same feedback and dispatch.
    pub(crate) fn pressed_input(&mut self, key: K, text: Option<&str>) -> Result<(), String> {
        self.feedback.click = None;
        self.bar.message.clear();
        self.bar.report.clear();
        self.press(key, text)?;
        self.clear_hover();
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
