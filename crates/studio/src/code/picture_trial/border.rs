//! One page border refers to one object in the private draft. Read the
//! current trim and artwork on demand, so resizing either updates the repeats.
//! Used by: the border inspector, Docket blocks and decorative previews.
mod read;
mod repeat;
use super::{Boolean, Cell, Check, Diagnostic, Draft, Preview, Region, Request, Side};
pub use read::{BORDER_FIELDS, BorderField, BorderTerm};
pub use repeat::{BorderLayout, EdgeRun, Mark, PREVIEW_LIMIT};
use verity_document::Identity;
use verity_numbers::length::Length;

type ResultOf<T> = Result<T, &'static str>;
const TRIM: &str = "Set a page size before adding a border.";
const SOURCE: &str = "Choose a picture or shape in this draft to repeat.";
const DISTANCE: &str = "Choose a gap and inset of zero or more.";
const RANGE: &str = "This border extends beyond the page grid.";

/// A live decorative repeat. Used by: page controls and the proposed border block.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Border {
    /// Identity of the original placement or path.
    pub repeat: Identity,
    /// Edge-to-edge distance between consecutive marks.
    pub gap: Length,
    /// Clearance from trim to the outer edge of the decoration.
    pub inset: Length,
    /// None repeats around all four sides.
    pub edge: Option<Side>,
    /// Place each corner once or leave its space empty. A single edge
    /// remembers this setting for the next full border.
    pub corners: bool,
}

impl Border {
    /// Start with one mark at each corner and touching repeats around the page.
    /// Used by: initial inspector values and omitted Docket fields.
    pub fn new(repeat: Identity) -> Self {
        Self {
            repeat,
            gap: Length::ZERO,
            inset: Length::ZERO,
            edge: None,
            corners: true,
        }
    }
}

impl Draft {
    /// The authored border relationship. Used by: inspector selection.
    pub fn border(&self) -> Option<Border> {
        self.border
    }

    /// Set a complete border or remove it with None. Used by: the visual controls.
    /// # Errors
    /// Reject missing artwork, invalid distances or missing page trim.
    pub fn set_border(&self, rule: Option<Border>) -> Check<Preview> {
        let mut request = Request::new(self, "");
        request.next.border = rule;
        request.finish()
    }

    /// Inspect the current border without allocating placements for each repeat.
    /// Used by: preview, corner feedback and fit questions.
    /// # Errors
    /// Report unavailable trim, artwork or geometry outside the page grid.
    pub fn border_layout(&self) -> ResultOf<Option<BorderLayout>> {
        let Some(rule) = self.border else {
            return Ok(None);
        };
        let page = self.page().ok_or(TRIM)?;
        let art = self.border_art(rule.repeat)?;
        BorderLayout::fit(rule, page, art).map(Some)
    }

    pub(super) fn border_changed(&self, before: &Self, changed: &[Identity]) -> bool {
        self.border != before.border
            || self
                .border
                .is_some_and(|rule| self.page != before.page || changed.contains(&rule.repeat))
    }

    pub(super) fn check_border(&self, before: &Self) -> Check<()> {
        let Some(rule) = self.border else {
            return Ok(());
        };
        let error = |why: &'static str| Diagnostic::at("", 0..0, why);
        if rule.gap < Length::ZERO || rule.inset < Length::ZERO {
            return Err(error(DISTANCE));
        }
        if self.picture(rule.repeat).is_none() && self.compound(rule.repeat).is_none() {
            return Err(error(SOURCE));
        }
        if self.border != before.border
            || self.page != before.page
            || self.picture(rule.repeat) != before.picture(rule.repeat)
            || self.compound(rule.repeat) != before.compound(rule.repeat)
        {
            self.border_layout().map_err(error)?;
        }
        Ok(())
    }
}
