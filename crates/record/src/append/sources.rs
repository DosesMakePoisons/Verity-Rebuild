//! Validate and reduce the source names of an append.
//! Used by: append.rs.
use super::{BTreeSet, Document, Identity, InTheWay, Issue, RecordRefusal, SourceName, ThingKind};

/// A thing must exist and a named list must belong to its kind. The whole document is always a
/// valid source.
/// Used by: `collect_source_names`.
fn is_valid_source(document: &Document, source: SourceName) -> bool {
    match source {
        SourceName::WholeDocument => true,
        SourceName::Thing(id) => document.row(id).is_some(),
        SourceName::List(id, list) => document
            .row(id)
            .is_some_and(|row| ThingKind::of(&row.own).has_list(i64::from(list.get()))),
    }
}

/// Reject an unknown explicit source before reducing the list. Merge the command's reads in
/// saved order, dropping duplicates and names covered by a wider source.
/// Used by: `judge`.
pub(super) fn collect_source_names(
    before: &Document,
    after: &Document,
    explicit: Vec<SourceName>,
    reads: Vec<Identity>,
) -> Result<Vec<SourceName>, Issue> {
    // Validate against either boundary before omitting creations and removals.
    if let Some(bad) = explicit
        .iter()
        .find(|name| !is_valid_source(before, **name) && !is_valid_source(after, **name))
    {
        return Err((RecordRefusal::NameNotFound, InTheWay::Source(*bad)));
    }
    if explicit.contains(&SourceName::WholeDocument) {
        return Ok(vec![SourceName::WholeDocument]);
    }
    let names: BTreeSet<_> = explicit
        .into_iter()
        .chain(reads.into_iter().map(SourceName::Thing))
        .filter(|name| is_valid_source(before, *name) && is_valid_source(after, *name))
        .collect();
    let mut kept: Vec<_> = names.iter().copied().filter(|name|
        !matches!(name, SourceName::List(id, _) if names.contains(&SourceName::Thing(*id)))).collect();
    kept.sort_by_key(|name| match name {
        SourceName::Thing(id) => (id.value(), 0),
        SourceName::List(id, list) => (id.value(), list.get()),
        SourceName::WholeDocument => (0, 0),
    });
    Ok(kept)
}
