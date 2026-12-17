//! Drag a box from any point in Box Select, including on top of an existing selection.
use super::*;
#[derive(Clone, Copy, PartialEq, Default)]
pub(in crate::book) enum Pick {
    #[default]
    Select,
    Box,
    Rotate,
}
impl Pick {
    pub(super) const TOOLS: [(Self, &'static str); 3] = [
        (Self::Select, "Select"),
        (Self::Box, "Box Select"),
        (Self::Rotate, "Rotate"),
    ];
    pub(in crate::book) fn hint(self) -> &'static str {
        match self {
            Self::Select => "Shift-click adds   /   G moves   /   X or Y constrains",
            Self::Box => "Drag over frames   /   Shift adds to selection",
            Self::Rotate => "Drag around the center or type an angle",
        }
    }
}
pub(super) struct BoxDrag {
    start: Pt,
    end: Pt,
    prior: Vec<String>,
    add: bool,
    hit: Option<String>,
}
impl BoxDrag {
    fn rect(&self) -> Rect {
        let (x, y) = self.start;
        let (u, v) = self.end;
        [x.min(u), y.min(v), x.max(u), y.max(v)]
    }
    fn moved(&self) -> bool {
        let [x, y, r, b] = self.rect();
        r - x >= 4 || b - y >= 4
    }
    pub(super) fn paint(&self, v: View, out: &mut [u32]) {
        if !self.moved() {
            return;
        }
        let [x, y, r, b] = self.rect();
        let w = v.size.0 as usize;
        for row in y.max(0)..b.min(i64::from(v.size.1)) {
            let start = row as usize * w;
            let left = x.clamp(0, w as i64) as usize;
            let right = r.clamp(0, w as i64) as usize;
            tint(&mut out[start + left..start + right]);
        }
        for rect in [
            [x, y, r, y + 2],
            [x, b - 2, r, b],
            [x, y, x + 2, b],
            [r - 2, y, r, b],
        ] {
            v.rect(out, rect, 0x00786d);
        }
    }
    fn selection(&self, v: View, items: &[Item]) -> Vec<String> {
        let mut ids = if self.add { self.prior.clone() } else { vec![] };
        if !self.moved() {
            toggle(&mut ids, self.hit.as_ref());
            return ids;
        }
        for item in items.iter().filter(|it| overlaps(v, self.rect(), it)) {
            include(&mut ids, &item.key);
        }
        ids
    }
}
fn toggle(ids: &mut Vec<String>, hit: Option<&String>) {
    let Some(id) = hit else {
        return;
    };
    if ids.contains(id) {
        ids.retain(|s| s != id);
    } else {
        ids.push(id.clone());
    }
}
// Separating axes of the marquee and the oriented item. Full-page art is click-only.
fn overlaps(v: View, [l, t, r, b]: Rect, it: &Item) -> bool {
    if !it.text && it.rect == [0, 0, 640, 840] {
        return false;
    }
    let (x, y) = center(it.rect);
    let scale = f64::from(v.scale) / 100.;
    let dx = (l + r) as f64 / 2. - v.offset.0 as f64 - x * scale;
    let dy = (t + b) as f64 / 2. - v.offset.1 as f64 - y * scale;
    let (u, z) = turn((dx, dy), -it.angle);
    let (s, c) = (it.angle as f64 / 10.).to_radians().sin_cos();
    let (w, h) = (
        it.rect[2] as f64 * scale / 2.,
        it.rect[3] as f64 * scale / 2.,
    );
    let (a, d) = ((r - l) as f64 / 2., (b - t) as f64 / 2.);
    dx.abs() <= a + c.abs() * w + s.abs() * h
        && dy.abs() <= d + s.abs() * w + c.abs() * h
        && u.abs() <= w + c.abs() * a + s.abs() * d
        && z.abs() <= h + s.abs() * a + c.abs() * d
}
impl Book<'_> {
    pub(super) fn hit_item(&self, v: View, p: Pt) -> Option<Item> {
        let (x, y) = v.pixel(p)?;
        self.items()
            .into_iter()
            .rev()
            .find(|it| contains(it.rect, it.angle, (x.into(), y.into())))
    }
    pub(super) fn begin_box(&mut self, p: Pt, hit: Option<Item>, add: bool) {
        self.transform.marquee = Some(BoxDrag {
            start: p,
            end: p,
            prior: self.transform.ids.clone(),
            hit: hit.map(|it| it.key),
            add,
        });
    }
    pub(super) fn rotate_from(&mut self, p: Pt, target: Option<Item>, prior: Vec<Item>) {
        if let Some(hit) = target
            && (prior.is_empty() || !self.transform.ids.contains(&hit.key))
        {
            self.transform.ids = vec![hit.key];
        }
        let items = self.picked();
        if !items.is_empty() {
            self.start_drag(items, p, 2);
        }
    }
    pub(super) fn pick_buttons(&self, e: &Editor, (v, out): (View, &mut [u32])) {
        for (i, (tool, name)) in Pick::TOOLS.into_iter().enumerate() {
            let x = 700 + i as i64 * 120;
            let on = self.transform.tool == tool;
            ui::pad(v, out, [x, 86, x + 113, 115], on);
            ui::label(e, (v, out), (name, x + 15, 105), on);
        }
    }
    fn move_box(&mut self, v: View, p: Pt) {
        let items = self.items();
        let d = self.transform.marquee.as_mut().unwrap();
        d.end = p;
        if d.moved() {
            self.selected = None;
            self.transform.enabled = true;
        }
        self.transform.ids = d.selection(v, &items);
    }
}
impl App<'_> {
    pub(in crate::book) fn pick_tool(&mut self, tool: Pick) {
        if !self.transforming() {
            self.enter_select();
        }
        let Some(b) = &mut self.book else {
            return;
        };
        b.transform.tool = tool;
        self.refresh(tool.hint());
    }
    pub(super) fn box_event(&mut self, event: &Event) -> R<bool> {
        let b = self.book.as_mut().unwrap();
        match event {
            Event::CursorMoved { position, .. } => {
                let p = (
                    position.x as i64,
                    position.y as i64 - i64::from(bar::MAGAZINE_HEIGHT),
                );
                self.pointer = Some(p);
                b.move_box(self.view, p);
            }
            Event::MouseInput {
                state,
                button: MouseButton::Left,
                ..
            } if !state.is_pressed() => {
                let d = b.transform.marquee.take().unwrap();
                b.transform.ids = d.selection(self.view, &b.items());
                b.transform.tool = Pick::Select;
            }
            Event::KeyboardInput { event, .. } if event.logical_key == K::Named(N::Escape) => {
                b.transform.ids = b.transform.marquee.take().unwrap().prior
            }
            Event::Focused(false) | Event::CursorLeft { .. } | Event::Resized(_) => {
                b.transform.ids = b.transform.marquee.take().unwrap().prior;
                return Ok(false);
            }
            Event::ModifiersChanged(_) => return Ok(false),
            _ => {}
        }
        self.refresh("Select frames");
        Ok(true)
    }
}
fn tint(row: &mut [u32]) {
    for p in row {
        *p = ((*p & 0xfefefe) >> 1) + 0x557785;
    }
}
fn include(ids: &mut Vec<String>, id: &String) {
    if !ids.contains(id) {
        ids.push(id.clone());
    }
}
impl App<'_> {
    pub(crate) fn empty_drag(&mut self) -> bool {
        let Some(p) = self.pointer else {
            return false;
        };
        let Some(b) = &mut self.book else {
            return false;
        };
        if self.editor.tools.mode != Mode::Text
            || self.editor.tools.edge.is_some()
            || self.editor.hover_frame(self.view, p, true).is_some()
            || self.editor.edge_at(self.view, p).is_some()
            || b.hit_item(self.view, p).is_some()
        {
            return false;
        }
        b.begin_box(p, None, false);
        true
    }
}
