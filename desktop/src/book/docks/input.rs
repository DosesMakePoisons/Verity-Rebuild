use super::*;
impl Drag {
    pub(super) fn destination(&self, v: View) -> Place {
        let (w, h) = (i64::from(v.size.0), i64::from(v.size.1));
        let (x, y) = self.at;
        if x < 306 {
            Left
        } else if x >= w - 244 {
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
        let old = b.fitted(self.view.size);
        b.panels_hidden = false;
        b.docks.change(cmd)?;
        b.refit(&mut self.view, old);
        self.bar.report = match cmd {
            Do::SaveLayout => "Saved to Custom",
            Do::Reset => "Workspace restored",
            Do::Lock if b.docks.locked() => "Docks locked",
            _ => "Drag tabs to dock or float   /   Click to collapse",
        }
        .into();
        Ok(())
    }
    pub(in crate::book) fn jump_slot(&mut self, i: usize) -> R<()> {
        let b = self.book.as_mut().unwrap();
        let page = b.doc.stories[b.active]
            .frames
            .get(i)
            .ok_or("Missing frame")?
            .page;
        if !b.order.contains(&page) {
            return Err("Page removed".into());
        }
        b.focus(&mut self.editor, page, b.active)?;
        b.center(&mut self.view);
        Ok(())
    }
    pub(in crate::book) fn dock_click(&mut self, p: Pt) -> R<bool> {
        let v = self.view;
        let b = self.book.as_mut().unwrap();
        let Some(g) = b.docks.hit(v, p) else {
            return Ok(false);
        };
        let a = g.area(v);
        if let Some((id, _)) = g.tabs(a).into_iter().find(|(_, area)| area.contains(p)) {
            b.docks.drag = Some(Drag {
                start: p,
                at: p,
                id,
                grab: (p.0 - a.x, p.1 - a.y),
            });
            return Ok(true);
        }
        let Some(id) = g.open else { return Ok(true) };

        let (l, t) = g.origin(v, b.docks.scroll[id as usize], b.panel_count(id));
        let local = (p.0 - l, p.1 - t);
        if id == Assets && !b.docks.library {
            let cmd = if_library(b, local);
            return self.dock_action(cmd);
        }
        if id == Inspect {
            return self.inspect_click(local);
        }
        if id == Pages {
            return self.sheet_press(p);
        }
        if (local.1 - 48).rem_euclid(30) >= 26 || !(18..226).contains(&local.0.rem_euclid(244)) {
            return Ok(true);
        }
        let cmd = b
            .rows(id, &self.editor)?
            .get(((local.1 - 48).div_euclid(30) * (a.w / 244).max(1) + local.0 / 244) as usize)
            .and_then(|r| r.1);
        self.dock_action(cmd)
    }
    fn dock_action(&mut self, cmd: Option<Do>) -> R<bool> {
        if let Some(action) = cmd {
            self.execute(action)?;
        }
        Ok(true)
    }
    pub(crate) fn dock_event(&mut self, event: &Event) -> R<bool> {
        if self.palette_event(event)? {
            return Ok(true);
        }
        let Some(b) = &mut self.book else {
            return Ok(false);
        };
        if self.bar.proof.is_some() || b.panels_hidden {
            return Ok(false);
        }
        if b.docks.sheet.is_some() {
            return self.sheet_event(event);
        }
        let Some(d) = &mut b.docks.drag else {
            return Ok(self.dock_filter(event));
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
                let old = b.fitted(self.view.size);
                b.docks.release(self.view)?;
                b.refit(&mut self.view, old);
            }
            Event::Focused(false) | Event::Resized(_) | Event::CursorLeft { .. } => {
                b.docks.drag = None;
                return Ok(false);
            }
            Event::KeyboardInput { event, .. } if event.logical_key == K::Named(N::Escape) => {
                b.docks.drag = None
            }
            Event::MouseInput {
                button: MouseButton::Right,
                ..
            } => b.docks.drag = None,
            Event::ModifiersChanged(_) => return Ok(false),
            _ => return Ok(true),
        }
        self.redraw();
        Ok(true)
    }
    fn dock_filter(&mut self, event: &Event) -> bool {
        let b = self.book.as_ref().unwrap();
        if matches!(
            event,
            Event::MouseInput {
                button: MouseButton::Right,
                ..
            }
        ) && self
            .pointer
            .is_some_and(|p| b.docks.hit(self.view, p).is_some())
        {
            return true;
        }
        self.dock_wheel(event)
    }
    pub(super) fn dock_wheel(&mut self, event: &Event) -> bool {
        let (Event::MouseWheel { delta, .. }, Some(p)) = (event, self.pointer) else {
            return false;
        };
        let b = self.book.as_mut().unwrap();
        let Some(g) = b.docks.hit(self.view, p) else {
            return false;
        };
        let Some(id) = g.open else { return true };
        let max = (g.content_height(self.view, b.panel_count(id)) - g.area(self.view).h).max(0);
        let dy = match delta {
            MouseScrollDelta::LineDelta(_, y) => f64::from(*y) * 36.,
            MouseScrollDelta::PixelDelta(p) => p.y,
        };
        let offset = &mut b.docks.scroll[id as usize];
        *offset = offset.saturating_sub(dy.round() as i64).clamp(0, max);
        self.redraw();
        true
    }
}
fn if_library(b: &Book, local: (i64, i64)) -> Option<Do> {
    if (81..142).contains(&local.0) && (50..77).contains(&local.1) {
        Some(Do::Library(library::Action::Open))
    } else {
        assets::hit(b, local).map(Do::Asset)
    }
}
