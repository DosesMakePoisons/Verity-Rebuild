//! Verity magazine editor based on the C11-N Windows trial.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![forbid(unsafe_code)]
mod bar;
mod display;
mod editing;
mod editor;
use bar::{Action as Tool, Bar, HEIGHT};
use editor::{Format, Hover, Mode};
mod font;
mod keyboard;
mod launch;
mod paper;
mod preview;
mod publication_format;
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
    visit_release: bool,
    visit_click: Option<(Instant, (i64, i64))>,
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
    docks: book::Workspace,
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
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let Some(mut app) = launch::start(&cap, &args)? else {
        return Ok(());
    };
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
impl App<'_> {
    fn window_close(&mut self) -> bool {
        match self.book.as_mut().map_or(Ok(true), |b| {
            let captured = self.drag
                || self.docks.dragging()
                || self.bar.field.is_some()
                || !self.bar.preedit.is_empty();
            b.close_window(&mut self.editor, captured)
        }) {
            Ok(exit) => exit,
            Err(err) => {
                self.bar.message.clone_from(&err);
                self.refresh(&err);
                false
            }
        }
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
            Event::CloseRequested if self.window_close() => el.exit(),
            Event::CloseRequested => {}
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
