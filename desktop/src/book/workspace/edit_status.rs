//! Labels and recovery guidance for the desktop workspace.
use super::*;
use crate::book::journal::State;
use crate::editing::{pending::Work, permission::Reason};

#[cfg(test)]
mod tests {
    use super::*;
    fn check_storage(work: Work, dirty: bool, file: bool) {
        for state in [
            State::Retry,
            State::Inspect,
            State::Incomplete,
            State::Frozen,
        ] {
            let s = status(work, dirty, file, Some(state));
            assert!(s == Status::Storage && s.attention());
            assert_eq!(s.label(), "Check save");
            assert!(warning(Some(state)).is_some());
        }
    }
    #[test]
    fn e02_storage_leads_without_hiding_the_edit() {
        for (work, dirty, file, expected) in [
            (Work::Clean, false, false, Status::New),
            (Work::Clean, false, true, Status::Saved),
            (Work::Clean, true, true, Status::Unsaved),
            (Work::Ordinary, true, true, Status::Editing),
            (
                Work::Stopped(crate::editing::pending::Scope::Unadopted),
                false,
                true,
                Status::Editing,
            ),
        ] {
            assert!(status(work, dirty, file, None) == expected);
            check_storage(work, dirty, file);
        }
    }
}
#[derive(PartialEq, Eq, Clone, Copy)]
pub(in crate::book) enum Status {
    New,
    Saved,
    Unsaved,
    Editing,
    Storage,
}
impl Status {
    pub(in crate::book) fn label(self) -> &'static str {
        match self {
            Self::New => "New publication",
            Self::Saved => "Saved",
            Self::Unsaved => "Unsaved changes",
            Self::Editing => "Edit pending",
            Self::Storage => "Check save",
        }
    }
    pub(in crate::book) fn attention(self) -> bool {
        !matches!(self, Self::New | Self::Saved)
    }
}

fn status(input: Work, dirty: bool, file: bool, attempt: Option<State>) -> Status {
    if attempt.is_some() {
        Status::Storage
    } else if input != Work::Clean {
        Status::Editing
    } else if dirty {
        Status::Unsaved
    } else if file {
        Status::Saved
    } else {
        Status::New
    }
}

fn save_notice(bar: &Bar) -> Option<&str> {
    if bar.message.starts_with("Save problem.") {
        return Some(&bar.message);
    }
    let warning = [
        "Save reported a problem.",
        "Backup finished.",
        "Backup still incomplete.",
        "Saved a new copy.",
    ];
    (bar.message.is_empty() && warning.iter().any(|prefix| bar.report.starts_with(prefix)))
        .then_some(&bar.report)
}

pub(super) fn retry_control(b: &Book) -> Option<&'static str> {
    if b.pending_resize().is_some() {
        return b.retry_available().then_some("Retry Sync  F5");
    }
    b.retry_available().then_some("Retry edit  F5")
}

#[cfg(test)]
#[derive(Clone, Copy)]
struct DisplayOverride(Option<&'static str>);
#[cfg(test)]
thread_local! {
    static DISPLAY:std::cell::Cell<Option<DisplayOverride>> = const { std::cell::Cell::new(None) };
}
#[cfg(test)]
pub(in crate::book) fn with_display<T>(text: Option<&'static str>, run: impl FnOnce() -> T) -> T {
    let prior = DISPLAY.replace(Some(DisplayOverride(text)));
    let result = run();
    DISPLAY.set(prior);
    result
}
// While input is unresolved, do not suggest a file action that is blocked.
fn warning(attempt: Option<State>) -> Option<&'static str> {
    Some(match attempt? {
        State::Incomplete => "The backup is still incomplete.",
        State::Frozen => "Saving to the original file is blocked.",
        State::Inspect => "The previous save still needs checking.",
        State::Retry => "The previous save still needs a retry.",
    })
}

fn interrupted_message(b: &Book, scope: crate::editing::pending::Scope) -> String {
    use crate::editing::pending::Scope;
    let mut message = match scope {
        Scope::Unadopted => "Edit pending. The draft has not entered the publication.",
        Scope::Partial => "Edit pending. Part of this edit is already in the publication.",
        Scope::Uncertain => "Edit pending. Verity cannot verify how much of the edit was applied.",
    }
    .to_owned();
    if b.pending_docket() {
        message.push_str(" Escape discards only the Docket entry.");
    } else if b.preview_held() {
        message.push_str(" Escape cancels only the preview.");
    }
    message
}

