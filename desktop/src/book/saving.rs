//! Publish editor changes into the magazine and save its history.
use super::*;

impl<'a> Book<'a> {
    pub(crate) fn publish(&mut self, e: &Editor) -> R<()> {
        self.publish_reviewed(e).map(drop)
    }

    // Return this edit's advisory decisions only. Never keep a clearance for a later edit.
    pub(super) fn publish_reviewed(&mut self, e: &Editor) -> R<native::PageReview> {
        let flowed = self.publish_flow(e)?;
        let changed = self.live.sync(&mut self.doc, &self.editors, e)? || flowed;
        if changed {
            self.refresh_positions(e)?;
            self.invalidate_shared_text();
        }
        for i in self.live.invalidated.drain(..) {
            self.previews.borrow_mut()[i] = None;
        }
        // Undo may restore identical content with a different durable Redo branch.
        self.history_dirty |= changed;
        let pages_changed =
            self.gesture.is_none() && self.art.capture(&mut self.doc.pages, self.page);
        self.history_dirty |= pages_changed;
        if changed || pages_changed {
            self.destinations.take();
            self.paginate();
            self.live.sync(&mut self.doc, &self.editors, e)?;
            self.invalidate_fields();
        }
        self.dirty = self.history_dirty || self.saved_pages != self.doc.pages;
        Ok(if flowed {
            self.review_release(e)
        } else {
            vec![]
        })
    }
    pub(super) fn serialize(&mut self, e: &Editor) -> R<Vec<u8>> {
        self.publish(e)?;
        native::encode(self.cap, &self.doc, vec![])
    }
    pub(super) fn mark_saved(&mut self) {
        self.dirty = false;
        self.history_dirty = false;
        self.saved_pages = self.doc.pages.clone();
    }
    // The journal and a private history replay must agree on all records,
    // including cached story steps, original images and both artwork stacks.
    pub(super) fn magazine_parts(&mut self, e: &Editor) -> R<magazine::Parts> {
        let mut parts = self.live.parts(self.cap, &self.doc, (&self.editors, e))?;
        if let Some(bytes) = self.linked_selection(e)? {
            parts.insert("linked-selection".into(), bytes);
        }
        store_stack(&mut parts, "inline", &self.inline)?;
        self.art.store(&mut parts)?;
        parts.extend(self.optional.clone());
        if self.extension_required {
            parts.insert(package::FEATURE.into(), vec![1]);
        }
        Ok(parts)
    }

    pub(super) fn write(&mut self, e: &Editor, path: &Path) -> R<()> {
        self.write_mode(e, path, self.recovering)
    }
    pub(super) fn write_mode(&mut self, e: &Editor, path: &Path, fresh: bool) -> R<()> {
        recovery::destination(path)?;
        if self.pending_docket() {
            return Err("Apply the Docket edit or press Escape before saving".into());
        }
        if self.transform.drag.is_some() || self.gesture.is_some() || e.active_frame().is_some() {
            return Err("Finish the drag before saving".into());
        }
        self.publish(e)?;
        let parts = self.magazine_parts(e)?;
        let same=self.file.as_deref()==Some(path) || self.file.as_ref().is_some_and(|previous|{
            matches!((fs::canonicalize(previous),fs::canonicalize(path)),(Ok(a),Ok(b)) if a==b)
        });
        if same && fresh {
            return Err(recovery::FRESH.into());
        }
        if same && self.journal {
            return self.append_journal(path, parts);
        }
        let data = ok(magazine::base(&self.live.document, &parts))?;
        let hash = fingerprint(&data);
        if same {
            self.check_legacy(path)?;
        }
        self.save_copy(path, &data, fresh)?;
        self.recovering = false;
        self.writer = None;
        self.journal = true;
        self.last_bytes = data.len();
        self.mark_saved();
        self.disk_hash = hash;
        self.file = Some(path.into());
        Ok(())
    }
}
impl<'a> Book<'a> {
    pub fn title(&self) -> String {
        let name = self
            .file
            .as_ref()
            .and_then(|p| p.file_name())
            .and_then(|p| p.to_str())
            .unwrap_or("Tideline");
        format!(
            "{name}   |   {} / {}   {} ",
            self.number(self.visible_page()),
            self.total(),
            self.page_name(self.visible_page())
        )
    }
    // Record checks the opened revision and saves the previous generation
    // before appending. Only a successful append can clear the dirty flags.
    pub(super) fn append_journal(&mut self, path: &Path, parts: magazine::Parts) -> R<()> {
        self.claim_writer(path)?;
        let writer = self.writer.as_mut().ok_or("Missing writer")?;
        let (hash, added) = ok(writer.replace_magazine_parts(&self.live.document, parts))?;
        self.disk_hash = hash;
        self.last_bytes = added;
        self.mark_saved();
        Ok(())
    }

    pub(super) fn claim_writer(&mut self, path: &Path) -> R<()> {
        if self.writer.is_none() {
            self.writer = Some(ok(RecordSession::open_magazine(path, self.disk_hash))?);
        }
        Ok(())
    }
    pub(super) fn check_legacy(&self, path: &Path) -> R<()> {
        let disk = ok(fs::read(path))?;
        if disk
            .strip_prefix(MAGIC)
            .or_else(|| disk.strip_prefix(OLD_MAGIC))
            .and_then(|d| d.split_at_checked(32))
            .is_none_or(|(seal, body)| {
                seal != self.disk_hash || fingerprint(body) != self.disk_hash
            })
        {
            return Err("File changed on disk. Use Save as.".into());
        }
        Ok(())
    }
    pub(super) fn save(&mut self, e: &Editor, choose: bool) -> R<bool> {
        let existing = self.file.clone().filter(|_| !choose && !self.recovering);
        let file = match existing {
            Some(path) => path,
            None => PathBuf::from(dialog("save")?),
        };
        if file.as_os_str().is_empty() {
            return Ok(false);
        }
        self.write(e, &file)?;
        Ok(true)
    }
    pub fn close(&mut self, e: &Editor) -> R<bool> {
        if self.pending_docket() {
            return Err("Apply the Docket edit or press Escape before closing".into());
        }
        self.publish(e)?;
        if !self.dirty {
            return Ok(true);
        }
        match dialog("close")?.as_str() {
            "Yes" => self.save(e, false),
            "No" => Ok(true),
            _ => Ok(false),
        }
    }
}
pub(super) fn store_stack<T: Serialize>(
    parts: &mut magazine::Parts,
    key: &str,
    list: &[T],
) -> R<()> {
    for (i, item) in list.iter().enumerate() {
        parts.insert(format!("{key}/{i}"), ok(serde_json::to_vec(item))?);
    }
    Ok(())
}
pub(super) fn read_stack<T: serde::de::DeserializeOwned>(
    parts: &mut magazine::Parts,
    key: &str,
) -> R<Vec<T>> {
    let mut list = Vec::new();
    while let Some(bytes) = parts.remove(&format!("{key}/{}", list.len())) {
        list.push(ok(serde_json::from_slice(&bytes))?);
    }
    Ok(list)
}
