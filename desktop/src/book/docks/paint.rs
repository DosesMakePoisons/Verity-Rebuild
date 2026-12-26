use super::*;
use studio::label;
impl Book<'_> {
    pub(in crate::book) fn draw_docks(
        &self,
        (e, docks): (&Editor, &Workspace),
        target: (View, &mut [u32]),
    ) -> R<()> {
        let (v, out) = target;
        for group in &docks.layout().groups {
            self.panel((e, docks), (v, out), group)?;
        }
        if let Some(d) = &docks.drag
            && d.moved()
        {
            drop_hint(e, (v, out), d);
        }
        Ok(())
    }
    fn panel(
        &self,
        (e, docks): (&Editor, &Workspace),
        (v, out): (View, &mut [u32]),
        g: &Stack,
    ) -> R<()> {
        let a = g.area(v);
        v.rect(out, [a.x - 1, a.y, a.x + a.w + 1, a.y + a.h + 2], 0x9aaeb6);
        v.rect(out, a.rect(), 0xf8fafb);
        if let Some(id) = g.open {
            let body = self.body(id, (e, docks), a)?;
            let height = body.height();
            let source = g.source(v, body.buffer_height());
            let mut pixels = vec![0xf8fafb; (source.size.0 * source.size.1) as usize];
            self.content((e, docks), (source, &mut pixels), &body)?;
            let origin = g.origin(v, docks.scroll[id as usize], body.buffer_height());
            copy((v, out), a, origin, &pixels);
            sheets::paint(self, (e, docks), (v, out), (g, origin, source));
            let scroll = match &body {
                Body::Rows(grid) => grid.scroll(),
                _ => a.y - origin.1,
            };
            scrollbar((v, out), a, scroll, height);
        }
        for (id, tab) in g.tabs(a) {
            tab_label(e, (v, out), tab, (id, g.open == Some(id)));
        }
        Ok(())
    }
    fn content(
        &self,
        (e, docks): (&Editor, &Workspace),
        (v, out): (View, &mut [u32]),
        body: &Body,
    ) -> R<()> {
        let grid = match body {
            Body::Images(list) => {
                assets::paint(self, e, (v, out), list);
                return Ok(());
            }
            Body::Sheets(_) => return studio::navigator(self, (e, docks), (v, out)),
            Body::Inspector => return self.inspector(e, (v, out)),
            Body::Rows(grid) => grid,
        };
        for (rect, text, cmd) in grid.visible() {
            let [x, y, _, _] = rect;
            v.rect(out, rect, [0xf8fafb, 0xe6eef1][usize::from(cmd.is_some())]);
            label(e, (v, out), (text, (x + 5, y + 18)), (14, cmd.is_none()));
        }
        Ok(())
    }
}
fn tab_label(e: &Editor, (v, out): (View, &mut [u32]), a: Area, (id, on): (Panel, bool)) {
    let [l, t, r, b] = a.rect();
    v.rect(
        out,
        [l, t, r - 1, b - 1],
        if on { 0xc8eee6 } else { 0xe1eaee },
    );
    if on {
        v.rect(out, [l, b - 3, r - 1, b], 0x008679);
    }
    let name = id.name();
    let width = e.font.width(
        name,
        11,
        Ink {
            family: 1,
            flags: 1,
            ..Ink::default()
        },
    );
    label(
        e,
        (v, out),
        (name, (l + (a.w - width) / 2, t + a.h / 2 + 5)),
        (13, true),
    );
}
fn copy((v, out): (View, &mut [u32]), a: Area, (x, y): Pt, pixels: &[u32]) {
    let left = x.max(a.x).max(0);
    let stride = a.w.max(COLUMN);
    let right = (x + stride).min(a.x + a.w).min(i64::from(v.size.0));
    if right <= left {
        return;
    }
    for row in a.y + TABS..(a.y + a.h).min(i64::from(v.size.1)) {
        let start = (row * i64::from(v.size.0) + left) as usize;
        let from = ((row - y) * stride + left - x) as usize;
        let n = (right - left) as usize;
        out[start..start + n].copy_from_slice(&pixels[from..from + n]);
    }
}
fn scrollbar((v, out): (View, &mut [u32]), a: Area, scroll: i64, height: i64) {
    if a.h <= TABS || a.h >= height {
        return;
    }
    let x = a.x + a.w - 5;
    let top = a.y + TABS + scroll * (a.h - TABS) / (height - TABS);
    v.rect(
        out,
        [x, top, x + 3, top + (a.h - TABS).pow(2) / (height - TABS)],
        0x7eabb1,
    );
}
fn drop_hint(e: &Editor, (v, out): (View, &mut [u32]), d: &Drag) {
    let (w, h) = (i64::from(v.size.0), i64::from(v.size.1));
    let (x, y) = d.at;
    let (area, name) = match d.destination(v) {
        Left => ([62, 0, 306, h], "Dock left"),
        Right => ([w - COLUMN, 0, w, h], "Dock right"),
        Bottom => ([w / 2 - 122, h - 255, w / 2 + 122, h], "Dock below"),
        Float(_) => ([x - 80, y - 18, x + 80, y + 18], "Float panel"),
    };
    let [l, t, r, b] = area;
    v.rect(out, [l, t, r, t + 36], 0x9ce8d6);
    v.rect(out, [l, t, l + 3, b], 0x008679);
    label(e, (v, out), (name, (l + 14, t + 24)), (15, true));
}
