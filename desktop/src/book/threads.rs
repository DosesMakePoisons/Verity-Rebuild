//! Durable paragraph targets and occurrence-specific inline links.
use super::*;
use workspace::Do;
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Dest(pub usize, pub Option<usize>);
#[derive(Serialize, Deserialize)]
pub(super) struct Inline {
    #[serde(default = "one_digit")]
    digits: usize,
    source: String,
    origin: u64,
    offset: usize,
    target: String,
    serial: Option<u64>,
}

impl<'a> Book<'a> {
    pub(super) fn refresh_positions(&mut self, e: &Editor) -> R<()> {
        let had_positions = !self.positions.is_empty();
        self.positions.clear();
        for (i, t) in self
            .doc
            .stories
            .iter()
            .enumerate()
            .filter(|(_, t)| self.doc.pages[t.frames[0].page].levels.contains_key(&t.id))
        {
            index_story(
                &mut self.positions,
                (i, t),
                &self.doc.pages[t.frames[0].page],
                |j| slot_of(self.editors[i].as_ref(), e, j),
            )?;
        }
        if had_positions || !self.positions.is_empty() || !self.inline.is_empty() {
            self.invalidate_fields();
        }
        Ok(())
    }
    pub(super) fn location(&self, d: Dest) -> (usize, i64, i64, usize) {
        let t = &self.doc.stories[d.0];
        let slot =
            d.1.and_then(|j| self.positions.get(&(d.0, t.paragraphs[j].serial)))
                .copied()
                .unwrap_or(0);
        let f = &t.frames[slot];
        (f.page, f.rect[1], f.rect[0], d.1.unwrap_or(0))
    }
    pub(super) fn name_of(&self, d: Dest) -> String {
        let t = &self.doc.stories[d.0];
        d.1.map_or_else(
            || navigation::headline(t),
            |i| t.paragraphs[i].text.trim().to_owned(),
        )
    }
    pub(super) fn entries(&self, depth: u8) -> Vec<(Dest, u8)> {
        let mut list: Vec<_> = self
            .headings(depth)
            .into_iter()
            .map(|i| (Dest(i, None), self.level(&self.doc.stories[i]).unwrap()))
            .collect();
        list.extend(self.positions.keys().filter_map(|&(i, serial)| {
            let t = &self.doc.stories[i];
            let n = self.doc.pages[t.frames[0].page].levels[&t.id][&serial];
            let j = t.paragraphs.iter().position(|p| p.serial == serial)?;
            (n <= depth).then_some((Dest(i, Some(j)), n))
        }));
        list.retain(|(d, _)| self.order.contains(&self.location(*d).0));
        list.sort_by_key(|(d, _)| self.reading(*d));
        list
    }
    pub(super) fn text_commands(&self, i: usize) -> Vec<(String, Do)> {
        let mut rows = vec![];
        if i != self.active || self.transform.enabled {
            return rows;
        }
        if self.doc.stories[i].frames.len() > 1
            || self.doc.pages[self.page]
                .levels
                .contains_key(&self.doc.stories[i].id)
        {
            rows.extend((1..=3).map(|n| (format!("Paragraph heading {n}"), Do::Mark(n))));
            rows.push(("Body paragraph".into(), Do::Mark(0)));
        }
        for (d, _) in self.entries(3) {
            rows.push((
                format!(
                    "Inline cross-reference   /   {:02}  {}",
                    self.reading(d).0 + 1,
                    self.name_of(d)
                ),
                Do::Inline(d),
            ));
        }
        rows
    }
    pub(super) fn has_inline(&self, i: usize) -> bool {
        self.inline
            .iter()
            .any(|l| l.source == self.doc.stories[i].id)
    }
    fn resolve_link(&self, l: &Inline) -> Option<Dest> {
        self.find_dest(&l.target, l.serial)
    }
    pub(super) fn find_dest(&self, key: &str, serial: Option<u64>) -> Option<Dest> {
        let i = self.destination(key)?;
        self.entries(3)
            .into_iter()
            .map(|(d, _)| d)
            .find(|d| d.0 == i && d.1.map(|j| self.doc.stories[i].paragraphs[j].serial) == serial)
    }
    pub(super) fn inline_at(&self, t: &Text, (j, byte): (usize, usize)) -> Option<Dest> {
        let p = t.paragraphs.get(j)?;
        let link = self
            .inline
            .iter()
            .filter(|l| l.source == t.id)
            .find(|l| locate(l, p).is_some_and(|a| (a..a + 9 + l.digits).contains(&byte)))?;
        self.resolve_link(link)
    }
    pub(super) fn live_inline(&self, i: usize, source: &Editor) -> R<Option<Editor<'a>>> {
        let Some(mut ed) = self.project_inline(&self.doc.stories[i], true)? else {
            return Ok(None);
        };
        let changes = self.replacements(&self.doc.stories[i], true)?;
        ed.mirror_caret(source, |j, at| translate(&changes, j, at, false))?;
        Ok(Some(ed))
    }
    pub(super) fn inline_field(&self, t: &Text) -> R<Option<Editor<'a>>> {
        self.project_inline(t, false)
    }
    pub(super) fn source_byte(&self, t: &Text, (j, at): (usize, usize)) -> Option<(usize, usize)> {
        Some((j, translate(&self.replacements(t, true).ok()?, j, at, true)))
    }
    fn replacements(&self, t: &Text, editing: bool) -> R<Vec<Replacement>> {
        let mut changes = vec![];
        for (l, (j, start)) in self
            .inline
            .iter()
            .filter(|l| l.source == t.id)
            .filter_map(|l| Some((l, find_link(t, l)?)))
        {
            let new = self
                .resolve_link(l)
                .map(|d| (self.reading(d).0 + 1).to_string())
                .or_else(|| editing.then(|| "?".repeat(l.digits)))
                .ok_or("Missing inline heading")?;
            changes.push(Replacement {
                j,
                start: start + 9,
                old: l.digits,
                new,
            });
        }
        changes.sort_by_key(|c| (c.j, c.start));
        Ok(changes)
    }
    pub(super) fn editing_link(&self, t: &Text) -> Option<Editor<'a>> {
        self.project_inline(t, true).ok().flatten()
    }
    fn project_inline(&self, t: &Text, only_changed: bool) -> R<Option<Editor<'a>>> {
        let mut copy = None;
        for change in self.replacements(t, only_changed)?.iter().rev() {
            let row = &mut copy.get_or_insert_with(|| t.clone()).paragraphs[change.j];
            apply(change, row);
        }
        if only_changed
            && copy.as_ref().is_some_and(|doc: &Text| {
                doc.paragraphs
                    .iter()
                    .zip(&t.paragraphs)
                    .all(|(a, b)| a.text == b.text)
            })
        {
            return Ok(None);
        }
        copy.map(|mut text| {
            clear_origins(&mut text);
            self.live.editor(self.cap, &text)
        })
        .transpose()
    }
}
impl App<'_> {
    pub(super) fn jump_dest(&mut self, d: Dest) -> R<()> {
        let b = self.book.as_mut().unwrap();
        let page = b.location(d).0;
        if !b.order.contains(&page) {
            return Err("Target page was deleted".into());
        }
        b.focus(&mut self.editor, page, d.0)?;
        if let Some(j) = d.1 {
            self.editor.jump_start(j)?;
        }
        self.view = b.fitted(self.view.size);
        self.feedback.click = None;
        self.feedback.scroll = [0.; 3];
        self.refresh("Outline");
        Ok(())
    }
    pub(super) fn mark_paragraph(&mut self, n: u8) -> R<()> {
        self.editor.require_caret()?;
        let b = self.book.as_mut().unwrap();
        let t = &b.doc.stories[b.active];
        b.check_local_text()?;
        let serial = t.paragraphs[self.editor.cursor_source().0].serial;
        let levels = b.doc.pages[t.frames[0].page]
            .levels
            .entry(t.id.clone())
            .or_default();
        if n == 0 {
            levels.remove(&serial);
        } else {
            levels.insert(serial, n);
        }
        b.refresh_positions(&self.editor)?;
        b.invalidate_fields();
        b.publish(&self.editor)?;
        self.enter_select();
        Ok(())
    }
    pub(super) fn insert_link(&mut self, d: Dest) -> R<()> {
        if !self.editor.collapsed() {
            return Err("Place a caret to insert a reference".into());
        }
        let b = self.book.as_mut().unwrap();
        b.check_local_text()?;
        let target = &b.doc.stories[d.0];
        let serial = d.1.map(|i| target.paragraphs[i].serial);
        let target = target.id.clone();
        let slot = self.editor.slot_index();
        let label = format!("See page {}", b.reading(d).0 + 1);
        self.editor.edit(Command::Text(&label))?;
        self.sync_page(slot)?;
        let b = self.book.as_mut().unwrap();
        let t = &b.doc.stories[b.active];
        let (j, end) = self.editor.cursor_source();
        let span = t.paragraphs[j]
            .origins
            .iter()
            .find(|s| s.end >= end)
            .ok_or("Missing reference origin")?;
        let start = t.paragraphs[j]
            .origins
            .iter()
            .take_while(|s| s.end < end)
            .last()
            .map_or(0, |s| s.end);
        let offset = span.offset
            + (end - start)
                .checked_sub(label.len())
                .ok_or("Reference changed during insertion")?;
        b.inline.push(Inline {
            digits: label.len() - 9,
            source: t.id.clone(),
            origin: span.origin,
            offset,
            target,
            serial,
        });
        b.history_dirty = true;
        b.dirty = true;
        Ok(())
    }
}

