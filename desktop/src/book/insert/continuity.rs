//! Keep the manual sequence intact. Only defer automatic siblings already
//! between a table's first sheet and its contiguous manual continuations.
use super::*;

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub(super) enum Placement {
    #[default]
    Legacy,
    Together,
    FixedStart,
    FixedContents,
    BothFixed,
    AfterContents,
    AllowGap,
}

impl Placement {
    pub(super) fn legacy(&self) -> bool {
        *self == Self::Legacy
    }
}
impl Model {
    pub(super) fn together(&self) -> bool {
        self.kind == "Table" && !matches!(self.placement, Placement::Legacy | Placement::AllowGap)
    }

    pub(super) fn alternate(&self, b: &Book, group: &str, count: usize) -> R<bool> {
        if self.kind != "Table" || self.placement != Placement::AfterContents {
            return Ok(false);
        }
        let parts = b.work.insert_parts(group);
        let Some(&(_, start)) = parts.first() else {
            return Ok(self.table_start(b, count)? != b.page);
        };
        if count > 1 && b.work.last_sibling(start) != start && !self.retained(b, group, &parts) {
            return Err(
                "An existing table cannot change its start. Keep it together or allow a gap."
                    .into(),
            );
        }
        Ok(false)
    }
    pub(super) fn table_start(&self, b: &Book, count: usize) -> R<usize> {
        if self.kind != "Table" || self.placement != Placement::AfterContents || count < 2 {
            return Ok(b.page);
        }
        let last = b.work.last_sibling(b.page);
        if last == b.page {
            return Err(
                "Choose a table start with another automatic contents page after it.".into(),
            );
        }
        Ok(last)
    }
    // A later contents page can follow a run already accepted on the last
    // sibling. Editing cells keeps that start and the existing arrangement.
    fn retained(&self, b: &Book, group: &str, parts: &[(usize, usize)]) -> bool {
        let start = parts[0].1;
        parts.len() > 1
            && b.work.paging.order.get(b.work.rank(start) + 1) == Some(&parts[1].1)
            && b.work
                .page_inserts(start)
                .any(|p| p.group == group && p.index == 0 && p.model.placement == self.placement)
    }
    pub(super) fn check_start(
        &self,
        b: &Book,
        (group, parts): (&str, &[(usize, usize)]),
        count: usize,
    ) -> R<()> {
        let start = parts[0].1;
        if self.kind != "Table"
            || count < 2
            || b.work.last_sibling(start) == start
            || self.retained(b, group, parts)
        {
            return Ok(());
        }
        match self.placement {
            Placement::FixedContents => Err(
                "Contents position fixed. Choose Start after contents for a new table or allow a gap."
                    .into(),
            ),
            Placement::BothFixed => Err(
                "Both positions are fixed. Release a lock or explicitly allow a gap.".into(),
            ),
            _ => Ok(()),
        }
    }

    pub(super) fn verify_table(&self, b: &Book, parts: &[(usize, usize)]) -> R<()> {
        if !self.together() || b.work.contents_source(parts[0].1).is_none() {
            return Ok(());
        }
        let start = b.work.rank(parts[0].1);
        if parts
            .iter()
            .enumerate()
            .any(|(i, &(_, slot))| b.work.paging.order.get(start + i) != Some(&slot))
        {
            return Err(
                "Another page prevents a continuous table. Check page order or allow a gap.".into(),
            );
        }
        Ok(())
    }
}

impl Publication {
    pub(super) fn contents_source(&self, start: usize) -> Option<&str> {
        let sheet = &self.doc.pages[start];
        if let Some(a) = &sheet.auto {
            return (!self.sequence().pages.contains(&start)).then_some(&a.source);
        }
        sheet.fields.iter().find_map(|(id, role)| match role {
            fields::Role::Contents(_) => Some(id.as_str()),
            fields::Role::Continue(source) => Some(source.as_str()),
            _ => None,
        })
    }

    pub(super) fn last_sibling(&self, start: usize) -> usize {
        let Some(source) = self.contents_source(start) else {
            return start;
        };
        let seq = self.sequence();
        let manual = seq.pages.contains(&start);
        self.paging
            .order
            .iter()
            .copied()
            .filter(|&slot| {
                (manual || slot > start)
                    && !seq.pages.contains(&slot)
                    && self.doc.pages[slot]
                        .auto
                        .as_ref()
                        .is_some_and(|p| p.source == source)
            })
            .max()
            .unwrap_or(start)
    }

    pub(in crate::book) fn arrange_tables(&self, display: &mut [usize]) {
        for at in 0..display.len() {
            self.arrange_start(display[at], &mut display[at + 1..]);
        }
    }
    fn arrange_start(&self, start: usize, tail: &mut [usize]) {
        let mut tables = self
            .page_inserts(start)
            .filter(|p| p.index == 0 && p.model.together())
            .peekable();
        if tables.peek().is_none() {
            return;
        }
        let Some(source) = self.contents_source(start) else {
            return;
        };
        for part in tables {
            self.defer_siblings(tail, source, &part.group);
        }
    }

    fn defer_siblings(&self, tail: &mut [usize], source: &str, group: &str) {
        let seq = self.sequence();
        let gap = tail
            .iter()
            .take_while(|&&slot| {
                !seq.pages.contains(&slot)
                    && self.doc.pages[slot]
                        .auto
                        .as_ref()
                        .is_some_and(|a| a.source == source)
            })
            .count();
        if gap == 0 {
            return;
        }
        let count = tail[gap..]
            .iter()
            .enumerate()
            .take_while(|&(i, &slot)| {
                seq.pages.contains(&slot)
                    && self
                        .page_inserts(slot)
                        .any(|p| p.group == group && p.index == i + 1)
            })
            .count();
        tail[..gap + count].rotate_left(gap);
    }
}
