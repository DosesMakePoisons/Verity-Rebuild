//! Read-only replay of single project-title changes from a checked first snapshot.
//! Used by: the disposable journal proof and its public cases.
use crate::RecordRefusal;
use crate::changes::{History, SavedGroup};
use crate::grammar::{RecordKind, SnapshotReason, dependency};
use crate::project::project_facts;
use crate::snapshot::Record;
use crate::{Actor, FieldValue, FileFailure, InTheWay, Inspection, SealedRecord};
use std::{collections::BTreeSet, path::Path};
use verity_document::{Direction, Document, Identity, Own, ProjectFacts, ReplayError, Write};

/// Checked journal state with separate starting-snapshot and replay evidence.
/// Used by: `inspect_journal`, `append::split`.
#[derive(Debug)]
pub struct JournalInspection {
    /// Checked state, original handle for assets, and the ordered physical and application evidence.
    /// Used by: `append::split`.
    pub inspection: Inspection,
    /// Stable identity of the snapshot used to build the checked state.
    /// Used by: `append::split`.
    pub starting_snapshot: SealedRecord,
    /// Latest successfully replayed change, if any.
    /// Used by: `title_append::check_reopen`.
    pub last_change: Option<AppliedTitle>,
    /// First joined record that requires a broader application check.
    /// Used by: `append::split`.
    pub unsupported: Option<UnsupportedRecord>,
}

/// Public evidence for one title change which fit the checked revision.
/// Used by: `Progress::apply`, `JournalInspection::last_change`.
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
/// Used by: `Progress::apply`, `JournalInspection::unsupported`.
#[derive(Debug, PartialEq, Eq)]
pub struct UnsupportedRecord {
    /// Verified number and seal.
    /// Used by: `append::boundary`.
    pub head: SealedRecord,
    /// Start of the record's part.
    /// Used by: `append::boundary`.
    pub offset: u64,
    /// Form-one record kind (one through five).
    /// Used by: `tests/cases/journal_read.rs`.
    pub kind: u8,
}

#[derive(Default)]
pub(crate) struct Progress {
    pub(crate) starting_snapshot: Option<SealedRecord>,
    pub(crate) clean_initial: bool,
    pub(crate) changes: Option<History>,
    last_change: Option<AppliedTitle>,
    pub(crate) unsupported: Option<UnsupportedRecord>,
}
pub(crate) type Issue = (RecordRefusal, InTheWay);
pub(crate) const WORKING: Issue = (RecordRefusal::WorkingFault, InTheWay::None);
pub(crate) const MAX_GIVEN_ITEMS: usize = 64;
pub(crate) const MAX_GIVEN_BYTES: usize = 16_777_216;
pub(crate) const RULES: Issue = (RecordRefusal::NotByTheRules, InTheWay::None);

pub(crate) struct Joined<'a> {
    pub(crate) record: &'a Record<'a>,
    pub(crate) head: SealedRecord,
    pub(crate) extent: (u64, u64),
    pub(crate) saved: Option<SavedGroup>,
}

pub(crate) fn valid_given(given: &[FieldValue]) -> bool {
    let mut labels = BTreeSet::new();
    given.len() <= MAX_GIVEN_ITEMS
        && given.iter().all(|item| {
            matches!(item.group(), Some([FieldValue::Text(label), FieldValue::Bytes(bytes)])
            if bytes.len() <= MAX_GIVEN_BYTES && labels.insert(label))
        })
}

pub(crate) fn normalized_names(worked: &[FieldValue]) -> bool {
    let mut previous = None;
    for value in worked {
        let Some(name) = dependency(value) else {
            return false;
        };
        if name == (0, Some(0)) && worked.len() != 1
            || previous.is_some_and(|p: (i64, Option<i64>)| p >= name || p == (name.0, None))
        {
            return false;
        }
        previous = Some(name);
    }
    true
}

fn empty_extension_project(value: &FieldValue) -> Option<ProjectFacts> {
    let fields = value.group()?;
    if !fields.last()?.list()?.is_empty() {
        return None;
    }
    project_facts(fields)
}

