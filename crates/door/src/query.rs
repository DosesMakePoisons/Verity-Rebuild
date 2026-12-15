//! One pass over the author's order per batch. A query never reads asset bytes.
//! Used by: `Capture::ask`.

use std::collections::BTreeSet;
use verity_document::{Document, Identity, Own, PagePlace, PageSource, Refusal};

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
    /// Import paths only. No claim about placement, reflow or available bytes.
    /// Used by: provenance inspection.
    Sources(Vec<PageSource>),
}

/// Resolve only after checking the caller's base.
/// Used by: `Capture::ask`.
pub(super) fn resolve<'a>(question: Question<'_>, doc: &'a Document) -> Result<Facts<'a>, Refusal> {
    match question {
        Question::Title => match doc.row(Identity::PROJECT).map(|row| &row.own) {
            Some(Own::Project(facts)) => Ok(Facts::Title(&facts.title)),
            _ => Err(Refusal::WorkingFault),
        },
        Question::Locate(ids) => {
            let pages = selected(doc, ids, |own| matches!(own, Own::Page(_)))?;
            locate(doc, &pages).map(Facts::Places)
        }
        Question::FormatUsers(ids) => {
            let formats = working_formats(doc, ids)?;
            format_users(doc, doc.pages(), &formats).map(Facts::Users)
        }
        Question::AssetSources(ids) => {
            let assets = selected(doc, ids, |own| matches!(own, Own::Asset { .. }))?;
            matching(doc.pages(), &assets, |page| {
                Ok(doc.page_source(page)?.map(|path| (path.asset, path)))
            })
            .map(Facts::Sources)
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

/// Walk only the pages supplied by the caller's scope.
/// Used by: project and docket format queries.
pub(super) fn format_users(
    doc: &Document,
    pages: impl Iterator<Item = Identity>,
    formats: &BTreeSet<Identity>,
) -> Result<Vec<(Identity, Identity)>, Refusal> {
    matching(pages, formats, |page| {
        Ok(doc
            .page_format(page)?
            .map(|format| (format, (page, format))))
    })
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

/// Follow Document's forward links once per page and keep only requested matches.
/// Used by: working-format and asset questions.
fn matching<T>(
    pages: impl Iterator<Item = Identity>,
    wanted: &BTreeSet<Identity>,
    follow: impl Fn(Identity) -> Result<Option<(Identity, T)>, Refusal>,
) -> Result<Vec<T>, Refusal> {
    let mut result = Vec::new();
    if wanted.is_empty() {
        return Ok(result);
    }
    for page in pages {
        if let Some((id, fact)) = follow(page)?
            && wanted.contains(&id)
        {
            result.push(fact);
        }
    }
    Ok(result)
}
