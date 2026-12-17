use super::*;
const FIELDS: [&str; 5] = ["X", "Y", "Width", "Height", "Angle"];
const ALIGN: [&str; 6] = ["Left", "Center X", "Right", "Top", "Center Y", "Bottom"];
pub(super) fn label(
    e: &Editor,
    (v, out): (View, &mut [u32]),
    (text, x, y): (&str, i64, i64),
    on: bool,
) {
    e.font.label(
        (v, out),
        (text, (x, y)),
        (
            12,
            Ink {
                family: 1,
                color: if on { 3 } else { 10 },
                flags: 1,
                ..Ink::default()
            },
        ),
    );
}
pub(super) fn pad(v: View, out: &mut [u32], r: Rect, on: bool) {
    v.rect(out, r, if on { 0xbbeade } else { 0xe4ecee });
}
fn field_value(items: &[Item], i: usize) -> String {
    if items.is_empty() {
        return "-".into();
    }
    if i < 4 {
        return bounds(items)[i].to_string();
    }
    if items.len() == 1 {
        format!("{:.1}", items[0].angle as f64 / 10.)
    } else {
        "0.0".into()
    }
}
fn fields(b: &Book, e: &Editor, (v, out): (View, &mut [u32]), items: &[Item]) {
    let mut names = FIELDS;
    if items.len() > 1 {
        names[4] = "Turn";
    }
    for (i, name) in names.iter().enumerate() {
        let x = 144 + 128 * i as i64;
        let field = b.transform.field.as_ref().filter(|f| f.0 == i);
        let value = field.map_or_else(|| field_value(items, i), |f| format!("{}|", f.1));
        label(e, (v, out), (name, x, 65), false);
        pad(v, out, [x + 49, 46, x + 123, 74], field.is_some());
        label(e, (v, out), (&value, x + 54, 65), field.is_some());
    }
}
impl Book<'_> {
    pub(in crate::book) fn transform_bar(&self, e: &Editor, (v, out): (View, &mut [u32])) {
        let items = self
            .transform
            .drag
            .as_ref()
            .map_or_else(|| self.picked(), |d| d.trial.clone());
        v.rect(
            out,
            [0, 40, i64::from(v.size.0), i64::from(bar::MAGAZINE_HEIGHT)],
            0xf8fafb,
        );
        label(
            e,
            (v, out),
            (&format!("{} selected", items.len()), 17, 65),
            true,
        );
        fields(self, e, (v, out), &items);
        for (i, name) in ["Undo", "Redo", "Done"].iter().enumerate() {
            let x = 800 + i as i64 * 88;
            pad(v, out, [x, 46, x + 82, 74], i == 2);
            label(e, (v, out), (name, x + 17, 65), false);
        }
        let target = if items.len() > 1 {
            "Align group"
        } else {
            "Align to page"
        };
        label(e, (v, out), (target, 17, 105), false);
        for (i, name) in ALIGN.iter().enumerate() {
            let x = 144 + i as i64 * 90;
            pad(v, out, [x, 86, x + 84, 115], false);
            label(e, (v, out), (name, x + 11, 105), false);
        }
        self.pick_buttons(e, (v, out));
    }
    pub(in crate::book) fn overlay(&self, v: View, out: &mut [u32]) {
        let items = self
            .transform
            .drag
            .as_ref()
            .map_or_else(|| self.picked(), |d| d.trial.clone());
        if let Some(d) = &self.transform.marquee {
            d.paint(v, out);
        }
        if items.is_empty() {
            return;
        }
        for it in &items {
            outline((v, out), it.rect, it.angle, 0x008679);
        }
        let r = visual(&items);
        outline((v, out), r, 0, 0x116ad4);
        let [x, y, w, h] = r;
        let (l, t) = knob(v, r);
        v.rect(out, [l - 6, t - 6, l + 6, t + 6], 0xe28a15);
        let (u, z) = v.screen(x + w, y + h);
        v.rect(out, [u - 5, z - 5, u + 5, z + 5], 0x116ad4);
    }
    fn select_at(&mut self, v: View, p: Pt, shift: bool) {
        let prior = self.picked();
        let grip = handle(v, p, visual(&prior));
        if !shift && !prior.is_empty() && self.transform.tool != Pick::Box && grip != 0 {
            self.start_drag(prior, p, grip);
            return;
        }
        let target = self.hit_item(v, p);
        if self.transform.tool == Pick::Rotate && !shift {
            self.rotate_from(p, target, prior);
            return;
        }
        if !shift
            && self.transform.tool != Pick::Box
            && target.as_ref().is_some_and(|it| {
                self.transform.ids.contains(&it.key) && it.rect != [0, 0, 640, 840]
            })
        {
            self.start_drag(prior, p, 0);
        } else {
            self.begin_box(p, target, shift);
        }
    }
    pub(super) fn start_drag(&mut self, items: Vec<Item>, start: Pt, kind: usize) {
        self.transform.drag = Some(Drag {
            axis: 0,
            modal: false,
            start,
            trial: items.clone(),
            origin: items,
            kind,
        });
    }
}
fn knob(v: View, [x, y, w, h]: Rect) -> Pt {
    let (l, t) = v.screen(x + w / 2, y);
    (
        l,
        if t >= 27 {
            t - 19
        } else {
            v.screen(x, y + h).1 + 19
        },
    )
}
fn handle(v: View, (x, y): Pt, r: Rect) -> usize {
    let (l, t) = knob(v, r);
    let (u, z) = v.screen(r[0] + r[2], r[1] + r[3]);
    if x.abs_diff(l) < 10 && y.abs_diff(t) < 10 {
        2
    } else if x.abs_diff(u) < 9 && y.abs_diff(z) < 9 {
        1
    } else {
        0
    }
}
fn drag_op(d: &Drag, v: View, p: Pt) -> Edit {
    let delta = |n: i64| (n as f64 * 100. / v.scale as f64).round() as i64;
    let diff = (
        if d.axis == 2 {
            0
        } else {
            delta(p.0 - d.start.0)
        },
        if d.axis == 1 {
            0
        } else {
            delta(p.1 - d.start.1)
        },
    );
    match d.kind {
        0 => Edit::Move(diff),
        1 => Edit::Size(diff),
        _ => {
            let [x, y, w, h] = visual(&d.origin);
            let (cx, cy) = v.screen(x + w / 2, y + h / 2);
            let angle = |(x, y): Pt| ((y - cy) as f64).atan2((x - cx) as f64);
            Edit::Rotate(((angle(p) - angle(d.start)).to_degrees() * 10.).round() as i32)
        }
    }
}
impl App<'_> {
    pub(crate) fn transforming(&self) -> bool {
        self.book.as_ref().is_some_and(|b| b.transform.enabled)
    }
    pub(crate) fn enter_select(&mut self) {
        let Some(b) = self.book.as_mut() else {
            return;
        };
        let id = b
            .selected
            .take()
            .map(|i| key(&b.doc.pages[b.page].objects[i].id, false))
            .or_else(|| {
                b.doc.stories[b.active]
                    .frames
                    .iter()
                    .find(|f| f.page == b.page)
                    .map(|f| key(&f.id, true))
            });
        b.transform = Session {
            enabled: true,
            ids: id.into_iter().collect(),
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
        if b.transform.marquee.is_some() {
            return self.box_event(event);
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
                let d = b.transform.drag.take().unwrap();
                b.commit_transform(&mut self.editor, d.trial)?;
            }
            Event::Focused(false) | Event::Resized(_) | Event::CursorLeft { .. } => {
                b.transform.drag = None;
                return Ok(false);
            }
            Event::KeyboardInput { event, .. } if event.state.is_pressed() && !event.repeat => {
                self.drag_key(&event.logical_key)?
            }
            Event::MouseInput {
                button: MouseButton::Right,
                ..
            } => b.transform.drag = None,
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
        }
    }
    pub(crate) fn finish_transform_field(&mut self) -> R<()> {
        let Some(b) = &mut self.book else {
            return Ok(());
        };
        let Some((i, s, untouched)) = b.transform.field.take() else {
            return Ok(());
        };
        if untouched {
            return Ok(());
        }
        let mut n = s.parse::<f64>().map_err(|_| "Enter a number")?;
        if !n.is_finite() || n.abs() > 3600. {
            return Err("Value outside transform range".into());
        }
        if i == 4 {
            n *= 10.;
        }
        self.apply_transform(Edit::Field(i, n.round() as i64))
    }
    pub(super) fn apply_transform(&mut self, op: Edit) -> R<()> {
        let b = self.book.as_mut().unwrap();
        let items = candidate(&b.picked(), op)?;
        b.commit_transform(&mut self.editor, items)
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
            K::Named(N::Backspace | N::Delete) => {
                s.pop();
                *replace = false;
            }
            K::Character("a" | "A") if self.mods.control_key() => *replace = true,
            _ => append_number(s, replace, text.unwrap_or_default()),
        }
        Ok(true)
    }
}
pub(super) fn append_number(s: &mut String, replace: &mut bool, text: &str) {
    for c in text
        .chars()
        .filter(|c| c.is_ascii_digit() || matches!(c, '-' | '.'))
    {
        if *replace {
            s.clear();
            *replace = false;
        }
        if s.len() < 7 {
            s.push(c);
        }
    }
}

