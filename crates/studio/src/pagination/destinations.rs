//! Join the first measured occurrence of each target to physical output.
//! Shared by settled session previews and the native projection check.
use super::{Error, Input, Layout, Side, confirm_projection, output_plan, protection::Target};
use std::collections::{BTreeMap, btree_map::Entry};
use verity_document::{DocketPagination, Document, Identity, Own};

/// First occurrences measured on one candidate. C4 compares these on every pass.
/// Real pages are indexed directly from C5, including pages with hidden numbers.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Placements(BTreeMap<Target, Host>);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Host {
    Frame { story: Identity, frame: Identity },
    Artwork(Identity),
}

/// A read-only index for one settled revision. Output sides are shared by
/// all destinations on the same page. Blanks consume positions only.
#[derive(Debug, PartialEq, Eq)]
pub struct Destinations {
    sides: Vec<Side>,
    index: BTreeMap<Target, usize>,
}

/// A typed destination and its page in this output. Used by preview and navigation.
#[derive(Debug, PartialEq, Eq)]
pub struct Destination<'a> {
    /// Persistent identity, independent of text or numbering.
    pub target: &'a Target,
    /// Real page hosting the first occurrence.
    pub page: Identity,
    /// One-based output position including implied blanks.
    pub physical: usize,
    /// C5 numbering, formatted label, visibility, docket and parity.
    pub side: &'a Side,
}

