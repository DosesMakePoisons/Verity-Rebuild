//! Story-local addresses for disjoint, possibly reversed ranges.
//! Used by: keyboard selections and screen-independent callers.

use super::{Attachment, Error, Identity, Position, Stamp, Story, TextError, View};

/// Two UTF-8 boundaries in authored order or reverse drag order.
/// Used by: selection callers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Span(pub Position, pub Position);

/// One checked list of non-overlapping ranges on a particular draft.
/// Used by: grouped replacement and selection inspection.
#[derive(Debug)]
pub struct Selection {
    pub(super) stamp: Stamp,
    pub(super) ranges: Vec<Span>,
}

impl Selection {
    /// Sorted, normalized ranges including explicit insertion points.
    pub fn ranges(&self) -> &[Span] {
        &self.ranges
    }
}

/// One placement in text. Repeated placements at the same boundary retain their order.
/// Used by: consumers grouping references without opening image bytes.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct Placement {
    /// Address in the draft.
    pub at: Position,
    /// Index in the paragraph's complete attachment list.
    pub slot: usize,
    /// Identity of the registered source.
    pub asset: Identity,
}

impl Story<'_> {
    /// Normalize and validate every target before exposing any selection.
    /// Adjacent nonempty intervals are allowed. A caret may not touch another interval.
    /// # Errors
    /// Refuses stale, empty, overlapping or invalid requests as a whole.
    pub fn select(&self, expected: &Stamp, spans: &[Span]) -> Result<Selection, Error> {
        let view = self.read(expected)?;
        if spans.is_empty() {
            return Err(Error::EmptySelection);
        }
        let mut ranges = Vec::with_capacity(spans.len());
        for &Span(a, b) in spans {
            view.boundary(a)?;
            view.boundary(b)?;
            ranges.push(Span(a.min(b), a.max(b)));
        }
        ranges.sort_unstable();
        if ranges.windows(2).any(overlap) {
            return Err(Error::Overlap);
        }
        Ok(Selection {
            stamp: expected.clone(),
            ranges,
        })
    }

    /// Read each checked selection as borrowed fragments, one per paragraph.
    /// Empty fragments retain paragraph boundaries. Offsets are UTF-8 bytes.
    /// # Errors
    /// Rejects an expired or foreign selection.
    pub fn fragments(&self, selection: &Selection) -> Result<Vec<Vec<&str>>, Error> {
        let view = self.read(&selection.stamp)?;
        selection
            .ranges
            .iter()
            .map(|&span| view.fragments(span))
            .collect()
    }
}

fn overlap(pair: &[Span]) -> bool {
    matches!(pair,[Span(a,b),Span(c,d)] if b>c || (b==c && (a==b || c==d)))
}

impl<'a> View<'a> {
    fn boundary(self, Position(i, at): Position) -> Result<(), Error> {
        if self.paragraph(i)?.text().is_char_boundary(at) {
            Ok(())
        } else {
            Err(Error::Text(TextError::Boundary))
        }
    }

    fn fragments(
        self,
        Span(Position(first, start), Position(last, end)): Span,
    ) -> Result<Vec<&'a str>, Error> {
        let mut parts = Vec::new();
        for i in first..=last {
            let text = self.paragraph(i)?.text();
            let from = edge(i, first, start, 0);
            let to = edge(i, last, end, text.len());
            parts.push(text.get(from..to).ok_or(Error::Text(TextError::Boundary))?);
        }
        Ok(parts)
    }

    /// All inline references in reading order. A reference makes no claim about payload availability.
    pub fn placements(self) -> impl Iterator<Item = Placement> + 'a {
        self.paragraphs().iter().enumerate().flat_map(|(i, p)| {
            p.attachments()
                .iter()
                .enumerate()
                .filter_map(move |(slot, (at, item))| match item {
                    Attachment::Note(_) => None,
                    Attachment::Image(asset) => Some(Placement {
                        at: Position(i, *at),
                        slot,
                        asset: *asset,
                    }),
                })
        })
    }
}

fn edge(i: usize, limit: usize, boundary: usize, fallback: usize) -> usize {
    if i == limit { boundary } else { fallback }
}

impl Selection {
    /// Each touched paragraph once, in reading order. A caret selects its paragraph.
    /// A nonempty range ending at byte zero excludes the following paragraph.
    pub fn paragraph_indices(&self) -> impl Iterator<Item = usize> + '_ {
        let mut last = None;
        self.ranges
            .iter()
            .flat_map(touched)
            .filter(move |&i| last.replace(i) != Some(i))
    }
}

fn touched(&Span(Position(a, _), Position(b, end)): &Span) -> std::ops::RangeInclusive<usize> {
    let limit = if a != b && end == 0 {
        b.saturating_sub(1)
    } else {
        b
    };
    a..=limit
}
