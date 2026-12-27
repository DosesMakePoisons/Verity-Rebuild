//! Status-bar wording for a finished page command: the line that confirms the
//! change and any overflow warning that follows it. `pages` calls `report_page`
//! only after the command has been accepted. No rule or permission lives here.
use super::{Book, pages::Action};
use crate::App;

impl App<'_> {
    pub(super) fn report_page(&mut self, cmd: Action, n: usize) {
        let b = self.book.as_ref().unwrap();
        self.bar.report = b.page_feedback(cmd, n);
        if let Err(warning) = b.work.check_overflow() {
            self.bar.report.push_str("   /   ");
            self.bar.report.push_str(&warning);
        }
    }
}

impl Book<'_> {
    fn page_feedback(&self, cmd: Action, n: usize) -> String {
        if !matches!(cmd, Action::Delete) {
            return "Pages updated   /   Ctrl+Z to undo".into();
        }
        if self.work.doc.pages[n].auto.is_some() {
            return "Page deleted. Overflow can create a replacement. Ctrl+Z to undo".into();
        }
        if self
            .work
            .doc
            .stories
            .iter()
            .any(|t| t.frames.len() > 1 && t.frames.iter().any(|f| f.page == n))
        {
            return "Deleted page retained in thread history. Ctrl+Z restores it".into();
        }
        "Page deleted   /   Ctrl+Z to undo".into()
    }
}
