//! Read-only Pages panel rows in project order.
pub mod commands;
use std::collections::BTreeSet;
pub mod dockets;
pub mod roles;
use verity_document::{DocketFacts, Document, Identity, Refusal};

/// A page keeps its identity when its position or printed number changes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Page<'a> {
    /// Protection at capture time, including purpose and any assigned story.
    pub role: &'a verity_document::PageRole,
    /// Persistent page identity.
    pub id: Identity,
    /// Position within this docket when the view was built.
    pub position: usize,
    /// Resolved number including parity blanks, before folio suppression.
    pub folio: u64,
    /// Whether the page displays the resolved folio.
    pub visible: bool,
    /// Editable format, if linked.
    pub working: Option<Identity>,
}

/// One visible row. The first page in reading order can stand alone on either side.
#[derive(Debug, PartialEq, Eq)]
pub enum Row<'a> {
    /// Present even for empty or collapsed dockets.
    Header {
        /// Persistent docket identity.
        docket: Identity,
        /// Project position at capture time.
        position: usize,
        /// Authored name, facing and fixed start.
        facts: &'a DocketFacts,
        /// Whether the view hides this docket's spreads.
        collapsed: bool,
    },
    /// One or two pages belonging to the same docket.
    Spread {
        /// Owning docket.
        docket: Identity,
        /// Project position of the owning docket.
        position: usize,
        /// First page in reading order.
        first: Page<'a>,
        /// Partner on a paired spread.
        second: Option<Page<'a>>,
    },
}

/// Build visible rows for one revision. Collapse belongs to the caller's view.
///
/// # Errors
/// Returns a refusal for an inconsistent member or unrepresentable folio.
pub fn rows<'a>(
    document: &'a Document,
    collapsed: &BTreeSet<Identity>,
) -> Result<Vec<Row<'a>>, Refusal> {
    rows_with_defaults(
        document,
        collapsed,
        verity_document::DocketPagination::legacy(verity_document::Facing::Single, 1),
    )
}

/// Project the same output plan as proof and export with publication defaults.
///
/// # Errors
/// Refuses invalid membership or folios.
pub fn rows_with_defaults<'a>(
    document: &'a Document,
    collapsed: &BTreeSet<Identity>,
    defaults: verity_document::DocketPagination,
) -> Result<Vec<Row<'a>>, Refusal> {
    let output = crate::pagination::output_plan(document, defaults)?;
    let mut sides = output
        .into_iter()
        .filter_map(|side| side.page.map(|id| (id, side.folio, side.visible)));
    let mut rows = Vec::new();
    for (position, entry) in dockets::ordered(document).enumerate() {
        let (owner, facts) = entry?;
        let docket = owner.id;
        let hidden = collapsed.contains(&docket);
        rows.push(Row::Header {
            docket,
            position,
            facts,
            collapsed: hidden,
        });
        let members = sides.by_ref().take(document.page_count(docket)?);
        if hidden {
            members.count();
            continue;
        }
        let page = |(offset, (id, folio, visible)): (usize, (Identity, u64, bool))| {
            let facts = document.page_facts(id)?;
            Ok::<_, Refusal>(Page {
                role: &facts.role,
                id,
                position: offset,
                folio,
                visible,
                working: facts.working,
            })
        };
        let mut pages = members.enumerate().peekable();
        while let Some((offset, id)) = pages.next() {
            let spread = facts.pagination.facing.spread_index(offset);
            let partner =
                pages.next_if(|&(next, _)| facts.pagination.facing.spread_index(next) == spread);
            rows.push(Row::Spread {
                docket,
                position,
                first: page((offset, id))?,
                second: partner.map(page).transpose()?,
            });
        }
    }
    Ok(rows)
}
