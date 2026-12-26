use super::*;
mod catalog;
mod focus;
use catalog::{ResultRow, catalog, file_commands};
use focus::Focus;
type Entry = (String, Do);
const LIMIT: usize = 9;
const CHANGED: &str = "Search target changed. Reopen search.";
fn result_rect(x: i64, row: usize) -> [i64; 4] {
    let y = 124 + 35 * row as i64;
    [x + 10, y, x + 450, y + 34]
}
pub(in crate::book) struct Palette {
    kind: Picker,
    query: String,
    index: usize,
    focus: Focus,
    entries: Vec<ResultRow>,
    items: Vec<usize>,
}
impl Palette {
    fn chosen(&self, v: View, at: Option<(i64, i64)>) -> Option<&ResultRow> {
        let (x, y) = at?;
        self.click(v, (x, y + i64::from(bar::MAGAZINE_HEIGHT)))
    }

    // A modal picker owns its input until dismissal. Resolve destinations once per opening.
    fn new(kind: Picker, b: &Book) -> R<Self> {
        let entries = match kind {
            Picker::Inserts | Picker::Slash => insert::commands(b),
            Picker::File => file_commands(),
            Picker::Commands(_) => catalog(b),
            Picker::Fields | Picker::References => field_entries(kind, b)?,
        };
        let query = match kind {
            Picker::Commands(q) => q.into(),
            _ => String::new(),
        };
        let mut p = Self {
            kind,
            focus: Focus::capture(b),
            entries: ResultRow::bind(b, entries),
            query,
            index: 0,
            items: Vec::new(),
        };
        p.filter();
        Ok(p)
    }
    fn expand_file(&mut self, b: &Book) {
        if matches!(self.kind, Picker::File) {
            self.kind = Picker::Commands("");
            self.entries = ResultRow::bind(b, catalog(b));
        }
    }
    fn slash(&self) -> bool {
        matches!(self.kind, Picker::Slash)
    }
    fn filter(&mut self) {
        let q = self.query.to_lowercase();
        let prefix = format!("/{q}");
        let visible = |(name, action): &Entry| match self.kind {
            _ if q.is_empty() => true,
            Picker::Slash => name.starts_with(&prefix),
            Picker::Fields if matches!(action, Do::Palette(Picker::References)) => false,
            _ => matches_words(name, &q),
        };
        self.items.clear();
        self.items.extend(
            self.entries
                .iter()
                .enumerate()
                .filter_map(|(i, entry)| visible(&entry.entry).then_some(i)),
        );
        self.index = 0;
    }
    fn entry(&self, index: usize) -> Option<&ResultRow> {
        self.entries.get(*self.items.get(index)?)
    }
    fn first(&self) -> usize {
        self.index.saturating_sub(LIMIT - 1)
    }
    fn click(&self, v: View, p: (i64, i64)) -> Option<&ResultRow> {
        let x = i64::from(v.size.0) / 2 - 230;
        let index =
            (0..LIMIT).find(|&row| verity_studio::panel::contains(result_rect(x, row), p))?;
        self.entry(self.first() + index)
    }
    fn draw(&self, e: &Editor, (v, out): (View, &mut [u32])) {
        let x = i64::from(v.size.0) / 2 - 230;
        v.rect(out, [x - 2, 62, x + 462, 482], NIGHT);
        v.rect(out, [x, 64, x + 460, 480], 0xf8fafb);
        v.rect(out, [x + 10, 74, x + 450, 116], 0xe1efef);
        let title = match self.kind {
            Picker::Inserts | Picker::Slash => format!("Insert    /{}|", self.query),
            _ if !self.query.is_empty() => format!("{}|", self.query),
            Picker::References => "Link to heading    /    Type to filter".into(),
            Picker::Fields => "Text frame fields    /    Type to filter".into(),
            Picker::File => "File    /    Publication actions".into(),
            Picker::Commands(_) => "Find a command or panel".into(),
        };
        studio::label(e, (v, out), (&title, (x + 22, 101)), (17, true));
        for (i, &j) in self.items.iter().enumerate().skip(self.first()).take(LIMIT) {
            let name = &self.entries[j].entry.0;
            let rect = result_rect(x, i - self.first());
            let y = rect[1];
            let bg = [0xffffff, MINT][usize::from(i == self.index)];
            v.rect(out, rect, bg);
            let short = name.chars().take(49).collect::<String>();
            studio::label(
                e,
                (v, out),
                (&short, (x + 23, y + 23)),
                (15, i == self.index),
            );
        }
        let hint = format!(
            "{} results    /    Up or Down    /    Enter to run    /    Esc",
            self.items.len()
        );
        studio::label(e, (v, out), (&hint, (x + 20, 465)), (14, false));
    }
}
impl Book<'_> {
    pub(in crate::book) fn draw_palette(&self, e: &Editor, v: (View, &mut [u32])) {
        if let Some(p) = &self.docks.palette {
            p.draw(e, v);
        }
    }
}
impl App<'_> {
    pub(super) fn open_palette(&mut self, kind: Picker) -> R<()> {
        let b = self.book.as_mut().ok_or("Open a publication")?;
        self.bar.menu = None;
        b.docks.palette = Some(Palette::new(kind, b)?);
        self.redraw();
        Ok(())
    }
    pub(crate) fn pending_key(&mut self, key: &K) -> R<()> {
        if self.mods == ModifiersState::CONTROL && matches!(key.as_ref(), K::Character("c" | "C")) {
            let book = self.book.as_mut().ok_or("Open a publication")?;
            book.copy_pending(crate::keyboard::copy_recovery_text)?;
            self.redraw();
            return Ok(());
        }
        if self.mods.is_empty() && *key == K::Named(N::F4) {
            return self.execute(Do::UndoPending);
        }
        if self.mods.is_empty() && *key == K::Named(N::F5) {
            return self.execute(Do::RetryEdit);
        }
        Err(self
            .book
            .as_ref()
            .map(Book::pending_error)
            .unwrap_or_default())
    }

    pub(crate) fn studio_key(&mut self, key: &K, text: Option<&str>) -> R<bool> {
        let Some(b) = &self.book else {
            return Ok(false);
        };
        if b.docks.palette.is_some() {
            self.palette_key(key, text)?;
            return Ok(true);
        }
        if let Some(action) = self.insert_key_action(key, text) {
            self.execute(action)?;
            return Ok(true);
        }
        if self.mods.alt_key() || self.mods.super_key() {
            return Ok(false);
        }
        let ctrl = self.mods.control_key();
        let action = match key.as_ref() {
            K::Character("s" | "S") if ctrl && self.mods.shift_key() => Do::SaveAs,
            K::Character("s" | "S") if ctrl => Do::Save,
            K::Character("o" | "O") if ctrl => Do::Open,
            K::Character("z" | "Z") if ctrl && !b.field_active() && self.bar.field.is_none() => {
                Do::Tool([Tool::Undo, Tool::Redo][usize::from(self.mods.shift_key())])
            }
            K::Character("y" | "Y") if ctrl && !b.field_active() && self.bar.field.is_none() => {
                Do::Tool(Tool::Redo)
            }
            K::Character("k" | "K") if ctrl && self.mods.shift_key() => Do::Cycle,
            K::Character("k" | "K") if ctrl => Do::Palette(Picker::Commands("")),
            K::Named(N::F3) => Do::Palette(Picker::Commands("")),
            K::Named(N::Tab) if b.transform.enabled && !b.field_active() => Do::Panels,
            K::Character("w" | "W") if !ctrl && b.transform.enabled && !b.field_active() => {
                Do::Preview
            }
            _ => return Ok(false),
        };
        if matches!(action, Do::Save | Do::SaveAs | Do::Open) {
            b.check_file_action(&self.editor)?;
        }
        self.finish_transform_field()?;
        if self.bar.field.is_some() {
            self.finish_field()?;
        }
        self.execute(action)?;
        Ok(true)
    }
    pub(crate) fn palette_open(&self) -> bool {
        self.book
            .as_ref()
            .is_some_and(|b| b.docks.palette.is_some())
    }
    pub(crate) fn search_text(&mut self, value: &str) -> R<bool> {
        if !self.palette_open() {
            return Ok(false);
        }
        self.palette_key(&K::Character(value.into()), Some(value))?;
        Ok(true)
    }
    fn palette_key(&mut self, key: &K, text: Option<&str>) -> R<()> {
        let b = self.book.as_mut().unwrap();
        let mut p = b.docks.palette.take().unwrap();
        p.focus.check(b)?;
        let end = p.items.len().saturating_sub(1);
        match key.as_ref() {
            K::Named(N::Space) if p.slash() => return self.literal_slash(&format!("{} ", p.query)),
            K::Named(N::Escape) if p.slash() => return self.literal_slash(&p.query),
            K::Named(N::Backspace) if p.slash() && p.query.is_empty() => return Ok(()),
            K::Named(N::Escape) => return Ok(()),
            K::Named(N::Enter) if let Some(row) = p.entry(p.index) => {
                let cmd = row.resolve(b)?;
                return self.execute(cmd);
            }
            K::Named(N::ArrowUp) => p.index = p.index.checked_sub(1).unwrap_or(end),
            K::Named(N::ArrowDown) => p.index = (p.index + 1) % p.items.len().max(1),
            K::Named(N::Backspace) => {
                p.query.pop();
                p.filter();
            }
            K::Character(_) | K::Named(N::Space) => {
                p.expand_file(b);
                p.query.extend(
                    text.unwrap_or_default()
                        .chars()
                        .filter(|c| !c.is_control())
                        .take(24usize.saturating_sub(p.query.chars().count())),
                );
                p.filter();
            }
            _ => {}
        }
        if p.slash() && (p.items.is_empty() || p.query.contains(char::is_whitespace)) {
            return self.literal_slash(&p.query);
        }
        b.docks.palette = Some(p);
        Ok(())
    }
    pub(crate) fn palette_event(&mut self, event: &Event) -> R<bool> {
        let Some(b) = &mut self.book else {
            return Ok(false);
        };
        if b.docks.palette.is_none() {
            return Ok(false);
        }
        match event {
            Event::CursorMoved { position, .. } => {
                self.pointer = Some((
                    position.x as i64,
                    position.y as i64 - i64::from(bar::MAGAZINE_HEIGHT),
                ))
            }
            Event::MouseInput {
                button: MouseButton::Left,
                state,
                ..
            } if state.is_pressed() => {
                let p = b.docks.palette.take().unwrap();
                p.focus.check(b)?;
                let cmd = p
                    .chosen(self.view, self.pointer)
                    .map(|row| row.resolve(b))
                    .transpose()?;
                let literal = (cmd.is_none() && p.slash()).then(|| p.query.clone());
                self.run_found(cmd, literal)?;
            }
            Event::KeyboardInput { event, .. } if event.state.is_pressed() => {
                self.palette_key(&event.logical_key, event.text.as_deref())?
            }
            Event::Focused(false) | Event::Resized(_) => {
                b.docks.palette = None;
                return Ok(false);
            }
            Event::ModifiersChanged(_) => return Ok(false),
            Event::MouseWheel { delta, .. } => self.palette_step(*delta)?,
            Event::MouseInput { .. } | Event::KeyboardInput { .. } => {}
            _ => return Ok(false),
        }
        self.redraw();
        Ok(true)
    }
    fn palette_step(&mut self, delta: MouseScrollDelta) -> R<()> {
        let up = match delta {
            MouseScrollDelta::LineDelta(_, y) => y > 0.,
            MouseScrollDelta::PixelDelta(p) => p.y > 0.,
        };
        self.palette_key(&K::Named(if up { N::ArrowUp } else { N::ArrowDown }), None)
    }
    fn run_found(&mut self, action: Option<Do>, literal: Option<String>) -> R<()> {
        if let Some(s) = literal {
            return self.literal_slash(&s);
        }
        if let Some(cmd) = action {
            self.execute(cmd)?;
        }
        Ok(())
    }
}

