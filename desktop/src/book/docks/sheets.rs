use super::*;
use pages::{Action, EditTarget};
pub(super) fn height(b: &Book, docks: &Workspace) -> i64 {
    if b.work.total() <= 8 {
        return 457;
    }
    // In single-page view thumbnails form a compact two-column grid.
    let rows = if docks.facing {
        scroll::spread_mode(docks.facing).spread_count(b.work.total())
    } else {
        b.work.total().div_ceil(2)
    };
    92 + 114 * rows as i64
}
pub(in crate::book) struct SheetDrag {
    shown: EditTarget,
    from: EditTarget,
    start: Pt,
    target: Option<(EditTarget, bool)>,
}
fn buttons(a: Area) -> [(Area, &'static str, Action); 3] {
    let x = a.x + (a.w - 152) / 2;
    let mut i = 0;
    Action::BUTTONS.map(|cmd| {
        let name = cmd.labels().0;
        let (left, w) = [(0, 36), (39, 63), (105, 47)][i];
        i += 1;
        (
            Area {
                x: x + left,
                y: a.y + 46,
                w,
                h: 26,
            },
            name,
            cmd,
        )
    })
}
pub(super) fn paint(
    b: &Book,
    (e, docks): (&Editor, &Workspace),
    (v, out): (View, &mut [u32]),
    (g, (l, t), source): (&Stack, Pt, View),
) {
    if g.open != Some(Pages) {
        return;
    }
    let a = g.area(v);
    if let Some((n, after)) = docks.sheet.as_ref().and_then(|s| s.target.as_ref()) {
        let (x, y, w, h) = studio::tile(n.page.position, source, docks.facing, b.work.total());
        let left = l + x + if *after { w + 2 } else { -4 };
        v.rect(
            out,
            [
                left,
                (t + y - 3).max(a.y + 76),
                left + 3,
                (t + y + h + 4).min(a.y + a.h),
            ],
            0x008579,
        );
    }
    v.rect(out, [a.x, a.y + 40, a.x + a.w, a.y + 78], 0xf8fafb);
    for (area, name, cmd) in buttons(a) {
        let color = match cmd {
            _ if b
                .check_page(
                    cmd,
                    docks.dragging() || e.active_frame().is_some() || e.tools.adjusting(),
                )
                .is_err() =>
            {
                0xe5e5e5
            }
            Action::Delete => 0xf8e5df,
            Action::Add => 0xb6efe4,
            _ => 0xe0eaed,
        };
        v.rect(out, area.rect(), color);
        studio::label(e, (v, out), (name, (area.x + 5, area.y + 17)), (11, true));
    }
}
fn hit(b: &Book, docks: &Workspace, v: View, p: Pt) -> Option<(EditTarget, bool)> {
    let g = docks.hit(v, p)?;
    if g.open != Some(Pages) || p.1 < g.area(v).y + 78 {
        return None;
    }
    let (l, t) = g.origin(v, docks.scroll[Pages as usize], height(b, docks));
    let local = (p.0 - l, p.1 - t);
    let source = g.source(v, height(b, docks));
    let i = (0..b.work.total())
        .find(|&n| studio::tile_hit(n, local, source, (docks.facing, b.work.total())))?;
    let (x, _, w, _) = studio::tile(i, source, docks.facing, b.work.total());
    Some((b.work.edit_target(i)?, local.0 >= x + w / 2))
}
impl App<'_> {
    pub(super) fn sheet_press(&mut self, p: Pt) -> R<bool> {
        let b = self.book.as_mut().unwrap();
        let a = self.docks.hit(self.view, p).unwrap().area(self.view);
        if let Some((_, _, cmd)) = buttons(a).into_iter().find(|(a, _, _)| a.contains(p)) {
            self.execute(Do::Page(cmd))?;
        } else if let Some((from, _)) = hit(b, &self.docks, self.view, p) {
            self.docks.sheet = Some(SheetDrag {
                shown: b
                    .work
                    .edit_target(b.work.rank(b.visible_page()))
                    .ok_or("Contents has changed")?,
                from,
                start: p,
                target: None,
            });
        }
        Ok(true)
    }
    pub(super) fn sheet_event(&mut self, event: &Event) -> R<bool> {
        let b = self.book.as_mut().unwrap();
        let mut drag = self.docks.sheet.take().unwrap();
        match event {
            Event::CursorMoved { position, .. } => {
                let p = (
                    position.x as i64,
                    position.y as i64 - i64::from(bar::MAGAZINE_HEIGHT),
                );
                self.pointer = Some(p);
                drag.target = hit(b, &self.docks, self.view, p);
                self.docks.sheet = Some(drag);
            }
            Event::MouseWheel { .. } => {
                self.dock_wheel(event)?;
                let b = self.book.as_mut().unwrap();
                drag.target = self.pointer.and_then(|p| hit(b, &self.docks, self.view, p));
                self.docks.sheet = Some(drag);
            }
            Event::MouseInput {
                button: MouseButton::Left,
                state,
                ..
            } if !state.is_pressed() => self.sheet_drop(drag)?,
            Event::Focused(false) | Event::Resized(_) | Event::CursorLeft { .. } => {
                return Ok(false);
            }
            _ if cancel_drag(event) => {}
            Event::KeyboardInput { .. } => {
                self.docks.sheet = Some(drag);
                return Ok(true);
            }
            Event::ModifiersChanged(_) => {
                self.docks.sheet = Some(drag);
                return Ok(false);
            }
            _ => {
                self.docks.sheet = Some(drag);
                return Ok(false);
            }
        }
        self.redraw();
        Ok(true)
    }
    fn sheet_drop(&mut self, d: SheetDrag) -> R<()> {
        let Some(p) = self.pointer else { return Ok(()) };
        let b = self.book.as_ref().ok_or("Open a publication")?;
        let from = b.work.resolve_edit(&d.from)?;
        if d.start.0.abs_diff(p.0).max(d.start.1.abs_diff(p.1)) < 5 {
            return self.visit(from);
        }
        if let Some((to, after)) = d.target
            && to != d.from
        {
            b.verify_visible(&d.shown)?;
            let to = b.work.resolve_edit(&to)?;
            self.execute(Do::Page(Action::Move(from, to, after)))?;
        }
        Ok(())
    }
}

