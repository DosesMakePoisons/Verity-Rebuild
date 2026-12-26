//! Continue exactly the recorded change, then update the view.
use super::*;
impl App<'_> {
    pub(crate) fn press_sync(&mut self) -> R<()> {
        self.execute(Do::RetryEdit)
    }

    pub(crate) fn over_sync_control(&self, (x, y): (i64, i64)) -> bool {
        let Some(b) = self.book.as_ref() else {
            return false;
        };
        (0..i64::from(bar::STRIP)).contains(&y)
            && commands(b, &self.docks, i64::from(self.view.size.0))
                .iter()
                .any(|button| button.contains(x) && matches!(button.action, Do::RetryEdit))
    }
    pub(super) fn retry_resize(&mut self, previous: usize) -> R<()> {
        let b = self.book.as_mut().ok_or("Open a publication")?;
        b.retry_edit(&mut self.editor)?;
        self.bar.message.clear();
        self.display_frame();
        self.follow_resize(previous);
        self.refresh("Resize applied");
        Ok(())
    }
}
