//! Verity magazine editor based on the C11-N Windows trial.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![forbid(unsafe_code)]
mod bar;
mod display;
mod editor;
use bar::{Action as Tool, Bar, HEIGHT};
use editor::{Format, Mode};
mod font;
mod keyboard;
mod paper;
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
    if let Some(result) = book::detail::command()
        .or_else(book::publication::command)
        .or_else(book::caption_command)
        .or_else(book::package_command)
    {
        return result;
    }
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
            Event::CloseRequested if self.book.as_ref().is_some_and(|b| b.pending_docket()) => {
                self.bar.message = "Apply the Docket edit or press Escape before closing".into();
                self.redraw();
            }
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
mod book;

mod input;
mod pointer;
mod window;
#[cfg(test)]
mod window_tests;