use fields::Role;
impl Book<'_> {
    fn chain(&self, t: &Text) -> R<(Vec<usize>, u8)> {
        let key = match self.role(t) {
            Some(Role::Continue(k)) => k,
            _ => &t.id,
        };
        let start = self.destination(key).ok_or("Missing contents frame")?;
        let Some(Role::Contents(depth)) = self.role(&self.doc.stories[start]) else {
            return Err("Restore the first contents frame".into());
        };
        let plan = self.sequence();
        let mut chain = vec![start];
        chain.extend(self.doc.stories.iter().enumerate().filter_map(|(i, s)| {
            (plan.enabled(self, s.frames[0].page)
                && matches!(self.role(s),Some(Role::Continue(k)) if k==key))
            .then_some(i)
        }));
        chain[1..].sort_by_key(|i| {
            let loc = self.location(Dest(*i, None));
            let auto = self.doc.pages[loc.0].auto.is_some();
            (
                auto,
                self.doc.pages[loc.0]
                    .auto
                    .as_ref()
                    .map_or_else(|| self.reading(Dest(*i, None)), |_| loc),
            )
        });
        Ok((chain, *depth))
    }
    pub(super) fn capacity(&self, t: &Text, lines: &[String]) -> R<usize> {
        let mut lo = 0;
        let mut hi = lines.len();
        while lo < hi {
            let mid = (lo + hi).div_ceil(2);
            let mut test = t.clone();
            test.paragraphs = lines[..mid]
                .iter()
                .map(|s| navigation::generated_line(t, s.clone(), true))
                .collect();
            match Editor::restore(self.cap, &test) {
                Ok(_) => lo = mid,
                Err(e) if e.contains("Overflow") => hi = mid - 1,
                Err(e) => return Err(e),
            }
        }
        Ok(lo)
    }
    pub(super) fn flow(&self, t: &Text) -> R<Flow> {
        let (chain, depth) = self.chain(t)?;
        let mut lines = vec![];
        let mut dests = vec![];
        for (d, n) in self.entries(depth) {
            let title = nonempty(self.name_of(d))?;
            let indent = "   ".repeat(usize::from(n - 1));
            lines.push(format!("{indent}{:02}    {title}", self.reading(d).0 + 1));
            dests.push(d);
        }

        let mut start = 0;
        let mut ranges = BTreeMap::new();
        let tail = self.doc.stories[*chain.last().ok_or("Missing contents frame")?].frames[0].page;
        for i in chain {
            let frame = &self.doc.stories[i];
            let end = start + self.capacity(frame, &lines[start..])?;
            ranges.insert(i, start..end);
            start = end;
        }
        Ok(Flow {
            tail,
            lines,
            dests,
            ranges,
            start,
        })
    }
    pub(super) fn partition(&self, t: &Text) -> R<(Vec<String>, Vec<Dest>)> {
        if let Some(Role::Continue(k)) = self.role(t)
            && !self.destination(k).is_some_and(|i| {
                self.order.contains(&self.doc.stories[i].frames[0].page)
                    && matches!(self.role(&self.doc.stories[i]), Some(Role::Contents(_)))
            })
        {
            return Ok((vec![" ".into()], vec![]));
        }
        let Flow {
            lines,
            dests,
            ranges,
            ..
        } = self.flow(t)?;
        let result = ranges
            .get(&self.destination(&t.id).ok_or("Missing contents")?)
            .cloned();
        let range = result.ok_or("Unknown contents frame")?;
        let mut result = (lines[range.clone()].to_vec(), dests[range].to_vec());
        if result.0.is_empty() {
            result.0.push(" ".into());
        }
        Ok(result)
    }
}

