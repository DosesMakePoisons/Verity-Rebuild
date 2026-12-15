//! Optional page lookups for one validated revision. Only the document owns the links.
//!
//! Used by: editing sessions and callers following page-format relationships.

use crate::{
    Change, Direction, Document, Identity, Outcome, Own, PagePlace, Refusal, ReplayError, Row,
    Write,
};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

/// A page's import history through its current working format, even when the original
/// is hidden. This says nothing about placed artwork or availability of the bytes.
/// Used by: `Document::page_source` and `PageLinks::asset_sources`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PageSource {
    /// Linked page.
    /// Used by: readers tracing an imported format.
    pub page: Identity,
    /// Editable definition used by this page.
    /// Used by: readers tracing an imported format.
    pub format: Identity,
    /// Retained original shared by variations.
    /// Used by: readers tracing an imported format.
    pub original: Identity,
    /// Source of the retained original.
    /// Used by: readers tracing an imported format.
    pub asset: Identity,
}

/// Optional lookup tables paired privately with the revision they describe.
/// Building these costs one walk and a sort per docket. Dropping them leaves
/// the document, its snapshots and its journal unchanged.
/// Used by: callers with repeated page, format or import questions.
#[derive(Clone, Debug)]
pub struct PageLinks {
    document: Document,
    dockets: Arc<BTreeMap<Identity, Arc<DocketPages>>>,
}

#[derive(Debug)]
struct DocketPages {
    places: Box<[(Identity, usize)]>,
    users: BTreeMap<Identity, Vec<Identity>>,
}

impl Document {
    /// Follows the working format and its optional imported original.
    /// Unlinked pages and locally authored formats have no imported source.
    ///
    /// # Errors
    /// Refuses a missing identity or a thing other than a page.
    /// Used by: single page source inspections.
    pub fn page_source(&self, page: Identity) -> Result<Option<PageSource>, Refusal> {
        let Some(format) = self.page_format(page)? else {
            return Ok(None);
        };
        Ok(self
            .format_source(format)?
            .map(|(original, asset)| PageSource {
                page,
                format,
                original,
                asset,
            }))
    }

    fn format_source(&self, format: Identity) -> Result<Option<(Identity, Identity)>, Refusal> {
        let (Some(original), _) = self.working(format)? else {
            return Ok(None);
        };
        let Some(Own::Original { asset, .. }) = self.row(original).map(|row| &row.own) else {
            return Err(Refusal::WorkingFault);
        };
        Ok(Some((original, *asset)))
    }
}

impl PageLinks {
    /// Builds both reverse lists in author order for this revision.
    /// Used by: callers opting into repeated reads.
    pub fn new(document: Document) -> Self {
        let dockets = document
            .dockets()
            .map(|id| (id, DocketPages::build(&document, id)))
            .collect();
        Self {
            document,
            dockets: Arc::new(dockets),
        }
    }

    /// Borrows the exact revision behind these answers.
    /// Used by: forward reads and snapshot callers.
    pub fn document(&self) -> &Document {
        &self.document
    }

    /// Releases these lookup tables and returns the revision.
    /// Used by: callers ending repeated reads.
    pub fn into_document(self) -> Document {
        self.document
    }

    /// Finds the docket and position of an ordinary page.
    ///
    /// # Errors
    /// Refuses a missing identity or a thing other than a page.
    /// Used by: selections and page edits.
    pub fn page_place(&self, page: Identity) -> Result<PagePlace, Refusal> {
        self.document.page_format(page)?;
        self.dockets
            .iter()
            .find_map(|(&docket, pages)| {
                pages
                    .position(page)
                    .map(|position| PagePlace { docket, position })
            })
            .ok_or(Refusal::WorkingFault)
    }

    /// Returns the linked pages of this working definition in project order.
    ///
    /// # Errors
    /// Refuses a missing identity or a thing other than a working format.
    /// Used by: callers inspecting a shared definition.
    pub fn format_users(&self, format: Identity) -> Result<Vec<Identity>, Refusal> {
        self.document.working(format)?;
        let mut users = Vec::new();
        for docket in self.document.dockets() {
            users.extend_from_slice(self.in_docket(docket)?.users_of(format));
        }
        Ok(users)
    }

