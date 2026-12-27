//! Link identity and occurrence resolution for inline cross-references.
//! A link names its target story and paragraph serial, and one "See page"
//! occurrence by provenance origin and offset. Everything here reads the
//! book. It writes no link, story, position or history state.
//! Used by the parent `threads` for labels and projection, and by the rest
//! of `book` for hit testing and link checks.
use super::{Dest, Inline};
use crate::book::Publication;
use crate::book::{Book, ParagraphData, Text};

impl Book<'_> {
    pub(in crate::book) fn inline_at(&self, t: &Text, (j, byte): (usize, usize)) -> Option<Dest> {
        let p = t.paragraphs.get(j)?;
        let link = self
            .work
            .inline
            .iter()
            .filter(|l| l.source == t.id)
            .find(|l| locate(l, p).is_some_and(|a| (a..a + 9 + l.digits).contains(&byte)))?;
        let dest = self.work.resolve_link(link)?;
        self.route(dest).ok()?;
        Some(dest)
    }
}

impl Publication {
    pub(super) fn resolve_link(&self, l: &Inline) -> Option<Dest> {
        self.find_dest(&l.target, l.serial)
    }
    pub(in crate::book) fn inline_targets_resolve(&self) -> bool {
        self.inline.iter().all(|link| {
            self.destination(&link.source)
                .and_then(|i| find_link(&self.doc.stories[i], link))
                .is_some()
                && self.resolve_link(link).is_some()
        })
    }
    pub(in crate::book) fn find_dest(&self, key: &str, serial: Option<u64>) -> Option<Dest> {
        let i = self.destination(key)?;
        self.entries(3)
            .into_iter()
            .map(|(d, _)| d)
            .find(|d| d.0 == i && d.1.map(|j| self.doc.stories[i].paragraphs[j].serial) == serial)
    }
}

fn locate(link: &Inline, p: &ParagraphData) -> Option<usize> {
    if !(1..=20).contains(&link.digits) {
        return None;
    }
    let mut start = 0;
    for span in &p.origins {
        let delta = link.offset.checked_sub(span.offset);
        if span.origin == link.origin && delta.is_some_and(|d| d < span.end - start) {
            let at = start + delta?;
            let end = at + 9 + link.digits;
            let text = p.text.get(at..end)?;
            return (text.starts_with("See page ")
                && text.as_bytes()[9..].iter().all(u8::is_ascii_digit)
                && end <= span.end)
                .then_some(at);
        }
        start = span.end;
    }
    None
}

pub(super) fn find_link(t: &Text, l: &Inline) -> Option<(usize, usize)> {
    t.paragraphs
        .iter()
        .enumerate()
        .find_map(|(j, p)| Some((j, locate(l, p)?)))
}
