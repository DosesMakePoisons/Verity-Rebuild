//! Allocate measured page ranges on a private revision, without editing frames.
use super::{Error, Fragment, Limits};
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

fn assigned(role: &PageRole, generator: Identity) -> bool {
    match role {
        PageRole::Authored => false,
        PageRole::Continuation { owner } => *owner == generator,
        PageRole::Reserved { allowed_owner, .. } => *allowed_owner == Some(generator),
    }
}

// A frame can keep using a promoted page. Empty authored pages never become
// implicit capacity. Consecutive frames on the same host consume one page.
fn hosts(doc: &Document, run: Demand<'_>, order: &[Identity]) -> Result<Vec<Identity>, Error> {
    let Some(Own::Story(story)) = doc.row(run.owner).map(|r| &r.own) else {
        return Err(Error::InvalidPlacement(run.owner));
    };
    let mut pages = Vec::new();
    let local: BTreeSet<_> = order.iter().copied().collect();
    let mut remaining = order.iter();
    for &id in &story.frames {
        let Some(Own::Frame(frame)) = doc.row(id).map(|r| &r.own) else {
            return Err(Error::InvalidPlacement(id));
        };
        if pages.last() == Some(&frame.page) || !local.contains(&frame.page) {
            continue;
        }
        if !remaining.any(|&p| p == frame.page) {
            return Err(Error::InvalidPlacement(frame.page));
        }
        pages.push(frame.page);
    }
    if let Some(start) = run.start {
        if !order.contains(&start) || pages.first().is_some_and(|&id| id != start) {
            return Err(Error::InvalidPlacement(start));
        }
        if pages.is_empty() && run.ends.is_empty() {
            return Ok(pages);
        }
        if pages.is_empty() {
            pages.push(start);
        }
    }
    if pages.is_empty() {
        return Err(Error::InvalidPlacement(run.owner));
    }
    for &id in &pages {
        let role = &page(doc, id)?.role;
        if *role != PageRole::Authored && !assigned(role, run.owner) {
            return Err(Error::InvalidPlacement(id));
        }
    }
    Ok(pages)
}

#[derive(Clone, Copy)]
struct Context<'a> {
    doc: &'a Document,
    run: Demand<'a>,
    order: &'a [Identity],
    policy: DocketPagination,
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
        let mut setup = vec![Change::SetPageRole(
            id,
            PageRole::Continuation {
                owner: self.run.owner,
            },
        )];
        if let Some(format) = self.policy.continuation_format {
            setup.push(Change::LinkFormat(vec![id], Some(format)));
        }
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
    result: &mut Allocation,
    budget: usize,
) -> Result<(), Error> {
    let Context {
        doc, run, order, ..
    } = context;
    let last = *hosts.last().ok_or(Error::InvalidPlacement(run.owner))?;
    let mut at = order
        .iter()
        .position(|&p| p == last)
        .ok_or(Error::InvalidPlacement(last))?
        .saturating_add(1);
    for &id in order.iter().skip(at) {
        if hosts.len() == run.ends.len() || !assigned(&page(doc, id)?.role, run.owner) {
            break;
        }
        hosts.push(id);
        at = at.saturating_add(1);
    }
    let needed = run.ends.len().saturating_sub(hosts.len());
    if needed > budget {
        return Err(Error::PageLimit);
    }
    let size = page(doc, last)?.size;
    let mut trial = doc.clone();
    for offset in 0..needed {
        hosts.push(context.insert(
            &mut trial,
            Change::AddPage(run.docket, at.saturating_add(offset), size),
            &mut result.changes,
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
    if run.ends.first() == Some(&0) || !run.ends.is_sorted_by(|a, b| a < b) {
        return Err(Error::Measurement("Page breaks must advance.".into()));
    }
    let policy = facts.pagination.resolved(defaults);
    policy.check_links(doc)?;
    let order: Vec<_> = row.order().collect();
    let mut pages = hosts(doc, run, &order)?;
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
            Context {
                doc,
                run,
                order: &order,
                policy,
            },
            &mut pages,
            &mut result,
            limits.pages,
        )?;
    }
    let used: BTreeSet<_> = pages.iter().copied().collect();
    result.unplaced = run.ends.len().saturating_sub(pages.len());
    for id in order {
        if page(doc, id)?.role == (PageRole::Continuation { owner: run.owner })
            && !used.contains(&id)
        {
            result.surplus.push(id);
        }
    }
    result.fragments = pages
        .into_iter()
        .zip(run.ends)
        .map(|(page, &end)| Fragment {
            owner: run.owner,
            page,
            end,
        })
        .collect();
    Ok(result)
}