    /// Borrows one docket's sublist in page order. An unused format gives an empty slice.
    ///
    /// # Errors
    /// Checks the docket first, then the working format. Refuses missing or wrong kinds.
    /// Used by: docket-scoped format queries.
    pub fn format_users_in(
        &self,
        docket: Identity,
        format: Identity,
    ) -> Result<&[Identity], Refusal> {
        let pages = self.in_docket(docket)?;
        self.document.working(format)?;
        Ok(pages.users_of(format))
    }

    /// Visit the working formats used here and their page counts in identity order.
    /// An unused format has no entry. This borrows the existing inverse lists.
    ///
    /// # Errors
    /// Refuses a missing identity or a thing other than a docket.
    /// Used by: Door summaries covering several working formats.
    pub fn format_counts_in(
        &self,
        docket: Identity,
    ) -> Result<impl Iterator<Item = (Identity, usize)> + '_, Refusal> {
        let pages = self.in_docket(docket)?;
        Ok(pages
            .users
            .iter()
            .map(|(&format, users)| (format, users.len())))
    }

    /// Returns all page-format paths to this asset, in author order.
    /// Resolves originals on the current revision, including hidden originals.
    ///
    /// # Errors
    /// Refuses a missing identity or a thing other than an asset.
    /// Used by: callers inspecting import history.
    pub fn asset_sources(&self, asset: Identity) -> Result<Vec<PageSource>, Refusal> {
        let row = self
            .document
            .row(asset)
            .ok_or(Refusal::NoSuchThing(asset))?;
        if !matches!(row.own, Own::Asset { .. }) {
            return Err(Refusal::WrongKind(asset));
        }
        let mut paths = Vec::new();
        for docket in self.document.dockets() {
            let pages = self.in_docket(docket)?;
            sources(pages, &self.document, asset, &mut paths)?;
        }
        Ok(paths)
    }

    /// Uses the ordinary command path and retains the resulting revision's lookup tables.
    ///
    /// # Errors
    /// Returns the same refusals as `Document::apply`.
    /// Used by: editing sessions with repeated reads.
    pub fn apply(&self, change: Change) -> Result<Outcome<Self>, Refusal> {
        let hint = if let Change::MovePage(page, _) | Change::DeletePage(page) = &change {
            Some(self.page_place(*page)?)
        } else {
            None
        };
        match self.document.apply_at(change, hint)? {
            Outcome::NothingToDo => Ok(Outcome::NothingToDo),
            Outcome::Done(document, writes, reads) => Ok(Outcome::Done(
                self.advance(document, &writes),
                writes,
                reads,
            )),
        }
    }

    /// Applies a whole group to this exact revision before updating any inverse lists.
    ///
    /// # Errors
    /// Returns the same errors as `Document::replay`.
    /// Used by: forward replay, Undo and Redo.
    pub fn replay(&self, writes: &[Write], direction: Direction) -> Result<Self, ReplayError> {
        let next = self.document.replay(writes, direction)?;
        Ok(self.advance(next, writes))
    }

    fn in_docket(&self, docket: Identity) -> Result<&DocketPages, Refusal> {
        if let Some(pages) = self.dockets.get(&docket) {
            return Ok(pages);
        }
        self.document
            .row(docket)
            .ok_or(Refusal::NoSuchThing(docket))?;
        Err(Refusal::WrongKind(docket))
    }

    fn advance(&self, document: Document, writes: &[Write]) -> Self {
        let changed = affected(&self.dockets, writes);
        let mut dockets = self.dockets.clone();
        for id in changed {
            refresh(&document, Arc::make_mut(&mut dockets), id);
        }
        Self { document, dockets }
    }
}

fn refresh(
    document: &Document,
    directory: &mut BTreeMap<Identity, Arc<DocketPages>>,
    id: Identity,
) {
    if matches!(document.row(id).map(|row| &row.own), Some(Own::Docket(_))) {
        directory.insert(id, DocketPages::build(document, id));
    } else {
        directory.remove(&id);
    }
}

