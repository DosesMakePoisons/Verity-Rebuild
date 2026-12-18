use super::*;
use winit::window::CursorIcon;
pub(super) struct Gesture {
    original: Plan<'static>,
    selection: Selection,
    index: usize,
    axis: (i64, i64),
    start: (i64, i64),
    changed: bool,
}
pub(super) fn bounds(f: &Frame<'_>) -> [i64; 4] {
    let (x, y) = (f.origin.x.count(), f.origin.y.count());
    [
        x,
        y,
        x + f.size.width().count(),
        y + f.size.height().count(),
    ]
}
pub(super) fn handles([l, t, r, b]: [i64; 4]) -> impl Iterator<Item = (i64, i64, i64, i64)> {
    [-1, 0, 1].into_iter().flat_map(move |dx| {
        [-1, 0, 1].into_iter().filter_map(move |dy| {
            let pos = |a, b, d| match d {
                -1 => a,
                1 => b,
                _ => (a + b) / 2,
            };
            (dx != 0 || dy != 0).then_some((dx, dy, pos(l, r, dx), pos(t, b, dy)))
        })
    })
}
fn make(frames: Vec<Frame<'static>>, sample: bool) -> Result<Plan<'static>, String> {
    Ok(ok(Plan::new(frames, Direction::LeftToRight))?.dedicated_first(sample))
}
impl Editor<'_> {
    pub fn drag_target(&self, (x, y): (u32, u32)) -> (u32, u32) {
        let (x, y) = (i64::from(x), i64::from(y));
        let (a, b) = self
            .plan
            .frames()
            .iter()
            .filter(|f| f.page == self.page)
            .map(|f| {
                let [l, t, r, b] = bounds(f);
                (x.clamp(l, r - 1), y.clamp(t, b - 1))
            })
            .min_by_key(|&(a, b)| (x - a).pow(2) + (y - b).pow(2))
            .unwrap_or((x, y));
        (a as u32, b as u32)
    }
    pub(super) fn rule_clear(&self) -> bool {
        self.plan.frames().iter().all(|f| {
            let [l, t, r, b] = bounds(f);
            b <= 131 || t >= 141 || r <= 362 || l >= 454
        })
    }
    pub(super) fn frame_label(&self, i: usize) -> String {
        let frames = self.plan.frames();
        let role = if self.is_magazine() {
            "Story".to_owned()
        } else if i == 0 {
            "Headline".to_owned()
        } else {
            format!("Body column {} of {}", i, frames.len() - 1)
        };
        let size = frames[i].size;
        format!(
            "{role}   |   Frame {} of {}   |   {} x {}",
            i + 1,
            frames.len(),
            size.width().count(),
            size.height().count()
        )
    }
    pub fn active_frame(&self) -> Option<usize> {
        self.resizing.as_ref().map(|g| g.index)
    }
    pub(super) fn handle(&self, v: View, (x, y): (i64, i64)) -> Option<(usize, (i64, i64))> {
        self.frame_rects(v).find_map(|(i, rect)| {
            handles(rect)
                .find(|&(_, _, a, b)| x.abs_diff(a) <= 5 && y.abs_diff(b) <= 5)
                .map(|(dx, dy, _, _)| (i, (dx, dy)))
        })
    }
    pub fn hover_frame(&self, v: View, p: (i64, i64), visible: bool) -> Option<usize> {
        if visible && let Some((i, _)) = self.handle(v, p) {
            return Some(i);
        }
        self.frame_at(v, p, visible)
    }
    pub fn grip_cursor(&self, v: View, p: (i64, i64)) -> Option<CursorIcon> {
        let axis = self
            .resizing
            .as_ref()
            .map(|g| g.axis)
            .or_else(|| self.handle(v, p).map(|h| h.1))?;
        Some(match axis {
            (0, _) => CursorIcon::NsResize,
            (_, 0) => CursorIcon::EwResize,
            (a, b) if a == b => CursorIcon::NwseResize,
            _ => CursorIcon::NeswResize,
        })
    }
    pub fn can_scale(&self) -> bool {
        self.resizing
            .as_ref()
            .is_some_and(|g| g.axis != (0, 0) && !g.changed)
            && self.plan.frames().len() == 1
    }
    pub fn start_resize(&mut self, v: View, p: (i64, i64)) -> Result<bool, String> {
        let Some((index, axis)) = self.handle(v, p) else {
            return Ok(false);
        };
        self.begin_transform(index, axis, p)?;
        Ok(true)
    }
    pub(super) fn begin_transform(
        &mut self,
        index: usize,
        axis: (i64, i64),
        p: (i64, i64),
    ) -> Result<(), String> {
        self.tools.lock = 0;
        self.tools.guides = [None, None];
        self.resizing = Some(Gesture {
            original: make(self.plan.frames().to_vec(), !self.magazine)?,
            selection: self.selection,
            index,
            axis,
            start: p,
            changed: false,
        });
        Ok(())
    }
    pub fn preview_resize(&mut self, v: View, p: (i64, i64)) -> Result<(), String> {
        let Some(g) = self.resizing.as_mut() else {
            return Ok(());
        };
        let mut frames = g.original.frames().to_vec();
        let before = bounds(&frames[g.index]);
        let [mut l, mut t, mut r, mut b] = before;
        let delta = |n: i64| (n as f64 * 100. / f64::from(v.scale)).round() as i64;
        let mut movement = [delta(p.0 - g.start.0), delta(p.1 - g.start.1)];
        self.tools
            .snap(v, (&frames, g.index), (g.axis, &mut movement));
        let [dx, dy] = movement;
        let (pw, ph) = v.paper_size;
        if g.axis == (0, 0) {
            let dx = dx.clamp(-l, pw - r);
            let dy = dy.clamp(-t, ph - b);
            l += dx;
            r += dx;
            t += dy;
            b += dy;
        }
        match g.axis.0 {
            -1 => l = (l + dx).clamp(0, r - 48),
            1 => r = (r + dx).clamp(l + 48, pw),
            _ => {}
        }
        match g.axis.1 {
            -1 => t = (t + dy).clamp(0, b - 28),
            1 => b = (b + dy).clamp(t + 28, ph),
            _ => {}
        }
        check_overlap(&frames, g.index, self.page, [l, t, r, b])?;
        let f = &mut frames[g.index];
        f.origin = Point::new(len(l)?, len(t)?);
        f.size = ok(Size::new(len(r - l)?, len(b - t)?))?;
        let plan = make(frames, !self.magazine)?;
        if let Some(proxy) = &mut self.proxy {
            preview_title(proxy, plan)?;
            proxy.tools.guides = self.tools.guides;
            g.changed = before != [l, t, r, b];
            return Ok(());
        }
        if let Some(host) = &mut self.flow {
            let mut text = host.template.clone();
            Self::snapshot_version(&plan, ok(self.story.read(&self.story.stamp()))?, &mut text)?;
            let preview = host.preview(text, &self.font)?;
            let sel =
                preview.project_range((g.selection.0.source, g.selection.1.source), g.selection)?;
            ok(self.story.adopt_hosts(&preview.story))?;
            self.slots = preview.slots;
            self.plan = preview.plan;
            self.selection = sel;
            self.preferred = sel.1.point.x;
            g.changed = before != [l, t, r, b];
            return Ok(());
        }
        let placed = ok(self.story.place(&self.story.stamp(), &plan, &self.font))?;
        if let Some(pos) = placed.remainder() {
            return Err(match pos.0 {
                0 => "The headline needs more room.",
                _ => "The body text needs more room.",
            }
            .into());
        }
        let lookup = |c: Caret| -> Result<Caret, String> {
            let stops = ok(placed.carets(c.source))?;
            remap_caret(&stops, c)
        };
        let sel = (lookup(g.selection.0)?, lookup(g.selection.1)?);
        self.plan = plan;
        self.selection = sel;
        self.preferred = sel.1.point.x;
        g.changed = before != [l, t, r, b];
        Ok(())
    }
    pub fn gesture_origin(&self) -> usize {
        self.resizing.as_ref().map_or_else(
            || self.slot_index(),
            |g| g.selection.1.frame.get() as usize - 1,
        )
    }
    pub fn finish_resize(&mut self, commit: bool) {
        self.tools.guides = [None, None];
        self.tools.lock = 0;
        self.tools.modal = false;
        let Some(g) = self.resizing.take() else {
            return;
        };
        let proxy = self.proxy.take();
        if commit && g.changed && proxy.is_none() {
            let growth = self.flow.as_ref().map(|f| f.growth()).unwrap_or_default();
            self.record(Step::Geometry(g.original, g.selection, growth));
            return;
        }
        if let Some(proxy) = proxy
            && commit
            && g.changed
        {
            self.plan = proxy.plan;
            let before = self.undo.len();
            let result = self.title_size(None);
            finish_scale(self, g, before, result.is_ok());
            return;
        }
        self.flow = None;
        self.plan = g.original;
        self.restore_selection(g.selection);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn title_stays_separate() -> Result<(), String> {
        let cap = crate::capture()?;
        let mut e = sample(&cap)?;
        let v = View::fit((816, 560));
        assert!(e.frame_label(0).starts_with("Headline"));
        assert!(e.frame_label(1).starts_with("Body column 1 of 2"));
        assert!(e.start_resize(v, (408, 114))?);
        e.preview_resize(v, (408, 151))?;
        let ui = e.current()?;
        for row in ui.layout().page_lines(e.page) {
            let c = ok(row)?.first;
            assert_eq!(c.source.0 == 0, c.frame.get() == 1);
        }
        assert!(e.preview_resize(v, (408, 80)).is_err());
        assert_eq!(bounds(&e.plan.frames()[0])[3], 151);
        e.finish_resize(false);
        assert_eq!(bounds(&e.plan.frames()[0])[3], 114);
        assert!(e.undo.is_empty());
        Ok(())
    }
    #[test]
    fn resize_reflows_and_undo_interleaves() -> Result<(), String> {
        let cap = crate::capture()?;
        for mode in [
            Composition::Greedy,
            Composition::Balanced,
            Composition::KnuthPlass,
        ] {
            let mut e = sample(&cap)?;
            e.select_all()?;
            e.format(Format::Compose(mode))?;
            e.point((55, 175), false)?;
            e.edit(Command::Text("A"))?;
            let original = e.image()?;
            let selection = e.range();
            let n = e.undo.len();
            let v = View::fit((816, 560));
            assert!(e.start_resize(v, (384, 437))?);
            e.preview_resize(v, (370, 440))?;
            e.preview_resize(v, (340, 460))?;
            e.preview_resize(v, (435, 460))?;
            assert_eq!(bounds(&e.plan.frames()[1])[2], 432);
            assert!(e.preview_resize(v, (450, 460)).is_err());
            e.preview_resize(v, (340, 460))?;
            assert!(e.preview_resize(v, (120, 200)).is_err());
            e.finish_resize(true);
            assert_eq!(e.undo.len(), n + 1);
            assert_eq!(e.range(), selection);
            assert_eq!(bounds(&e.plan.frames()[1]), [48, 162, 340, 460]);
            let resized = e.image()?;
            assert_ne!(resized, original);
            e.edit(Command::Text("B"))?;
            e.history(false)?;
            assert_eq!(e.image()?, resized);
            e.history(false)?;
            assert_eq!(e.image()?, original);
            e.history(true)?;
            assert_eq!(e.image()?, resized);
            e.history(true)?;
            assert_ne!(e.image()?, resized);
        }
        Ok(())
    }
    #[test]
    fn all_grips_at_zoom() -> Result<(), String> {
        let cap = crate::capture()?;
        let mut e = sample(&cap)?;
        let mut v = View::fit((1120, 640));
        v.zoom((560, 320), true);
        v.pan(-8, 4);
        let rect = e.frame_rects(v).nth(1).unwrap().1;
        for (a, b, x, y) in handles(rect) {
            assert!(e.start_resize(v, (x, y))?);
            e.preview_resize(v, (x + a * 11, y + b * 11))?;
            let [l, t, r, d] = bounds(&e.plan.frames()[1]);
            assert_eq!((r - l, d - t), (336 + a.abs() * 10, 275 + b.abs() * 10));
            e.finish_resize(false);
        }
        Ok(())
    }
}
#[cfg(test)]
#[test]
fn resize_prefix_and_overset_recovery() -> Result<(), String> {
    let cap = crate::capture()?;
    for mode in [
        Composition::Greedy,
        Composition::Balanced,
        Composition::KnuthPlass,
    ] {
        check_resize_mode(&cap, mode)?;
    }
    Ok(())
}
fn check_overlap(
    frames: &[Frame<'_>],
    index: usize,
    page: Identity,
    [l, t, r, b]: [i64; 4],
) -> Result<(), String> {
    for (i, other) in frames.iter().enumerate() {
        if i == index || other.page != page {
            continue;
        }
        let [x, y, w, h] = bounds(other);
        if l < w && r > x && t < h && b > y {
            return Err("Frames cannot overlap. Move back to continue resizing.".into());
        }
    }
    Ok(())
}
fn preview_title(proxy: &mut Editor<'_>, plan: Plan<'static>) -> Result<(), String> {
    let old = std::mem::replace(&mut proxy.plan, plan);
    if let Err(reason) = proxy.title_size(None) {
        proxy.plan = old;
        return Err(reason);
    }
    Ok(())
}
fn record_scale(editor: &mut Editor<'_>, g: Gesture, before: usize) {
    if editor.undo.len() > before {
        editor.undo.pop();
        editor
            .undo
            .push(Step::Scaled(g.original, g.selection, vec![]));
    } else {
        editor.record(Step::Geometry(g.original, g.selection, vec![]));
    }
}
#[cfg(test)]
fn check_resize_mode(cap: &Capture, mode: Composition) -> Result<(), String> {
    let mut e = sample(cap)?;
    e.select_all()?;
    e.format(Format::Compose(mode))?;
    let original = e.plan.frames().to_vec();
    let reference = e.current()?.layout().rows().to_vec();
    let prefix = reference.partition_point(|r| r.slot.room < 2);
    assert!(prefix > 0 && prefix < reference.len());
    let mut cold = Fonts::load()?;
    cold.cold = true;
    let mut saw_overset = false;
    for (width, height) in [
        (300, 320),
        (280, 200),
        (48, 28),
        (336, 348),
        (325, 348),
        (336, 348),
    ] {
        let mut frames = original.clone();
        frames[2].size = ok(Size::new(len(width)?, len(height)?))?;
        let plan = make(frames, true)?;
        let stamp = e.story.stamp();
        e.font.calls.set(0);
        let hot = e.story.place(&stamp, &plan, &e.font);
        let full = e.story.place(&stamp, &plan, &cold);
        match (hot, full) {
            (Ok(a), Ok(b)) => {
                saw_overset |= a.remainder().is_some();
                assert_eq!(a.remainder(), b.remainder());
                assert!(a.rows() == b.rows());
                assert!(e.font.calls.get() <= a.rows().len() - prefix);
                assert!(
                    reference[..prefix]
                        .iter()
                        .zip(a.rows())
                        .all(|(old, new)| std::sync::Arc::ptr_eq(&old.run, &new.run))
                );
            }
            (Err(a), Err(b)) => assert_eq!(format!("{a:?}"), format!("{b:?}")),
            _ => return Err("resize results differ".into()),
        }
    }
    assert!(saw_overset);
    assert_eq!(e.current()?.layout().rows(), reference);
    Ok(())
}
fn finish_scale(editor: &mut Editor<'_>, g: Gesture, before: usize, success: bool) {
    if success {
        record_scale(editor, g, before);
    } else {
        editor.plan = g.original;
        editor.restore_selection(g.selection);
    }
}

pub(crate) struct Prepared(Plan<'static>, Selection);
impl Editor<'_> {
    pub(crate) fn plan_rect(
        &self,
        index: usize,
        [x, y, w, h]: [i64; 4],
    ) -> Result<Prepared, String> {
        let mut frames = self.plan.frames().to_vec();
        let f = frames.get_mut(index).ok_or("Missing frame")?;
        f.origin = Point::new(len(x)?, len(y)?);
        f.size = ok(Size::new(len(w)?, len(h)?))?;
        let plan = make(frames, false)?;
        let placed = ok(self.story.place(&self.story.stamp(), &plan, &self.font))?;
        if placed.remainder().is_some() {
            return Err("Overset. Enlarge the frame or shorten the story.".into());
        }
        let map = |c: Caret| remap_caret(&ok(placed.carets(c.source))?, c);
        let selection = (map(self.selection.0)?, map(self.selection.1)?);
        Ok(Prepared(plan, selection))
    }
    pub(crate) fn install_rect(&mut self, Prepared(plan, selection): Prepared) {
        self.plan = plan;
        self.selection = selection;
        self.preferred = selection.1.point.x;
        self.revision += 1;
    }
}
