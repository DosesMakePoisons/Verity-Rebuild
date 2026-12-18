//! Dispatch actions from the workspace.
use super::*;

impl App<'_> {
    pub(crate) fn chrome_click(&mut self, (x, y): (i64, i64)) -> R<bool> {
        let Some(b) = self.book.as_ref() else {
            return Ok(false);
        };
        if self.bar.proof.is_none()
            && let Some(item) = quick(b, i64::from(self.view.size.0))
                .into_iter()
                .find(|(t, c)| (*t..*t + 27).contains(&y) && c.contains(x))
        {
            self.execute(item.1.action)?;
            return Ok(true);
        }
        if !b.transform.enabled && (43..75).contains(&y) && x < 84 && b.selected().is_none() {
            self.enter_select();
            return Ok(true);
        }
        if b.transform.enabled && (40..i64::from(bar::MAGAZINE_HEIGHT)).contains(&y) {
            self.transform_click((x, y))?;
            return Ok(true);
        }
        let Some(row) = row_at(self, b, y) else {
            return Ok(false);
        };
        let Some(item) = row.into_iter().find(|c| c.contains(x)) else {
            return Ok(true);
        };
        self.execute(item.action)?;
        Ok(true)
    }
    pub(in crate::book) fn execute(&mut self, action: Do) -> R<()> {
        if matches!(action, Do::PageColor | Do::AddText) {
            self.activate_center()?;
        }
        let b = self.book.as_mut().ok_or("Open a publication")?;
        match action {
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

            Do::Open => open_dialog(b, &mut self.editor, &mut self.view)?,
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
                choose_color(&mut b.doc.pages[b.page].paper)?;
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
                let old = b.fitted(self.view.size);
                b.panels_hidden = !b.panels_hidden;
                b.refit(&mut self.view, old);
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
        b.facing = !b.facing;
        self.view = b.fitted(self.view.size);
        self.feedback.scroll = [0.; 3];
        Ok(())
    }
}
