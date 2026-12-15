//! Encode the four Rec 4 write shapes using the existing snapshot vocabulary.
//! Used by: grouped admission.
use crate::FieldValue::{Group, List, Whole};
use crate::journal::{Issue, WORKING};
use crate::wire::whole;
use crate::{CheckedState, FieldValue, SourceName, append_wire, changes::History, export};
use verity_document::{Direction, Document, Identity, Write};

/// The current Document lists contain identities in author order.
/// Used by: encode.
fn run(ids: &[Identity]) -> FieldValue {
    List(ids.iter().map(|id| whole(id.value())).collect())
}

/// Serialize only the changed fields for replacements and both sides of each splice.
/// Used by: body.
fn encode(write: &Write) -> Result<FieldValue, Issue> {
    let fields = match write {
        Write::Made(row) => vec![Whole(1), export::row_fields(row.clone())],
        Write::Removed(row) => vec![Whole(2), export::row_fields(row.clone())],
        Write::Own { id, earlier, new } => vec![
            Whole(3),
            whole(id.value()),
            export::row_values(earlier.clone(), Vec::new()).0,
            export::row_values(new.clone(), Vec::new()).0,
        ],
        Write::List {
            id,
            list,
            place,
            earlier,
            new,
        } => vec![
            Whole(4),
            whole(id.value()),
            Whole(i64::from(*list)),
            Whole(i64::try_from(*place).map_err(|_| WORKING)?),
            run(earlier),
            run(new),
        ],
    };
    Ok(Group(fields))
}

/// Size the empty envelope and each entry using the actual encoder. The
/// fixed-width list length is already in the envelope. Above the checkpoint
/// limit keep counting one entry at a time for the larger record limit.
/// Used by: grouped admission.
pub(super) fn prepare(
    state: &CheckedState,
    author: (u64, Option<i64>),
    names: Vec<SourceName>,
    steps: Vec<super::normal::Step>,
) -> Result<Option<(FieldValue, Vec<Write>)>, Issue> {
    use super::super::{MIN_SNAPSHOT_INTERVAL_BYTES, change_size};
    let frame = append_wire::body(state, author, (Vec::new(), names.clone()), Vec::new());
    let mut bytes = append_wire::encoded_size(&frame);
    let overhead = crate::wire::to_count(crate::wire::PART_OVERHEAD);
    let mut kept = Some((Vec::new(), Vec::new()));
    for step in steps {
        let write = step.expand();
        let item = encode(&write)?;
        bytes = bytes.and_then(|n| n.checked_add(append_wire::encoded_size(&item)?));
        if change_size(bytes)?.checked_add(overhead).ok_or(WORKING)? >= MIN_SNAPSHOT_INTERVAL_BYTES
        {
            kept = None;
        } else if let Some((writes, saved)) = &mut kept {
            writes.push(write);
            saved.push(item);
        }
    }
    Ok(kept.map(|(writes, saved)| {
        (
            append_wire::body(state, author, (Vec::new(), names), saved),
            writes,
        )
    }))
}

/// Use the reader's checks before publication. At this entry point the original
/// is the ordinary first save. Undo must restore its rows but retain spent IDs.
/// Used by: grouped admission.
pub(super) fn verify(
    before: &Document,
    after: &Document,
    writes: &[Write],
    body: &FieldValue,
) -> Result<(), Issue> {
    let record =
        crate::snapshot::parse_record(body, crate::grammar::has_write_shapes).ok_or(WORKING)?;
    let start = before.snapshot();
    let mut history = History::start(
        before,
        start.counter,
        start.rows.iter().map(|row| Some(row.id)),
    )
    .ok_or(WORKING)?;
    let Some((next, decoded)) = history.apply(&record, before).map_err(|_| WORKING)? else {
        return Err(WORKING);
    };
    if decoded != writes || &next != after {
        return Err(WORKING);
    }
    let prior = next
        .replay(&decoded, Direction::Backward)
        .map_err(|_| WORKING)?;
    // Derive the spent ceiling from the actual allocations, even if a made
    // row disappears again. This avoids copying the entire edited snapshot.
    let mut expected = start;
    for write in writes {
        if let Write::Made(row) = write {
            expected.counter = expected.counter.max(row.id.value());
        }
    }
    if prior.snapshot() != expected {
        return Err(WORKING);
    }
    if prior
        .replay(&decoded, Direction::Forward)
        .map_err(|_| WORKING)?
        != next
    {
        return Err(WORKING);
    }
    Ok(())
}
