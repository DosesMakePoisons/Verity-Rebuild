//! Publishing controls share the page renderer with the canvas and proof export.
use super::*;
use crate::font::COLORS;
use std::cell::RefCell;
pub(super) type Previews = RefCell<Vec<Option<(Page, Vec<u32>)>>>;
const PANEL: i64 = 244;
const TW: usize = 77;
const TH: usize = 101;
pub(super) fn tile(i: usize, v: View, facing: bool, count: usize) -> (i64, i64, i64, i64) {
    if facing {
        let step = ((i64::from(v.size.1) - 88) / 5).min(114);
        let h = (step - 31).min(84);
        let w = h * 77 / 101;
        let x = match i {
            _ if i == 0 || i + 1 == count && count.is_multiple_of(2) => 153 - w / 2,
            _ if i % 2 == 1 => 150 - w,
            _ => 156,
        };
        return (x, 88 + i.div_ceil(2) as i64 * step, w, h);
    }
    let pitch = ((i64::from(v.size.1) - 88) / 4).min(114);
    let h = (pitch - 31).min(84);
    let w = h * 77 / 101;
    (
        65 + (i % 2) as i64 * 76 + (76 - w) / 2 + 12,
        88 + (i / 2) as i64 * pitch,
        w,
        h,
    )
}
fn chip(x: i64, i: usize) -> (i64, i64) {
    (x + 20 + (i % 4) as i64 * 52, 236 + (i / 4) as i64 * 34)
}
fn inside((x, y): (i64, i64), (l, t): (i64, i64), w: i64, h: i64) -> bool {
    (l..l + w).contains(&x) && (t..t + h).contains(&y)
}
pub(super) fn label(
    e: &Editor,
    (v, out): (View, &mut [u32]),
    (s, at): (&str, (i64, i64)),
    (size, strong): (i64, bool),
) {
    e.font.label(
        (v, out),
        (s, at),
        (
            (size - 2).max(11),
            Ink {
                family: 1,
                flags: u8::from(strong),
                color: if strong { 10 } else { 1 },
                ..Ink::default()
            },
        ),
    );
}
impl Book<'_> {
    pub(super) fn export_pages(&self, e: &Editor, folder: &Path) -> R<PathBuf> {
        self.check_overflow()?;
        // Check all linked fields before creating a partial PNG set.
        for (i, _) in self
            .doc
            .stories
            .iter()
            .enumerate()
            .filter(|(_, t)| t.frames.iter().any(|f| self.order.contains(&f.page)))
        {
            self.field(i)?;
        }
        let dir = folder.join(format!("Verity-{}", uid()));
        ok(fs::create_dir(&dir))?;
        let v = View {
            size: (1280, 1680),
            scale: 200,
            offset: (0, 0),
            paper_size: (640, 840),
        };
        let mut out = vec![0; 1280 * 1680];
        for i in 0..self.total() {
            paint_page(self, e, (v, &mut out), (self.order[i], None, true))?;
            let pixels: Vec<u8> = out
                .iter()
                .flat_map(|p| [(p >> 16) as u8, (p >> 8) as u8, *p as u8])
                .collect();
            ok(image::save_buffer(
                dir.join(format!("page-{:02}.png", i + 1)),
                &pixels,
                1280,
                1680,
                image::ColorType::Rgb8,
            ))?;
        }
        Ok(dir)
    }
    pub(crate) fn studio(&self, e: &Editor, canvas: View, out: &mut [u32]) -> R<()> {
        if self.panels_hidden || canvas.size.0 < 1090 {
            return Ok(());
        }
        let v = View {
            scale: 100,
            offset: (0, 0),
            ..canvas
        };
        rail(
            e,
            (v, out),
            self.transform.enabled.then_some(self.transform.tool),
        );
        self.draw_docks(e, (v, out))
    }
    pub(super) fn inspector(&self, e: &Editor, (v, out): (View, &mut [u32])) -> R<()> {
        let width = i64::from(v.size.0);
        let height = i64::from(v.size.1);
        let x = width - PANEL;
        v.rect(out, [x, 0, width, height], 0xf8fafb);
        if self.transform.enabled {
            self.transform_panel(e, (v, out), x);
            return Ok(());
        }
        let object = self.selected.map(|i| &self.doc.pages[self.page].objects[i]);
        let t = &self.doc.stories[self.active];
        let f = t
            .frames
            .iter()
            .find(|r| r.page == self.page)
            .ok_or("No frame on page")?;
        let [l, top, w, h] = object.map_or(f.rect, |o| o.rect);
        let image = object.is_some_and(|o| o.asset.is_some());
        let heading = if image {
            "Image"
        } else if object.is_some() {
            "Shape"
        } else {
            "Text frame"
        };
        label(e, (v, out), (heading, (x + 20, 33)), (19, true));
        v.rect(out, [x + 18, 47, width - 18, 48], 0xdbe3e6);
        for (n, (name, value)) in [("X", l), ("Y", top), ("W", w), ("H", h)]
            .into_iter()
            .enumerate()
        {
            let a = x + 20 + (n % 2) as i64 * 105;
            let b = 82 + (n / 2) as i64 * 36;
            v.rect(out, [a - 5, b - 21, a + 92, b + 9], 0xe9eff2);
            label(e, (v, out), (name, (a, b)), (13, false));
            label(e, (v, out), (&value.to_string(), (a + 28, b)), (16, true));
        }
        let details = description(self, object, t);
        label(e, (v, out), (&details, (x + 20, 155)), (14, false));
        v.rect(out, [x + 18, 178, width - 18, 179], 0xdbe3e6);
        if image {
            image_controls(e, (v, out), x, object.is_some_and(|o| o.fit));
        } else {
            colour_controls(e, (v, out), x, object)?;
        }
        if height < 440 {
            return Ok(());
        }
        v.rect(out, [x + 18, 390, width - 18, 391], 0xdbe3e6);
        label(e, (v, out), ("Page colour", (x + 20, 426)), (15, true));
        v.rect(out, [x + 173, 406, x + 221, 432], 0xbccbd0);
        v.rect(
            out,
            [x + 174, 407, x + 220, 431],
            self.doc.pages[self.page].paper,
        );
        if height < 535 {
            return Ok(());
        }
        v.rect(out, [x + 20, 462, width - 20, 502], 0xcbeee7);
        label(
            e,
            (v, out),
            (&format!("Export all {} pages", self.total()), (x + 56, 487)),
            (15, true),
        );
        label(
            e,
            (v, out),
            ("PNG   ·   1280 × 1680 px", (x + 45, 526)),
            (13, false),
        );
        if v.size.1 >= 602 {
            art_buttons(self, e, (v, out), x);
        }
        Ok(())
    }
}
impl App<'_> {
    pub(crate) fn studio_click(&mut self) -> R<bool> {
        let (Some(b), Some(p)) = (&mut self.book, self.pointer) else {
            return Ok(false);
        };
        if b.panels_hidden || self.view.size.0 < 1090 {
            return Ok(false);
        }
        if self.dock_click(p)? {
            return Ok(true);
        }
        if p.0 < 62 {
            return self.rail_click(p.1);
        }
        Ok(p.1 >= i64::from(self.book.as_ref().unwrap().canvas_height(self.view)))
    }
    pub(super) fn inspect_click(&mut self, p: (i64, i64)) -> R<bool> {
        let b = self.book.as_mut().unwrap();
        let x = 0;
        if b.transform.enabled {
            return Ok(true);
        }
        if let Some(i) = inspector_field(p, x) {
            self.enter_select();
            self.choose_field(i);
            return Ok(true);
        }
        if let Some(n) = (0..2).find(|n| inside(p, (x + 20 + n * 104, 552), 98, 34)) {
            b.object_history(&mut self.editor, n == 1)?;
            self.refresh("Artwork history");
            return Ok(true);
        }
        if inside(p, (x + 20, 462), 204, 40) {
            self.execute(workspace::Do::Command(18))?;
            return Ok(true);
        }
        if inside(p, (x + 20, 400), 204, 40) {
            set_paper(b)?;
        } else if let Some(i) = b.selected
            && b.doc.pages[b.page].objects[i].asset.is_some()
            && let Some(n) = (0..2).find(|n| inside(p, (x + 20 + n * 104, 236), 98, 34))
            && b.doc.pages[b.page].objects[i].fit != (n == 0)
        {
            self.execute(workspace::Do::Command(6))?;
            return Ok(true);
        } else if let Some(n) = (0..COLORS.len()).find(|i| inside(p, chip(x, *i), 44, 26)) {
            self.apply_swatch(n)?;
        }
        self.refresh("Publishing");
        Ok(true)
    }
}
pub(super) fn navigator(book: &Book, e: &Editor, (v, out): (View, &mut [u32])) -> R<()> {
    let height = i64::from(v.size.1);
    v.rect(out, [62, 0, PANEL, height], 0xf8fafb);
    label(e, (v, out), ("Pages", (78, 33)), (19, true));
    label(e, (v, out), (&book.folio(), (183, 32)), (14, false));
    v.rect(out, [78, 47, PANEL - 18, 48], 0xdbe3e6);
    let mut cache = book.previews.borrow_mut();
    for (rank, &i) in book.order.iter().enumerate() {
        let entry = &mut cache[i];
        let page = &book.doc.pages[i];
        if entry.as_ref().is_none_or(|(p, _)| p != page) {
            let mut pixels = vec![0; TW * TH];
            let small = View {
                size: (TW as u32, TH as u32),
                scale: 12,
                ..v
            };
            book.render_page(e, (small, &mut pixels), (i, None))?;
            *entry = Some((page.clone(), pixels));
        }
        draw_tile(
            e,
            (v, out),
            (rank, book.same_spread(i), book.facing, book.total()),
            &entry.as_ref().ok_or("Missing thumbnail")?.1,
        );
        mark_current(book, (v, out), rank);
    }
    Ok(())
}
fn description(book: &Book, object: Option<&Object>, t: &Text) -> String {
    if let Some(o) = object {
        if let Some(info) = book.info(o) {
            format!(
                "{} × {} px   /   {:.0} ppi",
                info.size.0,
                info.size.1,
                info.ppi(o)
            )
        } else {
            o.kind.clone()
        }
    } else {
        let words: usize = t
            .paragraphs
            .iter()
            .map(|p| p.text.split_whitespace().count())
            .sum();
        format!(
            "{words} words   ·   {} {}",
            t.frames.len(),
            if t.frames.len() == 1 {
                "frame"
            } else {
                "linked frames"
            }
        )
    }
}
fn image_controls(e: &Editor, (v, out): (View, &mut [u32]), x: i64, fit: bool) {
    label(e, (v, out), ("Image placement", (x + 20, 212)), (16, true));
    for (i, name) in ["Fit", "Fill"].iter().enumerate() {
        let a = x + 20 + i as i64 * 104;
        v.rect(
            out,
            [a, 236, a + 98, 270],
            if fit == (i == 0) { 0xbce8df } else { 0xe5ebef },
        );
        label(e, (v, out), (name, (a + 36, 258)), (14, true));
    }
    label(
        e,
        (v, out),
        ("Fit keeps the whole picture.", (x + 20, 302)),
        (14, false),
    );
    label(
        e,
        (v, out),
        ("Fill crops to the frame.", (x + 20, 326)),
        (14, false),
    );
}
fn colour_controls(
    e: &Editor,
    (v, out): (View, &mut [u32]),
    x: i64,
    object: Option<&Object>,
) -> R<()> {
    let color = if let Some(o) = object {
        o.color
    } else {
        COLORS[e.state()?.0.color as usize]
    };
    label(
        e,
        (v, out),
        (
            if object.is_some() {
                "Fill colour"
            } else {
                "Text colour"
            },
            (x + 20, 212),
        ),
        (16, true),
    );
    label(
        e,
        (v, out),
        (&format!("#{color:06X}"), (x + 152, 212)),
        (13, false),
    );
    for (i, c) in COLORS.iter().enumerate() {
        let (a, b) = chip(x, i);
        if *c == color {
            v.rect(out, [a - 3, b - 3, a + 47, b + 29], 0x00786d);
            v.rect(out, [a - 1, b - 1, a + 45, b + 27], 0xffffff);
        }
        v.rect(out, [a, b, a + 44, b + 26], *c);
    }
    Ok(())
}
fn art_buttons(book: &Book, e: &Editor, (v, out): (View, &mut [u32]), x: i64) {
    for (i, name) in ["Undo artwork", "Redo artwork"].iter().enumerate() {
        let a = x + 20 + i as i64 * 104;
        let enabled = book.art.available(i == 1);
        v.rect(
            out,
            [a, 552, a + 98, 586],
            if enabled { 0xcbeee7 } else { 0xe5ebef },
        );
        label(e, (v, out), (name, (a + 7, 574)), (13, enabled));
    }
}
pub(super) fn tile_hit(i: usize, p: (i64, i64), v: View, (facing, count): (bool, usize)) -> bool {
    let (x, y, w, h) = tile(i, v, facing, count);
    inside(p, (x - 5, y - 6), w + 10, h + 26)
}
fn draw_tile(
    e: &Editor,
    (v, out): (View, &mut [u32]),
    (i, on, facing, count): (usize, bool, bool, usize),
    pixels: &[u32],
) {
    let (x, y, w, h) = tile(i, v, facing, count);
    if on {
        v.rect(out, [x - 5, y - 5, x + w + 5, y + h + 21], 0xd6f1eb);
    }
    let n = if on { 2 } else { 1 };
    v.rect(
        out,
        [x - n, y - n, x + w + n, y + h + n],
        if on { 0x00786d } else { 0xcbd4d8 },
    );
    for r in 0..h {
        let at = ((y + r) * i64::from(v.size.0) + x) as usize;
        for c in 0..w {
            out[at + c as usize] =
                pixels[(r * TH as i64 / h) as usize * TW + (c * TW as i64 / w) as usize];
        }
    }
    label(
        e,
        (v, out),
        (&format!("{:02}", i + 1), (x + w / 2 - 7, y + h + 15)),
        (12, on),
    );
}
fn set_paper(b: &mut Book) -> R<()> {
    let s = dialog("color")?;
    if !s.is_empty() {
        b.doc.pages[b.page].paper = ok(s.parse())?;
    }
    Ok(())
}
impl App<'_> {
    fn apply_swatch(&mut self, n: usize) -> R<()> {
        let Some(b) = &mut self.book else {
            return Ok(());
        };
        if let Some(i) = b.selected
            && b.doc.pages[b.page].objects[i].asset.is_none()
        {
            b.doc.pages[b.page].objects[i].color = COLORS[n];
        } else if b.selected.is_none() {
            self.tool(Tool::Set(Format::Color(n as u8)))?;
        }
        Ok(())
    }
}

