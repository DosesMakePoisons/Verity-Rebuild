//! Validate the old editor and the destination before changing either view.
//! `prepare_visit` owns eligibility and settles pending input. `show_visit`
//! asks `destination` for a plan, positions the viewport and then displays it.
//! Page commands reach `show_visit` through `pages::follow_up`.
//! `activate_number` keeps the direct `go` route in `interaction`.
use crate::App;
use crate::book::{Book, R};
use crate::editor::Editor;

impl Book<'_> {
    fn prepare_visit(&mut self, e: &Editor, page: usize, publish: bool) -> R<()> {
        self.check_edit_boundary(e)?;
        if self.preview_held() {
            return Err("Confirm or cancel the preview before changing pages".into());
        }
        if !self.work.paging.order.contains(&page) {
            return Err("Contents has changed".into());
        }
        let id = self.work.doc.pages[page].id.clone();
        let slot = self.work.live.slots.get(page).copied();
        if publish || self.has_input(e) {
            self.publish(e)?;
        }
        if !self.work.paging.order.contains(&page)
            || self.work.doc.pages[page].id != id
            || slot.is_none()
            || self.work.live.slots.get(page).copied() != slot
        {
            return Err("Contents has changed".into());
        }
        Ok(())
    }
}

impl App<'_> {
    pub(crate) fn visit(&mut self, page: usize) -> R<()> {
        let b = self.book.as_mut().ok_or("Publication")?;
        b.prepare_visit(&self.editor, page, true)?;
        self.show_visit(page)
    }

    pub(in crate::book) fn visit_asset(&mut self, page: usize, index: usize) -> R<()> {
        let b = self.book.as_mut().ok_or("Publication")?;
        let object = |b: &Book| {
            b.work
                .doc
                .pages
                .get(page)?
                .objects
                .get(index)
                .map(|o| o.id.clone())
        };
        let id = object(b).ok_or("Missing asset")?;
        b.prepare_visit(&self.editor, page, true)?;
        if object(b).as_ref() != Some(&id) {
            return Err("Asset destination changed".into());
        }
        // A frame-less sheet can only be browsed. Its object indices
        // would otherwise be interpreted on the previous editor's page.
        if !b
            .work
            .doc
            .stories
            .iter()
            .any(|t| t.frames.iter().any(|r| r.page == page))
        {
            return Err(
                "This page has no text frame. Assets cannot select the picture here.".into(),
            );
        }
        self.show_visit(page)
    }

    pub(in crate::book) fn show_visit(&mut self, page: usize) -> R<()> {
        #[cfg(test)]
        crate::editing::interruption::at(crate::editing::interruption::Point::BeforeVisit)?;
        let b = self.book.as_mut().unwrap();
        let destination = b.plan_visit(&self.editor, page)?;
        let mut view = self.view;
        b.center(&self.docks, &mut view);
        #[cfg(test)]
        crate::editing::interruption::at(crate::editing::interruption::Point::VisitPresented)?;
        b.display_visit(&mut self.editor, destination);
        // Facing spreads depend on the new editor's page.
        if self.docks.facing {
            view.offset.0 = b.centered_x(&self.docks, view);
        }
        self.view = view;
        b.reveal_thumbnail(&mut self.docks, self.view);
        self.feedback.click = None;
        self.drag = false;
        self.refresh("Page Up / Down");
        Ok(())
    }

    pub(super) fn activate_number(&mut self, i: usize) -> R<()> {
        let b = self.book.as_mut().unwrap();
        b.prepare_visit(&self.editor, i, false)?;
        if i == b.page {
            b.viewing.browse = None;
            return Ok(());
        }
        let v = b.shift(&self.docks, self.view, i);
        let tool = b.transform.enabled.then_some(b.transform.tool);
        b.go(&mut self.editor, i)?;
        self.view = v;
        self.feedback.click = None;
        if let Some(t) = tool {
            self.enter_select();
            self.pick_tool(t);
        }
        Ok(())
    }
}
