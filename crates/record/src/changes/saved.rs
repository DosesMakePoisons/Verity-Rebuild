//! Decode the four saved write shapes using the kind evidence available at each write.
//! Used by: the captured-file scanner before deciding whether a record joins.
use super::History;
use crate::grammar::RecordKind;
use crate::project::{self, Projection, ThingKind};
use crate::snapshot::Record;
use crate::{FieldValue, RecordError};
use std::collections::BTreeMap;
use verity_document::{Identity, Write};

#[derive(Debug)]
pub(crate) enum SavedGroup {
    Writes(Vec<Write>),
    Populated(RecordError),
    UnknownKind,
}

/// Explicit declarations used only to check the grammar after replay has stopped.
#[derive(Debug, Default)]
pub(crate) struct Declarations {
    validated: BTreeMap<Identity, ThingKind>,
    observed: BTreeMap<Identity, Option<ThingKind>>,
}

impl Declarations {
    fn kind(&self, id: Identity) -> Option<ThingKind> {
        self.validated
            .get(&id)
            .copied()
            .or_else(|| self.observed.get(&id).copied().flatten())
    }
    fn insert(&mut self, id: Identity, kind: Option<ThingKind>) {
        let prior = self.observed.entry(id).or_insert(kind);
        if *prior != kind {
            *prior = None;
        }
    }
    pub(super) fn confirm(&mut self, values: BTreeMap<Identity, ThingKind>) {
        self.validated.extend(values);
    }
    pub(crate) fn observe(&mut self, declarations: Self, record: &Record<'_>) {
        for (id, kind) in declarations.observed {
            self.insert(id, kind);
        }
        let (RecordKind::Snapshot, [_, _, _, FieldValue::List(rows)]) =
            (record.kind, record.content)
        else {
            return;
        };
        for (id, kind) in rows.iter().filter_map(declared_row) {
            self.insert(id, Some(kind));
        }
    }
}
fn declared_row(row: &FieldValue) -> Option<(Identity, ThingKind)> {
    let [id, FieldValue::Whole(kind), ..] = row.group()? else {
        return None;
    };
    Some((project::id(id)?, ThingKind::parse(*kind)?))
}

#[derive(Debug)]
struct Decoder<'a> {
    known: &'a History,
    local: BTreeMap<Identity, ThingKind>,
    declarations: &'a mut Declarations,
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
    ) -> Result<Option<Write>, RecordError> {
        let Some(kind) = kind else {
            return project::has_own_pair(earlier, new)
                .then_some(None)
                .ok_or_else(|| self.malformed());
        };
        Ok(Some(Write::Own {
            id,
            earlier: project::saved_own(self.index, kind, earlier, self.mode)?,
            new: project::saved_own(self.index, kind, new, self.mode)?,
        }))
    }
    fn list(
        self,
        id: Identity,
        kind: Option<ThingKind>,
        tail: &[FieldValue],
    ) -> Result<Option<Write>, RecordError> {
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
        // Docket lists admit all allocated shapes when the actual owner kind is unproved.
        let address = (kind.unwrap_or(ThingKind::Docket), list);
        let mode = if kind.is_some() {
            self.mode
        } else {
            &mut Projection::Physical
        };
        let earlier = project::saved_run(self.index, address, earlier, mode)?;
        let new = project::saved_run(self.index, address, new, mode)?;
        Ok(kind.map(|_| Write::List {
            id,
            list,
            place,
            earlier,
            new,
        }))
    }
}

impl Decoder<'_> {
    fn kind(&self, owner: Identity) -> Option<ThingKind> {
        self.local
            .get(&owner)
            .or_else(|| self.known.kinds.get(&owner))
            .copied()
            .or_else(|| self.known.scan_kinds.kind(owner))
    }
    fn write(
        &mut self,
        at: Occurrence<'_>,
        item: &FieldValue,
    ) -> Result<Option<Write>, RecordError> {
        match item.group().ok_or_else(|| at.malformed())? {
            [FieldValue::Whole(1), raw] => {
                let row = project::row(at.index, raw, at.mode)?;
                self.declarations
                    .insert(row.id, Some(ThingKind::of(&row.own)));
                self.local.insert(row.id, ThingKind::of(&row.own));
                Ok(Some(Write::Made(row)))
            }
            [FieldValue::Whole(2), raw] => {
                let row = project::row(at.index, raw, at.mode)?;
                self.declarations
                    .insert(row.id, Some(ThingKind::of(&row.own)));
                let kind = self.kind(row.id).unwrap_or_else(|| ThingKind::of(&row.own));
                self.local.insert(row.id, kind);
                Ok(Some(Write::Removed(row)))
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
impl History {
    pub(crate) fn decode(
        &self,
        items: &[FieldValue],
        declarations: &mut Declarations,
    ) -> Option<SavedGroup> {
        let mut decoder = Decoder {
            known: self,
            local: BTreeMap::new(),
            declarations,
        };
        let mut writes = Vec::new();
        let mut projection = Projection::Saved(None);
        let mut unknown = false;
        for (index, item) in items.iter().enumerate() {
            let at = Occurrence {
                index,
                mode: &mut projection,
            };
            match decoder.write(at, item).ok()? {
                Some(write) => writes.push(write),
                None => unknown = true,
            }
        }
        Some(if unknown {
            SavedGroup::UnknownKind
        } else if let Projection::Saved(Some(field)) = projection {
            SavedGroup::Populated(field.error())
        } else {
            SavedGroup::Writes(writes)
        })
    }
}
