//! Project structurally sound Change writes against the active Document (Rec 4).
//! Used by: `History::apply` after the record has joined.
use super::History;
use crate::journal::{Issue, WORKING, replay_issue};
use crate::project::{self, Projection, ThingKind};
use crate::snapshot::Record;
use crate::{FieldValue, RecordError};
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
    fn malformed(&self) -> RecordError {
        RecordError::MalformedField { row: self.index }
    }
    fn own(
        self,
        id: Identity,
        kind: Option<ThingKind>,
        [earlier, new]: [&FieldValue; 2],
    ) -> Result<Write, RecordError> {
        let kind = kind.ok_or_else(|| self.malformed())?;
        Ok(Write::Own {
            id,
            earlier: project::saved_own(self.index, kind, earlier, self.mode)?,
            new: project::saved_own(self.index, kind, new, self.mode)?,
        })
    }
    fn list(
        self,
        id: Identity,
        kind: Option<ThingKind>,
        tail: &[FieldValue],
    ) -> Result<Write, RecordError> {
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
    fn kind(&self, owner: Identity) -> Option<ThingKind> {
        self.local
            .get(&owner)
            .or_else(|| self.known.kinds.get(&owner))
            .copied()
    }
    fn write(&mut self, at: Occurrence<'_>, item: &FieldValue) -> Result<Write, RecordError> {
        match item.group().ok_or_else(|| at.malformed())? {
            [FieldValue::Whole(1), raw] => {
                let row = project::row(at.index, raw, at.mode)?;
                self.local.insert(row.id, ThingKind::of(&row.own));
                Ok(Write::Made(row))
            }
            [FieldValue::Whole(2), raw] => {
                let row = project::row(at.index, raw, at.mode)?;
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
fn mismatch(item: &FieldValue) -> Issue {
    let Some([FieldValue::Whole(3 | 4), owner, ..]) = item.group() else {
        return WORKING;
    };
    let Some(id) = project::id(owner) else {
        return WORKING;
    };
    replay_issue(ReplayError::Refused(Refusal::DoesNotFit(id)))
}

impl History {
    /// Decode only the record being applied. A skipped record cannot declare an owner's kind.
    pub(super) fn decode(&self, record: &Record<'_>) -> Result<Vec<Write>, Issue> {
        let [FieldValue::List(items)] = record.content else {
            return Err(WORKING);
        };
        let mut decoder = Decoder {
            known: self,
            local: BTreeMap::new(),
        };
        let mut writes = Vec::new();
        let mut projection = Projection::Saved(None);
        for (index, item) in items.iter().enumerate() {
            let at = Occurrence {
                index,
                mode: &mut projection,
            };
            writes.push(decoder.write(at, item).map_err(|_| mismatch(item))?);
        }
        if let Projection::Saved(Some(field)) = projection {
            return Err(crate::snapshot::issue(field.error()));
        }
        Ok(writes)
    }
}
