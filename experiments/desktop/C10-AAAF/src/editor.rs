use std::num::{NonZeroU32, NonZeroU64};
use verity_door::story::{Story, placement::Caret};
use verity_door::{
    Capture,
    story::{
        Action, Identity, Overrides, Position as P,
        measure::{Direction, Length},
        placement::{Frame, Plan, Point, Size},
    },
};
use verity_stand_in::StandIn;
use verity_window::{Camera, Command, Image, Interaction, Key, Overflow};

const TITLE: &str = "The last ferry";
const STORY: &str = concat!(
    "By six the tide had covered the steps. From the end of the pier we watched a light move across the water. ",
    "It winked out behind the breakwater and came back brighter. The ferry was coming home. ",
    "On the deck a boy in a blue coat held a paper boat between his hands. He waited until the ropes were tied, ",
    "then leaned over the rail and let it go. For a little while the two boats floated side by side."
);
fn ok<T, E: std::fmt::Debug>(r: Result<T, E>) -> Result<T, String> {
    r.map_err(|e| format!("{e:?}"))
}
fn len(n: i64) -> Result<Length, String> {
    ok(Length::new(n))
}
fn format(size: i64, leading: i64) -> Result<Overrides, String> {
    Ok(Overrides {
        size: Some(len(size)?),
        leading: Some(len(leading)?),
        start: Some(Length::ZERO),
        end: Some(Length::ZERO),
        first: Some(Length::ZERO),
        before: Some(Length::ZERO),
        after: Some(Length::ZERO),
    })
}
// Hit regions in the fixed C10 sample. Keep gutters inert except during a drag.
pub fn editable((x, y): (u32, u32)) -> bool {
    matches!((x,y),(48..=767,42..=113)|(48..=383|432..=767,162..=377))
}
pub fn drag_target((x, y): (u32, u32)) -> (u32, u32) {
    if y < 138 {
        (x.clamp(48, 767), y.clamp(42, 113))
    } else {
        (
            if x < 408 {
                x.clamp(48, 383)
            } else {
                x.clamp(432, 767)
            },
            y.clamp(162, 377),
        )
    }
}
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
    let left = make(2, 48, 162, 336, 216)?;
    let right = make(3, 432, 162, 336, 216)?;
    ok(Plan::new(vec![title, left, right], Direction::LeftToRight))
}

pub fn sample(cap: &Capture) -> Result<Editor<'_>, String> {
    let page = Identity::new(4).ok_or("page")?;
    let owner = Identity::new(1).ok_or("owner")?;
    let mut story = ok(cap.story(
        cap.revision().ok_or("revision")?,
        owner,
        &format!("{TITLE}{STORY}"),
    ))?;
    let edit = ok(story.preview(
        &story.stamp(),
        [
            Action::Split(P(0, TITLE.len())),
            Action::Format(0, format(72, 54)?),
            Action::Format(1, format(24, 27)?),
        ],
    ))?;
    let plan = frames(page)?;
    let placed = ok(story.trial_place(&edit, &plan, &StandIn))?;
    if placed.remainder().is_some() {
        return Err("overset".into());
    }
    let camera = Camera {
        size: (816, 432),
        step: NonZeroU32::MIN,
        origin: Point::new(Length::ZERO, Length::ZERO),
    };

    ok(story.accept(edit))?;
    let first = ok(Interaction::new(&story, &plan, &StandIn))?.focus();
    let selection = (first, first);
    Ok(Editor {
        story,
        plan,
        page,
        camera,
        preferred: first.point.x,
        selection,
        undo: vec![],
        redo: vec![],
    })
}

type Selection = (Caret, Caret);

pub struct Editor<'a> {
    story: Story<'a>,
    plan: Plan<'static>,
    page: Identity,
    pub camera: Camera,
    preferred: Length,
    selection: Selection,
    undo: Vec<Selection>,
    redo: Vec<Selection>,
}

impl<'doc> Editor<'doc> {
    fn current(&self) -> Result<Interaction<'_, 'doc, StandIn>, String> {
        let mut ui = ok(Interaction::new(&self.story, &self.plan, &StandIn))?;
        ok(ui.point(self.selection.0, false))?;
        ok(ui.point(self.selection.1, true))?;
        Ok(ui)
    }