const TOOLS: [(&str, Mode); 5] = [
    ("Type", Mode::Text),
    ("Move", Mode::Grab),
    ("Resize", Mode::Extend),
    ("Lines", Mode::Gap),
    ("Leading", Mode::Paragraph),
];
fn rail(e: &Editor, (v, out): (View, &mut [u32]), mode: Option<transform::Pick>) {
    let select = mode.is_some();
    v.rect(out, [0, 0, 62, i64::from(v.size.1)], 0xe6edef);
    selection_tools(e, (v, out), mode);
    for (i, (name, mode)) in TOOLS.iter().enumerate() {
        let t = i as i64 * 62 + 7;
        let on = !select && e.tools.mode == *mode;
        if on {
            v.rect(out, [5, t, 57, t + 57], 0xb4e5da);
            v.rect(out, [0, t, 3, t + 57], 0x008679);
        }
        icon(v, out, t, *mode);
        label(
            e,
            (v, out),
            (
                name,
                (
                    31 - e.font.width(
                        name,
                        12,
                        Ink {
                            family: 1,
                            flags: u8::from(on),
                            ..Ink::default()
                        },
                    ) / 2,
                    t + 49,
                ),
            ),
            (12, on),
        );
    }
}
fn icon(v: View, out: &mut [u32], y: i64, m: Mode) {
    let rects: &[[i64; 4]] = match m {
        Mode::Text => &[
            [21, 11, 41, 14],
            [30, 14, 33, 31],
            [26, 30, 37, 32],
            [21, 14, 23, 18],
            [39, 14, 41, 18],
        ],
        Mode::Grab => &[
            [30, 10, 32, 33],
            [20, 20, 42, 22],
            [27, 12, 35, 14],
            [27, 29, 35, 31],
            [22, 17, 24, 25],
            [38, 17, 40, 25],
        ],
        Mode::Extend => &[
            [20, 12, 42, 14],
            [20, 29, 42, 31],
            [20, 13, 22, 30],
            [40, 13, 42, 30],
            [18, 10, 24, 16],
            [38, 27, 44, 33],
        ],
        Mode::Gap => &[
            [20, 11, 42, 13],
            [20, 30, 42, 32],
            [30, 16, 32, 27],
            [27, 16, 35, 18],
            [27, 25, 35, 27],
        ],
        Mode::Paragraph => &[
            [20, 11, 42, 13],
            [20, 16, 37, 18],
            [20, 25, 42, 27],
            [20, 30, 34, 32],
        ],
    };
    for &[l, t, r, b] in rects {
        v.rect(out, [l, t + y, r, b + y], 0x18434a);
    }
}
impl App<'_> {
    fn rail_click(&mut self, y: i64) -> R<bool> {
        if let Some((_, cmd)) = insert::TOOLS.get((y - 515).div_euclid(36) as usize) {
            self.execute(*cmd)?;
            return Ok(true);
        }
        if let Some((_, cmd)) = INSERT.get((y - 443).div_euclid(36) as usize) {
            self.execute(workspace::Do::Command(*cmd))?;
            return Ok(true);
        }
        if let Some(tool) = rail_pick(y) {
            self.execute(workspace::Do::Pick(tool))?;
            return Ok(true);
        }
        if let Some((_, mode)) = TOOLS.get((y - 7).div_euclid(62) as usize) {
            self.execute(workspace::Do::Tool(Tool::Mode(*mode)))?;
            self.refresh("Frame tools");
        }
        Ok(true)
    }
}

