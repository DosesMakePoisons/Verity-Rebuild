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
use super::binding::Binding;
impl<'a> Editor<'a> {
    /// Temporary measurement without native artwork slots.
    pub fn restore(cap: &'a Capture, t: &Text) -> Result<Self, String> {
        let binding = Binding::temporary(cap, t)?;
        Self::restore_bound(cap, t, &binding)
    }
    #[cfg(test)]
    pub(super) fn restore_for(
        cap: &'a Capture,
        t: &Text,
        slot: impl Fn(usize) -> Result<Identity, String>,
    ) -> Result<Self, String> {
        let binding = Binding::new(
            cap.publication_base(),
            (0..t.frames.len()).map(slot).collect::<Result<_, _>>()?,
        )?;
        Self::restore_bound(cap, t, &binding)
    }
    pub(crate) fn restore_bound(
        cap: &'a Capture,
        t: &Text,
        binding: &Binding,
    ) -> Result<Self, String> {
        let slot = |i| binding.page(i);
        let plan = restore_plan(t, slot)?;
        let mut story = ok(cap.publication_story(
            binding.doc.clone(),
            binding.docket,
            &t.paragraphs
                .iter()
                .map(|p| p.text.as_str())
                .collect::<String>(),
        ))?;
        let actions = restore_actions(t)?;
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
            flow: None,
            slots: binding.slots.clone(),
            story,
            font,
            pending: None,
            plan,
            page: slot(0)?,
            camera: Camera {
                size: (640, 840),
                step: NonZeroU32::MIN,
                origin: Point::new(Length::ZERO, Length::ZERO),
            },
            magazine: true,
            preferred: first.point.x,
            selection: (first, first),
            tools: Tools::default(),
            proxy: None,
            resizing: None,
            revision: 0,
            cached: Default::default(),
            undo: vec![],
            redo: vec![],
        })
    }
}
impl Editor<'_> {
    pub fn show_slot(&mut self, i: usize) -> Result<(), String> {
        let destination = self.plan.frames().get(i).ok_or("Missing frame")?.page;
        if destination != self.page {
            self.pending = None;
        }
        self.page = destination;
        if self.selection.1.page == self.page {
            return Ok(());
        }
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
        Ok(())
    }
    pub fn slot_index(&self) -> usize {
        self.selection.1.frame.get() as usize - 1
    }
    pub fn snapshot(&self, t: &mut Text) -> Result<(), String> {
        self.snapshot_plan(&self.plan, t)?;
        Self::snapshot_version(&self.plan, ok(self.story.read(&self.story.stamp()))?, t)
    }
    pub(crate) fn snapshot_version(
        plan: &Plan<'_>,
        view: verity_door::story::View<'_>,
        t: &mut Text,
    ) -> Result<(), String> {
        for (a, f) in t.frames.iter_mut().zip(plan.frames()) {
            let [x, y, r, b] = resize::bounds(f);
            a.rect = [x, y, r - x, b - y];
        }
        t.paragraphs.clear();
        for p in view.paragraphs() {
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
                .map(stored_run)
                .collect();
            let advance = p
                .text()
                .char_indices()
                .filter_map(|(byte, _)| p.advance_at(byte).map(|n| (byte, n)))
                .collect();
            t.paragraphs.push(ParagraphData {
                rules: p.rules().stored(),
                serial: p.serial(),
                origins: p.provenance(),
                text: p.text().into(),
                style,
                runs,
                heights: p
                    .text()
                    .char_indices()
                    .map(|(at, _)| (at, p.height_at(at)))
                    .filter(|pair| pair.1 != 100)
                    .collect(),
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
        self.finish_resize(result.is_ok())?;
        result
    }
}
pub(super) fn restore_plan(
    t: &Text,
    slot: impl Fn(usize) -> Result<Identity, String>,
) -> Result<Plan<'static>, String> {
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
    Ok(plan)
}
pub(crate) fn restore_paragraph<'a>(
    i: usize,
    p: &'a ParagraphData,
    actions: &mut Vec<Action<'a>>,
) -> Result<(), String> {
    if let Some(values) = p.rules {
        let rules =
            verity_door::story::ParagraphRules::read(values).ok_or("Invalid paragraph rules")?;
        actions.push(Action::Rules(i, rules));
    }
    if p.serial != 0 {
        actions.push(Action::Origins(i, p.serial, &p.origins));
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
    for &(pos, n) in &p.heights {
        actions.push(Action::LineHeight(P(i, pos), n));
    }
    for &(pos, n) in &p.advance {
        actions.push(Action::LineAdvance(P(i, pos), n))
    }
    Ok(())
}
fn stored_run((span, ink): (std::ops::Range<usize>, Ink)) -> (usize, u8, u8, u8, u8, i8) {
    (
        span.end,
        ink.family,
        ink.size,
        ink.flags,
        ink.color,
        ink.tracking,
    )
}

impl Editor<'_> {
    pub(crate) fn isolate(&self, t: &mut Text, index: usize) -> Result<(), String> {
        let ui = self.current()?;
        let page = self.plan.frames()[index].page;
        let lines = ui
            .layout()
            .page_lines(page)
            .map(ok)
            .collect::<Result<Vec<_>, _>>()?;
        t.frames = vec![t.frames[index].clone()];
        let (Some(first), Some(last)) = (lines.first(), lines.last()) else {
            return Err("Cannot copy an empty linked frame".into());
        };
        let P(i, start) = first.first.source;
        let P(j, end) = last.last.source;
        t.paragraphs = t.paragraphs[i..=j].to_vec();
        for (k, p) in t.paragraphs.iter_mut().enumerate() {
            let lo = usize::from(k == 0) * start;
            let hi = match_end(&p.text, lo, i + k == j, end)?;
            clip_paragraph(p, lo, hi);
        }
        Ok(())
    }
}
fn clip_paragraph(p: &mut ParagraphData, lo: usize, hi: usize) {
    if lo > 0 {
        p.style[6] = 0;
        p.style[7] = 0;
    }
    p.text = p.text[lo..hi].into();
    let mut prev = 0;
    p.runs.retain_mut(|r| {
        let left = std::mem::replace(&mut prev, r.0);
        r.0 = r.0.min(hi).saturating_sub(lo);
        left.max(lo) < prev.min(hi)
    });
    prev = 0;
    p.origins.retain_mut(|s| {
        let left = std::mem::replace(&mut prev, s.end);
        s.offset += lo.saturating_sub(left);
        s.end = s.end.min(hi).saturating_sub(lo);
        left.max(lo) < prev.min(hi)
    });
    for list in [&mut p.heights, &mut p.advance] {
        list.retain_mut(|(pos, _)| {
            let keep = (lo..hi).contains(pos);
            *pos = pos.saturating_sub(lo);
            keep
        })
    }
}

