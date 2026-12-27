//! Page-local transformations. Candidate plans must all fit before installing any.
use super::*;
use verity_studio::{Selection, Target, single, toggle};
pub(super) mod context;
pub(super) mod docket;
mod marquee;
mod render;
mod rotate;
mod ui;
pub(super) use marquee::Pick;
pub(super) use render::{outline, rotate_text};
type Rect = [i64; 4];
type Pt = (i64, i64);
#[derive(Clone, Serialize, Deserialize)]
pub(super) struct Change {
    pub(super) id: String,
    before: Rect,
    after: Rect,
}
#[derive(Default)]
pub(super) struct Session {
    pub(super) enabled: bool,
    pub(super) tool: Pick,
    marquee: Option<marquee::BoxDrag>,
    dialog: bool,
    menu: Option<context::Menu>,
    ids: Selection,
    pub(super) field: Option<(usize, String, bool)>,
    pub(super) drag: Option<Drag>,
    pub(super) settlement: crate::editing::gesture::Settlement,
    field_origin: Option<(String, Vec<Item>)>,
    pub(super) uninserted: String,
}
pub(super) struct Drag {
    axis: u8,
    pub(super) modal: bool,
    start: Pt,
    page: String,
    origin: Vec<Item>,
    trial: Vec<Item>,
    kind: usize,
}
#[derive(Clone, PartialEq)]
struct Item {
    key: Target,
    rect: Rect,
    angle: i32,
}
fn angle_key(target: &Target) -> String {
    match target {
        Target::Object(id) => key(id, false),
        Target::Frame(id) => key(id, true),
    }
}
fn object_index(page: &Page, target: &Target) -> Option<usize> {
    let Target::Object(id) = target else {
        return None;
    };
    page.objects.iter().position(|o| o.id == *id)
}
pub(super) fn key(id: &str, text: bool) -> String {
    format!("{}{}", if text { "t/" } else { "a/" }, id)
}
pub(super) fn angle(p: &Page, id: &str, text: bool) -> i32 {
    if p.angles.is_empty() {
        return 0;
    }
    p.angles.get(&key(id, text)).copied().unwrap_or_default()
}
pub(super) fn check_angles(p: &Page) -> R<()> {
    if p.angles.values().any(|a| !(-1800..1800).contains(a)) {
        return Err("Invalid angle".into());
    }
    Ok(())
}
fn turn((x, y): (f64, f64), a: i32) -> (f64, f64) {
    let (s, c) = (f64::from(a) / 10.).to_radians().sin_cos();
    (x * c - y * s, x * s + y * c)
}
fn center([x, y, w, h]: Rect) -> (f64, f64) {
    (x as f64 + w as f64 / 2., y as f64 + h as f64 / 2.)
}
fn normalize(a: i32) -> i32 {
    (a + 1800).rem_euclid(3600) - 1800
}
fn envelope(item: &Item) -> Rect {
    extent(item.rect, item.angle)
}
fn extent(rect: Rect, a: i32) -> Rect {
    let [x, y, w, h] = rect;
    if a == 0 {
        return rect;
    }
    let (s, c) = (f64::from(a) / 10.).to_radians().sin_cos();
    let ex = ((w as f64 * c.abs() + h as f64 * s.abs() - w as f64) / 2. - 1e-9).ceil() as i64;
    let ey = ((w as f64 * s.abs() + h as f64 * c.abs() - h as f64) / 2. - 1e-9).ceil() as i64;
    [x - ex, y - ey, w + 2 * ex, h + 2 * ey]
}
pub(super) fn valid_item(rect: Rect, text: bool, a: i32) -> R<()> {
    let result = valid(rect, text);
    if text || a == 0 || result.is_ok() {
        return result;
    }
    let [x, y, w, h] = rect;
    let (width, height) = crate::paper::counts();
    if !(1..=width).contains(&w)
        || !(1..=height).contains(&h)
        || !(-height..=width + height).contains(&x)
        || !(-height..=height + height).contains(&y)
    {
        return result;
    }
    valid(extent(rect, a), false)
}
fn visual(items: &[Item]) -> Rect {
    union(items.iter().map(envelope))
}
fn bounds(items: &[Item]) -> Rect {
    union(items.iter().map(|it| it.rect))
}
fn union(items: impl Iterator<Item = Rect>) -> Rect {
    let (mut l, mut t) = crate::paper::counts();
    let (mut r, mut b) = (0, 0);
    for [x, y, w, h] in items {
        l = l.min(x);
        t = t.min(y);
        r = r.max(x + w);
        b = b.max(y + h);
    }
    [l, t, (r - l).max(1), (b - t).max(1)]
}
fn valid(rect: Rect, text: bool) -> R<()> {
    let (mw, mh) = if text {
        crate::paper::TEXT_MINIMUM
    } else {
        crate::paper::OTHER_MINIMUM
    };
    if !crate::paper::fits(rect, (mw, mh)) {
        return Err("Frame must fit the page. Minimum text size is 48 x 28.".into());
    }
    Ok(())
}
pub(super) fn local(rect: Rect, a: i32, p: Pt) -> Pt {
    let (x, y) = center(rect);
    let (u, v) = turn((p.0 as f64 - x, p.1 as f64 - y), -a);
    ((x + u).round() as i64, (y + v).round() as i64)
}
pub(super) fn contains(rect: Rect, a: i32, p: Pt) -> bool {
    let (x, y) = local(rect, a, p);
    let [l, t, w, h] = rect;
    (l..l + w).contains(&x) && (t..t + h).contains(&y)
}
#[derive(Clone, Copy)]
enum Edit {
    Field(usize, i64),
    Move(Pt),
    Size(Pt),
    Straighten,
    Rotate(i32),
    Align(usize),
}
impl Book<'_> {
    fn items(&self) -> Vec<Item> {
        let p = &self.work.doc.pages[self.page];
        let artwork = |o: &Object| Item {
            key: Target::Object(o.id.clone()),
            angle: angle(p, &o.id, false),
            rect: o.rect,
        };
        let frames = self
            .work
            .doc
            .stories
            .iter()
            .flat_map(|t| &t.frames)
            .filter(|f| f.page == self.page)
            .map(|f| Item {
                key: Target::Frame(f.id.clone()),
                angle: angle(p, &f.id, true),
                rect: f.rect,
            });
        // Match paint order. Inserts are drawn over the text.
        p.objects
            .iter()
            .filter(|o| o.insert.is_none())
            .map(artwork)
            .chain(frames)
            .chain(p.objects.iter().filter(|o| o.insert.is_some()).map(artwork))
            .collect()
    }
    // Direct manipulation draws its own handles. Select mode uses the overlay.
    pub(crate) fn selected(&self) -> Option<usize> {
        if self.transform.enabled {
            None
        } else {
            self.single_art()
        }
    }
    pub(super) fn select_art(&mut self, index: Option<usize>) {
        self.transform.ids = index
            .map(|i| Target::Object(self.work.doc.pages[self.page].objects[i].id.clone()))
            .into_iter()
            .collect();
    }
    pub(super) fn selected_picture(&self) -> Option<usize> {
        self.single_art()
            .filter(|&i| self.work.doc.pages[self.page].objects[i].picture())
    }
    pub(super) fn clear_object_selection(&mut self) {
        self.transform.ids.clear();
        self.transform.field = None;
    }
    pub(super) fn single_art(&self) -> Option<usize> {
        let target = single(&self.transform.ids)?;
        object_index(&self.work.doc.pages[self.page], target)
    }
    pub(super) fn single_text(&self) -> Option<usize> {
        if !self.transform.enabled {
            return self.selected().is_none().then_some(self.active);
        }
        let Target::Frame(frame) = single(&self.transform.ids)? else {
            return None;
        };
        self.work.doc.stories.iter().position(|t| {
            t.frames
                .iter()
                .any(|f| &f.id == frame && f.page == self.page)
        })
    }
    fn picked(&self) -> Vec<Item> {
        self.items()
            .into_iter()
            .filter(|o| self.transform.ids.contains(&o.key))
            .collect()
    }
    pub(super) fn apply_frames(&mut self, e: &mut Editor, changes: &[Change], redo: bool) -> R<()> {
        let plans = prepare(self, e, changes, redo)?;
        for (i, plan) in plans {
            match &mut self.editors[i] {
                Some(ed) => ed.install_rect(plan),
                None => e.install_rect(plan),
            }
        }
        Ok(())
    }
    pub(super) fn finish_art_drag(&mut self, e: &mut Editor, apply: bool) -> R<()> {
        if !apply {
            self.cancel_art_drag();
            return Ok(());
        }
        self.before_release(e)?;
        let drag = self.gesture.as_ref().ok_or("No artwork move")?;
        let i = self.selected().ok_or("No selected artwork")?;
        let page = &self.work.doc.pages[self.page];
        if drag.page != page.id || drag.object != page.objects[i].id {
            return Err("Artwork selection changed. Escape cancels the preview.".into());
        }
        let original = drag.original;
        self.install_art_drag(e, i, original)
    }
    fn cancel_art_drag(&mut self) {
        if let Some(drag) = self.gesture.take()
            && let Some(p) = self.work.doc.pages.iter_mut().find(|p| p.id == drag.page)
            && let Some(o) = p.objects.iter_mut().find(|o| o.id == drag.object)
        {
            o.rect = drag.original;
        }
    }
    fn install_art_drag(&mut self, e: &mut Editor, i: usize, original: Rect) -> R<()> {
        let proposed = self.work.doc.pages[self.page].clone();
        self.work.doc.pages[self.page].objects[i].rect = original;
        // Plan the photograph and its anchors as one artwork history entry.
        if let Err(reason) = self.install_transform(e, &[], proposed.clone()) {
            self.work.doc.pages[self.page] = proposed;
            return Err(reason);
        }
        self.gesture = None;
        self.transform.settlement = Default::default();
        self.publish(e)
    }
    fn confirm_drag(&mut self, e: &mut Editor) -> R<()> {
        if self.recovery_active() {
            self.hold_preview(e);
        }
        let drag = self.transform.drag.as_ref().ok_or("No move to confirm")?;
        self.commit_transform(e, drag.trial.clone(), false)
    }

    fn commit_transform(&mut self, e: &mut Editor, mut items: Vec<Item>, field: bool) -> R<()> {
        let original = self.picked();
        if field
            && self
                .transform
                .field_origin
                .as_ref()
                .is_some_and(|(id, items)| {
                    *id != self.work.doc.pages[self.page].id || *items != original
                })
        {
            return Err("The selection changed. Cancel and select the asset again.".into());
        }
        self.publish(e)?;
        if original != self.picked()
            || self.transform.drag.as_ref().is_some_and(|d| {
                d.page != self.work.doc.pages[self.page].id || d.origin != original
            })
        {
            return Err("The selection changed. Check it before applying.".into());
        }
        let page = docket::visual(&self.work.doc.pages[self.page], &mut items)?;
        let changed = self.install_transform(e, &items, page)?;
        // Local history owns the edit now, even if the following sync fails.
        self.transform.drag = None;
        self.transform.settlement = Default::default();
        if field {
            self.transform.field = None;
            self.transform.dialog = false;
        }
        if changed {
            self.publish(e)?;
        }
        Ok(())
    }
    fn install_transform(&mut self, e: &mut Editor, items: &[Item], page: Page) -> R<bool> {
        let changes = frame_changes(self, items, &page)?;
        if page == self.work.doc.pages[self.page] && changes.is_empty() {
            return Ok(false);
        }
        self.apply_frames(e, &changes, true)?;
        self.work.art.transformed(self.page, &page, changes);
        self.work.doc.pages[self.page] = page;
        self.changes.history_dirty = true;
        Ok(true)
    }
}
impl Book<'_> {
    pub(super) fn text_hit(&self, point: Pt) -> Option<usize> {
        self.text_at(self.page, point)
    }
    pub(super) fn text_at(&self, page: usize, point: Pt) -> Option<usize> {
        let p = &self.work.doc.pages[page];
        self.work.doc.stories.iter().rposition(|t| {
            t.frames
                .iter()
                .any(|f| f.page == page && contains(f.rect, angle(p, &f.id, true), point))
        })
    }
    pub(super) fn rotated_frame(&self) -> Option<(Rect, i32)> {
        let f = self.work.doc.stories[self.active]
            .frames
            .iter()
            .find(|f| f.page == self.page)?;
        let a = angle(&self.work.doc.pages[self.page], &f.id, true);
        (a != 0 && self.selected().is_none()).then_some((f.rect, a))
    }
    pub(crate) fn guide_point(&self, v: View, p: Pt, inverse: bool) -> Pt {
        let Some(([x, y, w, h], a)) = self.rotated_frame() else {
            return p;
        };
        let (l, t) = v.screen(x, y);
        let (r, b) = v.screen(x + w, y + h);
        local([l, t, r - l, b - t], if inverse { a } else { -a }, p)
    }
    pub(crate) fn local_pixel(&self, p: (u32, u32)) -> Option<(u32, u32)> {
        let (r, a) = self.rotated_frame()?;
        let (x, y) = local(r, a, (i64::from(p.0), i64::from(p.1)));
        let (width, height) = crate::paper::counts();
        Some((x.clamp(0, width - 1) as u32, y.clamp(0, height - 1) as u32))
    }
}

