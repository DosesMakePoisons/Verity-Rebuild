//! Handle Save and Close requests, choose a destination and request storage.
use super::{Book, Editor, R, dialog, dialogs, native};
use std::path::Path;

mod revision;
mod store;

enum Intent {
    Save,
    New,
    Rescue,
}

impl<'a> Book<'a> {
    pub(super) fn serialize(&mut self, e: &Editor) -> R<Vec<u8>> {
        self.publish(e)?;
        native::encode(self.cap, &self.doc, vec![])
    }

    pub(super) fn write(&mut self, e: &Editor, path: &Path) -> R<()> {
        self.write_mode(e, path, self.recovering)
    }
    pub(super) fn write_mode(&mut self, e: &Editor, path: &Path, fresh: bool) -> R<()> {
        let intent = if self.recovering {
            Intent::Rescue
        } else if fresh {
            Intent::New
        } else {
            Intent::Save
        };
        self.store(e, path, intent)
    }
    // File commands cannot settle a private draft or commit an in-progress
    // gesture. Check before dialogs as well as at direct storage entry points.
    pub(super) fn check_file_action(&self, e: &Editor) -> R<()> {
        self.check_edit_boundary(e)
    }
}
impl<'a> Book<'a> {
    pub fn title(&self) -> String {
        let name = self
            .file
            .as_ref()
            .and_then(|p| p.file_name())
            .and_then(|p| p.to_str())
            .unwrap_or(self.untitled);
        format!(
            "{name}   |   {} / {}   {} ",
            self.number(self.visible_page()),
            self.total(),
            self.page_name(self.visible_page())
        )
    }
    pub(super) fn save(&mut self, e: &Editor, choose: bool) -> R<bool> {
        self.settle_before_change(e)?;
        self.storage.notice = None;
        if !choose && self.storage.incomplete() {
            return self.review_backup(e);
        }
        if let Some(path) = self
            .file
            .clone()
            .filter(|_| !choose && self.journal && !self.recovering)
        {
            self.write(e, &path)?;
            return Ok(true);
        }
        let changed = self.storage.rescue()
            || !self.recovering
                && self
                    .file
                    .as_deref()
                    .is_some_and(|path| self.check_original(path).is_err());
        if changed && dialog("rescue")? != "Yes" {
            return Ok(false);
        }
        let intent = if self.recovering || changed {
            Intent::Rescue
        } else {
            Intent::New
        };
        let file = dialogs::save_name(self.file.as_deref(), self.untitled)?;
        if file.as_os_str().is_empty() {
            return Ok(false);
        }
        self.store(e, &file, intent)?;
        Ok(true)
    }
    fn review_backup(&mut self, e: &Editor) -> R<bool> {
        if dialog("finish")? == "Yes" {
            self.finish_backup(e)?;
        } else {
            self.storage.notice = Some(
                "Backup still incomplete. Save again to finish it, or use Save As for a new copy."
                    .into(),
            );
        }
        Ok(false)
    }
    fn save_before_close(&mut self, e: &Editor) -> R<bool> {
        let saved = self.save(e, false)?;
        let mode = if saved {
            "checked"
        } else if self.storage.incomplete() {
            "incomplete"
        } else {
            "finished"
        };
        if self.storage.notice.is_some() {
            dialog(mode)?;
        }
        Ok(saved)
    }
    pub fn close(&mut self, e: &Editor) -> R<bool> {
        self.check_file_action(e)?;
        self.publish(e)?;
        if !self.dirty && !self.storage.pending() {
            return Ok(true);
        }
        match dialog("close")?.as_str() {
            "Yes" => self.save_before_close(e),
            "No" => Ok(true),
            _ => Ok(false),
        }
    }
}
