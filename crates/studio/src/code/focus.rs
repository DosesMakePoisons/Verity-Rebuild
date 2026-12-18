//! Presentation of one mapped variable in any visible asset, including a new draft.
//! Used by: Docket previews. Ranges always belong to the supplied source revision.
use super::Diagnostic;
use std::ops::Range;

type Span = Range<usize>;

/// Presentation ranges in the preview's UTF-8 source. Clear both when editing ends.
/// Used by: visible Docket panes.
#[derive(Debug, PartialEq, Eq)]
pub struct Focus {
    /// Lightly tinted declaration. Used by: the Docket background.
    pub block: Span,
    /// The live gray variable, including its sign. Used by: the Docket foreground.
    pub number: Span,
}

/// A checked substitution in a detached source buffer. No parsing or persistence.
/// Used by: Studio previews of typed values and other mapped asset fields.
pub struct Edit<'a> {
    source: &'a str,
    block: Span,
    pub(super) range: Span,
    text: &'a str,
}

impl<'a> Edit<'a> {
    /// Bind the active field to the host's block and source from the same revision.
    /// Used by: visual tools and the numeric editor before showing transient changes.
    /// # Errors
    /// Reject reversed, out-of-block or invalid UTF-8 boundaries.
    pub fn new(
        source: &'a str,
        block: Span,
        range: Span,
        text: &'a str,
    ) -> Result<Self, Diagnostic> {
        if source.get(block.clone()).is_none()
            || source.get(range.clone()).is_none()
            || range.start < block.start
            || range.end > block.end
        {
            return Err(Diagnostic::at(
                source,
                0..0,
                "Select the field again in the current draft.",
            ));
        }
        Ok(Self {
            source,
            block,
            range,
            text,
        })
    }

    /// Replace only the mapped occurrence and return the updated highlight ranges.
    /// Used by: exposed Docket panes. Unfinished input stays visible during the gesture.
    pub fn project(&self) -> (String, Focus) {
        let focus = Focus {
            block: self.block.start..self.shift(self.block.end),
            number: self.range.start..self.shift(self.range.end),
        };
        (self.source(), focus)
    }

    pub(super) fn source(&self) -> String {
        let mut updated = self.source.to_owned();
        updated.replace_range(self.range.clone(), self.text);
        updated
    }

    pub(super) fn shift(&self, pos: usize) -> usize {
        if pos < self.range.end {
            return pos;
        }
        pos.saturating_sub(self.range.len())
            .saturating_add(self.text.len())
    }
}
