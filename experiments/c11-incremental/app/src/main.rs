//! Verity magazine editor based on the C11-N Windows trial.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![forbid(unsafe_code)]
mod bar;
mod editor;
use bar::{Action as Tool, Bar, HEIGHT};
use editor::{Format, Mode};
mod font;
mod view;

use softbuffer::{Context, Surface};
use std::{num::NonZeroU32, rc::Rc};
use verity_window::{Command, Key};
use view::View;
use winit::{
    application::ApplicationHandler,
    dpi::PhysicalSize,
    event::{MouseButton, MouseScrollDelta, WindowEvent as Event},
    event_loop::{ActiveEventLoop, EventLoop},
    keyboard::{Key as K, ModifiersState, NamedKey as N},
    window::{Window, WindowId},
};

use std::time::{Duration, Instant};
use winit::{event_loop::ControlFlow, window::CursorIcon};
const BLINK: Duration = Duration::from_millis(530);
#[derive(Default)]
struct Feedback {
    active: bool,
    blink: Option<Instant>,
    click: Option<(Instant, (i64, i64), u8)>,
    held: Option<(i64, i64)>,
    scroll: [f64; 3],
}
impl Feedback {
    fn count(&mut self, now: Instant, p: (i64, i64)) -> u8 {
        let count = match self.click {
            Some((t, q, n))
                if now.duration_since(t) <= Duration::from_millis(450) && near(p, q) =>
            {
                n % 3 + 1
            }
            _ => 1,
        };
        self.click = Some((now, p, count));
        count
    }
}
fn near(p: (i64, i64), q: (i64, i64)) -> bool {
    p.0.abs_diff(q.0) <= 4 && p.1.abs_diff(q.1) <= 4
}
type Display = Surface<Rc<Window>, Rc<Window>>;
struct App<'a> {
    book: Option<book::Book<'a>>,
    editor: editor::Editor<'a>,
    display: Option<(Display, Rc<Window>)>,
    view: View,
    bar: Bar,
    mods: ModifiersState,
    pointer: Option<(i64, i64)>,
    minimized: bool,
    drag: bool,
    feedback: Feedback,
    error: Option<String>,
    original: Option<Vec<u32>>,
    smoke: Option<u8>,
}
fn capture() -> Result<verity_door::Capture, String> {
    if let Some(path) = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.join("shared.bin")))
        .filter(|p| p.exists())
    {
        return verity_door::Capture::open(&path).map_err(|e| format!("{e:?}"));
    }
    verity_door::Capture::open(std::path::Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../core/crates/door/tests/fixtures/shared.bin"
    )))
    .map_err(|e| format!("{e:?}"))
}
fn main() -> Result<(), String> {
    let cap = capture()?;
    let mut app = App {
        book: None,
        editor: editor::sample(&cap)?,
        display: None,
        view: View::fit((1120, 640)),
        bar: Bar::default(),
        mods: ModifiersState::empty(),
        pointer: None,
        minimized: false,
        drag: false,
        feedback: Feedback::default(),
        error: None,
        original: None,
        smoke: std::env::args().any(|a| a == "--smoke").then_some(0),
    };
    if std::env::args().any(|a| a == "--balanced" || a == "--knuth-plass") {
        app.editor.cycle_story()?;
        if std::env::args().any(|a| a == "--knuth-plass") {
            app.editor.cycle_story()?;
        }
    }
    app.editor.point((48, 175), false)?;
    if std::env::args_os().nth(1).as_deref() == Some(std::ffi::OsStr::new("--preview")) {
        let path = std::env::args_os().nth(2).ok_or("preview destination")?;
        if std::env::args().any(|a| a == "--gaps") {
            app.editor.mode(Mode::Gap);
        }
        if std::env::args().any(|a| a == "--edge") {
            app.editor.tools.edge = Some((1, (1, 0)));
        }
        let mut pixels = vec![0u32; 1120 * 788];
        app.editor.paint(
            app.view,
            &mut pixels[1120 * HEIGHT as usize..],
            false,
            false,
        )?;
        let hover = if std::env::args().any(|a| a == "--preview-hover") {
            app.editor
                .frame_at(app.view, app.view.screen(60, 175), true)
        } else {
            None
        };
        app.editor.guides(
            app.view,
            &mut pixels[1120 * HEIGHT as usize..],
            !app.bar.hide_frames,
            hover,
        );
        app.bar.paint(&app.editor, app.view, &mut pixels)?;
        let mut data = b"BM".to_vec();
        for field in [
            54i32 + 1120 * 788 * 4,
            0,
            54,
            40,
            1120,
            -788,
            0x200001,
            0,
            0,
            0,
            0,
            0,
            0,
        ] {
            data.extend(field.to_le_bytes());
        }
        data.extend(pixels.into_iter().flat_map(u32::to_le_bytes));
        use std::io::Write;
        return std::fs::File::create_new(path)
            .and_then(|mut f| f.write_all(&data))
            .map_err(|e| e.to_string());
    }
    if app.smoke.is_none() && !std::env::args().any(|s| s == "--trial") {
        let path = std::env::args_os()
            .nth(1)
            .map(std::path::PathBuf::from)
            .filter(|p| p.is_file());
        let (b, e) = match book::Book::load(&cap, path) {
            Ok(pair) => pair,
            Err(msg) => {
                if std::env::args().any(|s| s.starts_with("--check=")) {
                    return Err(msg);
                }
                app.bar.message = msg;
                book::Book::load(&cap, None)?
            }
        };
        app.book = Some(b);
        app.editor = e;
        if let Some(a) = std::env::args().find(|a| a.starts_with("--check=")) {
            return app.check_issue(&a[8..]);
        }
    }
    let event_loop = EventLoop::new().map_err(|e| e.to_string())?;
    event_loop.run_app(&mut app).map_err(|e| e.to_string())?;
    if let Some(e) = app.error {
        return Err(e);
    }
    if let Some(step) = app.smoke {
        if step != 5 {
            return Err("Native smoke interrupted".into());
        }
        println!("C11 native frames presented: 5");
    }
    Ok(())
}

