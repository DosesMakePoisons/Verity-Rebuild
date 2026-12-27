//! Handle Save and Close requests, choose a destination and request storage.
use super::{Book, Editor, Page, R, dialog, dialogs, native};
use std::path::Path;

mod revision;
mod store;

/// What has changed since the last save. Used by Book and its edit, Undo and save steps.
pub(super) struct Changes {
    pub(super) dirty: bool,
    pub(super) history_dirty: bool,
    pub(super) saved_pages: Vec<Page>,
}

impl Changes {
    pub(super) fn none(pages: &[Page]) -> Self {
        Self {
            dirty: false,
            history_dirty: false,
            saved_pages: pages.to_vec(),
        }
    }
}

enum Intent {
    Save,
    New,
    Rescue,
}

impl<'a> Book<'a> {
    pub(super) fn serialize(&mut self, e: &Editor) -> R<Vec<u8>> {
        self.publish(e)?;
        native::encode(self.cap, &self.work.doc, vec![])
    }

    pub(super) fn write(&mut self, e: &Editor, path: &Path) -> R<()> {
        self.write_mode(e, path, self.disk.recovering)
    }
    pub(super) fn write_mode(&mut self, e: &Editor, path: &Path, fresh: bool) -> R<()> {
        let intent = if self.disk.recovering {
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
            .disk
            .path
            .as_ref()
            .and_then(|p| p.file_name())
            .and_then(|p| p.to_str())
            .unwrap_or(self.disk.untitled);
        format!(
            "{name}   |   {} / {}   {} ",
            self.work.number(self.visible_page()),
            self.work.total(),
            self.work.page_name(self.visible_page())
        )
    }
    pub(super) fn save(&mut self, e: &Editor, choose: bool) -> R<bool> {
        self.settle_before_change(e)?;
        self.disk.storage.notice = None;
        if !choose && self.disk.storage.incomplete() {
            return self.review_backup(e);
        }
        if let Some(path) = self
            .disk
            .path
            .clone()
            .filter(|_| !choose && self.disk.journal && !self.disk.recovering)
        {
            self.write(e, &path)?;
            return Ok(true);
        }
        let changed = self.disk.storage.rescue()
            || !self.disk.recovering
                && self
                    .disk
                    .path
                    .as_deref()
                    .is_some_and(|path| self.disk.check_original(path).is_err());
        if changed && dialog("rescue")? != "Yes" {
            return Ok(false);
        }
        let intent = if self.disk.recovering || changed {
            Intent::Rescue
        } else {
            Intent::New
        };
        let file = dialogs::save_name(self.disk.path.as_deref(), self.disk.untitled)?;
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
            self.disk.storage.notice = Some(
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
        } else if self.disk.storage.incomplete() {
            "incomplete"
        } else {
            "finished"
        };
        if self.disk.storage.notice.is_some() {
            dialog(mode)?;
        }
        Ok(saved)
    }
    pub fn close(&mut self, e: &Editor) -> R<bool> {
        self.check_file_action(e)?;
        self.publish(e)?;
        if !self.changes.dirty && !self.disk.storage.pending() {
            return Ok(true);
        }
        match dialog("close")?.as_str() {
            "Yes" => self.save_before_close(e),
            "No" => Ok(true),
            _ => Ok(false),
        }
    }
}
