//! Form-one payload grammar checked before records enter the physical chain.
//! Used by: first-file inspection, including records beyond the replay boundary.
use crate::project::{has_own_pair, has_row_shape, is_reading_item};
use crate::types::{MAX_NUMBER, is_valid_name};
use crate::{ActorKind, FieldValue};
use FieldValue::{Bytes, List, Nothing, Text, Whole};
use std::collections::BTreeSet;

/// Sea 5's record kinds. The reader and both writers share the saved numbers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RecordKind {
    Roll,
    Snapshot,
    Change,
    Undo,
    Redo,
}

impl RecordKind {
    /// Writers and reports use the same number regardless of journal position.
    /// Used by: `FirstRecords::append`, `Progress::apply`.
    pub(crate) fn saved_number(self) -> u8 {
        match self {
            Self::Roll => 1,
            Self::Snapshot => 2,
            Self::Change => 3,
            Self::Undo => 4,
            Self::Redo => 5,
        }
    }

    /// Both form readers reject unknown kinds, including values outside one byte.
    /// Used by: `snapshot::parse_record`, `versions::newer_form`.
    pub(crate) fn parse(number: i64) -> Option<Self> {
        use RecordKind::{Change, Redo, Roll, Snapshot, Undo};
        [Roll, Snapshot, Change, Undo, Redo]
            .into_iter()
            .find(|kind| i64::from(kind.saved_number()) == number)
    }
}

/// Snp 2 reserves reason 3 for upgrades in a later form.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SnapshotReason {
    First,
    Due,
    Repair,
    CleanCopy,
}

impl SnapshotReason {
    /// Creation and snapshot sizing write this whole as the first content field.
    /// Used by: `FirstRecords::file`, `append_wire::snapshot_size`.
    pub(crate) fn saved_number(self) -> i64 {
        match self {
            Self::First => 1,
            Self::Due => 2,
            Self::Repair => 4,
            Self::CleanCopy => 5,
        }
    }

    /// Grammar and replay recognise only the reasons allowed in form one.
    /// Used by: `has_content_shape`, `Replay::apply`.
    pub(crate) fn parse(field: &FieldValue) -> Option<Self> {
        use SnapshotReason::{CleanCopy, Due, First, Repair};
        let number = field.whole()?;
        [First, Due, Repair, CleanCopy]
            .into_iter()
            .find(|reason| reason.saved_number() == number)
    }
}

