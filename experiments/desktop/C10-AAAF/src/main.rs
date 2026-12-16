//! Isolated Windows windowing trial. No save path.
#![forbid(unsafe_code)]
mod editor;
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
    editor: editor::Editor<'a>,
    display: Option<(Display, Rc<Window>)>,
    view: View,
    mods: ModifiersState,
    pointer: Option<(i64, i64)>,
    minimized: bool,
    drag: bool,
    feedback: Feedback,
    error: Option<String>,
    original: Option<verity_window::Image>,
    smoke: Option<u8>,
}
fn capture() -> Result<verity_door::Capture, String> {
    verity_door::Capture::open(std::path::Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../crates/door/tests/fixtures/shared.bin"
    )))
    .map_err(|e| format!("{e:?}"))
}
fn main() -> Result<(), String> {
    let cap = capture()?;
    let mut app = App {
        editor: editor::sample(&cap)?,
        display: None,
        view: View::fit((1024, 600)),
        mods: ModifiersState::empty(),
        pointer: None,
        minimized: false,
        drag: false,
        feedback: Feedback::default(),
        error: None,
        original: None,
        smoke: std::env::args().any(|a| a == "--smoke").then_some(0),
    };
    let event_loop = EventLoop::new().map_err(|e| e.to_string())?;
    event_loop.run_app(&mut app).map_err(|e| e.to_string())?;
    if let Some(e) = app.error {
        return Err(e);
    }
    if let Some(step) = app.smoke {
        if step != 5 {
            return Err("Native smoke interrupted".into());
        }
        println!("C10 native frames presented: 5");
    }
    Ok(())
}

impl App<'_> {
    fn open(&mut self, el: &ActiveEventLoop) -> Result<(), String> {
        let window = Rc::new(
            el.create_window(
                Window::default_attributes()
                    .with_title("Verity | C10")
                    .with_inner_size(PhysicalSize::new(1024, 600))
                    .with_min_inner_size(PhysicalSize::new(816, 432)),
            )
            .map_err(|e| e.to_string())?,
        );
        let ctx = Context::new(window.clone()).map_err(|e| e.to_string())?;
        let surface = Surface::new(&ctx, window.clone()).map_err(|e| e.to_string())?;
        self.view = View::fit(window.inner_size().into());
        self.display = Some((surface, window));
        self.refresh("Drag to select   |   Ctrl+wheel zoom   |   Ctrl+0 reset");
        Ok(())
    }
    fn refresh(&self, note: &str) {
        if let Some((_, w)) = &self.display {
            w.set_title(&format!("Verity   |   The last ferry   |   C10 temporary draft, no save   |   {}%   |   {note}",self.view.scale));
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
        let (width, height) = self.view.size;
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
            None => self.feedback.active && phase,
        };
        let image = self.editor.frame(caret)?;
        surface.resize(x, y).map_err(|e| e.to_string())?;
        let mut buffer = surface.buffer_mut().map_err(|e| e.to_string())?;
        self.view.paint(
            &image,
            &mut buffer,
            self.feedback.active || self.smoke.is_some(),
        )?;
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
                    self.editor.edit(Command::Text("X"))?;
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
    fn press(&mut self, key: K, text: Option<&str>) -> Result<(), String> {
        let shift = self.mods.shift_key();
        if self.mods.alt_key() || self.mods.super_key() {
            return Ok(());
        }
        if self.mods.control_key() {
            return match key.as_ref() {
                K::Character("z" | "Z") => self.editor.history(shift),
                K::Character("y" | "Y") => self.editor.history(true),
                K::Character("0") => {
                    self.view = View::fit(self.view.size);
                    Ok(())
                }
                _ => Ok(()),
            };
        }
        let nav = match key {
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
                .and_then(|p| self.view.pixel(p))
                .is_some_and(editor::editable);
            window.set_cursor(if over || self.drag {
                CursorIcon::Text
            } else {
                CursorIcon::Default
            });
        }
    }
    fn input(&mut self, event: Event) -> Result<(), String> {
        match event {
            Event::Resized(size) => {
                self.minimized = size.width == 0 || size.height == 0;
                self.view.resize(size.into());
                self.drag = false;
                self.pointer = None;
                self.feedback.click = None;
            }
            Event::Focused(true) => {
                self.feedback.active = true;
            }
            Event::Focused(false) => {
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
                self.pointer = None;
                self.feedback.click = None;
                self.drag = false;
                return Ok(());
            }
            Event::CursorMoved { position, .. } => {
                let at = (position.x.floor() as i64, position.y.floor() as i64);
                self.pointer = Some(at);
                self.cursor();
                if self.feedback.held.is_some_and(|q| near(at, q)) {
                    return Ok(());
                }
                self.feedback.held = None;
                if self.drag {
                    self.feedback.click = None;
                }
                if !self.drag {
                    return Ok(());
                }
                if let Some(pixel) = self.view.pixel(at) {
                    self.editor.point(editor::drag_target(pixel), true)?;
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
                if let Some(p) = self.pointer.and_then(|p| self.view.pixel(p)) {
                    let pos = self.pointer.ok_or("missing pointer")?;
                    let count = self.feedback.count(Instant::now(), pos);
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
                self.press(event.logical_key, event.text.as_deref())?
            }
            _ => return Ok(()),
        }
        self.cursor();
        self.feedback.blink = Some(Instant::now());
        self.refresh(if !self.feedback.active {
            "Inactive"
        } else if self.editor.collapsed() {
            "Ready to type   |   Ctrl+0 reset"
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
            Event::CloseRequested => el.exit(),
            Event::RedrawRequested => {
                if let Err(e) = self.paint(el) {
                    self.error = Some(e);
                    el.exit();
                }
            }
            _ if self.smoke.is_some() => {}
            other => {
                if let Err(e) = self.input(other) {
                    self.refresh(&format!("Edit refused: {e}"))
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
            editor: editor::sample(&cap)?,
            display: None,
            view: View::fit((1024, 600)),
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
        let original = a.editor.image()?;
        a.input(mouse(398., 313.))?;
        a.input(button(ElementState::Pressed))?;
        assert!(a.drag);
        a.input(mouse(422., 342.))?;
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
