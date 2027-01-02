//! What Book remembers about showing its pages: the sheet being browsed, the small page
//! pictures and any display step still waiting. Nothing here is saved.
use super::{Page, pages, studio};
use crate::editor::Mark;
use std::cell::RefCell;

/// Used by Book and its page, scroll and frame routes.
pub(crate) struct Viewing {
    /// The sheet in view when it was chosen apart from the page being edited. The two can match.
    pub(super) browse: Option<usize>,
    pub(super) previews: studio::Previews,
    /// A page command that finished but could not show its page.
    pub(super) missed_visit: Option<Box<pages::Missed>>,
    pub(crate) frame_display: Option<FrameDisplay>,
    pub(crate) insert_display: Option<InsertDisplay>,
    /// The margin marks last drawn for stories other than the one being edited, in canvas
    /// pixels. A pointer move is tested against what is on the screen, and places no story.
    pub(super) marks: RefCell<Vec<Mark>>,
}

impl Viewing {
    pub(super) fn new(pages: &[Page]) -> Self {
        Self {
            browse: None,
            previews: vec![None; pages.len()].into(),
            missed_visit: None,
            frame_display: None,
            insert_display: None,
            marks: RefCell::default(),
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
