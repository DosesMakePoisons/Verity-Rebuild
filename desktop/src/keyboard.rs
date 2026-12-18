//! Keyboard dispatch and committed text for the Windows shell.
use super::*;
use verity_studio::pages::commands::Step;
use winit::event::Ime;

impl App<'_> {
    pub(super) fn composition_event(&mut self, event: &Event) -> Result<bool, String> {
        match event {
            Event::Ime(Ime::Preedit(value, _)) => self.bar.preedit.clone_from(value),
            Event::Ime(Ime::Commit(value)) => {
                self.bar.preedit.clear();
                self.committed_text(value)?;
                self.complete_input(true)?;
            }
            Event::Ime(Ime::Disabled) => self.bar.preedit.clear(),
            Event::Focused(false) | Event::Resized(_) | Event::MouseInput { .. } => {
                self.bar.preedit.clear();
                return Ok(false);
            }
            Event::KeyboardInput { .. } => return Ok(!self.bar.preedit.is_empty()),
            _ => return Ok(false),
        }
        self.redraw();
        Ok(true)
    }

    // A committed string has already passed through the input method. It cannot
    // be a tool shortcut, including when it consists of just a slash.
    fn committed_text(&mut self, value: &str) -> Result<(), String> {
        if self.bar.proof.is_some() || value.is_empty() || value.chars().any(char::is_control) {
            return Ok(());
        }
        if self.docket_text(value)? || self.search_text(value)? {
            return Ok(());
        }
        if self.bar.field.is_some()
            || self.bar.menu.is_some()
            || self.drag
            || self.editor.tools.mode != Mode::Text
            || self.editor.tools.edge.is_some()
            || self.editor.active_frame().is_some()
            || self.editor.tools.adjusting()
            || self.book.as_ref().is_some_and(|b| !b.accepts_text())
        {
            return Ok(());
        }
        self.reveal_editor();
        let previous = self.editor.slot_index();
        self.insert_key(Some(value))?;
        self.sync_page(previous)
    }

    pub(super) fn press(&mut self, key: K, text: Option<&str>) -> Result<(), String> {
        if self.mods.control_key()
            && self.mods.alt_key()
            && let (K::Character(key_text), Some(value)) = (key.as_ref(), text)
            && (!value.is_ascii() || !value.eq_ignore_ascii_case(key_text))
            && !value.chars().any(char::is_control)
        {
            return self.committed_text(value);
        }
        let previous = self.editor.slot_index();
        if let Some(n) = self.bar.proof {
            use Step::{Next, Previous};
            self.bar.proof = match (&self.book, key.as_ref()) {
                (Some(b), K::Named(N::ArrowLeft | N::PageUp)) => Some(b.step_from(n, Previous)),
                (Some(b), K::Named(N::ArrowRight | N::PageDown)) => Some(b.step_from(n, Next)),
                _ => proof_key(n, key),
            };
            return Ok(());
        }
        if self.docket_key(&key, text)? {
            return Ok(());
        }
        if !self.palette_open()
            && !matches!(key.as_ref(), K::Character("s"|"S"|"o"|"O") if self.mods.control_key())
            && !matches!(
                key,
                K::Named(N::PageUp | N::PageDown | N::Control | N::Alt | N::Shift)
            )
        {
            self.reveal_editor();
        }
        if self.studio_key(&key, text)? {
            return Ok(());
        }
        if (self.mods.alt_key() || self.mods.super_key()) && matches!(key, K::Character(_)) {
            return Ok(());
        }
        if self.transforming() && self.transform_key(&key, text)? {
            return Ok(());
        }
        self.dispatch_key(key, text)?;
        self.sync_page(previous)
    }
    fn dispatch_key(&mut self, key: K, text: Option<&str>) -> Result<(), String> {
        if self.bar.field.is_some() {
            return self.field_key(key);
        }
        self.bar.menu = None;
        if let Some(book) = self.book.as_ref() {
            let selected = book.selected().is_some();
            match key.as_ref() {
                K::Named(N::PageUp) => return self.navigate(Step::Previous),
                K::Named(N::PageDown) => return self.navigate(Step::Next),
                K::Named(N::Escape) => self.set_mode(Mode::Text),
                K::Character("z" | "Z" | "y" | "Y") if self.mods.control_key() => (),
                _ if selected => return Ok(()),
                _ if book.content_copy() => return self.inspect_copy(),
                _ => (),
            }
        }
        if key == K::Named(N::Escape) {
            self.editor.mode(Mode::Text);
            return Ok(());
        }
        let geometry = self.editor.tools.mode != Mode::Text || self.editor.tools.edge.is_some();
        if matches!(key.as_ref(), K::Character("g" | "G")) && (self.mods.control_key() || geometry)
        {
            self.start_grab()?;
            return Ok(());
        }
        if geometry && !self.mods.control_key() && key != K::Named(N::F8) {
            return Ok(());
        }
        let shift = self.mods.shift_key();
        if self.mods.alt_key() || self.mods.super_key() {
            return Ok(());
        }
        if self.mods.control_key() {
            return match key.as_ref() {
                K::Named(N::Tab) if !geometry => self.editor.edit(Command::Text("\t")),
                K::Character("v" | "V") if !geometry => self.editor.paste(&clipboard_text()?),
                K::Character("a" | "A") => self.editor.select_all(),
                K::Character("k" | "K") => self.compose(None),
                K::Character("b" | "B") => self.editor.format(Format::Flag(1)),
                K::Character("i" | "I") => self.editor.format(Format::Flag(2)),
                K::Character("u" | "U") => self.editor.format(Format::Flag(4)),
                K::Character("l" | "L") => self
                    .editor
                    .format(Format::Align(verity_door::story::Alignment::Start)),
                K::Character("r" | "R") => self
                    .editor
                    .format(Format::Align(verity_door::story::Alignment::End)),
                K::Character("e" | "E") => self
                    .editor
                    .format(Format::Align(verity_door::story::Alignment::Centre)),
                K::Character("j" | "J") => self
                    .editor
                    .format(Format::Align(verity_door::story::Alignment::Justified)),
                K::Character("z" | "Z") => self.history(shift),
                K::Character("y" | "Y") => self.history(true),
                K::Character("0") => self.tool(Tool::Zoom(0)),
                _ => Ok(()),
            };
        }
        let nav = match key {
            K::Named(N::Tab) if self.book.is_some() => return self.indent(shift),
            K::Named(N::Tab) => return self.editor.tab(shift),
            K::Named(N::F8) => return self.tool(Tool::Frames),
            K::Named(N::ArrowLeft) => Key::Previous,
            K::Named(N::ArrowRight) => Key::Next,
            K::Named(N::ArrowUp) => Key::Up,
            K::Named(N::ArrowDown) => Key::Down,
            K::Named(N::Home) => Key::Home,
            K::Named(N::End) => Key::End,
            K::Named(N::Backspace) => return self.editor.edit(Command::Backspace),
            K::Named(N::Delete) => return self.editor.edit(Command::Delete),
            K::Named(N::Enter) => return self.editor.edit(Command::Break),
            _ => return self.insert_key(text),
        };
        self.editor.key(nav, shift)
    }
    pub(super) fn indent(&mut self, reverse: bool) -> Result<(), String> {
        if self.editor.at_continuation()? {
            self.bar.report =
                "Continued paragraph. Edit the first line on the previous page.".into();
            return Ok(());
        }
        self.editor.publication_tab(reverse)?;
        self.bar.report = format!(
            "First line indent   {}   /   Ctrl+Tab inserts a tab",
            self.editor.state()?.1.first.map_or(0, |v| v.count())
        );
        Ok(())
    }
    fn insert_key(&mut self, text: Option<&str>) -> Result<(), String> {
        match text {
            Some(s) if !s.is_empty() && !s.chars().any(char::is_control) => {
                self.editor.edit(Command::Text(s))
            }
            _ => Ok(()),
        }
    }
    fn start_grab(&mut self) -> Result<(), String> {
        if let Some(p) = self.pointer
            && self.editor.start_tool(self.view, p, true)?
        {
            self.bar.hide_frames = false;
            self.drag = false;
        } else {
            self.tool(Tool::Mode(Mode::Grab))?;
        }
        Ok(())
    }
    fn field_key(&mut self, key: K) -> Result<(), String> {
        let Some((_, value)) = &mut self.bar.field else {
            return Ok(());
        };
        let text = match key.as_ref() {
            K::Character(c) => Some(c),
            _ => None,
        };
        match key.as_ref() {
            K::Named(N::Enter | N::Tab) => return self.finish_field(),
            K::Named(N::Escape) => {
                self.bar.menu = None;
                self.bar.field = None;
            }
            _ if edit_number(value, &mut self.bar.selected, 5, (&key, text, self.mods)) => {
                self.bar.menu = None
            }
            _ => {}
        }
        Ok(())
    }
}