fn locate(link: &Inline, p: &ParagraphData) -> Option<usize> {
    if !(1..=20).contains(&link.digits) {
        return None;
    }
    let mut start = 0;
    for span in &p.origins {
        let delta = link.offset.checked_sub(span.offset);
        if span.origin == link.origin && delta.is_some_and(|d| d < span.end - start) {
            let at = start + delta?;
            let end = at + 9 + link.digits;
            let text = p.text.get(at..end)?;
            return (text.starts_with("See page ")
                && text.as_bytes()[9..].iter().all(u8::is_ascii_digit)
                && end <= span.end)
                .then_some(at);
        }
        start = span.end;
    }
    None
}
fn index_story(
    positions: &mut BTreeMap<(usize, u64), usize>,
    (i, t): (usize, &Text),
    page: &Page,
    slot: impl Fn(usize) -> Option<usize>,
) -> R<()> {
    let Some(levels) = page.levels.get(&t.id) else {
        return Ok(());
    };
    for (j, p) in t
        .paragraphs
        .iter()
        .enumerate()
        .filter(|(_, p)| levels.contains_key(&p.serial))
    {
        positions.insert((i, p.serial), slot(j).ok_or("Heading not placed")?);
    }
    Ok(())
}

fn clear_origins(t: &mut Text) {
    for p in &mut t.paragraphs {
        p.serial = 0;
        p.origins.clear();
    }
}
fn find_link(t: &Text, l: &Inline) -> Option<(usize, usize)> {
    t.paragraphs
        .iter()
        .enumerate()
        .find_map(|(j, p)| Some((j, locate(l, p)?)))
}