fn inspector_field(p: (i64, i64), x: i64) -> Option<usize> {
    (0..4).find(|&i| {
        inside(
            p,
            (x + 15 + (i % 2) as i64 * 105, 61 + (i / 2) as i64 * 36),
            97,
            30,
        )
    })
}

const SELECT_TOOLS: [(transform::Pick, &str); 3] = [
    (transform::Pick::Select, "Select"),
    (transform::Pick::Box, "Box"),
    (transform::Pick::Rotate, "Rotate"),
];
fn rail_pick(y: i64) -> Option<transform::Pick> {
    let i = (y - 321).div_euclid(36) as usize;
    SELECT_TOOLS.get(i).map(|t| t.0)
}
const INSERT: [(&str, usize); 2] = [("+ Text", 3), ("+ Image", 4)];
fn selection_tools(e: &Editor, (v, out): (View, &mut [u32]), mode: Option<transform::Pick>) {
    for (i, name) in INSERT
        .iter()
        .map(|(s, _)| s)
        .chain(insert::TOOLS.iter().map(|(s, _)| s))
        .enumerate()
    {
        let y = 443 + 36 * i as i64;
        v.rect(out, [4, y, 58, y + 33], 0xc8eee6);
        label(e, (v, out), (name, (8, y + 21)), (12, true));
    }
    for (i, (tool, name)) in SELECT_TOOLS.into_iter().enumerate() {
        let t = 321 + i as i64 * 36;
        let active = Some(tool) == mode;
        v.rect(
            out,
            [4, t, 58, t + 33],
            if active { 0xa5ead8 } else { 0xd2e0e5 },
        );
        let x = 31
            - e.font.width(
                name,
                13,
                Ink {
                    family: 1,
                    flags: 1,
                    ..Ink::default()
                },
            ) / 2;
        label(e, (v, out), (name, (x, t + 22)), (13, true));
    }
}

fn mark_current(b: &Book, (v, out): (View, &mut [u32]), rank: usize) {
    if b.order[rank] != b.visible_page() {
        return;
    }
    let (x, y, w, h) = tile(rank, v, b.facing, b.total());
    v.rect(out, [x + 4, y + h + 6, x + 9, y + h + 12], 0x00786d);
    v.rect(out, [x - 2, y - 4, x + w + 2, y], 0x00786d);
}
