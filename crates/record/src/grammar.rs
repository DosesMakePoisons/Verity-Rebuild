//! Form-one payload grammar checked before records enter the physical chain.
//! Used by: first-file inspection, including records beyond the replay boundary.
use crate::project::{has_own_pair, has_row_shape, is_reading_item};
use crate::types::{MAX_NUMBER, valid_name};
use crate::{ActorKind, FieldValue};
use FieldValue::{Bytes, List, Nothing, Text, Whole};
use std::collections::BTreeSet;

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
pub(crate) fn metadata(kind: i64, given: &[FieldValue], worked: &[FieldValue]) -> bool {
    if kind != 3 {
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
    kind: i64,
    number: u64,
    fields: &[FieldValue],
    check_writes: impl FnOnce(&[FieldValue]) -> bool,
) -> bool {
    match (kind, fields) {
        (1, [id, kind, earlier, new]) => roll(id, kind, earlier, new),
        // Opn 7 checks the reason in context, roll membership and which rows the ceiling covers.
        (
            2,
            [
                Whole(1 | 2 | 4 | 5),
                List(actors),
                Whole(counter),
                List(rows),
            ],
        ) => {
            (0..=MAX_NUMBER).contains(counter)
                && actors.iter().all(roll_entry_shape)
                && rows.iter().all(has_row_shape)
        }
        (3, [List(writes)]) => check_writes(writes),
        (4 | 5, [Whole(target), List(writes)]) => {
            u64::try_from(*target).is_ok_and(|t| t > 0 && t < number) && check_writes(writes)
        }
        _ => false,
    }
}
