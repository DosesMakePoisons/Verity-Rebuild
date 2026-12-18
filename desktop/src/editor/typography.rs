use super::*;
impl Editor<'_> {
    pub fn justify_story(&mut self) -> Result<(), String> {
        let source = ok(self.story.read(&self.story.stamp()))?;
        let changes = source
            .paragraphs()
            .iter()
            .enumerate()
            .map(|(i, p)| {
                Action::Format(
                    i,
                    Overrides {
                        alignment: Some(Alignment::Justified),
                        composition: Composition::KnuthPlass,
                        ..p.local()
                    },
                )
            })
            .collect::<Vec<_>>();
        self.apply(&changes, (self.selection.0.source, self.selection.1.source))
    }
    pub fn is_title(&self) -> Result<bool, String> {
        let read = ok(self.story.read(&self.story.stamp()))?;
        let style = ok(read.paragraph(0))?.local();
        Ok(self.plan.frames().len() == 1
            && read.paragraphs().len() == 1
            && style.size.is_some_and(|v| v.count() >= 32)
            && self.current()?.layout().rows().len() == 1)
    }
    pub(super) fn whole_title(&self) -> Result<bool, String> {
        let read = ok(self.story.read(&self.story.stamp()))?;
        Ok(self.range() == (P(0, 0), P(0, ok(read.paragraph(0))?.text().len())))
    }
    // A deliberate, undoable one-line fit. Normal frame gestures still reflow text.
    pub fn title_size(&mut self, requested: Option<i64>) -> Result<i64, String> {
        let source = ok(self.story.read(&self.story.stamp()))?;
        if self.plan.frames().len() != 1 || source.paragraphs().len() != 1 {
            return Err("Fit title needs one unlinked paragraph".into());
        }
        let p = ok(source.paragraph(0))?;
        if p.text().trim().is_empty() || p.text().contains('\t') {
            return Err("Choose a headline without tabs".into());
        }
        let frame = &self.plan.frames()[0];
        let height = frame.size.height().count();
        let style = p.local();
        let width = frame.size.width().count()
            - [style.start, style.end, style.first]
                .into_iter()
                .flatten()
                .map(|n| n.count())
                .sum::<i64>();
        let (size, changes) = fit_title(self, p, (width, height), requested)?;
        self.apply(&changes, (self.selection.0.source, self.selection.1.source))?;
        self.pending = None;
        Ok(size)
    }
}
#[cfg(test)]
impl Editor<'_> {
    pub fn check_edges(&self, full: bool) -> Result<(), String> {
        let ui = self.current()?;
        let mut count = 0;
        for row in ui.layout().page_lines(self.page) {
            let line = ok(row)?;
            let x = line.first.point.x.count();
            let r = line.last.point.x.count();
            println!("{}..{} {:?}", x, r, line.text);
            check_edge(line.row.run.end, r, full, &mut count);
        }
        assert!(count >= 3);
        Ok(())
    }
}
fn fit_title(
    ed: &Editor,
    p: &verity_door::story::Paragraph,
    (width, height): (i64, i64),
    requested: Option<i64>,
) -> Result<(i64, Vec<Action<'static>>), String> {
    let style = p.local();
    let mut changes = vec![];
    for (span, mut ink) in ink_runs(p.ink(), 0..p.ink().len()) {
        if ink.size != 0 {
            ink.size = 0;
            changes.push(Action::Ink(0, span.start, span.end, ink));
        }
    }
    let mut best = None;
    let mut low = requested.unwrap_or(8);
    let mut high = requested.unwrap_or(255);
    while low <= high {
        let n = (low + high) / 2;
        let (advance, top, bottom) = ed.font.title_metrics(p, n)?;
        if advance > width || bottom - top > height {
            high = n - 1;
            continue;
        }
        let baseline = ((height - top - bottom) / 2).clamp(1, height);
        let action = Action::Format(
            0,
            Overrides {
                size: Some(len(n)?),
                leading: Some(len(baseline)?),
                ..style
            },
        );
        let trial = ok(ed
            .story
            .preview(&ed.story.stamp(), changes.iter().copied().chain([action])))?;
        let layout = ok(ed.story.trial_place(&trial, &ed.plan, &ed.font))?;
        if layout.remainder().is_none() && layout.rows().len() == 1 {
            best = Some((n, action));
            low = n + 1;
        } else {
            high = n - 1;
        }
    }
    let (size, action) =
        best.ok_or("Enlarge the frame or use Fit title to choose a smaller size")?;
    changes.push(action);
    Ok((size, changes))
}
#[cfg(test)]
fn check_edge(end: verity_door::story::measure::End, r: i64, full: bool, count: &mut usize) {
    if end == verity_door::story::measure::End::Space {
        *count += 1;
        if full {
            assert_eq!(r, 594)
        }
    }
}
