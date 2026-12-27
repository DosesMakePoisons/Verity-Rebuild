//! Route a pointer press or hover on the studio chrome to the action it names.
use super::{Do, commands, quick, row_at};
use crate::book::{App, R, bar};

impl App<'_> {
    pub(crate) fn over_visit_control(&self, (x, y): (i64, i64)) -> bool {
        let Some(b) = &self.book else { return false };
        b.viewing.missed_visit.is_some()
            && (0..i64::from(bar::STRIP)).contains(&y)
            && !self.drag
            && self.bar.menu.is_none()
            && self.bar.proof.is_none()
            && !b.has_preview(&self.editor)
            && !b.field_active()
            && !self.docks.dragging()
            && commands(b, &self.docks, i64::from(self.view.size.0))
                .iter()
                .any(|item| item.contains(x) && matches!(item.action, Do::FollowUp(..)))
    }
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
}