/// Selected text is replaced on the first valid character or deletion.
pub(super) fn edit_number(
    value: &mut String,
    selected: &mut bool,
    limit: usize,
    (key, text, mods): (&K, Option<&str>, ModifiersState),
) -> bool {
    match key.as_ref() {
        K::Character("a" | "A") if mods == ModifiersState::CONTROL => *selected = true,
        K::Named(N::Backspace | N::Delete) => {
            if *selected || *key == K::Named(N::Delete) {
                value.clear();
            } else {
                value.pop();
            }
            *selected = false;
        }
        _ if mods.control_key() || mods.alt_key() || mods.super_key() => return false,
        _ => {
            let Some(text) = text.filter(|s| {
                !s.is_empty()
                    && s.chars()
                        .all(|c| c.is_ascii_digit() || matches!(c, '-' | '.'))
            }) else {
                return false;
            };
            if *selected {
                value.clear();
                *selected = false;
            }
            value.extend(text.chars().take(limit.saturating_sub(value.len())));
        }
    }
    true
}

pub(super) fn clipboard_text() -> Result<String, String> {
    use std::os::windows::process::CommandExt;
    let output=std::process::Command::new("powershell.exe").creation_flags(0x08000000)
        .args(["-NoProfile","-NonInteractive","-STA","-Command",
        "$ErrorActionPreference='Stop';Add-Type -AssemblyName System.Windows.Forms;[Console]::OutputEncoding=[Text.UTF8Encoding]::new($false);[Console]::Write([Windows.Forms.Clipboard]::GetText())"])
        .output().map_err(|e|e.to_string())?;
    if !output.status.success() {
        return Err("Cannot read clipboard text".into());
    }
    String::from_utf8(output.stdout).map_err(|e| e.to_string())
}