impl Book<'_> {
    // A page can have identical artwork and still show a different
    // reference, heading or page number after a change in reading order.
    pub(in crate::book) fn invalidate_page_order(&mut self) {
        self.work.paging.destinations.take();
        let cache = self.viewing.previews.get_mut();
        cache.resize_with(self.work.doc.pages.len(), || None);
        cache.fill(None);
    }

    pub(in crate::book) fn reveal_thumbnail(&self, docks: &mut Workspace, v: View) {
        self.reveal_from(docks, v, docks.scroll[Pages as usize]);
    }

    // After replay, the previous scroll offset belongs to a different
    // order. Derive the same visible tile as a fresh open of this order.
    pub(in crate::book) fn reveal_from(&self, docks: &mut Workspace, v: View, scroll: i64) {
        let Some(g) = docks.layout().groups.iter().find(|g| g.open == Some(Pages)) else {
            return;
        };
        let a = g.area(v);
        let (_, t) = g.origin(v, scroll, height(self, docks));
        let (_, y, _, h) = studio::tile(
            self.work.rank(self.visible_page()),
            g.source(v, height(self, docks)),
            docks.facing,
            self.work.total(),
        );
        let max = (height(self, docks) - a.h).max(0);
        let delta = (t + y + h + 22 - a.y - a.h).max(0) + (t + y - a.y - 84).min(0);
        docks.scroll[Pages as usize] = (a.y - t + delta).clamp(0, max);
    }
}

#[cfg(test)]
impl Book<'_> {
    // Exercise the real scrolled hit path, including the fixed button bar.
    pub(in crate::book) fn sheet_at(
        &self,
        docks: &Workspace,
        v: View,
        rank: usize,
    ) -> R<(pages::PageTarget, Pt)> {
        let g = docks
            .layout()
            .groups
            .iter()
            .find(|g| g.open == Some(Pages))
            .ok_or("Open the Pages panel")?;
        let (l, t) = g.origin(v, docks.scroll[Pages as usize], height(self, docks));
        let source = g.source(v, height(self, docks));
        let (x, y, w, h) = studio::tile(rank, source, docks.facing, self.work.total());
        let tile = (l + x + w / 2, t + y + h / 2);
        let (target, _) = hit(self, docks, v, tile).ok_or("No page at that tile")?;
        Ok((target.page, (l + x + 6, t + y + h + 9)))
    }
}
