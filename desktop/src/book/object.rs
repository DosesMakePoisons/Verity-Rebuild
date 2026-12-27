//! Object dispatch and deletion. `object_action` routes one checked action for the single
//! selected object. `remove_object` deletes it, clears its angle and selection, and detaches it.
//! Eligibility lives in `eligibility`.
use super::*;

mod eligibility;

impl Book<'_> {
    pub(super) fn remove_object(&mut self, e: &Editor, expected: &str) -> R<()> {
        let i = self.object_target(ObjectAction::Remove)?;
        if self.work.doc.pages[self.page].objects[i].id != expected {
            return Err("Selection changed".into());
        }
        self.publish(e)?;
        let page = &mut self.work.doc.pages[self.page];
        let id = page.objects.remove(i).id;
        page.angles.remove(&transform::key(&id, false));
        self.clear_object_selection();
        self.transform.enabled = true;
        self.work.live.invalidate();
        detach(self, &id);
        self.publish(e)
    }
}

impl App<'_> {
    pub(super) fn object_action(&mut self, action: ObjectAction) -> R<()> {
        let b = self.book.as_mut().ok_or("Open a publication")?;
        if b.transform.drag.is_some() || b.gesture.is_some() || self.editor.active_frame().is_some()
        {
            return Err("Finish the drag first".into());
        }
        let i = b.object_target(action)?;
        match action {
            ObjectAction::EditInsert => return self.technical(None),
            ObjectAction::ToggleFit => {
                let fit = !b.work.doc.pages[b.page].objects[i].fit;
                return self.asset_action(assets::Action::Fit(fit));
            }
            ObjectAction::Replace => import_dialog(b, Some(i))?,
            ObjectAction::Fill => choose_color(&mut b.work.doc.pages[b.page].objects[i].color)?,
            ObjectAction::Remove if dialog("remove")? != "Yes" => return Ok(()),
            ObjectAction::Remove => {
                let id = b.work.doc.pages[b.page].objects[i].id.clone();
                self.feedback.click = None;
                return b.remove_object(&self.editor, &id);
            }
        }
        b.publish(&self.editor)?;
        Ok(())
    }
}