impl Book<'_> {
    pub(crate) fn leave_select(&mut self) {
        self.transform = Session::default();
    }
    pub(in crate::book) fn transform_panel(
        &self,
        e: &Editor,
        (v, out): (View, &mut [u32]),
        x: i64,
    ) {
        let items = self.picked();
        label(e, (v, out), ("Transform", x + 18, 32), true);
        label(e, (v, out), ("Page units   /   Degrees", x + 18, 61), false);
        label(e, (v, out), ("Edit values above", x + 18, 99), true);
        label(
            e,
            (v, out),
            ("Enter applies   /   Esc cancels", x + 18, 124),
            false,
        );
        label(e, (v, out), ("Selection", x + 18, 177), true);
        for (i, it) in items.iter().take(7).enumerate() {
            let kind = ["Art", "Text"][usize::from(it.text)];
            let s = format!(
                "{}    {} x {}    {:.1} deg",
                kind,
                it.rect[2],
                it.rect[3],
                it.angle as f64 / 10.
            );
            label(e, (v, out), (&s, x + 18, 205 + 26 * i as i64), false);
        }
    }
}

impl Session {
    pub(in crate::book) fn hint(&self) -> &'static str {
        if let Some(d) = &self.drag {
            return match (d.kind, d.axis) {
                (2, _) => "Rotate   /   Esc cancels",
                (_, 1) => "X only   /   X unlocks   /   Enter applies   /   Esc cancels",
                (_, 2) => "Y only   /   Y unlocks   /   Enter applies   /   Esc cancels",
                _ => "X or Y to constrain   /   Enter applies   /   Esc cancels",
            };
        }
        self.tool.hint()
    }
}
impl App<'_> {
    pub(super) fn grab_selection(&mut self, axis: u8) -> R<()> {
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
    fn drag_key(&mut self, k: &K) -> R<()> {
        let b = self.book.as_mut().unwrap();
        let d = b.transform.drag.as_mut().unwrap();
        let axis = match k.as_ref() {
            K::Named(N::Escape) => {
                b.transform.drag = None;
                return Ok(());
            }
            K::Named(N::Enter) => {
                let d = b.transform.drag.take().unwrap();
                return b.commit_transform(&mut self.editor, d.trial);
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
