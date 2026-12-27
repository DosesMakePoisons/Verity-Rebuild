//! Page fields print the settled label. A reference can still name a page
//! whose own printed number is hidden.
use super::*;

// Keep only fingerprints of derived lines with the cached pixels. A title
// edit can change another page without changing that page's stored fields.
pub(in crate::book) type Displays = Vec<(usize, [u8; 32])>;

impl Book<'_> {
    pub(in crate::book) fn displays(&self, page: usize) -> Displays {
        let mut lines = Vec::new();
        let on_page = |t: &Text| t.frames.iter().any(|f| f.page == page);
        for (i, t) in self
            .work
            .doc
            .stories
            .iter()
            .enumerate()
            .filter(|(_, t)| on_page(t))
        {
            let values = self
                .preview_lines(i, t)
                .unwrap_or_else(|_| vec![String::new()]);
            lines.extend(values.iter().map(|line| (i, fingerprint(line.as_bytes()))));
        }
        lines
    }

    fn preview_lines(&self, i: usize, t: &Text) -> R<Vec<String>> {
        let values = self.field_lines(t)?;
        if values.is_empty() && self.work.has_inline(i) {
            return self.inline_labels(t);
        }
        Ok(values)
    }

    pub(in crate::book) fn invalidate_fields(&self) {
        let mut previews = self.viewing.previews.borrow_mut();
        for (page, entry) in previews.iter_mut().enumerate() {
            entry.take_if(|(_, _, old)| self.displays(page) != *old);
        }
    }
}

pub(in crate::book) fn padded(side: &Side) -> String {
    if side.label.len() == 1 && side.label.as_bytes()[0].is_ascii_digit() {
        format!("0{}", side.label)
    } else {
        side.label.clone()
    }
}

pub(in crate::book) fn number(side: &Side, long: bool, total: usize) -> Option<String> {
    if !side.visible {
        return None;
    }
    Some(if long {
        format!("Page {} of {total}", side.label)
    } else {
        padded(side)
    })
}

impl Book<'_> {
    pub(in crate::book) fn link_label(&self, d: Dest) -> String {
        self.route(d)
            .map_or_else(|_| "?".into(), |r| padded(r.side))
    }

    pub(in crate::book) fn field_dest(&self, t: &Text) -> Option<Dest> {
        let dest = self.field_target(t, self.work.role(t)?)?;
        self.route(dest).ok()?;
        Some(dest)
    }

    // Within one page keep the native heading order. Across pages use
    // physical positions, since several headings can have the same folio.
    pub(super) fn field_target(&self, t: &Text, role: &Role) -> Option<Dest> {
        if !matches!(role, Role::Running) {
            return self.work.bound_dest(role);
        }
        latest(self, self.page_route(t.frames[0].page).ok()?.physical)
    }
}

fn latest(book: &Book, end: usize) -> Option<Dest> {
    let mut last = None;
    let mut position = 0;
    for (d, _) in book.work.entries(1) {
        let at = book.route(d).ok()?.physical;
        if (position..=end).contains(&at) {
            position = at;
            last = Some(d);
        }
    }
    last
}