fn nonempty(s: String) -> R<String> {
    if s.is_empty() {
        return Err("Empty heading in contents".into());
    }
    Ok(s)
}

fn slot_of(item: Option<&Editor>, e: &Editor, j: usize) -> Option<usize> {
    match item {
        Some(ed) => ed.mark_slot(j),
        None => e.mark_slot(j),
    }
}

pub(super) struct Flow {
    pub tail: usize,
    pub lines: Vec<String>,
    pub dests: Vec<Dest>,
    pub ranges: BTreeMap<usize, std::ops::Range<usize>>,
    pub start: usize,
}

fn one_digit() -> usize {
    1
}
struct Replacement {
    j: usize,
    start: usize,
    old: usize,
    new: String,
}
fn apply(c: &Replacement, row: &mut ParagraphData) {
    let end = c.start + c.old;
    row.text.replace_range(c.start..end, &c.new);
    let shift = |pos: &mut usize| {
        if *pos >= end {
            *pos = *pos - c.old + c.new.len();
        }
    };
    for r in &mut row.runs {
        shift(&mut r.0)
    }
    row.runs.dedup_by_key(|r| r.0);
    for list in [&mut row.advance, &mut row.heights] {
        list.retain(|(pos, _)| *pos < c.start + c.new.len() || *pos >= end);
        for (pos, _) in list {
            shift(pos)
        }
    }
}
fn translate(changes: &[Replacement], j: usize, at: usize, inverse: bool) -> usize {
    let mut delta = 0isize;
    for c in changes.iter().filter(|c| c.j == j) {
        let (start, from, to) = if inverse {
            (c.start.saturating_add_signed(-delta), c.new.len(), c.old)
        } else {
            (c.start, c.old, c.new.len())
        };
        if at < start + from {
            break;
        }
        delta += to as isize - from as isize;
    }
    at.saturating_add_signed(delta)
}

impl Inline {
    pub(super) fn duplicate(&self, ids: &BTreeMap<String, String>) -> Option<Self> {
        Some(Self {
            digits: self.digits,
            source: ids.get(&self.source)?.clone(),
            origin: self.origin,
            offset: self.offset,
            target: ids.get(&self.target).unwrap_or(&self.target).clone(),
            serial: self.serial,
        })
    }
}
