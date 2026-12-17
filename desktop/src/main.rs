//! Verity magazine editor based on the C11-N Windows trial.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![forbid(unsafe_code)]
mod bar;
mod display;
mod editor;
use bar::{Action as Tool, Bar, HEIGHT};
use editor::{Format, Mode};
mod font;
mod view;
use softbuffer::{Context, Surface};
use std::time::{Duration, Instant};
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
fn proof_key(n: usize, key: K) -> Option<usize> {
    match key {
        K::Named(N::Escape) => None,
        K::Character(c) if c.eq_ignore_ascii_case("w") => None,
        K::Named(N::ArrowLeft | N::PageUp) => Some(n.saturating_sub(1)),
        K::Named(N::ArrowRight | N::PageDown) => Some((n + 1).min(7)),
        _ => Some(n),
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
        "/../crates/door/tests/fixtures/shared.bin"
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
            (app.view, &mut pixels[1120 * HEIGHT as usize..]),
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
            (app.view, &mut pixels[1120 * HEIGHT as usize..]),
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
        if std::env::args().any(|s| s == "--studio-smoke") {
            app.smoke = Some(0);
        }
        let path = std::env::args_os()
            .nth(1)
            .map(std::path::PathBuf::from)
            .filter(|p| p.is_file());
        let (b, e) = match book::Book::load(&cap, path) {
            Ok(pair) => pair,
            Err(msg) if std::env::args().any(|s| s.starts_with("--check=")) => return Err(msg),
            Err(msg) => {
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
    if app.smoke.is_none() {
        app.load_workspace();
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
        if let Some(book) = &self.book {
            self.view = book.fitted((
                sz.width,
                sz.height.saturating_sub(bar::MAGAZINE_HEIGHT + bar::FOOT),
            ));
        }
        self.display = Some((surface, window));
        self.refresh("Ctrl+K commands   |   Ctrl+wheel zoom");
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
                "Verity Studio   |   {title}   |   {}%   |   {note}",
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
        let height = body + head + bar::footer(self.book.is_some());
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
        let hover = self
            .pointer
            .filter(|_| {
                !self.drag
                    && self.feedback.active
                    && self.bar.menu.is_none()
                    && self.bar.field.is_none()
            })
            .and_then(|p| display_editor.hover_frame(self.view, p, !self.bar.hide_frames));
        if let Some(b) = &self.book {
            b.workspace(
                (display_editor, &self.bar),
                (self.view, &mut buffer),
                (self.feedback.active || self.smoke.is_some(), caret, hover),
            )?;
        } else {
            let page = &mut buffer[width as usize * HEIGHT as usize..];
            self.editor.paint(
                (self.view, page),
                self.feedback.active || self.smoke.is_some(),
                caret,
            )?;
            display_editor.guides((self.view, page), !self.bar.hide_frames, hover);
            self.bar.paint(display_editor, self.view, &mut buffer)?;
        }
        let image = if self.smoke.is_some() {
            buffer.to_vec()
        } else {
            Vec::new()
        };
        buffer.present().map_err(|e| e.to_string())?;
        if self.smoke.is_some() {
            self.smoke_step(image, caret, el)?;
        }
        Ok(())
    }
    fn smoke_step(
        &mut self,
        image: Vec<u32>,
        caret: bool,
        el: &ActiveEventLoop,
    ) -> Result<(), String> {
        let Some(step) = &mut self.smoke else {
            return Ok(());
        };
        if (*step == 1 && caret) || (*step == 2 && !caret) {
            return Ok(());
        }
        *step += 1;
        match *step {
            2 if self.original.as_ref() == Some(&image) => {
                return Err("Caret did not disappear".into());
            }
            3 if self.original.as_ref() != Some(&image) => {
                return Err("Blink restoration differs".into());
            }
            4 if self.original.as_ref() == Some(&image) => return Err("No visible change".into()),
            1 => {
                self.original = Some(image);
                self.feedback.blink = Some(Instant::now());
                return Ok(());
            }
            2 => return Ok(()),
            3 if self.book.is_some() => self.bar.proof = Some(1),
            4 if self.book.is_some() => self.bar.proof = None,
            3 => self.editor.tab(false)?,
            4 => {
                self.editor.history(false)?;
            }
            _ if self.original.as_ref() != Some(&image) => return Err("Undo pixels differ".into()),
            _ => {
                el.exit();
                return Ok(());
            }
        }
        if let Some((_, w)) = &self.display {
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
            Tool::Mode(m) => self.set_mode(m),
            Tool::Snap(bit) => self.editor.tools.disabled ^= bit,
            Tool::Undo => self.history(false)?,
            Tool::Redo => self.history(true)?,
            Tool::Zoom(0) => self.fit_page()?,
            Tool::Zoom(n) => self.canvas_zoom(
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
    fn set_mode(&mut self, m: Mode) {
        if let Some(b) = &mut self.book {
            b.leave_select();
            b.selected = None;
        }
        self.editor.mode(m);
        if m != Mode::Text {
            self.bar.hide_frames = false;
        }
    }
    fn fit_page(&mut self) -> Result<(), String> {
        self.activate_center()?;
        self.view = if let Some(book) = &self.book {
            book.fitted(self.view.size)
        } else {
            View::fit(self.view.size)
        };
        Ok(())
    }
    fn finish_field(&mut self) -> Result<(), String> {
        let previous = self.editor.slot_index();
        let Some((id, value)) = &self.bar.field else {
            return Ok(());
        };
        if !self.bar.selected {
            self.editor.format(parse_field(id, value)?)?;
        }
        self.bar.field = None;
        self.bar.menu = None;
        self.sync_page(previous)
    }
    fn press(&mut self, key: K, text: Option<&str>) -> Result<(), String> {
        let previous = self.editor.slot_index();
        if let Some(n) = self.bar.proof {
            self.bar.proof = match (&self.book, key.as_ref()) {
                (Some(b), K::Named(N::ArrowLeft | N::PageUp)) => Some(b.step_from(n, false)),
                (Some(b), K::Named(N::ArrowRight | N::PageDown)) => Some(b.step_from(n, true)),
                _ => proof_key(n, key),
            };
            return Ok(());
        }
        if !matches!(key.as_ref(), K::Character("s"|"S"|"o"|"O") if self.mods.control_key())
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
        if self.transforming() && self.transform_key(&key, text)? {
            return Ok(());
        }
        self.dispatch_key(key, text)?;
        self.sync_page(previous)
    }
    fn sync_page(&mut self, previous: usize) -> Result<(), String> {
        if let Some(b) = &mut self.book {
            b.publish(&self.editor)?;
        }
        if let Some(page) = self.book.as_ref().and_then(|b| b.parent_if_hidden()) {
            return self.visit(page);
        }
        if self.editor.slot_index() == previous {
            return Ok(());
        }
        if let Some(b) = &mut self.book
            && b.selected.is_none()
            && self.editor.active_frame().is_none()
        {
            let previous_page = b.page;
            b.follow(&mut self.editor)?;
            b.follow_view(&mut self.view, previous_page);
        }
        Ok(())
    }
    fn dispatch_key(&mut self, key: K, text: Option<&str>) -> Result<(), String> {
        if self.bar.field.is_some() {
            return self.field_key(key);
        }
        self.bar.menu = None;
        if let Some(book) = self.book.as_ref() {
            let selected = self.book.as_ref().is_some_and(|b| b.selected.is_some());
            let save = 1 + usize::from(self.mods.shift_key());
            match key.as_ref() {
                K::Character("s" | "S") if self.mods.control_key() => return self.command(save),
                K::Character("o" | "O") if self.mods.control_key() => return self.command(0),
                K::Named(N::PageUp) => return self.visit(book.step_page(false)),
                K::Named(N::PageDown) => return self.visit(book.step_page(true)),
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
    fn indent(&mut self, reverse: bool) -> Result<(), String> {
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
        match key.as_ref() {
            K::Named(N::Enter | N::Tab) => return self.finish_field(),
            K::Character("a" | "A") if self.mods.control_key() => self.bar.selected = true,
            K::Named(N::Escape) => {
                self.bar.menu = None;
                self.bar.field = None;
            }
            K::Named(N::Backspace | N::Delete)
                if self.bar.selected || key == K::Named(N::Delete) =>
            {
                value.clear();
                self.bar.selected = false;
                self.bar.menu = None;
            }
            K::Named(N::Backspace) => {
                value.pop();
                self.bar.menu = None;
            }
            K::Character(c)
                if value.len() < 5
                    && c.chars()
                        .all(|c| c.is_ascii_digit() || c == '-' || c == '.') =>
            {
                let start = usize::from(!self.bar.selected) * value.len();
                value.truncate(start);
                self.bar.selected = false;
                self.bar.menu = None;
                value.push_str(c)
            }
            _ => {}
        }
        Ok(())
    }
    fn cursor(&self) {
        let Some((_, window)) = &self.display else {
            return;
        };
        let over = self
            .pointer
            .and_then(|p| self.editor.frame_at(self.view, p, false))
            .is_some();
        window.set_cursor(if self.bar.hover.is_some() {
            CursorIcon::Pointer
        } else if self.bar.proof.is_some() {
            CursorIcon::Default
        } else if self.transforming() {
            CursorIcon::Crosshair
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
    fn lock_axis(&mut self, k: u8) {
        self.editor.tools.lock = if self.editor.tools.lock == k { 0 } else { k };
        self.preview_tool();
    }
    fn guide_pointer(&self, p: (i64, i64)) -> (i64, i64) {
        self.book
            .as_ref()
            .map_or(p, |b| b.guide_point(self.view, p, true))
    }
    fn preview_tool(&mut self) {
        let Some(at) = self.pointer else { return };
        if self.mods.control_key()
            && self.editor.proxy.is_none()
            && self.editor.can_scale()
            && let Some(b) = &self.book
            && let Ok(proxy) = b.proxy(&self.editor)
        {
            self.editor.proxy = Some(Box::new(proxy));
        }
        self.editor.tools.bypass = self.mods.alt_key();
        self.editor.drag_gap(self.view, self.guide_pointer(at).1);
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
    fn input(&mut self, event: Event) -> Result<(), String> {
        self.route_input(event)?;
        if let Some(b) = &mut self.book {
            b.publish(&self.editor)?;
        }
        Ok(())
    }
    fn route_input(&mut self, event: Event) -> Result<(), String> {
        let head = bar::header_height(self.book.is_some());
        if self.rotation_event(&event)? || self.dock_event(&event)? || self.context_event(&event)? {
            return Ok(());
        }
        if self.transform_event(&event)? {
            return Ok(());
        }
        if let Some(b) = &mut self.book
            && b.object_input(&mut self.editor, self.view, &event)?
        {
            self.refresh("Drag to move - bottom right to resize");
            return Ok(());
        }
        if (self.editor.active_frame().is_some() || self.editor.tools.adjusting())
            && self.gesture_event(&event, head)?
        {
            return Ok(());
        }
        match event {
            Event::Resized(size) => {
                let head = head + bar::footer(self.book.is_some());
                self.minimized = size.width == 0 || size.height <= head;
                self.canvas_resize((size.width, size.height.saturating_sub(head)));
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
                self.redraw();
                return Ok(());
            }
            Event::CursorMoved { position, .. } => {
                let raw = (position.x.floor() as i64, position.y.floor() as i64);
                return self
                    .pointer_moved(raw, head)
                    .and_then(|update| self.complete_input(update));
            }
            Event::MouseInput {
                button: MouseButton::Left,
                state,
                ..
            } => {
                return self
                    .press_pointer(state.is_pressed())
                    .and_then(|update| self.complete_input(update));
            }
            Event::MouseWheel { .. } if self.bar.hover.is_some() => return Ok(()),
            Event::MouseWheel { delta, .. } => {
                self.wheel(delta);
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
                self.clear_hover();
            }
            _ => return Ok(()),
        }
        self.complete_input(true)
    }
    fn complete_input(&mut self, update: bool) -> Result<(), String> {
        if !update {
            return Ok(());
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
            "Tab indents   |   Shift+Tab outdents   |   Ctrl+Tab inserts a tab"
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
            Event::RedrawRequested => self.redraw_event(el),
            _ if self.smoke.is_some() => {}
            other => self.input_event(other),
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
        click(&mut a, 310., 86.)?;
        assert!(a.bar.selected);
        a.press(K::Named(N::Delete), None)?;
        a.press(K::Named(N::Enter), None)?;
        assert_eq!(a.editor.state()?.1.first.unwrap().count(), 0);
        a.editor.history(false)?;
        assert_eq!(a.editor.state()?.1.first.unwrap().count(), 18);
        click(&mut a, 310., 86.)?;
        assert!(a.bar.selected);
        a.press(K::Named(N::Backspace), None)?;
        click(&mut a, 930., 82.)?;
        assert_eq!(a.editor.state()?.1.first.unwrap().count(), 0);
        a.editor.history(false)?;
        assert_eq!(a.editor.state()?.1.first.unwrap().count(), 18);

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
fn parse_field(id: &u8, value: &str) -> Result<Format, String> {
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
    Ok(cmd)
}
impl App<'_> {
    fn redraw(&self) {
        if let Some((_, w)) = &self.display {
            w.request_redraw();
        }
    }
    fn clear_hover(&mut self) {
        if self.bar.menu.is_none()
            && self
                .pointer
                .is_some_and(|(_, y)| (0..i64::from(self.view.size.1)).contains(&y))
        {
            self.bar.hover = None;
        }
    }
    fn redraw_event(&mut self, el: &ActiveEventLoop) {
        if let Err(e) = self.paint(el) {
            self.error = Some(e);
            el.exit();
        }
    }
    fn input_event(&mut self, other: Event) {
        let Err(e) = self.input(other) else { return };
        self.bar.message = if e.contains("Overset") {
            "Not enough room. Reduce the size or spacing, or shorten the text.".into()
        } else {
            format!("Change declined: {e}")
        };
        self.refresh("Change declined")
    }
    fn wheel(&mut self, delta: MouseScrollDelta) {
        if self.bar.proof.is_some() {
            return;
        }
        self.feedback.click = None;
        let (dx, dy) = match delta {
            MouseScrollDelta::LineDelta(x, y) => (f64::from(x) * 36., f64::from(y) * 36.),
            MouseScrollDelta::PixelDelta(p) => (p.x, p.y),
        };
        if self.mods.control_key() {
            self.zoom_scroll(dy)
        } else {
            let [x, y, _] = &mut self.feedback.scroll;
            *x += dx;
            *x += f64::from(self.mods.shift_key()) * dy;
            *y += f64::from(!self.mods.shift_key()) * dy;
            let movement = (*x as i64, *y as i64);
            *x = x.fract();
            *y = y.fract();
            self.canvas_pan(movement);
        }
    }
    fn zoom_scroll(&mut self, dy: f64) {
        let Some(p) = self.pointer.filter(|&p| self.on_sheet(p)) else {
            return;
        };
        let mut z = (self.feedback.scroll[2] + dy).clamp(-360., 360.);
        while z.abs() >= 36. {
            self.canvas_zoom(p, z > 0.);
            z -= 36. * z.signum();
        }
        self.feedback.scroll[2] = z;
    }
    fn pointer_moved(&mut self, raw: (i64, i64), head: u32) -> Result<bool, String> {
        let at = (raw.0, raw.1 - i64::from(head));
        let hover = (at.1 < 0
            || self.bar.menu.is_some()
            || (self.book.is_some() && at.1 >= i64::from(self.view.size.1)))
        .then_some(raw);
        if self.bar.hover != hover {
            self.bar.hover = hover;
            self.redraw();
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
            return Ok(false);
        }
        self.feedback.held = None;
        if self.drag {
            self.feedback.click = None;
        }
        if !self.drag || self.bar.menu.is_some() {
            return Ok(false);
        }
        if let Some(pixel) = self.view.pixel(at) {
            let pixel = self
                .book
                .as_ref()
                .and_then(|b| b.local_pixel(pixel))
                .unwrap_or(pixel);
            self.editor.point(self.editor.drag_target(pixel), true)?;
        }
        Ok(true)
    }
    fn press_pointer(&mut self, pressed: bool) -> Result<bool, String> {
        self.drag = false;
        self.feedback.held = None;
        if !pressed {
            self.cursor();
            return Ok(false);
        }
        self.bar.message.clear();
        self.bar.report.clear();
        if self.bar.proof.is_some() {
            return self.proof_click();
        }
        self.finish_transform_field()?;
        if self.bar.field.is_some() && self.bar.menu.is_none() {
            self.finish_field()?;
        }
        if self.bar.hover.is_none() && self.bar.menu.is_none() && self.studio_click()? {
            return Ok(false);
        }
        if let Some(raw) = self.bar.hover {
            return self.press_bar(raw);
        }
        if self.mods.control_key() && self.edit_link()? {
            return Ok(true);
        }
        if self.transforming() {
            self.selection_click(self.pointer.ok_or("Missing pointer")?);
            return Ok(true);
        }
        if let Some(pos) = self.pointer {
            self.activate_sheet(pos)?;
        }
        if self.editor.tools.spacing()
            && let Some(pos) = self.pointer
            && self
                .editor
                .start_tool(self.view, self.guide_pointer(pos), false)?
        {
            self.refresh("Drag to adjust   |   Esc cancels");
            return Ok(false);
        }
        if self.empty_drag() {
            return Ok(false);
        }
        let Some(p) = self.pointer.and_then(|p| self.view.pixel(p)) else {
            return Ok(true);
        };
        let pos = self.pointer.ok_or("missing pointer")?;
        if let Some(b) = &mut self.book
            && b.on_page(&mut self.editor, self.view, (pos, p))?
        {
            self.refresh("Picture or shape selected");
            return Ok(false);
        }
        if self.book.as_ref().is_some_and(book::Book::content_copy) {
            self.inspect_copy()?;
            return Ok(false);
        }
        if let Some(b) = &self.book {
            b.peers(&mut self.editor);
        }
        let count = self.feedback.count(Instant::now(), pos);
        if let Some(q) = self.book.as_ref().and_then(|b| b.local_pixel(p)) {
            self.drag = self.editor.click(q, self.mods.shift_key(), count)?;
            return Ok(true);
        }
        if self.select_edge(pos, count) {
            return Ok(false);
        }
        if self.editor.tools.mode != Mode::Text || self.editor.tools.edge.is_some() {
            self.editor.start_tool(self.view, pos, false)?;
            self.refresh("Drag to adjust   |   Esc cancels");
            return Ok(false);
        }
        if !self.bar.hide_frames && self.editor.start_resize(self.view, pos)? {
            self.refresh("Drag to resize   |   Esc cancels");
            return Ok(false);
        }
        if !self.bar.hide_frames
            && self.editor.edge_at(self.view, pos).is_some()
            && self.editor.frame_at(self.view, pos, false).is_none()
        {
            return Ok(false);
        }
        self.drag = self.editor.click(p, self.mods.shift_key(), count)?;
        if !self.drag || self.mods.shift_key() {
            self.feedback.click = None;
        }
        if self.drag {
            self.feedback.held = Some(pos);
        }
        Ok(true)
    }
    fn select_edge(&mut self, pos: (i64, i64), count: u8) -> bool {
        if self.bar.hide_frames || self.editor.tools.spacing() {
            return false;
        }
        let edge = self.editor.edge_at(self.view, pos);
        if count == 2
            && let Some(hit) = edge
        {
            self.editor.tools.edge = Some(hit);
            self.feedback.click = None;
            self.refresh("Edge selected   |   G to move   |   Esc to clear");
            return true;
        }
        if self.editor.tools.edge.is_some() && self.editor.tools.edge != edge {
            self.editor.tools.edge = None;
        }
        false
    }
    fn press_bar(&mut self, raw: (i64, i64)) -> Result<bool, String> {
        self.feedback.click = None;
        if self.book.is_some() && self.bar.menu.is_none() && self.chrome_click(raw)? {
            return Ok(true);
        }
        let raw = (
            raw.0,
            raw.1 - i64::from(self.book.is_some()) * i64::from(bar::STRIP),
        );
        let tool = self.bar.click(&self.editor, self.view, raw)?;
        if let Some(b) = &mut self.book
            && b.selected.is_some()
            && matches!(tool, Tool::Set(_) | Tool::Input(_))
        {
            return Err("Select a text frame first".into());
        }
        self.tool(tool)?;
        self.clear_hover();
        Ok(true)
    }
    fn gesture_event(&mut self, event: &Event, head: u32) -> Result<bool, String> {
        let finish = match event {
            Event::Resized(_) | Event::Focused(false) | Event::CursorLeft { .. } => {
                self.editor.finish_resize(false);
                self.editor.finish_gap(false)?;
                self.bar.message.clear();
                return Ok(false);
            }
            Event::KeyboardInput { event, .. } => self.gesture_key(event),
            Event::ModifiersChanged(m) => {
                self.mods = m.state();
                self.preview_tool();
                return Ok(true);
            }
            Event::MouseWheel { .. } => return Ok(true),
            Event::MouseInput {
                button: MouseButton::Right,
                ..
            } => Some(false),
            Event::MouseInput {
                button: MouseButton::Left,
                state,
                ..
            } => (state.is_pressed() == self.editor.tools.modal).then_some(true),
            Event::CursorMoved { position, .. } => {
                self.pointer = Some((
                    position.x.floor() as i64,
                    position.y.floor() as i64 - i64::from(head),
                ));
                self.preview_tool();
                return Ok(true);
            }
            _ => return Ok(false),
        };
        let Some(commit) = finish else {
            return Ok(true);
        };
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
        Ok(true)
    }
    fn gesture_key(&mut self, event: &winit::event::KeyEvent) -> Option<bool> {
        let mut finish = None;
        if !event.state.is_pressed() || event.repeat {
            return None;
        }
        match event.logical_key.as_ref() {
            K::Named(N::Escape) => finish = Some(false),
            K::Named(N::Enter) => finish = Some(true),
            K::Character("x" | "X") => self.lock_axis(1),
            K::Character("y" | "Y") => self.lock_axis(2),
            _ => {}
        }
        finish
    }
}