fn matches_words(name: &str, q: &str) -> bool {
    let name = name.to_lowercase();
    q.split_whitespace().all(|word| name.contains(word))
}

fn field_entries(kind: Picker, b: &Book) -> R<Vec<Entry>> {
    b.single_text().ok_or("Select one text frame")?;
    let mut items = b.field_commands();
    if matches!(kind, Picker::References) {
        items.retain(is_reference);
        if items.is_empty() {
            return Err("Mark a different frame as a heading first".into());
        }
    } else {
        items.insert(
            7.min(items.len()),
            (
                "Cross-reference   /   Choose heading…".into(),
                Do::Palette(Picker::References),
            ),
        );
    }
    Ok(items)
}
fn is_reference((_, a): &Entry) -> bool {
    matches!(
        a,
        Do::Assign(
            fields::Action::Equation(_)
                | fields::Action::Reference(_, false)
                | fields::Action::Paragraph(_, false)
        ) | Do::Inline(_)
    )
}

impl App<'_> {
    fn literal_slash(&mut self, s: &str) -> R<()> {
        let slot = self.editor.slot_index();
        self.editor.edit(Command::Text(&format!("/{s}")))?;
        self.sync_page(slot)
    }
    pub(in crate::book) fn insert_key_action(&self, key: &K, text: Option<&str>) -> Option<Do> {
        let b = self.book.as_ref()?;
        if b.field_active() || self.bar.field.is_some() {
            return None;
        }
        if !self.mods.control_key()
            && !self.mods.super_key()
            && !self.mods.alt_key()
            && text == Some("/")
            && self.slash_start(b)
        {
            return Some(Do::Palette(Picker::Slash));
        }
        insert::shortcut(b, key, self.mods)
    }
    fn slash_start(&self, b: &Book) -> bool {
        if b.transform.enabled
            || b.selected().is_some()
            || !self.editor.collapsed()
            || b.content_copy()
            || self.editor.tools.mode != Mode::Text
        {
            return false;
        }
        let (i, j) = self.editor.cursor_source();
        b.doc.stories[b.active]
            .paragraphs
            .get(i)
            .and_then(|p| p.text.get(..j))
            .is_some_and(|s| s.is_empty() || s.ends_with(char::is_whitespace))
    }
}