impl<'a> App<'a> {
    fn open(&mut self, el: &ActiveEventLoop) -> Result<(), String> {
        let window = Rc::new(
            el.create_window(
                Window::default_attributes()
                    .with_maximized(self.book.is_some())
                    .with_title("Verity | C11")
                    .with_inner_size(PhysicalSize::new(1120, 788))
                    .with_min_inner_size(PhysicalSize::new(1090, 620)),
            )
            .map_err(|e| e.to_string())?,
        );
        let ctx = Context::new(window.clone()).map_err(|e| e.to_string())?;
        let surface = Surface::new(&ctx, window.clone()).map_err(|e| e.to_string())?;
        let sz = window.inner_size();
        self.view = View::fit((sz.width, sz.height.saturating_sub(HEIGHT)));
        if self.book.is_some() {
            self.view = View::portrait((sz.width, sz.height.saturating_sub(bar::MAGAZINE_HEIGHT)));
        }
        self.display = Some((surface, window));
        self.refresh("Ctrl+K cycles story composition   |   Ctrl+wheel zoom");
        Ok(())
    }
    fn refresh(&self, note: &str) {
        if let Some((_, w)) = &self.display {
            let title = self
                .book
                .as_ref()
                .map(|b| b.title())
                .unwrap_or_else(|| "The last ferry - trial".into());
            w.set_title(&format!(
                "Verity   |   {title}   |   C11-N   |   {}%   |   {note}",
                self.view.scale
            ));
            w.request_redraw();
        }
    }
    fn paint(&mut self, el: &ActiveEventLoop) -> Result<(), String> {
        let Some((surface, w)) = &mut self.display else {
            return Ok(());
        };
        if self.minimized {
            return Ok(());
        }
        let (width, body) = self.view.size;
        let head = bar::header_height(self.book.is_some());
        let height = body + head;
        let (Some(x), Some(y)) = (NonZeroU32::new(width), NonZeroU32::new(height)) else {
            return Ok(());
        };
        if u64::from(width) * u64::from(height) > 32_000_000 {
            w.set_title("Verity | Window too large, resize to continue");
            return Ok(());
        }
        let phase = self
            .feedback
            .blink
            .is_none_or(|t| (t.elapsed().as_millis() / BLINK.as_millis()).is_multiple_of(2));
        let caret = match self.smoke {
            Some(1 | 2) => phase,
            Some(_) => true,
            None => {
                self.feedback.active
                    && phase
                    && self.bar.field.is_none()
                    && self.editor.tools.mode == Mode::Text
                    && self.editor.tools.edge.is_none()
                    && self.editor.active_frame().is_none()
            }
        };

        surface.resize(x, y).map_err(|e| e.to_string())?;
        let mut buffer = surface.buffer_mut().map_err(|e| e.to_string())?;
        let display_editor = self.editor.proxy.as_deref().unwrap_or(&self.editor);
        if let Some(b) = &self.book {
            b.paint(
                display_editor,
                self.view,
                &mut buffer[width as usize * head as usize..],
                self.feedback.active,
                caret,
            )?;
            b.strip(display_editor, self.view, &mut buffer);
        } else {
            self.editor.paint(
                self.view,
                &mut buffer[width as usize * HEIGHT as usize..],
                self.feedback.active || self.smoke.is_some(),
                caret,
            )?;
        }
        let hover = self
            .pointer
            .filter(|_| {
                !self.drag
                    && self.feedback.active
                    && self.bar.menu.is_none()
                    && self.bar.field.is_none()
            })
            .and_then(|p| display_editor.hover_frame(self.view, p, !self.bar.hide_frames));
        display_editor.guides(
            self.view,
            &mut buffer[width as usize * head as usize..],
            !self.bar.hide_frames && self.book.as_ref().is_none_or(|b| b.selected.is_none()),
            hover,
        );
        self.bar.paint(display_editor, self.view, &mut buffer)?;
        let image = if self.smoke.is_some() {
            buffer.to_vec()
        } else {
            Vec::new()
        };
        buffer.present().map_err(|e| e.to_string())?;
        if let Some(step) = &mut self.smoke {
            if (*step == 1 && caret) || (*step == 2 && !caret) {
                return Ok(());
            }
            *step += 1;
            match *step {
                1 => {
                    self.original = Some(image);
                    self.feedback.blink = Some(Instant::now());
                    return Ok(());
                }
                2 => {
                    if self.original.as_ref() == Some(&image) {
                        return Err("Caret did not disappear".into());
                    }
                    return Ok(());
                }
                3 => {
                    if self.original.as_ref() != Some(&image) {
                        return Err("Blink restoration differs".into());
                    }
                    self.editor.tab(false)?;
                }
                4 => {
                    if self.original.as_ref() == Some(&image) {
                        return Err("No visible change".into());
                    }
                    self.editor.history(false)?;
                }
                _ => {
                    if self.original.as_ref() != Some(&image) {
                        return Err("Undo pixels differ".into());
                    }
                    el.exit();
                    return Ok(());
                }
            }
            w.request_redraw();
        }
        Ok(())
    }
    fn compose(&mut self, mode: Option<verity_door::story::Composition>) -> Result<(), String> {
        let whole = mode.is_none();
        let before = self.editor.breaks_by_paragraph(whole)?;
        if let Some(m) = mode {
            self.editor.format(Format::Compose(m))?;
        } else {
            self.editor.cycle_story()?;
        }
        let after = self.editor.breaks_by_paragraph(whole)?;
        let changed = before.iter().zip(&after).filter(|(a, b)| a != b).count();
        let name = bar::mode_name(self.editor.state()?.1.composition);
        self.bar.report = format!(
            "{name}   |   Applied to {} paragraph{}   |   {changed} rewrapped",
            before.len(),
            if before.len() == 1 { "" } else { "s" }
        );
        Ok(())
    }
    fn tool(&mut self, action: Tool) -> Result<(), String> {
        let previous = self.editor.slot_index();
        self.bar.message.clear();
        match action {
            Tool::Set(Format::Compose(m)) => self.compose(Some(m))?,
            Tool::Set(f) => self.editor.format(f)?,
            Tool::Frames => {
                self.bar.hide_frames = !self.bar.hide_frames;
                self.editor.mode(Mode::Text);
            }
            Tool::Mode(m) => {
                if let Some(b) = &mut self.book {
                    b.selected = None;
                }
                self.editor.mode(m);
                if m != Mode::Text {
                    self.bar.hide_frames = false;
                }
            }
            Tool::Snap(bit) => self.editor.tools.disabled ^= bit,
            Tool::Undo => self.history(false)?,
            Tool::Redo => self.history(true)?,
            Tool::Zoom(0) => {
                self.view = if self.book.is_some() {
                    View::portrait(self.view.size)
                } else {
                    View::fit(self.view.size)
                }
            }
            Tool::Zoom(n) => self.view.zoom(
                (
                    i64::from(self.view.size.0) / 2,
                    i64::from(self.view.size.1) / 2,
                ),
                n > 0,
            ),
            Tool::None | Tool::Input(_) | Tool::Open(_) => {}
        }
        self.sync_page(previous)
    }
    fn finish_field(&mut self) -> Result<(), String> {
        let previous = self.editor.slot_index();
        let Some((id, value)) = &self.bar.field else {
            return Ok(());
        };
        if !self.bar.selected {
            let cmd = if *id == 6 {
                let n = if value.is_empty() {
                    0.
                } else {
                    value.parse::<f32>().map_err(|_| "Enter a tracking value")?
                };
                Format::Track((n * 10.).round() as i64)
            } else {
                let n = if value.is_empty() && (1..=5).contains(id) {
                    0
                } else {
                    value
                        .parse::<i64>()
                        .map_err(|_| "Enter a whole number or press Esc")?
                };
                match id {
                    0 => Format::Leading(n),
                    1 => Format::First(n),
                    2 => Format::Left(n),
                    3 => Format::Right(n),
                    4 => Format::Before(n),
                    5 => Format::After(n),
                    _ => Format::Size(n),
                }
            };
            self.editor.format(cmd)?;
        }
        self.bar.field = None;
        self.bar.menu = None;
        self.sync_page(previous)
    }
    fn press(&mut self, key: K, text: Option<&str>) -> Result<(), String> {
        let previous = self.editor.slot_index();
        self.dispatch_key(key, text)?;
        self.sync_page(previous)
    }
    fn sync_page(&mut self, previous: usize) -> Result<(), String> {
        if self.editor.slot_index() == previous {
            return Ok(());
        }
        if let Some(b) = &mut self.book
            && b.selected.is_none()
            && self.editor.active_frame().is_none()
        {
            b.follow(&mut self.editor)?;
        }
        Ok(())
    }
    fn dispatch_key(&mut self, key: K, text: Option<&str>) -> Result<(), String> {
        if let Some((_, value)) = &mut self.bar.field {
            match key.as_ref() {
                K::Named(N::Enter | N::Tab) => return self.finish_field(),
                K::Character("a" | "A") if self.mods.control_key() => self.bar.selected = true,
                K::Named(N::Escape) => {
                    self.bar.menu = None;
                    self.bar.field = None;
                }
                K::Named(N::Backspace | N::Delete) => {
                    if self.bar.selected || key == K::Named(N::Delete) {
                        value.clear();
                    } else {
                        value.pop();
                    }
                    self.bar.selected = false;
                    self.bar.menu = None;
                }
                K::Character(c)
                    if value.len() < 5
                        && c.chars()
                            .all(|c| c.is_ascii_digit() || c == '-' || c == '.') =>
                {
                    if self.bar.selected {
                        value.clear();
                    }
                    self.bar.selected = false;
                    self.bar.menu = None;
                    value.push_str(c)
                }
                _ => {}
            }
            return Ok(());
        }
        self.bar.menu = None;
        if let Some(b) = &mut self.book {
            let page = b.page;
            match key.as_ref() {
                K::Character("s" | "S") if self.mods.control_key() => {
                    return self.command(if self.mods.shift_key() { 2 } else { 1 });
                }
                K::Character("o" | "O") if self.mods.control_key() => return self.command(0),
                K::Named(N::PageUp) => return self.command(8 + page.saturating_sub(1)),
                K::Named(N::PageDown) => return self.command(8 + (page + 1).min(7)),
                K::Named(N::Escape) => b.selected = None,
                K::Character("z" | "Z" | "y" | "Y") if self.mods.control_key() => {}
                _ if b.selected.is_some() && self.mods.control_key() => return Ok(()),
                _ if b.selected.is_some() && !self.mods.control_key() => return Ok(()),
                _ => {}
            }
        }
        if key == K::Named(N::Escape) {
            self.editor.mode(Mode::Text);
            return Ok(());
        }
        let geometry = self.editor.tools.mode != Mode::Text || self.editor.tools.edge.is_some();
        if matches!(key.as_ref(), K::Character("g" | "G")) && (self.mods.control_key() || geometry)
        {
            if let Some(p) = self.pointer
                && self.editor.start_tool(self.view, p, true)?
            {
                self.bar.hide_frames = false;
                self.drag = false;
            } else {
                self.tool(Tool::Mode(Mode::Grab))?;
            }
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
                K::Character("0") => {
                    self.tool(Tool::Zoom(0))?;
                    Ok(())
                }
                _ => Ok(()),
            };
        }
        let nav = match key {
            K::Named(N::Tab) if self.book.is_some() => return self.editor.publication_tab(shift),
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
            _ => {
                return match text {
                    Some(s) if !s.is_empty() && !s.chars().any(char::is_control) => {
                        self.editor.edit(Command::Text(s))
                    }
                    _ => Ok(()),
                };
            }
        };
        self.editor.key(nav, shift)
    }
    fn cursor(&self) {
        if let Some((_, window)) = &self.display {
            let over = self
                .pointer
                .and_then(|p| self.editor.frame_at(self.view, p, false))
                .is_some();
            window.set_cursor(if self.bar.hover.is_some() {
                CursorIcon::Pointer
            } else if let Some(cursor) = self
                .pointer
                .and_then(|p| self.editor.tool_cursor(self.view, p))
            {
                cursor
            } else if !self.bar.hide_frames
                && !self.drag
                && let Some(grip) = self
                    .pointer
                    .and_then(|p| self.editor.grip_cursor(self.view, p))
            {
                grip
            } else if over || self.drag {
                CursorIcon::Text
            } else {
                CursorIcon::Default
            });
        }
    }
    fn lock_axis(&mut self, k: u8) {
        self.editor.tools.lock = if self.editor.tools.lock == k { 0 } else { k };
        self.preview_tool();
    }
    fn preview_tool(&mut self) {
        if let Some(at) = self.pointer {
            if self.mods.control_key()
                && self.editor.proxy.is_none()
                && self.editor.can_scale()
                && let Some(b) = &self.book
                && let Ok(proxy) = b.proxy(&self.editor)
            {
                self.editor.proxy = Some(Box::new(proxy));
            }
            self.editor.tools.bypass = self.mods.alt_key();
            self.editor.drag_gap(self.view, at.1);
            self.bar.message = self
                .editor
                .preview_resize(self.view, at)
                .err()
                .unwrap_or_default();
            if !self.bar.message.is_empty() {
                self.editor.tools.guides = [None, None];
            }
            self.refresh("Release or Enter to apply   |   Esc to cancel");
        }
    }
    fn input(&mut self, event: Event) -> Result<(), String> {
        let head = bar::header_height(self.book.is_some());
        if let Some(b) = &mut self.book
            && b.object_input(&mut self.editor, self.view, &event)?
        {
            self.refresh("Drag to move - bottom right to resize");
            return Ok(());
        }

        if self.editor.active_frame().is_some() || self.editor.tools.adjusting() {
            let mut finish = None;
            match &event {
                Event::Resized(_) | Event::Focused(false) | Event::CursorLeft { .. } => {
                    self.editor.finish_resize(false);
                    self.editor.finish_gap(false)?;
                    self.bar.message.clear();
                }
                Event::KeyboardInput { event, .. } => {
                    if !event.state.is_pressed() || event.repeat {
                        return Ok(());
                    }
                    match event.logical_key.as_ref() {
                        K::Named(N::Escape) => finish = Some(false),
                        K::Named(N::Enter) => finish = Some(true),
                        K::Character("x" | "X") => self.lock_axis(1),
                        K::Character("y" | "Y") => self.lock_axis(2),
                        _ => {}
                    }
                    if finish.is_none() {
                        return Ok(());
                    }
                }
                Event::ModifiersChanged(m) => {
                    self.mods = m.state();
                    self.preview_tool();
                    return Ok(());
                }
                Event::MouseWheel { .. } => return Ok(()),
                Event::MouseInput {
                    button: MouseButton::Right,
                    ..
                } => finish = Some(false),
                Event::MouseInput {
                    button: MouseButton::Left,
                    state,
                    ..
                } => {
                    if state.is_pressed() == self.editor.tools.modal {
                        finish = Some(true);
                    } else {
                        return Ok(());
                    }
                }
                Event::CursorMoved { position, .. } => {
                    self.pointer = Some((
                        position.x.floor() as i64,
                        position.y.floor() as i64 - i64::from(head),
                    ));
                    self.preview_tool();
                    return Ok(());
                }
                _ => {}
            }
            if let Some(commit) = finish {
                let previous = self.editor.gesture_origin();
                self.editor.finish_resize(commit);
                self.bar.message.clear();
                self.editor.finish_gap(commit)?;
                self.sync_page(previous)?;
                self.cursor();
                self.refresh(if commit {
                    "Ctrl+Z to undo"
                } else {
                    "Cancelled"
                });
                return Ok(());
            }
        }
        match event {
            Event::Resized(size) => {
                self.minimized = size.width == 0 || size.height <= head;
                self.view
                    .resize((size.width, size.height.saturating_sub(head)));
                self.drag = false;
                self.pointer = None;
                self.feedback.click = None;
            }
            Event::Focused(true) => {
                self.feedback.active = true;
            }
            Event::Focused(false) => {
                self.bar.menu = None;
                self.bar.hover = None;
                self.bar.field = None;
                self.feedback = Feedback::default();
                self.mods = ModifiersState::empty();
                self.drag = false;
                self.pointer = None;
            }
            Event::ModifiersChanged(m) => {
                self.mods = m.state();
                return Ok(());
            }
            Event::CursorLeft { .. } => {
                self.bar.hover = None;
                self.pointer = None;
                self.feedback.click = None;
                self.drag = false;
                if let Some((_, w)) = &self.display {
                    w.request_redraw();
                }
                return Ok(());
            }
            Event::CursorMoved { position, .. } => {
                let raw = (position.x.floor() as i64, position.y.floor() as i64);
                let at = (raw.0, raw.1 - i64::from(head));
                let hover = (at.1 < 0 || self.bar.menu.is_some()).then_some(raw);
                if self.bar.hover != hover {
                    self.bar.hover = hover;
                    if let Some((_, w)) = &self.display {
                        w.request_redraw();
                    }
                }
                if self
                    .pointer
                    .and_then(|p| self.editor.hover_frame(self.view, p, !self.bar.hide_frames))
                    != self
                        .editor
                        .hover_frame(self.view, at, !self.bar.hide_frames)
                    && let Some((_, w)) = &self.display
                {
                    w.request_redraw();
                }
                self.pointer = Some(at);
                self.cursor();
                if self.feedback.held.is_some_and(|q| near(at, q)) {
                    return Ok(());
                }
                self.feedback.held = None;
                if self.drag {
                    self.feedback.click = None;
                }
                if !self.drag || self.bar.menu.is_some() {
                    return Ok(());
                }
                if let Some(pixel) = self.view.pixel(at) {
                    self.editor.point(self.editor.drag_target(pixel), true)?;
                }
            }
            Event::MouseInput {
                button: MouseButton::Left,
                state,
                ..
            } => {
                self.drag = false;
                self.feedback.held = None;
                if !state.is_pressed() {
                    self.cursor();
                    return Ok(());
                }
                self.bar.message.clear();
                self.bar.report.clear();
                if self.bar.field.is_some() && self.bar.menu.is_none() {
                    self.finish_field()?;
                }
                if let Some(raw) = self.bar.hover {
                    self.feedback.click = None;
                    if self.book.is_some() && self.bar.menu.is_none() && raw.1 >= HEIGHT as i64 {
                        return self.strip_click(raw.0);
                    }
                    let tool = self.bar.click(&self.editor, self.view, raw)?;
                    if let Some(b) = &mut self.book
                        && b.selected.is_some()
                        && matches!(tool, Tool::Set(_) | Tool::Input(_))
                    {
                        return Err("Select a text frame first".into());
                    }
                    if raw.1 >= i64::from(HEIGHT) && self.bar.menu.is_none() {
                        self.bar.hover = None;
                    }
                    self.tool(tool)?;
                    if self.bar.menu.is_none() && raw.1 >= i64::from(HEIGHT) {
                        self.bar.hover = None;
                    }
                } else if let Some(p) = self.pointer.and_then(|p| self.view.pixel(p)) {
                    let pos = self.pointer.ok_or("missing pointer")?;
                    if let Some(b) = &mut self.book
                        && b.on_page(&mut self.editor, self.view, pos, p)?
                    {
                        self.refresh("Picture or shape selected");
                        return Ok(());
                    }
                    if let Some(b) = &self.book {
                        b.peers(&mut self.editor);
                    }
                    let count = self.feedback.count(Instant::now(), pos);
                    if !self.bar.hide_frames && !self.editor.tools.spacing() {
                        let edge = self.editor.edge_at(self.view, pos);
                        if count == 2
                            && let Some(hit) = edge
                        {
                            self.editor.tools.edge = Some(hit);
                            self.feedback.click = None;
                            self.refresh("Edge selected   |   G to move   |   Esc to clear");
                            return Ok(());
                        }
                        if self.editor.tools.edge.is_some() && self.editor.tools.edge != edge {
                            self.editor.tools.edge = None;
                        }
                    }
                    if self.editor.tools.mode != Mode::Text || self.editor.tools.edge.is_some() {
                        self.editor.start_tool(self.view, pos, false)?;
                        self.refresh("Drag to adjust   |   Esc cancels");
                        return Ok(());
                    }
                    if !self.bar.hide_frames && self.editor.start_resize(self.view, pos)? {
                        self.refresh("Drag to resize   |   Esc cancels");
                        return Ok(());
                    }
                    if !self.bar.hide_frames
                        && self.editor.edge_at(self.view, pos).is_some()
                        && self.editor.frame_at(self.view, pos, false).is_none()
                    {
                        return Ok(());
                    }
                    self.drag = self.editor.click(p, self.mods.shift_key(), count)?;
                    if !self.drag || self.mods.shift_key() {
                        self.feedback.click = None;
                    }
                    if self.drag {
                        self.feedback.held = Some(pos);
                    }
                }
            }
            Event::MouseWheel { delta, .. } => {
                if self.bar.hover.is_some() {
                    return Ok(());
                }
                self.feedback.click = None;
                let (dx, dy) = match delta {
                    MouseScrollDelta::LineDelta(x, y) => (f64::from(x) * 36., f64::from(y) * 36.),
                    MouseScrollDelta::PixelDelta(p) => (p.x, p.y),
                };
                if self.mods.control_key() {
                    if let Some(p) = self.pointer.filter(|&p| self.view.pixel(p).is_some()) {
                        let z = &mut self.feedback.scroll[2];
                        *z = (*z + dy).clamp(-360., 360.);
                        while z.abs() >= 36. {
                            self.view.zoom(p, *z > 0.);
                            *z -= 36. * z.signum();
                        }
                    }
                } else {
                    let [x, y, _] = &mut self.feedback.scroll;
                    *x += dx;
                    if self.mods.shift_key() {
                        *x += dy
                    } else {
                        *y += dy
                    }
                    self.view.pan(*x as i64, *y as i64);
                    *x = x.fract();
                    *y = y.fract();
                }
            }
            Event::KeyboardInput {
                event,
                is_synthetic: false,
                ..
            } if event.state.is_pressed() => {
                self.feedback.click = None;
                self.bar.message.clear();
                self.bar.report.clear();
                self.press(event.logical_key, event.text.as_deref())?;
                if self.bar.menu.is_none() && self.pointer.is_some_and(|(_, y)| y >= 0) {
                    self.bar.hover = None;
                }
            }
            _ => return Ok(()),
        }
        self.cursor();
        self.feedback.blink = Some(Instant::now());
        self.refresh(if self.bar.field.is_some() {
            "Type a value and press Enter   |   Esc cancels"
        } else if !self.feedback.active {
            "Inactive"
        } else if self.book.is_some() && self.editor.at_continuation()?{
            "Continued paragraph. First indent applies on the previous page. Ctrl+Tab inserts a literal tab."
        } else if self.book.is_some() && self.editor.collapsed(){
            "Tab indents a paragraph start   |   Ctrl+Tab inserts a tab"
        } else if self.editor.collapsed() {
            "Tab inserts a tab   |   F8 frames"
        } else {
            "Selection   |   Type to replace"
        });
        Ok(())
    }
}
impl ApplicationHandler for App<'_> {
    fn about_to_wait(&mut self, el: &ActiveEventLoop) {
        if (self.feedback.active || self.smoke.is_some())
            && self.editor.collapsed()
            && !self.drag
            && !self.minimized
            && self.view.size.0 > 0
            && self.view.size.1 > 0
        {
            let now = Instant::now();
            let start = *self.feedback.blink.get_or_insert(now);
            let delay =
                BLINK.as_millis() - now.duration_since(start).as_millis() % BLINK.as_millis();
            el.set_control_flow(ControlFlow::WaitUntil(
                now + Duration::from_millis(delay as u64),
            ));
        } else {
            el.set_control_flow(ControlFlow::Wait)
        }
    }
    fn new_events(&mut self, _: &ActiveEventLoop, cause: winit::event::StartCause) {
        if matches!(cause, winit::event::StartCause::ResumeTimeReached { .. })
            && let Some((_, w)) = &self.display
        {
            w.request_redraw();
        }
    }
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.display.is_none()
            && let Err(e) = self.open(el)
        {
            self.error = Some(e);
            el.exit();
        }
    }
    fn window_event(&mut self, el: &ActiveEventLoop, id: WindowId, event: Event) {
        if self.display.as_ref().is_none_or(|(_, w)| w.id() != id) {
            return;
        }
        match event {
            Event::CloseRequested => match self
                .book
                .as_mut()
                .map_or(Ok(true), |b| b.close(&self.editor))
            {
                Ok(true) => el.exit(),
                Ok(false) => {}
                Err(err) => self.refresh(&err),
            },
            Event::RedrawRequested => {
                if let Err(e) = self.paint(el) {
                    self.error = Some(e);
                    el.exit();
                }
            }
            _ if self.smoke.is_some() => {}
            other => {
                if let Err(e) = self.input(other) {
                    self.bar.message = if e.contains("Overset") {
                        "Not enough room. Reduce the size or spacing, or shorten the text.".into()
                    } else {
                        format!("Change declined: {e}")
                    };
                    self.refresh("Change declined")
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use winit::event::{DeviceId, ElementState};
    #[test]
    fn routed_events() -> Result<(), String> {
        let cap = capture()?;
        let mut a = App {
            book: None,
            editor: editor::sample(&cap)?,
            display: None,
            view: View::fit((1120, 640)),
            bar: Bar::default(),
            mods: ModifiersState::empty(),
            pointer: None,
            minimized: false,
            drag: false,
            feedback: Feedback::default(),
            error: None,
            original: None,
            smoke: None,
        };
        let mouse = |x, y| Event::CursorMoved {
            device_id: DeviceId::dummy(),
            position: winit::dpi::PhysicalPosition::new(x, y),
        };
        let button = |state| Event::MouseInput {
            device_id: DeviceId::dummy(),
            state,
            button: MouseButton::Left,
        };
        let click = |a: &mut App<'_>, x, y| -> Result<(), String> {
            a.input(mouse(x, y))?;
            a.input(button(ElementState::Pressed))?;
            a.input(button(ElementState::Released))
        };
        click(&mut a, 270., 125.)?;
        assert_eq!(a.editor.tools.mode, Mode::Gap);
        let original = a.editor.image()?;
        let (x, y) = a.view.screen(230, 194);
        let y = (y + i64::from(HEIGHT)) as f64;
        a.input(mouse(x as f64, y))?;
        a.input(button(ElementState::Pressed))?;
        assert!(a.editor.tools.adjusting());
        a.input(mouse(x as f64, y + 6.))?;
        a.input(button(ElementState::Released))?;
        assert_ne!(original, a.editor.image()?);
        a.editor.history(false)?;
        assert_eq!(original, a.editor.image()?);
        click(&mut a, 42., 125.)?;
        let (ex, ey) = a.view.screen(384, 240);
        let ey = (ey + i64::from(HEIGHT)) as f64;
        click(&mut a, ex as f64, ey)?;
        click(&mut a, ex as f64, ey)?;
        assert_eq!(a.editor.tools.edge, Some((1, (1, 0))));
        a.press(K::Character("g".into()), Some("g"))?;
        assert!(a.editor.tools.modal);
        a.input(mouse(ex as f64 - 24., ey + 20.))?;
        a.input(button(ElementState::Pressed))?;
        a.input(button(ElementState::Released))?;
        assert_eq!(
            a.editor.frame_at(a.view, a.view.screen(370, 220), false),
            None
        );
        a.editor.history(false)?;
        a.press(K::Named(N::Escape), None)?;
        let (gx, gy) = a.view.screen(384, 437);
        let gy = (gy + i64::from(HEIGHT)) as f64;
        a.input(mouse(gx as f64, gy))?;
        a.input(button(ElementState::Pressed))?;
        assert_eq!(a.editor.active_frame(), Some(1));
        a.input(mouse(gx as f64 - 30., gy + 12.))?;
        a.input(button(ElementState::Released))?;
        assert_eq!(a.editor.active_frame(), None);
        assert_eq!(
            a.editor.frame_at(a.view, a.view.screen(370, 180), false),
            None
        );
        a.editor.history(false)?;
        assert_eq!(
            a.editor.frame_at(a.view, a.view.screen(370, 180), false),
            Some(1)
        );
        click(&mut a, 900., 86.)?;
        assert!(a.bar.hide_frames);
        a.press(K::Named(N::F8), None)?;
        assert!(!a.bar.hide_frames);
        a.editor.point((48, 175), false)?;
        let unindented = a.editor.image()?;
        a.press(K::Named(N::Tab), Some("\t"))?;
        assert_ne!(a.editor.image()?, unindented);
        assert_eq!(a.editor.state()?.1.first.unwrap().count(), 0);
        a.mods = ModifiersState::SHIFT;
        a.press(K::Named(N::Tab), None)?;
        assert_eq!(a.editor.image()?, unindented);
        assert_eq!(a.editor.state()?.1.first.unwrap().count(), 0);
        a.mods = ModifiersState::empty();
        a.editor.click((56, 175), false, 2)?;
        let before = a.editor.image()?;
        click(&mut a, 510., 24.)?;
        assert_eq!(a.editor.state()?.0.flags, 1);
        click(&mut a, 213., 24.)?;
        click(&mut a, 233., 119.)?;
        assert_eq!(a.editor.state()?.0.family, 2);
        click(&mut a, 425., 24.)?;
        a.press(K::Character("2".into()), Some("2"))?;
        a.press(K::Character("3".into()), Some("3"))?;
        a.press(K::Named(N::Enter), None)?;
        assert_eq!(a.editor.state()?.0.size, 23);
        click(&mut a, 702., 23.)?;
        click(&mut a, 702., 155.)?;
        assert_eq!(a.editor.state()?.0.color, 3);
        click(&mut a, 1001., 78.)?;
        click(&mut a, 1001., 150.)?;
        assert_eq!(
            a.editor.state()?.1.composition,
            verity_door::story::Composition::Balanced
        );
        assert!(a.bar.report.contains("Applied to 1 paragraph"));
        a.mods = ModifiersState::CONTROL;
        a.press(K::Character("k".into()), Some("k"))?;
        assert_eq!(
            a.editor.state()?.1.composition,
            verity_door::story::Composition::KnuthPlass
        );
        a.mods = ModifiersState::empty();
        for _ in 0..6 {
            click(&mut a, 119., 22.)?
        }
        assert!(before == a.editor.image()?);
        a.editor.format(Format::First(18))?;
        for key in [N::Delete, N::Backspace] {
            click(&mut a, 310., 86.)?;
            assert!(a.bar.selected);
            a.press(K::Named(key), None)?;
            if key == N::Delete {
                a.press(K::Named(N::Enter), None)?;
            } else {
                click(&mut a, 930., 82.)?;
            }
            assert_eq!(a.editor.state()?.1.first.unwrap().count(), 0);
            a.editor.history(false)?;
            assert_eq!(a.editor.state()?.1.first.unwrap().count(), 18);
        }
        click(&mut a, 832., 83.)?;
        assert_eq!(a.editor.state()?.1.first.unwrap().count(), 0);
        a.editor.point((251, 82), false)?;
        let original = a.editor.image()?;
        a.input(mouse(304., 373.))?;
        a.input(button(ElementState::Pressed))?;
        assert!(a.drag);
        a.input(mouse(340., 405.))?;
        a.input(button(ElementState::Released))?;
        assert!(!a.drag);
        let marked = a.editor.image()?;
        assert_ne!(marked, original);
        a.press(K::Character("a".into()), Some("a"))?;
        let typed = a.editor.image()?;
        assert_ne!(typed, marked);
        a.mods = ModifiersState::CONTROL;
        a.press(K::Character("z".into()), Some("z"))?;
        assert_eq!(a.editor.image()?, marked);
        a.press(K::Character("y".into()), Some("y"))?;
        assert_eq!(a.editor.image()?, typed);
        a.input(button(ElementState::Pressed))?;
        a.input(Event::Focused(false))?;
        assert!(!a.drag && a.pointer.is_none() && a.mods.is_empty());
        a.input(Event::Resized(PhysicalSize::new(0, 0)))?;
        assert!(a.minimized);
        a.input(Event::Resized(PhysicalSize::new(1800, 1000)))?;
        assert_eq!(a.view.scale, 100);
        assert!(!a.minimized);
        Ok(())
    }

    #[test]
    fn multiple_click_thresholds() {
        let mut f = Feedback::default();
        let t = Instant::now();
        for (ms, x, n) in [
            (0, 0, 1),
            (230, 2, 2),
            (400, 2, 3),
            (500, 2, 1),
            (600, 10, 1),
            (1100, 10, 1),
        ] {
            assert_eq!(f.count(t + Duration::from_millis(ms), (x, 0)), n);
        }
    }
}
mod book;
