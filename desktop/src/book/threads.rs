//! Durable paragraph targets and occurrence-specific inline links.
use super::*;
use workspace::Do;
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Dest(pub usize, pub Option<usize>);
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq)]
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
        self.work.paging.destinations.take();
        self.work.paging.positions = self.heading_positions(e)?;
        Ok(())
    }

    pub(super) fn heading_positions(&self, e: &Editor) -> R<BTreeMap<(usize, u64), usize>> {
        let mut positions = BTreeMap::new();
        for (i, t) in self.work.doc.stories.iter().enumerate() {
            index_story(
                &mut positions,
                (i, t),
                &self.work.doc.pages[t.frames[0].page],
                |j| slot_of(self.editors[i].as_ref(), e, j),
            )?;
        }
        Ok(positions)
    }
    pub(super) fn text_commands(&self, i: usize) -> Vec<(String, Do)> {
        let mut rows = vec![];
        if i != self.active || self.transform.enabled {
            return rows;
        }
        if self.work.doc.stories[i].frames.len() > 1
            || self.work.doc.pages[self.page]
                .levels
                .contains_key(&self.work.doc.stories[i].id)
        {
            rows.extend((1..=3).map(|n| (format!("Paragraph heading {n}"), Do::Mark(n))));
            rows.push(("Body paragraph".into(), Do::Mark(0)));
        }
        for (d, _) in self.work.entries(3) {
            rows.push((
                format!(
                    "Inline cross-reference   /   {}  {}",
                    self.link_label(d),
                    self.work.name_of(d)
                ),
                Do::Inline(d),
            ));
        }
        rows
    }
    pub(super) fn live_inline(&self, i: usize, source: &Editor) -> R<Option<Editor<'a>>> {
        let Some(mut ed) = self.project_inline(&self.work.doc.stories[i], true)? else {
            return Ok(None);
        };
        let changes = self.replacements(&self.work.doc.stories[i], true)?;
        ed.mirror_caret(source, |j, at| translate(&changes, j, at, false))?;
        Ok(Some(ed))
    }
    pub(super) fn inline_field(&self, t: &Text) -> R<Option<Editor<'a>>> {
        self.project_inline(t, false)
    }
    pub(super) fn inline_labels(&self, t: &Text) -> R<Vec<String>> {
        Ok(self
            .replacements(t, true)?
            .into_iter()
            .map(|r| r.new)
            .collect())
    }
    fn replacements(&self, t: &Text, editing: bool) -> R<Vec<Replacement>> {
        self.work
            .replacements_with(t, editing, |d| Ok(self.route(d)?.side.label.clone()))
    }
    pub(super) fn editing_link(&self, t: &Text) -> Option<Editor<'a>> {
        self.project_inline(t, true).ok().flatten()
    }
    fn project_inline(&self, t: &Text, only_changed: bool) -> R<Option<Editor<'a>>> {
        let copy = substituted(t, self.replacements(t, only_changed)?);
        if only_changed
            && copy.as_ref().is_some_and(|doc| {
                doc.paragraphs
                    .iter()
                    .zip(&t.paragraphs)
                    .all(|(a, b)| a.text == b.text)
            })
        {
            return Ok(None);
        }
        copy.map(|text| self.work.live.editor(self.cap, &text))
            .transpose()
    }
}

