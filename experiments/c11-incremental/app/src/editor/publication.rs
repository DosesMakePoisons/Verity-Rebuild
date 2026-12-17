use super::*;
use crate::book::{ParagraphData, Text};
use crate::font::{COLORS, FAMILIES};
const ALIGN: [Alignment; 4] = [
    Alignment::Start,
    Alignment::Centre,
    Alignment::End,
    Alignment::Justified,
];
const MODES: [Composition; 3] = [
    Composition::Greedy,
    Composition::Balanced,
    Composition::KnuthPlass,
];
fn slot(i: usize) -> Result<Identity, String> {
    Identity::new(*[4, 12, 20].get(i).ok_or("Too many connected frames")?).ok_or("page".into())
}
impl<'a> Editor<'a> {
    pub fn restore(cap: &'a Capture, t: &Text) -> Result<Self, String> {
        let mut frames = vec![];
        for (i, f) in t.frames.iter().enumerate() {
            let [x, y, w, h] = f.rect;
            if !(48..=640).contains(&w)
                || !(28..=840).contains(&h)
                || !(0..=640 - w).contains(&x)
                || !(0..=840 - h).contains(&y)
            {
                return Err("Invalid text frame".into());
            }
            frames.push(Frame {
                key: NonZeroU64::new(i as u64 + 1).ok_or("frame")?,
                page: slot(i)?,
                origin: Point::new(len(x)?, len(y)?),
                size: ok(Size::new(len(w)?, len(h)?))?,
                obstacles: &[],
            });
        }
        let plan = ok(Plan::new(frames, Direction::LeftToRight))?;
        let mut story = ok(cap.story(
            cap.revision().ok_or("revision")?,
            Identity::new(1).ok_or("docket")?,
            &t.paragraphs
                .iter()
                .map(|p| p.text.as_str())
                .collect::<String>(),
        ))?;
        let mut actions = vec![];
        for (i, p) in t.paragraphs.iter().enumerate() {
            if i + 1 < t.paragraphs.len() {
                actions.push(Action::Split(P(i, p.text.len())))
            }
            let [m, a, s, l, x, y, z, b, d] = p.style;
            let value = |n| {
                if n == i64::MIN {
                    Ok(None)
                } else {
                    len(n).map(Some)
                }
            };
            let style = Overrides {
                composition: *MODES.get(m as usize).ok_or("composer")?,
                alignment: if a == -1 {
                    None
                } else {
                    Some(*ALIGN.get(a as usize).ok_or("alignment")?)
                },
                size: value(s)?,
                leading: value(l)?,
                start: value(x)?,
                end: value(y)?,
                first: value(z)?,
                before: value(b)?,
                after: value(d)?,
            };
            actions.push(Action::Format(i, style));
            let mut from = 0;
            for &(end, family, size, flags, color, tracking) in &p.runs {
                if color as usize >= COLORS.len()
                    || family as usize >= FAMILIES.len()
                    || end <= from
                    || !p.text.is_char_boundary(end)
                {
                    return Err("Invalid formatting".into());
                }
                actions.push(Action::Ink(
                    i,
                    from,
                    end,
                    Ink {
                        family,
                        size,
                        flags,
                        color,
                        tracking,
                    },
                ));
                from = end;
            }
            if from != p.text.len() {
                return Err("Incomplete character data".into());
            }
            for &(pos, n) in &p.advance {
                actions.push(Action::LineAdvance(P(i, pos), n))
            }
        }
        let edit = ok(story.preview(&story.stamp(), actions))?;
        ok(story.accept(edit))?;
        let font = Fonts::load()?;
        let ui = ok(Interaction::new(&story, &plan, &font))?;
        if ui.layout().remainder().is_some() {
            return Err(format!("Overflow at {:?}", ui.layout().remainder()));
        }
        let first = ui.focus();
        drop(ui);
        Ok(Editor {
            story,
            font,
            pending: None,
            plan,
            page: slot(0)?,
            magazine: true,
            camera: Camera {
                size: (640, 840),
                step: NonZeroU32::MIN,
                origin: Point::new(Length::ZERO, Length::ZERO),
            },
            preferred: first.point.x,
            selection: (first, first),
            tools: Tools::default(),
            proxy: None,
            resizing: None,
            undo: vec![],
            redo: vec![],
        })
    }
    pub fn show_slot(&mut self, i: usize) -> Result<(), String> {
        let destination = slot(i)?;
        if destination != self.page {
            self.pending = None;
        }
        self.page = destination;
        if self.selection.1.page != self.page {
            let ui = self.current()?;
            let stop = ui
                .layout()
                .page_lines(self.page)
                .next()
                .transpose()
                .map_err(|e| format!("{e:?}"))?
                .map(|l| l.first);
            if let Some(at) = stop {
                self.select(at, false);
            }
        }
        Ok(())
    }
    pub fn slot_index(&self) -> usize {
        self.selection.1.frame.get() as usize - 1
    }
    pub fn snapshot(&self, t: &mut Text) -> Result<(), String> {
        for (a, f) in t.frames.iter_mut().zip(self.plan.frames()) {
            let [x, y, r, b] = resize::bounds(f);
            a.rect = [x, y, r - x, b - y];
        }
        t.paragraphs.clear();
        for p in ok(self.story.read(&self.story.stamp()))?.paragraphs() {
            let f = p.local();
            let val = |n: Option<Length>| n.map_or(i64::MIN, |v| v.count());
            let style = [
                MODES
                    .iter()
                    .position(|m| *m == f.composition)
                    .ok_or("composer")? as i64,
                ALIGN
                    .iter()
                    .position(|a| Some(*a) == f.alignment)
                    .map_or(-1, |n| n as i64),
                val(f.size),
                val(f.leading),
                val(f.start),
                val(f.end),
                val(f.first),
                val(f.before),
                val(f.after),
            ];
            let runs = ink_runs(p.ink(), 0..p.ink().len())
                .map(|(span, ink)| {
                    (
                        span.end,
                        ink.family,
                        ink.size,
                        ink.flags,
                        ink.color,
                        ink.tracking,
                    )
                })
                .collect();
            let advance = p
                .text()
                .char_indices()
                .filter_map(|(byte, _)| p.advance_at(byte).map(|n| (byte, n)))
                .collect();
            t.paragraphs.push(ParagraphData {
                text: p.text().into(),
                style,
                runs,
                advance,
            });
        }
        Ok(())
    }
}

impl Editor<'_> {
    pub fn rectangles(&self) -> impl Iterator<Item = [i64; 4]> + '_ {
        self.plan
            .frames()
            .iter()
            .filter(|r| r.page == self.page)
            .map(resize::bounds)
    }
    pub fn translate(&mut self, dx: i64, dy: i64) -> Result<(), String> {
        if dx == 0 && dy == 0 {
            return Ok(());
        }
        let v = View {
            size: (640, 840),
            paper_size: (640, 840),
            offset: (0, 0),
            scale: 100,
        };
        self.begin_transform(0, (0, 0), (0, 0))?;
        self.tools.bypass = true;
        let result = self.preview_resize(v, (dx, dy));
        self.tools.bypass = false;
        self.finish_resize(result.is_ok());
        result
    }
}