#[test]
fn studio_transform_six_alignment_targets_and_rotated_edges() -> R<()> {
    let sample = |rect, angle| Item {
        key: Target::Object(String::new()),
        rect,
        angle,
    };
    let pair = [
        sample([75, 180, 130, 90], 900),
        sample([352, 400, 170, 110], 0),
    ];
    let g = visual(&pair);
    for i in 0..6 {
        let axis = i / 3;
        let edge = |r: Rect| r[axis] + (i % 3) as i64 * r[axis + 2] / 2;
        let all = candidate(&pair, Edit::Align(i))?;
        assert!(all.iter().all(|it| edge(envelope(it)) == edge(g)));
        let single = candidate(&pair[..1], Edit::Align(i))?;
        assert_eq!(edge(envelope(&single[0])), edge([0, 0, 640, 840]));
    }
    Ok(())
}

impl Book<'_> {
    pub(super) fn selected_targets(&self) -> &Selection {
        &self.transform.ids
    }
    #[cfg(test)]
    pub(super) fn selection_count(&self) -> usize {
        self.picked().len()
    }
}

impl Book<'_> {
    pub(crate) fn accepts_text(&self, dragging: bool) -> bool {
        !self.transform.enabled
            && self.transform.ids.is_empty()
            && !self.field_active()
            && self.transform.menu.is_none()
            && self.gesture.is_none()
            && !dragging
            && !self.content_copy()
    }
    pub(crate) fn field_active(&self) -> bool {
        self.transform.field.is_some()
            || self.transform.drag.is_some()
            || self.transform.marquee.is_some()
    }
}

mod changes;
use changes::{candidate, frame_changes, prepare, updated_page};
