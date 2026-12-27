//! Selection input, transform fields and drag keys.
use super::*;

impl App<'_> {
    pub(crate) fn transforming(&self) -> bool {
        self.book.as_ref().is_some_and(|b| b.transform.enabled)
    }
    pub(crate) fn enter_select(&mut self) {
        let Some(b) = self.book.as_mut() else {
            return;
        };
        let mut ids = std::mem::take(&mut b.transform.ids);
        if ids.is_empty()
            && let Some(f) = b.work.doc.stories[b.active]
                .frames
                .iter()
                .find(|f| f.page == b.page)
        {
            ids.insert(Target::Frame(f.id.clone()));
        }
        b.transform = Session {
            enabled: true,
            ids,
            ..Session::default()
        };
        self.editor.mode(Mode::Text);
        self.refresh("Select frames");
    }
    pub(crate) fn selection_click(&mut self, p: Pt) {
        let b = self.book.as_mut().unwrap();
        b.select_at(
            self.view,
            p,
            self.mods.shift_key() || self.mods.control_key(),
        );
    }
    pub(crate) fn transform_event(&mut self, event: &Event) -> R<bool> {
        let Some(b) = &mut self.book else {
            return Ok(false);
        };
        if matches!(event, Event::Focused(false)) && !b.preview_held() {
            b.transform.field = None;
        }
        if b.transform.marquee.is_some() {
            return Ok(self.box_event(event));
        }
        let Some(d) = b.transform.drag.as_mut() else {
            return Ok(false);
        };
        match event {
            Event::CursorMoved { position, .. } => {
                let p = (
                    position.x as i64,
                    position.y as i64 - i64::from(bar::MAGAZINE_HEIGHT),
                );
                self.pointer = Some(p);
                d.trial = candidate(&d.origin, drag_op(d, self.view, p))
                    .unwrap_or_else(|_| d.origin.clone());
            }
            Event::MouseInput {
                state,
                button: MouseButton::Left,
                ..
            } if state.is_pressed() == d.modal => {
                b.confirm_drag(&mut self.editor)?;
            }
            Event::Focused(false) | Event::Resized(_) | Event::CursorLeft { .. } => {
                b.transform.drag = None;
                return Ok(false);
            }
            Event::KeyboardInput { event, .. } if event.state.is_pressed() && !event.repeat => {
                self.drag_key(&event.logical_key)?
            }
            _ if cancel_drag(event) => b.transform.drag = None,
            Event::ModifiersChanged(_) => return Ok(false),
            _ => {}
        }
        self.refresh("Transform selection");
        Ok(true)
    }
    pub(in crate::book) fn choose_field(&mut self, i: usize) {
        let b = self.book.as_mut().unwrap();
        let items = b.picked();
        if !items.is_empty() {
            b.transform.field = Some((i, field_value(&items, i), true));
            b.transform.field_origin = Some((b.work.doc.pages[b.page].id.clone(), items));
        }
    }
    pub(crate) fn finish_transform_field(&mut self) -> R<()> {
        let Some(b) = &mut self.book else {
            return Ok(());
        };
        let Some((i, s, untouched)) = b.transform.field.clone() else {
            return Ok(());
        };
        if untouched {
            b.transform.field = None;
            return Ok(());
        }
        let result = self.apply_number(i, &s);
        // Ordinary invalid input returns control to the selection and Undo.
        // A refused sync instead keeps ownership of the number.
        if result.is_err()
            && let Some(b) = &mut self.book
            && !b.preview_held()
            && !b.recovery_active()
        {
            b.transform.field = None;
        }
        result
    }
    fn apply_number(&mut self, i: usize, s: &str) -> R<()> {
        let mut n = s.parse::<f64>().map_err(|_| "Enter a number")?;
        if !n.is_finite() || n.abs() > 3600. {
            return Err("Value outside transform range".into());
        }
        if i == 4 {
            n *= 10.;
        }
        self.apply_transform(Edit::Field(i, n.round() as i64))
    }
    pub(in crate::book::transform) fn apply_transform(&mut self, op: Edit) -> R<()> {
        let b = self.book.as_mut().unwrap();
        let items = candidate(&b.picked(), op)?;
        b.commit_transform(&mut self.editor, items, matches!(op, Edit::Field(..)))
    }
    pub(in crate::book) fn transform_click(&mut self, (x, y): Pt) -> R<()> {
        match y {
            86..115 if (700..1060).contains(&x) => {
                self.pick_tool(Pick::TOOLS[((x - 700) / 120) as usize].0)
            }
            46..74 if (144..784).contains(&x) => self.choose_field(((x - 144) / 128) as usize),
            46..74 if (800..976).contains(&x) => self.history(x >= 888)?,
            46..74 if (976..1058).contains(&x) => self.set_mode(Mode::Text),
            86..115 if (144..684).contains(&x) => {
                self.apply_transform(Edit::Align(((x - 144) / 90) as usize))?
            }
            _ => {}
        }
        Ok(())
    }
    pub(crate) fn transform_key(&mut self, k: &K, text: Option<&str>) -> R<bool> {
        let b = self.book.as_mut().unwrap();
        if b.transform.drag.is_some() {
            self.drag_key(k)?;
            return Ok(true);
        }
        if b.transform.dialog {
            self.rotation_key(k, text)?;
            return Ok(true);
        }
        if self.mods.control_key() && matches!(k.as_ref(), K::Character("s" | "S")) {
            self.finish_transform_field()?;
            return Ok(false);
        }
        if b.transform.field.is_some() {
            return self.dimension_key(k, text);
        }
        match k.as_ref() {
            K::Named(N::Escape) => self.set_mode(Mode::Text),
            K::Character("g" | "G") => self.grab_selection(0)?,
            K::Character("r" | "R") => self.pick_tool(Pick::Rotate),
            K::Character("v" | "V") => self.pick_tool(Pick::Select),
            K::Character("m" | "M") => self.pick_tool(Pick::Box),
            K::Named(N::ArrowLeft) => self.apply_transform(Edit::Move((-1, 0)))?,
            K::Named(N::ArrowRight) => self.apply_transform(Edit::Move((1, 0)))?,
            K::Named(N::ArrowUp) => self.apply_transform(Edit::Move((0, -1)))?,
            K::Named(N::ArrowDown) => self.apply_transform(Edit::Move((0, 1)))?,
            K::Character("a" | "A") if self.mods.control_key() => {
                b.transform.ids = b.items().into_iter().map(|it| it.key).collect()
            }
            K::Character("z" | "Z") if self.mods.control_key() => {
                self.history(self.mods.shift_key())?
            }
            K::Character("y" | "Y") if self.mods.control_key() => self.history(true)?,
            K::Named(N::PageUp | N::PageDown) => return Ok(false),
            K::Character("s" | "S" | "o" | "O") if self.mods.control_key() => return Ok(false),
            _ => {}
        }
        Ok(true)
    }
    fn dimension_key(&mut self, k: &K, text: Option<&str>) -> R<bool> {
        let field = &mut self.book.as_mut().unwrap().transform.field;
        let (_, s, replace) = field.as_mut().unwrap();
        match k.as_ref() {
            K::Named(N::Tab) => {
                let next =
                    (field.as_ref().unwrap().0 + 1 + 3 * usize::from(self.mods.shift_key())) % 5;
                self.finish_transform_field()?;
                self.choose_field(next);
            }
            K::Named(N::Enter) => self.finish_transform_field()?,
            K::Named(N::Escape) => *field = None,
            _ => {
                crate::keyboard::edit_number(s, replace, 7, (k, text, self.mods));
            }
        }
        Ok(true)
    }
}

