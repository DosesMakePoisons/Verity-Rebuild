//! Project structurally sound Change writes against the active Document (Rec 4).
//! Used by: `History::apply` after the record has joined.
use super::{GroupFacts, History};
use crate::FieldValue;
use crate::FieldValue::{List, Whole};
use crate::journal::{Issue, RULES, WORKING, replay_issue};
use crate::project::{self, Projection, ThingKind};
use crate::snapshot::Record;
use std::collections::BTreeMap;
use verity_document::{Identity, Refusal, ReplayError, Write};

#[derive(Debug)]
struct Decoder<'a> {
    known: &'a History,
    local: BTreeMap<Identity, ThingKind>,
}
#[derive(Debug)]
struct Occurrence<'a> {
    index: usize,
    mode: &'a mut Projection,
}

impl Occurrence<'_> {
    /// Locate a malformed write by its position within the saved change.
    /// Used by: `Occurrence::own`, `Occurrence::list`, `Decoder::write`.
    fn malformed(&self) -> Issue {
        project::malformed_field(self.index)
    }
    /// Decode both sides against the owner's kind. An unknown owner or invalid field prevents
    /// construction of a typed write.
    /// Used by: `Decoder::write`.
    fn own(
        self,
        id: Identity,
        kind: Option<ThingKind>,
        [earlier, new]: [&FieldValue; 2],
    ) -> Result<Write, Issue> {
        let kind = kind.ok_or_else(|| self.malformed())?;
        Ok(Write::Own {
            id,
            earlier: project::saved_own(self.index, kind, earlier, self.mode)?,
            new: project::saved_own(self.index, kind, new, self.mode)?,
        })
    }
    /// Require a known owner, representable slot and position, and two runs of the right member
    /// type. Leave the fit at that position to Document.
    /// Used by: `Decoder::write`.
    fn list(
        self,
        id: Identity,
        kind: Option<ThingKind>,
        tail: &[FieldValue],
    ) -> Result<Write, Issue> {
        let [
            FieldValue::Whole(slot),
            FieldValue::Whole(place),
            earlier,
            new,
        ] = tail
        else {
            return Err(self.malformed());
        };
        let list = u8::try_from(*slot).map_err(|_| self.malformed())?;
        let place = usize::try_from(*place).map_err(|_| self.malformed())?;
        let address = (kind.ok_or_else(|| self.malformed())?, list);
        let earlier = project::saved_run(self.index, address, earlier, self.mode)?;
        let new = project::saved_run(self.index, address, new, self.mode)?;
        Ok(Write::List {
            id,
            list,
            place,
            earlier,
            new,
        })
    }
}

impl Decoder<'_> {
    /// Prefer declarations in this change to the kinds retained from earlier accepted changes.
    /// Used by: `Decoder::write`.
    fn kind(&self, owner: Identity) -> Option<ThingKind> {
        self.local
            .get(&owner)
            .or_else(|| self.known.kinds.get(&owner))
            .copied()
    }
    /// Translate one saved write and retain any row declaration for subsequent writes in this
    /// record. Return the occurrence's problem if its shape cannot be assigned to the owner.
    /// Used by: `decode`.
    fn write(&mut self, at: Occurrence<'_>, item: &FieldValue) -> Result<Write, Issue> {
        match item.group().ok_or_else(|| at.malformed())? {
            [FieldValue::Whole(1), saved_row] => {
                let row = project::row(at.index, saved_row, at.mode)?;
                self.local.insert(row.id, ThingKind::of(&row.own));
                Ok(Write::Made(row))
            }
            [FieldValue::Whole(2), saved_row] => {
                let row = project::row(at.index, saved_row, at.mode)?;
                let kind = self.kind(row.id).unwrap_or_else(|| ThingKind::of(&row.own));
                self.local.insert(row.id, kind);
                Ok(Write::Removed(row))
            }
            [FieldValue::Whole(3), owner, earlier, new] => {
                let id = project::id(owner).ok_or_else(|| at.malformed())?;
                at.own(id, self.kind(id), [earlier, new])
            }
            [FieldValue::Whole(4), owner, tail @ ..] => {
                let id = project::id(owner).ok_or_else(|| at.malformed())?;
                at.list(id, self.kind(id), tail)
            }
            _ => Err(at.malformed()),
        }
    }
}
/// The physical grammar already proved an allocated shape. A different owner kind fails Rec 4.
/// Used by: `decode`.
fn mismatch(item: &FieldValue) -> Issue {
    let Some([FieldValue::Whole(3 | 4), owner, ..]) = item.group() else {
        return WORKING;
    };
    let Some(id) = project::id(owner) else {
        return WORKING;
    };
    replay_issue(ReplayError::Refused(Refusal::DoesNotFit(id)))
}

/// Rec 5 joins adjacent own writes on one row and touching edits on one list. Test the saved
/// sides even when the owner never existed.
/// Used by: `is_normal_form`.
fn is_joinable_pair(left: &FieldValue, right: &FieldValue) -> bool {
    match (left.group(), right.group()) {
        (Some([Whole(3), id, ..]), Some([Whole(3), other, ..])) => id == other,
        (
            Some([Whole(4), id, list, Whole(left_place), _, List(new)]),
            Some([Whole(4), other, slot, Whole(right_place), List(old), _]),
        ) => {
            id == other
                && list == slot
                && *right_place
                    <= left_place.saturating_add(i64::try_from(new.len()).unwrap_or(i64::MAX))
                && *left_place
                    <= right_place.saturating_add(i64::try_from(old.len()).unwrap_or(i64::MAX))
        }
        _ => false,
    }
}

/// Opn 11. Neither a redundant write nor a joinable pair is in normal form.
/// Used by: `decode`.
fn is_normal_form(items: &[FieldValue]) -> bool {
    !items.is_empty()
        && items.iter().all(|item| match item.group() {
            Some([Whole(3 | 4), .., before, after]) => before != after,
            _ => true,
        })
        && !items
            .windows(2)
            .any(|pair| matches!(pair, [left, right] if is_joinable_pair(left, right)))
}

/// Collect writes and provisional identities for one record. Check rules across the entire
/// group before reporting a mismatched owner or an unsupported field. Only the caller can
/// accept the resulting history.
/// Used by: `History::apply`.
pub(super) fn decode(
    known: &History,
    record: &Record<'_>,
    document: &verity_document::Document,
) -> Result<(Vec<Write>, GroupFacts), Issue> {
    let [FieldValue::List(items)] = record.content else {
        return Err(WORKING);
    };
    if !is_normal_form(items) {
        return Err(RULES);
    }
    let mut facts = GroupFacts::default();
    let mut bad_owner = None;
    let mut decoder = Decoder {
        known,
        local: BTreeMap::new(),
    };
    let mut writes = Vec::new();
    let mut projection = Projection::Saved(None);
    for (index, item) in items.iter().enumerate() {
        let at = Occurrence {
            index,
            mode: &mut projection,
        };
        // Ruling 4: even a later creation or removal can invalidate the record.
        let Ok(write) = decoder.write(at, item) else {
            bad_owner.get_or_insert(item);
            continue;
        };
        facts.add(&write, known)?;
        writes.push(write);
    }
    if !record
        .worked
        .iter()
        .all(|name| facts.has_valid_name(name, document))
    {
        return Err(RULES);
    }
    if !super::keeps_originals(document, &writes, &facts.removed) {
        return Err(RULES);
    }
    if let Some(item) = bad_owner {
        return Err(mismatch(item));
    }
    if let Projection::Saved(Some(field)) = projection {
        return Err(field.error());
    }
    Ok((writes, facts))
}
