//! Go to a numbered page, add a text frame, select artwork and move anchored
//! frames. `destination` plans and shows the page an editor lands on. The
//! direct routes here (`go`, `add_text` and the frame hit tests) call its `focus`.
use super::*;

pub(super) struct ArtworkDrag {
    start: (i64, i64),
    pub(super) original: [i64; 4],
    resize: bool,
    pub(super) page: String,
    pub(super) object: String,
}

impl<'a> Book<'a> {
    pub(super) fn go(&mut self, e: &mut Editor<'a>, page: usize) -> R<()> {
        e.guard_cancel()?;
        self.guard_publication()?;
        let i = self
            .work
            .doc
            .stories
            .iter()
            .position(|s| s.frames.iter().any(|r| r.page == page));
        if let Some(i) = i {
            return self.focus(e, page, i);
        }
        if !self.work.paging.order.contains(&page) {
            return Err("Missing page".into());
        }
        self.viewing.browse = Some(page);
        Ok(())
    }
    pub(super) fn add_text(&mut self, e: &mut Editor<'a>) -> R<()> {
        self.settle_before_change(e)?;
        let t = Text {
            id: uid(),
            frames: vec![Room {
                id: uid(),
                page: self.page,
                rect: [85, 305, 450, 150],
                anchor: None,
            }],
            paragraphs: vec![ParagraphData {
                rules: None,
                serial: 0,
                origins: vec![],
                text: "Type here".into(),
                style: [2, 0, 26, 32, 0, 0, 0, 0, 0],
                runs: vec![(9, 0, 0, 0, 0, 0)],
                heights: vec![],
                advance: vec![],
            }],
        };
        let item = self.work.live.editor(self.cap, &t)?;
        self.work.doc.stories.push(t);
        self.editors.push(Some(item));
        self.focus(e, self.page, self.editors.len() - 1)?;
        e.mode(Mode::Text);
        e.select_all()
    }

