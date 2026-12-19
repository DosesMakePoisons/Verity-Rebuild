//! Canvas positions stay relative to the editing sheet. Browsing never moves a caret.
use super::*;
use verity_studio::pages::commands::Step;
type Pt = (i64, i64);
const GAP: i64 = 36;
use verity_document::Facing;
// Existing publications carry one view toggle. Resolve it at the desktop boundary.
pub(super) fn spread_mode(facing: bool) -> Facing {
    if facing {
        Facing::FirstRight
    } else {
        Facing::Single
    }
}
fn pitch(v: View) -> i64 {
    v.sheet_height() + GAP
}
fn width(v: View) -> i64 {
    v.screen(640, 0).0 - v.offset.0
}
type Marks = (bool, bool, Option<usize>, bool);
// Split the gutter halfway, leaving each sheet enough room for its shadow.
fn strip(v: View, i: usize, count: usize) -> (i64, i64) {
    let h = i64::from(v.size.1);
    let top = v.offset.1 - GAP / 2;
    let start = if i == 0 { 0 } else { top.max(0) };
    let end = if i + 1 == count {
        h
    } else {
        (top + pitch(v)).min(h)
    };
    (start, end)
}
impl Book<'_> {
    pub(crate) fn visible_page(&self) -> usize {
        self.browse.unwrap_or(self.page)
    }
    fn row(&self, i: usize) -> usize {
        spread_mode(self.facing).spread_index(self.rank(i))
    }
    fn count(&self) -> usize {
        spread_mode(self.facing).spread_count(self.total())
    }
    fn pages(&self, row: usize) -> (usize, usize) {
        let (first, last) = spread_mode(self.facing)
            .spread_pages(row, self.total())
            .expect("row belongs to the visible page order");
        (self.order[first], self.order[last])
    }
    fn dx(&self, v: View, i: usize) -> i64 {
        let (a, b) = self.pages(self.row(i));
        let w = width(v);
        if a == b {
            -w / 2
        } else if i == a {
            -w
        } else {
            0
        }
    }
    pub(super) fn centered_x(&self, v: View) -> i64 {
        i64::from(v.size.0) / 2 + self.dx(v, self.page)
    }
    pub(super) fn shift(&self, mut v: View, i: usize) -> View {
        v.offset.0 += self.dx(v, i) - self.dx(v, self.page);
        v.offset.1 += (self.row(i) as i64 - self.row(self.page) as i64) * pitch(v);
        v
    }
    fn nearest_row(&self, v: View, y: i64) -> usize {
        let relative = (y - v.offset.1 + GAP / 2).div_euclid(pitch(v));
        (self.row(self.page) as i64 + relative).clamp(0, self.count() as i64 - 1) as usize
    }
    pub(super) fn under(&self, v: View, p: Pt) -> usize {
        let (a, b) = self.pages(self.nearest_row(v, p.1));
        if p.0 < self.shift(v, b).offset.0 {
            a
        } else {
            b
        }
    }
    pub(crate) fn step_page(&self, step: Step) -> usize {
        self.step_from(self.visible_page(), step)
    }
    pub(crate) fn step_from(&self, page: usize, step: Step) -> usize {
        step.destination(spread_mode(self.facing), self.rank(page), self.total())
            .map_or(page, |rank| self.order[rank])
    }
    pub(super) fn same_spread(&self, i: usize) -> bool {
        self.row(i) == self.row(self.visible_page())
    }
    pub(super) fn folio(&self) -> String {
        self.folio_for(self.visible_page())
    }
    pub(super) fn folio_for(&self, i: usize) -> String {
        let (a, b) = self.pages(self.row(i));
        if a == b {
            format!("{}  /  {}", self.number(a), self.total())
        } else {
            format!("{} - {}", self.number(a), self.number(b))
        }
    }
    pub(crate) fn follow_view(&self, v: &mut View, old: usize) {
        if old == self.page {
            return;
        }
        if self.row(old) == self.row(self.page) {
            v.offset.0 += self.dx(*v, self.page) - self.dx(*v, old);
        } else {
            self.center(v);
        }
    }
    fn horizontal(&self, v: &mut View, x: i64) {
        if !self.facing {
            return;
        }
        let mid = self.centered_x(*v);
        let inset = if self.panels_hidden { 0 } else { 306 };
        let range = (width(*v) + inset - i64::from(v.size.0) / 2).max(0);
        v.offset.0 = x.clamp(mid - range, mid + range);
    }
    fn constrain(&mut self, v: &mut View) {
        let room = i64::from(self.canvas_height(*v)) - v.sheet_height();
        let margin = if room >= 0 { room / 2 } else { 18 };
        let upper = margin + self.row(self.page) as i64 * pitch(*v);
        let lower = room - margin - (self.count() - 1 - self.row(self.page)) as i64 * pitch(*v);
        // One row and odd room leave the bottom margin a pixel short. Centre by the top one.
        let lower = lower.min(upper);
        v.offset.1 = v.offset.1.clamp(lower, upper);
        let row = self.nearest_row(*v, i64::from(self.canvas_height(*v)) / 2);
        self.browse = Some(if row == self.row(self.page) {
            self.page
        } else {
            self.pages(row).0
        });
    }
    pub(super) fn paint_stack(
        &self,
        e: &Editor,
        (v, out): (View, &mut [u32]),
        (active, caret, hover, hide): (bool, bool, Option<usize>, bool),
    ) -> R<()> {
        let mut v = v;
        let height = i64::from(self.canvas_height(v));
        if height < i64::from(v.size.1) {
            out[height as usize * v.size.0 as usize..].fill(0xe0e3e7);
        }
        v.size.1 = height as u32;
        let width = v.size.0 as usize;
        let first = self.nearest_row(v, 0);
        let last = self.nearest_row(v, height - 1);
        for i in first..=last {
            let mut slice = self.shift(v, self.pages(i).0);
            let (start, end) = strip(slice, i, self.count());
            slice.offset.1 -= start;
            slice.size.1 = (end - start) as u32;
            let pixels = &mut out[start as usize * width..end as usize * width];
            self.paint_row(e, (slice, pixels, i), Some((active, caret, hover, hide)))?;
        }
        Ok(())
    }
    pub(super) fn proof_sheet(
        &self,
        e: &Editor,
        (mut v, out): (View, &mut [u32]),
        i: usize,
    ) -> R<()> {
        let row = self.row(i);
        v = self.proof_origin(v, i).0;
        self.paint_row(e, (v, out, row), None)
    }
    pub(super) fn proof_origin(&self, mut v: View, i: usize) -> (View, usize, usize) {
        let (a, b) = self.pages(self.row(i));
        if a != b {
            v.scale = v.scale.min(v.size.0.saturating_sub(40) * 100 / 1280).max(1);
            v.center_sheet();
            v.offset.0 = i64::from(v.size.0) / 2 - width(v);
        }
        (v, a, b)
    }
    fn paint_row(
        &self,
        e: &Editor,
        (mut v, out, row): (View, &mut [u32], usize),
        marks: Option<Marks>,
    ) -> R<()> {
        let (a, b) = self.pages(row);
        self.sheet(e, (v, out, a), marks)?;
        if a == b {
            return Ok(());
        }
        v.offset.0 += width(v);
        let stride = v.size.0 as usize;
        let spine = v.offset.0.clamp(0, i64::from(v.size.0)) as usize;
        if spine == 0 {
            return self.sheet(e, (v, out, b), marks);
        }
        if spine == stride {
            return Ok(());
        }
        let mut right = vec![0; out.len()];
        self.sheet(e, (v, &mut right, b), marks)?;
        for (dest, src) in out.chunks_mut(stride).zip(right.chunks(stride)) {
            dest[spine..].copy_from_slice(&src[spine..]);
        }
        if marks.is_some() {
            v.rect(
                out,
                [
                    v.offset.0,
                    v.offset.1,
                    v.offset.0 + 1,
                    v.offset.1 + v.sheet_height(),
                ],
                0xbfc7c6,
            );
        }
        Ok(())
    }
    fn sheet(
        &self,
        e: &Editor,
        (v, out, i): (View, &mut [u32], usize),
        marks: Option<Marks>,
    ) -> R<()> {
        let Some((active, caret, hover, hide)) = marks else {
            return paint_page(self, e, (v, out), (i, None, true));
        };
        // A sliver of the gutter needs only the paper shadow.
        if i != self.page
            && (v.offset.1 >= i64::from(v.size.1) || v.offset.1 + v.sheet_height() <= 0)
        {
            return v.paper(out);
        }
        if i != self.page {
            return self.render_page(e, (v, out), (i, None));
        }
        if self.transform.enabled {
            self.render_page(e, (v, out), (i, None))?;
            self.overlay(v, out);
        } else {
            self.paint(e, (v, out), (active, caret))?;
            self.frame_guides(e, (v, out), (hide, hover))?;
        }
        Ok(())
    }
}
impl App<'_> {
    pub(crate) fn canvas_pan(&mut self, (dx, dy): Pt) {
        let x = self.view.offset.0.saturating_add(dx);
        let old = self.view.offset.1;
        self.view.pan(dx, dy);
        if let Some(b) = &mut self.book {
            b.horizontal(&mut self.view, x);
            self.view.offset.1 = old.saturating_add(dy);
            b.constrain(&mut self.view);
        }
    }
    pub(crate) fn canvas_resize(&mut self, size: (u32, u32)) {
        let old = self.view;
        if let Some(b) = &self.book
            && b.browse.is_none()
            && size.0 > 0
            && size.1 > 0
            && old.offset == b.fitted(old.size).offset
            && old.scale == b.fitted(old.size).scale
        {
            self.view = b.fitted(size);
            return;
        }
        self.view.resize(size);
        if let Some(b) = &self.book {
            b.horizontal(
                &mut self.view,
                old.offset.0 + (i64::from(size.0) - i64::from(old.size.0)) / 2,
            );
        }
        if let Some(b) = &mut self.book
            && b.browse.is_some()
        {
            self.view.offset.1 = old.offset.1
                + (i64::from(b.canvas_height(self.view)) - i64::from(b.canvas_height(old))) / 2;
            b.constrain(&mut self.view);
        }
    }
    fn spread_zoom(&mut self, old: View, p: Pt) {
        let Some(b) = self.book.as_ref().filter(|b| b.facing) else {
            return;
        };
        let x = p.0 - (p.0 - old.offset.0) * i64::from(self.view.scale) / i64::from(old.scale);
        b.horizontal(&mut self.view, x);
    }
    pub(crate) fn canvas_zoom(&mut self, p: Pt, up: bool) {
        let old = self.view;
        self.view.zoom(p, up);
        self.spread_zoom(old, p);
        if let Some(b) = &mut self.book {
            let i = b.under(old, p);
            let y = b.shift(old, i).offset.1;
            let delta = (p.1 - y) * i64::from(self.view.scale) / i64::from(old.scale);
            self.view.offset.1 =
                p.1 - delta + (b.row(b.page) as i64 - b.row(i) as i64) * pitch(self.view);
            b.constrain(&mut self.view);
        }
    }
    pub(crate) fn on_sheet(&self, p: Pt) -> bool {
        let v = self
            .book
            .as_ref()
            .map_or(self.view, |b| b.shift(self.view, b.under(self.view, p)));
        v.pixel(p).is_some()
    }
    pub(crate) fn activate_sheet(&mut self, p: Pt) -> R<()> {
        let Some(b) = &self.book else { return Ok(()) };
        if self.on_sheet(p) {
            self.activate_number(b.under(self.view, p))?;
        }
        Ok(())
    }
    pub(crate) fn activate_center(&mut self) -> R<()> {
        if let Some(b) = &self.book {
            self.activate_number(b.visible_page())?;
        }
        Ok(())
    }
    pub(crate) fn navigate(&mut self, step: Step) -> R<()> {
        let b = self.book.as_ref().ok_or("Open a publication")?;
        let page = b.step_page(step);
        if page == b.visible_page() {
            return Ok(());
        }
        self.visit(page)
    }
    pub(crate) fn visit(&mut self, page: usize) -> R<()> {
        let b = self.book.as_mut().ok_or("Publication")?;
        if !b.order.contains(&page) {
            return Err("Contents has changed".into());
        }
        b.go(&mut self.editor, page)?;
        b.center(&mut self.view);
        b.reveal_thumbnail(self.view);
        b.publish(&self.editor)?;
        self.feedback.click = None;
        self.drag = false;
        self.refresh("Page Up / Down");
        Ok(())
    }
    fn activate_number(&mut self, i: usize) -> R<()> {
        let b = self.book.as_mut().unwrap();
        if i == b.page {
            b.browse = None;
            return Ok(());
        }
        let v = b.shift(self.view, i);
        let tool = b.transform.enabled.then_some(b.transform.tool);
        b.go(&mut self.editor, i)?;
        self.view = v;
        self.feedback.click = None;
        if let Some(t) = tool {
            self.enter_select();
            self.pick_tool(t);
        }
        Ok(())
    }
    pub(crate) fn reveal_editor(&mut self) {
        if let Some(b) = &mut self.book
            && b.visible_page() != b.page
        {
            b.browse = None;
            b.center(&mut self.view);
        }
    }
}
