//! Form-one payload grammar checked before records enter the physical chain.
//! Used by: first-file inspection, including records beyond the replay boundary.
use crate::project::{has_own_pair, has_row_shape, is_reading_item};
use crate::types::{MAX_NUMBER, valid_name};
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
    pub(crate) fn saved_number(self) -> i64 {
        match self {
            Self::First => 1,
            Self::Due => 2,
            Self::Repair => 4,
            Self::CleanCopy => 5,
        }
    }

    /// Grammar and replay recognise only the reasons allowed in form one.
    pub(crate) fn parse(field: &FieldValue) -> Option<Self> {
        use SnapshotReason::{CleanCopy, Due, First, Repair};
        let number = field.whole()?;
        [First, Due, Repair, CleanCopy]
            .into_iter()
            .find(|reason| reason.saved_number() == number)
    }
}

fn identity(value: &FieldValue) -> bool {
    value.whole().is_some_and(|n| (0..=MAX_NUMBER).contains(&n))
}
fn given_item(value: &FieldValue) -> bool {
    matches!(value.group(),Some([Text(label),Bytes(_)]) if valid_name(label))
}
pub(crate) fn dependency(value: &FieldValue) -> Option<(i64, Option<i64>)> {
    let [id, list] = value.group()? else {
        return None;
    };
    if !identity(id) {
        return None;
    }
    let id = id.whole()?;
    let list = list.optional_whole()?;
    if list.is_some_and(|n| n < 1 && (n != 0 || id != 0)) {
        return None;
    }
    Some((id, list))
}
pub(crate) fn metadata(kind: RecordKind, given: &[FieldValue], worked: &[FieldValue]) -> bool {
    if kind != RecordKind::Change {
        return given.is_empty() && worked.is_empty();
    }
    let mut seen = BTreeSet::new();
    given.iter().all(given_item)
        && worked
            .iter()
            .all(|item| dependency(item).is_some_and(|name| seen.insert(name)))
}
fn write(value: &FieldValue) -> bool {
    match value.group() {
        Some([Whole(1 | 2), row]) => has_row_shape(row),
        Some([Whole(3), id, earlier, new]) => identity(id) && has_own_pair(earlier, new),
        Some(
            [
                Whole(4),
                id,
                Whole(list),
                Whole(place),
                List(earlier),
                List(new),
            ],
        ) if identity(id) && *place >= 0 => {
            let mut items = earlier.iter().chain(new);
            match list {
                1 => items.all(identity),
                2 => items.all(is_reading_item),
                _ => false,
            }
        }
        _ => false,
    }
}
fn actor_fields(id: &FieldValue, kind: &FieldValue, name: &FieldValue) -> bool {
    identity(id)
        && kind.whole().and_then(ActorKind::parse).is_some()
        && name.text().is_some_and(valid_name)
}
fn roll(id: &FieldValue, kind: &FieldValue, earlier: &FieldValue, new: &FieldValue) -> bool {
    let earlier_ok = *earlier == Nothing || earlier.text().is_some_and(valid_name);
    id.whole() != Some(0) && earlier_ok && actor_fields(id, kind, new)
}
fn roll_entry_shape(value: &FieldValue) -> bool {
    matches!(value.group(),Some([id,kind,name]) if actor_fields(id,kind,name))
}
pub(crate) fn writes(items: &[FieldValue]) -> bool {
    items.iter().all(write)
}
pub(crate) fn content(
    kind: RecordKind,
    number: u64,
    fields: &[FieldValue],
    check_writes: impl FnOnce(&[FieldValue]) -> bool,
) -> bool {
    match (kind, fields) {
        (RecordKind::Roll, [id, kind, earlier, new]) => roll(id, kind, earlier, new),
        // Opn 7 checks the reason in context, roll membership and which rows the ceiling covers.
        (RecordKind::Snapshot, [reason, List(actors), Whole(counter), List(rows)]) => {
            SnapshotReason::parse(reason).is_some()
                && (0..=MAX_NUMBER).contains(counter)
                && actors.iter().all(roll_entry_shape)
                && rows.iter().all(has_row_shape)
        }
        (RecordKind::Change, [List(writes)]) => check_writes(writes),
        (RecordKind::Undo | RecordKind::Redo, [Whole(target), List(writes)]) => {
            u64::try_from(*target).is_ok_and(|t| t > 0 && t < number) && check_writes(writes)
        }
        _ => false,
    }
}
