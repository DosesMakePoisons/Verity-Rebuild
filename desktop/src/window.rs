//! Window setup, redrawing the view and the native smoke check.
use super::*;

impl<'a> App<'a> {
    pub(super) fn open(&mut self, el: &ActiveEventLoop) -> Result<(), String> {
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
        window.set_ime_allowed(true);
        let ctx = Context::new(window.clone()).map_err(|e| e.to_string())?;
        let surface = Surface::new(&ctx, window.clone()).map_err(|e| e.to_string())?;
        let sz = window.inner_size();
        self.view = View::fit((sz.width, sz.height.saturating_sub(HEIGHT)));
        if let Some(book) = &self.book {
            self.view = book.fitted(
                &self.docks,
                (
                    sz.width,
                    sz.height.saturating_sub(bar::MAGAZINE_HEIGHT + bar::FOOT),
                ),
            );
        }
        self.display = Some((surface, window));
        self.refresh("Ctrl+K commands   |   Ctrl+wheel zoom");
        Ok(())
    }
    pub(super) fn refresh(&self, note: &str) {
        if let Some((_, w)) = &self.display {
            let title = self
                .book
                .as_ref()
                .map_or_else(|| "The last ferry - trial".into(), |b| b.title());
            w.set_title(&format!(
                "Verity Studio   |   {title}   |   {}%   |   {note}",
                self.view.scale
            ));
            w.request_redraw();
        }
    }
    pub(super) fn paint(&mut self, el: &ActiveEventLoop) -> Result<(), String> {
        let mark_view = self.mark_view();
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
            .map(|p| Hover {
                frame: display_editor.hover_frame(self.view, p, !self.bar.hide_frames),
                mark: mark_view.and_then(|v| display_editor.mark_at(v, p)),
                at: p,
            });
        if let Some(b) = &self.book {
            b.workspace(
                (display_editor, &self.bar, &self.docks),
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
            display_editor.guides(
                (self.view, page),
                !self.bar.hide_frames,
                hover.and_then(|h| h.frame),
            );
            display_editor.paint_sentence((self.view, page), hover.and_then(|h| h.mark));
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
}
