//! Line spacing controls and drag previews.
use super::*;

impl Gap {
    pub(super) fn label(self, n: i64, mode: Mode) -> String {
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
    pub(super) fn distance(self, (x, y): Axis) -> u64 {
        let knob = if self.scale.is_some() {
            self.left - 7
        } else {
            self.right + 7
        };
        y.abs_diff(self.y) + u64::from(x.abs_diff(knob) > 10) * 5
    }
    pub(super) fn dragged(self, delta: i64) -> i64 {
        if self.scale.is_none() {
            return (self.advance + delta).clamp(8, 96);
        }
        let height = verity_door::story::Paragraph::guide_height;
        (self.advance + delta).clamp(height(self.base, 25), height(self.base, 250))
    }
    pub(super) fn percent(self, n: i64) -> u8 {
        if n == self.advance {
            return self.scale.unwrap_or(100);
        }
        if n == verity_door::story::Paragraph::guide_height(self.base, 100) {
            return 100;
        }
        ((n * 500 + 2 * self.base) / (4 * self.base)).clamp(25, 250) as u8
    }
}
pub(super) fn line_gaps(editor: &Editor<'_>, v: View) -> Result<Vec<Gap>, String> {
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

pub(super) fn paint_gaps(v: View, out: &mut [u32], gaps: Vec<Gap>) {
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
