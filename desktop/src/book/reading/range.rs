//! Check that the selected pages include complete inserts, linked stories and referenced equations.
use super::{R, Role, Text};
use crate::book::Publication;

impl Publication {
    pub(super) fn check_reading_range(&self, pages: &[usize]) -> R<()> {
        self.check_reading_parts(pages)?;
        if pages.len() == self.paging.order.len() {
            return Ok(());
        }
        for story in &self.doc.stories {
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
            .any(|f| self.paging.order.contains(&f.page) && !pages.contains(&f.page))
        {
            return Err("Include the entire linked story".into());
        }
        if let Some(Role::Equation(id)) = self.role(story)
            && !pages
                .iter()
                .any(|&p| self.doc.pages[p].equation_ids().any(|k| k == *id))
        {
            return Err("Include the referenced equation".into());
        }
        Ok(())
    }
}
