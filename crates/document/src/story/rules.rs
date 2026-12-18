//! Explicit paragraph flow settings shared by editing, layout and storage.
use std::num::NonZeroU8;

/// Where to start a paragraph relative to the preceding content.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BreakBefore {
    /// Continue in the current frame.
    #[default]
    Natural,
    /// Advance to the next frame.
    Frame,
    /// Advance past all frames on the current page.
    Page,
}

/// Hard starts and best-effort line grouping.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ParagraphRules {
    /// Explicit start takes priority over a preceding keep.
    pub before: BreakBefore,
    /// Keep the final line with the next paragraph's first line.
    pub keep_next: bool,
    /// Prefer a single frame for this paragraph.
    pub together: bool,
    /// Minimum lines after a split.
    pub widows: NonZeroU8,
    /// Minimum lines before a split.
    pub orphans: NonZeroU8,
}
impl Default for ParagraphRules {
    fn default() -> Self {
        Self {
            before: BreakBefore::Natural,
            keep_next: false,
            together: false,
            widows: NonZeroU8::MIN,
            orphans: NonZeroU8::MIN,
        }
    }
}
impl ParagraphRules {
    /// Compact optional extension. Default values have no stored field.
    pub fn stored(self) -> Option<[u8; 5]> {
        let start = match self.before {
            BreakBefore::Natural => 0,
            BreakBefore::Frame => 1,
            BreakBefore::Page => 2,
        };
        (self != Self::default()).then_some([
            start,
            u8::from(self.keep_next),
            u8::from(self.together),
            self.widows.get(),
            self.orphans.get(),
        ])
    }
    /// Validate the extension, including its canonical omission for ordinary text.
    pub fn read([start, keep, together, widows, orphans]: [u8; 5]) -> Option<Self> {
        if keep > 1 || together > 1 {
            return None;
        }
        let before = match start {
            0 => BreakBefore::Natural,
            1 => BreakBefore::Frame,
            2 => BreakBefore::Page,
            _ => return None,
        };
        let value = Self {
            before,
            keep_next: keep == 1,
            together: together == 1,
            widows: NonZeroU8::new(widows)?,
            orphans: NonZeroU8::new(orphans)?,
        };
        (value != Self::default()).then_some(value)
    }
}
