//! Borrow a capture or share the same retained publication across restored versions.
use super::{Arc, Document};
#[derive(Clone, Debug)]
pub(super) enum Source<'a> {
    Borrowed(&'a Document),
    Shared(Arc<Document>),
}
impl std::ops::Deref for Source<'_> {
    type Target = Document;
    fn deref(&self) -> &Document {
        match self {
            Self::Borrowed(doc) => doc,
            Self::Shared(doc) => doc,
        }
    }
}
impl Source<'_> {
    pub(super) fn same(&self, other: &Self) -> bool {
        let left: &Document = self;
        let right: &Document = other;
        std::ptr::eq(left, right)
    }
}
