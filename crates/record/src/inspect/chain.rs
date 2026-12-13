//! Record ordering and predecessor checks (Opn 5).
//! Used by: the captured-file reader before state application.
use crate::digest::Fingerprint;
use crate::snapshot::Record;
use crate::{RecordRefusal, SealedRecord};

/// The relationship of an in-turn record to its predecessor.
#[derive(Clone, Copy)]
pub(super) enum Link {
    Joined,
    BeyondBreak,
    Break(RecordRefusal),
}

/// None leaves the record out of the chain. A gap in numbers takes priority over a bad seal.
/// Used by: `Chain::advance`.
pub(super) fn link(
    previous: Option<SealedRecord>,
    header: Option<Fingerprint>,
    record: &Record<'_>,
) -> Option<Link> {
    let number = previous.map_or(0, |head| head.number);
    if record.number <= number {
        return None;
    }
    if record.number != number.saturating_add(1) {
        return Some(Link::Break(RecordRefusal::RecordMissing));
    }
    if previous.map(|head| head.seal).or(header) != Some(record.previous) {
        return Some(Link::Break(RecordRefusal::DoesNotJoin));
    }
    Some(Link::Joined)
}

/// Keep predecessor evidence independent of the document and its findings.
#[derive(Default)]
pub(super) struct Chain {
    previous: Option<SealedRecord>,
    broken: bool,
}

impl Chain {
    /// After a break, still check each new link without extending the joined prefix.
    /// Used by: `inspect::decide`.
    pub(super) fn advance(
        &mut self,
        header: Option<Fingerprint>,
        entry: crate::journal::Joined<'_>,
    ) -> Option<Link> {
        let link = link(self.previous, header, entry.record)?;
        self.previous = Some(entry.head);
        match link {
            Link::Break(_) => self.broken = true,
            Link::Joined if self.broken => return Some(Link::BeyondBreak),
            Link::Joined | Link::BeyondBreak => {}
        }
        Some(link)
    }
}
