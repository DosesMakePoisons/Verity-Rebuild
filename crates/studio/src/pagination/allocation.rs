//! Allocate measured page ranges on a private revision, without editing frames.
mod linked;
use super::{Error, Fragment, Limits};
pub use linked::{Fit, LinkedRun, linked_flow};
pub(super) use linked::{coverage, source as linked_source};
use std::collections::BTreeSet;
use verity_document::{
    Change, Contraction, DocketPagination, Document, Identity, Outcome, Overflow, Own, PageFacts,
    PageRole, Write,
};

/// One measured run in a single docket. The content engine chooses the breaks.
#[derive(Clone, Copy, Debug)]
pub struct Demand<'a> {
    /// Stable story identity.
    pub owner: Identity,
    /// Only pages of this docket can participate.
    pub docket: Identity,
    /// Explicit first host for a run with no frames in this docket.
    /// If supplied on an existing run it must equal its first host.
    pub start: Option<Identity>,
    /// Strictly increasing exclusive source ends, one per required page.
    pub ends: &'a [usize],
}

/// Page decisions relative to the exact source used for measurement.
#[derive(Debug, PartialEq, Eq)]
pub struct Allocation {
    /// Measured ranges paired with their proposed hosts in reading order.
    pub fragments: Vec<Fragment>,
    /// Unplaced suffix of the demand, in pages, under manual overflow.
    pub unplaced: usize,
    /// Previously occupied hosts no longer needed, including protected ones.
    pub released: Vec<Identity>,
    /// Unused continuations of this owner. Never implies permission to delete.
    pub surplus: Vec<Identity>,
    /// Resolved policy for the later contraction review.
    pub contraction: Contraction,
    /// Checked page changes in application order for the detached proposal.
    pub changes: Vec<Change>,
}

fn page(doc: &Document, id: Identity) -> Result<&PageFacts, Error> {
    match doc.row(id).map(|r| &r.own) {
        Some(Own::Page(p)) => Ok(p),
        _ => Err(Error::InvalidPlacement(id)),
    }
}

pub(super) fn assigned(role: &PageRole, generator: Identity) -> bool {
    match role {
        PageRole::Authored => false,
        PageRole::Continuation { owner } => *owner == generator,
        PageRole::Reserved { allowed_owner, .. } => *allowed_owner == Some(generator),
    }
}

// A frame can keep using a promoted page. Empty authored pages never become
// implicit capacity. Consecutive frames on the same host consume one page.
fn hosts(doc: &Document, run: Demand<'_>, order: &[Identity]) -> Result<Vec<Identity>, Error> {
    let mut pages: Vec<_> = doc
        .story_hosts(run.owner, run.docket)
        .map_err(|err| Error::InvalidPlacement(err.thing().unwrap_or(run.owner)))?
        .into_iter()
        .map(|(_, page)| page)
        .collect();
    pages.dedup();
    if let Some(start) = run.start {
        if !order.contains(&start) || pages.first().is_some_and(|&id| id != start) {
            return Err(Error::InvalidPlacement(start));
        }
        if pages.is_empty() && run.ends.is_empty() {
            return Ok(pages);
        }
        if pages.is_empty() {
            super::protection::Intent::Reflow {
                page: start,
                owner: run.owner,
            }
            .protection(doc)
            .map_err(|_| Error::InvalidPlacement(start))?;
            pages.push(start);
        }
    }
    if pages.is_empty() {
        return Err(Error::InvalidPlacement(run.owner));
    }
    Ok(pages)
}

#[derive(Clone, Copy)]
struct Context<'a> {
    doc: &'a Document,
    run: Demand<'a>,
    order: &'a [Identity],
    policy: DocketPagination,
    unavailable: &'a [Identity],
}

impl Context<'_> {
    fn insert(
        &self,
        trial: &mut Document,
        add: Change,
        changes: &mut Vec<Change>,
    ) -> Result<Identity, Error> {
        let Outcome::Done(next, writes, _) = trial.apply(add.clone())? else {
            return Err(Error::InvalidPlacement(self.run.docket));
        };
        let id = writes
            .iter()
            .find_map(|w| match w {
                Write::Made(row) => Some(row.id),
                Write::Own { .. } | Write::List { .. } | Write::Removed(_) => None,
            })
            .ok_or(Error::InvalidPlacement(self.run.docket))?;
        changes.push(add);
        // Install inherited defaults before assigning ownership. Later relinks are overrides.
        let mut setup = Vec::new();
        if let Some(format) = self.policy.continuation_format {
            setup.push(Change::LinkFormat(vec![id], Some(format)));
        }
        setup.push(Change::SetPageRole(
            id,
            PageRole::Continuation {
                owner: self.run.owner,
            },
        ));
        let Outcome::Done(configured, ..) = next.apply_group(setup.iter().cloned())? else {
            return Err(Error::InvalidPlacement(id));
        };
        *trial = configured;
        changes.extend(setup);
        Ok(id)
    }
}

fn extend(
    context: Context<'_>,
    hosts: &mut Vec<Identity>,
    changes: &mut Vec<Change>,
    (target, budget): (usize, usize),
) -> Result<(), Error> {
    let Context {
        doc, run, order, ..
    } = context;
    let last = hosts
        .last()
        .copied()
        .or(run.start)
        .ok_or(Error::InvalidPlacement(run.owner))?;
    let mut at = order
        .iter()
        .position(|&p| p == last)
        .ok_or(Error::InvalidPlacement(last))?
        .saturating_add(1);
    for &id in order.iter().skip(at) {
        if hosts.len() == target
            || context.unavailable.contains(&id)
            || !assigned(&page(doc, id)?.role, run.owner)
        {
            break;
        }
        hosts.push(id);
        at = at.saturating_add(1);
    }
    let needed = target.saturating_sub(hosts.len());
    if needed > budget {
        return Err(Error::PageLimit);
    }
    let size = page(doc, last)?.size;
    let mut trial = doc.clone();
    for offset in 0..needed {
        hosts.push(context.insert(
            &mut trial,
            Change::AddPage(run.docket, at.saturating_add(offset), size),
            changes,
        )?);
    }
    Ok(())
}

