//! Physical part recognition within the single captured extent (Fil 2 and Opn 2).
//! Used by: the opening scan before project, grammar and chain checks.
use crate::refusal::LimitMet;
use crate::wire::{self, Part, PartKind};
use crate::{RecordError, fingerprint};
use std::io::{Read, Seek};

/// One opening, including its possible second scan. Charge metadata bodies before reading,
/// even when their fingerprint later fails. Asset payloads never consume this allowance.
/// Used by: `inspect::inspect_handle` and `next_part`.
pub(super) struct Budget {
    pub(super) end: u64,
    remaining: u64,
}

impl Budget {
    /// Allow eight times the file length and a fixed 16 MiB for small files.
    /// Used by: `inspect::inspect_handle`.
    pub(super) fn new(end: u64) -> Self {
        Self {
            end,
            remaining: end.saturating_mul(8).saturating_add(16 * 1024 * 1024),
        }
    }
    /// Refuse a single large allocation or exhaustion across multiple candidates.
    /// Used by: `read_candidate`.
    fn charge(&mut self, bytes: u64) -> Result<(), RecordError> {
        const MAX_METADATA: u64 = 64 * 1024 * 1024;
        if bytes > MAX_METADATA {
            return Err(RecordError::reader_limit(LimitMet::MetadataBytes));
        }
        self.remaining = self
            .remaining
            .checked_sub(bytes)
            .ok_or_else(|| RecordError::reader_limit(LimitMet::SearchBytes))?;
        Ok(())
    }
}

/// Only metadata bodies are read here. Asset bytes are checked on demand (Ast 2).
pub(super) enum Contents {
    Header(Vec<u8>),
    Record(Vec<u8>),
    Asset,
    Opaque,
}

/// Check the frame and verify metadata before reading its version (Opn 4). A rejected
/// candidate leaves the search open. A disk error ends it.
/// Used by: `next_part`.
fn read_candidate(
    file: &mut (impl Read + Seek),
    offset: u64,
    budget: &mut Budget,
) -> Result<Option<(Part, Contents)>, RecordError> {
    let Some(part) = wire::part_at(file, offset, budget.end).map_err(RecordError::read)? else {
        return Ok(None);
    };
    let contents = match part.kind {
        Some(PartKind::Header | PartKind::Record) => {
            budget.charge(part.length)?;
            let bytes = wire::read_body(file, part).map_err(RecordError::read)?;
            if fingerprint(&bytes) != part.seal {
                return Ok(None);
            }
            if part.kind == Some(PartKind::Header) {
                Contents::Header(bytes)
            } else {
                Contents::Record(bytes)
            }
        }
        Some(PartKind::Asset) => Contents::Asset,
        Some(PartKind::Mark) => return Ok(None),
        None => Contents::Opaque,
    };
    Ok(Some((part, contents)))
}

/// Opn 2. Rejected candidates can contain valid parts. Resume one byte after their marker.
/// Used by: `inspect::scan`.
pub(super) fn next_part(
    file: &mut (impl Read + Seek),
    start: u64,
    budget: &mut Budget,
) -> Result<Option<(Part, Contents)>, RecordError> {
    // Most frames are contiguous. Do not read ahead across a valid boundary.
    if let Some(found) = read_candidate(file, start, budget)? {
        return Ok(Some(found));
    }
    wire::search_markers(
        file,
        start.saturating_add(1),
        budget.end,
        |reader, offset| read_candidate(reader, offset, budget),
    )
}

/// Owner's alpha limits. One large body and cumulative search work have separate boundaries.
#[test]
fn metadata_and_search_limits_accept_the_last_byte() {
    let mut budget = Budget::new(8_388_608);
    assert!(budget.charge(67_108_864).is_ok());
    assert!(budget.charge(16_777_216).is_ok());
    assert_eq!(
        budget.charge(1).err().map(|e| e.refusal.cause),
        Some(crate::InTheWay::Limit("search_bytes"))
    );
    let mut large = Budget::new(u64::MAX);
    assert_eq!(
        large.charge(67_108_865).err().map(|e| e.refusal.cause),
        Some(crate::InTheWay::Limit("metadata_bytes"))
    );
}
