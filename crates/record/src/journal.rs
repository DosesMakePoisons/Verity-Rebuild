//! Admission and replay of joined records after the starting snapshot.
//! Used by: `Replay::change` and `inspect::finish`.
use crate::RecordRefusal;
use crate::changes::History;
use crate::grammar::{RecordKind, SnapshotReason, parse_source_name};
use crate::project::ThingKind;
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
    /// Used by: `tests/cases/title_vectors.rs`.
    pub offset: u64,
    /// Complete framed extent.
    /// Used by: `tests/cases/title_vectors.rs`.
    pub byte_count: u64,
    /// Roll identity that made the change.
    /// Used by: `tests/cases/title_vectors.rs`.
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
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnsupportedRecord {
    /// Verified number and seal.
    /// Used by: `append::find_unsupported_start`.
    pub head: SealedRecord,
    /// Start of the record's part.
    /// Used by: `append::find_unsupported_start`.
    pub offset: u64,
    /// Form-one record kind (one through five).
    /// Used by: `Progress::apply`.
    pub kind: u8,
}

#[derive(Default)]
pub(crate) struct Progress {
    pub(crate) starting_snapshot: Option<SealedRecord>,
    // End of contiguous changes and bytes remaining before a checkpoint.
    pub(crate) interval: Option<(u64, u64)>,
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

/// Enforce the item count, per-item byte limit and unique labels after the physical reader has
/// checked each label's spelling.
/// Used by: `History::apply`.
pub(crate) fn has_valid_given_items(given: &[FieldValue]) -> bool {
    let mut labels = BTreeSet::new();
    given.len() <= MAX_GIVEN_ITEMS
        && given.iter().all(|item| {
            matches!(item.group(), Some([FieldValue::Text(label), FieldValue::Bytes(bytes)])
            if bytes.len() <= MAX_GIVEN_BYTES && labels.insert(label))
        })
}

/// Require strict source order and reject redundant names. A thing covers its lists and the
/// whole document must stand alone.
/// Used by: `History::apply`.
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

/// Check a source against the document before the change. A list number must belong to the
/// named row's kind.
/// Used by: `GroupFacts::has_valid_name`.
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
    row.is_some_and(|row| list.is_none_or(|number| ThingKind::of(&row.own).has_list(number)))
}

/// Keep the title evidence from the writes that actually replayed, without replaying twice.
/// Used by: `Progress::apply`.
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

/// Check who may claim the record. A new roll entry may name its own maker. Only an untimed due
/// or repair snapshot may use maker zero here.
/// Used by: `Progress::apply`.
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

/// Keep Document's refusal when a write does not fit and its ordered findings when the
/// resulting state is broken.
/// Used by: `History::apply`, `saved::mismatch`.
pub(crate) fn replay_issue(error: ReplayError) -> Issue {
    match error {
        ReplayError::Refused(refusal) => (RecordRefusal::DoesNotFit, InTheWay::Document(refusal)),
        ReplayError::Broken(findings) => (RecordRefusal::StateBroken, InTheWay::Findings(findings)),
    }
}

impl Progress {
    /// Exclude physical gaps, partial replay, warnings and any asset history.
    /// Used by: inspection before handing the opening to grouped admission.
    pub(crate) fn remaining(&self, report: &crate::Report) -> Option<u64> {
        let (end, left) = self.interval?;
        (end == report.captured_len
            && end == report.verified_end
            && report.last_joined == report.state_at
            && report.first_unapplied.is_none()
            && report.findings.is_empty()
            && self.changes.asset_ids().next().is_none())
        .then_some(left)
    }

    /// Check the maker when replay is enabled. Return the new revision on success or retain the
    /// first unsupported record and return no revision. A rejected change carries its reason
    /// instead.
    /// Used by: `Replay::change`.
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
        let (next, writes) = match self.changes.apply(record, document) {
            Ok(Some(applied)) => applied,
            Ok(None) => {
                self.unsupported = Some(boundary);
                return Ok(None);
            }
            // Keep the diagnostic and the boundary. Consent cannot supply a missing reader.
            Err(issue @ (RecordRefusal::FieldNotSupported, _)) => {
                self.unsupported = Some(boundary);
                return Err(issue);
            }
            Err(issue) => return Err(issue),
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

/// Check the two extents, last joined record and first unapplied position independently.
#[test]
fn repeated_group_requires_each_opening_fact() {
    let progress = Progress {
        interval: Some((1708, 65_165)),
        ..Progress::default()
    };
    let head = SealedRecord {
        number: 3,
        seal: [7; 32],
    };
    let clean = crate::Report {
        captured_len: 1708,
        verified_end: 1708,
        last_joined: Some(head),
        state_at: Some(head),
        ..crate::Report::default()
    };
    assert_eq!(progress.remaining(&clean), Some(65_165));
    let mut changed = clean.clone();
    changed.captured_len = 1709;
    assert_eq!(progress.remaining(&changed), None);
    let mut changed = clean.clone();
    changed.verified_end = 1337;
    assert_eq!(progress.remaining(&changed), None);
    let mut changed = clean.clone();
    changed.last_joined = Some(SealedRecord {
        number: 4,
        seal: [8; 32],
    });
    assert_eq!(progress.remaining(&changed), None);
    let mut changed = clean;
    changed.first_unapplied = Some(crate::Position {
        offset: 1337,
        number: Some(3),
    });
    assert_eq!(progress.remaining(&changed), None);
}
