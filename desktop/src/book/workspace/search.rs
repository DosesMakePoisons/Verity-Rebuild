use super::*;
type Entry = (String, Do);
const LIMIT: usize = 9;
#[derive(Default)]
pub(in crate::book) struct Palette {
    inserts: bool,
    slash: bool,
    file: bool,
    fields: bool,
    references: bool,
    query: String,
    index: usize,
    items: Vec<Entry>,
}
fn catalog(b: &Book) -> Vec<Entry> {
    let mut rows = vec![];
    for (n, label) in [
        (0, "Open publication    Ctrl+O"),
        (1, "Save    Ctrl+S"),
        (2, "Save as    Ctrl+Shift+S"),
        (3, "Add text frame"),
        (4, "Place or replace image"),
        (5, "Page or object colour"),
        (6, "Fit selection"),
        (18, "Export PNG"),
    ] {
        rows.push((label.into(), Do::Command(n)));
    }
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
    rows.push(("Insert menu".into(), Do::Inserts));
    rows.extend(pages::COMMANDS.map(|(label, cmd)| (format!("{label} page"), Do::Page(cmd))));
    if b.selected_picture().is_some() {
        use assets::{Action, Caption};
        rows.extend(
            [
                ("Replace selected image", Action::Replace),
                ("Image metadata", Action::Metadata),
                ("Automatic caption", Action::Caption(Caption::Title)),
                ("Remove automatic caption", Action::Caption(Caption::Off)),
            ]
            .map(|(s, c)| (s.into(), Do::Asset(c))),
        );
    }
    if b.selected.is_some() {
        rows.push(("Remove object".into(), Do::Command(7)));
    }
    rows.extend([
        ("Undo    Ctrl+Z".into(), Do::Tool(Tool::Undo)),
        ("Redo    Ctrl+Y".into(), Do::Tool(Tool::Redo)),
        ("Facing pages / Spreads".into(), Do::Spreads),
        ("Show or hide panels".into(), Do::Panels),
        ("Preview publication".into(), Do::Preview),
        ("Fit page".into(), Do::Tool(Tool::Zoom(0))),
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
    rows.push(("Fields   /   Configure text frame".into(), Do::Fields));
    rows.extend(b.outline());
    rows.extend(b.field_commands());
    for i in 0..b.total() {
        rows.push((
            format!("Page {}   /   {}", i + 1, b.page_name(b.order[i])),
            Do::Visit(b.order[i]),
        ));
    }
    let mut commands = docks::paint::arrange_rows();
    if b.selected.is_none() && !b.transform.enabled {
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

    fn filter(&mut self, b: &Book) {
        let q = self.query.to_lowercase();
        self.file = false;
        self.items = (if self.inserts {
            insert::commands(b)
        } else if self.references {
            b.field_commands()
                .into_iter()
                .filter(is_reference)
                .collect()
        } else if self.fields && q.is_empty() {
            let mut items = b.field_commands();
            items.insert(
                7.min(items.len()),
                (
                    "Cross-reference   /   Choose heading…".into(),
                    Do::References,
                ),
            );
            items
        } else if self.fields {
            b.field_commands()
        } else {
            catalog(b)
        })
        .into_iter()
        .filter(|(name, _)| {
            self.slash && name.starts_with(&format!("/{q}"))
                || !self.slash
                    && q.split_whitespace()
                        .all(|word| name.to_lowercase().contains(word))
        })
        .collect();
        self.index = 0;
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
        self.items.get(self.first() + row as usize).map(|r| r.1)
    }
    fn draw(&self, e: &Editor, (v, out): (View, &mut [u32])) {
        let x = i64::from(v.size.0) / 2 - 230;
        v.rect(out, [x - 2, 62, x + 462, 482], NIGHT);
        v.rect(out, [x, 64, x + 460, 480], 0xf8fafb);
        v.rect(out, [x + 10, 74, x + 450, 116], 0xe1efef);
        let title = if self.inserts {
            format!("Insert    /{}|", self.query)
        } else if self.references && self.query.is_empty() {
            "Link to heading    /    Type to filter".into()
        } else if self.fields && self.query.is_empty() {
            "Text frame fields    /    Type to filter".into()
        } else if self.file && self.query.is_empty() {
            "File    /    Publication actions".into()
        } else if self.query.is_empty() {
            "Find a command or panel".into()
        } else {
            format!("{}|", self.query)
        };
        studio::label(e, (v, out), (&title, (x + 22, 101)), (17, true));
        for (i, (name, _)) in self.items.iter().enumerate().skip(self.first()).take(LIMIT) {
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
    pub(super) fn open_inserts(&mut self, slash: bool) {
        let b = self.book.as_mut().unwrap();
        let mut p = Palette {
            inserts: true,
            slash,
            ..Default::default()
        };
        p.filter(b);
        b.docks.palette = Some(p);
        self.redraw()
    }
    pub(super) fn open_fields(&mut self, references: bool) -> R<()> {
        let b = self.book.as_mut().unwrap();
        b.single_text().ok_or("Select one text frame")?;
        let mut p = Palette {
            fields: true,
            references,
            ..Default::default()
        };
        p.filter(b);
        if p.items.is_empty() {
            return Err("Mark a different frame as a heading first".into());
        }
        b.docks.palette = Some(p);
        self.redraw();
        Ok(())
    }
    pub(super) fn find_commands(&mut self, q: &str) {
        let b = self.book.as_mut().unwrap();
        let mut p = Palette {
            query: q.into(),
            ..Default::default()
        };
        p.filter(b);
        b.docks.palette = Some(p);
        self.redraw();
    }
    pub(super) fn open_palette(&mut self, file: bool) {
        let b = self.book.as_mut().unwrap();
        self.bar.menu = None;
        let mut p = Palette::default();
        p.filter(b);
        if file {
            p.file = true;
            p.items.truncate(8);
        }
        b.docks.palette = Some(p);
        self.redraw();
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
            K::Character("s" | "S") if ctrl => Do::Command(1 + usize::from(self.mods.shift_key())),
            K::Character("o" | "O") if ctrl => Do::Command(0),
            K::Character("z" | "Z") if ctrl && !b.field_active() && self.bar.field.is_none() => {
                Do::Tool([Tool::Undo, Tool::Redo][usize::from(self.mods.shift_key())])
            }
            K::Character("y" | "Y") if ctrl && !b.field_active() && self.bar.field.is_none() => {
                Do::Tool(Tool::Redo)
            }
            K::Character("k" | "K") if ctrl && self.mods.shift_key() => Do::Cycle,
            K::Character("k" | "K") if ctrl => Do::Search,
            K::Named(N::F3) => Do::Search,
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
            K::Named(N::Space) if p.slash => return self.literal_slash(&format!("{} ", p.query)),
            K::Named(N::Escape) if p.slash => return self.literal_slash(&p.query),
            K::Named(N::Backspace) if p.slash && p.query.is_empty() => return Ok(()),
            K::Named(N::Escape) => return Ok(()),
            K::Named(N::Enter) if !p.items.is_empty() => return self.execute(p.items[p.index].1),
            K::Named(N::ArrowUp) => p.index = p.index.checked_sub(1).unwrap_or(end),
            K::Named(N::ArrowDown) => p.index = (p.index + 1) % p.items.len().max(1),
            K::Named(N::Backspace) => {
                p.query.pop();
                p.filter(b);
            }
            K::Character(_) => {
                p.query.extend(
                    text.unwrap_or_default()
                        .chars()
                        .filter(|c| !c.is_control())
                        .take(24usize.saturating_sub(p.query.chars().count())),
                );
                p.filter(b);
            }
            _ => {}
        }
        if p.slash && (p.items.is_empty() || p.query.contains(char::is_whitespace)) {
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
                let literal = (cmd.is_none() && p.slash).then(|| p.query.clone());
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
        let ctrl = self.mods.control_key();
        let alt = self.mods.alt_key();
        if alt && ctrl {
            return match key.as_ref() {
                K::Character("T" | "t") => Some(Do::Insert("Table")),
                K::Character("G" | "g") => Some(Do::Insert("Graph")),
                K::Character("B" | "b") => Some(Do::Insert("Callout")),
                K::Character("C" | "c") => Some(Do::Insert("Code")),
                K::Character("R" | "r") => Some(Do::References),
                _ => None,
            };
        }
        match key.as_ref() {
            K::Named(N::F2) if b.insert_selected() => Some(Do::Insert("Edit")),
            K::Character("m" | "M") if alt || ctrl && self.mods.shift_key() => {
                Some(Do::Insert("Equation"))
            }
            K::Character("/") if ctrl => Some(Do::Inserts),
            _ if !ctrl && !alt && text == Some("/") && self.slash_start(b) => Some(Do::Slash),
            _ => None,
        }
    }
    fn slash_start(&self, b: &Book) -> bool {
        if b.transform.enabled
            || b.selected.is_some()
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
