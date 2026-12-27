//! The open publication: its pages, text and pictures, its page and artwork Undo, and where
//! everything falls. The window, the text editors and the file stay in Book.
use super::{Capture, Editor, Issue, R, Text, art, magazine, native, overflow, threads};
use crate::publication_format::PublicationFormat;

/// The work itself, apart from how it is shown or saved. Used by Book.
pub(super) struct Publication {
    /// What new pages and pictures start with.
    pub(super) format: PublicationFormat,
    /// The pages, text and pictures the window reads and edits.
    pub(super) doc: Issue,
    /// The checked form of the same work, which saving relies on.
    pub(super) live: native::Live,
    /// Links set inside running text.
    pub(super) inline: Vec<threads::Inline>,
    /// Undo and Redo for pages and artwork. Each text editor keeps its own.
    pub(super) art: art::History,
    pub(super) paging: overflow::Paging,
    /// Extra records a file may carry, such as measurements and picture notes. An older or
    /// plainer file has none.
    pub(super) optional: magazine::Parts,
    pub(super) extension_required: bool,
}

impl Publication {
    /// A text editor for one of this work's stories, following its format.
    pub(super) fn editor<'a>(&self, cap: &'a Capture, t: &Text) -> R<Editor<'a>> {
        self.live.editor(cap, t, self.format.indent)
    }
}
