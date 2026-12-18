use crate::{font::Fonts, view::View};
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
const TITLE: &str = "The last ferry";
const STORY: &str = "By six the tide had covered the steps. From the end of the pier we watched a light move across the water.";
const SECOND: &str =
    "It winked out behind the breakwater and came back brighter. The ferry was coming home.";
const THIRD: &str = "On the deck a boy in a blue coat held a paper boat between his hands. He waited until the ropes were tied, then leaned over the rail and let it go.";
const FOURTH: &str = "For a little while the two boats floated side by side. Then the tide caught the little one and carried it out past the light.";
const FIFTH: &str = "We stood there until the deck lamps went out, watching the last white fold vanish into the dark.";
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
pub(crate) use binding::Binding;
mod formatting;
pub(crate) mod history;
#[cfg(test)]
mod long;
mod publication;
pub(crate) use binding::restore_actions;
#[cfg(test)]
pub(crate) use publication::restore_paragraph;
mod resize;
pub(crate) use resize::Prepared;
mod tools;
mod typography;
use formatting::ink_runs;
mod editing;
use history::Step;
pub use tools::{Mode, Tools};
fn frames(page: Identity) -> Result<Plan<'static>, String> {
    let make = |key, x, y, w, h| -> Result<Frame<'static>, String> {
        Ok(Frame {
            key: NonZeroU64::new(key).ok_or("key")?,
            page,
            origin: Point::new(len(x)?, len(y)?),
            size: ok(Size::new(len(w)?, len(h)?))?,
            obstacles: &[],
        })
    };
    let title = make(1, 48, 42, 720, 72)?;
    let left = make(2, 48, 162, 336, 275)?;
    let right = make(3, 432, 162, 336, 348)?;
    Ok(ok(Plan::new(vec![title, left, right], Direction::LeftToRight))?.dedicated_first(true))
}
pub fn sample(cap: &Capture) -> Result<Editor<'_>, String> {
    let font = Fonts::load()?;
    let page = Identity::new(4).ok_or("page")?;
    let owner = Identity::new(1).ok_or("owner")?;
    let body = [STORY, SECOND, THIRD, FOURTH, FIFTH];
    let mut story = ok(cap.story(
        cap.revision().ok_or("revision")?,
        owner,
        &format!("{TITLE}{}", body.concat()),
    ))?;
    let mut actions = vec![
        Action::Split(P(0, TITLE.len())),
        Action::Format(0, format(54, 56, Some(Alignment::Centre))?),
    ];
    for (i, text) in body.iter().enumerate() {
        if i + 1 < body.len() {
            actions.push(Action::Split(P(i + 1, text.len())))
        }
        let mut style = format(19, 25, Some(Alignment::Start))?;
        style.after = Some(len(5)?);
        actions.push(Action::Format(i + 1, style));
    }
    let edit = ok(story.preview(&story.stamp(), actions))?;
    let plan = frames(page)?;
    let placed = ok(story.trial_place(&edit, &plan, &font))?;
    if placed.remainder().is_some() {
        return Err("overset".into());
    }
    let camera = Camera {
        size: (816, 560),
        step: NonZeroU32::MIN,
        origin: Point::new(Length::ZERO, Length::ZERO),
    };
    ok(story.accept(edit))?;
    let first = ok(Interaction::new(&story, &plan, &font))?.focus();
    let selection = (first, first);
    Ok(Editor {
        flow: None,
        slots: vec![],
        story,
        font,
        pending: None,
        plan,
        page,
        camera,
        magazine: false,
        preferred: first.point.x,
        selection,
        tools: Tools::default(),
        proxy: None,
        resizing: None,
        revision: 0,
        cached: Default::default(),
        undo: vec![],
        redo: vec![],
    })
}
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
    preferred: Length,
    selection: Selection,
    pub tools: Tools,
    pub proxy: Option<Box<Editor<'a>>>,
    resizing: Option<resize::Gesture>,
    pub(crate) revision: u64,
    pub(crate) cached: [std::cell::Cell<usize>; 2],
    undo: Vec<Step>,
    redo: Vec<Step>,
}
impl<'doc> Editor<'doc> {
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
    }
    pub(crate) fn paint_slot(&self, v: View, out: &mut [u32], slot: usize) -> Result<(), String> {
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
    ) -> Result<(), String> {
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
#[test]
fn sample_reflow_counts() -> Result<(), String> {
    let cap = crate::capture()?;
    let mut e = sample(&cap)?;
    e.select_all()?;
    let mut previous = e.breaks_by_paragraph(false)?;
    for mode in [
        Composition::Balanced,
        Composition::KnuthPlass,
        Composition::Greedy,
    ] {
        e.format(Format::Compose(mode))?;
        let next = e.breaks_by_paragraph(false)?;
        assert_eq!(next.len(), 6);
        assert_eq!(next[0], vec![0]);
        let changed = previous.iter().zip(&next).filter(|(a, b)| a != b).count();
        println!("Switch to {mode:?} rewrapped {changed} body paragraphs");
        previous = next;
    }
    Ok(())
}
#[cfg(test)]
#[test]
fn guide_geometry_and_hover() -> Result<(), String> {
    let cap = crate::capture()?;
    let e = sample(&cap)?;
    let mut v = View::fit((1120, 640));
    for _ in 0..4 {
        for (x, y, index) in [
            (60, 60, Some(0)),
            (50, 170, Some(1)),
            (450, 390, Some(2)),
            (410, 210, None),
            (50, 441, None),
        ] {
            assert_eq!(e.frame_at(v, v.screen(x, y), true), index);
        }
        let (x, y) = v.screen(48, 162);
        assert_eq!(e.frame_at(v, (x - 1, y), true), Some(1));
        assert_eq!(e.frame_at(v, (x - 1, y), false), None);
        let mut out = vec![0; 1120 * 640];
        e.guides((v, &mut out), false, None);
        assert!(out.iter().all(|&px| px == 0));
        e.guides((v, &mut out), false, Some(1));
        assert!(out.contains(&0xe6f7f4));
        e.guides((v, &mut out), true, Some(1));
        assert_eq!(out[((y + 10) * 1120 + x - 1) as usize], 0x008679);
        assert_eq!(out[(y * 1120 + x) as usize], 0xffffff);
        v.zoom((560, 320), true);
        v.pan(9, -4);
    }
    Ok(())
}
#[cfg(test)]
#[test]
fn tab_selected_paragraphs_preserves_source_and_undo() -> Result<(), String> {
    let cap = crate::capture()?;
    let mut e = sample(&cap)?;
    e.point((460, 175), false)?;
    e.point((52, 175), true)?;
    let span = e.range();
    let n = e.paragraph_count();
    let original = e.image()?;
    for step in [18, 36] {
        e.tab(false)?;
        assert_eq!(span, e.range());
        let read = ok(e.story.read(&e.story.stamp()))?;
        for (i, p) in read.paragraphs().iter().enumerate() {
            assert_eq!(
                p.local().first.unwrap().count(),
                if (1..=n).contains(&i) { step } else { 0 }
            );
            assert_eq!(p.text(), [TITLE, STORY, SECOND, THIRD, FOURTH, FIFTH][i]);
        }
    }
    e.history(false)?;
    assert_eq!(e.state()?.1.first.unwrap().count(), 18);
    e.tab(true)?;
    assert_eq!(e.image()?, original);
    let undo = e.undo.len();
    e.tab(true)?;
    assert_eq!(e.undo.len(), undo);
    Ok(())
}
#[cfg(test)]
mod tab_tests;
#[cfg(test)]
#[test]
fn new_paragraph_tab_then_type() -> Result<(), String> {
    let cap = crate::capture()?;
    let mut e = sample(&cap)?;
    e.point((48, 175), false)?;
    e.edit(Command::Break)?;
    e.key(Key::Previous, false)?;
    assert_eq!(e.selection.1.source, P(1, 0));
    e.tab(false)?;
    assert_eq!(e.selection.1.point.x.count(), 96);
    e.edit(Command::Text("Hello"))?;
    let read = ok(e.story.read(&e.story.stamp()))?;
    assert_eq!(ok(read.paragraph(1))?.text(), "\tHello");
    assert_eq!(ok(read.paragraph(2))?.text(), STORY);
    Ok(())
}
#[cfg(test)]
impl Editor<'_> {
    pub fn place_test_caret(&mut self, i: usize, byte: usize) -> Result<(), String> {
        let at = ok(self.current()?.layout().carets(P(i, byte)))?[0];
        self.select(at, false);
        Ok(())
    }
    pub fn trace(&self) -> Result<(), String> {
        let ui = self.current()?;
        println!(
            "slot {} caret {:?} line {}",
            self.slot_index(),
            self.selection.1.source,
            self.selection.1.line
        );
        for l in ui
            .layout()
            .page_lines(self.page)
            .map(ok)
            .collect::<Result<Vec<_>, _>>()?
            .iter()
            .filter(|l| l.first.source.0 == 2)
        {
            println!("{:?} {:?}", l.first.source, l.text);
        }
        Ok(())
    }
}
#[cfg(test)]
impl Editor<'_> {
    pub fn check_geometry(&self) -> Result<(), String> {
        let hot = self.current()?;
        let mut fonts = Fonts::load()?;
        fonts.cold = true;
        let fresh = ok(self.story.place(&self.story.stamp(), &self.plan, &fonts))?;
        assert!(hot.layout().rows() == fresh.rows());
        assert_eq!(hot.layout().remainder(), fresh.remainder());
        Ok(())
    }
    pub fn compare_layout(&self, cold: &Editor<'_>) -> Result<(), String> {
        let hot = self.current()?;
        let reference = cold.current()?;
        assert_eq!(self.selection, cold.selection);
        assert_eq!(hot.layout().remainder(), reference.layout().remainder());
        assert!(
            hot.layout().rows() == reference.layout().rows(),
            "rows differ from full composition"
        );
        Ok(())
    }
    pub fn check_cache(&mut self) -> Result<(), String> {
        let old = self.story.stamp();
        let before = self.current()?.layout().rows().to_vec();
        self.font.calls.set(0);
        assert_eq!(self.current()?.layout().rows(), before);
        assert_eq!(self.font.calls.get(), 0);
        let trial = ok(self.story.preview(&old, [Action::Split(P(0, 5))]))?;
        let alternate = ok(self.story.trial_place(&trial, &self.plan, &self.font))?;
        assert!(alternate.rows() != before);
        assert_eq!(
            self.current()?.layout().rows(),
            before,
            "abandoned preview leaked"
        );
        self.edit(Command::Text("Wide "))?;
        assert!(self.story.place(&old, &self.plan, &self.font).is_err());
        assert!(
            self.story
                .trial_place(&trial, &self.plan, &self.font)
                .is_err()
        );
        let after = self.current()?.layout().rows().to_vec();
        assert!(before[0] != after[0]);
        self.font = Fonts::load()?;
        assert_eq!(self.current()?.layout().rows(), after);
        assert_eq!(self.font.calls.get(), after.len());
        assert!(self.edit(Command::Text(&"long ".repeat(350))).is_err());
        assert_eq!(self.current()?.layout().rows(), after);
        Ok(())
    }
}
fn paint_guides(
    ed: &Editor,
    (v, out): (View, &mut [u32]),
    visible: bool,
    hover: Option<usize>,
) -> Option<(usize, i64, i64, i64)> {
    let mut badge = None;
    for (i, [l, t, r, b]) in ed.frame_rects(v) {
        let selected = ed.tools.edge.filter(|e| e.0 == i);
        let hot = ed.active_frame().or(hover) == Some(i)
            && ed.tools.edge.is_none()
            && !ed.tools.spacing();

        if visible {
            draw_frame((v, out), [l, t, r, b], hot, selected.map(|(_, axis)| axis));
        }
        if hot || selected.is_some() {
            badge = Some((i, l, t, b));
        }
    }
    badge
}
fn draw_frame(
    (v, out): (View, &mut [u32]),
    [l, t, r, b]: [i64; 4],
    hot: bool,
    selected: Option<(i64, i64)>,
) {
    let color = if hot { 0x008679 } else { 0x93b6c6 };
    for edge in [
        [l - 1, t - 1, r + 1, t],
        [l - 1, b, r + 1, b + 1],
        [l - 1, t, l, b],
        [r, t, r + 1, b],
    ] {
        v.rect(out, edge, color);
    }
    if let Some((dx, dy)) = selected {
        let x = if dx < 0 { l } else { r };
        let y = if dy < 0 { t } else { b };
        v.rect(
            out,
            if dx == 0 {
                [l, y - 2, r, y + 2]
            } else {
                [x - 2, t, x + 2, b]
            },
            0x008679,
        );
    }
    if hot {
        for (_, _, x, y) in resize::handles([l, t, r, b]) {
            v.rect(out, [x - 4, y - 4, x + 5, y + 5], 0x008679);
            v.rect(out, [x - 3, y - 3, x + 4, y + 4], 0xffffff);
        }
    }
}
fn paint_text(
    ed: &Editor,
    (v, out): (View, &mut [u32]),
    (active, blink): (bool, bool),
    page: Identity,
) -> Result<(), String> {
    if !ed.is_magazine() {
        v.paper(out)?;
        // A sample page rule in the gap between the two frame bands.
        let (l, t) = v.screen(366, 135);
        let (r, b) = v.screen(450, 137);
        if ed.rule_clear() {
            v.rect(out, [l, t, r, b], 0x92724a);
        }
    }
    let ui = ed.current()?;
    let source = ok(ed.story.read(&ed.story.stamp()))?;
    let moves = ed.gap_actions()?;
    let trial = if moves.is_empty() {
        None
    } else {
        ed.story.preview(&ed.story.stamp(), moves).ok()
    };
    let preview = trial
        .as_ref()
        .and_then(|edit| ed.story.trial_place(edit, &ed.plan, &ed.font).ok())
        .filter(|placed| placed.remainder().is_none());
    let layout = preview.as_ref().unwrap_or_else(|| ui.layout());
    let marks = if !active && ed.is_magazine() {
        vec![]
    } else {
        ok(layout.highlights(ed.selection.0.source, ed.selection.1.source))?
    };
    let selection = if active { 0x88baff } else { 0xcdd3dc };
    for line in layout.page_lines(page) {
        let l = ok(line)?;
        let size = ok(source.measure(l.first.source.0))?.formats().size.count();
        let paragraph = ok(source.paragraph(l.first.source.0))?;
        let stored = paragraph.height_at(l.first.source.1);
        let vertical = if preview.is_some() {
            ed.preview_scale(l.first.source, stored)
        } else {
            stored
        };
        let scaled = |n: i64| (n * i64::from(vertical) + 50) / 100;
        let extent = paragraph.ink()[l.first.source.1..l.last.source.1]
            .iter()
            .map(|s| effective_size(*s, size))
            .max()
            .unwrap_or(size);
        let extent = scaled(extent);
        let y = l.first.point.y.count();

        let top = v.screen(0, y - extent * 4 / 5).1;
        let bottom = v.screen(0, y + extent / 5).1;
        if bottom < 0 || top >= i64::from(v.size.1) {
            continue;
        }
        if let Some(m) = marks.iter().find(|m| m.from.line == l.first.line) {
            let left = v.screen(m.from.point.x.count(), 0).0;
            let right = v
                .screen(m.to.point.x.count() + 4 * i64::from(m.separator), 0)
                .0;
            v.rect(out, [left, top, right, bottom], selection);
        }
        ed.font.draw(
            (v, out),
            (&l, ok(source.paragraph(l.first.source.0))?),
            (
                size,
                marks
                    .iter()
                    .find(|m| m.from.line == l.first.line)
                    .map(|m| (m.from.source.1, m.to.source.1)),
                vertical,
            ),
        )?;
        if blink && active && ed.collapsed() && ui.focus().line == l.first.line {
            let at = v.screen(ui.focus().point.x.count(), 0).0;
            let ink = ed.state()?.0;
            let em = scaled(effective_size(ink, size));
            let top = v.screen(0, y - em * 4 / 5).1;
            let bottom = v.screen(0, y + em / 5).1;
            v.rect(out, [at, top, at + 2, bottom], 0x0039b8);
        }
    }
    Ok(())
}
fn effective_size(ink: Ink, size: i64) -> i64 {
    if ink.size == 0 {
        size
    } else {
        i64::from(ink.size)
    }
}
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
