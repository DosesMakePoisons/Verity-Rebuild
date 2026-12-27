//! Check that the selected pages include complete inserts, linked stories and referenced equations.
use super::{Book, R, Role, Text};

impl Book<'_> {
    pub(super) fn check_reading_range(&self, pages: &[usize]) -> R<()> {
        self.check_reading_parts(pages)?;
        if pages.len() == self.work.paging.order.len() {
            return Ok(());
        }
        for story in &self.work.doc.stories {
            self.check_story_range(story, pages)?;
        }
        Ok(())
    }

    fn check_story_range(&self, story: &Text, pages: &[usize]) -> R<()> {
        if !story.frames.iter().any(|f| pages.contains(&f.page)) {
            return Ok(());
        }
        if story
            .frames
            .iter()
            .any(|f| self.work.paging.order.contains(&f.page) && !pages.contains(&f.page))
        {
            return Err("Include the entire linked story".into());
        }
        if let Some(Role::Equation(id)) = self.role(story)
            && !pages
                .iter()
                .any(|&p| self.work.doc.pages[p].equation_ids().any(|k| k == *id))
        {
            return Err("Include the referenced equation".into());
        }
        Ok(())
    }
}