impl Book<'_> {
    pub(in crate::book) fn save_status(&self, e: &Editor) -> Status {
        status(
            self.input_work(e),
            self.changes.dirty || self.changes.history_dirty,
            self.disk.path.is_some(),
            self.disk.storage.attempt_state(),
        )
    }
    fn resize_action(&self) -> &'static str {
        if self.retry_available() {
            "Retry Sync (F5)."
        } else {
            "Cannot verify the resize."
        }
    }

    pub(crate) fn pending_message(&self) -> Option<String> {
        #[cfg(test)]
        if let Some(DisplayOverride(display)) = DISPLAY.get() {
            return display.map(str::to_owned);
        }
        #[cfg(test)]
        if let Some(stop) = &self.refused.interrupted {
            let message = interrupted_message(self, stop.scope);
            return Some(self.recovery_message(message, &stop.feedback));
        }
        if let Some(stop) = self
            .refused
            .resume
            .as_ref()
            .filter(|stop| stop.resize.is_some())
        {
            let reason = stop.latest.as_ref().unwrap_or(&stop.cause);
            return Some(format!(
                "Unsaved resize. {} Compare and recover (F7). {reason}",
                self.resize_action()
            ));
        }
        if let Some(stop) = &self.refused.resume {
            let message = self.stopped_message(stop);
            return Some(self.recovery_message(message, &stop.feedback));
        }
        let refusal = self.refused.failed_input.as_ref()?;
        let failed = refusal.feedback();
        let mut message = String::from("Edit pending. Your text is still here. ");
        if failed.add_refused {
            message.push_str("No page was added. ");
        }
        let cancel_entry = self.docket_access() == crate::editing::docket::Access::CancelOnly;
        if cancel_entry {
            message.push_str("Escape discards only the Docket entry. ");
        } else if self.transform.settlement == crate::editing::gesture::Settlement::CancelFirst {
            message.push_str("Escape cancels only the preview. Then retry with F5. ");
        } else if !failed.changed_target {
            message.push_str("Retry edit (F5). ");
        }
        if failed.changed_target {
            message.push_str("The original target changed. Check it before retrying.");
        } else {
            message.push_str(&refusal.cause);
        }
        Some(self.recovery_message(message, failed))
    }
    fn recovery_message(
        &self,
        mut message: String,
        failed: &crate::editing::pending::Feedback,
    ) -> String {
        if let Some(warning) = warning(self.disk.storage.attempt_state()) {
            message.push(' ');
            message.push_str(warning);
        }
        if failed.has_composition() {
            message.push_str(" Uninserted text: ");
            message.push_str(&failed.composed);
            message.push_str(&failed.preedit);
            message.push_str(" · Ctrl+C to copy this text before retrying.");
        } else if failed.copied {
            message.push_str(" Text copied without formatting.");
        } else {
            message.push_str(" Ctrl+C copies pending story text without formatting.");
        }
        message
    }

    pub(crate) fn pending_error(&self) -> String {
        self.pending_message()
            .unwrap_or_else(|| "Edit pending".into())
    }
    pub(in crate::book) fn explain(&self, reason: Reason) -> String {
        match reason {
            Reason::Pending => return self.pending_error(),
            Reason::Preview => "Confirm or cancel the preview first",
            Reason::NoRetry => "No pending edit to retry",
            Reason::Docket => "Apply the Docket edit or press Escape first",
            Reason::CancelDocket => {
                "Escape cancels the Docket entry only. Your text stays pending."
            }
            Reason::Rotation => "Apply or cancel the rotation first",
            Reason::Drag => "Finish the drag first",
            Reason::Field => "Confirm or cancel the field first",
            Reason::LinkedResize => "Cancel the linked frame preview with Escape before retrying.",
            Reason::Composition => "Copy the uninserted text with Ctrl+C before retrying.",
            Reason::Changed => "Page or story changed. The pending edit has not been applied.",
        }
        .into()
    }

    pub(in crate::book) fn add_stopped(reason: &str) -> String {
        format!("No page was added. {reason}")
    }
}
impl Chrome<'_, '_> {
    pub(super) fn edit_status(&mut self, b: &Book, bar: &Bar, (width, y): (i64, i64)) -> R<()> {
        let state = b.save_status(self.e);
        let color = if state.attention() { 12 } else { 11 };
        self.text(state.label(), (width - 142, y + 25), (14, color, true));
        if let Some(message) = b.pending_message() {
            self.save_banner(&message, width, y);
            return Ok(());
        }
        if !b.transform.uninserted.is_empty() {
            let message = format!(
                "Uninserted text: {} · Ctrl+C copies it before you finish the preview.",
                b.transform.uninserted
            );
            self.save_banner(&message, width, y);
            return Ok(());
        }
        if b.preview_held() {
            self.save_banner(
                "Text applied. Enter confirms the preview. Escape cancels it.",
                width,
                y,
            );
            return Ok(());
        }
        if state == Status::Storage
            && b.has_input(self.e)
            && let Some(warning) = warning(b.disk.storage.attempt_state())
        {
            self.save_banner(&format!("Edit pending. {warning}"), width, y);
            return Ok(());
        }
        if b.visit_pending() && state != Status::Storage && !bar.message.is_empty() {
            self.save_banner(&bar.message, width, y);
            return Ok(());
        }
        let hint = if b.transform.enabled {
            b.transform.hint()
        } else if b.selected().is_some() {
            "Drag to move   /   Lower right to resize"
        } else {
            bar::tool_hint(self.e)?
        };
        let browse = format!(
            "Editing page {}   /   Click a page to switch",
            b.work.number(b.page)
        );
        let note = if !bar.preedit.is_empty() {
            &bar.preedit
        } else if !bar.message.is_empty() {
            &bar.message
        } else if b.visible_page() != b.page {
            &browse
        } else if !bar.report.is_empty() && state != Status::Editing {
            &bar.report
        } else {
            hint
        };
        if state != Status::Editing
            && let Some(message) = save_notice(bar)
        {
            self.save_banner(message, width, y);
            return Ok(());
        }
        let short = note
            .chars()
            .take(((width - 927).max(0) / 9) as usize)
            .collect::<String>();
        self.text(
            &short,
            (756, y + 25),
            (14, if bar.message.is_empty() { 11 } else { 12 }, false),
        );
        Ok(())
    }
}

impl Book<'_> {
    fn stopped_message(&self, stop: &crate::book::acceptance::Stopped) -> String {
        let mut message = interrupted_message(self, stop.scope());
        if stop.feedback.add_refused {
            message.push_str(" No manual page was added.")
        }
        if self.retry_available() {
            message.push_str(" Retry edit (F5).")
        }
        if self.can_withdraw() {
            message.push_str(" Undo pending edit (F4).")
        }
        message.push(' ');
        message.push_str(&stop.cause);
        if let Some(err) = &stop.latest
            && *err != stop.cause
        {
            message.push(' ');
            message.push_str(err);
        }
        message
    }
}
