//! Cold, checked trial geometry. No edits, cache updates or page creation.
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
