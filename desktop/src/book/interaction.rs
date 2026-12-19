//! Navigate linked stories, select artwork and move anchored frames.
use super::*;

impl<'a> Book<'a> {
    pub(super) fn focus(&mut self, e: &mut Editor<'a>, page: usize, i: usize) -> R<()> {
        let mode = e.tools.mode;
        let disabled = e.tools.disabled;
        if i != self.active {
            let other = self.editors[i].take().ok_or("Story not available")?;
            self.editors[self.active] = Some(std::mem::replace(e, other));
            self.active = i;
        }
        e.mode(mode);
        e.tools.disabled = disabled;
        self.show_page(e, page, false)
    }

    fn show_page(&mut self, e: &mut Editor, page: usize, keep_caret: bool) -> R<()> {
        self.transform = Default::default();
        self.browse = None;
        self.page = page;
        e.tools.edge = None;
        for (j, slot) in self.doc.stories.iter().enumerate().filter_map(|(j, t)| {
            t.frames
                .iter()
                .position(|r| r.page == page)
                .map(|slot| (j, slot))
        }) {
            match self.editors[j].as_mut() {
                Some(other) => other.show_slot(slot)?,
                None if keep_caret => e.view_slot(slot)?,
                None => e.show_slot(slot)?,
            }
        }
        Ok(())
    }
    pub(super) fn go(&mut self, e: &mut Editor<'a>, page: usize) -> R<()> {
        let i = self
            .doc
            .stories
            .iter()
            .position(|s| s.frames.iter().any(|r| r.page == page));
        if let Some(i) = i {
            return self.focus(e, page, i);
        }
        if !self.order.contains(&page) {
            return Err("Missing page".into());
        }
        self.browse = Some(page);
        Ok(())
    }
    pub(super) fn add_text(&mut self, e: &mut Editor<'a>) -> R<()> {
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
        let item = self.live.editor(self.cap, &t)?;
        self.doc.stories.push(t);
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
        let point = (i64::from(p.0), i64::from(p.1));
        let flat = self.doc.pages[self.page].angles.is_empty();
        if flat && self.flat_hit(e, v, pos)? {
            return Ok(false);
        }
        if !flat && let Some(i) = self.text_hit(point) {
            self.focus(e, self.page, i)?;
            return Ok(false);
        }
        let page = &self.doc.pages[self.page];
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
        self.gesture = Some((pos, rect, resize));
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
            self.doc.stories[*i]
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
        let (Some(i), Some((start, orig, resize))) = (self.selected(), self.gesture) else {
            return Ok(false);
        };
        let page = &self.doc.pages[self.page];
        let angle = transform::angle(page, &page.objects[i].id, false);
        let object = &mut self.doc.pages[self.page].objects[i];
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
                self.gesture = None;
                let (dx, dy, id) = (
                    object.rect[0] - orig[0],
                    object.rect[1] - orig[1],
                    object.id.clone(),
                );
                self.anchor(e, &id, (dx, dy))?;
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
        self.browse.is_none()
            && self.doc.stories[self.active].frames.len() > 1
            && self.has_inline(self.active)
    }

    // Use the same projection as live painting. An unrenderable reference
    // still leaves its editable source available for repair.
    pub fn follow(&mut self, e: &mut Editor<'a>) -> R<()> {
        let mut slot = e.slot_index();
        if self.linked_inline()
            && let Ok(Some(display)) = self.live_inline(self.active, e)
        {
            slot = display.slot_index();
        }
        let target = self.doc.stories[self.active].frames[slot].page;
        if !self.order.contains(&target) {
            let t = &self.doc.stories[self.active];
            let slot = t
                .frames
                .iter()
                .position(|f| f.page == self.page)
                .ok_or("Missing visible frame")?;
            e.clamp_slot(slot)?;
            return Err(
                "This thread reaches a removed page. Undo page deletion to restore that frame."
                    .into(),
            );
        }
        if target != self.page {
            self.show_page(e, target, slot != e.slot_index())?
        }
        Ok(())
    }
}
impl<'a> App<'a> {
    pub fn history(&mut self, redo: bool) -> R<()> {
        if let Some(b) = &mut self.book
            && (b.transform.enabled || b.single_art().is_some())
        {
            b.object_history(&mut self.editor, redo)
        } else if let Some(b) = &mut self.book {
            b.story_history(&mut self.editor, redo)
        } else {
            self.editor.history(redo)
        }
    }
}
impl Book<'_> {
    pub fn peers(&self, e: &mut Editor) {
        let mut peers = Vec::new();
        for (_, other) in self
            .doc
            .stories
            .iter()
            .zip(&self.editors)
            .filter_map(|(t, o)| o.as_ref().map(|editor| (t, editor)))
            .filter(|(t, _)| t.frames.iter().any(|f| f.page == self.page))
        {
            peers.extend(other.rectangles());
        }
        for obj in &self.doc.pages[self.page].objects {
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
    if resize {
        [x, y, (w + dx).clamp(1, 640 - x), (h + dy).clamp(1, 840 - y)]
    } else {
        [(x + dx).clamp(0, 640 - w), (y + dy).clamp(0, 840 - h), w, h]
    }
}

pub(super) fn detach(b: &mut Book, id: &String) {
    for room in b.doc.stories.iter_mut().flat_map(|s| &mut s.frames) {
        if room.anchor.as_ref() == Some(id) {
            b.art.detach(room, id);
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
