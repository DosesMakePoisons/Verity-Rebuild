use super::*;
use resize::bounds;
#[derive(Default, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    #[default]
    Text,
    Grab,
    Extend,
    Gap,
    Paragraph,
}
type Axis = (i64, i64);
type Hit = (usize, Axis);
#[derive(Clone, Copy)]
struct Gap {
    at: P,
    left: i64,
    right: i64,
    y: i64,
    advance: i64,
    base: i64,
}
#[derive(Default)]
pub struct Tools {
    pub mode: Mode,
    pub edge: Option<Hit>,
    pub lock: u8,
    pub modal: bool,
    // Toggle mask relative to default-on master, edge, vertex and center. Grid starts off.
    pub disabled: u8,
    pub bypass: bool,
    pub peers: Vec<[i64; 4]>,
    pub guides: [Option<i64>; 2],
    gap: Option<(Gap, i64, i64)>,
}
impl Tools {
    pub fn spacing(&self) -> bool {
        matches!(self.mode, Mode::Gap | Mode::Paragraph)
    }
    pub fn adjusting(&self) -> bool {
        self.gap.is_some()
    }
    pub fn enabled(&self, bit: u8) -> bool {
        (self.disabled ^ 16) & bit == 0
    }
    pub fn snap(
        &mut self,
        v: View,
        frames: &[Frame<'_>],
        index: usize,
        axis: Axis,
        d: &mut [i64; 2],
    ) {
        self.guides = [None, None];
        let rect = bounds(&frames[index]);
        let moving = axis == (0, 0);
        let free = [
            self.lock != 2 && (moving || axis.0 != 0),
            self.lock != 1 && (moving || axis.1 != 0),
        ];
        for k in 0..2 {
            if !free[k] {
                d[k] = 0;
            }
        }
        if self.bypass || !self.enabled(1) || *d == [0, 0] {
            return;
        }
        let targets = frames
            .iter()
            .enumerate()
            .filter(|(i, f)| *i != index && f.page == frames[index].page)
            .map(|(_, f)| bounds(f))
            .chain(self.peers.iter().copied())
            .chain([[0, 0, v.paper_size.0, v.paper_size.1]])
            .collect::<Vec<_>>();
        let radius = 600 / i64::from(v.scale);
        let anchors = |k: usize| {
            if moving {
                vec![rect[k], rect[k + 2]]
            } else {
                vec![rect[k + if [axis.0, axis.1][k] > 0 { 2 } else { 0 }]]
            }
        };
        if self.enabled(4) && free == [true, true] {
            let mut best = radius * radius + 1;
            for x in anchors(0) {
                for y in anchors(1) {
                    for &[l, t, r, b] in &targets {
                        for a in [l, r] {
                            for c in [t, b] {
                                let score = (a - x - d[0]).pow(2) + (c - y - d[1]).pow(2);
                                if score < best {
                                    best = score;
                                    self.guides = [Some(a), Some(c)];
                                }
                            }
                        }
                    }
                }
            }
            if best <= radius * radius {
                for (k, delta) in d.iter_mut().enumerate() {
                    let target = self.guides[k].unwrap();
                    let src = anchors(k)
                        .into_iter()
                        .min_by_key(|a| (target - a - *delta).abs())
                        .unwrap();
                    *delta = target - src;
                }
                return;
            }
        }
        for k in 0..2 {
            if !free[k] || d[k] == 0 {
                continue;
            }
            let mut best = radius + 1;
            let mut correction = 0;
            let mut sources = anchors(k);
            if moving && self.enabled(8) {
                sources.push((rect[k] + rect[k + 2]) / 2);
            }
            for a in sources {
                let (edge, center, grid) = (self.enabled(2), self.enabled(8), self.enabled(16));
                let mut consider = |target: i64| {
                    let change = target - a - d[k];
                    if change.abs() < best {
                        best = change.abs();
                        correction = change;
                        self.guides[k] = Some(target);
                    }
                };
                for target in &targets {
                    if edge {
                        consider(target[k]);
                        consider(target[k + 2]);
                    }
                    if center {
                        consider((target[k] + target[k + 2]) / 2);
                    }
                }
                if grid {
                    consider(((a + d[k] + 6).div_euclid(12)) * 12);
                }
            }
            d[k] += correction;
        }
    }
}
impl Editor<'_> {
    pub fn edge_at(&self, v: View, (x, y): Axis) -> Option<Hit> {
        self.frame_rects(v).find_map(|(i, [l, t, r, b])| {
            if x < l - 4 || x > r + 4 || y < t - 4 || y > b + 4 {
                return None;
            }
            [
                (x.abs_diff(l), (-1, 0)),
                (x.abs_diff(r), (1, 0)),
                (y.abs_diff(t), (0, -1)),
                (y.abs_diff(b), (0, 1)),
            ]
            .into_iter()
            .min_by_key(|p| p.0)
            .filter(|p| p.0 <= 4)
            .map(|(_, axis)| (i, axis))
        })
    }
    pub fn mode(&mut self, m: Mode) {
        self.tools.mode = m;
        self.tools.edge = None;
        self.tools.gap = None;
    }
    pub fn tool_cursor(&self, v: View, p: Axis) -> Option<winit::window::CursorIcon> {
        use winit::window::CursorIcon as C;
        if let Some((_, (x, _))) = self.tools.edge
            && self.edge_at(v, p) == self.tools.edge
        {
            return Some(if x == 0 { C::NsResize } else { C::EwResize });
        }
        self.hover_frame(v, p, true)?;
        match self.tools.mode {
            Mode::Grab => Some(C::Move),
            Mode::Extend => Some(self.grip_cursor(v, p).unwrap_or(C::Crosshair)),
            Mode::Gap | Mode::Paragraph => Some(C::NsResize),
            Mode::Text => None,
        }
    }
    pub fn start_tool(&mut self, v: View, p: Axis, modal: bool) -> Result<bool, String> {
        if self.tools.spacing() && !modal {
            if let Some(g) = self
                .gaps(v)?
                .into_iter()
                .filter(|g| p.0 >= g.left - 6 && p.0 <= g.right + 6 && p.1.abs_diff(g.y) <= 7)
                .min_by_key(|g| p.1.abs_diff(g.y))
            {
                self.tools.gap = Some((g, p.1, g.advance));
                return Ok(true);
            }
            return Ok(false);
        }
        let hit = self
            .hover_frame(v, p, true)
            .or_else(|| self.edge_at(v, p).map(|e| e.0));
        let selected = self.tools.edge.filter(|e| modal || hit == Some(e.0));
        let Some(i) = selected.map(|e| e.0).or(hit) else {
            return Ok(false);
        };
        let axis = if let Some((_, axis)) = selected {
            axis
        } else if self.tools.mode == Mode::Extend && !modal {
            let [l, t, r, b] = self.frame_rects(v).find(|f| f.0 == i).unwrap().1;
            let side = |a, b, x| {
                if x < a + (b - a) / 3 {
                    -1
                } else if x > b - (b - a) / 3 {
                    1
                } else {
                    0
                }
            };
            self.handle(v, p)
                .or_else(|| self.edge_at(v, p))
                .map(|h| h.1)
                .unwrap_or_else(|| {
                    let a = (side(l, r, p.0), side(t, b, p.1));
                    if a == (0, 0) { (1, 1) } else { a }
                })
        } else {
            (0, 0)
        };
        self.begin_transform(i, axis, p)?;
        self.tools.modal = modal;
        Ok(true)
    }
    fn gaps(&self, v: View) -> Result<Vec<Gap>, String> {
        let mut gaps = vec![];
        let ui = self.current()?;
        let read = ok(self.story.read(&self.story.stamp()))?;
        let mut prev: Option<Caret> = None;
        for line in ui.layout().page_lines(self.page) {
            let c = ok(line)?.first;
            if let Some(a) = prev
                && c.frame == a.frame
                && c.source.0 == a.source.0
            {
                let f = self
                    .plan
                    .frames()
                    .iter()
                    .find(|f| f.key == c.frame)
                    .ok_or("Frame")?;
                let [l, _, r, _] = bounds(f);
                let advance = c.point.y.count() - a.point.y.count();
                let measure = ok(read.measure(c.source.0))?;
                let style = measure.formats();
                let y = c.point.y.count() - (advance + style.size.count() * 3 / 5) / 2;
                gaps.push(Gap {
                    at: c.source,
                    left: v.screen(l, 0).0,
                    right: v.screen(r, 0).0,
                    y: v.screen(0, y).1,
                    advance,
                    base: style.leading.count(),
                });
            }
            prev = Some(c);
        }
        Ok(gaps)
    }
    pub fn drag_gap(&mut self, v: View, y: i64) {
        if let Some((g, start, n)) = &mut self.tools.gap {
            *n = (g.advance + ((y - *start) as f64 * 100. / f64::from(v.scale)).round() as i64)
                .clamp(8, 96);
        }
    }
    pub fn finish_gap(&mut self, commit: bool) -> Result<(), String> {
        let actions = if commit {
            self.gap_actions()
        } else {
            Ok(Vec::new())
        };
        self.tools.gap = None;
        let actions = actions?;
        if actions.is_empty() {
            return Ok(());
        }
        self.apply(&actions, (self.selection.0.source, self.selection.1.source))
    }
    pub(super) fn gap_actions(&self) -> Result<Vec<Action<'static>>, String> {
        let Some((g, _, n)) = self.tools.gap else {
            return Ok(vec![]);
        };
        if n == g.advance {
            return Ok(vec![]);
        }
        let mut actions = vec![];
        if self.tools.mode == Mode::Gap {
            actions.push(Action::LineAdvance(
                g.at,
                if n == g.base { 0 } else { n as u8 },
            ));
        } else {
            let read = ok(self.story.read(&self.story.stamp()))?;
            let p = ok(read.paragraph(g.at.0))?;
            let mut f = p.local();
            f.leading = Some(len(n)?);
            actions.push(Action::Format(g.at.0, f));
            for (byte, _) in p.text().char_indices() {
                if p.advance_at(byte).is_some() {
                    actions.push(Action::LineAdvance(P(g.at.0, byte), 0));
                }
            }
        }
        Ok(actions)
    }
    pub(super) fn draw_tools(&self, v: View, out: &mut [u32]) {
        let (w, h) = (v.size.0 as i64, v.size.1 as i64);
        if let Some(x) = self.tools.guides[0] {
            let x = v.screen(x, 0).0;
            v.rect(out, [x, 0, x + 1, h], 0xd44489);
        }
        if let Some(y) = self.tools.guides[1] {
            let y = v.screen(0, y).1;
            v.rect(out, [0, y, w, y + 1], 0xd44489);
        }
        if !self.tools.spacing() {
            return;
        }
        if !self.tools.adjusting()
            && let Ok(gaps) = self.gaps(v)
        {
            for g in gaps {
                v.rect(out, [g.left, g.y, g.right, g.y + 1], 0x91bfc0);
                v.rect(out, [g.right - 18, g.y - 3, g.right - 4, g.y + 4], 0x008679);
            }
        }
        if let Some((g, _, n)) = self.tools.gap {
            let y = g.y + (n - g.advance) * v.scale as i64 / 100;
            v.rect(out, [g.left, y - 1, g.right, y + 1], 0xd44489);
            let label = format!(
                "{}  {}",
                if self.tools.mode == Mode::Gap {
                    "Line advance"
                } else {
                    "Leading"
                },
                n
            );
            v.rect(out, [g.right - 134, y - 26, g.right, y - 3], 0xe6f7f4);
            self.font.label(
                v,
                out,
                &label,
                (g.right - 128, y - 10),
                14,
                Ink {
                    family: 1,
                    color: 3,
                    ..Ink::default()
                },
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn snapping_and_bypass() -> Result<(), String> {
        let cap = crate::capture()?;
        let mut e = sample(&cap)?;
        let v = View::fit((816, 560));
        let frames = e.plan.frames();
        for (enabled, axis, delta, expected) in [
            (2, (1, 0), [44, 0], [48, 0]),
            (4, (1, 1), [45, 70], [48, 73]),
            (8, (1, 0), [21, 0], [24, 0]),
            (16, (1, 0), [10, 0], [12, 0]),
        ] {
            e.tools.disabled = 14 ^ enabled;
            let mut d = delta;
            e.tools.snap(v, frames, 1, axis, &mut d);
            assert_eq!(d, expected);
            e.tools.bypass = true;
            d = delta;
            e.tools.snap(v, frames, 1, axis, &mut d);
            assert_eq!(d, delta);
            e.tools.bypass = false;
        }
        let mut d = [45, 70];
        e.tools.disabled = 1;
        e.tools.snap(v, frames, 1, (1, 1), &mut d);
        assert_eq!(d, [45, 70]);
        Ok(())
    }
    #[test]
    fn constrained_move_extend_and_cancel() -> Result<(), String> {
        let cap = crate::capture()?;
        let mut e = sample(&cap)?;
        let v = View::fit((816, 560));
        e.tools.bypass = true;
        e.mode(Mode::Grab);
        assert!(e.start_tool(v, (200, 220), false)?);
        e.tools.lock = 1;
        e.preview_resize(v, (220, 245))?;
        assert_eq!(bounds(&e.plan.frames()[1]), [68, 162, 404, 437]);
        e.tools.lock = 2;
        e.preview_resize(v, (220, 245))?;
        assert_eq!(bounds(&e.plan.frames()[1]), [48, 187, 384, 462]);
        e.finish_resize(false);
        assert_eq!(bounds(&e.plan.frames()[1]), [48, 162, 384, 437]);
        e.mode(Mode::Extend);
        e.start_tool(v, (350, 420), false)?;
        e.tools.lock = 1;
        e.preview_resize(v, (370, 445))?;
        e.finish_resize(true);
        assert_eq!(bounds(&e.plan.frames()[1]), [48, 162, 404, 437]);
        e.history(false)?;
        assert_eq!(bounds(&e.plan.frames()[1]), [48, 162, 384, 437]);
        Ok(())
    }
    #[test]
    fn line_then_paragraph_preview_and_undo() -> Result<(), String> {
        let cap = crate::capture()?;
        let mut e = sample(&cap)?;
        let v = View::fit((816, 560));
        e.mode(Mode::Gap);
        let start = e.image()?;
        let gap = e.gaps(v)?[0];
        assert!(e.start_tool(v, (gap.left + 12, gap.y), false)?);
        e.drag_gap(v, gap.y + 7);
        let trial = e.image()?;
        assert_ne!(trial, start);
        e.finish_gap(false)?;
        assert_eq!(e.image()?, start);
        assert!(e.undo.is_empty());
        e.start_tool(v, (gap.left + 12, gap.y), false)?;
        e.drag_gap(v, gap.y + 7);
        e.finish_gap(true)?;
        let gaps = e.gaps(v)?;
        assert_eq!((gaps[0].advance, gaps[1].advance), (32, 25));
        assert_eq!(e.undo.len(), 1);
        e.mode(Mode::Paragraph);
        let gap = gaps[1];
        e.start_tool(v, (gap.left + 12, gap.y), false)?;
        e.drag_gap(v, gap.y + 3);
        e.finish_gap(true)?;
        let gaps = e.gaps(v)?;
        assert_eq!((gaps[0].advance, gaps[1].advance), (28, 28));
        e.history(false)?;
        assert_eq!(e.gaps(v)?[0].advance, 32);
        e.history(false)?;
        assert_eq!(e.image()?, start);
        Ok(())
    }
}