// Membership changes name their dockets. A relink, including a removed and
// recreated page at the same position, can leave both membership lists alone.
fn affected(
    dockets: &BTreeMap<Identity, Arc<DocketPages>>,
    writes: &[Write],
) -> BTreeSet<Identity> {
    let mut changed = BTreeSet::new();
    let mut relinked = BTreeSet::new();
    let mut made = BTreeSet::new();
    let mut removed = BTreeSet::new();
    for write in writes {
        match write {
            Write::List {
                id: Identity::PROJECT,
                ..
            } => {}
            Write::List { id, .. }
            | Write::Made(Row {
                id,
                own: Own::Docket(_),
                ..
            })
            | Write::Removed(Row {
                id,
                own: Own::Docket(_),
                ..
            }) => {
                changed.insert(*id);
            }
            Write::Made(Row {
                id,
                own: Own::Page(_),
                ..
            }) => {
                made.insert(*id);
            }
            Write::Removed(Row {
                id,
                own: Own::Page(_),
                ..
            }) => {
                removed.insert(*id);
            }
            Write::Own {
                id,
                earlier: Own::Page(before),
                new: Own::Page(after),
            } if before.working != after.working => {
                relinked.insert(*id);
            }
            Write::Own { .. } | Write::Made(_) | Write::Removed(_) => {}
        }
    }
    // Plain adds and deletes already named their docket. Only a replacement
    // can keep the same list position while introducing a different link.
    relinked.extend(made.intersection(&removed).copied());
    if relinked.is_empty() {
        return changed;
    }
    for (&id, pages) in dockets {
        if pages.contains_any(&relinked) {
            changed.insert(id);
        }
    }
    changed
}

impl DocketPages {
    fn build(document: &Document, docket: Identity) -> Arc<Self> {
        let mut places = Vec::new();
        let mut users = BTreeMap::<_, Vec<_>>::new();
        let pages = document
            .row(docket)
            .into_iter()
            .flat_map(crate::LiveRow::order);
        for (position, page) in pages.enumerate() {
            places.push((page, position));
            record_user(document, page, &mut users);
        }
        places.sort_unstable_by_key(|entry| entry.0);
        Arc::new(Self {
            places: places.into_boxed_slice(),
            users,
        })
    }

    fn users_of(&self, format: Identity) -> &[Identity] {
        self.users.get(&format).map_or(&[], Vec::as_slice)
    }

    fn position(&self, page: Identity) -> Option<usize> {
        let index = self
            .places
            .binary_search_by_key(&page, |entry| entry.0)
            .ok()?;
        self.places.get(index).map(|entry| entry.1)
    }

    fn contains_any(&self, pages: &BTreeSet<Identity>) -> bool {
        // Probe the larger set from the smaller one, even on a project-wide relink.
        match pages.len().cmp(&self.places.len()) {
            std::cmp::Ordering::Greater => self.places.iter().any(|(page, _)| pages.contains(page)),
            std::cmp::Ordering::Less | std::cmp::Ordering::Equal => {
                pages.iter().any(|&page| self.position(page).is_some())
            }
        }
    }
}

fn record_user(document: &Document, page: Identity, users: &mut BTreeMap<Identity, Vec<Identity>>) {
    if let Some(Own::Page(facts)) = document.row(page).map(|row| &row.own)
        && let Some(format) = facts.working
    {
        users.entry(format).or_default().push(page);
    }
}

fn sources(
    pages: &DocketPages,
    document: &Document,
    asset: Identity,
    paths: &mut Vec<PageSource>,
) -> Result<(), Refusal> {
    let mut ordered = Vec::new();
    for (&format, users) in &pages.users {
        let Some((original, source)) = document.format_source(format)? else {
            continue;
        };
        if source != asset {
            continue;
        }
        for &page in users {
            let position = pages.position(page).ok_or(Refusal::WorkingFault)?;
            ordered.push((
                position,
                PageSource {
                    page,
                    format,
                    original,
                    asset,
                },
            ));
        }
    }
    ordered.sort_unstable_by_key(|entry| entry.0);
    paths.extend(ordered.into_iter().map(|(_, path)| path));
    Ok(())
}
