//! What Book remembers about showing its pages: the sheet being browsed, the small page
//! pictures and any display step still waiting. Nothing here is saved.
use super::{Page, pages, studio};

/// Used by Book and its page, scroll and frame routes.
pub(crate) struct Viewing {
    /// The sheet in view when it was chosen apart from the page being edited. The two can match.
    pub(super) browse: Option<usize>,
    pub(super) previews: studio::Previews,
    /// A page command that finished but could not show its page.
    pub(super) missed_visit: Option<Box<pages::Missed>>,
    pub(crate) frame_display: Option<FrameDisplay>,
    pub(crate) insert_display: Option<InsertDisplay>,
}

impl Viewing {
    pub(super) fn new(pages: &[Page]) -> Self {
        Self {
            browse: None,
            previews: vec![None; pages.len()].into(),
            missed_visit: None,
            frame_display: None,
            insert_display: None,
        }
    }
}

/// How far showing a resized frame has got.
pub(crate) enum FrameDisplay {
    Requested,
    Retrying,
    Follow(usize),
}

/// How far showing a new insert has got.
pub(crate) enum InsertDisplay {
    Requested,
    Retrying,
}
