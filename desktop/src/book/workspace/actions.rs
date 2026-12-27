//! Dispatch actions from the workspace.
use super::*;

impl Do {
    // Every addition needs an explicit decision about access during refusal.
    pub(in crate::book) fn class(self) -> crate::editing::permission::Command {
        use crate::editing::permission::Command as Class;
        use Do::*;
        match self {
            Page(_) => Class::Page,
            RetryEdit | UndoPending => Class::Retry,
            Open | Save | SaveAs => Class::File,
            FollowUp(..) | Palette(_) | Object(_) | Insert(_) | Library(_) | Asset(_)
            | Outline(_) | Mark(_) | Jump(_) | Inline(_) | Assign(_) | Spreads | Docket
            | Preset(_) | Lock | Reset | SaveLayout | Show(_) | Transform(_) | Cycle | Pick(_)
            | Indent(_) | Story(_) | Export | AddText | PageColor | Justify | FitTitle | Panels
            | Preview | ProofPage(_) | Visit(_) | Step(_) | Artwork(_) | Deselect | Tool(_) => {
                Class::Other
            }
        }
    }
}

impl App<'_> {
    pub(in crate::book) fn execute(&mut self, action: Do) -> R<()> {
        if let Some(b) = &self.book
            && let Some(previous) = b.pending_resize()
        {
            matches!(action, Do::RetryEdit)
                .then_some(())
                .ok_or_else(|| b.pending_error())?;
            return self.retry_resize(previous);
        }
        self.editor.guard_cancel()?;
        if let Some(b) = &self.book {
            b.guard_dispatch(action.class())?;
        }
        if matches!(action, Do::PageColor | Do::AddText) {
            self.activate_center()?;
        }
        let b = self.book.as_mut().ok_or("Open a publication")?;
        match action {
            Do::FollowUp(request, choice) => return self.follow_up(request, choice),
            Do::UndoPending => {
                let withdrawn = b.undo_pending(&mut self.editor)?;
                self.bar.message.clear();
                self.bar.report = match withdrawn {
                    true => "Pending edit withdrawn",
                    false => "Edit still pending",
                }
                .into();
            }
            Do::RetryEdit => {
                b.retry_edit(&mut self.editor)?;
                self.bar.message.clear();
                self.bar.report = "Edit applied".into();
            }
            Do::Palette(kind) => self.open_palette(kind)?,
            Do::Object(action) => self.object_action(action)?,
            Do::Insert(kind) => self.technical(Some(kind))?,
            Do::Library(cmd) => self.library_action(cmd)?,
            Do::Asset(cmd) => self.asset_action(cmd)?,
            Do::Page(cmd) => self.page_action(cmd)?,
            Do::Assign(action) => self.assign(action)?,
            Do::Mark(n) => self.mark_paragraph(n)?,
            Do::Jump(d) => self.jump_dest(d)?,
            Do::Inline(d) => self.insert_link(d)?,
            Do::Outline(i) => self.jump_heading(i)?,
            Do::Spreads => self.toggle_spreads()?,
            Do::Docket => self.toggle_docket()?,
            Do::Preset(_) | Do::Lock | Do::Reset | Do::SaveLayout | Do::Show(_) => {
                self.change_layout(action)?
            }
            Do::Pick(tool) => self.pick_tool(tool),
            Do::Transform(cmd) => self.selection_action(cmd)?,
            Do::Cycle => self.compose(None)?,
            Do::Indent(back) => self.indent(back)?,
            Do::Story(slot) => self.jump_slot(slot)?,

            Do::Open => open_dialog(b, &mut self.editor, (&mut self.view, &self.docks))?,
            Do::Save | Do::SaveAs => {
                save_dialog(b, &self.editor, matches!(action, Do::SaveAs), &mut self.bar)?
            }
            Do::Export => export_dialog(b, &self.editor, &mut self.bar)?,
            Do::AddText => {
                b.add_text(&mut self.editor)?;
                b.publish(&self.editor)?;
                self.feedback.click = None;
                self.drag = false;
            }
            Do::PageColor => {
                choose_color(&mut b.work.doc.pages[b.page].paper)?;
                b.publish(&self.editor)?;
            }
            Do::Justify | Do::FitTitle if b.selected().is_some() || b.transform.enabled => {
                return Err("Select text first".into());
            }
            Do::Justify => {
                self.reveal_editor();
                let slot = self.editor.slot_index();
                self.editor.justify_story()?;
                self.sync_page(slot)?;
                self.bar.report = "Knuth-Plass · Justified story".into();
            }
            Do::FitTitle => {
                self.reveal_editor();
                let slot = self.editor.slot_index();
                self.bar.report = format!("Title fitted at {}", self.editor.title_size(None)?);
                self.sync_page(slot)?;
            }
            Do::Artwork(redo) => b.object_history(&mut self.editor, redo)?,
            Do::Deselect => self.set_mode(Mode::Text),
            Do::Visit(i) => self.visit(i)?,
            Do::Step(step) => self.navigate(step)?,
            Do::ProofPage(n) => self.bar.proof = Some(n),
            Do::Preview => self.bar.proof = self.bar.proof.is_none().then_some(b.visible_page()),
            Do::Tool(t) => self.tool(t)?,
            Do::Panels => {
                let old = b.fitted(&self.docks, self.view.size);
                self.docks.panels_hidden = !self.docks.panels_hidden;
                b.refit(&self.docks, &mut self.view, old);
            }
        }
        self.refresh("Studio");
        Ok(())
    }
}

impl App<'_> {
    fn toggle_spreads(&mut self) -> R<()> {
        self.activate_center()?;
        let b = self.book.as_mut().unwrap();
        self.docks.facing = !self.docks.facing;
        self.view = b.fitted(&self.docks, self.view.size);
        self.feedback.scroll = [0.; 3];
        Ok(())
    }
}
