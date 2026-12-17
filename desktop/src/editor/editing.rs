//! Publication indentation, text changes and selection rebasing.
use super::*;
impl<'doc> Editor<'doc> {
    pub fn visible_selection(&self) -> bool {
        self.selection.0.page == self.page || self.selection.1.page == self.page
    }
    pub(crate) fn require_caret(&self) -> Result<(), String> {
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
    // Tab formats the paragraph even at an interior caret. Ctrl+Tab inserts text.
    pub fn publication_tab(&mut self, reverse: bool) -> Result<(), String> {
        self.require_caret()?;
        if self.at_continuation()? {
            return Ok(());
        }
        self.format(Format::IndentStep(reverse))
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
    // A paragraph break belongs to the paragraph on its left. Removing it
    // adopts that paragraph's settings while retaining character-level ink.
    // Resolve both actions together so Undo restores the right-hand settings.
    fn remove_break(&mut self, backwards: bool) -> Result<bool, String> {
        let (a, b) = self.range();
        let read = ok(self.story.read(&self.story.stamp()))?;
        let paragraphs = read.paragraphs();
        let end = a.1 == paragraphs[a.0].text().len();
        let left = match (a == b, backwards) {
            (false, _) if end && b == P(a.0 + 1, 0) => a.0,
            (true, true) if a.1 == 0 && a.0 > 0 => a.0 - 1,
            (true, false) if end && a.0 + 1 < paragraphs.len() => a.0,
            _ => return Ok(false),
        };
        let prior = &paragraphs[left];
        let next = &paragraphs[left + 1];
        // Keep native role and attachment safeguards. Ordinary matching
        // paragraphs already join through the normal command path.
        if prior.role() != next.role() || prior.local() == next.local() {
            return Ok(false);
        }
        let at = P(left, prior.text().len());
        self.apply(
            &[
                Action::Format(left + 1, prior.local()),
                Action::Replace(at, P(left + 1, 0), ""),
            ],
            (at, at),
        )?;
        Ok(true)
    }
    pub fn edit(&mut self, command: Command<'_>) -> Result<(), String> {
        self.require_caret()?;
        let backwards = matches!(command, Command::Backspace);
        if backwards
            && self.collapsed()
            && self.selection.1.source.1 == 0
            && let Some(indent) = outdent(self.state()?.1)
        {
            return self.format(indent);
        }
        if (backwards || matches!(command, Command::Delete)) && self.remove_break(backwards)? {
            return Ok(());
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
fn outdent(f: Overrides) -> Option<Format> {
    let first = f.first.unwrap_or(Length::ZERO);
    if first < Length::ZERO {
        return Some(Format::First(0));
    }
    if first > Length::ZERO {
        return Some(Format::IndentStep(true));
    }
    (f.start.unwrap_or(Length::ZERO) != Length::ZERO).then_some(Format::Left(0))
}
