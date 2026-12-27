//! A submission belongs to one new insert or one original group, across all corrections.
#[cfg(test)]
use super::controls;
use super::submission::{Outcome, Refusal};
use super::target::{self, Intent, Target};
#[cfg(not(test))]
use super::uid;
use super::{App, Book, Editor, InsertDisplay, Kind, Model, ObjectAction, R, dialog};
fn response(model: &Model, reason: &str) -> R<Option<Model>> {
    match dialog::dialog(model, reason) {
        Err(error) if !reason.is_empty() => {
            // Retry the adapter once, with the last actual submission.
            let message = format!("{reason} Could not read the editor response. {error}");
            dialog::dialog(model, &message)
        }
        other => other,
    }
}

fn prompt<'a>(b: &mut Book<'a>, e: &Editor<'a>, target: &Target, mut model: Model) -> R<Outcome> {
    let mut reason = String::new();
    let mut stopped = false;
    while let Some(submitted) = response(&model, &reason)? {
        if stopped {
            continue;
        }
        model = submitted;
        let failure = match b.submit(e, target, &model) {
            Ok(outcome) => return Ok(outcome),
            Err(failure) => failure,
        };
        stopped = matches!(failure, Refusal::Stop(_));
        reason = match failure {
            Refusal::Correct(message) => message,
            Refusal::Stop(message) => {
                format!("Choose again. Cancel and select the page again. {message}")
            }
        };
    }
    Ok(Outcome::Unchanged)
}

impl App<'_> {
    pub(in crate::book) fn technical(&mut self, kind: Option<Kind>) -> R<()> {
        let b = self.book.as_mut().ok_or("Open a publication")?;
        let page = target::requested(b, &self.editor, self.drag || self.docks.dragging())?;

        // On the active page even invalid Apply must leave typing alone.
        if kind.is_some() && b.visible_page() != b.page {
            b.settle_before_change(&self.editor)?;
            b.verify_visible(&page)?;
            b.plan_visit(&self.editor, b.visible_page())?;
            self.activate_center()?;
        }
        let b = self.book.as_mut().ok_or("Open a publication")?;
        let (model, intent) = if let Some(kind) = kind {
            #[cfg(test)]
            let group = controls::key();
            #[cfg(not(test))]
            let group = uid();
            (Model::new(kind.name()), Intent::New(group))
        } else {
            let i = b.object_target(ObjectAction::EditInsert)?;
            let part = b.work.doc.pages[b.page].objects[i]
                .insert
                .as_ref()
                .ok_or("Select a technical insert")?;
            (part.model.clone(), Intent::Edit(part.group.clone()))
        };
        let target = Target::capture(b, page, intent)?;
        if let Outcome::Installed(alternate) = prompt(b, &self.editor, &target, model)? {
            b.viewing.insert_display = Some(InsertDisplay::Requested);
            let removed = b.selected_id().is_none();
            self.enter_select();
            self.bar.report = match (alternate, removed) {
                (true, _) => "Table starts on the last contents page.",
                (_, true) => "Page retained. This insert part was removed.",
                (_, false) => "Select and press F2 to edit",
            }
            .into();
            self.redraw();
        }
        Ok(())
    }
}
