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
        let items = self.shown_items();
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
        let items = self.shown_items();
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
                self.transform.ids.contains(&it.key) && it.rect != crate::paper::whole_page()
            })
        {
            self.start_drag(prior, p, 0);
        } else {
            self.begin_box(p, target, shift);
        }
    }
    pub(super) fn start_drag(&mut self, items: Vec<Item>, start: Pt, kind: usize) {
        self.transform.drag = Some(Drag {
            page: self.work.doc.pages[self.page].id.clone(),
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
    } else {
        usize::from(x.abs_diff(u) < 9 && y.abs_diff(z) < 9)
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
            let kind = ["Art", "Text"][usize::from(it.key.text())];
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

mod events;