impl App<'_> {
    pub(in crate::book::transform) fn grab_selection(&mut self, axis: u8) -> R<()> {
        let p = self.pointer.ok_or("Move the pointer onto the canvas")?;
        let b = self.book.as_mut().unwrap();
        let items = b.picked();
        if items.is_empty() {
            return Err("Select a frame first".into());
        }
        b.start_drag(items, p, 0);
        let d = b.transform.drag.as_mut().unwrap();
        d.modal = true;
        d.axis = axis;
        Ok(())
    }
    pub(in crate::book) fn drag_key(&mut self, k: &K) -> R<()> {
        let b = self.book.as_mut().unwrap();
        let d = b.transform.drag.as_mut().unwrap();
        let axis = match k.as_ref() {
            K::Named(N::Escape) => {
                b.transform.drag = None;
                return Ok(());
            }
            K::Named(N::Enter) => {
                return b.confirm_drag(&mut self.editor);
            }
            K::Character("x" | "X") => 1,
            K::Character("y" | "Y") => 2,
            _ => return Ok(()),
        };
        if d.kind == 2 {
            return Ok(());
        }
        d.axis = if axis == d.axis { 0 } else { axis };
        d.trial = candidate(
            &d.origin,
            drag_op(d, self.view, self.pointer.unwrap_or(d.start)),
        )
        .unwrap_or_else(|_| d.origin.clone());
        Ok(())
    }
}
