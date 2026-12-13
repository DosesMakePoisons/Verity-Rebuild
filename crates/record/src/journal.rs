//! Admission and replay of joined records after the starting snapshot.
//! Used by: the disposable journal proof and its public cases.
use crate::RecordRefusal;
use crate::changes::History;
use crate::grammar::{RecordKind, SnapshotReason, parse_source_name};
use crate::snapshot::Record;
use crate::{Actor, FieldValue, InTheWay, SealedRecord};
use std::collections::BTreeSet;
use verity_document::{Document, Identity, Own, ReplayError, Write};

/// Public evidence for one title change which fit the checked revision.
/// Used by: `Progress::apply`, `Inspection::last_change`.
#[derive(Debug, PartialEq, Eq)]
pub struct AppliedTitle {
    /// Verified number and seal.
    /// Used by: `title_append::check_reopen`.
    pub head: SealedRecord,
    /// Start of the saved part.
    /// Used by: `tests/cases/journal_read.rs`.
    pub offset: u64,
    /// Complete framed extent.
    /// Used by: `tests/cases/journal_read.rs`.
    pub byte_count: u64,
    /// Roll identity that made the change.
    /// Used by: `tests/cases/journal_read.rs`.
    pub actor: u64,
    /// Exact optional time of this change.
    /// Used by: `title_append::check_reopen`.
    pub time: Option<i64>,
    /// The complete earlier and new own values passed to Document.
    /// Used by: `title_append::check_reopen`.
    pub write: Write,
}

/// An authenticated record at the read-only application boundary.
/// Used by: `Progress::apply`, `Inspection::unsupported`.
#[derive(Debug, PartialEq, Eq)]
pub struct UnsupportedRecord {
    /// Verified number and seal.
    /// Used by: `append::find_unsupported_start`.
    pub head: SealedRecord,
    /// Start of the record's part.
    /// Used by: `append::find_unsupported_start`.
    pub offset: u64,
    /// Form-one record kind (one through five).
    /// Used by: `tests/cases/journal_read.rs`.
    pub kind: u8,
}

#[derive(Default)]
pub(crate) struct Progress {
    pub(crate) starting_snapshot: Option<SealedRecord>,
    pub(crate) can_replay: bool,
    pub(crate) changes: History,
    pub(crate) last_change: Option<AppliedTitle>,
    pub(crate) unsupported: Option<UnsupportedRecord>,
}
pub(crate) type Issue = (RecordRefusal, InTheWay);
pub(crate) const WORKING: Issue = (RecordRefusal::WorkingFault, InTheWay::None);
pub(crate) const MAX_GIVEN_ITEMS: usize = 64;
pub(crate) const MAX_GIVEN_BYTES: usize = 16_777_216;
pub(crate) const RULES: Issue = (RecordRefusal::NotByTheRules, InTheWay::None);

#[derive(Clone, Copy)]
pub(crate) struct Joined<'a> {
    pub(crate) record: &'a Record<'a>,
    pub(crate) head: SealedRecord,
    pub(crate) extent: (u64, u64),
}

pub(crate) fn has_valid_given_items(given: &[FieldValue]) -> bool {
    let mut labels = BTreeSet::new();
    given.len() <= MAX_GIVEN_ITEMS
        && given.iter().all(|item| {
            matches!(item.group(), Some([FieldValue::Text(label), FieldValue::Bytes(bytes)])
            if bytes.len() <= MAX_GIVEN_BYTES && labels.insert(label))
        })
}

pub(crate) fn has_normalized_names(worked: &[FieldValue]) -> bool {
    let mut previous = None;
    for value in worked {
        let Some(name) = parse_source_name(value) else {
            return false;
        };
        if name == (0, Some(0)) && worked.len() != 1
            || previous
                .is_some_and(|prior: (i64, Option<i64>)| prior >= name || prior == (name.0, None))
        {
            return false;
        }
        previous = Some(name);
    }
    true
}

pub(crate) fn is_known_source(document: &Document, name: &FieldValue) -> bool {
    let Some((number, list)) = parse_source_name(name) else {
        return false;
    };
    if (number, list) == (0, Some(0)) {
        return true;
    }
    let row = u64::try_from(number)
        .ok()
        .and_then(Identity::new)
        .and_then(|id| document.row(id));
    row.is_some_and(|row| match list {
        None => true,
        Some(1) => matches!(row.own, Own::Project(_) | Own::Docket(_) | Own::Page(_)),
        Some(2) => matches!(row.own, Own::Docket(_)),
        Some(_) => false,
    })
}

/// Keep the title evidence from the writes that actually replayed, without replaying twice.
fn applied_title(writes: &[Write]) -> Option<Write> {
    let [
        write @ Write::Own {
            id: Identity::PROJECT,
            earlier: Own::Project(before),
            new: Own::Project(after),
        },
    ] = writes
    else {
        return None;
    };
    (before.author == after.author && before.language == after.language).then(|| write.clone())
}

fn is_actor_allowed(record: &Record<'_>, first: &Actor) -> bool {
    match record.kind {
        RecordKind::Roll => {
            record.maker == first.identity
                || matches!(record.content,
            [id, _, FieldValue::Nothing, _] if id.whole().and_then(|number| u64::try_from(number).ok()) == Some(record.maker))
        }
        RecordKind::Snapshot => {
            record.maker == 0
                && record.time.is_none()
                && matches!(
                    record.content.first().and_then(SnapshotReason::parse),
                    Some(SnapshotReason::Due | SnapshotReason::Repair)
                )
        }
        RecordKind::Change | RecordKind::Undo | RecordKind::Redo => record.maker == first.identity,
    }
}

pub(crate) fn replay_issue(error: ReplayError) -> Issue {
    match error {
        ReplayError::Refused(refusal) => (RecordRefusal::DoesNotFit, InTheWay::Document(refusal)),
        ReplayError::Broken(findings) => (RecordRefusal::StateBroken, InTheWay::Findings(findings)),
    }
}

impl Progress {
    pub(crate) fn apply(
        &mut self,
        joined: Joined<'_>,
        first: &Actor,
        document: &Document,
    ) -> Result<Option<Document>, Issue> {
        let Joined {
            record,
            head,
            extent,
        } = joined;
        let boundary = UnsupportedRecord {
            head,
            offset: extent.0,
            kind: record.kind.saved_number(),
        };
        if self.can_replay && !is_actor_allowed(record, first) {
            return Err(RULES);
        }
        if !self.can_replay || record.kind != RecordKind::Change {
            self.unsupported = Some(boundary);
            return Ok(None);
        }
        let Some((next, writes)) = self.changes.apply(record, document)? else {
            self.unsupported = Some(boundary);
            return Ok(None);
        };
        if let Some(write) = applied_title(&writes) {
            self.last_change = Some(AppliedTitle {
                head,
                offset: extent.0,
                byte_count: extent.1,
                actor: record.maker,
                time: record.time,
                write,
            });
        }
        Ok(Some(next))
    }
}
