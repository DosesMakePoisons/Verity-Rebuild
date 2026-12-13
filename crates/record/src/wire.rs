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
use crate::digest::{FINGERPRINT_BYTES, Fingerprint};
use crate::types::ProjectId;
use crate::{FieldValue, RecordError, fingerprint};
use std::io::{self, Read, Seek, SeekFrom};
pub(crate) const MARKER: [u8; 8] = [0x89, b'V', b'E', b'R', b'I', b'T', b'Y', 10];

const MAX_NESTING: u8 = 16;
const CHECKED_PREFIX: usize = 17;
const HEAD_BYTES: usize = 21;
pub(crate) const PART_OVERHEAD: usize = HEAD_BYTES + FINGERPRINT_BYTES;

/// Fil 2 leaves unknown part kinds opaque. Only known kinds can be written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PartKind {
    Header,
    Record,
    Asset,
    Mark,
}

impl PartKind {
    /// Creation and append put this number immediately after the marker.
    /// Used by: `append_part`.
    fn saved_number(self) -> u8 {
        match self {
            Self::Header => 1,
            Self::Record => 2,
            Self::Asset => 3,
            Self::Mark => 4,
        }
    }

    /// The scanner can skip an unknown part by its extent.
    /// Used by: `part_at`.
    fn parse(number: u8) -> Option<Self> {
        use PartKind::{Asset, Header, Mark, Record};
        [Header, Record, Asset, Mark]
            .into_iter()
            .find(|kind| kind.saved_number() == number)
    }
}

/// Sea 1 leaves tag 2 unassigned.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ItemTag {
    Nothing,
    Whole,
    Text,
    Bytes,
    List,
    Group,
}

impl ItemTag {
    /// Item encoding and prefix checks share the same first byte.
    /// Used by: `encode`, `prefix`.
    fn saved_number(self) -> u8 {
        match self {
            Self::Nothing => 0,
            Self::Whole => 1,
            Self::Text => 3,
            Self::Bytes => 4,
            Self::List => 5,
            Self::Group => 6,
        }
    }

    /// A full item cannot be decoded without a known tag.
    /// Used by: `read_item`.
    fn parse(number: u8) -> Option<Self> {
        use ItemTag::{Bytes, Group, List, Nothing, Text, Whole};
        [Nothing, Whole, Text, Bytes, List, Group]
            .into_iter()
            .find(|tag| tag.saved_number() == number)
    }
}

/// Export, creation and append save already bounded identities and counters as signed wholes.
/// Used by: `export::identity`, `FirstRecords::file`, `append_wire::change`.
pub(crate) fn whole(value: u64) -> FieldValue {
    Whole(i64::from_be_bytes(value.to_be_bytes()))
}

/// Convert a memory length to a file count, saturating at the largest file count if the host
/// can address more.
/// Used by: `write_count`, `append_wire::encoded_size`.
pub(crate) fn to_count(length: usize) -> u64 {
    u64::try_from(length).unwrap_or(u64::MAX)
}
/// Append an eight-byte big-endian count. Its enclosing tag determines whether it counts bytes
/// or child items.
/// Used by: `encode`, `append_part`.
fn write_count(output: &mut Vec<u8>, length: usize) {
    output.extend(to_count(length).to_be_bytes());
}
/// Append one self-contained item to the existing buffer. Preserve text bytes, child order and
/// the distinction between groups and lists.
/// Used by: `append_part`, `Source::record`.
pub(crate) fn encode(value: &FieldValue, output: &mut Vec<u8>) {
    match value {
        Nothing => output.push(ItemTag::Nothing.saved_number()),
        Whole(number) => {
            output.push(ItemTag::Whole.saved_number());
            output.extend(number.to_be_bytes());
        }
        Text(text) => {
            output.push(ItemTag::Text.saved_number());
            write_count(output, text.len());
            output.extend(text.as_bytes());
        }
        Bytes(data) => {
            output.push(ItemTag::Bytes.saved_number());
            write_count(output, data.len());
            output.extend(data);
        }
        List(items) | Group(items) => {
            let tag = if matches!(value, List(_)) {
                ItemTag::List
            } else {
                ItemTag::Group
            };
            output.push(tag.saved_number());
            write_count(output, items.len());
            for item in items {
                encode(item, output);
            }
        }
    }
}
/// Build the version-one header fields so creation and reconstruction use the same project
/// seal.
/// Used by: `FirstRecords::file`, `Source::record`.
pub(crate) fn header(project: &ProjectId) -> FieldValue {
    Group(vec![
        Text("Verity save".to_owned()),
        Whole(1),
        Bytes(project.to_vec()),
    ])
}
/// Append the framed part and return its body seal for the next link. The shorter check on the
/// head covers only the marker, kind and size.
/// Used by: `FirstRecords::append`, `append_io::commit`.
pub(crate) fn append_part(output: &mut Vec<u8>, kind: PartKind, value: &FieldValue) -> Fingerprint {
    let mut body = Vec::new();
    encode(value, &mut body);
    let mut head = MARKER.to_vec();
    head.push(kind.saved_number());
    write_count(&mut head, body.len());
    let check = fingerprint(&head);
    let seal = fingerprint(&body);
    output.extend(head);
    output.extend(check.iter().take(4));
    output.extend(body);
    output.extend(seal);
    seal
}

