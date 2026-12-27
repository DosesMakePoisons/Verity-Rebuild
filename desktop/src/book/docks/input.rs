use super::*;
impl Drag {
    pub(super) fn destination(&self, v: View) -> Place {
        let (w, h) = (i64::from(v.size.0), i64::from(v.size.1));
        let (x, y) = self.at;
        if x < 306 {
            Left
        } else if x >= w - COLUMN {
            Right
        } else if y >= h - 76 {
            Bottom
        } else {
            Float((x - self.grab.0, y - self.grab.1))
        }
    }
}
impl Workspace {
    pub(super) fn hit(&self, v: View, p: Pt) -> Option<&Stack> {
        self.layout()
            .groups
            .iter()
            .rev()
            .find(|g| g.area(v).contains(p))
    }
    fn release(&mut self, v: View) -> R<()> {
        let d = self.drag.take().unwrap();
        if d.moved() {
            self.redock(d, v);
        } else {
            let g = self
                .layout_mut()
                .groups
                .iter_mut()
                .find(|g| g.tabs.contains(&d.id))
                .ok_or("Missing tab")?;
            g.open = (g.open != Some(d.id)).then_some(d.id);
        }
        self.save()
    }
    fn redock(&mut self, d: Drag, v: View) {
        if self.prefs.locked {
            return;
        }
        let place = d.destination(v);
        let before = self
            .hit(v, d.at)
            .filter(|g| g.place == place)
            .and_then(|g| {
                g.tabs(g.area(v))
                    .into_iter()
                    .find(|(_, tab)| tab.contains(d.at))
            })
            .map(|(id, _)| id);
        if before != Some(d.id) {
            self.layout_mut().dock(d.id, place, before);
        }
    }
    fn change(&mut self, cmd: Do) -> R<()> {
        let i = self.active();
        match cmd {
            Do::Preset(n) => self.prefs.active = n,
            Do::Lock => self.prefs.locked = !self.prefs.locked,
            Do::SaveLayout => {
                self.prefs.layouts[5] = self.layout().clone();
                self.prefs.active = 5;
            }
            Do::Reset => self.prefs.layouts[i] = preset(i),
            Do::Show(id) => {
                self.library &= id != Assets;
                let stack = self
                    .layout_mut()
                    .groups
                    .iter_mut()
                    .find(|g| g.tabs.contains(&id))
                    .ok_or("Missing tab")?;
                stack.open = Some(id);
            }
            _ => return Ok(()),
        }
        self.scroll.fill(0);
        self.save()
    }
}
impl App<'_> {
    pub(in crate::book) fn change_layout(&mut self, cmd: Do) -> R<()> {
        let b = self.book.as_mut().unwrap();
        let old = b.fitted(&self.docks, self.view.size);
        self.docks.panels_hidden = false;
        self.docks.change(cmd)?;
        b.refit(&self.docks, &mut self.view, old);
        self.bar.report = match cmd {
            Do::SaveLayout => "Saved to Custom",
            Do::Reset => "Workspace restored",
            Do::Lock if self.docks.locked() => "Docks locked",
            _ => "Drag tabs to dock or float   /   Click to collapse",
        }
        .into();
        Ok(())
    }
    pub(in crate::book) fn jump_slot(&mut self, i: usize) -> R<()> {
        let b = self.book.as_mut().unwrap();
        let frame = b.work.doc.stories[b.active]
            .frames
            .get(i)
            .ok_or("Missing frame")?
            .clone();
        b.settle_before_change(&self.editor)?;
        let page = frame.page;
        if b.work.doc.stories[b.active].frames.get(i) != Some(&frame)
            || !b.work.paging.order.contains(&page)
        {
            return Err("Page removed".into());
        }
        b.focus(&mut self.editor, page, b.active)?;
        b.center(&self.docks, &mut self.view);
        Ok(())
    }
    pub(in crate::book) fn dock_click(&mut self, p: Pt) -> R<bool> {
        let v = self.view;
        let b = self.book.as_mut().unwrap();
        let Some(g) = self.docks.hit(v, p) else {
            return Ok(false);
        };
        let a = g.area(v);
        if let Some((id, _)) = g.tabs(a).into_iter().find(|(_, area)| area.contains(p)) {
            self.docks.drag = Some(Drag {
                start: p,
                at: p,
                id,
                grab: (p.0 - a.x, p.1 - a.y),
            });
            return Ok(true);
        }
        let Some(id) = g.open else { return Ok(true) };

        let body = b.body(id, (&self.editor, &self.docks), a)?;
        let (l, t) = g.origin(v, self.docks.scroll[id as usize], body.buffer_height());
        let local = (p.0 - l, p.1 - t);
        let cmd = match body {
            Body::Images(list) => assets::hit(b, local, &list),
            Body::Inspector => return self.inspect_click(local),
            Body::Sheets(_) => return self.sheet_press(p),
            Body::Rows(grid) => grid.hit(local).copied(),
        };
        if let Some(action) = cmd {
            self.execute(action)?;
        }
        Ok(true)
    }
    pub(crate) fn dock_drag_event(&mut self, event: &Event) -> R<bool> {
        let Some(b) = &mut self.book else {
            return Ok(false);
        };
        if self.bar.proof.is_some() || self.docks.panels_hidden {
            return Ok(false);
        }
        if self.docks.sheet.is_some() {
            return self.sheet_event(event);
        }
        let Some(d) = &mut self.docks.drag else {
            return Ok(false);
        };
        match event {
            Event::CursorMoved { position, .. } => {
                d.at = (
                    position.x as i64,
                    position.y as i64 - i64::from(bar::MAGAZINE_HEIGHT),
                );
                self.pointer = Some(d.at);
            }
            Event::MouseInput {
                button: MouseButton::Left,
                state,
                ..
            } if !state.is_pressed() => {
                let old = b.fitted(&self.docks, self.view.size);
                self.docks.release(self.view)?;
                b.refit(&self.docks, &mut self.view, old);
            }
            Event::Focused(false) | Event::Resized(_) | Event::CursorLeft { .. } => {
                self.docks.drag = None;
                return Ok(false);
            }
            _ if cancel_drag(event) => self.docks.drag = None,
            Event::ModifiersChanged(_) => return Ok(false),
            _ => return Ok(true),
        }
        self.redraw();
        Ok(true)
    }
    pub(in crate::book) fn over_dock(&self) -> bool {
        self.bar.proof.is_none()
            && self.book.is_some()
            && !self.docks.panels_hidden
            && self
                .pointer
                .is_some_and(|p| self.docks.hit(self.view, p).is_some())
    }
    pub(crate) fn dock_wheel(&mut self, event: &Event) -> R<bool> {
        let (Event::MouseWheel { delta, .. }, Some(p)) = (event, self.pointer) else {
            return Ok(false);
        };
        let Some(b) = &mut self.book else {
            return Ok(false);
        };
        if self.bar.proof.is_some() || self.docks.panels_hidden {
            return Ok(false);
        }
        let Some(g) = self.docks.hit(self.view, p) else {
            return Ok(false);
        };
        let Some(id) = g.open else { return Ok(true) };
        let area = g.area(self.view);
        let max = (b.body(id, (&self.editor, &self.docks), area)?.height() - area.h).max(0);
        let dy = match delta {
            MouseScrollDelta::LineDelta(_, y) => f64::from(*y) * 36.,
            MouseScrollDelta::PixelDelta(p) => p.y,
        };
        let offset = &mut self.docks.scroll[id as usize];
        *offset = (*offset)
            .min(max)
            .saturating_sub(dy.round() as i64)
            .clamp(0, max);
        self.redraw();
        Ok(true)
    }
}
