//! Shared object eligibility for the ribbon, search, menus and dispatch.
use super::*;

impl Object {
    pub(super) fn kind(&self) -> ObjectKind {
        if self.insert.is_some() {
            ObjectKind::Insert
        } else if self.asset.is_some() {
            ObjectKind::Picture
        } else {
            ObjectKind::Shape
        }
    }
    pub(super) fn picture(&self) -> bool {
        self.kind() == ObjectKind::Picture
    }
}
impl Book<'_> {
    fn object_info(&self, i: usize) -> Option<(ObjectKind, bool)> {
        let page = &self.doc.pages[self.page];
        let o = page.objects.get(i)?;
        Some((o.kind(), page.shared.contains_key(&o.id)))
    }
    pub(super) fn check_object(&self, i: usize, action: ObjectAction) -> R<()> {
        let (kind, linked) = self.object_info(i).ok_or("Object is no longer available")?;
        Ok(kind.check(linked, action)?)
    }
    pub(super) fn object_actions(&self, i: usize) -> impl Iterator<Item = ObjectAction> {
        self.object_info(i)
            .into_iter()
            .flat_map(|(kind, linked)| kind.actions(linked))
    }
    pub(super) fn object_target(&self, action: ObjectAction) -> R<usize> {
        let i = self.single_art().ok_or("Select one object")?;
        self.check_object(i, action)?;
        Ok(i)
    }

    pub(super) fn remove_object(&mut self, e: &Editor, expected: &str) -> R<()> {
        let i = self.object_target(ObjectAction::Remove)?;
        if self.doc.pages[self.page].objects[i].id != expected {
            return Err("Selection changed".into());
        }
        self.publish(e)?;
        let page = &mut self.doc.pages[self.page];
        let id = page.objects.remove(i).id;
        page.angles.remove(&transform::key(&id, false));
        self.clear_object_selection();
        self.transform.enabled = true;
        self.live.invalidate();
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
                let fit = !b.doc.pages[b.page].objects[i].fit;
                return self.asset_action(assets::Action::Fit(fit));
            }
            ObjectAction::Replace => import_dialog(b, Some(i))?,
            ObjectAction::Fill => choose_color(&mut b.doc.pages[b.page].objects[i].color)?,
            ObjectAction::Remove if dialog("remove")? != "Yes" => return Ok(()),
            ObjectAction::Remove => {
                let id = b.doc.pages[b.page].objects[i].id.clone();
                self.feedback.click = None;
                return b.remove_object(&self.editor, &id);
            }
        }
        b.publish(&self.editor)?;
        Ok(())
    }
}
