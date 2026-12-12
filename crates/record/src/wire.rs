//! Big-endian self-delimiting Record items and physical part framing.
//!
//! A file is a run of parts (brief Fil 1). A part is a head of 21 bytes, a body, and the
//! 32-byte fingerprint of the body, so it costs 53 bytes beyond its body. The head is the 8
//! marker bytes, 1 byte for the kind of part, 8 bytes counting the body's bytes, and 4 check
//! bytes: the first 4 of the fingerprint of the 17 bytes before them.
//!
//! Asset bodies are raw bytes. Unknown bodies are opaque. Header and record bodies each
//! encode one item (Sea 1, Fil 5). An item begins with one tag byte: 0 nothing; 1 a whole
//! number, in 8 bytes; 3 text and 4 bytes, each an 8-byte count and then that many bytes;
//! 5 a list and 6 a group, each an 8-byte count and then that many items. Every number is
//! written big end first. Tag 2 and tags from 7 up are not sound.
//! Used by: native creation, inspection and version-prefix checks.
use crate::FieldValue::{Bytes, Group, List, Nothing, Text, Whole};
use crate::{FieldValue, fingerprint};
use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom};
pub(crate) const MARKER: [u8; 8] = [0x89, b'V', b'E', b'R', b'I', b'T', b'Y', 10];

const MAX_NESTING: u8 = 16;
const CHECKED_PREFIX: usize = 17;
const HEAD_BYTES: usize = 21;
const FINGERPRINT_BYTES: usize = 32;
pub(crate) const PART_OVERHEAD: u64 = 53;

/// Export, creation and append save already bounded identities and counters as signed wholes.
pub(crate) fn whole(value: u64) -> FieldValue {
    Whole(i64::from_be_bytes(value.to_be_bytes()))
}

pub(crate) fn to_count(length: usize) -> u64 {
    u64::try_from(length).unwrap_or(u64::MAX)
}
fn count(out: &mut Vec<u8>, len: usize) {
    out.extend(to_count(len).to_be_bytes());
}
pub(crate) fn encode(value: &FieldValue, out: &mut Vec<u8>) {
    match value {
        Nothing => out.push(0),
        Whole(n) => {
            out.push(1);
            out.extend(n.to_be_bytes());
        }
        Text(s) => {
            out.push(3);
            count(out, s.len());
            out.extend(s.as_bytes());
        }
        Bytes(data) => {
            out.push(4);
            count(out, data.len());
            out.extend(data);
        }
        List(items) | Group(items) => {
            out.push(if matches!(value, List(_)) { 5 } else { 6 });
            count(out, items.len());
            for item in items {
                encode(item, out);
            }
        }
    }
}
pub(crate) fn header(project: &[u8; FINGERPRINT_BYTES]) -> FieldValue {
    Group(vec![
        Text("Verity save".to_owned()),
        Whole(1),
        Bytes(project.to_vec()),
    ])
}
pub(crate) fn append_part(
    out: &mut Vec<u8>,
    kind: u8,
    value: &FieldValue,
) -> [u8; FINGERPRINT_BYTES] {
    let mut body = Vec::new();
    encode(value, &mut body);
    let mut head = MARKER.to_vec();
    head.push(kind);
    count(&mut head, body.len());
    let check = fingerprint(&head);
    let seal = fingerprint(&body);
    out.extend(head);
    out.extend(check.iter().take(4));
    out.extend(body);
    out.extend(seal);
    seal
}