/// Confirm the native projection and its typed targets together. Every pass
/// measures the same proposal using the same C5 plan as the final index.
/// Include its implied blanks in the measured layout, in output order.
///
/// # Errors
/// Returns C4 or C5 refusals, including a missing target or conflicting host.
pub fn confirm_destinations(
    previous: &Document,
    proposal: &Document,
    (passes, defaults): (usize, DocketPagination),
    mut measure: impl FnMut(Input<'_>, &[Side]) -> Result<(Layout, bool), Error>,
) -> Result<(Layout, Destinations), Error> {
    let sides = output_plan(proposal, defaults)?;
    let layout = confirm_projection(previous, proposal, passes, |input| measure(input, &sides))?;
    let table = Destinations::build(proposal, sides, &layout)?;
    Ok((layout, table))
}

/// The visible pages of a native magazine, excluding inactive storage slots.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reading<'a> {
    /// Original magazines use continuous decimal numbers in manual reading order.
    Magazine(&'a [Identity]),
    /// Explicit numbering uses the C5 docket order and publication defaults.
    Dockets(&'a [Identity], DocketPagination),
}

/// Confirm a visible sequence through C4 without changing stored docket facts.
/// The native field and link adapter measures this same plan on every pass.
///
/// # Errors
/// Rejects missing or repeated pages, unsettled measurements and invalid hosts.
pub fn confirm_sequence(
    doc: &Document,
    reading: Reading<'_>,
    passes: usize,
    mut measure: impl FnMut(&[Side]) -> Result<(Layout, bool), Error>,
) -> Result<Destinations, Error> {
    confirm_reading(doc, doc, (reading, passes), |_, sides| measure(sides)).map(|(_, table)| table)
}

/// Confirm a proposal in a visible reading. C4 compares it with the previous
/// revision on every pass, as `confirm_destinations` does for the docket plan.
/// Used by native settlement for every candidate, in its reading order,
/// and by `confirm_sequence` for the visible table.
///
/// # Errors
/// Returns C4 or C5 refusals, missing or repeated pages and invalid hosts.
pub fn confirm_reading(
    previous: &Document,
    proposal: &Document,
    (reading, passes): (Reading<'_>, usize),
    mut measure: impl FnMut(Input<'_>, &[Side]) -> Result<(Layout, bool), Error>,
) -> Result<(Layout, Destinations), Error> {
    let sides = reading_plan(proposal, reading)?;
    let layout = confirm_projection(previous, proposal, passes, |input| measure(input, &sides))?;
    let table = Destinations::build(proposal, sides, &layout)?;
    Ok((layout, table))
}

// One numbering policy for provisional and confirmed readings.
fn reading_plan(doc: &Document, reading: Reading<'_>) -> Result<Vec<Side>, Error> {
    match reading {
        Reading::Magazine(pages) => magazine(doc, pages),
        Reading::Dockets(pages, defaults) => {
            let visible: std::collections::BTreeSet<_> = pages.iter().copied().collect();
            let plan = super::output::selected_plan(doc, defaults, |p| visible.contains(&p))?;
            if plan.iter().filter_map(|s| s.page).ne(pages.iter().copied()) {
                return Err(Error::Measurement(
                    "Reading order differs from the numbered pages".into(),
                ));
            }
            Ok(plan)
        }
    }
}

fn magazine(doc: &Document, pages: &[Identity]) -> Result<Vec<Side>, Error> {
    let mut seen = std::collections::BTreeSet::new();
    let mut sides = Vec::with_capacity(pages.len());
    for &page in pages {
        if !seen.insert(page) {
            return Err(Error::InvalidPlacement(page));
        }
        let folio = u64::try_from(seen.len()).map_err(|_| Error::PageLimit)?;
        sides.push(Side {
            docket: doc.page_place(page)?.docket,
            page: Some(page),
            right: sides.len().is_multiple_of(2),
            folio,
            label: folio.to_string(),
            visible: true,
        });
    }
    Ok(sides)
}

impl Placements {
    /// Record a story or paragraph at its first measured frame. The final
    /// check verifies both memberships against the settled document.
    ///
    /// # Errors
    /// Rejects a repeated target or a target of another kind.
    pub fn content(
        &mut self,
        target: Target,
        story: Identity,
        frame: Identity,
    ) -> Result<(), Error> {
        if !matches!(target, Target::Story(_) | Target::Paragraph(_)) {
            return Err(Error::InvalidPlacement(story));
        }
        self.record(target, Host::Frame { story, frame })
    }

    /// Record a stable artwork key on the page verified by its host.
    ///
    /// # Errors
    /// Rejects empty or duplicate keys. The output check rejects missing pages.
    pub fn object(&mut self, key: String, page: Identity) -> Result<(), Error> {
        if key.is_empty() {
            return Err(Error::InvalidPlacement(page));
        }
        self.record(Target::Object(key), Host::Artwork(page))
    }

    fn record(&mut self, target: Target, host: Host) -> Result<(), Error> {
        match self.0.entry(target) {
            Entry::Vacant(entry) => {
                entry.insert(host);
                Ok(())
            }
            Entry::Occupied(entry) => Err(Error::MissingDestination(entry.key().clone())),
        }
    }

    pub(super) fn changed(&self, other: &Self) -> Option<Identity> {
        let key = self
            .0
            .keys()
            .chain(other.0.keys())
            .find(|key| self.0.get(*key) != other.0.get(*key))?;
        match key {
            Target::Page(id) | Target::Story(id) | Target::Paragraph(id) => Some(*id),
            Target::Object(_) => None,
        }
    }
}

impl Destinations {
    /// Total for long number fields, including unprinted and implied sides.
    pub fn side_count(&self) -> usize {
        self.sides.len()
    }

    /// Look up the exact key, retaining the reference label even when its
    /// printed number is suppressed. Used by the native projection check.
    ///
    /// # Errors
    /// A missing or unplaced target has no substitute.
    pub fn resolve(&self, target: &Target) -> Result<Destination<'_>, Error> {
        let (key, &position) = self
            .index
            .get_key_value(target)
            .ok_or_else(|| Error::MissingDestination(target.clone()))?;
        let side = self
            .sides
            .get(position)
            .ok_or_else(|| Error::MissingDestination(key.clone()))?;
        let page = side
            .page
            .ok_or_else(|| Error::MissingDestination(key.clone()))?;
        Ok(Destination {
            target: key,
            page,
            physical: position.saturating_add(1),
            side,
        })
    }

    pub(super) fn build(doc: &Document, sides: Vec<Side>, layout: &Layout) -> Result<Self, Error> {
        let blanks = sides.iter().filter(|s| s.page.is_none()).map(|s| s.docket);
        if blanks.ne(layout.blanks.iter().copied()) {
            return Err(Error::Measurement(
                "The blank sides changed after measurement.".into(),
            ));
        }
        let mut index: BTreeMap<_, _> = sides
            .iter()
            .enumerate()
            .filter_map(|(position, side)| Some((Target::Page(side.page?), position)))
            .collect();
        for (target, &host) in &layout.placements.0 {
            let page = host.page(doc, target)?;
            let position = index
                .get(&Target::Page(page))
                .ok_or(Error::InvalidPlacement(page))?;
            index.insert(target.clone(), *position);
        }
        let table = Self { sides, index };
        table.check_references(doc, layout)?;
        Ok(table)
    }

    fn check_references(&self, doc: &Document, layout: &Layout) -> Result<(), Error> {
        layout
            .references
            .iter()
            .try_for_each(|(&id, reference)| self.check_reference(doc, id, reference))
    }

    fn check_reference(
        &self,
        doc: &Document,
        id: Identity,
        reference: &super::Reference,
    ) -> Result<(), Error> {
        let key = match doc.row(id).map(|r| &r.own) {
            Some(Own::Page(_)) => Target::Page(id),
            Some(Own::Story(_)) => Target::Story(id),
            Some(Own::Paragraph(_)) => Target::Paragraph(id),
            _ => return Err(Error::InvalidPlacement(id)),
        };
        let dest = self.resolve(&key)?;
        if dest.page != reference.page
            || dest.side.folio != reference.folio
            || dest.side.label != reference.label
        {
            return Err(Error::InvalidPlacement(id));
        }
        Ok(())
    }
}

impl Host {
    fn page(self, doc: &Document, target: &Target) -> Result<Identity, Error> {
        let (story, frame) = match self {
            Self::Frame { story, frame } => (story, frame),
            Self::Artwork(page) => return Ok(page),
        };
        let Some(Own::Story(row)) = doc.row(story).map(|r| &r.own) else {
            return Err(Error::InvalidPlacement(story));
        };
        let valid = match target {
            Target::Story(id) => *id == story,
            Target::Paragraph(id) => row.paragraphs.contains(id),
            Target::Page(_) | Target::Object(_) => false,
        };
        if !valid {
            return Err(Error::MissingDestination(target.clone()));
        }
        let Some(Own::Frame(host)) = doc.row(frame).map(|r| &r.own) else {
            return Err(Error::InvalidPlacement(frame));
        };
        if !row.frames.contains(&frame) {
            return Err(Error::InvalidPlacement(frame));
        }
        Ok(host.page)
    }
}

pub(super) fn missing(target: &Target, name: impl Fn(Identity) -> String) -> String {
    let subject = match target {
        Target::Page(id) => format!("page {}", name(*id)),
        Target::Story(id) => format!("story {}", name(*id)),
        Target::Paragraph(id) => format!("paragraph {}", name(*id)),
        Target::Object(key) => format!("object {key}"),
    };
    format!("Cannot find a unique destination for {subject}.")
}
