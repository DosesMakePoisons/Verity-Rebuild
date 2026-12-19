//! Selection bounds, mixed state and formatting commands.
use super::*;
use std::ops::Range;
/// Ink is stored per UTF-8 byte. Preserve the same run boundaries in the
/// inspector, title fitting and file snapshots.
pub(super) fn ink_runs(
    ink: &[Ink],
    range: Range<usize>,
) -> impl Iterator<Item = (Range<usize>, Ink)> + '_ {
    let mut start = range.start;
    ink[range].chunk_by(|a, b| a == b).map(move |run| {
        let from = start;
        start += run.len();
        (from..start, run[0])
    })
}
impl Editor<'_> {
    pub(super) fn range(&self) -> (P, P) {
        let (a, b) = (self.selection.0.source, self.selection.1.source);
        (a.min(b), a.max(b))
    }
    // Selection is half-open. Ending at byte zero of the next paragraph
    // must not apply a style or indent to that paragraph.
    fn selected_paragraphs(&self) -> std::ops::Range<usize> {
        let (a, b) = self.range();
        a.0..b.0 + usize::from(a.0 == b.0 || b.1 != 0)
    }
    pub fn paragraph_count(&self) -> usize {
        self.selected_paragraphs().len()
    }
    fn selected_bytes(&self, i: usize, len: usize) -> std::ops::Range<usize> {
        let (a, b) = self.range();
        let start = if i == a.0 { a.1 } else { 0 };
        let end = if i == b.0 { b.1 } else { len };
        start..end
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
        for row in ui
            .layout()
            .rows()
            .iter()
            .filter(|r| (start..start + count).contains(&r.start.0))
        {
            result[row.start.0 - start].push(row.start.1);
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
        selection_mix(self)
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
        self.require_caret()?;
        let ui = self.current()?;
        let rows = ui.layout().rows();
        let a = ok(ui.layout().line(0))?.first;
        let b = ok(ui.layout().line(rows.len() - 1))?.last;
        self.selection = (a, b);
        self.pending = None;
        self.preferred = b.point.x;
        Ok(())
    }
    pub fn format(&mut self, change: Format) -> Result<(), String> {
        self.require_caret()?;
        use Format::*;
        let (base, _) = self.state()?;
        if let Size(n) = change
            && self.is_magazine()
            && !(8..=255).contains(&n)
        {
            return Err("Choose a type size between 8 and 255".into());
        }
        if let Size(n) = change
            && self.is_magazine()
            && self.is_title()?
            && (self.collapsed() || self.whole_title()?)
        {
            return self.title_size(Some(n)).map(|_| ());
        }
        let (a, b) = self.range();
        let char_change = matches!(
            change,
            Family(_) | Size(_) | Flag(_) | Color(_) | Track(_) | Clear
        );
        let mixed_flags = self.mixed()?.flags;
        let set = |s| set_ink(s, change, base, mixed_flags);
        if a == b && char_change {
            self.pending = Some(set(base));
            return Ok(());
        }
        let actions = format_actions(self, change, char_change, set)?;
        if actions.is_empty() {
            return Ok(());
        }
        self.apply(&actions, (self.selection.0.source, self.selection.1.source))
    }
}
fn selection_mix(ed: &Editor) -> Result<Mixed, String> {
    let mut diff = Mixed::default();
    let (a, b) = ed.range();
    if a == b {
        return Ok(diff);
    }
    let (first, base) = ed.state()?;
    let read = ok(ed.story.read(&ed.story.stamp()))?;
    let size = |ink: Ink, p: Overrides| {
        if ink.size == 0 {
            p.size.unwrap_or(Length::ZERO).count()
        } else {
            i64::from(ink.size)
        }
    };
    for i in ed.selected_paragraphs() {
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
        for &ink in &para.ink()[ed.selected_bytes(i, para.text().len())] {
            diff.font |= ink.family != first.family;
            diff.size |= size(ink, local) != size(first, base);
            diff.flags |= ink.flags ^ first.flags;
            diff.color |= ink.color != first.color;
            diff.track |= ink.tracking != first.tracking;
        }
    }
    Ok(diff)
}
fn set_ink(mut s: Ink, change: Format, base: Ink, mixed_flags: u8) -> Ink {
    use Format::*;
    match change {
        Family(n) => s.family = n,
        Size(n) => s.size = n.clamp(8, 255) as u8,
        Flag(mask) => s.flags = (s.flags & !mask) | ((!base.flags | mixed_flags) & mask),
        Color(n) => s.color = n,
        Track(n) => s.tracking = n.clamp(-10, 50) as i8,
        Clear => s = Ink::default(),
        _ => {}
    }
    s
}
fn format_actions(
    ed: &Editor,
    change: Format,
    char_change: bool,
    set: impl Fn(Ink) -> Ink,
) -> Result<Vec<Action<'static>>, String> {
    use Format::*;
    let read = ok(ed.story.read(&ed.story.stamp()))?;
    let mut actions = vec![];
    for i in ed.selected_paragraphs() {
        let p = ok(read.paragraph(i))?;
        let f = p.local();
        if char_change {
            character_actions(
                &mut actions,
                (i, f),
                (change, &set),
                (p.ink(), ed.selected_bytes(i, p.text().len())),
            )?;
            continue;
        }
        let Some(local) = paragraph_style(f, change, ed.is_magazine())? else {
            continue;
        };
        if matches!(change, Leading(_)) {
            actions.extend(
                p.text()
                    .char_indices()
                    .filter(|(byte, _)| p.advance_at(*byte).is_some())
                    .map(|(byte, _)| Action::LineAdvance(P(i, byte), 0)),
            );
        }
        actions.push(Action::Format(i, local));
    }
    Ok(actions)
}
fn character_actions(
    actions: &mut Vec<Action<'static>>,
    (i, mut f): (usize, Overrides),
    (change, set): (Format, &impl Fn(Ink) -> Ink),
    (inks, range): (&[Ink], std::ops::Range<usize>),
) -> Result<(), String> {
    use Format::*;
    if let Size(n) = change
        && n > f.leading.unwrap_or(Length::ZERO).count()
    {
        f.leading = Some(len(n.clamp(8, 255) + 3)?);
        actions.push(Action::Format(i, f));
    }
    for (span, ink) in ink_runs(inks, range) {
        actions.push(Action::Ink(i, span.start, span.end, set(ink)));
    }
    Ok(())
}
fn paragraph_style(
    mut f: Overrides,
    change: Format,
    magazine: bool,
) -> Result<Option<Overrides>, String> {
    use Format::*;
    match change {
        Align(v) => f.alignment = Some(v),
        Leading(v) => {
            f.leading = Some(len(v.clamp(8, 96))?);
        }
        IndentStep(reverse) => {
            let old = f.first.unwrap_or(Length::ZERO).count();
            let step = if magazine { 48 } else { 18 };
            let next = if magazine && reverse && old == 120 {
                96
            } else if reverse {
                (old - step).max(0).min(old)
            } else {
                (old + step).min(120)
            };
            if next == old {
                return Ok(None);
            }
            f.first = Some(len(next)?);
        }
        First(v) => {
            let floor = -f.start.unwrap_or(Length::ZERO).count();
            f.first = Some(indent(v, floor, "Choose a left indent of 0 or more before changing the first indent")?);
        }
        Left(v) => {
            let floor = (-f.first.unwrap_or(Length::ZERO).count()).max(0);
            f.start = Some(indent(v, floor, "Choose a first indent of -120 or more before changing the left indent")?);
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
    Ok(Some(f))
}
/// Clamp an indent to `floor..=120`, or refuse with `refusal` when a stored
/// value puts the floor above 120, where `clamp` would panic.
fn indent(v: i64, floor: i64, refusal: &str) -> Result<Length, String> {
    if floor > 120 {
        return Err(refusal.into());
    }
    len(v.clamp(floor, 120))
}
