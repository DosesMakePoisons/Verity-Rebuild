//! Construct and size exactly the form-one title record and the reachable timed snapshots.
//! Used by: `append::judge` to encode a change and check the size of each reachable state.
use crate::FieldValue::{Bytes, Group, List, Nothing, Text, Whole};
use crate::export::project_values;
use crate::grammar::{RecordKind, SnapshotReason};
use crate::wire::whole;
use crate::{Actor, CheckedState, FieldValue, SourceName, document_fields};
use verity_document::{Document, Identity, Own, Write};

/// In a saved source pair, an absent list means the thing itself. List zero on the project
/// stands for the whole document.
/// Used by: `change`.
fn encode_source(name: SourceName) -> FieldValue {
    let (id, list) = match name {
        SourceName::Thing(id) => (id, Nothing),
        SourceName::List(id, number) => (id, Whole(i64::from(number.get()))),
        SourceName::WholeDocument => (Identity::PROJECT, Whole(0)),
    };
    Group(vec![whole(id.value()), list])
}

/// Build record 3 against the starting snapshot's seal. Return no body unless the command
/// produced one changed project row.
/// Used by: `append::judge`.
#[allow(
    clippy::too_many_arguments,
    reason = "These distinct inputs map directly to the verified wire fields."
)]
pub(crate) fn change(
    state: &CheckedState,
    actor: u64,
    time: Option<i64>,
    writes: &[Write],
    given: Vec<(String, Vec<u8>)>,
    names: Vec<SourceName>,
) -> Option<FieldValue> {
    let [
        Write::Own {
            id: id @ Identity::PROJECT,
            earlier: Own::Project(before),
            new: Own::Project(after),
        },
    ] = writes
    else {
        return None;
    };
    if before == after {
        return None;
    }
    let saved = Group(vec![
        Whole(3),
        whole(id.value()),
        Group(project_values(before.clone())),
        Group(project_values(after.clone())),
    ]);
    let given = given
        .into_iter()
        .map(|(label, bytes)| Group(vec![Text(label), Bytes(bytes)]))
        .collect();
    Some(Group(vec![
        Whole(1),
        Bytes(state.project.to_vec()),
        Whole(3),
        Bytes(state.starting_snapshot.seal.to_vec()),
        Whole(i64::from(RecordKind::Change.saved_number())),
        whole(actor),
        time.map_or(Nothing, Whole),
        List(given),
        List(names.into_iter().map(encode_source).collect()),
        Group(vec![List(vec![saved])]),
    ]))
}

/// The length of the very same field tree fed to `wire::encode`. Checked to avoid overflow on a large tree.
/// Used by: `append::judge`, `snapshot_size`.
pub(crate) fn encoded_size(value: &FieldValue) -> Option<u64> {
    let length = match value {
        Nothing => return Some(1),
        Whole(_) => return Some(9),
        Bytes(bytes) => crate::wire::to_count(bytes.len()),
        Text(text) => crate::wire::to_count(text.len()),
        Group(items) | List(items) => items
            .iter()
            .try_fold(0_u64, |total, item| total.checked_add(encoded_size(item)?))?,
    };
    length.checked_add(9)
}

/// Measure a due snapshot with its roll and time without writing it. Return no size on
/// overflow.
/// Used by: `append::judge`.
pub(crate) fn snapshot_size(state: &CheckedState, document: &Document) -> Option<u64> {
    let fields = document_fields(document);
    let roll = state
        .roll
        .iter()
        .map(
            |Actor {
                 identity,
                 kind,
                 name,
             }| {
                Group(vec![
                    whole(*identity),
                    Whole(kind.number()),
                    Text(name.clone()),
                ])
            },
        )
        .collect();
    let body = Group(vec![
        Whole(1),
        Bytes(state.project.to_vec()),
        Whole(4),
        Bytes(state.starting_snapshot.seal.to_vec()),
        Whole(i64::from(RecordKind::Snapshot.saved_number())),
        Whole(0),
        Whole(0),
        List(vec![]),
        List(vec![]),
        Group(vec![
            Whole(SnapshotReason::Due.saved_number()),
            List(roll),
            whole(fields.counter),
            List(fields.rows),
        ]),
    ]);
    encoded_size(&body)
}
