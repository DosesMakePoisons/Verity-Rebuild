use crate::{font::Fonts, publication_format::IndentSteps, view::View};
use std::num::{NonZeroU32, NonZeroU64};
use verity_door::story::Composition;
use verity_door::story::{Story, placement::Caret};
use verity_door::{
    Capture,
    story::{
        Action, Alignment, Identity, Ink, Overrides, Position as P,
        measure::{Direction, Length},
        placement::{Frame, Plan, Point, Size},
    },
};
use verity_window::{Camera, Command, Interaction, Key, Overflow};
fn ok<T, E: std::fmt::Debug>(r: Result<T, E>) -> Result<T, String> {
    r.map_err(|e| format!("{e:?}"))
}
fn len(n: i64) -> Result<Length, String> {
    ok(Length::new(n))
}
fn format(size: i64, leading: i64, alignment: Option<Alignment>) -> Result<Overrides, String> {
    Ok(Overrides {
        composition: Composition::Greedy,
        alignment,
        size: Some(len(size)?),
        leading: Some(len(leading)?),
        start: Some(Length::ZERO),
        end: Some(Length::ZERO),
        first: Some(Length::ZERO),
        before: Some(Length::ZERO),
        after: Some(Length::ZERO),
    })
}
mod binding;
pub(crate) use binding::{Binding, Projection};
mod formatting;
pub(crate) mod history;
#[cfg(test)]
mod long;
mod margin;
pub use margin::Hover;
pub(crate) use margin::{Mark, draw_marks, mark_near};
#[cfg(test)]
mod margin_tests;
mod publication;
#[cfg(test)]
pub(crate) use publication::restore_paragraph;
mod resize;
mod restore;
pub(crate) use resize::Prepared;
mod tools;
mod typography;
use formatting::ink_runs;
pub(crate) mod boundary;
mod editing;
use history::Step;
pub use tools::{Mode, Tools};
type Selection = (Caret, Caret);
// The end of one line and start of the next may name the same byte.
// Resolve against the original frame before considering a global line index.
fn remap_caret(stops: &[Caret], old: Caret) -> Result<Caret, String> {
    stops
        .iter()
        .min_by_key(|stop| {
            (
                stop.frame != old.frame,
                stop.page != old.page,
                stop.line.abs_diff(old.line),
            )
        })
        .copied()
        .ok_or_else(|| "No visible insertion point".into())
}
pub struct Editor<'a> {
    pub(crate) flow: Option<crate::book::FlowHost<'a>>,
    pub(crate) slots: Vec<Identity>,
    story: Story<'a>,
    pub font: Fonts,
    pending: Option<Ink>,
    plan: Plan<'static>,
    page: Identity,
    pub camera: Camera,
    magazine: bool,
    indent: IndentSteps,
    preferred: Length,
    selection: Selection,
    pub tools: Tools,
    pub proxy: Option<Box<Editor<'a>>>,
    resizing: Option<resize::Gesture<'a>>,
    pub(crate) revision: u64,
    pub(crate) cached: [std::cell::Cell<usize>; 2],
    undo: Vec<Step>,
    redo: Vec<Step>,
}
impl<'doc> Editor<'doc> {
    pub(crate) fn draft_stamp(&self) -> verity_door::story::Stamp {
        self.story.stamp()
    }
    pub(crate) fn matches_draft(&self, stamp: &verity_door::story::Stamp) -> bool {
        self.story.read(stamp).is_ok()
    }
    // Include unplaced paragraphs, independent of the frame layout.
    pub(crate) fn draft_words(&self) -> Result<String, String> {
        let view = ok(self.story.read(&self.story.stamp()))?;
        Ok(view
            .paragraphs()
            .iter()
            .map(|p| p.text())
            .collect::<Vec<_>>()
            .join("\r\n"))
    }
    pub fn is_magazine(&self) -> bool {
        self.magazine
    }
    pub(crate) fn overset(&self) -> Result<bool, String> {
        Ok(self.current()?.layout().remainder().is_some())
    }
    fn current(&self) -> Result<Interaction<'_, 'doc, Fonts>, String> {
        let mut ui = ok(Interaction::new(&self.story, &self.plan, &self.font))?;
        ok(ui.point(self.selection.0, false))?;
        ok(ui.point(self.selection.1, true))?;
        Ok(ui)
    }
    fn frame_rects(&self, v: View) -> impl Iterator<Item = (usize, [i64; 4])> + '_ {
        self.plan
            .frames()
            .iter()
            .enumerate()
            .filter(|(_, f)| f.page == self.page)
            .map(move |(i, f)| {
                let (x, y) = (f.origin.x.count(), f.origin.y.count());
                let (l, t) = v.screen(x, y);
                let (r, b) = v.screen(x + f.size.width().count(), y + f.size.height().count());
                (i, [l, t, r, b])
            })
    }
    pub fn frame_at(&self, v: View, (x, y): (i64, i64), outline: bool) -> Option<usize> {
        let d = i64::from(outline);
        v.pixel((x, y))?;
        self.frame_rects(v)
            .find(|(_, [l, t, r, b])| {
                (*l - d..*r + d).contains(&x) && (*t - d..*b + d).contains(&y)
            })
            .map(|(i, _)| i)
    }
    pub fn guides(&self, (v, out): (View, &mut [u32]), visible: bool, hover: Option<usize>) {
        let badge = paint_guides(self, (v, out), visible, hover);
        self.draw_tools(v, out);
        if visible {
            self.paint_marks(v, out);
        }
        let Some((i, l, t, b)) = badge else { return };
        let label = self.frame_label(i);
        let ink = Ink {
            family: 1,
            color: 3,
            ..Ink::default()
        };
        let width = self.font.width(&label, 13, ink) + 18;
        let x = l.clamp(0, (i64::from(v.size.0) - width).max(0));
        let h = i64::from(v.size.1);
        let y = if t >= 32 {
            t - 31
        } else if b + 27 < h {
            b + 2
        } else {
            2
        };
        v.rect(out, [x, y, x + width, y + 24], 0x008679);
        v.rect(out, [x + 1, y + 1, x + width - 1, y + 23], 0xe6f7f4);
        self.font
            .label((v, out), (&label, (x + 9, y + 17)), (13, ink));
    }
    pub fn collapsed(&self) -> bool {
        self.selection.0.source == self.selection.1.source
    }
    pub fn paint(
        &self,
        (v, out): (View, &mut [u32]),
        active: bool,
        blink: bool,
    ) -> Result<(), String> {
        self.paint_page((v, out), (active, blink), self.page)
            .map(drop)
    }
    /// Hands back the page's margin marks, undrawn.
    pub(crate) fn paint_slot(
        &self,
        v: View,
        out: &mut [u32],
        slot: usize,
    ) -> Result<Vec<Mark>, String> {
        // The publication still names accepted slots during a drag. A
        // temporarily released tail has no trial text to draw on its sheet.
        if slot >= self.plan.frames().len() && self.trial_removed_slot(slot) {
            return Ok(vec![]);
        }
        let page = self
            .plan
            .frames()
            .get(slot)
            .ok_or("Missing page slot")?
            .page;
        self.paint_page((v, out), (false, false), page)
    }
    fn paint_page(
        &self,
        (v, out): (View, &mut [u32]),
        (active, blink): (bool, bool),
        page: Identity,
    ) -> Result<Vec<Mark>, String> {
        paint_text(self, (v, out), (active, blink), page)
    }
    #[cfg(test)]
    pub fn image(&self) -> Result<Vec<u32>, String> {
        let mut pixels = vec![0; 816 * 560];
        self.paint((View::fit((816, 560)), &mut pixels), true, true)?;
        Ok(pixels)
    }
    pub fn point(&mut self, pixel: (u32, u32), extend: bool) -> Result<bool, String> {
        self.click(pixel, extend, 1)
    }
    pub(crate) fn cursor_source(&self) -> (usize, usize) {
        let p = self.selection.1.source;
        (p.0, p.1)
    }
    pub(crate) fn mark_slot(&self, i: usize) -> Option<usize> {
        let ui = self.current().ok()?;
        Some(ui.layout().carets(P(i, 0)).ok()?.first()?.frame.get() as usize - 1)
    }
    pub(crate) fn jump_start(&mut self, i: usize) -> Result<(), String> {
        let at = *ok(self.current()?.layout().carets(P(i, 0)))?
            .first()
            .ok_or("Heading not placed")?;
        self.select(at, false);
        Ok(())
    }
    pub(crate) fn source_hit(&self, pixel: (u32, u32)) -> Option<(usize, usize)> {
        let ui = self.current().ok()?;
        let hits = ui.targets(&self.camera, self.page, pixel).ok()?;
        let [hit] = hits.as_slice() else { return None };
        let p = hit.caret?.source;
        Some((p.0, p.1))
    }
    pub fn click(&mut self, pixel: (u32, u32), extend: bool, count: u8) -> Result<bool, String> {
        self.pending = None;
        let ui = self.current()?;
        let hits = ok(ui.targets(&self.camera, self.page, pixel))?;
        let [hit] = hits.as_slice() else {
            return Ok(false);
        };
        let Some(at) = hit.caret else {
            return Ok(false);
        };
        if count == 1 || extend {
            self.select(at, extend);
            return Ok(true);
        }
        let para = at.source.0;
        let text = ok(ok(self.story.read(&self.story.stamp()))?.paragraph(para))?.text();
        let line = ok(ui.layout().line(at.line))?;
        let (lo, hi) = if count == 2 && !text.is_empty() {
            word_range(
                text,
                at.source.1,
                at == line.last && at != line.first || i64::from(pixel.0) < at.point.x.count(),
            )?
        } else {
            (0, text.len())
        };
        let start = ok(ui.layout().carets(P(para, lo)))?
            .last()
            .copied()
            .ok_or("hidden start")?;
        let end = ok(ui.layout().carets(P(para, hi)))?
            .first()
            .copied()
            .ok_or("hidden end")?;
        self.selection = (start, end);
        self.preferred = end.point.x;
        Ok(true)
    }
    fn select(&mut self, at: Caret, extend: bool) {
        if !extend {
            self.selection.0 = at;
        }
        self.selection.1 = at;
        self.preferred = at.point.x;
    }
    pub fn key(&mut self, key: Key, extend: bool) -> Result<(), String> {
        self.require_caret()?;
        self.pending = None;
        if !extend && !self.collapsed() && matches!(key, Key::Previous | Key::Next) {
            let (a, b) = self.selection;
            let left = (a.source < b.source) == matches!(key, Key::Previous);
            self.select([b, a][usize::from(left)], false);
            return Ok(());
        }
        if matches!(key, Key::Up | Key::Down) {
            return self.move_vertical(key, extend);
        }
        let mut ui = self.current()?;
        if ok(ui.press(key, extend))? {
            let at = ui.focus();
            self.select(at, extend);
        }
        Ok(())
    }
    fn move_vertical(&mut self, key: Key, extend: bool) -> Result<(), String> {
        let ui = self.current()?;
        use verity_door::story::placement::Move;
        let x = self.preferred;
        let movement = if matches!(key, Key::Up) {
            Move::Up(x)
        } else {
            Move::Down(x)
        };
        if let Some(at) = ok(ui.layout().navigate(ui.focus(), movement))? {
            self.select(at, extend);
            self.preferred = x;
        }
        Ok(())
    }
    pub(crate) fn mirror_caret(
        &mut self,
        source: &Editor,
        map: impl Fn(usize, usize) -> usize,
    ) -> Result<(), String> {
        let ui = self.current()?;
        let project = |old: Caret| -> Result<Caret, String> {
            let candidates = ok(ui
                .layout()
                .carets(P(old.source.0, map(old.source.0, old.source.1))))?;
            candidates
                .iter()
                .find(|c| c.frame == old.frame && c.line == old.line)
                .or_else(|| candidates.first())
                .copied()
                .ok_or("Unplaced inline caret".into())
        };
        let selection = (project(source.selection.0)?, project(source.selection.1)?);
        drop(ui);
        self.restore_selection(selection);
        self.page = source.page;
        self.pending = source.pending;
        Ok(())
    }
    fn restore_selection(&mut self, selection: Selection) {
        self.selection = selection;
        self.preferred = selection.1.point.x;
    }
}
#[cfg(test)]
mod tests;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    Family(u8),
    Size(i64),
    Flag(u8),
    Color(u8),
    Track(i64),
    Clear,
    Align(Alignment),
    Leading(i64),
    First(i64),
    Left(i64),
    Right(i64),
    Before(i64),
    After(i64),
    Compose(Composition),
    ResetIndents,
    IndentStep(bool),
}
#[cfg(test)]
mod formatting_tests;
#[cfg(test)]
mod indent_bounds_tests;
fn cycle(mode: Composition) -> Composition {
    use Composition::*;
    match mode {
        Greedy => Balanced,
        Balanced => KnuthPlass,
        KnuthPlass => Greedy,
    }
}
#[derive(Default)]
pub struct Mixed {
    pub font: bool,
    pub size: bool,
    pub color: bool,
    pub track: bool,
    pub flags: u8,
    pub align: bool,
    pub mode: bool,
    pub fields: [bool; 6],
}
#[cfg(test)]
mod comparison;
#[cfg(test)]
mod paragraph_regressions;
#[cfg(test)]
mod tab_tests;
fn word_range(text: &str, mut index: usize, previous: bool) -> Result<(usize, usize), String> {
    if index == text.len() || previous {
        index = text[..index]
            .char_indices()
            .next_back()
            .map_or(0, |(i, _)| i);
    }
    let class = |c: char| {
        if c.is_whitespace() {
            0
        } else if c.is_ascii_punctuation() && c != '\'' && c != '_' {
            1
        } else {
            2
        }
    };
    let kind = class(text[index..].chars().next().ok_or("missing group")?);
    let lo = text[..index]
        .char_indices()
        .rev()
        .take_while(|(_, c)| class(*c) == kind)
        .last()
        .map_or(index, |(i, _)| i);
    let hi = text[index..]
        .char_indices()
        .find(|(_, c)| class(*c) != kind)
        .map_or(text.len(), |(i, _)| index + i);
    Ok((lo, hi))
}

mod sample;
pub use sample::sample;
#[cfg(test)]
use sample::{FIFTH, FOURTH, SECOND, STORY, THIRD, TITLE};
mod painting;
use painting::{paint_guides, paint_text};
#[cfg(test)]
mod checks;

#[cfg(test)]
pub(crate) mod resize_fault;
