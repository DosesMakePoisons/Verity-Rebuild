//! Route only visible controls. Captured canvas gestures and modal dialogs go first.
use super::*;
use verity_numbers::decimal::Decimal;

impl Entry {
    fn insert(&mut self, s: &str) -> R<()> {
        if s.is_empty() {
            return Ok(());
        }
        if s.chars().any(char::is_control) {
            return Err("Enter one line at a time".into());
        }
        let remaining = if self.replace {
            0
        } else {
            self.text.chars().count()
        };
        if remaining + s.chars().count() > COLS {
            return Err("Use up to 96 characters".into());
        }
        if self.replace {
            self.text.clear();
            self.cursor = 0;
        }
        self.text.insert_str(self.cursor, s);
        self.cursor += s.len();
        self.replace = false;
        Ok(())
    }
    fn key(&mut self, k: &K, text: Option<&str>, mods: ModifiersState) -> R<()> {
        let prev = self.text[..self.cursor]
            .char_indices()
            .next_back()
            .map_or(0, |p| p.0);
        let next = self.cursor
            + self.text[self.cursor..]
                .chars()
                .next()
                .map_or(0, char::len_utf8);
        match k.as_ref() {
            K::Character("a" | "A") if mods.control_key() => {
                self.replace = true;
                return Ok(());
            }
            K::Character("v" | "V") if mods.control_key() => {
                let text = crate::keyboard::clipboard_text()?;
                let line = text
                    .strip_suffix("\r\n")
                    .or_else(|| text.strip_suffix('\n'))
                    .unwrap_or(&text);
                return self.insert(line);
            }
            K::Named(N::Home) => self.cursor = 0,
            K::Named(N::End) => self.cursor = self.text.len(),
            K::Named(N::ArrowLeft) => self.cursor = if self.replace { 0 } else { prev },
            K::Named(N::ArrowRight) if self.replace => self.cursor = self.text.len(),
            K::Named(N::ArrowRight) => self.cursor = next,
            K::Named(N::Delete | N::Backspace) if self.replace => {
                self.text.clear();
                self.cursor = 0
            }
            K::Named(N::Delete) => self.text.replace_range(self.cursor..next, ""),
            K::Named(N::Backspace) => {
                self.text.replace_range(prev..self.cursor, "");
                self.cursor = prev
            }
            _ if mods.super_key() || (mods.control_key() && !mods.alt_key()) => return Ok(()),
            _ => {
                return self.insert(
                    text.filter(|s| !s.chars().any(char::is_control))
                        .unwrap_or(""),
                );
            }
        }
        self.replace = false;
        Ok(())
    }
}
impl Book<'_> {
    fn step_value(&mut self, e: &mut Editor, row: usize, delta: i64) -> R<()> {
        let old = self.origin()?;
        let draft = read(&old.source())?;
        let f = draft.declarations().nth(row).ok_or("Missing row")?;
        let q = draft.trial().get(f.id).ok_or("Missing value")?;
        let Amount::Fixed(n) = q.amount else {
            return Err("Edit the inputs of this formula".into());
        };
        let n = n
            .plus(Decimal::new(delta, 0).map_err(|_| "Invalid increment")?)
            .map_err(|_| "Outside range")?;
        let v = draft
            .preview(f.id, &Amount::Fixed(n).spelling(), true)
            .map_err(|e| e.reason)?;
        self.apply_source(e, &old, v.visible.ok_or("Missing source")?.0)
    }
    fn browse_asset(&mut self, reverse: bool) -> R<()> {
        let n = self.work.doc.pages[self.page].objects.len();
        if n == 0 {
            return Err("Select a page with artwork".into());
        }
        let step = if reverse { n - 1 } else { 1 };
        let i = self
            .single_art()
            .map_or(if reverse { n - 1 } else { 0 }, |i| (i + step) % n);
        self.select_art(Some(i));
        self.docket.first = 0;
        Ok(())
    }
}
impl App<'_> {
    pub(in crate::book) fn toggle_docket(&mut self) -> R<()> {
        self.finish_transform_field()?;
        let b = self.book.as_mut().ok_or("Open a publication")?;
        b.finish_docket(&mut self.editor)?;
        self.docks.docket_open = !self.docks.docket_open;
        if self.docks.docket_open && !b.transform.enabled && b.single_art().is_none() {
            self.enter_select()
        }
        self.redraw();
        Ok(())
    }
    pub(crate) fn docket_text(&mut self, s: &str) -> R<bool> {
        let Some(edit) = self.book.as_mut().and_then(|b| b.docket.edit.as_mut()) else {
            return Ok(false);
        };
        edit.insert(s)?;
        Ok(true)
    }
    pub(crate) fn docket_key(&mut self, k: &K, text: Option<&str>) -> R<bool> {
        if self.palette_open()
            || self.bar.menu.is_some()
            || self.bar.field.is_some()
            || self.drag
            || self.editor.active_frame().is_some()
            || self.editor.tools.adjusting()
        {
            return Ok(false);
        }
        let Some(b) = self.book.as_mut() else {
            return Ok(false);
        };
        if b.transform.menu.is_some() || b.gesture.is_some() || self.docks.dragging() {
            return Ok(false);
        }
        if *k == K::Named(N::F6) {
            self.toggle_docket()?;
            return Ok(true);
        }
        if !self.docks.docket_open {
            return Ok(false);
        }
        if *k == K::Named(N::F9) {
            self.export_data()?;
            return Ok(true);
        }
        if !b.pending_docket() && *k == K::Named(N::F7) && b.single_art().is_some() {
            self.finish_transform_field()?;
            self.book
                .as_mut()
                .ok_or("Open a publication")?
                .begin_entry(0, false)?;
            return Ok(true);
        }
        let Some(edit) = &mut b.docket.edit else {
            return Ok(false);
        };
        match k.as_ref() {
            K::Named(N::Escape) => b.docket.edit = None,
            K::Named(N::Enter) => b.finish_docket(&mut self.editor)?,
            K::Named(N::Tab) => {
                let row = edit.row;
                let deleting = edit.line && edit.text.trim().is_empty();
                b.finish_docket(&mut self.editor)?;
                let n = b.origin()?.source().lines().count();
                let delta = [usize::from(!deleting), n - 1][usize::from(self.mods.shift_key())];
                b.begin_entry((row + delta) % n, false)?;
            }
            K::Character("s" | "S" | "o" | "O") if self.mods.control_key() => {
                // Leave the draft with the Docket. The file command checks it.
                return Ok(false);
            }
            K::Character("z" | "Z" | "y" | "Y") if self.mods.control_key() => {
                self.bar.message = "Apply or cancel the Docket entry first".into();
            }
            _ => edit.key(k, text, self.mods)?,
        }
        Ok(true)
    }
    pub(crate) fn docket_pointer(&mut self, event: &Event) -> R<bool> {
        let Some(b) = &mut self.book else {
            return Ok(false);
        };
        if !self.docks.docket_open
            || self.drag
            || self.bar.proof.is_some()
            || self.bar.menu.is_some()
            || b.transform.menu.is_some()
        {
            return Ok(false);
        }
        let Some((x, y)) = self.pointer else {
            return Ok(false);
        };
        let x = x - (i64::from(self.view.size.0) - WIDTH);
        let h = self.view.size.1;
        let inside = (0..WIDTH).contains(&x) && (0..i64::from(h)).contains(&y);
        if let Event::MouseWheel { delta, .. } = event {
            return self.scroll_docket(*delta, inside);
        }
        let Event::MouseInput { button, state, .. } = event else {
            return Ok(false);
        };
        if !state.is_pressed() {
            return Ok(inside);
        }
        if b.pending_docket() {
            // Never publish a draft as a side effect of a history or row click.
            // The clicked control could move, or a new step could erase Redo.
            let footer = inside
                && *button == MouseButton::Left
                && (i64::from(h) - 43..i64::from(h) - 16).contains(&y);
            self.docket_entry_click(footer, x)?;
            self.redraw();
            return Ok(true);
        }
        if !inside {
            return Ok(false);
        }
        if *button != MouseButton::Left {
            return Ok(true);
        }
        // Inspection must not finish a private field or invoke another command.
        if b.docket_access() == Access::InspectOnly {
            self.inspect_docket(x, y)?;
            self.redraw();
            return Ok(true);
        }
        let first = b.first(h, b.origin().map_or(0, |o| o.source().lines().count()));
        self.finish_transform_field()?;
        if self.bar.field.is_some() {
            self.finish_field()?
        }
        self.bar.message.clear();
        self.docket_click(x, y, first)?;
        self.redraw();
        Ok(true)
    }
    fn inspect_docket(&mut self, x: i64, y: i64) -> R<()> {
        let b = self.book.as_ref().ok_or("Open a publication")?;
        if asset_arrow(x, y) && b.docket_access().can_browse(b.field_active()) {
            return self.cycle_docket(x < 44);
        }
        Err(b.docket_refusal())
    }
    fn docket_entry_click(&mut self, footer: bool, x: i64) -> R<()> {
        let b = self.book.as_mut().ok_or("Open a publication")?;
        match (footer, x) {
            (true, 177..330) => b.docket.edit = None,
            (true, _) if b.docket_access() == Access::CancelOnly => return Err(b.docket_refusal()),
            _ if b.docket_access() == Access::CancelOnly => {
                self.bar.message = "Escape cancels the Docket entry only".into();
            }
            (true, 14..164) => b.finish_docket(&mut self.editor)?,
            _ => self.bar.message = "Apply or cancel the Docket entry first".into(),
        }
        Ok(())
    }
    fn scroll_docket(&mut self, delta: MouseScrollDelta, inside: bool) -> R<bool> {
        let b = self.book.as_mut().ok_or("Open a publication")?;
        if b.pending_docket() {
            return Ok(true);
        }
        if !inside {
            return Ok(false);
        }
        let h = self.view.size.1;
        let dy = match delta {
            MouseScrollDelta::LineDelta(_, y) => f64::from(y),
            MouseScrollDelta::PixelDelta(p) => p.y,
        };
        if dy == 0.0 {
            return Ok(true);
        }
        let n = b.origin().map_or(0, |o| o.source().lines().count());
        b.docket.first = b
            .first(h, n)
            .saturating_add_signed(if dy < 0. { 1 } else { -1 })
            .min(n.saturating_sub(capacity(h)));
        self.redraw();

        Ok(true)
    }
    fn docket_click(&mut self, x: i64, y: i64, first: usize) -> R<()> {
        let b = self.book.as_mut().ok_or("Open a publication")?;
        let h = self.view.size.1;
        match (x, y) {
            (144..=213, 0..44) => return b.object_history(&mut self.editor, false),
            (214..=283, 0..44) => return b.object_history(&mut self.editor, true),
            (294.., 0..44) => return self.toggle_docket(),
            _ if asset_arrow(x, y) => return self.cycle_docket(x < 44),
            _ => (),
        }
        let Ok(old) = b.origin() else { return Ok(()) };
        let source = old.source();
        let count = source.lines().count();
        let top = data_button_y(i64::from(h));
        if count > NAMES.len() && (14..230).contains(&x) && (top..top + 27).contains(&y) {
            return self.export_data();
        }

        if (47..81).contains(&y) && x >= 217 && old.custom() {
            return match x {
                217..277 => b.begin_entry(count, true),
                _ => b.apply_source(&mut self.editor, &old, format!("{source}\n{FLOW}")),
            };
        }
        if !(TOP..TOP + ROW * capacity(h) as i64).contains(&y) {
            return Ok(());
        }
        let row = first + ((y - TOP) / ROW) as usize;
        if row >= count {
            return Ok(());
        }
        let formula = read(&source)?
            .declarations()
            .nth(row)
            .is_some_and(|f| f.scalar.is_none());
        match x {
            _ if formula || x < 247 => b.begin_entry(row, false),
            247..282 if old.custom() => b.begin_entry(row, true),
            247..282 => Ok(()),
            _ => b.step_value(&mut self.editor, row, if x < 314 { -1 } else { 1 }),
        }
    }
    fn cycle_docket(&mut self, backwards: bool) -> R<()> {
        let b = self.book.as_mut().ok_or("Open a publication")?;
        b.browse_asset(backwards)?;
        if !b.transform.enabled {
            self.enter_select()
        }
        Ok(())
    }
}

fn asset_arrow(x: i64, y: i64) -> bool {
    matches!((x, y), (0..85, 47..81))
}

impl Book<'_> {
    pub(in crate::book) fn docket_data(&self) -> R<insert::DataProof> {
        if self.pending_docket()
            || self.field_active()
            || self.gesture.is_some()
            || self.transform.drag.is_some()
        {
            return Err("Apply or cancel the edit before exporting data.".into());
        }
        let origin = self.origin()?;
        if !origin.custom() {
            return Err("Select a standalone picture or shape to export Docket values.".into());
        }
        let draft = read(&origin.source())?;
        insert::DataProof::from_docket(&draft, NAMES.len())
    }
}

impl App<'_> {
    fn export_data(&mut self) -> R<()> {
        let proof = self
            .book
            .as_ref()
            .ok_or("Open a publication")?
            .docket_data()?;
        let folder = dialogs::dialog("export")?;
        if !folder.is_empty() {
            let saved = proof.write(Path::new(&folder))?;
            self.bar.report = format!(
                "Docket pages and reading table saved in {}",
                saved.display()
            );
        }
        Ok(())
    }
}
