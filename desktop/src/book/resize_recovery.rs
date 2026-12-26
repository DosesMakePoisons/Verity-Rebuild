//! Compare independent publications. Keep every destination pinned until
//! the entire set has been verified and the chosen editor is ready.
use super::*;
mod choice;
mod comparison;
mod copies;

pub(super) struct Layout {
    pub(super) name: &'static str,
    pub(super) bytes: Vec<u8>,
}

impl App<'_> {
    pub(crate) fn rescue_layout(&mut self) -> R<()> {
        let Some(b) = &mut self.book else {
            return Ok(());
        };
        if b.pending_resize().is_none() && !self.editor.frame_conflict() {
            return Ok(());
        }
        let result = b.recover_layouts(&mut self.editor, &mut self.view);
        match result {
            Ok(false) => return Ok(()),
            Ok(true) => {
                self.drag = false;
                let name = b
                    .file
                    .as_deref()
                    .and_then(Path::file_name)
                    .unwrap_or_default()
                    .to_string_lossy();
                self.bar.message =
                    format!("Recovery copies saved. Opened {name}. Original unchanged.");
                self.display_frame();
                self.cursor();
            }
            Err(reason) => {
                self.bar.message = format!("Recovery paused. Use another folder (F7). {reason}");
                self.refresh(&self.bar.message.clone());
                return Err(self.bar.message.clone());
            }
        }
        self.refresh("Recovered layout");
        Ok(())
    }
}

impl<'a> Book<'a> {
    fn recover_layouts(&mut self, e: &mut Editor<'a>, view: &mut View) -> R<bool> {
        let layouts = self.layouts(e)?;
        let Some((target, folder)) = choice::choose(self.cap, &layouts)? else {
            return Ok(false);
        };
        let (selected, _guards) = copies::install_set(self.cap, &folder, layouts, target)?;
        let (mut new, ed) = selected.ok_or("Missing recovery choice")?;
        new.docks = std::mem::take(&mut self.docks);
        new.panels_hidden = self.panels_hidden;
        new.facing = self.facing;
        new.docket.open = self.docket.open;
        *view = new.fitted(view.size);
        *self = new;
        *e = ed;
        Ok(true)
    }
}