fn match_end(text: &str, lo: usize, last: bool, end: usize) -> Result<usize, String> {
    let hi = if last { end } else { text.len() };
    let visible = text.get(lo..hi).ok_or("Invalid linked text range")?;
    if hi == text.len() {
        return Ok(hi);
    }
    Ok(lo + visible.trim_end().len())
}

#[test]
fn copy_trims_only_inside_the_frame() -> Result<(), String> {
    let text = "é   ab";
    assert_eq!(match_end(text, 3, true, 5)?, 3);
    assert_eq!(match_end(text, 2, true, 6)?, 6);
    assert!(match_end(text, 1, true, 4).is_err());
    assert!(match_end(text, 5, true, 2).is_err());
    assert_eq!(match_end("end  ", 0, true, 5)?, 5);
    Ok(())
}

impl Editor<'_> {
    pub(crate) fn clamp_slot(&mut self, slot: usize) -> Result<(), String> {
        let page = self.plan.frames()[slot].page;
        let at = self.edge_caret(page, slot)?;
        self.select(at, false);
        self.show_slot(slot)
    }
    fn edge_caret(&self, page: Identity, slot: usize) -> Result<Caret, String> {
        let ui = self.current()?;
        let mut lines = ui.layout().page_lines(page);
        let line = if self.slot_index() < slot {
            lines.next()
        } else {
            lines.last()
        };
        let line = ok(line.ok_or("No visible text")?)?;
        Ok(if self.slot_index() < slot {
            line.first
        } else {
            line.last
        })
    }
}
