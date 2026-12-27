//! Only explicit recovery may continue a recorded frame edit.
use super::*;
use book::FrameDisplay::{Follow, Requested, Retrying};

impl App<'_> {
    pub(crate) fn sync_event(&mut self, event: &Event) -> Result<(), String> {
        if let Event::KeyboardInput {
            event: key,
            is_synthetic: false,
            ..
        } = event
            && key.state.is_pressed()
            && !key.repeat
        {
            return self.sync_key(&key.logical_key);
        }
        // Only a new press on the recovery command may run it. A
        // trailing release must not prepare or publish another host.
        if let Event::CursorMoved { position, .. } = event {
            // Track the real pointer for the first click after F5 without
            // dispatching a canvas drag while the resize is pending.
            let raw = (position.x.floor() as i64, position.y.floor() as i64);
            let y = raw.1 - i64::from(bar::MAGAZINE_HEIGHT);
            self.bar.hover = (y < 0 || y >= i64::from(self.view.size.1)).then_some(raw);
            self.pointer = Some((raw.0, y));
        }
        if let Event::MouseInput {
            button: MouseButton::Left,
            state,
            ..
        } = event
            && state.is_pressed()
            && let Some(at) = self.bar.hover
            && self.over_sync_control(at)
        {
            self.feedback.visit_release = true;
            self.feedback.visit_click = Some((Instant::now(), at));
            return self.press_sync();
        }
        if matches!(
            event,
            Event::MouseInput {
                button: MouseButton::Left,
                ..
            } | Event::Resized(_)
        ) {
            self.feedback.visit_release = false;
            self.feedback.visit_click = None;
        }
        self.frame_window(event);
        Ok(())
    }

    pub(crate) fn sync_key(&mut self, key: &K) -> Result<(), String> {
        if self.mods.is_empty() && key == &K::Named(N::F7) {
            return self.rescue_layout();
        }
        if self.mods.is_empty() && key == &K::Named(N::F5) {
            return self.pending_key(key);
        }
        Ok(())
    }

    pub(crate) fn follow_resize(&mut self, previous: usize) {
        if let Err(reason) = self.follow_page(previous)
            && let Some(b) = &mut self.book
        {
            self.bar.message = format!("Resize applied. Display interrupted. {reason}");
            b.viewing.frame_display = Some(Follow(previous));
            self.redraw();
        }
    }

    // Only the visit is outstanding. Never synchronise or record the frame again.
    fn retry_follow(&mut self, previous: usize) {
        self.display_frame();
        self.bar.message = match self.follow_page(previous) {
            Ok(()) => String::new(),
            Err(reason) => format!("Resize applied. Check the displayed page. {reason}"),
        };
        self.redraw();
    }

    pub(crate) fn display_frame(&mut self) {
        if let Some(b) = &mut self.book {
            b.viewing.frame_display = Some(Requested);
        }
    }

    pub(crate) fn frame_paint(&mut self, result: Result<(), String>) {
        let Some(b) = &mut self.book else { return };
        if b.pending_resize().is_some() {
            return;
        }
        match (b.viewing.frame_display.take(), result) {
            (Some(Follow(previous)), _) => self.retry_follow(previous),
            (Some(Retrying), Ok(())) => self.refresh("Frame displayed"),
            (_, Ok(())) => {}
            (Some(Requested), Err(reason)) => {
                b.viewing.frame_display = Some(Retrying);
                self.refresh(&format!("Frame ready. Display interrupted. {reason}"));
            }
            (_, Err(_)) => b.viewing.frame_display = Some(Retrying),
        }
    }
}
