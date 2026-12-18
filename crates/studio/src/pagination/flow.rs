//! Rebuild all measured story runs together from the fixed author revision.
use super::{Demand, Error, Fragment, Input, Pass, allocate};
use std::collections::BTreeSet;
use verity_document::{Change, DocketPagination, Document, Outcome, Own, publication::Frame};

/// After measuring the candidate, propose complete growth from the original source.
/// Supply a stable key and geometry for each new host. Existing frame chains and
/// surplus pages survive shrinkage. Only one run per story and docket is allowed.
///
/// # Errors
/// Refuses ambiguous demand, incompatible placements, invalid frames or excess growth.
pub fn flow(
    input: &Input<'_>,
    mut runs: Vec<Demand<'_>>,
    defaults: DocketPagination,
    mut make: impl FnMut(&Document, &Fragment) -> Result<Frame, Error>,
) -> Result<Pass, Error> {
    runs.sort_by_key(|r| (r.owner, r.docket));
    let mut draft = input.source.clone();
    let mut pass = Pass::default();
    let mut remaining = input.limits;
    let mut previous = None;
    for run in runs {
        let key = (run.owner, run.docket);
        if previous == Some(key) {
            return Err(Error::InvalidPlacement(run.owner));
        }
        previous = Some(key);
        let result = allocate(&draft, run, defaults, remaining)?;
        let growth = result
            .changes
            .iter()
            .filter(|c| matches!(c, Change::AddPage(..)))
            .count();
        remaining.pages = remaining
            .pages
            .checked_sub(growth)
            .ok_or(Error::PageLimit)?;
        stage(&mut draft, &mut pass, result.changes)?;
        let changes = attachments(&draft, run, &result.fragments, &mut make)?;
        stage(&mut draft, &mut pass, changes)?;
        if result.unplaced > 0 {
            pass.layout.unplaced.insert(key, result.unplaced);
        }
        let demand = pass.layout.continuations.entry(run.owner).or_default();
        *demand = demand.saturating_add(run.ends.len().saturating_sub(1));
        pass.layout.fragments.extend(result.fragments);
    }
    Ok(pass)
}

fn attachments(
    doc: &Document,
    run: Demand<'_>,
    fragments: &[Fragment],
    make: &mut impl FnMut(&Document, &Fragment) -> Result<Frame, Error>,
) -> Result<Vec<Change>, Error> {
    let Some(Own::Story(story)) = doc.row(run.owner).map(|r| &r.own) else {
        return Err(Error::InvalidPlacement(run.owner));
    };
    let docket = doc
        .row(run.docket)
        .ok_or(Error::InvalidPlacement(run.docket))?;
    let local: BTreeSet<_> = docket.order().collect();
    let mut occupied = BTreeSet::new();
    let mut at = story.frames.len();
    for (i, &id) in story.frames.iter().enumerate() {
        let Some(Own::Frame(frame)) = doc.row(id).map(|r| &r.own) else {
            return Err(Error::InvalidPlacement(id));
        };
        if local.contains(&frame.page) {
            occupied.insert(frame.page);
            at = i.saturating_add(1);
        }
    }
    let mut edits = Vec::new();
    for fragment in fragments.iter().filter(|f| !occupied.contains(&f.page)) {
        let frame = make(doc, fragment)?;
        if frame.page != fragment.page {
            return Err(Error::InvalidPlacement(frame.page));
        }
        edits.push(Change::AttachFrame(run.owner, at, frame));
        at = at.saturating_add(1);
    }
    Ok(edits)
}

pub(super) fn stage(
    draft: &mut Document,
    pass: &mut Pass,
    changes: Vec<Change>,
) -> Result<(), Error> {
    if let Outcome::Done(next, ..) = draft.apply_group(changes.iter().cloned())? {
        *draft = next;
        pass.changes.extend(changes);
    }
    Ok(())
}
