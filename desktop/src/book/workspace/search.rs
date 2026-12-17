use super::*;
type Entry = (String, Do);
const LIMIT: usize = 9;
pub(in crate::book) struct Palette {
    kind: Picker,
    query: String,
    index: usize,
    entries: Vec<Entry>,
    items: Vec<usize>,
}
fn file_commands() -> Vec<Entry> {
    [
        ("Open publication    Ctrl+O", Do::Open),
        ("Save    Ctrl+S", Do::Save),
        ("Save as    Ctrl+Shift+S", Do::SaveAs),
        ("Add text frame", Do::AddText),
        ("Place image", Do::Asset(assets::Action::Place)),
        ("Page colour", Do::PageColor),
        ("Fit page", Do::Tool(Tool::Zoom(0))),
        ("Export PNG", Do::Export),
    ]
    .map(|(s, a)| (s.into(), a))
    .into()
}
fn catalog(b: &Book) -> Vec<Entry> {
    let mut rows = file_commands();
    rows.push((
        "Components and shared styles".into(),
        Do::Library(library::Action::Open),
    ));
    rows.extend(
        b.library_rows()
            .into_iter()
            .filter_map(|(s, c)| Some((format!("Library   /   {s}"), c?))),
    );
    rows.extend(insert::commands(b));
    rows.push(("Insert menu".into(), Do::Palette(Picker::Inserts)));
    rows.extend(pages::COMMANDS.map(|(label, cmd)| (format!("{label} page"), Do::Page(cmd))));
    if b.selected_picture().is_some() {
        use assets::{Action, Caption};
        rows.extend(
            [
                ("Image metadata", Action::Metadata),
                ("Automatic caption", Action::Caption(Caption::Title)),
                ("Remove automatic caption", Action::Caption(Caption::Off)),
            ]
            .map(|(s, c)| (s.into(), Do::Asset(c))),
        );
    }
    if let Some(i) = b.single_art() {
        rows.extend(
            b.object_actions(i)
                .filter(|&a| a != ObjectAction::EditInsert)
                .map(|a| (a.label().into(), Do::Object(a))),
        );
    }
    rows.extend([
        ("Undo    Ctrl+Z".into(), Do::Tool(Tool::Undo)),
        ("Redo    Ctrl+Y".into(), Do::Tool(Tool::Redo)),
        ("Facing pages / Spreads".into(), Do::Spreads),
        ("Show or hide panels".into(), Do::Panels),
        ("Preview publication".into(), Do::Preview),
        ("Zoom in".into(), Do::Tool(Tool::Zoom(1))),
        ("Zoom out".into(), Do::Tool(Tool::Zoom(-1))),
        ("Save workspace to Custom".into(), Do::SaveLayout),
        ("Reset workspace".into(), Do::Reset),
        (
            if b.docks.locked() {
                "Unlock docks"
            } else {
                "Lock docks"
            }
            .into(),
            Do::Lock,
        ),
        ("Type tool".into(), Do::Deselect),
        ("Rotate tool".into(), Do::Pick(transform::Pick::Rotate)),
        ("Toggle frames".into(), Do::Tool(Tool::Frames)),
        ("Move frame".into(), Do::Tool(Tool::Mode(Mode::Grab))),
        ("Resize frame".into(), Do::Tool(Tool::Mode(Mode::Extend))),
    ]);
    for (i, name) in docks::NAMES.iter().enumerate() {
        rows.push((format!("Workspace   /   {name}"), Do::Preset(i)));
    }
    for id in docks::ALL {
        rows.push((format!("Show panel   /   {}", id.name()), Do::Show(id)));
    }
    rows.push((
        "Fields   /   Configure text frame".into(),
        Do::Palette(Picker::Fields),
    ));
    rows.extend(b.outline());
    rows.extend(b.field_commands());
    for i in 0..b.total() {
        rows.push((
            format!("Page {}   /   {}", i + 1, b.page_name(b.order[i])),
            Do::Visit(b.order[i]),
        ));
    }
    let mut commands = docks::paint::arrange_rows();
    if b.selected().is_none() && !b.transform.enabled {
        commands.extend(docks::paint::type_rows());
        for (i, name) in ["Bold", "Italic", "Underline", "Strike", "Highlight"]
            .iter()
            .enumerate()
        {
            rows.push((name.to_string(), Do::Tool(Tool::Set(Format::Flag(1 << i)))));
        }
    }
    rows.extend(
        commands
            .into_iter()
            .filter_map(|(name, cmd)| Some((name, cmd?))),
    );
    rows
}
impl Palette {
    fn chosen(&self, v: View, at: Option<(i64, i64)>) -> Option<Do> {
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
            entries,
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
            self.entries = catalog(b);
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
                .filter_map(|(i, entry)| visible(entry).then_some(i)),
        );
        self.index = 0;
    }
    fn entry(&self, index: usize) -> Option<&Entry> {
        self.entries.get(*self.items.get(index)?)
    }
    fn first(&self) -> usize {
        self.index.saturating_sub(LIMIT - 1)
    }
    fn click(&self, v: View, (x, y): (i64, i64)) -> Option<Do> {
        let l = i64::from(v.size.0) / 2 - 230;
        let row = (y - 124).div_euclid(35);
        if !(l..l + 460).contains(&x) || !(0..LIMIT as i64).contains(&row) {
            return None;
        }
        self.entry(self.first() + row as usize).map(|r| r.1)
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
            let name = &self.entries[j].0;
            let y = 124 + 35 * (i - self.first()) as i64;
            let bg = [0xffffff, MINT][usize::from(i == self.index)];
            v.rect(out, [x + 10, y, x + 450, y + 34], bg);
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
    pub(crate) fn studio_key(&mut self, key: &K, text: Option<&str>) -> R<bool> {
        let Some(b) = &self.book else {
            return Ok(false);
        };
        if b.docks.palette.is_some() {
            self.palette_key(key, text)?;
            return Ok(true);
        }
        let ctrl = self.mods.control_key();
        if let Some(action) = self.insert_key_action(key, text) {
            self.execute(action)?;
            return Ok(true);
        }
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
        self.finish_transform_field()?;
        if self.bar.field.is_some() {
            self.finish_field()?;
        }
        self.execute(action)?;
        Ok(true)
    }
    fn palette_key(&mut self, key: &K, text: Option<&str>) -> R<()> {
        let b = self.book.as_mut().unwrap();
        let mut p = b.docks.palette.take().unwrap();
        let end = p.items.len().saturating_sub(1);
        match key.as_ref() {
            K::Named(N::Space) if p.slash() => return self.literal_slash(&format!("{} ", p.query)),
            K::Named(N::Escape) if p.slash() => return self.literal_slash(&p.query),
            K::Named(N::Backspace) if p.slash() && p.query.is_empty() => return Ok(()),
            K::Named(N::Escape) => return Ok(()),
            K::Named(N::Enter) if let Some((_, action)) = p.entry(p.index) => {
                return self.execute(*action);
            }
            K::Named(N::ArrowUp) => p.index = p.index.checked_sub(1).unwrap_or(end),
            K::Named(N::ArrowDown) => p.index = (p.index + 1) % p.items.len().max(1),
            K::Named(N::Backspace) => {
                p.query.pop();
                p.filter();
            }
            K::Character(_) => {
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
    pub(in crate::book) fn palette_event(&mut self, event: &Event) -> R<bool> {
        let Some(b) = &mut self.book else {
            return Ok(false);
        };
        let Some(p) = &b.docks.palette else {
            return Ok(false);
        };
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
                let cmd = p.chosen(self.view, self.pointer);
                let literal = (cmd.is_none() && p.slash()).then(|| p.query.clone());
                b.docks.palette = None;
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
        Do::Assign(fields::Action::Reference(_, false) | fields::Action::Paragraph(_, false))
            | Do::Inline(_)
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
