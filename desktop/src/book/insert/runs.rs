//! The presence of a table can change reading order even on a sheet
//! already customised with unrelated artwork.
use super::*;

impl Book<'_> {
    pub(in crate::book) fn table_parts(&self) -> Vec<(usize, String, usize)> {
        (0..self.work.doc.pages.len())
            .flat_map(|slot| {
                self.page_inserts(slot)
                    .filter(|p| p.model.together())
                    .map(move |p| (slot, p.group.clone(), p.index))
            })
            .collect()
    }

    // Only protect links that existed before this command and still have
    // both sheets. Deletion and edits to the table itself have separate rules.
    pub(in crate::book) fn protect_tables(&self, before: &[usize], editing: Option<&str>) -> R<()> {
        if before
            .iter()
            .any(|&start| self.would_split(start, before, editing))
        {
            return Err("This would split a table. Choose a page outside the table or allow a gap in its editor.".into());
        }
        Ok(())
    }
    fn would_split(&self, start: usize, before: &[usize], editing: Option<&str>) -> bool {
        self.page_inserts(start).any(|p| {
            p.index == 0
                && p.model.together()
                && Some(p.group.as_str()) != editing
                && self.contents_source(start).is_some()
                && self.split_run(before, &p.group)
        })
    }
    fn split_run(&self, before: &[usize], group: &str) -> bool {
        let parts = self.insert_parts(group);
        parts
            .iter()
            .zip(parts.iter().skip(1))
            .any(|(&(i, left), &(j, right))| {
                i.checked_add(1) == Some(j)
                    && before.windows(2).any(|w| w == [left, right])
                    && self.work.paging.order.get(self.rank(left) + 1) != Some(&right)
            })
    }
}
