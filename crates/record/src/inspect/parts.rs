//! Physical part recognition within the single captured extent (Fil 2 and Opn 2).
//! Used by: the opening scan before project, grammar and chain checks.
use crate::wire::{self, Part, PartKind};
use crate::{RecordError, fingerprint};
use std::io::{self, Read, Seek};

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
    end: u64,
) -> io::Result<Option<(Part, Contents)>> {
    let Some(part) = wire::part_at(file, offset, end)? else {
        return Ok(None);
    };
    let contents = match part.kind {
        Some(PartKind::Header | PartKind::Record) => {
            let bytes = wire::read_body(file, part)?;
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
    end: u64,
) -> Result<Option<(Part, Contents)>, RecordError> {
    let mut search = start..end;
    while let Some(offset) = search.next() {
        if let Some(found) = read_candidate(file, offset, end).map_err(RecordError::read)? {
            return Ok(Some(found));
        }
        search.start = wire::next_marker(file, search.start, end).map_err(RecordError::read)?;
    }
    Ok(None)
}
