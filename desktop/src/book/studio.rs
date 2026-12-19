//! Publishing controls share the page renderer with the canvas and proof export.
use super::*;
use crate::font::COLORS;
use std::cell::RefCell;
type Preview = (Page, Vec<u32>, fields::Displays);
pub(super) type Previews = RefCell<Vec<Option<Preview>>>;
const PANEL: i64 = 244;
const TW: usize = 77;
const TH: usize = 101;
pub(super) fn tile(i: usize, v: View, facing: bool, count: usize) -> (i64, i64, i64, i64) {
    if facing {
        let step = ((i64::from(v.size.1) - 88) / 5).min(114);
        let h = (step - 31).min(84);
        let w = h * 77 / 101;
        let mode = scroll::spread_mode(facing);
        let row = mode.spread_index(i);
        let x = match mode.spread_pages(row, count) {
            Some((first, last)) if first != last && i == first => 150 - w,
            Some((first, last)) if first != last => 156,
            _ => 153 - w / 2,
        };
        return (x, 88 + row as i64 * step, w, h);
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
        let object = self
            .selected()
            .map(|i| &self.doc.pages[self.page].objects[i]);
        let t = &self.doc.stories[self.active];
        let f = t
            .frames
            .iter()
            .find(|r| r.page == self.page)
            .ok_or("No frame on page")?;
        let [l, top, w, h] = object.map_or(f.rect, |o| o.rect);
        let heading = match object {
            Some(o) if o.picture() => "Image",
            Some(o) if o.insert.is_some() => o.kind.as_str(),
            Some(_) => "Shape",
            None => "Text frame",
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
        match object {
            Some(o) if o.picture() => image_controls(e, (v, out), x, o.fit),
            Some(o) if o.insert.is_some() => label(
                e,
                (v, out),
                (ObjectAction::EditInsert.label(), (x + 20, 212)),
                (16, true),
            ),
            _ => colour_controls(e, (v, out), x, object)?,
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
            self.execute(workspace::Do::Export)?;
            return Ok(true);
        }
        if inside(p, (x + 20, 400), 204, 40) {
            self.execute(workspace::Do::PageColor)?;
        } else if b.selected_picture().is_some()
            && let Some(n) = (0..2).find(|n| inside(p, (x + 20 + n * 104, 236), 98, 34))
        {
            self.execute(workspace::Do::Asset(assets::Action::Fit(n == 0)))?;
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
        if entry.as_ref().is_none_or(|(p, ..)| p != page) {
            let mut pixels = vec![0; TW * TH];
            let small = View {
                size: (TW as u32, TH as u32),
                scale: 12,
                ..v
            };
            book.render_page(e, (small, &mut pixels), (i, None))?;
            *entry = Some((page.clone(), pixels, book.displays(i)));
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
    // A restored issue can outgrow the preview. Clip the destination
    // while sampling at the original tile scale, just like its border.
    let width = i64::from(v.size.0);
    for row in y.max(0)..(y + h).min(i64::from(v.size.1)) {
        let source = ((row - y) * TH as i64 / h) as usize * TW;
        for col in x.max(0)..(x + w).min(width) {
            out[(row * width + col) as usize] =
                pixels[source + ((col - x) * TW as i64 / w) as usize];
        }
    }
    label(
        e,
        (v, out),
        (&format!("{:02}", i + 1), (x + w / 2 - 7, y + h + 15)),
        (12, on),
    );
}
fn mark_current(b: &Book, (v, out): (View, &mut [u32]), rank: usize) {
    if b.order[rank] != b.visible_page() {
        return;
    }
    let (x, y, w, h) = tile(rank, v, b.facing, b.total());
    v.rect(out, [x + 4, y + h + 6, x + 9, y + h + 12], 0x00786d);
    v.rect(out, [x - 2, y - 4, x + w + 2, y], 0x00786d);
}

mod controls;
use controls::{art_buttons, colour_controls, description, image_controls, inspector_field, rail};
