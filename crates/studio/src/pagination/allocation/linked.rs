//! Measure the actual linked chain after each incremental capacity change.
use super::super::{Input, Pass, flow::stage};
use super::{Context, Demand, Error, extend, measured_fragments};
use verity_document::{
    Change, DocketPagination, Document, Identity, Overflow, Own, publication::Frame,
    story::Position,
};

/// One durable story in one docket and the publication defaults.
#[derive(Clone, Copy)]
pub struct LinkedRun {
    /// Story identity, independent of the docket.
    pub owner: Identity,
    /// Docket containing the entire linked chain.
    pub docket: Identity,
    /// Resolve inherited overflow and continuation formatting here.
    pub defaults: DocketPagination,
}

/// Checked measurement of the current draft, in occupied page order.
pub struct Fit {
    /// Unique pages with at least one line.
    pub pages: Vec<Identity>,
    /// Exclusive UTF-8 ends including a unit for each completed paragraph.
    pub ends: Vec<usize>,
    /// First unplaced paragraph and byte.
    pub remainder: Option<Position>,
}

// Extend after the last physical host, including empty trailing frames.
fn capacity(
    doc: &Document,
    mut run: Demand<'_>,
    policy: DocketPagination,
    remaining: usize,
) -> Result<(Identity, Vec<Change>), Error> {
    let row = doc
        .row(run.docket)
        .ok_or(Error::InvalidPlacement(run.docket))?;
    let order = row.order().collect::<Vec<_>>();
    let tail = doc
        .story_hosts(run.owner, run.docket)?
        .last()
        .ok_or(Error::InvalidPlacement(run.owner))?
        .1;
    run.start = Some(tail);
    let mut pages = vec![];
    let mut changes = vec![];
    extend(
        Context {
            doc,
            run,
            order: &order,
            policy,
            unavailable: &[],
        },
        &mut pages,
        &mut changes,
        (1, remaining),
    )?;
    Ok((pages.pop().ok_or(Error::InvalidPlacement(tail))?, changes))
}

pub(in crate::pagination) fn source(
    doc: &Document,
    run: LinkedRun,
) -> Result<(&verity_document::publication::Story, DocketPagination), Error> {
    let Some(Own::Story(story)) = doc.row(run.owner).map(|r| &r.own) else {
        return Err(Error::InvalidPlacement(run.owner));
    };
    if doc.story_hosts(run.owner, run.docket)?.len() != story.frames.len() {
        return Err(Error::InvalidPlacement(run.owner));
    }
    let Some(Own::Docket(facts)) = doc.row(run.docket).map(|r| &r.own) else {
        return Err(Error::InvalidPlacement(run.docket));
    };
    let policy = facts.pagination.resolved(run.defaults);
    policy.check_links(doc)?;
    Ok((story, policy))
}

// Verify each break against the authored bytes, including empty paragraph units.
// The final boundary must equal the first unplaced position or the entire source.
pub(in crate::pagination) fn coverage(
    doc: &Document,
    story: &verity_document::publication::Story,
    fit: &Fit,
) -> Result<usize, Error> {
    let mut base = 0usize;
    let mut breaks = fit.ends.iter().copied().peekable();
    let mut stop = None;
    for (i, &id) in story.paragraphs.iter().enumerate() {
        let Some(Own::Paragraph(p)) = doc.row(id).map(|r| &r.own) else {
            return Err(Error::InvalidPlacement(id));
        };
        let next = base
            .checked_add(p.text.len())
            .and_then(|n| n.checked_add(1))
            .ok_or(Error::InvalidPlacement(id))?;
        while let Some(end) = breaks.next_if(|&n| n < next) {
            valid_byte(&p.text, end.saturating_sub(base), id)?;
        }
        if let Some(Position(n, byte)) = fit.remainder
            && n == i
        {
            valid_byte(&p.text, byte, id)?;
            stop = base.checked_add(byte);
        }
        base = next;
    }
    let end = if fit.remainder.is_none() {
        base
    } else {
        stop.ok_or_else(|| Error::Measurement("Missing remainder paragraph.".into()))?
    };
    if fit.ends.last() != Some(&end) {
        return Err(Error::Measurement(
            "Page coverage does not match the remaining text.".into(),
        ));
    }
    Ok(end)
}
fn valid_byte(text: &str, byte: usize, id: Identity) -> Result<(), Error> {
    if !text.is_char_boundary(byte) || (byte != 0 && byte == text.len()) {
        return Err(Error::InvalidPlacement(id));
    }
    Ok(())
}

/// Build one complete proposal from the fixed author revision. Each new page and
/// frame is checked on the private draft before measuring its new chain.
///
/// # Errors
/// Refuses bad coverage, stalled flow, excess pages or any failed dependent edit.
pub fn linked_flow(
    input: &Input<'_>,
    run: LinkedRun,
    mut measure: impl FnMut(&Document) -> Result<Fit, Error>,
    mut make: impl FnMut(&Document, Identity) -> Result<Frame, Error>,
) -> Result<Pass, Error> {
    let mut draft = input.source.clone();
    let mut pass = Pass::default();
    let mut remaining = input.limits.pages;
    let mut previous = 0;
    let (owner, docket) = (run.owner, run.docket);
    let (story, policy) = source(input.source, run)?;
    let mut added = 0usize;
    loop {
        let fit = measure(&draft)?;
        let demand = Demand {
            owner,
            docket,
            start: None,
            ends: &fit.ends,
        };
        pass.layout.fragments = measured_fragments(&draft, demand, &fit.pages)?;
        let end = coverage(input.source, story, &fit)?;
        if end <= previous {
            let Position(paragraph, byte) = fit.remainder.ok_or(Error::InvalidPlacement(owner))?;
            return Err(Error::Measurement(format!(
                "Story {} cannot fit paragraph {} at byte {byte} in the new frame.",
                owner.value(),
                paragraph.saturating_add(1)
            )));
        }
        pass.layout
            .continuations
            .insert(owner, fit.pages.len().saturating_sub(1));
        let Some(at) = fit.remainder else {
            return Ok(pass);
        };
        if policy.overflow != Overflow::Automatic {
            pass.layout.unplaced.insert((owner, docket), 1);
            pass.layout.remainders.insert((owner, docket), at);
            return Ok(pass);
        }
        previous = end;
        let (page, changes) = capacity(&draft, demand, policy, remaining)?;
        if !changes.is_empty() {
            remaining = remaining.checked_sub(1).ok_or(Error::PageLimit)?;
        }
        stage(&mut draft, &mut pass, changes)?;
        let frame = make(&draft, page)?;
        if frame.page != page {
            return Err(Error::InvalidPlacement(frame.page));
        }
        let index = story.frames.len().saturating_add(added);
        added = added.saturating_add(1);
        stage(
            &mut draft,
            &mut pass,
            vec![Change::AttachFrame(owner, index, frame)],
        )?;
    }
}
