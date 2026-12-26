use super::*;
use winit::window::CursorIcon;
mod cancel;
mod finish;
mod geometry;
mod preview;
pub(crate) const CANCEL_PENDING: &str = "The original frame could not be restored. Retry Cancel (Esc or F5). Return to the original frame (F6) keeps unsaved edits.";
pub(super) struct Gesture<'a> {
    hosts: Option<verity_door::story::HostTrial<'a>>,
    slots: Vec<Identity>,
    preferred: Length,
    page: Identity,
    conflict: bool,
    cancelling: bool,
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
        self.guard_sync()?;
        if self.resizing.is_some() {
            return Err("Finish the current frame first".into());
        }
        let original = make(self.plan.frames().to_vec(), !self.magazine)?;
        #[cfg(test)]
        crate::editor::resize_fault::stop(crate::editor::resize_fault::Fault::Prepare)?;
        let hosts = self
            .flow
            .as_ref()
            .map(|_| ok(self.story.host_trial()))
            .transpose()?;
        self.tools.lock = 0;
        self.tools.guides = [None, None];
        self.resizing = Some(Gesture {
            hosts,
            slots: self.slots.clone(),
            preferred: self.preferred,
            page: self.page,
            conflict: false,
            cancelling: false,
            original,
            selection: self.selection,
            index,
            axis,
            start: p,
            changed: false,
        });
        Ok(())
    }
    // The displayed resize plan is provisional, including on a full rescan.
    pub(crate) fn snapshot_committed(&self, t: &mut crate::book::Text) -> Result<(), String> {
        let Some(g) = &self.resizing else {
            return self.snapshot(t);
        };
        self.snapshot_plan(&g.original, t)?;
        Self::snapshot_version(&g.original, ok(self.story.read(&self.story.stamp()))?, t);
        Ok(())
    }

    pub fn gesture_origin(&self) -> usize {
        self.resizing.as_ref().map_or_else(
            || self.slot_index(),
            |g| g.selection.1.frame.get() as usize - 1,
        )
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
        self.flow = None;
        self.plan = plan;
        self.selection = selection;
        self.preferred = selection.1.point.x;
        self.revision += 1;
    }
}

#[cfg(test)]
mod tests;
