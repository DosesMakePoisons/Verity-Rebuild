//! Resolve each question on one retained state. No payloads are read.
//! Used by: `Capture::ask`.

use std::collections::BTreeSet;
use verity_document::{
    Document, Identity, LiveRow, Own, PageLinks, PagePlace, PageSource, Refusal,
};

/// Exactly one owner of the captured document, with or without its inverse lists.
/// Used by: both project and restricted reads.
#[derive(Clone)]
pub(super) enum Pages {
    Walk(Document),
    Indexed(PageLinks),
}

impl Pages {
    /// Borrow the authoritative revision in either representation.
    /// Used by: subject validation and ordered walks.
    pub(super) fn document(&self) -> &Document {
        match self {
            Self::Walk(document) => document,
            Self::Indexed(links) => links.document(),
        }
    }
}

/// Whole-project questions. Subject lists select a set, with duplicates ignored.
/// Used by: callers batching one kind of read at a time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Question<'a> {
    /// Read the project title.
    /// Used by: native inspection.
    Title,
    /// Locate ordinary pages within their dockets.
    /// Used by: page selection.
    Locate(&'a [Identity]),
    /// Find pages directly using any selected working format.
    /// Used by: format inspection.
    FormatUsers(&'a [Identity]),
    /// Count the distinct pages using any selected working format.
    /// Used by: callers that need only a total.
    CountFormatUsers(&'a [Identity]),
    /// Trace imported page formats back to selected assets, including hidden originals.
    /// Used by: provenance inspection.
    AssetSources(&'a [Identity]),
}

/// Complete results for the selected subjects in the applied state.
/// Used by: callers reading an answer with its evidence.
#[derive(Debug, PartialEq, Eq)]
pub enum Facts<'a> {
    /// Borrowed project title.
    /// Used by: native inspection.
    Title(&'a str),
    /// Each page and its zero-based place in its own docket.
    /// Used by: page selection.
    Places(Vec<(Identity, PagePlace)>),
    /// Each page paired with its working format.
    /// Used by: format inspection.
    Users(Vec<(Identity, Identity)>),
    /// Number of matching pages, without materializing their identities.
    /// Used by: project summaries.
    UserCount(usize),
    /// Import paths only. No claim about placement, reflow or available bytes.
    /// Used by: provenance inspection.
    Sources(Vec<PageSource>),
}

/// Resolve only after checking the caller's base.
/// Used by: `Capture::ask`.
pub(super) fn resolve<'a>(question: Question<'_>, pages: &'a Pages) -> Result<Facts<'a>, Refusal> {
    let doc = pages.document();
    match question {
        Question::Title => match doc.row(Identity::PROJECT).map(|row| &row.own) {
            Some(Own::Project(facts)) => Ok(Facts::Title(&facts.title)),
            _ => Err(Refusal::WorkingFault),
        },
        Question::Locate(ids) => {
            let wanted = selected(doc, ids, |own| matches!(own, Own::Page(_)))?;
            if let Pages::Indexed(links) = pages
                && wanted.len() == 1
                && let Some(&page) = wanted.first()
            {
                return Ok(Facts::Places(vec![(page, links.page_place(page)?)]));
            }
            locate(doc, &wanted).map(Facts::Places)
        }
        Question::FormatUsers(ids) => {
            let formats = working_formats(doc, ids)?;
            format_users(pages, None, &formats).map(Facts::Users)
        }
        Question::CountFormatUsers(ids) => {
            let formats = working_formats(doc, ids)?;
            count_users(pages, None, &formats).map(Facts::UserCount)
        }
        Question::AssetSources(ids) => {
            let assets = selected(doc, ids, |own| matches!(own, Own::Asset { .. }))?;
            if let Pages::Indexed(links) = pages
                && assets.len() == 1
                && let Some(&asset) = assets.first()
            {
                return links.asset_sources(asset).map(Facts::Sources);
            }
            sources(doc, &assets).map(Facts::Sources)
        }
    }
}

/// Validate subjects while the host still has whole-project access.
/// Used by: project queries and docket grants.
pub(super) fn working_formats(
    doc: &Document,
    ids: &[Identity],
) -> Result<BTreeSet<Identity>, Refusal> {
    selected(doc, ids, |own| matches!(own, Own::Format { .. }))
}

/// Return page and format pairs in author order.
/// Used by: project and docket format queries.
pub(super) fn format_users(
    pages: &Pages,
    owner: Option<&LiveRow>,
    formats: &BTreeSet<Identity>,
) -> Result<Vec<(Identity, Identity)>, Refusal> {
    let mut users = Vec::new();
    visit_users(pages, owner, formats, |format, members| {
        users.extend(members.iter().map(|&page| (page, format)));
        Ok(())
    })?;
    Ok(users)
}

/// Count matching pages directly from a walk or borrowed user lists.
/// Used by: project and docket summaries.
pub(super) fn count_users(
    pages: &Pages,
    owner: Option<&LiveRow>,
    formats: &BTreeSet<Identity>,
) -> Result<usize, Refusal> {
    let mut count = 0_usize;
    let mut add = |size| {
        count = count.checked_add(size).ok_or(Refusal::WorkingFault)?;
        Ok(())
    };
    match (pages, formats.len()) {
        // Count used definitions once per docket, even if most subjects are unused.
        (Pages::Indexed(links), 2..) => {
            let mut tally = |docket| {
                links
                    .format_counts_in(docket)?
                    .filter(|(format, _)| formats.contains(format))
                    .map(|(_, size)| size)
                    .try_for_each(&mut add)
            };
            match owner {
                Some(row) => tally(row.id)?,
                None => links.document().dockets().try_for_each(tally)?,
            }
        }
        // Empty and single-format queries share the listing's existing fast paths.
        (Pages::Indexed(_), 0..=1) | (Pages::Walk(_), _) => {
            visit_users(pages, owner, formats, |_, members| add(members.len()))?;
        }
    }
    Ok(count)
}

/// A single format has an ordered inverse list. Several can interleave, so
/// follow the authored order once instead of concatenating their lists.
/// Used by: both projections after scope and subject checks.
fn visit_users(
    pages: &Pages,
    owner: Option<&LiveRow>,
    formats: &BTreeSet<Identity>,
    mut visit: impl FnMut(Identity, &[Identity]) -> Result<(), Refusal>,
) -> Result<(), Refusal> {
    let Some(&first) = formats.first() else {
        return Ok(());
    };
    let doc = pages.document();
    if let Pages::Indexed(links) = pages
        && formats.len() == 1
    {
        if let Some(row) = owner {
            return visit(first, links.format_users_in(row.id, first)?);
        }
        for docket in doc.dockets() {
            visit(first, links.format_users_in(docket, first)?)?;
        }
        return Ok(());
    }
    let mut check = |page| {
        if let Some(format) = doc.page_format(page)?
            && formats.contains(&format)
        {
            visit(format, &[page])?;
        }
        Ok(())
    };
    match owner {
        Some(row) => row.order().try_for_each(&mut check),
        None => doc.pages().try_for_each(check),
    }
}

/// A missing identity outranks a wrong kind. The lowest identity breaks ties.
/// Used by: all batch queries before walking the page order.
fn selected(
    doc: &Document,
    ids: &[Identity],
    accepts: impl Fn(&Own) -> bool,
) -> Result<BTreeSet<Identity>, Refusal> {
    let wanted: BTreeSet<_> = ids.iter().copied().collect();
    let mut wrong = None;
    for &id in &wanted {
        let row = doc.row(id).ok_or(Refusal::NoSuchThing(id))?;
        if wrong.is_none() && !accepts(&row.own) {
            wrong = Some(id);
        }
    }
    match wrong {
        Some(id) => Err(Refusal::WrongKind(id)),
        None => Ok(wanted),
    }
}

/// Stop as soon as every requested page has a place.
/// Used by: `Question::Locate`.
fn locate(
    doc: &Document,
    wanted: &BTreeSet<Identity>,
) -> Result<Vec<(Identity, PagePlace)>, Refusal> {
    let mut result = Vec::with_capacity(wanted.len());
    if wanted.is_empty() {
        return Ok(result);
    }
    for docket in doc.dockets() {
        let owner = doc.row(docket).ok_or(Refusal::WorkingFault)?;
        let matches = owner
            .order()
            .enumerate()
            .filter(|(_, page)| wanted.contains(page));
        let remaining = wanted.len().saturating_sub(result.len());
        for (position, page) in matches.take(remaining) {
            result.push((page, PagePlace { docket, position }));
        }
        if result.len() == wanted.len() {
            return Ok(result);
        }
    }
    Err(Refusal::WorkingFault)
}

/// Follow the actual source chain once per page for a batch of assets.
/// Used by: project source queries.
fn sources(doc: &Document, wanted: &BTreeSet<Identity>) -> Result<Vec<PageSource>, Refusal> {
    let mut paths = Vec::new();
    if wanted.is_empty() {
        return Ok(paths);
    }
    for page in doc.pages() {
        if let Some(path) = doc.page_source(page)?
            && wanted.contains(&path.asset)
        {
            paths.push(path);
        }
    }
    Ok(paths)
}
