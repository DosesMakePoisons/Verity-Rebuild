use super::*;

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
    pub fn try_frame_height(&mut self, accept: bool) -> Result<(), String> {
        self.begin_transform(0, (0, 1), (0, 0))?;
        self.tools.bypass = true;
        for dy in [25, -35, 55, 20] {
            self.preview_resize(View::portrait((676, 876)), (0, dy))?;
            let reference = Fonts::load()?;
            let fresh = ok(self
                .story
                .place(&self.story.stamp(), &self.plan, &reference))?;
            assert_eq!(fresh.rows(), self.current()?.layout().rows());
            let (anchor, focus) = self.selection;
            assert!(ok(fresh.carets(anchor.source))?.contains(&anchor));
            assert!(ok(fresh.carets(focus.source))?.contains(&focus));
        }
        self.tools.bypass = false;
        self.finish_resize(accept)?;
        Ok(())
    }
    pub fn compare_frames(&self, other: &Editor<'_>) -> Result<(), String> {
        let current = self.current()?;
        let fresh = other.current()?;
        let (a, b) = (current.layout(), fresh.layout());
        assert_eq!(a.remainder(), b.remainder());
        assert_eq!(self.binding(), other.binding());
        for (index, (left, right)) in self
            .plan
            .frames()
            .iter()
            .zip(other.plan.frames())
            .enumerate()
        {
            assert_eq!(resize::bounds(left), resize::bounds(right));
            assert_eq!(ok(a.frame(index))?, ok(b.frame(index))?);
        }
        let positions = a
            .rows()
            .iter()
            .flat_map(|row| row.run.stops.iter().map(|stop| P(row.start.0, stop.byte)));
        for p in positions {
            assert_eq!(ok(a.carets(p))?, ok(b.carets(p))?);
        }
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
