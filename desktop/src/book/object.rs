//! Shared object eligibility for the ribbon, search, menus and dispatch.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ObjectAction {
    EditInsert,
    Replace,
    ToggleFit,
    Fill,
    Remove,
}

impl ObjectAction {
    pub(super) const ALL: [Self; 5] = [
        Self::EditInsert,
        Self::Replace,
        Self::ToggleFit,
        Self::Fill,
        Self::Remove,
    ];
    pub(super) fn label(self) -> &'static str {
        match self {
            Self::EditInsert => "Edit insert    F2",
            Self::Replace => "Replace image",
            Self::ToggleFit => "Toggle Fit / Fill",
            Self::Fill => "Fill colour",
            Self::Remove => "Remove object",
        }
    }
}

impl Book<'_> {
    pub(super) fn check_object(&self, i: usize, action: ObjectAction) -> R<()> {
        let page = &self.doc.pages[self.page];
        let o = page.objects.get(i).ok_or("Object is no longer available")?;
        match action {
            ObjectAction::EditInsert if o.insert.is_none() => {
                Err("Select a technical insert".into())
            }
            ObjectAction::ToggleFit if !o.picture() => Err("Select a picture".into()),
            ObjectAction::Replace if o.insert.is_some() => {
                Err("Use Edit for a technical insert".into())
            }
            ObjectAction::Replace if !o.picture() && page.shared.contains_key(&o.id) => {
                Err("Detach this shape first".into())
            }
            ObjectAction::Fill if o.asset.is_some() => Err("Select a shape".into()),
            ObjectAction::Remove if page.shared.contains_key(&o.id) => {
                Err("Detach in Assets / Library first".into())
            }
            _ => Ok(()),
        }
    }

    pub(super) fn object_actions(&self, index: usize) -> impl Iterator<Item = ObjectAction> {
        ObjectAction::ALL
            .into_iter()
            .filter(move |&a| self.check_object(index, a).is_ok())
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
