//! Record ordering and predecessor checks (Opn 5).
//! Used by: the captured-file reader before state application.
use crate::digest::Fingerprint;
use crate::snapshot::Record;
use crate::{RecordRefusal, SealedRecord};

/// The relationship of an in-turn record to its predecessor.
#[derive(Clone, Copy)]
pub(super) enum Link {
    Joined,
    Break(RecordRefusal),
}

/// None leaves the record out of the chain. A gap in numbers takes priority over a bad seal.
pub(super) fn link(
    previous: Option<SealedRecord>,
    header: Option<Fingerprint>,
    record: &Record<'_>,
) -> Option<Link> {
    let number = previous.map_or(0, |p| p.number);
    if record.number <= number {
        return None;
    }
    if record.number != number.saturating_add(1) {
        return Some(Link::Break(RecordRefusal::RecordMissing));
    }
    if previous.map(|p| p.seal).or(header) != Some(record.previous) {
        return Some(Link::Break(RecordRefusal::DoesNotJoin));
    }
    Some(Link::Joined)
}