fn unsigned(input: &mut &[u8]) -> Option<u64> {
    Some(u64::from_be_bytes(input.split_off(..8)?.try_into().ok()?))
}
fn tag(input: &mut &[u8]) -> Option<u8> {
    let (tag, rest) = input.split_first()?;
    *input = rest;
    Some(*tag)
}
fn item(input: &mut &[u8], depth: u8) -> Option<FieldValue> {
    let tag = tag(input)?;
    if tag == 0 {
        return Some(Nothing);
    }
    let number = unsigned(input)?;
    if tag == 1 {
        return Some(Whole(i64::from_be_bytes(number.to_be_bytes())));
    }
    let amount = usize::try_from(i64::try_from(number).ok()?).ok()?;
    match tag {
        3 => Some(Text(
            std::str::from_utf8(input.split_off(..amount)?)
                .ok()?
                .to_owned(),
        )),
        4 => Some(Bytes(input.split_off(..amount)?.to_vec())),
        5 | 6 => {
            // Every child needs a tag byte. Reject an impossible count before visiting any child.
            if amount > input.len() {
                return None;
            }
            let child_depth = depth.checked_sub(1)?;
            let mut values = Vec::new();
            for _ in 0..amount {
                values.push(item(input, child_depth)?);
            }
            Some(if tag == 5 {
                List(values)
            } else {
                Group(values)
            })
        }
        _ => None,
    }
}
pub(crate) fn decode(mut bytes: &[u8]) -> Option<FieldValue> {
    let result = item(&mut bytes, MAX_NESTING)?;
    bytes.is_empty().then_some(result)
}
pub(crate) fn prefix<const N: usize>(mut bytes: &[u8]) -> Option<[FieldValue; N]> {
    if tag(&mut bytes)? != 6 {
        return None;
    }
    let count = unsigned(&mut bytes)?;
    if count < to_count(N) || i64::try_from(count).is_err() {
        return None;
    }
    let mut fields = Vec::new();
    for _ in 0..N {
        fields.push(item(&mut bytes, 0)?);
    }
    fields.try_into().ok()
}
/// An extent already checked against the captured file length.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Part {
    pub(crate) offset: u64,
    pub(crate) body: u64,
    pub(crate) length: u64,
    pub(crate) end: u64,
    pub(crate) kind: u8,
    pub(crate) seal: [u8; FINGERPRINT_BYTES],
}
pub(crate) fn part_at(
    file: &mut (impl Read + Seek),
    offset: u64,
    extent: u64,
) -> io::Result<Option<Part>> {
    if extent.saturating_sub(offset) < PART_OVERHEAD {
        return Ok(None);
    }
    file.seek(SeekFrom::Start(offset))?;
    let mut head = [0; HEAD_BYTES];
    crate::faults::reading(offset, to_count(HEAD_BYTES))?;
    file.read_exact(&mut head)?;
    let (prefix, check) = head.split_at(CHECKED_PREFIX);
    if !prefix.starts_with(&MARKER) || !fingerprint(prefix).starts_with(check) {
        return Ok(None);
    }
    let Some([kind, length @ ..]) = prefix.get(MARKER.len()..) else {
        return Ok(None);
    };
    let Ok(length) = <[u8; 8]>::try_from(length) else {
        return Ok(None);
    };
    let length = u64::from_be_bytes(length);
    let body = offset.saturating_add(to_count(HEAD_BYTES));
    let Some(trailer) = body.checked_add(length) else {
        return Ok(None);
    };
    let Some(end) = trailer
        .checked_add(to_count(FINGERPRINT_BYTES))
        .filter(|n| *n <= extent)
    else {
        return Ok(None);
    };
    file.seek(SeekFrom::Start(trailer))?;
    let mut seal = [0; FINGERPRINT_BYTES];
    crate::faults::reading(trailer, to_count(FINGERPRINT_BYTES))?;
    file.read_exact(&mut seal)?;
    Ok(Some(Part {
        offset,
        body,
        length,
        end,
        kind: *kind,
        seal,
    }))
}
pub(crate) fn read_body(file: &mut (impl Read + Seek), part: Part) -> io::Result<Vec<u8>> {
    file.seek(SeekFrom::Start(part.body))?;
    crate::faults::reading(part.body, part.length)?;
    let mut bytes = Vec::new();
    file.take(part.length).read_to_end(&mut bytes)?;
    if to_count(bytes.len()) != part.length {
        return Err(io::ErrorKind::UnexpectedEof.into());
    }
    Ok(bytes)
}

pub(crate) struct VerifiedAsset {
    pub(crate) part: Part,
    pub(crate) chunks: Vec<[u8; FINGERPRINT_BYTES]>,
}

pub(crate) fn verified_copy(
    file: &mut File,
    copies: &[Part],
    hash: [u8; FINGERPRINT_BYTES],
) -> io::Result<Option<VerifiedAsset>> {
    for &part in copies.iter().rev() {
        file.seek(SeekFrom::Start(part.body))?;
        crate::faults::reading(part.body, part.length)?;
        let (found, chunks) = crate::digest::asset_fingerprints(file, part.length)?;
        if found == hash {
            return Ok(Some(VerifiedAsset { part, chunks }));
        }
    }
    Ok(None)
}

/// The first place from `offset` on where the eight marker bytes of a part begin, or `end`
/// when there is none. Matching the entire marker avoids repeated reads for isolated
/// first bytes. Seven bytes of overlap cover markers that straddle a read boundary.
/// Used by: `Walk::advance`.
pub(crate) fn next_marker(file: &mut File, mut offset: u64, end: u64) -> io::Result<u64> {
    let mut buffer = [0; 8192];
    while end.saturating_sub(offset) >= to_count(MARKER.len()) {
        let count = usize::try_from(end.saturating_sub(offset).min(to_count(buffer.len())))
            .map_err(io::Error::other)?;
        let bytes = buffer.get_mut(..count).ok_or(io::ErrorKind::InvalidData)?;
        file.seek(SeekFrom::Start(offset))?;
        crate::faults::reading(offset, to_count(count))?;
        file.read_exact(bytes)?;
        if let Some(index) = bytes
            .windows(MARKER.len())
            .position(|window| window == MARKER)
        {
            return Ok(offset.saturating_add(to_count(index)));
        }
        let kept = MARKER.len().saturating_sub(1);
        offset = offset.saturating_add(to_count(count.saturating_sub(kept)));
    }
    Ok(end)
}
