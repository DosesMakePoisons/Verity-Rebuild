//! Canvas positions stay relative to the editing sheet. Browsing never moves a caret.
use super::*;
use editor::{Mark, draw_marks, mark_near};
use painting::paint_marked;
mod visit;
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
    v.screen(crate::paper::counts().0, 0).0 - v.offset.0
}
type Marks = (bool, bool, Option<Hover>, bool);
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
        self.viewing.browse.unwrap_or(self.page)
    }
    fn row(&self, docks: &Workspace, i: usize) -> usize {
        spread_mode(docks.facing).spread_index(self.work.rank(i))
    }
    fn count(&self, docks: &Workspace) -> usize {
        spread_mode(docks.facing).spread_count(self.work.total())
    }
    fn pages(&self, docks: &Workspace, row: usize) -> (usize, usize) {
        let (first, last) = spread_mode(docks.facing)
            .spread_pages(row, self.work.total())
            .expect("row belongs to the visible page order");
        (self.work.paging.order[first], self.work.paging.order[last])
    }
    fn dx(&self, docks: &Workspace, v: View, i: usize) -> i64 {
        let (a, b) = self.pages(docks, self.row(docks, i));
        let w = width(v);
        if a == b {
            -w / 2
        } else if i == a {
            -w
        } else {
            0
        }
    }
    pub(super) fn centered_x(&self, docks: &Workspace, v: View) -> i64 {
        i64::from(v.size.0) / 2 + self.dx(docks, v, self.page)
    }
    pub(super) fn shift(&self, docks: &Workspace, mut v: View, i: usize) -> View {
        v.offset.0 += self.dx(docks, v, i) - self.dx(docks, v, self.page);
        v.offset.1 += (self.row(docks, i) as i64 - self.row(docks, self.page) as i64) * pitch(v);
        v
    }
    fn nearest_row(&self, docks: &Workspace, v: View, y: i64) -> usize {
        let relative = (y - v.offset.1 + GAP / 2).div_euclid(pitch(v));
        (self.row(docks, self.page) as i64 + relative).clamp(0, self.count(docks) as i64 - 1)
            as usize
    }
    pub(super) fn under(&self, docks: &Workspace, v: View, p: Pt) -> usize {
        let (a, b) = self.pages(docks, self.nearest_row(docks, v, p.1));
        if p.0 < self.shift(docks, v, b).offset.0 {
            a
        } else {
            b
        }
    }
    pub(crate) fn step_page(&self, docks: &Workspace, step: Step) -> usize {
        self.step_from(docks, self.visible_page(), step)
    }
    pub(crate) fn step_from(&self, docks: &Workspace, page: usize, step: Step) -> usize {
        step.destination(
            spread_mode(docks.facing),
            self.work.rank(page),
            self.work.total(),
        )
        .map_or(page, |rank| self.work.paging.order[rank])
    }
    pub(super) fn same_spread(&self, docks: &Workspace, i: usize) -> bool {
        self.row(docks, i) == self.row(docks, self.visible_page())
    }
    pub(super) fn folio(&self, docks: &Workspace) -> String {
        self.folio_for(docks, self.visible_page())
    }
    pub(super) fn folio_for(&self, docks: &Workspace, i: usize) -> String {
        let (a, b) = self.pages(docks, self.row(docks, i));
        if a == b {
            format!("{}  /  {}", self.work.number(a), self.work.total())
        } else {
            format!("{} - {}", self.work.number(a), self.work.number(b))
        }
    }
    pub(crate) fn follow_view(&self, docks: &Workspace, v: &mut View, old: usize) {
        if old == self.page {
            return;
        }
        if self.row(docks, old) == self.row(docks, self.page) {
            v.offset.0 += self.dx(docks, *v, self.page) - self.dx(docks, *v, old);
        } else {
            self.center(docks, v);
        }
    }
    fn horizontal(&self, docks: &Workspace, v: &mut View, x: i64) {
        if !docks.facing {
            return;
        }
        let mid = self.centered_x(docks, *v);
        let inset = if docks.panels_hidden { 0 } else { 306 };
        let range = (width(*v) + inset - i64::from(v.size.0) / 2).max(0);
        v.offset.0 = x.clamp(mid - range, mid + range);
    }
    fn constrain(&mut self, docks: &Workspace, v: &mut View) {
        let room = i64::from(docks.canvas_height(*v)) - v.sheet_height();
        let margin = if room >= 0 { room / 2 } else { 18 };
        let upper = margin + self.row(docks, self.page) as i64 * pitch(*v);
        let lower =
            room - margin - (self.count(docks) - 1 - self.row(docks, self.page)) as i64 * pitch(*v);
        // One row and odd room leave the bottom margin a pixel short. Centre by the top one.
        let lower = lower.min(upper);
        v.offset.1 = v.offset.1.clamp(lower, upper);
        let row = self.nearest_row(docks, *v, i64::from(docks.canvas_height(*v)) / 2);
        self.viewing.browse = Some(if row == self.row(docks, self.page) {
            self.page
        } else {
            self.pages(docks, row).0
        });
    }
    pub(super) fn paint_stack(
        &self,
        (e, docks): (&Editor, &Workspace),
        (v, out): (View, &mut [u32]),
        (active, caret, hover, hide): Marks,
    ) -> R<()> {
        let mut v = v;
        let height = i64::from(docks.canvas_height(v));
        if height < i64::from(v.size.1) {
            out[height as usize * v.size.0 as usize..].fill(0xe0e3e7);
        }
        v.size.1 = height as u32;
        let width = v.size.0 as usize;
        let first = self.nearest_row(docks, v, 0);
        let last = self.nearest_row(docks, v, height - 1);
        let mut drawn = vec![];
        for i in first..=last {
            let mut slice = self.shift(docks, v, self.pages(docks, i).0);
            let (start, end) = strip(slice, i, self.count(docks));
            slice.offset.1 -= start;
            slice.size.1 = (end - start) as u32;
            let pixels = &mut out[start as usize * width..end as usize * width];
            let found = self.paint_row(
                (e, docks),
                (slice, pixels, i),
                Some((active, caret, hover, hide)),
            )?;
            drawn.extend(found.into_iter().map(|mark| mark.lowered(start)));
        }
        e.paint_sentence((v, out), hover.and_then(|h| h.mark));
        let over = hover.filter(|h| h.mark.is_none());
        if let Some(i) = over.and_then(|h| mark_near(&drawn, v, h.at)) {
            e.label_mark((v, out), &drawn[i]);
        }
        self.viewing.marks.replace(drawn);
        Ok(())
    }
    /// The mark under the pointer among those last drawn for the other stories.
    pub(crate) fn drawn_mark(&self, docks: &Workspace, mut v: View, at: Pt) -> Option<usize> {
        v.size.1 = docks.canvas_height(v);
        mark_near(&self.viewing.marks.borrow(), v, at)
    }
    pub(super) fn proof_sheet(
        &self,
        (e, docks): (&Editor, &Workspace),
        (mut v, out): (View, &mut [u32]),
        i: usize,
    ) -> R<()> {
        self.guard_publication()?;
        let row = self.row(docks, i);
        v = self.proof_origin(docks, v, i).0;
        self.paint_row((e, docks), (v, out, row), None).map(drop)
    }
    pub(super) fn proof_origin(
        &self,
        docks: &Workspace,
        mut v: View,
        i: usize,
    ) -> (View, usize, usize) {
        let (a, b) = self.pages(docks, self.row(docks, i));
        if a != b {
            let both = v.size.0.saturating_sub(40) * 100 / (2 * crate::paper::SIZE.0);
            v.scale = v.scale.min(both).max(1);
            v.center_sheet();
            v.offset.0 = i64::from(v.size.0) / 2 - width(v);
        }
        (v, a, b)
    }
    /// Hands back the margin marks it drew for the stories that are not being edited.
    fn paint_row(
        &self,
        (e, docks): (&Editor, &Workspace),
        (mut v, out, row): (View, &mut [u32], usize),
        marks: Option<Marks>,
    ) -> R<Vec<Mark>> {
        let (a, b) = self.pages(docks, row);
        let mut drawn = self.sheet(e, (v, out, a), marks)?;
        if a == b {
            return Ok(drawn);
        }
        v.offset.0 += width(v);
        let stride = v.size.0 as usize;
        let spine = v.offset.0.clamp(0, i64::from(v.size.0)) as usize;
        if spine == 0 {
            return self.sheet(e, (v, out, b), marks);
        }
        if spine == stride {
            return Ok(drawn);
        }
        let mut right = vec![0; out.len()];
        // The left sheet covers a dot that stands wholly across the spine, so nothing is there
        // to point at.
        let beside = self.sheet(e, (v, &mut right, b), marks)?;
        drawn.extend(beside.into_iter().filter(|mark| mark.passes(spine as i64)));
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
        Ok(drawn)
    }
    fn sheet(
        &self,
        e: &Editor,
        (v, out, i): (View, &mut [u32], usize),
        marks: Option<Marks>,
    ) -> R<Vec<Mark>> {
        let Some((active, caret, hover, hide)) = marks else {
            paint_page(self, e, (v, out), (i, None, true))?;
            return Ok(vec![]);
        };
        // A sliver of the gutter needs only the paper shadow.
        if i != self.page
            && (v.offset.1 >= i64::from(v.size.1) || v.offset.1 + v.sheet_height() <= 0)
        {
            v.paper(out)?;
            return Ok(vec![]);
        }
        let selecting = self.transform.enabled;
        let editing = (i == self.page && !selecting).then_some((active, caret));
        let mut others = paint_marked(self, e, (v, out), (i, editing, false))?;
        if hide || selecting {
            others.clear();
        }
        // The guides go on last, so they look the same whatever stands beside them.
        draw_marks((v, out), &others);
        if editing.is_some() {
            self.frame_guides(e, (v, out), (hide, hover.and_then(|h| h.frame)))?;
        } else if i == self.page {
            self.overlay(v, out);
        }
        Ok(others)
    }
}
impl App<'_> {
    pub(crate) fn canvas_pan(&mut self, (dx, dy): Pt) {
        let x = self.view.offset.0.saturating_add(dx);
        let old = self.view.offset.1;
        self.view.pan(dx, dy);
        if let Some(b) = &mut self.book {
            b.horizontal(&self.docks, &mut self.view, x);
            self.view.offset.1 = old.saturating_add(dy);
            b.constrain(&self.docks, &mut self.view);
        }
    }
    pub(crate) fn canvas_resize(&mut self, size: (u32, u32)) {
        let old = self.view;
        if let Some(b) = &self.book
            && b.viewing.browse.is_none()
            && size.0 > 0
            && size.1 > 0
            && old.offset == b.fitted(&self.docks, old.size).offset
            && old.scale == b.fitted(&self.docks, old.size).scale
        {
            self.view = b.fitted(&self.docks, size);
            return;
        }
        self.view.resize(size);
        if let Some(b) = &self.book {
            b.horizontal(
                &self.docks,
                &mut self.view,
                old.offset.0 + (i64::from(size.0) - i64::from(old.size.0)) / 2,
            );
        }
        if let Some(b) = &mut self.book
            && b.viewing.browse.is_some()
        {
            self.view.offset.1 = old.offset.1
                + (i64::from(self.docks.canvas_height(self.view))
                    - i64::from(self.docks.canvas_height(old)))
                    / 2;
            b.constrain(&self.docks, &mut self.view);
        }
    }
    fn spread_zoom(&mut self, old: View, p: Pt) {
        let Some(b) = self.book.as_ref().filter(|_| self.docks.facing) else {
            return;
        };
        let x = p.0 - (p.0 - old.offset.0) * i64::from(self.view.scale) / i64::from(old.scale);
        b.horizontal(&self.docks, &mut self.view, x);
    }
    pub(crate) fn canvas_zoom(&mut self, p: Pt, up: bool) {
        let old = self.view;
        self.view.zoom(p, up);
        self.spread_zoom(old, p);
        if let Some(b) = &mut self.book {
            let i = b.under(&self.docks, old, p);
            let y = b.shift(&self.docks, old, i).offset.1;
            let delta = (p.1 - y) * i64::from(self.view.scale) / i64::from(old.scale);
            self.view.offset.1 = p.1 - delta
                + (b.row(&self.docks, b.page) as i64 - b.row(&self.docks, i) as i64)
                    * pitch(self.view);
            b.constrain(&self.docks, &mut self.view);
        }
    }
    pub(crate) fn on_sheet(&self, p: Pt) -> bool {
        let v = self.book.as_ref().map_or(self.view, |b| {
            b.shift(&self.docks, self.view, b.under(&self.docks, self.view, p))
        });
        v.pixel(p).is_some()
    }
    pub(crate) fn activate_sheet(&mut self, p: Pt) -> R<()> {
        let Some(b) = &self.book else { return Ok(()) };
        if self.on_sheet(p) {
            self.activate_number(b.under(&self.docks, self.view, p))?;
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
        let page = b.step_page(&self.docks, step);
        if page == b.visible_page() {
            return Ok(());
        }
        self.visit(page)
    }
    pub(crate) fn reveal_editor(&mut self) {
        if let Some(b) = &mut self.book
            && b.visible_page() != b.page
        {
            b.viewing.browse = None;
            b.center(&self.docks, &mut self.view);
        }
    }
}