impl Publication {
    pub(super) fn name_of(&self, d: Dest) -> String {
        let t = &self.doc.stories[d.0];
        d.1.map_or_else(
            || navigation::headline(t),
            |i| t.paragraphs[i].text.trim().to_owned(),
        )
    }
    pub(super) fn has_inline(&self, i: usize) -> bool {
        self.inline
            .iter()
            .any(|l| l.source == self.doc.stories[i].id)
    }
    fn replacements_with(
        &self,
        t: &Text,
        editing: bool,
        mut label: impl FnMut(Dest) -> R<String>,
    ) -> R<Vec<Replacement>> {
        let mut changes = vec![];
        for (l, (j, start)) in self
            .inline
            .iter()
            .filter(|l| l.source == t.id)
            .filter_map(|l| Some((l, find_link(t, l)?)))
        {
            let new = match self.resolve_link(l) {
                Some(d) => label(d)?,
                None if editing => "?".repeat(l.digits),
                None => return Err("Missing inline heading".into()),
            };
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

    pub(super) fn inline_copy(
        &self,
        t: &Text,
        editing: bool,
        label: impl FnMut(Dest) -> R<String>,
    ) -> R<Option<Text>> {
        let changes = self.replacements_with(t, editing, label)?;
        Ok(substituted(t, changes))
    }
}

fn substituted(t: &Text, changes: Vec<Replacement>) -> Option<Text> {
    let mut copy = None;
    for change in changes.iter().rev() {
        let row = &mut copy.get_or_insert_with(|| t.clone()).paragraphs[change.j];
        apply(change, row);
    }
    if let Some(text) = &mut copy {
        clear_origins(text);
    }
    copy
}
impl App<'_> {
    pub(super) fn jump_dest(&mut self, d: Dest) -> R<()> {
        let b = self.book.as_mut().unwrap();
        let target = b
            .work
            .doc
            .stories
            .get(d.0)
            .ok_or("Missing destination story")?;
        let id = target.id.clone();
        let serial = d.1.and_then(|j| target.paragraphs.get(j).map(|p| p.serial));
        b.settle_before_change(&self.editor)?;
        let page = b.destination_slot(d)?;
        let target = &b.work.doc.stories[d.0];
        let editor = b.editors[d.0].as_ref().unwrap_or(&self.editor);
        if target.id != id
            || d.1.is_some_and(|j| {
                target.paragraphs.get(j).map(|p| p.serial) != serial
                    || editor.mark_slot(j).is_none()
            })
        {
            return Err("Heading changed or is no longer placed".into());
        }
        b.focus(&mut self.editor, page, d.0)?;
        if let Some(j) = d.1 {
            self.editor.jump_start(j)?;
        }
        self.view = b.fitted(&self.docks, self.view.size);
        self.feedback.click = None;
        self.feedback.scroll = [0.; 3];
        self.refresh("Outline");
        Ok(())
    }
    pub(super) fn mark_paragraph(&mut self, n: u8) -> R<()> {
        self.editor.require_caret()?;
        let b = self.book.as_mut().unwrap();
        let t = &b.work.doc.stories[b.active];
        b.check_local_text()?;
        let serial = t.paragraphs[self.editor.cursor_source().0].serial;
        let levels = b.work.doc.pages[t.frames[0].page]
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
        let folio = b.route(d)?.side.folio;
        let target = &b.work.doc.stories[d.0];
        let serial = d.1.map(|i| target.paragraphs[i].serial);
        let target = target.id.clone();
        let slot = self.editor.slot_index();
        // Keep the existing decimal source marker even for Roman displays.
        let label = format!("See page {folio}");
        self.editor.edit(Command::Text(&label))?;
        self.sync_page(slot)?;
        let b = self.book.as_mut().unwrap();
        let t = &b.work.doc.stories[b.active];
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
        b.work.inline.push(Inline {
            digits: label.len() - 9,
            source: t.id.clone(),
            origin: span.origin,
            offset,
            target,
            serial,
        });
        b.changes.history_dirty = true;
        b.work.paging.destinations.take();
        b.changes.dirty = true;
        Ok(())
    }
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
        let frame = slot(j)
            .filter(|&n| n < t.frames.len())
            .ok_or("Heading not placed")?;
        positions.insert((i, p.serial), frame);
    }
    Ok(())
}

fn clear_origins(t: &mut Text) {
    for p in &mut t.paragraphs {
        p.serial = 0;
        p.origins.clear();
    }
}

fn slot_of(item: Option<&Editor>, e: &Editor, j: usize) -> Option<usize> {
    match item {
        Some(ed) => ed.mark_slot(j),
        None => e.mark_slot(j),
    }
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
        } else {
            // A style ending inside a removed digit must stop before the suffix.
            *pos = (*pos).min(c.start + c.new.len());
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
mod offsets;
use offsets::translate;
mod targets;
use targets::find_link;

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

mod contents;
pub(super) use contents::Flow;
