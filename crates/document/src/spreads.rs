//! Docket-relative positions. A spread never borrows a page from its neighbour.
//! Used by the Studio canvas, navigation and Pages panel.
use crate::Facing;

impl Facing {
    /// Zero-based spread containing a zero-based page position in this docket.
    /// Used by Studio page navigation and thumbnail placement.
    pub fn spread_index(self, page: usize) -> usize {
        match self {
            Self::Single => page,
            Self::FirstLeft => page / 2,
            Self::FirstRight => page.div_ceil(2),
        }
    }

    /// Number of spreads occupied by the given page count, including any singletons.
    /// Used by Studio scrolling and thumbnail layout.
    pub fn spread_count(self, pages: usize) -> usize {
        pages
            .checked_sub(1)
            .map_or(0, |last| self.spread_index(last).saturating_add(1))
    }

    /// Inclusive positions of the first and last page on this spread.
    /// A single page has equal endpoints. Missing spreads return None.
    /// Used by Studio canvas drawing, folios and thumbnail placement.
    pub fn spread_pages(self, spread: usize, pages: usize) -> Option<(usize, usize)> {
        let last = pages.checked_sub(1)?;
        let (start, end) = match self {
            Self::Single => (spread, spread),
            Self::FirstLeft => {
                let left = spread.checked_mul(2)?;
                (left, left.saturating_add(1))
            }
            Self::FirstRight => {
                let right = spread.checked_mul(2)?;
                (right.saturating_sub(1), right)
            }
        };
        (start <= last).then_some((start, end.min(last)))
    }
}