    pub fn collapsed(&self) -> bool {
        self.selection.0.source == self.selection.1.source
    }
    pub fn frame(&self, caret: bool) -> Result<Image, String> {
        let ui = self.current()?;
        ok(self.camera.draw(
            ui.layout(),
            self.page,
            verity_window::Marks {
                cursor: (caret && self.collapsed()).then_some(ui.focus()),
                selection: Some(ui.span()),
            },
        ))
    }
    #[cfg(test)]
    pub fn image(&self) -> Result<Image, String> {
        self.frame(true)
    }

    pub fn point(&mut self, pixel: (u32, u32), extend: bool) -> Result<bool, String> {
        self.click(pixel, extend, 1)
    }
    pub fn click(&mut self, pixel: (u32, u32), extend: bool, count: u8) -> Result<bool, String> {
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

    pub fn edit(&mut self, command: Command<'_>) -> Result<(), String> {
        let ui = self.current()?;
        let Some(review) = ok(ui.review(command))? else {
            return Ok(());
        };
        let insertion = review.insertion();
        let change = ok(review.finish(Overflow::RequireFit))?;
        let placed = ok(self.story.trial_place(&change, &self.plan, &StandIn))?;
        let at = ok(placed.carets(insertion))?
            .first()
            .copied()
            .ok_or("No visible insertion point")?;
        if ok(self.story.accept(change))? {
            self.undo.push(self.selection);
            self.redo.clear();
        }
        self.select(at, false);
        Ok(())
    }

    pub fn history(&mut self, redo: bool) -> Result<(), String> {
        let (from, to) = if redo {
            (&mut self.redo, &mut self.undo)
        } else {
            (&mut self.undo, &mut self.redo)
        };
        let Some(&next) = from.last() else {
            return Ok(());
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
        to.push(self.selection);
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
        assert!(e.point((294, 229), false)?);
        assert!(e.point((318, 258), true)?);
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
        let image = sample(&cap)?.frame(false)?;
        let mut view = View::fit((940, 540));
        assert_eq!(view.pixel((62, 54)), Some((0, 0)));
        assert_eq!(view.pixel((878, 54)), None);
        assert_eq!(view.pixel((62, 486)), None);
        assert!(view.paint(&image, &mut [0; 2], true).is_err());
        let mut pixels = vec![0; 940 * 540];
        let rows: Vec<_> = image.rows().collect();
        for _ in 0..4 {
            view.paint(&image, &mut pixels, true)?;
            for (i, &value) in pixels.iter().enumerate() {
                let expected =
                    view.pixel(((i % 940) as i64, (i / 940) as i64))
                        .map_or(0x22272e, |(x, y)| {
                            let [r, g, b] = rows[y as usize][x as usize];
                            u32::from_be_bytes([0, r, g, b])
                        });
                assert_eq!(expected, value);
            }
            let pin = (321, 205);
            let p = view.pixel(pin);
            view.zoom(pin, true);
            assert!(view.pixel(pin).is_some() && p.is_some());
            view.pan(-12, 9);
        }
        Ok(())
    }

    #[test]
    fn words_and_paragraphs() -> Result<(), String> {
        let cap = capture()?;
        let mut e = sample(&cap)?;
        for x in [48, 59, 60, 71] {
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
        assert!(e.point(drag_target((390, 200)), true)?);
        assert!(e.point(b, true)?);
        let forward = e.image()?;
        let (first, last) = e.selection;
        assert!(last.source.1 > 150);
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
        let v = View::fit((816, 432));
        let mut out = vec![0; 816 * 432];
        v.paint(&e.frame(true)?, &mut out, true)?;
        assert!(out.contains(&0x0039b8));
        v.paint(&e.frame(false)?, &mut out, false)?;
        assert!(!out.contains(&0x0039b8));
        e.key(Key::Next, true)?;
        assert_eq!(e.frame(true)?, e.frame(false)?);
        for (active, color) in [(true, 0x88baff), (false, 0xcdd3dc)] {
            v.paint(&e.image()?, &mut out, active)?;
            assert!(out.contains(&color));
            assert!(!out.contains(&0x0039b8));
        }
        Ok(())
    }
    #[test]
    fn zoom_pin_round_trip() {
        for p in [(0, 0), (815, 431), (259, 151), (100, 79)] {
            let mut v = View::fit((816, 432));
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
            view.paint(&e.image()?, &mut out, true)?;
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
}
