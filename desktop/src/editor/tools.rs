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
    // Only the lower guide carries a vertical scale.
    scale: Option<u8>,
    interior: bool,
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
        (frames, index): (&[Frame<'_>], usize),
        (axis, d): (Axis, &mut [i64; 2]),
    ) {
        self.guides = [None, None];
        let rect = bounds(&frames[index]);
        let moving = axis == (0, 0);
        let free = [
            self.lock != 2 && (moving || axis.0 != 0),
            self.lock != 1 && (moving || axis.1 != 0),
        ];
        for k in (0..2).filter(|&k| !free[k]) {
            d[k] = 0;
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
        let snap = Snap {
            axis,
            rect,
            targets,
            radius,
        };
        if self.enabled(4)
            && free == [true, true]
            && let Some(point) = snap.corner(*d)
        {
            self.guides = point.map(Some);
            snap.align(point, d);
            return;
        }
        for k in (0..2).filter(|&k| free[k]) {
            (self.guides[k], d[k]) = snap.axis_delta(self, k, d[k]);
        }
    }
}
impl Editor<'_> {
    pub fn edge_at(&self, v: View, (x, y): Axis) -> Option<Hit> {
        self.frame_rects(v)
            .find_map(|(i, rect)| edge_hit(i, rect, (x, y)))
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
            return Some(match x {
                0 => C::NsResize,
                _ => C::EwResize,
            });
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
            let gap = self
                .line_guides(v)?
                .into_iter()
                .filter(|g| p.0 >= g.left - 16 && p.0 <= g.right + 16 && p.1.abs_diff(g.y) <= 7)
                .min_by_key(|g| g.distance(p));
            self.tools.gap = gap.map(|g| (g, p.1, g.advance));
            return Ok(self.tools.gap.is_some());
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
            self.handle(v, p)
                .or_else(|| self.edge_at(v, p))
                .map(|h| h.1)
                .unwrap_or_else(|| corner_axis([l, t, r, b], p))
        } else {
            (0, 0)
        };
        self.begin_transform(i, axis, p)?;
        self.tools.modal = modal;
        Ok(true)
    }
    #[cfg(test)]
    fn gaps(&self, v: View) -> Result<Vec<Gap>, String> {
        Ok(self
            .line_guides(v)?
            .into_iter()
            .filter(|g| g.interior && g.scale.is_none())
            .collect())
    }
    fn line_guides(&self, v: View) -> Result<Vec<Gap>, String> {
        line_gaps(self, v)
    }
    pub fn drag_gap(&mut self, v: View, y: i64) {
        if let Some((g, start, n)) = &mut self.tools.gap {
            let delta = ((y - *start) as f64 * 100. / f64::from(v.scale)).round() as i64;
            *n = g.dragged(delta);
        }
    }
    pub(super) fn preview_scale(&self, at: P, stored: u8) -> u8 {
        self.tools
            .gap
            .filter(|(g, _, _)| g.at == at && g.scale.is_some())
            .map_or(stored, |(g, _, n)| g.percent(n))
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
        if g.scale.is_some() {
            return Ok(vec![Action::LineHeight(g.at, g.percent(n))]);
        }
        let mut actions = vec![];
        if self.tools.mode == Mode::Gap {
            return Ok(vec![Action::LineAdvance(
                g.at,
                u8::from(n != g.base) * n as u8,
            )]);
        }
        let read = ok(self.story.read(&self.story.stamp()))?;
        let p = ok(read.paragraph(g.at.0))?;
        let mut f = p.local();
        f.leading = Some(len(n)?);
        actions.push(Action::Format(g.at.0, f));
        for (byte, _) in p
            .text()
            .char_indices()
            .filter(|(i, _)| p.advance_at(*i).is_some())
        {
            actions.push(Action::LineAdvance(P(g.at.0, byte), 0));
        }
        Ok(actions)
    }
    pub(crate) fn draw_tools(&self, v: View, out: &mut [u32]) {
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
            && let Ok(gaps) = self.line_guides(v)
        {
            paint_gaps(v, out, gaps);
        }
        if let Some((g, _, n)) = self.tools.gap {
            let y = g.y + (n - g.advance) * v.scale as i64 / 100;
            v.rect(out, [g.left, y - 1, g.right, y + 1], 0xd44489);
            let label = g.label(n, self.tools.mode);
            v.rect(out, [g.right - 134, y - 26, g.right, y - 3], 0xe6f7f4);
            self.font.label(
                (v, out),
                (&label, (g.right - 128, y - 10)),
                (
                    14,
                    Ink {
                        family: 1,
                        color: 3,
                        ..Ink::default()
                    },
                ),
            );
        }
    }
}
impl Gap {
    fn label(self, n: i64, mode: Mode) -> String {
        if self.scale.is_some() {
            return format!("Height  {}%", self.percent(n));
        }
        if !self.interior {
            return format!("First advance  {n}");
        }
        if mode == Mode::Paragraph {
            format!("Leading  {n}")
        } else {
            format!("Line advance  {n}")
        }
    }
    fn distance(self, (x, y): Axis) -> u64 {
        let knob = if self.scale.is_some() {
            self.left - 7
        } else {
            self.right + 7
        };
        y.abs_diff(self.y) + u64::from(x.abs_diff(knob) > 10) * 5
    }
    fn dragged(self, delta: i64) -> i64 {
        if self.scale.is_none() {
            return (self.advance + delta).clamp(8, 96);
        }
        let height = verity_door::story::Paragraph::guide_height;
        (self.advance + delta).clamp(height(self.base, 25), height(self.base, 250))
    }
    fn percent(self, n: i64) -> u8 {
        if n == self.advance {
            return self.scale.unwrap_or(100);
        }
        if n == verity_door::story::Paragraph::guide_height(self.base, 100) {
            return 100;
        }
        ((n * 500 + 2 * self.base) / (4 * self.base)).clamp(25, 250) as u8
    }
}
fn line_gaps(editor: &Editor<'_>, v: View) -> Result<Vec<Gap>, String> {
    let mut gaps = vec![];
    let ui = editor.current()?;
    let read = ok(editor.story.read(&editor.story.stamp()))?;
    let mut prev: Option<Caret> = None;
    for line in ui.layout().page_lines(editor.page) {
        let c = ok(line)?.first;
        let interior = prev
            .replace(c)
            .is_some_and(|a| a.frame == c.frame && a.source.0 == c.source.0);
        let p = ok(read.paragraph(c.source.0))?;
        if c.source.1 >= p.text().len() || (!interior && editor.tools.mode == Mode::Paragraph) {
            continue;
        }
        let f = editor
            .plan
            .frames()
            .iter()
            .find(|f| f.key == c.frame)
            .ok_or("Frame")?;
        let [l, _, r, _] = bounds(f);
        let measure = ok(read.measure(c.source.0))?;
        let style = measure.formats();
        let base = style.leading.count();
        let advance = p.advance_at(c.source.1).map_or(base, i64::from);
        let scale = p.height_at(c.source.1);
        let size = style.size.count();
        let height = verity_door::story::Paragraph::guide_height(size, scale);
        let baseline = c.point.y.count();
        let top = Gap {
            at: c.source,
            left: v.screen(l, 0).0,
            right: v.screen(r, 0).0,
            y: v.screen(0, baseline - height).1,
            advance,
            base,
            scale: None,
            interior,
        };
        gaps.push(top);
        if editor.tools.mode == Mode::Gap {
            gaps.push(Gap {
                scale: Some(scale),
                base: size,
                advance: height,
                y: v.screen(0, baseline).1,
                ..top
            });
        }
    }
    Ok(gaps)
}
struct Snap {
    axis: Axis,
    rect: [i64; 4],
    targets: Vec<[i64; 4]>,
    radius: i64,
}
impl Snap {
    fn anchors(&self, k: usize) -> Vec<i64> {
        let axis = self.axis;
        let rect = self.rect;
        let far = usize::from([axis.0, axis.1][k] > 0) * 2;
        if axis == (0, 0) {
            vec![rect[k], rect[k + 2]]
        } else {
            vec![rect[k + far]]
        }
    }
    fn corner(&self, d: [i64; 2]) -> Option<[i64; 2]> {
        let mut best = self.radius * self.radius + 1;
        let mut found = None;
        let origins = self
            .anchors(0)
            .into_iter()
            .flat_map(|x| self.anchors(1).into_iter().map(move |y| [x, y]));
        for [x, y] in origins {
            let (score, point) = self.closest([x + d[0], y + d[1]])?;
            (best, found) = std::cmp::min_by_key((best, found), (score, Some(point)), |p| p.0);
        }
        found
    }
    fn closest(&self, [x, y]: [i64; 2]) -> Option<(i64, [i64; 2])> {
        self.targets
            .iter()
            .flat_map(|&[l, t, r, b]| [[l, t], [l, b], [r, t], [r, b]])
            .map(|[a, c]| ((a - x).pow(2) + (c - y).pow(2), [a, c]))
            .min_by_key(|p| p.0)
    }
    fn align(&self, point: [i64; 2], d: &mut [i64; 2]) {
        for (k, delta) in d.iter_mut().enumerate() {
            let target = point[k];
            let src = self
                .anchors(k)
                .into_iter()
                .min_by_key(|a| (target - a - *delta).abs())
                .unwrap();
            *delta = target - src;
        }
    }
    fn axis_delta(&self, tools: &Tools, k: usize, delta: i64) -> (Option<i64>, i64) {
        if delta == 0 {
            return (None, 0);
        }
        let mut guide = None;
        let rect = self.rect;
        let moving = self.axis == (0, 0);
        let mut best = self.radius + 1;
        let mut correction = 0;
        let mut sources = self.anchors(k);
        if moving && tools.enabled(8) {
            sources.push((rect[k] + rect[k + 2]) / 2);
        }

        let (edge, center, grid) = (tools.enabled(2), tools.enabled(8), tools.enabled(16));
        for a in sources {
            let pos = a + delta;
            let candidates = self
                .targets
                .iter()
                .flat_map(|t| axis_points(t, k, edge, center))
                .chain(grid.then_some((pos + 6).div_euclid(12) * 12));
            let nearest = candidates
                .map(|t| ((t - pos).abs(), t - pos, Some(t)))
                .min_by_key(|p| p.0);
            (best, correction, guide) = std::iter::once((best, correction, guide))
                .chain(nearest)
                .min_by_key(|p| p.0)
                .unwrap();
        }
        (guide, delta + correction)
    }
}
fn axis_points(t: &[i64; 4], k: usize, edge: bool, center: bool) -> impl Iterator<Item = i64> {
    [
        edge.then_some(t[k]),
        edge.then_some(t[k + 2]),
        center.then_some((t[k] + t[k + 2]) / 2),
    ]
    .into_iter()
    .flatten()
}
fn edge_hit(i: usize, [l, t, r, b]: [i64; 4], (x, y): Axis) -> Option<Hit> {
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
}
fn corner_axis([l, t, r, b]: [i64; 4], p: Axis) -> Axis {
    let side = |a, b, x| {
        if x < a + (b - a) / 3 {
            -1
        } else if x > b - (b - a) / 3 {
            1
        } else {
            0
        }
    };
    let a = (side(l, r, p.0), side(t, b, p.1));
    if a == (0, 0) { (1, 1) } else { a }
}
fn paint_gaps(v: View, out: &mut [u32], gaps: Vec<Gap>) {
    for g in gaps {
        if g.scale.is_some() {
            v.rect(out, [g.left, g.y, g.right, g.y + 1], 0xe3aa79);
            v.rect(out, [g.left - 14, g.y - 3, g.left, g.y + 4], 0xc35418);
            continue;
        }
        v.rect(out, [g.left, g.y, g.right, g.y + 1], 0x91bfc0);
        v.rect(out, [g.right, g.y - 3, g.right + 14, g.y + 4], 0x008679);
    }
}
#[cfg(test)]
impl Editor<'_> {
    pub(crate) fn first_stops(&self) -> Result<Vec<(usize, i64)>, String> {
        let ui = self.current()?;
        let line = ok(ui.layout().page_lines(self.page).next().ok_or("No line")?)?;
        Ok(line
            .row
            .run
            .stops
            .iter()
            .map(|s| (s.byte, s.advance.result().count()))
            .collect())
    }
    pub(crate) fn line_handle(&self, v: View, index: usize) -> Result<(i64, i64), String> {
        let g = self.line_guides(v)?[index];
        Ok((
            if g.scale.is_some() {
                g.left - 7
            } else {
                g.right + 7
            },
            g.y,
        ))
    }
    pub(crate) fn divider(&self, v: View, index: usize) -> Result<(i64, i64, i64), String> {
        let g = self.gaps(v)?[index];
        Ok((g.left + 32, g.y, g.advance))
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
            e.tools.snap(v, (frames, 1), (axis, &mut d));
            assert_eq!(d, expected);
            e.tools.bypass = true;
            d = delta;
            e.tools.snap(v, (frames, 1), (axis, &mut d));
            assert_eq!(d, delta);
            e.tools.bypass = false;
        }
        let mut d = [45, 70];
        e.tools.disabled = 1;
        e.tools.snap(v, (frames, 1), ((1, 1), &mut d));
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