pub(crate) fn name_exists(document: &Document, name: &FieldValue) -> bool {
    let Some((number, list)) = dependency(name) else {
        return false;
    };
    if (number, list) == (0, Some(0)) {
        return true;
    }
    let row = u64::try_from(number)
        .ok()
        .and_then(Identity::new)
        .and_then(|id| document.row(id));
    row.is_some_and(|r| match list {
        None => true,
        Some(1) => matches!(r.own, Own::Project(_) | Own::Docket(_) | Own::Page(_)),
        Some(2) => matches!(r.own, Own::Docket(_)),
        Some(_) => false,
    })
}

fn title_write(record: &Record<'_>, document: &Document) -> Result<Option<Write>, Issue> {
    let [FieldValue::List(writes)] = record.content else {
        return Err(WORKING);
    };
    if writes.is_empty() || !valid_given(record.given) || !normalized_names(record.worked) {
        return Err(RULES);
    }
    let [single] = writes.as_slice() else {
        return Ok(None);
    };
    let Some([FieldValue::Whole(3), FieldValue::Whole(0), before, after]) = single.group() else {
        return Ok(None);
    };
    if before == after {
        return Err(RULES);
    }
    let (Some(earlier), Some(new)) = (
        empty_extension_project(before),
        empty_extension_project(after),
    ) else {
        return Ok(None);
    };
    // A project Own changes no thing or list identity, so either side has the same names.
    if !record.worked.iter().all(|name| name_exists(document, name)) {
        return Err(RULES);
    }
    let project_only = matches!(record.worked, [name] if dependency(name) == Some((0, None)));
    if earlier.author != new.author
        || earlier.language != new.language
        || !record.given.is_empty()
        || !project_only
    {
        return Ok(None);
    }
    Ok(Some(Write::Own {
        id: Identity::PROJECT,
        earlier: Own::Project(earlier),
        new: Own::Project(new),
    }))
}

fn actor_allowed(record: &Record<'_>, first: &Actor) -> bool {
    match record.kind {
        RecordKind::Roll => {
            record.maker == first.identity
                || matches!(record.content,
            [id, _, FieldValue::Nothing, _] if id.whole().and_then(|n| u64::try_from(n).ok()) == Some(record.maker))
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
    pub(crate) fn for_changes() -> Self {
        Self {
            changes: Some(History::default()),
            ..Self::default()
        }
    }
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
            saved,
        } = joined;
        let boundary = UnsupportedRecord {
            head,
            offset: extent.0,
            kind: record.kind.saved_number(),
        };
        if matches!(saved, Some(SavedGroup::UnknownKind)) {
            self.unsupported = Some(boundary);
            return Ok(None);
        }
        if self.clean_initial && !actor_allowed(record, first) {
            return Err(RULES);
        }
        if !self.clean_initial || record.kind != RecordKind::Change {
            self.unsupported = Some(boundary);
            return Ok(None);
        }
        if let Some(history) = &mut self.changes {
            let next = history.apply(record, saved.ok_or(WORKING)?, document)?;
            self.unsupported = next.is_none().then_some(boundary);
            return Ok(next);
        }
        if let Some(write) = title_write(record, document)? {
            let next = document
                .replay(std::slice::from_ref(&write), Direction::Forward)
                .map_err(replay_issue)?;
            self.last_change = Some(AppliedTitle {
                head,
                offset: extent.0,
                byte_count: extent.1,
                actor: record.maker,
                time: record.time,
                write,
            });
            return Ok(Some(next));
        }
        self.unsupported = Some(boundary);
        Ok(None)
    }
}

/// Opens a single captured handle, checks the physical history and replays joined title changes.
/// # Errors
/// Returns first-file failures, including newer forms anywhere in the captured extent and system read errors.
/// Used by: `journal_read::checked`, `title_append::check_reopen`.
pub fn inspect_journal(path: &Path) -> Result<JournalInspection, FileFailure> {
    inspect_handle(std::fs::File::open(path).map_err(FileFailure::read)?)
}
pub(crate) fn inspect_handle(file: std::fs::File) -> Result<JournalInspection, FileFailure> {
    let mut progress = Progress::default();
    let inspection = crate::inspect::inspect_handle(file, Some(&mut progress))?;
    let starting_snapshot = progress
        .starting_snapshot
        .ok_or_else(|| FileFailure::record(WORKING.0, WORKING.1).reported(&inspection.report))?;
    Ok(JournalInspection {
        inspection,
        starting_snapshot,
        last_change: progress.last_change,
        unsupported: progress.unsupported,
    })
}
