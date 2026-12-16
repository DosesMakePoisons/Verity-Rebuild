//! Compare supplied soft breaks without treating line numbers as authored identities.
//! Used by: in-memory reflow review.
use super::{Paragraph, Question};
use std::ops::Range;

/// Refusals during comparison of two computed line sets.
/// Used by: hosts deciding when to ask for a new selection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BreakError {
    /// Soft breaks must be strictly increasing interior UTF-8 scalar boundaries.
    Boundary,
    /// The requested gap does not exist.
    Missing,
    /// The paragraph identity, text or attachment sequence changed.
    SourceChanged,
}

/// Checked soft breaks for an entire paragraph, with no start or end sentinel.
/// Used by: comparison of supplied results. This does not certify grapheme validity.
#[derive(Debug)]
pub struct Breaks<'a> {
    paragraph: &'a Paragraph,
    offsets: &'a [usize],
}

/// Extent of a proposed gap adjustment within this result.
/// Used by: inspectors highlighting exactly which gaps would be affected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reach {
    /// Only the selected gap.
    One,
    /// This gap and all subsequent gaps in the paragraph.
    Following,
    /// Every internal gap in the paragraph.
    Paragraph,
}

/// Where the two sides of a former gap now fall.
/// Used by: reflow review. No ambiguous change is applied automatically.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Retarget {
    /// Both sides still meet at the same byte boundary, now at this gap index.
    Exact(usize),
    /// The adjacent scalars now occupy one line. The former gap no longer exists.
    Merged {
        /// Gap after the preceding scalar's new line, if present.
        preceding: Option<usize>,
        /// Gap before the following scalar's new line, if present.
        following: Option<usize>,
    },
}

impl Question<'_> {
    /// Check engine-supplied internal soft breaks. Empty text has no internal gap.
    /// # Errors
    /// Rejects endpoints, duplicate, reversed and interior scalar offsets.
    pub fn breaks<'b>(&'b self, offsets: &'b [usize]) -> Result<Breaks<'b>, BreakError> {
        let text = self.paragraph().text();
        check_offsets(text, offsets)?;
        Ok(Breaks {
            paragraph: self.paragraph(),
            offsets,
        })
    }
}

impl Breaks<'_> {
    /// Zero-based half-open range of gap indices to review in this result.
    /// # Errors
    /// The selected gap must exist even for a paragraph-wide adjustment.
    pub fn affected(&self, gap: usize, reach: Reach) -> Result<Range<usize>, BreakError> {
        self.offsets.get(gap).ok_or(BreakError::Missing)?;
        Ok(match reach {
            Reach::One => gap..gap.checked_add(1).ok_or(BreakError::Missing)?,
            Reach::Following => gap..self.offsets.len(),
            Reach::Paragraph => 0..self.offsets.len(),
        })
    }

    /// Compare both sides of the old gap under the new wrapping.
    /// Role and style may change. A duplicate with identical words is a different target.
    /// # Errors
    /// Requires an existing old gap and unchanged authored source on the same paragraph.
    pub fn compare(&self, gap: usize, new: &Breaks<'_>) -> Result<Retarget, BreakError> {
        let at = self.offsets.get(gap).ok_or(BreakError::Missing)?;
        let a = self.paragraph;
        let b = new.paragraph;
        if !a.same_paragraph(b) || a.text() != b.text() || a.attachments() != b.attachments() {
            return Err(BreakError::SourceChanged);
        }
        match new.offsets.binary_search(at) {
            Ok(i) => Ok(Retarget::Exact(i)),
            Err(i) => Ok(Retarget::Merged {
                preceding: new.offsets.get(i).map(|_| i),
                following: i.checked_sub(1),
            }),
        }
    }
}

fn check_offsets(text: &str, offsets: &[usize]) -> Result<(), BreakError> {
    let mut previous = 0;
    for &at in offsets {
        if at == text.len() || text.get(previous..at).is_none_or(str::is_empty) {
            return Err(BreakError::Boundary);
        }
        previous = at;
    }
    Ok(())
}
