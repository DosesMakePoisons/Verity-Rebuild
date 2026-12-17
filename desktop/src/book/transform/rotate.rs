//! The dialog edits the same angle field as the inspector. Only Apply commits.
use super::*;
const BUTTONS: [(&str, i64, i64); 2] = [("Cancel", 170, 255), ("Apply", 265, 350)];
fn origin(v: View) -> Pt {
    (i64::from(v.size.0) / 2 - 186, i64::from(v.size.1) / 2 - 110)
}
impl Book<'_> {
    pub(in crate::book) fn draw_rotation(&self, e: &Editor, (v, out): (View, &mut [u32])) {
        if !self.transform.dialog {
            return;
        }
        let (x, y) = origin(v);
        v.rect(out, [x + 4, y + 5, x + 377, y + 226], 0x88999e);
        v.rect(out, [x - 1, y - 1, x + 373, y + 221], 0x325463);
        v.rect(out, [x, y, x + 372, y + 220], 0xffffff);
        let title = if self.transform.ids.len() == 1 {
            "Rotate   /   Set angle"
        } else {
            "Rotate group   /   Turn by"
        };
        ui::label(e, (v, out), (title, x + 22, y + 30), true);
        ui::label(
            e,
            (v, out),
            (
                "Positive turns clockwise, negative turns left",
                x + 22,
                y + 59,
            ),
            false,
        );
        let (_, s, replace) = self.transform.field.as_ref().unwrap();
        ui::pad(v, out, [x + 22, y + 78, x + 190, y + 118], *replace);
        ui::label(e, (v, out), (&format!("{s}|"), x + 34, y + 104), true);
        ui::label(e, (v, out), ("degrees", x + 204, y + 104), false);
        let msg = if angle_value(s).is_ok() {
            "Enter applies    /    Esc cancels"
        } else {
            "Enter an angle from -3600 to 3600"
        };
        ui::label(e, (v, out), (msg, x + 22, y + 146), false);
        for (label, l, r) in BUTTONS {
            ui::pad(v, out, [x + l, y + 166, x + r, y + 201], label == "Apply");
            ui::label(e, (v, out), (label, x + l + 16, y + 189), false);
        }
    }
}
fn angle_value(s: &str) -> R<i64> {
    let n = s.parse::<f64>().map_err(|_| "Enter an angle")?;
    if !n.is_finite() || n.abs() > 3600. {
        return Err("Angle outside range".into());
    }
    Ok((n * 10.).round() as i64)
}
impl App<'_> {
    pub(super) fn rotation_key(&mut self, key: &K, text: Option<&str>) -> R<()> {
        let t = &mut self.book.as_mut().unwrap().transform;
        let (_, s, replace) = t.field.as_mut().unwrap();
        if key == &K::Named(N::Enter) && angle_value(s).is_err() {
            return Ok(());
        }
        match key.as_ref() {
            K::Named(N::Escape) => {}
            K::Named(N::Enter) => {
                let n = angle_value(s)?;
                self.apply_transform(Edit::Field(4, n))?;
            }
            K::Named(N::Delete | N::Backspace) => {
                s.truncate(usize::from(!*replace) * s.len().saturating_sub(1));
                *replace = false;
                return Ok(());
            }
            K::Character("a" | "A") if self.mods.control_key() => {
                *replace = true;
                return Ok(());
            }
            _ => {
                ui::append_number(s, replace, text.unwrap_or_default());
                return Ok(());
            }
        }
        let t = &mut self.book.as_mut().unwrap().transform;
        t.field = None;
        t.dialog = false;
        Ok(())
    }
    fn rotation_click(&mut self) -> R<()> {
        let Some((px, py)) = self.pointer else {
            return Ok(());
        };
        let (l, t) = origin(self.view);
        let (x, y) = (
            px - l,
            py - t + i64::from(bar::MAGAZINE_HEIGHT)
                - (i64::from(bar::MAGAZINE_HEIGHT + bar::FOOT) / 2),
        );
        if (166..201).contains(&y) && (265..350).contains(&x) {
            return self.rotation_key(&K::Named(N::Enter), None);
        }
        if (78..118).contains(&y) && (22..190).contains(&x) {
            self.book
                .as_mut()
                .unwrap()
                .transform
                .field
                .as_mut()
                .unwrap()
                .2 = true;
        }
        if !(0..372).contains(&x)
            || !(0..220).contains(&y)
            || ((166..201).contains(&y) && (170..255).contains(&x))
        {
            self.rotation_key(&K::Named(N::Escape), None)?;
        }
        Ok(())
    }
    pub(crate) fn rotation_event(&mut self, event: &Event) -> R<bool> {
        if !self.book.as_ref().is_some_and(|b| b.transform.dialog) {
            return Ok(false);
        }
        match event {
            Event::CursorMoved { position, .. } => {
                self.pointer = Some((
                    position.x as i64,
                    position.y as i64 - i64::from(bar::MAGAZINE_HEIGHT),
                ))
            }
            Event::MouseInput {
                button: MouseButton::Left,
                state,
                ..
            } if state.is_pressed() => self.rotation_click()?,
            Event::MouseInput {
                button: MouseButton::Right,
                ..
            } => self.rotation_key(&K::Named(N::Escape), None)?,
            Event::KeyboardInput { event, .. } if event.state.is_pressed() => {
                self.rotation_key(&event.logical_key, event.text.as_deref())?
            }
            Event::Focused(false) | Event::Resized(_) => {
                self.rotation_key(&K::Named(N::Escape), None)?;
                return Ok(false);
            }
            Event::ModifiersChanged(_) => return Ok(false),
            Event::KeyboardInput { .. } | Event::MouseWheel { .. } | Event::MouseInput { .. } => {}
            _ => return Ok(false),
        }
        self.redraw();
        Ok(true)
    }
}
