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
    id: String,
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
    field: Option<(usize, String, bool)>,
    pub(super) drag: Option<Drag>,
}
pub(super) struct Drag {
    axis: u8,
    modal: bool,
    start: Pt,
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
    if !(1..=640).contains(&w)
        || !(1..=840).contains(&h)
        || !(-840..=1480).contains(&x)
        || !(-840..=1680).contains(&y)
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
    let (mut l, mut t, mut r, mut b) = (640, 840, 0, 0);
    for [x, y, w, h] in items {
        l = l.min(x);
        t = t.min(y);
        r = r.max(x + w);
        b = b.max(y + h);
    }
    [l, t, (r - l).max(1), (b - t).max(1)]
}
fn valid([x, y, w, h]: Rect, text: bool) -> R<()> {
    let (mw, mh) = if text { (48, 28) } else { (1, 1) };
    if !(mw..=640).contains(&w)
        || !(mh..=840).contains(&h)
        || !(0..=640 - w).contains(&x)
        || !(0..=840 - h).contains(&y)
    {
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
fn candidate(input: &[Item], op: Edit) -> R<Vec<Item>> {
    if input.is_empty() {
        return Err("Select a frame first".into());
    }
    let group = if matches!(op, Edit::Align(_) | Edit::Rotate(_)) {
        visual(input)
    } else {
        bounds(input)
    };
    let mut next = input.to_vec();
    let op = match op {
        Edit::Field(4, n) => Edit::Rotate(normalize(
            n as i32 - if input.len() == 1 { input[0].angle } else { 0 },
        )),
        Edit::Field(0, n) => Edit::Move((n - group[0], 0)),
        Edit::Field(1, n) => Edit::Move((0, n - group[1])),
        Edit::Field(2, n) => Edit::Size((n - group[2], 0)),
        Edit::Field(3, n) => Edit::Size((0, n - group[3])),
        other => other,
    };
    for it in &mut next {
        transform(it, group, op, input.len() == 1);
        valid_item(it.rect, it.key.text(), it.angle)?;
    }
    Ok(next)
}
fn transform(it: &mut Item, g: Rect, op: Edit, single: bool) {
    let [x, y, w, h] = it.rect;
    let (cx, cy) = center(g);
    match op {
        Edit::Move((dx, dy)) => it.rect = [x + dx, y + dy, w, h],
        Edit::Straighten => it.angle = 0,
        Edit::Rotate(a) => {
            let (u, v) = center(it.rect);
            let (dx, dy) = turn((u - cx, v - cy), a);
            it.rect[0] = (cx + dx - w as f64 / 2.).round() as i64;
            it.rect[1] = (cy + dy - h as f64 / 2.).round() as i64;
            it.angle = normalize(it.angle + a);
        }
        Edit::Size((dw, dh)) => {
            let sx = (g[2] + dw) as f64 / g[2] as f64;
            let sy = (g[3] + dh) as f64 / g[3] as f64;
            it.rect = [
                g[0] + ((x - g[0]) as f64 * sx).round() as i64,
                g[1] + ((y - g[1]) as f64 * sy).round() as i64,
                (w as f64 * sx).round() as i64,
                (h as f64 * sy).round() as i64,
            ];
        }
        Edit::Align(n) => {
            let r = if single { [0, 0, 640, 840] } else { g };
            let k = n / 3;
            let edge = envelope(it);
            it.rect[k] += r[k] - edge[k] + (r[k + 2] - edge[k + 2]) * (n % 3) as i64 / 2;
        }
        Edit::Field(..) => unreachable!(),
    }
}
impl Book<'_> {
    fn items(&self) -> Vec<Item> {
        let p = &self.doc.pages[self.page];
        let artwork = |o: &Object| Item {
            key: Target::Object(o.id.clone()),
            angle: angle(p, &o.id, false),
            rect: o.rect,
        };
        let frames = self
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
            .map(|i| Target::Object(self.doc.pages[self.page].objects[i].id.clone()))
            .into_iter()
            .collect();
    }
    pub(super) fn selected_picture(&self) -> Option<usize> {
        self.single_art()
            .filter(|&i| self.doc.pages[self.page].objects[i].picture())
    }
    pub(super) fn clear_object_selection(&mut self) {
        self.transform.ids.clear();
        self.transform.field = None;
    }
    pub(super) fn single_art(&self) -> Option<usize> {
        let target = single(&self.transform.ids)?;
        object_index(&self.doc.pages[self.page], target)
    }
    pub(super) fn single_text(&self) -> Option<usize> {
        if !self.transform.enabled {
            return self.selected().is_none().then_some(self.active);
        }
        let Target::Frame(frame) = single(&self.transform.ids)? else {
            return None;
        };
        self.doc.stories.iter().position(|t| {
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
    fn commit_transform(&mut self, e: &mut Editor, mut items: Vec<Item>) -> R<()> {
        self.publish(e)?;
        let page = docket::visual(&self.doc.pages[self.page], &mut items)?;
        self.install_transform(e, &items, page)
    }
    fn install_transform(&mut self, e: &mut Editor, items: &[Item], page: Page) -> R<()> {
        let changes = frame_changes(self, items, &page)?;
        if page == self.doc.pages[self.page] && changes.is_empty() {
            return Ok(());
        }
        self.apply_frames(e, &changes, true)?;
        self.art.transformed(self.page, &page, changes);
        self.doc.pages[self.page] = page;
        self.history_dirty = true;
        self.publish(e)
    }
}
fn anchored(f: &Room, old: &Page, new: &Page) -> Rect {
    let mut r = f.rect;
    if let Some(id) = &f.anchor
        && let Some(i) = old.objects.iter().position(|o| o.id == *id)
    {
        r[0] += new.objects[i].rect[0] - old.objects[i].rect[0];
        r[1] += new.objects[i].rect[1] - old.objects[i].rect[1];
    }
    r
}
fn frame_changes(book: &Book, items: &[Item], page: &Page) -> R<Vec<Change>> {
    let mut changes = vec![];
    for f in book
        .doc
        .stories
        .iter()
        .flat_map(|s| &s.frames)
        .filter(|f| f.page == book.page)
    {
        let rect = items
            .iter()
            .find(|it| matches!(&it.key,Target::Frame(id) if id==&f.id))
            .map_or_else(
                || anchored(f, &book.doc.pages[book.page], page),
                |it| it.rect,
            );
        if rect != f.rect {
            valid(rect, true)?;
            changes.push(Change {
                id: f.id.clone(),
                before: f.rect,
                after: rect,
            });
        }
    }
    Ok(changes)
}

fn prepare(
    book: &Book,
    e: &Editor,
    changes: &[Change],
    redo: bool,
) -> R<Vec<(usize, crate::editor::Prepared)>> {
    let mut plans: Vec<(usize, crate::editor::Prepared)> = vec![];
    for change in changes {
        let (i, slot) = book
            .doc
            .stories
            .iter()
            .enumerate()
            .find_map(|(i, t)| {
                t.frames
                    .iter()
                    .position(|f| f.page == book.page && f.id == change.id)
                    .map(|s| (i, s))
            })
            .ok_or("Frame no longer exists")?;
        let (from, to) = if redo {
            (change.before, change.after)
        } else {
            (change.after, change.before)
        };
        valid(to, true)?;
        if book.doc.stories[i].frames[slot].rect != from {
            return Err("Undo the newer text frame change first".into());
        }

        plans.push((
            i,
            match &book.editors[i] {
                Some(ed) => ed.plan_rect(slot, to)?,
                None => e.plan_rect(slot, to)?,
            },
        ));
    }
    Ok(plans)
}
fn updated_page(old: &Page, items: &[Item]) -> R<Page> {
    let mut page = old.clone();
    for it in items.iter() {
        valid_item(it.rect, it.key.text(), it.angle)?;
        if it.angle == 0 {
            page.angles.remove(&angle_key(&it.key));
        } else {
            page.angles.insert(angle_key(&it.key), it.angle);
        }
    }
    for o in &mut page.objects {
        if let Some(it) = items
            .iter()
            .find(|it| matches!(&it.key,Target::Object(id) if id==&o.id))
        {
            o.rect = it.rect;
        }
    }
    Ok(page)
}

impl Book<'_> {
    pub(super) fn text_hit(&self, point: Pt) -> Option<usize> {
        self.text_at(self.page, point)
    }
    pub(super) fn text_at(&self, page: usize, point: Pt) -> Option<usize> {
        let p = &self.doc.pages[page];
        self.doc.stories.iter().rposition(|t| {
            t.frames
                .iter()
                .any(|f| f.page == page && contains(f.rect, angle(p, &f.id, true), point))
        })
    }
    pub(super) fn rotated_frame(&self) -> Option<(Rect, i32)> {
        let f = self.doc.stories[self.active]
            .frames
            .iter()
            .find(|f| f.page == self.page)?;
        let a = angle(&self.doc.pages[self.page], &f.id, true);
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
        Some((x.clamp(0, 639) as u32, y.clamp(0, 839) as u32))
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
    pub(crate) fn accepts_text(&self) -> bool {
        !self.transform.enabled
            && self.transform.ids.is_empty()
            && !self.field_active()
            && self.transform.menu.is_none()
            && self.gesture.is_none()
            && !self.docks.dragging()
            && !self.content_copy()
    }
    pub(crate) fn field_active(&self) -> bool {
        self.transform.field.is_some()
            || self.transform.drag.is_some()
            || self.transform.marquee.is_some()
    }
}