/// Consume one full eight-byte word in file order. Leave a short input untouched.
/// Used by: `read_count`, `read_item`, `prefix`.
fn read_unsigned(input: &mut &[u8]) -> Option<u64> {
    Some(u64::from_be_bytes(input.split_off(..8)?.try_into().ok()?))
}
/// Consume the next tag byte if present. Its caller decides which tags are admissible.
/// Used by: `read_item`, `prefix`.
fn read_tag(input: &mut &[u8]) -> Option<u8> {
    let (tag, rest) = input.split_first()?;
    *input = rest;
    Some(*tag)
}
/// Sea 9 counts must fit both a signed whole and the reader's address space.
/// Used by: `read_counted_bytes`, `read_item`.
fn read_count(input: &mut &[u8]) -> Option<usize> {
    usize::try_from(i64::try_from(read_unsigned(input)?).ok()?).ok()
}

/// Text and byte items must fit in the remaining body.
/// Used by: `read_item`.
fn read_counted_bytes<'a>(input: &mut &'a [u8]) -> Option<&'a [u8]> {
    let amount = read_count(input)?;
    input.split_off(..amount)
}
/// Consume one item within the remaining nesting allowance. Reject unknown tags, invalid text
/// and incomplete children. On failure the caller must discard the partial read.
/// Used by: `decode`, `prefix`.
fn read_item(input: &mut &[u8], depth: u8, left: &mut Option<usize>) -> Option<FieldValue> {
    let tag = ItemTag::parse(read_tag(input)?)?;
    // Count the root and all descendants together. None distinguishes exhaustion from malformed input.
    *left = (*left)?.checked_sub(1);
    (*left)?;
    match tag {
        ItemTag::Nothing => Some(Nothing),
        ItemTag::Whole => Some(Whole(i64::from_be_bytes(
            read_unsigned(input)?.to_be_bytes(),
        ))),
        ItemTag::Text => Some(Text(
            std::str::from_utf8(read_counted_bytes(input)?)
                .ok()?
                .to_owned(),
        )),
        ItemTag::Bytes => Some(Bytes(read_counted_bytes(input)?.to_vec())),
        ItemTag::List | ItemTag::Group => {
            let amount = read_count(input)?;
            // Every child needs a tag byte. Reject an impossible count before visiting any child.
            if amount > input.len() {
                return None;
            }
            let child_depth = depth.checked_sub(1)?;
            let mut values = Vec::new();
            for _ in 0..amount {
                values.push(read_item(input, child_depth, left)?);
            }
            Some(if tag == ItemTag::List {
                List(values)
            } else {
                Group(values)
            })
        }
    }
}
/// Require exactly one complete item. Any bytes left after it invalidate the body.
/// Used by: `inspect::decide`, `Source::accept_header`.
pub(crate) fn decode(mut bytes: &[u8]) -> Result<Option<FieldValue>, RecordError> {
    const MAX_ITEMS: usize = 1_000_000;
    let mut left = Some(MAX_ITEMS);
    let value = read_item(&mut bytes, MAX_NESTING, &mut left);
    if left.is_none() {
        return Err(RecordError::reader_limit(
            crate::refusal::LimitMet::DecodedItems,
        ));
    }
    Ok(value.filter(|_| bytes.is_empty()))
}
/// Read only the requested scalar fields of a group. This lets version checks recognize a newer
/// format without interpreting its remaining fields.
/// Used by: `versions::newer_form`, `Source::accept_header`.
pub(crate) fn prefix<const N: usize>(mut bytes: &[u8]) -> Option<[FieldValue; N]> {
    if read_tag(&mut bytes)? != ItemTag::Group.saved_number() {
        return None;
    }
    let count = read_unsigned(&mut bytes)?;
    if count < to_count(N) || i64::try_from(count).is_err() {
        return None;
    }
    let mut fields = Vec::new();
    let mut left = Some(N);
    for _ in 0..N {
        fields.push(read_item(&mut bytes, 0, &mut left)?);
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
    pub(crate) kind: Option<PartKind>,
    pub(crate) seal: Fingerprint,
}
/// Check the head and locate its entire part within the captured extent. Return no candidate
/// for bad framing, propagate read errors and leave body verification to the caller.
/// Used by: `parts::read_candidate`.
pub(crate) fn part_at(
    file: &mut (impl Read + Seek),
    offset: u64,
    extent: u64,
) -> io::Result<Option<Part>> {
    if extent.saturating_sub(offset) < to_count(PART_OVERHEAD) {
        return Ok(None);
    }
    file.seek(SeekFrom::Start(offset))?;
    let mut head = [0; HEAD_BYTES];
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
        .filter(|end| *end <= extent)
    else {
        return Ok(None);
    };
    file.seek(SeekFrom::Start(trailer))?;
    let mut seal = [0; FINGERPRINT_BYTES];
    file.read_exact(&mut seal)?;
    Ok(Some(Part {
        offset,
        body,
        length,
        end,
        kind: PartKind::parse(*kind),
        seal,
    }))
}
/// Read exactly one framed body, failing on a short read even if the file has shrunk since
/// inspection began.
/// Used by: `parts::read_candidate`.
pub(crate) fn read_body(file: &mut (impl Read + Seek), part: Part) -> io::Result<Vec<u8>> {
    file.seek(SeekFrom::Start(part.body))?;
    let mut bytes = Vec::new();
    file.take(part.length).read_to_end(&mut bytes)?;
    if to_count(bytes.len()) != part.length {
        return Err(io::ErrorKind::UnexpectedEof.into());
    }
    Ok(bytes)
}

pub(crate) struct VerifiedAsset {
    pub(crate) part: Part,
    pub(crate) chunks: Vec<Fingerprint>,
}

/// Try captured copies newest first. Skip a mismatched digest, propagate an I/O error and
/// return the first match with the hashes needed to verify delivery.
/// Used by: `Inspection::asset_on`.
pub(crate) fn verified_copy(
    file: &mut (impl Read + Seek),
    copies: &[Part],
    hash: Fingerprint,
) -> io::Result<Option<VerifiedAsset>> {
    for &part in copies.iter().rev() {
        file.seek(SeekFrom::Start(part.body))?;
        let (found, chunks) = crate::digest::asset_fingerprints(file, part.length)?;
        if found == hash {
            return Ok(Some(VerifiedAsset { part, chunks }));
        }
    }
    Ok(None)
}

/// Visit every complete marker in order until a candidate passes. The visitor can seek
/// while validating a frame. Rejected candidates leave the rest of this buffer available.
/// Seven bytes of overlap cover markers that straddle a read boundary.
/// Used by: `inspect::parts::next_part`, `cases::review_cases`.
pub(crate) fn search_markers<R: Read + Seek, T>(
    file: &mut R,
    mut offset: u64,
    end: u64,
    mut visit: impl FnMut(&mut R, u64) -> Result<Option<T>, RecordError>,
) -> Result<Option<T>, RecordError> {
    let mut buffer = [0; 8192];
    while end.saturating_sub(offset) >= to_count(MARKER.len()) {
        let count = usize::try_from(end.saturating_sub(offset).min(to_count(buffer.len())))
            .map_err(io::Error::other)
            .map_err(RecordError::read)?;
        let bytes = buffer
            .get_mut(..count)
            .ok_or_else(|| RecordError::read(io::ErrorKind::InvalidData.into()))?;
        file.seek(SeekFrom::Start(offset))
            .map_err(RecordError::read)?;
        file.read_exact(bytes).map_err(RecordError::read)?;
        let mut markers = bytes
            .windows(MARKER.len())
            .enumerate()
            .filter(|(_, window)| *window == MARKER);
        // Stop on the first accepted frame or the first I/O error.
        let found = markers
            .find_map(|(index, _)| visit(file, offset.saturating_add(to_count(index))).transpose());
        if let Some(result) = found {
            return result.map(Some);
        }
        let kept = MARKER.len().saturating_sub(1);
        offset = offset.saturating_add(to_count(count.saturating_sub(kept)));
    }
    Ok(None)
}
