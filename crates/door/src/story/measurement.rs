//! Checked linked trials, either fresh or using the active editing session’s cache.
use super::{Hosts, Identity, PlaceError, Plan, Position, Story, measure, placement};
use std::ops::Range;

/// The placed prefix and exact remainder of one linked edit.
#[derive(Debug)]
pub struct Measurement<'a> {
    /// Native frame IDs, pages and the revision used for this trial.
    pub hosts: Hosts<'a>,
    /// Retains both caret occurrences at soft breaks and the first unplaced position.
    pub placed: placement::Placed<'a>,
    /// In host order, including zero-length ranges for unused frames.
    /// Position(paragraph count, 0) denotes the end after the final paragraph.
    pub frames: Vec<Range<Position>>,
    /// Each occupied page once, in reading order.
    pub pages: Vec<Identity>,
    /// Exclusive ends in UTF-8 bytes plus one unit per completed paragraph,
    /// including empty and final paragraphs. A soft wrap adds no units.
    pub ends: Vec<usize>,
}

impl Measurement<'_> {
    /// Require a fresh trial to advance beyond an earlier remainder in the same source.
    ///
    /// # Errors
    /// Stop growth when additional capacity could not advance the first unplaced item.
    pub fn require_progress(&self, previous: Position) -> Result<(), PlaceError> {
        if let Some(at) = self.placed.remainder().filter(|&at| at <= previous) {
            return Err(PlaceError::NoProgress(at));
        }
        Ok(())
    }
}

impl<'doc> Story<'doc> {
    /// Validate the proposed edit and native frame chain, then place without the story cache.
    ///
    /// # Errors
    /// Refuses stale or incompatible inputs, failed composition and a wholly blocked chain.
    pub fn measure_linked<'a>(
        &'a self,
        edit: &'a Plan<'doc>,
        plan: &'a placement::Plan<'_>,
        engine: &impl measure::Engine,
    ) -> Result<Measurement<'a>, PlaceError> {
        let hosts = self.hosts(&edit.expected)?;
        self.validate_plan(&edit.expected, plan)?;
        let placed = plan
            .place(edit.draft(), engine)
            .map_err(PlaceError::Layout)?;
        Measurement::summarize(hosts, placed, edit)
    }

    /// Borrow a checked, unlinked publication proposal for repeated placement.
    /// Used by: automatic native text edits and frame drags.
    /// # Errors
    /// Refuses a stale proposal, a borrowed publication or a chain-bound session.
    pub fn reflow<'a, E: measure::Engine>(
        &'a self,
        edit: &'a Plan<'doc>,
        engine: &'a E,
    ) -> Result<Reflow<'a, 'doc, E>, PlaceError> {
        self.check(&edit.expected).map_err(|_| PlaceError::Stale)?;
        if self.linked.is_some() || !matches!(self.pages, std::borrow::Cow::Owned(_)) {
            return Err(PlaceError::Page);
        }
        Ok(Reflow {
            edit,
            engine,
            cache: &self.cache,
        })
    }
}

/// Reuse the proposed text and its original style environment across host trials.
/// Used by: desktop linked gestures and the final editor projection.
pub struct Reflow<'a, 'doc, E> {
    edit: &'a Plan<'doc>,
    engine: &'a E,
    cache: &'a placement::Cache<'doc>,
}

impl<E: measure::Engine> Reflow<'_, '_, E> {
    /// Bind the proposal to a prospective host's validated occurrence plan.
    /// The host lends only its pages. It cannot supply replacement text.
    /// Used by: native frame measurement and final selection projection.
    /// # Errors
    /// Refuses foreign revisions, dockets, invalid hosts or composition failures.
    pub fn place<'a>(
        &'a self,
        target: &Story<'_>,
        plan: &'a placement::Plan<'_>,
    ) -> Result<placement::Placed<'a>, PlaceError> {
        let stamp = &self.edit.expected;
        if target.stamp.base != stamp.base
            || target.stamp.owner != stamp.owner
            || !matches!(target.pages, std::borrow::Cow::Owned(_))
        {
            return Err(PlaceError::Stale);
        }
        target.validate_plan(&target.stamp, plan)?;
        plan.place_cached(self.edit.draft(), self.engine, self.cache)
            .map_err(PlaceError::Layout)
    }

    /// Report the same page and byte boundaries as a fresh linked measurement.
    /// Used by: automatic allocation, including retries with additional frames.
    /// # Errors
    /// Also refuses a missing native chain or a completely blocked first pass.
    pub fn measure<'a>(
        &'a self,
        target: &'a Story<'_>,
        plan: &'a placement::Plan<'_>,
    ) -> Result<Measurement<'a>, PlaceError> {
        let hosts = target.hosts(&target.stamp)?;
        Measurement::summarize(hosts, self.place(target, plan)?, self.edit)
    }
}

impl<'a> Measurement<'a> {
    fn summarize(
        hosts: Hosts<'a>,
        placed: placement::Placed<'a>,
        edit: &Plan<'_>,
    ) -> Result<Self, PlaceError> {
        let paragraphs = edit.proposed().paragraphs();
        let mut offsets = vec![0usize];
        let mut total = 0usize;
        for p in paragraphs {
            total = total
                .checked_add(p.text().len())
                .and_then(|n| n.checked_add(1))
                .ok_or(PlaceError::Layout(placement::Error::Range))?;
            offsets.push(total);
        }
        let mut result = Measurement {
            hosts,
            placed,
            frames: Vec::new(),
            pages: Vec::new(),
            ends: Vec::new(),
        };
        result.require_progress(Position(0, 0))?;
        collect(&mut result, &offsets)?;
        Ok(result)
    }
}

fn collect(result: &mut Measurement<'_>, offsets: &[usize]) -> Result<(), PlaceError> {
    let mut at = Position(0, 0);
    let mut rows = result.placed.rows().iter().peekable();
    let finish = result
        .placed
        .remainder()
        .unwrap_or(Position(offsets.len().saturating_sub(1), 0));
    for (i, &(_, page)) in result.hosts.frames.iter().enumerate() {
        while rows.next_if(|r| r.slot.room == i).is_some() {}
        let end = rows.peek().map_or(finish, |r| r.start);
        result.frames.push(at..end);
        if at == end {
            continue;
        }
        let offset = offsets
            .get(end.0)
            .and_then(|base| base.checked_add(end.1))
            .ok_or(PlaceError::Layout(placement::Error::Range))?;
        if result.pages.last() == Some(&page) {
            result.ends.pop();
        } else {
            result.pages.push(page);
        }
        result.ends.push(offset);
        at = end;
    }
    Ok(())
}
