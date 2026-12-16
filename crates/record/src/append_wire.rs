//! Construct and size exactly the form-one title record and the reachable timed snapshots.
//! Used by: `append::judge` to encode a change and check the size of each reachable state.
use crate::FieldValue::{Bytes, Group, List, Nothing, Text, Whole};
use crate::export::project_values;
use crate::grammar::RecordKind;
use crate::wire::whole;
use crate::{CheckedState, FieldValue, SourceName};
use verity_document::{Identity, Own, Write};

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
    body(state, (actor, time), (given, names), vec![saved])
}

/// Use the same checked number in the encoded record and the returned seal.
/// Used by: body and `append_io::commit`.
pub(crate) fn next_number(state: &CheckedState) -> Option<u64> {
    let number = state.report.state_at?.number.checked_add(1)?;
    i64::try_from(number)
        .ok()
        .filter(|n| *n <= crate::types::MAX_NUMBER)?;
    Some(number)
}

/// Frame the change against the last applied seal.
/// Used by: title and grouped admission.
pub(crate) fn body(
    state: &CheckedState,
    (actor, time): (u64, Option<i64>),
    (given, names): (Vec<FieldValue>, Vec<SourceName>),
    saved: Vec<FieldValue>,
) -> Option<FieldValue> {
    Some(Group(vec![
        Whole(1),
        Bytes(state.project.to_vec()),
        whole(next_number(state)?),
        Bytes(state.report.state_at?.seal.to_vec()),
        Whole(i64::from(RecordKind::Change.saved_number())),
        whole(actor),
        time.map_or(Nothing, Whole),
        List(given),
        List(names.into_iter().map(encode_source).collect()),
        Group(vec![List(saved)]),
    ]))
}

/// The length of the very same field tree fed to `wire::encode`. Checked to avoid overflow on a large tree.
/// Used by: `append::judge`, `timed_size`.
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

/// A due snapshot uses the same roll and fixed-width whole fields as the verified first
/// snapshot. For Rec 8, count a time even when the first save omitted it.
/// Used by: `append::judge`.
pub(crate) fn timed_size(original: u64, time: Option<i64>) -> Option<u64> {
    let stored = time.map_or(Nothing, Whole);
    original
        .checked_sub(encoded_size(&stored)?)?
        .checked_add(encoded_size(&Whole(0))?)
}

/// Only a title may change in this pilot. Both text lengths have fixed-width prefixes.
/// Used by: `append::judge`.
pub(crate) fn title_size(previous: Option<u64>, writes: &[Write]) -> Option<u64> {
    let [
        Write::Own {
            id: Identity::PROJECT,
            earlier: Own::Project(before),
            new: Own::Project(after),
        },
    ] = writes
    else {
        return None;
    };
    previous?
        .checked_sub(crate::wire::to_count(before.title.len()))?
        .checked_add(crate::wire::to_count(after.title.len()))
}
