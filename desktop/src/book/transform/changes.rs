//! Compute transformed objects and their anchored frame changes.
use super::*;

pub(super) fn candidate(input: &[Item], op: Edit) -> R<Vec<Item>> {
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
            let r = if single {
                crate::paper::whole_page()
            } else {
                g
            };
            let k = n / 3;
            let edge = envelope(it);
            it.rect[k] += r[k] - edge[k] + (r[k + 2] - edge[k + 2]) * (n % 3) as i64 / 2;
        }
        Edit::Field(..) => unreachable!(),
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
pub(super) fn frame_changes(book: &Book, items: &[Item], page: &Page) -> R<Vec<Change>> {
    let mut changes = vec![];
    for f in book
        .work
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
                || anchored(f, &book.work.doc.pages[book.page], page),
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

pub(super) fn prepare(
    book: &Book,
    e: &Editor,
    changes: &[Change],
    redo: bool,
) -> R<Vec<(usize, crate::editor::Prepared)>> {
    let mut plans: Vec<(usize, crate::editor::Prepared)> = vec![];
    for change in changes {
        let (i, slot) = book
            .work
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
        if book.work.doc.stories[i].frames[slot].rect != from {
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
pub(super) fn updated_page(old: &Page, items: &[Item]) -> R<Page> {
    let mut page = old.clone();
    for it in items {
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
