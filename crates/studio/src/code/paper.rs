//! Presets and precise recognition share the same physical length conversion.
use super::{Measurement, units};
use verity_document::{Document, Identity, PageRole, PageSize, Refusal};
use verity_numbers::rounding::Loss;

/// Standard trim sizes supported by the Docket size field.
/// Used by: the Studio Docket size reader and physical measurement tests.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Paper {
    /// 210 by 297 millimetres.
    A4,
    /// US Letter, 8.5 by 11 inches.
    Letter,
}

impl Paper {
    /// The exact portrait size on the document grid.
    /// Used by: the Docket size reader and `Paper::recognize`.
    /// # Errors
    /// Returns the length reader's refusal if either definition is invalid.
    pub fn size(self) -> Result<PageSize, &'static str> {
        let (width, height) = match self {
            Self::A4 => ("210mm", "297mm"),
            Self::Letter => ("8.5in", "11in"),
        };
        Ok(PageSize {
            width: units::length(width)?,
            height: units::length(height)?,
        })
    }

    /// Identify an exact trim size in either orientation, before display rounding.
    /// A nearby custom size that rounds to the same grid position stays custom.
    /// Used by: Studio preset recognition tests.
    pub fn recognize(width: Measurement<'_>, height: Measurement<'_>) -> Option<Self> {
        let exact =
            |m: Measurement<'_>| matches!(m.placement.lost(), Loss::Exact(loss) if loss.top() == 0);
        if !exact(width) || !exact(height) {
            return None;
        }
        let (w, h) = (width.placement.result(), height.placement.result());
        let trim = PageSize {
            width: w.min(h),
            height: w.max(h),
        };
        [Self::A4, Self::Letter]
            .into_iter()
            .find(|paper| paper.size() == Ok(trim))
    }
}

/// The page and the nearest authored trim on each side, in the same docket.
/// Used by: Studio trim tests. Equality also checks whether a prior
/// acknowledgement still describes these pages in this order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TrimComparison {
    /// Page being checked and its proposed trim.
    pub current: (Identity, PageSize),
    /// Previous authored page, when present.
    pub previous: Option<(Identity, PageSize)>,
    /// Following authored page, when present.
    pub next: Option<(Identity, PageSize)>,
}

impl TrimComparison {
    /// Read actual page identities, skipping continuations and reserved pages.
    /// Implied parity blanks have no page identity. No neighbor is changed.
    /// Used by: Studio trim tests.
    /// # Errors
    /// Refuses missing pages or an invalid docket.
    pub fn inspect(doc: &Document, page: Identity, proposed: PageSize) -> Result<Self, Refusal> {
        let place = doc.page_place(page)?;
        let docket = doc
            .row(place.docket)
            .ok_or(Refusal::NoSuchThing(place.docket))?;
        let previous = docket.order().take(place.position);
        let next = docket.order().skip(place.position.saturating_add(1));
        Ok(Self {
            current: (page, proposed),
            previous: authored(doc, previous).try_fold(None, |_, item| item.map(Some))?,
            next: authored(doc, next).next().transpose()?,
        })
    }

    /// Return just the mismatched neighbors, in reading order. Keeping a
    /// custom trim suppresses this exact warning until its evidence changes.
    /// Used by: Studio trim tests.
    pub fn differences(
        self,
        acknowledged: Option<Self>,
    ) -> impl Iterator<Item = (Identity, PageSize)> {
        [self.previous, self.next]
            .into_iter()
            .flatten()
            .filter(move |&(_, size)| acknowledged != Some(self) && size != self.current.1)
    }
}

fn authored(
    doc: &Document,
    pages: impl Iterator<Item = Identity>,
) -> impl Iterator<Item = Result<(Identity, PageSize), Refusal>> {
    pages.filter_map(|id| match doc.page_facts(id) {
        Ok(facts) if facts.role == PageRole::Authored => Some(Ok((id, facts.size))),
        Ok(_) => None,
        Err(error) => Some(Err(error)),
    })
}