/// Propose page placements from a stable source. Each retry starts from that
/// same source. The host retains control of content, settlement and publication.
///
/// # Errors
/// Rejects inconsistent order, invalid targets, non-progressing measurements,
/// creation beyond the page budget and refused Document changes.
pub fn allocate(
    doc: &Document,
    run: Demand<'_>,
    defaults: DocketPagination,
    limits: Limits,
) -> Result<Allocation, Error> {
    let row = doc
        .row(run.docket)
        .ok_or(Error::InvalidPlacement(run.docket))?;
    let Own::Docket(facts) = &row.own else {
        return Err(Error::InvalidPlacement(run.docket));
    };
    let policy = facts.pagination.resolved(defaults);
    policy.check_links(doc)?;
    let order: Vec<_> = row.order().collect();
    let pages = hosts(doc, run, &order)?;
    plan(
        Context {
            doc,
            run,
            order: &order,
            policy,
            unavailable: &[],
        },
        pages,
        limits,
    )
}

/// Place only the remaining contents ranges after the last measured body.
/// Unlike linked text, each contents body can belong to a separate story.
/// The host supplies the tail, resolved policy and pages held for Undo.
///
/// # Errors
/// Reject missing owners, stale or foreign hosts, invalid geometry links and limits.
pub fn allocate_contents(
    doc: &Document,
    run: Demand<'_>,
    policy: DocketPagination,
    unavailable: &[Identity],
) -> Result<Allocation, Error> {
    let tail = run.start.ok_or(Error::InvalidPlacement(run.owner))?;
    if doc.page_place(tail)?.docket != run.docket {
        return Err(Error::InvalidPlacement(tail));
    }
    super::protection::Intent::Reflow {
        page: tail,
        owner: run.owner,
    }
    .protection(doc)?;
    policy.check_links(doc)?;
    let order = doc
        .row(run.docket)
        .ok_or(Error::InvalidPlacement(run.docket))?
        .order()
        .collect::<Vec<_>>();
    let mut result = plan(
        Context {
            doc,
            run,
            order: &order,
            policy,
            unavailable,
        },
        vec![],
        Limits {
            passes: 4,
            pages: run.ends.len(),
        },
    )?;
    // Earlier bodies were measured outside this suffix and may still be occupied.
    result.surplus.clear();
    Ok(result)
}

fn plan(
    context: Context<'_>,
    mut pages: Vec<Identity>,
    limits: Limits,
) -> Result<Allocation, Error> {
    let Context {
        doc,
        run,
        order,
        policy,
        ..
    } = context;
    check_ends(run)?;
    let mut result = Allocation {
        fragments: vec![],
        unplaced: 0,
        released: pages.split_off(pages.len().min(run.ends.len())),
        surplus: vec![],
        contraction: policy.contraction,
        changes: vec![],
    };
    if pages.len() < run.ends.len() && policy.overflow == Overflow::Automatic {
        extend(
            context,
            &mut pages,
            &mut result.changes,
            (run.ends.len(), limits.pages),
        )?;
    }
    let used: BTreeSet<_> = pages.iter().copied().collect();
    result.unplaced = run.ends.len().saturating_sub(pages.len());
    for &id in order {
        if page(doc, id)?.role == (PageRole::Continuation { owner: run.owner })
            && !used.contains(&id)
        {
            result.surplus.push(id);
        }
    }
    result.fragments = fragments(run, &pages);
    Ok(result)
}

fn check_ends(run: Demand<'_>) -> Result<(), Error> {
    if run.ends.first() == Some(&0) || !run.ends.is_sorted_by(|a, b| a < b) {
        return Err(Error::Measurement("Page breaks must advance.".into()));
    }
    Ok(())
}

fn fragments(run: Demand<'_>, pages: &[Identity]) -> Vec<Fragment> {
    pages
        .iter()
        .zip(run.ends)
        .map(|(&page, &end)| Fragment {
            owner: run.owner,
            page,
            end,
        })
        .collect()
}

/// Map measured breaks to occupied existing hosts without growing or releasing pages.
/// Empty frames may leave gaps anywhere in the ordered chain.
///
/// # Errors
/// Refuses non-advancing ends or pages outside the given story's local host order.
pub fn measured_fragments(
    doc: &Document,
    run: Demand<'_>,
    occupied: &[Identity],
) -> Result<Vec<Fragment>, Error> {
    check_ends(run)?;
    if occupied.len() != run.ends.len() {
        return Err(Error::InvalidPlacement(run.owner));
    }
    let chain = doc.story_hosts(run.owner, run.docket)?;
    let mut pages = chain.iter().map(|&(_, page)| page).peekable();
    if let Some(first) = run.start
        && pages.peek() != Some(&first)
    {
        return Err(Error::InvalidPlacement(first));
    }
    let mut last = None;
    for &page in occupied {
        if last == Some(page) || !pages.any(|p| p == page) {
            return Err(Error::InvalidPlacement(page));
        }
        last = Some(page);
    }
    Ok(fragments(run, occupied))
}
