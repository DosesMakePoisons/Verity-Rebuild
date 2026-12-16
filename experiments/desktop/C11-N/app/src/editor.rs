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
mod resize;
mod tools;
use resize::Step;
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
        story,
        font,
        pending: None,
        plan,
        page,
        camera,
        preferred: first.point.x,
        selection,
        tools: Tools::default(),
        resizing: None,
        undo: vec![],
        redo: vec![],
    })
}

type Selection = (Caret, Caret);

pub struct Editor<'a> {
    story: Story<'a>,
    pub font: Fonts,
    pending: Option<Ink>,
    plan: Plan<'static>,
    page: Identity,
    pub camera: Camera,
    preferred: Length,
    selection: Selection,
    pub tools: Tools,
    resizing: Option<resize::Gesture>,
    undo: Vec<Step>,
    redo: Vec<Step>,
}

impl<'doc> Editor<'doc> {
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
    pub fn guides(&self, v: View, out: &mut [u32], visible: bool, hover: Option<usize>) {
        let mut badge = None;
        for (i, [l, t, r, b]) in self.frame_rects(v) {
            let selected = self.tools.edge.filter(|e| e.0 == i);
            let hot = self.active_frame().or(hover) == Some(i)
                && self.tools.edge.is_none()
                && !self.tools.spacing();
            if visible {
                let color = if hot { 0x008679 } else { 0x93b6c6 };
                for edge in [
                    [l - 1, t - 1, r + 1, t],
                    [l - 1, b, r + 1, b + 1],
                    [l - 1, t, l, b],
                    [r, t, r + 1, b],
                ] {
                    v.rect(out, edge, color);
                }
            }
            if visible && let Some((_, (dx, dy))) = selected {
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
            if visible && hot {
                for (_, _, x, y) in resize::handles([l, t, r, b]) {
                    v.rect(out, [x - 4, y - 4, x + 5, y + 5], 0x008679);
                    v.rect(out, [x - 3, y - 3, x + 4, y + 4], 0xffffff);
                }
            }
            if hot || selected.is_some() {
                badge = Some((i, l, t, b));
            }
        }
        self.draw_tools(v, out);
        if let Some((i, l, t, b)) = badge {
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
            self.font.label(v, out, &label, (x + 9, y + 17), 13, ink);
        }
    }
    pub fn collapsed(&self) -> bool {
        self.selection.0.source == self.selection.1.source
    }
    pub fn paint(&self, v: View, out: &mut [u32], active: bool, blink: bool) -> Result<(), String> {
        v.paper(out)?;
        // A sample page rule in the gap between the two frame bands.
        let (l, t) = v.screen(366, 135);
        let (r, b) = v.screen(450, 137);
        if self.rule_clear() {
            v.rect(out, [l, t, r, b], 0x92724a);
        }
        let ui = self.current()?;
        let source = ok(self.story.read(&self.story.stamp()))?;
        let moves = self.gap_actions()?;
        let trial = if moves.is_empty() {
            None
        } else {
            self.story.preview(&self.story.stamp(), moves).ok()
        };
        let preview = trial
            .as_ref()
            .and_then(|edit| self.story.trial_place(edit, &self.plan, &self.font).ok())
            .filter(|placed| placed.remainder().is_none());
        let layout = preview.as_ref().unwrap_or_else(|| ui.layout());
        let marks = ok(layout.highlights(self.selection.0.source, self.selection.1.source))?;
        let selection = if active { 0x88baff } else { 0xcdd3dc };
        for line in layout.page_lines(self.page) {
            let l = ok(line)?;
            let size = ok(source.measure(l.first.source.0))?.formats().size.count();
            let paragraph = ok(source.paragraph(l.first.source.0))?;
            let extent = paragraph.ink()[l.first.source.1..l.last.source.1]
                .iter()
                .map(|s| if s.size == 0 { size } else { i64::from(s.size) })
                .max()
                .unwrap_or(size);
            let y = l.first.point.y.count();

            let top = v.screen(0, y - extent * 4 / 5).1;
            let bottom = v.screen(0, y + extent / 5).1;
            if bottom < 0 || top >= i64::from(v.size.1) {
                continue;
            }
            if let Some(m) = marks.iter().find(|m| m.from.line == l.first.line) {
                let left = v.screen(m.from.point.x.count(), 0).0;
                let right = v
                    .screen(m.to.point.x.count() + if m.separator { 4 } else { 0 }, 0)
                    .0;
                v.rect(out, [left, top, right, bottom], selection);
            }
            self.font.draw(
                v,
                out,
                &l,
                ok(source.paragraph(l.first.source.0))?,
                size,
                marks
                    .iter()
                    .find(|m| m.from.line == l.first.line)
                    .map(|m| (m.from.source.1, m.to.source.1)),
            )?;
            if blink && active && self.collapsed() && ui.focus().line == l.first.line {
                let at = v.screen(ui.focus().point.x.count(), 0).0;
                let ink = self.state()?.0;
                let em = if ink.size == 0 {
                    size
                } else {
                    i64::from(ink.size)
                };
                let top = v.screen(0, y - em * 4 / 5).1;
                let bottom = v.screen(0, y + em / 5).1;
                v.rect(out, [at, top, at + 2, bottom], 0x0039b8);
            }
        }
        Ok(())
    }
    #[cfg(test)]
    pub fn image(&self) -> Result<Vec<u32>, String> {
        let mut pixels = vec![0; 816 * 560];
        self.paint(View::fit((816, 560)), &mut pixels, true, true)?;
        Ok(pixels)
    }
    pub fn point(&mut self, pixel: (u32, u32), extend: bool) -> Result<bool, String> {
        self.click(pixel, extend, 1)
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
        let (mut lo, mut hi) = (0, text.len());
        if count == 2 && !text.is_empty() {
            // The right half of a glyph maps to the next insertion stop.
            let mut index = at.source.1;
            let line = ok(ui.layout().line(at.line))?;
            if index == text.len()
                || (at == line.last && at != line.first)
                || i64::from(pixel.0) < at.point.x.count()
            {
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
            lo = text[..index]
                .char_indices()
                .rev()
                .take_while(|(_, c)| class(*c) == kind)
                .last()
                .map_or(index, |(i, _)| i);
            hi = text[index..]
                .char_indices()
                .find(|(_, c)| class(*c) != kind)
                .map_or(text.len(), |(i, _)| index + i);
        }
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
        self.pending = None;
        if !extend && !self.collapsed() && matches!(key, Key::Previous | Key::Next) {
            let (a, b) = self.selection;
            self.select(
                if (a.source < b.source) == matches!(key, Key::Previous) {
                    a
                } else {
                    b
                },
                false,
            );
            return Ok(());
        }
        let mut ui = self.current()?;
        use verity_door::story::placement::Move;
        if matches!(key, Key::Up | Key::Down) {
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
        } else if ok(ui.press(key, extend))? {
            let at = ui.focus();
            self.select(at, extend);
        }
        Ok(())
    }

    pub fn tab(&mut self, reverse: bool) -> Result<(), String> {
        let (a, b) = self.range();
        if a.0 != b.0 {
            return self.format(Format::IndentStep(reverse));
        }
        if !reverse {
            return self.edit(Command::Text("\t"));
        }
        let read = ok(self.story.read(&self.story.stamp()))?;
        let text = ok(read.paragraph(a.0))?.text();
        if a == b && text[..a.1].ends_with('\t') {
            return self.edit(Command::Backspace);
        }
        if a == b && text[a.1..].starts_with('\t') {
            return self.edit(Command::Delete);
        }
        self.format(Format::IndentStep(true))
    }
    pub fn edit(&mut self, command: Command<'_>) -> Result<(), String> {
        if matches!(command, Command::Backspace)
            && self.collapsed()
            && self.selection.1.source.1 == 0
        {
            let f = self.state()?.1;
            if f.first.unwrap_or(Length::ZERO) != Length::ZERO {
                return self.format(Format::First(0));
            }
            if f.start.unwrap_or(Length::ZERO) != Length::ZERO {
                return self.format(Format::Left(0));
            }
        }
        if let Command::Text(text) = command {
            let (a, b) = self.range();
            let style = self.state()?.0;
            let end = a.1 + text.len();
            let actions = [
                Action::Replace(a, b, text),
                Action::Ink(a.0, a.1, end, style),
            ];
            return self.apply(&actions, (P(a.0, end), P(a.0, end)));
        }
        let ui = self.current()?;
        let Some(review) = ok(ui.review(command))? else {
            return Ok(());
        };
        let insertion = review.insertion();
        let change = ok(review.finish(Overflow::RequireFit))?;
        let placed = ok(self.story.trial_place(&change, &self.plan, &self.font))?;
        let at = ok(placed.carets(insertion))?
            .first()
            .copied()
            .ok_or("No visible insertion point")?;
        if ok(self.story.accept(change))? {
            self.undo.push(Step::Text(self.selection));
            self.redo.clear();
        }
        self.select(at, false);
        Ok(())
    }

    pub fn history(&mut self, redo: bool) -> Result<(), String> {
        self.pending = None;
        let (from, to) = if redo {
            (&mut self.redo, &mut self.undo)
        } else {
            (&mut self.undo, &mut self.redo)
        };
        let Some(step) = from.last() else {
            return Ok(());
        };
        let next = match step {
            Step::Text(sel) => *sel,
            Step::Geometry(_, _) => {
                let Some(Step::Geometry(plan, sel)) = from.pop() else {
                    unreachable!()
                };
                to.push(Step::Geometry(
                    std::mem::replace(&mut self.plan, plan),
                    self.selection,
                ));
                self.selection = sel;
                self.preferred = sel.1.point.x;
                return Ok(());
            }
        };
        let stamp = self.story.stamp();
        let changed = ok(if redo {
            self.story.redo(&stamp)
        } else {
            self.story.undo(&stamp)
        })?;
        if !changed {
            return Err("Unexpected history boundary".into());
        }
        from.pop();
        to.push(Step::Text(self.selection));
        self.selection = next;
        self.preferred = next.1.point.x;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{View, capture};
    #[test]
    fn drag_replace_history() -> Result<(), String> {
        let cap = capture()?;
        let mut e = sample(&cap)?;
        let original = e.image()?;
        e.history(false)?;
        assert_eq!(original, e.image()?);
        assert!(!e.point((0, 0), false)?);
        let hit = |word: &str, extra: usize| -> Result<(u32, u32), String> {
            let ui = e.current()?;
            let at = ok(ui
                .layout()
                .carets(P(1, STORY.find(word).ok_or("word")? + extra)))?
            .last()
            .copied()
            .ok_or("caret")?;
            Ok((at.point.x.count() as u32, at.point.y.count() as u32 - 6))
        };
        let a = hit("a light", 0)?;
        let b = hit("water.", 5)?;
        assert!(e.point(a, false)?);
        assert!(e.point(b, true)?);
        assert_eq!(
            ok(e.current()?.fragments())?,
            [["a light move across the water"]]
        );
        let before = e.image()?;
        e.edit(Command::Text("a lantern drift toward the pier"))?;
        let after = e.image()?;
        assert_ne!(after, before);
        e.history(false)?;
        assert_eq!(e.image()?, before);
        e.history(true)?;
        assert_eq!(e.image()?, after);
        e.history(false)?;
        e.edit(Command::Text("a boat"))?;
        let branch = e.image()?;
        e.history(true)?;
        assert_eq!(e.image()?, branch);
        Ok(())
    }
    #[test]
    fn refusal_is_atomic() -> Result<(), String> {
        let cap = capture()?;
        let mut e = sample(&cap)?;
        e.key(Key::Next, true)?;
        let before = e.image()?;
        assert!(
            e.edit(Command::Text(&"x".repeat(1000)))
                .unwrap_err()
                .contains("Overset")
        );
        assert!(e.edit(Command::Text("猫")).is_err());
        assert_eq!(before, e.image()?);
        assert_eq!(ok(e.current()?.fragments())?, [["T"]]);
        assert!(e.undo.is_empty());
        Ok(())
    }
    #[test]
    fn keys_and_boundaries() -> Result<(), String> {
        let cap = capture()?;
        let mut e = sample(&cap)?;
        e.edit(Command::Backspace)?;
        assert!(e.undo.is_empty());
        e.key(Key::End, false)?;
        e.key(Key::Home, true)?;
        assert_eq!(ok(e.current()?.fragments())?, [[TITLE]]);
        e.edit(Command::Text("Ferry"))?;
        assert_eq!(e.selection.1.source, P(0, 5));
        e.edit(Command::Backspace)?;
        e.key(Key::Home, false)?;
        e.edit(Command::Delete)?;
        e.key(Key::End, true)?;
        assert_eq!(ok(e.current()?.fragments())?, [["err"]]);
        Ok(())
    }
    #[test]
    fn surface_and_pointer_agree() -> Result<(), String> {
        let cap = capture()?;
        let e = sample(&cap)?;
        let mut view = View::fit((940, 540));
        assert!(e.paint(view, &mut [0; 2], true, false).is_err());
        let mut out = vec![0; 940 * 540];
        for _ in 0..8 {
            e.paint(view, &mut out, true, true)?;
            let page_x = e.selection.0.point.x.count();
            let (x, y) = view.screen(page_x, 90);
            assert_eq!(view.pixel((x, y)), Some((page_x as u32, 90)));
            assert_eq!(out[y as usize * 940 + x as usize], 0x0039b8);
            assert!(
                out.iter()
                    .any(|&c| c != 0xffffff && c > 0x303030 && c < 0xb00000)
            );
            view.zoom((x, y), true);
        }
        Ok(())
    }

    #[test]
    fn words_and_paragraphs() -> Result<(), String> {
        let cap = capture()?;
        let mut e = sample(&cap)?;
        for x in [48, 51, 55, 60] {
            assert!(e.click((x, 175), false, 2)?);
            assert_eq!(ok(e.current()?.fragments())?, [["By"]]);
        }
        e.key(Key::Previous, false)?;
        assert_eq!(e.selection.1.source, P(1, 0));
        e.click((51, 175), false, 3)?;
        assert_eq!(ok(e.current()?.fragments())?, [[STORY]]);
        e.key(Key::Next, false)?;
        assert_eq!(e.selection.1.source, P(1, STORY.len()));
        assert!(e.collapsed());
        e.click((60, 70), false, 3)?;
        assert_eq!(ok(e.current()?.fragments())?, [[TITLE]]);
        Ok(())
    }
    #[test]
    fn column_drag_both_directions() -> Result<(), String> {
        let cap = capture()?;
        let mut e = sample(&cap)?;
        let (a, b) = ((51, 175), (460, 180));
        assert!(e.point(a, false)?);
        assert!(e.point(e.drag_target((390, 200)), true)?);
        assert!(e.point(b, true)?);
        let forward = e.image()?;
        let (first, last) = e.selection;
        assert!(last.source.0 > first.source.0);
        assert!(e.point(b, false)?);
        assert!(e.point(a, true)?);
        assert_eq!(e.selection, (last, first));
        assert_eq!(forward, e.image()?);
        Ok(())
    }
    #[test]
    fn focus_and_blink() -> Result<(), String> {
        let cap = capture()?;
        let mut e = sample(&cap)?;
        let v = View::fit((816, 560));
        let mut out = vec![0; 816 * 560];
        e.paint(v, &mut out, true, true)?;
        assert!(out.contains(&0x0039b8));
        e.paint(v, &mut out, false, false)?;
        assert!(!out.contains(&0x0039b8));
        e.key(Key::Next, true)?;
        assert!(!e.collapsed());
        for (active, color) in [(true, 0x88baff), (false, 0xcdd3dc)] {
            e.paint(v, &mut out, active, true)?;
            assert!(out.contains(&color));
            assert!(!out.contains(&0x0039b8));
        }
        Ok(())
    }
    #[test]
    fn zoom_pin_round_trip() {
        for p in [(0, 0), (815, 559), (259, 151), (100, 79)] {
            let mut v = View::fit((816, 560));
            let target = v.pixel(p);
            for up in [true, false] {
                for _ in 0..51 {
                    v.zoom(p, up);
                    assert_eq!(v.pixel(p), target);
                }
            }
        }
    }
    #[test]
    fn input_to_buffer() -> Result<(), String> {
        let cap = capture()?;
        let mut e = sample(&cap)?;
        let mut samples = Vec::new();
        let view = View::fit((1024, 600));
        let mut out = vec![0; 1024 * 600];
        for _ in 0..32 {
            let t = std::time::Instant::now();
            e.edit(Command::Text("X"))?;
            e.paint(view, &mut out, true, true)?;
            std::hint::black_box(&out);
            samples.push(t.elapsed());
            e.history(false)?;
        }
        samples.sort();
        println!(
            "32 edits to CPU buffer, median {:?}, p95 {:?}",
            samples[16], samples[30]
        );
        Ok(())
    }

    #[test]
    fn live_carets_follow_shaped_positions() -> Result<(), String> {
        let cap = capture()?;
        let e = sample(&cap)?;
        let ui = e.current()?;
        let mut checked = 0;
        for line in ui.layout().page_lines(e.page) {
            let l = ok(line)?;
            for stop in &l.row.run.stops {
                let pos = P(l.first.source.0, stop.byte);
                let x = l.first.point.x.count() + stop.advance.result().count();
                let y = l.first.point.y.count() - 5;
                let hits = ok(ui.targets(&e.camera, e.page, (x as u32, y as u32)))?;
                let hit = hits.first().and_then(|h| h.caret).ok_or("no target")?;
                assert_eq!(hit.source, pos);
                assert_eq!(hit.line, l.first.line);
                checked += 1;
            }
        }
        assert!(checked > 400);
        Ok(())
    }

    #[test]
    fn fixed_column_starts_across_edits() -> Result<(), String> {
        let cap = capture()?;
        let mut e = sample(&cap)?;
        let check = |e: &Editor<'_>| -> Result<(), String> {
            let ui = e.current()?;
            let mut seen = [false; 2];
            for row in ui.layout().page_lines(e.page) {
                let row = ok(row)?;
                let x = row.first.point.x.count();
                match row.first.frame.get() {
                    1 => assert!((x + row.last.point.x.count() - 816).abs() <= 1),
                    2 => {
                        seen[0] = true;
                        assert_eq!(x, 48)
                    }
                    3 => {
                        seen[1] = true;
                        assert_eq!(x, 432)
                    }
                    _ => return Err("unexpected column".into()),
                }
            }
            assert_eq!(seen, [true, true]);
            Ok(())
        };
        check(&e)?;
        assert!(e.point((48, 170), false)?);
        e.edit(Command::Text("Wide "))?;
        check(&e)?;
        e.history(false)?;
        check(&e)?;
        e.history(true)?;
        check(&e)
    }
}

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
impl Editor<'_> {
    fn range(&self) -> (P, P) {
        let (a, b) = (self.selection.0.source, self.selection.1.source);
        (a.min(b), a.max(b))
    }
    pub fn paragraph_count(&self) -> usize {
        let (a, b) = self.range();
        b.0 - a.0 + 1 - usize::from(b.0 > a.0 && b.1 == 0)
    }
    pub fn breaks_by_paragraph(&self, whole: bool) -> Result<Vec<Vec<usize>>, String> {
        let (start, count) = if whole {
            (
                0,
                ok(self.story.read(&self.story.stamp()))?.paragraphs().len(),
            )
        } else {
            (self.range().0.0, self.paragraph_count())
        };
        let mut result = vec![Vec::new(); count];
        let ui = self.current()?;
        for row in ui.layout().rows() {
            let P(i, byte) = row.start;
            if (start..start + count).contains(&i) {
                result[i - start].push(byte);
            }
        }
        Ok(result)
    }
    pub fn state(&self) -> Result<(Ink, Overrides), String> {
        let (a, b) = self.range();
        let p = ok(ok(self.story.read(&self.story.stamp()))?.paragraph(a.0))?;
        let index = if a == b { a.1.saturating_sub(1) } else { a.1 };
        let ink = self
            .pending
            .or_else(|| p.ink().get(index).copied())
            .unwrap_or_default();
        Ok((ink, p.local()))
    }
    pub fn mixed(&self) -> Result<Mixed, String> {
        let mut diff = Mixed::default();
        let (a, b) = self.range();
        if a == b {
            return Ok(diff);
        }
        let (first, base) = self.state()?;
        let read = ok(self.story.read(&self.story.stamp()))?;
        let size = |ink: Ink, p: Overrides| {
            if ink.size == 0 {
                p.size.unwrap_or(Length::ZERO).count()
            } else {
                i64::from(ink.size)
            }
        };
        for i in a.0..=b.0 {
            if i == b.0 && b.1 == 0 {
                break;
            }
            let para = ok(read.paragraph(i))?;
            let local = para.local();
            diff.align |= base.alignment != local.alignment;
            diff.mode |= base.composition != local.composition;
            for (slot, different) in diff.fields.iter_mut().zip([
                base.leading != local.leading,
                base.first != local.first,
                base.start != local.start,
                base.end != local.end,
                base.before != local.before,
                base.after != local.after,
            ]) {
                *slot |= different;
            }
            let start = if i == a.0 { a.1 } else { 0 };
            let end = if i == b.0 { b.1 } else { para.text().len() };
            for &ink in &para.ink()[start..end] {
                diff.font |= ink.family != first.family;
                diff.size |= size(ink, local) != size(first, base);
                diff.flags |= ink.flags ^ first.flags;
                diff.color |= ink.color != first.color;
                diff.track |= ink.tracking != first.tracking;
            }
        }
        Ok(diff)
    }
    pub fn cycle_story(&mut self) -> Result<(), String> {
        let read = ok(self.story.read(&self.story.stamp()))?;
        let mode = cycle(self.state()?.1.composition);
        let actions = read
            .paragraphs()
            .iter()
            .enumerate()
            .map(|(i, p)| {
                Action::Format(
                    i,
                    Overrides {
                        composition: mode,
                        ..p.local()
                    },
                )
            })
            .collect::<Vec<_>>();
        self.apply(&actions, (self.selection.0.source, self.selection.1.source))
    }
    pub fn select_all(&mut self) -> Result<(), String> {
        let ui = self.current()?;
        let rows = ui.layout().rows();
        let a = ok(ui.layout().line(0))?.first;
        let b = ok(ui.layout().line(rows.len() - 1))?.last;
        self.selection = (a, b);
        self.pending = None;
        self.preferred = b.point.x;
        Ok(())
    }
    fn apply(&mut self, actions: &[Action<'_>], (a, b): (P, P)) -> Result<(), String> {
        let change = ok(self
            .story
            .preview(&self.story.stamp(), actions.iter().copied()))?;
        let layout = ok(self.story.trial_place(&change, &self.plan, &self.font))?;
        if layout.remainder().is_some() {
            return Err("Overset: not enough room in the frames".into());
        }
        let resolve = |p, old: Caret| -> Result<Caret, String> {
            let stops = ok(layout.carets(p))?;
            stops
                .iter()
                .find(|c| c.line == old.line)
                .or(stops.first())
                .copied()
                .ok_or("Hidden insertion point".into())
        };
        let x = resolve(a, self.selection.0)?;
        let y = if a == b {
            x
        } else {
            resolve(b, self.selection.1)?
        };
        if ok(self.story.accept(change))? {
            self.undo.push(Step::Text(self.selection));
            self.redo.clear();
        }
        self.selection = (x, y);
        self.preferred = y.point.x;
        Ok(())
    }
    pub fn format(&mut self, change: Format) -> Result<(), String> {
        use Format::*;
        let (base, _) = self.state()?;
        let (a, b) = self.range();
        let char_change = matches!(
            change,
            Family(_) | Size(_) | Flag(_) | Color(_) | Track(_) | Clear
        );
        let mixed_flags = self.mixed()?.flags;
        let set = |mut s: Ink| {
            match change {
                Family(n) => s.family = n,
                Size(n) => s.size = n.clamp(8, 72) as u8,
                Flag(mask) => s.flags = (s.flags & !mask) | ((!base.flags | mixed_flags) & mask),
                Color(n) => s.color = n,
                Track(n) => s.tracking = n.clamp(-10, 50) as i8,
                Clear => s = Ink::default(),
                _ => {}
            }
            s
        };
        if a == b && char_change {
            self.pending = Some(set(base));
            return Ok(());
        }
        let read = ok(self.story.read(&self.story.stamp()))?;
        let mut actions = vec![];
        for i in a.0..=b.0 {
            if i == b.0 && b.1 == 0 && i > a.0 {
                break;
            }
            let p = ok(read.paragraph(i))?;
            let mut f = p.local();
            if char_change {
                if let Size(n) = change
                    && n > f.leading.unwrap_or(Length::ZERO).count()
                {
                    f.leading = Some(len(n.clamp(8, 72) + 3)?);
                    actions.push(Action::Format(i, f));
                }
                let mut from = if i == a.0 { a.1 } else { 0 };
                let end = if i == b.0 { b.1 } else { p.text().len() };
                while from < end {
                    let s = p.ink()[from];
                    let mut to = from + 1;
                    while to < end && p.ink()[to] == s {
                        to += 1
                    }
                    actions.push(Action::Ink(i, from, to, set(s)));
                    from = to;
                }
            } else {
                match change {
                    Align(v) => f.alignment = Some(v),
                    Leading(v) => {
                        f.leading = Some(len(v.clamp(8, 96))?);
                        for (byte, _) in p.text().char_indices() {
                            if p.advance_at(byte).is_some() {
                                actions.push(Action::LineAdvance(P(i, byte), 0));
                            }
                        }
                    }
                    IndentStep(reverse) => {
                        let old = f.first.unwrap_or(Length::ZERO).count();
                        let next = if reverse {
                            (old - 18).max(0).min(old)
                        } else {
                            (old + 18).min(120)
                        };
                        if next == old {
                            continue;
                        }
                        f.first = Some(len(next)?);
                    }
                    First(v) => {
                        f.first = Some(len(v.clamp(-f.start.unwrap_or(Length::ZERO).count(), 120))?)
                    }
                    Left(v) => {
                        f.start = Some(len(
                            v.clamp((-f.first.unwrap_or(Length::ZERO).count()).max(0), 120)
                        )?)
                    }
                    Right(v) => f.end = Some(len(v.clamp(0, 120))?),
                    Before(v) => f.before = Some(len(v.clamp(0, 96))?),
                    After(v) => f.after = Some(len(v.clamp(0, 96))?),
                    Compose(mode) => f.composition = mode,
                    ResetIndents => {
                        f.first = Some(Length::ZERO);
                        f.start = Some(Length::ZERO);
                        f.end = Some(Length::ZERO);
                    }
                    _ => {}
                }
                actions.push(Action::Format(i, f));
            }
        }
        if actions.is_empty() {
            return Ok(());
        }
        self.apply(&actions, (self.selection.0.source, self.selection.1.source))
    }
}

#[cfg(test)]
mod formatting_tests {
    use super::*;
    use Format::*;
    #[test]
    fn inline_range_and_history() -> Result<(), String> {
        let cap = crate::capture()?;
        let mut e = sample(&cap)?;
        e.click((56, 175), false, 2)?;
        let before = e.image()?;
        let changes = [
            Family(2),
            Size(22),
            Color(3),
            Flag(1),
            Flag(2),
            Flag(4),
            Flag(8),
            Flag(16),
            Track(4),
        ];
        for f in changes {
            e.format(f)?;
        }
        let changed = e.image()?;
        assert!(before != changed);
        let p = ok(ok(e.story.read(&e.story.stamp()))?.paragraph(1))?;
        assert_eq!(
            p.ink()[0],
            Ink {
                family: 2,
                size: 22,
                color: 3,
                flags: 31,
                tracking: 4
            }
        );
        assert_eq!(p.ink()[2], Ink::default());
        for _ in changes {
            e.history(false)?;
        }
        assert!(e.image()? == before);
        for _ in changes {
            e.history(true)?;
        }
        assert!(e.image()? == changed);
        e.format(Clear)?;
        assert!(e.image()? == before);
        Ok(())
    }
    #[test]
    fn typing_and_splits() -> Result<(), String> {
        let cap = crate::capture()?;
        let mut e = sample(&cap)?;
        e.point((48, 175), false)?;
        e.format(Flag(1))?;
        e.format(Family(6))?;
        e.edit(Command::Text("caf\u{e9}"))?;
        e.edit(Command::Break)?;
        e.edit(Command::Text("test"))?;
        let source = ok(e.story.read(&e.story.stamp()))?;
        assert_eq!(ok(source.paragraph(1))?.text(), "caf\u{e9}");
        assert_eq!(ok(source.paragraph(2))?.ink()[3].family, 6);
        assert_eq!(ok(source.paragraph(2))?.ink()[4], Ink::default());
        for _ in 0..3 {
            e.history(false)?;
        }
        assert_eq!(
            ok(ok(e.story.read(&e.story.stamp()))?.paragraph(1))?.text(),
            STORY
        );
        Ok(())
    }
    #[test]
    fn paragraph_controls_and_atomic_overflow() -> Result<(), String> {
        let cap = crate::capture()?;
        let mut e = sample(&cap)?;
        e.point((48, 175), false)?;
        for f in [
            Leading(27),
            Left(12),
            Right(8),
            First(-4),
            Before(4),
            After(8),
            Align(Alignment::End),
            Align(Alignment::Justified),
            Compose(Composition::Balanced),
        ] {
            e.format(f)?;
        }
        let (_, f) = e.state()?;
        assert_eq!(f.first.unwrap().count(), -4);
        assert_eq!(f.composition, Composition::Balanced);
        assert_eq!(f.alignment, Some(Alignment::Justified));
        let ui = e.current()?;
        assert_eq!(ok(ui.layout().line(1))?.first.point.x.count(), 56);
        assert_eq!(ok(ui.layout().line(1))?.last.point.x.count(), 376);
        e.select_all()?;
        let before = e.image()?;
        let count = e.undo.len();
        assert!(e.format(Size(70)).is_err());
        assert_eq!(count, e.undo.len());
        assert!(before == e.image()?);
        Ok(())
    }
    #[test]
    fn all_faces_and_sizes() -> Result<(), String> {
        let cap = crate::capture()?;
        let mut e = sample(&cap)?;
        e.click((56, 175), false, 2)?;
        for i in 0..crate::font::FAMILIES.len() {
            e.format(Family(i as u8))?;
            for f in [1, 2, 1, 2] {
                e.format(Flag(f))?;
                e.image()?;
            }
        }
        Ok(())
    }
    #[test]
    fn balanced_changes_breaks_without_changing_source() -> Result<(), String> {
        let cap = crate::capture()?;
        let mut e = sample(&cap)?;
        e.select_all()?;
        let breaks = |e: &Editor<'_>| -> Result<Vec<P>, String> {
            Ok(e.current()?
                .layout()
                .rows()
                .iter()
                .map(|r| r.start)
                .collect())
        };
        let original = breaks(&e)?;
        e.format(Compose(Composition::Balanced))?;
        assert_ne!(breaks(&e)?, original);
        assert_eq!(
            ok(ok(e.story.read(&e.story.stamp()))?.paragraph(1))?.text(),
            STORY
        );
        e.history(false)?;
        assert_eq!(breaks(&e)?, original);
        Ok(())
    }
}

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
mod comparison {
    use super::*;
    #[test]
    fn mixed_emphasis_unifies_and_undo_restores() -> Result<(), String> {
        let cap = crate::capture()?;
        let mut e = sample(&cap)?;
        e.click((56, 175), false, 2)?;
        e.format(Format::Flag(1))?;
        e.format(Format::Family(2))?;
        e.format(Format::First(18))?;
        e.select_all()?;
        let m = e.mixed()?;
        assert!(m.font && m.size && m.align && m.flags == 1 && m.fields[1]);
        e.format(Format::Flag(1))?;
        assert_eq!(e.mixed()?.flags, 0);
        assert_eq!(e.state()?.0.flags, 1);
        e.history(false)?;
        assert_eq!(e.mixed()?.flags, 1);
        Ok(())
    }
    #[test]
    fn three_modes_hold_text_and_selection() -> Result<(), String> {
        let cap = crate::capture()?;
        let mut e = sample(&cap)?;
        e.click((56, 175), false, 2)?;
        let original = e.image()?;
        let span = e.range();
        for mode in [
            Composition::Balanced,
            Composition::KnuthPlass,
            Composition::Greedy,
        ] {
            e.cycle_story()?;
            assert_eq!(e.range(), span);
            let read = ok(e.story.read(&e.story.stamp()))?;
            for p in read.paragraphs() {
                assert_eq!(p.local().composition, mode)
            }
            let ui = e.current()?;
            assert_eq!(ok(ui.fragments())?, [["By"]]);
            for line in ui.layout().page_lines(e.page) {
                let l = ok(line)?;
                for stop in &l.row.run.stops {
                    let x = l.first.point.x.count() + stop.advance.result().count();
                    let y = l.first.point.y.count() - 5;
                    let hits = ok(ui.targets(&e.camera, e.page, (x as u32, y as u32)))?;
                    assert_eq!(
                        hits.first().and_then(|h| h.caret).map(|c| c.source),
                        Some(P(l.first.source.0, stop.byte))
                    );
                }
            }
        }
        assert!(e.image()? == original);
        e.history(false)?;
        assert_eq!(e.state()?.1.composition, Composition::KnuthPlass);
        e.history(true)?;
        assert!(e.image()? == original);
        Ok(())
    }
}

#[cfg(test)]
mod paragraph_regressions {
    use super::*;
    #[test]
    fn backspace_removes_indent_before_joining() -> Result<(), String> {
        let cap = crate::capture()?;
        let mut e = sample(&cap)?;
        e.point((48, 175), false)?;
        e.format(Format::First(18))?;
        assert_eq!(e.selection.1.point.x.count(), 66);
        e.edit(Command::Backspace)?;
        assert_eq!(e.selection.1.source, P(1, 0));
        assert_eq!(e.selection.1.point.x.count(), 48);
        e.history(false)?;
        assert_eq!(e.selection.1.point.x.count(), 66);
        Ok(())
    }
    #[test]
    fn reverse_selection_all_modes_and_clear() -> Result<(), String> {
        let cap = crate::capture()?;
        let mut e = sample(&cap)?;
        e.point((490, 175), false)?;
        e.point((54, 175), true)?;
        let span = e.range();
        assert!(e.paragraph_count() >= 3);
        for f in [
            Format::Left(8),
            Format::First(18),
            Format::Right(4),
            Format::ResetIndents,
        ] {
            e.format(f)?;
        }
        for mode in [
            Composition::Balanced,
            Composition::KnuthPlass,
            Composition::Greedy,
        ] {
            e.format(Format::Compose(mode))?;
            assert_eq!(span, e.range());
            let read = ok(e.story.read(&e.story.stamp()))?;
            for (i, p) in read.paragraphs().iter().enumerate() {
                let selected = (span.0.0..span.0.0 + e.paragraph_count()).contains(&i);
                assert_eq!(
                    p.local().composition,
                    if selected { mode } else { Composition::Greedy }
                );
                for n in [p.local().first, p.local().start, p.local().end] {
                    assert_eq!(n, Some(Length::ZERO));
                }
            }
            let ui = e.current()?;
            for row in ui.layout().page_lines(e.page) {
                let c = ok(row)?.first;
                if c.source.0 > 0 {
                    assert_eq!(c.point.x.count(), if c.frame.get() == 2 { 48 } else { 432 });
                }
            }
        }
        Ok(())
    }
}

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
        e.guides(v, &mut out, false, None);
        assert!(out.iter().all(|&px| px == 0));
        e.guides(v, &mut out, false, Some(1));
        assert!(out.contains(&0xe6f7f4));
        e.guides(v, &mut out, true, Some(1));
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
mod tab_tests {
    use super::*;
    fn body(e: &Editor<'_>) -> Result<String, String> {
        let read = ok(e.story.read(&e.story.stamp()))?;
        Ok(ok(read.paragraph(1))?.text().to_owned())
    }
    #[test]
    fn inline_tab_editing_and_history() -> Result<(), String> {
        let cap = crate::capture()?;
        for mode in [
            Composition::Greedy,
            Composition::Balanced,
            Composition::KnuthPlass,
        ] {
            let mut e = sample(&cap)?;
            e.point((48, 175), false)?;
            e.format(Format::Compose(mode))?;
            let initial = e.image()?;
            e.tab(false)?;
            assert_eq!(e.selection.1.source, P(1, 1));
            assert_eq!(e.selection.1.point.x.count(), 96);
            assert_eq!(body(&e)?, format!("\t{STORY}"));
            e.tab(false)?;
            assert_eq!(e.selection.1.point.x.count(), 144);
            e.edit(Command::Text("Hi"))?;
            assert_eq!(body(&e)?, format!("\t\tHi{STORY}"));
            e.history(false)?;
            e.edit(Command::Backspace)?;
            assert_eq!(body(&e)?, format!("\t{STORY}"));
            e.history(false)?;
            assert_eq!(body(&e)?, format!("\t\t{STORY}"));
            e.history(true)?;
            e.tab(true)?;
            assert_eq!(initial, e.image()?);
            e.key(Key::Next, false)?;
            e.key(Key::Next, false)?;
            let before = e.selection.1.point.x;
            e.tab(false)?;
            assert_eq!(e.selection.1.point.x.count(), 96);
            assert_eq!(body(&e)?, STORY.replacen("By", "By\t", 1));
            e.key(Key::Previous, false)?;
            assert_eq!(before, e.selection.1.point.x);
            e.edit(Command::Delete)?;
            assert_eq!(body(&e)?, STORY);
            assert_eq!(e.state()?.1.first, Some(Length::ZERO));
        }
        Ok(())
    }
    #[test]
    fn inline_tab_selection_and_justification() -> Result<(), String> {
        let cap = crate::capture()?;
        let mut e = sample(&cap)?;
        e.click((56, 175), false, 2)?;
        e.tab(false)?;
        assert_eq!(body(&e)?, STORY.replacen("By", "\t", 1));
        e.history(false)?;
        assert_eq!(body(&e)?, STORY);
        e.key(Key::Next, false)?;
        e.edit(Command::Text(" a"))?;
        e.tab(false)?;
        let at = e.selection.1.source;
        e.format(Format::Align(Alignment::Justified))?;
        for mode in [
            Composition::Greedy,
            Composition::Balanced,
            Composition::KnuthPlass,
        ] {
            e.format(Format::Compose(mode))?;
            assert_eq!(e.selection.1.point.x.count(), 96);
            let y = e.selection.1.point.y.count() - 5;
            e.point((96, y as u32), false)?;
            assert_eq!(e.selection.1.source, at);
        }
        Ok(())
    }
}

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
