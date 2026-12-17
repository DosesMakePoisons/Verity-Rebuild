//! Publication indentation, text changes and selection rebasing.
use super::*;
impl<'doc> Editor<'doc> {
    pub fn visible_selection(&self) -> bool {
        self.selection.0.page == self.page || self.selection.1.page == self.page
    }
    pub(super) fn require_caret(&self) -> Result<(), String> {
        if !self.visible_selection() {
            return Err(
                "This linked frame is empty. Edit the preceding frame or resize it.".into(),
            );
        }
        Ok(())
    }
    // The first visible character of a linked frame can be mid-sentence.
    pub fn at_continuation(&self) -> Result<bool, String> {
        let at = self.selection.1;
        if !self.collapsed()
            || at.source.1 == 0
            || at.page != self.page
            || self.plan.frames().len() < 2
        {
            return Ok(false);
        }
        let ui = self.current()?;
        let line = ok(ui.layout().line(at.line))?;
        if line.first != at || at.line == 0 {
            return Ok(false);
        }
        let previous = ok(ui.layout().line(at.line - 1))?;
        Ok(previous.last.frame != at.frame && previous.last.source == at.source)
    }
    // Publication keyboard policy. Keep literal tabs available in running text.
    pub fn publication_tab(&mut self, reverse: bool) -> Result<(), String> {
        if self.at_continuation()? {
            return Ok(());
        }
        if !self.collapsed() {
            return self.format(Format::IndentStep(reverse));
        }
        if self.selection.1.source.1 == 0 {
            let p = self.selection.1.source.0;
            let source = ok(self.story.read(&self.story.stamp()))?;
            if !ok(source.paragraph(p))?.text().starts_with('\t') {
                return self.format(Format::IndentStep(reverse));
            }
        }
        self.tab(reverse)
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
        self.require_caret()?;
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
        self.commit_text(change, (insertion, insertion))
    }
    pub(super) fn apply(&mut self, actions: &[Action<'_>], range: (P, P)) -> Result<(), String> {
        let change = ok(self
            .story
            .preview(&self.story.stamp(), actions.iter().copied()))?;
        self.commit_text(change, range)
    }
    // No authored or history mutation before both endpoints are visible.
    fn commit_text(
        &mut self,
        change: verity_door::story::Plan<'doc>,
        (a, b): (P, P),
    ) -> Result<(), String> {
        self.require_caret()?;
        let layout = ok(self.story.trial_place(&change, &self.plan, &self.font))?;
        if layout.remainder().is_some() {
            return Err("Overset: not enough room in the frames".into());
        }
        let resolve = |pos, old| remap_caret(&ok(layout.carets(pos))?, old);
        let focus = resolve(b, self.selection.1)?;
        let anchor = if a == b {
            focus
        } else {
            resolve(a, self.selection.0)?
        };
        if ok(self.story.accept(change))? {
            self.record(Step::Text(self.selection));
        }
        self.restore_selection((anchor, focus));
        Ok(())
    }
}