/// Accept the project number zero as well as positive identities within the saved range.
/// Used by: `parse_source_name`, `has_write_shape`, `has_valid_actor_fields`.
fn is_identity_number(value: &FieldValue) -> bool {
    value
        .whole()
        .is_some_and(|number| (0..=MAX_NUMBER).contains(&number))
}
/// Require a legal label paired with bytes. Limits and duplicate labels are checked when replay
/// reaches the change.
/// Used by: `has_metadata_shape`.
fn is_given_item(value: &FieldValue) -> bool {
    matches!(value.group(),Some([Text(label),Bytes(_)]) if is_valid_name(label))
}
/// Read the owner and optional list slot. Only the project can use slot zero, which names the
/// whole document. Existence is checked at replay.
/// Used by: `has_metadata_shape`, `journal::has_normalized_names`.
pub(crate) fn parse_source_name(value: &FieldValue) -> Option<(i64, Option<i64>)> {
    let [id, list] = value.group()? else {
        return None;
    };
    if !is_identity_number(id) {
        return None;
    }
    let id = id.whole()?;
    let list = list.optional_whole()?;
    if list.is_some_and(|list_number| list_number < 1 && (list_number != 0 || id != 0)) {
        return None;
    }
    Some((id, list))
}
/// Only changes can carry inputs or sources. Require well-shaped inputs and distinct source
/// pairs even beyond the replay boundary.
/// Used by: `snapshot::parse_record`.
pub(crate) fn has_metadata_shape(
    kind: RecordKind,
    given: &[FieldValue],
    worked: &[FieldValue],
) -> bool {
    if kind != RecordKind::Change {
        return given.is_empty() && worked.is_empty();
    }
    let mut seen = BTreeSet::new();
    given.iter().all(is_given_item)
        && worked
            .iter()
            .all(|item| parse_source_name(item).is_some_and(|name| seen.insert(name)))
}
/// Recognize a saved write from its fields alone. A later owner mismatch can prevent replay
/// even when this shape is sound.
/// Used by: `has_write_shapes`.
fn has_write_shape(value: &FieldValue) -> bool {
    match value.group() {
        Some([Whole(1 | 2), row]) => has_row_shape(row),
        Some([Whole(3), id, earlier, new]) => is_identity_number(id) && has_own_pair(earlier, new),
        Some(
            [
                Whole(4),
                id,
                Whole(list),
                Whole(place),
                List(earlier),
                List(new),
            ],
        ) if is_identity_number(id) && *place >= 0 => {
            let mut items = earlier.iter().chain(new);
            match list {
                1 => items.all(is_identity_number),
                2 => items.all(is_reading_item),
                _ => false,
            }
        }
        _ => false,
    }
}
/// Check the saved number range, actor kind and name. The surrounding roll decides whether the
/// identity may be zero.
/// Used by: `has_roll_change_shape`, `has_roll_entry_shape`.
fn has_valid_actor_fields(id: &FieldValue, kind: &FieldValue, name: &FieldValue) -> bool {
    is_identity_number(id)
        && kind.whole().and_then(ActorKind::parse).is_some()
        && name.text().is_some_and(is_valid_name)
}
/// A roll change needs a positive identity and a valid new name. An absent earlier name
/// introduces an actor.
/// Used by: `has_content_shape`.
fn has_roll_change_shape(
    id: &FieldValue,
    kind: &FieldValue,
    earlier: &FieldValue,
    new: &FieldValue,
) -> bool {
    let earlier_ok = *earlier == Nothing || earlier.text().is_some_and(is_valid_name);
    id.whole() != Some(0) && earlier_ok && has_valid_actor_fields(id, kind, new)
}
/// Check the shape of a snapshot actor without assuming the roll is ordered or complete.
/// Used by: `has_content_shape`.
fn has_roll_entry_shape(value: &FieldValue) -> bool {
    matches!(value.group(),Some([id,kind,name]) if has_valid_actor_fields(id,kind,name))
}
/// Require every write to have a recognized shape. The normal form check at replay rejects an
/// empty change.
/// Used by: `Source::record`.
pub(crate) fn has_write_shapes(items: &[FieldValue]) -> bool {
    items.iter().all(has_write_shape)
}
/// Match the record kind to its content. Undo and redo must name a positive earlier record even
/// when replay cannot yet apply them.
/// Used by: `snapshot::parse_record`.
pub(crate) fn has_content_shape(
    kind: RecordKind,
    number: u64,
    fields: &[FieldValue],
    check_writes: impl FnOnce(&[FieldValue]) -> bool,
) -> bool {
    match (kind, fields) {
        (RecordKind::Roll, [id, kind, earlier, new]) => {
            has_roll_change_shape(id, kind, earlier, new)
        }
        // Opn 7 checks the reason in context, roll membership and which rows the ceiling covers.
        (RecordKind::Snapshot, [reason, List(actors), Whole(counter), List(rows)]) => {
            SnapshotReason::parse(reason).is_some()
                && (0..=MAX_NUMBER).contains(counter)
                && actors.iter().all(has_roll_entry_shape)
                && rows.iter().all(has_row_shape)
        }
        (RecordKind::Change, [List(writes)]) => check_writes(writes),
        (RecordKind::Undo | RecordKind::Redo, [Whole(target), List(writes)]) => {
            u64::try_from(*target)
                .is_ok_and(|target_number| target_number > 0 && target_number < number)
                && check_writes(writes)
        }
        _ => false,
    }
}
