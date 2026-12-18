//! Reuse immutable, replayed attachment bytes as exact verification evidence.
//! Used by magazine sessions, never written to the journal.
use super::{BTreeMap, CHUNK, Parts, V, invalid, io};

#[derive(Default)]
pub(super) struct Extents(BTreeMap<String, Alignment>);
pub(super) type Updates = Vec<(String, Option<Alignment>)>;

#[derive(Clone, Copy, Debug)]
pub(super) struct Alignment {
    start: usize,
    skip: usize,
}

pub(super) struct Run<'a> {
    pub start: usize,
    pub blocks: &'a [[u8; CHUNK]],
}

// Entries end the payload, and a byte string ends its pair. Confirm every
// candidate extent against the sealed encoding before allowing direct comparison.
pub(super) fn locate(block: &[u8], start: u64, entries: &[V]) -> io::Result<Updates> {
    let mut end = block.len();
    let mut updates = Vec::new();
    for pair in entries.iter().rev() {
        let [V::Text(key), value] = pair.group().ok_or_else(invalid)? else {
            return Err(invalid());
        };
        let offset = if let V::Bytes(bytes) = value {
            aligned_source(block, start, end, bytes)?
        } else {
            None
        };
        updates.push((key.clone(), offset));
        let size = crate::append_wire::encoded_size(pair).ok_or_else(invalid)?;
        end = end
            .checked_sub(usize::try_from(size).map_err(|_| invalid())?)
            .ok_or_else(invalid)?;
    }
    updates.reverse();
    Ok(updates)
}

fn aligned_source(
    block: &[u8],
    start: u64,
    end: usize,
    bytes: &[u8],
) -> io::Result<Option<Alignment>> {
    let begin = end.checked_sub(bytes.len()).ok_or_else(invalid)?;
    let offset = start
        .checked_add(super::wire::to_count(begin))
        .ok_or_else(invalid)?;
    let Ok(position) = usize::try_from(offset) else {
        return Ok(None);
    };
    let start = position.div_ceil(CHUNK);
    let skip = start.saturating_mul(CHUNK).saturating_sub(position);
    if bytes
        .get(skip..)
        .is_none_or(|rest| rest.as_chunks::<CHUNK>().0.is_empty())
    {
        return Ok(None);
    }
    if block.get(begin..end) != Some(bytes) {
        return Err(invalid());
    }
    Ok(Some(Alignment { start, skip }))
}

impl Extents {
    pub(super) fn extend(&mut self, updates: Updates) {
        for (key, offset) in updates {
            match offset {
                Some(start) => self.0.insert(key, start),
                None => self.0.remove(&key),
            };
        }
    }

    pub(super) fn runs<'a>(&self, parts: &'a Parts) -> Vec<Run<'a>> {
        let mut runs: Vec<_> = self
            .0
            .iter()
            .filter_map(|(key, &Alignment { start, skip })| {
                let blocks = parts.get(key)?.get(skip..)?.as_chunks::<CHUNK>().0;
                Some(Run { start, blocks })
            })
            .collect();
        runs.sort_unstable_by_key(|r| r.start);
        runs
    }
}
