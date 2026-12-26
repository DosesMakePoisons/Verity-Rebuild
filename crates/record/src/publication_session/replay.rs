//! Validate sealed frames and replay a whole journal into its document and attachments.
//! Used by: the publication journal, where `read` and the writer's claim replay the chain.
//! Recovery walks frames to find the last sealed boundary of a torn stream.
use super::{
    BTreeMap, Document, DocumentFields, Extents, MAGIC, Parts, V, apply, extents, fingerprint,
    invalid, io, wire,
};

pub(super) fn frame(bytes: &[u8], prior: [u8; 32]) -> io::Result<(&[u8], [u8; 32], &[u8])> {
    let (head, _) = bytes.split_at_checked(40).ok_or_else(invalid)?;
    if !head.starts_with(&prior) {
        return Err(invalid());
    }
    let n = usize::try_from(u64::from_be_bytes(
        head.get(32..)
            .ok_or_else(invalid)?
            .try_into()
            .map_err(|_| invalid())?,
    ))
    .map_err(|_| invalid())?;
    let (block, tail) = bytes
        .split_at_checked(n.checked_add(40).ok_or_else(invalid)?)
        .ok_or_else(invalid)?;
    let (seal, next) = tail.split_at_checked(32).ok_or_else(invalid)?;
    let current = fingerprint(block);
    if seal != current {
        return Err(invalid());
    }
    Ok((block, current, next))
}

pub(super) fn replay(
    bytes: &[u8],
    mut extents: Option<&mut Extents>,
) -> io::Result<(Document, Parts)> {
    let mut rest = bytes.strip_prefix(MAGIC).ok_or_else(invalid)?;
    let mut prior = [0; 32];
    let mut rows = BTreeMap::new();
    let mut parts = Parts::new();
    let mut counter = 0;
    while !rest.is_empty() {
        let (block, current, next) = frame(rest, prior)?;
        prior = current;
        let decoded = wire::decode(block.get(40..).ok_or_else(invalid)?)
            .ok()
            .flatten()
            .ok_or_else(invalid)?;
        let [V::Whole(c), V::List(edits), V::List(entries)] =
            decoded.group().ok_or_else(invalid)?
        else {
            return Err(invalid());
        };
        if *c < counter {
            return Err(invalid());
        }
        counter = *c;
        apply(&mut rows, &mut parts, edits, entries)?;
        if let Some(index) = extents.as_deref_mut() {
            let start = bytes.len().saturating_sub(rest.len());
            index.extend(extents::locate(block, wire::to_count(start), entries)?);
        }
        rest = next;
    }
    let doc = crate::open_document(DocumentFields {
        counter: counter.try_into().map_err(|_| invalid())?,
        rows: rows.into_values().collect(),
    })
    .map_err(|_| invalid())?;
    Ok((doc, parts))
}