    pub fn on_page(
        &mut self,
        e: &mut Editor<'a>,
        v: View,
        (pos, p): ((i64, i64), (u32, u32)),
    ) -> R<bool> {
        self.settle_before_change(e)?;
        let point = (i64::from(p.0), i64::from(p.1));
        let flat = self.work.doc.pages[self.page].angles.is_empty();
        if flat && self.flat_hit(e, v, pos)? {
            return Ok(false);
        }
        if !flat && let Some(i) = self.text_hit(point) {
            self.focus(e, self.page, i)?;
            return Ok(false);
        }
        let page = &self.work.doc.pages[self.page];
        let objects = &page.objects;
        let picked = objects.iter().rposition(|o| {
            transform::contains(o.rect, transform::angle(page, &o.id, false), point)
        });
        let (x, y) = point;
        let Some(i) = picked else {
            self.select_art(None);
            return Ok(false);
        };
        let rect = objects[i].rect;
        let [l, t, w, h] = rect;
        let resize = transform::angle(page, &objects[i].id, false) == 0
            && x >= l + w - 16
            && y >= t + h - 16;
        if objects[i].has_docket() {
            self.begin_bound_drag(i, pos, resize);
            return Ok(true);
        }
        self.gesture = Some(ArtworkDrag {
            start: pos,
            original: rect,
            resize,
            page: page.id.clone(),
            object: objects[i].id.clone(),
        });
        self.select_art(picked);
        Ok(true)
    }
    pub(super) fn flat_hit(&mut self, e: &mut Editor<'a>, v: View, pos: (i64, i64)) -> R<bool> {
        if self.selected().is_none()
            && (e.hover_frame(v, pos, true).is_some() || e.edge_at(v, pos).is_some())
        {
            return Ok(true);
        }
        if let Some((i, _)) = self.editors.iter().enumerate().rev().find(|(i, item)| {
            self.work.doc.stories[*i]
                .frames
                .iter()
                .any(|f| f.page == self.page)
                && item
                    .as_ref()
                    .is_some_and(|ed| ed.hover_frame(v, pos, true).is_some())
        }) {
            self.focus(e, self.page, i)?;
            return Ok(true);
        }
        if e.frame_at(v, pos, false).is_some() {
            self.select_art(None);
            return Ok(true);
        }
        Ok(false)
    }
    pub fn object_input(&mut self, e: &mut Editor, v: View, event: &Event) -> R<bool> {
        let (Some(i), Some(drag)) = (self.selected(), &self.gesture) else {
            return Ok(false);
        };
        let page = &self.work.doc.pages[self.page];
        if drag.page != page.id || drag.object != page.objects[i].id {
            self.finish_art_drag(e, false)?;
            return Err("Artwork selection changed".into());
        }
        let (start, orig, resize) = (drag.start, drag.original, drag.resize);
        let angle = transform::angle(page, &page.objects[i].id, false);
        let object = &mut self.work.doc.pages[self.page].objects[i];
        match event {
            Event::CursorMoved { position, .. } => {
                let dx = (position.x as i64 - start.0) * 100 / v.scale as i64;
                let dy = (position.y as i64 - i64::from(bar::MAGAZINE_HEIGHT) - start.1) * 100
                    / v.scale as i64;
                object.rect = artwork_drag(orig, resize, (dx, dy), angle);
            }
            Event::MouseInput {
                button: MouseButton::Left,
                state,
                ..
            } if !state.is_pressed() => {
                self.finish_art_drag(e, true)?;
            }
            Event::Focused(false) | Event::CursorLeft { .. } | Event::Resized(_) => {
                object.rect = orig;
                self.gesture = None;
                return Ok(false);
            }
            _ if cancel_drag(event) => {
                object.rect = orig;
                self.gesture = None;
            }
            Event::ModifiersChanged(_) => return Ok(false),
            _ => {}
        }
        Ok(true)
    }
    pub(crate) fn linked_inline(&self) -> bool {
        self.viewing.browse.is_none()
            && self.work.doc.stories[self.active].frames.len() > 1
            && self.work.has_inline(self.active)
    }
}
impl Book<'_> {
    pub fn peers(&self, e: &mut Editor) {
        let mut peers = Vec::new();
        for (_, other) in self
            .work
            .doc
            .stories
            .iter()
            .zip(&self.editors)
            .filter_map(|(t, o)| o.as_ref().map(|editor| (t, editor)))
            .filter(|(t, _)| t.frames.iter().any(|f| f.page == self.page))
        {
            peers.extend(other.rectangles());
        }
        for obj in &self.work.doc.pages[self.page].objects {
            let [x, y, w, h] = obj.rect;
            peers.push([x, y, x + w, y + h]);
        }
        e.tools.peers = peers;
    }
    pub(super) fn anchor(&mut self, e: &mut Editor, id: &str, (dx, dy): (i64, i64)) -> R<()> {
        if dx == 0 && dy == 0 {
            return Ok(());
        }
        for (i, _) in self
            .work
            .doc
            .stories
            .iter()
            .enumerate()
            .filter(|(_, t)| t.frames[0].anchor.as_deref() == Some(id))
        {
            match &mut self.editors[i] {
                Some(ed) => ed.translate(dx, dy)?,
                None => e.translate(dx, dy)?,
            }
        }
        Ok(())
    }
}

fn drag_rect(orig: [i64; 4], resize: bool, (dx, dy): (i64, i64)) -> [i64; 4] {
    let [x, y, w, h] = orig;
    let (width, height) = crate::paper::counts();
    if resize {
        let w = (w + dx).clamp(1, width - x);
        [x, y, w, (h + dy).clamp(1, height - y)]
    } else {
        let x = (x + dx).clamp(0, width - w);
        [x, (y + dy).clamp(0, height - h), w, h]
    }
}

pub(super) fn detach(b: &mut Book, id: &String) {
    for room in b.work.doc.stories.iter_mut().flat_map(|s| &mut s.frames) {
        if room.anchor.as_ref() == Some(id) {
            b.work.art.detach(room, id);
            room.anchor = None
        }
    }
}

fn artwork_drag(orig: [i64; 4], resize: bool, (dx, dy): (i64, i64), angle: i32) -> [i64; 4] {
    if angle == 0 {
        return drag_rect(orig, resize, (dx, dy));
    }
    let [x, y, w, h] = orig;
    let moved = [x + dx, y + dy, w, h];
    if transform::valid_item(moved, false, angle).is_ok() {
        moved
    } else {
        orig
    }
}

pub(super) fn cancel_drag(event: &Event) -> bool {
    match event {
        Event::MouseInput {
            button: MouseButton::Right,
            state,
            ..
        } => state.is_pressed(),
        Event::KeyboardInput { event, .. } => {
            event.state.is_pressed() && event.logical_key == K::Named(N::Escape)
        }
        _ => false,
    }
}
